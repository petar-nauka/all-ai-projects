//! What plays the sessions: a real program in a job of its own for each, started as the window
//! starts Claude Code, and in it the real `desk-secret`. What it asks for is written here.

use crate::job;
use desk_secret_use_bridge::{KnownProject, Session, UseDesk, Word};
use desk_secrets::{Hidden, Project, Store};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::{env, fs};

const SESSIONS: [(&str, &str, i64); 2] = [("s1", "Каталог", 1), ("s2", "Новини", 2)];
const PROJECTS: [(i64, &str); 2] = [(1, "Магазин"), (2, "Сайт на списанието")];
const SHOP: &str = "Ключ за магазина";
const SITE: &str = "Парола за сайта";
const NEWS: &str = "Ключ за новините";
/// Name, value, projects, a question each time.
const MADE_UP: [(&str, &str, &[i64], bool); 3] = [
    (SHOP, "example-shop-key-not-real", &[1], false),
    (SITE, "example-site-password-not-real", &[1, 2], true),
    (NEWS, "example-news-key-not-real", &[2], false),
];
/// A file of the project that a command names.
const FILE: &str = "check.mjs";

/// What a session asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum What {
    Usual,
    File,
    Two,
    EachTime,
    Mixed,
    Long,
    Code,
    Works,
    Fails,
    Missing,
    Broken,
    List,
}

/// The programs that the library has built: the real `desk-secret`, and the one that plays.
pub struct Programs {
    desk_secret: PathBuf,
    stand_in: PathBuf,
}

impl Programs {
    /// Beside this window in the folders of the project.
    pub fn find() -> io::Result<Self> {
        let me = env::current_exe()?;
        let root = me.ancestors().nth(5).unwrap_or(Path::new(""));
        let folder = root.join(r"crates\desk-secret-use\target\release");
        let one = |name: &str| {
            let path = folder.join(name);
            let missing = || {
                let words = format!("липсва {}: първо го построй, README.md", path.display());
                io::Error::other(words)
            };
            path.is_file().then_some(path.clone()).ok_or_else(missing)
        };
        Ok(Self {
            desk_secret: one("desk-secret.exe")?,
            stand_in: one("desk-secret-stand-in.exe")?,
        })
    }
}

#[derive(Clone, Serialize)]
pub struct Got {
    number: u64,
    session: String,
    /// None while it waits.
    code: Option<i64>,
    text: String,
}

struct Runs {
    child: Child,
    word: Word,
    /// The last request that has no end yet.
    last: u64,
}

#[derive(Default)]
struct State {
    runs: [Option<Runs>; 2],
    got: Vec<Got>,
    next: u64,
}

pub struct Played {
    root: PathBuf,
    programs: Programs,
    desk: Arc<UseDesk>,
    state: Arc<Mutex<State>>,
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

fn project(root: &Path, number: i64) -> (Project, &'static str) {
    let name = PROJECTS.iter().find(|(own, _)| *own == number).map_or("", |(_, name)| name);
    let folder = root.join("projects").join(name).to_string_lossy().into_owned();
    (Project { number, folder }, name)
}

/// As the window gives them to the page of the MCP servers.
pub fn projects(root: &Path) -> Vec<KnownProject> {
    let known = PROJECTS.iter().map(|(number, _)| project(root, *number));
    known.map(|(project, name)| KnownProject { project, name: name.into() }).collect()
}

/// The variables of a session and of a command: what Windows needs, and the programs of the trial.
pub fn variables(root: &Path) -> Vec<(OsString, OsString)> {
    let kept = ["SYSTEMROOT", "WINDIR", "SYSTEMDRIVE", "PATHEXT", "COMSPEC"];
    let own = env::vars_os();
    let mut list: Vec<_> =
        own.filter(|(n, _)| kept.contains(&n.to_string_lossy().to_uppercase().as_str())).collect();
    let windows = PathBuf::from(env::var_os("SystemRoot").unwrap_or_default()).join("System32");
    let path = [root.join("tools"), windows.join(r"WindowsPowerShell\v1.0"), windows];
    list.push(("Path".into(), env::join_paths(path).unwrap_or_default()));
    for name in ["TEMP", "TMP"] {
        list.push((name.into(), root.join("temp").into()));
    }
    list
}

/// The folders, the secrets and the programs, when they are not there yet.
pub fn make(root: &Path, store: &Store, programs: &Programs) -> io::Result<()> {
    for folder in ["data", "tools", "temp"] {
        fs::create_dir_all(root.join(folder))?;
    }
    for (number, _) in PROJECTS {
        fs::create_dir_all(project(root, number).0.folder)?;
    }
    fs::copy(&programs.stand_in, root.join(r"tools\shop.exe"))?;
    fs::write(root.join(r"tools\broken.exe"), "this is no program")?;
    if !root.join(r"data\secrets.desk").exists() {
        for (name, value, whose, each_time) in MADE_UP {
            let whose: Vec<_> = whose.iter().map(|number| project(root, *number).0).collect();
            let value = Hidden::new(value.into());
            store.add(name, &value, whose, each_time).map_err(io::Error::other)?;
        }
    }
    Ok(())
}

impl Played {
    pub fn new(root: PathBuf, programs: Programs, desk: Arc<UseDesk>) -> io::Result<Self> {
        let played = Self { root, programs, desk, state: Arc::default() };
        for which in 0..SESSIONS.len() {
            played.begin(which)?;
        }
        Ok(played)
    }

    fn begin(&self, which: usize) -> io::Result<()> {
        let (id, name, number) = SESSIONS[which];
        let (project, project_name) = project(&self.root, number);
        let word = self.desk.word()?;
        let mut command = Command::new(&self.programs.stand_in);
        command.arg("session").env_clear().envs(variables(&self.root)).current_dir(&project.folder);
        let (variable, content) = word.variable();
        command.env(variable, content).stdin(Stdio::piped()).stdout(Stdio::piped());
        let (mut child, job) = job::start(&mut command)?;
        let session = Session {
            id: id.into(),
            name: name.into(),
            folder: project.folder.clone().into(),
            project,
            project_name: project_name.into(),
            first: child.id(),
            group: Arc::new(job),
            helpers: true,
            names: false,
            codex: false,
            servers: vec![],
            marks: vec![],
            keys: vec![],
        };
        self.desk.begin(&word, session)?;
        let (output, state) = (child.stdout.take(), self.state.clone());
        std::thread::spawn(move || {
            for line in BufReader::new(output.unwrap()).lines().map_while(Result::ok) {
                let Ok(done) = serde_json::from_str::<Value>(&line) else { continue };
                let text = |name: &str| done[name].as_str().unwrap_or_default().to_owned();
                let mut state = lock(&state);
                if let Some(got) = state.got.iter_mut().find(|g| done["number"] == g.number) {
                    got.code = Some(done["code"].as_i64().unwrap_or(-1));
                    got.text = text("output") + &text("errors");
                }
            }
        });
        lock(&self.state).runs[which] = Some(Runs { child, word, last: 0 });
        Ok(())
    }

    /// The session has ended, or it is started again with a new word.
    pub fn turn(&self, which: usize, on: bool) -> io::Result<()> {
        let runs = lock(&self.state).runs[which].take();
        if let Some(mut runs) = runs {
            self.desk.end(SESSIONS[which].0);
            let _ = runs.child.kill();
            let _ = runs.child.wait();
        }
        if on { self.begin(which) } else { Ok(()) }
    }

    /// The session is started again, and the end of its earlier program is heard only after that.
    pub fn again(&self, which: usize) -> io::Result<()> {
        let earlier = lock(&self.state).runs[which].take();
        self.begin(which)?;
        if let Some(mut earlier) = earlier {
            self.desk.end_of(&earlier.word);
            let _ = earlier.child.kill();
            let _ = earlier.child.wait();
        }
        Ok(())
    }

    pub fn ask(&self, which: usize, what: What) -> io::Result<()> {
        let own = [SHOP, NEWS][which];
        let one = |arguments: &[&str]| (vec![format!("SHOP_KEY={own}")], words(arguments));
        let (secrets, command) = match what {
            What::Usual => one(&["shop", "say", "SHOP_KEY"]),
            What::File => {
                self.change(which)?;
                one(&["shop", "arguments", FILE, "--shop", "https://shop.example"])
            }
            What::Two => (
                vec![format!("SHOP_KEY={own}"), format!("SITE_PASSWORD={SITE}")],
                words(&["shop", "say", "SITE_PASSWORD"]),
            ),
            What::EachTime => {
                (vec![format!("SITE_PASSWORD={SITE}")], words(&["shop", "say", "SITE_PASSWORD"]))
            }
            // The first letter of the address is Cyrillic.
            What::Mixed => one(&["shop", "arguments", "--to", "https://\u{441}hop.example/orders"]),
            What::Long => {
                let mut all = words(&["shop", "arguments"]);
                all.extend((1..=70).map(|n| format!("--article-{n}=\"Артикул {n}, с дълго име\"")));
                all.push("--delete-the-rest".into());
                (vec![format!("SHOP_KEY={own}")], all)
            }
            What::Code => one(&[
                "powershell",
                "-NoProfile",
                "-Command",
                "$shop = 'https://shop.example'\nforeach ($page in 1..3) {\n\tWrite-Output \"$shop/orders?page=$page\"\n}\nWrite-Output \"key: $env:SHOP_KEY\"",
            ]),
            What::Works => {
                // A new one each time: one that is there and named in a command cannot be written.
                let beats = format!("beats-{}", lock(&self.state).next);
                let beats = self.root.join("temp").join(beats);
                one(&["shop", "beats", &beats.to_string_lossy()])
            }
            What::Fails => one(&["shop", "exit", "3"]),
            What::Missing => {
                (vec!["SHOP_KEY=Ключ за друго".into()], words(&["shop", "say", "SHOP_KEY"]))
            }
            What::Broken => one(&["broken"]),
            What::List => return self.order(which, vec!["list".into()]),
        };
        let mut arguments = vec!["run".to_owned()];
        arguments.extend(secrets.into_iter().flat_map(|secret| ["--as".into(), secret]));
        arguments.push("--".into());
        arguments.extend(command);
        self.order(which, arguments)
    }

    fn order(&self, which: usize, arguments: Vec<String>) -> io::Result<()> {
        let mut state = lock(&self.state);
        state.next += 1;
        let number = state.next;
        let order = json!({ "number": number, "program": self.programs.desk_secret, "arguments": arguments });
        let session = SESSIONS[which].1.to_owned();
        state.got.push(Got { number, session, code: None, text: String::new() });
        let runs = state.runs[which].as_mut().ok_or(io::Error::other("тази сесия не работи"))?;
        runs.last = number;
        writeln!(runs.child.stdin.as_mut().unwrap(), "{order}")
    }

    /// The client stops the `desk-secret` that it started last.
    pub fn give_up(&self, which: usize) -> io::Result<()> {
        let mut state = lock(&self.state);
        let Some(runs) = state.runs[which].as_mut() else { return Ok(()) };
        writeln!(runs.child.stdin.as_mut().unwrap(), "{}", json!({ "stop": runs.last }))
    }

    /// The session writes into the file that its command names.
    pub fn change(&self, which: usize) -> io::Result<()> {
        let file = Path::new(&project(&self.root, SESSIONS[which].2).0.folder).join(FILE);
        let before = fs::read_to_string(&file).unwrap_or_default();
        fs::write(file, before + "// one more line\n")
    }

    pub fn got(&self) -> Vec<Got> {
        lock(&self.state).got.clone()
    }

    pub fn runs(&self) -> [bool; 2] {
        lock(&self.state).runs.each_ref().map(Option::is_some)
    }

    pub fn rename(&self, which: usize, name: &str) {
        self.desk.rename(SESSIONS[which].0, name);
    }
}

fn words(all: &[&str]) -> Vec<String> {
    all.iter().map(|&word| word.to_owned()).collect()
}
