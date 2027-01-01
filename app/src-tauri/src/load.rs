//! „Процеси“: how much memory and processor each session takes. Every place runs in a group of
//! Windows; here is which group is whose. Windows is asked only when the page asks, which it does
//! while the list is open.

use crate::Desk;
use desk_core::sessions::Kept;
use desk_load::{Before, Client, Group, Load};
use desk_terminal::Load as Told;
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;
use tauri::State;

/// The numbers of the groups that are not the group of a place begin here, so that no two are the
/// same.
const OTHERS: u64 = 1 << 40;

struct One {
    place: String,
    first: u32,
    told: Arc<Told>,
    runs: bool,
    before_work: Before,
}

#[derive(Default)]
struct Now {
    last: u64,
    groups: BTreeMap<u64, One>,
}

/// One for the program.
#[derive(Clone, Default)]
pub struct Loads {
    now: Arc<Mutex<Now>>,
    asks: Arc<Mutex<desk_load::Loads>>,
}

/// The program of a place runs as long as this lives. What it has left running is told of until its
/// terminal goes.
pub struct Counted {
    loads: Loads,
    number: u64,
}

impl Drop for Counted {
    fn drop(&mut self) {
        if let Some(one) = lock(&self.loads.now).groups.get_mut(&self.number) {
            one.runs = false;
        }
    }
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Loads {
    /// `first` is the program that was started in this place.
    pub fn begins(&self, place: String, first: u32, told: Told) -> Counted {
        // So that the list does not grow while nobody looks at it.
        self.groups();
        let mut now = lock(&self.now);
        now.last += 1;
        let number = now.last;
        let told = Arc::new(told);
        now.groups.insert(
            number,
            One {
                place,
                first,
                told,
                runs: true,
                before_work: Before::NoWork,
            },
        );
        Counted {
            loads: self.clone(),
            number,
        }
    }

    /// The program of this place has begun to work. Of each start only the first time counts, and
    /// Windows is asked only then: what is in the group now, no work has started.
    pub fn works(&self, place: &str) {
        let (number, told) = {
            let now = lock(&self.now);
            let mut all = now.groups.iter().rev();
            match all.find(|(_, one)| one.runs && one.place == place) {
                Some((number, one)) if one.before_work == Before::NoWork => {
                    (*number, Arc::clone(&one.told))
                }
                _ => return,
            }
        };
        // Taken before the question: what begins in between was begun by the work.
        let at = SystemTime::now();
        // Without an answer nobody asks again: at the next turn that which this one left would be taken
        // for what was there.
        let was = told().map_or(Before::NotKnown, |(members, _)| Before::Known(members, at));
        if let Some(one) = lock(&self.now).groups.get_mut(&number)
            && one.before_work == Before::NoWork
        {
            one.before_work = was;
        }
    }

    /// The groups as they are now, in the order in which they were started. One whose program has
    /// ended and in which nothing is left goes from here.
    fn groups(&self) -> Vec<Group> {
        // Windows is asked without the lock: a start must not wait for it.
        let all: Vec<_> = {
            let now = lock(&self.now);
            let all = now.groups.iter();
            all.map(|(run, one)| {
                let group = Group {
                    run: *run,
                    place: one.place.clone(),
                    first: one.first,
                    before_work: one.before_work.clone(),
                    ..Group::default()
                };
                (group, Arc::clone(&one.told))
            })
            .collect()
        };
        let mut groups = Vec::new();
        let mut empty = Vec::new();
        for (group, told) in all {
            match told() {
                Some((members, used)) if !members.is_empty() => groups.push(Group {
                    members,
                    used,
                    ..group
                }),
                _ => empty.push(group.run),
            }
        }
        let mut now = lock(&self.now);
        for run in empty {
            if now.groups.get(&run).is_some_and(|one| !one.runs) {
                now.groups.remove(&run);
            }
        }
        groups
    }

    /// `others`: what runs for a place outside its group.
    fn read(&self, own: u32, anew: bool, others: Vec<Group>) -> Option<Load> {
        let mut asks = lock(&self.asks);
        if anew {
            asks.forget();
        }
        let mut groups = self.groups();
        groups.extend(others);
        asks.read(own, &groups).ok()
    }
}

/// Asked by itself, before a stop, so that the shares of „Процеси“ go on from its own last question.
fn once(desk: &Desk) -> Option<Load> {
    let mut groups = desk.loads.groups();
    groups.extend(beside(desk));
    desk_load::Loads::before_a_stop()
        .read(std::process::id(), &groups)
        .ok()
}

/// The commands with a key and the MCP servers of the window. What such a one is, the session has
/// started: so no program in it is the first one of the place. A server goes with its session and
/// comes back with it, so it does not keep „Спри“ away.
fn beside(desk: &Desk) -> Vec<Group> {
    let Some(uses) = desk.secret_uses.desk() else {
        return Vec::new();
    };
    let groups = uses.groups().into_iter();
    groups
        .map(|one| Group {
            run: OTHERS + one.number,
            place: one.session,
            first: 0,
            members: one.members,
            used: one.used,
            before_work: Before::NoWork,
        })
        .collect()
}

/// Asked every two seconds while „Процеси“ is open. `anew`: it was opened just now, so no share of
/// the processor is known yet. Nothing when Windows did not say.
#[tauri::command(async)]
pub fn load_now(desk: State<'_, Arc<Desk>>, anew: bool) -> Option<Load> {
    desk.loads.read(std::process::id(), anew, beside(&desk))
}

/// A place in whose group a second program of its kind works. When it is the one that runs the
/// background sessions of an account, they end with this place.
#[derive(Serialize)]
pub struct Second {
    place: String,
    client: Option<Client>,
}

/// Asked before something is stopped. Nothing when Windows did not say.
#[tauri::command(async)]
pub fn second_programs(desk: State<'_, Arc<Desk>>) -> Option<Vec<Second>> {
    let seconds = once(&desk)?.seconds.into_iter();
    let all = seconds.map(|row| Second {
        place: row.place,
        client: row.client,
    });
    Some(all.collect())
}

/// Why a session is not to be stopped by „Спри“, which asks nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stays {
    /// Windows, or the database, did not say how it stands.
    NotKnown,
    Works,
    /// A command with a key, a task for a helper, or a question about one of them.
    Behind,
    Task,
    /// Nothing is known by which its conversation could be gone on with.
    Conversation,
    Second,
    Left,
}

/// Asked once more at the press of „Спри“. What is typed in a terminal only the page knows.
#[tauri::command(async)]
pub fn may_stop(desk: State<'_, Arc<Desk>>, id: i64) -> Option<Stays> {
    stays(&desk, id)
}

fn stays(desk: &Desk, id: i64) -> Option<Stays> {
    let place = format!("session-{id}");
    let works = || {
        // The mark says what is at rest, and nothing of a text that was sent a moment ago.
        if desk.tasks.rests(id).is_err() || !desk.picture.shown().rests(id) {
            return Some(Stays::Works);
        }
        let uses = desk.secret_uses.desk();
        if uses.is_some_and(|uses| uses.is_busy(&place)) {
            return Some(Stays::Behind);
        }
        desk.tasks.has_task(id).then_some(Stays::Task)
    };
    if let Some(why) = works() {
        return Some(why);
    }
    let Ok(all) = desk.database().and_then(|p| p.arrangement()) else {
        return Some(Stays::NotKnown);
    };
    let mut sessions = all.projects.iter().flat_map(|p| &p.sessions.sessions);
    if !sessions.any(|s| s.id == id && s.conversation == Kept::Known) {
        return Some(Stays::Conversation);
    }
    let Some(load) = once(desk) else {
        return Some(Stays::NotKnown);
    };
    if load.seconds.iter().any(|row| row.place == place) {
        return Some(Stays::Second);
    }
    match load.places.iter().find(|row| row.place == place) {
        Some(row) => match &row.left {
            None => Some(Stays::NotKnown),
            Some(left) if !left.is_empty() => Some(Stays::Left),
            // Windows takes its time, and something can have begun meanwhile.
            Some(_) => works(),
        },
        None => Some(Stays::NotKnown),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn tells(members: &Arc<Mutex<Option<Vec<u32>>>>) -> Told {
        let members = Arc::clone(members);
        Box::new(move || Some((lock(&members).clone()?, Duration::ZERO)))
    }

    fn places(loads: &Loads) -> Vec<String> {
        loads.groups().into_iter().map(|g| g.place).collect()
    }

    #[test]
    fn what_a_program_left_running_is_told_of_until_it_ends() {
        let loads = Loads::default();
        let members = Arc::new(Mutex::new(Some(vec![5, 6])));
        let runs = loads.begins("terminal-1-1".into(), 5, tells(&members));
        assert_eq!(loads.groups()[0].members, [5, 6]);
        drop(runs);
        *lock(&members) = Some(vec![6]);
        assert_eq!(loads.groups()[0].members, [6]);
        *lock(&members) = Some(Vec::new());
        assert!(places(&loads).is_empty() && lock(&loads.now).groups.is_empty());
    }

    #[test]
    fn one_of_which_windows_says_nothing_for_a_moment_comes_back() {
        let loads = Loads::default();
        let members = Arc::new(Mutex::new(None));
        let runs = loads.begins("session-7".into(), 5, tells(&members));
        assert!(places(&loads).is_empty());
        *lock(&members) = Some(vec![5]);
        assert_eq!(places(&loads), ["session-7"]);
        // Its conversation is gone from the panel.
        *lock(&members) = None;
        drop(runs);
        assert!(places(&loads).is_empty() && lock(&loads.now).groups.is_empty());
    }

    #[test]
    fn what_was_there_is_taken_once_for_each_start_when_its_work_begins() {
        let loads = Loads::default();
        let members = Arc::new(Mutex::new(Some(vec![5, 6])));
        let runs = loads.begins("session-7".into(), 5, tells(&members));
        let known = || {
            let groups = loads.groups();
            let last = groups.last().unwrap();
            match &last.before_work {
                Before::Known(ids, _) => Some(ids.clone()),
                Before::NoWork => None,
                Before::NotKnown => Some(vec![]),
            }
        };
        assert_eq!(known(), None);
        loads.works("session-8");
        assert_eq!(known(), None);
        loads.works("session-7");
        *lock(&members) = Some(vec![5, 6, 7]);
        loads.works("session-7");
        assert_eq!(known(), Some(vec![5, 6]), "the second turn is not asked");
        drop(runs);
        let _again = loads.begins("session-7".into(), 5, tells(&members));
        assert_eq!(known(), None, "another start");
        loads.works("session-7");
        assert_eq!(known(), Some(vec![5, 6, 7]));

        // Windows says nothing at the first turn: who was there is never known for this start.
        let _third = loads.begins("session-7".into(), 5, tells(&members));
        let had = lock(&members).take();
        loads.works("session-7");
        *lock(&members) = had;
        loads.works("session-7");
        assert_eq!(known(), Some(vec![]));
    }

    #[test]
    fn a_session_is_stopped_only_when_nothing_is_lost() {
        use desk_claude_state::{End, Standing, State};
        let p = crate::parcels::tests::place();
        let desk = &p.here.0;
        let now = desk.database().unwrap().arrangement().unwrap();
        let root = &desk.launcher.store.root;
        desk.picture
            .begin(root, Some(&now), BTreeMap::new(), &desk.tasks.all());
        let says = |state: State| {
            desk.picture.shown().claude(
                p.session,
                &Standing {
                    state,
                    since: SystemTime::now(),
                    heard: Some(SystemTime::now()),
                    conversation: None,
                    folder: None,
                    model: None,
                },
            );
            stays(desk, p.session)
        };
        let over = |how, background| State::Over { how, background };
        assert_eq!(
            stays(desk, p.session),
            Some(Stays::Works),
            "nothing was heard of it"
        );
        assert_eq!(says(State::Works), Some(Stays::Works));
        assert_eq!(says(over(End::Interrupted, 0)), Some(Stays::Works));
        assert_eq!(says(over(End::Done, 1)), Some(Stays::Works));
        // At rest, and nobody could go on with it.
        assert_eq!(says(over(End::Done, 0)), Some(Stays::Conversation));
        // A text was sent to it, and the mark does not know it yet.
        desk.tasks.claude(p.session, &State::Works);
        assert_eq!(stays(desk, p.session), Some(Stays::Works));
    }

    #[test]
    fn a_place_is_counted_with_the_command_that_runs_beside_it() {
        let loads = Loads::default();
        let own = std::process::id();
        let mine = Arc::new(Mutex::new(Some(vec![own])));
        let _runs = loads.begins("session-7".into(), own, tells(&mine));
        let beside = Group {
            run: OTHERS + 1,
            place: "session-7".into(),
            ..Group::default()
        };
        let load = loads.read(own, true, vec![beside]).unwrap();
        assert_eq!(load.places.len(), 1);
        assert!(load.places[0].memory > 0 && load.places[0].started.is_empty());
        // The tests beside this one start programs of their own: those are the rest.
        assert!(load.rest.memory < load.places[0].memory, "counted twice");
        assert_eq!(load.computer.part, None);
        let again = loads.read(own, false, Vec::new()).unwrap();
        assert!(again.computer.whole > again.computer.memory);
    }
}
