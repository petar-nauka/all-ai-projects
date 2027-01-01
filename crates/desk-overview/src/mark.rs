//! The one mark of a session.

use crate::Time;
use serde::{Deserialize, Serialize};

/// What the source of a session has said. That a process lives is never a reason for one
/// of these.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum State {
    #[default]
    NotKnown,
    /// Nobody has ever started it. The window says so: [`crate::Overview::set_never_started`].
    NotStarted,
    /// Open, and nothing is asked of it.
    Open,
    Works,
    /// For the user.
    Waits {
        what: For,
        /// How many more wait behind this one.
        more: usize,
    },
    Over {
        how: End,
        /// Work that goes on by itself after the turn.
        background: usize,
    },
    Failed {
        /// One word of the client, for example `rate_limit`.
        why: Option<String>,
    },
    /// The conversation or its program ended. Not the tab: one that the user closed is not here.
    Closed {
        /// The program still runs. The window says so: [`crate::Overview::set_running`].
        runs: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "for", rename_all = "kebab-case")]
pub enum For {
    /// The check of the account asks or holds. Its code.
    Account {
        code: &'static str,
    },
    Permission {
        tool: Option<String>,
    },
    Answer,
    Plan,
    /// A question of an MCP server.
    Server,
    /// A request or a question in a conversation with Codex.
    Codex,
    /// The question of a task.
    Task,
    Something,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum End {
    Done,
    /// The user stopped it.
    Interrupted,
    /// Something else broke it off: the closing of Project Desk.
    Broken,
    /// It is over, and nobody said how.
    Unsaid,
}

/// The kind of a state. A notice is due only when this changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Class {
    NotKnown,
    Open,
    Works,
    Waits,
    Over,
    Failed,
    Closed,
}

/// How a state is drawn: by its sign and its colour. Finer than [`Class`], so that what is
/// not finished does not look finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Look {
    NotStarted,
    NotKnown,
    Open,
    Works,
    Waits,
    /// Done by itself.
    Over,
    /// The turn is over and was not finished, or nobody said that it was. The words say who
    /// stopped it.
    Stopped,
    Failed,
    Closed,
}

impl State {
    /// The program has said that it does nothing, and that nothing of it goes on in the background:
    /// so nothing of it can ask by itself. After a turn that was stopped or has failed it does not
    /// say the second, and at a limit Claude Code may show a list of what to do.
    pub fn rests(&self) -> bool {
        matches!(self, State::Open | State::Over { how: End::Done, background: 0 })
    }

    pub fn look(&self) -> Look {
        match self {
            State::NotStarted => Look::NotStarted,
            State::NotKnown => Look::NotKnown,
            State::Open => Look::Open,
            State::Works => Look::Works,
            State::Waits { .. } => Look::Waits,
            State::Over { how: End::Done, .. } => Look::Over,
            State::Over { how: End::Interrupted | End::Broken | End::Unsaid, .. } => Look::Stopped,
            State::Failed { .. } => Look::Failed,
            State::Closed { .. } => Look::Closed,
        }
    }

    pub fn class(&self) -> Class {
        match self {
            State::NotKnown | State::NotStarted => Class::NotKnown,
            State::Open => Class::Open,
            State::Works => Class::Works,
            State::Waits { .. } => Class::Waits,
            State::Over { .. } => Class::Over,
            State::Failed { .. } => Class::Failed,
            State::Closed { .. } => Class::Closed,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Mark {
    #[serde(flatten)]
    pub state: State,
    /// `None` while nothing was heard.
    pub since: Option<Time>,
    /// Remembered from before the program was closed, and not said again since: what the
    /// session was then. One that worked or waited is `NotKnown` now.
    pub kept: Option<Class>,
}
