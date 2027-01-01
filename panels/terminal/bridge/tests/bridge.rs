//! The bridge without a window: the helper program of the terminal core runs for real,
//! the web side is played by a thread that is as slow as the test wants.

use desk_terminal::{
    ENDED_BY_DESK, Holds, Load, Message, PtyError, Sessions, Size, Standing, Start,
};
use std::ffi::OsString;
use std::os::windows::io::{AsHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

const PATIENCE: Duration = Duration::from_secs(60);
const PAGE: &str = "main";

/// Builds the helper once, in a folder of these tests.
fn helper() -> &'static Path {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT.get_or_init(|| {
        let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join("helper");
        let core =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../crates/desk-pty/Cargo.toml");
        let done = Command::new(env!("CARGO"))
            .args(["build", "-q", "--locked", "--bin", "desk-pty-helper", "--manifest-path"])
            .arg(core)
            .arg("--target-dir")
            .arg(&target)
            .status()
            .unwrap();
        assert!(done.success());
        target.join("debug/desk-pty-helper.exe").components().collect()
    })
}

fn what(arguments: &[&str]) -> Start {
    Start {
        program: helper().into(),
        arguments: arguments.iter().map(Into::into).collect(),
        folder: std::env::temp_dir(),
        variables: std::env::vars_os()
            .filter(|(name, _)| name.eq_ignore_ascii_case("SystemRoot"))
            .collect(),
        size: Size { columns: 200, rows: 30 },
    }
}

struct Page {
    sessions: Arc<Sessions>,
    id: u32,
    messages: Receiver<Message>,
    /// How many pieces were sent and not yet answered, at most.
    most: Arc<AtomicUsize>,
    waiting: Arc<AtomicUsize>,
    slow: Duration,
    pieces: usize,
    shown: String,
}

impl Page {
    fn open(sessions: &Arc<Sessions>, slow: Duration) -> Self {
        Self::opened(sessions, slow, |send| sessions.open(PAGE, &what(&[]), send))
    }

    fn opened(
        sessions: &Arc<Sessions>,
        slow: Duration,
        open: impl FnOnce(Box<dyn Fn(Message) -> bool + Send>) -> Result<u32, PtyError>,
    ) -> Self {
        let (send, messages) = channel();
        let (waiting, most) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let (w, m) = (Arc::clone(&waiting), Arc::clone(&most));
        let id = open(Box::new(move |message| {
            m.fetch_max(w.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
            send.send(message).is_ok()
        }))
        .unwrap();
        let sessions = Arc::clone(sessions);
        let mut page =
            Self { sessions, id, messages, most, waiting, slow, pieces: 0, shown: String::new() };
        page.until("<ready>");
        page
    }

    fn say(&self, line: &str) {
        self.sessions.write(PAGE, self.id, &format!("{line}\r")).unwrap();
    }

    /// Takes one message, is busy with it, and says so.
    fn take(&mut self) -> Option<Standing> {
        let message = self.messages.recv_timeout(PATIENCE).unwrap_or_else(|why| {
            let from = self.shown.floor_char_boundary(self.shown.len().saturating_sub(700));
            panic!("{why} for {PATIENCE:?}; seen last: {:?}", &self.shown[from..])
        });
        let Message::Output(bytes) = message else {
            let Message::Ended(standing) = message else { unreachable!() };
            return Some(standing);
        };
        self.pieces += 1;
        // The helper writes only Latin letters and digits here.
        self.shown.push_str(&String::from_utf8_lossy(&bytes));
        std::thread::sleep(self.slow);
        self.waiting.fetch_sub(1, Ordering::SeqCst);
        self.sessions.processed(PAGE, self.id).unwrap();
        None
    }

    fn until(&mut self, text: &str) {
        let mut from = 0;
        while !self.shown[from..].contains(text) {
            from = self.shown.floor_char_boundary(self.shown.len().saturating_sub(text.len()));
            assert_eq!(self.take(), None, "it ended before {text}");
        }
    }

    fn finish(&mut self) -> Standing {
        loop {
            if let Some(standing) = self.take() {
                return standing;
            }
        }
    }

    /// `child` shares the console of the program and ends with it; `detached` does not.
    fn child(&mut self, kind: &str) -> u32 {
        self.say(kind);
        self.until("<child ");
        while !self.shown.split("<child ").nth(1).unwrap().contains('>') {
            self.take();
        }
        let after = self.shown.split("<child ").nth(1).unwrap();
        after.split('>').next().unwrap().parse().unwrap()
    }
}

/// Asked from Windows, not from the library under test.
fn is_running(id: u32) -> bool {
    let list = Command::new("tasklist")
        .args(["/NH", "/FO", "CSV", "/FI", &format!("PID eq {id}")])
        .output()
        .unwrap();
    String::from_utf8_lossy(&list.stdout).contains(&format!("\"{id}\""))
}

fn is_gone(id: u32) {
    let start = Instant::now();
    while is_running(id) {
        assert!(start.elapsed() < PATIENCE, "waited {PATIENCE:?} for {id} to end; it still runs");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_hundred_thousand_lines_arrive_in_order_at_a_slow_page() {
    const LINES: usize = 100_000;
    let sessions = Arc::default();
    let mut page = Page::open(&sessions, Duration::from_millis(120));
    let (before, start) = (page.pieces, Instant::now());
    page.say(&format!("flood {LINES}"));
    page.until("<flooded>");
    println!(
        "{} bytes in {} pieces, {:?}",
        page.shown.len(),
        page.pieces - before,
        start.elapsed()
    );
    let mut at = 0;
    for n in 0..LINES {
        let line = format!("line {n} of");
        at += page.shown[at..].find(&line).unwrap_or_else(|| panic!("{line}"));
    }
    assert_eq!(page.shown.matches(" of the flood,").count(), LINES);
    assert_eq!(page.most.load(Ordering::SeqCst), 1, "a piece came before the answer");
}

#[test]
fn the_pieces_are_joined_to_a_few_dozen_a_second() {
    let sessions = Arc::default();
    let mut page = Page::open(&sessions, Duration::ZERO);
    let (before, start) = (page.pieces, Instant::now());
    page.say("flood 100000");
    page.until("<flooded>");
    let (pieces, took) = (page.pieces - before, start.elapsed());
    println!("{pieces} pieces in {took:?}");
    assert!(pieces as f64 <= took.as_secs_f64() * 40.0 + 2.0);
}

#[test]
fn four_sessions_do_not_mix() {
    let sessions: Arc<Sessions> = Arc::default();
    let all: Vec<_> = (1..=4)
        .map(|n| {
            let sessions = Arc::clone(&sessions);
            std::thread::spawn(move || {
                let mut page = Page::open(&sessions, Duration::from_millis(n * 5));
                for i in 0..100 {
                    page.say(&format!("echo session{n}-{i}"));
                }
                page.until(&format!("<session{n}-99>"));
                for other in (1..=4).filter(|o| *o != n) {
                    assert!(!page.shown.contains(&format!("session{other}")));
                }
                page.say(&format!("exit {n}"));
                assert_eq!(page.finish().code, Some(n as u32));
            })
        })
        .collect();
    for one in all {
        one.join().unwrap();
    }
}

#[test]
fn closing_ends_the_programs_and_their_children() {
    let sessions: Arc<Sessions> = Arc::default();
    let children: Vec<_> =
        (0..3).map(|_| Page::open(&sessions, Duration::ZERO).child("child")).collect();
    assert!(children.iter().all(|id| is_running(*id)));
    sessions.close(PAGE, 1);
    is_gone(children[0]);
    assert!(is_running(children[1]) && is_running(children[2]));
    sessions.close_all();
    children.into_iter().for_each(is_gone);
}

#[test]
fn closing_works_while_the_page_does_not_answer() {
    let sessions: Arc<Sessions> = Arc::default();
    let mut page = Page::open(&sessions, Duration::ZERO);
    let child = page.child("child");
    page.say("flood 1000000");
    // The page takes nothing more: a piece was sent to it, and no answer comes.
    let start = Instant::now();
    while page.waiting.load(Ordering::SeqCst) == 0 {
        assert!(start.elapsed() < PATIENCE, "waited {PATIENCE:?} for a piece with no answer");
        std::thread::sleep(Duration::from_millis(20));
    }
    sessions.close_of(PAGE);
    is_gone(child);
}

#[test]
fn an_interrupt_and_an_end_are_told_apart() {
    let sessions: Arc<Sessions> = Arc::default();
    let mut page = Page::open(&sessions, Duration::ZERO);
    let child = page.child("detached");
    sessions.interrupt(PAGE, page.id).unwrap();
    page.until("<interrupt 1>");
    let standing = sessions.state(PAGE, page.id).unwrap();
    assert_eq!((standing.state, standing.running), ("alive", Some(2)));
    sessions.end(PAGE, page.id).unwrap();
    let standing = page.finish();
    assert_eq!((standing.state, standing.code), ("ended", Some(ENDED_BY_DESK)));
    is_gone(child);
}

#[test]
fn what_a_program_leaves_behind_is_counted() {
    let sessions: Arc<Sessions> = Arc::default();
    let mut page = Page::open(&sessions, Duration::ZERO);
    let child = page.child("detached");
    page.say("exit 5");
    let standing = page.finish();
    assert_eq!((standing.code, standing.running), (Some(5), Some(1)));
    assert!(is_running(child));
    sessions.close(PAGE, page.id);
    is_gone(child);
}

#[test]
fn the_last_words_of_a_program_come_before_its_end() {
    let sessions: Arc<Sessions> = Arc::default();
    let mut page = Page::open(&sessions, Duration::from_millis(100));
    page.say("flood 5000\rexit 3");
    assert_eq!(page.finish().code, Some(3));
    assert_eq!(page.shown.matches(" of the flood,").count(), 5000);
    assert!(page.shown.contains("<flooded>"));
}

#[test]
fn a_resize_is_seen_inside() {
    let sessions: Arc<Sessions> = Arc::default();
    let mut page = Page::open(&sessions, Duration::ZERO);
    sessions.resize(PAGE, page.id, Size { columns: 91, rows: 17 }).unwrap();
    page.say("size");
    page.until("<91x17>");
}

#[test]
fn another_window_reaches_nothing() {
    let sessions: Arc<Sessions> = Arc::default();
    let page = Page::open(&sessions, Duration::ZERO);
    let (other, id) = ("other", page.id);
    assert_eq!(sessions.write(other, id, "exit 1\r"), Err(PtyError::Ended));
    assert_eq!(sessions.interrupt(other, id), Err(PtyError::Ended));
    assert_eq!(sessions.end(other, id), Err(PtyError::Ended));
    assert_eq!(sessions.processed(other, id), Err(PtyError::Ended));
    assert_eq!(sessions.state(other, id), Err(PtyError::Ended));
    sessions.close(other, id);
    sessions.close_of(other);
    assert_eq!(sessions.state(PAGE, id).unwrap().state, "alive");
}

#[link(name = "kernel32")]
unsafe extern "system" {
    /// Declared here: one call is no reason for one more feature.
    fn OpenProcess(rights: u32, inherit: i32, id: u32) -> *mut std::ffi::c_void;
}

fn process(id: u32) -> OwnedHandle {
    const QUERY_LIMITED: u32 = 0x1000;
    // SAFETY: a plain call, and the handle is ours alone.
    unsafe {
        let handle = OpenProcess(QUERY_LIMITED, 0, id);
        assert!(!handle.is_null(), "{id}");
        OwnedHandle::from_raw_handle(handle)
    }
}

/// What a host was told of one start.
#[derive(Default)]
struct Host {
    /// The number of the process, and what tells whether another belongs to it.
    told: Mutex<Option<(u32, Holds, Load)>>,
    /// How many guards were dropped.
    over: AtomicUsize,
}

struct Guard(Arc<Host>);

impl Drop for Guard {
    fn drop(&mut self) {
        self.0.over.fetch_add(1, Ordering::SeqCst);
    }
}

impl Host {
    /// A terminal around whose start this host does something.
    fn page(self: &Arc<Self>, sessions: &Arc<Sessions>) -> Page {
        let host = Arc::clone(self);
        Page::opened(sessions, Duration::ZERO, |send| {
            sessions.open_around(PAGE, what(&[]), |_, variables| host.around(variables), send)
        })
    }

    fn around(self: Arc<Self>, variables: &mut Vec<(OsString, OsString)>) -> desk_terminal::After {
        variables.push(("FROM_THE_HOST".into(), "1".into()));
        Box::new(move |id, holds, load| {
            *self.told.lock().unwrap() = Some((id, holds, load));
            Box::new(Guard(self))
        })
    }

    fn over(&self) -> usize {
        self.over.load(Ordering::SeqCst)
    }

    fn holds(&self, id: u32) -> bool {
        self.told.lock().unwrap().as_ref().unwrap().1(process(id).as_handle())
    }

    /// The numbers of its processes. Nothing when the terminal is gone.
    fn members(&self) -> Option<Vec<u32>> {
        Some(self.told.lock().unwrap().as_ref().unwrap().2()?.0)
    }

    fn is_over(&self) {
        let start = Instant::now();
        while self.over() == 0 {
            assert!(start.elapsed() < PATIENCE, "waited {PATIENCE:?}; the guard is still kept");
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(self.over(), 1);
    }
}

#[test]
fn a_host_changes_the_variables_and_hears_which_process_it_is() {
    let sessions: Arc<Sessions> = Arc::default();
    let host: Arc<Host> = Arc::default();
    let (mut page, other) = (host.page(&sessions), Page::open(&sessions, Duration::ZERO));
    page.say("names");
    page.until("FROM_THE_HOST");
    let id = host.told.lock().unwrap().as_ref().unwrap().0;
    let child = page.child("detached");
    assert!(is_running(id) && host.holds(id) && host.holds(child));
    assert!(!host.holds(std::process::id()));
    let members = host.members().unwrap();
    assert!(members.contains(&id) && members.contains(&child));
    assert!(!members.contains(&std::process::id()));
    assert_eq!(host.over(), 0);
    // The other terminal has nothing to do with it.
    sessions.close(PAGE, other.id);
    assert_eq!(host.over(), 0);
    sessions.close(PAGE, page.id);
    is_gone(id);
}

#[test]
fn the_guard_is_dropped_when_the_program_ends_by_itself_and_leaves_something_behind() {
    let sessions: Arc<Sessions> = Arc::default();
    let host: Arc<Host> = Arc::default();
    let mut page = host.page(&sessions);
    let child = page.child("detached");
    page.say("exit 5");
    host.is_over();
    assert_eq!(page.finish().code, Some(5));
    assert!(is_running(child));
    assert_eq!(host.members(), Some(vec![child]), "what it left is still its own");
    sessions.close(PAGE, page.id);
    assert_eq!(host.over(), 1);
    is_gone(child);
}

#[test]
fn the_guard_is_dropped_once_with_each_way_of_ending() {
    type Way = fn(&Sessions, u32);
    let ways: [(&str, Way); 4] = [
        ("end", |s, id| s.end(PAGE, id).unwrap()),
        ("close", |s, id| s.close(PAGE, id)),
        ("close_of", |s, _| s.close_of(PAGE)),
        ("close_all", |s, _| s.close_all()),
    ];
    for (name, way) in ways {
        let sessions: Arc<Sessions> = Arc::default();
        let host: Arc<Host> = Arc::default();
        let page = host.page(&sessions);
        assert_eq!(host.over(), 0, "{name}");
        way(&sessions, page.id);
        host.is_over();
        sessions.close(PAGE, page.id);
        assert_eq!(host.over(), 1, "{name}");
    }
}

#[test]
fn what_the_host_keeps_does_not_keep_the_program_running() {
    let sessions: Arc<Sessions> = Arc::default();
    let host: Arc<Host> = Arc::default();
    let page = host.page(&sessions);
    let id = host.told.lock().unwrap().as_ref().unwrap().0;
    // Held from before, because a number that is free can be given to another process.
    let program = process(id);
    sessions.close(PAGE, page.id);
    is_gone(id);
    // What tells it is still with the host, and says no.
    let told = host.told.lock().unwrap();
    let start = Instant::now();
    while told.as_ref().unwrap().1(program.as_handle()) {
        assert!(start.elapsed() < PATIENCE, "waited {PATIENCE:?}; the terminal is still kept");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_program_that_did_not_start_has_no_guard() {
    let sessions: Arc<Sessions> = Arc::default();
    let host: Arc<Host> = Arc::default();
    let missing = Start { program: "C:/no such program.exe".into(), ..what(&[]) };
    let hears = Arc::clone(&host);
    let opened =
        sessions.open_around(PAGE, missing, |_, variables| hears.around(variables), |_| true);
    assert!(matches!(opened, Err(PtyError::ProgramMissing(_))));
    assert!(host.told.lock().unwrap().is_none());
    assert_eq!(host.over(), 0);
}
