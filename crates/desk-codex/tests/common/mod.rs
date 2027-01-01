#![allow(dead_code)]

use desk_codex::{
    Approvals, Codex, Conversation, Error, Event, Me, Reviewer, Rules, Sandbox, Start, TurnEnd,
};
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

pub mod installed;
pub mod schema;

pub const PATIENCE: Duration = Duration::from_secs(20);

/// A folder of a test in the temporary folder of Windows. Its name is written down before it is
/// used, so that one that a broken run left behind can be told from the folders of others.
pub struct TempDir(tempfile::TempDir);

impl TempDir {
    pub fn path(&self) -> &Path {
        self.0.path()
    }
}

impl Drop for TempDir {
    /// A server that has just been ended still holds its folder for a moment.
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

pub fn me() -> Me {
    Me { name: "project-desk".into(), title: "Project Desk".into(), version: "0.1.0".into() }
}

pub fn rules(folder: &Path) -> Rules {
    Rules {
        folder: folder.into(),
        reviewer: Reviewer::Person,
        approvals: Some(Approvals::OnRequest),
        sandbox: Some(Sandbox::WorkspaceWrite),
        model: None,
    }
}

/// The stand-in with these modes, and its folder as `CODEX_HOME`.
pub fn a_start(modes: &[&str], home: &Path) -> Start {
    let mut variables: Vec<(OsString, OsString)> =
        std::env::vars_os().filter(|(n, _)| n.eq_ignore_ascii_case("SystemRoot")).collect();
    variables.push(("CODEX_HOME".into(), home.into()));
    Start {
        program: env!("CARGO_BIN_EXE_desk-codex-stand-in").into(),
        first_arguments: modes.iter().map(Into::into).collect(),
        folder: home.into(),
        variables,
        patience: PATIENCE,
    }
}

pub struct Run {
    pub codex: Codex,
    pub events: Receiver<Event>,
    pub home: TempDir,
}

impl Run {
    pub fn new(modes: &[&str]) -> Self {
        Self::in_home(modes, a_folder())
    }

    pub fn in_home(modes: &[&str], home: TempDir) -> Self {
        let (codex, events) = Codex::start(&a_start(modes, home.path()), &me()).unwrap();
        Self { codex, events, home }
    }

    pub fn conversation(&self) -> Conversation {
        self.codex.new_conversation(&rules(self.home.path())).unwrap()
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

    /// Runs a whole turn that needs nobody.
    pub fn turn(&self, conversation: &str, text: &str) -> (Vec<Event>, TurnEnd) {
        self.codex.start_turn(conversation, text).unwrap();
        self.rest()
    }

    pub fn rest(&self) -> (Vec<Event>, TurnEnd) {
        let events = self.until(|e| matches!(e, Event::TurnEnded { .. }));
        let Some(Event::TurnEnded { end, .. }) = events.last() else { unreachable!() };
        let end = end.clone();
        (events, end)
    }
}

pub fn error_of(modes: &[&str]) -> Error {
    let home = a_folder();
    Codex::start(&a_start(modes, home.path()), &me()).err().expect("it started")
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
