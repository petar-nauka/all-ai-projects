//! The search of OpenCode without the lines of files that hold keys. Its own question for a search names
//! only the words that are looked for, so no setting can leave a file out; what it starts is the first
//! `rg.exe` in `PATH`. A small program of ours stands there: it starts the ripgrep that OpenCode carries
//! and lets through only the lines of files that OpenCode may read without a question.
//! What was seen on 2.6.7: `work/2027-01-01-fewer-questions/trial.md`.

use crate::error::Error;
use crate::names::is_open;
use crate::win;
use serde_json::Value;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// How the program of ours is told where the real one is, and which folder is the project.
pub const VARIABLES: [&str; 2] = ["DESK_SEARCH_WITH", "DESK_SEARCH_IN"];
/// The others may read and start the file while it is open here, and not write, rename or remove it.
const SHARE_READ: u32 = 1;

/// Where ripgrep 16.0.0 lies in `opencode.exe` 2.6.7 for x64, both kinds of it. They change with
/// `CHECKED_VERSION`.
const AT: u64 = 252_171_212;
const LENGTH: usize = 4_090_248;
const SHA_256: &str = "c9521cf41b3138691e83e7f6a0213565d25ad85a479715a34714ed66e107197d";
const OURS: &str = "rg.exe";
const REAL: &str = "ripgrep.exe";

/// Both programs in a folder of their own, held open so that nobody puts another one in their place.
#[derive(Debug)]
pub struct Search {
    folder: PathBuf,
    _held: [File; 2],
}

impl Search {
    /// Puts `ours` in this folder, which is new, and beside it the real one out of `opencode.exe`. The
    /// caller closes the folder: what would be loaded from there cannot be put beside them either.
    pub fn put(folder: PathBuf, ours: &Path, opencode: &Path) -> Result<Self, Error> {
        // A `;` would part it in two places in `PATH`.
        if folder.to_string_lossy().contains([';', '"']) {
            return Err(Error::NotThere(folder));
        }
        let mut real = vec![0; LENGTH];
        let mut from = File::open(opencode)?;
        from.seek(SeekFrom::Start(AT))?;
        from.read_exact(&mut real)?;
        let ours = fs::read(ours)?;
        let hold = |name: &str, what: &[u8]| {
            let path = folder.join(name);
            let mut new = OpenOptions::new().write(true).create_new(true).open(&path)?;
            new.write_all(what)?;
            drop(new);
            let mut file = OpenOptions::new().read(true).share_mode(SHARE_READ).open(&path)?;
            // Read again by the handle that stays: between the two somebody could have been here.
            let mut now = Vec::with_capacity(what.len());
            file.read_to_end(&mut now)?;
            if now == what { Ok(file) } else { Err(Error::Form("search")) }
        };
        if win::sha_256(&real).as_deref() != Some(SHA_256) {
            return Err(Error::Form("search"));
        }
        let held = [hold(OURS, &ours)?, hold(REAL, &real)?];
        Ok(Self { folder, _held: held })
    }

    /// Puts ours before every other program in `PATH`.
    pub fn goes_first(&self, variables: &mut Vec<(OsString, OsString)>, project: &Path) {
        let mut path = self.folder.clone().into_os_string();
        let is_path = |name: &OsStr| name.eq_ignore_ascii_case("PATH");
        if let Some((_, old)) = variables.iter().find(|(name, _)| is_path(name)) {
            path.push(";");
            path.push(old);
        }
        variables.retain(|(name, _)| !is_path(name));
        variables.push(("PATH".into(), path));
        variables.push((VARIABLES[0].into(), self.folder.join(REAL).into()));
        variables.push((VARIABLES[1].into(), project.into()));
    }
}

/// What OpenCode asks of it. Any other way is not known here, and is not passed on.
#[derive(Debug, PartialEq, Eq)]
enum Asked<'a> {
    /// The words of the files. What is searched: a folder by `.`, or one file.
    Lines(&'a OsStr),
    /// The names of the files alone.
    Names,
}

fn asked(given: &[OsString]) -> Option<Asked<'_>> {
    let text: Vec<_> = given.iter().map(|one| one.to_str().unwrap_or("?")).collect();
    let is_known = |known: &[&str], all: &[&str]| {
        all.iter().all(|one| known.contains(one) || one.starts_with("--glob="))
    };
    match &text[..] {
        ["--no-config", "--json", how @ .., "--", _, _]
            if is_known(
                &["--hidden", "--no-messages", "--fixed-strings", "--ignore-case"],
                how,
            ) =>
        {
            given.last().map(|target| Asked::Lines(target))
        }
        ["--no-config", "--files", how @ .., "."] if is_known(&["--hidden", "--follow"], how) => {
            Some(Asked::Names)
        }
        _ => None,
    }
}

/// Whether the lines of this file may be seen: by the name it was found with, and by its real one, so
/// that a link and a short name do not help. A hard link is not seen: it is a file like any other. `project` is a real path, and
/// so is `within`, in which the real file has to lie: ripgrep follows no links by itself.
fn may_be_seen(file: &Path, project: &Path, within: Option<&Path>) -> bool {
    let inside =
        |path: &Path| path.strip_prefix(project).unwrap_or(path).to_string_lossy().into_owned();
    is_open(&inside(file))
        && file.canonicalize().is_ok_and(|real| {
            is_open(&inside(&real)) && within.is_none_or(|within| real.starts_with(within))
        })
}

const NOT_KNOWN: &str =
    "This rg searches only for the grep and glob tools of OpenCode. Use those tools.";
const NOT_READY: &str = "The search is not ready, so nothing was searched.";
const NOT_THIS: &str = "This file is not searched here: files that usually hold keys are left out, whatever is looked for.";

/// The small program. What it says depends never on what stands in a file that is left out: a model could
/// otherwise guess a key sign by sign.
pub fn run(given: &[OsString]) -> i32 {
    match search(given) {
        Ok(code) => code,
        Err(why) => {
            eprintln!("{why}");
            // OpenCode gives the words of this number to the model as they are.
            3
        }
    }
}

fn search(given: &[OsString]) -> Result<i32, &'static str> {
    let asked = asked(given).ok_or(NOT_KNOWN)?;
    let [with, project] = VARIABLES.map(|name| std::env::var_os(name).map(PathBuf::from));
    let with = with.filter(|with| with.is_absolute()).ok_or(NOT_READY)?;
    let project = project.and_then(|path| path.canonicalize().ok()).ok_or(NOT_READY)?;
    let here = std::env::current_dir().and_then(|here| here.canonicalize());
    let here = here.map_err(|_| NOT_READY)?;
    let (lines, within) = match asked {
        Asked::Names => (false, None),
        Asked::Lines(target) if target == "." => (true, Some(&*here)),
        Asked::Lines(target) if may_be_seen(&here.join(target), &project, None) => (true, None),
        Asked::Lines(_) => return Err(NOT_THIS),
    };
    let mut command = Command::new(with);
    command.args(given).stdin(Stdio::null());
    if lines {
        command.stdout(Stdio::piped());
    }
    // In a group: when OpenCode has enough and ends this program, the real one ends too.
    let (mut child, group) = win::start(&mut command).map_err(|_| NOT_READY)?;
    let Some(answer) = child.stdout.take() else {
        return Ok(child.wait().ok().and_then(|ended| ended.code()).unwrap_or(3));
    };
    let mut seen = (String::new(), false);
    let may = |path: &str| {
        if seen.0 != path {
            seen = (path.into(), may_be_seen(&here.join(path), &project, within));
        }
        seen.1
    };
    let passed = pass(BufReader::new(answer), std::io::stdout().lock(), may);
    if passed.is_err() {
        // Nobody reads any more.
        group.end();
    }
    let code = child.wait().ok().and_then(|ended| ended.code()).unwrap_or(3);
    // Found only in what is left out is not found.
    Ok(if code == 0 && passed == Ok(false) { 1 } else { code })
}

/// Lets through the lines of files that may be seen, each as it came, and says whether there was one.
/// What is not understood is left out, and so is all that ripgrep says beside the lines: it counts.
fn pass(
    from: impl BufRead,
    mut to: impl Write,
    mut may: impl FnMut(&str) -> bool,
) -> Result<bool, ()> {
    let mut any = false;
    for line in from.split(b'\n') {
        let mut line = line.map_err(drop)?;
        let Ok(said) = serde_json::from_slice::<Value>(&line) else { continue };
        // A name that is not text comes in another form, and cannot be judged.
        let path = said["data"]["path"]["text"].as_str().filter(|_| said["type"] == "match");
        if path.is_some_and(&mut may) {
            line.push(b'\n');
            to.write_all(&line).map_err(drop)?;
            any = true;
        }
    }
    to.flush().map_err(drop)?;
    Ok(any)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn given(all: &[&str]) -> Vec<OsString> {
        all.iter().map(OsString::from).collect()
    }

    #[test]
    fn only_what_opencode_asks_is_known() {
        let whole = [
            "--no-config",
            "--json",
            "--hidden",
            "--no-messages",
            "--glob=*.ts",
            "--glob=!**/.git/**",
        ];
        let with = |more: &[&str]| given(&[&whole[..], more].concat());
        assert!(matches!(asked(&with(&["--", "^KEY=a", "."])), Some(Asked::Lines(_))));
        // What is looked for can look like an option.
        assert!(matches!(asked(&with(&["--", "--count", "."])), Some(Asked::Lines(_))));
        for more in [
            "--count",
            "--count-matches",
            "--stats",
            "--files-with-matches",
            "-l",
            "--quiet",
            "-q",
            "--debug",
            "--pre=x",
            "--follow",
            "-f.env",
            "--",
        ] {
            assert_eq!(asked(&with(&[more, "--", "^KEY=a", "."])), None, "{more}");
        }
        for all in [
            &["KEY", ".env"][..],
            &[],
            &["--version"],
            &["--files"],
            &["--no-config", "--files", "--hidden", "--", "."],
        ] {
            assert_eq!(asked(&given(all)), None, "{all:?}");
        }
        assert_eq!(
            asked(&given(&["--no-config", "--files", "--hidden", "--glob=**/*", "."])),
            Some(Asked::Names)
        );
    }

    #[test]
    fn only_lines_of_files_that_may_be_seen_pass_and_nothing_else_is_said() {
        let line = |path: &str| {
            format!(
                r#"{{"type":"match","data":{{"path":{{"text":"{path}"}},"lines":{{"text":"KEY=a"}}}}}}"#
            ) + "\n"
        };
        let more = r#"{"type":"begin","data":{"path":{"text":"a.txt"}}}
{"type":"summary","data":{"stats":{"matches":7}}}
{"type":"match","data":{"path":{"bytes":"LmVudg=="},"lines":{"text":"KEY=a"}}}
{"type":"match","data":{"path":{"text":"a.txt"}
KEY=a
"#;
        let out = |from: &str| {
            let mut to = vec![];
            let any = pass(from.as_bytes(), &mut to, is_open).unwrap();
            (any, String::from_utf8(to).unwrap())
        };
        assert_eq!(
            out(&[&line(".env"), more, &line("a.pem"), &line("in/a.txt")].concat()),
            (true, line("in/a.txt"))
        );
        assert_eq!(out(&[&line(".env"), more].concat()), (false, String::new()));
    }

    #[test]
    fn a_file_is_judged_by_its_real_name_too() {
        let home = tempfile::tempdir().unwrap();
        // A folder with a name of keys above the project does not shut all of it.
        let project = home.path().join("credentials-app");
        fs::create_dir_all(project.join(".aws")).unwrap();
        fs::write(project.join(".aws").join("plain.txt"), "x").unwrap();
        fs::write(project.join("a.txt"), "x").unwrap();
        let link = project.join("link");
        let made = Command::new(r"C:\Windows\System32\cmd.exe")
            .args(["/d", "/c", "mklink", "/J"])
            .args([&link, &project.join(".aws")])
            .output();
        assert!(made.unwrap().status.success());
        let project = project.canonicalize().unwrap();
        let may = |path: &str, within| may_be_seen(&project.join(path), &project, within);
        assert!(may("a.txt", None) && may("a.txt", Some(&*project)));
        assert!(!may("link/plain.txt", None) && !may("gone.txt", None));
        assert!(!may("a.txt", Some(&*project.join("in"))));
    }
}
