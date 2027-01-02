//! Finds the real Claude Code and Codex on the computer that runs Project Desk, and asks
//! for their version. Nothing here knows where a user keeps programs: the place is found
//! each time, as Windows finds a command that is typed.

use crate::environment;
use crate::error::DeskError;
use crate::launch::{output_of, without_console};
use crate::paths::real;
use crate::profile::Client;
use crate::store::Store;
use desk_words::NAME;
use serde::Serialize;
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// What the rules know about a program. One more program is one more [`Client`] with one
/// more entry in [`Client::facts`], and its arguments in `start.rs`.
#[derive(Debug)]
pub struct Facts {
    /// As the user knows it.
    pub name: &'static str,
    /// What is typed to start it.
    pub command: &'static str,
    /// The oldest version on which these rules were checked. The user is warned of an older one.
    pub checked_on: Version,
    /// The newest version that was tried. A newer one is named in „Диагностика“ and is no warning: both
    /// programs have a new version every few days, and a warning that is always there is not read.
    pub tried: Version,
}

impl Client {
    pub fn facts(self) -> &'static Facts {
        match self {
            Self::ClaudeCode => &Facts {
                name: "Claude Code",
                command: "claude",
                checked_on: Version(2, 1, 280),
                tried: Version(2, 1, 358),
            },
            Self::Codex => &Facts {
                name: "Codex",
                command: "codex",
                checked_on: Version(0, 180, 0),
                tried: Version(0, 180, 0),
            },
            // No other version starts at all: `CHECKED_VERSION` in crates/desk-opencode.
            Self::OpenCode => &Facts {
                name: "OpenCode",
                command: "opencode",
                checked_on: Version(2, 6, 7),
                tried: Version(2, 6, 7),
            },
        }
    }
}

/// A program that is there, in the form a terminal can start: a full path to an `.exe`
/// and the arguments that always come first, such as the script that `node.exe` runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub client: Client,
    pub program: PathBuf,
    pub first_arguments: Vec<OsString>,
}

/// The order in which Windows tries the endings of a command. Its list is longer; no
/// other ending on it can lead to one of these programs.
const ENDINGS: [&str; 3] = ["exe", "bat", "cmd"];

/// The files that npm and its relatives make are under 1 KB.
const LONGEST_COMMAND_FILE: u64 = 64 * 1024;

/// Looks in the folders of `path`, the variable PATH. The first folder that has the
/// command decides, as in Windows, even when what is there turns out to be broken.
///
/// The current folder is not searched, although `cmd.exe` does it: a project could then
/// put a `claude.cmd` of its own in place of the real one.
pub fn find(client: Client, path: &OsStr) -> Result<Installed, DeskError> {
    let Facts { name, command, .. } = client.facts();
    let file = search(command, path).ok_or(DeskError::NotInstalled(name))?;
    let (program, first_arguments) = if ends_with(&file, "exe") {
        (whole(&file)?, vec![])
    } else {
        behind(&file, path, name)?
    };
    Ok(Installed {
        client,
        program,
        first_arguments,
    })
}

/// A program that Project Desk uses, for the page: nothing is started to know it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Here {
    pub what: &'static str,
    /// What Windows would find, which may be a command file. None: it is not here.
    pub at: Option<PathBuf>,
    /// It is not in the PATH with which Project Desk was started.
    pub later: bool,
    /// It is here, and why it cannot be started.
    pub problem: Option<String>,
}

pub fn here(path: &OsStr, start: &OsStr) -> Vec<Here> {
    let one = |what, command, problem: Option<DeskError>| {
        // Of Git the panels start only an `.exe`, and pass over a command file before it.
        let search = |path| match what {
            "git" => std::env::split_paths(path)
                .filter(|folder| folder.is_absolute())
                .map(|folder| folder.join("git.exe"))
                .find(|file| is_there(file)),
            _ => search(command, path),
        };
        let at = search(path);
        Here {
            what,
            later: at.is_some() && at != search(start),
            problem: at
                .is_some()
                .then_some(problem)
                .flatten()
                .map(|e| e.to_string()),
            at,
        }
    };
    let client = |what, client: Client| one(what, client.facts().command, find(client, path).err());
    vec![
        client("claude-code", Client::ClaudeCode),
        client("codex", Client::Codex),
        one("git", "git", None),
    ]
}

fn search(command: &str, path: &OsStr) -> Option<PathBuf> {
    std::env::split_paths(path)
        .filter(|folder| folder.is_absolute())
        .flat_map(|folder| ENDINGS.map(|e| folder.join(command).with_extension(e)))
        .find(|file| is_there(file))
}

/// Without following a link: the commands of programs from the Microsoft Store are links
/// that Windows can start and that cannot be opened.
fn is_there(file: &Path) -> bool {
    fs::symlink_metadata(file).is_ok_and(|m| !m.is_dir())
}

fn whole(file: &Path) -> Result<PathBuf, DeskError> {
    match real(file) {
        Err(DeskError::Io(_)) if is_there(file) => Ok(file.into()),
        other => other,
    }
}

fn ends_with(file: &Path, ending: &str) -> bool {
    file.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(ending))
}

/// The real program behind a command file. The file is read and never run: Windows would
/// give it to `cmd.exe`, which reads the arguments once more as the text of a command.
fn behind(
    file: &Path,
    path: &OsStr,
    name: &'static str,
) -> Result<(PathBuf, Vec<OsString>), DeskError> {
    let unknown = DeskError::CommandFileNotUnderstood(name);
    let gone = DeskError::ProgramGone(name);
    if fs::metadata(file)?.len() > LONGEST_COMMAND_FILE {
        return Err(unknown);
    }
    let text = String::from_utf8_lossy(&fs::read(file)?).into_owned();
    let folder = file.parent().ok_or(unknown.clone())?;
    let mut words = last_command(&text).ok_or(unknown.clone())?.into_iter();
    let mut first = words.next().ok_or(unknown.clone())?;
    if first == "%_prog%" {
        first = interpreter(&text).ok_or(unknown.clone())?;
    }
    let words = words
        .map(|w| in_folder(&w, folder))
        .collect::<Option<Vec<_>>>()
        .ok_or(unknown.clone())?;

    let node = ["node", "node.exe"]
        .iter()
        .any(|n| first.eq_ignore_ascii_case(n));
    if node {
        // One that lies beside the command file comes before the one of the computer.
        let beside = folder.join("node.exe");
        let node = is_there(&beside)
            .then_some(beside)
            .or_else(|| search("node", path).filter(|n| ends_with(n, "exe")))
            .ok_or(DeskError::NotInstalled("Node.js"))?;
        let (script, options) = words.split_last().ok_or(unknown.clone())?;
        if !Path::new(script).is_absolute() {
            return Err(unknown);
        }
        if !Path::new(script).is_file() {
            return Err(gone);
        }
        let mut arguments: Vec<OsString> = options.iter().map(OsString::from).collect();
        arguments.push(real(Path::new(script))?.into());
        return Ok((whole(&node)?, arguments));
    }

    let program = PathBuf::from(in_folder(&first, folder).ok_or(unknown.clone())?);
    if !program.is_absolute() || !ends_with(&program, "exe") {
        return Err(unknown);
    }
    if !is_there(&program) {
        return Err(gone);
    }
    Ok((
        whole(&program)?,
        words.into_iter().map(Into::into).collect(),
    ))
}

/// The words of the last command that is given all arguments (`%*`), without the `%*`.
fn last_command(text: &str) -> Option<Vec<String>> {
    let line = text.lines().rfind(|l| l.contains("%*"))?;
    let line = &line[..line.rfind("%*")?];
    let mut words = vec![String::new()];
    let mut quoted = false;
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            // What stands before is another command on the same line.
            '&' | '|' | '(' | '@' if !quoted => words = vec![String::new()],
            c if c.is_whitespace() && !quoted => words.push(String::new()),
            c => words.last_mut()?.push(c),
        }
    }
    words.retain(|w| !w.is_empty());
    (!quoted && !words.is_empty()).then_some(words)
}

/// npm writes the name of the interpreter as `SET "_prog=node"`, after a line for one
/// that lies beside the file.
fn interpreter(text: &str) -> Option<String> {
    text.lines()
        .filter_map(|l| l.trim().strip_prefix("SET \"_prog=")?.strip_suffix('"'))
        .find(|v| !v.contains('%'))
        .map(Into::into)
}

/// Puts the folder of the command file where it names itself. Any other variable in the
/// word means that the file is of a form these rules do not know.
fn in_folder(word: &str, folder: &Path) -> Option<String> {
    const HERE: &str = "\0";
    let word = word.replace("%~dp0", HERE).replace("%dp0%", HERE);
    if word.contains('%') {
        return None;
    }
    let Some(rest) = word.strip_prefix(HERE) else {
        return (!word.contains(HERE)).then_some(word);
    };
    let inside = folder.join(rest.trim_start_matches(['\\', '/']));
    inside.to_str().map(Into::into)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Version(pub u32, pub u32, pub u32);

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

impl Version {
    /// The first word that is a version: "2.1.280 (Claude Code)", "codex-cli 0.180.0".
    fn read(answer: &str) -> Option<Self> {
        answer.split_whitespace().find_map(|word| {
            // "0.181.0-alpha.3" counts as 0.181.0.
            let number = word.trim_start_matches('v').split(['-', '+']).next()?;
            let mut parts = number.split('.').map(str::parse);
            match (parts.next(), parts.next(), parts.next(), parts.next()) {
                (Some(Ok(a)), Some(Ok(b)), Some(Ok(c)), None) => Some(Self(a, b, c)),
                _ => None,
            }
        })
    }
}

/// A version and when it was asked: both programs can update themselves, so an old
/// answer may no longer hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Asked {
    pub version: Version,
    pub at_ms: u64,
}

/// The two names under which npm brings Codex for this kind of computer: the package and,
/// inside it, the folder.
pub(crate) const CODEX_FOR_THIS: (&str, &str) = if cfg!(target_arch = "aarch64") {
    ("codex-win32-arm64", "aarch64-pc-windows-msvc")
} else {
    ("codex-win32-x64", "x86_64-pc-windows-msvc")
};

impl Installed {
    /// `codex.exe` itself. The command that npm makes runs a script, and the script starts
    /// this program as its child: a conversation outside a terminal needs no Node between.
    /// The places are those in which the script of Codex 0.180.0 looks, in its order.
    pub fn codex_itself(&self) -> Result<PathBuf, DeskError> {
        let name = self.client.facts().name;
        if self.client != Client::Codex {
            return Err(DeskError::ProgramOfAnotherProfile);
        }
        let Some(script) = self.first_arguments.last().map(Path::new) else {
            return Ok(self.program.clone());
        };
        let (package, kind) = CODEX_FOR_THIS;
        let beside = script.parent().and_then(Path::parent);
        script
            .ancestors()
            .skip(1)
            .map(|folder| folder.join("node_modules").join("@openai").join(package))
            .chain(beside.map(Into::into))
            .map(|root| root.join("vendor").join(kind).join(r"bin\codex.exe"))
            .find(|program| program.is_file())
            .ok_or(DeskError::ProgramGone(name))
            .and_then(|program| real(&program))
    }
}

/// The first start of Codex after an update took 10 seconds here.
const VERSION_WITHIN: Duration = Duration::from_secs(40);

impl Installed {
    /// Starts the program with `--version`, with the clean list of variables. Its profile
    /// variable points at a folder kept for this, so that no profile is touched.
    pub fn ask_version(
        &self,
        store: &Store,
        parent: impl IntoIterator<Item = (OsString, OsString)>,
    ) -> Result<Asked, DeskError> {
        let Facts { name, command, .. } = self.client.facts();
        let folder = store.root.join("version-check").join(command);
        fs::create_dir_all(&folder)?;
        let folder = real(&folder)?;
        let mut command = Command::new(&self.program);
        command
            .args(&self.first_arguments)
            .arg("--version")
            .current_dir(&folder)
            .env_clear()
            .envs(environment::for_profile(
                parent,
                self.client.folder_variable(),
                &folder,
            ));
        without_console(&mut command);
        let answer = output_of(command, VERSION_WITHIN).map_err(|e| match e {
            DeskError::BadAnswer => DeskError::VersionNotUnderstood(name),
            other => other,
        })?;
        let version = Version::read(&String::from_utf8_lossy(&answer))
            .ok_or(DeskError::VersionNotUnderstood(name))?;
        Ok(Asked {
            version,
            at_ms: now_ms(),
        })
    }
}

pub fn now_ms() -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.map_or(0, |t| t.as_millis() as u64)
}

/// The versions that were asked, each until the file of its program is another one. So a program is
/// started once to say it, however often it is looked for, and after an update once more.
#[derive(Debug, Default)]
pub struct Versions(Mutex<HashMap<PathBuf, (Stamp, Version)>>);

type Stamp = (Option<SystemTime>, u64);

impl Versions {
    /// The file that is another one after an update. npm gives all its files the same time, and the
    /// script before Codex may be as long as the one of an earlier version.
    fn file(installed: &Installed) -> PathBuf {
        installed.codex_itself().unwrap_or_else(|_| {
            let script = installed.first_arguments.last().map(PathBuf::from);
            script.unwrap_or_else(|| installed.program.clone())
        })
    }

    fn stamp(file: &Path) -> Stamp {
        let about = fs::metadata(file).ok();
        (
            about.as_ref().and_then(|a| a.modified().ok()),
            about.map_or(0, |a| a.len()),
        )
    }

    /// Without starting anything.
    pub fn known(&self, installed: &Installed) -> Option<Version> {
        let file = Self::file(installed);
        let all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let (stamp, version) = *all.get(&file)?;
        (stamp == Self::stamp(&file)).then_some(version)
    }

    /// Nothing is held while the program is asked: one that does not answer must not hold the
    /// next question.
    pub fn of(
        &self,
        installed: &Installed,
        store: &Store,
        parent: impl IntoIterator<Item = (OsString, OsString)>,
    ) -> Result<Version, DeskError> {
        if let Some(version) = self.known(installed) {
            return Ok(version);
        }
        let file = Self::file(installed);
        // Before the question: an update meanwhile is then asked for again.
        let stamp = Self::stamp(&file);
        let version = installed.ask_version(store, parent)?.version;
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.insert(file, (stamp, version));
        Ok(version)
    }
}

/// What the window shows about a program before a session is made with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Look {
    pub version: Option<String>,
    /// Why no session can be made: the program is not there.
    pub problem: Option<String>,
    /// About the version. It stops nothing.
    pub warning: Option<String>,
    /// The newest version that was tried, when the one that is here is newer.
    pub tried: Option<String>,
}

pub fn look(
    client: Client,
    path: &OsStr,
    store: &Store,
    parent: impl IntoIterator<Item = (OsString, OsString)>,
    versions: &Versions,
) -> Look {
    let tried = client.facts().tried;
    let (version, problem, warning) = match find(client, path) {
        Err(e) => (None, Some(e.to_string()), None),
        // By itself it would look into the folders of the user. Which version it is, it says at the
        // start of a conversation, in folders of ours.
        Ok(_) if client == Client::OpenCode => (None, None, None),
        Ok(installed) => match versions.of(&installed, store, parent) {
            Err(e) => (None, None, Some(e.to_string())),
            Ok(version) => (Some(version), None, warning(client, version)),
        },
    };
    Look {
        version: version.map(|version| version.to_string()),
        problem,
        warning,
        tried: version
            .filter(|version| *version > tried)
            .map(|_| tried.to_string()),
    }
}

/// What to tell the user about this version, if anything. It never stops a start.
pub fn warning(client: Client, version: Version) -> Option<String> {
    let f = client.facts();
    let (name, checked) = (f.name, f.checked_on);
    if version < checked {
        Some(desk_words::say!(
            "{name} {version} е по-стара от {checked}, с която {NAME} е проверен. Възможно е нещо да не работи.",
            "{name} {version} is older than {checked}, with which the app was checked. Something may not work."
        ))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As npm 11.6.2 wrote it for Claude Code 2.1.280 and OpenCode 2.6.7.
    fn to_exe(target: &str) -> String {
        format!(
            "@ECHO off\r\nGOTO start\r\n:find_dp0\r\nSET dp0=%~dp0\r\nEXIT /b\r\n:start\r\nSETLOCAL\r\nCALL :find_dp0\r\n\"%dp0%\\{target}\"   %*\r\n"
        )
    }

    /// As npm 11.6.2 wrote it for Codex 0.180.0.
    fn to_script(target: &str) -> String {
        format!(
            "@ECHO off\r\nGOTO start\r\n:find_dp0\r\nSET dp0=%~dp0\r\nEXIT /b\r\n:start\r\nSETLOCAL\r\nCALL :find_dp0\r\n\r\nIF EXIST \"%dp0%\\node.exe\" (\r\n  SET \"_prog=%dp0%\\node.exe\"\r\n) ELSE (\r\n  SET \"_prog=node\"\r\n  SET PATHEXT=%PATHEXT:;.JS;=;%\r\n)\r\n\r\nendLocal & goto #_undefined_# 2>NUL || title %COMSPEC% & \"%_prog%\"  \"%dp0%\\{target}\" %*\r\n"
        )
    }

    /// Two folders in PATH, the first for commands and the second for Node.
    struct Place {
        _all: tempfile::TempDir,
        npm: PathBuf,
        node: PathBuf,
    }

    impl Place {
        fn new() -> Self {
            let all = tempfile::tempdir().unwrap();
            let root = real(all.path()).unwrap();
            let (npm, node) = (root.join("Моите програми"), root.join("node js"));
            fs::create_dir(&npm).unwrap();
            fs::create_dir(&node).unwrap();
            Self {
                _all: all,
                npm,
                node,
            }
        }
        fn put(&self, place: &Path, text: &str) -> PathBuf {
            fs::create_dir_all(place.parent().unwrap()).unwrap();
            fs::write(place, text).unwrap();
            place.into()
        }
        fn path(&self) -> OsString {
            std::env::join_paths([&self.npm, &self.node]).unwrap()
        }
        fn find(&self, client: Client) -> Result<(PathBuf, Vec<OsString>), DeskError> {
            find(client, &self.path()).map(|i| (i.program, i.first_arguments))
        }
    }

    #[test]
    fn a_program_is_found_directly() {
        let p = Place::new();
        let exe = p.put(&p.node.join("claude.exe"), "");
        assert_eq!(p.find(Client::ClaudeCode), Ok((exe, vec![])));
        assert_eq!(p.find(Client::Codex), Err(DeskError::NotInstalled("Codex")));
    }

    #[test]
    fn an_exe_is_found_through_the_command_file_of_npm() {
        let p = Place::new();
        let target = r"node_modules\@anthropic-ai\claude-code\bin\claude.exe";
        p.put(&p.npm.join("claude.cmd"), &to_exe(target));
        // npm puts two more files there. Neither is a program for Windows.
        p.put(&p.npm.join("claude"), "#!/bin/sh");
        p.put(&p.npm.join("claude.ps1"), "exit 1");
        assert_eq!(
            p.find(Client::ClaudeCode),
            Err(DeskError::ProgramGone("Claude Code"))
        );
        let exe = p.put(&p.npm.join(target), "");
        assert_eq!(p.find(Client::ClaudeCode), Ok((exe, vec![])));
    }

    #[test]
    fn a_script_is_found_through_the_command_file_of_npm() {
        let p = Place::new();
        let target = r"node_modules\@openai\codex\bin\codex.js";
        p.put(&p.npm.join("codex.cmd"), &to_script(target));
        assert_eq!(
            p.find(Client::Codex),
            Err(DeskError::NotInstalled("Node.js"))
        );
        let node = p.put(&p.node.join("node.exe"), "");
        assert_eq!(p.find(Client::Codex), Err(DeskError::ProgramGone("Codex")));
        let script = p.put(&p.npm.join(target), "");
        assert_eq!(
            p.find(Client::Codex),
            Ok((node, vec![script.clone().into()]))
        );
        // The one beside the command file wins, although PATH has the other one first.
        let beside = p.put(&p.npm.join("node.exe"), "");
        let path = std::env::join_paths([&p.node, &p.npm]).unwrap();
        let found = find(Client::Codex, &path).unwrap();
        assert_eq!(found.program, beside);
        assert_eq!(found.first_arguments, [script]);
    }

    #[test]
    fn codex_itself_is_found_behind_the_script_of_npm() {
        let p = Place::new();
        p.put(&p.node.join("node.exe"), "");
        let target = r"node_modules\@openai\codex\bin\codex.js";
        p.put(&p.npm.join("codex.cmd"), &to_script(target));
        p.put(&p.npm.join(target), "");
        let itself = || find(Client::Codex, &p.path()).unwrap().codex_itself();
        assert_eq!(itself(), Err(DeskError::ProgramGone("Codex")));

        let (package, kind) = CODEX_FOR_THIS;
        let root = p.npm.join(r"node_modules\@openai");
        // From the last place that is searched to the first: each wins over those before it.
        for place in [
            root.join("codex"),
            root.join(package),
            root.join(r"codex\node_modules\@openai").join(package),
        ] {
            let exe = place.join("vendor").join(kind).join(r"bin\codex.exe");
            p.put(&exe, "");
            assert_eq!(itself(), Ok(exe));
        }
    }

    #[test]
    fn a_codex_without_a_script_is_itself_and_claude_has_no_such_program() {
        let p = Place::new();
        let exe = p.put(&p.npm.join("codex.exe"), "");
        p.put(&p.npm.join("claude.exe"), "");
        let itself = |c| find(c, &p.path()).unwrap().codex_itself();
        assert_eq!(itself(Client::Codex), Ok(exe));
        assert_eq!(
            itself(Client::ClaudeCode),
            Err(DeskError::ProgramOfAnotherProfile)
        );
    }

    #[test]
    fn options_for_node_and_the_form_of_pnpm_are_understood() {
        let p = Place::new();
        let node = p.put(&p.node.join("node.exe"), "");
        let script = p.put(&p.npm.join(r"global\codex.js"), "");
        for (text, first) in [
            (
                "@SETLOCAL\n@IF EXIST \"%~dp0\\node.exe\" (\n  \"%~dp0\\node.exe\"  \"%~dp0\\global\\codex.js\" %*\n) ELSE (\n  @SET PATHEXT=%PATHEXT:;.JS;=;%\n  node  \"%~dp0\\global\\codex.js\" %*\n)\n",
                None,
            ),
            (
                "@node --no-warnings \"%~dp0global\\codex.js\" %*",
                Some("--no-warnings"),
            ),
        ] {
            p.put(&p.npm.join("codex.cmd"), text);
            let mut arguments: Vec<OsString> = first.into_iter().map(Into::into).collect();
            arguments.push(script.clone().into());
            assert_eq!(p.find(Client::Codex), Ok((node.clone(), arguments)));
        }
    }

    #[test]
    fn a_command_file_of_another_form_is_refused_and_not_guessed() {
        let p = Place::new();
        p.put(&p.node.join("node.exe"), "");
        p.put(&p.npm.join("x.js"), "");
        let long = format!("rem {}\n{}", "x".repeat(70_000), to_exe("claude.exe"));
        for text in [
            "",
            "echo hello",
            "\"%PROGRAMFILES%\\claude.exe\" %*",
            "\"%~dp0\\%VERSION%\\claude.exe\" %*",
            "node %OPTIONS% \"%~dp0\\x.js\" %*",
            "powershell -File \"%~dp0\\claude.ps1\" %*",
            "\"%_prog%\" \"%~dp0\\x.js\" %*",
            "python \"%~dp0\\x.js\" %*",
            "node x.js %*",
            "node %*",
            "\"%~dp0\\claude.exe %*",
            &long,
        ] {
            p.put(&p.npm.join("claude.cmd"), text);
            assert_eq!(
                p.find(Client::ClaudeCode),
                Err(DeskError::CommandFileNotUnderstood("Claude Code")),
                "{:?}",
                &text[..text.len().min(60)]
            );
        }
    }

    #[test]
    fn the_first_folder_decides_and_a_relative_one_is_not_searched() {
        let p = Place::new();
        p.put(&p.node.join("claude.exe"), "");
        let first = p.put(&p.npm.join("claude.exe"), "");
        assert_eq!(p.find(Client::ClaudeCode), Ok((first, vec![])));
        for path in ["", ".", r"bin;.\node_modules\.bin"] {
            assert_eq!(
                find(Client::ClaudeCode, OsStr::new(path)),
                Err(DeskError::NotInstalled("Claude Code"))
            );
        }
        // Also when the program is really there, seen from the current folder.
        let here = tempfile::tempdir_in(".").unwrap();
        fs::write(here.path().join("claude.exe"), "").unwrap();
        let relative = Path::new(here.path().file_name().unwrap());
        assert!(relative.join("claude.exe").exists());
        assert!(find(Client::ClaudeCode, relative.as_os_str()).is_err());

        // A folder with the name of a program is not one.
        let p = Place::new();
        fs::create_dir(p.npm.join("claude.exe")).unwrap();
        assert!(p.find(Client::ClaudeCode).is_err());
    }

    #[test]
    fn a_version_is_read_from_what_the_programs_say() {
        for (answer, version) in [
            ("2.1.280 (Claude Code)\n", Some(Version(2, 1, 280))),
            ("codex-cli 0.180.0\n", Some(Version(0, 180, 0))),
            ("codex-cli 0.181.0-alpha.3", Some(Version(0, 181, 0))),
            ("v1.2.3", Some(Version(1, 2, 3))),
            ("", None),
            ("error 1.2", None),
            ("1.2.3.4", None),
        ] {
            assert_eq!(Version::read(answer), version, "{answer:?}");
        }
    }

    #[test]
    fn only_an_older_version_gives_a_warning() {
        let warned = |c, v| warning(c, v).is_some();
        assert!(warned(Client::ClaudeCode, Version(2, 1, 279)));
        assert!(!warned(Client::ClaudeCode, Version(2, 1, 280)));
        assert!(!warned(Client::ClaudeCode, Version(2, 1, 358)));
        assert!(!warned(Client::ClaudeCode, Version(2, 2, 0)));
        assert!(warned(Client::Codex, Version(0, 130, 0)));
        assert!(!warned(Client::Codex, Version(0, 180, 0)));
        assert!(!warned(Client::Codex, Version(0, 181, 2)));
        assert!(!warned(Client::Codex, Version(1, 0, 0)));
    }
}
