//! A window, its sessions and the user, with real programs, pipes and jobs, and made-up secrets.
#![allow(dead_code)]
pub mod job;

use desk_secret_use::{
    Answer, Choices, ForCodex, Group, HelperNews, HelperSetup, KeySaid, McpKept, News, Patience,
    Question, Server, Session, Setup, Uses, Window, Word, Written, past_uses,
};
use desk_secrets::{Hidden, Project, Store};
use serde_json::{Value, json};
use std::collections::{HashMap, VecDeque};
use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Condvar, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};

pub const DESK_SECRET: &str = env!("CARGO_BIN_EXE_desk-secret");
pub const DESK_HELPER: &str = env!("CARGO_BIN_EXE_desk-helper");
pub const DESK_MCP: &str = env!("CARGO_BIN_EXE_desk-mcp");
pub const STAND_IN: &str = env!("CARGO_BIN_EXE_desk-secret-stand-in");
pub const COMMAND: &str = "desk-secret-stand-in";
pub const KEY: &str = "example-Shop/key+7f3a=not-real";
/// The name of a session with a model of another company.
pub const NAMES: &str = "names";
pub const OTHER: &str = "another_made_up_value_55";
/// Long, because this computer may be busy with something else.
pub const SOON: Duration = Duration::from_secs(60);

/// Plays the user: gives the answers it was told, one for each question, and then none.
#[derive(Default)]
pub struct Person {
    seen: Mutex<Seen>,
    changed: Condvar,
    uses: OnceLock<Weak<Uses>>,
}

#[derive(Default)]
struct Seen {
    answers: VecDeque<Answer>,
    questions: Vec<Question>,
    news: Vec<News>,
    helper: Vec<HelperNews>,
}

impl Window for Person {
    fn ask(&self, question: Question) {
        let mut seen = self.seen.lock().unwrap();
        let (number, answer) = (question.number, seen.answers.pop_front());
        seen.questions.push(question);
        drop(seen);
        self.changed.notify_all();
        if let Some(answer) = answer {
            self.uses.get().unwrap().upgrade().unwrap().answer(number, answer);
        }
    }

    fn tell(&self, news: News) {
        self.seen.lock().unwrap().news.push(news);
        self.changed.notify_all();
    }

    fn helper(&self, news: HelperNews) {
        let mut seen = self.seen.lock().unwrap();
        let asked = match &news {
            HelperNews::Question(question) => Some(question.number).zip(seen.answers.pop_front()),
            _ => None,
        };
        seen.helper.push(news);
        drop(seen);
        self.changed.notify_all();
        if let Some((number, answer)) = asked {
            self.uses.get().unwrap().upgrade().unwrap().answer(number, answer);
        }
    }
}

impl Person {
    pub fn will_say(&self, answers: &[Answer]) {
        self.seen.lock().unwrap().answers.extend(answers);
    }

    pub fn questions(&self) -> Vec<Question> {
        self.seen.lock().unwrap().questions.clone()
    }

    pub fn news(&self) -> Vec<News> {
        self.seen.lock().unwrap().news.clone()
    }

    pub fn helper_news(&self) -> Vec<HelperNews> {
        self.seen.lock().unwrap().helper.clone()
    }

    pub fn until_helper(&self, wanted: impl Fn(&HelperNews) -> bool) -> HelperNews {
        self.wait(|seen| seen.helper.iter().find(|n| wanted(n)).cloned())
    }

    /// The question with this place, from 0, when it is there.
    pub fn question(&self, place: usize) -> Question {
        self.wait(|seen| seen.questions.get(place).cloned())
    }

    pub fn until_news(&self, wanted: impl Fn(&News) -> bool) -> News {
        self.wait(|seen| seen.news.iter().find(|n| wanted(n)).cloned())
    }

    fn wait<T>(&self, ready: impl Fn(&Seen) -> Option<T>) -> T {
        let (mut seen, until) = (self.seen.lock().unwrap(), Instant::now() + SOON);
        loop {
            if let Some(it) = ready(&seen) {
                return it;
            }
            assert!(
                Instant::now() < until,
                "it did not come; seen: {:?} {:?}",
                seen.news,
                seen.helper
            );
            seen = self.changed.wait_timeout(seen, Duration::from_millis(50)).unwrap().0;
        }
    }
}

/// In place of the mark of one: from then on the list cannot be read.
pub const UNREAD: &[u8] = b"unread";

/// The MCP servers of the window, by their numbers.
pub type ServerList = Arc<Mutex<HashMap<i64, McpKept>>>;

pub struct Desk {
    pub servers: ServerList,
    pub uses: Option<Arc<Uses>>,
    pub person: Arc<Person>,
    pub store: Store,
    pub data: PathBuf,
    pub root: PathBuf,
    pub place: tempfile::TempDir,
    /// What plays the client of the next session.
    pub client: PathBuf,
}

pub fn desk() -> Desk {
    desk_that_waits(SOON)
}

pub fn desk_that_waits(patience: Duration) -> Desk {
    desk_with(patience, HelperSetup::none())
}

/// With a made-up service, and what the user has chosen at this moment. `all`: how long a task may take.
pub fn desk_with_helpers(
    service: Server,
    choices: Arc<Mutex<Option<Choices>>>,
    all: Duration,
) -> Desk {
    let choices = Box::new(move |_: &Project| choices.lock().unwrap().clone());
    let patience = Patience { step: Duration::from_secs(20), all };
    desk_with(SOON, HelperSetup { server: service, patience, choices, second: None })
}

fn desk_with(patience: Duration, helpers: HelperSetup) -> Desk {
    desk_where(patience, helpers, |_| vec![])
}

/// `more`: variables of the window, in place of the usual ones with the same name. It gets the folder of the trial.
pub fn desk_where(
    patience: Duration,
    helpers: HelperSetup,
    more: impl FnOnce(&Path) -> Vec<(OsString, OsString)>,
) -> Desk {
    let place = tempfile::tempdir().unwrap();
    let root = place.path().canonicalize().unwrap();
    let root = PathBuf::from(root.to_str().unwrap().trim_start_matches(r"\\?\"));
    let (data, tools) = (root.join("data"), root.join("tools"));
    fs::create_dir(&data).unwrap();
    fs::create_dir(&tools).unwrap();
    let store = Store::at(&data);
    let person = Arc::new(Person::default());
    let mut variables = given(&tools);
    for (name, value) in more(&root) {
        variables.retain(|(own, _)| !own.eq_ignore_ascii_case(&name));
        variables.push((name, value));
    }
    let servers = ServerList::default();
    let setup = Setup {
        store: store.clone(),
        folder: data.clone(),
        variables: Box::new(move || variables.clone()),
        patience,
        helpers,
        servers: Box::new({
            let servers = servers.clone();
            move |number| match servers.lock().unwrap().get(&number) {
                // The list itself cannot be read.
                Some((_, mark)) if mark == UNREAD => Err(std::io::Error::other("made up")),
                own => Ok(own.cloned()),
            }
        }),
        client: DESK_MCP.into(),
    };
    let uses = Arc::new(Uses::start(setup, person.clone()).unwrap());
    let _ = person.uses.set(Arc::downgrade(&uses));
    let client = STAND_IN.into();
    Desk { servers, uses: Some(uses), person, store, data, root, place, client }
}

/// What the window gives: the names that Windows needs, and a PATH with the stand-in in it.
pub fn given(tools: &Path) -> Vec<(OsString, OsString)> {
    let kept =
        ["SYSTEMROOT", "WINDIR", "SYSTEMDRIVE", "TEMP", "TMP", "PATHEXT", "COMSPEC", "USERPROFILE"];
    let own = std::env::vars_os();
    let mut list: Vec<_> =
        own.filter(|(n, _)| kept.contains(&n.to_string_lossy().to_uppercase().as_str())).collect();
    let programs = Path::new(STAND_IN).parent().unwrap();
    list.push(("Path".into(), std::env::join_paths([tools, programs]).unwrap()));
    // As if the window had one by mistake.
    list.push(("PROJECT_DESK_SESSION".into(), "made up".into()));
    list
}

impl Desk {
    pub fn uses(&self) -> &Arc<Uses> {
        self.uses.as_ref().unwrap()
    }

    /// The folder of a project, made at the first call.
    pub fn project(&self, number: i64) -> Project {
        let folder = self.root.join(format!("Проект {number}"));
        fs::create_dir_all(&folder).unwrap();
        Project { number, folder: folder.to_str().unwrap().into() }
    }

    pub fn secret(&self, name: &str, value: &str, project: i64) -> i64 {
        let value = Hidden::new(value.into());
        self.store.add(name, &value, vec![self.project(project)], false).unwrap()
    }

    pub fn written(&self) -> Vec<Written> {
        past_uses(&self.data).unwrap()
    }

    /// A session that runs, in a job of its own, and is known to the window.
    pub fn session(&self, id: &str, project: i64) -> Talk {
        self.session_with(id, project, vec![])
    }

    /// The same, started with these MCP servers.
    pub fn session_with(&self, id: &str, project: i64, servers: Vec<i64>) -> Talk {
        self.session_after(id, project, servers, vec![])
    }

    /// The same, after what he said of their keys.
    pub fn session_after(
        &self,
        id: &str,
        project: i64,
        servers: Vec<i64>,
        keys: Vec<KeySaid>,
    ) -> Talk {
        self.session_of(id, project, None, servers, keys)
    }

    /// The same, of Codex or not.
    pub fn session_of(
        &self,
        id: &str,
        project: i64,
        codex: Option<&[OsString]>,
        servers: Vec<i64>,
        keys: Vec<KeySaid>,
    ) -> Talk {
        let word = self.uses().word().unwrap();
        let (name, content) = word.variable();
        let folder = self.project(project).folder;
        let mut talk = Talk::start(&self.client, &folder, &[(name, &content)]);
        let session = Session {
            id: id.into(),
            name: format!("Сесия {id}"),
            project: self.project(project),
            project_name: format!("Проект {project}"),
            folder: self.project(project).folder.into(),
            first: talk.child.id(),
            group: talk.job.clone(),
            helpers: true,
            names: id == NAMES,
            codex: codex.is_some(),
            servers,
            marks: codex.map(ForCodex::marks).unwrap_or_default(),
            keys,
        };
        self.uses().begin(&word, session).unwrap();
        talk.word = content;
        talk.given = Some(word);
        talk
    }
}

type Lines = HashMap<u64, VecDeque<String>>;

/// The stand-in for a client, with its job.
pub struct Talk {
    child: Child,
    pub job: Arc<dyn Group>,
    pub word: String,
    /// The same, as the window has it.
    pub given: Option<Word>,
    pub folder: PathBuf,
    done: Arc<(Mutex<HashMap<u64, Done>>, Condvar)>,
    /// What a program that talks has printed and nobody has taken.
    lines: Arc<(Mutex<Lines>, Condvar)>,
    next: Mutex<u64>,
}

#[derive(Debug, Clone)]
pub struct Done {
    pub code: i64,
    /// Of the output, in bytes.
    pub length: u64,
    pub output: String,
    pub errors: String,
}

impl Talk {
    fn start(client: &Path, folder: &str, variables: &[(&str, &str)]) -> Self {
        let mut command = Command::new(client);
        command.arg("session").envs(variables.iter().copied()).current_dir(folder);
        // What an asker has must not reach a command.
        command.env("NODE_OPTIONS", "--made-up").env("CLAUDE_CONFIG_DIR", "made up");
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        let (mut child, job) = job::start(&mut command).unwrap();
        let done = Arc::new((Mutex::new(HashMap::new()), Condvar::new()));
        let (output, all) = (child.stdout.take().unwrap(), done.clone());
        let lines = Arc::new((Mutex::new(Lines::new()), Condvar::new()));
        let said = lines.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                let one: Value = serde_json::from_str(&line).unwrap();
                let text = |name: &str| one[name].as_str().unwrap().to_owned();
                if one["line"].is_string() {
                    let number = one["number"].as_u64().unwrap();
                    said.0.lock().unwrap().entry(number).or_default().push_back(text("line"));
                    said.1.notify_all();
                    continue;
                }
                let done = Done {
                    code: one["code"].as_i64().unwrap_or(-1),
                    length: one["length"].as_u64().unwrap(),
                    output: text("output"),
                    errors: text("errors"),
                };
                all.0.lock().unwrap().insert(one["number"].as_u64().unwrap(), done);
                all.1.notify_all();
            }
        });
        let (word, folder, next) = (String::new(), folder.into(), Mutex::new(0));
        Self { child, job: Arc::new(job), word, given: None, folder, done, lines, next }
    }

    /// Of its process.
    pub fn number(&self) -> u32 {
        self.child.id()
    }

    pub fn order(&self, mut order: Value) -> u64 {
        let mut number = self.next.lock().unwrap();
        *number += 1;
        order["number"] = json!(*number);
        writeln!(self.child.stdin.as_ref().unwrap(), "{order}").unwrap();
        *number
    }

    /// `desk-mcp` as a client starts it: it goes on until its input ends.
    pub fn serve(&self, server: i64) -> u64 {
        self.serve_as(&[&server.to_string()])
    }

    pub fn serve_as(&self, arguments: &[&str]) -> u64 {
        self.order(json!({ "program": DESK_MCP, "arguments": arguments, "talks": true }))
    }

    /// `None`: the end of its input.
    pub fn say(&self, to: u64, text: Option<&str>) {
        self.order(json!({ "to": to, "text": text.map(|text| format!("{text}\n")) }));
    }

    pub fn line(&self, of: u64) -> String {
        let (all, changed) = &*self.lines;
        let (mut all, until) = (all.lock().unwrap(), Instant::now() + SOON);
        loop {
            if let Some(line) = all.get_mut(&of).and_then(VecDeque::pop_front) {
                return line;
            }
            assert!(Instant::now() < until, "no line came");
            all = changed.wait_timeout(all, Duration::from_millis(50)).unwrap().0;
        }
    }

    pub fn begin(&self, arguments: &[&str]) -> u64 {
        self.order(json!({ "program": DESK_SECRET, "arguments": arguments }))
    }

    pub fn result(&self, number: u64) -> Done {
        let (all, changed) = &*self.done;
        let (mut all, until) = (all.lock().unwrap(), Instant::now() + SOON);
        loop {
            if let Some(done) = all.remove(&number) {
                return done;
            }
            assert!(Instant::now() < until, "it did not end");
            all = changed.wait_timeout(all, Duration::from_millis(50)).unwrap().0;
        }
    }

    pub fn is_done(&self, number: u64) -> bool {
        self.done.0.lock().unwrap().contains_key(&number)
    }

    /// `desk-secret` with these arguments, to its end.
    pub fn run(&self, arguments: &[&str]) -> Done {
        self.result(self.begin(arguments))
    }

    /// `desk-secret run --as KEY=<name> -- <the stand-in for a command>`
    pub fn with(&self, name: &str, command: &[&str]) -> Done {
        self.result(self.begin_with(name, command))
    }

    pub fn begin_with(&self, name: &str, command: &[&str]) -> u64 {
        let wanted = format!("SHOP_KEY={name}");
        self.begin(&[&["run", "--as", &wanted, "--", COMMAND], command].concat())
    }

    /// The client stops the program that asked.
    pub fn stop(&self, number: u64) {
        writeln!(self.child.stdin.as_ref().unwrap(), "{}", json!({ "stop": number })).unwrap();
    }
}

impl Drop for Talk {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Whether the program that wrote these beats is gone, by the word of Windows.
pub fn is_gone(file: &Path) -> bool {
    let text = fs::read_to_string(file).unwrap();
    let number = text.split(' ').next().unwrap().parse().unwrap();
    let until = Instant::now() + Duration::from_secs(5);
    while job::runs(number) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    !job::runs(number)
}

/// Whether a program beats there.
pub fn beats(file: &Path) -> bool {
    fs::read_to_string(file).is_ok_and(|text| text.contains('.'))
}

pub fn until(what: &str, ready: impl Fn() -> bool) {
    let end = Instant::now() + SOON;
    while !ready() {
        assert!(Instant::now() < end, "it did not come: {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}
