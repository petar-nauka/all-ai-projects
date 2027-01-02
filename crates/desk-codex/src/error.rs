use crate::message::Reviewer;
use crate::server::End;
use std::fmt;
use std::path::PathBuf;

/// The texts hold no part of a conversation, except `Refused` and `DidNotStart`, which
/// carry the words of Codex itself: these are for the window and not for a log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The program or the folder is not a full path such as `C:\folder\name`.
    NotAFullPath(PathBuf),
    ProgramMissing(PathBuf),
    /// Only `.exe` is started. Windows runs `.cmd` and `.bat` through `cmd.exe`, which
    /// reads the arguments again as a command text.
    NotAnExe(PathBuf),
    FolderMissing(PathBuf),
    /// Windows refused to start the program or to put it into its group.
    Windows(String),
    /// The program ended before the first exchange was over.
    DidNotStart(End),
    /// The library was not tried with this version and nobody has let it in, or the server does not name
    /// one. The server is ended. The plain Codex in a terminal can be offered instead.
    Version(Option<String>),
    /// No answer to this call in time. The server still runs, and an answer that comes
    /// later is given as an unknown message.
    NoAnswer(&'static str),
    /// Codex answered this call with an error.
    Refused {
        call: &'static str,
        code: i64,
        message: String,
    },
    /// The answer to this call does not have the form that the library was written for.
    Form(&'static str),
    /// Codex opened the conversation, but with another reviewer of the approvals than the
    /// one asked for. An organisation can demand that. No turn was started.
    OtherReviewer {
        conversation: String,
        asked: Reviewer,
    },
    /// Nothing waits under this number: it was answered, or Codex withdrew it.
    NotWaiting,
    /// A "yes" is no answer to this one: see [`Approval::can_accept`](crate::Approval::can_accept).
    CannotAccept,
    /// The server has ended.
    Ended,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAFullPath(p) => write!(f, "not a full path: {}", p.display()),
            Self::ProgramMissing(p) => write!(f, "there is no such program: {}", p.display()),
            Self::NotAnExe(p) => write!(f, "only an .exe can be started: {}", p.display()),
            Self::FolderMissing(p) => write!(f, "there is no such folder: {}", p.display()),
            Self::Windows(text) => f.write_str(text),
            Self::DidNotStart(end) => write!(f, "the server ended at its start: {end:?}"),
            Self::Version(Some(v)) => write!(f, "not written for version {v} of Codex"),
            Self::Version(None) => f.write_str("the server does not name its version"),
            Self::NoAnswer(call) => write!(f, "no answer in time to {call}"),
            Self::Refused { call, code, message } => write!(f, "{call}: {message} ({code})"),
            Self::Form(call) => write!(f, "the answer to {call} has an unknown form"),
            Self::OtherReviewer { .. } => f.write_str("approvals would go to another reviewer"),
            Self::NotWaiting => f.write_str("no such request waits"),
            Self::CannotAccept => f.write_str("this request takes no yes from here"),
            Self::Ended => f.write_str("the server has ended"),
        }
    }
}

impl std::error::Error for Error {}
