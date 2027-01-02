use std::time::Duration;
use std::{fmt, io};
use windows_sys::Win32::Foundation::{ERROR_SHARING_VIOLATION, GetLastError};

/// Why something was not done. The file is then as it was.
#[derive(Debug)]
pub enum SecretError {
    NoName,
    LongName,
    /// A new line or another sign that is not drawn stands in the note.
    BadNote,
    LongNote,
    /// The value itself stands in the name, the address or the note. Sessions are told all three.
    ValueInNote,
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
    /// The values are locked by a password, and it was not given or its time is over.
    Locked,
    WrongPassword,
    /// Too many wrong ones: so long nothing is tried.
    Wait(Duration),
    /// A new password with too few signs.
    ShortPassword,
    /// The new password was not typed twice the same.
    PasswordsDiffer,
    /// There is a lock already.
    HasLock,
    /// There is no lock.
    NoLock,
    /// Windows Hello is not set up here, or it cannot be used for this.
    HelloUnfit,
    /// He closed the question of Windows Hello.
    HelloCancelled,
    /// Windows Hello did not open them, with this number of Windows or 0. The password still does.
    HelloRefused(u32),
    /// The secret with this number was changed outside of this program: its name, its projects, its
    /// mark or its value. The value is not given.
    Altered(i64),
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
            Self::BadNote => "the note holds a sign that cannot be kept",
            Self::LongNote => "the note is too long",
            Self::ValueInNote => "the value stands in the name, the address or the note",
            Self::NameTaken => "another secret has this name",
            Self::NoValue => "the value is missing",
            Self::LongValue => "the value is too long",
            Self::BadValue => "the value holds a sign that cannot be kept",
            Self::NoSecret => "there is no such secret",
            Self::NotOpened => "Windows does not open the file of the secrets for this user",
            Self::Damaged => "the file of the secrets is damaged",
            Self::Newer => "a newer version wrote the file of the secrets",
            Self::Opens => "the file of the secrets opens",
            Self::Locked => "the secrets are locked",
            Self::WrongPassword => "the password is wrong",
            Self::Wait(_) => "too many wrong passwords: wait",
            Self::ShortPassword => "the password is too short",
            Self::PasswordsDiffer => "the two passwords differ",
            Self::HasLock => "the secrets have a lock already",
            Self::NoLock => "the secrets have no lock",
            Self::HelloUnfit => "Windows Hello cannot be used for this here",
            Self::HelloCancelled => "the question of Windows Hello was closed",
            Self::HelloRefused(_) => "Windows Hello did not open the secrets",
            Self::Altered(number) => {
                return write!(f, "the secret {number} was changed outside of this program");
            }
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
