//! One running server: its process, the lines in both directions, and the calls.

use crate::error::Error;
use crate::known::is_newer;
use crate::message::{
    Account, Approval, Asked, Conversation, Decision, Event, Found, Limit, Message, Model, Named,
    Question, RESOLVED, RequestId, Rules, Settings, Skill, Unknown, is_full, login_refused,
    read_notification, version,
};
use crate::past::{PAST_PAGE, PastPage, PastTalk};
use crate::review::Target;
use crate::win::{self, Job, Now};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::io::{BorrowedHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::process::{ChildStderr, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// The versions of Codex, without the last number, whose own description was compared with
/// this library. After an update: run `cargo test --test description`, then add the new one.
pub const CHECKED_VERSIONS: [(u32, u32); 1] = [(0, 180)];

/// The exit code of a server that was ended by [`Codex::end`] or by dropping it.
pub const ENDED_BY_DESK: u32 = 0xDE5C;

/// How long the rest of the group may outlive the server, and the server its output.
const GRACE: u32 = 2_000;
/// The last words on the error output that are kept, in bytes.
const LAST_WORDS: usize = 4 * 1024;

/// Everything the server gets. Not `Debug` on purpose: the variables may hold a key, and a
/// log must not.
#[derive(Clone)]
pub struct Start {
    /// The full path of an `.exe`: `codex.exe`, or `node.exe` when npm installed Codex.
    pub program: PathBuf,
    /// What comes before `app-server`, such as the script that `node.exe` runs.
    pub first_arguments: Vec<OsString>,
    pub folder: PathBuf,
    /// The complete list, `CODEX_HOME` among them. The server sees these and no others.
    pub variables: Vec<(OsString, OsString)>,
    /// How long a call waits for its answer. The first start of a Codex can take 10 seconds.
    pub patience: Duration,
}

/// How the program presents itself to Codex, which passes the name on to OpenAI. The name
/// is short and plain, like `project-desk`, without a `/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Me {
    pub name: String,
    pub title: String,
    pub version: String,
}

/// What Windows says about the server when it is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Alive,
    Ended(u32),
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct End {
    /// `None` when Windows gave no answer.
    pub code: Option<u32>,
    /// The end of what the server wrote on its error output. For the window, not for a log.
    pub last_words: String,
}

/// A request of Codex that has no answer yet.
enum Waiting {
    Approval(Approval),
    Question(Question),
    /// Of a kind that the library cannot answer.
    Unknown(RequestId),
}

impl Waiting {
    fn id(&self) -> &RequestId {
        match self {
            Self::Approval(approval) => &approval.id,
            Self::Question(question) => &question.id,
            Self::Unknown(id) => id,
        }
    }
}

type Answer = Result<Value, (i64, String)>;

struct Shared {
    job: Job,
    process: OwnedHandle,
    /// The calls that wait for an answer. `None` once the server has ended.
    calls: Mutex<Option<HashMap<u64, Sender<Answer>>>>,
    waiting: Mutex<Vec<Waiting>>,
    unknown: Mutex<BTreeMap<String, u64>>,
    /// The turns that failed because Codex no longer takes the login.
    refused: Mutex<HashSet<String>>,
    /// What Codex said last of the model and the effort, by conversation.
    settings: Mutex<HashMap<String, Settings>>,
}

/// A running server. Dropping it ends the server and everything it started.
pub struct Codex {
    shared: Arc<Shared>,
    process_id: u32,
    /// Lines for the server. Without it the server sees the end of its input.
    lines: Mutex<Option<Sender<String>>>,
    last_id: AtomicU64,
    patience: Duration,
    version: (u32, u32, u32),
}

/// A poisoned lock only means that another thread panicked; what it holds is sound.
fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Codex {
    /// Starts `app-server` and makes the first exchange. The receiver gives all events and
    /// must be read: they gather in memory until then.
    pub fn start(what: &Start, me: &Me) -> Result<(Self, Receiver<Event>), Error> {
        Self::start_as(what, me, false)
    }

    /// As [`Codex::start`]. With `let_in` a version that is [newer](crate::is_newer) than those that were tried
    /// starts too: only when the person has let in exactly this file, after [`is_known`](crate::is_known) has
    /// said that its messages are the ones of this library.
    pub fn start_as(what: &Start, me: &Me, let_in: bool) -> Result<(Self, Receiver<Event>), Error> {
        check(what)?;
        let mut command = Command::new(&what.program);
        command
            .args(&what.first_arguments)
            .arg("app-server")
            .current_dir(&what.folder)
            .env_clear()
            .envs(what.variables.iter().map(|(name, value)| (name, value)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let (mut child, job) =
            win::start(&mut command).map_err(|e| Error::Windows(e.to_string()))?;
        let pipes = (child.stdin.take(), child.stdout.take(), child.stderr.take());
        let (Some(input), Some(output), Some(errors)) = pipes else {
            return Err(Error::Windows("the server has no pipes".into()));
        };
        let process_id = child.id();
        let shared = Arc::new(Shared {
            job,
            process: child.into(),
            calls: Mutex::new(Some(HashMap::new())),
            waiting: Mutex::default(),
            unknown: Mutex::default(),
            refused: Mutex::default(),
            settings: Mutex::default(),
        });
        let (lines, to_write) = channel();
        let (events, receiver) = channel();
        std::thread::spawn(move || write(input, &to_write));
        let watched = Arc::clone(&shared);
        std::thread::spawn(move || watched.follow());
        let reading = Arc::clone(&shared);
        std::thread::spawn(move || reading.read(output, errors, &events));

        let mut codex = Self {
            shared,
            process_id,
            lines: Mutex::new(Some(lines)),
            last_id: AtomicU64::new(0),
            patience: what.patience,
            version: (0, 0, 0),
        };
        let client = json!({ "name": me.name, "title": me.title, "version": me.version });
        let answer = match codex.call("initialize", json!({ "clientInfo": client })) {
            // The reader gives the end as its last event.
            Err(Error::Ended) => {
                let end = receiver.iter().find_map(|event| match event {
                    Event::Ended(end) => Some(end),
                    _ => None,
                });
                return Err(end.map_or(Error::Ended, Error::DidNotStart));
            }
            other => other?,
        };
        codex.version = version(&answer)?;
        let (major, minor, patch) = codex.version;
        let named = format!("{major}.{minor}.{patch}");
        if !codex.is_tried() && !(let_in && is_newer(&named)) {
            return Err(Error::Version(Some(named)));
        }
        codex.send(&json!({ "method": "initialized" }))?;
        Ok((codex, receiver))
    }

    /// The version that the server gave in the first exchange.
    pub fn version(&self) -> (u32, u32, u32) {
        self.version
    }

    /// Whether the library was tried with this version. When not, the person has let it in.
    pub fn is_tried(&self) -> bool {
        CHECKED_VERSIONS.contains(&(self.version.0, self.version.1))
    }

    /// Who is logged in, as Codex has it on this computer. It asks for no new token.
    pub fn account(&self) -> Result<Account, Error> {
        self.account_with_answer().map(|(account, _)| account)
    }

    /// As [`Codex::account`], with the whole answer beside it, as the JSON text that Codex
    /// gave: for a check that must see also what [`Account`] leaves out. It holds an email.
    pub fn account_with_answer(&self) -> Result<(Account, String), Error> {
        const CALL: &str = "account/read";
        let answer = self.call(CALL, json!({}))?;
        let account = Account::read(&answer).ok_or(Error::Form(CALL))?;
        Ok((account, answer.to_string()))
    }

    /// Whether this turn failed because Codex no longer takes the login. It is known when
    /// [`Event::TurnEnded`] comes with [`TurnEnd::Failed`](crate::TurnEnd::Failed).
    pub fn login_refused(&self, turn: &str) -> bool {
        lock(&self.shared.refused).contains(turn)
    }

    pub fn new_conversation(&self, rules: &Rules) -> Result<Conversation, Error> {
        self.conversation("thread/start", rules, rules.params())
    }

    /// Opens an earlier conversation of the same profile, with its earlier turns.
    pub fn resume(&self, conversation: &str, rules: &Rules) -> Result<Conversation, Error> {
        let mut params = rules.params();
        params["threadId"] = conversation.into();
        self.conversation("thread/resume", rules, params)
    }

    /// The conversations that Codex holds in its folder and that were held in exactly one of these
    /// folders, not in one below them: the newest first, [`PAST_PAGE`] at once. `after` is
    /// [`PastPage::next`] of the part before. By the source of 0.180.0 Codex leaves out those that
    /// are archived, those of another provider of models, and those that it made by itself or that
    /// `codex exec` made. It reads its disk; no model is asked.
    pub fn past(&self, folders: &[&Path], after: Option<&str>) -> Result<PastPage, Error> {
        const CALL: &str = "thread/list";
        // No folder at all would mean every folder.
        if let Some(bad) = folders.iter().find(|f| !is_full(f)) {
            return Err(Error::NotAFullPath(bad.into()));
        } else if folders.is_empty() {
            return Err(Error::NotAFullPath(PathBuf::new()));
        }
        let folders: Vec<_> = folders.iter().map(|f| f.to_string_lossy()).collect();
        let mut params = json!({ "cwd": folders, "limit": PAST_PAGE, "sortKey": "recency_at" });
        if let Some(after) = after {
            params["cursor"] = after.into();
        }
        PastPage::read(&self.call(CALL, params)?).ok_or(Error::Form(CALL))
    }

    /// Reads one of them from the disk, with its turns, and does not open it: Codex begins
    /// nothing in it and writes nothing down.
    pub fn read_past(&self, conversation: &str) -> Result<PastTalk, Error> {
        const CALL: &str = "thread/read";
        let params = json!({ "threadId": conversation, "includeTurns": true });
        PastTalk::read(&self.call(CALL, params)?).ok_or(Error::Form(CALL))
    }

    fn conversation(
        &self,
        call: &'static str,
        rules: &Rules,
        params: Value,
    ) -> Result<Conversation, Error> {
        if !is_full(&rules.folder) {
            return Err(Error::NotAFullPath(rules.folder.clone()));
        }
        let open = Conversation::read(&self.call(call, params)?).ok_or(Error::Form(call))?;
        if open.reviewer != rules.reviewer {
            return Err(Error::OtherReviewer { conversation: open.id, asked: rules.reviewer });
        }
        Ok(open)
    }

    /// Sends a message and returns the number of the turn. Its events can come before that.
    pub fn start_turn(&self, conversation: &str, text: &str) -> Result<String, Error> {
        self.start_turn_with(conversation, &Message { text: text.into(), ..Message::default() })
    }

    /// As [`Codex::start_turn`], with pictures, skills, a model and an effort. A model or an
    /// effort that Codex does not take is an error, and the turn does not begin.
    pub fn start_turn_with(&self, conversation: &str, what: &Message) -> Result<String, Error> {
        const CALL: &str = "turn/start";
        let answer = self.call(CALL, what.params(conversation))?;
        answer["turn"]["id"].as_str().map(Into::into).ok_or(Error::Form(CALL))
    }

    /// Adds a message to the turn that goes on, with its pictures and skills; the model and the
    /// effort of a turn cannot be changed any more, so those of the message are left out. When
    /// `turn` has ended meanwhile, or cannot take it, Codex refuses and nothing was added.
    pub fn steer(&self, conversation: &str, turn: &str, what: &Message) -> Result<(), Error> {
        let what = Message { model: None, effort: None, ..what.clone() };
        let mut params = what.params(conversation);
        params["expectedTurnId"] = turn.into();
        self.call("turn/steer", params).map(drop)
    }

    /// How much of its limits the account has used, the usual limit first. By the source of
    /// 0.180.0 Codex asks the server of the account for it (`GET …/wham/usage`) and no model. An
    /// account without such limits is refused, or its limit is empty.
    pub fn limits(&self) -> Result<Vec<Limit>, Error> {
        const CALL: &str = "account/rateLimits/read";
        let answer = self.call(CALL, json!({ "excludeResetCreditDetails": true }))?;
        Limit::all(&answer).ok_or(Error::Form(CALL))
    }

    /// The files and folders below this folder whose path has these letters in their order, the
    /// best first and at most 50. The server looks for them on the disk at each call. It also
    /// gives hidden ones, and those that a link leads out of the folder.
    pub fn find_files(&self, folder: &Path, letters: &str) -> Result<Vec<Found>, Error> {
        const CALL: &str = "fuzzyFileSearch";
        if !is_full(folder) {
            return Err(Error::NotAFullPath(folder.into()));
        }
        let params = json!({ "query": letters, "roots": [folder.to_string_lossy()] });
        let answer = self.call(CALL, params)?;
        let files = answer["files"].as_array().ok_or(Error::Form(CALL))?;
        Ok(files.iter().filter_map(Found::read).collect())
    }

    /// The models that this account may choose, in the order of Codex. One that Codex describes
    /// in a way that is not understood is left out.
    pub fn models(&self) -> Result<Vec<Model>, Error> {
        const CALL: &str = "model/list";
        /// So that a server that always has one more page is not asked for ever.
        const PAGES: usize = 20;
        let (mut all, mut params) = (vec![], json!({}));
        for _ in 0..PAGES {
            let answer = self.call(CALL, params)?;
            let page = answer["data"].as_array().ok_or(Error::Form(CALL))?;
            all.extend(page.iter().filter(|m| m["hidden"] != true).filter_map(Model::read));
            let Some(next) = answer["nextCursor"].as_str() else { break };
            params = json!({ "cursor": next });
        }
        Ok(all)
    }

    /// The skills that Codex finds for work in this folder, also those that are switched off.
    pub fn skills(&self, folder: &Path) -> Result<Vec<Skill>, Error> {
        const CALL: &str = "skills/list";
        let answer = self.call(CALL, json!({ "cwds": [folder.to_string_lossy()] }))?;
        let folders = answer["data"].as_array().ok_or(Error::Form(CALL))?;
        let skills = folders.iter().filter_map(|f| f["skills"].as_array()).flatten();
        Ok(skills.filter_map(Skill::read).collect())
    }

    /// Asks Codex to go on from a summary of the conversation. It is a turn of its own, whose
    /// number comes with [`Event::TurnStarted`], and it asks the model.
    pub fn compact(&self, conversation: &str) -> Result<(), Error> {
        self.call("thread/compact/start", json!({ "threadId": conversation })).map(drop)
    }

    /// Asks Codex to review changes, in the same conversation. It is a turn of its own, asks the
    /// model and takes no message; while another one goes on, Codex would break that one off. The
    /// answer is its number, by which [`Event::TurnEnded`] ends it. By the source of 0.180.0
    /// [`Event::TurnStarted`] names another number, that of the reviewer inside; both can be
    /// given to [`Codex::interrupt`]. What was found is in an item `exitedReviewMode`: see
    /// [`Review::read`](crate::Review::read).
    pub fn review(&self, conversation: &str, what: &Target) -> Result<String, Error> {
        const CALL: &str = "review/start";
        let params = what.params(conversation).ok_or(Error::Form(CALL))?;
        let answer = self.call(CALL, params)?;
        answer["turn"]["id"].as_str().map(Into::into).ok_or(Error::Form(CALL))
    }

    /// Whether Codex has a sandbox on this Windows. Without one a conversation that is not to
    /// change everything asks about each command; a review may not ask, so by the source of
    /// 0.180.0 (`core/src/exec_policy.rs`) each of its commands is refused.
    pub fn has_sandbox(&self) -> Result<bool, Error> {
        const CALL: &str = "windowsSandbox/readiness";
        let answer = self.call(CALL, Value::Null)?;
        match answer["status"].as_str() {
            Some("ready" | "updateRequired") => Ok(true),
            Some("notConfigured") => Ok(false),
            _ => Err(Error::Form(CALL)),
        }
    }

    /// What the settings say of who may write in this folder. The answer of Codex has all settings, and
    /// nothing else of it is looked at.
    pub fn named(&self, folder: &Path) -> Result<Named, Error> {
        const CALL: &str = "config/read";
        let what = json!({ "cwd": folder, "includeLayers": true, "excludeOrigins": true });
        let answer = self.call(CALL, what)?;
        let all = answer["config"].as_object().ok_or(Error::Form(CALL))?;
        let mut names = ["sandbox_mode", "default_permissions"].iter().map(|name| all.get(*name));
        let mut named = Named {
            sandbox: names.any(|value| value.is_some_and(|value| !value.is_null())),
            ..Named::default()
        };
        // The strongest first. What was said at this start, and what a project says of itself, is none of the
        // account.
        for layer in answer["layers"].as_array().ok_or(Error::Form(CALL))? {
            let other = ["sessionFlags", "project"].iter().any(|one| layer["name"]["type"] == *one);
            for (folder, how) in layer["config"]["projects"].as_object().into_iter().flatten() {
                let trusted = match how["trust_level"].as_str() {
                    _ if other => continue,
                    Some("trusted") => Some(true),
                    Some("untrusted") => Some(false),
                    _ => None,
                };
                named.projects.entry(folder.clone()).or_insert(trusted);
            }
        }
        Ok(named)
    }

    /// The model and the effort that Codex last told of itself, once it has told them. They can
    /// have changed when [`Event::Rules`] comes.
    pub fn settings(&self, conversation: &str) -> Option<Settings> {
        lock(&self.shared.settings).get(conversation).cloned()
    }

    /// Asks Codex to stop the turn. It has stopped when [`Event::TurnEnded`] comes.
    pub fn interrupt(&self, conversation: &str, turn: &str) -> Result<(), Error> {
        self.call("turn/interrupt", json!({ "threadId": conversation, "turnId": turn })).map(drop)
    }

    /// The approvals that wait for a decision, the oldest first.
    pub fn waiting(&self) -> Vec<Approval> {
        let waiting = lock(&self.shared.waiting);
        waiting
            .iter()
            .filter_map(|w| if let Waiting::Approval(a) = w { Some(a.clone()) } else { None })
            .collect()
    }

    /// Gives the decision of a person. Nothing in the library calls this.
    pub fn answer(&self, id: &RequestId, decision: Decision) -> Result<(), Error> {
        if decision == Decision::Accept
            && self.waiting().iter().any(|a| a.id == *id && !a.can_accept())
        {
            return Err(Error::CannotAccept);
        }
        let approval = self
            .shared
            .take(|w| if let Waiting::Approval(a) = w { a.id == *id } else { false })
            .and_then(|w| if let Waiting::Approval(a) = w { Some(a) } else { None })
            .ok_or(Error::NotWaiting)?;
        self.send(&json!({ "id": id.0, "result": approval.answer(decision) }))?;
        // The answer about permissions has no word for "and stop"; that of a server ends its tool alone.
        let only_no = matches!(
            approval.asked,
            Asked::Permissions(_) | Asked::Tool { .. } | Asked::OfServer { .. }
        );
        if decision == Decision::Cancel && only_no && !approval.turn.is_empty() {
            self.interrupt(&approval.conversation, &approval.turn)?;
        }
        Ok(())
    }

    /// Gives the answers of a person to a [`Question`]: by the `id` of each part, one or more
    /// texts, a chosen label among them. Nothing in the library calls this.
    pub fn reply(
        &self,
        id: &RequestId,
        answers: &BTreeMap<String, Vec<String>>,
    ) -> Result<(), Error> {
        self.shared
            .take(|w| if let Waiting::Question(q) = w { q.id == *id } else { false })
            .ok_or(Error::NotWaiting)?;
        let answers: serde_json::Map<_, _> =
            answers.iter().map(|(part, a)| (part.clone(), json!({ "answers": a }))).collect();
        self.send(&json!({ "id": id.0, "result": { "answers": answers } }))
    }

    /// How many messages the library did not understand, by the name of their method.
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

    /// The number of the process in Windows.
    pub fn process_id(&self) -> u32 {
        self.process_id
    }

    /// Whether this process is the server itself, or anything that it started. Asked of Windows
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

    /// Closes the input, so that the server ends by itself, and ends it if it does not do so
    /// in time. [`Event::Ended`] follows.
    pub fn close(&self, longest: Duration) {
        lock(&self.lines).take();
        // The largest number means "without a limit" to Windows.
        let millis = longest.as_millis().min(u128::from(u32::MAX - 1)) as u32;
        if win::wait(&self.shared.process, millis) == Now::Runs {
            self.end();
        }
    }

    /// Ends the server and everything it started, without asking them.
    pub fn end(&self) {
        self.shared.job.end(ENDED_BY_DESK);
    }

    fn send(&self, message: &Value) -> Result<(), Error> {
        let lines = lock(&self.lines);
        lines.as_ref().and_then(|l| l.send(format!("{message}\n")).ok()).ok_or(Error::Ended)
    }

    fn call(&self, call: &'static str, params: Value) -> Result<Value, Error> {
        let id = self.last_id.fetch_add(1, Ordering::Relaxed) + 1;
        let (sender, answer) = channel();
        lock(&self.shared.calls).as_mut().ok_or(Error::Ended)?.insert(id, sender);
        let sent = self.send(&json!({ "id": id, "method": call, "params": params }));
        let answer = sent.map(|()| answer.recv_timeout(self.patience));
        if let Some(calls) = lock(&self.shared.calls).as_mut() {
            calls.remove(&id);
        }
        match answer? {
            Ok(Ok(result)) => Ok(result),
            Ok(Err((code, message))) => Err(Error::Refused { call, code, message }),
            Err(RecvTimeoutError::Timeout) => Err(Error::NoAnswer(call)),
            Err(RecvTimeoutError::Disconnected) => Err(Error::Ended),
        }
    }
}

impl Drop for Codex {
    fn drop(&mut self) {
        self.end();
    }
}

impl Shared {
    /// Waits for the end of the server and then ends what it left behind, which could keep
    /// the output open for ever.
    fn follow(&self) {
        win::wait(&self.process, u32::MAX);
        std::thread::sleep(Duration::from_millis(GRACE.into()));
        self.job.end(ENDED_BY_DESK);
    }

    fn read(&self, output: ChildStdout, errors: ChildStderr, events: &Sender<Event>) {
        let last_words = std::thread::spawn(move || tail(errors));
        let mut output = BufReader::new(output);
        let mut line = Vec::new();
        // Nobody may be listening any more; the reading goes on, so that calls get answers.
        while output.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
            if let Some(event) = self.understand(line.trim_ascii()) {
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
        lock(&self.calls).take();
        lock(&self.waiting).clear();
        let end = End {
            code: if let Now::Ended(code) = now { Some(code) } else { None },
            last_words: last_words.join().unwrap_or_default(),
        };
        let _ = events.send(Event::Ended(end));
    }

    fn understand(&self, line: &[u8]) -> Option<Event> {
        if line.is_empty() {
            return None;
        }
        let Ok(message) = serde_json::from_slice::<Value>(line) else {
            let line = String::from_utf8_lossy(line).into_owned();
            return Some(self.not_understood("not a message", line.into(), None));
        };
        let (id, method) = (message.get("id"), message["method"].as_str());
        match (id, method) {
            (Some(id), None) => self.answered(id, &message),
            (Some(id), Some(method)) => Some(self.asked(id, method, &message)),
            (None, Some(RESOLVED)) => match message["params"].get("requestId") {
                // Codex also confirms what was answered here; that says nothing new.
                Some(id) => {
                    self.take(|w| w.id().0 == *id).map(|w| Event::RequestGone(w.id().clone()))
                }
                None => Some(self.not_understood(RESOLVED, message, None)),
            },
            (None, Some(method)) => {
                if let Some(turn) = login_refused(method, &message["params"]) {
                    lock(&self.refused).insert(turn);
                }
                if let Some((conversation, new)) = Settings::read(method, &message["params"]) {
                    lock(&self.settings).insert(conversation, new);
                }
                Some(
                    read_notification(method, &message["params"])
                        .unwrap_or_else(|| self.not_understood(method, message.clone(), None)),
                )
            }
            (None, None) => Some(self.not_understood("not a message", message, None)),
        }
    }

    fn asked(&self, id: &Value, method: &str, message: &Value) -> Event {
        let params = &message["params"];
        let (waiting, event) = if let Some(approval) = Approval::read(id, method, params) {
            (Waiting::Approval(approval.clone()), Event::Approval(approval))
        } else if let Some(question) = Question::read(id, method, params) {
            (Waiting::Question(question.clone()), Event::Question(question))
        } else {
            let id = RequestId(id.clone());
            let event = self.not_understood(method, message.clone(), Some(id.clone()));
            (Waiting::Unknown(id), event)
        };
        lock(&self.waiting).push(waiting);
        event
    }

    fn answered(&self, id: &Value, message: &Value) -> Option<Event> {
        let error = &message["error"];
        let answer = match message.get("result") {
            Some(result) => Ok(result.clone()),
            None => Err((
                error["code"].as_i64().unwrap_or_default(),
                error["message"].as_str().unwrap_or_default().into(),
            )),
        };
        let call =
            id.as_u64().and_then(|id| lock(&self.calls).as_mut().and_then(|c| c.remove(&id)));
        match call {
            Some(call) if call.send(answer).is_ok() => None,
            _ => Some(self.not_understood("late answer", message.clone(), None)),
        }
    }

    fn take(&self, which: impl Fn(&Waiting) -> bool) -> Option<Waiting> {
        let mut waiting = lock(&self.waiting);
        let at = waiting.iter().position(which)?;
        Some(waiting.remove(at))
    }

    fn not_understood(&self, method: &str, message: Value, request: Option<RequestId>) -> Event {
        *lock(&self.unknown).entry(method.into()).or_default() += 1;
        Event::Unknown(Unknown { request, method: method.into(), message })
    }
}

fn check(what: &Start) -> Result<(), Error> {
    for path in [&what.program, &what.folder] {
        if !is_full(path) {
            return Err(Error::NotAFullPath(path.clone()));
        }
    }
    if !what.program.is_file() {
        return Err(Error::ProgramMissing(what.program.clone()));
    }
    if !what.program.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
        return Err(Error::NotAnExe(what.program.clone()));
    }
    if !what.folder.is_dir() {
        return Err(Error::FolderMissing(what.folder.clone()));
    }
    Ok(())
}

/// On a thread of its own: a server that does not read would hold the caller.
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
