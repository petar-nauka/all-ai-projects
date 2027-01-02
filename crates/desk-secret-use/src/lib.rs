//! A session runs one command with a secret in it and does not see the secret. See README.md.
#![cfg(windows)]

mod alone;
mod client;
mod command;
mod line;
mod mcp;
mod names;
mod question;
mod record;
mod refusal;
mod replace;
mod room;
mod told;
mod uses;
mod win;
mod wire;

pub use client::{desk_helper, desk_mcp, desk_secret};
pub use command::Piece;
pub use desk_helper::{self as helper, Patience, Server};
pub use mcp::{
    BEFORE_SHORT, McpKey, McpLook, McpPlaces, McpSeen, McpServer, McpTrouble, McpWay, line_of,
    short_of, words_of,
};
pub use question::{Answer, NO, News, ONCE, Question, UNTIL_THE_END, Use};
pub use record::{Allowed, How, Wanted, What, Written, past_uses};
pub use refusal::{LONGEST_COMMAND, Refusal, Unreadable};
pub use told::{Gives, told};
pub use uses::{
    BeforeStart, ForClaude, ForCodex, KeySaid, McpKept, RunningServer, StartMark, Starting,
};
pub use uses::{
    Choices, HelperGone, HelperNews, HelperQuestion, HelperSetup, HelperUse, HelperYes, Look,
    NoHelp, Own, OwnAnswer, OwnTask,
};
pub use uses::{Group, LARGEST_OUTPUT, PATIENCE, Running, Session, Setup, Uses, Window, Word};
pub use wire::{REFUSED, VARIABLE};
