//! What the page is told. No type here can be written into a log: they hold texts.

use crate::look::{Changed, Stale};
use crate::proposal::Said;
use desk_tasks::{Cause, Error, Fault, Gap, Kept, Limits, Ran, State, Task, Unsaved, Why};
use serde::{Deserialize, Serialize};

/// The parts of the list, in their order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Group {
    Waits,
    Failed,
    MayStart,
    Handed,
    Works,
    Queued,
    Review,
    Done,
}

/// A task in the list. Its long texts are asked for one by one, with [`Detail`].
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub number: i64,
    pub project: i64,
    pub name: String,
    pub session: i64,
    pub group: Group,
    pub state: State,
    pub aside: bool,
    /// The session has answered, and nothing of it was given back yet.
    pub answered: bool,
    pub cause: Option<Cause>,
    pub failure: Option<String>,
    /// What it asks, or asked when a restart cut it.
    pub question: Option<String>,
    /// Every reason for which it does not start.
    pub why: Vec<Why>,
    /// The files that were changed after he checked them. Said of a result that waits for him,
    /// and for some days of one that he has accepted.
    pub stale: Vec<Changed>,
    /// Those that were changed since he last had them before him, and that no check knows of.
    pub since: Vec<Changed>,
    pub changed_at: i64,
    /// Grows with every change of the task.
    pub revision: u64,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectView {
    pub number: i64,
    pub lead: Option<i64>,
    /// How many take a place now.
    pub taken: usize,
}

/// A session that can get a task. The id of its account stays in Rust.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    pub number: i64,
    pub project: i64,
    pub name: Option<String>,
    pub program: String,
    pub account_name: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LimitsView {
    pub total: usize,
    pub in_project: usize,
    pub taken: usize,
}

impl LimitsView {
    pub fn new(limits: Limits, taken: usize) -> Self {
        Self { total: limits.total, in_project: limits.in_project, taken }
    }
}

/// What became different. A part that did not is not there.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    /// Everything: what the page had before is forgotten.
    pub whole: bool,
    pub rows: Vec<Row>,
    pub gone: Vec<i64>,
    /// The numbers of all tasks, by group and in each in its order.
    pub order: Option<Vec<i64>>,
    pub projects: Option<Vec<ProjectView>>,
    pub sessions: Option<Vec<SessionView>>,
    pub limits: Option<LimitsView>,
    /// The queue could not be read.
    pub trouble: Option<Trouble>,
}

/// The whole of one task.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Detail {
    pub task: Task,
    pub gaps: Vec<Gap>,
    /// Changed, though the task was not allowed to.
    pub outside: Vec<String>,
    pub depends: Vec<Other>,
    /// What the session answered, until something of it is given back.
    pub answer: Option<Answer>,
    /// A result that the user has typed and not saved.
    pub unsaved: Option<Kept<Unsaved>>,
    /// When the lead session was given the result, in milliseconds since 1970.
    pub told_lead: Option<i64>,
    pub stale: Stale,
    pub follows: Follows,
    /// Files of the last checks of which less is known, or nothing.
    pub apart: Vec<Apart>,
    /// The files that the session was seen to write, as the result can name them.
    pub wrote: Vec<String>,
    /// Those that it wrote after its result, and that the result does not name: nobody follows them.
    pub later: Vec<String>,
    /// Its last commands that were seen to end, the last one first. Only since the program began.
    pub runs: Vec<Ran>,
    /// The task was taken before the program began, so there may have been others.
    pub forgot: bool,
    pub decides: Vec<Decides>,
    /// Who was seen to write a changed file last. One that nobody was seen to write is not here.
    pub writers: Vec<Writer>,
}

/// Files that decide what a command tries, and that the session of the task wrote itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Decides {
    /// The check that is this command, by its id.
    pub check: i64,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Writer {
    pub path: String,
    /// None: the user, in the editor of the window.
    pub session: Option<i64>,
}

/// Whether it is known when the files of a task are changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Follows {
    Yes,
    /// Nobody has said which files it changed.
    NoFiles,
    TooMany,
    /// It worked on a copy of its own, and where that is nobody has said.
    OwnCopy,
    /// The user does not want it.
    Off,
    /// The folder of the project is not there now.
    NoFolder,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Apart {
    pub path: String,
    /// Followed by its size and hour. Else not followed at all: a folder, or it could not be read.
    pub by_size: bool,
}

#[derive(Serialize)]
pub struct Other {
    pub number: i64,
    pub name: String,
    pub state: State,
}

/// What the host knows of an answer. It is only offered to the user, and is not written down.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub text: String,
    /// The changed files, as names inside the project.
    pub files: Vec<String>,
}

/// Why something was not done. The page has the words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "of")]
pub enum Trouble {
    InUse,
    Damaged,
    Newer,
    InsideProject,
    NoTask,
    NoProject,
    /// Not one of the sessions of this project.
    NoSession,
    Drafts(Vec<Said>),
    Text(Fault),
    NotLead,
    Not(State),
    Gaps(Vec<Gap>),
    OwnWork,
    BadLimits,
    /// The files were changed again after the page has shown them.
    ChangedAgain,
    /// The command that he chose is no more held.
    NoCommand,
    /// It ended badly, or the same one did after it.
    EndedBadly,
    Folder,
    Database,
}

impl From<Error> for Trouble {
    fn from(error: Error) -> Self {
        match error {
            Error::InUse => Self::InUse,
            Error::Damaged => Self::Damaged,
            Error::Newer => Self::Newer,
            Error::InsideProject => Self::InsideProject,
            Error::NoTask => Self::NoTask,
            Error::NoProject => Self::NoProject,
            Error::Drafts(all) => Self::Drafts(all.into_iter().map(Said::from).collect()),
            Error::Text(fault) => Self::Text(fault),
            Error::NotLead => Self::NotLead,
            Error::Not(state) => Self::Not(state),
            Error::Gaps(gaps) => Self::Gaps(gaps),
            Error::OwnWork => Self::OwnWork,
            Error::EndedBadly => Self::EndedBadly,
            Error::BadLimits => Self::BadLimits,
            Error::Folder(_) => Self::Folder,
            Error::Database(_) => Self::Database,
        }
    }
}
