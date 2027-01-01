use crate::error::missing;
use crate::{FileError, Kind};
use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};
use windows_sys::Win32::Storage::FileSystem::MoveFileExW;

/// A folder that the caller allowed. Everything else in this library happens inside one.
///
/// Every path given to a method is relative to the root. `..`, a full path and a link or
/// junction that leads out are refused. The empty path is the root itself.
#[derive(Debug, Clone)]
pub struct Root {
    /// The real path with `\\?\` in front, so paths over 260 characters work.
    real: PathBuf,
}

impl Root {
    pub fn open(folder: &Path) -> Result<Self, FileError> {
        let real = folder.canonicalize()?;
        if !real.is_dir() {
            return Err(FileError::NotAFolder);
        }
        Ok(Self { real })
    }

    /// Makes one folder. The folder that holds it must exist.
    pub fn create_folder(&self, path: &Path) -> Result<(), FileError> {
        let (parent, name) = self.place(path)?;
        Ok(fs::create_dir(parent.join(usable(name)?))?)
    }

    /// Makes an empty file.
    pub fn create_file(&self, path: &Path) -> Result<(), FileError> {
        let (parent, name) = self.place(path)?;
        let file = parent.join(usable(name)?);
        OpenOptions::new().write(true).create_new(true).open(file)?;
        Ok(())
    }

    /// Renames or moves inside the root. A link is renamed itself, not what it points to.
    pub fn rename(&self, from: &Path, to: &Path) -> Result<(), FileError> {
        let (from_parent, from_name) = self.place(from)?;
        let (to_parent, to_name) = self.place(to)?;
        let (from, to) = (from_parent.join(from_name), to_parent.join(usable(to_name)?));
        // Without the flag to replace, Windows itself refuses a name that is taken.
        // SAFETY: both paths end with a zero and live until the call returns.
        let done = unsafe { MoveFileExW(wide(&from).as_ptr(), wide(&to).as_ptr(), 0) };
        if done == 0 {
            return Err(io::Error::last_os_error().into());
        }
        Ok(())
    }

    /// The real path of something that exists, after all links, if it is inside the root.
    pub(crate) fn existing(&self, path: &Path) -> Result<PathBuf, FileError> {
        let full = self.join(&parts(path)?);
        let parent = full.parent().unwrap_or(&self.real);
        let real = full.canonicalize().map_err(|e| missing(e.into(), parent))?;
        if !real.starts_with(&self.real) {
            return Err(FileError::OutsideRoot);
        }
        Ok(real)
    }

    /// Whether this real path is the root or lies in it.
    pub(crate) fn holds(&self, real: &Path) -> bool {
        real.starts_with(&self.real)
    }

    /// The whole path of something that is there, by the names from the root down to it, as other
    /// programs write it. A link is named itself, not what it leads to. The empty path is the root.
    pub fn whole_path(&self, path: &Path) -> Result<PathBuf, FileError> {
        let names = parts(path)?;
        if !names.is_empty() {
            let (parent, name) = self.place(path)?;
            fs::symlink_metadata(parent.join(name))?;
        }
        plain(&self.join(&names))
    }

    /// The names from the root down to this real path, which lies in it.
    pub(crate) fn below<'a>(&self, real: &'a Path) -> impl Iterator<Item = &'a OsStr> + use<'a> {
        real.strip_prefix(&self.real).unwrap_or(real).iter()
    }

    /// Whether the root is this real folder or lies in it.
    pub(crate) fn lies_in(&self, real: &Path) -> bool {
        self.real.starts_with(real)
    }

    /// The real folder that holds `path`, and the last name in it, which may not exist.
    pub(crate) fn place<'a>(&self, path: &'a Path) -> Result<(PathBuf, &'a OsStr), FileError> {
        let parts = parts(path)?;
        let (name, parents) = parts.split_last().ok_or(FileError::BadName)?;
        let parent = self.existing(&parents.iter().collect::<PathBuf>()).map_err(|e| match e {
            FileError::NotFound => FileError::FolderGone,
            e => e,
        })?;
        if !parent.is_dir() {
            return Err(FileError::NotAFolder);
        }
        Ok((parent, name))
    }

    fn join(&self, parts: &[&OsStr]) -> PathBuf {
        let mut full = self.real.clone();
        full.extend(parts);
        full
    }
}

pub(crate) fn parts(path: &Path) -> Result<Vec<&OsStr>, FileError> {
    let mut parts = vec![];
    for part in path.components() {
        match part {
            // A colon names a hidden stream of a file.
            Component::Normal(name) if name.encode_wide().any(|c| c == u16::from(b':')) => {
                return Err(FileError::BadName);
            }
            Component::Normal(name) => parts.push(name),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(FileError::OutsideRoot);
            }
        }
    }
    Ok(parts)
}

/// Refuses names that Explorer and most programs could not open again. The `\\?\` form would
/// let them through.
pub(crate) fn usable(name: &OsStr) -> Result<&OsStr, FileError> {
    let text = name.to_str().ok_or(FileError::BadName)?;
    let stem = text.split('.').next().unwrap_or("").trim_end().to_uppercase();
    let numbered = |s: &str| {
        s.strip_prefix("COM").or(s.strip_prefix("LPT")).is_some_and(|n| {
            matches!(n, "¹" | "²" | "³") || (n.len() == 1 && n.as_bytes()[0].is_ascii_digit())
        })
    };
    let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$");
    if text.is_empty()
        || text.ends_with(['.', ' '])
        || text.contains(|c: char| c < ' ' || r#"<>:"/\|?*"#.contains(c))
        || device
        || numbered(&stem)
    {
        return Err(FileError::BadName);
    }
    Ok(name)
}

/// A real path as other programs write it, without the `\\?\` in front.
pub(crate) fn plain(real: &Path) -> Result<PathBuf, FileError> {
    let whole = real.to_str().ok_or(FileError::BadName)?;
    Ok(match whole.strip_prefix(r"\\?\UNC\") {
        Some(rest) => format!(r"\\{rest}").into(),
        None => whole.strip_prefix(r"\\?\").unwrap_or(whole).into(),
    })
}

pub(crate) fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain([0]).collect()
}

/// Links are recognised first: a junction is also a folder.
pub(crate) fn kind(t: fs::FileType) -> Kind {
    if t.is_symlink() {
        Kind::Link
    } else if t.is_dir() {
        Kind::Folder
    } else {
        Kind::File
    }
}
