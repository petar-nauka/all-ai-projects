//! The pictures that were pasted into a terminal, on the disk: the program there gets the path
//! of the file. They lie in the folder that the window names, and the name of a file says whose
//! it is. No error here says anything of what is on a picture.

use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

/// The largest picture, in bytes.
pub const LARGEST_PICTURE: usize = 20 * 1024 * 1024;
/// All the kept pictures of one place together, in bytes.
pub const MOST_PICTURES: u64 = 200 * 1024 * 1024;

const KINDS: [&str; 4] = ["png", "jpg", "gif", "webp"];

#[derive(Debug)]
pub enum PictureError {
    /// The place has no name, or one that is too long for a file.
    BadPlace,
    /// The window names no folder for the pictures of this place.
    NoFolder,
    /// It does not begin as a PNG, a JPEG, a GIF or a WebP.
    NotPicture,
    TooLarge,
    /// With this one the place would have more than [`MOST_PICTURES`].
    Full,
    Disk(io::Error),
}

impl From<io::Error> for PictureError {
    fn from(error: io::Error) -> Self {
        Self::Disk(error)
    }
}

type Folders = Box<dyn Fn(&str) -> Option<PathBuf> + Send + Sync>;

pub struct Pictures {
    folders: Folders,
    /// One at a time: two at once could go over the limit together.
    turn: Mutex<()>,
}

impl Pictures {
    /// `folders` says in which folder the pictures of a place are kept, or nothing when they
    /// are not.
    pub fn new(folders: impl Fn(&str) -> Option<PathBuf> + Send + Sync + 'static) -> Self {
        Self { folders: Box::new(folders), turn: Mutex::default() }
    }

    /// Writes the picture into a new file, and gives its whole path.
    pub fn keep(&self, place: &str, picture: &[u8]) -> Result<PathBuf, PictureError> {
        let begin = begin_of(place).ok_or(PictureError::BadPlace)?;
        let folder = (self.folders)(place).ok_or(PictureError::NoFolder)?;
        if picture.len() > LARGEST_PICTURE {
            return Err(PictureError::TooLarge);
        }
        let kind = kind(picture).ok_or(PictureError::NotPicture)?;
        let folder = std::path::absolute(folder)?;
        let _turn = self.turn();
        fs::create_dir_all(&folder)?;
        let mut all = picture.len() as u64;
        for path in of_place(&folder, &begin)? {
            all += fs::metadata(path)?.len();
        }
        if all > MOST_PICTURES {
            return Err(PictureError::Full);
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
        for number in now.. {
            let path = folder.join(format!("{begin}{number}.{kind}"));
            let mut file = match OpenOptions::new().write(true).create_new(true).open(&path) {
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                file => file?,
            };
            if let Err(error) = file.write_all(picture) {
                drop(file);
                let _ = fs::remove_file(&path);
                return Err(error.into());
            }
            return Ok(path);
        }
        unreachable!("the numbers do not end")
    }

    /// Removes all the pictures of this place. It is no error when there are none.
    pub fn forget(&self, place: &str) -> Result<(), PictureError> {
        let begin = begin_of(place).ok_or(PictureError::BadPlace)?;
        let Some(folder) = (self.folders)(place) else { return Ok(()) };
        let _turn = self.turn();
        for path in of_place(&folder, &begin)? {
            fs::remove_file(path)?;
        }
        Ok(())
    }

    fn turn(&self) -> MutexGuard<'_, ()> {
        self.turn.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Removes every picture that was kept in this folder, and the folder when nothing else is in it.
pub fn remove_pictures(folder: &Path) -> io::Result<()> {
    if !folder.try_exists()? {
        return Ok(());
    }
    for path in of_place(folder, BEGIN)? {
        fs::remove_file(path)?;
    }
    if fs::read_dir(folder)?.next().is_none() {
        fs::remove_dir(folder)?;
    }
    Ok(())
}

const BEGIN: &str = "picture-";

/// How the names of the files of a place begin. Another place is always another beginning, also
/// for Windows, which does not tell large letters from small ones; and none leads out of the
/// folder. Only signs that no program takes for something else in a path.
fn begin_of(place: &str) -> Option<String> {
    let mut name = String::from(BEGIN);
    for byte in place.bytes() {
        match byte {
            b'a'..=b'z' | b'0'..=b'9' | b'-' => name.push(byte.into()),
            other => name.push_str(&format!("_{other:02X}")),
        }
    }
    (!place.is_empty() && name.len() <= 150).then(|| name + ".")
}

/// The kept pictures whose names begin so. Nothing that this file did not name itself.
fn of_place(folder: &Path, begin: &str) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(folder) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]),
        entries => entries?,
    };
    let mut found = vec![];
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        let parts: Vec<_> = name.to_str().unwrap_or_default().split('.').collect();
        let ours = matches!(parts[..], [_, number, kind]
            if !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()) && KINDS.contains(&kind));
        if ours && name.to_string_lossy().starts_with(begin) && entry.file_type()?.is_file() {
            found.push(entry.path());
        }
    }
    Ok(found)
}

/// By how it begins, and not by what the page says that it is.
fn kind(picture: &[u8]) -> Option<&'static str> {
    match picture {
        [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, ..] => Some(KINDS[0]),
        [0xff, 0xd8, 0xff, ..] => Some(KINDS[1]),
        [b'G', b'I', b'F', b'8', b'7' | b'9', b'a', ..] => Some(KINDS[2]),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some(KINDS[3]),
        _ => None,
    }
}
