//! Files that the person drags over a window from another program. The page hears where they are
//! and what they are called. Their paths stay here: the page can ask only for what was dropped
//! last, by its number and once, and gets it only when it is a picture.

use crate::view::{Drag, Fallen, NotTaken, Picture};
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

/// What the window hears, `at` in points of the screen from the upper left corner of the page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Heard<'a> {
    Over {
        at: [f64; 2],
    },
    Dropped {
        at: [f64; 2],
        paths: &'a [PathBuf],
    },
    /// They are not over the window any more.
    Gone,
}

/// What was dropped last on each window.
#[derive(Default)]
pub struct Drops(Mutex<Inner>);

#[derive(Default)]
struct Inner {
    /// No number is given twice, so an old one never names a later file.
    next: u32,
    last: HashMap<String, HashMap<u32, PathBuf>>,
}

impl Drops {
    /// What the page of this window is told of it.
    pub fn hears(&self, window: &str, heard: Heard) -> Drag {
        match heard {
            Heard::Over { at } => Drag::Over { at },
            Heard::Dropped { at, paths } => {
                let mut inner = self.0.lock().unwrap_or_else(PoisonError::into_inner);
                let first = inner.next;
                inner.next += paths.len() as u32;
                let files = || (first..).zip(paths);
                inner.last.insert(window.into(), files().map(|(n, p)| (n, p.clone())).collect());
                let name = |p: &Path| p.file_name().unwrap_or_default().to_string_lossy().into();
                let files = files().map(|(number, p)| Fallen { number, name: name(p) }).collect();
                Drag::Dropped { at, files }
            }
            Heard::Gone => Drag::Gone,
        }
    }

    /// The picture with this number, once.
    pub fn take(&self, window: &str, number: u32) -> Result<Vec<u8>, NotTaken> {
        let path = {
            let mut inner = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            inner.last.get_mut(window).and_then(|files| files.remove(&number))
        };
        picture(&path.ok_or(NotTaken::Unread)?)
    }

    pub fn forget(&self, window: &str) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).last.remove(window);
    }
}

/// The bytes of this file, when it is a picture that can go into a message.
pub fn picture(path: &Path) -> Result<Vec<u8>, NotTaken> {
    let of = path.metadata().map_err(|_| NotTaken::Unread)?;
    if !of.is_file() {
        return Err(NotTaken::Kind);
    }
    let mut file = File::open(path).map_err(|_| NotTaken::Unread)?;
    let mut bytes = vec![];
    // Its beginning says what it is: nothing else is read of another file.
    file.by_ref().take(12).read_to_end(&mut bytes).map_err(|_| NotTaken::Unread)?;
    if !Picture::is_one(&bytes) {
        return Err(NotTaken::Kind);
    }
    let left = Picture::MOST_BYTES + 1 - bytes.len();
    file.take(left as u64).read_to_end(&mut bytes).map_err(|_| NotTaken::Unread)?;
    if bytes.len() > Picture::MOST_BYTES { Err(NotTaken::Size) } else { Ok(bytes) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_was_dropped_last_is_given_and_once() {
        let folder = tempfile::tempdir().unwrap();
        let one = folder.path().join("една снимка.png");
        std::fs::write(&one, b"\x89PNG\r\n\x1a\npicture").unwrap();
        let drops = Drops::default();
        let paths = [one];
        let dropped = Heard::Dropped { at: [3.0, 4.0], paths: &paths };
        let named = |number| Drag::Dropped {
            at: [3.0, 4.0],
            files: vec![Fallen { number, name: "една снимка.png".into() }],
        };
        assert_eq!(drops.hears("main", dropped), named(0));
        assert_eq!(drops.take("other", 0), Err(NotTaken::Unread), "it fell on another window");
        assert_eq!(drops.take("main", 0).unwrap(), b"\x89PNG\r\n\x1a\npicture");
        assert_eq!(drops.take("main", 0), Err(NotTaken::Unread), "it is given once");

        drops.hears("main", dropped);
        assert_eq!(drops.hears("main", dropped), named(2));
        assert_eq!(drops.take("main", 1), Err(NotTaken::Unread), "there was a later one");
        drops.forget("main");
        assert_eq!(drops.take("main", 2), Err(NotTaken::Unread));
    }

    #[test]
    fn what_is_not_a_picture_or_is_too_large_stays_here() {
        let folder = tempfile::tempdir().unwrap();
        let at = |name: &str, bytes: &[u8]| {
            let path = folder.path().join(name);
            std::fs::write(&path, bytes).unwrap();
            path
        };
        let long = |head: &[u8], length: usize| {
            let mut bytes = head.to_vec();
            bytes.resize(length, 0);
            bytes
        };
        assert_eq!(picture(folder.path()), Err(NotTaken::Kind), "a folder");
        assert_eq!(picture(&folder.path().join("няма.png")), Err(NotTaken::Unread));
        // By its beginning, whatever its name says.
        assert_eq!(picture(&at("тайна.png", b"password: 1234567")), Err(NotTaken::Kind));
        assert_eq!(picture(&at("празна.png", b"")), Err(NotTaken::Kind));
        for head in
            [&b"\x89PNG\r\n\x1a\n"[..], b"\xff\xd8\xff", b"GIF89a", b"GIF87a", b"RIFF\0\0\0\0WEBP"]
        {
            assert!(picture(&at("a", &long(head, 100))).is_ok(), "{head:?}");
        }
        assert_eq!(picture(&at("звук.webp", b"RIFF\0\0\0\0WAVE")), Err(NotTaken::Kind));
        let png = |length| at("голяма.png", &long(b"\x89PNG\r\n\x1a\n", length));
        assert_eq!(picture(&png(Picture::MOST_BYTES)).unwrap().len(), Picture::MOST_BYTES);
        assert_eq!(picture(&png(Picture::MOST_BYTES + 1)), Err(NotTaken::Size));
    }
}
