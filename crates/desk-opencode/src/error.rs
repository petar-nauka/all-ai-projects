use std::fmt;
use std::path::PathBuf;

/// The texts hold no part of a conversation, except `Refused`, which carries the words of OpenCode:
/// it is for the window and not for a log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Not a full path of something that is there: the program, the project or our own folder.
    NotThere(PathBuf),
    /// Settings of an organisation are on this computer. They would win over ours, so nothing is started.
    Managed(&'static str),
    /// OpenCode takes this folder for a project of Mercurial, and runs a file `hg.cmd` that lies in it.
    Mercurial(PathBuf),
    /// Not the version that was tried. It is ended before a conversation is opened.
    Version(Option<String>),
    /// The copy that the host fetched is not what it was. Nothing was started.
    Changed,
    Windows(String),
    NoAnswer(&'static str),
    Refused {
        call: &'static str,
        message: String,
    },
    /// The answer to this call does not have the form that the library was written for.
    Form(&'static str),
    /// A turn goes on: a second message has to wait.
    TurnGoesOn,
    /// Nothing waits under this number.
    NotWaiting,
    /// It was stopped, or it ended, before the call was over.
    Ended,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotThere(p) => write!(f, "not there, or not a full path: {}", p.display()),
            Self::Managed(what) => write!(f, "settings of an organisation: {what}"),
            Self::Mercurial(p) => write!(f, "a project of Mercurial: {}", p.display()),
            Self::Version(Some(v)) => write!(f, "not written for version {v} of OpenCode"),
            Self::Version(None) => f.write_str("OpenCode does not name its version"),
            Self::Changed => f.write_str("the copy of OpenCode was changed"),
            Self::Windows(text) => f.write_str(text),
            Self::NoAnswer(call) => write!(f, "no answer in time to {call}"),
            Self::Refused { call, message } => write!(f, "{call}: {message}"),
            Self::Form(call) => write!(f, "the answer to {call} has an unknown form"),
            Self::TurnGoesOn => f.write_str("a turn goes on"),
            Self::NotWaiting => f.write_str("no such request waits"),
            Self::Ended => f.write_str("OpenCode has ended"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Windows(e.to_string())
    }
}
