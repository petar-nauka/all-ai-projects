//! Runs a program inside a Windows pseudo-console (ConPTY): keys go in, screen output
//! comes out, and the program ends together with everything it started.
//!
//! The caller gives the whole of what the program gets: the executable, the arguments as
//! a list, the folder, every variable and the size. Nothing is added from this process.

#![cfg(windows)]

mod command;
mod error;
mod session;
mod win;

pub use command::{Size, Start};
pub use error::PtyError;
pub use session::{ENDED_BY_DESK, Event, Session, State};
