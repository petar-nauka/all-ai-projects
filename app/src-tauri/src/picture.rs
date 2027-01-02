//! The one picture of all sessions: what Claude Code, Codex and the check of the account say,
//! and which session the user really sees. The marks, the overview and the notices come from
//! it. What outranks what is decided in the library `desk-overview`, and who hears the page
//! is the matter of its bridge; here is what the window tells it, and when.
//!
//! That a program runs is never told as work: a session without a source stays unknown.

use crate::named::Named;
use crate::paper::Paper;
use crate::{Desk, path};
use desk_claude_state::{Change, End, Listener, Standing, State as Doing, Ticket};
use desk_conversation as codex;
use desk_core::profile::Client;
use desk_core::programs::{Installed, Version, find};
use desk_core::projects::Arrangement;
use desk_core::sessions::Kept;
use desk_overview_bridge::{
    self as overview, Conversation, Diagnostic, LastTurn, Memory, Names, Notices, Pressed, Server,
    Session, Turn, Word,
};
use desk_tasks::Task;
use desk_terminal::ENDED_BY_DESK;
use desk_words::say;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;
use tauri::{AppHandle, Manager, State, WebviewWindow, WindowEvent};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, IsIconic, IsWindowVisible};

/// Claude Code runs it at its events. It stands beside the program.
pub const HELPER: &str = "desk-claude-event.exe";
/// What a new start must know: numbers and states, no name and no text.
const MEMORY: &str = "marks.json";
/// In the data of a trial, when nobody said before the window went that it goes.
const TOLD_LATE: &str = "told-late";
/// Of the window, while nobody waits.
pub const TITLE: &str = desk_words::NAME;
/// For the library of the words: its process ended in the middle of its work.
const PROCESS_ENDED: &str = "process_ended";
/// The code with which Windows ends a program that Ctrl+C has ended.
const INTERRUPTED: u32 = 0xC000_013A;

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The program file for which the version was asked: another one is asked again.
type Stamp = (PathBuf, Option<SystemTime>, u64);
type Numbers = (u32, u32, u32);

/// What the user has before the eyes.
#[derive(Default)]
struct Front {
    /// The session that the page shows.
    session: Option<i64>,
    /// The window is on the screen and has the keyboard.
    keyboard: bool,
    told: Option<i64>,
}

pub struct Picture {
    shown: overview::Desk,
    /// Whether what it knows is written down for the next start.
    keeps: Arc<AtomicBool>,
    /// Or why Claude Code is not heard.
    claude: Result<Listener, String>,
    /// By session, the last start of its Claude Code: without a ticket it is not heard.
    running: Mutex<HashMap<i64, Option<Ticket>>>,
    /// The sessions that nobody has started yet.
    fresh: Mutex<BTreeSet<i64>>,
    /// The sessions whose program runs, whatever it says.
    alive: Mutex<BTreeSet<i64>>,
    version: Mutex<Option<(Stamp, Numbers)>>,
    front: Mutex<Front>,
    /// The handle of the window, or 0 before there is one.
    window: AtomicIsize,
    over: AtomicBool,
}

/// Windows, or the stand-in that only writes down what Windows would have been given.
pub enum Outlet {
    Windows(Named),
    Paper(Paper),
}

impl Notices for Outlet {
    fn show(&mut self, session: i64, text: &str, pressed: Pressed) -> Result<(), String> {
        match self {
            Self::Windows(real) => real.show(session, text, pressed),
            Self::Paper(paper) => paper.show(session, text, pressed),
        }
    }

    fn take_back(&mut self, session: i64) {
        match self {
            Self::Windows(real) => real.take_back(session),
            Self::Paper(paper) => paper.take_back(session),
        }
    }

    fn clear(&mut self) {
        match self {
            Self::Windows(real) => real.clear(),
            Self::Paper(paper) => paper.clear(),
        }
    }
}

impl Picture {
    /// `programs` is the folder of the program and `root` that of its data. The changes of
    /// Claude Code are for [`hear`].
    pub fn new(outlet: Outlet, programs: &Path, root: &Path) -> (Self, Option<Receiver<Change>>) {
        let (claude, changes) = match Listener::new(&programs.join(HELPER)) {
            Ok((listener, changes)) => (Ok(listener), Some(changes)),
            Err(e) if e.kind() == ErrorKind::NotFound => (
                Err(say!(
                    "до програмата го няма файла {HELPER}",
                    "the file {HELPER} is not beside the program"
                )),
                None,
            ),
            Err(e) => (
                Err(say!(
                    "Windows не даде канал за събитията ({e})",
                    "Windows did not give a channel for the events ({e})"
                )),
                None,
            ),
        };
        let file = root.join(MEMORY);
        let keeps = Arc::new(AtomicBool::default());
        let may_write = Arc::clone(&keeps);
        let shown = overview::Desk::new(outlet, move |memory| {
            if may_write.load(Ordering::Acquire) {
                // Without it a new start only knows less.
                let _ = write_down(&file, memory);
            }
        });
        let picture = Self {
            shown,
            keeps,
            claude,
            running: Mutex::default(),
            fresh: Mutex::default(),
            alive: Mutex::default(),
            version: Mutex::default(),
            front: Mutex::default(),
            window: AtomicIsize::default(),
            over: AtomicBool::default(),
        };
        (picture, changes)
    }

    /// Once, before anything is told: what the window has now and what was written down last
    /// time. Without an arrangement the data could not be opened, and no session is known here:
    /// what was written down about them stays as it is, for the program that can open it.
    pub fn begin(
        &self,
        root: &Path,
        arrangement: Option<&Arrangement>,
        accounts: BTreeMap<String, String>,
        tasks: &[Task],
    ) {
        let kept = fs::read(root.join(MEMORY)).ok();
        let memory: Option<Memory> = kept.and_then(|kept| serde_json::from_slice(&kept).ok());
        self.keeps.store(arrangement.is_some(), Ordering::Release);
        let (names, sessions) = arrangement.map(told).unwrap_or_default();
        let names = Names { accounts, ..names };
        self.shown.begin(names, sessions, memory.as_ref(), tasks);
        self.fresh(|fresh| *fresh = arrangement.map(never_started).unwrap_or_default());
    }

    /// For the plugin that serves the page.
    pub fn shown(&self) -> overview::Desk {
        self.shown.clone()
    }

    /// Why Claude Code is not heard, if it is not.
    pub fn deaf(&self) -> Option<&str> {
        self.claude.as_ref().err().map(String::as_str)
    }

    /// The sessions and the names as they are now, after each change of them.
    pub fn renew(&self, now: &Arrangement, accounts: BTreeMap<String, String>) {
        let (names, sessions) = told(now);
        if let Ok(listener) = &self.claude {
            // The window ends the program of such a session. Nothing it still says matters.
            lock(&self.running).retain(|session, ticket| {
                let stays = sessions.iter().any(|s| s.number == *session);
                if let (false, Some(ticket)) = (stays, ticket) {
                    listener.forget(ticket);
                }
                stays
            });
        }
        self.shown.set_names(Names { accounts, ..names });
        let open: BTreeSet<_> = sessions.iter().map(|s| s.number).collect();
        self.shown.set_sessions(sessions);
        self.alive(|alive| alive.retain(|session| open.contains(session)));
        self.fresh(|fresh| *fresh = never_started(now));
    }

    fn fresh(&self, change: impl FnOnce(&mut BTreeSet<i64>)) {
        let mut fresh = lock(&self.fresh);
        change(&mut fresh);
        self.shown.set_never_started(fresh.iter().copied());
    }

    fn alive(&self, change: impl FnOnce(&mut BTreeSet<i64>)) {
        let mut alive = lock(&self.alive);
        change(&mut alive);
        self.shown.set_running(alive.iter().copied());
    }

    /// Whether the program of this session runs in a terminal.
    pub fn runs(&self, session: i64) -> bool {
        lock(&self.alive).contains(&session)
    }

    #[cfg(test)]
    fn expect(&self, session: i64, conversation: Option<&str>, version: Numbers) -> Vec<OsString> {
        self.expect_with(session, conversation, version, false)
    }

    /// Before a start of Claude Code: what its command line gets so that it is heard. From
    /// here on the mark says nothing of what was before. With `limits` it also tells how much of
    /// the limits of its account is used.
    pub fn expect_with(
        &self,
        session: i64,
        conversation: Option<&str>,
        version: Numbers,
        limits: bool,
    ) -> Vec<OsString> {
        let mut running = lock(&self.running);
        let hearing = self.claude.as_ref().ok().and_then(|listener| {
            if let Some(Some(earlier)) = running.remove(&session) {
                listener.forget(&earlier);
            }
            listener.expect_with(conversation, version, limits).ok()
        });
        self.nothing_known(session);
        let (ticket, arguments) = hearing.map(|h| (h.ticket, h.arguments)).unzip();
        running.insert(session, ticket);
        arguments.unwrap_or_default()
    }

    /// What the status lines of the sessions tell, for [`limits::hear`](crate::limits::hear). Once.
    pub fn limits(&self) -> Option<Receiver<desk_claude_state::Used>> {
        self.claude.as_ref().ok()?.limits()
    }

    /// The files that a session in a terminal wrote since then, as Claude Code named them. Nothing of
    /// any other program.
    pub fn wrote(&self, session: i64, since: SystemTime) -> Vec<PathBuf> {
        let running = lock(&self.running);
        let ticket = running.get(&session).and_then(Option::as_ref);
        let heard = self.claude.as_ref().ok().zip(ticket);
        heard.map_or_else(Vec::new, |(listener, ticket)| listener.wrote(ticket, since))
    }

    /// The session whose last start of Claude Code this is.
    pub fn session_of(&self, ticket: &Ticket) -> Option<i64> {
        let running = lock(&self.running);
        let mut all = running.iter();
        all.find_map(|(id, one)| (one.as_ref() == Some(ticket)).then_some(*id))
    }

    /// Before a start: it says nothing yet, and of some programs it never will.
    pub fn nothing_known(&self, session: i64) {
        self.fresh(|fresh| _ = fresh.remove(&session));
        self.shown.claude(session, &nothing_said());
        self.alive(|alive| _ = alive.insert(session));
    }

    /// The process is gone, with this code: the terminal has said so, not Claude Code. One that
    /// fell is told here as a failure, because its library knows only that it is over.
    pub fn ended(&self, session: i64, code: Option<u32>) {
        self.alive(|alive| _ = alive.remove(&session));
        let mut running = lock(&self.running);
        let Some(ticket) = running.get(&session) else {
            return;
        };
        let heard = self.claude.as_ref().ok().zip(ticket.as_ref());
        let said = heard.and_then(|(listener, ticket)| listener.standing(ticket));
        if !fell(code, &said.map(|s| s.state).unwrap_or_default()) {
            if let Some((listener, ticket)) = heard {
                listener.ended(ticket);
            }
            return;
        }
        if let Some((listener, ticket)) = heard {
            listener.forget(ticket);
        }
        // What it said a moment ago and is still on its way does not come after this.
        running.remove(&session);
        let why = PROCESS_ENDED.into();
        self.shown.claude(session, &now_is(Doing::Failed { why }));
    }

    /// The version of Claude Code, asked once for each file of it. Zeros when it does not
    /// say: it is then asked for no event that an older version would warn about.
    pub fn version(&self, desk: &Desk, installed: &Installed) -> Numbers {
        let file = installed.first_arguments.last().map(PathBuf::from);
        let file = file.unwrap_or_else(|| installed.program.clone());
        let about = fs::metadata(&file).ok();
        let stamp = (
            file,
            about.as_ref().and_then(|a| a.modified().ok()),
            about.map_or(0, |a| a.len()),
        );
        // Held while it is asked: a start that comes meanwhile waits for the same answer.
        let mut known = lock(&self.version);
        if let Some((of, version)) = &*known
            && *of == stamp
        {
            return *version;
        }
        let asked = installed.ask_version(&desk.launcher.store, std::env::vars_os());
        let Ok(Version(a, b, c)) = asked.map(|a| a.version) else {
            return (0, 0, 0);
        };
        *known = Some((stamp, (a, b, c)));
        (a, b, c)
    }

    /// The answer of the check of the account, also when all is right: it ends a hold.
    pub fn account(&self, session: i64, answer: &desk_accounts::Answer) {
        self.look_again();
        self.shown.account(session, answer);
    }

    /// How a conversation with Codex stands, and why its last turn failed. `None` when its place
    /// was closed.
    pub fn codex(
        &self,
        session: i64,
        now: Option<&codex::Standing>,
        why: Option<&str>,
        asks: Option<String>,
    ) {
        self.look_again();
        self.shown.codex(session, &conversation(now, why));
        if now.is_some_and(|now| now.waiting > 0) {
            // In memory only, and on the page: see the bridge.
            self.shown.set_question(session, asks);
        }
    }

    /// How a conversation with Claude Code stands, in the words of its terminal, and what the
    /// first request that waits is about.
    pub fn claude_talk(&self, session: i64, state: Doing, asks: Option<String>) {
        self.look_again();
        let waits = matches!(state, Doing::Waits { .. });
        self.shown.claude(session, &now_is(state));
        if waits {
            // In memory only, and on the page: see the bridge.
            self.shown.set_question(session, asks);
        }
    }

    /// What can be answered on the row of the session: see `answer.rs`. After [`Picture::codex`] or
    /// [`Picture::claude_talk`], with the question of the same moment.
    pub fn to_answer(&self, session: i64, answer: Option<serde_json::Value>) {
        self.shown.set_answer(session, answer);
    }

    pub fn numbers(&self, now: Option<Diagnostic>) {
        self.shown.set_diagnostic(now);
    }

    fn in_front(&self, change: impl FnOnce(&mut Front)) {
        let mut front = lock(&self.front);
        change(&mut front);
        let now = front.session.filter(|_| front.keyboard);
        if front.told != now {
            front.told = now;
            self.shown.set_front(now);
        }
    }

    /// Whether the user has the window before the eyes now. Asked at each change of the window,
    /// and again before each event: the changes come one by one, and another program can have
    /// the keyboard for a moment between them.
    pub fn look_again(&self) {
        let window = self.window.load(Ordering::Acquire);
        if window == 0 {
            return;
        }
        // SAFETY: they only answer, also about a window that is gone. A minimized window counts
        // as visible, and stays the one in front when there is no other to take its place.
        let keyboard = unsafe {
            GetForegroundWindow() as isize == window
                && IsWindowVisible(window as _) != 0
                && IsIconic(window as _) == 0
        };
        self.in_front(|front| front.keyboard = keyboard);
    }

    /// Whether the user has the window before the eyes now, whatever it shows.
    pub fn is_before_the_eyes(&self) -> bool {
        self.look_again();
        lock(&self.front).keyboard
    }

    /// Before the window ends the programs of its sessions. Nothing is heard after it. Answers
    /// whether this was the first to say so.
    pub fn close(&self) -> bool {
        self.shown.close();
        !self.over.swap(true, Ordering::AcqRel)
    }

    #[cfg(test)]
    pub fn for_tests(root: &Path) -> Self {
        let outlet = Outlet::Paper(Paper::new(root));
        Self::new(outlet, root, root).0
    }
}

/// Whether Claude Code ended in the middle of its work: with a code that says so, or while it
/// worked or waited and said no goodbye. What the user ends is no failure: the process or the
/// window from here, the program with Ctrl+C or with its own way out.
fn fell(code: Option<u32>, said: &Doing) -> bool {
    match (code, said) {
        (Some(ENDED_BY_DESK | INTERRUPTED), _) => false,
        (_, Doing::Ended { why: Some(why) })
            if ["prompt_input_exit", "logout"].contains(&&**why) =>
        {
            false
        }
        (Some(0) | None, _) => matches!(said, Doing::Works | Doing::Waits { .. }),
        (Some(_), _) => true,
    }
}

/// The number of those who wait and never what they ask: other people see the taskbar too. The
/// number comes first, because Windows cuts the end.
fn title(waiting: usize) -> String {
    match waiting {
        0 => TITLE.into(),
        n => say!("Чакат те: {n} · {TITLE}", "Need you: {n} · {TITLE}"),
    }
}

/// Counts in all projects those who wait for the user, from the pieces that a page gets. Answers
/// when there is another number.
#[derive(Default)]
struct Waiting {
    projects: BTreeMap<i64, usize>,
    told: usize,
}

impl Waiting {
    fn hear(&mut self, word: &Word) -> Option<usize> {
        let Word::Picture(now) = word else {
            return None;
        };
        if now.whole {
            self.projects.clear();
        }
        for project in &now.projects_gone {
            self.projects.remove(project);
        }
        let waits = now.projects.iter().map(|p| (p.project, p.waits));
        self.projects.extend(waits);
        let all = self.projects.values().sum();
        (std::mem::replace(&mut self.told, all) != all).then_some(all)
    }
}

fn nothing_said() -> Standing {
    now_is(Doing::NotKnown)
}

fn now_is(state: Doing) -> Standing {
    Standing {
        state,
        since: SystemTime::now(),
        heard: None,
        conversation: None,
        folder: None,
        model: None,
    }
}

fn told(now: &Arrangement) -> (Names, Vec<Session>) {
    let names = Names {
        projects: now
            .projects
            .iter()
            .map(|p| (p.id, p.name.clone()))
            .collect(),
        accounts: BTreeMap::new(),
    };
    let sessions = now.projects.iter().flat_map(|project| {
        let open = project.sessions.sessions.iter().filter(|s| !s.closed);
        open.map(|s| Session {
            number: s.id,
            project: project.id,
            account: s.profile.clone(),
            name: Some(s.name.clone()),
        })
    });
    (names, sessions.collect())
}

fn never_started(now: &Arrangement) -> BTreeSet<i64> {
    let all = now.projects.iter().flat_map(|p| &p.sessions.sessions);
    all.filter(|s| s.conversation == Kept::None)
        .map(|s| s.id)
        .collect()
}

/// Whole or not at all, also at a sudden end.
fn write_down(file: &Path, memory: &Memory) -> std::io::Result<()> {
    let new = file.with_extension("new");
    fs::write(&new, serde_json::to_vec(memory)?)?;
    fs::rename(new, file)
}

/// From the words of the Codex panel to those of the overview panel: they do not know of
/// each other.
fn conversation(now: Option<&codex::Standing>, why: Option<&str>) -> Conversation {
    let Some(now) = now else {
        return Conversation {
            server: Server::Ended { asked: true },
            turn: None,
            waiting: 0,
            last: None,
            why: None,
        };
    };
    Conversation {
        server: match now.server {
            codex::Server::Starting => Server::Starting,
            codex::Server::Alive => Server::Alive,
            codex::Server::Failed => Server::Failed,
            codex::Server::Ended { asked, .. } => Server::Ended { asked },
        },
        turn: now.turn.map(|turn| match turn {
            codex::Turn::Asked => Turn::Asked,
            codex::Turn::Works => Turn::Works,
            codex::Turn::Stops => Turn::Stops,
        }),
        waiting: now.waiting,
        last: now.last.map(|last| match last {
            codex::LastTurn::Done => LastTurn::Done,
            codex::LastTurn::Interrupted => LastTurn::Interrupted,
            codex::LastTurn::Failed => LastTurn::Failed,
            codex::LastTurn::Lost => LastTurn::Lost,
        }),
        why: why.map(String::from),
    }
}

/// Every change that Claude Code tells, one after another, until the listener is gone.
pub fn hear(app: &AppHandle, desk: &Desk, changes: Receiver<Change>) {
    for change in changes {
        let session = {
            // Held so that a start cannot come between: its session begins anew.
            let running = lock(&desk.picture.running);
            let found = running
                .iter()
                .find(|(_, t)| t.as_ref() == Some(&change.ticket));
            let Some((&session, _)) = found else { continue };
            desk.picture.look_again();
            desk.picture.shown.claude(session, &change.standing);
            desk.tasks.claude(session, &change.standing.state);
            if desk.tasks.rests(session).is_err() {
                desk.loads.works(&format!("session-{session}"));
            }
            session
        };
        if matches!(&change.standing.state, Doing::Over { how: End::Done, .. }) {
            desk.other_models.answered(desk, session);
            if let Some(model) = &change.standing.model
                && desk.other_models.answers(session, model)
            {
                tell_page(app, "desk-answers", session);
            }
        }
        let Some(number) = &change.standing.conversation else {
            continue;
        };
        // From here on it is as any other: it goes on under the eyes of the person.
        let data = &desk.launcher.store.root;
        if desk_parcel::came(data, number) == Some(false) {
            let _ = desk_parcel::came_and_started(data, number);
        }
        let news = desk
            .database()
            .and_then(|projects| projects.conversation_is(session, number));
        if let Ok(Some(project)) = news {
            tell_page(app, "desk-sessions", project);
        }
    }
}

/// The page asks for the sessions of this project, or who answers in this session, when it hears this.
fn tell_page(app: &AppHandle, what: &str, number: i64) {
    if let Some(window) = app.get_webview_window("main") {
        let said = format!("new CustomEvent('{what}',{{detail:{number}}})");
        let _ = window.eval(format!("window.dispatchEvent({said})"));
    }
}

/// The version of Claude Code takes a moment to ask, so it is asked while the check of the
/// account goes on, and the start finds it ready.
pub fn ask_version_early(desk: &Arc<Desk>) {
    let desk = Arc::clone(desk);
    std::thread::spawn(move || {
        if let Ok(installed) = find(Client::ClaudeCode, &path())
            && desk.picture.deaf().is_none()
        {
            desk.picture.version(&desk, &installed);
        }
    });
}

pub fn watch(window: &WebviewWindow) {
    let desk = Arc::clone(&window.state::<Arc<Desk>>());
    if let Ok(own) = window.hwnd() {
        desk.picture.window.store(own.0 as isize, Ordering::Release);
    }
    let (titled, waiting) = (window.clone(), Mutex::new(Waiting::default()));
    desk.picture.shown.watch("title", move |word| {
        let news = lock(&waiting).hear(&word);
        news.is_none_or(|n| titled.set_title(&title(n)).is_ok())
    });
    window.on_window_event(move |event| match event {
        WindowEvent::Focused(_) | WindowEvent::Resized(_) => desk.picture.look_again(),
        // For an end that did not go through `closing::last_words`.
        WindowEvent::Destroyed => {
            let late = desk.picture.close();
            desk.days.close();
            desk.tasks.close();
            if late && desk.trial {
                // The programs may have ended before it: a trial must see that.
                let _ = fs::write(desk.launcher.store.root.join(TOLD_LATE), "");
            }
        }
        _ => {}
    });
}

/// The session that the page shows, or nothing when it shows something else. On the main
/// thread, as the next one: two that come one after another must not change places.
#[tauri::command]
pub fn say_front(desk: State<'_, Arc<Desk>>, session: Option<i64>) {
    desk.picture.in_front(|front| front.session = session);
    desk.picture.look_again();
}

/// The terminal of this session says that its program has ended, and with which code, if it knows.
#[tauri::command]
pub fn session_ended(desk: State<'_, Arc<Desk>>, id: i64, code: Option<u32>) {
    desk.picture.ended(id, code);
    desk.tasks.ended(id);
}

/// How many processes live, for the diagnostic view while it is open.
#[tauri::command(async)]
pub fn say_processes(desk: State<'_, Arc<Desk>>, living: Option<usize>) {
    desk.picture
        .numbers(living.map(|processes| desk.tasks.numbers(processes)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts;
    use crate::tasks::Work;
    use desk_core::launch::Launcher;
    use desk_core::profile::four_logins;
    use desk_core::projects::Projects;
    use desk_core::start::Way;
    use desk_core::store::Store;
    use desk_overview_bridge::Update;
    use std::time::Duration;

    const ID: &str = "0199f3a2-7c11-7d02-9b1e-5a3c2f7e8d10";

    struct Place {
        _all: tempfile::TempDir,
        root: PathBuf,
        project: i64,
        sessions: Vec<i64>,
    }

    /// One project with two sessions of Claude Code. Nothing is started.
    fn place() -> Place {
        let all = tempfile::tempdir().unwrap();
        let [root, project] = ["data", "Магазин"].map(|n| all.path().join(n));
        for folder in [&root, &project] {
            fs::create_dir(folder).unwrap();
        }
        fs::write(root.join("claude.exe"), "never run").unwrap();
        fs::write(root.join(HELPER), "never run").unwrap();
        Store { root: root.clone() }
            .prepare(&four_logins())
            .unwrap();
        let mut projects = Projects::open(&root).unwrap();
        let id = projects.add(&project).unwrap();
        let claude = find(Client::ClaudeCode, root.as_os_str()).unwrap();
        for _ in 0..2 {
            let made = projects.add_session(id, "claude-work", Way::Terminal, &claude);
            made.unwrap();
        }
        let sessions = projects.sessions(id).unwrap().sessions;
        Place {
            _all: all,
            root,
            project: id,
            sessions: sessions.iter().map(|s| s.id).collect(),
        }
    }

    impl Place {
        fn open(&self) -> Desk {
            let projects = Projects::open(&self.root).unwrap();
            let known = projects.arrangement().unwrap();
            let outlet = Outlet::Paper(Paper::new(&self.root));
            let names = BTreeMap::new();
            let (picture, _) = Picture::new(outlet, &self.root, &self.root);
            let tasks = Work::open(&self.root, picture.shown());
            tasks.renew(&known, &names);
            picture.begin(&self.root, Some(&known), names, &tasks.all());
            Desk {
                own_opencode: Default::default(),
                projects: Ok(Mutex::new(projects)),
                launcher: Launcher {
                    store: Store {
                        root: self.root.clone(),
                    },
                    programs: self.root.clone(),
                },
                trial: true,
                accounts: accounts::Accounts::default(),
                look: crate::look::Now::default(),
                keeps: crate::kept::Keeps::new(true),
                changes: crate::ChangesDesk::new(crate::Git::here()),
                limits: Default::default(),
                quiet: Default::default(),
                loads: Default::default(),
                secret_uses: Default::default(),
                went: Default::default(),
                other_models: Default::default(),
                model_places: Default::default(),
                versions: Default::default(),
                picture,
                tasks,
                tables: crate::tables::Tables::open(&self.root),
                ideas: desk_ideas::Ideas::new(&self.root),
                boards: crate::board::Boards::new(&self.root),
                harness: desk_harness::Offers::new(&self.root),
                days: crate::day::Days::new(&self.root),
                project_versions: crate::versions::Work::new(&self.root, &self.root),
            }
        }

        fn notices(&self) -> Vec<String> {
            let text = fs::read_to_string(self.root.join("notices.txt")).unwrap_or_default();
            text.lines().map(Into::into).collect()
        }
    }

    /// The whole picture, as a page gets it that comes now.
    fn whole(picture: &Picture) -> Update {
        let (to, from) = std::sync::mpsc::channel();
        picture
            .shown
            .watch("test", move |word| to.send(word).is_ok());
        match from.recv_timeout(Duration::from_secs(5)).unwrap() {
            Word::Picture(update) => update,
            Word::Go(_) => panic!("nothing was pressed"),
        }
    }

    /// The page and the notices are served by threads of their own, so each is waited for.
    fn comes<T: PartialEq + std::fmt::Debug>(now: impl Fn() -> T, expected: &T) {
        for _ in 0..200 {
            if now() == *expected {
                return;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        assert_eq!(now(), *expected);
    }

    fn says(picture: &Picture, session: i64, words: &str) {
        let mark = || {
            let mut all = whole(picture).marks.into_iter();
            all.find(|m| m.session == session).map(|m| m.words)
        };
        comes(mark, &Some(words.into()));
    }

    fn standing(state: Doing) -> Standing {
        Standing {
            state,
            ..nothing_said()
        }
    }

    #[test]
    fn a_start_says_nothing_and_an_end_by_the_window_is_no_error() {
        let p = place();
        let desk = p.open();
        let session = p.sessions[0];
        says(&desk.picture, session, "Не е пускана");
        assert!(
            !desk
                .picture
                .expect(session, Some(ID), (2, 1, 280))
                .is_empty()
        );
        says(&desk.picture, session, "Още не се знае");
        desk.picture.shown.claude(session, &standing(Doing::Works));
        says(&desk.picture, session, "Работи");
        // Started again: what it did before says nothing of the new one.
        desk.picture.expect(session, Some(ID), (2, 1, 280));
        says(&desk.picture, session, "Още не се знае");
        assert_eq!(lock(&desk.picture.running).len(), 1);
        desk.picture.close();
        assert_eq!(p.notices(), ["clear", "clear"]);
    }

    #[test]
    fn a_conversation_that_is_over_says_whether_its_program_runs() {
        let p = place();
        let desk = p.open();
        let [one, other] = p.sessions[..] else {
            panic!("two sessions")
        };
        let over = || standing(Doing::Ended { why: None });
        for session in [one, other] {
            desk.picture.expect(session, Some(ID), (2, 1, 280));
            desk.picture.shown.claude(session, &over());
        }
        let runs = "Приключила, програмата още работи";
        says(&desk.picture, one, runs);
        desk.picture.ended(one, Some(0));
        says(&desk.picture, one, "Приключила");
        says(&desk.picture, other, runs);
        // Closed while its program ran, and opened again without one.
        desk.change(|projects| projects.close_session(other))
            .unwrap();
        assert!(lock(&desk.picture.alive).is_empty());
    }

    #[test]
    fn only_an_end_in_the_middle_of_the_work_is_a_failure() {
        let waits = || Doing::Waits {
            what: desk_claude_state::For::Plan,
            more: 0,
        };
        let over = || Doing::Over {
            how: desk_claude_state::End::Done,
            background: 0,
        };
        let bye = |why: &str| Doing::Ended {
            why: Some(why.into()),
        };
        // It fell, or somebody else ended it.
        for (code, said) in [
            (Some(1), Doing::Works),
            (Some(1), Doing::NotKnown),
            (Some(1), over()),
            (Some(1), bye("other")),
            (Some(0), Doing::Works),
            (Some(0), waits()),
            (None, Doing::Works),
            (Some(0xC000_0005), Doing::Ready),
        ] {
            assert!(fell(code, &said), "{code:?} {said:?}");
        }
        for (code, said) in [
            (Some(0), Doing::NotKnown),
            (Some(0), Doing::Ready),
            (Some(0), over()),
            (Some(0), bye("prompt_input_exit")),
            (None, Doing::NotKnown),
            // The user: "Спри процеса" or a closing, Ctrl+C, and the way out of the program.
            (Some(ENDED_BY_DESK), Doing::Works),
            (Some(ENDED_BY_DESK), waits()),
            (Some(INTERRUPTED), Doing::Works),
            (Some(130), bye("prompt_input_exit")),
            (Some(1), bye("logout")),
        ] {
            assert!(!fell(code, &said), "{code:?} {said:?}");
        }
    }

    #[test]
    fn a_program_that_fell_is_a_failure_until_the_next_start() {
        let p = place();
        let desk = p.open();
        let [fell, stopped] = p.sessions[..] else {
            panic!("two sessions")
        };
        for session in [fell, stopped] {
            desk.picture.expect(session, Some(ID), (2, 1, 280));
        }
        desk.picture.ended(fell, Some(1));
        desk.picture.ended(stopped, Some(ENDED_BY_DESK));
        let of = |session| {
            let mut all = whole(&desk.picture).marks.into_iter();
            all.find(|m| m.session == session).map(|m| m.class)
        };
        comes(|| of(fell), &Some(desk_overview::Class::Failed));
        assert_ne!(of(stopped), Some(desk_overview::Class::Failed));
        let failed = |project: &Desk| {
            let rows = whole(&project.picture).rows;
            let failed = rows
                .iter()
                .filter(|r| r.group == desk_overview::Group::Failed);
            failed.map(|r| r.place.session).collect::<Vec<_>>()
        };
        assert_eq!(failed(&desk), [fell]);
        // The page says it again when the tab is closed.
        desk.picture.ended(fell, Some(ENDED_BY_DESK));
        assert_eq!(failed(&desk), [fell]);
        desk.picture.expect(fell, Some(ID), (2, 1, 280));
        says(&desk.picture, fell, "Още не се знае");
        assert_eq!(failed(&desk), [0; 0]);
    }

    /// What it asks is on the page and in no title. One that works is not counted.
    #[test]
    fn the_title_has_the_number_of_those_who_wait_and_no_word_of_theirs() {
        let p = place();
        let desk = p.open();
        let [one, other] = p.sessions[..] else {
            panic!("two sessions")
        };
        let titles = Arc::new(Mutex::new(vec![]));
        let (to, waiting) = (Arc::clone(&titles), Mutex::new(Waiting::default()));
        desk.picture.shown.watch("title", move |word| {
            let news = lock(&waiting).hear(&word);
            lock(&to).extend(news.map(title));
            true
        });
        let asks = |session, waiting| {
            let now = codex::Standing {
                place: format!("session-{session}"),
                waiting,
                server: codex::Server::Alive,
                turn: Some(codex::Turn::Works),
                conversation: None,
                last: None,
                approves: Default::default(),
            };
            let question = Some("Да изтрия ли папката".to_string());
            desk.picture.codex(session, Some(&now), None, question);
        };
        let mut all: Vec<String> = vec![];
        let steps = [
            (one, 2, concat!("Чакат те: 1 · ", desk_words::name!())),
            (other, 1, concat!("Чакат те: 2 · ", desk_words::name!())),
            (one, 0, concat!("Чакат те: 1 · ", desk_words::name!())),
            (other, 0, TITLE),
        ];
        for (session, waits, now) in steps {
            asks(session, waits);
            all.push(now.into());
            comes(|| lock(&titles).clone(), &all);
        }
        assert_eq!(title(0), TITLE);
    }

    /// A program that tells nothing is started: nobody else takes "never" away from it. After
    /// a restart the database says it.
    #[test]
    fn only_what_nobody_has_started_says_so() {
        let p = place();
        let [started, other] = p.sessions[..] else {
            panic!("two sessions")
        };
        let desk = p.open();
        desk.projects().unwrap().started(started, None).unwrap();
        desk.picture.nothing_known(started);
        says(&desk.picture, started, "Още не се знае");
        says(&desk.picture, other, "Не е пускана");
        desk.change(|projects| projects.rename_session(other, "Каталог"))
            .unwrap();
        says(&desk.picture, started, "Още не се знае");
        says(&desk.picture, other, "Не е пускана");
        desk.picture.close();
        drop(desk);
        let desk = p.open();
        says(&desk.picture, started, "Още не се знае");
        says(&desk.picture, other, "Не е пускана");
    }

    #[test]
    fn a_session_that_is_closed_or_removed_is_no_longer_expected() {
        let p = place();
        let desk = p.open();
        for session in &p.sessions {
            desk.picture.expect(*session, None, (0, 0, 0));
        }
        desk.change(|projects| projects.close_session(p.sessions[0]))
            .unwrap();
        let left: Vec<i64> = lock(&desk.picture.running).keys().copied().collect();
        assert_eq!(left, p.sessions[1..]);
        comes(
            || whole(&desk.picture).marks.len(),
            &1, // that of the other one
        );
        desk.change(|projects| projects.remove(p.project)).unwrap();
        assert!(lock(&desk.picture.running).is_empty());
    }

    #[test]
    fn the_names_in_the_picture_are_those_after_the_change() {
        let p = place();
        let desk = p.open();
        let session = p.sessions[0];
        desk.change(|projects| projects.rename_session(session, "Каталог"))
            .unwrap();
        desk.picture.shown.claude(session, &standing(Doing::Works));
        says(&desk.picture, session, "Работи");
        let rows = whole(&desk.picture).rows;
        assert_eq!(rows[0].session_name.as_deref(), Some("Каталог"));
        assert_eq!(rows[0].project_name.as_deref(), Some("Магазин"));
        assert_eq!(rows[0].account_name.as_deref(), Some("Claude · Служебен"));
    }

    /// What is kept has no name and no text, and a new window counts nothing of it.
    #[test]
    fn a_new_window_shows_what_was_and_counts_nothing() {
        let p = place();
        let [works, failed] = p.sessions[..] else {
            panic!("two sessions")
        };
        let desk = p.open();
        desk.picture.shown.claude(works, &standing(Doing::Works));
        let why = "rate_limit".to_string();
        desk.picture
            .shown
            .claude(failed, &standing(Doing::Failed { why }));
        says(&desk.picture, works, "Работи");
        says(&desk.picture, failed, "Грешка: лимитът е достигнат");
        assert_eq!(whole(&desk.picture).projects[0].works, 1);
        desk.picture.shown.set_notices(false);
        desk.picture.close();
        drop(desk);
        let kept = fs::read_to_string(p.root.join(MEMORY)).unwrap();
        for text in ["Магазин", "Сесия", "claude-work", "rate_limit"] {
            assert!(!kept.contains(text), "{text} in {kept}");
        }

        let desk = p.open();
        let was = "Още не се знае. Преди затварянето работеше";
        says(&desk.picture, works, was);
        says(&desk.picture, failed, "Грешка (отпреди)");
        let now = whole(&desk.picture);
        assert!(
            now.projects
                .iter()
                .all(|p| (p.works, p.waits, p.colour.is_none()) == (0, 0, true))
        );
        assert_eq!(now.notices.map(|n| n.on), Some(false), "the switch is kept");
    }

    #[test]
    fn a_file_of_marks_that_cannot_be_read_is_no_reason_not_to_open() {
        let p = place();
        fs::write(p.root.join(MEMORY), "{\"sessions\":").unwrap();
        says(&p.open().picture, p.sessions[0], "Не е пускана");
    }

    #[test]
    fn marks_of_data_that_cannot_be_opened_stay_as_they_are() {
        let p = place();
        let desk = p.open();
        let why = "rate_limit".to_string();
        let failed = standing(Doing::Failed { why });
        desk.picture.shown.claude(p.sessions[0], &failed);
        desk.picture.close();
        drop(desk);
        let kept = fs::read_to_string(p.root.join(MEMORY)).unwrap();

        let outlet = Outlet::Paper(Paper::new(&p.root));
        let (picture, _) = Picture::new(outlet, &p.root, &p.root);
        picture.begin(&p.root, None, BTreeMap::new(), &[]);
        picture.shown.set_notices(false);
        picture.close();
        drop(picture);
        assert_eq!(fs::read_to_string(p.root.join(MEMORY)).unwrap(), kept);
        says(&p.open().picture, p.sessions[0], "Грешка (отпреди)");
    }

    #[test]
    fn only_what_the_user_sees_gets_no_notice() {
        let p = place();
        let [one, other] = p.sessions[..] else {
            panic!("two sessions")
        };
        let desk = p.open();
        let picture = &desk.picture;
        let fail = |session| {
            let why = "server_error".to_string();
            picture.shown.claude(session, &standing(Doing::Works));
            let failed = Doing::Failed { why };
            picture.shown.claude(session, &standing(failed));
        };
        picture.in_front(|f| (f.session, f.keyboard) = (Some(one), true));
        fail(one);
        fail(other);
        // One after another by one thread: a notice for the first would stand before this one.
        let mut told = vec![
            "clear".to_string(),
            format!("show {other} Магазин / Сесия 2: Грешка"),
        ];
        comes(|| p.notices(), &told);
        // The same session on the page, and the window without the keyboard.
        picture.in_front(|f| f.keyboard = false);
        fail(one);
        told.push(format!("show {one} Магазин / Сесия 1: Грешка"));
        comes(|| p.notices(), &told);
        // It comes back before the eyes: the notice has nothing more to say.
        picture.in_front(|f| f.keyboard = true);
        told.push(format!("back {one}"));
        comes(|| p.notices(), &told);
    }

    #[test]
    fn a_conversation_that_was_closed_is_not_an_error() {
        let p = place();
        let desk = p.open();
        let session = p.sessions[0];
        let mut now = codex::Standing {
            place: format!("session-{session}"),
            waiting: 2,
            server: codex::Server::Alive,
            turn: Some(codex::Turn::Works),
            conversation: None,
            last: None,
            approves: Default::default(),
        };
        let asks = Some("npm test".to_string());
        desk.picture.codex(session, Some(&now), None, asks);
        says(&desk.picture, session, "Чака те: искане от Codex (и още 1)");
        // It is told after the words, by the same thread.
        let question = || whole(&desk.picture).rows[0].question.clone();
        comes(question, &Some("npm test".to_string()));
        now.waiting = 0;
        desk.picture.codex(session, Some(&now), None, None);
        says(&desk.picture, session, "Работи");
        assert_eq!(whole(&desk.picture).rows[0].question, None);
        desk.picture.codex(session, None, None, None);
        says(&desk.picture, session, "Приключила");
        let kept = fs::read_to_string(p.root.join(MEMORY)).unwrap_or_default();
        let told = p.notices().join("\n");
        assert!(!format!("{kept}{told}").contains("npm test"));
    }

    /// In the words of its terminal, and never in those of Codex.
    #[test]
    fn a_conversation_with_claude_code_says_what_waits_and_what_it_asks() {
        let p = place();
        let desk = p.open();
        let session = p.sessions[0];
        let waits = |tool: &str, more| Doing::Waits {
            what: desk_claude_state::For::Permission {
                tool: Some(tool.into()),
            },
            more,
        };
        let asks = Some("npm test".to_string());
        desk.picture.claude_talk(session, waits("Bash", 1), asks);
        says(
            &desk.picture,
            session,
            "Чака те: разрешение за Bash (и още 1)",
        );
        let question = || whole(&desk.picture).rows[0].question.clone();
        comes(question, &Some("npm test".to_string()));
        desk.picture.claude_talk(session, Doing::Works, None);
        says(&desk.picture, session, "Работи");
        // The question of before is not the one of the next request.
        desk.picture.claude_talk(session, waits("Write", 0), None);
        says(&desk.picture, session, "Чака те: разрешение за Write");
        assert_eq!(whole(&desk.picture).rows[0].question, None);
        let why = PROCESS_ENDED.into();
        desk.picture
            .claude_talk(session, Doing::Failed { why }, None);
        says(
            &desk.picture,
            session,
            "Грешка: Claude Code спря неочаквано",
        );
        desk.picture
            .claude_talk(session, Doing::Ended { why: None }, None);
        says(&desk.picture, session, "Приключила");
        let kept = fs::read_to_string(p.root.join(MEMORY)).unwrap_or_default();
        let told = p.notices().join("\n");
        assert!(!format!("{kept}{told}").contains("npm test"));
    }
}
