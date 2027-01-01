//! The folder in which a server starts: empty, ours, and closed to writing.
//!
//! Many programs look in the folder where they start for what they are to run: npm for `node_modules` and `.npmrc`,
//! Python for a module, `cmd.exe` for a program. In the folder of a project a session could put something there,
//! and it would get the key in place of the server that he has seen. npm looks in the folders above too, up to the
//! first one with a `package.json` or with `node_modules`. So both stand here and hold nothing.
use crate::win;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

const PLACE: &str = "mcp-room";
/// uv looks above for the last one.
const FILES: [(&str, &str); 2] = [("package.json", "{}\n"), ("uv.toml", "")];
const PACKAGES: &str = "node_modules";
/// A folder that is not as it was made is left as it is, and another one is taken.
const MOST: u32 = 50;
const FOLDER: u32 = 0x0200_0000; // FILE_FLAG_BACKUP_SEMANTICS: a folder can be opened.
const READS: u32 = 1;
const READS_WRITES: u32 = 3;
/// "Access is denied". Windows looks at this before it looks who holds the file.
const NOT_ALLOWED: i32 = 5;

/// While this is there nobody renames the folder, removes it or removes what is in it.
#[derive(Debug)]
pub(crate) struct Room {
    pub path: PathBuf,
    _held: Vec<File>,
}

impl Room {
    /// `data`: the data folder of the window.
    pub fn at(data: &Path) -> io::Result<Self> {
        // Of two that start at once the second would find a folder that is only half made.
        static ALONE: Mutex<()> = Mutex::new(());
        let _alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
        let place = data.join(PLACE);
        fs::create_dir_all(&place)?;
        let mut last = io::Error::other("no folder for the servers can be made");
        for number in 1..=MOST {
            let path = place.join(number.to_string());
            match fs::create_dir(&path) {
                Ok(()) => fill(&path)?,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e),
            }
            // Held first and looked at then.
            match hold(&path).and_then(|held| is_as_made(&path).map(|()| held)) {
                Ok(held) => return Ok(Self { path, _held: held }),
                Err(e) => last = e,
            }
        }
        Err(last)
    }
}

fn fill(path: &Path) -> io::Result<()> {
    for (name, text) in FILES {
        fs::write(path.join(name), text)?;
    }
    fs::create_dir(path.join(PACKAGES))?;
    win::close_to_writing(path)
}

fn hold(path: &Path) -> io::Result<Vec<File>> {
    let open = |path: &Path, others| {
        OpenOptions::new().read(true).share_mode(others).custom_flags(FOLDER).open(path)
    };
    // What a program that starts here opens its folder with has to go beside this.
    let mut held = vec![open(path, READS_WRITES)?, open(&path.join(PACKAGES), READS_WRITES)?];
    for (name, _) in FILES {
        held.push(open(&path.join(name), READS)?);
    }
    Ok(held)
}

/// Only what `fill` has put there, and closed.
fn is_as_made(path: &Path) -> io::Result<()> {
    let names = |folder: &Path| -> io::Result<Vec<OsString>> {
        let mut all: Vec<_> =
            fs::read_dir(folder)?.map(|one| Ok(one?.file_name())).collect::<io::Result<_>>()?;
        all.sort();
        Ok(all)
    };
    let own = |path: &Path| fs::symlink_metadata(path).is_ok_and(|a| !a.file_type().is_symlink());
    let same = |(name, text): (&str, &str)| {
        fs::read(path.join(name)).is_ok_and(|now| now == text.as_bytes())
    };
    let packages = path.join(PACKAGES);
    let good = names(path)? == [PACKAGES, FILES[0].0, FILES[1].0]
        && own(path)
        && own(&packages)
        && names(&packages)?.is_empty()
        && FILES.into_iter().all(same)
        && is_closed(path)
        && is_closed(&packages)
        && FILES.iter().all(|(name, _)| {
            let to_write = OpenOptions::new().append(true).open(path.join(name));
            to_write.is_err_and(|e| e.raw_os_error() == Some(NOT_ALLOWED))
        });
    if good { Ok(()) } else { Err(io::Error::other("the folder is not as it was made")) }
}

/// Windows is asked by trying it.
fn is_closed(folder: &Path) -> bool {
    let trial = folder.join("closed");
    match OpenOptions::new().write(true).create_new(true).open(&trial) {
        Ok(file) => {
            drop(file);
            let _ = fs::remove_file(&trial);
            false
        }
        Err(e) => e.raw_os_error() == Some(NOT_ALLOWED),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_writes_in_it_and_the_same_one_is_taken_again() {
        let data = tempfile::tempdir().unwrap();
        let room = Room::at(data.path()).unwrap();
        for name in ["node.cmd", ".npmrc", r"node_modules\stock-mcp", "package.json"] {
            assert!(fs::write(room.path.join(name), "x").is_err(), "{name}");
        }
        assert!(fs::create_dir(room.path.join(r"node_modules\stock-mcp")).is_err());
        assert!(fs::rename(&room.path, data.path().join("away")).is_err(), "it is held");
        assert!(fs::remove_file(room.path.join("package.json")).is_err(), "it is held");
        assert_eq!(Room::at(data.path()).unwrap().path, room.path);
    }

    #[test]
    fn one_that_somebody_has_made_or_changed_is_not_taken() {
        let data = tempfile::tempdir().unwrap();
        let first = data.path().join(PLACE).join("1");
        fs::create_dir_all(first.join(PACKAGES).join("stock-mcp")).unwrap();
        // The second holds what it should, and is open to writing.
        let second = data.path().join(PLACE).join("2");
        fs::create_dir_all(second.join(PACKAGES)).unwrap();
        for (name, text) in FILES {
            fs::write(second.join(name), text).unwrap();
        }
        let room = Room::at(data.path()).unwrap();
        assert_eq!(room.path, data.path().join(PLACE).join("3"));
        assert!(first.join(PACKAGES).join("stock-mcp").exists(), "nothing of it is removed");
        drop(room);
        // Without what stands in it npm would look above.
        fs::remove_file(data.path().join(PLACE).join(r"3\package.json")).unwrap();
        assert_eq!(Room::at(data.path()).unwrap().path, data.path().join(PLACE).join("4"));
    }
}
