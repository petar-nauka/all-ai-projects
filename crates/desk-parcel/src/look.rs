//! What is in the folder of a project, before anything is taken.

use crate::form::{LeftOut, Why};
use crate::{Go, Parcels, Refused, STAGE, Step, git, names};
use std::collections::{BTreeMap, HashSet};
use std::fs::{self, Metadata};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// In the project, with `/` between the names.
    pub path: String,
    /// Of a folder: all that is in it.
    pub len: u64,
    /// How many files it is: one, or all that are in the folder.
    pub many: u64,
    /// What the file gets for it besides its bytes, at most.
    pub frame: u64,
    /// When it was changed last, in milliseconds since 1970. Of a folder: 0.
    pub time: u64,
}

impl Found {
    pub fn file(path: String, about: &Metadata) -> Self {
        let len = about.len();
        Self { frame: frame(path.len(), len), path, len, many: 1, time: time_of(about) }
    }
}

/// What a part of the file gets besides its bytes, at most: its two headers and its line in the
/// sums, each with its name, and what bytes that do not pack become longer. When it stays out it is
/// named among what is left out, which is less.
pub fn frame(name: usize, len: u64) -> u64 {
    320 + 3 * name as u64 + len / 1000
}

#[derive(Debug, Clone, Default)]
pub struct Count {
    pub files: Vec<Found>,
    /// The folders with nothing in them.
    pub empty: Vec<String>,
    /// The folders that programs make again.
    pub again: Vec<Found>,
    pub keys: Vec<Found>,
    /// The histories of Git, each a folder `.git`.
    pub git: Vec<Found>,
    pub left_out: Vec<LeftOut>,
}

/// What of the files goes. As it is by itself: no history, no key and nothing that is made again.
#[derive(Debug, Clone, Default)]
pub struct Choice {
    pub git: bool,
    /// The paths of the keys that he ticked.
    pub keys: Vec<String>,
    /// The folders that are taken although programs make them again.
    pub again: Vec<String>,
    /// The folders whose tick he took off.
    pub without: Vec<String>,
}

pub fn time_of(about: &Metadata) -> u64 {
    let time = about.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok());
    time.map_or(0, |t| t.as_millis() as u64)
}

/// Whether `path` is `folder` or lies in it, as Windows compares names.
pub fn within(path: &str, folder: &str) -> bool {
    let (path, folder) = (names::folded(path), names::folded(folder));
    path.strip_prefix(&folder).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

impl Count {
    fn leave(&mut self, path: impl Into<String>, why: Why) {
        self.left_out.push(LeftOut { path: path.into(), why });
    }

    /// The folders at the top with the most bytes, and the files that lie there.
    pub fn heavy(&self, most: usize) -> Vec<Found> {
        let mut all = BTreeMap::new();
        for file in &self.files {
            let top = file.path.split('/').next().unwrap_or_default();
            let nothing = || Found { path: top.into(), len: 0, many: 0, frame: 0, time: 0 };
            let of_top = all.entry(top).or_insert_with(nothing);
            of_top.len += file.len;
            of_top.many += file.many;
            of_top.frame += file.frame;
        }
        let mut all: Vec<_> = all.into_values().filter(|f| f.len > 0).collect();
        all.sort_by_key(|f| std::cmp::Reverse(f.len));
        all.truncate(most);
        all
    }

    /// What goes with this choice, and with it what stays out and why. A folder that is taken
    /// although programs make it again is one among the files, when it was only counted.
    pub fn chosen(mut self, choice: &Choice) -> Self {
        let off = |path: &str| choice.without.iter().any(|folder| within(path, folder));
        self.files.retain(|f| !off(&f.path));
        self.empty.retain(|f| !off(f));
        for folder in &choice.without {
            self.leave(folder, Why::NotChosen);
        }
        for folder in std::mem::take(&mut self.again) {
            if choice.again.contains(&folder.path) && !off(&folder.path) {
                self.files.push(folder);
            } else {
                self.leave(folder.path, Why::MadeAgain);
            }
        }
        for key in std::mem::take(&mut self.keys) {
            if choice.keys.contains(&key.path) && !off(&key.path) {
                self.files.push(key);
            } else {
                self.leave(key.path, Why::Key);
            }
        }
        for repo in std::mem::take(&mut self.git) {
            if choice.git && !off(&repo.path) {
                self.git.push(repo);
            } else {
                self.leave(repo.path, Why::NotChosen);
            }
        }
        self.left_out.sort();
        self.left_out.dedup();
        self
    }
}

impl Parcels {
    /// What is in the folder: nothing is opened, and links are not followed. How long it takes is
    /// not known before the end, so `all` stays 0.
    pub fn count(&self, folder: &Path, go: Go) -> Result<Count, Refused> {
        walk(folder, &[], go)
    }
}

/// `again`: these folders are taken with all that is in them.
pub fn walk(folder: &Path, again: &[String], go: Go) -> Result<Count, Refused> {
    let root = folder.canonicalize().map_err(|_| Refused::NoFolder)?;
    if !root.is_dir() {
        return Err(Refused::NoFolder);
    }
    let mut count = Count::default();
    let mut seen = HashSet::new();
    let mut wait = vec![String::new()];
    let mut done = 0;
    while let Some(folder) = wait.pop() {
        done += 1;
        if !go(Step { done, all: 0 }) {
            return Err(Refused::Stopped);
        }
        let Ok(entries) = fs::read_dir(root.join(&folder)) else {
            count.leave(folder, Why::Unread);
            continue;
        };
        let mut nothing = true;
        for entry in entries {
            let entry = entry?;
            let Ok(name) = entry.file_name().into_string() else {
                count.leave(entry.file_name().to_string_lossy(), Why::Name);
                continue;
            };
            if folder.is_empty() && name.starts_with(STAGE) {
                continue;
            }
            nothing = false;
            let path = if folder.is_empty() { name } else { format!("{folder}/{name}") };
            let (kind, full) = (entry.file_type()?, entry.path());
            let all = again.iter().any(|folder| within(&path, folder));
            if kind.is_symlink() {
                count.leave(path, Why::Link);
            } else if git::split(&path).is_some() {
                repository(&mut count, path, &full, kind.is_dir());
            } else if !names::plain(&path) || !seen.insert(names::folded(&path)) {
                count.leave(path, Why::Name);
            } else if kind.is_dir() && !all && names::made_again(&full) {
                count.again.push(size(path, full));
            } else if kind.is_dir() {
                wait.push(path);
            } else if names::login(&path) {
                count.leave(path, Why::Login);
            } else {
                let found = Found::file(path, &entry.metadata()?);
                let key = names::key(&found.path);
                if key { count.keys.push(found) } else { count.files.push(found) }
            }
        }
        if nothing && !folder.is_empty() {
            count.empty.push(folder);
        }
    }
    for list in [&mut count.files, &mut count.keys, &mut count.again, &mut count.git] {
        list.sort_by(|a, b| a.path.cmp(&b.path));
    }
    count.empty.sort();
    count.left_out.sort();
    Ok(count)
}

fn repository(count: &mut Count, path: String, full: &Path, folder: bool) {
    if !folder {
        // The working copy of a repository that lies elsewhere.
        return count.leave(path, Why::GitPart);
    }
    match git::look(full) {
        Ok(Some(repo)) => {
            let all = repo.found(&path);
            for (part, why) in repo.left_out {
                count.leave(format!("{path}/{part}"), why);
            }
            count.git.push(all);
        }
        Ok(None) => count.leave(path, Why::GitNotWhole),
        Err(_) => count.leave(path, Why::Unread),
    }
}

/// All bytes below, and how many files hold them. What does not open counts as nothing. `path` is
/// that of the folder in the project.
fn size(path: String, folder: PathBuf) -> Found {
    let mut wait = vec![(path.len(), folder)];
    let mut all = Found { path, len: 0, many: 0, frame: 0, time: 0 };
    while let Some((name, folder)) = wait.pop() {
        // One with nothing in it is a part too, and a link is named among what is left out.
        all.frame += frame(name, 0);
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let name = name + 1 + entry.file_name().to_string_lossy().len();
            match entry.file_type() {
                Ok(kind) if kind.is_symlink() => all.frame += frame(name, 0),
                Ok(kind) if kind.is_dir() => wait.push((name, entry.path())),
                _ => {
                    let len = entry.metadata().map_or(0, |about| about.len());
                    all.len += len;
                    all.many += 1;
                    all.frame += frame(name, len);
                }
            }
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::Part;
    use crate::zip::{Limits, Writer};
    use std::io::Cursor;

    /// In the wide form of ZIP, with bytes that do not pack and with the longest numbers.
    #[test]
    fn no_part_takes_more_than_its_frame() {
        let mut seed = 1_u32;
        let next = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 24) as u8
        };
        let noise: Vec<u8> = std::iter::repeat_with(next).take(300_000).collect();
        let wide = || Writer::new(Cursor::new(vec![]), Limits { bytes: 0, parts: 0 });
        let nothing = wide().end("").unwrap().1;
        for (name, len) in [(1, 0), (40, 1), (100, 200), (765, 1), (1000, 70_000), (60, 300_000)] {
            let path = "x".repeat(name);
            let mut writer = wide();
            let part = format!("files/{path}");
            writer.part(&part, 0, len, false, &mut &noise[..len as usize], &mut |_| true).unwrap();
            let written = writer.end("").unwrap().1 - nothing;
            let line = Part { name: part, len: u64::MAX, time: u64::MAX, sum: "0".repeat(64) };
            let line = serde_json::to_vec(&line).unwrap().len() as u64 + 1;
            let (said, needed) = (len + frame(name, len), written + line);
            assert!(needed <= said, "{name}, {len}: {needed} and not {said}");
        }
    }
}
