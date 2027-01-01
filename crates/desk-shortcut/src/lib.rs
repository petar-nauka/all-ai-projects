//! The shortcut of a program in a folder that is given: what Windows needs in the Start menu
//! before it shows a notice under the name of the program. This library does not know where the
//! Start menu is, and writes nothing without a folder. See README.md.
#![cfg(windows)]

mod error;
mod link;

pub use error::ShortcutError;

use error::Result;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, ERROR_FILE_EXISTS, ERROR_FILE_NOT_FOUND,
    ERROR_SHARING_VIOLATION, WIN32_ERROR,
};
use windows::Win32::Storage::FileSystem::{MOVEFILE_WRITE_THROUGH, MoveFileExW};
use windows::core::HSTRING;

/// A shortcut is one or two kilobytes. What is larger is not ours and is not read.
const LARGEST: u64 = 1 << 20;
/// How long a file that another program holds is waited for: the antivirus, or another start.
const PATIENCE: Duration = Duration::from_secs(5);

/// One shortcut: where it would be, its name, and the name by which Windows knows the program (its
/// AppUserModelID). The second one is also how ours is told from any other.
#[derive(Debug, Clone)]
pub struct Shortcut {
    folder: Option<PathBuf>,
    name: String,
    known_as: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    /// No folder was given.
    NoFolder,
    Nothing,
    /// With the program that it opens. It may be gone.
    Ours(PathBuf),
    /// Something of this name is there that this library did not make. It is left alone.
    NotOurs,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kept {
    /// No folder was given: nothing was written.
    NoFolder,
    /// It opens this program already: nothing was written.
    AsItWas,
    Made,
    /// It opened this other program until now.
    Moved(PathBuf),
}

impl Shortcut {
    /// `folder`: that of the Start menu, given by the window. A trial gives none, or one of its own.
    pub fn new(folder: Option<PathBuf>, name: &str, known_as: &str) -> Result<Self> {
        if folder.as_ref().is_some_and(|folder| !folder.is_absolute()) {
            return Err(ShortcutError::NotWhole);
        }
        if !is_name(name) || !is_known_as(known_as) {
            return Err(ShortcutError::BadName);
        }
        Ok(Self { folder, name: name.into(), known_as: known_as.into() })
    }

    /// What is there now. Writes nothing.
    pub fn look(&self) -> Result<Found> {
        let Some(file) = self.file() else { return Ok(Found::NoFolder) };
        let about = match fs::metadata(&file) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Found::Nothing),
            about => about?,
        };
        if !about.is_file() || about.len() > LARGEST {
            return Ok(Found::NotOurs);
        }
        let bytes = fs::read(&file)?;
        // What Windows cannot read as a shortcut is not ours either.
        Ok(match link::read(&bytes) {
            Ok(link) if link.known_as == self.known_as => Found::Ours(link.program),
            _ => Found::NotOurs,
        })
    }

    /// The shortcut opens the program that called this last: it is written when there is none, or
    /// when it opens another file or one that is gone.
    pub fn keep(&self, program: &Path) -> Result<Kept> {
        let Some(file) = self.file() else { return Ok(Kept::NoFolder) };
        if !program.is_absolute() {
            return Err(ShortcutError::NotWhole);
        }
        if !program.is_file() {
            return Err(ShortcutError::NoProgram);
        }
        if !file.parent().is_some_and(Path::is_dir) {
            return Err(ShortcutError::NoSuchFolder);
        }
        let mut bytes = None;
        patiently(|| {
            let before = match self.look()? {
                Found::NotOurs => return Err(ShortcutError::NotOurs),
                Found::Ours(other) if same(&other, program) => return Ok(Kept::AsItWas),
                Found::Ours(other) => Some(other),
                Found::Nothing | Found::NoFolder => None,
            };
            let bytes = match &bytes {
                Some(made) => made,
                None => bytes.insert(link::make(program, &self.known_as)?),
            };
            put(&file, bytes, before.is_some())?;
            Ok(before.map_or(Kept::Made, Kept::Moved))
        })
    }

    /// Takes ours away, whatever it opens. `false` when there was none.
    pub fn remove(&self) -> Result<bool> {
        let Some(file) = self.file() else { return Ok(false) };
        patiently(|| match self.look()? {
            Found::NotOurs => Err(ShortcutError::NotOurs),
            Found::Ours(_) => Ok(fs::remove_file(&file).map(|()| true)?),
            Found::Nothing | Found::NoFolder => Ok(false),
        })
    }

    fn file(&self) -> Option<PathBuf> {
        Some(self.folder.as_ref()?.join(format!("{}.lnk", self.name)))
    }
}

/// A name of a file, and not a way to another folder.
fn is_name(name: &str) -> bool {
    let bad = |c: char| c.is_control() || r#"<>:"/\|?*"#.contains(c);
    !name.is_empty()
        && name.chars().count() <= 100
        && !name.contains(bad)
        && !name.starts_with(' ')
        && !name.ends_with([' ', '.'])
}

/// By the rules of Windows for an AppUserModelID.
fn is_known_as(id: &str) -> bool {
    !id.is_empty() && id.chars().count() <= 128 && !id.contains(char::is_whitespace)
}

/// The same file, also when it is written in other letters or through another folder.
pub(crate) fn same(one: &Path, other: &Path) -> bool {
    one.as_os_str().eq_ignore_ascii_case(other)
        || matches!((one.canonicalize(), other.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// Written whole beside its place and then put there, so that a start that is cut leaves what was.
fn put(file: &Path, bytes: &[u8], replaces: bool) -> Result<()> {
    let new = file.with_extension("lnk.new");
    let written = || -> io::Result<()> {
        let mut beside = OpenOptions::new();
        let mut beside = beside.write(true).create(true).truncate(true).share_mode(0).open(&new)?;
        beside.write_all(bytes)?;
        beside.sync_all()?;
        drop(beside);
        if replaces {
            return fs::rename(&new, file);
        }
        // This call refuses when something came there since the look; the one above does not.
        let (from, to) = (HSTRING::from(new.as_path()), HSTRING::from(file));
        // SAFETY: both texts live through the call and end with a zero.
        unsafe { MoveFileExW(&from, &to, MOVEFILE_WRITE_THROUGH) }.map_err(|e| {
            WIN32_ERROR::from_error(&e)
                .map_or_else(|| e.into(), |code| io::Error::from_raw_os_error(code.0 as i32))
        })
    };
    written().inspect_err(|_| drop(fs::remove_file(&new)))?;
    Ok(())
}

/// Again from the look, because another start may have written it in the meantime.
fn patiently<T>(mut what: impl FnMut() -> Result<T>) -> Result<T> {
    let end = Instant::now() + PATIENCE;
    loop {
        match what() {
            Err(ShortcutError::Disk(e)) if may_pass(&e) && Instant::now() < end => {
                sleep(Duration::from_millis(20));
            }
            done => return done,
        }
    }
}

/// Another program holds the file, or another start was faster.
fn may_pass(e: &io::Error) -> bool {
    let all = [
        ERROR_SHARING_VIOLATION,
        ERROR_ACCESS_DENIED,
        ERROR_ALREADY_EXISTS,
        ERROR_FILE_EXISTS,
        ERROR_FILE_NOT_FOUND,
    ];
    e.raw_os_error().is_some_and(|code| all.iter().any(|one| one.0 == code as u32))
}
