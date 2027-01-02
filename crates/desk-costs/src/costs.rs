//! Who tells it, what becomes of it, and the file on the disk.

use crate::form::{FORM, File, Spent, Worked};
use crate::{DAYS, FILE, Sum};
use desk_day::{Counted, Date};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Whose it is, by the database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Who {
    pub session: i64,
    pub project: i64,
    pub account: Option<String>,
    /// `claude`, `codex`, `opencode` or `helper`.
    pub program: String,
    /// Where the models are, in our own word.
    pub platform: Option<String>,
}

/// What a conversation tells of itself: everything since it began, and not since the last time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Says {
    /// Its number in its own program: one can go back to an earlier conversation in the same session.
    pub conversation: String,
    /// It began in this start of the program, so all of it is of now.
    pub new: bool,
    /// It was taken up again and nothing was asked since: a lower total is that of an older copy, and no
    /// new beginning.
    pub before: bool,
    pub all: Vec<Total>,
    /// For one that is not new, when nobody knows how far it was counted.
    pub otherwise: Otherwise,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Total {
    /// Which counter it is. One that counts all models together has always the same name here.
    pub counter: String,
    /// The model that the new part goes to.
    pub model: String,
    pub sum: Sum,
}

/// What of a total is counted when nobody knows how far it was counted before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Otherwise {
    /// All of it, without a day.
    Undated,
    /// Only this, which is surely of now. Of the rest it is written down that there was more.
    Now(Vec<(String, Sum)>),
}

/// A task for a helper, as its own file has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub number: u64,
    pub day: Date,
    pub who: Who,
    pub model: String,
    /// Nothing while it has no end.
    pub sum: Option<Sum>,
    /// What is written in the place of an end that never came.
    pub worst: Sum,
    /// The program that gave it is gone, so no end will come.
    pub is_cut: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "what", content = "why")]
pub enum Trouble {
    /// A later version of the program made the file. Nothing is written.
    Newer,
    /// It did not open and was put aside. A new one has begun.
    Damaged,
    /// The words of Windows. Nothing is written over a file that could not be read.
    NotRead(String),
    NotWritten(String),
}

struct State {
    file: File,
    trouble: Option<Trouble>,
    /// The file on the disk is not ours to write.
    shut: bool,
    /// Rows of these do not come back with a word that was on its way.
    gone_projects: BTreeSet<i64>,
}

/// One for the whole program. Every change that succeeds is on the disk when it returns.
pub struct Costs {
    path: PathBuf,
    state: Mutex<State>,
}

#[derive(Deserialize)]
struct Head {
    form: u32,
}

impl Costs {
    /// `today` is the day from which tokens are counted when there is no file yet.
    pub fn open(folder: &Path, today: Date) -> Self {
        let path = folder.join(FILE);
        let (file, trouble) = match fs::read(&path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => (None, None),
            Err(e) => (None, Some(Trouble::NotRead(e.to_string()))),
            Ok(bytes) => match serde_json::from_slice::<Head>(&bytes) {
                Ok(head) if head.form > FORM => (None, Some(Trouble::Newer)),
                _ => match serde_json::from_slice(&bytes) {
                    Ok(file) => (Some(file), None),
                    Err(_) => (None, Some(aside(&path))),
                },
            },
        };
        let shut = matches!(trouble, Some(Trouble::Newer | Trouble::NotRead(_)));
        let state = State {
            file: file.unwrap_or_else(|| File::new(today)),
            trouble,
            shut,
            gone_projects: BTreeSet::new(),
        };
        Self { path, state: Mutex::new(state) }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// All that is written down, and what went wrong with it.
    pub fn seen(&self) -> (File, Option<Trouble>) {
        let state = self.state();
        (state.file.clone(), state.trouble.clone())
    }

    fn change(&self, how: impl FnOnce(&mut State) -> bool) {
        let mut state = self.state();
        if !state.shut && how(&mut state) {
            let written = write(&self.path, &state.file);
            match written {
                Err(e) => state.trouble = Some(Trouble::NotWritten(e.to_string())),
                // That one was put aside is said as long as the program runs.
                Ok(()) if matches!(state.trouble, Some(Trouble::NotWritten(_))) => {
                    state.trouble = None;
                }
                Ok(()) => {}
            }
        }
    }

    pub fn says(&self, who: &Who, today: Date, says: Says) {
        self.change(|state| {
            if state.gone_projects.contains(&who.project) {
                return false;
            }
            let Says { conversation, new: begins, before: copy, all, otherwise } = says;
            let file = &mut state.file;
            let of_session = file.last.entry(who.session).or_default();
            let known = of_session.contains_key(&conversation);
            let last = of_session.entry(conversation).or_default();
            let mut new = vec![];
            let mut undated = vec![];
            if known || begins {
                let less = |one: &Total| {
                    last.get(&one.counter).is_some_and(|before| one.sum.is_anew(*before))
                };
                let is_less = all.iter().any(less);
                // It counts from a new beginning, and nobody said so.
                if is_less && !copy {
                    last.clear();
                }
                if !is_less || !copy {
                    for one in &all {
                        let before = last.get(&one.counter).copied().unwrap_or_default();
                        new.push((one.model.clone(), one.sum.since(before), false));
                    }
                }
            } else {
                match otherwise {
                    Otherwise::Undated => {
                        undated.extend(all.iter().map(|one| (one.model.clone(), one.sum, false)));
                    }
                    Otherwise::Now(sums) => {
                        new.extend(sums.into_iter().map(|(model, sum)| (model, sum, true)));
                    }
                }
            }
            let mut changed = !known;
            for one in all {
                let before = last.get(&one.counter).copied();
                // A price that goes away and comes back is counted from where it was.
                let now = one.sum.or(before.unwrap_or_default());
                changed |= before != Some(now);
                last.insert(one.counter, now);
            }
            if !file.off {
                let day = new.into_iter().filter_map(|one| row(who, one)).collect::<Vec<_>>();
                if !day.is_empty() {
                    add(&mut file.days.entry(today).or_default().spent, day);
                }
                add(&mut file.undated, undated.into_iter().filter_map(|one| row(who, one)));
            }
            changed
        });
    }

    /// All tasks that are written down, of which those are counted that were not counted yet.
    pub fn helped(&self, tasks: &[Task], today: Date) {
        self.change(|state| {
            let before = state.file.helpers.clone();
            for task in tasks {
                let file = &mut state.file;
                // By each number and not by the highest: they come from the clock, which can be put back.
                if file.helpers.contains(&task.number) {
                    continue;
                }
                let Some(sum) = task.sum.or(task.is_cut.then_some(task.worst)) else { continue };
                file.helpers.insert(task.number);
                let kept = task.day > today.plus(-DAYS);
                let gone = state.gone_projects.contains(&task.who.project);
                if file.off || !kept || gone {
                    continue;
                }
                let row = row(&task.who, (task.model.clone(), sum, false));
                if let Some(row) = row {
                    add(&mut file.days.entry(task.day).or_default().spent, [row]);
                }
            }
            // One that its own file has let go does not come again. An empty list can be a file that is
            // not there for a moment.
            if !tasks.is_empty() {
                let there: BTreeSet<_> = tasks.iter().map(|task| task.number).collect();
                state.file.helpers.retain(|number| there.contains(number));
            }
            state.file.helpers != before
        });
    }

    /// From which day the hours are to be counted again. Nothing: from the first one that there is.
    pub fn counted(&self) -> Option<Date> {
        self.state().file.counted
    }

    /// The hours of some days, each in the place of what was written of it. A day without a record is not
    /// to be among them: it says nothing, and what is written of it stays. `who` gives the account and the
    /// program of a session that is still there.
    pub fn hours(
        &self,
        days: &[(Date, Counted)],
        today: Date,
        who: impl Fn(i64) -> Option<(String, String)>,
    ) {
        self.change(|state| {
            let file = &mut state.file;
            let before = file.clone();
            let mut known = BTreeMap::new();
            for (date, counted) in days {
                let day = file.days.entry(*date).or_default();
                // One that is gone by now keeps the account that it had.
                let earlier: BTreeMap<_, _> =
                    day.sessions.drain(..).map(|one| (one.s, (one.a, one.g))).collect();
                let mut whose = |session: i64| -> (Option<String>, Option<String>) {
                    let now = known.entry(session).or_insert_with(|| who(session)).clone();
                    match now {
                        Some((account, program)) => (Some(account), Some(program)),
                        None => earlier.get(&session).cloned().unwrap_or_default(),
                    }
                };
                let here = |project: &i64| !state.gone_projects.contains(project);
                let of: BTreeMap<_, _> =
                    counted.sessions.iter().map(|one| (one.session, one.project)).collect();
                day.projects = counted
                    .projects
                    .iter()
                    .filter(|(p, _)| here(p))
                    .map(|(&p, &t)| (p, t))
                    .collect();
                day.accounts.clear();
                for (sessions, time) in &counted.together {
                    let worked: BTreeSet<_> = sessions
                        .iter()
                        .filter_map(|s| Some((*of.get(s).filter(|p| here(p))?, whose(*s).0?)))
                        .collect();
                    for (project, account) in worked {
                        *day.accounts.entry(project).or_default().entry(account).or_default() +=
                            time;
                    }
                }
                for one in counted.sessions.iter().filter(|one| here(&one.project)) {
                    let (a, g) = whose(one.session);
                    day.sessions.push(Worked {
                        s: one.session,
                        p: one.project,
                        a,
                        g,
                        works: one.works,
                        waits: one.waits,
                        turns: one.turns,
                        heard: one.heard,
                    });
                }
            }
            let first = days.iter().map(|(date, _)| *date).min();
            file.since.hours = match (file.since.hours, first) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            };
            // Yesterday is over, so it is whole now.
            file.counted = Some(today.plus(-1));
            sweep(file, today);
            *file != before
        });
    }

    /// How far a session was counted is kept only for those that are still there. What the others have
    /// cost stays. Not while one of them can still have a word on its way.
    pub fn only_sessions(&self, there: &BTreeSet<i64>) {
        self.change(|state| {
            let before = state.file.last.len();
            state.file.last.retain(|session, _| there.contains(session));
            state.file.last.len() != before
        });
    }

    /// The project was taken out of the list, and all its rows go with it.
    pub fn forget_project(&self, project: i64) {
        self.change(|state| {
            state.gone_projects.insert(project);
            let file = &mut state.file;
            let before = file.clone();
            for day in file.days.values_mut() {
                day.projects.remove(&project);
                day.accounts.remove(&project);
                day.sessions.retain(|one| one.p != project);
                day.spent.retain(|one| one.p != project);
            }
            file.undated.retain(|one| one.p != project);
            drop_empty(file);
            *file != before
        });
    }

    /// With „Изтрий“ of the days.
    pub fn erase_hours(&self) -> io::Result<()> {
        self.erase(|file| {
            for day in file.days.values_mut() {
                day.projects.clear();
                day.accounts.clear();
                day.sessions.clear();
            }
            file.since.hours = None;
        })
    }

    /// How far each conversation was counted stays: what was spent before does not come back with the
    /// next turn.
    pub fn erase_spent(&self, today: Date) -> io::Result<()> {
        self.erase(|file| {
            for day in file.days.values_mut() {
                day.spent.clear();
            }
            file.undated.clear();
            file.since.tokens = today;
        })
    }

    /// Whether tokens and money are counted. What is spent while they are not is never counted later.
    pub fn count_spent(&self, on: bool, today: Date) -> io::Result<()> {
        self.erase(|file| {
            if on && file.off {
                file.since.tokens = today;
            }
            file.off = !on;
        })
    }

    /// A press of the user: when it cannot be written, it says so and nothing has changed.
    fn erase(&self, how: impl FnOnce(&mut File)) -> io::Result<()> {
        let mut state = self.state();
        if state.shut {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let mut file = state.file.clone();
        how(&mut file);
        drop_empty(&mut file);
        write(&self.path, &file)?;
        state.file = file;
        Ok(())
    }
}

/// Nothing for a sum in which nothing was spent.
fn row(who: &Who, (model, sum, least): (String, Sum, bool)) -> Option<Spent> {
    (!sum.is_nothing()).then(|| Spent {
        s: who.session,
        p: who.project,
        a: who.account.clone(),
        g: who.program.clone(),
        on: who.platform.clone(),
        m: model,
        least,
        sum,
    })
}

fn add(rows: &mut Vec<Spent>, new: impl IntoIterator<Item = Spent>) {
    for one in new {
        match rows.iter_mut().find(|row| row.is_one_with(&one)) {
            Some(row) => (row.sum, row.least) = (row.sum.and(one.sum), row.least | one.least),
            None => rows.push(one),
        }
    }
}

fn sweep(file: &mut File, today: Date) {
    let first = today.plus(1 - DAYS);
    file.days.retain(|date, _| *date >= first);
    drop_empty(file);
}

fn drop_empty(file: &mut File) {
    file.days.retain(|_, day| {
        !(day.projects.is_empty()
            && day.accounts.is_empty()
            && day.sessions.is_empty()
            && day.spent.is_empty())
    });
}

/// Under the first name that is free, so that an earlier one that was put aside stays.
fn aside(path: &Path) -> Trouble {
    let free =
        (1..).map(|n| path.with_extension(format!("damaged-{n}.json"))).find(|to| !to.exists());
    match free.map(|to| fs::rename(path, to)) {
        Some(Err(e)) => Trouble::NotRead(e.to_string()),
        _ => Trouble::Damaged,
    }
}

/// Whole, in the place of the earlier one: a sudden end leaves one of the two.
fn write(path: &Path, file: &File) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let new = path.with_extension("new");
    let mut out = fs::File::create(&new)?;
    out.write_all(&serde_json::to_vec(file)?)?;
    out.sync_all()?;
    drop(out);
    fs::rename(&new, path)
}
