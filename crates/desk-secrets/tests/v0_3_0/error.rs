use std::{fmt, io};
use windows_sys::Win32::Foundation::{ERROR_SHARING_VIOLATION, GetLastError};

/// Why something was not done. The file is then as it was.
#[derive(Debug)]
pub enum SecretError {
    NoName,
    LongName,
    /// Another secret has this name, in any case of the letters.
    NameTaken,
    NoValue,
    LongValue,
    /// A sign with the number zero, at which Windows ends a text.
    BadValue,
    /// There is no secret with this number, or not any more.
    NoSecret,
    /// Windows does not open the file: another user or another Windows made it, or the password of
    /// Windows was reset.
    NotOpened,
    /// The file is not what this program wrote.
    Damaged,
    /// A newer version of the program wrote the file.
    Newer,
    /// The file opens, so there is nothing to put aside.
    Opens,
    /// Another program holds the file, or the clipboard.
    Busy,
    Disk(io::Error),
    /// Windows refused, with this number.
    Windows(u32),
}

impl fmt::Display for SecretError {
    /// Without a name and without a value: this may stand in a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoName => "the name is missing",
            Self::LongName => "the name is too long",
            Self::NameTaken => "another secret has this name",
            Self::NoValue => "the value is missing",
            Self::LongValue => "the value is too long",
            Self::BadValue => "the value holds a sign that cannot be kept",
            Self::NoSecret => "there is no such secret",
            Self::NotOpened => "Windows does not open the file of the secrets for this user",
            Self::Damaged => "the file of the secrets is damaged",
            Self::Newer => "a newer version wrote the file of the secrets",
            Self::Opens => "the file of the secrets opens",
            Self::Busy => "another program is using it",
            Self::Disk(e) => return write!(f, "the file of the secrets: {e}"),
            Self::Windows(code) => return write!(f, "Windows refused: {code:#010x}"),
        })
    }
}

impl std::error::Error for SecretError {}

impl From<io::Error> for SecretError {
    fn from(e: io::Error) -> Self {
        if e.raw_os_error() == Some(ERROR_SHARING_VIOLATION as i32) {
            return Self::Busy;
        }
        Self::Disk(e)
    }
}

/// What Windows said last.
pub(crate) fn refused() -> SecretError {
    // SAFETY: the call takes nothing.
    SecretError::Windows(unsafe { GetLastError() })
}
