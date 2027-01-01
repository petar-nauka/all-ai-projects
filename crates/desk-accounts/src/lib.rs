//! Before a session works: is the account behind it still the one that the user confirmed?
//!
//! The caller asks the client and hands over the text of the answer ([`read_claude`],
//! [`read_codex`]), what the user confirmed ([`Confirmed`]) and the names of the variables of
//! the process. [`check`] answers go on, ask or hold, and why.
//!
//! This library starts no program, opens no file and reads no token or key. It never
//! proposes another account.

mod check;
mod login;
mod read;
mod variables;

pub use check::{Answer, Difference, Finding, Question, Session, Verdict, check};
pub use login::{BadRecord, Confirmed, Login, Shown, Way};
pub use read::{Gap, LARGEST_ANSWER, Now, read_claude, read_codex};
pub use variables::{EXPECTED, PAYERS, Payer, Source, What, payers_among};

use serde::{Deserialize, Serialize};

/// The program that does the work. The names are those of the profile of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Client {
    ClaudeCode,
    Codex,
}
