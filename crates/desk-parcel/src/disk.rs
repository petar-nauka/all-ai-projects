//! What a disk has room for, and how a file gets its name.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Component, Path, PathBuf, Prefix};
use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_HIDDEN, FILE_FLAG_NO_BUFFERING, GetDiskFreeSpaceExW, GetVolumeInformationW,
    GetVolumePathNameW, MOVEFILE_WRITE_THROUGH, MoveFileExW, SetFileAttributesW,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    /// Free for this user, in bytes.
    pub free: u64,
    /// The largest file that it takes, when it has such a limit.
    pub most: Option<u64>,
    /// The same for two folders on one disk.
    pub volume: PathBuf,
}

/// The disks of Windows, or a stand-in that fails when a test wants it.
pub trait Disk {
    fn room(&self, folder: &Path) -> io::Result<Room>;
    /// Asked before each writing.
    fn takes(&self, _bytes: u64) -> io::Result<()> {
        Ok(())
    }
    /// Asked before each name that changes.
    fn moves(&self, _to: &Path) -> io::Result<()> {
        Ok(())
    }
}

pub struct Windows;

impl Disk for Windows {
    fn room(&self, folder: &Path) -> io::Result<Room> {
        let folder = wide(&folder.canonicalize()?);
        let mut free = 0;
        let mut volume = [0_u16; 1024];
        let mut kind = [0_u16; 64];
        // SAFETY: all names end with 0, the lengths are those of the arrays, and everything lives
        // through the calls. What may be null is null.
        unsafe {
            done(GetDiskFreeSpaceExW(
                folder.as_ptr(),
                &mut free,
                ptr::null_mut(),
                ptr::null_mut(),
            ))?;
            done(GetVolumePathNameW(folder.as_ptr(), volume.as_mut_ptr(), volume.len() as u32))?;
            done(GetVolumeInformationW(
                volume.as_ptr(),
                ptr::null_mut(),
                0,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                kind.as_mut_ptr(),
                kind.len() as u32,
            ))?;
        }
        let text = |of: &[u16]| {
            std::ffi::OsString::from_wide(of.split(|c| *c == 0).next().unwrap_or_default())
        };
        // One byte less than 4 GB, by the form of FAT32.
        let most = ["FAT32", "FAT"].iter().any(|k| text(&kind) == **k).then_some(u32::MAX.into());
        Ok(Room { free, most, volume: text(&volume).into() })
    }
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain([0]).collect()
}

fn done(answer: i32) -> io::Result<()> {
    if answer == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}

/// The whole path in the way in which Windows takes one of any length.
fn long(path: &Path) -> io::Result<Vec<u16>> {
    let path = std::path::absolute(path)?;
    let begin = match path.components().next() {
        Some(Component::Prefix(p)) => p.kind(),
        _ => return Err(ErrorKind::InvalidFilename.into()),
    };
    let mut long = std::ffi::OsString::new();
    match begin {
        Prefix::Disk(_) => {
            long.push(r"\\?\");
            long.push(&path);
        }
        Prefix::UNC(..) => {
            let rest: Vec<u16> = path.as_os_str().encode_wide().skip(2).collect();
            long.push(r"\\?\UNC\");
            long.push(std::ffi::OsString::from_wide(&rest));
        }
        _ => long.push(&path),
    }
    Ok(wide(Path::new(&long)))
}

/// Not shown in Explorer, as Git makes its own folder.
pub fn hide(path: &Path) -> io::Result<()> {
    let path = long(path)?;
    // SAFETY: the name ends with 0 and lives through the call.
    done(unsafe { SetFileAttributesW(path.as_ptr(), FILE_ATTRIBUTE_HIDDEN) })
}

/// Gives a file its name, on the same disk. One that is there already stays, and it is an error.
pub fn name(from: &Path, to: &Path) -> io::Result<()> {
    let (from, to) = (long(from)?, long(to)?);
    // SAFETY: both names end with 0 and live through the call.
    done(unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), 0) })
}

/// The same, and waits until the disk has it: he may pull it out right after.
pub fn name_for_good(from: &Path, to: &Path) -> io::Result<()> {
    let (from, to) = (long(from)?, long(to)?);
    // SAFETY: as above.
    done(unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), MOVEFILE_WRITE_THROUGH) })
}

/// Waits until these files are on the disk itself and not only in the memory of Windows. Several
/// at once, because a disk takes them faster so.
pub fn settle(files: &[PathBuf]) -> io::Result<()> {
    const AT_ONCE: usize = 16;
    let next = AtomicUsize::new(0);
    let some = || {
        while let Some(file) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
            OpenOptions::new().write(true).open(file)?.sync_all()?;
        }
        Ok(())
    };
    std::thread::scope(|scope| {
        let all: Vec<_> = (0..AT_ONCE.min(files.len())).map(|_| scope.spawn(some)).collect();
        let failed = || Err(io::Error::from(ErrorKind::Other));
        all.into_iter().try_for_each(|one| one.join().unwrap_or_else(|_| failed()))
    })
}

/// Writes a small file of our own whole, in the place of the earlier one.
pub fn put(path: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::create_dir_all(path.parent().unwrap_or(path))?;
    let new = path.with_extension("new");
    let mut file = File::create(&new)?;
    file.write_all(bytes)?;
    // On the disk before it takes the name: also after a loss of power it is whole.
    file.sync_all()?;
    drop(file);
    fs::rename(&new, path)
}

/// A file that is written, on a disk that may stop taking.
pub struct Guarded<'a> {
    pub file: File,
    pub disk: &'a dyn Disk,
}

impl Write for Guarded<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.disk.takes(bytes.len() as u64)?;
        self.file.write(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

impl Seek for Guarded<'_> {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.file.seek(to)
    }
}

const PIECE: usize = 1024 * 1024;
/// Every disk of today reads from a multiple of this, into memory that begins at one.
const STEP: usize = 4096;

/// Reads what is on the disk itself and not what Windows still remembers of the writing. So a
/// stick that only says that it wrote is found out.
pub struct FromDisk {
    file: File,
    len: u64,
    at: u64,
    memory: Vec<u8>,
    /// Where the good memory begins, what part of the file is in it, and how much.
    begin: usize,
    holds: u64,
    filled: usize,
}

impl FromDisk {
    /// Nothing when this disk does not allow it, as some on a network.
    fn open(path: &Path) -> io::Result<Self> {
        let file = OpenOptions::new().read(true).custom_flags(FILE_FLAG_NO_BUFFERING).open(path)?;
        let len = file.metadata()?.len();
        let memory = vec![0; PIECE + STEP];
        let begin = memory.as_ptr().align_offset(STEP);
        let mut new = Self { file, len, at: 0, memory, begin, holds: 0, filled: 0 };
        new.fill()?;
        Ok(new)
    }

    fn fill(&mut self) -> io::Result<()> {
        self.holds = self.at - self.at % STEP as u64;
        self.filled = 0;
        self.file.seek(SeekFrom::Start(self.holds))?;
        self.filled = self.file.read(&mut self.memory[self.begin..self.begin + PIECE])?;
        Ok(())
    }
}

impl Read for FromDisk {
    fn read(&mut self, to: &mut [u8]) -> io::Result<usize> {
        if self.at >= self.len || to.is_empty() {
            return Ok(0);
        }
        if !(self.holds..self.holds + self.filled as u64).contains(&self.at) {
            self.fill()?;
        }
        let from = (self.at - self.holds) as usize;
        let n = self.filled.saturating_sub(from).min(to.len());
        to[..n].copy_from_slice(&self.memory[self.begin + from..self.begin + from + n]);
        self.at += n as u64;
        Ok(n)
    }
}

impl Seek for FromDisk {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let to = match to {
            SeekFrom::Start(at) => Some(at),
            SeekFrom::End(by) => self.len.checked_add_signed(by),
            SeekFrom::Current(by) => self.at.checked_add_signed(by),
        };
        self.at = to.ok_or(ErrorKind::InvalidInput)?;
        Ok(self.at)
    }
}

pub trait ReadSeek: Read + Seek {}
impl<T: Read + Seek> ReadSeek for T {}

/// The file, read from the disk itself where that is possible.
pub fn read(path: &Path) -> io::Result<Box<dyn ReadSeek>> {
    match FromDisk::open(path) {
        Ok(file) => Ok(Box::new(file)),
        Err(e) if e.kind() == ErrorKind::NotFound => Err(e),
        Err(_) => Ok(Box::new(File::open(path)?)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_disk_of_the_tests_has_room() {
        let t = tempfile::tempdir().unwrap();
        let room = Windows.room(t.path()).unwrap();
        assert!(room.free > 0 && room.volume.is_absolute(), "{room:?}");
        assert!(Windows.room(&t.path().join("няма")).is_err());
    }

    #[test]
    fn a_name_that_is_taken_is_not_taken_again() {
        let t = tempfile::tempdir().unwrap();
        let [a, b, c] = ["а", "б", "в"].map(|n| t.path().join(n));
        fs::write(&a, "1").unwrap();
        fs::write(&b, "2").unwrap();
        assert_eq!(name(&a, &b).unwrap_err().kind(), ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&b).unwrap(), b"2");
        name(&a, &c).unwrap();
        assert!(!a.exists() && c.exists());
    }

    #[test]
    fn what_is_read_from_the_disk_itself_is_the_same() {
        let t = tempfile::tempdir().unwrap();
        let path = t.path().join("а");
        for len in [0, 1, STEP - 1, STEP, STEP + 1, PIECE, PIECE + 5, 3 * PIECE + 77] {
            let bytes: Vec<u8> = (0..len).map(|n| (n * 31 % 251) as u8).collect();
            fs::write(&path, &bytes).unwrap();
            let mut from = FromDisk::open(&path).unwrap();
            let mut read = vec![];
            from.read_to_end(&mut read).unwrap();
            assert!(read == bytes, "{len}");
            for at in [len / 2, len.saturating_sub(3), 0] {
                from.seek(SeekFrom::Start(at as u64)).unwrap();
                let mut some = vec![];
                from.by_ref().take(10).read_to_end(&mut some).unwrap();
                assert_eq!(some, bytes[at..(at + 10).min(len)], "{len} at {at}");
            }
        }
    }
}
