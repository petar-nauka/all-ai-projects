//! What each project costs, by day: how long it was worked on, by how many sessions, and the tokens and
//! the money of each. It holds numbers, the names of accounts in the database and the names of models;
//! no name of a project, of a session or of a person, no text, no path and no email.
//!
//! [`Costs`] is told the running totals of the conversations and keeps what has come since the last
//! time. The hours come from the record of the days, `desk-day`. The form of the file and its reasons:
//! `work/2027-01-01-day-and-cost/form.md`.
#![cfg(windows)]

mod costs;
mod form;
mod sum;

pub use costs::{Costs, Otherwise, Says, Task, Total, Trouble, Who};
pub use form::{Day, File, Since, Spent, Undated, Worked};
pub use sum::Sum;

/// How a panel tells what its conversation in a place has used. It is called while the conversation is
/// held, so it may only hand the word on.
pub type Uses = std::sync::Arc<dyn Fn(&str, Says) + Send + Sync>;

/// The name of the file in the folder of the data.
pub const FILE: &str = "project-costs.json";
/// So many days are kept, with today.
pub const DAYS: i64 = 31;
