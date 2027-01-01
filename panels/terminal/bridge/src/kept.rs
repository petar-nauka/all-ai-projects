//! The text that a terminal showed, on the disk: one file for each place, in the folder that
//! the window names. It is only text and its colours, and what is not is neither written nor
//! read. No error here says anything of the text itself.

use serde::Serialize;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

/// The largest text of one terminal, in bytes. The page leaves out the oldest lines before it.
pub const LARGEST: usize = 4 * 1024 * 1024;
/// Begins the first line of a file. After it: the time in milliseconds, whether the oldest
/// lines are left out, and a sum of the text, which begins on the second line.
const FORM: &str = "desk-terminal-kept 1";
const LONGEST_FIRST_LINE: usize = 100;
/// The file, one that is being written, and one that could not be read.
const ENDS: [&str; 3] = ["kept", "kept-new", "damaged"];

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Kept {
    /// When it was kept, in milliseconds since 1970.
    pub at: u64,
    /// The oldest lines are left out, because the text was too large.
    pub cut: bool,
    pub text: String,
}

#[derive(Debug)]
pub enum KeptError {
    /// The place has no name, or one that is too long for a file.
    BadPlace,
    TooLarge,
    /// There is something else in it than text and colours.
    NotText,
    /// The file is damaged, too large or of another form. It was renamed, so it is told once.
    Damaged,
    Disk(io::Error),
}

impl From<io::Error> for KeptError {
    fn from(error: io::Error) -> Self {
        Self::Disk(error)
    }
}

type Folders = Box<dyn Fn(&str) -> Option<PathBuf> + Send + Sync>;

pub struct Keeper {
    folders: Folders,
    /// One at a time: two writings of one place share the name of the unfinished file.
    turn: Mutex<()>,
}

impl Keeper {
    /// `folders` says in which folder the text of a place is kept, or nothing when it is not.
    pub fn new(folders: impl Fn(&str) -> Option<PathBuf> + Send + Sync + 'static) -> Self {
        Self { folders: Box::new(folders), turn: Mutex::default() }
    }

    /// Whether it was written: `false` when this place is not kept.
    pub fn keep(&self, place: &str, text: &str, cut: bool) -> Result<bool, KeptError> {
        let Some(path) = self.path(place)? else { return Ok(false) };
        if text.len() > LARGEST {
            return Err(KeptError::TooLarge);
        }
        if !only_text(text) {
            return Err(KeptError::NotText);
        }
        let at = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
        let _turn = self.turn();
        fs::create_dir_all(path.parent().unwrap_or(&path))?;
        let new = path.with_extension(ENDS[1]);
        let written = File::create(&new).and_then(|mut file| {
            writeln!(file, "{FORM} {at} {} {:016x}", u8::from(cut), sum(text))?;
            file.write_all(text.as_bytes())?;
            // On the disk before it takes the name: also after a loss of power it is whole.
            file.sync_all()
        });
        if let Err(error) = written.and_then(|()| fs::rename(&new, &path)) {
            let _ = fs::remove_file(&new);
            return Err(error.into());
        }
        Ok(true)
    }

    /// The text of this place, if there is any.
    pub fn kept(&self, place: &str) -> Result<Option<Kept>, KeptError> {
        let Some(path) = self.path(place)? else { return Ok(None) };
        let _turn = self.turn();
        let file = match File::open(&path) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            file => file?,
        };
        let mut bytes = vec![];
        let most = LARGEST + LONGEST_FIRST_LINE;
        file.take(most as u64 + 1).read_to_end(&mut bytes)?;
        let found = (bytes.len() <= most).then(|| String::from_utf8(bytes).ok()).flatten();
        match found.as_deref().and_then(read) {
            Some(kept) => Ok(Some(kept)),
            None => {
                fs::rename(&path, path.with_extension(ENDS[2]))?;
                Err(KeptError::Damaged)
            }
        }
    }

    /// Removes the text of this place. It is no error when there is none.
    pub fn forget(&self, place: &str) -> Result<(), KeptError> {
        let Some(path) = self.path(place)? else { return Ok(()) };
        let _turn = self.turn();
        for end in ENDS {
            gone(fs::remove_file(path.with_extension(end)))?;
        }
        Ok(())
    }

    fn path(&self, place: &str) -> Result<Option<PathBuf>, KeptError> {
        let name = file_name(place).ok_or(KeptError::BadPlace)?;
        Ok((self.folders)(place).map(|folder| folder.join(name)))
    }

    fn turn(&self) -> MutexGuard<'_, ()> {
        self.turn.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Whether a text of this place is kept in this folder. It is not read.
pub fn is_kept(folder: &Path, place: &str) -> bool {
    file_name(place).is_some_and(|name| folder.join(name).is_file())
}

/// Removes every kept text in this folder, and the folder when nothing else is in it.
pub fn remove_kept(folder: &Path) -> io::Result<()> {
    let entries = match fs::read_dir(folder) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        entries => entries?,
    };
    for entry in entries {
        let path = entry?.path();
        if ours(&path) {
            gone(fs::remove_file(path))?;
        }
    }
    if fs::read_dir(folder)?.next().is_none() {
        gone(fs::remove_dir(folder))?;
    }
    Ok(())
}

fn ours(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    name.starts_with("terminal-")
        && name.split_once('.').is_some_and(|(_, end)| ENDS.contains(&end))
}

fn gone(removed: io::Result<()>) -> io::Result<()> {
    removed.or_else(|e| if e.kind() == ErrorKind::NotFound { Ok(()) } else { Err(e) })
}

/// Another place is always another file, also for Windows, which does not tell large letters
/// from small ones. No place can lead out of the folder.
fn file_name(place: &str) -> Option<String> {
    let mut name = String::from("terminal-");
    for byte in place.bytes() {
        match byte {
            b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' => name.push(byte.into()),
            other => name.push_str(&format!("%{other:02X}")),
        }
    }
    (!place.is_empty() && name.len() <= 200).then(|| name + "." + ENDS[0])
}

fn read(all: &str) -> Option<Kept> {
    let (first, text) = all.split_once('\n')?;
    let parts: Vec<_> = first.strip_prefix(FORM)?.strip_prefix(' ')?.split(' ').collect();
    let [at, cut, of] = parts[..] else { return None };
    let cut = match cut {
        "0" => false,
        "1" => true,
        _ => return None,
    };
    let whole = of == format!("{:016x}", sum(text)) && text.len() <= LARGEST && only_text(text);
    whole.then_some(Kept { at: at.parse().ok()?, cut, text: text.into() })
}

/// Letters, new lines and the commands for colours. A terminal answers none of these, so a
/// text that is shown again can say nothing to a program.
fn only_text(text: &str) -> bool {
    let mut rest = text.chars();
    while let Some(c) = rest.next() {
        if c == '\n' || !c.is_control() {
            continue;
        }
        if c != '\x1b' || rest.next() != Some('[') {
            return false;
        }
        loop {
            match rest.next() {
                Some('0'..='9' | ';') => {}
                Some('m') => break,
                _ => return false,
            }
        }
    }
    true
}

/// FNV-1a: tells a damaged file, and is no protection against one that was made on purpose.
fn sum(text: &str) -> u64 {
    text.bytes()
        .fold(0xcbf2_9ce4_8422_2325, |sum, b| (sum ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}
