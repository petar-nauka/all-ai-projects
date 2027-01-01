use crate::Version;
use std::{fmt, io, path::Path};

/// Why a file operation was not done. In every case the files on disk are as they were.
#[derive(Debug)]
pub enum FileError {
    /// The path leaves the root, by itself or through a link or junction.
    OutsideRoot,
    /// The name cannot be used for a file or folder in Windows.
    BadName,
    /// The file or folder is not there; its parent folder is.
    NotFound,
    /// The folder that should hold it is gone, or the drive is.
    FolderGone,
    NotAFolder,
    NotAFile,
    /// Nothing is replaced by creating or renaming.
    AlreadyExists,
    ReadOnly,
    /// Another program holds the file.
    Locked,
    AccessDenied,
    DiskFull,
    /// The file is not UTF-8, so it cannot be saved as edited text.
    NotUtf8,
    /// Not a picture of a kind that is given.
    NotAPicture,
    /// Over the limit of the caller.
    TooLarge,
    /// So many drafts, or so much on disk, as the caller allows.
    TooMany,
    /// A draft that is not as it was written.
    Damaged,
    /// The folder for the drafts lies inside a project.
    InsideRoot,
    /// The file on disk is not the version that was read. Nothing was written.
    Conflict {
        read: Version,
        on_disk: Version,
    },
    Other(io::Error),
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::OutsideRoot => "the path leads outside the allowed folder",
            Self::BadName => "the name cannot be used in Windows",
            Self::NotFound => "the file or folder is not there",
            Self::FolderGone => "the folder that holds it is not there",
            Self::NotAFolder => "this is not a folder",
            Self::NotAFile => "this is not a file",
            Self::AlreadyExists => "something with this name exists",
            Self::ReadOnly => "the file is read-only",
            Self::Locked => "another program holds the file",
            Self::AccessDenied => "Windows denies access",
            Self::DiskFull => "the disk is full",
            Self::NotUtf8 => "the file is not UTF-8 text",
            Self::NotAPicture => "the file is not a PNG, JPEG, GIF or WebP picture",
            Self::TooMany => "there are too many drafts",
            Self::Damaged => "the draft is damaged",
            Self::InsideRoot => "the folder for the drafts is inside a project",
            Self::TooLarge => "the file is too large",
            Self::Conflict { .. } => "the file was changed on disk after it was read",
            Self::Other(e) => return write!(f, "{e}"),
        })
    }
}

impl std::error::Error for FileError {}

impl From<io::Error> for FileError {
    fn from(e: io::Error) -> Self {
        // Windows error codes, winerror.h
        match e.raw_os_error() {
            Some(2) => Self::NotFound,
            Some(3 | 15 | 21 | 53 | 67) => Self::FolderGone,
            Some(5) => Self::AccessDenied,
            Some(32 | 33 | 1175) => Self::Locked,
            Some(39 | 112) => Self::DiskFull,
            Some(80 | 183) => Self::AlreadyExists,
            Some(123) => Self::BadName,
            Some(267) => Self::NotAFolder,
            _ if e.kind() == io::ErrorKind::StorageFull => Self::DiskFull,
            _ => Self::Other(e),
        }
    }
}

/// Windows reports a missing file in a missing folder in more than one way.
pub(crate) fn missing(e: FileError, parent: &Path) -> FileError {
    match e {
        FileError::NotFound if !parent.is_dir() => FileError::FolderGone,
        e => e,
    }
}
