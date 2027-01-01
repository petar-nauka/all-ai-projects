use std::{fmt, io};

pub(crate) type Result<T> = std::result::Result<T, ShortcutError>;

/// Why there is no shortcut, or not the wanted one. What was there is then as it was.
#[derive(Debug)]
pub enum ShortcutError {
    /// The name of the shortcut or the one for Windows cannot be such a name.
    BadName,
    /// The folder or the program is not a whole path.
    NotWhole,
    /// The given folder is not there. It is not made.
    NoSuchFolder,
    /// There is no such program, so a shortcut to it would open nothing.
    NoProgram,
    /// Something of this name is there that this library did not make.
    NotOurs,
    /// Windows keeps another path than the given one, as with one that is too long.
    NotKept,
    Disk(io::Error),
    /// Windows refused, with this number.
    Windows(i32),
}

impl fmt::Display for ShortcutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BadName => "this cannot be the name of a shortcut",
            Self::NotWhole => "the path is not a whole one",
            Self::NoSuchFolder => "the folder for the shortcut is not there",
            Self::NoProgram => "the program for the shortcut is not there",
            Self::NotOurs => "another file has the name of the shortcut",
            Self::NotKept => "Windows does not keep this path in a shortcut",
            Self::Disk(e) => return write!(f, "the file of the shortcut: {e}"),
            Self::Windows(code) => return write!(f, "Windows refused: {code:#010x}"),
        })
    }
}

impl std::error::Error for ShortcutError {}

impl From<io::Error> for ShortcutError {
    fn from(e: io::Error) -> Self {
        Self::Disk(e)
    }
}

impl From<windows::core::Error> for ShortcutError {
    fn from(e: windows::core::Error) -> Self {
        Self::Windows(e.code().0)
    }
}
