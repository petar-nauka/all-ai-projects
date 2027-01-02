//! The part of the window. It hears the sessions, asks the user, starts the commands and ends them.
use crate::alone;
use crate::client;
use crate::command::{self, Command, stem};
use crate::line;
use crate::question::{self, Answer, News, Question, Use};
use crate::record::{Allowed, How, Record, Wanted, What, Written};
use crate::refusal::Refusal;
use crate::replace::{Cleaner, Forms, is_long_enough, wipe};
use crate::told::beside;
use crate::win::{self, Event, Job, Pipe, Process, Started, Way};
use crate::wire::{Asks, Kind, LONGEST_REQUEST, Request, VARIABLE, part};
use desk_helper::Ledger;
use desk_secrets::{Entry, Guarded, Hidden, Project, SecretError, State as Lock, Store};
use desk_words::say;
use std::borrow::Borrow;
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::hash::RandomState;
use std::io;
use std::os::windows::io::{AsHandle, BorrowedHandle};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

mod address;
mod helper;
mod names;
mod server;
mod starts;
pub use helper::{
    Choices, HelperGone, HelperNews, HelperQuestion, HelperSetup, HelperUse, HelperYes, Look,
    NoHelp, Own, OwnAnswer, OwnTask,
};
pub use server::{ForClaude, ForCodex, McpKept, RunningServer, StartMark};
pub use starts::{BeforeStart, KeySaid, Starting};

/// How long a question waits for him.
pub const PATIENCE: Duration = Duration::from_secs(10 * 60);
/// So much output is given to a session. The rest is counted.
pub const LARGEST_OUTPUT: u64 = 8 * 1024 * 1024;
/// So many requests of one session may wait behind the one he is asked about.
const WAITING: usize = 3;
/// So many questions in a row without a "yes" close a session.
const IN_A_ROW: u8 = 3;
/// So many programs can speak at once, for all sessions together.
const AT_ONCE: u32 = 250;
/// How often a request that waits looks whether its asker is still there.
const TICK: Duration = Duration::from_millis(100);
/// For the last words of what a command started, after the command itself has ended.
const LAST_OUTPUT: Duration = Duration::from_secs(2);
/// For one request to arrive, and for one asker to read the end.
const SOON: Duration = Duration::from_secs(5);

/// What the library cannot do itself. It calls from threads of its own, and never while it holds
/// something of its own. Neither call may wait for the user.
pub trait Window: Send + Sync {
    /// Shows the question. The answer comes through `Uses::answer`.
    fn ask(&self, question: Question);
    fn tell(&self, news: News);
    /// All that has to do with a helper, its question too. As facts: the page has the words.
    fn helper(&self, news: HelperNews);
}

/// The job in which Windows holds a session and all that it started.
pub trait Group: Send + Sync {
    /// Whether this process is in it, by `IsProcessInJob`. When Windows gives no answer: no.
    fn holds(&self, process: BorrowedHandle<'_>) -> bool;
}

pub struct Setup {
    pub store: Store,
    /// The data folder, for `secret-uses.jsonl`.
    pub folder: PathBuf,
    /// The clean list of the window (`environment::clean`), asked anew for each command. Without
    /// the folder of an account and without the word of a session.
    pub variables: Box<dyn Fn() -> Vec<(OsString, OsString)> + Send + Sync>,
    /// `PATIENCE`; less in a test.
    pub patience: Duration,
    pub helpers: HelperSetup,
    /// The MCP server with this number and the mark of his "yes", as they are now. Asked anew for each start. The
    /// error: the list cannot be read.
    pub servers: Box<dyn Fn(i64) -> io::Result<Option<McpKept>> + Send + Sync>,
    /// Our own `desk-mcp.exe`. No other program gets a server.
    pub client: PathBuf,
}

/// Known to one session only. It goes into the variables with which the session is started.
#[derive(Clone, PartialEq, Eq)]
pub struct Word {
    pipe: Arc<str>,
    word: String,
}

impl Word {
    /// The name of the variable and its content.
    pub fn variable(&self) -> (&'static str, String) {
        (VARIABLE, format!("{} {}", self.pipe, self.word))
    }
}

pub struct Session {
    /// The window's own name for it, for example the number of the tab.
    pub id: String,
    /// What the user reads.
    pub name: String,
    pub project: Project,
    pub project_name: String,
    /// A full path, with no `\\?\` before it.
    pub folder: PathBuf,
    /// The number of the process that the window started.
    pub first: u32,
    pub group: Arc<dyn Group>,
    /// Whether it may give a task to a model at all. What is chosen for its project comes after that.
    pub helpers: bool,
    /// Its model is of another company and may not read a `.env`: it may ask for the names in it.
    pub names: bool,
    /// It is of Codex, and gets the servers that are ticked for it; any other gets those for Claude Code.
    pub codex: bool,
    /// The numbers of the MCP servers that it was started with. No other one is given to it.
    pub servers: Vec<i64>,
    /// Of a session of Codex: [`ForCodex::marks`] of the arguments with which this run was started.
    pub marks: Vec<String>,
    /// What he said of their keys when he started it, from [`BeforeStart::answers`].
    pub keys: Vec<KeySaid>,
}

/// All sessions of one Project Desk. When it is let go, every command ends.
pub struct Uses {
    inner: Arc<Inner>,
    hears: Option<JoinHandle<()>>,
}

struct Inner {
    setup: Setup,
    window: Arc<dyn Window>,
    pipe: Arc<str>,
    record: Record,
    ledger: Ledger,
    sums: RandomState,
    client: Option<server::OurClient>,
    over: Event,
    state: Mutex<State>,
    changed: Condvar,
}

#[derive(Default)]
struct State {
    sessions: HashMap<String, Held>,
    requests: BTreeMap<u64, Pending>,
    answers: HashMap<u64, Option<Answer>>,
    next: u64,
    busy: usize,
    /// So many tasks are with a model now.
    helping: usize,
    over: bool,
}

/// What is known of a session while it runs.
struct Held {
    session: Arc<Session>,
    name: String,
    first: Arc<Process>,
    /// The secrets with „До края на сесията“. By his choice they go on after the lock, so the value of
    /// each is kept from its first use.
    allowed: BTreeMap<i64, Option<Stays>>,
    /// The same answer for a helper: by model, up to how many tokens of an answer.
    helpers: BTreeMap<&'static str, u32>,
    /// The key of each server that has one, so that a server that ends and is started again has it also after
    /// the lock. One for which he is asked each time is here from his "yes".
    keys: BTreeMap<i64, Stays>,
    /// The servers for whose key he said no at the start.
    no_key: BTreeSet<i64>,
    said_no: HashSet<Key>,
    /// What [`Uses::asks_by_itself`] has said yes to and has not come yet.
    promised: Vec<Promise>,
    without_yes: u8,
    /// The files of which it got the names.
    named: BTreeSet<String>,
    /// The requests that want to ask, the one that asks in front.
    queue: VecDeque<u64>,
}

impl Held {
    fn stays(&self, entry: &Entry) -> Option<&Stays> {
        self.allowed.get(&entry.number)?.as_ref().filter(|stays| stays.of == *entry)
    }

    fn has_key(&self, server: i64, entry: &Entry) -> bool {
        self.keys.get(&server).is_some_and(|stays| stays.of == *entry)
    }

    /// Counts a question that had no "yes". What is to be said when it was one too many.
    fn had_no_yes(&mut self) -> Option<Say> {
        self.without_yes += 1;
        (self.without_yes == IN_A_ROW).then_some(Say::MayNotAsk)
    }
}

/// A value that a session may use also while the secrets are locked.
struct Stays {
    /// As it was when the value came out. While the lock is closed nobody proves what the file says of
    /// it, so for a secret of which anything is another now it is not given.
    of: Entry,
    value: Guarded,
}

/// What a "no" is remembered for: the secrets with their variables, the program, its arguments.
type Key = (Vec<Wanted>, Vec<String>);
/// A request as the small program sends it: its `--as`, and the command.
type Promise = (Vec<(String, String)>, Vec<String>);

/// The secrets that a request names. Both lists are in its order.
struct Chosen {
    wanted: Vec<Wanted>,
    entries: Vec<Entry>,
    /// One of them wants a question each time.
    each_time: bool,
}

/// Why an earlier „until the end“ does not count for a command.
struct Sure {
    each_time: bool,
    promised: bool,
}

/// What runs for a session outside its own group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Running {
    pub number: u64,
    /// `Session::id`.
    pub session: String,
    /// The numbers of its processes.
    pub members: Vec<u32>,
    /// The processor time of all that was ever in it.
    pub used: Duration,
}

struct Pending {
    /// Empty for a task of his own, which is of no session.
    word: String,
    /// The name of such a task, by which it alone is stopped.
    name: Option<String>,
    halt: Arc<Halt>,
    running: Option<Use>,
    /// Of the command that it runs.
    job: Option<Arc<Job>>,
    /// A task for a helper, from when it may go: also while it waits for a place.
    helping: Option<HelperUse>,
    serves: Option<server::Serves>,
}

/// What `put_to_him` has to have said to him, in the words of a secret or of a helper.
enum Say {
    Ask,
    /// The question goes away by itself. Nothing: its time was over.
    Gone(Option<How>),
    MayNotAsk,
}

/// Ends a request from outside.
struct Halt {
    event: Event,
    why: OnceLock<How>,
}

impl Halt {
    fn set(&self, why: How) {
        let _ = self.why.set(why);
        self.event.set();
    }
}

/// One request while it is served.
struct Asked {
    number: u64,
    word: String,
    session: Arc<Session>,
    /// No other program stands between the client and the asker.
    direct: bool,
    asker: Process,
    pipe: Pipe,
    /// Two threads write into the pipe.
    alone: Mutex<()>,
    halt: Arc<Halt>,
}

impl Uses {
    pub fn start(mut setup: Setup, window: Arc<dyn Window>) -> io::Result<Self> {
        let pipe: Arc<str> =
            format!(r"\\.\pipe\project-desk-secrets-{}", win::random_word()?).into();
        // Here, so that a trouble is known at once.
        let first = Pipe::new(&pipe, Way::Both, true, AT_ONCE)?;
        let inner = Arc::new(Inner {
            record: Record::at(setup.folder.clone()),
            ledger: Ledger::at(setup.folder.clone(), setup.helpers.second.take()),
            client: server::OurClient::at(&setup.client),
            setup,
            window,
            pipe,
            sums: RandomState::new(),
            over: Event::new()?,
            // The hour is in it, so that no number comes twice in the record.
            state: Mutex::new(State { next: now_ms(), ..State::default() }),
            changed: Condvar::new(),
        });
        let hears = {
            let inner = inner.clone();
            let name = thread::Builder::new().name("secrets".into());
            name.spawn(move || inner.hear(first))?
        };
        Ok(Self { inner, hears: Some(hears) })
    }

    /// A word for a session that is to be started. It opens nothing before `begin`.
    pub fn word(&self) -> io::Result<Word> {
        Ok(Word { pipe: self.inner.pipe.clone(), word: win::random_word()? })
    }

    /// The session runs. Fails when its first process is not there or not in its job, and when its
    /// folder is no full path: then nobody could say which files are of the project.
    pub fn begin(&self, word: &Word, mut session: Session) -> io::Result<()> {
        if command::plain(&session.folder).as_ref() != Some(&session.folder) {
            return Err(io::Error::other("the folder of the session is not a full path"));
        }
        let first = Process::open(session.first)?;
        if !session.group.holds(first.handle().as_handle()) {
            return Err(io::Error::other("the first process is not in the job of the session"));
        }
        let mut keys = self.inner.keys_of(&session);
        let mut no_key = BTreeSet::new();
        for KeySaid { server, of, value } in std::mem::take(&mut session.keys) {
            match value {
                Some(value) => _ = keys.insert(server, Stays { of, value }),
                None => _ = no_key.insert(server),
            }
        }
        let held = Held {
            keys,
            no_key,
            name: session.name.clone(),
            session: Arc::new(session),
            first: Arc::new(first),
            allowed: BTreeMap::new(),
            helpers: BTreeMap::new(),
            said_no: HashSet::new(),
            promised: Vec::new(),
            without_yes: 0,
            named: BTreeSet::new(),
            queue: VecDeque::new(),
        };
        self.inner.lock().sessions.insert(word.word.clone(), held);
        Ok(())
    }

    /// The session has ended: its word is worth nothing, its question goes away and its commands
    /// end. A session that is started again gets a new word, and nothing is allowed to it.
    pub fn end(&self, session: &str) {
        self.end_where(|_, held| held.session.id == session);
    }

    /// The same for the run of a session that began with this word. When it is started again in the
    /// same place, the end of the earlier program can be heard after the later one runs.
    pub fn end_of(&self, word: &Word) {
        self.end_where(|own, _| own == word.word);
    }

    fn end_where(&self, ends: impl Fn(&str, &Held) -> bool) {
        let mut state = self.inner.lock();
        let gone = state.sessions.extract_if(|word, held| ends(word, held));
        let gone: Vec<String> = gone.map(|(word, _)| word).collect();
        for request in state.requests.values().filter(|r| gone.contains(&r.word)) {
            request.halt.set(How::SessionOver);
        }
        self.inner.changed.notify_all();
    }

    pub fn rename(&self, session: &str, name: &str) {
        for held in self.inner.lock().sessions.values_mut().filter(|h| h.session.id == session) {
            held.name = name.into();
        }
    }

    /// False when the question is not open any more.
    pub fn answer(&self, question: u64, answer: Answer) -> bool {
        let mut state = self.inner.lock();
        let open = state.answers.get_mut(&question).filter(|given| given.is_none());
        let known = open.map(|given| *given = Some(answer)).is_some();
        self.inner.changed.notify_all();
        known
    }

    /// „Спри“. False when the use has ended already.
    pub fn stop(&self, number: u64) -> bool {
        let state = self.inner.lock();
        let running = state.requests.get(&number);
        let running =
            running.filter(|r| r.running.is_some() || r.helping.is_some() || r.serves.is_some());
        running.map(|r| r.halt.set(How::StoppedByUser)).is_some()
    }

    /// The commands that run now, the oldest first.
    pub fn running(&self) -> Vec<Use> {
        self.inner.lock().requests.values().filter_map(|r| r.running.clone()).collect()
    }

    /// What runs now for each session in a group of its own, outside that of the session: its
    /// commands with a key and its servers. The oldest first. A server that is only an address has
    /// no program here.
    pub fn groups(&self) -> Vec<Running> {
        let all: Vec<_> = {
            let state = self.inner.lock();
            let jobs = state.requests.iter().filter_map(|(number, r)| {
                let session = state.sessions.get(&r.word)?.session.id.clone();
                let job = r.job.as_ref().or(r.serves.as_ref().map(|one| one.job()))?;
                Some((*number, session, job.clone()))
            });
            jobs.collect()
        };
        // Windows is asked without the lock.
        let told = all.into_iter().filter_map(|(number, session, job)| {
            Some(Running { number, session, members: job.list()?, used: job.used()? })
        });
        told.filter(|one| !one.members.is_empty()).collect()
    }

    /// The numbers of the secrets that a session may use without a question.
    pub fn allowed(&self, session: &str) -> Vec<i64> {
        let state = self.inner.lock();
        let held = state.sessions.values().filter(|h| h.session.id == session);
        // Each once: a session that is started again has two runs for a moment.
        let all: BTreeSet<i64> = held.flat_map(|h| h.allowed.keys().copied()).collect();
        all.into_iter().collect()
    }

    /// Whether a command of this session, a line for Windows PowerShell, needs no question of whoever runs it: it
    /// is one call of `desk-secret` and nothing else, and either gives no key away or is asked for here. That
    /// question then comes for sure, also when he allows the same key until the end before this command is here.
    /// `path` is the one of the session, `tool` our own program.
    pub fn asks_by_itself(&self, session: &str, line: &str, path: &OsStr, tool: &Path) -> bool {
        let words = alone::words(line).filter(|_| alone::finds_only(path, tool));
        let Some(words) = words else { return false };
        let (secrets, command) = match client::read(words.into_iter().map(Into::into)) {
            Ok(None | Some(Asks::List | Asks::Names { .. })) => return true,
            Ok(Some(Asks::Run { secrets, command, .. })) => (secrets, command),
            _ => return false,
        };
        let entries = self.inner.setup.store.list().unwrap_or_default();
        let mut state = self.inner.lock();
        let mut all = state.sessions.values_mut().filter(|held| held.session.id == session);
        // A session that is started again has two runs for a moment: then nobody can say whose it is.
        let (Some(held), None) = (all.next(), all.next()) else { return false };
        let own: Vec<_> = entries.iter().filter(|one| one.is_for(&held.session.project)).collect();
        let found: Option<Vec<i64>> =
            secrets.iter().map(|(_, name)| Some(named(&own, name)?.number)).collect();
        // Without a question here the other one has to stay.
        let asks = found.is_some_and(|all| all.iter().any(|one| !held.allowed.contains_key(one)));
        if asks {
            held.promised.push((secrets, command));
        }
        asks
    }

    /// The secrets whose values some session goes on using after the lock.
    pub fn staying(&self) -> BTreeSet<i64> {
        let state = self.inner.lock();
        let held = || state.sessions.values();
        let allowed = held().flat_map(|held| &held.allowed);
        let allowed = allowed.filter(|(_, stays)| stays.is_some()).map(|(number, _)| *number);
        allowed.chain(held().flat_map(|held| held.keys.values().map(|s| s.of.number))).collect()
    }

    /// „Отнеми разрешението“: from now on he is asked again. A command that runs goes on; `stop`
    /// ends it. False when nothing was allowed.
    pub fn take_back(&self, session: &str, secret: i64) -> bool {
        let mut any = false;
        for held in self.inner.lock().sessions.values_mut().filter(|h| h.session.id == session) {
            any |= held.allowed.remove(&secret).is_some();
        }
        any
    }

    /// To be called after a change in the store: the „До края на сесията“ of a session goes with the
    /// right to ask, and does not come back with it. A command that runs goes on.
    pub fn store_changed(&self) {
        // One that does not open lets nobody ask either.
        let entries = self.inner.setup.store.list().unwrap_or_default();
        for held in self.inner.lock().sessions.values_mut() {
            let Held { allowed, keys, session, .. } = held;
            keys.retain(|_, stays| {
                entries.contains(&stays.of) && stays.of.is_for(&session.project)
            });
            allowed.retain(|number, stays| {
                let entry = entries.iter().find(|e| e.number == *number);
                // The old value of one that was changed is for nobody.
                stays.take_if(|stays| entry != Some(&stays.of));
                entry.is_some_and(|e| e.is_for(&session.project))
            });
        }
        self.servers_changed();
    }

    /// „Нека пита пак“: after three questions without a "yes". Also forgets for which commands he
    /// said no.
    pub fn let_ask_again(&self, session: &str) {
        for held in self.inner.lock().sessions.values_mut().filter(|h| h.session.id == session) {
            held.without_yes = 0;
            held.said_no.clear();
            held.no_key.clear();
        }
    }
}

impl Drop for Uses {
    fn drop(&mut self) {
        let mut state = self.inner.lock();
        state.over = true;
        state.sessions.clear();
        state.requests.values().for_each(|r| r.halt.set(How::WindowClosed));
        self.inner.over.set();
        self.inner.changed.notify_all();
        // The commands end within a moment. What does not is ended by Windows with this process.
        let until = Instant::now() + SOON;
        while state.busy > 0 && Instant::now() < until {
            state = self
                .inner
                .changed
                .wait_timeout(state, TICK)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        drop(state);
        if let Some(hears) = self.hears.take() {
            let _ = hears.join();
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

fn of<'a>(list: &'a [(OsString, OsString)], name: &str) -> &'a OsStr {
    let found = list.iter().find(|(own, _)| own.eq_ignore_ascii_case(name));
    found.map_or(OsStr::new(""), |(_, value)| value)
}

/// By its name, and otherwise by its number.
fn named<'a, E: Borrow<Entry>>(all: &'a [E], name: &str) -> Option<&'a Entry> {
    let (number, mut entries) = (name.parse().ok(), all.iter().map(Borrow::borrow));
    let by_name = entries.clone().find(|entry| entry.name == *name);
    by_name.or_else(|| entries.find(|entry| Some(entry.number) == number))
}

fn is_client(file: &Path) -> bool {
    let stem = stem(file);
    let path = file.to_string_lossy().to_ascii_lowercase();
    stem == "claude" || stem == "codex" || stem == "opencode" || path.contains(r"\claude\versions\")
}

/// Whether another client stands between the session and the asker. Claude Code has a service that
/// runs the background sessions of one account. All of them are in the job of the session that
/// started it and have its variables, so nobody could tell whose request it is.
///
/// MEASURED, OpenCode 2.6.7: `opencode acp` starts `opencode serve`, the same file, and all commands run
/// under that one: `opencode-pty`, then PowerShell. Only in this one place, so a conversation that a
/// command starts is still a second client.
fn has_second_client(first: &Path, between: &[PathBuf]) -> bool {
    // npm starts Codex through Node, so there the client is the child of the first program.
    let (client, rest) = match between.split_first() {
        Some((own, rest)) if !is_client(first) && is_client(own) => (own.as_path(), rest),
        Some((own, rest)) if stem(first) == "opencode" && own == first => (first, rest),
        _ => (first, between),
    };
    rest.iter().any(|file| is_client(file) || file == client)
}

impl Inner {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn hear(self: Arc<Self>, first: Pipe) {
        let mut next = Some(first);
        loop {
            let pipe = match next.take() {
                Some(pipe) => pipe,
                // All ends are taken, or Windows has no room at this moment.
                None => match Pipe::new(&self.pipe, Way::Both, false, AT_ONCE) {
                    Ok(pipe) => pipe,
                    Err(_) if self.lock().over => return,
                    Err(_) => {
                        thread::sleep(TICK / 4);
                        continue;
                    }
                },
            };
            let somebody = pipe.wait(&self.over);
            let came = win::now();
            if matches!(somebody, Ok(false)) {
                return;
            }
            // The next end stands before this one goes, so that the name is never free.
            next = Pipe::new(&self.pipe, Way::Both, false, AT_ONCE).ok();
            if somebody.is_err() {
                // It went before it was heard.
                continue;
            }
            self.lock().busy += 1;
            let inner = self.clone();
            let served = thread::Builder::new().spawn(move || {
                let _done = Done(&inner);
                inner.serve(pipe, came);
            });
            if served.is_err() {
                self.lock().busy -= 1;
            }
        }
    }

    fn serve(&self, pipe: Pipe, came: u64) {
        let Some(request) = self.request(&pipe) else { return };
        let asked = match self.who(pipe, came, request.word, request.asks.is_of_a_helper()) {
            Ok(asked) => asked,
            Err((pipe, why)) => {
                let _ = pipe.write(&part(Kind::Refused, why.to_string().as_bytes()), &self.over);
                self.let_read(&pipe, &self.over);
                return;
            }
        };
        let _known = Known { inner: self, number: asked.number };
        let last = match &request.asks {
            Asks::List => self.list(&asked).map(|()| part(Kind::Exit, &0i32.to_le_bytes())),
            Asks::Names { folder } => self
                .names(&asked, folder.as_deref())
                .map(|()| part(Kind::Exit, &0i32.to_le_bytes())),
            Asks::Run { secrets, command, folder } => self.run(&asked, secrets, command, folder),
            Asks::Helpers | Asks::Help { .. } => Ok(self.helper(&asked, &request.asks)),
            Asks::Serve { server, mark } => self.serve_server(&asked, *server, mark.as_deref()),
        };
        let last = last.unwrap_or_else(|why| {
            self.tell_refused(&asked, &why);
            part(Kind::Refused, why.to_string().as_bytes())
        });
        // Who did not read the answer of a helper in time is not waited for a second time.
        if !self.reads_no_more(&asked) {
            let _ = asked.pipe.write(&last, &self.over);
        }
        self.let_read(&asked.pipe, &self.over);
    }

    /// Windows throws away what was not read when this side lets go.
    fn let_read(&self, pipe: &Pipe, stop: &Event) {
        let (until, mut rest) = (Instant::now() + SOON, [0; 1024]);
        // The client of a server may still say something. It goes when it has read the last part.
        loop {
            let left = until.saturating_duration_since(Instant::now());
            if !matches!(pipe.read(&mut rest, Some(left), stop), Ok(Some(read)) if read > 0) {
                break;
            }
        }
        pipe.leave();
    }

    fn request(&self, pipe: &Pipe) -> Option<Request> {
        let until = Instant::now() + SOON;
        let read = |bytes: &mut [u8]| {
            let mut done = 0;
            while done < bytes.len() {
                let left = until.saturating_duration_since(Instant::now());
                match pipe.read(&mut bytes[done..], Some(left), &self.over) {
                    Ok(Some(n)) if n > 0 => done += n,
                    _ => return None,
                }
            }
            Some(())
        };
        let mut length = [0; 4];
        read(&mut length)?;
        let length = u32::from_le_bytes(length) as usize;
        let mut bytes = vec![0; Some(length).filter(|l| *l <= LONGEST_REQUEST)?];
        read(&mut bytes)?;
        serde_json::from_slice(&bytes).ok()
    }

    /// The word says which session it is, and Windows whether the asker belongs to it.
    fn who(
        &self,
        pipe: Pipe,
        came: u64,
        word: String,
        helper: bool,
    ) -> Result<Asked, (Pipe, Refusal)> {
        let Ok(asker) = pipe.who(came) else { return Err((pipe, Refusal::NotASession)) };
        let known = self.lock().sessions.get(&word).map(|h| (h.session.clone(), h.first.clone()));
        let Some((session, first)) = known else { return Err((pipe, Refusal::NotASession)) };
        if !session.group.holds(asker.handle().as_handle()) {
            return Err((pipe, Refusal::NotASession));
        }
        let mut direct = false;
        let why = match (win::between(&asker, &first), first.file()) {
            (Ok(Some(between)), Ok(first)) if !has_second_client(&first, &between) => {
                direct = between.is_empty() || matches!(&between[..], [own] if is_client(own));
                None
            }
            (Ok(Some(_)), _) => Some(Refusal::SecondClient),
            _ => Some(Refusal::NoWayBack),
        };
        let halt = match Event::new() {
            Ok(event) => Arc::new(Halt { event, why: OnceLock::new() }),
            Err(_) => return Err((pipe, Refusal::Over)),
        };
        let mut state = self.lock();
        let Some(held) = state.sessions.get(&word) else { return Err((pipe, Refusal::Over)) };
        if let Some(why) = why {
            let news = why
                .for_user(&held.name)
                .map(|words| News::Refused { session: session.id.clone(), words });
            drop(state);
            if helper {
                self.window.helper(HelperNews::Refused {
                    session: session.id.clone(),
                    session_name: session.name.clone(),
                    why: NoHelp::NotItsOwn,
                });
            } else {
                news.into_iter().for_each(|news| self.window.tell(news));
            }
            return Err((pipe, why));
        }
        state.next += 1;
        let number = state.next;
        let pending = Pending {
            word: word.clone(),
            name: None,
            halt: halt.clone(),
            running: None,
            job: None,
            helping: None,
            serves: None,
        };
        state.requests.insert(number, pending);
        Ok(Asked { number, word, session, direct, asker, pipe, alone: Mutex::new(()), halt })
    }

    /// Whether the asker, held since it came, is in the job of the session.
    fn is_own(&self, asked: &Asked) -> bool {
        asked.session.group.holds(asked.asker.handle().as_handle())
    }

    fn name(&self, asked: &Asked) -> String {
        let state = self.lock();
        state.sessions.get(&asked.word).map_or(asked.session.name.clone(), |h| h.name.clone())
    }

    fn tell_refused(&self, asked: &Asked, why: &Refusal) {
        // That the third question had no "yes" is told when it happens.
        if let (Some(words), false) =
            (why.for_user(&self.name(asked)), *why == Refusal::ThreeInARow)
        {
            self.window.tell(News::Refused { session: asked.session.id.clone(), words });
        }
    }

    /// The secrets of the project of this session.
    fn entries(&self, asked: &Asked) -> Result<Vec<Entry>, Refusal> {
        let mut all = self.setup.store.list().map_err(|_| Refusal::StoreClosed)?;
        all.retain(|entry| entry.is_for(&asked.session.project));
        Ok(all)
    }

    fn list(&self, asked: &Asked) -> Result<(), Refusal> {
        let entries = self.entries(asked)?;
        let mut text = String::new();
        for entry in &entries {
            let each = if entry.ask { "  (the user is asked each time)" } else { "" };
            text += &format!("{}  {}{}{each}\n", entry.number, entry.name, beside(entry));
        }
        if entries.is_empty() {
            text += concat!(
                "no secrets for this project; the user adds them in \"",
                desk_words::name!(),
                "\"\n"
            );
        }
        self.give(asked, Kind::Output, text.as_bytes());
        Ok(())
    }

    /// The clean variables of the window, as they are now.
    fn given(&self) -> Vec<(OsString, OsString)> {
        let mut given = (self.setup.variables)();
        given.retain(|(name, _)| {
            !name.to_string_lossy().to_ascii_uppercase().starts_with("PROJECT_DESK")
        });
        given
    }

    fn run(
        &self,
        asked: &Asked,
        secrets: &[(String, String)],
        words: &[String],
        stands: &str,
    ) -> Result<Vec<u8>, Refusal> {
        let folder = &asked.session.folder;
        let given = self.given();
        // Nobody else has asked him about it.
        let promised = self.was_promised(asked, secrets, words);
        let Chosen { wanted, entries, each_time } = self.choose(asked, secrets, &given)?;
        let (path, endings) = (of(&given, "PATH"), of(&given, "PATHEXT"));
        let (path, endings) = (path.to_string_lossy(), endings.to_string_lossy());
        let command = Command::read(words, folder, &path, &endings, &self.sums)?;
        // He is not asked for what cannot be given. While he reads, no value is kept here. When they
        // are locked this is known only after he has opened them, in the same box as his answer.
        let clean = |forms: &Arc<Forms>| command.words().map(|word| forms.clean(&word)).collect();
        let cleaned: OnceCell<Vec<String>> = OnceCell::new();
        match self.values(asked, &entries, true) {
            Ok((_, forms)) => _ = cleaned.set(clean(&forms)),
            Err(Refusal::Locked) => {}
            Err(why) => return Err(why),
        }
        // Without the values nobody can tell whether one of them stands in the command.
        let unseen = || {
            let mut words = command.words();
            words.next().into_iter().chain(words.next().map(|_| "…".into())).collect()
        };
        let line = |what| Written {
            at: now_ms(),
            number: asked.number,
            session: asked.session.id.clone(),
            session_name: self.name(asked),
            project: asked.session.project.number,
            project_name: asked.session.project_name.clone(),
            secrets: wanted.clone(),
            command: cleaned.get().cloned().unwrap_or_else(unseen),
            what,
        };
        let not_started = |why: Refusal, what: Option<What>| {
            let halt = asked.halt.why.get().copied();
            let what = what.unwrap_or_else(|| What::NotStarted(why.why_not_started(halt)));
            let _ = self.record.write(&line(what));
            why
        };

        let sure = Sure { each_time, promised };
        let allowed = match self.permission(asked, &wanted, &entries, &command, sure) {
            Ok(allowed) => allowed,
            Err((why, asked)) => {
                let what = match why {
                    Refusal::SaidNo => Some(What::SaidNo),
                    Refusal::NobodyAnswered => Some(What::NobodyAnswered),
                    _ => None,
                };
                return Err(if asked { not_started(why, what) } else { why });
            }
        };
        // Much may have changed while he was reading.
        let ready = || {
            let now = self.choose(asked, secrets, &given)?;
            if now.wanted != wanted {
                return Err(Refusal::NoSecret(question::names(&wanted)));
            }
            let earlier = allowed == Allowed::Earlier;
            let (values, forms) = self.values(asked, &now.entries, earlier)?;
            let _ = cleaned.set(clean(&forms));
            self.keep(asked, now.entries, &values);
            Ok((values, forms, command.hold(&self.sums)?))
        };
        let (values, forms, held) = ready().map_err(|why| {
            // He took it from the project while he read, and then said "until the end".
            if let (Refusal::NoSecret(_), Some(held)) =
                (&why, self.lock().sessions.get_mut(&asked.word))
            {
                held.allowed.retain(|number, _| !wanted.iter().any(|w| w.number == *number));
            }
            not_started(why, None)
        })?;
        self.record.write(&line(What::Started(allowed))).map_err(|_| Refusal::NotRecorded)?;

        if !stands.is_empty() && !same_folder(stands, folder) {
            let note = format!("the command runs in {}", folder.display());
            self.give(asked, Kind::Note, note.as_bytes());
        }
        // The last look before the start: the asker, held since it came, is still there and in the
        // job of the session.
        let own = self.is_own(asked);
        if self.gone(asked).is_some() || !own {
            return Err(not_started(if own { Refusal::Over } else { Refusal::NotASession }, None));
        }
        let begun = Instant::now();
        let started = self.launch(asked, &command, folder, &given, &wanted, &values);
        drop(values);
        let started = started.map_err(|e| {
            not_started(Refusal::NotStarted(e.raw_os_error().unwrap_or_default()), None)
        })?;
        self.announce(asked, &wanted, &command, allowed);
        let (how, dropped) = self.carry(asked, started, &forms);
        drop::<Vec<File>>(held);

        let what = What::Ended { how, seconds: begun.elapsed().as_secs() };
        // The start is written; without this line it only looks like a use that was cut off.
        let _ = self.record.write(&Written { command: Vec::new(), ..line(what) });
        self.lock().requests.entry(asked.number).and_modify(|r| r.running = None);
        self.window.tell(News::Ended {
            number: asked.number,
            session: asked.session.id.clone(),
            how,
        });
        self.last_words(asked, &command, how, dropped)
    }

    fn last_words(
        &self,
        asked: &Asked,
        command: &Command,
        how: How,
        dropped: u64,
    ) -> Result<Vec<u8>, Refusal> {
        let note = |text: String| self.give(asked, Kind::Note, text.as_bytes());
        if dropped > 0 {
            note(format!("{dropped} more bytes of output were left out"));
        }
        let code = match how {
            How::Exit(code) => code,
            How::StoppedByUser => return Err(Refusal::StoppedByUser),
            _ => return Err(Refusal::Over),
        };
        let own: Vec<_> =
            command.files.iter().filter(|f| f.in_project).map(|f| f.name.as_str()).collect();
        if code != 0 && !own.is_empty() {
            note(format!(
                "files named in the command could not be written while it ran: {}",
                own.join(", ")
            ));
        }
        Ok(part(Kind::Exit, &code.to_le_bytes()))
    }

    /// Finds the secrets by their names or numbers.
    fn choose(
        &self,
        asked: &Asked,
        secrets: &[(String, String)],
        given: &[(OsString, OsString)],
    ) -> Result<Chosen, Refusal> {
        let all = self.entries(asked)?;
        let (mut wanted, mut entries, mut each_time) = (Vec::<Wanted>::new(), Vec::new(), false);
        for (variable, name) in secrets {
            command::variable(variable, given)?;
            if wanted.iter().any(|w| w.variable.eq_ignore_ascii_case(variable)) {
                return Err(Refusal::BadVariable(command::readable(variable)));
            }
            let entry =
                named(&all, name).ok_or_else(|| Refusal::NoSecret(command::readable(name)))?;
            each_time |= entry.ask;
            wanted.push(Wanted {
                number: entry.number,
                name: entry.name.clone(),
                variable: variable.clone(),
            });
            entries.push(entry.clone());
        }
        if wanted.is_empty() {
            return Err(Refusal::NoSecret(String::new()));
        }
        Ok(Chosen { wanted, entries, each_time })
    }

    /// Takes one promise away: see [`Uses::asks_by_itself`].
    fn was_promised(&self, asked: &Asked, secrets: &[(String, String)], words: &[String]) -> bool {
        let mut state = self.lock();
        let Some(held) = state.sessions.get_mut(&asked.word) else { return false };
        let is = |one: &Promise| one.0 == secrets && one.1 == words;
        let at = held.promised.iter().position(is);
        at.map(|at| held.promised.swap_remove(at)).is_some()
    }

    /// `earlier`: what he allowed until the end of the session comes also while they are locked.
    fn values(
        &self,
        asked: &Asked,
        entries: &[Entry],
        earlier: bool,
    ) -> Result<(Vec<Hidden>, Arc<Forms>), Refusal> {
        let mut values = Vec::new();
        for secret in entries {
            let value = match self.setup.store.value(secret.number) {
                Ok(value) => value,
                Err(SecretError::Locked) => {
                    let state = self.lock();
                    let held = state.sessions.get(&asked.word).filter(|_| earlier);
                    let stays = held.and_then(|held| held.stays(secret));
                    stays.and_then(|stays| stays.value.clear().ok()).ok_or(Refusal::Locked)?
                }
                Err(SecretError::Altered(_)) => {
                    return Err(Refusal::Altered(command::readable(&secret.name)));
                }
                Err(_) => return Err(Refusal::StoreClosed),
            };
            if !is_long_enough(value.expose()) {
                return Err(Refusal::TooShort(secret.name.clone()));
            }
            if !command::fits(value.expose()) {
                return Err(Refusal::NoVariable(secret.name.clone()));
            }
            values.push(value);
        }
        let forms = Forms::of(entries.iter().map(|e| e.name.as_str()).zip(&values));
        Ok((values, Arc::new(forms)))
    }

    /// For the next use, when they may be locked. When Windows does not keep one he is asked again.
    fn keep(&self, asked: &Asked, entries: Vec<Entry>, values: &[Hidden]) {
        let mut state = self.lock();
        let Some(held) = state.sessions.get_mut(&asked.word) else { return };
        for (of, value) in entries.into_iter().zip(values) {
            if let Some(stays) = held.allowed.get_mut(&of.number) {
                *stays = Guarded::new(value).ok().map(|value| Stays { of, value });
            }
        }
    }

    /// Asks him, unless he has answered before. The error says whether he was asked.
    fn permission(
        &self,
        asked: &Asked,
        wanted: &[Wanted],
        entries: &[Entry],
        command: &Command,
        Sure { each_time, promised }: Sure,
    ) -> Result<Allowed, (Refusal, bool)> {
        let key: Key = (wanted.to_vec(), command.words().collect());
        let until_the_end = !command.code && !each_time;
        // One that he allowed and whose value is not here: he opens them with his answer. The file is
        // read before the state of the sessions is held, and never under it.
        let store = &self.setup.store;
        let has_lock = until_the_end && matches!(store.state(), Ok(Lock::Locked | Lock::Open));
        let comes = |held: &Held| {
            !has_lock
                || store.holds_key()
                || entries.iter().all(|entry| held.stays(entry).is_some())
        };
        let allowed = |held: &Held| {
            until_the_end
                && !promised
                && wanted.iter().all(|w| held.allowed.contains_key(&w.number))
                && comes(held)
        };
        // Where „until the end“ was not offered it is a "yes" for this command only.
        let allow = |held: &mut Held| {
            for one in wanted.iter().filter(|_| until_the_end) {
                held.allowed.entry(one.number).or_default();
            }
            until_the_end
        };
        let say = |what: Say, name: &str| match what {
            Say::Ask => {
                let mut question = self.question(asked, name, wanted, command, until_the_end);
                let at = usize::from(command.code);
                question.warnings.splice(at..at, question::elsewhere(command, entries));
                self.window.ask(question);
            }
            what => self.say_after(asked, what, name),
        };
        self.put_to_him(asked, key, &allowed, &allow, &say)
    }

    /// What he is told of a question for a secret when it has gone away by itself.
    fn say_after(&self, asked: &Asked, what: Say, name: &str) {
        let session = asked.session.id.clone();
        self.window.tell(match what {
            Say::Ask => return,
            Say::Gone(why) => News::QuestionGone {
                number: asked.number,
                session,
                words: question::gone(why, name),
            },
            Say::MayNotAsk => News::MayNotAsk {
                session,
                words: Refusal::ThreeInARow.for_user(name).unwrap_or_default(),
            },
        });
    }

    /// One question at a time for a session, for a secret and for a helper alike. `allowed`: whether he
    /// has said "yes" before; `allow` keeps a "yes" until the end and says whether it could. The error
    /// says whether he was asked.
    fn put_to_him(
        &self,
        asked: &Asked,
        key: Key,
        allowed: &dyn Fn(&Held) -> bool,
        allow: &dyn Fn(&mut Held) -> bool,
        say: &dyn Fn(Say, &str),
    ) -> Result<Allowed, (Refusal, bool)> {
        let known = |held: &Held| {
            if held.without_yes >= IN_A_ROW {
                Some(Err(Refusal::ThreeInARow))
            } else if held.said_no.contains(&key) {
                Some(Err(Refusal::SaidNo))
            } else {
                allowed(held).then_some(Ok(Allowed::Earlier))
            }
        };
        let never = |why: Refusal| (why, false);
        let mut state = self.lock();
        let held = state.sessions.get_mut(&asked.word).ok_or(never(Refusal::Over))?;
        if let Some(known) = known(held) {
            return known.map_err(never);
        }
        if held.queue.len() > WAITING {
            return Err(never(Refusal::TooManyQuestions));
        }
        held.queue.push_back(asked.number);
        drop(state);
        let _in_the_queue = InTheQueue { inner: self, asked };

        // What he answers to the one before may be an answer to this one too.
        let turn = self.until(asked, None, |state| {
            let held = state.sessions.get(&asked.word)?;
            let known = known(held);
            let first = held.queue.front() == Some(&asked.number);
            if known.is_none() && first {
                state.answers.insert(asked.number, None);
            }
            (known.is_some() || first).then_some(known)
        });
        if let Some(known) = turn.map_err(|_| never(Refusal::Over))?.flatten() {
            return known.map_err(never);
        }
        let name = self.name(asked);
        say(Say::Ask, &name);
        let answer = self.until(asked, Some(self.setup.patience), |state| {
            state.answers.get(&asked.number).copied().flatten()
        });
        let mut state = self.lock();
        // It may have come in the last moment.
        let late = state.answers.remove(&asked.number).flatten();
        let answer = answer.map(|answer| answer.or(late));
        let mut news = Vec::new();
        if !matches!(answer, Ok(Some(_))) {
            news.push(Say::Gone(answer.err()));
        }
        let result = match (answer, state.sessions.get_mut(&asked.word)) {
            // It asked and went: he had to look for nothing.
            (Err(How::AskerGone), Some(held)) => {
                news.extend(held.had_no_yes());
                Err(Refusal::Over)
            }
            (Err(_), _) | (_, None) => Err(Refusal::Over),
            (Ok(Some(Answer::Once)), Some(held)) => {
                held.without_yes = 0;
                Ok(Allowed::Once)
            }
            (Ok(Some(Answer::UntilTheEnd)), Some(held)) => {
                held.without_yes = 0;
                Ok(if allow(held) { Allowed::UntilTheEnd } else { Allowed::Once })
            }
            (Ok(no), Some(held)) => {
                news.extend(held.had_no_yes());
                if no.is_some() {
                    held.said_no.insert(key);
                    Err(Refusal::SaidNo)
                } else {
                    Err(Refusal::NobodyAnswered)
                }
            }
        };
        drop(state);
        news.into_iter().for_each(|news| say(news, &name));
        result.map_err(|why| (why, true))
    }

    fn question(
        &self,
        asked: &Asked,
        name: &str,
        wanted: &[Wanted],
        command: &Command,
        until_the_end: bool,
    ) -> Question {
        let words: Vec<String> = command.words().collect();
        Question {
            number: asked.number,
            session: asked.session.id.clone(),
            title: say!(
                "Сесия „{name}“ иска да ползва {}",
                "Session “{name}” wants to use {}",
                question::names(wanted)
            ),
            secrets: wanted.to_vec(),
            project: asked.session.project_name.clone(),
            folder: asked.session.folder.to_string_lossy().into_owned(),
            command: question::shown(command),
            signs: words.iter().map(|w| w.chars().count()).sum::<usize>() + words.len() - 1,
            files: question::files(command),
            warnings: question::warnings(command, wanted.len() > 1),
            code: command.code,
            until_the_end,
            server: None,
        }
    }

    /// Waits until `ready` gives something. `None`: `longest` is over. An error: the asker, the
    /// session or the window is gone.
    fn until<T>(
        &self,
        asked: &Asked,
        longest: Option<Duration>,
        ready: impl FnMut(&mut State) -> Option<T>,
    ) -> Result<Option<T>, How> {
        self.until_gone(&|| self.gone(asked), longest, ready)
    }

    /// The same for one that no session asked for. `gone` is called with the state held.
    fn until_gone<T>(
        &self,
        gone: &dyn Fn() -> Option<How>,
        longest: Option<Duration>,
        mut ready: impl FnMut(&mut State) -> Option<T>,
    ) -> Result<Option<T>, How> {
        let end = longest.map(|longest| Instant::now() + longest);
        let mut state = self.lock();
        loop {
            if let Some(why) = gone() {
                return Err(why);
            }
            if let Some(it) = ready(&mut state) {
                return Ok(Some(it));
            }
            if end.is_some_and(|end| Instant::now() >= end) {
                return Ok(None);
            }
            let waited = self.changed.wait_timeout(state, TICK);
            state = waited.unwrap_or_else(PoisonError::into_inner).0;
        }
    }

    /// Whether nobody waits for this request any more.
    fn gone(&self, asked: &Asked) -> Option<How> {
        if asked.halt.why.get().is_none()
            && (!asked.asker.is_running() || !asked.pipe.has_somebody())
        {
            asked.halt.set(How::AskerGone);
        }
        asked.halt.why.get().copied()
    }

    fn launch(
        &self,
        asked: &Asked,
        command: &Command,
        folder: &Path,
        given: &[(OsString, OsString)],
        wanted: &[Wanted],
        values: &[Hidden],
    ) -> io::Result<Started> {
        let job = Arc::new(Job::new()?);
        let known = |r: &mut Pending| r.job = Some(job.clone());
        self.lock().requests.entry(asked.number).and_modify(known);
        self.launch_in(&job, command, folder, given, wanted, values, false)
    }

    /// `input`: whether something goes to it from here.
    #[expect(clippy::too_many_arguments, reason = "each is another thing that the program gets")]
    fn launch_in(
        &self,
        job: &Arc<Job>,
        command: &Command,
        folder: &Path,
        given: &[(OsString, OsString)],
        wanted: &[Wanted],
        values: &[Hidden],
        input: bool,
    ) -> io::Result<Started> {
        let own = given.iter().map(|(name, value)| (name.as_os_str(), value.as_os_str()));
        let secret = wanted.iter().zip(values);
        let secret = secret.map(|(w, v)| (OsStr::new(&w.variable), OsStr::new(v.expose())));
        // So that `npm.cmd` does not take a `node.exe` that lies in the project.
        let not_here = (OsStr::new("NoDefaultCurrentDirectoryInExePath"), OsStr::new("1"));
        // A server starts more programs by itself, so it has this in any case.
        let variables = own.chain(secret).chain((command.batch || input).then_some(not_here));
        let variables = line::variables(variables);
        if command.batch {
            let cmd = Path::new(of(given, "SystemRoot")).join(r"System32\cmd.exe");
            let line = line::for_batch(&cmd, &command.program, &command.arguments);
            win::start(job.clone(), &cmd, &line, folder, &variables, input)
        } else {
            let line = line::for_program(&command.program, &command.arguments);
            win::start(job.clone(), &command.program, &line, folder, &variables, input)
        }
    }

    /// Whether a session has started this process: by itself, through a command with a key, or as one of its servers.
    fn is_of_a_session(&self, process: &Process) -> bool {
        let process = process.handle().as_handle();
        let state = self.lock();
        state.sessions.values().any(|held| held.session.group.holds(process))
            || state.requests.values().any(|r| {
                let jobs = r.job.iter().chain(r.serves.as_ref().map(|one| one.job()));
                jobs.into_iter().any(|job| job.holds(process))
            })
    }

    fn announce(&self, asked: &Asked, wanted: &[Wanted], command: &Command, allowed: Allowed) {
        let started = Use {
            number: asked.number,
            session: asked.session.id.clone(),
            title: say!(
                "Сесия „{}“ ползва {}",
                "Session “{}” is using {}",
                self.name(asked),
                question::names(wanted)
            ),
            secrets: wanted.to_vec(),
            command: question::shown(command),
            since: now_ms(),
            not_asked: allowed == Allowed::Earlier,
        };
        let known = |r: &mut Pending| r.running = Some(started.clone());
        self.lock().requests.entry(asked.number).and_modify(known);
        self.window.tell(News::Started(started));
    }

    /// Gives the output on until the command ends or is ended. Also how many bytes were left out.
    fn carry(&self, asked: &Asked, started: Started, forms: &Arc<Forms>) -> (How, u64) {
        let Started { job, process, output, errors, .. } = started;
        let (sent, dropped) = (AtomicU64::new(0), AtomicU64::new(0));
        let Ok(drained) = Event::new() else {
            job.end();
            return (How::Exit(1), 0);
        };
        let how = thread::scope(|threads| {
            let one = |from: Pipe, kind| {
                let (sent, dropped, drained) = (&sent, &dropped, &drained);
                move || {
                    let mut cleaner = Cleaner::new(forms.clone());
                    let (mut buffer, mut out) = (vec![0; 64 * 1024], Vec::new());
                    // After the end of the job what lies in the pipe is still read.
                    while let Ok(Some(read)) = from.read(&mut buffer, None, drained) {
                        if sent.load(Ordering::Relaxed) >= LARGEST_OUTPUT {
                            dropped.fetch_add(read as u64, Ordering::Relaxed);
                        } else {
                            cleaner.put(&buffer[..read], &mut out);
                        }
                        wipe(&mut buffer[..read]);
                        if read == 0 {
                            break;
                        }
                        if !self.give_some(asked, kind, &mut out, sent, dropped) {
                            return;
                        }
                    }
                    cleaner.finish(&mut out);
                    self.give_some(asked, kind, &mut out, sent, dropped);
                }
            };
            let readers = [
                threads.spawn(one(output, Kind::Output)),
                threads.spawn(one(errors, Kind::Errors)),
            ];
            let read = || readers.iter().all(|r| r.is_finished());

            let how = loop {
                if process.ends_within(TICK) {
                    break How::Exit(process.code());
                }
                if let Some(why) = self.gone(asked) {
                    break why;
                }
            };
            let until = Instant::now() + LAST_OUTPUT;
            while !read() && self.gone(asked).is_none() && Instant::now() < until {
                thread::sleep(Duration::from_millis(5));
            }
            // Nothing that holds the value stays.
            job.end();
            drained.set();
            // The asker may still have to read. When it goes, the writing ends with it.
            while !read() {
                let _ = self.gone(asked);
                thread::sleep(Duration::from_millis(5));
            }
            // „Спри“ while the last output was on its way.
            match (how, asked.halt.why.get()) {
                (How::Exit(_), Some(why)) => *why,
                (how, _) => how,
            }
        });
        (how, dropped.into_inner())
    }

    fn give_some(
        &self,
        asked: &Asked,
        kind: Kind,
        out: &mut Vec<u8>,
        sent: &AtomicU64,
        dropped: &AtomicU64,
    ) -> bool {
        let before = sent.fetch_add(out.len() as u64, Ordering::Relaxed);
        let fits = LARGEST_OUTPUT.saturating_sub(before).min(out.len() as u64) as usize;
        dropped.fetch_add((out.len() - fits) as u64, Ordering::Relaxed);
        let given = fits == 0 || self.give(asked, kind, &out[..fits]);
        out.clear();
        given
    }

    /// False when nobody takes it.
    fn give(&self, asked: &Asked, kind: Kind, bytes: &[u8]) -> bool {
        let _alone = asked.alone.lock().unwrap_or_else(PoisonError::into_inner);
        let given = asked.pipe.write(&part(kind, bytes), &asked.halt.event);
        if given.is_err() {
            asked.halt.set(How::AskerGone);
        }
        matches!(given, Ok(true))
    }
}

fn same_folder(one: &str, other: &Path) -> bool {
    let plain = |text: &str| text.replace('/', "\\").trim_end_matches('\\').to_lowercase();
    plain(one) == plain(&other.to_string_lossy())
}

struct Done<'a>(&'a Inner);

impl Drop for Done<'_> {
    fn drop(&mut self) {
        self.0.lock().busy -= 1;
        self.0.changed.notify_all();
    }
}

struct Known<'a> {
    inner: &'a Inner,
    number: u64,
}

impl Drop for Known<'_> {
    fn drop(&mut self) {
        self.inner.lock().requests.remove(&self.number);
    }
}

struct InTheQueue<'a> {
    inner: &'a Inner,
    asked: &'a Asked,
}

impl Drop for InTheQueue<'_> {
    fn drop(&mut self) {
        let mut state = self.inner.lock();
        if let Some(held) = state.sessions.get_mut(&self.asked.word) {
            held.queue.retain(|number| *number != self.asked.number);
        }
        self.inner.changed.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_client_in_the_line_of_programs_is_seen() {
        let second = |first: &str, between: &[&str]| {
            let between: Vec<PathBuf> = between.iter().map(PathBuf::from).collect();
            has_second_client(Path::new(first), &between)
        };
        let (claude, codex) = (r"C:\n\claude.exe", r"C:\n\codex.exe");
        let (node, bash) = (r"C:\nodejs\node.exe", r"C:\Git\bash.exe");
        assert!(!second(claude, &[]));
        assert!(!second(claude, &[bash, bash]));
        assert!(!second(claude, &[bash, node]));
        assert!(!second(node, &[codex, bash]));
        assert!(!second(codex, &[r"C:\n\codex-command-runner.exe", bash]));
        // The background service, and a client that a session started by itself.
        assert!(second(claude, &[claude, claude, bash]));
        assert!(second(claude, &[r"C:\u\.local\share\claude\versions\2.1.280", bash]));
        assert!(second(claude, &[bash, codex, bash]));
        assert!(second(node, &[codex, codex, bash]));
        assert!(second(node, &[bash, node, bash]));
        let opencode = r"C:\n\opencode.exe";
        assert!(!second(opencode, &[bash]));
        let pty = r"C:\d\opencode-pty.exe";
        assert!(!second(opencode, &[opencode, pty, bash]));
        // A conversation that a command has started, and another program with this name.
        assert!(second(opencode, &[opencode, pty, bash, opencode, opencode, pty, bash]));
        assert!(second(opencode, &[opencode, opencode, pty, bash]));
        assert!(second(opencode, &[bash, opencode, bash]));
        assert!(second(opencode, &[r"C:\project\opencode.exe", pty, bash]));
        assert!(second(opencode, &[bash, claude, bash]));
        assert!(second(claude, &[bash, opencode, bash]));
    }

    #[test]
    fn a_folder_is_the_same_however_it_is_written() {
        let folder = Path::new(r"C:\Проекти\Магазин");
        for one in [r"C:\Проекти\Магазин", "c:/проекти/магазин/"] {
            assert!(same_folder(one, folder), "{one}");
        }
        assert!(!same_folder(r"C:\Проекти", folder));
    }
}
