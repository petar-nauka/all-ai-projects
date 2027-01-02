//! The day: what the sessions did and what is left of it. What is written down and how it is counted
//! is decided in the library `desk-day`; here is who tells it how the sessions stand, and what the
//! page of the day asks. No name and no text goes into the record.

use crate::Desk;
use desk_changes_bridge::{ChangesDesk, OfDay, Stop, Unseen};
use desk_day::{Clock, Counted, Date, Is, Now, Recorder, SIGN, Time, Windows};
use desk_overview_bridge::{self as overview, End, Said, Stands};
use desk_tasks::State as TaskState;
use serde::Serialize;
use std::collections::HashSet;
use std::ops::Range;
use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::State;
use tauri::async_runtime::spawn_blocking;

/// In the folder of the data.
const FOLDER: &str = "days";
/// How long the end of the program waits for the last line.
const LAST_WAIT: Duration = Duration::from_secs(2);
/// A project whose folder is on a disk that does not answer. Git gives up by itself a little
/// earlier; a question to such a disk cannot be broken off, only not waited for.
const PATIENCE: Duration = Duration::from_secs(25);

/// A session began a turn, or ended one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Turn {
    pub session: i64,
    pub ended: bool,
}

type OnTurns = Arc<Mutex<Option<Box<dyn Fn(Turn) + Send>>>>;

enum Word {
    Stand(Vec<Stands>),
    End(Sender<()>),
}

pub struct Days {
    recorder: Arc<Recorder<Windows>>,
    told: Mutex<Option<Sender<Word>>>,
    /// Gives up the questions to Git of the page that is there now.
    asks: Mutex<Stop>,
    /// The projects about which a question is under way, also one that nobody waits for any more.
    busy: Arc<Mutex<HashSet<i64>>>,
    turns: OnTurns,
    /// What each project costs stands on the same hours.
    costs: crate::costs::Work,
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Days {
    pub fn new(root: &Path) -> Self {
        let recorder = Recorder::new(&root.join(FOLDER), Windows);
        Self {
            costs: crate::costs::Work::new(root, recorder.today()),
            recorder: Arc::new(recorder),
            told: Mutex::default(),
            asks: Mutex::default(),
            busy: Arc::default(),
            turns: Arc::default(),
        }
    }

    /// Is told of each turn, whether the days are recorded or not. One such.
    pub fn on_turns(&self, told: impl Fn(Turn) + Send + 'static) {
        *lock(&self.turns) = Some(Box::new(told));
    }

    /// Once, before the picture begins. The disk is served by a thread of its own.
    pub fn listen(&self, shown: &overview::Desk) {
        let (tell, told) = channel();
        *lock(&self.told) = Some(tell.clone());
        shown.on_standings(move |all| _ = tell.send(Word::Stand(all)));
        let recorder = Arc::clone(&self.recorder);
        let turns = Arc::clone(&self.turns);
        thread::spawn(move || write_down(&recorder, &told, &turns));
    }

    /// Before the window ends the programs of its sessions. Nothing is written after it.
    pub fn close(&self) {
        let Some(tell) = lock(&self.told).take() else {
            return;
        };
        let (done, over) = channel();
        let _ = tell.send(Word::End(done));
        let _ = over.recv_timeout(LAST_WAIT);
    }

    pub fn work(&self) -> &crate::costs::Work {
        &self.costs
    }

    pub fn recorder(&self) -> &Recorder<Windows> {
        &self.recorder
    }

    fn range(&self, date: Date) -> Range<Time> {
        let clock = self.recorder.clock();
        clock.begins(date)..clock.begins(date.plus(1))
    }

    /// At most one question for a project at a time, and none that is waited for without an end.
    pub fn ask(
        &self,
        changes: &ChangesDesk,
        project: i64,
        hours: Range<Time>,
        stop: Stop,
    ) -> Result<OfDay, Unseen> {
        let until = Instant::now() + PATIENCE;
        while !lock(&self.busy).insert(project) {
            wait(&stop, until)?;
            thread::sleep(Duration::from_millis(20));
        }
        let day = moment(hours.start)..moment(hours.end);
        let (tell, told) = channel();
        let (changes, busy, given_up) = (changes.clone(), Arc::clone(&self.busy), stop.clone());
        thread::spawn(move || {
            let answer = changes.of_day(project, &day, &given_up);
            lock(&busy).remove(&project);
            let _ = tell.send(answer);
        });
        loop {
            match told.recv_timeout(Duration::from_millis(50)) {
                Ok(answer) => return answer,
                Err(RecvTimeoutError::Timeout) => wait(&stop, until)?,
                Err(RecvTimeoutError::Disconnected) => return Err(silent()),
            }
        }
    }
}

fn wait(stop: &Stop, until: Instant) -> Result<(), Unseen> {
    if stop.asked() {
        Err(Unseen::Stopped)
    } else if Instant::now() > until {
        Err(silent())
    } else {
        Ok(())
    }
}

/// The page has its own words for it.
pub fn silent() -> Unseen {
    Unseen::Refused { why: String::new() }
}

fn moment(at: Time) -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(at.max(0) as u64)
}

/// The turns that began and ended since the last time. A wait before a turn, such as the check of
/// the account, begins none.
fn turned(under_way: &mut HashSet<i64>, all: &[Stands]) -> Vec<Turn> {
    let goes = |one: &&Stands| match one.state {
        Said::Works => true,
        Said::Waits { .. } => under_way.contains(&one.session),
        _ => false,
    };
    let now: HashSet<_> = all.iter().filter(goes).map(|one| one.session).collect();
    let ended = under_way.difference(&now).map(|&session| Turn {
        session,
        ended: true,
    });
    let began = now.difference(under_way).map(|&session| Turn {
        session,
        ended: false,
    });
    let turns = ended.chain(began).collect();
    *under_way = now;
    turns
}

fn write_down(recorder: &Recorder<Windows>, told: &Receiver<Word>, turns: &OnTurns) {
    let mut under_way = HashSet::new();
    recorder.start();
    let mut sign = Instant::now() + SIGN;
    loop {
        match told.recv_timeout(sign.saturating_duration_since(Instant::now())) {
            Ok(Word::Stand(all)) => {
                recorder.hear(all.iter().map(now));
                let turned = turned(&mut under_way, &all);
                if let Some(tell) = &*lock(turns) {
                    turned.into_iter().for_each(tell);
                }
            }
            Ok(Word::End(done)) => {
                recorder.close();
                let _ = done.send(());
                return;
            }
            Err(RecvTimeoutError::Timeout) => {
                recorder.tick();
                sign = Instant::now() + SIGN;
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn now(one: &Stands) -> Now {
    let is = match &one.state {
        Said::Works => Is::Works,
        Said::Waits { .. } => Is::Waits,
        Said::Open => Is::Open,
        Said::Over { how, .. } => match how {
            End::Done => Is::Done,
            End::Interrupted => Is::Stopped,
            End::Broken => Is::Broken,
            End::Unsaid => Is::Unsaid,
        },
        Said::Failed { .. } => Is::Failed,
        Said::NotKnown | Said::NotStarted | Said::Closed { .. } if one.runs => Is::Runs,
        Said::NotKnown | Said::NotStarted | Said::Closed { .. } => Is::Closed,
    };
    Now {
        session: one.session,
        project: one.project,
        is,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Day {
    date: Date,
    today: Date,
    /// Those with a record.
    days: Vec<Date>,
    /// Whether the days are recorded.
    on: bool,
    /// Why nothing was written the last time, in the words of Windows.
    trouble: Option<String>,
    counted: Counted,
    accepted: Vec<Accepted>,
}

/// A task that the user accepted on this day.
#[derive(Serialize)]
pub struct Accepted {
    number: i64,
    project: i64,
    session: i64,
    name: String,
}

/// Without a date, today.
#[tauri::command(async)]
pub fn day_of(desk: State<'_, Arc<Desk>>, date: Option<Date>) -> Result<Day, String> {
    let recorder = &desk.days.recorder;
    let today = recorder.today();
    let date = date.map_or(today, |date| date.min(today));
    let words = |e: std::io::Error| e.to_string();
    let counted = recorder.day(date).map_err(words)?;
    let day = desk.days.range(date);
    let accepted = desk.tasks.all().into_iter();
    // After „done“ a task has no other change.
    let accepted = accepted.filter(|t| t.state == TaskState::Done && day.contains(&t.changed_at));
    Ok(Day {
        date,
        today,
        days: recorder.days().map_err(words)?,
        on: recorder.is_on(),
        trouble: recorder.trouble(),
        counted,
        accepted: accepted
            .map(|task| Accepted {
                number: task.number,
                project: task.project,
                session: task.worker.session,
                name: task.name,
            })
            .collect(),
    })
}

#[tauri::command]
pub async fn git_of_day(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    date: Date,
) -> Result<OfDay, Unseen> {
    let desk = Arc::clone(&desk);
    let ask = move || {
        let days = &desk.days;
        let stop = lock(&days.asks).clone();
        days.ask(&desk.changes, project, days.range(date), stop)
    };
    spawn_blocking(ask).await.unwrap_or_else(|_| Err(silent()))
}

/// The page is no longer there, or shows another day: nothing that it asked is waited for.
#[tauri::command]
pub fn leave_day(desk: State<'_, Arc<Desk>>) {
    std::mem::take(&mut *lock(&desk.days.asks)).now();
}

#[tauri::command(async)]
pub fn record_days(desk: State<'_, Arc<Desk>>, on: bool) -> Result<(), String> {
    desk.days.recorder.switch(on).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn erase_days(desk: State<'_, Arc<Desk>>) -> Result<(), String> {
    let words = |e: std::io::Error| e.to_string();
    // What was on its way is counted before, and does not come back after it.
    desk.days.costs.count();
    desk.days.recorder.erase().map_err(words)?;
    desk.days.costs.costs().erase_hours().map_err(words)
}

#[cfg(test)]
mod tests {
    use super::*;
    use desk_claude_state::{Standing, State as Doing};
    use desk_overview_bridge::{Names, Session};

    fn says(state: Doing) -> Standing {
        Standing {
            state,
            since: SystemTime::now(),
            heard: None,
            conversation: None,
            folder: None,
            model: None,
        }
    }

    #[test]
    fn a_turn_begins_with_work_and_goes_on_over_a_question() {
        let one = |session, state| Stands {
            session,
            project: 1,
            state,
            runs: true,
        };
        let waits = || Said::Waits {
            what: desk_overview_bridge::For::Answer,
            more: 0,
        };
        let mut under_way = HashSet::new();
        let mut turned = |all: &[Stands]| -> Vec<(i64, bool)> {
            turned(&mut under_way, all)
                .iter()
                .map(|turn| (turn.session, turn.ended))
                .collect()
        };
        assert_eq!(turned(&[one(1, waits()), one(2, Said::Open)]), []);
        assert_eq!(
            turned(&[one(1, Said::Works), one(2, Said::Open)]),
            [(1, false)]
        );
        assert_eq!(turned(&[one(1, waits())]), []);
        assert_eq!(turned(&[one(1, Said::Works)]), []);
        let over = Said::Over {
            how: End::Done,
            background: 0,
        };
        assert_eq!(turned(&[one(1, over)]), [(1, true)]);
        assert_eq!(turned(&[one(2, Said::Works)]), [(2, false)]);
        // It is closed in the middle.
        assert_eq!(turned(&[]), [(2, true)]);
    }

    /// From the picture to the file and to the sums, with the real clock.
    #[test]
    fn what_the_picture_shows_is_recorded_without_a_name() {
        let root = tempfile::tempdir().unwrap();
        let picture = crate::picture::Picture::for_tests(root.path());
        let (days, shown) = (Days::new(root.path()), picture.shown());
        days.listen(&shown);
        let session = |number, project| Session {
            number,
            project,
            account: "claude-work".into(),
            name: Some("Тайно име".into()),
        };
        let names = Names {
            projects: [(1, "Таен проект".into())].into(),
            accounts: Default::default(),
        };
        shown.begin(names, [session(11, 1), session(12, 1)], None, []);
        shown.set_running([11, 12]);
        shown.claude(11, &says(Doing::Works));
        let over = Doing::Over {
            how: desk_claude_state::End::Done,
            background: 0,
        };
        shown.claude(11, &says(over));
        shown.claude(11, &says(Doing::Works));
        shown.close();
        days.close();
        let counted = days.recorder.day(days.recorder.today()).unwrap();
        let one = counted.sessions.iter().find(|s| s.session == 11).unwrap();
        assert_eq!(
            (one.project, one.turns, one.broken, one.heard),
            (1, 2, 1, true)
        );
        let files = std::fs::read_dir(root.path().join(FOLDER)).unwrap();
        for file in files {
            let text = std::fs::read_to_string(file.unwrap().path()).unwrap();
            assert!(!text.contains("айн") && !text.contains("claude"), "{text}");
            assert!(text.contains(r#""s":12,"p":1,"is":"runs""#), "{text}");
        }
        // A second end is no end.
        days.close();
    }
}
