use crate::error::missing;
use crate::root::{usable, wide};
use crate::text::{compose, new_text};
use crate::{FileError, LineEndings, Root, Version};
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{PoisonError, RwLock, RwLockReadGuard};
use std::time::SystemTime;
use windows_sys::Win32::Storage::FileSystem::{
    FILE_SHARE_DELETE, FILE_SHARE_READ, MoveFileExW, ReplaceFileW,
};

impl Root {
    /// Saves edited text over the version that was read, and gives the version for the next
    /// save. If the file on disk is another version, nothing is written: `Conflict`.
    pub fn save(&self, file: &Path, read: &Version, text: &str) -> Result<Version, FileError> {
        self.save_with(file, read, text, |f, bytes| {
            f.write_all(bytes)?;
            f.sync_all()
        })
    }

    /// Makes a new file with a text, for example a copy beside a file that was changed on disk.
    /// It replaces nothing. `Mixed` and `None` give `\n`.
    pub fn create_text(
        &self,
        path: &Path,
        text: &str,
        bom: bool,
        endings: LineEndings,
    ) -> Result<Version, FileError> {
        self.create_text_with(path, text, bom, endings, |f, bytes| {
            f.write_all(bytes)?;
            f.sync_all()
        })
    }

    fn create_text_with(
        &self,
        path: &Path,
        text: &str,
        bom: bool,
        endings: LineEndings,
        write: impl FnOnce(&mut File, &[u8]) -> io::Result<()>,
    ) -> Result<Version, FileError> {
        let (parent, name) = self.place(path)?;
        let target = parent.join(usable(name)?);
        let bytes = new_text(text, bom, endings).into_bytes();
        let (mut temp, mut out) = Temp::create(&parent)?;
        write(&mut out, &bytes)?;
        let modified = written_at(&out);
        drop(out);
        // Without the flag to replace, Windows itself refuses a name that is taken.
        // SAFETY: both paths end with a zero and live until the call returns.
        if unsafe { MoveFileExW(wide(&temp.path).as_ptr(), wide(&target).as_ptr(), 0) } == 0 {
            return Err(io::Error::last_os_error().into());
        }
        temp.keep = true; // it has its real name now
        Ok(Version::of(&bytes, modified))
    }

    fn save_with(
        &self,
        file: &Path,
        read: &Version,
        text: &str,
        write: impl FnOnce(&mut File, &[u8]) -> io::Result<()>,
    ) -> Result<Version, FileError> {
        let target = self.existing(file)?;
        let parent = target.parent().ok_or(FileError::NotAFile)?;
        let about = target.metadata()?;
        if !about.is_file() {
            return Err(FileError::NotAFile);
        }
        if about.permissions().readonly() {
            return Err(FileError::ReadOnly);
        }
        // While this is open no other program can open the file for writing, so what is
        // compared here is what gets replaced below. It may still be renamed or deleted.
        let mut held = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_DELETE)
            .open(&target)
            .map_err(|e| missing(e.into(), parent))?;
        let mut old = vec![];
        held.read_to_end(&mut old)?;
        let on_disk = Version::of(&old, held.metadata()?.modified().ok());
        if on_disk != *read {
            return Err(FileError::Conflict { read: read.clone(), on_disk });
        }
        let old_text = std::str::from_utf8(&old).map_err(|_| FileError::NotUtf8)?;
        let new = compose(old_text, text).into_bytes();
        if new == old {
            return Ok(on_disk);
        }

        let (mut temp, mut out) = Temp::create(parent)?;
        write(&mut out, &new)?;
        let modified = written_at(&out);
        drop(out);
        replace(&target, &mut temp)?;
        drop(held);
        Ok(Version::of(&new, modified))
    }
}

/// Asked before the file has its real name. Afterwards another program could have written in it,
/// and its time would be taken for ours.
fn written_at(file: &File) -> Option<SystemTime> {
    file.metadata().and_then(|m| m.modified()).ok()
}

/// Puts the finished file in the place of the old one in one step. Windows carries over the
/// date of creation, the rights, the attributes and the extra streams of the old file.
fn replace(target: &Path, temp: &mut Temp) -> Result<(), FileError> {
    let (to, from) = (wide(target), wide(&temp.path));
    let none = std::ptr::null();
    let _alone = REPLACING.write().unwrap_or_else(PoisonError::into_inner);
    // SAFETY: both paths end with a zero and live until the call returns.
    if unsafe { ReplaceFileW(to.as_ptr(), from.as_ptr(), none, 0, none.cast(), none.cast()) } != 0 {
        temp.keep = true; // it has the name of the target now
        return Ok(());
    }
    let error = io::Error::last_os_error();
    // Documented for error 1176: the old file can be gone and the new one still under its
    // temporary name. Then the new text is the only copy and is never deleted.
    if matches!(target.try_exists(), Ok(false)) && temp.path.exists() {
        temp.keep = true;
        if fs::rename(&temp.path, target).is_ok() {
            return Ok(());
        }
    }
    Err(error.into())
}

/// Held for the short time in which one file takes the place of another. Windows first gives the
/// old one a name like `а.md~RF1a67.TMP`, and a folder read just then would show that name and
/// not the file.
static REPLACING: RwLock<()> = RwLock::new(());

/// While this is kept, no save of this program is between the two names. For a short reading.
pub(crate) fn no_replacing() -> RwLockReadGuard<'static, ()> {
    REPLACING.read().unwrap_or_else(PoisonError::into_inner)
}

fn temp_prefix() -> String {
    format!(".desk-{}-", std::process::id())
}

/// Whether this is the name of a file that a save of this program is writing just now. One that
/// an earlier program left behind has another number, and is shown.
pub(crate) fn of_a_save(name: &OsStr) -> bool {
    name.to_str().is_some_and(|name| name.starts_with(".desk-") && name.starts_with(&temp_prefix()))
}

/// A file beside the target that is deleted when the save does not reach its end.
pub(crate) struct Temp {
    pub(crate) path: PathBuf,
    pub(crate) keep: bool,
}

impl Temp {
    pub(crate) fn create(folder: &Path) -> Result<(Self, File), FileError> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = folder.join(format!("{}{n}.tmp", temp_prefix()));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => return Ok((Self { path, keep: false }, file)),
                // Left by an earlier program that had the same number and was killed.
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        }
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        if !self.keep {
            let _ = fs::remove_file(&self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Opened;

    /// Simulated: the write itself reports the error, after half of the text is out.
    #[test]
    fn a_write_that_fails_leaves_the_original_and_nothing_else() {
        for (code, full) in [(112, true), (1117, false)] {
            let dir = tempfile::tempdir().unwrap();
            fs::write(dir.path().join("а.md"), "старо\r\n").unwrap();
            let root = Root::open(dir.path()).unwrap();
            let Opened::Text(read) = root.read(Path::new("а.md"), 1000).unwrap() else { panic!() };
            let got =
                root.save_with(Path::new("а.md"), &read.version, "ново\n", |f, bytes| {
                    f.write_all(&bytes[..bytes.len() / 2])?;
                    Err(io::Error::from_raw_os_error(code))
                });
            assert_eq!(matches!(got, Err(FileError::DiskFull)), full, "{got:?}");
            assert!(got.is_err());
            assert_eq!(fs::read_to_string(dir.path().join("а.md")).unwrap(), "старо\r\n");
            assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
            root.save(Path::new("а.md"), &read.version, "ново\n").unwrap();
        }
    }

    /// Simulated as above: a new file that could not be written does not stay behind.
    #[test]
    fn a_new_text_that_fails_leaves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let root = Root::open(dir.path()).unwrap();
        let got = root.create_text_with(
            Path::new("а.md"),
            "ново\n",
            false,
            LineEndings::Lf,
            |f, bytes| {
                f.write_all(&bytes[..bytes.len() / 2])?;
                Err(io::Error::from_raw_os_error(112))
            },
        );
        assert!(matches!(got, Err(FileError::DiskFull)), "{got:?}");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    /// Another program cannot write between the comparison and the replacement.
    #[test]
    fn the_file_is_held_while_the_new_text_is_written() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("а.md");
        fs::write(&file, "1\n").unwrap();
        let root = Root::open(dir.path()).unwrap();
        let Opened::Text(read) = root.read(Path::new("а.md"), 1000).unwrap() else { panic!() };
        root.save_with(Path::new("а.md"), &read.version, "2\n", |f, bytes| {
            assert_eq!(fs::write(&file, "чуждо").unwrap_err().raw_os_error(), Some(32));
            assert_eq!(fs::read_to_string(&file).unwrap(), "1\n");
            f.write_all(bytes)
        })
        .unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "2\n");
    }
}
