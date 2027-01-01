//! From the words of each source to a state. The matches name every case, so that a new
//! state in a source stops the build here and not in the window.

use crate::mark::{Class, End, For, State};
use desk_claude_state as claude;
use desk_tasks as tasks;
use desk_tasks::Cause;
use serde::{Deserialize, Serialize};

pub(crate) fn of_claude(state: &claude::State) -> State {
    match state {
        claude::State::NotKnown => State::NotKnown,
        claude::State::Ready => State::Open,
        claude::State::Works => State::Works,
        claude::State::Waits { what, more } => State::Waits {
            what: match what {
                claude::For::Permission { tool } => For::Permission { tool: tool.clone() },
                claude::For::Answer => For::Answer,
                claude::For::Plan => For::Plan,
                claude::For::Server => For::Server,
                claude::For::Something => For::Something,
            },
            more: *more,
        },
        claude::State::Over { how, background } => State::Over {
            how: match how {
                claude::End::Done => End::Done,
                claude::End::Interrupted => End::Interrupted,
                claude::End::Unsaid => End::Unsaid,
            },
            background: *background,
        },
        claude::State::Failed { why } => State::Failed { why: Some(why.clone()) },
        claude::State::Ended { .. } => State::Closed { runs: false },
    }
}

/// How a conversation with Codex stands: what the panel gives for each place, and `last`.
/// A form of our own, because the panel is a part of the window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conversation {
    pub server: Server,
    pub turn: Option<Turn>,
    /// Requests and questions that wait.
    pub waiting: usize,
    /// How the last turn ended. `None`: there was none, or the caller does not know.
    pub last: Option<LastTurn>,
    /// Why the last turn failed, by the names that `words::reason` knows. `None`: not said.
    pub why: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Server {
    Starting,
    Alive,
    Failed,
    Ended {
        /// By the user or by the window, and not by itself.
        asked: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Turn {
    /// Sent; Codex has not said yet that it began.
    Asked,
    Works,
    Stops,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LastTurn {
    Done,
    Interrupted,
    Failed,
    /// The server ended in the middle of it.
    Lost,
}

/// `before` is the kind of the last state of the same source.
pub(crate) fn of_codex(now: &Conversation, before: Class) -> State {
    match now.server {
        // Before the program is there only the window can ask: whether it uses what the project has set.
        Server::Starting if now.waiting == 0 => return State::NotKnown,
        Server::Failed | Server::Ended { asked: false } => {
            return State::Failed { why: Some("server_ended".into()) };
        }
        Server::Ended { asked: true } => return State::Closed { runs: false },
        Server::Starting | Server::Alive => {}
    }
    if now.waiting > 0 {
        return State::Waits { what: For::Codex, more: now.waiting - 1 };
    }
    match (now.turn, now.last) {
        (Some(Turn::Works | Turn::Stops), _) => State::Works,
        (Some(Turn::Asked), _) => State::Open,
        (None, Some(LastTurn::Done)) => State::Over { how: End::Done, background: 0 },
        (None, Some(LastTurn::Interrupted)) => State::Over { how: End::Interrupted, background: 0 },
        (None, Some(LastTurn::Failed)) => State::Failed { why: now.why.clone() },
        (None, Some(LastTurn::Lost)) => State::Failed { why: Some("server_ended".into()) },
        (None, None) => match before {
            Class::Works | Class::Waits | Class::Over => {
                State::Over { how: End::Unsaid, background: 0 }
            }
            _ => State::Open,
        },
    }
}

/// What a task says about its session when the session has no source of its own.
pub(crate) fn of_task(state: tasks::State, aside: bool, cause: Option<Cause>) -> State {
    match state {
        // The lead waits for the results of others: its turn is over, its task is not.
        tasks::State::Working if aside => State::Open,
        tasks::State::Queued => State::NotKnown,
        // By the rule of `desk-tasks` only an event of the client makes it so.
        tasks::State::Working => State::Works,
        tasks::State::Waiting => State::Waits { what: For::Task, more: 0 },
        tasks::State::Review | tasks::State::Done => State::Over { how: End::Done, background: 0 },
        tasks::State::Interrupted => State::Over {
            how: match cause {
                Some(Cause::Person) => End::Interrupted,
                Some(Cause::Restart) => End::Broken,
                None => End::Unsaid,
            },
            background: 0,
        },
        tasks::State::Failed => State::Failed { why: None },
    }
}

/// For the diagnostic view: three numbers that say three different things.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub struct Diagnostic {
    /// Tasks on which a client has said that it works.
    pub in_work: usize,
    /// Handed over, and no client has said yet that it works on them.
    pub handed: usize,
    /// Living processes, counted by the caller. Never a sign of work.
    pub processes: usize,
    pub in_queue: usize,
}

pub fn diagnostic(queue: &tasks::Queue, processes: usize) -> Diagnostic {
    Diagnostic {
        in_work: queue.in_work.iter().filter(|t| !t.handed && !t.aside).count(),
        handed: queue.in_work.iter().filter(|t| t.handed).count(),
        processes,
        in_queue: queue.may_start.len() + queue.waiting.len(),
    }
}
