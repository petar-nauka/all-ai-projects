//! A bringing under way, written on the disk before each of its steps. Until everything is ready
//! it can only be undone, and after that only finished: so a sudden end leaves nothing between the
//! two.

use crate::carried::State;
use crate::compare::sum_of;
use crate::form::About;
use crate::replaced::gone;
use crate::{Parcels, Refused, STAGE, Write, disk, records};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, Deserialize)]
pub struct Going {
    /// In the names of the two folders in which the new things wait.
    pub tag: String,
    /// Of the project, for the words to the user.
    pub name: String,
    pub folder: PathBuf,
    /// The folder of the project was made for it.
    pub made: bool,
    /// Where the two copies of what is replaced go, see replaced.rs. The names were free.
    pub replaced: Option<PathBuf>,
    pub texts: Option<PathBuf>,
    /// The records of Claude Code that come, and the names of the sessions whose record stays in the
    /// file.
    #[serde(default)]
    pub records: Vec<Placed>,
    #[serde(default)]
    pub without: Vec<String>,
    /// Whether the database may have been asked to take the rows. Until then it has none of them.
    #[serde(default)]
    pub asked: bool,
    pub phase: Phase,
}

/// A record that gets its place before the database has the rows, because a row with its number is
/// good only when it is there. Until then the place was free.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Placed {
    /// Of its session, in the file.
    pub mark: String,
    /// The name under which it waits in the data folder.
    pub new: String,
    pub path: PathBuf,
    pub sum: String,
    /// The uppermost folder that is made for it.
    pub made: Option<PathBuf>,
    /// Of the conversation: see came.rs.
    pub number: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Phase {
    /// Nothing of his is changed yet.
    Preparing,
    Ready(Box<Ready>),
    /// Only our own folders are left.
    Over,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Ready {
    pub rows: Write,
    /// The numbers of the project and of its new sessions, once the database has them.
    pub written: Option<(i64, Vec<i64>)>,
    /// The numbers of the sessions that were here.
    pub before: Vec<i64>,
    /// The marks of the new sessions.
    pub marks: Vec<String>,
    pub moves: Vec<Move>,
    /// What this computer will remember of the file.
    pub about: About,
    pub state: State,
}

/// One thing that gets its place.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Move {
    pub what: Thing,
    /// As the user knows it.
    pub name: String,
    /// The name under which it waits. Nothing: what is here goes.
    pub new: Option<String>,
    /// The sums of what waits, of what he saw here, and of what both knew.
    pub sum: Option<String>,
    pub seen: Option<String>,
    pub was: Option<String>,
    /// Of a history: the sum of the list of its files, as they wait.
    pub whole: Option<String>,
}

impl Move {
    pub fn new(what: Thing, name: &str, new: Option<String>) -> Self {
        let (sum, seen, was, whole) = (None, None, None, None);
        Self { what, name: name.into(), new, sum, seen, was, whole }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Thing {
    File(String),
    Git(String),
    /// Something of a session that was here, or of a new one by its place in the list. The part is
    /// called as in the file.
    Session {
        part: String,
        id: Option<i64>,
        added: usize,
        mark: String,
    },
    /// A draft, or the text of a plain terminal.
    Other(String),
}

impl Going {
    /// The folder in the project, on the same disk as its files.
    pub fn near(&self) -> PathBuf {
        self.folder.join(format!("{STAGE}{}", self.tag))
    }

    /// The one in the data folder.
    pub fn far(&self, parcels: &Parcels) -> PathBuf {
        parcels.carried_folder().join(format!("going-{}", self.tag))
    }
}

impl Parcels {
    fn journal(&self) -> PathBuf {
        self.carried_folder().join("going.json")
    }

    /// Nothing when no bringing was cut.
    pub(crate) fn going(&self) -> Result<Option<Going>, Refused> {
        match fs::read(self.journal()) {
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            read => Ok(Some(serde_json::from_slice(&read?).map_err(io::Error::from)?)),
        }
    }

    pub(crate) fn note(&self, going: &Going) -> io::Result<()> {
        let path = self.journal();
        self.disk.moves(&path)?;
        disk::put(&path, &serde_json::to_vec(going)?)
    }

    /// Gives the records of Claude Code their places. Nothing is ever replaced there.
    pub(crate) fn place_records(&self, going: &Going) -> io::Result<()> {
        let far = going.far(self);
        for one in &going.records {
            // Before the record is there: nobody starts it unasked.
            self.comes(&one.number)?;
            if is_ours(one) {
                continue;
            }
            records::missing(&one.path)?;
            self.disk.moves(&one.path)?;
            fs::create_dir_all(one.path.parent().unwrap_or(&one.path))?;
            let waits = far.join(&one.new);
            records::is_of_now(&waits)?;
            disk::name(&waits, &one.path)?;
        }
        Ok(())
    }

    /// Takes away those that got their place, and the folders that were made for them.
    pub(crate) fn without_records(&self, going: &Going) {
        for one in &going.records {
            if is_ours(one) {
                let _ = fs::remove_file(&one.path);
            }
            // Also one that was refused its place, and was told as coming before that.
            let is_gone = fs::symlink_metadata(&one.path)
                .is_err_and(|e| matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory));
            if is_gone {
                let _ = self.does_not_come(&one.number);
            }
        }
        for one in &going.records {
            let made = one.made.iter().flat_map(|top| {
                one.path.ancestors().skip(1).take_while(move |folder| folder.starts_with(top))
            });
            // One that holds something else stays.
            made.for_each(|folder| drop(fs::remove_dir(folder)));
        }
    }

    /// Takes away our own folders, and at the end the note itself. What does not go now goes at
    /// the next start.
    pub(crate) fn sweep(&self, mut going: Going, undo: bool) -> io::Result<()> {
        // Said first: what is missing after this is not taken for something that has its place.
        match (&going.phase, undo) {
            (Phase::Preparing, true) | (Phase::Over, _) => {}
            _ => {
                going.phase = if undo { Phase::Preparing } else { Phase::Over };
                self.note(&going)?;
            }
        }
        if undo {
            self.without_copies(&going)?;
            self.without_records(&going);
        }
        for folder in [going.near(), going.far(self)] {
            self.disk.moves(&folder)?;
            gone(fs::remove_dir_all(folder))?;
        }
        if undo && going.made {
            let _ = fs::remove_dir(&going.folder);
        }
        self.disk.moves(&self.journal())?;
        gone(fs::remove_file(self.journal()))
    }
}

/// Whether the record that stands in this place is the one of the file: nothing else is removed.
fn is_ours(one: &Placed) -> bool {
    matches!(sum_of(&one.path, &mut |_| true), Ok(Some(sum)) if sum == one.sum)
}

/// Writes a new file whole, through the disk of this library.
pub fn make(parcels: &Parcels, path: &Path) -> io::Result<fs::File> {
    parcels.disk.moves(path)?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::File::create_new(path)
}
