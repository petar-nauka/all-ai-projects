//! A project comes in. The new things are unpacked beside their places, what they replace is kept
//! in a file of its own, and only then the names change. The database gets its rows between the
//! two, through the program that holds it.

use crate::carried::{State, new_mark};
use crate::check;
use crate::compare::{Difference, Here};
use crate::form::*;
use crate::going::{Going, Phase, Ready};
use crate::replaced::Spare;
use crate::wanted::rows_of;
use crate::{Go, Parcel, Parcels, Refused, Step};
use desk_words::text;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The database of the program, which this library does not open.
pub trait Rows {
    /// The project with this folder, and the numbers of its sessions.
    fn find(&mut self, folder: &Path) -> Result<Option<(i64, Vec<i64>)>, String>;
    /// Writes all of it, or nothing. Gives the number of the project, and those of the added
    /// sessions in their order.
    fn write(&mut self, what: &Write) -> Result<(i64, Vec<i64>), String>;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Write {
    pub folder: PathBuf,
    /// Every account that is named in it, and its number here. Nothing for one that waits.
    pub accounts: Vec<(Account, Option<String>)>,
    pub project: Change,
}

/// Sessions that get a number now are called by their place in the list, from 0.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[expect(clippy::large_enum_variant, reason = "there is one at a time")]
pub enum Change {
    New(Project<usize>),
    Old { project: i64, changed: Vec<Session<i64>>, added: Vec<Session<usize>> },
}

impl Write {
    pub(crate) fn account(&self, account: &Account) -> Option<&str> {
        self.accounts.iter().find(|(a, _)| a == account)?.1.as_deref()
    }

    pub(crate) fn added(&self) -> &[Session<usize>] {
        match &self.project {
            Change::New(project) => &project.sessions,
            Change::Old { added, .. } => added,
        }
    }

    pub(crate) fn changed(&self) -> usize {
        match &self.project {
            Change::New(_) => 0,
            Change::Old { changed, .. } => changed.len(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brought {
    pub project: i64,
    pub files: usize,
    pub sessions: usize,
    /// The histories of Git.
    pub histories: usize,
    /// The unsaved texts.
    pub drafts: usize,
    /// What was gone there and is now gone here too, because he said so.
    pub removed: usize,
    /// The file with what was replaced of the project: files, histories and drafts.
    pub replaced: Option<PathBuf>,
    /// The one with the replaced texts of its sessions.
    pub texts: Option<PathBuf>,
    /// What was to be replaced and stayed: it changed meanwhile, is held by another program, or a
    /// link leads away from the project.
    pub stayed: Vec<String>,
    /// The records of Claude Code, and the names of the sessions whose record is in the file and
    /// did not come: that conversation is there already, the session has another one, or its account
    /// is not here.
    pub records: usize,
    pub without: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resumed {
    Nothing,
    /// The project with this name is as it was.
    Undone(String),
    Finished(Brought),
}

impl Parcels {
    /// The project of the file among those that are here, by their numbers and folders. Nothing
    /// when neither was ever brought or saved here: then the user is asked.
    pub fn find(&self, parcel: &Parcel, projects: &[(i64, PathBuf)]) -> Option<i64> {
        let same = |(id, folder): &&(i64, PathBuf)| {
            self.line(*id, folder).is_some_and(|line| line.mark == parcel.about.mark)
        };
        projects.iter().find(same).map(|(id, _)| *id)
    }

    /// Takes what is chosen in `all`, which [`Parcels::compare`] gave. It can be stopped in the
    /// first half, and then nothing is changed. `accounts` says for each
    /// account that is not here with which one its sessions go on, or that they wait.
    pub fn bring(
        &self,
        parcel: &Parcel,
        here: &Here,
        all: &[Difference],
        accounts: &[(Account, Option<String>)],
        rows: &mut dyn Rows,
        go: Go,
    ) -> Result<Brought, Refused> {
        // Only our own folders may be left of the last one.
        match self.going()? {
            None => {}
            Some(going) if matches!(going.phase, Phase::Over) => self.sweep(going, false)?,
            Some(_) => return Err(Refused::Unfinished),
        }
        if let Some(name) = &here.running {
            return Err(Refused::SessionWorks(name.clone()));
        }
        let chosen = |d: &&Difference| d.take.is_some_and(|take| d.ways().contains(&take));
        let open = all.len() - all.iter().filter(chosen).count();
        if open > 0 {
            return Err(Refused::NotChosen(open));
        }
        if here.project.is_none() && rows.find(&here.folder).map_err(Refused::Rows)?.is_some() {
            return Err(Refused::Rows(
                text(
                    "Тази папка вече е на друг проект.",
                    "This folder already belongs to another project.",
                )
                .into(),
            ));
        }
        // Between the check and now it may have become another one.
        check::still(parcel, &mut |_| go(Step { done: 0, all: 0 }))?;

        let computer = self.this_computer()?;
        let mut wanted = self.wanted(parcel, here, all)?;
        let (records, without) = self.records_in(parcel, here, accounts, &mut wanted, &computer);
        let (write, marks) = rows_of(parcel, here, all, accounts, &wanted, &records, &computer)?;
        self.room_for(parcel, here, &wanted)?;

        let name = here.project.map_or(&parcel.about.project.name, |(_, p)| &p.name).clone();
        let copy = |copy: Spare| {
            let any = wanted.moves.iter().any(|m| copy.takes(m));
            any.then(|| self.free(&name, copy))
        };
        let going = Going {
            tag: new_mark(),
            folder: here.folder.clone(),
            made: !here.folder.exists(),
            replaced: copy(Spare::Project),
            texts: copy(Spare::Texts),
            records,
            without,
            asked: false,
            name,
            phase: Phase::Preparing,
        };
        // From here on something is written.
        let ready = self.note(&going).map_err(Refused::from).and_then(|()| {
            let before = here.project.map(|(_, p)| p.sessions.iter().map(|s| s.id).collect());
            let moves = self.prepare(parcel, here, &mut wanted, &going, &write, &computer, go)?;
            Ok(Ready {
                rows: write,
                written: None,
                before: before.unwrap_or_default(),
                marks,
                moves,
                about: parcel.about.clone(),
                state: State::of(&parcel.about, &parcel.sums),
            })
        });
        let ready = match ready {
            Ok(ready) => ready,
            Err(e) => {
                // What does not go now goes at the next start.
                let _ = self.sweep(going, true);
                return Err(e);
            }
        };
        self.finish(Going { phase: Phase::Ready(Box::new(ready)), ..going }, rows, go)
    }

    /// Gives up a bringing that was cut and cannot be finished, because he removed the folder of
    /// the project. What was replaced until then stays in its file.
    pub fn forget(&self) -> Result<(), Refused> {
        match self.going()? {
            Some(going) if going.folder.is_dir() => Err(Refused::Unfinished),
            Some(going) => {
                // The number of a record is in no row yet: nobody would find it, and the same file
                // would later say that it is there.
                if !going.asked {
                    self.without_records(&going);
                }
                Ok(self.sweep(going, false)?)
            }
            None => Ok(()),
        }
    }

    /// The name and the folder of the project whose bringing was cut and is not over yet, for the
    /// question to him when [`Parcels::resume`] cannot go on.
    pub fn waits(&self) -> Result<Option<(String, PathBuf)>, Refused> {
        let going = self.going()?.filter(|going| !matches!(going.phase, Phase::Over));
        Ok(going.map(|going| (going.name, going.folder)))
    }

    /// Called at each start, before the projects are shown: finishes or undoes what was cut. With
    /// [`Refused::NoFolder`] it waits for the next start: the disk of the project is not here.
    pub fn resume(&self, rows: &mut dyn Rows) -> Result<Resumed, Refused> {
        let Some(going) = self.going()? else { return Ok(Resumed::Nothing) };
        match going.phase {
            Phase::Preparing => {
                let name = going.name.clone();
                self.sweep(going, true)?;
                Ok(Resumed::Undone(name))
            }
            // Its things are still to get their places, and are not to be told as lost.
            Phase::Ready(_) if !going.folder.is_dir() => Err(Refused::NoFolder),
            // It may have the rows already: until it says so, nothing is done and nothing undone.
            Phase::Ready(ref ready) if ready.written.is_none() => {
                rows.find(&going.folder).map_err(Refused::Rows)?;
                self.finish(going, rows, &mut |_| true).map(Resumed::Finished)
            }
            Phase::Ready(_) => self.finish(going, rows, &mut |_| true).map(Resumed::Finished),
            Phase::Over => {
                self.sweep(going, false)?;
                Ok(Resumed::Nothing)
            }
        }
    }
}
