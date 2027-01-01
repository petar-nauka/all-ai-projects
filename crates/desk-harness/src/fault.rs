use desk_files::FileError;
use serde::Serialize;

/// Why nothing was done. The words are for the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Fault {
    /// The one who decides has no name, or a too long one.
    Owner,
    /// Not a day as `2027-01-02`.
    Day,
    /// The folder is not as it was when the list was shown: it has instructions now, or is set up.
    /// What the press had made was taken back, but for `left`.
    Changed {
        left: Vec<String>,
    },
    /// The folder of the project does not open.
    Folder {
        why: Why,
    },
    /// This one was not written, and what the press had made was taken back, but for `left`.
    File {
        path: String,
        why: Why,
        left: Vec<String>,
    },
    /// The small file of the program does not open, or was written by a later version.
    Damaged,
    Newer,
    /// Windows did not write or read a file of the program.
    Disk {
        said: String,
    },
    /// Something else lies in the copy for the sessions.
    Copy {
        path: String,
    },
}

/// What the disk said of one file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "is", rename_all = "kebab-case")]
pub enum Why {
    /// A folder on the way is a link to another place.
    Link,
    /// Where a folder should be, there is a file.
    NoFolder,
    Gone,
    Denied,
    Locked,
    Full,
    ReadOnly,
    /// It was changed since.
    Changed,
    /// There is no bin for this drive, or it does not take it.
    NoBin,
    TooLong,
    /// A `.gitignore` that keeps something out of Git that is there now.
    Guards,
    /// It is gone, and nobody said that it lies in the bin.
    Unsure,
    Other {
        said: String,
    },
}

impl Fault {
    pub(crate) fn changed() -> Self {
        Self::Changed { left: vec![] }
    }
}

impl From<FileError> for Why {
    fn from(e: FileError) -> Self {
        match e {
            FileError::OutsideRoot => Self::Link,
            FileError::NotAFolder => Self::NoFolder,
            FileError::NotFound | FileError::FolderGone => Self::Gone,
            FileError::AccessDenied => Self::Denied,
            FileError::Locked => Self::Locked,
            FileError::DiskFull => Self::Full,
            FileError::ReadOnly => Self::ReadOnly,
            FileError::Conflict { .. } => Self::Changed,
            e => Self::Other { said: e.to_string() },
        }
    }
}
