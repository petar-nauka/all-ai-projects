//! One conversation: the relay, which lives as long as the conversation is open, and OpenCode, which is
//! ended by a stop and started again by the next message.

use crate::error::Error;
use crate::message::{
    Event, HelperState, Permission, Tool, Works, read_child, read_end, read_update,
};
use crate::own;
use crate::quiet::{is_quiet, only_a_command};
use crate::settings::{self, Held, Model};
use crate::win::{self, Job};
use desk_relay::{Count, Patience, Relay, Rules, Service};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::OsString;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::io::BorrowedHandle;
use std::path::{Component, Path, PathBuf, Prefix};
use std::process::{ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::thread;
use std::time::{Duration, Instant};

/// The only version that is let to a conversation. The three doors were seen shut in it, and another
/// one can drop a setting that it does not know: `work/2026-12-31-opencode-in-window/first-start.md`.
pub const CHECKED_VERSION: &str = "2.6.7";

/// How often it is looked whether something works, and how long nothing must before that is said.
const LOOK: Duration = Duration::from_millis(250);
const QUIET: Duration = Duration::from_millis(2_000);
/// How long OpenCode may take to end a turn by itself before all of it is ended.
const CANCEL: Duration = Duration::from_millis(300);
const LAST_WORDS: usize = 4 * 1024;
/// The relay refused a question of OpenCode, since it did not say of which conversation it is.
const NO_CONVERSATION: &str = "a request without a conversation";

/// The numbers of the processes of one run, and the processor time of all that was ever in it. Nothing
/// once it is gone, or when Windows gives no answer.
pub type Load = Box<dyn Fn() -> Option<(Vec<u32>, Duration)> + Send + Sync>;
/// Whether a process belongs to one run: OpenCode itself, or anything that it started. No once it is gone.
pub type Holds = Box<dyn Fn(BorrowedHandle<'_>) -> bool + Send + Sync>;
/// Called just after a start, with the number of the process. What it gives is dropped when that run has
/// ended. It is dropped itself when nothing started.
pub type After = Box<dyn FnOnce(u32, Holds, Load) -> Box<dyn Send + Sync> + Send>;
/// Called just before each start of OpenCode, also before the one that follows a stop, with the variables
/// of this start alone, which it may change, and whether OpenCode has our search. What it puts there
/// reaches each command, so no key of a service may be in it.
pub type Before = Arc<dyn Fn(&mut Vec<(OsString, OsString)>, bool) -> Begins + Send + Sync>;

/// What a start gets from [`Before`].
pub struct Begins {
    /// What the conversation is told beside the rules of the project.
    pub told: String,
    /// Whether this command, as Windows PowerShell gets it, asks the person by itself when it runs. Such a one
    /// runs with no question of OpenCode before it. A helper always asks.
    pub asks_itself: AsksItself,
    pub after: After,
}

pub type AsksItself = Box<dyn Fn(&str) -> bool + Send + Sync>;

/// Not `Debug` on purpose: it holds the key.
pub struct Start {
    /// The full path of `opencode.exe` itself. One that npm made as `.cmd` leads to it.
    pub program: PathBuf,
    pub project: PathBuf,
    /// A folder in our own data, the same for all conversations: OpenCode keeps them there.
    pub data: PathBuf,
    /// All that OpenCode and its commands see, besides what is set here. Without a key and a login.
    pub variables: Vec<(OsString, OsString)>,
    pub model: Model,
    /// Where the relay leads.
    pub to: Service,
    /// Nothing for a model on this computer. An empty one is none.
    pub key: Option<String>,
    /// The MCP servers that OpenCode may use, as its settings name them. None is used without the rules
    /// that let it: `settings::policies`.
    pub servers: serde_json::Map<String, Value>,
    /// For one answer of the model.
    pub answer: Patience,
    /// For OpenCode to start and to open the conversation.
    pub patience: Duration,
    pub before: Option<Before>,
    /// The full path of `desk-opencode-search`, which searches in place of the ripgrep of OpenCode. Without
    /// it, or when it cannot be made ready, OpenCode has no search in the text of files.
    pub search: Option<PathBuf>,
}

pub enum Open {
    New,
    /// By its number. OpenCode gives what was said as events, before `open` returns.
    Again(String),
}

type Calls = HashMap<u64, Sender<Result<Value, String>>>;

/// One run of OpenCode.
struct Run {
    job: Job,
    lines: Mutex<Option<Sender<String>>>,
    calls: Mutex<Option<Calls>>,
    waiting: Mutex<BTreeMap<u64, Value>>,
    /// OpenCode itself and its server. The relay holds them, so that nobody else gets their numbers.
    own: Mutex<Vec<u32>>,
    /// Those that OpenCode says are at work.
    helpers: Mutex<HashSet<String>>,
    /// The number of the call whose answer ends the turn.
    turn: Mutex<Option<u64>>,
    /// Ended by us: what it still says is not heard.
    over: AtomicBool,
    /// What [`After`] gave.
    counted: Mutex<Option<Box<dyn Send + Sync>>>,
    asks_itself: Option<AsksItself>,
}

struct Inner {
    start: Start,
    /// Our own copy of OpenCode, when it is that one: nobody can change it while this lives.
    _program: Option<File>,
    held: Held,
    /// Where settings that win over ours would lie: `C:\ProgramData`, and in a trial one more.
    places: Vec<PathBuf>,
    relay: Relay,
    now: Mutex<Option<Arc<Run>>>,
    /// Empty until the first conversation is open.
    conversation: Mutex<String>,
    events: Sender<Event>,
    /// Grows with each stop, so that a start that goes on meanwhile sees it.
    stops: AtomicU64,
    /// Numbers for calls and for permissions, never used twice.
    last: AtomicU64,
}

/// A place among the stops.
#[derive(Debug, Clone, Copy)]
pub struct Moment(u64);

/// Dropping it ends OpenCode with everything that it started, and the relay.
pub struct OpenCode {
    inner: Arc<Inner>,
    /// One start or message at a time. A stop does not wait for it.
    one: Mutex<()>,
}

/// A poisoned lock only means that another thread panicked; what it holds is sound.
fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl OpenCode {
    /// Starts the relay and OpenCode, and opens the conversation. Takes about two seconds. The receiver
    /// gives all events and must be read: they gather in memory until then.
    pub fn open(start: Start, what: &Open) -> Result<(Self, Receiver<Event>), Error> {
        Self::open_at(start, what, vec![win::program_data()])
    }

    /// For trials: this folder is watched as `C:\ProgramData` is, which a trial must not touch.
    #[doc(hidden)]
    pub fn open_in_trial(
        start: Start,
        what: &Open,
        also: &Path,
    ) -> Result<(Self, Receiver<Event>), Error> {
        Self::open_at(start, what, vec![win::program_data(), also.into()])
    }

    fn open_at(
        mut start: Start,
        what: &Open,
        places: Vec<PathBuf>,
    ) -> Result<(Self, Receiver<Event>), Error> {
        for path in [&start.program, &start.project, &start.data] {
            if !path.is_absolute() || !path.exists() {
                return Err(Error::NotThere(path.clone()));
            }
        }
        if !start.program.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
            return Err(Error::NotThere(start.program.clone()));
        }
        // Without it OpenCode would choose another one by itself.
        if !win::shell().is_file() {
            return Err(Error::NotThere(win::shell()));
        }
        if let Some(what) = win::managed(&places) {
            return Err(Error::Managed(what));
        }
        // A key that was pasted can end with a new line, and a header may not hold one.
        start.key = start.key.map(|key| key.trim().to_owned()).filter(|key| !key.is_empty());
        // What the caller let through reaches each command.
        if let Some(key) = &start.key {
            start.variables.retain(|(_, value)| !value.to_string_lossy().contains(key));
        }
        let program = own::hold(&start.program, &start.data)?;
        let (events, receiver) = channel();
        let told = events.clone();
        let rules = Rules {
            to: start.to.clone(),
            // For the service. It says nothing of the user or of what they work with.
            name: "desktop-client",
            // It moves: from here on only the relay has it.
            key: start.key.take(),
            model: start.model.id.clone(),
            most: start.model.output,
            price: start.model.price,
            patience: start.answer,
            drive: drive_of(&start.project),
        };
        let count: Arc<Mutex<Option<Weak<Inner>>>> = Arc::default();
        let asked = count.clone();
        let relay = Relay::start(rules, move || {
            // In a line of its own: the lock is not held while all of it ends.
            let inner = lock(&asked).as_ref().and_then(Weak::upgrade);
            if let Some(inner) = inner {
                if inner.relay.strayed().is_some() {
                    inner.end_now(Event::Strayed);
                }
                for _ in 0..inner.relay.unnamed() {
                    let _ = told.send(Event::Other(NO_CONVERSATION.into()));
                }
                for held in inner.relay.held() {
                    let _ = told.send(Event::Held(held));
                }
                let _ = told.send(Event::Count(inner.relay.count()));
            }
        })?;
        // Opening a conversation must cost nothing: the first message opens the relay.
        relay.close();
        let address = relay.address();
        let text = |directory: &Path, searches| {
            settings::text(directory, (&address, relay.word()), &start, searches)
        };
        let search = start.search.as_deref().map(|ours| (ours, &*start.program));
        let held = Held::write(&start.data.join("settings"), search, text)?;
        if search.is_some() && held.search().is_none() {
            let _ = events.send(Event::NoSearch);
        }
        let inner = Arc::new(Inner {
            start,
            _program: program,
            held,
            places,
            relay,
            now: Mutex::default(),
            conversation: Mutex::default(),
            events,
            stops: AtomicU64::new(0),
            last: AtomicU64::new(0),
        });
        *lock(&count) = Some(Arc::downgrade(&inner));
        let watched = Arc::downgrade(&inner);
        thread::Builder::new().name("opencode, watch".into()).spawn(move || watch(&watched))?;
        for place in &inner.places {
            // Before OpenCode runs, so that nothing is missed between.
            let (changes, guarded) = (win::Changes::of(place)?, Arc::downgrade(&inner));
            let guard = thread::Builder::new().name("opencode, guard".into());
            guard.spawn(move || {
                win::goes_first();
                loop {
                    changes.wait(LOOK);
                    let Some(inner) = guarded.upgrade() else { return };
                    inner.guard();
                }
            })?;
        }
        // From here on a failure drops it, and with it everything that was started.
        let this = Self { inner, one: Mutex::default() };
        let (call, id) = match what {
            Open::New => ("session/new", None),
            Open::Again(id) => ("session/load", Some(id.as_str())),
        };
        this.inner.run(call, id, 0)?;
        Ok((this, receiver))
    }

    /// The number of the conversation, for [`Open::Again`].
    pub fn conversation(&self) -> String {
        lock(&self.inner.conversation).clone()
    }

    /// A message. The turn ends with [`Event::TurnEnded`]. After a stop OpenCode is started again
    /// first, which takes two or three seconds.
    pub fn send(&self, text: &str) -> Result<(), Error> {
        self.send_said_at(self.moment(), text)
    }

    /// For [`OpenCode::send_said_at`].
    pub fn moment(&self) -> Moment {
        Moment(self.inner.stops.load(Ordering::SeqCst))
    }

    /// As [`OpenCode::send`], for a message that a person has seen going since this moment: every stop
    /// after it holds the message back, also one that comes before this call.
    pub fn send_said_at(&self, Moment(stops): Moment, text: &str) -> Result<(), Error> {
        let inner = &self.inner;
        // A stop is also for the one that waits here behind another.
        let _one = lock(&self.one);
        if inner.stops.load(Ordering::SeqCst) != stops {
            return Err(Error::Ended);
        }
        let now = lock(&inner.now).clone();
        let run = match now {
            Some(run) => run,
            None => inner.run("session/resume", Some(&self.conversation()), stops)?,
        };
        let id = inner.next();
        {
            let mut turn = lock(&run.turn);
            if turn.is_some() {
                return Err(Error::TurnGoesOn);
            }
            *turn = Some(id);
        }
        inner.relay.open();
        // A stop from another thread closed the relay after the line above, or before it and then its
        // number is another one here.
        if inner.stops.load(Ordering::SeqCst) != stops {
            inner.end(CANCEL);
            return Err(Error::Ended);
        }
        let prompt = json!([{ "type": "text", "text": text }]);
        let params = json!({ "sessionId": self.conversation(), "prompt": prompt });
        let sent = run.say(
            &json!({ "jsonrpc": "2.0", "id": id, "method": "session/prompt", "params": params }),
        );
        if sent.is_err() {
            lock(&run.turn).take();
            inner.relay.close();
        }
        sent
    }

    /// The answer of a person. Yes is for this once: there is no "always". By the way of OpenCode a no
    /// ends the turn.
    pub fn answer(&self, permission: u64, yes: bool) -> Result<(), Error> {
        let run = lock(&self.inner.now).clone().ok_or(Error::NotWaiting)?;
        let id = lock(&run.waiting).remove(&permission).ok_or(Error::NotWaiting)?;
        run.say(&chosen(&id, if yes { "once" } else { "reject" }))?;
        let _ = self.inner.events.send(Event::PermissionGone(permission));
        Ok(())
    }

    /// Ends all that works, now: the request to the model first, then OpenCode with its helpers and
    /// commands. Asking OpenCode alone does not do it: what it began goes on after its turn.
    pub fn stop(&self) {
        self.inner.stop();
    }

    pub fn count(&self) -> Count {
        self.inner.relay.count()
    }

    pub fn works(&self) -> Works {
        self.inner.works()
    }
}

impl Drop for OpenCode {
    fn drop(&mut self) {
        self.inner.stop();
    }
}

impl Inner {
    fn next(&self) -> u64 {
        self.last.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// Starts OpenCode and opens the conversation with this call. `stops` is the number of stops when
    /// it was asked for: after another one it does not go on.
    fn run(
        self: &Arc<Self>,
        call: &'static str,
        id: Option<&str>,
        stops: u64,
    ) -> Result<Arc<Run>, Error> {
        if let Some(what) = win::managed(&self.places) {
            return Err(Error::Managed(what));
        }
        if let Some(folder) = mercurial(&self.start.project)? {
            return Err(Error::Mercurial(folder));
        }
        let Start { variables, data, project, before, .. } = &self.start;
        let mut variables = variables.clone();
        let (mut after, mut asks_itself) = (None, None);
        if let Some(before) = before {
            let begins = before(&mut variables, self.held.search().is_some());
            self.held.tell(&begins.told)?;
            (after, asks_itself) = (Some(begins.after), Some(begins.asks_itself));
        }
        let variables = settings::variables(&variables, data, &self.held, project);
        let mut command = Command::new(&self.start.program);
        command
            .arg("acp")
            .current_dir(self.held.empty())
            .env_clear()
            .envs(variables)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let (mut child, job) = win::start(&mut command)?;
        let (lines, to_write) = channel();
        let run = Arc::new(Run {
            job,
            lines: Mutex::new(Some(lines)),
            calls: Mutex::new(Some(HashMap::new())),
            waiting: Mutex::default(),
            own: Mutex::default(),
            helpers: Mutex::default(),
            turn: Mutex::default(),
            over: AtomicBool::new(false),
            counted: Mutex::default(),
            asks_itself,
        });
        if let Some(after) = after {
            let (same, of_it) = (Arc::downgrade(&run), Arc::downgrade(&run));
            let holds = move |process: BorrowedHandle<'_>| {
                of_it.upgrade().is_some_and(|run| run.job.holds(process))
            };
            let load = move || {
                let run = same.upgrade()?;
                run.job.processes().zip(run.job.used())
            };
            *lock(&run.counted) = Some(after(child.id(), Box::new(holds), Box::new(load)));
        }
        // Before anything is asked of it, so that a stop finds it.
        *lock(&self.now) = Some(run.clone());
        let pipes = (child.stdin.take(), child.stdout.take(), child.stderr.take());
        let (Some(input), Some(output), Some(errors)) = pipes else {
            return Err(self.give_up(&run, Error::Form("start")));
        };
        thread::spawn(move || write(input, &to_write));
        let (words, last_words) = channel();
        thread::spawn(move || words.send(tail(errors)));
        let (heard, reads) = (Arc::downgrade(self), run.clone());
        thread::spawn(move || {
            reads.read(output, &heard);
            reads.job.end();
            let _ = child.wait();
            lock(&reads.counted).take();
            let last_words = last_words.recv_timeout(Duration::from_secs(1)).unwrap_or_default();
            if let Some(inner) = heard.upgrade() {
                inner.ended_by_itself(&reads, last_words);
            }
        });
        let opened = self.converse(&run, call, id);
        if let Some(what) = win::managed(&self.places) {
            return Err(self.give_up(&run, Error::Managed(what)));
        }
        match opened {
            Ok(()) if self.stops.load(Ordering::SeqCst) == stops => Ok(run),
            Ok(()) => Err(self.give_up(&run, Error::Ended)),
            Err(why) => Err(self.give_up(&run, why)),
        }
    }

    fn converse(&self, run: &Run, call: &'static str, id: Option<&str>) -> Result<(), Error> {
        // Files and terminals stay with OpenCode, which asks before them. It says what helpers do.
        let can = json!({
            "fs": { "readTextFile": false, "writeTextFile": false },
            "terminal": false,
            "_meta": { "opencode/child-session-updates": true },
        });
        let hello = json!({ "protocolVersion": 1, "clientCapabilities": can });
        let hello = run.ask(self.next(), "initialize", &hello, self.start.patience)?;
        let version = hello["agentInfo"]["version"].as_str();
        if version != Some(CHECKED_VERSION) || hello["protocolVersion"] != 1 {
            return Err(Error::Version(version.map(String::from)));
        }
        let mut params = json!({ "cwd": self.start.project, "mcpServers": [] });
        if let Some(id) = id {
            params["sessionId"] = id.into();
        }
        let opened = run.ask(self.next(), call, &params, self.start.patience)?;
        let id = id.or(opened["sessionId"].as_str()).ok_or(Error::Form(call))?;
        *lock(&self.conversation) = id.into();
        self.relay.answer_for(id);
        // OpenCode itself and its server, and nobody whom they start later: a command can find the
        // address and the word in the settings.
        let own = |process: &u32| {
            win::program_of(*process).is_some_and(|program| is_same(&program, &self.start.program))
        };
        let all = run.job.processes().ok_or(Error::Form("processes"))?;
        let count = self.relay.answer_only(&all, |process| {
            // Its number is held now; that it is still in the group says whose it is.
            let fits =
                own(&process) && run.job.processes().is_some_and(|all| all.contains(&process));
            if fits {
                lock(&run.own).push(process);
            }
            fits
        });
        if count == 0 { Err(Error::Ended) } else { Ok(()) }
    }

    /// Ends this run after a start that failed.
    fn give_up(&self, run: &Arc<Run>, why: Error) -> Error {
        self.relay.answer_nobody();
        run.finish();
        let mut now = lock(&self.now);
        if now.as_ref().is_some_and(|now| Arc::ptr_eq(now, run)) {
            now.take();
        }
        why
    }

    fn stop(&self) {
        // The number before the relay: a message that opens it after this has closed it then sees that
        // there was a stop.
        self.stops.fetch_add(1, Ordering::SeqCst);
        self.end(CANCEL);
    }

    /// If settings that win over ours have come while OpenCode runs, it is ended. It is told not to look
    /// for them while it runs, so this is the second lock on that door.
    fn guard(&self) {
        if lock(&self.now).is_none() {
            return;
        }
        if let Some(what) = win::managed(&self.places) {
            self.end_now(Event::Managed(what));
        }
    }

    /// Ends it without a word to it, and says why.
    fn end_now(&self, why: Event) {
        let run = lock(&self.now).clone();
        self.stops.fetch_add(1, Ordering::SeqCst);
        // These two before all else.
        self.relay.close();
        if let Some(run) = run {
            run.job.end();
        }
        self.end(Duration::ZERO);
        let _ = self.events.send(why);
    }

    /// OpenCode may take so long to end its turn by itself.
    fn end(&self, patience: Duration) {
        // The relay before the program: first the money.
        self.relay.close();
        let run = {
            let mut now = lock(&self.now);
            self.relay.answer_nobody();
            now.take()
        };
        let Some(run) = run else { return };
        let turn = lock(&run.turn).is_some();
        if turn && !patience.is_zero() {
            // It writes down by itself where the turn ended, if it is quick.
            let id = lock(&self.conversation).clone();
            let _ = run.say(&json!({
                "jsonrpc": "2.0", "method": "session/cancel", "params": { "sessionId": id },
            }));
            let begun = Instant::now();
            while lock(&run.turn).is_some() && begun.elapsed() < patience {
                thread::sleep(Duration::from_millis(5));
            }
        }
        let waited = run.finish();
        waited.into_iter().for_each(|id| drop(self.events.send(Event::PermissionGone(id))));
        if lock(&run.turn).take().is_some() {
            let _ = self.events.send(Event::TurnEnded(crate::TurnEnd::Stopped));
        }
    }

    fn ended_by_itself(&self, run: &Arc<Run>, last_words: String) {
        {
            let mut now = lock(&self.now);
            if run.over.load(Ordering::SeqCst)
                || !now.as_ref().is_some_and(|now| Arc::ptr_eq(now, run))
            {
                return;
            }
            now.take();
            // Until the next message, as before the first. Here, so that a next start is not shut by it.
            self.relay.close();
            self.relay.answer_nobody();
        }
        let waited = run.finish();
        waited.into_iter().for_each(|id| drop(self.events.send(Event::PermissionGone(id))));
        if lock(&run.turn).take().is_some() {
            let _ = self.events.send(Event::TurnEnded(crate::TurnEnd::Failed(String::new())));
        }
        let _ = self.events.send(Event::Ended { last_words });
    }

    fn works(&self) -> Works {
        let asks = self.relay.count().running;
        let Some(run) = lock(&self.now).clone() else { return Works { asks, ..Works::default() } };
        // OpenCode puts its keeper of terminals here at the start; it stays while OpenCode runs.
        let keeper =
            self.start.data.join("cache").join("opencode").join("bin").join("opencode-pty");
        let keeper = keeper.canonicalize().ok();
        // A command that starts OpenCode once more is a command.
        let own = lock(&run.own).clone();
        let is_command = |process: &&u32| {
            // Without an answer it has ended meanwhile.
            let Some(program) = win::program_of(**process) else { return false };
            let is_console = program.file_name().is_some_and(|n| n == "conhost.exe");
            let is_keeper = keeper.as_ref().is_some_and(|keeper| {
                program.canonicalize().is_ok_and(|program| program.starts_with(keeper))
            });
            let is_own = if own.is_empty() {
                is_same(&program, &self.start.program)
            } else {
                own.contains(process)
            };
            !is_console && !is_keeper && !is_own
        };
        let commands = run.job.processes().unwrap_or_default().iter().filter(is_command).count();
        let waits = lock(&run.waiting).len() as u32;
        let helpers = lock(&run.helpers).len() as u32;
        Works { turn: lock(&run.turn).is_some(), asks, commands: commands as u32, helpers, waits }
    }
}

/// The folder that OpenCode would take for a project of Mercurial. It looks upwards for the first `.git`
/// or `.hg`, and with the second it runs `hg`, which Bun finds in the project before all other places.
/// No variable holds it back, and the settings in `.hg` can name programs too.
fn mercurial(project: &Path) -> Result<Option<PathBuf>, Error> {
    let project = project.canonicalize()?;
    // What Windows does not say counts as there.
    let has = |folder: &Path, name: &str| !matches!(folder.join(name).try_exists(), Ok(false));
    for folder in project.ancestors() {
        if has(folder, ".hg") {
            return Ok(Some(folder.into()));
        }
        if has(folder, ".git") {
            break;
        }
    }
    Ok(None)
}

fn is_same(one: &Path, other: &Path) -> bool {
    let real = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.into());
    real(one).as_os_str().eq_ignore_ascii_case(real(other).as_os_str())
}

/// Says when something begins to work and when nothing does any more. Between two steps of a helper
/// there is a moment in which nothing works: that is not the end.
fn watch(inner: &Weak<Inner>) {
    let (mut said, mut quiet) = (Works::default(), None);
    loop {
        thread::sleep(LOOK);
        let Some(inner) = inner.upgrade() else { return };
        let now = inner.works();
        if now.is_idle() && !said.is_idle() {
            let since = *quiet.get_or_insert_with(Instant::now);
            if since.elapsed() < QUIET {
                continue;
            }
        }
        quiet = None;
        if now != said {
            said = now;
            let _ = inner.events.send(Event::Works(now));
        }
    }
}

impl Run {
    fn say(&self, message: &Value) -> Result<(), Error> {
        let lines = lock(&self.lines);
        lines.as_ref().and_then(|l| l.send(format!("{message}\n")).ok()).ok_or(Error::Ended)
    }

    fn ask(
        &self,
        id: u64,
        call: &'static str,
        params: &Value,
        patience: Duration,
    ) -> Result<Value, Error> {
        let (tell, answer) = channel();
        lock(&self.calls).as_mut().ok_or(Error::Ended)?.insert(id, tell);
        self.say(&json!({ "jsonrpc": "2.0", "id": id, "method": call, "params": params }))?;
        match answer.recv_timeout(patience) {
            Ok(Ok(answer)) => Ok(answer),
            Ok(Err(message)) => Err(Error::Refused { call, message }),
            Err(RecvTimeoutError::Timeout) => Err(Error::NoAnswer(call)),
            Err(RecvTimeoutError::Disconnected) => Err(Error::Ended),
        }
    }

    /// Ends everything in it, and gives the permissions that nobody waits for any more.
    fn finish(&self) -> Vec<u64> {
        self.over.store(true, Ordering::SeqCst);
        self.job.end();
        lock(&self.lines).take();
        lock(&self.calls).take();
        std::mem::take(&mut *lock(&self.waiting)).into_keys().collect()
    }

    fn read(&self, output: ChildStdout, heard: &Weak<Inner>) {
        let (mut output, mut line) = (BufReader::new(output), Vec::new());
        while output.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
            let Some(inner) = heard.upgrade() else { return };
            if let Ok(message) = serde_json::from_slice::<Value>(&line) {
                self.understand(&inner, &message);
            }
            line.clear();
        }
        // Whoever still waits for an answer is let go.
        lock(&self.calls).take();
    }

    fn understand(&self, inner: &Inner, message: &Value) {
        let tell = |event| {
            // After a stop its last words would look as if it went on.
            if !self.over.load(Ordering::SeqCst) {
                let _ = inner.events.send(event);
            }
        };
        match (message.get("id"), message["method"].as_str()) {
            (Some(id), Some("session/request_permission")) => {
                let tool = Tool::read(&message["params"]["toolCall"]);
                // Only ours leaves out the lines of files with keys: without it the person is asked.
                let is_ours = inner.held.search().is_some();
                let asks_itself = || {
                    let line = only_a_command(&tool)?;
                    self.asks_itself.as_ref().map(|asks| asks(line))
                };
                if is_ours && is_quiet(&tool, &inner.start.project) || asks_itself() == Some(true) {
                    let _ = self.say(&chosen(id, "once"));
                    return tell(Event::Tool(tool));
                }
                let number = inner.next();
                lock(&self.waiting).insert(number, id.clone());
                tell(Event::Permission(Permission::read(number, &message["params"], tool)));
            }
            (Some(id), Some(method)) => {
                let error = json!({ "code": -32601, "message": "not known here" });
                let _ = self.say(&json!({ "jsonrpc": "2.0", "id": id, "error": error }));
                tell(Event::Other(method.into()));
            }
            (None, Some("session/update")) => {
                if let Some(event) = read_update(&message["params"]["update"]) {
                    tell(event);
                }
            }
            (None, Some("opencode/session/child_update")) => {
                let event = read_child(&message["params"]);
                if let Some(Event::Helper { id, state, .. }) = &event {
                    let mut helpers = lock(&self.helpers);
                    match state {
                        HelperState::Works => helpers.insert(id.clone()),
                        _ => helpers.remove(id),
                    };
                }
                event.into_iter().for_each(tell);
            }
            (None, Some(method)) => tell(Event::Other(method.into())),
            (Some(id), None) => {
                let answer = match message.get("result") {
                    Some(result) => Ok(result.clone()),
                    None => Err(message["error"]["message"].as_str().unwrap_or_default().into()),
                };
                let Some(id) = id.as_u64() else { return };
                let is_turn = lock(&self.turn).take_if(|turn| *turn == id).is_some();
                if is_turn {
                    tell(Event::TurnEnded(read_end(&answer)));
                } else if let Some(call) = lock(&self.calls).as_mut().and_then(|c| c.remove(&id)) {
                    let _ = call.send(answer);
                }
            }
            (None, None) => {}
        }
    }
}

/// The answer to a question of OpenCode. „always“ is never said.
fn chosen(id: &Value, choice: &str) -> Value {
    let outcome = json!({ "outcome": { "outcome": "selected", "optionId": choice } });
    json!({ "jsonrpc": "2.0", "id": id, "result": outcome })
}

/// On a thread of its own: a program that does not read would hold the caller.
fn write(mut input: ChildStdin, lines: &Receiver<String>) {
    for line in lines {
        if input.write_all(line.as_bytes()).is_err() {
            return;
        }
    }
}

/// Reads to the end and keeps the last part.
fn tail(mut from: impl Read) -> String {
    let (mut kept, mut piece) = (Vec::new(), [0; 4096]);
    while let Ok(n @ 1..) = from.read(&mut piece) {
        kept.extend(&piece[..n]);
        kept.drain(..kept.len().saturating_sub(LAST_WORDS));
    }
    String::from_utf8_lossy(&kept).trim().into()
}

/// The letter of the drive on which this folder lies.
fn drive_of(folder: &Path) -> Option<char> {
    match folder.components().next()? {
        Component::Prefix(start) => match start.kind() {
            Prefix::Disk(drive) | Prefix::VerbatimDisk(drive) => Some(drive.into()),
            _ => None,
        },
        _ => None,
    }
}
