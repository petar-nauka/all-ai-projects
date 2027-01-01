//! What vouches for a condition of a task, and how the files of the task were at that moment.
//! What a session says of its own work is a [`Proof`](crate::Proof) in its result and vouches
//! for nothing. The caller looks at the files: here they are only compared.

use crate::form::{self, LONGEST_TEXT};
use crate::seen::{self, Ran};
use crate::tasks::{Proof, State, Task, Tasks, check_proof, fits, now, one};
use crate::{Error, Result};
use rusqlite::{Row, Transaction, params};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Kind {
    /// The user has checked it himself.
    Own,
    /// The program has seen a command end: see [`Ran`].
    Seen,
    /// Written before the program kept who has checked, when, and which files.
    Before,
}

impl Kind {
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Own => "own",
            Self::Seen => "seen",
            Self::Before => "before",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Check {
    pub id: i64,
    /// Which of the conditions, from 0.
    pub accept: usize,
    pub kind: Kind,
    pub text: String,
    /// In milliseconds since 1970. Not known of one from before.
    pub at: Option<i64>,
    /// The command, of one that was seen.
    pub ran: Option<Ran>,
    /// When the user has looked at the files that were changed after it.
    pub again: Option<i64>,
}

impl Check {
    /// Whether it says that the condition holds. One from before may be only the word of the
    /// session.
    pub fn vouches(&self) -> bool {
        self.kind != Kind::Before && self.ran.as_ref().is_none_or(|ran| ran.good)
    }
}

/// How a file was when somebody looked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    File {
        size: u64,
        /// Of its last writing, in milliseconds since 1970.
        hour: i64,
        /// When it came to its place: a file that was copied there keeps the hour of its writing.
        born: i64,
        /// Of its content. None: it was not opened, so size and hour have to do.
        sum: Option<String>,
    },
    Gone,
    /// A folder, or a file that could not be asked about. Nothing is said of it.
    Unfollowed,
}

impl Content {
    /// The same content is the same file, whenever it was written.
    pub fn is_same(&self, now: &Self) -> bool {
        match (self, now) {
            (Self::Unfollowed, _) | (_, Self::Unfollowed) => true,
            (Self::File { sum: Some(then), .. }, Self::File { sum: Some(now), .. }) => then == now,
            _ => self.looks_same(now),
        }
    }

    /// Without its content.
    pub fn looks_same(&self, now: &Self) -> bool {
        match (self, now) {
            (
                Self::File { size, hour, born, .. },
                Self::File { size: size_now, hour: hour_now, born: born_now, .. },
            ) => (size, hour, born) == (size_now, hour_now, born_now),
            _ => self == now,
        }
    }
}

/// A file of a task, by its name in the result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileState {
    pub path: String,
    pub is: Content,
}

/// The last check of a condition, if it says that it holds, with the files as they were at it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    pub check: i64,
    pub files: Vec<FileState>,
}

impl Tasks {
    /// The user has checked a condition himself, with the files as they are now.
    pub fn prove(&self, number: i64, proof: &Proof, files: &[FileState]) -> Result<()> {
        self.write(|db| {
            let task = one(db, number)?;
            if task.state != State::Review || task.outcome.is_none() {
                return Err(Error::Not(task.state));
            }
            check_proof(proof, &task)?;
            has_seen(db, number, files)?;
            let sql = "INSERT INTO checks (task, accept, kind, text, at)
                       VALUES (?1, ?2, 'own', ?3, ?4)";
            db.execute(sql, params![number, proof.accept as i64, proof.text, now()])?;
            keep_files(db, "check_files", db.last_insert_rowid(), files)?;
            follow(db, number, true)
        })
    }

    /// The user has looked at the files that were changed after these checks, and they hold.
    pub fn prove_again(&self, number: i64, checks: &[i64], files: &[FileState]) -> Result<()> {
        self.write(|db| {
            can_be_followed(&one(db, number)?)?;
            has_seen(db, number, files)?;
            for check in checks {
                // The hour of a command stays what it was.
                let sql = "UPDATE checks SET at = iif(kind = 'own', ?3, at),
                           again = iif(kind = 'seen', ?3, NULL)
                           WHERE id = ?1 AND task = ?2 AND kind <> 'before'";
                if db.execute(sql, [*check, number, now()])? == 1 {
                    db.execute("DELETE FROM check_files WHERE of_check = ?1", [check])?;
                    keep_files(db, "check_files", *check, files)?;
                }
            }
            follow(db, number, true)
        })
    }

    /// The user does not want to hear of the files of this task. A new check of his ends it.
    pub fn unfollow(&self, number: i64) -> Result<()> {
        self.write(|db| {
            can_be_followed(&one(db, number)?)?;
            follow(db, number, false)
        })
    }

    /// One for each condition whose last check holds and has its files.
    pub fn checked(&self, number: i64) -> Result<Vec<Checked>> {
        self.write(|db| {
            let sql = "SELECT max(checks.id) FROM checks LEFT JOIN runs ON runs.id = of_run
                       WHERE checks.task = ?1 GROUP BY accept
                       HAVING kind = 'own' OR (kind = 'seen' AND good) ORDER BY accept";
            let mut last = db.prepare(sql)?;
            let last = last.query_map([number], |r| r.get(0))?;
            let last = last.collect::<rusqlite::Result<Vec<i64>>>()?;
            let of = |check| Ok(Checked { check, files: files_of(db, "check_files", check)? });
            last.into_iter().map(of).collect()
        })
    }

    /// The files as the user last had them before him. Of a result that was saved before the program
    /// kept them there are none.
    pub fn last_files(&self, number: i64) -> Result<Vec<FileState>> {
        self.write(|db| files_of(db, "last_files", number))
    }
}

/// The user has these files before him now, and says something of them.
pub(crate) fn has_seen(db: &Transaction, number: i64, files: &[FileState]) -> Result<()> {
    db.execute("DELETE FROM last_files WHERE of_task = ?1", [number])?;
    keep_files(db, "last_files", number, files)
}

/// They go with the texts of the task and with its attempt.
pub(crate) fn drop_all(db: &Transaction, number: i64) -> Result<()> {
    db.execute("DELETE FROM checks WHERE task = ?1", [number])?;
    db.execute("DELETE FROM last_files WHERE of_task = ?1", [number])?;
    seen::drop_all(db, number)
}

/// The result says something else, and that one nobody has read. A command that was seen is of the
/// files, whatever is written of them.
pub(crate) fn drop_read(db: &Transaction, number: i64) -> Result<()> {
    db.execute("DELETE FROM checks WHERE task = ?1 AND kind <> 'seen'", [number])?;
    Ok(())
}

/// Of one task, or of all of a project, in the order in which they were made.
pub(crate) fn of(db: &Transaction, column: &str, id: i64) -> Result<Vec<(i64, Check)>> {
    let sql = format!(
        "SELECT checks.task, checks.id, checks.accept, checks.kind, checks.text, checks.at,
         checks.again, runs.id, command, folder, sure, good, code, runs.began, runs.at
         FROM checks JOIN tasks ON tasks.id = checks.task LEFT JOIN runs ON runs.id = checks.of_run
         WHERE tasks.{column} = ?1
         ORDER BY checks.id"
    );
    let mut all = db.prepare(&sql)?;
    let mut found = all.query([id])?;
    let mut checks = vec![];
    while let Some(row) = found.next()? {
        let kind = match row.get::<_, String>(3)?.as_str() {
            "own" => Kind::Own,
            "seen" => Kind::Seen,
            "before" => Kind::Before,
            _ => return Err(Error::Damaged),
        };
        let accept = usize::try_from(row.get::<_, i64>(2)?).map_err(|_| Error::Damaged)?;
        let ran = row.get::<_, Option<i64>>(7)?.map(|_| seen::of_row(row, 7)).transpose()?;
        if ran.is_some() != (kind == Kind::Seen) {
            return Err(Error::Damaged);
        }
        let (text, at, again) = (row.get(4)?, row.get(5)?, row.get(6)?);
        let check = Check { id: row.get(1)?, accept, kind, text, at, ran, again };
        checks.push((row.get(0)?, check));
    }
    Ok(checks)
}

fn can_be_followed(task: &Task) -> Result<()> {
    let is = matches!(task.state, State::Review | State::Done);
    if is { Ok(()) } else { Err(Error::Not(task.state)) }
}

pub(crate) fn follow(db: &Transaction, number: i64, yes: bool) -> Result<()> {
    db.execute("UPDATE tasks SET unfollowed = ?2 WHERE id = ?1", params![number, !yes])?;
    Ok(())
}

/// Into `check_files`, `run_files` or `last_files`, whose first column names what they are of. A name
/// that is there stays as it is.
pub(crate) fn keep_files(
    db: &Transaction,
    table: &str,
    of: i64,
    files: &[FileState],
) -> Result<()> {
    // The same name can stand twice in a result.
    let sql = format!("INSERT OR IGNORE INTO {table} VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)");
    let mut keep = db.prepare(&sql)?;
    for FileState { path, is } in files {
        fits(form::needed(path, LONGEST_TEXT))?;
        let (word, size, hour, sum, born) = match is {
            Content::File { size, hour, born, sum } => {
                ("file", Some(*size as i64), Some(*hour), sum.as_deref(), Some(*born))
            }
            Content::Gone => ("gone", None, None, None, None),
            Content::Unfollowed => ("unfollowed", None, None, None, None),
        };
        keep.execute(params![of, path, word, size, hour, sum, born])?;
    }
    Ok(())
}

pub(crate) fn files_of(db: &Transaction, table: &str, of: i64) -> Result<Vec<FileState>> {
    let first = match table {
        "run_files" => "of_run",
        "last_files" => "of_task",
        _ => "of_check",
    };
    let sql = format!("SELECT path, is_now, size, hour, sum, born FROM {table} WHERE {first} = ?1");
    let mut found = db.prepare(&sql)?;
    let mut found = found.query([of])?;
    let mut files = vec![];
    while let Some(row) = found.next()? {
        files.push(file_of(row)?);
    }
    Ok(files)
}

fn file_of(row: &Row) -> Result<FileState> {
    let is = match row.get::<_, String>(1)?.as_str() {
        "file" => Content::File {
            size: u64::try_from(row.get::<_, i64>(2)?).map_err(|_| Error::Damaged)?,
            hour: row.get(3)?,
            born: row.get(5)?,
            sum: row.get(4)?,
        },
        "gone" => Content::Gone,
        "unfollowed" => Content::Unfollowed,
        _ => return Err(Error::Damaged),
    };
    Ok(FileState { path: row.get(0)?, is })
}
