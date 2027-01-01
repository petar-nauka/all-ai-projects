//! What the user sees first: one mark for each session, two numbers for each project, the
//! overview with what waits for him on top, and one notice for one event.
//!
//! The caller tells the library what the sources said ([`Overview::claude`],
//! [`Overview::codex`], [`Overview::account`], [`Overview::task`]) and asks it for the
//! picture. It starts nothing, shows nothing, sends nothing and has no clock. It holds no
//! name, no question and no email: only numbers, states and the id of an account.

mod mark;
mod overview;
mod sources;
mod words;

pub use mark::{Class, End, For, Look, Mark, State};
pub use overview::{
    Colour, Counts, Entry, Group, Heard, Kept, Kind, Notice, Overview, Place, What,
};
pub use sources::{Conversation, Diagnostic, LastTurn, Server, Turn, diagnostic};

/// Milliseconds since 1970.
pub type Time = i64;
