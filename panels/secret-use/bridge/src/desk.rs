//! What the page is told and what it may do. Nothing here knows of Tauri.

use crate::helpers::{
    Allowed, Choice, Counted, Day, HelperNote, HelperPage, Helpers, HelpersNow, NotKept,
};
use crate::past::{Past, first, together};
use crate::servers::{AtStart, ServerDraft, ServerTrouble, Servers, ServersPage};
use desk_secret_use::{
    Answer, BeforeStart, HelperNews, How, KeySaid, Look, McpLook, News, NoHelp, Own, OwnTask,
    Question, Running, RunningServer, Session, Setup, Starting, Use, Uses, Window, Word, past_uses,
};
use desk_secrets::{Hidden, Project, SecretError, State, Store};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, RwLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// So many uses that have ended are still told to the page. It shows each only for a moment.
const ENDED: usize = 6;

/// All that the window shows at this moment. There is no value in it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Now {
    /// The one that waits longest in front.
    pub questions: Vec<Waits>,
    pub running: Vec<Use>,
    /// The last one at the end.
    pub ended: Vec<Ended>,
    /// One for a session, of a secret or of a helper.
    pub notes: Vec<Note>,
    pub helpers: HelpersNow,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Waits {
    #[serde(flatten)]
    pub question: Question,
    /// When nobody has answered by then it is refused. In milliseconds since 1970.
    pub until: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ended {
    #[serde(flatten)]
    pub was: Use,
    pub how: How,
    pub at: u64,
}

/// Something that the user should know and that asks for no answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Note {
    pub session: String,
    /// Of a secret, in words. Of a helper it is `helper`, and this is empty.
    pub words: String,
    pub helper: Option<HelperNote>,
    /// The session may not ask any more, until he lets it.
    pub closed: bool,
    /// He has read it. Only one that is closed is still told then.
    pub read: bool,
    /// It says why a question went away by itself.
    #[serde(skip)]
    pub gone: bool,
    /// It is of the key of an MCP server. The view of its session says it too.
    pub server: bool,
    /// It got the names in a `.env`. This stands beside any other, until he has read it
    /// or the session is started again.
    pub names: bool,
}

/// A question that waits, for the window itself: whose it is, and nothing of what is asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asks {
    pub number: u64,
    /// The window's own name for the session.
    pub session: String,
    /// It wants a helper, and not a secret.
    pub helper: bool,
}

/// What he pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Said {
    Once,
    UntilTheEnd,
    No,
}

/// What became of a press.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Heard {
    Given,
    /// The question does not wait any more, and nothing was given.
    Gone,
    /// The secrets are locked: the same press is wanted again, with his password. The question waits on.
    Locked,
    /// The same, and Windows Hello may open them in its place.
    LockedWithHello,
}

/// With what he opens them.
pub enum By {
    Password(Hidden),
    Hello,
}

/// Why the secrets did not open with his password. The question waits on, and it is no "no".
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NotOpened {
    pub kind: &'static str,
    /// How many seconds to wait.
    pub more: String,
}

impl From<SecretError> for NotOpened {
    fn from(e: SecretError) -> Self {
        let kind = match &e {
            SecretError::WrongPassword => "wrongPassword",
            SecretError::Wait(_) => "wait",
            SecretError::HelloCancelled
            | SecretError::HelloUnfit
            | SecretError::HelloRefused(_) => "noHello",
            _ => "notOpened",
        };
        let more = match e {
            SecretError::Wait(left) => left.as_millis().div_ceil(1000).to_string(),
            _ => String::new(),
        };
        Self { kind, more }
    }
}

/// For the page of the uses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Kept {
    /// What goes on now, then the rest, each with the newest first.
    pub past: Vec<Past>,
    /// There are older ones.
    pub more: bool,
    pub allowed: Vec<Permission>,
    /// Why no session can ask, if none can.
    pub why: Option<String>,
}

/// A secret that a session uses without a question until its end.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Permission {
    pub session: String,
    #[serde(rename = "sessionName")]
    pub session_name: String,
    pub secret: i64,
    pub name: String,
}

type Page = Box<dyn Fn(Now) -> bool + Send + Sync>;
type Host = Box<dyn Fn(Vec<Asks>) + Send + Sync>;

/// What the library tells, kept until the page has shown it.
struct Place {
    now: Mutex<Now>,
    page: Mutex<Option<Page>>,
    host: OnceLock<Host>,
    patience: Duration,
}

pub(crate) fn lock<T>(it: &Mutex<T>) -> MutexGuard<'_, T> {
    it.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

impl Place {
    /// When a question that comes now is refused.
    fn until(&self) -> u64 {
        now_ms() + self.patience.as_millis() as u64
    }

    fn new(patience: Duration) -> Self {
        Self { now: Mutex::default(), page: Mutex::default(), host: OnceLock::new(), patience }
    }

    fn change<T>(&self, change: impl FnOnce(&mut Now) -> T) -> T {
        // The page is locked first and for as long as it is told, so that of two changes the page
        // hears the later one last.
        let mut page = lock(&self.page);
        let mut now = lock(&self.now);
        let before = now.clone();
        let given = change(&mut now);
        let told = (*now != before).then(|| now.clone());
        drop(now);
        if let (Some(told), Some(host)) = (&told, self.host.get())
            && asks(told) != asks(&before)
        {
            host(asks(told));
        }
        if let Some(told) = told
            && page.as_ref().is_some_and(|page| !page(told))
        {
            // It is gone. The next one asks for itself.
            *page = None;
        }
        given
    }
}

fn asks(now: &Now) -> Vec<Asks> {
    let secret = |w: &Waits| (w.question.number, w.question.session.clone(), false);
    let secrets = now.questions.iter().map(secret);
    let helpers = now.helpers.questions.iter();
    let helpers = helpers.map(|w| (w.question.number, w.question.session.clone(), true));
    let one = |(number, session, helper)| Asks { number, session, helper };
    secrets.chain(helpers).map(one).collect()
}

fn forget(now: &mut Now, session: &str) {
    now.notes.retain(|note| note.session != session);
}

/// The session has ended. Why its question went away he has still to read: the two can come in either
/// order. The rest says nothing any more.
fn over(now: &mut Now, session: &str) {
    now.notes.retain(|note| note.session != session || note.gone || note.names);
}

/// Something of the session has begun: what was refused before it is old now.
fn old(now: &mut Now, session: &str) {
    now.notes.retain(|note| note.session != session || note.closed || note.names);
}

/// The newest for a session. That it may not ask is more than any single refusal.
fn note(now: &mut Now, new: Note) {
    if new.names {
        now.notes.retain(|note| note.session != new.session || !note.names);
        return now.notes.push(new);
    }
    if !new.closed && now.notes.iter().any(|note| note.session == new.session && note.closed) {
        return;
    }
    now.notes.retain(|note| note.session != new.session || note.names);
    now.notes.push(new);
}

impl Window for Place {
    fn helper(&self, news: HelperNews) {
        let until = self.until();
        self.change(|now| {
            if let HelperNews::Started(started) = &news {
                old(now, &started.session);
            }
            if let Some(new) = now.helpers.hear(news, until) {
                note(now, new);
            }
        });
    }

    fn ask(&self, question: Question) {
        let until = self.until();
        self.change(|now| now.questions.push(Waits { question, until }));
    }

    fn tell(&self, news: News) {
        let says = |session, words| Note {
            session,
            words,
            helper: None,
            closed: false,
            read: false,
            gone: false,
            server: false,
            names: false,
        };
        self.change(|now| match news {
            News::QuestionGone { number, session, words } => {
                let its = |waits: &&Waits| waits.question.number == number;
                let server =
                    now.questions.iter().find(its).is_some_and(|w| w.question.server.is_some());
                now.questions.retain(|waits| waits.question.number != number);
                // Without words: he has done it himself.
                if !words.is_empty() {
                    note(now, Note { gone: true, server, ..says(session, words) });
                }
            }
            News::Started(started) => {
                old(now, &started.session);
                now.running.push(started);
            }
            News::Ended { number, how, .. } => {
                let Some(place) = now.running.iter().position(|run| run.number == number) else {
                    return;
                };
                let was = now.running.remove(place);
                now.ended.push(Ended { was, how, at: now_ms() });
                let many = now.ended.len().saturating_sub(ENDED);
                now.ended.drain(..many);
            }
            News::Refused { session, words } => note(now, says(session, words)),
            News::Named { session, words } => {
                note(now, Note { names: true, ..says(session, words) });
            }
            News::MayNotAsk { session, words } => {
                note(now, Note { closed: true, ..says(session, words) });
            }
        });
    }
}

/// One for the whole program.
pub struct UseDesk {
    /// None after the end of the program has begun.
    uses: RwLock<Option<Uses>>,
    place: Arc<Place>,
    store: Store,
    folder: PathBuf,
    helpers: Helpers,
    /// The MCP servers. Without them the page says that there is no list.
    servers: Option<Servers>,
    /// The sessions that run, by their own name in the window: what he reads, and the word of the
    /// last start.
    runs: Mutex<BTreeMap<String, (String, Word)>>,
    /// Why no session can ask.
    why: OnceLock<String>,
}

impl UseDesk {
    /// `helpers`: the same that gave `setup.helpers`.
    pub fn start(setup: Setup, helpers: Helpers) -> io::Result<Self> {
        let place = Arc::new(Place::new(setup.patience));
        let (store, folder) = (setup.store.clone(), setup.folder.clone());
        let uses = RwLock::new(Some(Uses::start(setup, place.clone())?));
        let (runs, why) = (Mutex::default(), OnceLock::new());
        Ok(Self { uses, place, store, folder, helpers, servers: None, runs, why })
    }

    #[must_use]
    pub fn with_servers(self, servers: Servers) -> Self {
        Self { servers: Some(servers), ..self }
    }

    fn with<T>(&self, what: impl FnOnce(&Uses) -> T) -> Option<T> {
        self.uses.read().unwrap_or_else(PoisonError::into_inner).as_ref().map(what)
    }

    // ------------------------------------------------------------ for the window

    /// Before a session is started: what [`Word::variable`] gives goes into its variables.
    pub fn word(&self) -> io::Result<Word> {
        self.with(Uses::word).unwrap_or_else(|| Err(closes()))
    }

    /// See [`Uses::asks_by_itself`].
    pub fn asks_by_itself(&self, session: &str, line: &str, path: &OsStr, tool: &Path) -> bool {
        self.with(|uses| uses.asks_by_itself(session, line, path, tool)).unwrap_or(false)
    }

    /// When it runs.
    pub fn begin(&self, word: &Word, session: Session) -> io::Result<()> {
        // What was told of its earlier run is not of this one.
        self.place.change(|now| forget(now, &session.id));
        let (id, name) = (session.id.clone(), session.name.clone());
        self.with(|uses| uses.begin(word, session)).unwrap_or_else(|| Err(closes()))?;
        lock(&self.runs).insert(id, (name, word.clone()));
        Ok(())
    }

    pub fn rename(&self, session: &str, name: &str) {
        self.with(|uses| uses.rename(session, name));
        if let Some((own, _)) = lock(&self.runs).get_mut(session) {
            *own = name.into();
        }
    }

    /// Its question goes away, its commands end and nothing is allowed to it any more.
    pub fn end(&self, session: &str) {
        // First: that its question went away with it is still to be told.
        self.place.change(|now| over(now, session));
        lock(&self.runs).remove(session);
        self.with(|uses| uses.end(session));
    }

    /// The same for the run that began with this word. A later run in the same place goes on, with
    /// all that was told of it and is allowed to it.
    pub fn end_of(&self, word: &Word) {
        let last = lock(&self.runs).extract_if(.., |_, (_, own)| own == word).next();
        if let Some((session, _)) = last {
            self.place.change(|now| over(now, &session));
        }
        self.with(|uses| uses.end_of(word));
    }

    /// When the program ends: every command is ended, and it is written down.
    pub fn close(&self) {
        let uses = self.uses.write().unwrap_or_else(PoisonError::into_inner).take();
        drop(uses);
    }

    /// `host` hears which questions wait, after each change of that. It must be back at once, and
    /// must not ask here. Given once.
    pub fn hear(&self, host: impl Fn(Vec<Asks>) + Send + Sync + 'static) {
        let _ = self.place.host.set(Box::new(host));
    }

    /// No session can ask, and the page says why. The words are for the user. Given once.
    pub fn cannot(&self, why: String) {
        let _ = self.why.set(why);
    }

    /// After a change of a secret: what a session may use without a question goes with the project.
    pub fn store_changed(&self) {
        self.with(Uses::store_changed);
    }

    // ------------------------------------------------------------ for the page

    /// `page` hears what is now, and again after each change, until it says no.
    pub fn watch(&self, page: impl Fn(Now) -> bool + Send + Sync + 'static) {
        let mut own = lock(&self.place.page);
        let now = lock(&self.place.now).clone();
        *own = page(now).then(|| Box::new(page) as Page);
    }

    /// `by`: only after this has said that they are locked.
    pub fn answer(&self, number: u64, said: Said, by: Option<By>) -> Result<Heard, NotOpened> {
        let mut opened = false;
        // Another trouble of the store is told to the session, and written down.
        if said != Said::No && matches!(self.store.state(), Ok(State::Locked)) {
            let waits = |now: &mut Now| asks(now).iter().any(|one| one.number == number);
            if !self.place.change(waits) {
                return Ok(Heard::Gone);
            }
            let answer = match by {
                Some(By::Password(password)) => self.store.unlock(&password),
                Some(By::Hello) => self.store.unlock_by_hello(),
                None if self.store.has_hello().unwrap_or_default() => {
                    return Ok(Heard::LockedWithHello);
                }
                None => return Ok(Heard::Locked),
            };
            match answer {
                // Without a lock there is nothing to open: it was switched off meanwhile.
                Ok(()) => opened = true,
                Err(SecretError::NoLock) => {}
                Err(why) => return Err(why.into()),
            }
        }
        let answer = match said {
            Said::Once => Answer::Once,
            Said::UntilTheEnd => Answer::UntilTheEnd,
            Said::No => Answer::No,
        };
        let waited = self.with(|uses| uses.answer(number, answer)) == Some(true);
        // It went while the password was tried. He opened them for it and for nothing else.
        if opened && !waited {
            self.store.lock_now();
        }
        self.place.change(|now| {
            now.questions.retain(|waits| waits.question.number != number);
            now.helpers.questions.retain(|waits| waits.question.number != number);
        });
        Ok(if waited { Heard::Given } else { Heard::Gone })
    }

    /// The secrets that some session goes on using after the lock.
    pub fn staying(&self) -> BTreeSet<i64> {
        self.with(Uses::staying).unwrap_or_default()
    }

    /// Whether the end of the session would cut something of it short here: a command with a key, a
    /// task for a helper, or a question about one of them.
    pub fn is_busy(&self, session: &str) -> bool {
        let now = lock(&self.place.now);
        let helpers = &now.helpers;
        now.running.iter().any(|one| one.session == session)
            || now.questions.iter().any(|one| one.question.session == session)
            || helpers.running.iter().chain(&helpers.waiting).any(|one| one.session == session)
            || helpers.questions.iter().any(|one| one.question.session == session)
    }

    /// What runs now for the sessions outside their own groups.
    pub fn groups(&self) -> Vec<Running> {
        self.with(Uses::groups).unwrap_or_default()
    }

    pub fn stop(&self, number: u64) -> bool {
        self.with(|uses| uses.stop(number)) == Some(true)
    }

    /// False when none of them was allowed any more.
    pub fn take_back(&self, session: &str, secrets: &[i64]) -> bool {
        let one = |uses: &Uses| secrets.iter().filter(|s| uses.take_back(session, **s)).count() > 0;
        self.with(one) == Some(true)
    }

    pub fn let_ask_again(&self, session: &str) {
        self.with(|uses| uses.let_ask_again(session));
        self.place.change(|now| now.notes.retain(|note| note.session != session || note.names));
    }

    /// He has read what was told of this session.
    pub fn dismiss(&self, session: &str) {
        self.place.change(|now| {
            now.notes.retain(|note| note.session != session || note.closed);
            now.notes.iter_mut().filter(|n| n.session == session).for_each(|n| n.read = true);
        });
    }

    /// The newest `count` of what is written down, and what is allowed now.
    pub fn uses(&self, count: usize) -> io::Result<Kept> {
        let running = self.with(Uses::running).unwrap_or_default();
        let lines = past_uses(&self.folder)?;
        let past = together(lines, |number| running.iter().any(|run| run.number == number));
        let (past, more) = first(past, count);
        Ok(Kept { past, more, allowed: self.allowed(), why: self.why.get().cloned() })
    }

    // ------------------------------------------------------------ the MCP servers

    fn servers(&self) -> Result<&Servers, ServerTrouble> {
        self.servers.as_ref().ok_or(ServerTrouble::Disk)
    }

    pub fn servers_page(&self) -> Result<ServersPage, ServerTrouble> {
        self.servers()?.page(&self.store).map_err(|_| ServerTrouble::Disk)
    }

    /// For a start of Codex or of Claude Code in this project.
    pub fn servers_at_start(&self, project: &Project, codex: bool, carried: bool) -> AtStart {
        let servers = self.servers.as_ref();
        servers.map(|own| own.at_start(&self.store, project, codex, carried)).unwrap_or_default()
    }

    /// „Пусни“: the questions for the keys with which this session would start. Its `answers` waits for him.
    pub fn before_start(&self, start: Starting, carried: bool) -> io::Result<BeforeStart> {
        let goes = self.servers_at_start(&start.project, start.codex, carried).goes;
        let servers = goes.into_iter().map(|(number, _)| number).collect();
        // What was told of its earlier run is not of this one.
        self.place.change(|now| forget(now, &start.id));
        self.with(|uses| uses.before_start(start, servers)).unwrap_or_else(|| Err(closes()))
    }

    /// The start does not come any more. See [`Uses::stop_asking`].
    pub fn stop_asking(&self, session: &str, left: bool) -> bool {
        self.with(|uses| uses.stop_asking(session, left)) == Some(true)
    }

    /// Whether he will be asked for a key when the servers of this session start.
    pub fn asks_for_a_server(&self, project: &Project, codex: bool, said: &[KeySaid]) -> bool {
        let servers = self.carried_of(project, codex);
        self.with(|uses| uses.asks_for_a_server(project, codex, &servers, said)) == Some(true)
    }

    /// Whether he has ticked a helper for this project.
    pub fn has_helpers(&self, project: &Project) -> bool {
        self.helpers.choices(project).is_some()
    }

    /// For [`Session`].
    pub fn carried_of(&self, project: &Project, codex: bool) -> Vec<i64> {
        self.servers.as_ref().map(|own| own.carried_of(project, codex)).unwrap_or_default()
    }

    pub fn server_short(&self, name: &str) -> String {
        self.servers().map_or_else(|_| String::new(), |servers| servers.short(name))
    }

    pub fn look_at_server(
        &self,
        number: Option<i64>,
        draft: ServerDraft,
    ) -> Result<McpLook, ServerTrouble> {
        self.servers()?.look(&self.store, number, draft)
    }

    /// His "yes" for what was shown to him.
    pub fn keep_server(
        &self,
        number: Option<i64>,
        draft: ServerDraft,
        print: &str,
        sure: bool,
    ) -> Result<i64, ServerTrouble> {
        let number = self.servers()?.keep(&self.store, number, draft, print, sure)?;
        self.with(Uses::servers_changed);
        Ok(number)
    }

    pub fn remove_server(&self, number: i64) -> Result<(), ServerTrouble> {
        self.servers()?.remove(number)?;
        self.with(Uses::servers_changed);
        Ok(())
    }

    /// Those that run now, by the time at which they started. Each is ended by [`UseDesk::stop`].
    pub fn running_servers(&self) -> Vec<RunningServer> {
        let mut all = self.with(Uses::servers).unwrap_or_default();
        all.sort_by_key(|one| (one.since, one.number));
        all
    }

    // ------------------------------------------------------------ the helpers

    pub fn helper_page(&self, project: &Project, count: usize) -> HelperPage {
        let works = self.with(Uses::helping).unwrap_or_default();
        let mut page = self.helpers.page(&self.store, project, &works, count);
        page.spent = self.with(Uses::spent_on_helpers).map_or(Day::NotRead, Day::from);
        let runs = lock(&self.runs).clone();
        let of = |(session, (session_name, _)): (String, (String, Word))| {
            let models = self.with(|uses| uses.may_help(&session)).unwrap_or_default();
            Allowed { session, session_name, models }
        };
        page.allowed = runs.into_iter().map(of).filter(|one| !one.models.is_empty()).collect();
        page
    }

    pub fn keep_helpers(&self, project: Project, choice: Choice) -> Result<(), NotKept> {
        self.helpers.keep(&self.store, project, choice)
    }

    pub fn keep_helper_day(&self, day: Option<u64>) -> Result<(), NotKept> {
        self.helpers.keep_day(day)
    }

    /// He has read that the record of the costs shows less than was spent.
    pub fn helpers_go_on(&self) -> bool {
        self.with(|uses| uses.helpers_go_on().is_ok()) == Some(true)
    }

    /// From now on he is asked again for this session. False when it was not allowed any more.
    pub fn take_helper_back(&self, session: &str) -> bool {
        self.with(|uses| uses.take_helper_back(session)) == Some(true)
    }

    pub fn look_at_task(&self, task: &OwnTask) -> Result<Look, NoHelp> {
        self.with(|uses| uses.look(task)).unwrap_or(Err(NoHelp::Over))
    }

    /// Nothing has gone out yet. It is waited for outside, or the end of the program would wait too.
    pub fn own_task(&self, task: OwnTask) -> Result<Own, NoHelp> {
        self.with(|uses| uses.own(task)).unwrap_or(Err(NoHelp::Over))
    }

    pub fn stop_own_task(&self, name: Option<&str>) -> bool {
        self.with(|uses| uses.stop_own(name)) == Some(true)
    }

    /// What this session asked in the last 24 hours.
    pub fn helped(&self, session: &str) -> Counted {
        self.helpers.of_session(session)
    }

    fn allowed(&self) -> Vec<Permission> {
        let runs = lock(&self.runs).clone();
        let numbers = |session: &str| self.with(|uses| uses.allowed(session)).unwrap_or_default();
        let given: Vec<_> = runs
            .iter()
            .flat_map(|(id, (name, _))| {
                numbers(id).into_iter().map(move |secret| (id, name, secret))
            })
            .collect();
        // Without one the store is not opened.
        let entries =
            if given.is_empty() { Vec::new() } else { self.store.list().unwrap_or_default() };
        let named = |(id, name, secret): (&String, &String, i64)| {
            let entry = entries.iter().find(|entry| entry.number == secret)?;
            Some(Permission {
                session: id.clone(),
                session_name: name.clone(),
                secret,
                name: entry.name.clone(),
            })
        };
        given.into_iter().filter_map(named).collect()
    }
}

fn closes() -> io::Error {
    io::Error::other("the program closes")
}

#[cfg(test)]
mod tests {
    use super::*;
    use desk_secret_use::{Group, HelperSetup, PATIENCE, Piece, Wanted};
    use desk_secret_use::{HelperGone, HelperQuestion};
    use desk_secrets::Cost;
    use serde_json::json;
    use std::os::windows::io::BorrowedHandle;

    fn place() -> (Arc<Place>, Arc<Mutex<Vec<Now>>>) {
        let place = Arc::new(Place::new(Duration::from_secs(60)));
        let heard = Arc::new(Mutex::new(Vec::new()));
        let own = heard.clone();
        *lock(&place.page) = Some(Box::new(move |now| {
            lock(&own).push(now);
            true
        }));
        (place, heard)
    }

    fn wanted() -> Vec<Wanted> {
        vec![Wanted { number: 3, name: "Ключ".into(), variable: "K".into() }]
    }

    fn command() -> Vec<Vec<Piece>> {
        vec![vec![Piece { text: "shop.exe".into(), mixed: false }]]
    }

    fn question(number: u64, session: &str) -> Question {
        Question {
            number,
            session: session.into(),
            title: format!("въпрос {number}"),
            secrets: wanted(),
            project: "Магазин".into(),
            folder: r"C:\Магазин".into(),
            command: command(),
            signs: 8,
            files: vec![],
            warnings: vec![],
            code: false,
            until_the_end: true,
            server: None,
        }
    }

    fn a_use(number: u64, session: &str) -> Use {
        Use {
            number,
            session: session.into(),
            title: format!("ползва {number}"),
            secrets: wanted(),
            command: command(),
            since: 5,
            not_asked: false,
        }
    }

    fn refused(session: &str, words: &str) -> News {
        News::Refused { session: session.into(), words: words.into() }
    }

    fn may_not(session: &str) -> News {
        News::MayNotAsk { session: session.into(), words: "три".into() }
    }

    fn started(number: u64, session: &str) -> News {
        News::Started(a_use(number, session))
    }

    fn ended(number: u64) -> News {
        News::Ended { number, session: "а".into(), how: How::Exit(0) }
    }

    fn notes(place: &Place) -> Vec<(String, String, bool)> {
        let now = lock(&place.now);
        now.notes.iter().map(|n| (n.session.clone(), n.words.clone(), n.closed)).collect()
    }

    fn desk() -> (UseDesk, tempfile::TempDir) {
        let folder = tempfile::tempdir().unwrap();
        let setup = Setup {
            store: Store::at(folder.path()),
            folder: folder.path().into(),
            variables: Box::new(Vec::new),
            patience: PATIENCE,
            helpers: HelperSetup::none(),
            servers: Box::new(|_| Ok(None)),
            client: std::path::PathBuf::new(),
        };
        (
            UseDesk::start(setup, Helpers::at(folder.path(), Arc::new(crate::InMemory::default())))
                .unwrap(),
            folder,
        )
    }

    #[test]
    fn questions_stand_in_the_order_in_which_they_came() {
        let (place, heard) = place();
        let before = now_ms();
        place.ask(question(1, "а"));
        place.ask(question(2, "б"));
        let told = lock(&heard).pop().unwrap();
        let numbers: Vec<_> = told.questions.iter().map(|w| w.question.number).collect();
        assert_eq!(numbers, [1, 2]);
        let left = told.questions[0].until - before;
        assert!((60_000..70_000).contains(&left), "{left}");
    }

    #[test]
    fn a_question_that_goes_away_by_itself_says_why() {
        let (place, _) = place();
        place.ask(question(1, "а"));
        place.ask(question(2, "б"));
        let words = "спря да чака".to_owned();
        place.tell(News::QuestionGone { number: 1, session: "а".into(), words });
        assert_eq!(lock(&place.now).questions.len(), 1);
        assert_eq!(notes(&place), [("а".into(), "спря да чака".into(), false)]);
    }

    #[test]
    fn the_note_of_a_key_says_that_it_is_of_a_server_and_what_he_did_himself_is_no_note() {
        let (place, _) = place();
        place.ask(Question { server: Some("Склад".into()), ..question(1, "а") });
        place
            .tell(News::QuestionGone { number: 1, session: "а".into(), words: "мина".into() });
        assert!(lock(&place.now).notes[0].server);
        place.ask(question(2, "б"));
        place.tell(News::QuestionGone { number: 2, session: "б".into(), words: String::new() });
        let now = lock(&place.now);
        assert_eq!((now.questions.len(), now.notes.len()), (0, 1));
    }

    #[test]
    fn that_names_were_given_stands_beside_a_refusal_until_he_has_read_it() {
        let (place, _) = place();
        let given = |words: &str| News::Named { session: "а".into(), words: words.into() };
        place.tell(given("от .env"));
        place.tell(refused("а", "отказ"));
        place.tell(given("от .env, app/.env"));
        let both =
            [("а".into(), "отказ".into(), false), ("а".into(), "от .env, app/.env".into(), false)];
        assert_eq!(notes(&place), both);
        place.tell(may_not("а"));
        assert_eq!(notes(&place).len(), 2);
        place.tell(started(5, "а"));
        place.change(|now| over(now, "а"));
        assert_eq!(notes(&place), both[1..]);
    }

    #[test]
    fn of_the_refusals_only_the_newest_for_a_session_stays() {
        let (place, _) = place();
        for (session, words) in [("а", "първи"), ("б", "друг"), ("а", "втори")] {
            place.tell(refused(session, words));
        }
        let left = notes(&place);
        assert_eq!(left, [("б".into(), "друг".into(), false), ("а".into(), "втори".into(), false)]);
        // It asked again and got it: the refusal is old.
        place.tell(started(5, "а"));
        assert_eq!(notes(&place), [("б".into(), "друг".into(), false)]);
    }

    #[test]
    fn that_a_session_may_not_ask_is_not_hidden_by_a_refusal_or_a_start() {
        let (place, _) = place();
        place.tell(may_not("а"));
        place.tell(refused("а", "друго"));
        place.tell(started(5, "а"));
        assert_eq!(notes(&place), [("а".into(), "три".into(), true)]);
    }

    #[test]
    fn a_use_that_ended_is_told_with_how_and_only_the_last_ones() {
        let (place, _) = place();
        for number in 0..9 {
            place.tell(started(number, "а"));
        }
        for number in 0..8 {
            place.tell(ended(number));
        }
        // One that is not known changes nothing.
        place.tell(ended(77));
        let now = lock(&place.now);
        assert_eq!(now.running, [a_use(8, "а")]);
        assert_eq!(now.ended.iter().map(|e| e.was.number).collect::<Vec<_>>(), [2, 3, 4, 5, 6, 7]);
        assert_eq!(now.ended[0].how, How::Exit(0));
    }

    #[test]
    fn a_page_hears_only_changes_and_one_that_is_gone_hears_no_more() {
        let (place, heard) = place();
        place.tell(ended(77));
        assert!(lock(&heard).is_empty());
        let count = Arc::new(Mutex::new(0));
        let own = count.clone();
        *lock(&place.page) = Some(Box::new(move |_| {
            *lock(&own) += 1;
            false
        }));
        place.ask(question(1, "а"));
        place.ask(question(2, "а"));
        assert_eq!((*lock(&count), lock(&place.page).is_none()), (1, true));
    }

    #[test]
    fn the_window_hears_whose_question_waits_and_only_when_that_changes() {
        let (desk, _folder) = desk();
        let heard = Arc::new(Mutex::new(Vec::new()));
        let own = heard.clone();
        desk.hear(move |asks| lock(&own).push(asks));
        let asks = |all: &[(u64, &str)]| -> Vec<Asks> {
            let one = |(number, session): &(u64, &str)| Asks {
                number: *number,
                session: (*session).into(),
                helper: false,
            };
            all.iter().map(one).collect()
        };
        desk.place.ask(question(1, "а"));
        desk.place.ask(question(2, "б"));
        // Nothing of these is a question.
        desk.place.tell(started(9, "а"));
        desk.place.tell(refused("а", "не"));
        assert_eq!(desk.answer(1, Said::No, None), Ok(Heard::Gone));
        let gone = News::QuestionGone { number: 2, session: "б".into(), words: "мина".into() };
        desk.place.tell(gone);
        let all = [asks(&[(1, "а")]), asks(&[(1, "а"), (2, "б")]), asks(&[(2, "б")]), asks(&[])];
        assert_eq!(*lock(&heard), all);
    }

    #[test]
    fn why_no_session_can_ask_is_told_on_the_page() {
        let (desk, _folder) = desk();
        assert_eq!(desk.uses(5).unwrap().why, None);
        desk.cannot("няма го файла".into());
        assert_eq!(desk.uses(5).unwrap().why.as_deref(), Some("няма го файла"));
    }

    #[test]
    fn a_new_page_hears_at_once_what_is_now() {
        let (desk, _folder) = desk();
        desk.place.ask(question(1, "а"));
        let heard = Arc::new(Mutex::new(Vec::new()));
        let own = heard.clone();
        desk.watch(move |now| {
            lock(&own).push(now.questions.len());
            true
        });
        desk.place.ask(question(2, "а"));
        assert_eq!(*lock(&heard), [1, 2]);
    }

    #[test]
    fn an_answer_to_what_does_not_wait_is_false_and_the_question_goes() {
        let (desk, _folder) = desk();
        desk.place.ask(question(1, "а"));
        assert_eq!(desk.answer(1, Said::Once, None), Ok(Heard::Gone));
        assert_eq!(*lock(&desk.place.now), Now::default());
    }

    #[test]
    fn what_he_has_read_goes_but_one_that_may_not_ask_stays_known() {
        let (desk, _folder) = desk();
        desk.place.tell(refused("а", "едно"));
        desk.place.tell(may_not("б"));
        desk.dismiss("а");
        desk.dismiss("б");
        let left = lock(&desk.place.now).notes.clone();
        assert_eq!(left.len(), 1);
        assert!(left[0].session == "б" && left[0].closed && left[0].read);
        desk.let_ask_again("б");
        assert_eq!(notes(&desk.place), []);
    }

    #[test]
    fn with_the_session_go_its_words() {
        let (desk, _folder) = desk();
        desk.place.tell(may_not("а"));
        desk.place.tell(refused("б", "друг"));
        desk.end("а");
        assert_eq!(notes(&desk.place), [("б".into(), "друг".into(), false)]);
    }

    /// A session whose program is this test.
    fn begins(desk: &UseDesk, id: &str) -> Word {
        struct All;
        impl Group for All {
            fn holds(&self, _: BorrowedHandle<'_>) -> bool {
                true
            }
        }
        let word = desk.word().unwrap();
        let folder = std::env::temp_dir();
        let session = Session {
            id: id.into(),
            name: format!("Сесия {id}"),
            project: Project { number: 1, folder: folder.to_string_lossy().into() },
            project_name: "Магазин".into(),
            folder,
            first: std::process::id(),
            group: Arc::new(All),
            helpers: true,
            names: false,
            codex: false,
            servers: vec![],
            marks: vec![],
            keys: vec![],
        };
        desk.begin(&word, session).unwrap();
        word
    }

    #[test]
    fn a_session_that_begins_again_has_none_of_the_words_of_its_earlier_run() {
        let (desk, _folder) = desk();
        begins(&desk, "а");
        begins(&desk, "б");
        desk.place.tell(may_not("а"));
        desk.place.tell(may_not("б"));
        begins(&desk, "а");
        assert_eq!(notes(&desk.place), [("б".into(), "три".into(), true)]);
    }

    /// Windows ends a session and what waits in it together, and either can be heard first.
    #[test]
    fn why_a_question_went_is_told_also_when_its_session_ends_right_after_it() {
        for by_the_word in [true, false] {
            let (desk, _folder) = desk();
            let word = begins(&desk, "а");
            desk.place.ask(question(1, "а"));
            let words = "спря да чака".to_owned();
            desk.place.tell(News::QuestionGone { number: 1, session: "а".into(), words });
            if by_the_word {
                desk.end_of(&word)
            } else {
                desk.end("а")
            }
            assert_eq!(notes(&desk.place), [("а".into(), "спря да чака".into(), false)]);
            begins(&desk, "а");
            assert_eq!(notes(&desk.place), []);
        }
    }

    #[test]
    fn the_late_end_of_an_earlier_run_takes_nothing_from_the_one_after_it() {
        let (desk, _folder) = desk();
        let earlier = begins(&desk, "а");
        let later = begins(&desk, "а");
        let known = |desk: &UseDesk| lock(&desk.runs).keys().cloned().collect::<Vec<_>>();
        desk.place.tell(refused("а", "друг"));
        desk.end_of(&earlier);
        assert_eq!(notes(&desk.place), [("а".into(), "друг".into(), false)]);
        assert_eq!(known(&desk), ["а"]);
        desk.end_of(&later);
        assert_eq!((notes(&desk.place), known(&desk)), (vec![], vec![]));
        // The end of one that has ended already.
        desk.end_of(&later);
    }

    #[test]
    fn after_the_end_of_the_program_nothing_is_given_and_nothing_breaks() {
        let (desk, _folder) = desk();
        desk.close();
        desk.close();
        assert!(desk.word().is_err());
        assert_eq!(desk.answer(1, Said::Once, None), Ok(Heard::Gone));
        assert!(!desk.stop(1) && !desk.take_back("а", &[1]));
        let nothing = Kept { past: vec![], more: false, allowed: vec![], why: None };
        assert_eq!(desk.uses(5).unwrap(), nothing);
    }

    fn helper_question(number: u64, session: &str) -> HelperNews {
        HelperNews::Question(HelperQuestion {
            number,
            session: session.into(),
            session_name: "Каталог".into(),
            project_name: "Магазин".into(),
            model: "mimo-v2.6-flash".into(),
            task: "Напиши функция".into(),
            signs: 14,
            marked: false,
            worst: 5,
            left: 9,
            most: 8000,
            until_the_end: true,
        })
    }

    fn may_not_help(session: &str) -> HelperNews {
        HelperNews::MayNotAsk { session: session.into(), session_name: "Каталог".into() }
    }

    fn no_key(session: &str) -> HelperNews {
        let (session, session_name) = (session.into(), "Каталог".into());
        HelperNews::Refused { session, session_name, why: NoHelp::NoKey }
    }

    #[test]
    fn a_question_for_a_helper_is_heard_answered_and_goes_as_the_other() {
        let (desk, _folder) = desk();
        let heard = Arc::new(Mutex::new(Vec::new()));
        let own = heard.clone();
        desk.hear(move |asks| lock(&own).push(asks));
        desk.place.ask(question(1, "а"));
        desk.place.helper(helper_question(2, "б"));
        let last = lock(&heard).last().unwrap().clone();
        let told: Vec<_> = last.iter().map(|a| (a.number, a.session.as_str(), a.helper)).collect();
        assert_eq!(told, [(1, "а", false), (2, "б", true)]);
        // The library knows none of them, so nothing is given; both are away.
        assert_eq!(desk.answer(2, Said::Once, None), Ok(Heard::Gone));
        let now = lock(&desk.place.now).clone();
        assert_eq!((now.questions.len(), now.helpers.questions.len()), (1, 0));
    }

    #[test]
    fn what_was_not_sent_is_told_by_the_same_rules_as_of_a_secret() {
        let (place, _) = place();
        let what = |place: &Place| {
            let now = lock(&place.now);
            now.notes.iter().map(|n| (n.helper.is_some(), n.closed, n.gone)).collect::<Vec<_>>()
        };
        place.helper(no_key("а"));
        // One for a session, whichever of the two it wanted.
        place.tell(refused("а", "друго"));
        assert_eq!(what(&place), [(false, false, false)]);
        place.helper(helper_question(3, "а"));
        let (session, session_name) = ("а".into(), "Каталог".into());
        let why = HelperGone::NobodyAnswered;
        place.helper(HelperNews::QuestionGone { number: 3, session, session_name, why });
        assert_eq!(what(&place), [(true, false, true)]);
        place.helper(may_not_help("а"));
        place.helper(no_key("а"));
        place.tell(refused("а", "друго"));
        assert_eq!(what(&place), [(true, true, false)]);
    }

    /// `src/bridge.ts` reads these names.
    #[test]
    fn the_page_gets_the_names_that_it_knows() {
        let (place, heard) = place();
        place.ask(question(1, "а"));
        place.tell(started(2, "а"));
        place.tell(ended(2));
        place.tell(may_not("б"));
        let now = serde_json::to_value(lock(&heard).pop().unwrap()).unwrap();
        let names = |of: &serde_json::Value| {
            let mut names: Vec<_> = of.as_object().unwrap().keys().cloned().collect();
            names.sort();
            names.join(" ")
        };
        assert_eq!(names(&now), "ended helpers notes questions running");
        assert_eq!(
            names(&now["questions"][0]),
            "code command files folder number project secrets server session signs title until until_the_end warnings"
        );
        assert_eq!(
            now["questions"][0]["command"][0][0],
            json!({"text": "shop.exe", "mixed": false})
        );
        assert_eq!(
            names(&now["ended"][0]),
            "at command how not_asked number secrets session since title"
        );
        assert_eq!(now["ended"][0]["how"], json!({"exit": 0}));
        assert_eq!(names(&now["notes"][0]), "closed helper names read server session words");
        let said: Said = serde_json::from_value(json!("untilTheEnd")).unwrap();
        assert_eq!(said, Said::UntilTheEnd);
        let kept = Kept {
            past: vec![],
            more: false,
            allowed: vec![Permission {
                session: "а".into(),
                session_name: "б".into(),
                secret: 1,
                name: "в".into(),
            }],
            why: None,
        };
        let kept = serde_json::to_value(kept).unwrap();
        assert_eq!(names(&kept["allowed"][0]), "name secret session sessionName");
    }

    #[test]
    fn a_yes_while_they_are_locked_wants_the_password_and_the_question_waits_on() {
        let (desk, _folder) = desk();
        let password = |text: &str| Some(By::Password(Hidden::new(text.into())));
        let typed = |text: &str| Hidden::new(text.into());
        let right = "четири къси думи тук";
        let cheap = Cost { memory: 64, rounds: 1, lanes: 1 };
        let store = desk.store.clone().with_cost(cheap);
        store.set_password(&typed(right), &typed(right)).unwrap();
        let waits = || lock(&desk.place.now).questions.len();

        assert_eq!(desk.answer(1, Said::Once, password(right)), Ok(Heard::Gone));
        assert_eq!(store.state().unwrap(), State::Locked, "nobody asked, so nothing is opened");

        desk.place.ask(question(1, "а"));
        assert_eq!((desk.answer(1, Said::Once, None), waits()), (Ok(Heard::Locked), 1));
        let wrong = desk.answer(1, Said::UntilTheEnd, password("нещо съвсем друго"));
        assert_eq!((wrong.unwrap_err().kind, waits()), ("wrongPassword", 1));
        // The library does not know this question, as if it went while the password was tried.
        assert_eq!(desk.answer(1, Said::Once, password(right)), Ok(Heard::Gone));
        assert_eq!((store.state().unwrap(), waits()), (State::Locked, 0));

        // A finger that does not open it is no „Не“ either.
        store.lock_now();
        desk.place.ask(question(3, "а"));
        let finger = desk.answer(3, Said::Once, Some(By::Hello));
        assert_eq!((finger.unwrap_err().kind, waits()), ("noHello", 1));
        // „Не“ needs none.
        assert_eq!((desk.answer(3, Said::No, None), waits()), (Ok(Heard::Gone), 0));
        desk.place.ask(question(2, "а"));
        assert_eq!((desk.answer(2, Said::No, None), waits()), (Ok(Heard::Gone), 0));
        assert_eq!(store.state().unwrap(), State::Locked);
    }
}
