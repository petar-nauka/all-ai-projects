//! The files of Project Harness for a project, from a copy inside the program. What a level holds is
//! what the starter of the repository writes, byte for byte. A file that is there is never replaced,
//! and a folder with instructions of its own gets nothing.
//!
//! No window, no clock and no network: the day comes from the caller, and so does the bin. Nothing is
//! started, also not Python.
#![cfg(windows)]

mod fault;
mod git;
mod kept;
mod look;
mod made;
mod python;
mod shelf;
mod write;

pub use desk_files::{Bin, NotTaken, Root};
pub use fault::{Fault, Why};
pub use kept::{FILE, Offers};
pub use look::{Foreign, Listed, Row, Stands, There, look};
pub use made::{About, Level, Made, files};
pub use python::is_python;
pub use shelf::copy_for_sessions;
pub use write::{Back, Pressed, Put, Stayed, Still, back, plan, remains, still, write};

/// Of the copy in `project-harness/`.
pub const VERSION: &str = "0.4.0";

/// The copy, by its paths with `/`.
const COPY: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/copy.rs"));

fn copied(path: &str) -> Option<&'static str> {
    COPY.iter().find(|(name, _)| *name == path).map(|(_, text)| *text)
}
