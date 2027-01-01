//! The picture: what each source said last, and what follows from it.

use crate::Time;
use crate::mark::{Class, End, For, Mark, State};
use crate::sources::{Conversation, of_claude, of_codex, of_task};
use desk_accounts::{Answer, Verdict};
use desk_claude_state::Standing;
use desk_tasks::{Cause, State as TaskState, Task};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::time::UNIX_EPOCH;

/// A session of the window. The window keeps its name and the name of its project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub session: i64,
    pub project: i64,
    /// The id of the account in Project Desk, such as `claude-work`. Never an email.
    pub account: String,
}

/// What came of a report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Heard {
    /// The picture is another one: ask for it again.
    pub changed: bool,
    /// To be shown now, once.
    pub notice: Option<Notice>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Notice {
    pub kind: Kind,
    pub project: i64,
    /// Where a press on it leads. Not for its text.
    pub session: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Waits,
    Failed,
    /// A turn is over, and how.
    Over(End),
}

impl Kind {
    /// What its sessions are while the notice is true.
    pub fn class(self) -> Class {
        match self {
            Kind::Waits => Class::Waits,
            Kind::Failed => Class::Failed,
            Kind::Over(_) => Class::Over,
        }
    }
}

/// The numbers of a project. What is only remembered is not counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub struct Counts {
    pub works: usize,
    pub waits: usize,
    pub failed: usize,
    pub over: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Colour {
    Waits,
    Failed,
    Works,
    Over,
}

impl Counts {
    /// Of the tab of the project, when it has one.
    pub fn colour(&self) -> Option<Colour> {
        [
            (self.waits, Colour::Waits),
            (self.failed, Colour::Failed),
            (self.works, Colour::Works),
            (self.over, Colour::Over),
        ]
        .into_iter()
        .find_map(|(count, colour)| (count > 0).then_some(colour))
    }
}

/// The parts of the overview, in their order: by what most needs the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Group {
    Waits,
    Failed,
    Review,
    Works,
}

impl What {
    /// A "yes" lets it go on. Codex does not say whether it asks for one or has a question.
    fn for_permission(&self) -> bool {
        let Self::Session { state: State::Waits { what, .. } } = self else { return false };
        matches!(what, For::Permission { .. } | For::Plan | For::Account { .. } | For::Codex)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    /// The same for as long as the entry lasts: `s12` for a session, `t7` for a task.
    pub key: String,
    pub group: Group,
    pub project: i64,
    pub session: i64,
    pub account: String,
    /// The task it is about. Its name and its question are in `desk-tasks`.
    pub task: Option<i64>,
    pub what: What,
    pub since: Option<Time>,
    /// Remembered from before the program was closed.
    pub kept: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "what", rename_all = "kebab-case")]
pub enum What {
    Session {
        #[serde(flatten)]
        state: State,
    },
    /// A result that waits to be accepted.
    TaskReview,
    TaskFailed,
    /// It was in work when Project Desk was closed. It does not go again by itself.
    TaskInterrupted,
}

/// What the window keeps for a session over a restart. No text of anyone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    pub session: i64,
    class: Class,
    end: Option<End>,
    since: Option<Time>,
    seen: bool,
}

/// Which event it was. Zero is none.
type Event = u64;

struct Session {
    place: Place,
    /// Of Claude Code or of Codex.
    source: State,
    since: Option<Time>,
    event: Event,
    /// What the source said before it began to wait.
    before: Option<(Class, Option<Time>, Event)>,
    kept: Option<Class>,
    /// The check of the account asks or holds.
    hold: Option<(&'static str, Time, Event)>,
    mark: Mark,
    mark_event: Event,
    /// When the mark became of this kind. The order of the overview.
    entered: Option<Time>,
    /// The last event told of each kind: waits, failed, over.
    told: [Event; 3],
    /// Everything up to this event the user has had in front, or it was before.
    seen: Event,
}

struct Known {
    project: i64,
    session: i64,
    account: String,
    state: TaskState,
    handed: bool,
    aside: bool,
    cause: Option<Cause>,
    since: Time,
    event: Event,
}

impl Known {
    /// The one that its session does now.
    fn active(&self) -> bool {
        self.handed || matches!(self.state, TaskState::Working | TaskState::Waiting)
    }

    fn says(&self) -> State {
        of_task(self.state, self.aside, self.cause)
    }
}

#[derive(Default)]
pub struct Overview {
    sessions: BTreeMap<i64, Session>,
    tasks: BTreeMap<i64, Known>,
    /// By the word of the window.
    never_started: BTreeSet<i64>,
    running: BTreeSet<i64>,
    front: Option<i64>,
    events: Event,
}

impl Overview {
    pub fn new() -> Self {
        Self::default()
    }

    /// All sessions that the window has. One that is not here any more is forgotten.
    pub fn set_sessions(&mut self, places: impl IntoIterator<Item = Place>) {
        let mut before = std::mem::take(&mut self.sessions);
        let mut new = vec![];
        for place in places {
            let number = place.session;
            let session = match before.remove(&number) {
                Some(session) => Session { place, ..session },
                None => {
                    new.push(number);
                    Session::new(place)
                }
            };
            self.sessions.insert(number, session);
        }
        for session in new {
            // A task that was told first may already say something about it.
            self.settle(session, true);
        }
    }

    /// All sessions that nobody has ever started: each time all of them, before or after
    /// [`Self::set_sessions`]. The window alone knows it. What a session says goes before it.
    pub fn set_never_started(&mut self, sessions: impl IntoIterator<Item = i64>) -> Heard {
        let now: BTreeSet<_> = sessions.into_iter().collect();
        let before = std::mem::replace(&mut self.never_started, now);
        self.settle_all(before.symmetric_difference(&self.never_started).copied().collect())
    }

    /// All sessions whose program runs: each time all of them. Only the window knows it, and it
    /// says nothing of what they do. A conversation that is over then says that its program is not.
    pub fn set_running(&mut self, sessions: impl IntoIterator<Item = i64>) -> Heard {
        let now: BTreeSet<_> = sessions.into_iter().collect();
        let before = std::mem::replace(&mut self.running, now);
        self.settle_all(before.symmetric_difference(&self.running).copied().collect())
    }

    fn settle_all(&mut self, sessions: Vec<i64>) -> Heard {
        let mut changed = false;
        for session in sessions {
            changed |= self.settle(session, true).changed;
        }
        Heard { changed, notice: None }
    }

    /// The session that the user sees: chosen, in the project in front, in a window that has
    /// the keyboard. `None` when the window is hidden or another program is in front.
    pub fn set_front(&mut self, session: Option<i64>) -> Heard {
        self.front = session;
        let Some(session) = session.and_then(|s| self.sessions.get_mut(&s)) else {
            return Heard::default();
        };
        let changed = session.unseen();
        session.seen = session.seen.max(session.mark_event);
        Heard { changed, notice: None }
    }

    /// What `desk-claude-state` says about the session: each change, and `NotKnown` at a
    /// new start.
    pub fn claude(&mut self, session: i64, standing: &Standing) -> Heard {
        let since = standing.since.duration_since(UNIX_EPOCH).unwrap_or_default();
        let since = Time::try_from(since.as_millis()).unwrap_or(Time::MAX);
        self.source(session, of_claude(&standing.state), since)
    }

    /// How the conversation with Codex stands now. May be told again and again.
    pub fn codex(&mut self, session: i64, now: &Conversation, at: Time) -> Heard {
        let Some(known) = self.sessions.get(&session) else { return Heard::default() };
        let before = if known.kept.is_some() { Class::NotKnown } else { known.source.class() };
        self.source(session, of_codex(now, before), at)
    }

    /// The answer of the check of the account for this session.
    pub fn account(&mut self, session: i64, answer: &Answer, at: Time) -> Heard {
        let event = self.next();
        let Some(known) = self.sessions.get_mut(&session) else { return Heard::default() };
        known.hold = match (answer.verdict(), known.hold) {
            (Verdict::GoOn, _) => None,
            (_, Some((_, since, event))) => Some((answer.code(), since, event)),
            (_, None) => Some((answer.code(), at, event)),
        };
        self.settle(session, false)
    }

    /// A task as it is now: after each change, and all of them after a restart.
    pub fn task(&mut self, task: &Task) -> Heard {
        let event = self.next();
        let old = self.tasks.get(&task.number);
        let same = old.is_some_and(|old| old.state == task.state && old.since == task.changed_at);
        let now = Known {
            project: task.project,
            session: task.worker.session,
            account: task.worker.account.clone(),
            state: task.state,
            handed: task.handed,
            aside: task.aside,
            cause: task.cause,
            since: task.changed_at,
            event: old.filter(|_| same).map_or(event, |old| old.event),
        };
        let shown = |t: &Known| (t.handed, t.session);
        let changed = !same || old.is_some_and(|old| shown(old) != shown(&now));
        // A task that is met for the first time in the middle of its way comes from before.
        let quiet = old.is_none() && task.state != TaskState::Queued;
        let earlier = old.map(|old| old.session).filter(|s| *s != now.session);
        self.tasks.insert(task.number, now);
        if let Some(earlier) = earlier {
            self.settle(earlier, true);
        }
        let heard = self.settle(task.worker.session, quiet);
        if task.state == TaskState::Done
            && let Some(session) = self.sessions.get_mut(&task.worker.session)
        {
            // Somebody accepted its result, so there is nothing left to look at.
            session.seen = session.seen.max(session.mark_event);
        }
        Heard { changed: changed || heard.changed, ..heard }
    }

    pub fn forget_task(&mut self, number: i64) {
        if let Some(task) = self.tasks.remove(&number) {
            self.settle(task.session, true);
        }
    }

    pub fn mark(&self, session: i64) -> Option<&Mark> {
        self.sessions.get(&session).map(|s| &s.mark)
    }

    /// The word of the client alone, whatever stands over it in the mark: of the account, of a task.
    /// `None` for what is remembered from before the program was closed.
    pub fn own(&self, session: i64) -> Option<State> {
        let known = self.sessions.get(&session).filter(|known| known.kept.is_none())?;
        Some(self.word_of(known))
    }

    /// What lies behind the mark, the first one first: the check of the account, the word
    /// of the client, the task.
    pub fn behind(&self, session: i64) -> Vec<State> {
        let Some(known) = self.sessions.get(&session) else { return vec![] };
        let hold = known.hold.map(|(code, ..)| waits(For::Account { code }, 0));
        let task = self.last_task(session).map(|(_, task)| task.says());
        hold.into_iter().chain([self.word_of(known)]).chain(task).collect()
    }

    pub fn counts(&self, project: i64) -> Counts {
        let mut counts = Counts::default();
        let here = self.sessions.values().filter(|s| s.place.project == project);
        for session in here.filter(|s| s.mark.kept.is_none()) {
            match session.mark.state.class() {
                Class::Works => counts.works += 1,
                Class::Waits => counts.waits += 1,
                Class::Failed => counts.failed += 1,
                Class::Over => counts.over += 1,
                Class::NotKnown | Class::Open | Class::Closed => {}
            }
        }
        counts
    }

    /// The overview, in its order. Those that wait for a permission come before any other question;
    /// after that the oldest is first.
    pub fn entries(&self) -> Vec<Entry> {
        // The task that each session does, or did last.
        let mut last: BTreeMap<i64, (i64, &Known)> = BTreeMap::new();
        for (&number, task) in &self.tasks {
            let one = last.entry(task.session).or_insert((number, task));
            if (task.active(), task.since) >= (one.1.active(), one.1.since) {
                *one = (number, task);
            }
        }
        let mut entries = vec![];
        for (&number, session) in &self.sessions {
            let task = last.get(&number).copied();
            let state = &session.mark.state;
            let group = match state.class() {
                Class::Waits => Group::Waits,
                Class::Failed => Group::Failed,
                Class::Works => Group::Works,
                // A result of a task has an entry of its own.
                Class::Over
                    if session.unseen()
                        && task.is_none_or(|(_, t)| t.state != TaskState::Review) =>
                {
                    Group::Review
                }
                _ => continue,
            };
            let about = task.filter(|(_, task)| match group {
                Group::Failed => task.state == TaskState::Failed || task.active(),
                _ => task.active(),
            });
            let entry = Entry {
                key: format!("s{number}"),
                group,
                project: session.place.project,
                session: number,
                account: session.place.account.clone(),
                task: about.map(|(number, _)| number),
                what: What::Session { state: state.clone() },
                since: session.mark.since,
                kept: session.mark.kept.is_some(),
            };
            entries.push((session.entered, entry));
        }
        let joined: BTreeSet<_> = entries
            .iter()
            .filter(|(_, entry)| entry.group == Group::Failed)
            .filter_map(|(_, entry)| entry.task)
            .collect();
        for (&number, task) in &self.tasks {
            let (group, what) = match task.state {
                TaskState::Review => (Group::Review, What::TaskReview),
                TaskState::Failed => (Group::Failed, What::TaskFailed),
                TaskState::Interrupted if task.cause == Some(Cause::Restart) => {
                    (Group::Failed, What::TaskInterrupted)
                }
                _ => continue,
            };
            // Told already by the entry of its session.
            if group == Group::Failed && joined.contains(&number) {
                continue;
            }
            let account = self.sessions.get(&task.session).map(|s| &s.place.account);
            let entry = Entry {
                key: format!("t{number}"),
                group,
                project: task.project,
                session: task.session,
                account: account.unwrap_or(&task.account).clone(),
                task: Some(number),
                what,
                since: Some(task.since),
                kept: false,
            };
            entries.push((Some(task.since), entry));
        }
        entries.sort_by(|(at, a), (bt, b)| {
            let place = |entry: &Entry| (entry.group, !entry.what.for_permission());
            (place(a), at, a.session, &a.key).cmp(&(place(b), bt, b.session, &b.key))
        });
        entries.into_iter().map(|(_, entry)| entry).collect()
    }

    /// For the window to write down, so that a restart can show what was.
    pub fn kept(&self) -> Vec<Kept> {
        let sessions = self.sessions.iter();
        sessions
            .map(|(&number, session)| Kept {
                session: number,
                class: session.kept.unwrap_or(session.source.class()),
                end: match session.source {
                    State::Over { how, .. } => Some(how),
                    _ => None,
                },
                since: session.since,
                // By the word of the client, also when the check of the account lies over it.
                seen: session.event <= session.seen,
            })
            .collect()
    }

    /// Once after a restart, after [`Self::set_sessions`]. Nothing works and nothing waits
    /// until its source says so again: the programs ended with the window.
    pub fn restore(&mut self, kept: &[Kept]) {
        for one in kept {
            let event = self.next();
            let Some(session) = self.sessions.get_mut(&one.session) else { continue };
            // A source that has already spoken knows better.
            if session.event != 0 {
                continue;
            }
            session.source = match one.class {
                Class::Over => State::Over { how: one.end.unwrap_or(End::Unsaid), background: 0 },
                Class::Failed => State::Failed { why: None },
                Class::Closed => State::Closed { runs: false },
                Class::NotKnown | Class::Open | Class::Works | Class::Waits => State::NotKnown,
            };
            if one.class == Class::NotKnown {
                continue;
            }
            session.kept = Some(one.class);
            session.since = one.since;
            session.event = event;
            self.settle(one.session, true);
            if let Some(session) = self.sessions.get_mut(&one.session)
                && !one.seen
            {
                session.seen = 0;
            }
        }
    }

    fn next(&mut self) -> Event {
        self.events += 1;
        self.events
    }

    fn source(&mut self, session: i64, state: State, at: Time) -> Heard {
        let event = self.next();
        let Some(known) = self.sessions.get_mut(&session) else { return Heard::default() };
        let (was, class) = (known.source.class(), state.class());
        let heard_before = known.event != 0 && known.kept.is_none();
        if !heard_before || was != class {
            let back = known.before.take().filter(|(before, ..)| heard_before && *before == class);
            if class == Class::Waits && heard_before {
                known.before = Some((was, known.since, known.event));
            }
            (known.since, known.event) = match back {
                // A helper asked and was answered: the conversation is over as it was.
                Some((Class::Over | Class::Failed, since, event)) => (since, event),
                _ => (Some(at), event),
            };
        }
        // Said again it takes nothing back: the check before a new start may hold by now.
        if class == Class::Closed && was != class {
            known.hold = None;
        }
        known.source = state;
        known.kept = None;
        self.settle(session, false)
    }

    /// The task that the session does, or the last one that it did.
    fn last_task(&self, session: i64) -> Option<(i64, &Known)> {
        let tasks = self.tasks.iter().filter(|(_, task)| task.session == session);
        tasks.map(|(n, t)| (*n, t)).max_by_key(|(n, t)| (t.active(), t.since, *n))
    }

    /// What its source says, or that it never had one, and what the window knows beside it.
    fn word_of(&self, session: &Session) -> State {
        let silent = session.event == 0 && session.source == State::NotKnown;
        if silent && self.never_started.contains(&session.place.session) {
            State::NotStarted
        } else if session.source == (State::Closed { runs: false }) && session.kept.is_none() {
            State::Closed { runs: self.running.contains(&session.place.session) }
        } else {
            session.source.clone()
        }
    }

    /// What outranks what. The first that holds:
    /// the check of the account, a wait of the client, the question of a task, any other
    /// word of the client, the task.
    fn decide(&self, session: &Session) -> (Mark, Event) {
        let source = (
            Mark { state: self.word_of(session), since: session.since, kept: session.kept },
            session.event,
        );
        let task = self.last_task(session.place.session).map(|(_, task)| task);
        let asks = task.filter(|task| task.state == TaskState::Waiting);
        if let Some((code, since, event)) = session.hold {
            let more = match &session.source {
                State::Waits { more, .. } => more + 1,
                _ => usize::from(asks.is_some()),
            };
            let state = waits(For::Account { code }, more);
            return (Mark { state, since: Some(since), kept: None }, event);
        }
        if session.source.class() == Class::Waits {
            // The question of its task is the same question.
            return source;
        }
        match (asks, task) {
            (None, Some(_)) if session.source.class() != Class::NotKnown => source,
            (_, Some(task)) if task.says() != State::NotKnown => {
                (Mark { state: task.says(), since: Some(task.since), kept: None }, task.event)
            }
            _ => source,
        }
    }

    /// Makes the mark of a session again. `quiet`: it comes from before, and is no news.
    fn settle(&mut self, session: i64, quiet: bool) -> Heard {
        let Some(known) = self.sessions.get(&session) else { return Heard::default() };
        let (mark, event) = self.decide(known);
        let in_front = self.front == Some(session);
        let Some(known) = self.sessions.get_mut(&session) else { return Heard::default() };
        let class = mark.state.class();
        let crossed =
            class != known.mark.state.class() || known.mark.kept.is_some() != mark.kept.is_some();
        if crossed {
            known.entered = mark.since;
        }
        let changed = known.mark != mark;
        let (kind, at) = match mark.state {
            State::Waits { .. } => (Some(Kind::Waits), 0),
            State::Failed { .. } => (Some(Kind::Failed), 1),
            // No notice of what the user did himself. Without this line it is told as any other end.
            State::Over { how: End::Interrupted, .. } => (None, 0),
            State::Over { how, .. } => (Some(Kind::Over(how)), 2),
            _ => (None, 0),
        };
        known.mark = mark;
        known.mark_event = event;
        if in_front || (quiet && crossed) {
            known.seen = known.seen.max(event);
        }
        let Some(kind) = kind else { return Heard { changed, notice: None } };
        let told = std::mem::replace(&mut known.told[at], event);
        let due = crossed && told != event && !quiet && !in_front;
        let notice = due.then_some(Notice { kind, project: known.place.project, session });
        Heard { changed, notice }
    }
}

impl Session {
    fn new(place: Place) -> Self {
        Session {
            place,
            source: State::NotKnown,
            since: None,
            event: 0,
            before: None,
            kept: None,
            hold: None,
            mark: Mark::default(),
            mark_event: 0,
            entered: None,
            told: [0; 3],
            seen: 0,
        }
    }

    /// Done, and the user has not had it in front since.
    fn unseen(&self) -> bool {
        matches!(self.mark.state, State::Over { how: End::Done, .. }) && self.mark_event > self.seen
    }
}

fn waits(what: For, more: usize) -> State {
    State::Waits { what, more }
}
