//! The tasks of the projects, their states and the queue.
//!
//! The library decides and remembers. It starts no program, sends no text and reads no file
//! of a project: its caller does that, and tells the library what it saw.

mod checks;
mod files;
mod form;
mod kept;
mod queue;
mod seen;
mod store;
mod tasks;

pub use checks::{Check, Checked, Content, FileState, Kind};
pub use form::{
    BEGIN, Draft, END, Fault, Field, Key, LONGEST_PROPOSAL, Place, Preview, Problem, read,
};
pub use kept::{Kept, Unapproved, Unfinished, Unsaved};
pub use queue::{InWork, Limits, Queue, Why};
pub use seen::{FailedCheck, LONGEST_COMMAND, Ran, Write, at_the_run, command_of, moves, of_turn};
pub use store::{COPIES_FOLDER, DATABASE_FILE};
pub use tasks::{
    Approved, By, Cause, Gap, Heard, Order, Outcome, Proof, Run, State, Take, Task, Tasks, Worker,
};

#[derive(Debug)]
pub enum Error {
    /// Another window, or another program, has the tasks open.
    InUse,
    /// The database cannot be read. It was left as it is.
    Damaged,
    /// The database was written by a later version of the program.
    Newer,
    /// The database would be in the folder of a project.
    InsideProject,
    NoTask,
    NoProject,
    /// Nothing was made of these drafts.
    Drafts(Vec<Problem>),
    /// A text that cannot be taken.
    Text(Fault),
    /// Only the task of the lead session can step aside.
    NotLead,
    /// Not in this state.
    Not(State),
    /// Without these the task is not done: the user has not checked them himself.
    Gaps(Vec<Gap>),
    /// The command that was chosen as a check, or the same one after it, ended badly.
    EndedBadly,
    /// The session that did the task cannot be the one that checked it.
    OwnWork,
    BadLimits,
    Folder(std::io::Error),
    Database(rusqlite::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Folder(e)
    }
}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        use rusqlite::ErrorCode::{DatabaseBusy, DatabaseCorrupt, DatabaseLocked, NotADatabase};
        match e.sqlite_error_code() {
            Some(DatabaseBusy | DatabaseLocked) => Self::InUse,
            Some(DatabaseCorrupt | NotADatabase) => Self::Damaged,
            _ => Self::Database(e),
        }
    }
}
