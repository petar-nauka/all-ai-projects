//! What the program has seen the session of a task do: which files it wrote, and how its commands
//! ended. That a command ended well says nothing of what it tried; so it becomes a check only when
//! a condition names exactly this command, or when the user says that it is the one.

use crate::checks::{self, Content, FileState, Kind};
use crate::files::Key;
use crate::form::{self, LONGEST_TEXT};
use crate::tasks::{Heard, Outcome, Run, State, Task, Tasks, fits, is_running, now, one};
use crate::{Error, Result};
use rusqlite::{Row, Transaction, params};
use serde::Serialize;

/// A longer command is not kept: it can hold a whole file.
pub const LONGEST_COMMAND: usize = 2000;
/// How long a file of an accepted task is told of when another one writes it.
const REMEMBERED: i64 = 7 * 24 * 3_600_000;

/// A command that has ended, well or badly. One that was refused, interrupted or left to go on
/// is none. Only one that is a check is written down: a command can have a password in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ran {
    pub id: i64,
    pub command: String,
    /// Where it ran, when that was not the folder of the project; else empty.
    pub folder: String,
    /// Whether nothing speaks for another folder: an earlier command that moved, or a helper.
    pub sure: bool,
    pub good: bool,
    /// Only when the program of the session gave one.
    pub code: Option<i64>,
    /// In milliseconds since 1970, as `at`: when it was first seen, and when it had ended.
    pub began: i64,
    pub at: i64,
}

/// The last writing of a file of a task that was seen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Write {
    pub path: String,
    /// None: the user, in the editor of the window.
    pub session: Option<i64>,
    pub at: i64,
    /// The task itself has written it, before or now.
    pub own: bool,
}

/// The last check of a condition is a command that ended badly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct FailedCheck {
    pub task: i64,
    pub session: i64,
    pub at: i64,
}

/// The command that a condition names: the only thing in it between back quotes.
pub fn command_of(accept: &str) -> Option<&str> {
    let mut parts = accept.split('`');
    let (_, command, _) = (parts.next()?, parts.next()?, parts.next()?);
    let command = command.trim();
    (parts.next().is_none() && !command.is_empty()).then_some(command)
}

/// Whether later commands may run in another folder: the program of the session goes on from there,
/// and nobody says so.
pub fn moves(command: &str) -> bool {
    let words = command.split(|c: char| !c.is_alphanumeric() && c != '-');
    let is = |word: &str| {
        ["cd", "chdir", "pushd", "sl", "set-location", "push-location"]
            .iter()
            .any(|one| word.eq_ignore_ascii_case(one))
    };
    words.into_iter().any(is)
}

/// The files of a result as they were when a command ran. `then`: those that were known when it
/// ended, `now`: the others as they are now. One that was written, or came to its place, after the
/// command began is left out, so it counts as one that came after the check.
pub fn at_the_run(began: i64, then: &[FileState], now: &[FileState]) -> Vec<FileState> {
    let known = |path: &str| {
        let key = Key::new("", path);
        then.iter().find(|one| Key::new("", &one.path) == key).map(|one| &one.is)
    };
    let of = |one: &FileState| {
        let is = match (known(&one.path), &one.is) {
            (Some(then), _) => then,
            // Nobody knows when it went.
            (None, Content::Gone) => return None,
            (None, now) => now,
        };
        let later = matches!(is, Content::File { hour, born, .. } if *hour.max(born) > began);
        (!later).then(|| FileState { path: one.path.clone(), is: is.clone() })
    };
    now.iter().filter_map(of).collect()
}

/// The task to which belongs what a session does in a turn that began then: the one that it has in
/// work, if it was handed over before that. When it has none, the last one that waits for the user:
/// he may have asked for a repair, or for the check again.
pub fn of_turn<'a>(
    tasks: impl Iterator<Item = &'a Task> + Clone,
    session: i64,
    turn: i64,
) -> Option<&'a Task> {
    let mut own = tasks.filter(|task| task.worker.session == session);
    let waits = own.clone().filter(|task| task.state == State::Review);
    let found = own.find(|task| is_running(task));
    let found = found.or_else(|| waits.max_by_key(|task| (task.changed_at, task.number)))?;
    found.began.is_some_and(|began| turn >= began).then_some(found)
}

impl Tasks {
    /// A command of the task has ended. `files`: those that the task was seen to write, as they
    /// were just after it. Conditions that name exactly this command are checked by it. When it may
    /// have run in another folder, it can only take away: one that ended badly counts, and one that
    /// ended well does not. Of a task on a copy of its own none counts: where the copy is, nobody has
    /// said. A bad end of a check that the user chose, in the same folder, counts always.
    /// `Same`: it is no check, and nothing of it is written down.
    pub fn ran(&self, run: Run, ran: &Ran, files: &[FileState]) -> Result<Heard> {
        let command = ran.command.trim();
        fits(form::needed(command, LONGEST_COMMAND))?;
        fits(form::any(&ran.folder, LONGEST_TEXT))?;
        self.report(run, |db, task| {
            // One that ended together with the work can be told after it.
            if matches!(task.state, State::Queued if !task.handed) || task.state == State::Done {
                return Ok(Heard::Late);
            }
            let here = !task.own_copy && ran.folder.is_empty() && (ran.sure || !ran.good);
            let chosen = |n: usize| {
                let mut checks = task.checks.iter().filter(|check| check.accept == n);
                let same = |one: &Ran| one.folder == ran.folder && one.command.trim() == command;
                !ran.good && checks.any(|check| check.ran.as_ref().is_some_and(same))
            };
            let is_check = |(n, accept): &(usize, &String)| {
                (here && command_of(accept) == Some(command)) || chosen(*n)
            };
            let checks: Vec<_> = task.accept.iter().enumerate().filter(is_check).collect();
            if checks.is_empty() {
                return Ok(Heard::Same);
            }
            for (n, _) in checks {
                put(db, run.task, n, ran, files, files)?;
            }
            drop_unused(db, run.task)?;
            Ok(Heard::Changed)
        })
    }

    /// The user says that this command is the check of a condition. `then`: the files that were
    /// known when it ended. `files`: those of the result as they are now. Not when the same command
    /// was seen to end badly since then.
    pub fn prove_by(
        &self,
        number: i64,
        accept: usize,
        ran: &Ran,
        then: &[FileState],
        files: &[FileState],
    ) -> Result<()> {
        fits(form::needed(ran.command.trim(), LONGEST_COMMAND))?;
        fits(form::any(&ran.folder, LONGEST_TEXT))?;
        self.write(|db| {
            let task = one(db, number)?;
            if task.state != State::Review || task.outcome.is_none() {
                return Err(Error::Not(task.state));
            }
            fits((accept >= task.accept.len()).then_some(form::Fault::NotOfTheForm))?;
            let mut kept = task.checks.iter().filter_map(|check| check.ran.as_ref());
            if !ran.good || kept.any(|one| one.is_worse_than(ran)) {
                return Err(Error::EndedBadly);
            }
            put(db, number, accept, ran, then, files)?;
            drop_unused(db, number)?;
            checks::has_seen(db, number, files)?;
            checks::follow(db, number, true)
        })
    }

    /// The result is saved, and these are its files as they are now. What the user already had before
    /// him stays: saving other words shows him no file.
    pub fn keep_last(&self, number: i64, files: &[FileState]) -> Result<()> {
        self.write(|db| checks::keep_files(db, "last_files", number, files))
    }

    /// The result names files that nobody was seen to write: `files`, all of them as they are now.
    /// Those that are older than a command that is a check were there when it ran.
    pub fn complete_seen(&self, number: i64, files: &[FileState]) -> Result<()> {
        self.write(|db| {
            let task = one(db, number)?;
            for check in &task.checks {
                // After a second look the files are those of that look.
                let Some(ran) = check.ran.as_ref().filter(|_| check.again.is_none()) else {
                    continue;
                };
                let then = checks::files_of(db, "run_files", ran.id)?;
                let known = at_the_run(ran.began, &then, files);
                db.execute("DELETE FROM check_files WHERE of_check = ?1", [check.id])?;
                checks::keep_files(db, "check_files", check.id, &known)?;
            }
            Ok(())
        })
    }

    /// Somebody was seen to write these files in a project: a session, or the user in the editor.
    /// `turn`: when the turn of the session began. Gives the tasks that these files concern.
    pub fn wrote(
        &self,
        project: i64,
        session: Option<i64>,
        turn: i64,
        at: i64,
        paths: &[String],
    ) -> Result<Vec<i64>> {
        self.write(|db| {
            let mut touched = vec![];
            let open = open_tasks(db, project)?.into_iter().map(|number| one(db, number));
            let open = open.collect::<Result<Vec<_>>>()?;
            let own = session.and_then(|session| of_turn(open.iter(), session, turn));
            let own = own.map(|task| task.number);
            for task in &open {
                let number = task.number;
                let mine = own == Some(number);
                // On a copy of its own it writes other files with the same names.
                if task.own_copy {
                    continue;
                }
                let known = known(db, task)?;
                for path in paths {
                    let key = Key::new("", path);
                    let before = known.iter().find(|one| Key::new("", one) == key);
                    if before.is_none() && !mine {
                        continue;
                    }
                    let sql = "INSERT INTO writes (task, path, session, at, own)
                               VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT (task, path) DO UPDATE
                               SET session = ?3, at = ?4, own = max(own, ?5)";
                    let path = before.unwrap_or(path);
                    fits(form::needed(path, LONGEST_TEXT))?;
                    db.execute(sql, params![number, path, session, at, mine])?;
                    if !touched.contains(&number) {
                        touched.push(number);
                    }
                }
            }
            Ok(touched)
        })
    }

    pub fn writes(&self, number: i64) -> Result<Vec<Write>> {
        self.write(|db| writes(db, number))
    }

    /// The conditions of a project whose last check is a command that ended badly after `since`.
    /// One that ended well later, or that the user has checked himself since then, is not here.
    pub fn failed_checks(&self, project: i64, since: i64) -> Result<Vec<FailedCheck>> {
        self.write(|db| {
            let sql = "SELECT tasks.id, tasks.session, runs.at
                       FROM checks JOIN runs ON runs.id = checks.of_run
                       JOIN tasks ON tasks.id = checks.task
                       WHERE tasks.project = ?1 AND NOT runs.good AND runs.at > ?2
                       AND checks.id = (SELECT max(id) FROM checks AS other
                           WHERE other.task = checks.task AND other.accept = checks.accept)
                       ORDER BY runs.at, checks.id";
            let mut found = db.prepare(sql)?;
            let of =
                |r: &Row| Ok(FailedCheck { task: r.get(0)?, session: r.get(1)?, at: r.get(2)? });
            Ok(found.query_map([project, since], of)?.collect::<rusqlite::Result<_>>()?)
        })
    }
}

/// Those whose files somebody can still ask about.
fn open_tasks(db: &Transaction, project: i64) -> Result<Vec<i64>> {
    let sql = "SELECT id FROM tasks WHERE project = ?1 AND (handed = 1
               OR state IN ('working', 'waiting', 'review')
               OR (state = 'done' AND changed_at > ?2)) ORDER BY id";
    let mut found = db.prepare(sql)?;
    let all = found.query_map([project, now() - REMEMBERED], |r| r.get(0))?;
    Ok(all.collect::<rusqlite::Result<_>>()?)
}

/// The names of the files of a task: those of its result, and those that were seen.
fn known(db: &Transaction, task: &Task) -> Result<Vec<String>> {
    let mut all: Vec<String> =
        task.outcome.iter().flat_map(|o: &Outcome| o.files.clone()).collect();
    all.extend(writes(db, task.number)?.into_iter().map(|one| one.path));
    Ok(all)
}

fn writes(db: &Transaction, number: i64) -> Result<Vec<Write>> {
    let sql = "SELECT path, session, at, own FROM writes WHERE task = ?1 ORDER BY path";
    let mut found = db.prepare(sql)?;
    let of =
        |r: &Row| Ok(Write { path: r.get(0)?, session: r.get(1)?, at: r.get(2)?, own: r.get(3)? });
    Ok(found.query_map([number], of)?.collect::<rusqlite::Result<_>>()?)
}

impl Ran {
    /// The same command, which ended badly after the other one.
    pub fn is_worse_than(&self, other: &Self) -> bool {
        !self.good && self.at > other.at && self.command.trim() == other.command.trim()
    }
}

/// In the order of the columns of `runs`, without its task.
pub(crate) fn of_row(row: &Row, from: usize) -> rusqlite::Result<Ran> {
    Ok(Ran {
        id: row.get(from)?,
        command: row.get(from + 1)?,
        folder: row.get(from + 2)?,
        sure: row.get(from + 3)?,
        good: row.get(from + 4)?,
        code: row.get(from + 5)?,
        began: row.get(from + 6)?,
        at: row.get(from + 7)?,
    })
}

/// In the place of the command that was the check of this condition before. `then` and `files` as in
/// [`at_the_run`].
fn put(
    db: &Transaction,
    task: i64,
    accept: usize,
    ran: &Ran,
    then: &[FileState],
    files: &[FileState],
) -> Result<()> {
    let sql = "INSERT INTO runs (task, command, folder, sure, good, code, began, at)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)";
    let Ran { folder, sure, good, code, began, at, .. } = ran;
    let command = ran.command.trim();
    db.execute(sql, params![task, command, folder, sure, good, code, began, at])?;
    let id = db.last_insert_rowid();
    checks::keep_files(db, "run_files", id, then)?;
    let sql = "DELETE FROM checks WHERE task = ?1 AND accept = ?2 AND kind = 'seen'";
    db.execute(sql, [task, accept as i64])?;
    let sql = "INSERT INTO checks (task, accept, kind, text, at, of_run)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6)";
    db.execute(sql, params![task, accept as i64, Kind::Seen.word(), command, at, id])?;
    let files = at_the_run(*began, then, files);
    checks::keep_files(db, "check_files", db.last_insert_rowid(), &files)
}

/// What was seen goes with the attempt that did it.
pub(crate) fn drop_all(db: &Transaction, number: i64) -> Result<()> {
    db.execute("DELETE FROM runs WHERE task = ?1", [number])?;
    db.execute("DELETE FROM writes WHERE task = ?1", [number])?;
    Ok(())
}

/// Another command has taken their place.
fn drop_unused(db: &Transaction, number: i64) -> Result<()> {
    let sql = "DELETE FROM runs WHERE task = ?1
               AND id NOT IN (SELECT of_run FROM checks WHERE of_run IS NOT NULL)";
    db.execute(sql, [number])?;
    Ok(())
}
