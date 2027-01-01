use std::fmt;
use std::path::PathBuf;

/// Why a program was not started, or why a session did not do what it was asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PtyError {
    /// The program or the folder is not a full path such as `C:\folder\name`.
    NotAFullPath(PathBuf),
    ProgramMissing(PathBuf),
    /// Only `.exe` is started. Windows runs `.cmd` and `.bat` through `cmd.exe`, which
    /// reads the arguments again as a command text.
    NotAnExe(PathBuf),
    FolderMissing(PathBuf),
    /// A zero character inside an argument.
    BadArgument,
    /// The variable with this name is empty-named, holds `=` or a zero character, or is
    /// given twice. Its value is never part of the error.
    BadVariable(String),
    BadSize,
    /// The program has ended; there is nothing to write to or to resize.
    Ended,
    /// Windows refused. `code` is its error number.
    Windows {
        what: &'static str,
        code: i32,
    },
}

impl PtyError {
    pub(crate) fn last(what: &'static str) -> Self {
        let code = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
        Self::Windows { what, code }
    }
}

impl fmt::Display for PtyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAFullPath(p) => write!(f, "not a full path: {}", p.display()),
            Self::ProgramMissing(p) => write!(f, "there is no such program: {}", p.display()),
            Self::NotAnExe(p) => write!(f, "only an .exe can be started: {}", p.display()),
            Self::FolderMissing(p) => write!(f, "there is no such folder: {}", p.display()),
            Self::BadArgument => f.write_str("an argument holds a zero character"),
            Self::BadVariable(name) => write!(f, "the variable {name:?} cannot be passed on"),
            Self::BadSize => f.write_str("the size must be between 1 and 32767"),
            Self::Ended => f.write_str("the program has ended"),
            Self::Windows { what, code } => {
                let text = std::io::Error::from_raw_os_error(*code);
                write!(f, "{what}: {text}")
            }
        }
    }
}

impl std::error::Error for PtyError {}
