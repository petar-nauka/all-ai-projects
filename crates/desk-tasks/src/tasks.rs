//! The tasks and what can happen to them.

use crate::checks::{self, Check};
use crate::files::{self, Key};
use crate::form::{self, Draft, Fault, Field, LONGEST_TEXT, Place, Problem};
use crate::kept;
use crate::queue::{Board, Limits, Open, Project, Queue, Why};
use crate::store::{self, CHANGES};
use crate::{Error, Result};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

/// Of the task, not of its conversation and not of its process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum State {
    Queued,
    Working,
    /// For a person.
    Waiting,
    Review,
    Done,
    Interrupted,
    Failed,
}

impl State {
    const ALL: [(Self, &str); 7] = [
        (Self::Queued, "queued"),
        (Self::Working, "working"),
        (Self::Waiting, "waiting"),
        (Self::Review, "review"),
        (Self::Done, "done"),
        (Self::Interrupted, "interrupted"),
        (Self::Failed, "failed"),
    ];

    fn word(self) -> &'static str {
        Self::ALL[self as usize].1
    }

    fn of(word: &str) -> Result<Self> {
        let found = Self::ALL.iter().find(|(_, w)| *w == word);
        found.map(|(state, _)| *state).ok_or(Error::Damaged)
    }
}

/// Who gave a task or checked it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum By {
    Person,
    Session(i64),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Worker {
    pub session: i64,
    /// The id of the account, never an email.
    pub account: String,
}

/// A draft that the user approved, with whom he chose for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub draft: Draft,
    pub worker: Worker,
    /// It works on a copy of the project, so it shares no file with another task.
    pub own_copy: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Approved {
    /// In the order in which they were given.
    pub tasks: Vec<i64>,
    /// They were there already: this approval came a second time and made nothing.
    pub known: bool,
}

/// One attempt at a task. What is reported about an earlier attempt changes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Run {
    pub task: i64,
    pub attempt: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Take {
    /// Now, and only now, may the text go to the session. This is said once.
    Taken(Run),
    /// It was taken before. Nothing is to be sent.
    Known(State),
    NotYet(Vec<Why>),
}

/// What became of a report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Heard {
    Changed,
    /// It was so already.
    Same,
    /// The attempt is over, or it is not the last one.
    Late,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Cause {
    /// By a person, in Project Desk or in the session.
    Person,
    /// Project Desk was closed, or fell, while it was in work.
    Restart,
}

/// How a condition was checked, in words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proof {
    /// Which of the conditions, from 0.
    pub accept: usize,
    pub text: String,
}

/// What a task gives back.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    /// Only what was chosen, never the whole conversation.
    pub text: String,
    /// The files that were changed, as names inside the project.
    pub files: Vec<String>,
    /// What the session says of its work. It vouches for nothing: see [`Check`].
    pub proofs: Vec<Proof>,
}

/// What is missing before a task can be done.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Gap {
    Text,
    /// Nobody but the session has checked this condition, from 0, or its check ended badly.
    Proof(usize),
}

#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Task {
    pub number: i64,
    pub project: i64,
    pub name: String,
    pub goal: String,
    pub expected: String,
    pub files: Vec<String>,
    pub accept: Vec<String>,
    pub depends: Vec<i64>,
    pub given_by: By,
    pub worker: Worker,
    pub own_copy: bool,
    pub state: State,
    /// Handed over, and no event has said yet that it is worked on.
    pub handed: bool,
    pub aside: bool,
    /// How many times it was taken.
    pub attempt: i64,
    /// What it asked. Of `Waiting`, and of one that a restart cut while it waited.
    pub question: Option<String>,
    /// Of `Interrupted`.
    pub cause: Option<Cause>,
    /// Of `Failed`, a word or a sentence of the caller.
    pub failure: Option<String>,
    /// Why it goes again.
    pub note: Option<String>,
    pub outcome: Option<Outcome>,
    pub checks: Vec<Check>,
    /// The user does not want to hear of its files.
    pub unfollowed: bool,
    pub checked_by: Option<By>,
    /// When it was last taken, in milliseconds since 1970.
    pub began: Option<i64>,
    /// When the state changed, in milliseconds since 1970.
    pub changed_at: i64,
}

impl Task {
    /// While this is not empty the task stays for review.
    pub fn gaps(&self) -> Vec<Gap> {
        let mut gaps = vec![];
        if self.outcome.as_ref().is_none_or(|o| o.text.trim().is_empty()) {
            gaps.push(Gap::Text);
        }
        // The last one decides: a command can fail after the user has read the files.
        let last = |n: &usize| self.checks.iter().rev().find(|c| c.accept == *n);
        let proved = |n: &usize| last(n).is_some_and(Check::vouches);
        gaps.extend((0..self.accept.len()).filter(|n| !proved(n)).map(Gap::Proof));
        gaps
    }

    /// Files that were changed though the task was not allowed to.
    pub fn outside(&self) -> Vec<&str> {
        let allowed: Vec<_> = self.files.iter().map(|f| Key::new("", f)).collect();
        let changed = self.outcome.iter().flat_map(|o| &o.files).map(String::as_str);
        changed.filter(|f| !allowed.iter().any(|a| a.holds(&Key::new("", f)))).collect()
    }
}

/// The line for a log: numbers and states. No name, no goal, no file, no result.
impl std::fmt::Debug for Task {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "task {} project {} session {} {}{}{} attempt {} files {} depends {:?} gaps {} at {}",
            self.number,
            self.project,
            self.worker.session,
            self.state.word(),
            if self.handed { " handed" } else { "" },
            if self.aside { " aside" } else { "" },
            self.attempt,
            self.files.len(),
            self.depends,
            self.gaps().len(),
            self.changed_at,
        )
    }
}

/// All tasks. It can be shared between threads: each call is whole before the next begins.
#[derive(Debug)]
pub struct Tasks {
    db: Mutex<Connection>,
    folder: PathBuf,
}

const MOST_CHANGED: usize = 10_000;
const LONGEST_KEY: usize = 100;

impl Tasks {
    /// Opens the tasks in a folder of the program. What was in work when they were last open,
    /// or waited for a person in the middle of it, is marked as interrupted, and nothing starts
    /// again by itself. The program that asked is gone; its question stays to be read.
    pub fn open(folder: &Path) -> Result<Self> {
        Self::open_at(folder, &CHANGES)
    }

    fn open_at(folder: &Path, changes: &[&str]) -> Result<Self> {
        let db = store::open(folder, changes)?;
        let tasks = Self { db: Mutex::new(db), folder: std::fs::canonicalize(folder)? };
        tasks.write(|db| {
            let sql = "UPDATE tasks SET state = 'interrupted', cause = 'restart', handed = 0,
                       aside = 0, changed_at = ?1
                       WHERE state IN ('working', 'waiting') OR handed = 1";
            db.execute(sql, [now()])?;
            let folders: Vec<String> = rows(db, "SELECT folder FROM projects", |r| r.get(0))?;
            folders.iter().try_for_each(|f| tasks.is_outside(f))
        })?;
        Ok(tasks)
    }

    /// All of it, or nothing.
    pub(crate) fn write<T>(&self, change: impl FnOnce(&Transaction) -> Result<T>) -> Result<T> {
        let mut db = self.db.lock().unwrap_or_else(PoisonError::into_inner);
        let all = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let done = change(&all)?;
        all.commit()?;
        Ok(done)
    }

    fn is_outside(&self, project: &str) -> Result<()> {
        let mine = Key::new(&self.folder.to_string_lossy(), "");
        if Key::new(project, "").holds(&mine) { Err(Error::InsideProject) } else { Ok(()) }
    }

    /// Tells of a project, or of what changed in it. `folder` is its full real path.
    pub fn set_project(&self, project: i64, folder: &str, lead: Option<i64>) -> Result<()> {
        self.is_outside(folder)?;
        self.write(|db| {
            let sql = "INSERT INTO projects (id, folder, lead) VALUES (?1, ?2, ?3)
                       ON CONFLICT (id) DO UPDATE SET folder = ?2, lead = ?3";
            db.execute(sql, params![project, folder, lead])?;
            Ok(())
        })
    }

    /// Removes a project and its tasks. Not while one of them is in work.
    pub fn forget_project(&self, project: i64) -> Result<()> {
        self.write(|db| {
            let sql = "SELECT state FROM tasks
                       WHERE project = ?1 AND (state IN ('working', 'waiting') OR handed = 1)";
            let busy: Option<String> = db.query_row(sql, [project], |r| r.get(0)).optional()?;
            if let Some(state) = busy {
                return Err(Error::Not(State::of(&state)?));
            }
            let gone = db.execute("DELETE FROM projects WHERE id = ?1", [project])?;
            if gone == 0 { Err(Error::NoProject) } else { Ok(()) }
        })
    }

    pub fn limits(&self) -> Result<Limits> {
        self.write(limits)
    }

    /// Nothing that is in work stops. A lower limit holds back the next ones.
    pub fn set_limits(&self, limits: Limits) -> Result<()> {
        if !(1..=100).contains(&limits.total) || !(1..=100).contains(&limits.in_project) {
            return Err(Error::BadLimits);
        }
        self.write(|db| {
            let sql = "INSERT OR REPLACE INTO settings (only_row, limits) VALUES (1, ?1)";
            db.execute(sql, [json(&limits)])?;
            Ok(())
        })
    }

    /// A key for one approval. The window asks for it when it shows the preview.
    pub fn new_key(&self) -> Result<String> {
        self.write(|db| Ok(db.query_row("SELECT hex(randomblob(16))", [], |r| r.get(0))?))
    }

    /// What an approval of these drafts would refuse, in the same words, or nothing. It asks
    /// for no key and no session, and stores nothing.
    pub fn check(&self, project: i64, drafts: &[Draft]) -> Result<Vec<Problem>> {
        self.write(|db| check_drafts(db, project, drafts))
    }

    /// The user has approved these. All become tasks in the queue, or none. The same key a
    /// second time makes nothing and gives the tasks of the first time.
    pub fn approve(&self, key: &str, project: i64, by: By, orders: &[Order]) -> Result<Approved> {
        if let Some(fault) = form::needed(key, LONGEST_KEY) {
            return Err(Error::Text(fault));
        }
        self.write(|db| {
            let sql = "SELECT id FROM approvals WHERE key = ?1";
            let before: Option<i64> = db.query_row(sql, [key], |r| r.get(0)).optional()?;
            if let Some(before) = before {
                let sql = "SELECT id FROM tasks WHERE approval = ?1 ORDER BY id";
                let mut found = db.prepare(sql)?;
                let tasks = found.query_map([before], |r| r.get(0))?;
                let tasks = tasks.collect::<rusqlite::Result<_>>()?;
                return Ok(Approved { tasks, known: true });
            }
            let drafts: Vec<Draft> = orders.iter().map(|o| o.draft.clone()).collect();
            let problems = check_drafts(db, project, &drafts)?;
            if !problems.is_empty() {
                return Err(Error::Drafts(problems));
            }
            for order in orders {
                fits(form::needed(&order.worker.account, LONGEST_KEY))?;
            }

            db.execute("INSERT INTO approvals (key) VALUES (?1)", [key])?;
            let approval = db.last_insert_rowid();
            let mut numbers = HashMap::new();
            let mut tasks = vec![];
            for Order { draft, worker, own_copy } in orders {
                let sql = "INSERT INTO tasks (project, approval, name, goal, expected, files,
                           accept, given_by, session, account, own_copy, position, changed_at)
                           SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11,
                           coalesce(max(position), 0) + 1, ?12 FROM tasks";
                let given_by = match by {
                    By::Person => None,
                    By::Session(id) => Some(id),
                };
                db.execute(
                    sql,
                    params![
                        project,
                        approval,
                        draft.name,
                        draft.goal,
                        draft.expected,
                        json(&draft.files),
                        json(&draft.accept),
                        given_by,
                        worker.session,
                        worker.account,
                        own_copy,
                        now()
                    ],
                )?;
                numbers.insert(draft.name.as_str(), db.last_insert_rowid());
                tasks.push(db.last_insert_rowid());
            }
            for (draft, task) in drafts.iter().zip(&tasks) {
                for name in &draft.depends {
                    let on = form::number(name).unwrap_or_else(|| numbers[name.as_str()]);
                    let sql = "INSERT OR IGNORE INTO depends (task, on_task) VALUES (?1, ?2)";
                    db.execute(sql, [*task, on])?;
                }
            }
            kept::approved(db, key)?;
            Ok(Approved { tasks, known: false })
        })
    }

    pub fn queue(&self) -> Result<Queue> {
        self.write(|db| Ok(board(db)?.decide()))
    }

    /// Takes a place for a task, just before its text goes to the session. The order of
    /// `may_start` is not asked for here, so that the user can put another one first; every
    /// other rule is.
    pub fn take(&self, number: i64) -> Result<Take> {
        self.write(|db| {
            let task = one(db, number)?;
            if task.state != State::Queued || task.handed {
                return Ok(Take::Known(task.state));
            }
            let why = board(db)?.why_not(number).ok_or(Error::NoTask)?;
            if !why.is_empty() {
                return Ok(Take::NotYet(why));
            }
            let sql = "UPDATE tasks SET handed = 1, attempt = attempt + 1, began = ?2,
                       changed_at = ?2 WHERE id = ?1";
            db.execute(sql, [number, now()])?;
            let sql = "UPDATE projects SET last_turn = (SELECT max(last_turn) FROM projects) + 1
                       WHERE id = ?1";
            db.execute(sql, [task.project])?;
            Ok(Take::Taken(Run { task: number, attempt: task.attempt + 1 }))
        })
    }

    /// The text was not sent after all. The task keeps its place in the queue.
    pub fn give_back(&self, run: Run) -> Result<Heard> {
        self.report(run, |db, task| {
            if !task.handed {
                return Ok(Heard::Late);
            }
            db.execute("UPDATE tasks SET handed = 0 WHERE id = ?1", [run.task])?;
            Ok(Heard::Changed)
        })
    }

    /// The client has said that it works on it. That its process is alive is not enough.
    /// This holds also when all places are taken: work that goes on is not held back.
    pub fn works(&self, run: Run) -> Result<Heard> {
        self.report(run, |db, task| match task.state {
            State::Working if !task.aside => Ok(Heard::Same),
            State::Working | State::Waiting => put(db, run.task, State::Working, None, None),
            State::Queued if task.handed => put(db, run.task, State::Working, None, None),
            _ => Ok(Heard::Late),
        })
    }

    /// The client waits for a person.
    pub fn asks(&self, run: Run, question: &str) -> Result<Heard> {
        fits(form::needed(question, LONGEST_TEXT))?;
        self.report(run, |db, task| {
            if !is_running(task) {
                return Ok(Heard::Late);
            }
            if task.question.as_deref() == Some(question) {
                return Ok(Heard::Same);
            }
            put(db, run.task, State::Waiting, Some(question), None)
        })
    }

    /// The lead session waits for the results of others, so its place is free. `works` ends it.
    pub fn steps_aside(&self, run: Run) -> Result<Heard> {
        self.report(run, |db, task| {
            let sql = "SELECT lead FROM projects WHERE id = ?1";
            let lead: Option<i64> = db.query_row(sql, [task.project], |r| r.get(0))?;
            if lead != Some(task.worker.session) {
                return Err(Error::NotLead);
            }
            if task.state != State::Working {
                return Ok(Heard::Late);
            }
            if task.aside {
                return Ok(Heard::Same);
            }
            let sql = "UPDATE tasks SET aside = 1, changed_at = ?2 WHERE id = ?1";
            db.execute(sql, [run.task, now()])?;
            Ok(Heard::Changed)
        })
    }

    /// The task has given something back and goes to review, with proof or without. While it
    /// is there another result replaces it. A result can also be found after a restart, in
    /// the conversation.
    pub fn result(&self, run: Run, outcome: &Outcome) -> Result<Heard> {
        self.report(run, |db, task| {
            check_outcome(outcome, task)?;
            if task.outcome.as_ref() == Some(outcome) {
                kept::saved(db, run.task)?;
                return Ok(Heard::Same);
            }
            let found = task.cause == Some(Cause::Restart);
            if !(is_running(task) || task.state == State::Review || found) {
                return Ok(Heard::Late);
            }
            if task.outcome.as_ref().is_some_and(|before| before.text != outcome.text) {
                checks::drop_read(db, run.task)?;
            }
            put(db, run.task, State::Review, None, None)?;
            let sql = "UPDATE tasks SET outcome = ?2 WHERE id = ?1";
            db.execute(sql, params![run.task, json(outcome)])?;
            kept::saved(db, run.task)?;
            Ok(Heard::Changed)
        })
    }

    pub fn failed(&self, run: Run, why: &str) -> Result<Heard> {
        fits(form::needed(why, LONGEST_TEXT))?;
        self.report(run, |db, task| match task.state {
            State::Failed => Ok(Heard::Same),
            _ if is_running(task) => put(db, run.task, State::Failed, None, Some(why)),
            _ => Ok(Heard::Late),
        })
    }

    /// A person has stopped it, in the queue or in work. The caller has ended the work itself.
    pub fn stop(&self, number: i64) -> Result<Heard> {
        self.write(|db| match one(db, number)?.state {
            State::Interrupted => Ok(Heard::Same),
            state @ (State::Done | State::Failed) => Err(Error::Not(state)),
            _ => put(db, number, State::Interrupted, None, Some("person")),
        })
    }

    /// Somebody has checked the task and it is done. Only this makes it so.
    pub fn accept(&self, number: i64, by: By) -> Result<Heard> {
        self.write(|db| {
            let task = one(db, number)?;
            match task.state {
                State::Done => return Ok(Heard::Same),
                State::Review => {}
                state => return Err(Error::Not(state)),
            }
            if by == By::Session(task.worker.session) {
                return Err(Error::OwnWork);
            }
            let gaps = task.gaps();
            if !gaps.is_empty() {
                return Err(Error::Gaps(gaps));
            }
            put(db, number, State::Done, None, None)?;
            let by = match by {
                By::Person => "person".to_owned(),
                By::Session(id) => id.to_string(),
            };
            db.execute("UPDATE tasks SET checked_by = ?2 WHERE id = ?1", params![number, by])?;
            Ok(Heard::Changed)
        })
    }

    /// The user wants it done again, by the same worker or another. It goes to the end of the
    /// queue, and what its last attempt still says changes nothing.
    pub fn again(&self, number: i64, worker: Option<&Worker>, note: &str) -> Result<Heard> {
        fits(form::any(note, LONGEST_TEXT))?;
        self.write(|db| {
            let task = one(db, number)?;
            match task.state {
                State::Queued => return Ok(Heard::Same),
                State::Review | State::Interrupted | State::Failed => {}
                state => return Err(Error::Not(state)),
            }
            // Its texts were erased.
            fits(form::needed(&task.goal, LONGEST_TEXT))?;
            let worker = worker.unwrap_or(&task.worker);
            fits(form::needed(&worker.account, LONGEST_KEY))?;
            put(db, number, State::Queued, None, None)?;
            let sql = "UPDATE tasks SET session = ?2, account = ?3, note = ?4, outcome = NULL,
                       told_lead = NULL, position = (SELECT max(position) FROM tasks) + 1 WHERE id = ?1";
            let note = Some(note).filter(|n| !n.trim().is_empty());
            db.execute(sql, params![number, worker.session, worker.account, note])?;
            checks::drop_all(db, number)?;
            kept::saved(db, number)?;
            Ok(Heard::Changed)
        })
    }

    /// Whether a task that waits its turn works on a copy of its own.
    pub fn set_own_copy(&self, number: i64, own_copy: bool) -> Result<()> {
        self.write(|db| {
            let task = one(db, number)?;
            if task.state != State::Queued || task.handed {
                return Err(Error::Not(task.state));
            }
            db.execute("UPDATE tasks SET own_copy = ?2 WHERE id = ?1", params![number, own_copy])?;
            Ok(())
        })
    }

    pub fn task(&self, number: i64) -> Result<Task> {
        self.write(|db| one(db, number))
    }

    /// The tasks of a project, by number.
    pub fn tasks(&self, project: i64) -> Result<Vec<Task>> {
        self.write(|db| {
            let mut depends: HashMap<i64, Vec<i64>> = HashMap::new();
            for (task, on) in rows(db, "SELECT task, on_task FROM depends", |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))
            })? {
                depends.entry(task).or_default().push(on);
            }
            let sql = format!("SELECT {COLUMNS} FROM tasks WHERE project = ?1 ORDER BY id");
            let mut all = db.prepare(&sql)?;
            let mut found = all.query([project])?;
            let mut checks: HashMap<i64, Vec<Check>> = HashMap::new();
            for (task, check) in checks::of(db, "project", project)? {
                checks.entry(task).or_default().push(check);
            }
            let mut tasks = vec![];
            while let Some(row) = found.next()? {
                let mut task = task_of(row)?;
                task.depends = depends.remove(&task.number).unwrap_or_default();
                task.checks = checks.remove(&task.number).unwrap_or_default();
                tasks.push(task);
            }
            Ok(tasks)
        })
    }

    /// Erases the texts of a finished task. Its number, its state and what depends on it stay.
    /// The copies that were made before a change of the form are not touched.
    pub fn erase(&self, number: i64) -> Result<()> {
        self.write(|db| {
            let task = one(db, number)?;
            if !matches!(task.state, State::Done | State::Interrupted | State::Failed) {
                return Err(Error::Not(task.state));
            }
            let sql = "UPDATE tasks SET name = '', goal = '', expected = '', files = '[]',
                       accept = '[]', question = NULL, note = NULL, outcome = NULL,
                       cause = CASE state WHEN 'failed' THEN '' ELSE cause END WHERE id = ?1";
            db.execute(sql, [number])?;
            checks::drop_all(db, number)?;
            kept::saved(db, number)
        })
    }

    pub(crate) fn report(
        &self,
        run: Run,
        change: impl FnOnce(&Transaction, &Task) -> Result<Heard>,
    ) -> Result<Heard> {
        self.write(|db| {
            let task = one(db, run.task)?;
            if task.attempt == run.attempt { change(db, &task) } else { Ok(Heard::Late) }
        })
    }
}

/// Handed over, in work, or waiting in the middle of it.
pub(crate) fn is_running(task: &Task) -> bool {
    task.handed || matches!(task.state, State::Working | State::Waiting)
}

/// A new state, and nothing left of the one before.
fn put(
    db: &Transaction,
    number: i64,
    state: State,
    question: Option<&str>,
    cause: Option<&str>,
) -> Result<Heard> {
    let sql = "UPDATE tasks SET state = ?2, question = ?3, cause = ?4, handed = 0, aside = 0,
               changed_at = ?5 WHERE id = ?1";
    db.execute(sql, params![number, state.word(), question, cause, now()])?;
    Ok(Heard::Changed)
}

pub(crate) fn fits(fault: Option<Fault>) -> Result<()> {
    fault.map_or(Ok(()), |fault| Err(Error::Text(fault)))
}

/// The drafts as a whole, also with the tasks of the project that they name by number.
fn check_drafts(db: &Transaction, project: i64, drafts: &[Draft]) -> Result<Vec<Problem>> {
    let there = db.query_row("SELECT 1 FROM projects WHERE id = ?1", [project], |_| Ok(()));
    there.optional()?.ok_or(Error::NoProject)?;
    let mut problems = form::check(drafts);
    let mut exists = db.prepare("SELECT 1 FROM tasks WHERE id = ?1 AND project = ?2")?;
    for (n, draft) in drafts.iter().enumerate() {
        for (i, name) in draft.depends.iter().enumerate() {
            let Some(number) = form::number(name) else { continue };
            if !exists.exists([number, project])? {
                let place = Place::Draft(n, Field::Depends(i));
                problems.push(Problem { place, fault: Fault::UnknownTask });
            }
        }
    }
    Ok(problems)
}

fn check_outcome(outcome: &Outcome, task: &Task) -> Result<()> {
    fits(form::any(&outcome.text, 10 * LONGEST_TEXT))?;
    let too_many = outcome.files.len() > MOST_CHANGED || outcome.proofs.len() > 1000;
    fits(too_many.then_some(Fault::TooMany))?;
    for file in &outcome.files {
        fits((!files::is_inside(file)).then_some(Fault::BadFile))?;
        fits(form::any(file, 1000))?;
    }
    outcome.proofs.iter().try_for_each(|proof| check_proof(proof, task))
}

pub(crate) fn check_proof(proof: &Proof, task: &Task) -> Result<()> {
    fits((proof.accept >= task.accept.len()).then_some(Fault::NotOfTheForm))?;
    fits(form::needed(&proof.text, LONGEST_TEXT))
}

fn board(db: &Transaction) -> Result<Board> {
    let mut folders = HashMap::new();
    let mut projects = HashMap::new();
    for (id, folder, lead, last_turn) in
        rows(db, "SELECT id, folder, lead, last_turn FROM projects", |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get(2)?, r.get(3)?))
        })?
    {
        folders.insert(id, folder);
        projects.insert(id, Project { lead, last_turn });
    }
    let mut depends: HashMap<i64, Vec<(i64, State)>> = HashMap::new();
    let sql = "SELECT task, on_task, state FROM depends JOIN tasks ON id = on_task
               WHERE state <> 'done'";
    for (task, on, state) in
        rows(db, sql, |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?)))?
    {
        depends.entry(task).or_default().push((on, State::of(&state)?));
    }
    let sql = "SELECT id, project, session, state, handed, aside, own_copy, files FROM tasks
               WHERE state IN ('queued', 'working', 'waiting') ORDER BY position";
    let mut found = db.prepare(sql)?;
    let mut found = found.query([])?;
    let mut open = vec![];
    while let Some(row) = found.next()? {
        let (task, project) = (row.get(0)?, row.get(1)?);
        let names: Vec<String> = read(&row.get::<_, String>(7)?)?;
        let folder = &folders[&project];
        open.push(Open {
            task,
            project,
            session: row.get(2)?,
            state: State::of(&row.get::<_, String>(3)?)?,
            handed: row.get(4)?,
            aside: row.get(5)?,
            own_copy: row.get(6)?,
            files: names.into_iter().map(|n| (n.clone(), Key::new(folder, &n))).collect(),
            depends: depends.remove(&task).unwrap_or_default(),
        });
    }
    Ok(Board { open, projects, limits: limits(db)? })
}

fn limits(db: &Transaction) -> Result<Limits> {
    let sql = "SELECT limits FROM settings";
    let text: Option<String> = db.query_row(sql, [], |r| r.get(0)).optional()?;
    text.map_or(Ok(Limits::default()), |text| read(&text))
}

const COLUMNS: &str = "id, project, name, goal, expected, files, accept, given_by, session,
    account, own_copy, state, handed, aside, attempt, question, cause, note, outcome,
    checked_by, changed_at, began, unfollowed";

pub(crate) fn one(db: &Transaction, number: i64) -> Result<Task> {
    let sql = format!("SELECT {COLUMNS} FROM tasks WHERE id = ?1");
    let mut found = db.prepare(&sql)?;
    let mut found = found.query([number])?;
    let mut task = task_of(found.next()?.ok_or(Error::NoTask)?)?;
    let sql = "SELECT on_task FROM depends WHERE task = ?1 ORDER BY on_task";
    let on = db.prepare(sql)?.query_map([number], |r| r.get(0))?.collect::<rusqlite::Result<_>>();
    task.depends = on?;
    task.checks = checks::of(db, "id", number)?.into_iter().map(|(_, check)| check).collect();
    Ok(task)
}

/// In the order of `COLUMNS`. What it depends on and its checks are in other tables.
fn task_of(row: &Row) -> Result<Task> {
    let state = State::of(&row.get::<_, String>(11)?)?;
    let cause: Option<String> = row.get(16)?;
    let outcome: Option<String> = row.get(18)?;
    let checked_by: Option<String> = row.get(19)?;
    Ok(Task {
        number: row.get(0)?,
        project: row.get(1)?,
        name: row.get(2)?,
        goal: row.get(3)?,
        expected: row.get(4)?,
        files: read(&row.get::<_, String>(5)?)?,
        accept: read(&row.get::<_, String>(6)?)?,
        depends: vec![],
        given_by: row.get::<_, Option<i64>>(7)?.map_or(By::Person, By::Session),
        worker: Worker { session: row.get(8)?, account: row.get(9)? },
        own_copy: row.get(10)?,
        state,
        handed: row.get(12)?,
        aside: row.get(13)?,
        attempt: row.get(14)?,
        question: row.get(15)?,
        cause: match cause.as_deref() {
            Some("person") if state == State::Interrupted => Some(Cause::Person),
            Some("restart") if state == State::Interrupted => Some(Cause::Restart),
            _ => None,
        },
        failure: cause.filter(|_| state == State::Failed),
        note: row.get(17)?,
        outcome: outcome.map(|o| read(&o)).transpose()?,
        checks: vec![],
        unfollowed: row.get(22)?,
        checked_by: match checked_by.as_deref() {
            None => None,
            Some("person") => Some(By::Person),
            Some(id) => Some(By::Session(id.parse().map_err(|_| Error::Damaged)?)),
        },
        began: row.get(21)?,
        changed_at: row.get(20)?,
    })
}

fn rows<T>(
    db: &Transaction,
    sql: &str,
    row: impl FnMut(&Row) -> rusqlite::Result<T>,
) -> Result<Vec<T>> {
    Ok(db.prepare(sql)?.query_map([], row)?.collect::<rusqlite::Result<_>>()?)
}

pub(crate) fn json(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("plain data")
}

pub(crate) fn read<T: for<'a> Deserialize<'a>>(text: &str) -> Result<T> {
    serde_json::from_str(text).map_err(|_| Error::Damaged)
}

pub(crate) fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_millis() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{COPIES_FOLDER, DATABASE_FILE};

    fn count(tasks: &Tasks, sql: &str) -> i64 {
        tasks.write(|db| Ok(db.query_row(sql, [], |r| r.get(0))?)).unwrap()
    }

    #[test]
    fn a_change_that_fails_in_the_middle_leaves_nothing() {
        let folder = tempfile::tempdir().unwrap();
        let tasks = Tasks::open(folder.path()).unwrap();
        let half = |db: &Transaction| -> Result<()> {
            db.execute("INSERT INTO projects (id, folder) VALUES (1, 'C:')", [])?;
            Err(Error::NoTask)
        };
        assert!(matches!(tasks.write(half), Err(Error::NoTask)));
        assert_eq!(count(&tasks, "SELECT count(*) FROM projects"), 0);
    }

    /// The next form is played here.
    #[test]
    fn a_database_of_an_earlier_form_is_copied_and_brought_forward() {
        let folder = tempfile::tempdir().unwrap();
        let draft = |name: &str| Draft {
            name: name.into(),
            goal: "Цел".into(),
            expected: "Списък".into(),
            accept: vec!["Минава".into()],
            ..Draft::default()
        };
        let worker = Worker { session: 7, account: "a".into() };
        let order = |name| Order { draft: draft(name), worker: worker.clone(), own_copy: false };
        let tasks = Tasks::open(folder.path()).unwrap();
        tasks.set_project(1, r"C:\p", None).unwrap();
        tasks.approve("k", 1, By::Person, &[order("а"), order("б")]).unwrap();
        let before = tasks.tasks(1).unwrap();
        drop(tasks);

        let next =
            [CHANGES[0], CHANGES[1], CHANGES[2], "ALTER TABLE tasks ADD COLUMN deadline INTEGER;"];
        let copies = folder.path().join(COPIES_FOLDER);
        for _ in 0..2 {
            let tasks = Tasks::open_at(folder.path(), &next).unwrap();
            assert!(tasks.tasks(1).unwrap() == before);
            let has = "SELECT count(deadline) FROM tasks";
            assert_eq!(count(&tasks, has), 0);
            // One copy, though it is opened twice.
            assert_eq!(std::fs::read_dir(&copies).unwrap().count(), 1);
        }
        // The copy is whole and of the earlier form.
        let old = tempfile::tempdir().unwrap();
        let copy = copies.join("form-3-copy-1.sqlite");
        std::fs::copy(&copy, old.path().join(DATABASE_FILE)).unwrap();
        assert!(Tasks::open(old.path()).unwrap().tasks(1).unwrap() == before);

        // A change that fails leaves the form as it was, and a second copy beside the first.
        let broken =
            [next[0], next[1], next[2], next[3], "CREATE TABLE more (id INTEGER); NOT SQL;"];
        assert!(matches!(Tasks::open_at(folder.path(), &broken), Err(Error::Database(_))));
        assert!(copies.join("form-4-copy-1.sqlite").exists());
        let tasks = Tasks::open_at(folder.path(), &next).unwrap();
        assert!(tasks.tasks(1).unwrap() == before);
        let there = "SELECT count(*) FROM sqlite_master WHERE name = 'more'";
        assert_eq!(count(&tasks, there), 0);
        drop(tasks);
        // The earlier program does not touch the later form.
        assert!(matches!(Tasks::open(folder.path()), Err(Error::Newer)));
    }

    /// A database of 0.5.1 with a result in it.
    #[test]
    fn the_proofs_of_the_second_form_stay_and_nobody_knows_whose_they_are() {
        let folder = tempfile::tempdir().unwrap();
        let db = store::open(folder.path(), &CHANGES[..2]).unwrap();
        db.execute_batch(
            r#"INSERT INTO projects (id, folder) VALUES (1, 'C:\p');
            INSERT INTO approvals (id, key) VALUES (1, 'k');
            INSERT INTO tasks (id, project, approval, name, goal, expected, files, accept, session,
                account, own_copy, position, state, attempt, outcome, changed_at)
            VALUES (1, 1, 1, 'а', 'ц', 'р', '["src"]', '["първо","второ"]', 7, 'a', 0, 1, 'review', 1,
                '{"text":"т","files":["src/a"],"proofs":[{"accept":1,"text":"Прочетох"},{"accept":0,"text":"24"}]}', 5),
            (2, 1, 1, 'б', 'ц', 'р', '[]', '["първо"]', 7, 'a', 0, 2, 'queued', 0, NULL, 5);"#,
        )
        .unwrap();
        drop(db);

        let tasks = Tasks::open(folder.path()).unwrap();
        let task = tasks.task(1).unwrap();
        let seen: Vec<_> =
            task.checks.iter().map(|c| (c.accept, c.kind, c.text.as_str(), c.at)).collect();
        let before = checks::Kind::Before;
        assert_eq!(seen, [(1, before, "Прочетох", None), (0, before, "24", None)]);
        assert!(task.outcome.as_ref().unwrap().proofs.is_empty(), "the session has not said it");
        assert_eq!(task.outcome.as_ref().unwrap().files, ["src/a"]);
        assert_eq!(task.gaps(), [Gap::Proof(0), Gap::Proof(1)]);
        assert!(tasks.checked(1).unwrap().is_empty() && tasks.last_files(1).unwrap().is_empty());
        assert!(tasks.tasks(1).unwrap()[0] == task && tasks.task(2).unwrap().checks.is_empty());
        assert!(matches!(tasks.accept(1, By::Person), Err(Error::Gaps(_))));
        for accept in [0, 1] {
            tasks.prove(1, &Proof { accept, text: "Прочетох го сега".into() }, &[]).unwrap();
        }
        tasks.accept(1, By::Person).unwrap();
        let copy = folder.path().join(COPIES_FOLDER).join("form-2-copy-1.sqlite");
        assert!(copy.exists(), "the way back to 0.5.1");
    }
}
