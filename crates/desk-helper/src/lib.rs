//! A helper: one written task goes to one model of Ollama Cloud, and its answer comes back as a text.
//! Here are the prices, the request, and the ledger that holds the most for a day. Who may ask, with
//! which key and for which project is not decided here. See README.md.
#![cfg(windows)]

mod ledger;
mod prices;
mod send;

pub use desk_web::{Patience, Server};
pub use ledger::{About, Cost, DAY, End, How, Ledger, NotOpened, Past, Second, Spent, past};
pub use prices::{MODELS, Model, READ_ON, model};
pub use send::{Came, Ended, OLLAMA, PATIENCE, Task, left_of_plan, send};

/// So many tokens an answer may have, when the session names no other number.
pub const MOST: u32 = 8_000;
/// And never more than this.
pub const LARGEST_MOST: u32 = 32_000;
/// The longest task, in bytes.
pub const LONGEST_TASK: usize = 100_000;
