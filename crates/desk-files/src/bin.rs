//! A file or a folder goes to a bin, from which it can be brought back. Nothing here deletes.
use crate::error::missing;
use crate::root::{kind, parts, plain, usable};
use crate::{FileError, Kind, Root};
use std::fs::{self, Metadata, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Component, Path, PathBuf};
use windows_sys::Win32::Storage::FileSystem::{
    DELETE, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
};

/// Where deleted things go. This library has none of its own: the program gives that of Windows,
/// and a test gives a folder.
pub trait Bin {
    /// Takes one file, folder or link, whole. `path` is as other programs write it. A link goes
    /// itself, and not what it leads to. What cannot be put in the bin is left where it is: a bin
    /// never deletes for good.
    fn take(&self, path: &Path) -> Result<(), NotTaken>;
}

/// Why a bin did not take a thing.
#[derive(Debug)]
pub enum NotTaken {
    /// There is no bin for this drive, it is switched off, or the thing is too large for it.
    NoBin,
    /// The path is longer than the bin takes.
    TooLong,
    /// It was taken away, and nobody said that it lies in the bin.
    Unsure,
    Failed(FileError),
}

/// What goes, to be said before it does. A folder does not count itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Goes {
    pub kind: Kind,
    pub files: usize,
    pub folders: usize,
    /// Links and junctions. Nothing behind them is counted or touched.
    pub links: usize,
}

/// Why something was not deleted. All is where it was, except after `Partly` and `Unsure`.
#[derive(Debug)]
pub enum NotGone {
    Not(FileError),
    /// This one, inside the folder, stands in the way. The path begins with that of the folder.
    Inside {
        path: PathBuf,
        why: Box<FileError>,
    },
    /// The folder of a project, a folder that holds one, or `.git`.
    Kept,
    /// Something else would go than what was asked about. This is how it is now.
    Changed(Goes),
    NoBin,
    TooLong,
    /// A part of the folder went, and this is what is left.
    Partly(Goes),
    /// It is gone, and nobody said that it lies in the bin.
    Unsure,
}

impl From<FileError> for NotGone {
    fn from(e: FileError) -> Self {
        Self::Not(e)
    }
}

impl Root {
    /// What would go with `path`. The folders of the `projects` stay, and so does every folder
    /// that holds one.
    pub fn what_goes(&self, path: &Path, projects: &[Root]) -> Result<Goes, NotGone> {
        self.count(&self.goer(path, projects)?, path, |_, _| Ok(()))
    }

    /// Gives `path` to the bin, if it is still what `asked` says and nothing in it stands in the
    /// way. That is looked at before anything is moved, so that a folder stays whole or goes whole.
    pub fn to_bin(
        &self,
        path: &Path,
        asked: &Goes,
        projects: &[Root],
        bin: &dyn Bin,
    ) -> Result<(), NotGone> {
        let full = self.goer(path, projects)?;
        let now = self.count(&full, path, may_go)?;
        if now != *asked {
            return Err(NotGone::Changed(now));
        }
        let Err(why) = bin.take(&for_the_shell(&full)?) else { return Ok(()) };
        // What the bin says is not enough: what is on the disk is told.
        match self.count(&full, path, |_, _| Ok(())) {
            Err(NotGone::Not(FileError::NotFound | FileError::FolderGone)) => Err(NotGone::Unsure),
            Ok(left)
                if left.files < now.files
                    || left.folders < now.folders
                    || left.links < now.links =>
            {
                Err(NotGone::Partly(left))
            }
            _ => Err(match why {
                NotTaken::NoBin => NotGone::NoBin,
                NotTaken::TooLong => NotGone::TooLong,
                NotTaken::Unsure => NotGone::Unsure,
                NotTaken::Failed(e) => NotGone::Not(e),
            }),
        }
    }

    /// The thing itself, under its real name, in a real folder inside the root.
    fn goer(&self, path: &Path, projects: &[Root]) -> Result<PathBuf, NotGone> {
        if parts(path)?.is_empty() {
            return Err(NotGone::Kept);
        }
        let (parent, name) = self.place(path)?;
        let mut full = parent.join(name);
        let about = full.symlink_metadata().map_err(|e| missing(e.into(), &parent))?;
        if kind(about.file_type()) != Kind::Link {
            // A short name, `GIT~1`, would hide the real one.
            full = full.canonicalize().map_err(FileError::from)?;
        }
        let git = full.file_name().is_some_and(|name| name.eq_ignore_ascii_case(".git"));
        if git || projects.iter().chain([self]).any(|project| project.lies_in(&full)) {
            return Err(NotGone::Kept);
        }
        for_the_shell(&full)?;
        Ok(full)
    }

    /// Counts what is there and shows each thing to `look`. No link is entered.
    fn count(
        &self,
        full: &Path,
        path: &Path,
        look: fn(&Path, &Metadata) -> Result<(), FileError>,
    ) -> Result<Goes, NotGone> {
        let about = full.symlink_metadata().map_err(FileError::from)?;
        look(full, &about)?;
        let mut goes = Goes { kind: kind(about.file_type()), files: 0, folders: 0, links: 0 };
        match goes.kind {
            Kind::File => goes.files = 1,
            Kind::Link => goes.links = 1,
            Kind::Folder => {
                let mut folders = vec![full.to_path_buf()];
                while let Some(folder) = folders.pop() {
                    let inside = |at: &Path, why: FileError| match at.strip_prefix(full) {
                        Ok(rest) if !rest.as_os_str().is_empty() => {
                            NotGone::Inside { path: path.join(rest), why: why.into() }
                        }
                        _ => NotGone::Not(why),
                    };
                    let entries = fs::read_dir(&folder).map_err(|e| inside(&folder, e.into()))?;
                    for entry in entries {
                        let entry = entry.map_err(|e| inside(&folder, e.into()))?;
                        let at = entry.path();
                        let about = entry.metadata().map_err(|e| inside(&at, e.into()))?;
                        look(&at, &about).map_err(|e| inside(&at, e))?;
                        match kind(about.file_type()) {
                            Kind::File => goes.files += 1,
                            Kind::Link => goes.links += 1,
                            Kind::Folder => {
                                goes.folders += 1;
                                folders.push(at);
                            }
                        }
                    }
                }
            }
        }
        Ok(goes)
    }
}

/// Asks Windows whether this one could be moved away now. Nothing is changed by the question.
fn may_go(full: &Path, about: &Metadata) -> Result<(), FileError> {
    // On a folder this mark means something else, and does not keep it.
    if about.is_file() && about.permissions().readonly() {
        return Err(FileError::ReadOnly);
    }
    OpenOptions::new()
        .access_mode(DELETE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(full)?;
    Ok(())
}

/// The path without `\\?\`. The shell reads such a path its own way: a name that ends with a dot
/// or a space becomes another name, so a path with one is refused.
fn for_the_shell(full: &Path) -> Result<PathBuf, FileError> {
    let path = plain(full)?;
    for part in path.components() {
        if let Component::Normal(name) = part {
            usable(name)?;
        }
    }
    Ok(path)
}
