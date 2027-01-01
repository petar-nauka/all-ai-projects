//! The folders in which the person said that Claude Code may be started. In the mode without a
//! screen Claude Code itself does not ask, and the hooks and the servers of the project run.
//! What is remembered lies in one file, that the host names. A folder counts by its real path and
//! alone: a "yes" for it is none for what is inside it or above it.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

const FIRST: &str = "desk-claude-trusted 1";
/// So many bytes are read at most. A larger file is not one of ours.
const LARGEST: u64 = 1024 * 1024;

pub struct Trusted {
    file: PathBuf,
    /// One reads and writes at a time.
    pen: Mutex<()>,
}

impl Trusted {
    pub fn at(file: PathBuf) -> Self {
        Self { file, pen: Mutex::default() }
    }

    /// Whether the person said "yes" for this folder. What cannot be read is no "yes".
    pub fn has(&self, folder: &Path) -> bool {
        let _pen = self.pen.lock().unwrap_or_else(PoisonError::into_inner);
        real(folder).is_ok_and(|real| self.read().contains(&real))
    }

    /// Remembers a "yes" of the person. Nothing else calls this.
    pub(crate) fn add(&self, folder: &Path) -> io::Result<()> {
        let _pen = self.pen.lock().unwrap_or_else(PoisonError::into_inner);
        let real = real(folder)?;
        let mut all = self.read();
        if all.contains(&real) {
            return Ok(());
        }
        all.push(real);
        let lines = all.iter().map(|one| format!("{}\n", serde_json::Value::from(&**one)));
        let text = format!("{FIRST}\n{}", lines.collect::<String>());
        if let Some(parent) = self.file.parent() {
            fs::create_dir_all(parent)?;
        }
        let new = self.file.with_extension("new");
        fs::write(&new, text).and_then(|()| fs::rename(&new, &self.file))
    }

    /// Nothing when the file is missing, or when one line of it is not as it was written.
    fn read(&self) -> Vec<String> {
        let small = fs::metadata(&self.file).is_ok_and(|about| about.len() <= LARGEST);
        let Some(text) = small.then(|| fs::read_to_string(&self.file).ok()).flatten() else {
            return vec![];
        };
        let Some(lines) = text.strip_prefix(FIRST).and_then(|rest| rest.strip_prefix('\n')) else {
            return vec![];
        };
        let read = lines.lines().map(|line| serde_json::from_str(line).ok());
        read.collect::<Option<_>>().unwrap_or_default()
    }
}

/// The path without links, as Windows writes it.
fn real(folder: &Path) -> io::Result<String> {
    let real = folder.canonicalize()?;
    real.into_os_string().into_string().map_err(|_| ErrorKind::InvalidData.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_yes_is_for_one_folder_and_is_remembered() {
        let place = tempfile::tempdir().unwrap();
        let (one, inside) = (place.path().join("Проект ѝ"), place.path().join("Проект ѝ/вътре"));
        fs::create_dir_all(&inside).unwrap();
        let file = place.path().join("data/trusted");
        let trusted = Trusted::at(file.clone());
        assert!(!trusted.has(&one));
        trusted.add(&one).unwrap();
        trusted.add(&one).unwrap();
        let again = Trusted::at(file.clone());
        assert!(again.has(&one));
        // The same folder by another way.
        assert!(again.has(&inside.join("..")));
        assert!(!again.has(&inside));
        assert!(!again.has(place.path()));
        again.add(&inside).unwrap();
        assert!(again.has(&one) && again.has(&inside));
        assert_eq!(fs::read_to_string(&file).unwrap().lines().count(), 3);
    }

    #[test]
    fn a_damaged_file_is_no_yes() {
        let place = tempfile::tempdir().unwrap();
        let file = place.path().join("trusted");
        let trusted = Trusted::at(file.clone());
        trusted.add(place.path()).unwrap();
        let good = fs::read_to_string(&file).unwrap();
        for bad in [good.replace(FIRST, "other 1"), format!("{good}{{half"), String::new()] {
            fs::write(&file, bad).unwrap();
            assert!(!trusted.has(place.path()));
        }
        assert!(!trusted.has(&place.path().join("няма такава")));
    }
}
