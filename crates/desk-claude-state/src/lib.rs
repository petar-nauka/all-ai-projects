//! What the Claude Code sessions of Project Desk are doing, said by Claude Code itself.
//!
//! Claude Code can run a program at its own events ("hooks"). [`Listener::expect`] gives the
//! arguments that make one start of it run `desk-claude-event`; that program hands the event
//! over a pipe to the [`Listener`], and the events become a [`State`]. By the same pipe comes how
//! much of the limits is used, when the person has let it: see `limits`. Nothing is written into
//! the folder of an account, and no text of a conversation is passed on.

#![cfg(windows)]

mod board;
mod hand_over;
mod limits;
mod listener;
mod message;
mod settings;
mod win;

pub use board::{Change, Counts, End, For, Standing, State, Ticket};
pub use hand_over::{end_in_time, hand_over};
pub use limits::{LIMITS_PROGRAM, Used, Window, condense_limits, pipe_of};
pub use listener::{Hearing, Listener};
pub use message::condense;
pub use settings::{EVENTS, INTERRUPT_SINCE};

/// The longest that the small program stays, whatever happens. Claude Code waits for it.
///
/// It stays so long only when Project Desk is there and does not answer; when it is not
/// there, the program ends at once. With half a second events were lost while all
/// processors were busy.
pub const LONGEST: std::time::Duration = std::time::Duration::from_secs(2);
