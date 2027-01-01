//! The database: where it is, its numbered forms, and the copy before a form changes.

use crate::{Error, Result};
use rusqlite::{Connection, TransactionBehavior};
use std::fs;
use std::path::Path;
use std::time::Duration;

pub const DATABASE_FILE: &str = "tasks.sqlite";
pub const COPIES_FOLDER: &str = "tasks-copies";

/// The numbered changes of the form. A database at form N has had the first N of them.
/// A change that has been given to the user is never edited: a new one is added after it.
pub const CHANGES: [&str; 3] = [
    "CREATE TABLE projects (
        id        INTEGER PRIMARY KEY,
        folder    TEXT NOT NULL,
        lead      INTEGER,
        last_turn INTEGER NOT NULL DEFAULT 0
    ) STRICT;
    -- One press of the button that approves. A key that is here makes nothing again.
    CREATE TABLE approvals (
        id  INTEGER PRIMARY KEY,
        key TEXT NOT NULL UNIQUE
    ) STRICT;
    -- AUTOINCREMENT: a number is not used again, not even after its task was removed.
    -- `files`, `accept` and `outcome` are JSON.
    CREATE TABLE tasks (
        id         INTEGER PRIMARY KEY AUTOINCREMENT,
        project    INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
        approval   INTEGER NOT NULL REFERENCES approvals(id),
        name       TEXT NOT NULL,
        goal       TEXT NOT NULL,
        expected   TEXT NOT NULL,
        files      TEXT NOT NULL,
        accept     TEXT NOT NULL,
        given_by   INTEGER,
        session    INTEGER NOT NULL,
        account    TEXT NOT NULL,
        own_copy   INTEGER NOT NULL,
        position   INTEGER NOT NULL,
        state      TEXT NOT NULL DEFAULT 'queued',
        handed     INTEGER NOT NULL DEFAULT 0,
        aside      INTEGER NOT NULL DEFAULT 0,
        attempt    INTEGER NOT NULL DEFAULT 0,
        question   TEXT,
        cause      TEXT,
        note       TEXT,
        outcome    TEXT,
        checked_by TEXT,
        changed_at INTEGER NOT NULL
    ) STRICT;
    CREATE INDEX tasks_by_state ON tasks(state);
    CREATE INDEX tasks_by_project ON tasks(project);
    CREATE TABLE depends (
        task    INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
        on_task INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
        PRIMARY KEY (task, on_task)
    ) STRICT, WITHOUT ROWID;
    CREATE TABLE settings (
        only_row INTEGER PRIMARY KEY CHECK (only_row = 1),
        limits   TEXT NOT NULL
    ) STRICT;",
    "-- What is typed and not pressed yet. `what` is JSON, `at` is when it was written.
    CREATE TABLE unapproved (
        project INTEGER PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
        key     TEXT,
        what    TEXT NOT NULL,
        at      INTEGER NOT NULL
    ) STRICT;
    CREATE TABLE unsaved (
        task INTEGER PRIMARY KEY REFERENCES tasks(id) ON DELETE CASCADE,
        what TEXT NOT NULL,
        at   INTEGER NOT NULL
    ) STRICT;
    -- When the lead session was given the result.
    ALTER TABLE tasks ADD COLUMN told_lead INTEGER;",
    "-- When it was last taken, and whether the user does not want to hear of its files.
    ALTER TABLE tasks ADD COLUMN began INTEGER;
    ALTER TABLE tasks ADD COLUMN unfollowed INTEGER NOT NULL DEFAULT 0;
    -- The commands that are checks, and no others: one can have a password in it. `folder` is empty
    -- in that of the project, and `sure` says whether nothing speaks for another one.
    CREATE TABLE runs (
        id      INTEGER PRIMARY KEY AUTOINCREMENT,
        task    INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
        command TEXT NOT NULL,
        folder  TEXT NOT NULL,
        sure    INTEGER NOT NULL,
        good    INTEGER NOT NULL,
        code    INTEGER,
        began   INTEGER NOT NULL,
        at      INTEGER NOT NULL
    ) STRICT;
    CREATE INDEX runs_by_task ON runs(task);
    -- The files that the task was seen to write, and the last one that wrote each: a session, or
    -- NULL for the user. `own`: the task itself has written it.
    CREATE TABLE writes (
        task    INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
        path    TEXT NOT NULL,
        session INTEGER,
        at      INTEGER NOT NULL,
        own     INTEGER NOT NULL,
        PRIMARY KEY (task, path)
    ) STRICT, WITHOUT ROWID;
    -- What vouches for a condition: 'own' is of the user, 'seen' is a command that ended,
    -- 'before' is older than this form, and nobody knows when it was made. `again`: when the user
    -- has looked at the files that were changed after a command.
    CREATE TABLE checks (
        id     INTEGER PRIMARY KEY,
        task   INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
        accept INTEGER NOT NULL,
        kind   TEXT NOT NULL,
        text   TEXT NOT NULL,
        at     INTEGER,
        of_run INTEGER REFERENCES runs(id) ON DELETE CASCADE,
        again  INTEGER
    ) STRICT;
    CREATE INDEX checks_by_task ON checks(task);
    CREATE INDEX checks_by_run ON checks(of_run);
    -- `is_now`: 'file', 'gone' or 'unfollowed'. Only a file has the rest, and one that was not
    -- opened has no sum. `hour` is of its last writing; `born`: when it came to its place.
    CREATE TABLE check_files (
        of_check INTEGER NOT NULL REFERENCES checks(id) ON DELETE CASCADE,
        path     TEXT NOT NULL,
        is_now   TEXT NOT NULL,
        size     INTEGER,
        hour     INTEGER,
        sum      TEXT,
        born     INTEGER,
        PRIMARY KEY (of_check, path)
    ) STRICT, WITHOUT ROWID;
    -- The same, just after a command ended.
    CREATE TABLE run_files (
        of_run INTEGER NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
        path   TEXT NOT NULL,
        is_now TEXT NOT NULL,
        size   INTEGER,
        hour   INTEGER,
        sum    TEXT,
        born   INTEGER,
        PRIMARY KEY (of_run, path)
    ) STRICT, WITHOUT ROWID;
    -- The files of a task as the user last had them before him: when the result was first saved, and
    -- at each check of his.
    CREATE TABLE last_files (
        of_task INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
        path    TEXT NOT NULL,
        is_now  TEXT NOT NULL,
        size    INTEGER,
        hour    INTEGER,
        sum     TEXT,
        born    INTEGER,
        PRIMARY KEY (of_task, path)
    ) STRICT, WITHOUT ROWID;
    -- From now on the proofs in a result are what the session says.
    INSERT INTO checks (task, accept, kind, text)
        SELECT tasks.id, json_extract(proof.value, '$.accept'), 'before',
               json_extract(proof.value, '$.text')
        FROM tasks, json_each(iif(json_valid(outcome), outcome, NULL), '$.proofs') AS proof
        ORDER BY tasks.id, proof.key;
    UPDATE tasks SET outcome = json_set(outcome, '$.proofs', json('[]'))
        WHERE json_valid(outcome);",
];

/// Everything that can fail on a database that is not ours is asked before the first write.
pub fn open(folder: &Path, changes: &[&str]) -> Result<Connection> {
    fs::create_dir_all(folder)?;
    let mut db = Connection::open(folder.join(DATABASE_FILE))?;
    // Long enough for a window that is just closing.
    db.busy_timeout(Duration::from_millis(1500))?;
    // One at a time: whoever opens the tasks marks as interrupted what was in work.
    db.pragma_update(None, "locking_mode", "EXCLUSIVE")?;
    let form: i64 = db.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    let form = usize::try_from(form).map_err(|_| Error::Damaged)?;
    if form > changes.len() {
        return Err(Error::Newer);
    }
    let sound: String = db.query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;
    let tables: i64 = db.query_row("SELECT count(*) FROM sqlite_master", [], |row| row.get(0))?;
    if sound != "ok" || (form == 0) != (tables == 0) {
        return Err(Error::Damaged);
    }
    db.pragma_update(None, "journal_mode", "WAL")?;
    // A start that is told must be on the disk before the text is sent, also when the power
    // goes: else the task would start a second time.
    db.pragma_update(None, "synchronous", "FULL")?;
    db.pragma_update(None, "foreign_keys", true)?;
    // What is erased is written over.
    db.pragma_update(None, "secure_delete", true)?;
    db.execute_batch("BEGIN IMMEDIATE; COMMIT;")?;
    if form > 0 && form < changes.len() {
        copy(&db, folder, form)?;
    }
    for (n, change) in changes.iter().enumerate().skip(form) {
        let step = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        step.execute_batch(change)?;
        step.pragma_update(None, "user_version", (n + 1) as i64)?;
        step.commit()?;
    }
    Ok(db)
}

/// A whole and separate copy. An earlier one is never replaced.
fn copy(db: &Connection, folder: &Path, form: usize) -> Result<()> {
    let folder = folder.join(COPIES_FOLDER);
    fs::create_dir_all(&folder)?;
    let names = (1..).map(|n| folder.join(format!("form-{form}-copy-{n}.sqlite")));
    let free = names.into_iter().find(|p| !p.exists());
    let free = free.as_deref().and_then(Path::to_str).ok_or(Error::NoProject)?;
    db.execute("VACUUM INTO ?1", [free])?;
    Ok(())
}
