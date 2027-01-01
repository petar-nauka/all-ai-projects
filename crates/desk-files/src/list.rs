use crate::root::kind;
use crate::save::{no_replacing, of_a_save};
use crate::{FileError, Root, Stamp};
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::time::SystemTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Folder,
    File,
    /// A symbolic link or a junction. It is not followed here.
    Link,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: OsString,
    pub kind: Kind,
    pub size: u64,
    pub modified: Option<SystemTime>,
}

/// One level of a folder as it was at one moment, in order: folders, then the rest, by name
/// without regard to case.
#[derive(Debug)]
pub struct Listing {
    entries: Vec<Entry>,
    stamp: Stamp,
}

impl Listing {
    /// The folder just before it was read, for `watch`.
    pub fn stamp(&self) -> Stamp {
        self.stamp
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Up to `count` entries from `start` on; fewer or none at the end.
    pub fn portion(&self, start: usize, count: usize) -> &[Entry] {
        let start = start.min(self.entries.len());
        let end = start.saturating_add(count).min(self.entries.len());
        &self.entries[start..end]
    }
}

impl Root {
    /// Reads one level. Nothing below it is opened.
    pub fn list(&self, folder: &Path) -> Result<Listing, FileError> {
        let real = self.existing(folder)?;
        let about = real.metadata()?;
        if !about.is_dir() {
            return Err(FileError::NotAFolder);
        }
        let mut entries = vec![];
        let _still = no_replacing();
        for entry in fs::read_dir(real)? {
            let entry = entry?;
            if of_a_save(&entry.file_name()) {
                continue;
            }
            // On Windows both come with the listing itself; no file is opened for them.
            let about = entry.metadata()?;
            entries.push(Entry {
                name: entry.file_name(),
                kind: kind(entry.file_type()?),
                size: about.len(),
                modified: about.modified().ok(),
            });
        }
        entries.sort_by_cached_key(|e| {
            (e.kind != Kind::Folder, e.name.to_string_lossy().to_lowercase(), e.name.clone())
        });
        Ok(Listing { entries, stamp: Stamp::of(&about) })
    }
}
