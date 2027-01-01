//! The record of a day: when each session worked, waited for the user and only ran. It holds hours,
//! numbers and states, and no name and no text of anyone. [`Recorder`] writes a line at each change
//! and, while a program runs, once a minute a sign that the window lives; [`count`] makes the sums
//! of a day from its lines. What nobody saw is not counted: a gap between two signs is a gap.
#![cfg(windows)]

mod clock;
mod count;
mod record;

pub use clock::{Clock, Date, Windows};
pub use count::{Counted, Ended, Ends, Gap, GapWhy, Session, count};
pub use record::{Is, Now, Recorder};

/// In milliseconds since 1970, in universal time.
pub type Time = i64;

/// How often [`Recorder::tick`] is to be called.
pub const SIGN: std::time::Duration = std::time::Duration::from_secs(60);
/// Between two lines there is no more than this while the window lives. What is longer is not
/// counted: the computer slept, or the program was gone.
pub const LONGEST: Time = 120_000;
/// So many days are kept, with today.
pub const DAYS: i64 = 14;
