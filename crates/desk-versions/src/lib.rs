//! Versions of a project, kept in the data folder of the program and never in the project or in its Git.
//! Only `back`, with its `hands`, writes in a project. See README.md.
#![cfg(windows)]

mod back;
mod compare;
mod copies;
mod hands;
mod keep;
mod look;
mod store;
mod three;
mod win;

pub use back::{Ended, Settled, Unfinished, Waits, Went};
pub use compare::{Change, Difference, Is};
pub use copies::{Root, Size, Taking};
pub use desk_changes::{Git, Middle, Standing, Stop};
pub use desk_parcel::disk::{Disk, Room};
pub use keep::{Ask, Done};
pub use look::{Left, Why};
pub use store::{About, Kind, Listed};
pub use three::{Blocked, Line, State, Three, Way, three};

use serde::Serialize;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

/// A larger file stays out of a version.
pub const LARGE: u64 = 100 << 20;
/// A version that would add more than this is made only when he was told and said yes.
pub const MUCH: u64 = 1 << 30;

/// How far a work is, in bytes. They are read first, and then those are packed that are not there yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub packs: bool,
    pub done: u64,
    pub all: u64,
}

/// Told now and then how far it is. `false` stops the work, and then nothing of it stays.
pub type Go<'a> = &'a mut dyn FnMut(Step) -> bool;

/// Why it was not done. Nothing was changed then.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum Refused {
    Stopped,
    NoFolder,
    /// The project lies in the folder of the program or of its data.
    OfTheProgram,
    /// There is nothing that could be kept.
    Nothing,
    /// The words are those of `desk-changes`.
    Git {
        why: String,
    },
    /// They are kept by another program, or may not be read.
    Unread {
        paths: Vec<String>,
    },
    /// So much would come to the disk, before packing.
    Much {
        bytes: u64,
    },
    NoRoom {
        needed: u64,
        free: u64,
    },
    NoVersion,
    /// The version, or what it needs, is not as it was written.
    Damaged,
    /// A newer program made it.
    Newer,
    /// The list is another by now. Nothing was changed: he has to see this one first.
    Other {
        now: Box<Difference>,
    },
    /// The same for the list of a copy.
    OtherThree {
        now: Box<Three>,
    },
    /// These files of a copy are not as they were read, or the version does not hold them so.
    Moved {
        paths: Vec<String>,
    },
    /// The version holds only files that were chosen from this copy: a return to it would take away all
    /// others.
    FromCopy {
        name: String,
    },
    /// There is nothing to change.
    Same,
    /// Something stands there that is not touched.
    Blocked {
        paths: Vec<String>,
    },
    /// Another program has them open.
    Held {
        paths: Vec<String>,
    },
    /// What an earlier return put aside waits in these hidden folders of the project, and is cleared by the
    /// contents of this version.
    Rest {
        folders: Vec<String>,
    },
    /// Git has begun something and not ended it.
    Middle {
        what: Middle,
    },
    /// An earlier return stopped in the middle, and it is not clear what has to be done.
    Unfinished {
        what: Unfinished,
    },
    /// It could not be done, and these could not be put back. Their old files are in this hidden folder of
    /// the project, and in the version that was kept before.
    Half {
        paths: Vec<String>,
        folder: String,
        before: u64,
    },
    /// The disk did not take it. The number is that of Windows.
    Disk {
        code: i32,
    },
}

impl From<io::Error> for Refused {
    fn from(e: io::Error) -> Self {
        Self::Disk { code: e.raw_os_error().unwrap_or_default() }
    }
}

/// The versions of all projects of one data folder.
pub struct Versions {
    folder: PathBuf,
    /// Of the program: never in a version and never touched, wherever they lie.
    never: Vec<PathBuf>,
    git: Git,
    disk: Box<dyn Disk + Send + Sync>,
    /// One that keeps and one that removes would take contents from each other.
    one: Mutex<()>,
}

impl Versions {
    /// `data`: the data folder of the program. `never`: other folders of the program, such as its own.
    pub fn of(data: &Path, never: &[PathBuf], git: Git) -> Self {
        let all = never.iter().map(PathBuf::as_path).chain([data]);
        Self {
            folder: data.join("versions"),
            never: all.filter_map(|folder| folder.canonicalize().ok()).collect(),
            git,
            disk: Box::new(desk_parcel::disk::Windows),
            one: Mutex::new(()),
        }
    }

    /// With a disk of the tests.
    #[doc(hidden)]
    pub fn on(self, disk: impl Disk + Send + Sync + 'static) -> Self {
        Self { disk: Box::new(disk), ..self }
    }

    fn alone(&self) -> MutexGuard<'_, ()> {
        self.one.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn of_project(&self, project: i64) -> PathBuf {
        self.folder.join(format!("project-{project}"))
    }
}
