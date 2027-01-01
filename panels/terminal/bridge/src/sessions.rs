//! The terminals that are open, and how their output reaches a reader that may be slow.
//! Nothing here knows about Tauri.

use crate::around::After;
use desk_pty::{Event, PtyError, Session, Size, Start, State};
use serde::Serialize;
use std::collections::HashMap;
use std::ffi::OsString;
use std::os::windows::io::BorrowedHandle;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// The shortest time between two pieces: at most 40 a second.
const PAUSE: Duration = Duration::from_millis(25);
/// Output that waits for a busy reader. When there is this much, the core gets no more
/// read, and soon the program itself waits.
const FULL: usize = 256 * 1024;

/// How a program stands, in the words of the web side.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Standing {
    /// `alive`, `ended` or `unknown`.
    pub state: &'static str,
    /// The exit code, when it has ended.
    pub code: Option<u32>,
    /// How many processes of the session run: the program and what it started. Nothing
    /// when Windows gave no answer.
    pub running: Option<u32>,
}

impl Standing {
    fn of(state: State, session: &Session) -> Self {
        let (state, code) = match state {
            State::Alive => ("alive", None),
            State::Ended(code) => ("ended", Some(code)),
            State::Unknown => ("unknown", None),
        };
        let running = session.running().ok();
        Self { state, code, running }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Message {
    /// Bytes for the screen. The next piece follows only after [`Sessions::processed`].
    Output(Vec<u8>),
    /// The last message, exactly once, after all output.
    Ended(Standing),
}

struct Terminal {
    /// The window that opened it. No other window reaches it.
    owner: String,
    folder: PathBuf,
    session: Session,
    output: Output,
}

#[derive(Default)]
pub struct Sessions {
    open: Mutex<HashMap<u32, Arc<Terminal>>>,
    last: AtomicU32,
}

impl Sessions {
    /// Starts a program and passes its output to `send`, which says whether anybody still
    /// listens. Returns the number under which the owner reaches it.
    pub fn open(
        &self,
        owner: &str,
        what: &Start,
        send: impl Fn(Message) -> bool + Send + 'static,
    ) -> Result<u32, PtyError> {
        self.open_around(owner, what.clone(), |_, _| Box::new(|_, _, _| Box::new(())), send)
    }

    /// As [`Sessions::open`]. `around` is called just before the start with the arguments, and may change the variables;
    /// what it gives is called just after it, and that gives what is dropped with the end.
    pub fn open_around(
        &self,
        owner: &str,
        mut what: Start,
        around: impl FnOnce(&[OsString], &mut Vec<(OsString, OsString)>) -> After,
        send: impl Fn(Message) -> bool + Send + 'static,
    ) -> Result<u32, PtyError> {
        let after = around(&what.arguments, &mut what.variables);
        let (session, events) = Session::start(&what)?;
        let number = session.process_id();
        let terminal = Arc::new(Terminal {
            owner: owner.to_owned(),
            folder: what.folder,
            session,
            output: Output::default(),
        });
        let (this, that) = (Arc::downgrade(&terminal), Arc::downgrade(&terminal));
        let holds = move |process: BorrowedHandle<'_>| {
            this.upgrade().is_some_and(|t| t.session.holds(process))
        };
        let load = move || that.upgrade()?.session.load();
        let guard = after(number, Box::new(holds), Box::new(load));
        let id = self.last.fetch_add(1, Ordering::Relaxed) + 1;
        self.list().insert(id, Arc::clone(&terminal));
        // Both threads end with the program, and closing ends the program.
        let collecting = Arc::clone(&terminal);
        std::thread::spawn(move || {
            collecting.output.collect(&events);
            drop(guard);
        });
        std::thread::spawn(move || terminal.output.pass_on(&terminal.session, send));
        Ok(id)
    }

    /// The reader has dealt with the last piece and can take another.
    pub fn processed(&self, owner: &str, id: u32) -> Result<(), PtyError> {
        self.get(owner, id)?.output.change(|waiting| waiting.busy = false);
        Ok(())
    }

    pub fn write(&self, owner: &str, id: u32, text: &str) -> Result<(), PtyError> {
        self.get(owner, id)?.session.write(text.as_bytes())
    }

    pub fn resize(&self, owner: &str, id: u32, size: Size) -> Result<(), PtyError> {
        self.get(owner, id)?.session.resize(size)
    }

    pub fn interrupt(&self, owner: &str, id: u32) -> Result<(), PtyError> {
        self.get(owner, id)?.session.interrupt()
    }

    /// Ends the program and everything it started. The terminal stays open for reading.
    pub fn end(&self, owner: &str, id: u32) -> Result<(), PtyError> {
        self.get(owner, id)?.session.end()
    }

    pub fn state(&self, owner: &str, id: u32) -> Result<Standing, PtyError> {
        let terminal = self.get(owner, id)?;
        Ok(Standing::of(terminal.session.state(), &terminal.session))
    }

    /// The folder in which the program was started.
    pub fn folder(&self, owner: &str, id: u32) -> Result<PathBuf, PtyError> {
        Ok(self.get(owner, id)?.folder.clone())
    }

    /// Ends the program, with everything it started, and forgets the terminal.
    pub fn close(&self, owner: &str, id: u32) {
        self.close_where(|at, terminal| at == id && terminal.owner == owner);
    }

    /// For a window that is gone or has loaded its page again.
    pub fn close_of(&self, owner: &str) {
        self.close_where(|_, terminal| terminal.owner == owner);
    }

    pub fn close_all(&self) {
        self.close_where(|_, _| true);
    }

    fn close_where(&self, which: impl Fn(u32, &Terminal) -> bool) {
        let gone: Vec<_> = self.list().extract_if(|id, t| which(*id, t)).collect();
        for (_, terminal) in gone {
            let _ = terminal.session.end();
            terminal.output.change(|waiting| waiting.closed = true);
        }
    }

    fn get(&self, owner: &str, id: u32) -> Result<Arc<Terminal>, PtyError> {
        let list = self.list();
        let found = list.get(&id).filter(|t| t.owner == owner);
        found.cloned().ok_or(PtyError::Ended)
    }

    fn list(&self) -> MutexGuard<'_, HashMap<u32, Arc<Terminal>>> {
        lock(&self.open)
    }
}

impl Drop for Sessions {
    fn drop(&mut self) {
        self.close_all();
    }
}

/// A poisoned lock only means that another thread panicked; what it holds is sound.
fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What is between the program and its reader.
#[derive(Default)]
struct Waiting {
    bytes: Vec<u8>,
    end: Option<State>,
    /// A piece was sent and the reader has not answered yet.
    busy: bool,
    closed: bool,
}

#[derive(Default)]
struct Output {
    waiting: Mutex<Waiting>,
    changed: Condvar,
}

impl Output {
    fn change(&self, how: impl FnOnce(&mut Waiting)) {
        how(&mut lock(&self.waiting));
        self.changed.notify_all();
    }

    fn wait_while(&self, not_yet: impl Fn(&Waiting) -> bool) -> MutexGuard<'_, Waiting> {
        self.changed
            .wait_while(lock(&self.waiting), |w| !w.closed && not_yet(w))
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Joins what the program writes, also while the reader is busy.
    fn collect(&self, events: &Receiver<Event>) {
        for event in events {
            let mut waiting = self.wait_while(|w| w.bytes.len() >= FULL);
            if waiting.closed {
                return;
            }
            match event {
                Event::Output(bytes) => waiting.bytes.extend(bytes),
                Event::Ended(state) => waiting.end = Some(state),
            }
            drop(waiting);
            self.changed.notify_all();
        }
    }

    /// Sends the pieces. The first one after a quiet time goes at once, so that a typed
    /// letter is not held back.
    fn pass_on(&self, session: &Session, send: impl Fn(Message) -> bool) {
        let mut next = Instant::now();
        loop {
            drop(self.wait_while(|w| w.busy || (w.bytes.is_empty() && w.end.is_none())));
            std::thread::sleep(next.saturating_duration_since(Instant::now()));
            let mut waiting = lock(&self.waiting);
            if waiting.closed {
                return;
            }
            let bytes = std::mem::take(&mut waiting.bytes);
            waiting.busy = !bytes.is_empty();
            let end = waiting.end;
            drop(waiting);
            self.changed.notify_all();
            if !bytes.is_empty() {
                next = Instant::now() + PAUSE;
                if !send(Message::Output(bytes)) {
                    return;
                }
            } else if let Some(state) = end {
                send(Message::Ended(Standing::of(state, session)));
                return;
            }
        }
    }
}
