//! A session uses a secret and does not see it: which session gets the word with which it may ask,
//! when it begins and when it ends, and the notice of Windows while the user is elsewhere. What may
//! be asked and what is written down is in `crates/desk-secret-use`; the question itself is on the
//! page, in `panels/secret-use`. A value passes through here only
//! guarded, in what he said of the key of a server.

use crate::picture::Outlet;
use crate::terminals::{Wanted, wanted};
use crate::{Desk, corner, text};
use desk_core::environment::for_a_command;
use desk_core::error::DeskError;
use desk_core::profile::Client;
use desk_core::projects::{Arrangement, Projects};
use desk_core::start::Way;
use desk_overview_bridge::{Notices, Pressed, Word as Picture};
use desk_secret_use_bridge::{
    Asks, AtStart, BeforeStart, Cost, ForClaude, ForCodex, Gives, Group, Helpers, Keeps,
    KeepsServers, KeptServer, KeySaid, KnownProject, PATIENCE, Project, Second, Server, Servers,
    Session, Setup, StartMark, Starting, Store, UseDesk, Word, told,
};
use desk_secrets_bridge::HelloHere;
use desk_terminal::Holds;
use desk_words::say;
use std::collections::{BTreeMap, BTreeSet};
use std::env::{join_paths, split_paths};
use std::ffi::OsString;
use std::io;
use std::os::windows::io::BorrowedHandle;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak};
use std::time::{Duration, Instant};
use tauri::async_runtime::spawn_blocking;
use tauri::{AppHandle, Manager, State};

/// The folder on the PATH of the sessions. Only what they may start stands in it, `desk-helper` too: what is beside the
/// program of the window itself is not for them.
pub const TOOLS: &str = "tools";
const ASKS: &str = "desk-secret.exe";
const HELPS: &str = "desk-helper.exe";
/// The rules of „Табло“, and the check of it. It asks the window for nothing.
const BOARDS: &str = "desk-board.exe";
const SAYS: &str = "--append-system-prompt";
/// Before it stand the script of an npm installation and the word of a return.
const FIRST_OF_CODEX: &str = "--no-daemon";
/// What Claude Code starts in place of an MCP server.
const SERVES: &str = "desk-mcp.exe";
fn without_it() -> &'static str {
    desk_words::text(
        "Сега никоя сесия не може да ползва тайна: до програмата няма файл „tools\\desk-secret.exe“. Той идва с нея, така че я копирай отново с всичките ѝ папки.",
        "No session can use a secret now: there is no file “tools\\desk-secret.exe” beside the app. It comes with the app, so copy the app again with all its folders.",
    )
}
/// In the data of a trial: what a stand-in for Windows Hello is to do there.
const HELLO: &str = "hello.txt";
/// The made-up service of a trial for the helpers: its port on this computer.
const HELPER_PORT_VARIABLE: &str = "PROJECT_DESK_TRIAL_HELPER_PORT";
/// Of a trial without one. Nobody listens there, so nothing is sent.
const NOBODY: u16 = 1;
/// So long after his answer the start may still come: the account is asked for in between.
const FOR_A_START: Duration = Duration::from_secs(120);
/// For a session that starts while a key still waits for him: Claude Code lets a server start for longer than the
/// question stands, and does not hold the first message back for it any longer than it does by itself, 30 seconds.
/// Both are for this one start. DOCUMENTED (`env-vars`, read on 2026-12-31); the second since 2.1.274.
const WAITS_FOR_HIM: [(&str, u64); 2] = [
    ("MCP_TIMEOUT", PATIENCE.as_millis() as u64 + 30_000),
    ("CLAUDE_CODE_MCP_STARTUP_WAIT_MS", 30_000),
];
/// How long the end of the program waits for Windows to take the notices back.
const LAST_WAIT: Duration = Duration::from_millis(500);

/// One for the whole program. Without anything in it no session can ask, and all else goes on.
#[derive(Default)]
pub struct SecretUses {
    desk: Option<Arc<UseDesk>>,
    /// Where the program is with which a session asks, when it is there.
    tools: Option<PathBuf>,
    bell: OnceLock<Sender<Heard>>,
    store: OnceLock<Store>,
    /// With its database the costs of the helpers are kept. Given once, as soon as it is there.
    costs: Arc<OnceLock<Weak<Desk>>>,
    /// What he said of the keys of the servers, by session, for the start that he has pressed.
    said: Mutex<BTreeMap<i64, (Instant, Vec<KeySaid>)>>,
}

impl SecretUses {
    /// The one store of the window: the page, the sessions and the accounts with a key have clones of
    /// it, so that one lock is for all. `root` is the folder of the data.
    pub fn store(&self, root: &Path) -> Store {
        self.store.get_or_init(|| Store::at(root)).clone()
    }

    /// `root` is the folder of the data and `programs` that of the program.
    pub fn open(root: &Path, programs: &Path, trial: bool) -> Self {
        // Made on the thread of the window: its desktop says whose Windows Hello it may have.
        let store = Store::at(root).with_hello(Arc::new(HelloHere::new(root.join(HELLO))));
        // What a write that was cut has left: it may hold the keys without the lock. When it does not
        // go now, it does at the next start.
        let _ = store.tidy();
        let costs = Arc::new(OnceLock::new());
        let helpers = Helpers::at(root, Arc::new(InDatabase(costs.clone())));
        // A trial never asks the real service, also when its made-up one is forgotten.
        let service =
            trial.then(|| Server::Here(made_up(std::env::var(HELPER_PORT_VARIABLE).ok())));
        let of_the_window = InDatabase(costs.clone());
        let servers = Servers::at(
            Arc::new(InDatabase(costs.clone())),
            || for_a_command(crate::network::parent()),
            move || of_the_window.projects().unwrap_or_default(),
        );
        let of_a_trial = trial.then(|| root.join(TOOLS));
        let mut places = of_a_trial.into_iter().chain([programs.join(TOOLS)]);
        let tools = places.find(|place| place.join(ASKS).is_file());
        let setup = Setup {
            store: store.clone(),
            folder: root.into(),
            variables: Box::new(|| for_a_command(crate::network::parent())),
            patience: PATIENCE,
            helpers: helpers.setup(service, Some(Box::new(InDatabase(costs.clone())))),
            servers: servers.setup(),
            client: tools.as_deref().unwrap_or(programs).join(SERVES),
        };
        // It is only refused when Windows gives no pipe. A window is more than none.
        let Ok(desk) = UseDesk::start(setup, helpers).map(|desk| desk.with_servers(servers)) else {
            return Self {
                store: store.into(),
                ..Self::default()
            };
        };
        if tools.is_none() {
            desk.cannot(without_it().into());
        }
        Self {
            desk: Some(Arc::new(desk)),
            tools,
            bell: OnceLock::new(),
            store: store.into(),
            costs,
            said: Mutex::default(),
        }
    }

    /// Until this is called no task goes to a helper. No session runs before it.
    pub fn has(&self, desk: &Arc<Desk>) {
        let _ = self.costs.set(Arc::downgrade(desk));
    }

    /// For the plugin that serves the page.
    pub fn desk(&self) -> Option<Arc<UseDesk>> {
        self.desk.clone()
    }

    /// The names of the sessions as they are now, for the questions of those that run.
    pub fn renew(&self, now: &Arrangement) {
        let Some(desk) = &self.desk else { return };
        for session in now.projects.iter().flat_map(|p| &p.sessions.sessions) {
            desk.rename(&place_of(session.id), &session.name);
        }
    }

    /// Before a start in this place. Only a session gets a word: a plain terminal is the user's
    /// own, and a login is no work.
    pub fn before(
        &self,
        desk: &Desk,
        place: &str,
        given: &[OsString],
        variables: &mut Vec<(OsString, OsString)>,
    ) -> Option<Before> {
        let Some(Wanted::Session(id)) = wanted(place) else {
            return None;
        };
        let (uses, tools) = (self.desk.as_ref()?, self.tools.as_ref()?);
        let about = about(desk, id)?;
        let word = uses.word().ok()?;
        let (name, content) = word.variable();
        variables.push((name.into(), content.into()));
        last_on_the_path(variables, tools);
        // An answer is for the start that he pressed, and not for a later one.
        let said = self
            .all_said()
            .remove(&id)
            .filter(|(at, _)| at.elapsed() < FOR_A_START);
        let keys = said.map(|(_, keys)| keys).unwrap_or_default();
        if about.gets == Some(Gets::Claude) && uses.asks_for_a_server(&about.project, false, &keys)
        {
            let waits = WAITS_FOR_HIM.map(|(name, ms)| (name.into(), ms.to_string().into()));
            variables.extend(waits);
        }
        Some(Before {
            uses: Arc::clone(uses),
            place: place_of(id),
            word,
            about,
            marks: ForCodex::marks(given),
            keys,
        })
    }

    /// For a client whose questions this window answers, so that he is not asked twice for one command: whether a
    /// line is nothing but a call of our own program, which asks him by itself. `variables`: of the start.
    pub fn asks_itself(
        &self,
        before: Option<&Before>,
        variables: &[(OsString, OsString)],
    ) -> Box<dyn Fn(&str) -> bool + Send + Sync> {
        let path = variables
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("PATH"));
        let (Some(before), Some(tools), Some((_, path))) = (before, &self.tools, path) else {
            return Box::new(|_| false);
        };
        let (uses, place) = (Arc::clone(&before.uses), before.place.clone());
        let (path, tool) = (path.clone(), tools.join(ASKS));
        Box::new(move |line| uses.asks_by_itself(&place, line, &path, &tool))
    }

    fn all_said(&self) -> MutexGuard<'_, BTreeMap<i64, (Instant, Vec<KeySaid>)>> {
        self.said.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn serves(&self) -> Option<PathBuf> {
        let program = self.tools.as_ref()?.join(SERVES);
        program.is_file().then_some(program)
    }

    /// He pressed „Пусни“: the questions that come before it. None for a session that gets no server.
    fn before_start(&self, desk: &Desk, id: i64) -> Option<BeforeStart> {
        let about = about(desk, id)?;
        let start = Starting {
            id: place_of(id),
            name: about.name,
            project: about.project,
            project_name: about.project_name,
            codex: about.gets? == Gets::Codex,
        };
        let uses = self.desk.as_ref()?;
        uses.before_start(start, self.serves().is_some()).ok()
    }

    /// The MCP servers with which this session starts.
    pub fn servers(&self, desk: &Desk, id: i64) -> OfSession {
        let own = || {
            let about = about(desk, id)?;
            let uses = self.desk.as_ref()?;
            let program = self.serves();
            if about.codex_in_terminal {
                let mut all = uses.servers_at_start(&about.project, true, program.is_some());
                let in_project = without_project(&mut all, &about);
                let goes = all.goes.into_iter().map(|(_, one)| one.name);
                return Some(OfSession {
                    only_in_talk: goes.chain(all.stays).collect(),
                    in_project,
                    ..OfSession::default()
                });
            }
            let codex = about.gets? == Gets::Codex;
            let mut all = uses.servers_at_start(&about.project, codex, program.is_some());
            Some(OfSession {
                in_project: without_project(&mut all, &about),
                program: program.unwrap_or_default(),
                codex,
                all,
                only_in_talk: vec![],
            })
        };
        own().unwrap_or_default()
    }

    /// What this session is told at its start, and what the page shows of it. Nothing when it cannot ask:
    /// then it would only look for what does not answer.
    pub fn told(&self, desk: &Desk, id: i64) -> Option<String> {
        let skips = about(desk, id)?.client == Client::OpenCode
            && crate::talks_of_opencode::search().is_some_and(|one| one.is_file());
        self.told_when(desk, id, true, skips)
    }

    /// `asks`: this run of it has a word. `skips`: it searches with our own search.
    pub fn told_when(&self, desk: &Desk, id: i64, asks: bool, skips: bool) -> Option<String> {
        let gives = self.gives(desk, id, asks, skips);
        match (gives, crate::copies::said(desk, id)) {
            (Some(text), Some(of_copy)) => Some(format!("{text}\n{of_copy}")),
            (text, of_copy) => text.or_else(|| of_copy.map(String::from)),
        }
    }

    fn gives(&self, desk: &Desk, id: i64, asks: bool, skips: bool) -> Option<String> {
        let about = about(desk, id)?;
        let can = self.desk.as_ref().zip(self.tools.as_ref());
        let mut gets = Gives {
            skips,
            ..Gives::default()
        };
        if let Some((uses, tools)) = can.filter(|_| asks) {
            let helpers = about.helpers && tools.join(HELPS).is_file();
            gets.secrets = self.store(&desk.launcher.store.root).list().ok();
            gets.servers = self.servers(desk, id).names().0;
            gets.helpers = helpers && uses.has_helpers(&about.project);
            // Only here, as with the helpers: without a word the folder of these programs is not on the PATH.
            gets.board = about.writes
                && desk.boards.is_on(about.project.number)
                && tools.join(BOARDS).is_file();
            gets.leads = about.leads;
            gets.names = about.names;
        } else if !skips {
            return None;
        }
        Some(told(&about.project, &gets))
    }

    /// The same for the arguments of a start. Codex takes it in front of its own ones; for Claude Code nothing
    /// of the kind may come after its MCP servers, so it is called before they are added.
    pub fn tell(&self, desk: &Desk, id: i64, client: Client, arguments: &mut Vec<OsString>) {
        if let Some(text) = self.told(desk, id) {
            say_at_start(client, &text, arguments);
        }
    }

    /// Before the window goes: no notice stays behind about a session that ends with it.
    pub fn close(&self) {
        let Some(bell) = self.bell.get() else { return };
        let (done, taken) = channel();
        if bell.send(Heard::Over(done)).is_ok() {
            let _ = taken.recv_timeout(LAST_WAIT);
        }
    }
}

/// Both hold for this start alone and are written in no file. No file of the project can take them out.
///
/// DOCUMENTED, read on 2027-01-01. Claude Code, `cli-reference`: the option works in both ways; a conversation
/// that goes on keeps what it began with until it is shortened. Codex, `config-reference`: "Additional developer
/// instructions injected into the session"; what stands on the command line counts before every file, so one of
/// the account is not taken beside it.
fn say_at_start(client: Client, text: &str, arguments: &mut Vec<OsString>) {
    match client {
        Client::ClaudeCode => {
            // It is not documented that the option may stand twice, and another model has one already.
            let at = arguments.iter().position(|one| one == SAYS);
            if let Some(there) = at.and_then(|at| arguments.get_mut(at + 1)) {
                there.push("\n\n");
                there.push(text);
            } else {
                arguments.extend([SAYS.into(), text.into()]);
            }
        }
        Client::Codex => {
            // A text of JSON is one of TOML too.
            let text = serde_json::Value::from(text);
            let own = ["-c".into(), format!("developer_instructions={text}").into()];
            let at = arguments.iter().position(|one| one == FIRST_OF_CODEX);
            arguments.splice(at.map_or(0..0, |at| at..at), own);
        }
        Client::OpenCode => {}
    }
}

/// What this session gets at its next start, for the page.
#[tauri::command(async)]
pub fn told_at_start(desk: State<'_, Arc<Desk>>, id: i64) -> Option<String> {
    desk.secret_uses.told(&desk, id)
}

/// He pressed „Пусни“ or „Продължи“. Waits for his word on the keys of the servers, for minutes if he takes them.
/// False: he did not answer, or has closed the session, and it is not to start.
#[tauri::command]
pub async fn ask_server_keys(desk: State<'_, Arc<Desk>>, id: i64) -> Result<bool, ()> {
    let desk = Arc::clone(&desk);
    let ask = move || {
        let Some(asks) = desk.secret_uses.before_start(&desk, id) else {
            return true;
        };
        let Some(said) = asks.answers() else {
            return false;
        };
        let now = Instant::now();
        desk.secret_uses.all_said().insert(id, (now, said));
        // When the start does not come, no key is kept for it. A later answer has another time.
        std::thread::spawn(move || {
            std::thread::sleep(FOR_A_START);
            let mut all = desk.secret_uses.all_said();
            if all.get(&id).is_some_and(|(at, _)| *at == now) {
                all.remove(&id);
            }
        });
        true
    };
    Ok(spawn_blocking(ask).await.unwrap_or(false))
}

/// The start that he pressed does not come: the question goes, and what he said is forgotten. `left`: he has
/// gone to another page meanwhile, and is told that nothing was started.
#[tauri::command]
pub fn forget_server_keys(desk: State<'_, Arc<Desk>>, id: i64, left: bool) {
    desk.secret_uses.all_said().remove(&id);
    if let Some(uses) = desk.secret_uses.desk() {
        uses.stop_asking(&place_of(id), left);
    }
}

/// What a session gets of his MCP servers.
#[derive(Default)]
pub struct OfSession {
    program: PathBuf,
    codex: bool,
    all: AtStart,
    /// Of Codex in a terminal: the names of those that it would get in „Разговор“.
    pub only_in_talk: Vec<String>,
    /// Of a session in a separate copy: the names of those that would work in the project itself.
    pub in_project: Vec<String>,
}

/// A session in a separate copy gets no server whose line names the folder of the project: it would work there.
/// Takes them out and gives their names.
fn without_project(all: &mut AtStart, about: &About) -> Vec<String> {
    let project = Path::new(&about.project.folder);
    if about.folder == project {
        return vec![];
    }
    // What cannot be read as a text is held to lead there.
    let (out, goes): (Vec<_>, Vec<_>) = all.goes.drain(..).partition(|(_, one)| {
        serde_json::to_string(one).map_or(true, |text| {
            desk_copies::names(&text, &about.project.folder)
        })
    });
    all.goes = goes;
    out.into_iter().map(|(_, one)| one.name).collect()
}

impl OfSession {
    /// For the start: nothing when there is none. What he and the project have stays beside them. The
    /// option of Claude Code takes all that comes until the next one: nothing without a name may stand after it.
    /// For one start alone: for Codex each call makes a new mark.
    pub fn arguments(&self) -> Vec<OsString> {
        if !self.codex {
            return self.with(None);
        }
        // Without a mark no server goes: its name could be known beforehand.
        let mark = StartMark::new().ok();
        mark.map_or_else(Vec::new, |mark| self.with(Some(&mark)))
    }

    /// The same for his eyes: what is new with each start stands as three dots.
    pub fn shown(&self) -> Vec<OsString> {
        self.with(self.codex.then(StartMark::shown).as_ref())
    }

    fn with(&self, mark: Option<&StartMark>) -> Vec<OsString> {
        if self.all.goes.is_empty() {
            return vec![];
        }
        let servers: Vec<_> = self.all.goes.iter().map(|(n, one)| (*n, one)).collect();
        if let Some(mark) = mark {
            let settings = ForCodex::settings(&self.program, &servers, mark);
            return settings
                .into_iter()
                .flat_map(|one| ["-c".into(), one.into()])
                .collect();
        }
        let text = ForClaude::text(&self.program, &servers);
        vec!["--mcp-config".into(), text.into()]
    }

    /// The names of those that go, and of those that are for it and do not.
    pub fn names(&self) -> (Vec<String>, Vec<String>) {
        let goes = self.all.goes.iter().map(|(_, one)| one.name.clone());
        (goes.collect(), self.all.stays.clone())
    }
}

/// The second place of the costs: a session that deletes their file is seen. And the choices, and the MCP
/// servers.
struct InDatabase(Arc<OnceLock<Weak<Desk>>>);

impl InDatabase {
    fn with<T>(&self, what: impl FnOnce(&Projects) -> Result<T, DeskError>) -> io::Result<T> {
        let desk = self.0.get().and_then(Weak::upgrade);
        let desk = desk.ok_or_else(|| io::Error::other("the window is not there"))?;
        let done = desk.database().and_then(|projects| what(&projects));
        done.map_err(|e| io::Error::other(text(e)))
    }

    fn projects(&self) -> io::Result<Vec<KnownProject>> {
        let known = |project: desk_core::projects::Project| KnownProject {
            project: Project {
                number: project.id,
                folder: project.folder,
            },
            name: project.name,
        };
        let all = self.with(Projects::arrangement)?.projects;
        Ok(all.into_iter().map(known).collect())
    }
}

impl KeepsServers for InDatabase {
    fn all(&self) -> io::Result<Vec<KeptServer>> {
        let all = self.with(Projects::mcp_servers)?.into_iter();
        Ok(all
            .map(|(number, server, mark)| KeptServer {
                number,
                server,
                mark,
            })
            .collect())
    }

    fn next(&self) -> io::Result<i64> {
        self.with(Projects::next_mcp_server)
    }

    fn put(&self, one: &KeptServer) -> io::Result<()> {
        let kept = (one.number, one.server.clone(), one.mark.clone());
        self.with(|projects| projects.put_mcp_server(&kept))
    }

    fn remove(&self, number: i64) -> io::Result<()> {
        self.with(|projects| projects.remove_mcp_server(number))
    }
}

impl Second for InDatabase {
    fn read(&self) -> io::Result<Vec<Cost>> {
        let all = self.with(Projects::helper_costs)?.into_iter();
        Ok(all
            .map(|(number, at, cost)| Cost { number, at, cost })
            .collect())
    }

    fn keep(&self, Cost { number, at, cost }: Cost) -> io::Result<()> {
        self.with(|projects| projects.keep_helper_cost((number, at, cost)))
    }

    fn forget(&self, until: u64) -> io::Result<()> {
        self.with(|projects| projects.forget_helper_costs(until))
    }
}

impl Keeps for InDatabase {
    fn chosen(&self) -> io::Result<Option<String>> {
        self.with(Projects::helper_choices)
    }

    fn choose(&self, text: &str) -> io::Result<()> {
        self.with(|projects| projects.keep_helper_choices(text))
    }
}

fn made_up(port: Option<String>) -> u16 {
    port.and_then(|port| port.parse().ok())
        .filter(|port| *port != 0)
        .unwrap_or(NOBODY)
}

/// As the panels call it.
fn place_of(session: i64) -> String {
    format!("session-{session}")
}

/// At the end, so that no other program of the user is hidden by it. Once, also when two ask for it.
pub fn last_on_the_path(variables: &mut Vec<(OsString, OsString)>, tools: &Path) {
    // In quotes when there is a semicolon in it. With a quotation mark Windows makes no folder.
    let Ok(tools) = join_paths([tools]) else {
        return;
    };
    let path = variables
        .iter_mut()
        .find(|(name, _)| name.eq_ignore_ascii_case("PATH"));
    match path {
        Some((_, path)) if split_paths(path).any(|one| split_paths(&tools).eq([one])) => {}
        Some((_, path)) if !path.is_empty() => {
            path.push(";");
            path.push(tools);
        }
        Some((_, path)) => *path = tools,
        None => variables.push(("PATH".into(), tools)),
    }
}

/// Whose servers a session gets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Gets {
    Claude,
    Codex,
}

/// None for a program that gets no MCP server from here. Codex in a terminal is one: there `/new`, `/clear`,
/// `/fork` and a changed setting make it read `.codex/` of the project again. By then the session has seen the names
/// of its servers, and a line that it has written there lets their tools run without a question. SEEN with Codex
/// 0.180.0 on 2027-01-01. „Разговор“ has one conversation in a start and sends nothing of the kind.
fn gets(client: Client, way: Way) -> Option<Gets> {
    match client {
        Client::ClaudeCode => Some(Gets::Claude),
        Client::Codex => (way == Way::Conversation).then_some(Gets::Codex),
        Client::OpenCode => None,
    }
}

/// What the question says of a session.
pub(crate) struct About {
    name: String,
    project: Project,
    project_name: String,
    folder: PathBuf,
    /// Claude Code with another model too.
    gets: Option<Gets>,
    codex_in_terminal: bool,
    /// A model that is paid for each step gets no other one to ask.
    pub(crate) helpers: bool,
    /// Its model is of another company: it reads no `.env` and may ask for the names in it.
    names: bool,
    client: Client,
    /// The lead one of its project.
    leads: bool,
    /// It keeps the board of its project: the lead one, or the only one that is open.
    writes: bool,
}

impl About {
    pub(crate) fn place(self) -> (i64, PathBuf) {
        (self.project.number, self.project.folder.into())
    }
}

pub(crate) fn about(desk: &Desk, id: i64) -> Option<About> {
    let projects = desk.database().ok()?;
    let starts = projects.to_start(id).ok()?;
    let all = projects.arrangement().ok()?.projects;
    all.into_iter().find_map(|project| {
        let session = project.sessions.sessions.iter().find(|s| s.id == id)?;
        let mut others = project.sessions.sessions.iter().filter(|s| s.id != id);
        let writes = session.lead || others.all(|s| s.closed && !s.lead);
        Some(About {
            name: session.name.clone(),
            project: Project {
                number: project.id,
                folder: project.folder,
            },
            project_name: project.name,
            folder: starts.folder.clone(),
            gets: gets(starts.profile.client, starts.way),
            codex_in_terminal: starts.profile.client == Client::Codex
                && starts.way == Way::Terminal,
            helpers: starts.profile.other.is_none(),
            names: starts.profile.other.is_some(),
            client: starts.profile.client,
            // OpenCode takes no part in the tasks.
            leads: session.lead && starts.profile.client != Client::OpenCode,
            writes,
        })
    })
}

/// What a session has from before its start.
pub struct Before {
    uses: Arc<UseDesk>,
    place: String,
    word: Word,
    about: About,
    /// Of this start alone, out of its own arguments.
    marks: Vec<String>,
    keys: Vec<KeySaid>,
}

impl Before {
    /// Its program runs. When that cannot be told, the session goes on and cannot ask.
    pub fn begins(self, first: u32, holds: Holds) -> Option<Begun> {
        let codex = self.about.gets == Some(Gets::Codex);
        let of = |_| self.uses.carried_of(&self.about.project, codex);
        let servers = self.about.gets.map(of).unwrap_or_default();
        let session = Session {
            id: self.place,
            name: self.about.name,
            project: self.about.project,
            project_name: self.about.project_name,
            folder: self.about.folder,
            first,
            group: Arc::new(Held(holds)),
            helpers: self.about.helpers,
            names: self.about.names,
            codex,
            servers,
            marks: self.marks,
            keys: self.keys,
        };
        self.uses.begin(&self.word, session).ok()?;
        Some(Begun {
            uses: self.uses,
            word: self.word,
        })
    }
}

struct Held(Holds);

impl Group for Held {
    fn holds(&self, process: BorrowedHandle<'_>) -> bool {
        (self.0)(process)
    }
}

/// With it goes all that this run of the session was allowed, and its commands end. A later run in
/// the same place loses nothing.
pub struct Begun {
    uses: Arc<UseDesk>,
    word: Word,
}

impl Drop for Begun {
    fn drop(&mut self) {
        self.uses.end_of(&self.word);
    }
}

/// What the thread of the notices hears.
enum Heard {
    Asks(Vec<Asks>),
    /// The window goes.
    Over(Sender<()>),
}

/// From now on a notice says that a session asks, while the window is not before the eyes and the
/// notices are not switched off. A press on it brings the window, and the question is on it.
pub fn notify(app: &AppHandle, desk: &Arc<Desk>, outlet: Outlet) {
    let Some(uses) = desk.secret_uses.desk() else {
        return;
    };
    let wanted = Arc::new(AtomicBool::new(true));
    let switch = Arc::clone(&wanted);
    // The one switch, in „Общ преглед“.
    desk.picture.shown().watch("secret-question", move |word| {
        if let Picture::Picture(now) = word
            && let Some(notices) = now.notices
        {
            switch.store(notices.on, Ordering::Release);
        }
        true
    });
    let (say, hears) = channel();
    let _ = desk.secret_uses.bell.set(say.clone());
    uses.hear(move |asks| _ = say.send(Heard::Asks(asks)));
    let app = app.clone();
    let pressed: Pressed = Arc::new(move |_| {
        if let Some(window) = app.get_webview_window("main") {
            corner::show(&window);
        }
    });
    let desk = Arc::clone(desk);
    std::thread::spawn(move || {
        let tells = || wanted.load(Ordering::Acquire) && !desk.picture.is_before_the_eyes();
        let name = |id| about(&desk, id).map(|about| (about.project_name, about.name));
        ring(Bell::new(outlet), &hears, tells, name, &pressed);
    });
}

fn ring<N: Notices>(
    mut bell: Bell<N>,
    hears: &Receiver<Heard>,
    tells: impl Fn() -> bool,
    name: impl Fn(i64) -> Option<(String, String)>,
    pressed: &Pressed,
) {
    for heard in hears {
        match heard {
            Heard::Asks(asks) => bell.hear(&asks, &tells, &name, pressed),
            Heard::Over(done) => {
                bell.hear(&[], &tells, &name, pressed);
                let _ = done.send(());
                return;
            }
        }
    }
}

/// The notices about the questions, one at most for a session.
struct Bell<N> {
    notices: N,
    /// The questions that wait, whether told by a notice or not.
    known: BTreeSet<u64>,
    /// By session, the question that its notice is about.
    shown: BTreeMap<i64, u64>,
}

impl<N: Notices> Bell<N> {
    fn new(notices: N) -> Self {
        Self {
            notices,
            known: BTreeSet::new(),
            shown: BTreeMap::new(),
        }
    }

    /// `tells`: whether a notice is wanted now. `name`: what the user calls the project
    /// and the session.
    fn hear(
        &mut self,
        asks: &[Asks],
        tells: impl FnOnce() -> bool,
        name: impl Fn(i64) -> Option<(String, String)>,
        pressed: &Pressed,
    ) {
        let of = |ask: &Asks| match wanted(&ask.session) {
            Some(Wanted::Session(id)) => Some((id, (ask.number, ask.helper))),
            _ => None,
        };
        let waits: BTreeMap<i64, (u64, bool)> = asks.iter().filter_map(of).collect();
        let new: Vec<_> = waits
            .iter()
            .filter(|(_, (number, _))| !self.known.contains(number))
            .map(|(id, (number, helper))| (*id, *number, *helper))
            .collect();
        self.known = waits.values().map(|(number, _)| *number).collect();
        let gone: Vec<_> = self
            .shown
            .iter()
            .filter(|(id, number)| waits.get(id).map(|(now, _)| now) != Some(number))
            .map(|(id, _)| *id)
            .collect();
        for id in gone {
            self.shown.remove(&id);
            self.notices.take_back(notice(id));
        }
        if new.is_empty() || !tells() {
            return;
        }
        for (id, number, helper) in new {
            let wants = if helper {
                desk_words::text("помощник", "a helper")
            } else {
                desk_words::text("тайна", "a secret")
            };
            let text = match name(id) {
                Some((project, name)) => say!(
                    "{project}\n{name}: Иска {wants}",
                    "{project}\n{name}: Wants {wants}"
                ),
                None => say!("Една сесия иска {wants}.", "A session wants {wants}."),
            };
            // That Windows takes no notices is said in „Общ преглед“.
            if self
                .notices
                .show(notice(id), &text, Arc::clone(pressed))
                .is_ok()
            {
                self.shown.insert(id, number);
            }
        }
    }
}

/// The notices of the overview have the number of the session. This is another one of the same
/// session, and neither may take the other back.
fn notice(session: i64) -> i64 {
    -session
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parcels::tests::{Place, place};
    use desk_core::programs::find;
    use desk_secret_use_bridge::ServerDraft;
    use std::fs;
    use std::mem::take;

    fn variables(path: &str) -> Vec<(OsString, OsString)> {
        vec![("A".into(), "1".into()), ("Path".into(), path.into())]
    }

    fn programs(all: &Path, with_the_one_that_asks: bool) -> PathBuf {
        let programs = all.join("programs");
        fs::create_dir_all(programs.join(TOOLS)).unwrap();
        if with_the_one_that_asks {
            fs::write(programs.join(TOOLS).join(ASKS), "never run").unwrap();
        }
        programs
    }

    fn uses(all: &Path) -> SecretUses {
        SecretUses::open(&all.join("data"), &programs(all, true), false)
    }

    fn session_of(p: &Place) -> (String, i64) {
        let now = p.here.0.database().unwrap().arrangement().unwrap();
        let id = now.projects[0].sessions.sessions[0].id;
        (format!("session-{id}"), id)
    }

    #[test]
    fn a_session_gets_a_word_and_the_program_last_on_its_path() {
        let p = place();
        let all = tempfile::tempdir().unwrap();
        let uses = uses(all.path());
        let (name, _) = session_of(&p);
        let mut own = variables(r"C:\Windows;C:\one");
        assert!(uses.before(&p.here.0, &name, &[], &mut own).is_some());
        let tools = all.path().join("programs").join(TOOLS);
        let path = format!(r"C:\Windows;C:\one;{}", tools.display());
        assert_eq!(own[..2], variables(&path)[..]);
        assert_eq!(own.len(), 3);
        assert_eq!(own[2].0, desk_secret_use_bridge::VARIABLE);
        // Each start has a word of its own.
        let mut later = variables("");
        assert!(uses.before(&p.here.0, &name, &[], &mut later).is_some());
        assert_ne!(own[2].1, later[2].1);
        // Another part of the program can have put it there already.
        let mut there = variables(&path);
        assert!(uses.before(&p.here.0, &name, &[], &mut there).is_some());
        assert_eq!(there[..2], variables(&path)[..]);
    }

    #[test]
    fn a_plain_terminal_a_login_and_a_session_that_is_not_there_get_none() {
        let p = place();
        let all = tempfile::tempdir().unwrap();
        let uses = uses(all.path());
        let (_, id) = session_of(&p);
        let no_such = format!("session-{}", id + 100);
        for name in ["terminal-1-1", &format!("login-{id}"), &no_such, "друго"] {
            let mut own = variables(r"C:\Windows");
            assert!(
                uses.before(&p.here.0, name, &[], &mut own).is_none(),
                "{name}"
            );
            assert_eq!(own, variables(r"C:\Windows"), "{name}");
        }
    }

    #[test]
    fn without_the_program_that_asks_nothing_is_given_and_the_page_says_why() {
        let p = place();
        let all = tempfile::tempdir().unwrap();
        let data = all.path().join("data");
        let uses = SecretUses::open(&data, &programs(all.path(), false), false);
        let mut own = variables(r"C:\Windows");
        let (name, _) = session_of(&p);
        assert!(uses.before(&p.here.0, &name, &[], &mut own).is_none());
        assert_eq!(own, variables(r"C:\Windows"));
        let why = uses.desk().unwrap().uses(1).unwrap().why.unwrap();
        assert!(why.contains(r"tools\desk-secret.exe"), "{why}");
        let with = SecretUses::open(&data, &programs(all.path(), true), false);
        assert_eq!(with.desk().unwrap().uses(1).unwrap().why, None);
    }

    #[test]
    fn only_a_trial_may_have_the_program_that_asks_among_its_data() {
        let all = tempfile::tempdir().unwrap();
        let data = all.path().join("data");
        fs::create_dir_all(data.join(TOOLS)).unwrap();
        fs::write(data.join(TOOLS).join(ASKS), "never run").unwrap();
        let programs = programs(all.path(), true);
        let tools = |trial| SecretUses::open(&data, &programs, trial).tools.unwrap();
        assert_eq!(tools(true), data.join(TOOLS));
        assert_eq!(tools(false), programs.join(TOOLS));
    }

    #[test]
    fn the_costs_and_the_choices_of_the_helpers_stand_in_the_database_once_the_window_is_there() {
        let p = place();
        let costs = Arc::new(OnceLock::new());
        let second = InDatabase(costs.clone());
        let one = Cost {
            number: 3,
            at: 5,
            cost: 7,
        };
        assert!(second.read().is_err() && second.keep(one).is_err());
        assert!(second.chosen().is_err() && second.choose("{}").is_err());
        let _ = costs.set(Arc::downgrade(&p.here.0));
        second.keep(one).unwrap();
        assert_eq!(second.read().unwrap(), [one]);
        second.forget(5).unwrap();
        assert_eq!(second.read().unwrap(), []);
        assert_eq!(second.chosen().unwrap(), None);
        second.choose("{}").unwrap();
        assert_eq!(second.chosen().unwrap().as_deref(), Some("{}"));
    }

    #[test]
    fn a_session_starts_with_his_servers_and_codex_in_a_terminal_has_none() {
        let p = place();
        let desk = &p.here.0;
        let all = tempfile::tempdir().unwrap();
        let uses = uses(all.path());
        uses.has(desk);
        let (_, codex) = session_of(&p);
        fs::write(
            p.all.path().join("programs").join("claude.exe"),
            "never run",
        )
        .unwrap();
        let there = p.all.path().join("programs");
        let claude = find(Client::ClaudeCode, there.as_os_str()).unwrap();
        let add = || {
            let made = desk.projects().unwrap().add_session(
                p.project,
                "claude-work",
                Way::Terminal,
                &claude,
            );
            made.unwrap().chosen.unwrap()
        };
        let id = add();
        assert!(
            uses.servers(desk, id).arguments().is_empty(),
            "there is none"
        );

        let page = uses.desk().unwrap();
        let draft = ServerDraft {
            name: "Сайт".into(),
            short: "site".into(),
            line: "https://a.example/mcp".into(),
            address: true,
            all: true,
            projects: vec![],
            claude: true,
            codex: true,
            key: None,
            in_project: false,
        };
        let look = page.look_at_server(None, draft.clone()).unwrap();
        page.keep_server(None, draft, &look.print, false).unwrap();
        let of = uses.servers(desk, id);
        assert_eq!(of.names(), (vec!["Сайт".to_owned()], vec![]));
        let arguments = of.arguments();
        assert_eq!(
            (arguments.len(), &arguments[0]),
            (2, &"--mcp-config".into())
        );
        assert!(
            arguments[1]
                .to_str()
                .unwrap()
                .contains("https://a.example/mcp")
        );
        let wanted = |ending: &str| {
            [
                "-c".to_owned(),
                format!(r#"mcp_servers.desk-site-{ending}.url="https://a.example/mcp""#),
                "-c".to_owned(),
                format!(r#"mcp_servers.desk-site-{ending}.default_tools_approval_mode="prompt""#),
            ]
            .map(OsString::from)
        };
        // In a terminal it gets none: a new one, one that is continued there, and one that goes there out of
        // „Разговор“.
        let way = |way| drop(desk.projects().unwrap().set_way(codex, way).unwrap());
        let none = |when: &str| {
            let of = uses.servers(desk, codex);
            assert!(of.arguments().is_empty() && of.shown().is_empty(), "{when}");
            assert_eq!(of.names(), (vec![], vec![]), "{when}");
            assert_eq!(of.only_in_talk, ["Сайт"], "{when}");
            assert!(uses.before_start(desk, codex).is_none(), "{when}");
            assert_eq!(about(desk, codex).unwrap().gets, None, "{when}");
        };
        none("new");
        desk.projects().unwrap().started(codex, None).unwrap();
        none("continued");
        way(Way::Conversation);
        let of = uses.servers(desk, codex);
        assert!(!of.arguments().is_empty() && of.only_in_talk.is_empty());
        let number = Some("0199f3a2-7c11-7d02-9b1e-5a3c2f7e8d10");
        desk.projects().unwrap().started(codex, number).unwrap();
        way(Way::Terminal);
        none("out of a conversation");
        way(Way::Conversation);
        let of = uses.servers(desk, codex);
        assert_eq!(of.shown(), wanted("…"));
        let ending = |all: &[OsString]| {
            let own = all[1].to_str().unwrap().to_owned();
            let name = own.split('.').nth(1).unwrap().to_owned();
            name.strip_prefix("desk-site-").unwrap().to_owned()
        };
        let (one, other) = (of.arguments(), of.arguments());
        assert_eq!(one, wanted(&ending(&one)));
        assert_eq!(ending(&one).len(), 8);
        assert_ne!(ending(&one), ending(&other), "each start has its own");
        assert!(uses.servers(desk, 99).arguments().is_empty());
        assert_eq!(about(desk, id).unwrap().gets, Some(Gets::Claude));
        assert_eq!(about(desk, codex).unwrap().gets, Some(Gets::Codex));
    }

    fn words(all: &[&str]) -> Vec<OsString> {
        all.iter().map(OsString::from).collect()
    }

    #[test]
    fn the_text_of_the_start_stands_where_each_program_reads_it() {
        let text = "one\n- \"n8n\"";
        let mut claude = words(&["--resume", "x"]);
        say_at_start(Client::ClaudeCode, text, &mut claude);
        assert_eq!(claude, words(&["--resume", "x", SAYS, text]));
        // It goes by a file of ours that its settings name.
        let mut open = vec![];
        say_at_start(Client::OpenCode, text, &mut open);
        assert!(open.is_empty());
        // One option for both, and the line about the other model stays first.
        let mut other = words(&["--settings", "{}", SAYS, "You are GLM.", "--model", "glm"]);
        say_at_start(Client::ClaudeCode, text, &mut other);
        let both = format!("You are GLM.\n\n{text}");
        assert_eq!(
            other,
            words(&["--settings", "{}", SAYS, &both, "--model", "glm"])
        );

        let own = r#"developer_instructions="one\n- \"n8n\"""#;
        for before in [&["codex.js"][..], &["codex.js", "resume"], &[]] {
            let mut codex = words(&[before, &[FIRST_OF_CODEX, "-c", "a=b"]].concat());
            say_at_start(Client::Codex, text, &mut codex);
            let wanted = [before, &["-c", own, FIRST_OF_CODEX, "-c", "a=b"]].concat();
            assert_eq!(codex, words(&wanted));
        }
        let mut servers = words(&["-c", "mcp_servers.x=1"]);
        say_at_start(Client::Codex, text, &mut servers);
        assert_eq!(servers, words(&["-c", own, "-c", "mcp_servers.x=1"]));
    }

    /// Windows takes 32,767 signs for a start, and each quotation mark is written eight times as long on the way.
    #[test]
    fn a_start_has_room_for_the_longest_text() {
        let value = desk_secrets_bridge::Hidden::new("example-not-real".into());
        let home = tempfile::tempdir().unwrap();
        let store = Store::at(home.path());
        for number in 0..40 {
            let (name, note) = (format!("{number}{}", "\"".repeat(70)), "\"".repeat(200));
            store
                .add_told(&name, (&note, &note), &value, vec![], false)
                .unwrap();
        }
        let project = Project {
            number: 1,
            folder: r"C:\made up".into(),
        };
        let mut all = store.list().unwrap();
        for one in &mut all {
            one.projects = vec![project.clone()].into();
        }
        let gives = Gives {
            secrets: Some(all),
            ..Gives::default()
        };
        let text = told(&project, &gives);
        assert!(text.contains(" more: `desk-secret list`") && text.len() > 5_000);
        for client in [Client::ClaudeCode, Client::Codex] {
            let mut arguments = vec![];
            say_at_start(client, &text, &mut arguments);
            // Beside it there is room for the servers and the rest.
            arguments.push("x".repeat(6_000).into());
            let started = std::process::Command::new(r"C:\Windows\System32\where.exe")
                .args(arguments)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
            assert!(started.is_ok(), "{client:?} {started:?}");
        }
    }

    #[test]
    fn a_session_is_told_only_what_it_has() {
        let p = place();
        let desk = &p.here.0;
        let (_, id) = session_of(&p);
        let own = about(desk, id).unwrap().project;
        let all = tempfile::tempdir().unwrap();
        // Without the small program it cannot ask, so it is not sent to look for it.
        let bare = programs(&all.path().join("bare"), false);
        let none = SecretUses::open(&all.path().join("none"), &bare, false);
        assert_eq!(none.told(desk, id), None);

        let uses = uses(all.path());
        let store = uses.store(Path::new("made already"));
        let value = || desk_secrets_bridge::Hidden::new("example-not-real".into());
        assert!(uses.told(desk, id).unwrap().contains("No keys here"));
        let other = Project {
            number: 99,
            folder: r"C:\other".into(),
        };
        store.add("Чужд", &value(), vec![other], false).unwrap();
        let address = ("https://n8n.example.com", "");
        store
            .add_told("n8n", address, &value(), vec![own], false)
            .unwrap();
        let text = uses.told(desk, id).unwrap();
        assert!(
            text.ends_with("\n- \"n8n\" at \"https://n8n.example.com\""),
            "{text}"
        );
        assert!(!text.contains("Чужд") && !text.contains("example-not-real"));
        assert!(!text.contains("You lead"));
        desk.projects().unwrap().set_lead(id, true).unwrap();
        let text = uses.told(desk, id).unwrap();
        assert!(text.ends_with("You lead: `desk-secret help tasks`"));
        assert_eq!(uses.told(desk, 99), None);
    }

    /// One that reads `.env` itself is told nothing of it, and would be refused.
    #[test]
    fn only_a_session_with_another_model_may_ask_for_the_names_in_env() {
        let line = "Names in .env: `desk-secret names`";
        let all = tempfile::tempdir().unwrap();
        let uses = uses(all.path());
        let p = place();
        let (_, id) = session_of(&p);
        assert!(!about(&p.here.0, id).unwrap().names);
        assert!(!uses.told(&p.here.0, id).unwrap().contains(line));
        for way in [Way::Terminal, Way::Conversation] {
            let paid = crate::other_models::tests::paid(way);
            let desk = &paid.p.here.0;
            assert!(about(desk, paid.session).unwrap().names);
            assert!(uses.told(desk, paid.session).unwrap().ends_with(line));
        }
    }

    #[test]
    fn a_trial_asks_only_a_service_of_this_computer() {
        for (port, taken) in [
            (None, NOBODY),
            (Some(""), NOBODY),
            (Some("0"), NOBODY),
            (Some("4711"), 4711),
        ] {
            assert_eq!(made_up(port.map(String::from)), taken);
        }
    }

    #[test]
    fn what_the_question_says_of_a_session_is_what_the_window_calls_it() {
        let p = place();
        let (_, id) = session_of(&p);
        let about = about(&p.here.0, id).unwrap();
        let now = p.here.0.database().unwrap().arrangement().unwrap();
        let project = &now.projects[0];
        assert_eq!(about.name, "Преглед");
        assert_eq!(about.project_name, project.name);
        // As the page of the secrets writes a project down.
        assert_eq!(about.project.number, project.id);
        assert_eq!(about.project.folder, project.folder);
        assert_eq!(about.folder, PathBuf::from(&project.folder));
        // Its account is one of a login. One with a key is in the tests of `other_models.rs`.
        assert!(about.helpers);
    }

    /// Writes down what Windows would have been given.
    #[derive(Clone, Default)]
    struct Told(Arc<Mutex<Vec<String>>>);

    impl Notices for Told {
        fn show(&mut self, session: i64, text: &str, _: Pressed) -> Result<(), String> {
            self.0.lock().unwrap().push(format!("{session} {text}"));
            Ok(())
        }

        fn take_back(&mut self, session: i64) {
            self.0.lock().unwrap().push(format!("{session} back"));
        }

        fn clear(&mut self) {}
    }

    /// A question with such a number is for a helper.
    const HELPER: u64 = 1000;

    fn asks(all: &[(u64, i64)]) -> Vec<Asks> {
        let one = |(number, id): &(u64, i64)| Asks {
            number: *number,
            session: format!("session-{id}"),
            helper: *number >= HELPER,
        };
        all.iter().map(one).collect()
    }

    /// Hears these questions one after another, and gives what Windows would have got at each.
    fn heard(steps: &[(&[(u64, i64)], bool)]) -> Vec<Vec<String>> {
        let told = Told::default();
        let mut bell = Bell::new(told.clone());
        let pressed: Pressed = Arc::new(|_| {});
        let name = |id: i64| (id != 9).then(|| ("Магазин".into(), format!("Сесия {id}")));
        let steps = steps.iter().map(|(all, tells)| {
            bell.hear(&asks(all), || *tells, name, &pressed);
            take(&mut *told.0.lock().unwrap())
        });
        steps.collect()
    }

    #[test]
    fn the_notice_says_whether_it_is_a_secret_or_a_helper() {
        let told = heard(&[(&[(1, 5), (HELPER, 6)], true), (&[(HELPER + 1, 9)], true)]);
        assert_eq!(
            told,
            [
                vec![
                    "-5 Магазин\nСесия 5: Иска тайна",
                    "-6 Магазин\nСесия 6: Иска помощник"
                ],
                vec!["-5 back", "-6 back", "-9 Една сесия иска помощник."],
            ]
        );
    }

    #[test]
    fn a_question_while_the_user_is_elsewhere_gives_one_notice_until_it_is_gone() {
        let told = heard(&[
            (&[(1, 5)], true),
            (&[(1, 5), (2, 6)], true),
            (&[(2, 6)], true),
            (&[], true),
        ]);
        // A number below zero: the notices of the overview have those above it.
        let expected: [&[&str]; 4] = [
            &["-5 Магазин\nСесия 5: Иска тайна"],
            &["-6 Магазин\nСесия 6: Иска тайна"],
            &["-5 back"],
            &["-6 back"],
        ];
        assert_eq!(told, expected);
    }

    #[test]
    fn who_sees_the_window_gets_no_notice_and_not_later_for_the_same_question() {
        let told = heard(&[
            (&[(1, 5)], false),
            (&[(1, 5), (2, 6)], true),
            (&[(1, 5)], true),
            (&[], true),
        ]);
        let expected: [&[&str]; 4] = [&[], &["-6 Магазин\nСесия 6: Иска тайна"], &["-6 back"], &[]];
        assert_eq!(told, expected);
    }

    #[test]
    fn the_next_question_of_the_same_session_is_told_too() {
        let told = heard(&[(&[(1, 5)], true), (&[(2, 5)], true), (&[], true)]);
        let expected: [&[&str]; 3] = [
            &["-5 Магазин\nСесия 5: Иска тайна"],
            &["-5 back", "-5 Магазин\nСесия 5: Иска тайна"],
            &["-5 back"],
        ];
        assert_eq!(told, expected);
    }

    #[test]
    fn a_session_whose_name_is_not_known_still_calls() {
        let told = heard(&[(&[(1, 9)], true)]);
        assert_eq!(told, [["-9 Една сесия иска тайна."]]);
    }

    #[test]
    fn with_the_window_the_notices_go_and_no_new_one_comes() {
        let told = Told::default();
        let (say, hears) = channel();
        let (done, taken) = channel();
        say.send(Heard::Asks(asks(&[(1, 5)]))).unwrap();
        say.send(Heard::Over(done)).unwrap();
        say.send(Heard::Asks(asks(&[(2, 6)]))).unwrap();
        let pressed: Pressed = Arc::new(|_| {});
        ring(Bell::new(told.clone()), &hears, || true, |_| None, &pressed);
        taken.recv().unwrap();
        let all = take(&mut *told.0.lock().unwrap());
        assert_eq!(all, ["-5 Една сесия иска тайна.", "-5 back"]);
    }
}
