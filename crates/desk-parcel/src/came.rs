//! The conversations of Claude Code whose record came with a file of a project, by their numbers. A
//! record brings more than a text: resumed in a terminal, the conversation has again its permission
//! mode, its goal and its scheduled tasks (https://code.claude.com/docs/en/sessions, read on
//! 31 December 2026). The file may be of another person, so whoever starts one asks here first. It is
//! asked also of a file that says that this computer made it: anybody can write that.
//!
//! The list is made when the first record comes, and a second file beside the folder says that it was
//! made. So a list that is gone is told from one that never was: then nobody knows any more which
//! conversations came, and each counts as one that did.

use crate::replaced::gone;
use crate::{Parcels, disk};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum How {
    /// It came, and was not heard in a terminal here.
    New,
    Started,
    /// It began here. Noted only once the list was lost.
    Own,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Came {
    /// The list before this one was lost: what does not stand here may have come.
    lost: bool,
    all: BTreeMap<String, How>,
}

/// Two that change the list at once would lose one of the changes.
static CHANGES: Mutex<()> = Mutex::new(());

fn list(data: &Path) -> PathBuf {
    data.join("carried").join("came.json")
}

/// Not in the folder of the list, so that the two are not lost together.
fn was_made(data: &Path) -> PathBuf {
    data.join("records-came.txt")
}

/// An error only when it is there and does not open now.
fn read(data: &Path) -> io::Result<Came> {
    let lost = || Came { lost: true, ..Came::default() };
    match fs::read(list(data)) {
        Err(e) if e.kind() == ErrorKind::NotFound => {
            Ok(if was_made(data).try_exists()? { lost() } else { Came::default() })
        }
        read => Ok(serde_json::from_slice(&read?).unwrap_or_else(|_| lost())),
    }
}

fn change(data: &Path, change: impl FnOnce(&mut Came)) -> io::Result<()> {
    let _one = CHANGES.lock().unwrap_or_else(PoisonError::into_inner);
    let was = read(data)?;
    let mut now = was.clone();
    change(&mut now);
    if now == was {
        return Ok(());
    }
    if now == Came::default() {
        // As if none had come. The list last: alone it says no less than both.
        gone(fs::remove_file(was_made(data)))?;
        return gone(fs::remove_file(list(data)));
    }
    // Before the list: after a sudden end between the two it says that one was lost, and not that
    // there never was one.
    let made = was_made(data);
    if !made.try_exists()? {
        disk::put(&made, b"carried/came.json\n")?;
    }
    disk::put(&list(data), &serde_json::to_vec(&now)?)
}

/// Nothing for a conversation that began here. Else whether it was heard in a terminal here already.
/// One of which this is not known, because the list was lost or does not open, counts as one that
/// came and was not heard.
pub fn came(data: &Path, number: &str) -> Option<bool> {
    let Ok(came) = read(data) else { return Some(false) };
    match came.all.get(number) {
        Some(How::Own) => None,
        Some(how) => Some(*how == How::Started),
        None => came.lost.then_some(false),
    }
}

/// The same of the list that Claude Code shows when no number is given: any of them may stand in it.
pub fn any_came(data: &Path) -> Option<bool> {
    let Ok(came) = read(data) else { return Some(false) };
    let came_here = || came.all.values().filter(|how| **how != How::Own);
    let any = came.lost || came_here().next().is_some();
    any.then(|| !came.lost && came_here().all(|how| *how == How::Started))
}

/// It was heard in a terminal here: what was scheduled in it may work from the next start on.
pub fn came_and_started(data: &Path, number: &str) -> io::Result<()> {
    change(data, |came| {
        let is_own = came.all.get(number) == Some(&How::Own);
        if !is_own && (came.lost || came.all.contains_key(number)) {
            came.all.insert(number.into(), How::Started);
        }
    })
}

/// It begins here, in a terminal. Without a lost list everything that did not come is known as such.
pub fn began_here(data: &Path, number: &str) -> io::Result<()> {
    change(data, |came| {
        if came.lost {
            came.all.insert(number.into(), How::Own);
        }
    })
}

impl Parcels {
    pub(crate) fn comes(&self, number: &str) -> io::Result<()> {
        change(&self.data, |came| {
            came.all.insert(number.into(), How::New);
        })
    }

    pub(crate) fn does_not_come(&self, number: &str) -> io::Result<()> {
        change(&self.data, |came| {
            came.all.remove(number);
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::OpenOptions;
    use std::os::windows::fs::OpenOptionsExt;

    /// Of a version that knew no records, or of this one before any came.
    #[test]
    fn what_was_here_before_any_record_came_is_his_own() {
        let data = tempfile::tempdir().unwrap();
        fs::create_dir(data.path().join("carried")).unwrap();
        fs::write(data.path().join("carried/computer.json"), "{}").unwrap();
        assert_eq!(came(data.path(), "1"), None);
        came_and_started(data.path(), "1").unwrap();
        began_here(data.path(), "2").unwrap();
        assert!(!list(data.path()).exists() && !was_made(data.path()).exists());

        assert_eq!(any_came(data.path()), None);

        // One came: only that one, and it goes again without a trace.
        let parcels = Parcels::new(data.path(), "ПЪРВИ", "0.9.0");
        parcels.comes("3").unwrap();
        assert_eq!((came(data.path(), "1"), came(data.path(), "3")), (None, Some(false)));
        assert_eq!(any_came(data.path()), Some(false));
        came_and_started(data.path(), "3").unwrap();
        assert_eq!(any_came(data.path()), Some(true));
        parcels.does_not_come("3").unwrap();
        assert!(!list(data.path()).exists() && !was_made(data.path()).exists());
    }

    #[test]
    fn when_the_list_is_lost_each_conversation_counts_as_one_that_came() {
        type Loses = fn(&Path);
        let ways: [Loses; 4] = [
            |list| fs::remove_file(list).unwrap(),
            |list| fs::remove_dir_all(list.parent().unwrap()).unwrap(),
            |list| fs::write(list, "{\"lost\":fal").unwrap(),
            |list| fs::write(list, "").unwrap(),
        ];
        for loses in ways {
            let all = tempfile::tempdir().unwrap();
            let data = all.path();
            let parcels = Parcels::new(data, "ПЪРВИ", "0.9.0");
            parcels.comes("came").unwrap();
            came_and_started(data, "came").unwrap();
            assert_eq!((came(data, "came"), came(data, "own")), (Some(true), None));
            loses(&list(data));
            assert_eq!((came(data, "came"), came(data, "own")), (Some(false), Some(false)));
            assert_eq!(any_came(data), Some(false));
            // What begins after that is known, and the rest is still not.
            began_here(data, "new").unwrap();
            came_and_started(data, "new").unwrap();
            came_and_started(data, "came").unwrap();
            assert_eq!(came(data, "new"), None);
            assert_eq!((came(data, "came"), came(data, "own")), (Some(true), Some(false)));
            // Nor does it become known by another record that comes, or that goes again.
            parcels.comes("another").unwrap();
            parcels.does_not_come("another").unwrap();
            assert_eq!(came(data, "own"), Some(false));
        }
    }

    /// As after a sudden end between the two files.
    #[test]
    fn a_list_that_was_not_written_counts_as_lost() {
        let all = tempfile::tempdir().unwrap();
        fs::write(all.path().join("carried"), "").unwrap();
        Parcels::new(all.path(), "ПЪРВИ", "0.9.0").comes("came").unwrap_err();
        fs::remove_file(all.path().join("carried")).unwrap();
        assert_eq!(came(all.path(), "came"), Some(false));
    }

    #[test]
    fn a_list_that_does_not_open_now_is_not_written_over() {
        let all = tempfile::tempdir().unwrap();
        let data = all.path();
        Parcels::new(data, "ПЪРВИ", "0.9.0").comes("came").unwrap();
        let held = OpenOptions::new().read(true).share_mode(0).open(list(data)).unwrap();
        assert_eq!((came(data, "came"), came(data, "own")), (Some(false), Some(false)));
        assert_eq!(any_came(data), Some(false));
        came_and_started(data, "own").unwrap_err();
        drop(held);
        assert_eq!((came(data, "came"), came(data, "own")), (Some(false), None));
    }
}
