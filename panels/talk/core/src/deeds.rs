//! What a turn left behind, for whoever has to know it without reading the conversation: each
//! writing and each command, told once when it ended ([`Deed`]), and of one message how its turn
//! ended, with the last answer ([`outcome`]). Nothing here is made up: what the program did not say
//! has a word of its own. None of this goes into a log.

use crate::view::{Entry, Own, Sent};
use desk_words::text;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

/// Something that a session did, when it ended. Only of what happens now: a conversation that is
/// opened again tells nothing of what stands in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Deed {
    /// When its turn began, in milliseconds since 1970: the same for all that one turn did.
    pub turn: u64,
    /// When it ended, in the same.
    pub at: u64,
    /// A helper of the program did it.
    pub helper: bool,
    pub act: Act,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "is", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Act {
    Ran {
        /// Whole, as the program gave it.
        command: String,
        folder: String,
        /// When it was first seen, which can be before the person allowed it.
        began: u64,
        end: Ran,
        /// Only a number that the program gave as such.
        code: Option<i64>,
    },
    /// Told only when it ended well.
    Wrote { files: Vec<Wrote> },
    /// A tool may have taken the conversation to another folder, or back. From then on nobody knows
    /// where its commands run: `folder` of [`Act::Ran`] is where it began. Told whatever came of the tool.
    Moved,
}

/// How a command ended. Only the first two say something of the command itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Ran {
    Good,
    Failed,
    /// By the person, or by the program itself: it did not run.
    Refused,
    Interrupted,
    /// It goes on, and how it ends is not told.
    Background,
    /// Nobody said it.
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Wrote {
    /// As the program gave it.
    pub path: String,
    pub how: How,
    /// Where a file that was moved is now.
    pub to: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum How {
    Made,
    Changed,
    Deleted,
    Moved,
    /// It was written whole, and whether it was there before is not said.
    Whole,
}

/// By what a message is found again: whoever sends it gives it a name of its own, and
/// [`outcome`] is asked by it. It stays with the message, also on the disk. The program never gets
/// it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    pub name: String,
    /// Its turn ended at a limit of the account.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub limit: bool,
}

impl Mark {
    const LONGEST: usize = 64;

    /// Nothing for a name of another form: small and capital Latin letters, digits, `-` and `_`.
    pub fn new(name: &str) -> Option<Self> {
        let good = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_');
        let fits = !name.is_empty() && name.len() <= Self::LONGEST && name.chars().all(good);
        fits.then(|| Self { name: name.into(), limit: false })
    }

    /// As a page gives it, with words for a name of another form.
    pub fn given(name: Option<String>) -> Result<Option<Self>, String> {
        let words = || {
            text(
                "Името на съобщението има друга форма.",
                "The name of the message is not in the right form.",
            )
        };
        name.map(|name| Self::new(&name).ok_or_else(|| words().into())).transpose()
    }
}

/// How far a message has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Stage {
    /// On the queue, for the end of another turn.
    Waits,
    /// On the queue, and it goes only by a press.
    Held,
    /// It was sent, and its turn has not ended.
    Works,
    Done,
    Interrupted,
    Failed,
    /// It failed at a limit of the account.
    Limit,
    /// The program ended in the middle, or nobody said how it ended.
    Lost,
    /// The program did not take it.
    NotSent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Outcome {
    pub stage: Stage,
    /// The last whole answer of that turn. With any stage but [`Stage::Done`] it can be only a
    /// beginning.
    pub answer: Option<String>,
    /// The files that the turn wrote and that were there after it, as the program gave them, each
    /// once and in the order of the last writing.
    pub wrote: Vec<String>,
}

impl Outcome {
    pub(crate) fn queued(held: bool) -> Self {
        let stage = if held { Stage::Held } else { Stage::Waits };
        Self { stage, answer: None, wrote: vec![] }
    }
}

/// What became of the message with this name, or nothing when it is not here. `going`: the last turn
/// has not ended. It is the turn that this message began, whatever was said after it.
pub fn outcome<O: Own>(entries: &[Entry<O>], going: bool, name: &str) -> Option<Outcome> {
    let marked = |entry: &Entry<O>| match entry {
        Entry::Person { mark: Some(mark), .. } => mark.name == name,
        _ => false,
    };
    let at = entries.iter().rposition(marked)?;
    let Entry::Person { sent, mark: Some(mark), .. } = &entries[at] else { return None };
    let mut out = Outcome { stage: Stage::Lost, answer: None, wrote: vec![] };
    if matches!(sent, Sent::Refused { .. }) {
        out.stage = Stage::NotSent;
        return Some(out);
    }
    for entry in &entries[at + 1..] {
        match entry {
            Entry::Answer { text, finished: true, .. } => out.answer = Some(text.clone()),
            Entry::Own(own) => {
                if let Some(said) = own.says() {
                    out.answer = Some(said);
                }
            }
            Entry::Files { changes, status } if status == "completed" => {
                for change in changes {
                    let now = change.to.as_ref().unwrap_or(&change.path);
                    out.wrote.retain(|path| *path != change.path && path != now);
                    if change.how != "delete" {
                        out.wrote.push(now.clone());
                    }
                }
            }
            Entry::Worked { .. } => {
                out.stage = Stage::Done;
                return Some(out);
            }
            Entry::TurnEnded { how, .. } => {
                out.stage = match *how {
                    "failed" if mark.limit => Stage::Limit,
                    "failed" => Stage::Failed,
                    "interrupted" => Stage::Interrupted,
                    _ => Stage::Lost,
                };
                return Some(out);
            }
            // Another turn, though nobody said that this one ended.
            Entry::Person { middle: false, .. } => return Some(out),
            _ => {}
        }
    }
    if going {
        out.stage = Stage::Works;
    }
    Some(out)
}

/// In milliseconds since 1970.
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}
