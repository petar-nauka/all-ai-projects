//! The Rust half of a managed Codex session: starts `codex app-server`, speaks its protocol
//! over standard input and output, and gives every request for approval to the caller.
//!
//! Written against the description that Codex 0.180.0 gives of itself. The names of the
//! protocol are all in `message.rs` and in the calls of `server.rs`; `tests/description.rs`
//! compares them with the Codex that is installed.

#![cfg(windows)]

mod error;
mod known;
mod message;
mod past;
mod review;
mod server;
mod win;

pub use error::Error;
pub use known::{describes_ours, is_known, is_newer, missing};
pub use message::{
    Account, Approval, Approvals, Asked, Cause, Choice, Conversation, ConversationState, Credits,
    Decision, Effort, Event, Found, KNOWN_NOTIFICATIONS, KNOWN_REQUESTS, Kind, Limit, Message,
    Model, Named, Part, Question, RequestId, Reviewer, Rules, Sandbox, Settings, Skill, Spending,
    Tokens, TurnEnd, Unknown, Window,
};
pub use past::{Origin, PAST_PAGE, Past, PastPage, PastTalk};
pub use review::{Finding, Piece, Review, Target};
pub use server::{CHECKED_VERSIONS, Codex, ENDED_BY_DESK, End, Me, Start, State};
pub use win::{Job, open_address, start as start_whole};
