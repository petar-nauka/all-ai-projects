use crate::root::kind;
use crate::save::{no_replacing, of_a_save};
use crate::{FileError, Kind, Root};
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Folders that are heavy and hold no text of the user: tools, builds and caches.
pub const DEFAULT_SKIP: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "dist",
    ".cache",
    "__pycache__",
    ".pytest_cache",
    ".mypy_cache",
    ".ruff_cache",
    ".parcel-cache",
    ".turbo",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// Relative to the root.
    pub path: PathBuf,
    pub kind: Kind,
}

#[derive(Debug, Clone, Copy)]
pub struct Search<'a> {
    /// A name matches when it holds every word, in any order and without regard to case.
    pub words: &'a str,
    /// Names of folders that are neither searched nor reported, such as `DEFAULT_SKIP`.
    pub skip: &'a [&'a str],
    /// The most results in one answer. What was found is also given every tenth of a second.
    pub portion: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchEnd {
    pub cancelled: bool,
    /// Results that were given.
    pub found: usize,
    /// Folders below the root that Windows did not let us read.
    pub unreadable: usize,
}

impl Root {
    /// Looks for names under the root, near folders first. Links are reported, not followed.
    /// Setting `cancel` from any thread stops it.
    pub fn search(
        &self,
        what: &Search,
        cancel: &AtomicBool,
        mut on_portion: impl FnMut(Vec<Found>),
    ) -> Result<SearchEnd, FileError> {
        let words: Vec<_> = what.words.split_whitespace().map(str::to_lowercase).collect();
        let mut end = SearchEnd { cancelled: false, found: 0, unreadable: 0 };
        if words.is_empty() {
            return Ok(end);
        }
        let mut part = vec![];
        let mut last = Instant::now();
        let mut give = |part: &mut Vec<Found>, end: &mut SearchEnd| {
            if !part.is_empty() {
                end.found += part.len();
                on_portion(std::mem::take(part));
            }
        };
        end.unreadable = self.walk(what.skip, cancel, |path, kind, name| {
            if words.iter().all(|w| name.contains(w)) {
                part.push(Found { path: path.to_owned(), kind });
            }
            if part.len() >= what.portion.max(1) || last.elapsed() > Duration::from_millis(100) {
                give(&mut part, &mut end);
                last = Instant::now();
            }
        })?;
        if cancel.load(Ordering::Relaxed) {
            end.cancelled = true;
            return Ok(end);
        }
        give(&mut part, &mut end);
        Ok(end)
    }

    /// Goes through everything below the root, near folders first, with the name in small
    /// letters. Links are reported and not followed. Gives the number of folders below the
    /// root that could not be read.
    pub(crate) fn walk(
        &self,
        skip: &[&str],
        cancel: &AtomicBool,
        mut each: impl FnMut(&Path, Kind, &str),
    ) -> Result<usize, FileError> {
        let skip: Vec<_> = skip.iter().map(|s| s.to_lowercase()).collect();
        let real = self.existing(Path::new(""))?;
        let mut waiting = VecDeque::from([PathBuf::new()]);
        let mut unreadable = 0;
        while let Some(folder) = waiting.pop_front() {
            // Read whole at once: what is done with each entry can take long.
            let level = {
                let _still = no_replacing();
                fs::read_dir(real.join(&folder)).map(Iterator::collect::<Vec<_>>)
            };
            let level = match level {
                Ok(level) => level,
                Err(e) if folder.as_os_str().is_empty() => return Err(e.into()),
                Err(_) => {
                    unreadable += 1;
                    continue;
                }
            };
            for entry in level {
                if cancel.load(Ordering::Relaxed) {
                    return Ok(unreadable);
                }
                let Ok((file_name, kind)) =
                    entry.and_then(|e| Ok((e.file_name(), kind(e.file_type()?))))
                else {
                    unreadable += 1;
                    break;
                };
                if of_a_save(&file_name) {
                    continue;
                }
                let name = file_name.to_string_lossy().to_lowercase();
                if kind == Kind::Folder && skip.contains(&name) {
                    continue;
                }
                let path = folder.join(&file_name);
                each(&path, kind, &name);
                if kind == Kind::Folder {
                    waiting.push_back(path);
                }
            }
        }
        Ok(unreadable)
    }
}
