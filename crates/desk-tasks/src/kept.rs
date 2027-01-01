//! What the user has typed and not pressed yet: a proposal that is not approved, one for a
//! project, and a result that is not saved, one for a task. It goes with his press, in the same
//! writing as what the press does, so neither can come back after it.

use crate::form::Fault;
use crate::tasks::{State, Tasks, json, now, one, read};
use crate::{Error, Heard, Result, Run};
use rusqlite::{OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};

/// The bytes of one, as it is stored. A proposal that can be read is far below it.
const LONGEST_KEPT: usize = 2 << 20;

/// A proposal as it stands on the page. No `Debug`: it holds texts.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unapproved {
    /// What is in the field.
    pub text: String,
    /// What the drafts were read from, when the field holds something else since then.
    pub read: Option<String>,
    /// Of the approval, when it can be approved.
    pub key: Option<String>,
    /// The user has changed a draft.
    pub changed: bool,
    /// None: the text was not read yet.
    pub drafts: Option<Vec<Unfinished>>,
}

/// A draft in its fields, as it is typed: a list is a text with one on a line.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Unfinished {
    /// Where it begins in the text, from 1.
    pub line: usize,
    pub name: String,
    pub goal: String,
    pub expected: String,
    pub files: String,
    pub depends: String,
    pub accept: String,
    pub session: Option<i64>,
    pub own_copy: bool,
}

/// The form of a result as it is typed. The proofs are in the order of the conditions.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unsaved {
    pub text: String,
    pub files: String,
    pub proofs: Vec<String>,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Kept<T> {
    pub what: T,
    /// When it was written, in milliseconds since 1970.
    pub at: i64,
}

impl Tasks {
    /// Takes the place of the one before it. One whose key was approved meanwhile is not kept:
    /// it was on its way when the user pressed.
    pub fn keep_unapproved(&self, project: i64, what: &Unapproved) -> Result<()> {
        let text = small(what)?;
        self.write(|db| {
            let there = "SELECT 1 FROM projects WHERE id = ?1";
            if !db.prepare(there)?.exists([project])? {
                return Err(Error::NoProject);
            }
            let approved = "SELECT 1 FROM approvals WHERE key = ?1";
            if db.prepare(approved)?.exists([&what.key])? {
                return Ok(());
            }
            let sql = "INSERT OR REPLACE INTO unapproved (project, key, what, at)
                       VALUES (?1, ?2, ?3, ?4)";
            db.execute(sql, params![project, what.key, text, now()])?;
            Ok(())
        })
    }

    pub fn unapproved(&self, project: i64) -> Result<Option<Kept<Unapproved>>> {
        self.write(|db| find(db, "SELECT what, at FROM unapproved WHERE project = ?1", project))
    }

    /// The user has emptied it.
    pub fn drop_unapproved(&self, project: i64) -> Result<()> {
        self.write(|db| {
            db.execute("DELETE FROM unapproved WHERE project = ?1", [project])?;
            Ok(())
        })
    }

    /// `Late` for an attempt that is over: nothing is kept.
    pub fn keep_unsaved(&self, run: Run, what: &Unsaved) -> Result<Heard> {
        let text = small(what)?;
        self.report(run, |db, task| {
            if task.state == State::Done || (task.state == State::Queued && !task.handed) {
                return Ok(Heard::Late);
            }
            let sql = "INSERT OR REPLACE INTO unsaved (task, what, at) VALUES (?1, ?2, ?3)";
            db.execute(sql, params![run.task, text, now()])?;
            Ok(Heard::Changed)
        })
    }

    pub fn unsaved(&self, number: i64) -> Result<Option<Kept<Unsaved>>> {
        self.write(|db| find(db, "SELECT what, at FROM unsaved WHERE task = ?1", number))
    }

    /// The user has left the form.
    pub fn drop_unsaved(&self, number: i64) -> Result<()> {
        self.write(|db| saved(db, number))
    }

    /// The lead session was given the result of this attempt.
    pub fn tell_lead(&self, run: Run) -> Result<Heard> {
        self.report(run, |db, task| {
            if !matches!(task.state, State::Review | State::Done) {
                return Err(Error::Not(task.state));
            }
            db.execute("UPDATE tasks SET told_lead = ?2 WHERE id = ?1", [run.task, now()])?;
            Ok(Heard::Changed)
        })
    }

    /// When that was, in milliseconds since 1970.
    pub fn told_lead(&self, number: i64) -> Result<Option<i64>> {
        self.write(|db| {
            one(db, number)?;
            let sql = "SELECT told_lead FROM tasks WHERE id = ?1";
            Ok(db.query_row(sql, [number], |r| r.get(0))?)
        })
    }
}

/// In the same writing as the approval.
pub fn approved(db: &Transaction, key: &str) -> Result<()> {
    db.execute("DELETE FROM unapproved WHERE key = ?1", [key])?;
    Ok(())
}

/// In the same writing as the result, or as what makes it needless.
pub fn saved(db: &Transaction, number: i64) -> Result<()> {
    db.execute("DELETE FROM unsaved WHERE task = ?1", [number])?;
    Ok(())
}

fn small(what: &impl Serialize) -> Result<String> {
    let text = json(what);
    if text.len() > LONGEST_KEPT { Err(Error::Text(Fault::TooLong)) } else { Ok(text) }
}

fn find<T: for<'a> Deserialize<'a>>(
    db: &Transaction,
    sql: &str,
    of: i64,
) -> Result<Option<Kept<T>>> {
    let found = db.query_row(sql, [of], |r| Ok((r.get::<_, String>(0)?, r.get(1)?))).optional()?;
    found.map(|(text, at)| Ok(Kept { what: read(&text)?, at })).transpose()
}
