//! What is in the folder of a project now: what a version takes, and what it leaves out and why.

use crate::{LARGE, Refused, Versions, win};
use desk_changes::{Git, Standing, Stop, Unseen};
use desk_keys_in_files::{Kind, in_env, kind};
use desk_parcel::names::{folded, made_again, plain};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, File, Metadata};
use std::io::{self, ErrorKind};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// Begin the names of the folders in which files wait to get their place, at the top of a project.
pub const STAGE: &str = ".desk-versions-";
const STAGES: [&str; 2] = [".desk-parcel-", STAGE];
/// A database in the middle of writing would be kept torn, and an older one beside a newer `-wal` is
/// damaged.
const DATABASES: [&str; 4] = [".db", ".sqlite", ".sqlite3", ".mdb"];
const BESIDE_THEM: [&str; 3] = ["-wal", "-shm", "-journal"];

/// Left out of a version: one file, or a folder with all that is in it. „Върни“ does not touch it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Left {
    pub path: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub folder: bool,
    pub why: Why,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Why {
    Key,
    Large,
    Database,
    /// Git is told not to see it.
    Ignored,
    /// Without Git: programs make it again.
    MadeAgain,
    /// A repository of its own inside the project, or the history of another program for versions.
    Repository,
    /// It leads elsewhere.
    Link,
    /// A folder of this program.
    Program,
    /// Windows or we could not write this name again.
    Name,
    /// It did not open, and he said that it may stay out.
    Unread,
    /// It came while the version was made.
    Late,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// In the project, with `/`.
    pub path: String,
    pub len: u64,
    /// As Windows counts it, for a comparison with itself only.
    pub time: u64,
}

impl Found {
    pub fn new(path: String, about: &Metadata) -> Self {
        Self { path, len: about.file_size(), time: about.last_write_time() }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Seen {
    pub files: Vec<Found>,
    /// Folders with nothing in them.
    pub empty: Vec<String>,
    pub left: Vec<Left>,
    /// Folders and files that did not open.
    pub unread: Vec<String>,
    /// `None`: Git does not keep this project.
    pub git: Option<Standing>,
}

/// Whether `path` is `folder` or lies in it. Both are folded.
pub fn within(path: &str, folder: &str) -> bool {
    path.strip_prefix(folder).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

pub fn is_database(name: &str) -> bool {
    let name = name.to_lowercase();
    let name = BESIDE_THEM.iter().find_map(|end| name.strip_suffix(end)).unwrap_or(&name);
    DATABASES.iter().any(|end| name.ends_with(end))
}

/// What this program must not keep, by the list of today.
pub fn is_key(path: &str) -> bool {
    matches!(kind(path), Some(Kind::Env | Kind::Login | Kind::Surely))
}

/// A folder in which a program for versions keeps them. It is never touched and not spoken about.
pub fn is_history(name: &str) -> bool {
    [".git", ".hg", ".svn"].iter().any(|one| name.eq_ignore_ascii_case(one))
}

pub fn is_repository(folder: &Path) -> bool {
    let has = |name: &str| folder.join(name).symlink_metadata().is_ok();
    [".git", ".hg", ".svn"].into_iter().any(has) || ["HEAD", "objects", "refs"].into_iter().all(has)
}

/// The place of a path of ours. `root` is canonical, so that it may be of any length.
pub fn place(root: &Path, path: &str) -> PathBuf {
    if path.is_empty() { root.into() } else { root.join(path.replace('/', "\\")) }
}

/// Opens a file for reading and does not stand in the way of anybody. One that does not lie in the project
/// any more, because a folder on the way became a link, is not there.
pub fn open(root: &Path, path: &str) -> io::Result<File> {
    let file = File::open(place(root, path))?;
    if win::lies(&file)?.starts_with(root) { Ok(file) } else { Err(ErrorKind::NotFound.into()) }
}

/// Git does not take the form for paths of any length as a folder to work in.
pub fn for_git(root: &Path) -> PathBuf {
    let root = root.to_string_lossy();
    let short = root.strip_prefix(r"\\?\").map(|rest| {
        rest.strip_prefix(r"UNC\").map_or_else(|| rest.to_owned(), |net| format!(r"\\{net}"))
    });
    short.unwrap_or_else(|| root.into_owned()).into()
}

/// Git says what is a part of the project. Without it all is but what programs make again.
struct Told {
    files: HashSet<String>,
    ignored: HashSet<String>,
}

impl Versions {
    pub(crate) fn root(&self, folder: &Path) -> Result<PathBuf, Refused> {
        let root = folder.canonicalize().map_err(|_| Refused::NoFolder)?;
        if !root.is_dir() {
            return Err(Refused::NoFolder);
        }
        let inside = self.never.iter().any(|never| root.starts_with(never));
        if inside { Err(Refused::OfTheProgram) } else { Ok(root) }
    }

    /// `None`: Git does not keep the project.
    pub(crate) fn standing(&self, root: &Path) -> Result<Option<Standing>, Refused> {
        match self.git.standing(&for_git(root), &Stop::default()) {
            Ok(standing) => Ok(Some(standing)),
            Err(Unseen::NoRepository | Unseen::NoGit) => Ok(None),
            Err(Unseen::Refused { why }) => Err(Refused::Git { why }),
            Err(Unseen::Stopped) => Err(Refused::Stopped),
        }
    }

    fn told(git: &Git, root: &Path, stop: &Stop) -> Result<Option<(Told, Standing)>, Refused> {
        let root = for_git(root);
        let listed = match git.listed(&root, stop) {
            Ok(Some(listed)) => listed,
            Ok(None) | Err(Unseen::NoRepository | Unseen::NoGit) => return Ok(None),
            Err(Unseen::Refused { why }) => return Err(Refused::Git { why }),
            Err(Unseen::Stopped) => return Err(Refused::Stopped),
        };
        let standing = match git.standing(&root, stop) {
            Ok(standing) => standing,
            Err(Unseen::Refused { why }) => return Err(Refused::Git { why }),
            Err(_) => return Err(Refused::Stopped),
        };
        let all = |list: Vec<String>| list.iter().map(|path| folded(path)).collect();
        Ok(Some((Told { files: all(listed.files), ignored: all(listed.ignored) }, standing)))
    }

    /// Nothing is opened but folders, and a link is not followed. `go` says whether to go on.
    pub(crate) fn seen(
        &self,
        root: &Path,
        stop: &Stop,
        go: &mut dyn FnMut() -> bool,
    ) -> Result<Seen, Refused> {
        self.seen_by(Some(&self.git), root, stop, go)
    }

    /// `git`: `None`, when it is not to be asked.
    pub(crate) fn seen_by(
        &self,
        git: Option<&Git>,
        root: &Path,
        stop: &Stop,
        go: &mut dyn FnMut() -> bool,
    ) -> Result<Seen, Refused> {
        let told = git.map(|git| Self::told(git, root, stop)).transpose()?.flatten();
        let (told, git) = told.unzip();
        let mut seen = Seen { git, ..Seen::default() };
        let mut names = HashSet::new();
        let mut wait = vec![String::new()];
        while let Some(folder) = wait.pop() {
            if !go() {
                return Err(Refused::Stopped);
            }
            let Ok(entries) = fs::read_dir(place(root, &folder)) else {
                seen.unread.push(folder);
                continue;
            };
            let mut nothing = true;
            for entry in entries {
                let entry = entry?;
                nothing = false;
                let name = entry.file_name();
                let path = |name: &str| {
                    if folder.is_empty() { name.to_owned() } else { format!("{folder}/{name}") }
                };
                // A link counts as neither.
                let (is, full) = (entry.file_type()?, entry.path());
                let mut leave = |path: String, why| {
                    seen.left.push(Left { path, folder: is.is_dir(), why });
                };
                let Some(name) = name.to_str() else {
                    leave(path(&name.to_string_lossy()), Why::Name);
                    continue;
                };
                let path = path(name);
                let known = folded(&path);
                if is_history(name) {
                    continue;
                } else if is.is_symlink() {
                    leave(path, Why::Link);
                } else if !plain(name) || !names.insert(known.clone()) {
                    leave(path, Why::Name);
                } else if is.is_dir() {
                    let ours = folder.is_empty() && STAGES.iter().any(|s| name.starts_with(s));
                    let ignored = |told: &Told| told.ignored.contains(&format!("{known}/"));
                    if ours || self.never.contains(&full) {
                        leave(path, Why::Program);
                    } else if is_repository(&full) {
                        leave(path, Why::Repository);
                    } else if in_env(&path) {
                        leave(path, Why::Key);
                    } else if told.as_ref().is_some_and(ignored) {
                        leave(path, Why::Ignored);
                    } else if told.is_none() && made_again(&full) {
                        leave(path, Why::MadeAgain);
                    } else {
                        wait.push(path);
                    }
                } else {
                    let found = Found::new(path, &entry.metadata()?);
                    let keeps = |told: &Told| told.files.contains(&known);
                    let why = if is_key(&found.path) {
                        Why::Key
                    } else if is_database(name) {
                        Why::Database
                    } else if told.as_ref().is_some_and(|told| told.ignored.contains(&known)) {
                        Why::Ignored
                    } else if !told.as_ref().is_none_or(keeps) {
                        Why::Late
                    } else if found.len > LARGE {
                        Why::Large
                    } else {
                        seen.files.push(found);
                        continue;
                    };
                    leave(found.path, why);
                }
            }
            if nothing && !folder.is_empty() {
                seen.empty.push(folder);
            }
        }
        seen.files.sort_by(|a, b| a.path.cmp(&b.path));
        seen.empty.sort();
        seen.left.sort();
        seen.unread.sort();
        Ok(seen)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_database_is_known_with_what_lies_beside_it() {
        for name in ["a.db", "A.SQLITE", "a.sqlite3-wal", "a.db-journal", "б.mdb", "a.sqlite-shm"]
        {
            assert!(is_database(name), "{name}");
        }
        for name in ["a.db.md", "db", "a-wal", "sqlite.rs", "a.sql"] {
            assert!(!is_database(name), "{name}");
        }
    }

    #[test]
    fn a_folder_holds_only_what_is_in_it() {
        assert!(within("а/б/в", "а/б") && within("а", "а"));
        assert!(!within("а/бв", "а/б") && !within("а", "а/б"));
    }
}
