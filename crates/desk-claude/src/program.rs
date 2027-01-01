//! One running Claude Code: its process, the lines in both directions, and the requests.

use crate::about::Usage;
use crate::error::Error;
use crate::message::{
    self, Broken, Decision, Event, Permission, RequestId, Unknown, kind_of, no_answer,
};
use crate::picture::{Picture, REQUEST};
use crate::win::{self, Job, Now};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fmt;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::io::{BorrowedHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::process::{ChildStderr, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// The exit code of a program that was ended by [`Claude::end`] or by dropping it.
pub const ENDED_BY_DESK: u32 = 0xDE5C;

/// How long the rest of the group may outlive the program, and the program its output.
const GRACE: u32 = 2_000;
/// The last words on the error output that are kept, in bytes.
const LAST_WORDS: usize = 4 * 1024;
/// The number of the first request; those of the stops follow it.
const FIRST: &str = "desk-0";

/// The numbers of the requests for another mode begin with it.
const MODE: &str = "desk-mode-";

/// Those of the questions about the limits, each with the number of the caller after it.
const USAGE: &str = "desk-usage-";

/// The mode without a screen. DOCUMENTED: `cli-reference` and `headless`, all but one thing: that
/// `stdio` brings the requests for permission to the caller is SOURCE: sdk
/// `_internal/permissions.py`, and 2.1.280 compares with the same word (byte 217614418).
const ARGUMENTS: [&str; 7] = [
    "-p",
    "--input-format",
    "stream-json",
    "--output-format",
    "stream-json",
    "--verbose",
    "--include-partial-messages",
];
/// After the mode.
const ASKED: [&str; 2] = ["--permission-prompt-tool", "stdio"];

/// Everything the program gets. Not `Debug` on purpose: the variables may hold a key, and a
/// log must not.
#[derive(Clone)]
pub struct Start {
    /// The full path of an `.exe`.
    pub program: PathBuf,
    /// What comes before the arguments of Claude Code. Usually nothing.
    pub first_arguments: Vec<OsString>,
    /// The folder of the project.
    pub folder: PathBuf,
    /// The complete list, `CLAUDE_CONFIG_DIR` among them. The program sees these and no others.
    pub variables: Vec<(OsString, OsString)>,
    pub conversation: Conversation,
}

/// The number is a UUID that the caller chooses. DOCUMENTED: `cli-reference`, `--session-id` and
/// `--resume`.
#[derive(Clone, PartialEq, Eq)]
pub enum Conversation {
    New(String),
    GoOn(String),
}

/// Who approves what Claude Code wants to do. **There is no third:** no other mode of Claude Code can
/// be asked for through this library, `bypassPermissions` and `dontAsk` among them.
///
/// DOCUMENTED: `permission-modes` and `cli-reference`, read on 2026-12-30, for the names. It is always
/// said at the start: what Claude Code takes by itself has changed between versions, and a
/// conversation that goes on does not bring its mode back (`sessions`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    /// The person. `manual` is also in the help of 2.1.280, and `default` is its older name.
    #[default]
    Asks,
    /// Claude Code by itself, with a check by another model. What it still wants a person for
    /// comes as [`Event::Permission`]. Where it cannot be had Claude Code starts in `manual`.
    Auto,
}

impl Mode {
    /// The value of `--permission-mode`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Asks => "manual",
            Self::Auto => "auto",
        }
    }

    /// Whether Claude Code means this one by the name that it gives.
    pub fn is(self, name: &str) -> bool {
        name == self.name() || self == Self::Asks && name == "default"
    }
}

/// What a person chose for the start. DOCUMENTED: `cli-reference`, `--model` and `--effort`, read
/// on 2026-12-29. Claude Code looks at the model only with the first request, and says then that
/// there is something wrong with it (`model-config`).
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Choice {
    /// A short name such as `opus`, or a full one.
    pub model: Option<String>,
    /// `low`, `medium`, `high`, `xhigh`, `max` or `ultracode`.
    pub effort: Option<String>,
    pub mode: Mode,
}

impl Choice {
    fn arguments(&self) -> Result<Vec<&str>, Error> {
        let mut all = vec![];
        for (option, name) in [("--model", &self.model), ("--effort", &self.effort)] {
            let Some(name) = name else { continue };
            let odd = |c: char| c.is_whitespace() || c.is_control();
            if name.is_empty() || name.len() > 200 || name.starts_with('-') || name.contains(odd) {
                return Err(Error::NotAName);
            }
            all.extend([option, name]);
        }
        Ok(all)
    }
}

/// What Windows says about the program when it is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Alive,
    Ended(u32),
    Unknown,
}

#[derive(Clone, PartialEq, Eq)]
pub struct End {
    /// `None` when Windows gave no answer.
    pub code: Option<u32>,
    /// The end of what the program wrote on its error output. For the window, not for a log.
    pub last_words: String,
}

impl End {
    /// Claude Code was to go on with a conversation that it does not have any more. DOCUMENTED:
    /// `errors`, "No conversation found with the session ID", for the words and the code 1; that
    /// they come on the error output is of `agent-sdk/typescript`, "startup_failure_reason".
    pub fn lost_the_conversation(&self) -> bool {
        self.code == Some(1) && self.last_words.contains("No conversation found with session ID")
    }
}

impl fmt::Debug for End {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "End {{ code: {:?} }}", self.code)
    }
}

/// A request of Claude Code that has no answer yet.
enum Waiting {
    Permission(Box<Permission>),
    /// Of a kind that the library has no answer for.
    Unknown(RequestId),
}

impl Waiting {
    fn id(&self) -> &RequestId {
        match self {
            Self::Permission(asked) => &asked.id,
            Self::Unknown(id) => id,
        }
    }
}

struct Shared {
    job: Job,
    process: OwnedHandle,
    /// Lines for the program. Without it the program sees the end of its input.
    lines: Mutex<Option<Sender<String>>>,
    waiting: Mutex<Vec<Waiting>>,
    /// The requests of the library that have no answer yet.
    asked: Mutex<Vec<String>>,
    unknown: Mutex<BTreeMap<String, u64>>,
}

/// A running Claude Code with one conversation. Dropping it ends the program and everything it
/// started.
pub struct Claude {
    shared: Arc<Shared>,
    id: u32,
    /// Of the requests after the first.
    requests: AtomicU64,
}

/// A poisoned lock only means that another thread panicked; what it holds is sound.
fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Claude {
    /// Starts the program and sends the first request, whose answer comes as
    /// [`Event::Greeting`]. It waits for nothing: a text can be sent at once. The receiver gives
    /// all events and must be read: they gather in memory until then.
    pub fn start(what: &Start) -> Result<(Self, Receiver<Event>), Error> {
        Self::start_with(what, &Choice::default())
    }

    /// The same, with a model, an effort and a mode that a person chose.
    pub fn start_with(what: &Start, choice: &Choice) -> Result<(Self, Receiver<Event>), Error> {
        check(what)?;
        let chosen = choice.arguments()?;
        let mut command = Command::new(&what.program);
        command
            .args(&what.first_arguments)
            .args(ARGUMENTS)
            .args(["--permission-mode", choice.mode.name()])
            .args(ASKED)
            .args(match &what.conversation {
                Conversation::New(number) => ["--session-id", number],
                Conversation::GoOn(number) => ["--resume", number],
            })
            .args(chosen)
            .current_dir(&what.folder)
            .env_clear()
            .envs(what.variables.iter().map(|(name, value)| (name, value)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let (mut child, job) =
            win::start(&mut command).map_err(|e| Error::Windows(e.raw_os_error()))?;
        let pipes = (child.stdin.take(), child.stdout.take(), child.stderr.take());
        let (Some(input), Some(output), Some(errors)) = pipes else {
            return Err(Error::Windows(None));
        };
        let (lines, to_write) = channel();
        let (events, receiver) = channel();
        let id = child.id();
        let shared = Arc::new(Shared {
            job,
            process: child.into(),
            lines: Mutex::new(Some(lines)),
            waiting: Mutex::default(),
            asked: Mutex::default(),
            unknown: Mutex::default(),
        });
        // Without hooks. The source sends it first too, and waits for the answer.
        let first = json!({ "subtype": "initialize", "hooks": null });
        shared.ask(FIRST.into(), first)?;
        std::thread::spawn(move || write(input, &to_write));
        let watched = Arc::clone(&shared);
        std::thread::spawn(move || watched.follow());
        let reading = Arc::clone(&shared);
        std::thread::spawn(move || reading.read(output, errors, &events));
        Ok((Self { shared, id, requests: AtomicU64::new(0) }, receiver))
    }

    /// The number of the process in Windows.
    pub fn id(&self) -> u32 {
        self.id
    }

    /// Sends a text. During a turn Claude Code takes it into that turn or keeps it for the next.
    /// DOCUMENTED: `agent-sdk/typescript`, `priority`. A text that begins with `/` is a command
    /// to it, and `@` before a path gives it the file.
    pub fn send(&self, text: &str) -> Result<(), Error> {
        if text.trim().is_empty() {
            return Err(Error::NoWords);
        }
        self.shared.send(&message::user(text.into()))
    }

    /// Sends a text with pictures. `number` is a UUID by which Claude Code names the message when
    /// it is asked to stop. Without a picture and a number it is the same as [`Claude::send`].
    /// DOCUMENTED: `agent-sdk/streaming-vs-single-mode`, for the parts; `agent-sdk/typescript`,
    /// "SDKUserMessage", for the number.
    pub fn send_parts(
        &self,
        text: &str,
        pictures: &[Picture],
        number: Option<&str>,
    ) -> Result<(), Error> {
        let words = !text.trim().is_empty();
        if !words && pictures.is_empty() {
            return Err(Error::NoWords);
        }
        if number.is_some_and(|n| !is_a_number(n)) {
            return Err(Error::NotANumber);
        }
        if text.len() + pictures.iter().map(Picture::length).sum::<usize>() >= REQUEST {
            return Err(Error::TooLarge);
        }
        let mut line = message::user(if pictures.is_empty() {
            text.into()
        } else {
            let text = words.then(|| json!({ "type": "text", "text": text }));
            text.into_iter().chain(pictures.iter().map(Picture::block)).collect()
        });
        if let Some(number) = number {
            line["uuid"] = number.into();
        }
        self.shared.send(&line)
    }

    /// Asks Claude Code to stop the turn. The program goes on. SOURCE: sdk `_internal/query.py`,
    /// `interrupt`; 2.1.280 holds the same name.
    pub fn stop(&self) -> Result<(), Error> {
        self.interrupt(json!({ "subtype": "interrupt" }))
    }

    /// The same, and what was sent in the middle of the turn and is not read yet does not start a
    /// new one. Only messages with a number are named in the answer. DOCUMENTED:
    /// `agent-sdk/typescript`, "SDKControlInterruptResponse", `cancel_queued`: from 2.1.219; an
    /// older version ignores it.
    pub fn stop_all(&self) -> Result<(), Error> {
        self.interrupt(json!({ "subtype": "interrupt", "cancel_queued": true }))
    }

    fn interrupt(&self, what: Value) -> Result<(), Error> {
        self.shared.ask(format!("desk-{}", self.next()), what)
    }

    /// Asks Claude Code to change who approves, at once and in the same conversation. It has changed
    /// only when [`Event::ModeAnswered`] says so. DOCUMENTED: `agent-sdk/permissions`,
    /// "setPermissionMode", read on 2026-12-30: "takes effect immediately"; the line is SOURCE: sdk
    /// `_internal/query.py`, `set_permission_mode`.
    pub fn set_mode(&self, mode: Mode) -> Result<(), Error> {
        let what = json!({ "subtype": "set_permission_mode", "mode": mode.name() });
        self.shared.ask(format!("{MODE}{}", self.next()), what)
    }

    /// Asks how much of the limits of the account is used. The answer comes with the same `number`, as
    /// [`Event::UsageAnswered`]; nothing says how long it may take, or that it may be asked for in the
    /// middle of a turn. No message goes to the model. SOURCE: `sdk.d.ts` of
    /// `@anthropic-ai/claude-agent-sdk` 0.3.358, `SDKControlGetUsageRequest`, called experimental there:
    /// from 2.1.169. Without `skip_behaviors` Claude Code looks through the conversations on the disk.
    pub fn ask_usage(&self, number: u64) -> Result<(), Error> {
        let what = json!({ "subtype": "get_usage", "skip_behaviors": true });
        self.shared.ask(format!("{USAGE}{number}"), what)
    }

    fn next(&self) -> u64 {
        self.requests.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// The requests for permission that wait for a decision, the oldest first.
    pub fn waiting(&self) -> Vec<Permission> {
        let waiting = lock(&self.shared.waiting);
        let permission =
            |w: &Waiting| if let Waiting::Permission(p) = w { Some((**p).clone()) } else { None };
        waiting.iter().filter_map(permission).collect()
    }

    /// Gives the decision of a person. Nothing in the library calls this.
    pub fn answer(&self, id: &RequestId, decision: &Decision) -> Result<(), Error> {
        match decision {
            Decision::Refuse(words) if words.trim().is_empty() => return Err(Error::NoWords),
            Decision::AllowWith(input) if !input.is_object() => return Err(Error::NotAnInput),
            _ => {}
        }
        self.shared.settle(id, |waiting| match waiting {
            Waiting::Permission(asked) => Some(asked.answer(decision)),
            Waiting::Unknown(_) => None,
        })
    }

    /// Says to Claude Code that a request of an unknown kind has no answer here, in the words of
    /// the caller. Nothing in the library calls this.
    pub fn cannot_answer(&self, id: &RequestId, words: &str) -> Result<(), Error> {
        if words.trim().is_empty() {
            return Err(Error::NoWords);
        }
        self.shared.settle(id, |waiting| match waiting {
            Waiting::Permission(_) => None,
            Waiting::Unknown(id) => Some(no_answer(id, words)),
        })
    }

    /// How many lines the library did not understand, by their name; `not JSON` among them.
    pub fn unknown(&self) -> BTreeMap<String, u64> {
        lock(&self.shared.unknown).clone()
    }

    pub fn state(&self) -> State {
        match win::wait(&self.shared.process, 0) {
            Now::Runs => State::Alive,
            Now::Ended(code) => State::Ended(code),
            Now::NoAnswer => State::Unknown,
        }
    }

    /// Whether this process is Claude Code itself, or anything that it started. Asked of Windows
    /// now; when it gives no answer: no. The caller opens the handle, for
    /// `PROCESS_QUERY_LIMITED_INFORMATION`, and keeps it open: the number of a process that has
    /// ended can be given to another.
    pub fn holds(&self, process: BorrowedHandle<'_>) -> bool {
        self.shared.job.holds(process)
    }

    /// The numbers of the processes that run in its group, and the processor time of all that was
    /// ever in it. Nothing when Windows gives no answer.
    pub fn load(&self) -> Option<(Vec<u32>, Duration)> {
        self.shared.job.list().zip(self.shared.job.used())
    }

    /// Closes the input, so that the program ends by itself, and ends it if it does not do so in
    /// time. [`Event::Ended`] follows. A request that waits is then cancelled by Claude Code
    /// itself, and work in the background can hold the program for minutes. DOCUMENTED:
    /// `headless`.
    pub fn close(&self, longest: Duration) {
        lock(&self.shared.lines).take();
        // The largest number means "without a limit" to Windows.
        let millis = longest.as_millis().min(u128::from(u32::MAX - 1)) as u32;
        if win::wait(&self.shared.process, millis) == Now::Runs {
            self.end();
        }
    }

    /// Ends the program and everything it started, without asking them.
    pub fn end(&self) {
        self.shared.job.end(ENDED_BY_DESK);
    }
}

impl Drop for Claude {
    fn drop(&mut self) {
        self.end();
    }
}

impl Shared {
    fn send(&self, line: &Value) -> Result<(), Error> {
        let lines = lock(&self.lines);
        lines.as_ref().and_then(|l| l.send(format!("{line}\n")).ok()).ok_or(Error::Ended)
    }

    /// A request of the library, whose answer comes as an event.
    fn ask(&self, id: String, what: Value) -> Result<(), Error> {
        let line = message::request(&id, what);
        // Known before it is sent: the answer can be quick.
        lock(&self.asked).push(id);
        self.send(&line)
    }

    /// Answers a request that waits, once. It goes on waiting if `answer` has nothing for it or
    /// if it cannot be sent. Only what a caller decided comes here.
    fn settle(
        &self,
        id: &RequestId,
        answer: impl FnOnce(&Waiting) -> Option<Value>,
    ) -> Result<(), Error> {
        if lock(&self.lines).is_none() {
            return Err(Error::Ended);
        }
        let mut waiting = lock(&self.waiting);
        let at = waiting.iter().position(|w| w.id() == id).ok_or(Error::NotWaiting)?;
        let line = answer(&waiting[at]).ok_or(Error::NotWaiting)?;
        self.send(&line)?;
        waiting.remove(at);
        Ok(())
    }

    /// Waits for the end of the program and then ends what it left behind, which could keep
    /// the output open for ever.
    fn follow(&self) {
        win::wait(&self.process, u32::MAX);
        std::thread::sleep(Duration::from_millis(GRACE.into()));
        self.job.end(ENDED_BY_DESK);
    }

    fn read(&self, output: ChildStdout, errors: ChildStderr, events: &Sender<Event>) {
        let last_words = std::thread::spawn(move || tail(errors));
        let mut output = BufReader::new(output);
        let (mut line, mut number) = (Vec::new(), 0);
        // Nobody may be listening any more; the reading goes on, so that the program is not held.
        while output.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
            number += 1;
            if let Some(event) = self.understand(line.trim_ascii(), number) {
                let _ = events.send(event);
            }
            line.clear();
        }
        let mut now = win::wait(&self.process, GRACE);
        if now == Now::Runs {
            // It cannot be heard any more.
            self.job.end(ENDED_BY_DESK);
            now = win::wait(&self.process, GRACE);
        }
        lock(&self.lines).take();
        lock(&self.waiting).clear();
        let end = End {
            code: if let Now::Ended(code) = now { Some(code) } else { None },
            last_words: last_words.join().unwrap_or_default(),
        };
        let _ = events.send(Event::Ended(end));
    }

    /// `None` only for an empty line, and for a withdrawal of what does not wait.
    fn understand(&self, line: &[u8], number: u64) -> Option<Event> {
        if line.is_empty() {
            return None;
        }
        let Ok(message) = serde_json::from_slice::<Value>(line) else {
            self.count("not JSON");
            let text = String::from_utf8_lossy(line).into_owned();
            return Some(Event::Broken(Broken { number, text }));
        };
        Some(match message["type"].as_str() {
            Some("control_request") => self.asked_by_claude(message),
            Some("control_response") => self.answered(message),
            Some("control_cancel_request") => {
                let id = message["request_id"].as_str().map(|id| RequestId(id.into()));
                let Some(id) = id else { return Some(self.not_understood(message, None)) };
                let mut waiting = lock(&self.waiting);
                let at = waiting.iter().position(|w| *w.id() == id)?;
                waiting.remove(at);
                Event::Withdrawn(id)
            }
            _ => message::read(message).unwrap_or_else(|line| self.not_understood(line, None)),
        })
    }

    /// Writes the request down and gives it to the caller. Nothing is answered here.
    fn asked_by_claude(&self, message: Value) -> Event {
        let Some(id) = message["request_id"].as_str().map(|id| RequestId(id.into())) else {
            return self.not_understood(message, None);
        };
        let (waiting, event) = match Permission::read(&id, &message) {
            Some(asked) => (Waiting::Permission(Box::new(asked.clone())), Event::Permission(asked)),
            None => (Waiting::Unknown(id.clone()), self.not_understood(message, Some(id))),
        };
        lock(&self.waiting).push(waiting);
        event
    }

    fn answered(&self, message: Value) -> Event {
        let mut asked = lock(&self.asked);
        let id = message["response"]["request_id"].as_str();
        let Some(at) = asked.iter().position(|a| Some(&**a) == id) else {
            drop(asked);
            return self.not_understood(message, None);
        };
        let answer = message::answer(&message);
        let id = asked.remove(at);
        if let Some(number) = id.strip_prefix(USAGE).and_then(|number| number.parse().ok()) {
            // It holds what the session costs and more of the account: from here on only the limits.
            return Event::UsageAnswered(number, Usage::read(&answer));
        }
        match &*id {
            FIRST => Event::Greeting(answer),
            id if id.starts_with(MODE) => Event::ModeAnswered(answer),
            _ => Event::StopAnswered(answer),
        }
    }

    fn count(&self, kind: &str) {
        *lock(&self.unknown).entry(kind.into()).or_default() += 1;
    }

    fn not_understood(&self, line: Value, request: Option<RequestId>) -> Event {
        let kind = kind_of(&line);
        self.count(&kind);
        Event::Unknown(Unknown { kind, request, line })
    }
}

fn check(what: &Start) -> Result<(), Error> {
    if !is_full(&what.program) {
        return Err(Error::ProgramNotAFullPath);
    }
    if !what.program.is_file() {
        return Err(Error::ProgramMissing);
    }
    if !what.program.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
        return Err(Error::NotAnExe);
    }
    if !is_full(&what.folder) {
        return Err(Error::FolderNotAFullPath);
    }
    if !what.folder.is_dir() {
        return Err(Error::FolderMissing);
    }
    let (Conversation::New(number) | Conversation::GoOn(number)) = &what.conversation;
    if !is_a_number(number) {
        return Err(Error::NotANumber);
    }
    Ok(())
}

/// A UUID in its usual form, so that it can be no option and no name.
fn is_a_number(text: &str) -> bool {
    text.len() == 36
        && text.bytes().enumerate().all(|(at, b)| match at {
            8 | 13 | 18 | 23 => b == b'-',
            _ => b.is_ascii_hexdigit(),
        })
}

/// With a drive or a share, so that it means the same from every folder.
fn is_full(path: &Path) -> bool {
    path.is_absolute() && !path.as_os_str().to_string_lossy().starts_with(r"\\?\")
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
