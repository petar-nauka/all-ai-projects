//! What the tests share: a helper program in a session, and what its screen showed.

#![allow(dead_code)]

use desk_pty::{Event, PtyError, Session, Size, Start, State};
use std::ffi::OsString;
use std::os::windows::io::BorrowedHandle;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE, WAIT_TIMEOUT};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
    QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
};

#[link(name = "kernel32")]
unsafe extern "system" {
    /// How much a process has worked. Declared here: one call is no reason for one more feature.
    fn QueryProcessCycleTime(process: HANDLE, cycles: *mut u64) -> i32;
}

/// How long a test waits with no sign that anything goes on: nothing written, nothing worked. How
/// long the work itself takes depends on what else the computer does, and is not limited by this.
/// No test passes by waiting it out.
pub const PATIENCE: Duration = Duration::from_secs(20);
/// The end of the waiting for something that goes on and on.
const LONGEST: Duration = Duration::from_secs(600);

/// Counts from the last sign that something goes on.
pub struct Waiting {
    begun: Instant,
    sign: Instant,
    last: u64,
}

impl Waiting {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            begun: now,
            sign: now,
            last: 0,
        }
    }

    /// `amount` is what has been done so far: when it is another one, something goes on.
    pub fn sees(&mut self, amount: u64) {
        if amount != self.last {
            (self.last, self.sign) = (amount, Instant::now());
        }
    }

    pub fn left(&self) -> Duration {
        PATIENCE
            .saturating_sub(self.sign.elapsed())
            .min(LONGEST.saturating_sub(self.begun.elapsed()))
    }

    /// Fails when the time is over, with what was waited for and what was seen last.
    pub fn check(&self, what: &str, seen: impl FnOnce() -> String) {
        if self.left().is_zero() {
            panic!(
                "waited {:.1?} for {what}, the last {:.1?} with no sign of it; seen last: {}",
                self.begun.elapsed(),
                self.sign.elapsed(),
                seen()
            );
        }
    }
}

/// Asks until the answer is this one.
pub fn becomes<T: PartialEq + std::fmt::Debug>(what: &str, expected: T, read: impl Fn() -> T) {
    let waiting = Waiting::new();
    loop {
        let now = read();
        if now == expected {
            return;
        }
        waiting.check(what, || format!("{now:?} and not {expected:?}"));
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The end of the program of a session of which nobody reads: waited for as long as it works.
pub fn end_of(session: &Session, program: &Watched) -> State {
    let mut waiting = Waiting::new();
    loop {
        let state = session.wait(Duration::from_millis(100));
        if let State::Ended(_) = state {
            return state;
        }
        waiting.sees(program.cycles());
        waiting.check("the end of the program", || format!("{state:?}"));
    }
}

pub fn helper() -> PathBuf {
    env!("CARGO_BIN_EXE_desk-pty-helper").into()
}

/// What a console program cannot do without, from this process.
pub fn needed() -> Vec<(OsString, OsString)> {
    std::env::vars_os()
        .filter(|(name, _)| name.eq_ignore_ascii_case("SystemRoot"))
        .collect()
}

pub fn a_start(arguments: &[&str], folder: &Path) -> Start {
    Start {
        program: helper(),
        arguments: arguments.iter().map(OsString::from).collect(),
        folder: folder.into(),
        variables: needed(),
        // Wide, so that no answer is broken into two lines.
        size: Size {
            columns: 400,
            rows: 30,
        },
    }
}

pub struct Run {
    pub session: Session,
    events: Receiver<Event>,
    bytes: Vec<u8>,
    answered: usize,
    looked: usize,
    pub ended: Option<State>,
}

/// The end of a long text: what matters in the words of a failure.
fn tail(text: &str) -> String {
    let from = text.chars().count().saturating_sub(1500);
    format!("{:?}", text.chars().skip(from).collect::<String>())
}

impl Run {
    pub fn start(what: &Start) -> Result<Self, PtyError> {
        let (session, events) = Session::start(what)?;
        Ok(Self {
            session,
            events,
            bytes: Vec::new(),
            answered: 0,
            looked: 0,
            ended: None,
        })
    }

    /// A helper that is running and listens.
    pub fn ready(arguments: &[&str]) -> Self {
        let mut run = Self::start(&a_start(arguments, &std::env::temp_dir())).unwrap();
        run.until("<ready>");
        run
    }

    pub fn say(&self, line: &str) {
        self.session.write(format!("{line}\r").as_bytes()).unwrap();
    }

    /// Now and then Windows holds a line that was written at once after an answer until something
    /// more is written: 4 of 4800 starts beside a build on 2026-12-29. A test that does the same
    /// hundreds of times presses Enter once more when nothing comes.
    pub fn say_again_and_again(&mut self, line: &str, done: impl Fn(&Self) -> bool) {
        self.say(line);
        let begun = Instant::now();
        while !done(self) && begun.elapsed() < PATIENCE {
            if !self.take(Duration::from_secs(2)) {
                // The program may have ended meanwhile.
                let _ = self.session.write(b"\r");
            }
        }
    }

    /// Takes the next event; false when nothing came in this time or nothing will come.
    pub fn take(&mut self, longest: Duration) -> bool {
        match self.events.recv_timeout(longest) {
            Ok(Event::Output(bytes)) => {
                assert!(self.ended.is_none(), "output after the end");
                self.bytes.extend(bytes);
                self.answer();
                true
            }
            Ok(Event::Ended(state)) => {
                assert!(self.ended.is_none(), "two ends");
                self.ended = Some(state);
                true
            }
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => false,
        }
    }

    /// The console may ask what terminal it is in; xterm.js answers, and so must a test.
    fn answer(&mut self) {
        const QUESTION: &[u8] = b"\x1b[c";
        let asked = count(&self.bytes[self.looked..], QUESTION);
        self.looked = self.bytes.len().saturating_sub(QUESTION.len() - 1);
        for _ in 0..asked {
            self.answered += 1;
            self.session.write(b"\x1b[?1;2c").unwrap();
        }
    }

    pub fn questions(&self) -> usize {
        self.answered
    }

    /// Reads on until this is found, for as long as something comes.
    fn read_until<T>(&mut self, what: &str, found: impl Fn(&Self) -> Option<T>) -> T {
        let mut waiting = Waiting::new();
        loop {
            if let Some(found) = found(self) {
                return found;
            }
            let more = self.take(waiting.left());
            waiting.sees(self.bytes.len() as u64);
            if !more && self.ended.is_some() {
                panic!(
                    "waited for {what}, and nothing comes after the end; seen last: {}",
                    tail(&self.shown())
                );
            }
            waiting.check(what, || tail(&self.shown()));
        }
    }

    /// Reads until the screen has shown this.
    pub fn until(&mut self, text: &str) {
        self.read_until(&format!("{text:?}"), |run| {
            run.shown().contains(text).then_some(())
        });
    }

    /// Reads until an answer that begins like this is whole, and gives the rest of it.
    pub fn answer_to(&mut self, begins: &str) -> String {
        self.read_until(&format!("a whole answer after {begins:?}"), |run| {
            let shown = run.shown();
            let (rest, _) = shown.split_once(begins)?.1.split_once('>')?;
            Some(rest.to_string())
        })
    }

    /// As `until`, for output too large to look through after every piece.
    pub fn until_quietly(&mut self, text: &str) {
        let looked = std::cell::Cell::new(0);
        self.read_until(&format!("{text:?}"), |run| {
            let from = looked.replace(run.bytes.len().saturating_sub(2 * text.len()));
            (count(&run.bytes[from..], text.as_bytes()) > 0).then_some(())
        });
    }

    /// Reads to the last event and says how it ended.
    pub fn finish(&mut self) -> State {
        let state = self.read_until("the end of the program", |run| run.ended);
        // Nothing can come after it: the other end of the channel is closed.
        match self.events.recv_timeout(PATIENCE) {
            Err(RecvTimeoutError::Disconnected) => state,
            Err(RecvTimeoutError::Timeout) => {
                panic!("the channel is open {PATIENCE:?} after the end")
            }
            Ok(event) => panic!("something after the end: {event:?}"),
        }
    }

    pub fn raw(&self) -> &[u8] {
        &self.bytes
    }

    /// The text without the codes for colour, position and title.
    pub fn shown(&self) -> String {
        let text = String::from_utf8_lossy(&self.bytes);
        let mut out = String::new();
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            if c != '\x1b' {
                out.push(c);
                continue;
            }
            match chars.next() {
                Some('[') => {
                    chars.find(|c| ('@'..='~').contains(c));
                }
                Some(']') => {
                    // A title may hold a path, so only the real end counts.
                    while let Some(c) = chars.next() {
                        if c == '\x07' || (c == '\x1b' && chars.next() == Some('\\')) {
                            break;
                        }
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// The number after `<child `.
    pub fn child(&mut self, how: &str) -> Watched {
        self.say(how);
        Watched::new(self.answer_to("<child ").parse().unwrap())
    }
}

pub fn count(where_: &[u8], what: &[u8]) -> usize {
    where_.windows(what.len()).filter(|w| *w == what).count()
}

/// A process that is known to have been running. Holding on to it keeps Windows from
/// giving its number to another one.
pub struct Watched {
    handle: HANDLE,
    pub id: u32,
}

impl Watched {
    pub fn new(id: u32) -> Self {
        let watched = Self::of(id).unwrap_or_else(|| panic!("process {id} is not there"));
        assert!(watched.runs(), "process {id} is not running");
        watched
    }

    /// `None` when there is no such process, or it is not ours to ask.
    pub fn of(id: u32) -> Option<Self> {
        let rights = PROCESS_SYNCHRONIZE | PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION;
        // SAFETY: plain call; the result is checked.
        let handle = unsafe { OpenProcess(rights, 0, id) };
        (!handle.is_null()).then_some(Self { handle, id })
    }

    pub fn handle(&self) -> BorrowedHandle<'_> {
        // SAFETY: the handle is open for as long as `self` lives.
        unsafe { BorrowedHandle::borrow_raw(self.handle) }
    }

    /// How much it has worked so far.
    pub fn cycles(&self) -> u64 {
        let mut cycles = 0;
        // SAFETY: the handle is open, and the number is ours.
        unsafe { QueryProcessCycleTime(self.handle, &mut cycles) };
        cycles
    }

    /// Waits until it has worked, and then does nothing: its output has filled all the room there is.
    pub fn stands_still(&self, before: u64) {
        let waiting = Waiting::new();
        let mut rest = (before, Instant::now());
        loop {
            let now = self.cycles();
            if now != rest.0 {
                rest = (now, Instant::now());
            } else if now != before && rest.1.elapsed() > Duration::from_millis(500) {
                return;
            }
            waiting.check("the program to stand still", || format!("{now} cycles"));
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    pub fn path(&self) -> Option<PathBuf> {
        use std::os::windows::ffi::OsStringExt;
        let mut path = vec![0; 32_768];
        let mut length = path.len() as u32;
        // SAFETY: the buffer is as long as it says.
        let read =
            unsafe { QueryFullProcessImageNameW(self.handle, 0, path.as_mut_ptr(), &mut length) };
        (read != 0).then(|| OsString::from_wide(&path[..length as usize]).into())
    }

    pub fn runs(&self) -> bool {
        // SAFETY: the handle is open.
        unsafe { WaitForSingleObject(self.handle, 0) == WAIT_TIMEOUT }
    }

    /// Waits for its end; for as long as it still works on it.
    pub fn is_gone(&self) {
        let mut waiting = Waiting::new();
        while self.runs() {
            waiting.sees(self.cycles());
            waiting.check(&format!("process {} to end", self.id), || {
                "it still runs".into()
            });
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    pub fn kill(&self) {
        // SAFETY: as above; only a process started by a test is ever watched.
        unsafe { TerminateProcess(self.handle, 1) };
    }
}

impl Drop for Watched {
    fn drop(&mut self) {
        // SAFETY: closed once.
        unsafe { CloseHandle(self.handle) };
    }
}

/// The consoles that Windows has started for this process.
pub fn consoles() -> Vec<Watched> {
    let me = std::process::id();
    processes()
        .into_iter()
        .filter(|(_, parent, name)| {
            *parent == me && ["conhost.exe", "OpenConsole.exe"].contains(&name.as_str())
        })
        .filter_map(|(id, ..)| Watched::of(id))
        .collect()
}

/// Number, parent and file name of every running process.
pub fn processes() -> Vec<(u32, u32, String)> {
    let mut all = Vec::new();
    // SAFETY: the structure is plain, and carries its own size.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        assert_ne!(snapshot, INVALID_HANDLE_VALUE);
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(snapshot, &mut entry);
        while more != 0 {
            let end = entry.szExeFile.iter().position(|c| *c == 0).unwrap();
            let name = String::from_utf16_lossy(&entry.szExeFile[..end]);
            all.push((entry.th32ProcessID, entry.th32ParentProcessID, name));
            more = Process32NextW(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
    }
    all
}
