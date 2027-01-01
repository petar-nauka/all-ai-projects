//! The history of a project, as Git keeps it in its folder `.git`. Only a fixed list of it
//! travels: the records and where the branches stand. What starts a program stays out, and so
//! does what belongs to one folder of one computer.

use crate::config;
use crate::form::Why;
use crate::look::{Found, frame};
use crate::names::folded;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

pub const FOLDER: &str = ".git";
const FILES: [&str; 8] = [
    "HEAD",
    "ORIG_HEAD",
    "COMMIT_EDITMSG",
    "config",
    "description",
    "index",
    "packed-refs",
    "shallow",
];
const FOLDERS: [&str; 6] = ["objects", "refs", "logs", "info", "lfs", "reftable"];
/// While one of these is there, Git is in the middle of joining two histories.
const HALFWAY: [&str; 7] = [
    "MERGE_HEAD",
    "CHERRY_PICK_HEAD",
    "REVERT_HEAD",
    "BISECT_LOG",
    "rebase-merge",
    "rebase-apply",
    "sequencer",
];
/// Nothing is lost without them, so nothing is said.
const UNSAID: [&str; 6] =
    ["FETCH_HEAD", "branches", "gc.log", "gc.pid", "gitk.cache", "fsmonitor--daemon"];
/// They lead to another folder, without which the history is not whole.
const BORROWED: [&str; 2] = ["objects/info/alternates", "objects/info/http-alternates"];

/// What of a repository travels, with paths from its folder `.git`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Repo {
    pub files: Vec<Found>,
    pub empty: Vec<String>,
    pub left_out: Vec<(String, Why)>,
    /// Git writes in it now, or was cut while it did.
    pub locked: bool,
}

impl Repo {
    /// All of it as one, by the path of its folder in the project.
    pub fn found(&self, path: &str) -> Found {
        let mut all = Found { path: path.into(), len: 0, many: 0, frame: 0, time: 0 };
        for file in &self.files {
            all.len += file.len;
            all.many += file.many;
            all.frame += file.frame + 3 * path.len() as u64;
        }
        all.frame += self.empty.iter().map(|e| frame(path.len() + e.len(), 0)).sum::<u64>();
        all
    }
}

/// Whether a path from the folder `.git` is in the list.
pub fn travels(path: &str) -> bool {
    match path.split_once('/') {
        Some((first, _)) => FOLDERS.contains(&first) && !BORROWED.contains(&path),
        None => {
            FILES.contains(&path) || FOLDERS.contains(&path) || path.starts_with("sharedindex.")
        }
    }
}

/// Nothing when the history is not whole here.
pub fn look(git: &Path) -> io::Result<Option<Repo>> {
    let mut repo = Repo::default();
    let there = |name: &str| git.join(name).try_exists();
    let whole = there("HEAD")? && git.join("objects").is_dir();
    for name in HALFWAY.iter().chain(&BORROWED) {
        if there(name)? {
            return Ok(None);
        }
    }
    if !whole {
        return Ok(None);
    }
    let mut wait = vec![String::new()];
    while let Some(folder) = wait.pop() {
        let mut nothing = true;
        for entry in fs::read_dir(git.join(&folder))? {
            let entry = entry?;
            nothing = false;
            let name = entry.file_name().into_string().map_err(|_| ErrorKind::InvalidFilename)?;
            let path = if folder.is_empty() { name } else { format!("{folder}/{name}") };
            let kind = entry.file_type()?;
            if path.ends_with(".lock") {
                repo.locked = true;
            } else if kind.is_symlink() {
                return Ok(None);
            } else if !travels(&path) {
                if let Some(why) = why_not(&path, &entry.path())? {
                    repo.left_out.push((path, why));
                }
            } else if kind.is_dir() {
                wait.push(path);
            } else if !path.contains("/tmp_") {
                repo.files.push(Found::file(path, &entry.metadata()?));
            }
        }
        if nothing {
            repo.empty.push(folder);
        }
    }
    repo.files.sort_by(|a, b| a.path.cmp(&b.path));
    repo.empty.sort();
    let text = fs::read_to_string(git.join("config"));
    if let Some(settings) = text.ok().and_then(|text| config::read(&text)) {
        let (_, left) = config::travels(&settings);
        let said = |name: String| (format!("config: {name}"), Why::GitProgram);
        repo.left_out.extend(left.into_iter().map(said));
    }
    Ok(Some(repo))
}

fn why_not(path: &str, full: &Path) -> io::Result<Option<Why>> {
    if path != "hooks" {
        return Ok((!UNSAID.contains(&path)).then_some(Why::GitPart));
    }
    let mut own = false;
    for hook in fs::read_dir(full)? {
        own |= !hook?.file_name().to_string_lossy().ends_with(".sample");
    }
    Ok(own.then_some(Why::GitProgram))
}

/// Whether the bytes of this file are changed on the way, so that no login is in them.
pub fn is_changed(path: &str) -> bool {
    path == "config" || path.starts_with("logs/")
}

/// Those bytes. Nothing when the settings are not in the form of Git.
pub fn goes_out(path: &str, bytes: &[u8]) -> Option<Vec<u8>> {
    if path != "config" {
        return Some(without_logins(bytes));
    }
    let (settings, _) = config::travels(&config::read(std::str::from_utf8(bytes).ok()?)?);
    Some(config::write(&settings).into_bytes())
}

/// Cuts the name and the password from each address in the notes of what Git did.
fn without_logins(bytes: &[u8]) -> Vec<u8> {
    let mut all = Vec::with_capacity(bytes.len());
    let mut rest = bytes;
    while let Some(at) = rest.windows(3).position(|w| w == b"://") {
        let (before, after) = rest.split_at(at + 3);
        all.extend(before);
        let end = after.iter().position(|b| b.is_ascii_whitespace() || *b == b'/');
        let place = &after[..end.unwrap_or(after.len())];
        rest = &after[place.iter().rposition(|b| *b == b'@').map_or(0, |at| at + 1)..];
    }
    all.extend(rest);
    all
}

/// How the history stands: where each branch and tag is, and what is put aside. Two folders with
/// the same have the same history, however Git has packed it. What was only fetched does not
/// count, because it can be fetched again.
pub fn stands(git: &Path) -> io::Result<String> {
    let mut all = BTreeMap::new();
    let there = |read: io::Result<Vec<u8>>| match read {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(vec![]),
        read => read,
    };
    let text = |path: &str| {
        there(fs::read(git.join(path))).map(|b| String::from_utf8_lossy(&b).trim().to_string())
    };
    for line in text("packed-refs")?.lines() {
        if let Some((record, name)) = line.split_once(' ').filter(|(r, _)| !r.starts_with('#')) {
            all.insert(name.to_string(), record.to_string());
        }
    }
    let mut wait: Vec<String> = ["refs", "reftable"].map(String::from).into();
    while let Some(folder) = wait.pop() {
        let entries = match fs::read_dir(git.join(&folder)) {
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            entries => entries?,
        };
        for entry in entries {
            let entry = entry?;
            let path = format!("{folder}/{}", entry.file_name().to_string_lossy());
            if entry.file_type()?.is_dir() {
                wait.push(path);
            } else if !path.ends_with(".lock") {
                all.insert(path.clone(), text(&path)?);
            }
        }
    }
    all.retain(|name, _| !name.starts_with("refs/remotes/"));
    for path in ["HEAD", "shallow", "logs/refs/stash"] {
        let bytes = without_logins(&there(fs::read(git.join(path)))?);
        all.insert(format!("{path}:"), String::from_utf8_lossy(&bytes).trim().to_string());
    }
    let mut sum = Sha256::new();
    for (name, value) in all {
        sum.update(format!("{name}\0{value}\0"));
    }
    Ok(crate::hex(&sum.finalize()))
}

/// The sum of the list of its files, with their lengths: one that is missing or cut is found out.
/// Nothing when it is no whole history.
pub fn whole(git: &Path) -> io::Result<Option<String>> {
    let list = |repo: Repo| {
        let mut sum = Sha256::new();
        repo.files.iter().for_each(|f| sum.update(format!("{}\0{}\0", f.path, f.len)));
        crate::hex(&sum.finalize())
    };
    Ok(look(git)?.map(list))
}

/// Splits a path in the project at the folder of a repository: that folder, and the way in it.
pub fn split(path: &str) -> Option<(&str, &str)> {
    let mut at = 0;
    for name in path.split('/') {
        let end = at + name.len();
        if folded(name) == folded(FOLDER) {
            return Some((&path[..end], path.get(end + 1..).unwrap_or_default()));
        }
        at = end + 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_login_is_cut_from_the_notes() {
        let line = "a b Проба <a@b.example> 1 +0200\tclone: from https://maria:x@y@host/a.git\n";
        let cut = "a b Проба <a@b.example> 1 +0200\tclone: from https://host/a.git\n";
        assert_eq!(without_logins(line.as_bytes()), cut.as_bytes());
        assert_eq!(without_logins(cut.as_bytes()), cut.as_bytes());
        assert_eq!(without_logins(b"https://a:b@"), b"https://");
    }

    #[test]
    fn a_path_is_split_at_the_first_repository() {
        assert_eq!(split(".git/HEAD"), Some((".git", "HEAD")));
        assert_eq!(split("lib/x/.GIT/refs/.git/a"), Some(("lib/x/.GIT", "refs/.git/a")));
        assert_eq!(split("lib/.gitignore"), None);
        assert_eq!(split(".git"), Some((".git", "")));
    }

    #[test]
    fn the_same_history_stands_the_same_however_it_is_packed() {
        let t = tempfile::tempdir().unwrap();
        let put = |path: &str, text: &str| {
            let path = t.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        put("HEAD", "ref: refs/heads/a\n");
        put("refs/heads/a", "11\n");
        put("refs/tags/б", "22\n");
        let loose = stands(t.path()).unwrap();
        fs::remove_dir_all(t.path().join("refs")).unwrap();
        put("packed-refs", "# pack-refs with: peeled\n11 refs/heads/a\n22 refs/tags/б\n^33\n");
        assert_eq!(stands(t.path()).unwrap(), loose);
        put("refs/remotes/origin/a", "44\n");
        put("index", "x");
        assert_eq!(stands(t.path()).unwrap(), loose, "what was fetched does not count");
        put("refs/heads/a", "55\n");
        let moved = stands(t.path()).unwrap();
        assert_ne!(moved, loose);
        put("logs/refs/stash", "нещо");
        assert_ne!(stands(t.path()).unwrap(), moved);
    }
}
