//! Whether there is a newer version of the program at GitHub. One request, for the latest release of
//! one repository; what comes back is read as a number and as a short text, and nothing else of it is
//! used: no address, no file. Nothing is downloaded, and nothing here begins by itself or by a clock.
//!
//! The same for the newest OpenCode at npm, of which only the number is read.
//!
//! `ask` asks through `desk-web`; `read` and `when` touch neither the network nor the clock.

mod ask;
mod read;
mod when;

pub use ask::{Answer, Patience, Repository, Server, ask, ask_opencode};
pub use read::{News, Release, Version, read};
pub use when::{DAY, End, FOUR_HOURS, due, end_of};
