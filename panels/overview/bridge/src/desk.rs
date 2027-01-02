//! The one picture, for every thread that has something to say. Each report is short: the
//! page, Windows and the disk are served by threads of their own. Nothing here knows of Tauri.

use crate::notices::Notices;
use crate::short;
use crate::view::{GroupView, MarkView, ProjectView, Row, Switch, Update, Where, Word};
use desk_accounts::Answer;
use desk_claude_state::Standing;
use desk_overview::{
    Class, Conversation, Diagnostic, Entry, Group, Heard, Kept, Kind, Look, Overview, Place, State,
    Time,
};
use desk_tasks::{State as TaskState, Task};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The shortest time between two pieces for the page. The first after a quiet time goes at
/// once, those that follow are joined.
const PAUSE: Duration = Duration::from_millis(25);
/// The shortest time between two writings of the memory.
const REST: Duration = Duration::from_secs(1);
/// How long the end of the program waits for Windows to take the notices back.
const LAST_WAIT: Duration = Duration::from_secs(2);

/// A session of the window that is not closed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub number: i64,
    pub project: i64,
    /// The id of its account in Project Desk, such as `claude-work`. Never an email.
    pub account: String,
    pub name: Option<String>,
}

/// How a session stands now, for one who writes down the day: no name and no text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stands {
    pub session: i64,
    pub project: i64,
    /// [`State::NotKnown`] also while only an earlier start says something.
    pub state: State,
    /// Its program runs, whatever it says.
    pub runs: bool,
}

type Told = Box<dyn Fn(Vec<Stands>) + Send>;

/// The names of the projects by their number, and of the accounts by their id.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Names {
    pub projects: BTreeMap<i64, String>,
    pub accounts: BTreeMap<String, String>,
}

/// What a restart must know. No name and no text of anyone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Memory {
    sessions: Vec<Kept>,
    notices: bool,
}

#[derive(Default)]
struct Picture {
    overview: Overview,
    /// The project and the name of each session.
    sessions: BTreeMap<i64, (i64, Option<String>)>,
    names: Names,
    /// The name of each task and its question while it waits.
    tasks: BTreeMap<i64, (String, Option<String>)>,
    questions: BTreeMap<i64, String>,
    /// What can be answered on the row of a session, in the form of the window.
    answers: BTreeMap<i64, Value>,
    front: Option<i64>,
    silent: bool,
    trouble: Option<String>,
    diagnostic: Option<Diagnostic>,
    /// The notices that Windows has, by session.
    notices: BTreeMap<i64, Kind>,
    touched: Touched,
    /// The language is another one: the pages get everything again, with the words of now.
    anew: bool,
    running: BTreeSet<i64>,
    /// Who hears of every change of a standing, and what was told last.
    told: Option<(Told, Vec<Stands>)>,
    /// Nothing is heard before the beginning and after the end.
    open: bool,
}

/// The sessions whose mark may be another one than the page has.
#[derive(Default)]
struct Touched {
    all: bool,
    some: BTreeSet<i64>,
}

/// What the pages have.
#[derive(Default)]
struct Pages {
    marks: BTreeMap<i64, MarkView>,
    projects: BTreeMap<i64, ProjectView>,
    rows: BTreeMap<String, Row>,
    order: Vec<String>,
    notices: Option<Switch>,
    diagnostic: String,
    open: Vec<(String, Page)>,
}

type Page = Box<dyn Fn(Word) -> bool + Send>;

enum Errand {
    Show { session: i64, text: String },
    TakeBack { session: i64 },
    Clear { done: Option<Sender<()>> },
}

struct Shared {
    picture: Mutex<Picture>,
    pages: Mutex<Pages>,
    show: Sender<()>,
    keep: Sender<()>,
    errands: Sender<Errand>,
    remember: Mutex<Remember>,
    pressed: Mutex<Box<dyn Fn(Where) + Send>>,
}

struct Remember {
    last: Option<Memory>,
    write: Box<dyn Fn(&Memory) + Send>,
}

/// The same picture for all its copies.
#[derive(Clone)]
pub struct Desk(Arc<Shared>);

/// A poisoned lock only means that another thread panicked; what it holds is sound.
fn lock<T: ?Sized>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

fn now() -> Time {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    Time::try_from(since.as_millis()).unwrap_or(Time::MAX)
}

impl Desk {
    /// `remember` writes down what a restart must know. It is called on a thread of its own,
    /// at most once a second and only when something is different, and once more at the end.
    pub fn new(
        notices: impl Notices + 'static,
        remember: impl Fn(&Memory) + Send + 'static,
    ) -> Self {
        let (show, to_show) = channel();
        let (keep, to_keep) = channel();
        let (errands, errand) = channel();
        let shared = Arc::new(Shared {
            picture: Mutex::default(),
            pages: Mutex::default(),
            show,
            keep,
            errands,
            remember: Mutex::new(Remember { last: None, write: Box::new(remember) }),
            pressed: Mutex::new(Box::new(|_| {})),
        });
        serve(&shared, to_show, PAUSE, Shared::show);
        serve(&shared, to_keep, REST, Shared::remember);
        let desk = Arc::downgrade(&shared);
        std::thread::spawn(move || run_errands(notices, &errand, &desk));
        Self(shared)
    }

    /// First of all, once: the sessions, what was written down last time, and the tasks as
    /// they are now. What is said before it is not heard.
    pub fn begin<'a>(
        &self,
        names: Names,
        sessions: impl IntoIterator<Item = Session>,
        memory: Option<&Memory>,
        tasks: impl IntoIterator<Item = &'a Task>,
    ) {
        // Those of a program that ended suddenly.
        let _ = self.0.errands.send(Errand::Clear { done: None });
        let mut p = lock(&self.0.picture);
        p.names = names;
        p.set_sessions(sessions);
        if let Some(memory) = memory {
            p.overview.restore(&memory.sessions);
            p.silent = !memory.notices;
        }
        for task in tasks {
            p.task(task);
        }
        p.touched.all = true;
        p.open = true;
        p.tell_standings();
        drop(p);
        self.0.nudge();
    }

    /// All sessions that are not closed, after each change of them or of their names.
    pub fn set_sessions(&self, sessions: impl IntoIterator<Item = Session>) {
        self.change(|p| {
            p.set_sessions(sessions);
            Heard::default()
        });
    }

    /// All sessions that nobody has ever started, after [`Self::begin`] and after each change of
    /// them. One that says something leaves them by itself.
    pub fn set_never_started(&self, sessions: impl IntoIterator<Item = i64>) {
        self.change(|p| p.overview.set_never_started(sessions));
    }

    /// All sessions whose program runs, after [`Self::begin`] and after each start and end of
    /// one. A conversation that is over then says so.
    pub fn set_running(&self, sessions: impl IntoIterator<Item = i64>) {
        self.change(|p| {
            p.running = sessions.into_iter().collect();
            p.overview.set_running(p.running.iter().copied())
        });
    }

    /// All names of projects and accounts, after each change of them.
    pub fn set_names(&self, names: Names) {
        self.change(|p| {
            p.names = names;
            Heard::default()
        });
    }

    /// Every change that `desk-claude-state` gives, and `NotKnown` at a new start.
    pub fn claude(&self, session: i64, standing: &Standing) {
        self.report(session, |overview| overview.claude(session, standing));
    }

    /// Every change of a conversation with Codex.
    pub fn codex(&self, session: i64, conversation: &Conversation) {
        self.report(session, |overview| overview.codex(session, conversation, now()));
    }

    /// Every answer of the check of the account.
    pub fn account(&self, session: i64, answer: &Answer) {
        self.report(session, |overview| overview.account(session, answer, now()));
    }

    /// Every change of a task.
    pub fn task(&self, task: &Task) {
        self.change(|p| p.task(task));
    }

    pub fn forget_task(&self, number: i64) {
        self.change(|p| {
            p.tasks.remove(&number);
            p.overview.forget_task(number);
            Heard::default()
        });
    }

    /// What the session asks, when the window knows it, after the report that it waits. It is
    /// dropped when the session waits no more. The question of a task comes with the task.
    pub fn set_question(&self, session: i64, question: Option<String>) {
        self.change(|p| {
            match question {
                Some(question) => p.questions.insert(session, question),
                None => p.questions.remove(&session),
            };
            Heard::default()
        });
    }

    /// What of the session can be answered without opening it, for the page as it is, after its question.
    /// It is dropped with the question.
    pub fn set_answer(&self, session: i64, answer: Option<Value>) {
        self.change(|p| {
            match answer {
                Some(answer) => p.answers.insert(session, answer),
                None => p.answers.remove(&session),
            };
            Heard::default()
        });
    }

    /// The session that the user really sees, in a window that has the keyboard. `None` when the
    /// window is hidden, another program is in front, or something else is on the screen.
    pub fn set_front(&self, session: Option<i64>) {
        self.change(|p| {
            p.front = session;
            p.overview.set_front(session)
        });
    }

    /// For the diagnostic view, made by [`crate::diagnostic`]. `None` takes them away.
    pub fn set_diagnostic(&self, numbers: Option<Diagnostic>) {
        self.change(|p| {
            p.diagnostic = numbers;
            Heard::default()
        });
    }

    /// The one switch. An event that comes while it is off is not told later.
    pub fn set_notices(&self, on: bool) {
        self.change(|p| {
            p.silent = !on;
            p.trouble = None;
            Heard::default()
        });
    }

    /// After another language was chosen. A notice that Windows has already stays as it was said.
    pub fn say_anew(&self) {
        self.change(|p| {
            p.anew = true;
            Heard::default()
        });
    }

    /// All sessions as they stand, at once, after [`Self::begin`] and after each change of one, in
    /// the order of the changes. `told` is called under the lock: it only passes them on. There is
    /// one such.
    pub fn on_standings(&self, told: impl Fn(Vec<Stands>) + Send + 'static) {
        lock(&self.0.picture).told = Some((Box::new(told), vec![]));
    }

    /// Whether its program has said that it does nothing now, and that nothing of it goes on in the
    /// background. Not of a session of which nothing was heard.
    pub fn rests(&self, session: i64) -> bool {
        lock(&self.0.picture).overview.own(session).is_some_and(|own| own.rests())
    }

    /// Whether its last turn was stopped or failed: it does nothing, but nobody says whether a command of it
    /// still goes on.
    pub fn broke_off(&self, session: i64) -> bool {
        let picture = lock(&self.0.picture);
        let look = picture.overview.own(session).map(|own| own.look());
        matches!(look, Some(Look::Stopped | Look::Failed))
    }

    /// As if the notice of this session was pressed.
    pub fn press(&self, session: i64) {
        self.0.press(session);
    }

    /// Before the window ends the programs of the sessions: what stands now is written down,
    /// the notices are taken back, and nothing more is heard. The plugin calls it at the end
    /// of the program, for a window that did not.
    pub fn close(&self) {
        let mut p = lock(&self.0.picture);
        if !std::mem::take(&mut p.open) {
            return;
        }
        let memory = p.memory();
        drop(p);
        lock(&self.0.remember).take(memory);
        let (done, taken) = channel();
        let _ = self.0.errands.send(Errand::Clear { done: Some(done) });
        let _ = taken.recv_timeout(LAST_WAIT);
    }

    pub(crate) fn on_press(&self, pressed: impl Fn(Where) + Send + 'static) {
        *lock(&self.0.pressed) = Box::new(pressed);
    }

    /// `page` gets the whole picture before this returns, and later what became different. It
    /// says whether anybody still listens. One for each name of a window.
    pub fn watch(&self, window: &str, page: impl Fn(Word) -> bool + Send + 'static) {
        let mut pages = lock(&self.0.pages);
        pages.open.retain(|(name, _)| name != window);
        if page(Word::Picture(pages.whole())) {
            pages.open.push((window.into(), Box::new(page)));
        }
        drop(pages);
        let _ = self.0.show.send(());
    }

    fn report(&self, session: i64, say: impl FnOnce(&mut Overview) -> Heard) {
        self.tell(|p| {
            p.touched.some.insert(session);
            say(&mut p.overview)
        });
    }

    /// A change that may touch more than one session.
    fn change(&self, how: impl FnOnce(&mut Picture) -> Heard) {
        self.tell(|p| {
            p.touched.all = true;
            how(p)
        });
    }

    fn tell(&self, how: impl FnOnce(&mut Picture) -> Heard) {
        let mut p = lock(&self.0.picture);
        if !p.open {
            return;
        }
        let heard = how(&mut p);
        // In the same moment, so that the notices keep the order of the events.
        for errand in p.errands(heard) {
            let _ = self.0.errands.send(errand);
        }
        p.tell_standings();
        drop(p);
        self.0.nudge();
    }
}

/// Calls `what` after each nudge, and joins those that come while it rests. It ends with the
/// last copy of the desk.
fn serve(shared: &Arc<Shared>, nudges: Receiver<()>, rest: Duration, what: fn(&Shared)) {
    let shared = Arc::downgrade(shared);
    std::thread::spawn(move || {
        while nudges.recv().is_ok() {
            nudges.try_iter().for_each(drop);
            let Some(shared) = shared.upgrade() else { return };
            what(&shared);
            drop(shared);
            std::thread::sleep(rest);
        }
    });
}

fn run_errands(mut notices: impl Notices, errands: &Receiver<Errand>, desk: &Weak<Shared>) {
    for errand in errands {
        match errand {
            Errand::Show { session, text } => {
                let to = Weak::clone(desk);
                let pressed = Arc::new(move |session| {
                    if let Some(shared) = to.upgrade() {
                        shared.press(session);
                    }
                });
                let trouble = notices.show(session, &text, pressed).err();
                let Some(shared) = desk.upgrade() else { return };
                let mut p = lock(&shared.picture);
                if p.trouble != trouble {
                    p.trouble = trouble;
                    let _ = shared.show.send(());
                }
            }
            Errand::TakeBack { session } => notices.take_back(session),
            Errand::Clear { done } => {
                notices.clear();
                if let Some(done) = done {
                    let _ = done.send(());
                }
            }
        }
    }
}

impl Shared {
    fn nudge(&self) {
        // An error only means that the threads have ended with the program.
        let _ = self.show.send(());
        let _ = self.keep.send(());
    }

    fn show(&self) {
        lock(&self.pages).bring(&self.picture);
    }

    fn remember(&self) {
        let p = lock(&self.picture);
        if !p.open {
            return;
        }
        let memory = p.memory();
        // The next lock before this one goes: an older memory cannot come after a newer one.
        let mut remember = lock(&self.remember);
        drop(p);
        remember.take(memory);
    }

    fn press(&self, session: i64) {
        let place = {
            let p = lock(&self.picture);
            let project = p.project_of(session).filter(|_| p.open);
            let Some(project) = project else { return };
            Where { project, session, task: None }
        };
        lock(&self.pages).say(&Word::Go(place));
        lock(&self.pressed)(place);
    }
}

impl Remember {
    fn take(&mut self, memory: Memory) {
        if self.last.as_ref() != Some(&memory) {
            (self.write)(&memory);
            self.last = Some(memory);
        }
    }
}

impl Picture {
    fn set_sessions(&mut self, sessions: impl IntoIterator<Item = Session>) {
        self.sessions.clear();
        let mut places = vec![];
        for Session { number, project, account, name } in sessions {
            self.sessions.insert(number, (project, name));
            places.push(Place { session: number, project, account });
        }
        self.overview.set_sessions(places);
    }

    fn task(&mut self, task: &Task) -> Heard {
        let question = task.question.clone().filter(|_| task.state == TaskState::Waiting);
        self.tasks.insert(task.number, (task.name.clone(), question));
        self.overview.task(task)
    }

    fn class(&self, session: i64) -> Option<Class> {
        self.overview.mark(session).map(|mark| mark.state.class())
    }

    fn project_of(&self, session: i64) -> Option<i64> {
        self.sessions.get(&session).map(|(project, _)| *project)
    }

    fn memory(&self) -> Memory {
        Memory { sessions: self.overview.kept(), notices: !self.silent }
    }

    fn standings(&self) -> Vec<Stands> {
        let one = |(&session, &(project, _)): (&i64, &(i64, Option<String>))| {
            let mark = self.overview.mark(session).filter(|mark| mark.kept.is_none());
            Stands {
                session,
                project,
                state: mark.map(|mark| mark.state.clone()).unwrap_or_default(),
                runs: self.running.contains(&session),
            }
        };
        self.sessions.iter().map(one).collect()
    }

    fn tell_standings(&mut self) {
        if self.told.is_none() {
            return;
        }
        let now = self.standings();
        if let Some((told, last)) = &mut self.told
            && *last != now
        {
            told(now.clone());
            *last = now;
        }
    }

    /// What Windows must do after a report.
    fn errands(&mut self, heard: Heard) -> Vec<Errand> {
        let mut errands = vec![];
        let sessions: Vec<_> = self.questions.keys().copied().collect();
        for session in sessions {
            if self.class(session) != Some(Class::Waits) {
                self.questions.remove(&session);
            }
        }
        let questions = &self.questions;
        self.answers.retain(|session, _| questions.contains_key(session));
        let shown: Vec<_> = self.notices.iter().map(|(session, kind)| (*session, *kind)).collect();
        for (session, kind) in shown {
            let class = Some(kind.class());
            if self.silent || self.front == Some(session) || self.class(session) != class {
                self.notices.remove(&session);
                errands.push(Errand::TakeBack { session });
            }
        }
        if let Some(notice) = heard.notice.filter(|_| !self.silent) {
            let project = self.names.projects.get(&notice.project);
            let session = self.sessions.get(&notice.session).and_then(|(_, name)| name.as_deref());
            // When the window has given no name for the project.
            let nameless = || desk_words::text("Проект без име", "Project without a name");
            let text = notice.text(project.map_or_else(nameless, String::as_str), session);
            self.notices.insert(notice.session, notice.kind);
            errands.push(Errand::Show { session: notice.session, text });
        }
        errands
    }

    fn mark(&self, session: i64) -> Option<MarkView> {
        let mark = self.overview.mark(session)?;
        let kept = mark.kept.is_some();
        let behind = if kept { vec![] } else { self.overview.behind(session) };
        let own = self.overview.own(session);
        Some(MarkView {
            session,
            class: mark.state.class(),
            look: mark.state.look(),
            kept,
            words: mark.words(),
            short: short::of_state(&mark.state),
            since: mark.since,
            behind: behind.iter().map(|state| state.words()).collect(),
            own: own.as_ref().map(State::class),
            rests: own.is_some_and(|own| own.rests()),
        })
    }

    fn row(&self, entry: Entry) -> Row {
        let task = entry.task.and_then(|number| self.tasks.get(&number));
        let asked = || {
            let own = self.questions.get(&entry.session);
            own.or(task.and_then(|(_, question)| question.as_ref())).cloned()
        };
        let waits = entry.group == Group::Waits;
        let answer = self.answers.get(&entry.session).filter(|_| waits).cloned();
        Row {
            answer,
            words: entry.words(),
            short: short::of_entry(&entry.what),
            question: waits.then(asked).flatten(),
            project_name: self.names.projects.get(&entry.project).cloned(),
            session_name: self.sessions.get(&entry.session).and_then(|(_, name)| name.clone()),
            account_name: self.names.accounts.get(&entry.account).cloned(),
            task_name: task.map(|(name, _)| name.clone()),
            key: entry.key,
            group: entry.group,
            place: Where { project: entry.project, session: entry.session, task: entry.task },
            since: entry.since,
            kept: entry.kept,
        }
    }

    fn projects(&self) -> BTreeMap<i64, ProjectView> {
        let of_sessions = self.sessions.values().map(|(project, _)| *project);
        let all: BTreeSet<_> = self.names.projects.keys().copied().chain(of_sessions).collect();
        let one = |project| {
            let counts = self.overview.counts(project);
            let view = ProjectView {
                project,
                works: counts.works,
                waits: counts.waits,
                colour: counts.colour(),
                words: counts.words(),
            };
            (project, view)
        };
        all.into_iter().map(one).collect()
    }
}

impl Pages {
    /// Makes the picture again and gives the pages what is different from what they have.
    fn bring(&mut self, picture: &Mutex<Picture>) {
        let mut p = lock(picture);
        let touched = std::mem::take(&mut p.touched);
        let anew = std::mem::take(&mut p.anew);
        let marks: Vec<_> = if touched.all {
            p.sessions.keys().map(|s| (*s, p.mark(*s))).collect()
        } else {
            touched.some.into_iter().map(|s| (s, p.mark(s))).collect()
        };
        let marks_gone: Vec<_> =
            self.marks.keys().filter(|s| !p.sessions.contains_key(s)).copied().collect();
        let projects = p.projects();
        let rows: Vec<_> = p.overview.entries().into_iter().map(|entry| p.row(entry)).collect();
        let notices = Switch { on: !p.silent, trouble: p.trouble.clone() };
        let diagnostic = p.diagnostic.map(|numbers| numbers.words()).unwrap_or_default();
        drop(p);

        let mut update = Update { marks_gone, ..Update::default() };
        for session in &update.marks_gone {
            self.marks.remove(session);
        }
        for (session, mark) in marks {
            let Some(mark) = mark else { continue };
            if self.marks.get(&session) != Some(&mark) {
                self.marks.insert(session, mark.clone());
                update.marks.push(mark);
            }
        }
        update.projects_gone =
            self.projects.keys().filter(|n| !projects.contains_key(n)).copied().collect();
        update.projects = projects
            .values()
            .filter(|v| self.projects.get(&v.project) != Some(v))
            .cloned()
            .collect();
        self.projects = projects;

        let order: Vec<_> = rows.iter().map(|row| row.key.clone()).collect();
        update.rows = rows.iter().filter(|r| self.rows.get(&r.key) != Some(r)).cloned().collect();
        self.rows = rows.into_iter().map(|row| (row.key.clone(), row)).collect();
        if order != self.order {
            self.order.clone_from(&order);
            update.order = Some(order);
        }
        if self.notices.as_ref() != Some(&notices) {
            self.notices = Some(notices.clone());
            update.notices = Some(notices);
        }
        if self.diagnostic != diagnostic {
            self.diagnostic.clone_from(&diagnostic);
            update.diagnostic = Some(diagnostic);
        }
        if anew {
            self.say(&Word::Picture(self.whole()));
        } else if update != Update::default() {
            self.say(&Word::Picture(update));
        }
    }

    fn whole(&self) -> Update {
        let groups = [Group::Waits, Group::Failed, Group::Review, Group::Works];
        Update {
            whole: true,
            groups: groups.map(|id| GroupView { id, words: id.words() }).into(),
            marks: self.marks.values().cloned().collect(),
            marks_gone: vec![],
            projects: self.projects.values().cloned().collect(),
            projects_gone: vec![],
            rows: self.rows.values().cloned().collect(),
            order: Some(self.order.clone()),
            notices: self.notices.clone(),
            diagnostic: Some(self.diagnostic.clone()),
        }
    }

    fn say(&mut self, word: &Word) {
        self.open.retain(|(_, page)| page(word.clone()));
    }
}
