//! What the host tells of the work of a session: a command that has ended, files that it wrote.
//! The files are looked at here, on a thread of their own, one deed after the other.

use crate::desk::{Known, Shared, TaskDesk, is_looked_at, is_running, lock, now};
use crate::look::{self, MOST_FILES, Stale, inside};
use crate::view::Writer;
use desk_tasks::{FileState, LONGEST_COMMAND, Ran, Result, Run, State, Write, moves, of_turn};
use std::path::Path;
use std::sync::Weak;
use std::sync::mpsc::Receiver;

/// Of the commands of a task, so many can be chosen as a check. They are only here, and go with the
/// program: a command can have a password in it.
const MOST_HELD: usize = 20;

/// How much later than the word of the session its file can have been written: the clock of a file
/// is not that of the program.
const LATER: i64 = 1000;

/// What a session did. The hours are in milliseconds since 1970.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Did {
    /// Only one that has ended by itself, well or badly.
    Ran {
        command: String,
        /// The full path of the folder in which the session began.
        folder: String,
        /// `folder` is where this command itself ran, and not where the session began: no earlier
        /// command can have moved it.
        exact: bool,
        /// A helper of the session ran it, and where that one works nobody says.
        helper: bool,
        good: bool,
        /// Only when the program gave one.
        code: Option<i64>,
        began: i64,
        at: i64,
    },
    /// The full paths. One that was deleted or moved is among them.
    Wrote { files: Vec<String>, at: i64 },
    /// From now on its commands may run in another folder. Of a command that ended by itself this
    /// is found out here.
    Moved,
}

/// A command that the user can choose as a check.
pub(crate) struct Held {
    pub ran: Ran,
    /// The files that were known, as they were when it ended.
    pub files: Vec<FileState>,
}

pub(crate) enum Deed {
    Of { session: i64, turn: i64, did: Did },
    Saved { project: i64, path: String, at: i64 },
}

/// Who was seen to write each changed file last. A file that was written after that was written by
/// somebody whom nobody has seen.
pub(crate) fn writers(stale: &Stale, writes: &[Write]) -> Vec<Writer> {
    let of = |file: &crate::ChangedFile| {
        let hour = file.hour?;
        let last = writes.iter().find(|one| one.path.to_lowercase() == file.path.to_lowercase())?;
        let known = hour <= last.at + LATER;
        known.then(|| Writer { path: file.path.clone(), session: last.session })
    };
    stale.shown().filter_map(of).collect()
}

/// Ends when the last `TaskDesk` is gone.
pub(crate) fn keep_seeing(shared: &Weak<Shared>, done: &Receiver<Deed>) {
    let mut read = look::Known::default();
    while let Ok(deed) = done.recv() {
        let Some(shared) = shared.upgrade() else { return };
        // What cannot be written down is as if nobody had seen it: the user checks it himself.
        let _ = TaskDesk(shared).see(deed, &mut read);
    }
}

impl Known {
    fn run_in(&self, session: i64, turn: i64) -> Option<Run> {
        let task = of_turn(self.tasks.values().map(|(task, _)| task), session, turn)?;
        Some(Run { task: task.number, attempt: task.attempt })
    }

    fn hold(&mut self, run: Run, mut ran: Ran, files: Vec<FileState>) {
        self.last_held += 1;
        ran.id = self.last_held;
        let held = self.held.entry((run.task, run.attempt)).or_default();
        held.push_front(Held { ran, files });
        held.truncate(MOST_HELD);
    }

    /// Whether anybody can ask who wrote a file of this project.
    fn is_asked(&self, project: i64) -> bool {
        let now = now();
        let mut tasks = self.tasks.values().map(|(task, _)| task);
        tasks.any(|t| t.project == project && (is_running(t) || is_looked_at(t, now)))
    }
}

impl TaskDesk {
    fn see(&self, deed: Deed, read: &mut look::Known) -> Result<()> {
        match deed {
            Deed::Saved { project, path, at } => {
                if lock(&self.0.known).is_asked(project) {
                    self.wrote(project, None, 0, at, &[path])?;
                }
                Ok(())
            }
            Deed::Of { session, did: Did::Moved, .. } => {
                lock(&self.0.known).moved.insert(session);
                Ok(())
            }
            Deed::Of { session, turn, did: Did::Wrote { files, at } } => {
                let inside: Vec<_> = {
                    let known = lock(&self.0.known);
                    let asked = known.projects.values().filter(|p| known.is_asked(p.number));
                    let of = |folder: &str| -> Vec<_> {
                        let own = files.iter().filter_map(|f| inside(folder, f));
                        own.filter(|f| !f.is_empty()).collect()
                    };
                    asked.map(|p| (p.number, of(&p.folder))).collect()
                };
                for (project, files) in inside.iter().filter(|(_, files)| !files.is_empty()) {
                    self.wrote(*project, Some(session), turn, at, files)?;
                }
                Ok(())
            }
            Deed::Of {
                session,
                turn,
                did: Did::Ran { command, folder, exact, helper, good, code, began, at },
            } => {
                let (run, root, own_copy, sure, mut files) = {
                    let mut known = lock(&self.0.known);
                    // Also of one that is of no task, or too long.
                    let sure = !helper && (exact || !known.moved.contains(&session));
                    if !exact && moves(&command) {
                        known.moved.insert(session);
                    }
                    if command.trim().is_empty() || command.chars().count() > LONGEST_COMMAND {
                        return Ok(());
                    }
                    let Some(run) = known.run_in(session, turn) else { return Ok(()) };
                    let task = &known.tasks[&run.task].0;
                    let Some(project) = known.projects.get(&task.project) else { return Ok(()) };
                    let files = task.outcome.as_ref().map_or(vec![], |o| o.files.clone());
                    (run, project.folder.clone(), task.own_copy, sure, files)
                };
                let folder = inside(&root, &folder).unwrap_or(folder);
                // Where a copy of its own is, nobody has said.
                if own_copy {
                    files.clear();
                } else {
                    let own = self.0.tasks.writes(run.task)?.into_iter().filter(|one| one.own);
                    files.extend(own.map(|one| one.path));
                    files.truncate(MOST_FILES);
                }
                let files = read.states(Path::new(&root), &files);
                let ran = Ran { id: 0, command, folder, sure, good, code, began, at };
                lock(&self.0.known).hold(run, ran.clone(), files.clone());
                self.change(run.task, |tasks| tasks.ran(run, &ran, &files))?;
                self.look_at(run.task).map(|_| ())
            }
        }
    }

    fn wrote(
        &self,
        project: i64,
        session: Option<i64>,
        turn: i64,
        at: i64,
        files: &[String],
    ) -> Result<()> {
        for number in self.0.tasks.wrote(project, session, turn, at, files)? {
            self.look_at(number)?;
            let waits = |(task, _): &(desk_tasks::Task, u64)| task.state == State::Review;
            if lock(&self.0.known).tasks.get(&number).is_some_and(waits) {
                // The page asks again: the file may be none of the result.
                self.change(number, |_| Ok(()))?;
            }
        }
        Ok(())
    }
}
