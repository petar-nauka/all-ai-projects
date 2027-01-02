//! What the tests of the bridge share: a made-up person with a folder, the stand-in and a panel.

#![allow(dead_code)]

use desk_claude_talk::{
    Deed, Entry, Keep, LastTurn, Line, Opening, Request, Server, Standing, Talks, Told, Top,
    Trusted, Update, Waits, What,
};
use desk_costs::Says;
use serde_json::{Value, json};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

pub const PATIENCE: Duration = Duration::from_secs(60);
pub const WINDOW: &str = "main";
pub const PLACE: &str = "a";

/// Builds the stand-in once, in a folder of these tests.
pub fn stand_in() -> &'static Path {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT.get_or_init(|| {
        let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join("stand-in");
        let client =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../crates/desk-claude/Cargo.toml");
        let done = Command::new(env!("CARGO"))
            .args(["build", "-q", "--locked", "--offline", "--bin", "desk-claude-stand-in"])
            .arg("--manifest-path")
            .arg(client)
            .arg("--target-dir")
            .arg(&target)
            .status()
            .unwrap();
        assert!(done.success());
        target.join("debug/desk-claude-stand-in.exe").components().collect()
    })
}

/// A folder of a test in the temporary folder of Windows. Its name is written down before it is
/// used, so that one that a broken run left behind can be told from the folders of others.
pub struct TempDir(tempfile::TempDir);

impl TempDir {
    pub fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let list = Path::new(env!("CARGO_TARGET_TMPDIR")).join("folders.log");
        let mut list = std::fs::OpenOptions::new().create(true).append(true).open(list).unwrap();
        // In one piece: the tests run side by side.
        list.write_all(format!("{}\n", folder.path().display()).as_bytes()).unwrap();
        Self(folder)
    }

    pub fn path(&self) -> &Path {
        self.0.path()
    }
}

impl Drop for TempDir {
    /// A program that has just been ended still holds its folder for a moment.
    fn drop(&mut self) {
        let end = Instant::now() + Duration::from_secs(10);
        while std::fs::remove_dir_all(self.path()).is_err() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

#[derive(Default)]
pub struct Shown {
    pub top: Top,
    pub entries: Vec<Entry>,
    /// How many times a text grew without being given whole.
    pub grew: usize,
    pub typed: Option<Line>,
}

/// What a panel shows, made only from the updates.
#[derive(Clone, Default)]
pub struct Panel(Arc<(Mutex<Shown>, Condvar)>);

impl Panel {
    pub fn take(&self, update: Update) {
        let mut shown = self.0.0.lock().unwrap();
        if update.whole {
            shown.entries.clear();
        }
        if let Some(top) = update.top {
            shown.top = top;
        }
        if update.typed.is_some() {
            shown.typed = update.typed;
        }
        for (at, entry) in update.entries {
            if at == shown.entries.len() {
                shown.entries.push(entry);
            } else {
                shown.entries[at] = entry;
            }
        }
        for (at, more) in update.added {
            shown.grew += 1;
            let Entry::Answer { text, .. } = &mut shown.entries[at] else { panic!("no answer") };
            text.push_str(&more);
        }
        self.0.1.notify_all();
    }

    pub fn until<T>(&self, what: &str, mut seen: impl FnMut(&Shown) -> Option<T>) -> T {
        let mut shown = self.0.0.lock().unwrap();
        let end = Instant::now() + PATIENCE;
        loop {
            if let Some(found) = seen(&shown) {
                return found;
            }
            let left = end.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "never: {what}\n{:?}\n{:#?}", shown.top, shown.entries);
            shown = self.0.1.wait_timeout(shown, left).unwrap().0;
        }
    }

    pub fn see<T>(&self, how: impl FnOnce(&Shown) -> T) -> T {
        how(&self.0.0.lock().unwrap())
    }
}

/// The folders of one made-up person: the project, the home of the stand-in, what is kept, and
/// the file with the folders that they said "yes" to.
pub struct Desk {
    pub talks: Option<Arc<Talks>>,
    pub root: TempDir,
    pub told: Arc<Mutex<Vec<Told>>>,
    pub deeds: Arc<Mutex<Vec<Deed>>>,
    /// What the host heard of the tokens.
    pub used: Arc<Mutex<Vec<Says>>>,
    pub modes: Vec<String>,
    pub program: PathBuf,
    /// The number that the window has for this conversation.
    pub number: Arc<Mutex<Option<String>>>,
    /// What the window says before a start, for the next opening of it.
    pub may: Option<Arc<May>>,
    /// The service of another maker, for the next opening.
    pub service: Option<String>,
    /// Whether the host lets a message to that service go. Taken at [`Desk::again`].
    pub pays: Arc<AtomicBool>,
}

pub type May = dyn Fn(&str, &str) -> bool + Send + Sync;

impl Drop for Desk {
    /// The program stands in the folder of the project: it ends first.
    fn drop(&mut self) {
        self.shut();
    }
}

impl Desk {
    /// With the "yes" for the folder, given by the person as in the panel.
    pub fn new(modes: &[&str]) -> Self {
        let desk = Self::asks(modes);
        desk.trust_project();
        desk
    }

    /// Nobody has said "yes" for the folder yet.
    pub fn asks(modes: &[&str]) -> Self {
        let root = TempDir::new();
        for folder in ["project", "home"] {
            std::fs::create_dir(root.path().join(folder)).unwrap();
        }
        let modes = modes.iter().map(|m| m.to_string()).collect();
        let program = stand_in().to_path_buf();
        let (told, number) = (Arc::default(), Arc::default());
        let mut desk = Self {
            talks: None,
            root,
            told,
            deeds: Arc::default(),
            used: Arc::default(),
            modes,
            program,
            number,
            may: None,
            service: None,
            pays: Arc::new(AtomicBool::new(true)),
        };
        desk.again();
        desk
    }

    /// In the place of the press: a conversation that is opened, allowed and closed.
    pub fn trust_project(&self) {
        let what = self.what();
        let empty = What { program: stand_in().into(), first_arguments: vec![], ..what };
        let panel = Panel::default();
        let to = panel.clone();
        let how = Opening { waits: false, keep: false };
        let talks = self.talks();
        talks
            .open(
                "trust",
                PLACE,
                how,
                move || Some(empty.clone()),
                move |u| {
                    to.take(u);
                    true
                },
            )
            .unwrap();
        panel.until("the question", |s| s.top.asks_trust.clone());
        talks.trust("trust", PLACE, true).unwrap();
        talks.close_of("trust");
        self.told.lock().unwrap().clear();
        let _ = std::fs::remove_file(self.home().join("record.jsonl"));
    }

    pub fn home(&self) -> PathBuf {
        self.root.path().join("home")
    }

    pub fn what(&self) -> What {
        let mut variables: Vec<_> =
            std::env::vars_os().filter(|(n, _)| n.eq_ignore_ascii_case("SystemRoot")).collect();
        variables.push(("CLAUDE_CONFIG_DIR".into(), self.home().into()));
        What {
            program: self.program.clone(),
            first_arguments: self.modes.iter().map(Into::into).collect(),
            project: self.root.path().join("project"),
            variables,
            conversation: None,
            service: self.service.clone(),
        }
    }

    pub fn talks(&self) -> &Arc<Talks> {
        self.talks.as_ref().unwrap()
    }

    pub fn shut(&mut self) {
        if let Some(talks) = self.talks.take() {
            talks.close_all();
        }
    }

    /// The window is closed and opened again.
    pub fn again(&mut self) {
        self.shut();
        let kept = self.root.path().join("kept");
        let (told, deeds) = (Arc::clone(&self.told), Arc::clone(&self.deeds));
        let used = Arc::clone(&self.used);
        let talks = Talks::new(Trusted::at(self.root.path().join("trusted")))
            .doing(move |window, place, deed| {
                assert_eq!((window, place), (WINDOW, PLACE));
                deeds.lock().unwrap().push(deed);
            })
            .counting(move |place, says| {
                assert_eq!(place, PLACE);
                used.lock().unwrap().push(says);
            })
            .telling(move |one| told.lock().unwrap().push(one))
            .keeping(move |_, _| {
                Some(Keep {
                    folder: kept.clone(),
                    account: "work".into(),
                    account_name: "Работа".into(),
                })
            });
        let talks = match self.may.clone() {
            Some(may) => talks.asking(move |window, place| may(window, place)),
            None => talks,
        };
        let pays = Arc::clone(&self.pays);
        let talks = talks.paying(move |_, _| match pays.load(Ordering::SeqCst) {
            true => Ok(()),
            false => Err("Акаунтът вече не е разрешен.".into()),
        });
        self.talks = Some(Arc::new(talks));
    }

    /// The program ends as it stands: what is on the disk in this moment is all that there is.
    pub fn after_a_crash(&mut self) {
        let kept = self.root.path().join("kept");
        // One that is just being written takes its name between the look and the reading.
        let look = || -> std::io::Result<Vec<_>> {
            let files = std::fs::read_dir(&kept)?.map(|e| e.map(|e| e.path()));
            files.map(|p| p.and_then(|p| Ok((std::fs::read(&p)?, p)))).collect()
        };
        let end = Instant::now() + PATIENCE;
        let files = loop {
            match look() {
                Ok(files) => break files,
                Err(e) => assert!(Instant::now() < end, "the kept files: {e}"),
            }
        };
        self.shut();
        std::fs::remove_dir_all(&kept).unwrap();
        std::fs::create_dir(&kept).unwrap();
        for (bytes, path) in files {
            std::fs::write(path, bytes).unwrap();
        }
        self.again();
    }

    /// A file of what is kept of the place: `kept`, `line` or `queue`.
    pub fn file(&self, end: &str) -> PathBuf {
        self.root.path().join(format!("kept/claude-{PLACE}.{end}"))
    }

    /// Nothing when there is none.
    pub fn on_disk(&self, end: &str) -> String {
        std::fs::read_to_string(self.file(end)).unwrap_or_default()
    }

    pub fn open(&self, how: Opening) -> Panel {
        self.open_with(how, |_| {})
    }

    /// `sees` gets each update before the panel does.
    pub fn open_with(&self, how: Opening, sees: impl Fn(&Update) + Send + 'static) -> Panel {
        let panel = Panel::default();
        let to = panel.clone();
        let (what, number) = (self.what(), Arc::clone(&self.number));
        let send = move |update| {
            sees(&update);
            to.take(update);
            true
        };
        let now =
            move || Some(What { conversation: number.lock().unwrap().clone(), ..what.clone() });
        self.talks().open(WINDOW, PLACE, how, now, send).unwrap();
        panel
    }

    pub fn started(&self) -> Panel {
        let panel = self.open(Opening::default());
        panel.until("the program", |s| (s.top.server == Server::Alive).then_some(()));
        panel
    }

    pub fn say(&self, text: &str) {
        self.talks().say(WINDOW, PLACE, text).unwrap();
    }

    /// The lines of `say.jsonl`, for the play `say`.
    pub fn plays(&self, lines: &[Value]) {
        let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
        std::fs::write(self.home().join("say.jsonl"), text).unwrap();
    }

    /// Every line that the stand-in was sent, of this type.
    pub fn record(&self, of: &str) -> Vec<Value> {
        let text = std::fs::read_to_string(self.home().join("record.jsonl")).unwrap_or_default();
        let all = text.lines().map(|line| serde_json::from_str::<Value>(line).unwrap());
        all.filter(|line| line["type"] == of).collect()
    }

    /// The decisions that the stand-in was sent. It has read them all when it has answered one
    /// more message.
    pub fn answers_until_now(&self, panel: &Panel) -> Vec<Value> {
        self.say("още");
        over(panel, LastTurn::Done);
        self.record("control_response")
    }

    pub fn standing(&self) -> Standing {
        self.talks().standing(WINDOW).remove(0)
    }

    /// Until the host was told this.
    pub fn told(&self, what: &str, seen: impl Fn(&Told) -> bool) -> Told {
        let end = Instant::now() + PATIENCE;
        loop {
            if let Some(one) = self.told.lock().unwrap().iter().find(|one| seen(one)) {
                return one.clone();
            }
            assert!(Instant::now() < end, "never told: {what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

pub fn over(panel: &Panel, how: LastTurn) {
    panel.until("the end of the turn", |s| {
        (s.top.turn.is_none() && s.top.last.is_some()).then_some(())
    });
    panel.see(|s| assert_eq!(s.top.last, Some(how), "{:#?}", s.entries));
}

pub fn request(panel: &Panel) -> Request {
    panel.until("a request", |s| {
        s.entries.iter().rev().find_map(|e| match e {
            Entry::Request(r) if r.state == Waits::Waiting => Some(r.clone()),
            _ => None,
        })
    })
}

pub fn state(panel: &Panel, number: u32) -> Waits {
    panel.see(|s| {
        let of = |e: &Entry| match e {
            Entry::Request(Request { number: n, state, .. })
            | Entry::Question { number: n, state, .. }
            | Entry::Cannot { number: n, state, .. } => (*n == number).then_some(*state),
            _ => None,
        };
        s.entries.iter().find_map(of).unwrap()
    })
}

pub fn answers(panel: &Panel) -> Vec<(String, bool)> {
    panel.see(|s| {
        let of = |e: &Entry| match e {
            Entry::Answer { text, finished, .. } => Some((text.clone(), *finished)),
            _ => None,
        };
        s.entries.iter().filter_map(of).collect()
    })
}

pub fn said(texts: &[&str]) -> Vec<(String, bool)> {
    texts.iter().map(|text| (text.to_string(), true)).collect()
}

pub fn part(text: &str) -> Value {
    json!({ "type": "stream_event", "event": { "type": "content_block_delta", "index": 0,
        "delta": { "type": "text_delta", "text": text } } })
}

pub fn step(kind: &str) -> Value {
    json!({ "type": "stream_event", "event": { "type": kind, "index": 0 } })
}

pub fn claude(content: Value) -> Value {
    json!({ "type": "assistant", "parent_tool_use_id": null, "message": { "content": content } })
}

pub fn result_of(id: &str, is_error: bool) -> Value {
    json!({ "type": "user", "message": { "content":
        [{ "type": "tool_result", "tool_use_id": id, "content": "", "is_error": is_error }] } })
}
