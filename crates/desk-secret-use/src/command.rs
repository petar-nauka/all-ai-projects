//! What a session wants to run: read, found on the disk and made ready to be shown. Nothing is
//! started here.
use crate::refusal::{LONGEST_COMMAND, Refusal, Unreadable};
use crate::win;
use serde::Serialize;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{self, Read};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, SystemTime};

/// The families of names that choose an account or a payer, as in `environment.rs` of the window.
const FAMILIES: [&str; 6] = ["CLAUDE", "ANTHROPIC", "CODEX", "OPENAI", "OLLAMA", "PROJECT_DESK"];

/// Windows gives one variable no more room than this, name and all.
const LONGEST_VARIABLE: usize = 32_000;

/// A shell is code by itself: what it is given are commands.
const SHELLS: [&str; 19] = [
    "cmd",
    "powershell",
    "pwsh",
    "bash",
    "sh",
    "dash",
    "zsh",
    "ash",
    "ksh",
    "csh",
    "tcsh",
    "fish",
    "busybox",
    "wsl",
    "mshta",
    "wscript",
    "cscript",
    "rundll32",
    "forfiles",
];

/// Programs that run a text given in an argument, and the letters of the options for it.
const RUN_TEXT: [(&str, &str); 12] = [
    ("node", "ep"),
    ("bun", "ep"),
    ("deno", "ep"),
    ("python", "c"),
    ("pythonw", "c"),
    ("py", "c"),
    ("perl", "eE"),
    ("ruby", "e"),
    ("php", "rBRE"),
    ("lua", "e"),
    ("npm", "c"),
    ("npx", "c"),
];

const READS: u32 = 1;
const READS_WRITES_REMOVES: u32 = 7;
/// Of a larger file only the size and the time are compared.
const LONGEST_COMPARED: u64 = 64 * 1024 * 1024;
/// What Windows answers for a program of the Store: it can be started and nobody can read it.
const ONLY_STARTED: i32 = 1920;
/// Of a file outside the project he is told when it changed within this time.
const NEW: Duration = Duration::from_secs(24 * 60 * 60);

/// A text for the screen: pieces, and whether the piece is a word with letters of two alphabets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Piece {
    pub text: String,
    pub mixed: bool,
}

#[derive(Debug)]
pub(crate) struct Command {
    pub program: PathBuf,
    /// `cmd.exe` has to run it.
    pub batch: bool,
    pub arguments: Vec<String>,
    /// A shell, or a text of a program in an argument.
    pub code: bool,
    /// The program itself comes first.
    pub files: Vec<Seen>,
}

/// A file that stands in the command, as it was when he was asked.
#[derive(Debug)]
pub(crate) struct Seen {
    /// As the command names it.
    pub name: String,
    path: PathBuf,
    /// The last writing or the last change of any kind, whichever is later: `touch` and its like
    /// set only the first one back.
    pub changed: Option<SystemTime>,
    pub in_project: bool,
    /// Or what Windows said when it could not be read.
    was: Result<Was, Option<i32>>,
}

#[derive(Debug, PartialEq, Eq)]
struct Was {
    size: u64,
    content: Content,
}

#[derive(Debug, PartialEq, Eq)]
enum Content {
    Sum(u64),
    /// Of a file that is too large.
    Times(win::Times),
}

impl Command {
    /// `words`: the program and its arguments. `folder`: of the session. `path` and `endings`: of
    /// the window, and never of the session.
    pub fn read(
        words: &[String],
        folder: &Path,
        path: &str,
        endings: &str,
        sums: &RandomState,
    ) -> Result<Self, Refusal> {
        let (name, arguments) = words.split_first().ok_or(Refusal::NoProgram(String::new()))?;
        if words.iter().map(|w| w.chars().count() + 1).sum::<usize>() > LONGEST_COMMAND {
            return Err(Refusal::CannotBeRead(Unreadable::TooLong));
        }
        for word in words {
            if let Some(sign) = unseen(word) {
                return Err(Refusal::CannotBeRead(Unreadable::Sign(sign)));
            }
        }
        if name.contains(['\n', '\t', '"', '*', '?', '<', '>', '|']) || name.trim().is_empty() {
            return Err(Refusal::NoProgram(name.clone()));
        }
        let program = find(name, folder, path, endings)?;
        let ending = ending(&program);
        let batch = ["cmd", "bat"].contains(&ending.as_str());
        if !batch && !["exe", "com"].contains(&ending.as_str()) {
            return Err(Refusal::NotAProgram(name.clone()));
        }
        if batch {
            let whole = program.to_string_lossy();
            for_cmd(arguments.iter().map(String::as_str).chain([&*whole]))?;
        }
        if is_encoded(&program, arguments) {
            return Err(Refusal::CannotBeRead(Unreadable::Encoded));
        }
        let mut files = vec![Seen::look(name.clone(), program.clone(), folder, sums)];
        for (name, path) in arguments.iter().filter_map(|a| named(a, folder)) {
            if !files.iter().any(|f| f.path == path) {
                files.push(Seen::look(name, path, folder, sums));
            }
        }
        let code = is_code(&program, arguments);
        Ok(Self { program, batch, arguments: arguments.to_vec(), code, files })
    }

    /// Opens each file so that nobody writes in it, renames it or removes it, and sees that it is
    /// as it was. What is given back holds them.
    pub fn hold(&self, sums: &RandomState) -> Result<Vec<File>, Refusal> {
        self.files.iter().filter_map(|seen| seen.hold(sums).transpose()).collect()
    }

    /// The same without a comparison, for files that are compared after this. `wanted`: which ones.
    pub fn hold_some(&self, wanted: impl Fn(&Path) -> bool) -> Result<Vec<File>, Refusal> {
        let own = self.files.iter().filter(|seen| wanted(&seen.path) && !seen.is_only_started());
        own.map(|seen| {
            open(&seen.path, READS).map_err(|_| Refusal::HeldByAnother(seen.name.clone()))
        })
        .collect()
    }

    /// For the key of a "no", for the record and for a line in the window.
    pub fn words(&self) -> impl Iterator<Item = String> {
        let program = self.program.to_string_lossy().into_owned();
        std::iter::once(program).chain(self.arguments.iter().cloned())
    }
}

impl Seen {
    fn look(name: String, path: PathBuf, folder: &Path, sums: &RandomState) -> Self {
        let in_project = is_inside(&path, folder);
        let mut file = open(&path, READS_WRITES_REMOVES);
        let changed = file.as_ref().ok().and_then(|file| win::times(file).ok()?.latest());
        let was = file.as_mut().map_err(|e| e.raw_os_error());
        let was = was.and_then(|file| Was::of(file, sums).map_err(|e| e.raw_os_error()));
        Self { name, path, changed, in_project, was }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn is_only_started(&self) -> bool {
        self.was == Err(Some(ONLY_STARTED))
    }

    /// Whether he is told when it changed: each file of the project, and of the others what is new
    /// or cannot be read.
    pub fn is_told(&self) -> bool {
        let is_new = |at: SystemTime| at.elapsed().unwrap_or_default() < NEW;
        self.in_project || (!self.is_only_started() && self.changed.is_none_or(is_new))
    }

    fn hold(&self, sums: &RandomState) -> Result<Option<File>, Refusal> {
        let changed = || Refusal::Changed(self.name.clone());
        let mut file = match (open(&self.path, READS), &self.was) {
            (Ok(file), Ok(_)) => file,
            (Err(e), _) if e.raw_os_error() == Some(ONLY_STARTED) && self.is_only_started() => {
                return Ok(None);
            }
            (Err(e), _) if e.raw_os_error() == Some(32) => {
                return Err(Refusal::HeldByAnother(self.name.clone()));
            }
            _ => return Err(changed()),
        };
        let now = Was::of(&mut file, sums).map_err(|_| changed())?;
        if self.was.as_ref() == Ok(&now) { Ok(Some(file)) } else { Err(changed()) }
    }
}

impl Was {
    fn of(file: &mut File, sums: &RandomState) -> io::Result<Self> {
        let size = file.metadata()?.len();
        if size > LONGEST_COMPARED {
            return Ok(Self { size, content: Content::Times(win::times(file)?) });
        }
        // The keys of the sum are new in each run of the program, so nobody can prepare another
        // file with the same one.
        let (mut sum, mut part) = (sums.build_hasher(), vec![0; 64 * 1024]);
        loop {
            match file.read(&mut part)? {
                0 => return Ok(Self { size, content: Content::Sum(sum.finish()) }),
                n => sum.write(&part[..n]),
            }
        }
    }
}

/// Windows does not tell capital letters from small ones, and a session may write a path in either.
pub(crate) fn is_inside(path: &Path, folder: &Path) -> bool {
    let small = |path: &Path| PathBuf::from(path.to_string_lossy().to_lowercase());
    small(path).starts_with(small(folder))
}

fn open(path: &Path, others: u32) -> io::Result<File> {
    let file = OpenOptions::new().read(true).share_mode(others).open(path)?;
    if file.metadata()?.is_file() { Ok(file) } else { Err(io::ErrorKind::InvalidInput.into()) }
}

/// Whether a secret may be put in a variable of this name. `given`: the variables that the command
/// gets anyway.
pub(crate) fn variable(name: &str, given: &[(OsString, OsString)]) -> Result<(), Refusal> {
    let letters = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let upper = name.to_ascii_uppercase();
    let good = name.chars().all(letters)
        && name.starts_with(|c: char| !c.is_ascii_digit())
        && name.len() <= 100
        && !FAMILIES.iter().any(|family| upper.starts_with(family))
        && !given.iter().any(|(given, _)| given.eq_ignore_ascii_case(name));
    if good { Ok(()) } else { Err(Refusal::BadVariable(readable(name))) }
}

/// Whether Windows can hold the value in a variable.
pub(crate) fn fits(value: &str) -> bool {
    !value.contains('\0') && value.encode_utf16().count() <= LONGEST_VARIABLE
}

/// A name that a session gave, safe to be shown and written down.
pub(crate) fn readable(name: &str) -> String {
    let sign =
        |c| if is_unseen(c) || c == '\n' || c == '\t' { crate::refusal::code(c) } else { c.into() };
    let mut short: String = name.chars().take(80).map(sign).collect();
    if name.chars().nth(80).is_some() {
        short.push('…');
    }
    short
}

/// A text for the screen, line by line, with a mark in the place of each sign that he would not see or
/// that turns the text round.
pub(crate) fn marked(text: &str) -> String {
    let sign = |c| match c {
        '\n' | '\t' => String::from(c),
        c if is_unseen(c) => crate::refusal::code(c),
        c => c.into(),
    };
    text.replace("\r\n", "\n").chars().map(sign).collect()
}

/// Pieces for the screen. A new line is ⏎ and a tab is ⇥.
pub(crate) fn pieces(text: &str) -> Vec<Piece> {
    let text = text.replace("\r\n", "\n").replace('\n', "⏎").replace('\t', "⇥");
    let mut all: Vec<Piece> = Vec::new();
    let mut rest = text.as_str();
    while let Some(first) = rest.chars().next() {
        let word = first.is_alphabetic();
        let end = rest.find(|c: char| c.is_alphabetic() != word).unwrap_or(rest.len());
        let (this, after) = rest.split_at(end);
        let mixed = word && {
            let latin =
                this.chars().any(|c| matches!(c, 'a'..='z' | 'A'..='Z' | '\u{c0}'..='\u{24f}'));
            let cyrillic = this.chars().any(|c| matches!(c, '\u{400}'..='\u{52f}'));
            let greek = this.chars().any(|c| matches!(c, '\u{370}'..='\u{3ff}'));
            u8::from(latin) + u8::from(cyrillic) + u8::from(greek) > 1
        };
        match all.last_mut() {
            Some(last) if !last.mixed && !mixed => last.text.push_str(this),
            _ => all.push(Piece { text: this.into(), mixed }),
        }
        rest = after;
    }
    all
}

/// The first sign that he would not see, or that turns the text round.
fn unseen(text: &str) -> Option<char> {
    let mut signs = text.chars().peekable();
    while let Some(sign) = signs.next() {
        match sign {
            '\n' | '\t' => {}
            '\r' if signs.peek() == Some(&'\n') => {}
            _ if is_unseen(sign) => return Some(sign),
            _ => {}
        }
    }
    None
}

/// Unicode 16: all of Cc, Cf, Zl and Zp, each space but the common one, and what is drawn as
/// nothing or as a box: fillers, selectors, tags and the signs that everybody makes for himself.
pub(crate) fn is_unseen(sign: char) -> bool {
    sign.is_control()
        || (sign.is_whitespace() && sign != ' ')
        || matches!(sign as u32,
            0xad | 0x34f | 0x600..=0x605 | 0x61c | 0x6dd | 0x70f | 0x890..=0x891 | 0x8e2
            | 0x115f..=0x1160 | 0x17b4..=0x17b5 | 0x180b..=0x180f | 0x200b..=0x200f
            | 0x2028..=0x202e | 0x2060..=0x206f | 0x2800 | 0x3164 | 0xe000..=0xf8ff
            | 0xfe00..=0xfe0f | 0xfeff | 0xffa0 | 0xfff0..=0xfffb | 0x110bd | 0x110cd
            | 0x13430..=0x1343f | 0x1bca0..=0x1bca3 | 0x1d173..=0x1d17a | 0xe0000..=0x10ffff)
}

fn ending(program: &Path) -> String {
    program.extension().unwrap_or_default().to_string_lossy().to_ascii_lowercase()
}

/// The name of a program without its ending, in small letters.
pub(crate) fn stem(program: &Path) -> String {
    program.file_stem().unwrap_or_default().to_string_lossy().to_ascii_lowercase()
}

/// A bare name only in PATH and never in the project, so that a planted `node.exe` there is not
/// taken. A name with a folder counts from the folder of the session.
fn find(name: &str, folder: &Path, path: &str, endings: &str) -> Result<PathBuf, Refusal> {
    let missing = || Refusal::NoProgram(name.to_owned());
    let own = Path::new(name);
    if name.contains(['\\', '/', ':']) {
        let whole = near(own, folder).ok_or_else(missing)?;
        return with_ending(&whole, endings).ok_or_else(missing);
    }
    path.split(';')
        .map(|part| Path::new(part.trim().trim_matches('"')))
        .filter(|part| part.is_absolute())
        .filter_map(plain)
        .filter(|part| !is_inside(part, folder))
        .find_map(|part| with_ending(&part.join(own), endings))
        .ok_or_else(missing)
}

/// The file itself when the name has an ending of a program, and otherwise the first that has one.
fn with_ending(file: &Path, endings: &str) -> Option<PathBuf> {
    // A program of the Store is a link that only starting understands, so nothing is followed.
    let there = |file: &Path| fs::symlink_metadata(file).is_ok_and(|about| !about.is_dir());
    let known = ["com", "exe", "bat", "cmd"];
    if known.contains(&ending(file).as_str()) {
        return there(file).then(|| file.to_owned());
    }
    let added = endings
        .split(';')
        .map(|e| e.trim_start_matches('.').to_ascii_lowercase())
        .filter(|e| known.contains(&e.as_str()))
        .map(|e| {
            let mut whole = file.as_os_str().to_owned();
            whole.push(".");
            whole.push(e);
            PathBuf::from(whole)
        })
        .find(|file| there(file));
    // A file that is there and no program gets a refusal of its own.
    added.or_else(|| there(file).then(|| file.to_owned()))
}

/// A full path with no `..` in it. Other forms, such as `\\?\` and `C:name`, are not taken.
pub(crate) fn plain(path: &Path) -> Option<PathBuf> {
    use std::path::Prefix::{Disk, UNC};
    let mut whole = PathBuf::new();
    for part in path.components() {
        match part {
            Component::Prefix(p) if !matches!(p.kind(), Disk(_) | UNC(..)) => return None,
            Component::ParentDir => {
                whole.pop();
            }
            Component::CurDir => {}
            other => whole.push(other),
        }
    }
    whole.is_absolute().then_some(whole)
}

/// The full path of what a session names. A place on another computer is not even looked at, unless
/// the project lies there: to ask for it would already show that computer who the user is.
fn near(name: &Path, folder: &Path) -> Option<PathBuf> {
    let whole = plain(&folder.join(name))?;
    let on_a_disk = matches!(whole.components().next(),
        Some(Component::Prefix(p)) if matches!(p.kind(), std::path::Prefix::Disk(_)));
    (on_a_disk || whole.starts_with(folder)).then_some(whole)
}

/// `cmd.exe` reads the text once more, and these signs mean something to it.
fn for_cmd<'a>(texts: impl Iterator<Item = &'a str>) -> Result<(), Refusal> {
    let mut found: Vec<char> = Vec::new();
    for sign in texts.flat_map(str::chars) {
        if "\"%!^&|<>\n\r\t".contains(sign) && !found.contains(&sign) {
            found.push(sign);
        }
    }
    if found.is_empty() {
        return Ok(());
    }
    let words = found.iter().map(|sign| match sign {
        '\n' | '\r' => "a new line".into(),
        '\t' => "a tab".into(),
        other => other.to_string(),
    });
    let mut words: Vec<String> = words.collect();
    words.dedup();
    Err(Refusal::SignsForCmd(words.join(" ")))
}

/// A file that stands in an argument: alone, after `=` as in `--config=x.json`, or after `@`.
fn named(argument: &str, folder: &Path) -> Option<(String, PathBuf)> {
    let after = argument.split_once('=').map(|(_, after)| after);
    let bare = [Some(argument), after];
    bare.into_iter().flatten().flat_map(|a| [a, a.trim_start_matches('@')]).find_map(|name| {
        if name.is_empty() || name.contains(['\n', '"', '*', '?', '<', '>', '|']) {
            return None;
        }
        let path = near(Path::new(name), folder)?;
        fs::metadata(&path).is_ok_and(|about| about.is_file()).then(|| (name.to_owned(), path))
    })
}

/// The same argument with the full path of what it names in this folder. Nothing when it names nothing there, or
/// names it with its full path already. A folder is taken only where it is written as one, `.` or `data/x`: a bare
/// word can be a command that has the name of a folder by chance.
pub(crate) fn from_folder(argument: &str, folder: &Path) -> Option<String> {
    let after = argument.split_once('=').map(|(_, after)| after);
    let bare = (!argument.starts_with('-')).then_some(argument);
    let all = [bare, after].into_iter().flatten().flat_map(|a| [a, a.trim_start_matches('@')]);
    all.into_iter().find_map(|name| {
        let is_name = !name.is_empty() && !name.contains(['\n', '"', '*', '?', '<', '>', '|']);
        if !is_name || Path::new(name).is_absolute() {
            return None;
        }
        let path = near(Path::new(name), folder)?;
        let about = fs::metadata(&path).ok()?;
        let as_folder = matches!(name, "." | "..") || name.contains(['\\', '/']);
        (about.is_file() || (about.is_dir() && as_folder))
            .then(|| format!("{}{}", &argument[..argument.len() - name.len()], path.display()))
    })
}

/// Whether this is a file, by its full path or in this folder.
pub(crate) fn is_file(name: &str, folder: &Path) -> bool {
    near(Path::new(name), folder)
        .and_then(|path| fs::metadata(path).ok())
        .is_some_and(|a| a.is_file())
}

/// Whether somebody wrote a program into the command itself.
pub(crate) fn is_code(program: &Path, arguments: &[String]) -> bool {
    let stem = stem(program);
    // `python3.13` is `python` too.
    let name = stem.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    if SHELLS.contains(&name) || SHELLS.contains(&stem.as_str()) {
        return true;
    }
    if let Some((_, letters)) = RUN_TEXT.iter().find(|(known, _)| *known == name) {
        for argument in arguments {
            let long = argument.split('=').next().unwrap_or_default();
            if ["--eval", "--print", "--call", "eval"].contains(&long) {
                return true;
            }
            // `-pe`, `-Ic`, `-e1`: several letters in one, and the text at once after them.
            let short = argument.strip_prefix('-').filter(|rest| !rest.starts_with('-'));
            let letter = |rest: &str| {
                rest.chars().take_while(char::is_ascii_alphabetic).any(|c| letters.contains(c))
            };
            if short.is_some_and(letter) {
                return true;
            }
        }
    }
    arguments.iter().any(|a| looks_like_code(a))
}

/// The same for any program: a text with spaces and signs of a language, more lines than one, or a
/// page of code in an address.
fn looks_like_code(argument: &str) -> bool {
    let signs = [";", "&&", "||", "|", "$(", "`", "=>", "{", "()", ">", "<"];
    let spaced = argument.contains(char::is_whitespace);
    argument.contains('\n')
        || (spaced && signs.iter().any(|sign| argument.contains(sign)))
        || argument.trim_start().get(..5).is_some_and(|a| a.eq_ignore_ascii_case("data:"))
        || argument.trim_start().get(..11).is_some_and(|a| a.eq_ignore_ascii_case("javascript:"))
}

/// `powershell -EncodedCommand`, also inside the text of another shell. PowerShell takes any
/// beginning of the word, and five signs in the place of the dash.
fn is_encoded(program: &Path, arguments: &[String]) -> bool {
    let is_option = |word: &str| {
        let mut signs = word.chars();
        let dash = signs.next().is_some_and(|c| "-/–—―".contains(c));
        let name = signs.as_str().split(':').next().unwrap_or_default().to_ascii_lowercase();
        dash && !name.is_empty()
            && (name == "ec"
                || name == "ea"
                || "encodedcommand".starts_with(&name)
                || "encodedarguments".starts_with(&name))
    };
    let is_letters = |word: &str| {
        word.len() >= 16 && word.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b))
    };
    let own = ["powershell", "pwsh"].contains(&stem(program).as_str());
    // After these all is the text of a command or the name of a script and its own arguments.
    let begins = |word: &str| {
        let word = word.trim_start_matches(['-', '/', '–', '—', '―']).to_ascii_lowercase();
        !word.is_empty() && ("command".starts_with(&word) || "file".starts_with(&word))
    };
    if own && arguments.iter().take_while(|a| !begins(a)).any(|a| is_option(a)) {
        return true;
    }
    let all = arguments.join(" ");
    let words: Vec<&str> = all
        .split(|c: char| c.is_whitespace() || "\"'`()".contains(c))
        .filter(|w| !w.is_empty())
        .collect();
    words.windows(2).any(|two| is_option(two[0]) && is_letters(two[1]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::io::AsRawHandle;
    use std::time::UNIX_EPOCH;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_BASIC_INFO, FileBasicInfo, SetFileInformationByHandle,
    };

    struct Place {
        _all: tempfile::TempDir,
        project: PathBuf,
        tools: PathBuf,
        sums: RandomState,
    }

    fn place() -> Place {
        let all = tempfile::tempdir().unwrap();
        let root = all.path().canonicalize().unwrap();
        let root = PathBuf::from(root.to_str().unwrap().trim_start_matches(r"\\?\"));
        let (project, tools) = (root.join("Проект 1"), root.join("tools"));
        for folder in [&project, &tools, &project.join("bin")] {
            fs::create_dir(folder).unwrap();
        }
        for file in [
            "node.exe",
            "npm",
            "npm.cmd",
            "python3.13.exe",
            "powershell.exe",
            "cmd.exe",
            "curl.exe",
        ] {
            fs::write(tools.join(file), "made up").unwrap();
        }
        for file in ["node.exe", "check.mjs", "bin/tool.exe", "cfg.json", "read.me"] {
            fs::write(project.join(file), "made up").unwrap();
        }
        Place { _all: all, project, tools, sums: RandomState::new() }
    }

    impl Place {
        fn read(&self, words: &[&str]) -> Result<Command, Refusal> {
            let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
            let path = format!(".;;{};{}", self.project.display(), self.tools.display());
            Command::read(&words, &self.project, &path, ".COM;.EXE;.BAT;.CMD;.JS", &self.sums)
        }

        fn code(&self, words: &[&str]) -> bool {
            self.read(words).unwrap().code
        }
    }

    #[test]
    fn a_bare_name_is_never_taken_from_the_project() {
        let p = place();
        assert_eq!(p.read(&["node", "x"]).unwrap().program, p.tools.join("node.exe"));
        let npm = p.read(&["npm", "test"]).unwrap();
        assert_eq!((npm.program, npm.batch), (p.tools.join("npm.cmd"), true));
        assert_eq!(p.read(&["tool"]).unwrap_err(), Refusal::NoProgram("tool".into()));
        let path = p.project.join("bin").to_str().unwrap().to_uppercase();
        let read = Command::read(&["tool".into()], &p.project, &path, ".EXE", &p.sums);
        assert_eq!(read.unwrap_err(), Refusal::NoProgram("tool".into()));
    }

    #[test]
    fn a_name_with_a_folder_counts_from_the_project() {
        let p = place();
        for name in [r"bin\tool", "./bin/tool.exe", r"bin\..\bin\tool.exe"] {
            assert_eq!(p.read(&[name]).unwrap().program, p.project.join(r"bin\tool.exe"), "{name}");
        }
        assert_eq!(p.read(&[r".\node.exe"]).unwrap().program, p.project.join("node.exe"));
        assert_eq!(p.read(&["./read.me"]).unwrap_err(), Refusal::NotAProgram("./read.me".into()));
        for name in [r"\\?\C:\Windows\System32\cmd.exe", r"\\.\pipe\x.exe", "", " ", "a\nb"] {
            assert_eq!(p.read(&[name]).unwrap_err(), Refusal::NoProgram(name.into()));
        }
    }

    #[test]
    fn a_place_on_another_computer_is_not_looked_at() {
        let folder = Path::new(r"C:\Проект");
        for name in [r"\\host.invalid\share\x.exe", "//host.invalid/share/x.exe"] {
            assert_eq!(near(Path::new(name), folder), None);
            assert!(near(Path::new(name), Path::new(r"\\host.invalid\share\")).is_some());
        }
        assert_eq!(near(Path::new(r"a\..\b"), folder), Some(folder.join("b")));
    }

    #[test]
    fn a_shell_and_a_text_of_a_program_are_code() {
        let p = place();
        for words in [
            &["cmd", "/c", "dir"][..],
            &["powershell", "-File", "x.ps1"],
            &["node", "-e", "1"],
            &["node", "-pe", "1"],
            &["node", "--eval=1"],
            &["node", "--import", "data:text/javascript,1"],
            &["python3.13", "-Ic", "print(1)"],
            &["npm", "exec", "-c", "x"],
            &["curl", "-d", "a; b"],
            &["curl", "-d", "a\nb"],
        ] {
            assert!(p.code(words), "{words:?}");
        }
        for words in [
            &["node", "check.mjs", "--shop", "Магазин 1"][..],
            &["node", "--test", "check.mjs"],
            &["npm", "run", "check"],
            &["python3.13", "-m", "check"],
            &["curl", "https://example.invalid/?a=1&b=2"],
        ] {
            assert!(!p.code(words), "{words:?}");
        }
    }

    #[test]
    fn an_encoded_command_is_refused() {
        let p = place();
        let text = "ZQBjAGgAbwAgADEA";
        for words in [
            &["powershell", "-EncodedCommand", text][..],
            &["powershell", "-ExecutionPolicy", "Bypass", "-enc", text],
            &["powershell", "/e:x"],
            &["powershell", "–ec", text],
            &["cmd", "/c", "powershell -nop -e ZQBjAGgAbwAgADEA"],
            &["cmd", "/c", "pwsh -Enco \"ZQBjAGgAbwAgADEA\""],
        ] {
            let refused = Refusal::CannotBeRead(Unreadable::Encoded);
            assert_eq!(p.read(words).unwrap_err(), refused, "{words:?}");
        }
        assert!(p.code(&["powershell", "-File", "x.ps1", "-e", "prod"]));
        assert!(p.code(&["powershell", "-Command", "echo", "-e"]));
        assert!(!p.code(&["node", "check.mjs", "-x", "ZQBjAGgAbwAgADEA"]));
    }

    #[test]
    fn what_cannot_be_read_is_refused() {
        let p = place();
        for sign in [
            '\u{202e}',
            '\u{200b}',
            '\u{2028}',
            '\u{2029}',
            '\u{ad}',
            '\u{feff}',
            '\u{7}',
            '\r',
            '\u{a0}',
            '\u{e0041}',
            '\u{3164}',
        ] {
            let refused = Refusal::CannotBeRead(Unreadable::Sign(sign));
            assert_eq!(p.read(&["node", &format!("a{sign}b")]).unwrap_err(), refused);
        }
        assert!(p.read(&["node", "a\r\nb\tc Ключ ш „“ – 漢 é 😀"]).is_ok());
        let long = "a".repeat(LONGEST_COMMAND - 6);
        assert!(p.read(&["node", &long]).is_ok());
        let refused = Refusal::CannotBeRead(Unreadable::TooLong);
        assert_eq!(p.read(&["node", &format!("{long}a")]).unwrap_err(), refused);
    }

    #[test]
    fn signs_that_cmd_reads_again_are_refused_for_a_batch_file() {
        let p = place();
        for (argument, signs) in [
            ("a&b", "&"),
            ("%PATH%", "%"),
            ("a\"b", "\""),
            ("x|y>z", "| >"),
            ("a\nb", "a new line"),
        ] {
            assert_eq!(p.read(&["npm", argument]).unwrap_err(), Refusal::SignsForCmd(signs.into()));
            assert!(p.read(&["node", argument]).is_ok());
        }
        assert!(p.read(&["npm", "run", "check", "--", "--name=Магазин 1"]).is_ok());
    }

    #[test]
    fn the_files_that_stand_in_the_command_are_seen() {
        let p = place();
        let read = p.read(&[
            "node",
            "check.mjs",
            "--config=cfg.json",
            "@read.me",
            "./check.mjs",
            "bin",
            "none.js",
        ]);
        let read = read.unwrap();
        let names: Vec<_> = read.files.iter().map(|f| (f.name.as_str(), f.in_project)).collect();
        assert_eq!(
            names,
            [("node", false), ("check.mjs", true), ("cfg.json", true), ("read.me", true)]
        );
        assert!(read.files.iter().all(|f| f.changed.is_some()));
    }

    fn told(read: &Command) -> Vec<&str> {
        read.files.iter().filter(|f| f.is_told()).map(|f| f.name.as_str()).collect()
    }

    /// All four times of a file, as a program can set them on purpose.
    fn set_back(file: &Path, days: u64) {
        let file = OpenOptions::new().write(true).open(file).unwrap();
        let since_1601 = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
            - days * 24 * 60 * 60
            + 11_644_473_600;
        let time = since_1601 as i64 * 10_000_000;
        let times = FILE_BASIC_INFO {
            CreationTime: time,
            LastAccessTime: time,
            LastWriteTime: time,
            ChangeTime: time,
            FileAttributes: 0,
        };
        let size = size_of_val(&times) as u32;
        let done = unsafe {
            SetFileInformationByHandle(
                file.as_raw_handle(),
                FileBasicInfo,
                (&raw const times).cast(),
                size,
            )
        };
        assert_ne!(done, 0);
    }

    #[test]
    fn he_is_told_of_each_file_of_the_project_and_of_what_is_new_elsewhere() {
        let p = place();
        let other = p.tools.join("other.mjs");
        fs::write(&other, "made up").unwrap();
        let in_capitals = p.project.join("check.mjs").to_str().unwrap().to_uppercase();
        for file in [&other, &p.tools.join("node.exe"), &p.project.join("check.mjs")] {
            set_back(file, 3);
        }
        let other = other.to_str().unwrap();
        let words = ["node", other, "check.mjs"];
        assert_eq!(told(&p.read(&words).unwrap()), ["check.mjs"]);
        assert_eq!(told(&p.read(&["node", &in_capitals]).unwrap()), [&in_capitals]);
        // Just written, by whomever.
        fs::write(other, "made up!").unwrap();
        fs::write(p.tools.join("node.exe"), "made up!").unwrap();
        assert_eq!(told(&p.read(&words).unwrap()), words);
    }

    #[test]
    fn a_time_that_was_set_back_does_not_make_a_file_old() {
        let p = place();
        let file = p.project.join("check.mjs");
        let long_ago = SystemTime::now() - Duration::from_secs(400 * 24 * 60 * 60);
        File::options().write(true).open(&file).unwrap().set_modified(long_ago).unwrap();
        let read = p.read(&["node", "check.mjs"]).unwrap();
        assert!(read.files[1].changed.unwrap().elapsed().unwrap_or_default().as_secs() < 60);
    }

    #[test]
    fn a_file_that_cannot_be_read_is_told_and_stops_the_command() {
        let p = place();
        let other = p.tools.join("other.mjs");
        fs::write(&other, "made up").unwrap();
        let name = other.to_str().unwrap();
        let alone = OpenOptions::new().write(true).share_mode(0).open(&other).unwrap();
        let read = p.read(&["node", name]).unwrap();
        assert!(told(&read).contains(&name));
        assert_eq!(read.hold(&p.sums).unwrap_err(), Refusal::HeldByAnother(name.into()));
        drop(alone);
        assert_eq!(read.hold(&p.sums).unwrap_err(), Refusal::Changed(name.into()));
    }

    /// Windows lets such a program be started and not be read.
    #[test]
    fn a_program_of_the_store_is_no_reason_to_refuse() {
        let p = place();
        let all = std::env::var("LOCALAPPDATA").unwrap() + r"\Microsoft\WindowsApps";
        let mut all = fs::read_dir(all).into_iter().flatten().flatten().map(|file| file.path());
        let Some(link) = all.find(|file| {
            ending(file) == "exe" && File::open(file).is_err_and(|e| e.raw_os_error() == Some(1920))
        }) else {
            println!("NOT CHECKED: no program of the Store here");
            return;
        };
        let read = p.read(&[link.to_str().unwrap()]).unwrap();
        assert!(told(&read).is_empty());
        assert!(read.hold(&p.sums).unwrap().is_empty());
    }

    #[test]
    fn a_file_that_changed_is_seen_also_with_its_old_time_and_size() {
        let p = place();
        let read = p.read(&["node", "check.mjs"]).unwrap();
        assert_eq!(read.hold(&p.sums).unwrap().len(), 2);
        let file = p.project.join("check.mjs");
        let before = fs::metadata(&file).unwrap().modified().unwrap();
        fs::write(&file, "MADE UP").unwrap();
        File::options().write(true).open(&file).unwrap().set_modified(before).unwrap();
        assert_eq!(read.hold(&p.sums).unwrap_err(), Refusal::Changed("check.mjs".into()));
        fs::remove_file(&file).unwrap();
        assert_eq!(read.hold(&p.sums).unwrap_err(), Refusal::Changed("check.mjs".into()));
    }

    #[test]
    fn while_it_is_held_nobody_writes_in_a_file_and_everybody_reads_it() {
        let p = place();
        let file = p.project.join("check.mjs");
        let read = p.read(&["node", "check.mjs"]).unwrap();
        let writer = File::options().append(true).open(&file).unwrap();
        assert_eq!(read.hold(&p.sums).unwrap_err(), Refusal::HeldByAnother("check.mjs".into()));
        drop(writer);

        let held = read.hold(&p.sums).unwrap();
        assert!(fs::write(&file, "x").is_err() && fs::remove_file(&file).is_err());
        assert!(fs::rename(&file, p.project.join("other")).is_err());
        assert!(fs::rename(&p.project, p.project.with_file_name("moved")).is_err());
        assert_eq!(fs::read(&file).unwrap(), b"made up");
        drop(held);
        fs::write(&file, "x").unwrap();
    }

    #[test]
    fn a_secret_goes_only_into_a_harmless_variable() {
        let given = [("Path".into(), "x".into())];
        for name in ["SHOP_KEY", "_x", "k1"] {
            assert_eq!(variable(name, &given), Ok(()));
        }
        for name in [
            "",
            "1K",
            "A B",
            "A=B",
            "КЛЮЧ",
            "PATH",
            "CLAUDE_X",
            "anthropic_api_key",
            "CODEX_HOME",
            "OPENAI_API_KEY",
            "OLLAMA_HOST",
            "PROJECT_DESK_SESSION",
        ] {
            assert_eq!(variable(name, &given), Err(Refusal::BadVariable(name.into())));
        }
    }

    #[test]
    fn the_screen_gets_marks_where_letters_of_two_alphabets_meet() {
        let piece = |text: &str, mixed| Piece { text: text.into(), mixed };
        assert_eq!(
            pieces("https://sh\u{43e}p.bg/Цена 1\r\n\tx"),
            [piece("https://", false), piece("sh\u{43e}p", true), piece(".bg/Цена 1⏎⇥x", false)]
        );
        assert_eq!(pieces(""), []);
        assert_eq!(readable("a\u{202e}b"), "aU+202Eb");
        assert_eq!(readable(&"n".repeat(200)).chars().count(), 81);
    }
}
