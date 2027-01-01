#![allow(dead_code)]

use desk_claude::{Claude, Conversation, Event, Permission, Start, TurnEnd};
use serde_json::Value;
use std::ffi::OsString;
use std::io::Write;
use std::os::windows::io::{FromRawHandle, OwnedHandle};
use std::path::Path;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{CloseHandle, WAIT_TIMEOUT};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, WaitForSingleObject,
};

pub const PATIENCE: Duration = Duration::from_secs(20);
pub const NUMBER: &str = "550e8400-e29b-41d4-a716-446655440000";

/// A folder of a test in the temporary folder of Windows. Its name is written down before it is
/// used, so that one that a broken run left behind can be told from the folders of others.
pub struct TempDir(tempfile::TempDir);

impl TempDir {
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

pub fn a_folder() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    let list = Path::new(env!("CARGO_TARGET_TMPDIR")).join("folders.log");
    let mut list = std::fs::OpenOptions::new().create(true).append(true).open(list).unwrap();
    // In one piece: the tests run side by side.
    list.write_all(format!("{}\n", folder.path().display()).as_bytes()).unwrap();
    TempDir(folder)
}

/// The stand-in with these modes, and its folder as `CLAUDE_CONFIG_DIR`.
pub fn a_start(modes: &[&str], home: &Path) -> Start {
    let mut variables: Vec<(OsString, OsString)> =
        std::env::vars_os().filter(|(n, _)| n.eq_ignore_ascii_case("SystemRoot")).collect();
    variables.push(("CLAUDE_CONFIG_DIR".into(), home.into()));
    Start {
        program: env!("CARGO_BIN_EXE_desk-claude-stand-in").into(),
        first_arguments: modes.iter().map(Into::into).collect(),
        folder: home.into(),
        variables,
        conversation: Conversation::New(NUMBER.into()),
    }
}

pub struct Run {
    pub claude: Claude,
    pub events: Receiver<Event>,
    pub home: TempDir,
}

impl Run {
    pub fn new(modes: &[&str]) -> Self {
        Self::in_home(modes, a_folder())
    }

    pub fn in_home(modes: &[&str], home: TempDir) -> Self {
        let (claude, events) = Claude::start(&a_start(modes, home.path())).unwrap();
        Self { claude, events, home }
    }

    /// Starts the stand-in and sends this text.
    pub fn with(text: &str) -> Self {
        let run = Self::new(&[]);
        run.claude.send(text).unwrap();
        run
    }

    pub fn next(&self) -> Event {
        self.events.recv_timeout(PATIENCE).expect("no event came")
    }

    /// The events up to the first that fits, that one included.
    pub fn until(&self, fits: impl Fn(&Event) -> bool) -> Vec<Event> {
        let mut all = vec![];
        loop {
            all.push(self.next());
            if fits(&all[all.len() - 1]) {
                return all;
            }
        }
    }

    /// The events up to the end of the turn, and that end.
    pub fn turn(&self) -> (Vec<Event>, TurnEnd) {
        let events = self.until(|e| matches!(e, Event::TurnEnded(_)));
        let Some(Event::TurnEnded(end)) = events.last() else { unreachable!() };
        let end = end.clone();
        (events, end)
    }

    pub fn permission(&self) -> Permission {
        let events = self.until(|e| matches!(e, Event::Permission(_)));
        let Some(Event::Permission(asked)) = events.last() else { unreachable!() };
        asked.clone()
    }

    /// Every line that the library has sent, as the stand-in wrote it down.
    pub fn sent(&self) -> Vec<Value> {
        std::fs::read_to_string(self.home.path().join("record.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    pub fn child(&self) -> u32 {
        let file = self.home.path().join("child");
        let start = Instant::now();
        loop {
            if let Some(id) = std::fs::read_to_string(&file).ok().and_then(|t| t.parse().ok()) {
                return id;
            }
            assert!(start.elapsed() < PATIENCE, "the stand-in left no child");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// The text of the parts, together.
pub fn text_of(events: &[Event]) -> String {
    events
        .iter()
        .filter_map(|e| if let Event::TextPart(p) = e { Some(&*p.text) } else { None })
        .collect()
}

/// The kinds of events, without what repeats.
pub fn kinds(events: &[Event]) -> Vec<String> {
    let mut all: Vec<String> = events
        .iter()
        .map(|e| {
            let text = format!("{e:?}");
            text.split('(').next().unwrap().to_owned()
        })
        .collect();
    all.dedup();
    all
}

/// Asked of Windows directly, and not of the library under test. `tasklist` goes through all
/// processes, and on a busy computer one call of it took 28 seconds.
pub fn is_running(id: u32) -> bool {
    // SAFETY: the handle is checked and closed once.
    unsafe {
        let process = OpenProcess(PROCESS_SYNCHRONIZE, 0, id);
        if process.is_null() {
            return false;
        }
        let runs = WaitForSingleObject(process, 0) == WAIT_TIMEOUT;
        CloseHandle(process);
        runs
    }
}

/// A process of a test. For a question to the library that takes a handle.
pub fn opened(id: u32) -> OwnedHandle {
    // SAFETY: the handle is checked; it is new and ours.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id);
        assert!(!process.is_null(), "process {id} is not there");
        OwnedHandle::from_raw_handle(process)
    }
}

pub fn is_gone_soon(id: u32) -> bool {
    let start = Instant::now();
    while is_running(id) {
        if start.elapsed() > Duration::from_secs(30) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    true
}
