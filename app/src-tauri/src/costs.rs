//! What each project costs. What is written down and how it is counted is decided in the library
//! `desk-costs`; here is whose a conversation is, and when the hours and the helpers are counted. It
//! asks no service for anything and reads no file of a profile.

use crate::Desk;
use crate::terminals::{Wanted, wanted};
use desk_core::profile::Client;
use desk_core::programs::now_ms;
use desk_costs::{Costs, Day, Says, Since, Spent, Sum, Task, Trouble, Who};
use desk_day::{Clock, Date};
use desk_helper::{How, Past, past};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::thread;
use std::time::Duration;
use tauri::State;

/// How long the end of the program waits for the last writing.
const LAST_WAIT: Duration = Duration::from_secs(2);
/// A helper asks only models of this place: `OLLAMA` in desk-helper.
const OF_HELPERS: &str = desk_models::OLLAMA_CLOUD_ID;

enum Word {
    Says { place: String, says: Says },
    Counts(Sender<()>),
}

pub struct Work {
    costs: Costs,
    told: Mutex<Option<Sender<Word>>>,
    /// Nobody else is in the program yet, so a task without an end from before this has none coming.
    begun: u64,
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Work {
    pub fn new(root: &Path, today: Date) -> Self {
        let costs = Costs::open(root, today);
        Self {
            costs,
            told: Mutex::default(),
            begun: now_ms(),
        }
    }

    /// Once, when everything that it asks is there. A thread of its own asks the database and writes.
    pub fn listen(&self, desk: &Arc<Desk>) {
        let (tell, told) = channel();
        *lock(&self.told) = Some(tell);
        let desk = Arc::downgrade(desk);
        thread::spawn(move || hear(&desk, &told));
    }

    /// For the panels. They hold their conversation meanwhile, so nothing is done here but to hand it on.
    pub fn says(&self, place: &str, says: Says) {
        if let Some(tell) = &*lock(&self.told) {
            let place = place.into();
            let _ = tell.send(Word::Says { place, says });
        }
    }

    /// The hours and the helpers until now, and all that was told before. Not longer than a moment.
    pub fn count(&self) {
        let (done, over) = channel();
        let tell = lock(&self.told).clone();
        if tell.is_some_and(|tell| tell.send(Word::Counts(done)).is_ok()) {
            let _ = over.recv_timeout(LAST_WAIT);
        }
    }

    pub fn costs(&self) -> &Costs {
        &self.costs
    }
}

fn hear(desk: &Weak<Desk>, told: &Receiver<Word>) {
    // A session that is removed while it still has a word on its way keeps its account here.
    let mut known = HashMap::new();
    if let Some(desk) = desk.upgrade() {
        only_there(&desk);
        count(&desk);
    }
    while let Ok(word) = told.recv() {
        let Some(desk) = desk.upgrade() else { return };
        match word {
            Word::Says { place, says } => {
                let Some(Wanted::Session(session)) = wanted(&place) else {
                    continue;
                };
                if let Some(now) = who(&desk, session) {
                    known.insert(session, now);
                }
                if let Some(who) = known.get(&session) {
                    let today = desk.days.recorder().today();
                    desk.days.work().costs.says(who, today, says);
                }
            }
            Word::Counts(done) => {
                count(&desk);
                let _ = done.send(());
            }
        }
    }
}

/// How far a session was counted goes with the session.
fn only_there(desk: &Desk) {
    let all = desk.projects().ok().and_then(|p| p.arrangement().ok());
    if let Some(all) = all {
        let sessions = all.projects.iter().flat_map(|p| &p.sessions.sessions);
        let there: BTreeSet<_> = sessions.map(|one| one.id).collect();
        desk.days.work().costs.only_sessions(&there);
    }
}

fn program(client: Client) -> &'static str {
    match client {
        Client::ClaudeCode => "claude",
        Client::Codex => "codex",
        Client::OpenCode => "opencode",
    }
}

/// From the database, and how its program was started.
fn who(desk: &Desk, session: i64) -> Option<Who> {
    let (project, profile) = {
        let projects = desk.projects().ok()?;
        let own = projects.to_show(session).ok()?.profile;
        (projects.project_of(session).ok()?, own)
    };
    let program = program(profile.client);
    let platform = match &profile.other {
        Some(other) => other.place().map(Into::into),
        None if desk.other_models.has_windows(session) => Some("windows".into()),
        None => Some(program.into()),
    };
    Some(Who {
        session,
        project,
        account: Some(profile.id),
        program: program.into(),
        platform,
    })
}

fn count(desk: &Desk) {
    let (recorder, work) = (desk.days.recorder(), desk.days.work());
    let today = recorder.today();
    let from = work.costs.counted();
    let days = recorder.days().unwrap_or_default();
    let days: Vec<_> = days
        .into_iter()
        .filter(|day| from.is_none_or(|from| *day >= from))
        .filter_map(|day| Some((day, recorder.day(day).ok()?)))
        .collect();
    work.costs.hours(&days, today, |session| {
        let who = who(desk, session)?;
        Some((who.account?, who.program))
    });
    let tasks = past(&desk.launcher.store.root).unwrap_or_default();
    let day = |at: u64| recorder.clock().date(at as i64);
    let tasks: Vec<_> = tasks
        .into_iter()
        .filter_map(|one| task(one, day, work.begun))
        .collect();
    work.costs.helped(&tasks, today);
}

fn task(one: Past, day: impl Fn(u64) -> Date, begun: u64) -> Option<Task> {
    let Wanted::Session(session) = wanted(&one.about.session)? else {
        return None;
    };
    let unknown = |most: u64| Sum {
        unknown: Some(1),
        most: Some(most),
        ..Sum::default()
    };
    let sum = one.end.map(|end| match (end.into, end.out) {
        // Without a count the most is written as the cost.
        (None, _) | (_, None) if end.cost > 0 => unknown(end.cost),
        (None, _) | (_, None) => Sum::default(),
        _ if end.how == How::NotSent => Sum::default(),
        (whole, answered) => Sum {
            whole,
            answered,
            cost: Some(end.cost),
            ..Sum::default()
        },
    });
    Some(Task {
        number: one.number,
        day: day(one.at),
        who: Who {
            session,
            project: one.about.project,
            account: None,
            program: "helper".into(),
            platform: Some(OF_HELPERS.into()),
        },
        model: one.about.model,
        sum,
        worst: unknown(one.worst),
        is_cut: one.at < begun,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shown {
    today: Date,
    since: Since,
    /// Whether tokens and money are counted.
    counts: bool,
    /// Whether the days are recorded.
    records: bool,
    days: BTreeMap<Date, Day>,
    undated: Vec<Spent>,
    trouble: Option<Trouble>,
}

#[tauri::command(async)]
pub fn project_costs(desk: State<'_, Arc<Desk>>) -> Shown {
    desk.days.work().count();
    shown(&desk)
}

fn shown(desk: &Desk) -> Shown {
    let (file, trouble) = desk.days.work().costs.seen();
    Shown {
        today: desk.days.recorder().today(),
        since: file.since,
        counts: !file.off,
        records: desk.days.recorder().is_on(),
        days: file.days,
        undated: file.undated,
        trouble,
    }
}

/// Tokens and money. The hours go with „Изтрий“ of the days.
#[tauri::command(async)]
pub fn erase_costs(desk: State<'_, Arc<Desk>>) -> Result<Shown, String> {
    let today = desk.days.recorder().today();
    desk.days
        .work()
        .costs
        .erase_spent(today)
        .map_err(|e| e.to_string())?;
    Ok(shown(&desk))
}

#[tauri::command(async)]
pub fn count_costs(desk: State<'_, Arc<Desk>>, on: bool) -> Result<Shown, String> {
    let today = desk.days.recorder().today();
    desk.days
        .work()
        .costs
        .count_spent(on, today)
        .map_err(|e| e.to_string())?;
    Ok(shown(&desk))
}

#[cfg(test)]
mod tests {
    use super::*;
    use desk_helper::{About, End};

    fn one(end: Option<End>) -> Past {
        Past {
            at: 1000,
            number: 5,
            about: About {
                session: "session-41".into(),
                session_name: "Тайно име".into(),
                project: 7,
                project_name: "Таен проект".into(),
                model: "glm".into(),
                first_line: "Тайна задача".into(),
            },
            worst: 90,
            end,
        }
    }

    fn end(how: How, tokens: Option<(u64, u64)>, cost: u64) -> Option<End> {
        Some(End {
            how,
            into: tokens.map(|(into, _)| into),
            out: tokens.map(|(_, out)| out),
            cost,
            seconds: 1,
        })
    }

    #[test]
    fn a_task_of_a_helper_says_what_is_known_of_it() {
        let day = |_| Date::new(2027, 1, 1).unwrap();
        let sum = |end| task(one(end), day, 2000).unwrap().sum;
        let counted = Sum {
            whole: Some(10),
            answered: Some(3),
            cost: Some(8),
            ..Sum::default()
        };
        assert_eq!(sum(end(How::Whole, Some((10, 3)), 8)), Some(counted));
        let not_counted = Sum {
            unknown: Some(1),
            most: Some(90),
            ..Sum::default()
        };
        assert_eq!(sum(end(How::Stopped, None, 90)), Some(not_counted));
        assert_eq!(sum(end(How::NotSent, None, 0)), Some(Sum::default()));
        assert_eq!(sum(None), None);
        let all = task(one(None), day, 2000).unwrap();
        assert_eq!((all.is_cut, all.worst), (true, not_counted));
        assert!(!task(one(None), day, 1000).unwrap().is_cut);
        assert_eq!((all.who.session, all.who.project), (41, 7));
        assert!(!format!("{all:?}").contains("айн"));
    }
}
