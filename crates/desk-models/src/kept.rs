//! The last list of each place, on the disk with its hour, so that a page is there also without the net.

use crate::model::List;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const MOST: u64 = 8 * 1024 * 1024;

/// A folder of ours. There is no key in it, and no address.
#[derive(Debug, Clone)]
pub struct Kept {
    folder: PathBuf,
}

impl Kept {
    pub fn at(folder: &Path) -> Self {
        Self { folder: folder.into() }
    }

    /// `id`: `ollama-cloud`, `ollama-here`, `openrouter`, `other-7`. It is a name of a file.
    fn file(&self, id: &str) -> Option<PathBuf> {
        let good = (1..=40).contains(&id.len())
            && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        good.then(|| self.folder.join(format!("{id}.json")))
    }

    /// Nothing when there is none, or when it cannot be read: it is fetched again.
    pub fn read(&self, id: &str) -> Option<List> {
        let file = self.file(id)?;
        if fs::metadata(&file).ok()?.len() > MOST {
            return None;
        }
        let list: List = serde_json::from_slice(&fs::read(file).ok()?).ok()?;
        list.is_good().then_some(list)
    }

    /// Whole or not at all: what was there stays until the new one is written.
    pub fn write(&self, id: &str, list: &List) -> io::Result<()> {
        let file = self.file(id).ok_or(io::ErrorKind::InvalidInput)?;
        fs::create_dir_all(&self.folder)?;
        let new = file.with_extension(format!("{}.new", std::process::id()));
        let wrote = fs::File::create(&new).and_then(|mut to| {
            to.write_all(&serde_json::to_vec(list)?)?;
            to.sync_all()
        });
        let wrote = wrote.and_then(|()| fs::rename(&new, &file));
        if wrote.is_err() {
            let _ = fs::remove_file(&new);
        }
        wrote
    }

    /// For a place that the user has removed.
    pub fn forget(&self, id: &str) -> io::Result<()> {
        let file = self.file(id).ok_or(io::ErrorKind::InvalidInput)?;
        match fs::remove_file(file) {
            Err(why) if why.kind() == io::ErrorKind::NotFound => Ok(()),
            done => done,
        }
    }
}
