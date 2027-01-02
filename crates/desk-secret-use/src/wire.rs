//! What goes through the pipe. The session's side sends one request; the window's side answers with
//! parts, each a kind, a length and bytes. No part ever holds a value.
use serde::{Deserialize, Serialize};

/// The variable that the window gives to a session: the name of the pipe, a space, the word.
pub const VARIABLE: &str = "PROJECT_DESK_SESSION";

/// The code of `desk-secret` when the command was not run or was stopped, and of `desk-helper` when
/// there is no answer.
pub const REFUSED: i32 = 125;

/// The code of `desk-helper` when the answer is not whole. What came of it is printed.
pub const CUT: i32 = 3;

pub(crate) const LONGEST_REQUEST: usize = 256 * 1024;

/// The largest piece that goes to a server at once.
pub(crate) const LONGEST_PIECE: usize = 64 * 1024;

#[derive(Serialize, Deserialize)]
pub(crate) struct Request {
    pub word: String,
    pub asks: Asks,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Asks {
    List,
    /// The names in the `.env` files of a folder of the project, without the values.
    Names {
        folder: Option<String>,
    },
    Run {
        /// The variable, and the name or the number of the secret.
        secrets: Vec<(String, String)>,
        /// The program and its arguments.
        command: Vec<String>,
        /// Where the asker stands. Only to tell it when the command runs elsewhere.
        folder: String,
    },
    /// The models that the user has ticked, and what is left of the day.
    Helpers,
    Help {
        model: String,
        task: String,
        /// The most tokens of the answer.
        most: u32,
        think: bool,
    },
    /// An MCP server of the list. After this request the pipe stays open: what the client sends goes in
    /// pieces to the server, each with its length before it, and one of length 0 is the end.
    Serve {
        server: i64,
        /// Of a session of Codex: see `StartMark`.
        mark: Option<String>,
    },
}

impl Asks {
    pub fn is_of_a_helper(&self) -> bool {
        matches!(self, Self::Helpers | Self::Help { .. })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Kind {
    Output = 1,
    Errors = 2,
    /// A line of `desk-secret` itself.
    Note = 3,
    /// The last part: the code of the command.
    Exit = 4,
    /// The last part: why there is none.
    Refused = 5,
}

impl Kind {
    pub fn of(byte: u8) -> Option<Self> {
        [Self::Output, Self::Errors, Self::Note, Self::Exit, Self::Refused]
            .into_iter()
            .find(|kind| *kind as u8 == byte)
    }
}

pub(crate) fn part(kind: Kind, bytes: &[u8]) -> Vec<u8> {
    let mut part = Vec::with_capacity(bytes.len() + 5);
    part.push(kind as u8);
    part.extend((bytes.len() as u32).to_le_bytes());
    part.extend(bytes);
    part
}
