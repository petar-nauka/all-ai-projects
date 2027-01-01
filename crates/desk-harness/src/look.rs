//! What is there now, before anything is written.

use crate::made::{About, Level, files, script};
use crate::{Fault, Why, git};
use desk_files::{FileError, Root};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Whose instructions a session reads. With one of them there, a new file beside it would not be
/// read, or would speak against it: Codex reads `AGENTS.override.md` in the place of `AGENTS.md`.
const INSTRUCTIONS: [&str; 4] =
    ["AGENTS.md", "AGENTS.override.md", "CLAUDE.md", ".claude/CLAUDE.md"];
/// These are read beside the new ones, or by another program. They stop nothing and are named.
const ALSO: [&str; 4] =
    ["CLAUDE.local.md", ".claude/rules", "GEMINI.md", ".github/copilot-instructions.md"];
/// Of the standard, which knows by it that a folder is set up.
const CONFIG: &str = "harness.json";
/// The one file that is more than a text: Claude Code runs a command by it.
pub(crate) const RUNS: &str = ".claude/settings.json";
/// Larger ones are not read here.
const LARGEST: u64 = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "is", rename_all = "kebab-case")]
pub enum Stands {
    /// The program can write the files.
    Free,
    /// It has these, and the program writes nothing.
    Instructions { files: Vec<&'static str> },
    /// The check would run this, and every file of the harness tells a session to run the check. So
    /// the program writes nothing.
    Foreign { by: Foreign },
    /// `level`: when it can be read. `grows`: the program can add what a higher level has more.
    SetUp { level: Option<Level>, grows: bool },
}

/// What the check would run that is not of the harness.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "is", rename_all = "kebab-case")]
pub enum Foreign {
    /// By its path in the project.
    File { path: String },
    /// The check starts Git, and by this line of its settings Git can start a program. Without a line
    /// the settings could not be read.
    Git { file: String, line: Option<String> },
}

impl Stands {
    pub(crate) fn takes(&self, level: Level) -> bool {
        match self {
            Self::Free => true,
            Self::Instructions { .. } | Self::Foreign { .. } => false,
            Self::SetUp { level: now, grows } => *grows && now.is_some_and(|now| now < level),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "is", rename_all = "kebab-case")]
pub enum There {
    New,
    /// It is there, and stays as it is.
    Kept,
    /// It cannot be written.
    Blocked {
        why: Why,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub path: &'static str,
    pub there: There,
    pub places: usize,
    /// A session of Claude Code runs a command by it.
    pub runs: bool,
    /// It is a `.gitignore` that is there and does not keep `.env` out of Git.
    pub lacks_env: bool,
    /// It is a new `.gitignore` in a folder that has files: some of them would no longer go into Git.
    pub filters: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Listed {
    pub stands: Stands,
    /// Nothing when nothing can be written.
    pub rows: Vec<Row>,
    /// Other instructions that are there.
    pub also: Vec<&'static str>,
}

pub(crate) fn is_instruction(path: &str) -> bool {
    INSTRUCTIONS.contains(&path)
}

pub(crate) fn base(root: &Root) -> Result<PathBuf, Fault> {
    root.whole_path(Path::new("")).map_err(|e| Fault::Folder { why: e.into() })
}

/// What a level would write in this folder, and what is there already.
pub fn look(root: &Root, level: Level, about: &About) -> Result<Listed, Fault> {
    let base = base(root)?;
    let stands = stands(&base)?;
    let (mut rows, mut also) = (vec![], vec![]);
    if stands.takes(level) {
        also.extend(ALSO.into_iter().filter(|path| base.join(path).symlink_metadata().is_ok()));
        let empty = is_empty(&base);
        for made in files(level, about) {
            let there = there(&base, made.path)
                .unwrap_or_else(|e| There::Blocked { why: FileError::from(e).into() });
            let lacks_env = made.path == ".gitignore"
                && there == There::Kept
                && small(&base.join(made.path)).is_some_and(|text| !git::keeps_env(&text));
            let filters = made.path == ".gitignore" && there == There::New && !empty;
            rows.push(Row {
                path: made.path,
                there,
                places: made.places,
                runs: made.path == RUNS,
                lacks_env,
                filters,
            });
        }
    }
    Ok(Listed { stands, rows, also })
}

/// But for the folder of Git. One that does not open has something.
fn is_empty(base: &Path) -> bool {
    base.read_dir()
        .is_ok_and(|mut all| all.all(|one| one.is_ok_and(|one| one.file_name() == ".git")))
}

/// What the check would start that is not byte for byte of the harness. Python looks for what a program
/// loads beside it first, so any program there counts, and a folder that is a package:
/// `checks/json.py` runs through a `check.py` that is ours. The check starts `git`, and Windows can
/// take that from the folder where a program stands.
fn foreign(base: &Path) -> Result<Option<Foreign>, Fault> {
    let fault = |e: io::Error| Fault::Folder { why: FileError::from(e).into() };
    if base.join("git.exe").symlink_metadata().is_ok() {
        return Ok(Some(Foreign::File { path: "git.exe".into() }));
    }
    let all = match fs::read_dir(base.join("checks")) {
        Ok(all) => Some(all),
        Err(e) if matches!(e.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => {
            None
        }
        Err(e) => return Err(fault(e)),
    };
    for one in all.into_iter().flatten() {
        let one = one.map_err(fault)?;
        let path = format!("checks/{}", one.file_name().to_string_lossy());
        let low = path.to_lowercase();
        let ours = || script(&low).is_some_and(|text| is_text(&one.path(), text));
        // A link counts as what it leads to.
        let loaded = if one.path().is_dir() {
            is_package(&one.path()).map_err(fault)?
        } else {
            low.rsplit_once('.').is_some_and(|(_, end)| end.starts_with("py"))
        };
        if loaded && !(one.file_type().map_err(fault)?.is_file() && ours()) {
            return Ok(Some(Foreign::File { path }));
        }
    }
    Ok(git::starts(base).map(|(file, line)| Foreign::Git { file, line }))
}

/// Without this file Python takes its own module, wherever the folder is.
fn is_package(folder: &Path) -> io::Result<bool> {
    for one in fs::read_dir(folder)? {
        if one?.file_name().to_string_lossy().to_lowercase().starts_with("__init__.") {
            return Ok(true);
        }
    }
    Ok(false)
}

fn is_text(file: &Path, text: &str) -> bool {
    file.metadata().is_ok_and(|about| about.len() == text.len() as u64)
        && fs::read(file).is_ok_and(|bytes| bytes == text.as_bytes())
}

pub(crate) fn stands(base: &Path) -> Result<Stands, Fault> {
    let is = |path: &str| match base.join(path).symlink_metadata() {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        // `.claude` is a file.
        Err(e) if e.kind() == io::ErrorKind::NotADirectory => Ok(false),
        Err(e) => Err(Fault::Folder { why: FileError::from(e).into() }),
    };
    let mut files = vec![];
    for path in INSTRUCTIONS {
        if is(path)? {
            files.push(path);
        }
    }
    let stands = match (is(CONFIG)?, files.is_empty()) {
        (true, _) => set_up(base, &files),
        (false, true) => Stands::Free,
        (false, false) => Stands::Instructions { files },
    };
    // A project that is set up may have checks of its own. With the command there already, a larger
    // level changes nothing of what is run.
    let adds = match stands {
        Stands::Free => true,
        Stands::SetUp { grows, .. } => grows && !is(RUNS)?,
        _ => false,
    };
    Ok(match adds.then(|| foreign(base)).transpose()?.flatten() {
        Some(by) => Stands::Foreign { by },
        None => stands,
    })
}

/// The program adds only to what is as it makes it itself: the same standard, the same names.
fn set_up(base: &Path, files: &[&str]) -> Stands {
    #[derive(Deserialize)]
    struct Config {
        standard: String,
        level: u8,
        entry: String,
        now: String,
        log: String,
    }
    let read =
        small(&base.join(CONFIG)).and_then(|text| serde_json::from_str::<Config>(&text).ok());
    let Some(config) = read else { return Stands::SetUp { level: None, grows: false } };
    let same = config.standard == "0.4"
        && (config.entry.as_str(), config.now.as_str(), config.log.as_str())
            == ("AGENTS.md", "NOW.md", "LOG.md")
        && files.contains(&"AGENTS.md");
    let level = Level::try_from(config.level).ok();
    Stands::SetUp { level, grows: same && level.is_some_and(|level| level < Level::Large) }
}

fn small(file: &Path) -> Option<String> {
    let about = file.metadata().ok()?;
    let text =
        (about.is_file() && about.len() <= LARGEST).then(|| fs::read_to_string(file).ok())??;
    Some(text.trim_start_matches('\u{feff}').to_string())
}

/// No link is passed on the way, also not one that stays in the project.
pub(crate) fn there(base: &Path, path: &str) -> io::Result<There> {
    let mut at = base.to_path_buf();
    let mut names = path.split('/').peekable();
    while let Some(name) = names.next() {
        at.push(name);
        let about = match at.symlink_metadata() {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(There::New),
            about => about?,
        };
        if names.peek().is_none() {
            break;
        }
        if about.is_symlink() {
            return Ok(There::Blocked { why: Why::Link });
        }
        if !about.is_dir() {
            return Ok(There::Blocked { why: Why::NoFolder });
        }
    }
    Ok(There::Kept)
}
