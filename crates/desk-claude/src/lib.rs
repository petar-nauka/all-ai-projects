//! Holds one conversation with Claude Code in the mode in which it draws no screen: starts the
//! program, sends a text, gives what comes back, gives every request for permission to the
//! caller, stops a turn and ends the program with everything it started.
//!
//! **Not yet tried with a real Claude Code.** The form of each line is from the pages and the
//! source; `message.rs` says from which. It sets no variable, reads none of the computer, and
//! writes no log. `Debug` of what it gives never shows a word of a conversation.

#![cfg(windows)]

mod about;
mod error;
mod message;
mod picture;
mod program;
mod win;

pub use about::{
    About, Command, Denied, Limit, Model, Of, Percent, Usage, background_of, commands_of, mode_of,
};
pub use error::Error;
pub use message::{
    Answer, Block, Broken, Decision, Event, KNOWN_NOTICES, Message, Notice, Permission, RequestId,
    Retry, Speaker, Started, StreamPart, TextPart, Tokens, TurnEnd, Unknown,
};
pub use picture::Picture;
pub use program::{Choice, Claude, Conversation, ENDED_BY_DESK, End, Mode, Start, State};
