//! Where the trial window puts what is deleted. By hand it is the Recycle Bin of Windows; started
//! by a script, never.
use desk_files_bridge::{Bin, FileError, NotTaken, WindowsBin};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::{fs, io};

/// A folder in place of the Recycle Bin, for the tests.
const BIN_VARIABLE: &str = "DESK_FILES_TRIAL_BIN";

pub enum Place {
    Windows(WindowsBin),
    Folder(PathBuf),
    /// A script set a data folder and forgot the bin.
    Nowhere,
}

pub fn place(script: bool) -> Place {
    choose(std::env::var_os(BIN_VARIABLE), script)
}

fn choose(folder: Option<OsString>, script: bool) -> Place {
    match folder {
        Some(folder) if !folder.is_empty() => Place::Folder(folder.into()),
        None if !script => Place::Windows(WindowsBin),
        _ => Place::Nowhere,
    }
}

impl Bin for Place {
    fn take(&self, path: &Path) -> Result<(), NotTaken> {
        match self {
            Self::Windows(bin) => bin.take(path),
            Self::Folder(folder) => stand_in(folder, path),
            Self::Nowhere => Err(NotTaken::NoBin),
        }
    }
}

/// Moves the thing into the folder under a number, and beside it writes where it was. A file
/// beside the folder, `… отговор.txt`, makes it answer as Windows can, with one word.
fn stand_in(folder: &Path, path: &Path) -> Result<(), NotTaken> {
    let done = |to: &Path, from: &Path| {
        fs::rename(from, to).map_err(|e| NotTaken::Failed(FileError::from(e)))
    };
    let to = |number: usize| folder.join(format!("{number:03}"));
    let number = (0..).find(|n| !to(*n).exists()).unwrap_or(0);
    let answer = format!("{} отговор.txt", folder.display());
    match fs::read_to_string(answer).unwrap_or_default().trim() {
        "няма кошче" => Err(NotTaken::NoBin),
        "отказва" => Err(NotTaken::Failed(FileError::AccessDenied)),
        "половината" => {
            let first = fs::read_dir(path).ok().and_then(|mut all| all.next()?.ok());
            if let Some(first) = first {
                done(&to(number), &first.path())?;
            }
            Err(NotTaken::Failed(FileError::AccessDenied))
        }
        "мълчи" => {
            done(&to(number), path)?;
            Err(NotTaken::Unsure)
        }
        "бавно" => {
            std::thread::sleep(std::time::Duration::from_secs(1));
            done(&to(number), path)
        }
        "" => {
            done(&to(number), path)?;
            let was = path.to_string_lossy();
            fs::write(folder.join(format!("{number:03} беше.txt")), was.as_bytes())
                .map_err(|e| NotTaken::Failed(e.into()))
        }
        other => Err(NotTaken::Failed(FileError::Other(io::Error::other(other.to_owned())))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_script_never_gets_the_bin_of_windows() {
        for (folder, script) in [(None, true), (Some(""), true), (Some(""), false)] {
            let place = choose(folder.map(OsString::from), script);
            assert!(matches!(place, Place::Nowhere), "{folder:?}");
            assert!(matches!(place.take(Path::new("а.md")), Err(NotTaken::NoBin)));
        }
        for script in [true, false] {
            assert!(matches!(choose(Some("кошче".into()), script), Place::Folder(_)));
        }
        assert!(matches!(choose(None, false), Place::Windows(_)));
    }
}
