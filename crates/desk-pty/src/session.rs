//! One program in one terminal, from its start to its end.

use crate::command::{Size, Start};
use crate::error::PtyError;
use crate::win::{self, Asked, Console, Job, Process};
use std::fs::File;
use std::io::{Read, Write};
use std::os::windows::io::BorrowedHandle;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// The exit code of a program that was ended by [`Session::end`] or by dropping the session.
pub const ENDED_BY_DESK: u32 = 0xDE5C;

const PIECE: usize = 16 * 1024;
/// Output that waits for the receiver: at most this many pieces, 1 MB. Then the program
/// itself waits, as it does in any terminal that draws slowly.
const PIECES_WAITING: usize = 64;
const CTRL_C: u8 = 3;
/// How long nothing has to come from the console, after the program has ended, for the end to be
/// told while something else still holds the console open. A program in it that does not go when it
/// is told is ended by Windows after five seconds, and with it the console closes as it should: so
/// this is longer.
const REST: Duration = Duration::from_secs(6);

/// What Windows says about the program when it is asked; never a memory of the start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Alive,
    /// Ended, with its exit code.
    Ended(u32),
    /// Windows gave no answer, or the console is gone while the program still runs.
    Unknown,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    /// Bytes for the screen, as they came. A letter may be split between two pieces.
    Output(Vec<u8>),
    /// The last event, exactly once, after all output. The state is not `Alive`.
    Ended(State),
}

struct Shared {
    /// `None` once the program has ended and the console is closed.
    console: Mutex<Option<Console>>,
    job: Job,
    process: Process,
    console_lost: AtomicBool,
}

impl Shared {
    fn state(&self, wait_millis: u32) -> State {
        match self.process.wait(Some(wait_millis)) {
            Asked::Ended(code) => State::Ended(code),
            Asked::NoAnswer => State::Unknown,
            Asked::Running if self.console_lost.load(Ordering::Acquire) => State::Unknown,
            Asked::Running => State::Alive,
        }
    }
}

/// Where the events go out.
struct Outlet {
    /// `None` once the end is told, or nobody receives any more.
    to: Option<SyncSender<Event>>,
    /// When the last piece went out.
    last: Instant,
}

impl Outlet {
    /// Waits while the receiver has too much. What comes after the end is let go.
    fn pass(&mut self, piece: &[u8]) {
        if let Some(to) = &self.to
            && to.send(Event::Output(piece.to_vec())).is_err()
        {
            self.to = None;
        }
        self.last = Instant::now();
    }

    /// Only the first one goes out, and nothing after it.
    fn end(&mut self, state: State) {
        if let Some(to) = self.to.take() {
            let _ = to.send(Event::Ended(state));
        }
    }
}

/// A running program. Dropping it ends the program and everything it started.
pub struct Session {
    shared: Arc<Shared>,
    input: Mutex<File>,
    process_id: u32,
}

/// A poisoned lock only means that another thread panicked; the handle inside is sound.
fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Session {
    /// Starts the program. The receiver gives the output and, last, the end. It must be
    /// read, or dropped: while it is neither, a program with much output stands still.
    pub fn start(what: &Start) -> Result<(Self, Receiver<Event>), PtyError> {
        let win::Started {
            console,
            job,
            process,
            process_id,
            input,
            output,
        } = win::start(what)?;
        let shared = Arc::new(Shared {
            console: Mutex::new(Some(console)),
            job,
            process,
            console_lost: AtomicBool::new(false),
        });
        let (send, receive) = sync_channel(PIECES_WAITING);
        let outlet = Arc::new(Mutex::new(Outlet {
            to: Some(send),
            last: Instant::now(),
        }));

        let (reader, out) = (Arc::clone(&shared), Arc::clone(&outlet));
        std::thread::spawn(move || {
            pass_on(output, &out);
            // The output ends when the console closes, and that follows the program's end.
            // If the program still runs after this wait, the console died without it.
            let mut state = reader.state(2_000);
            if state == State::Alive {
                reader.console_lost.store(true, Ordering::Release);
                state = State::Unknown;
            }
            lock(&out).end(state);
        });

        let closer = Arc::clone(&shared);
        std::thread::spawn(move || {
            closer.process.wait(None);
            // Taken out first, so that nobody waits for the lock while the console closes.
            let console = lock(&closer.console).take();
            // On a thread of its own: an older Windows waits here until everybody has left it.
            std::thread::spawn(move || drop(console));
            tell_without_the_console(&closer, &outlet);
        });

        let session = Self {
            shared,
            input: Mutex::new(input),
            process_id,
        };
        Ok((session, receive))
    }

    pub fn process_id(&self) -> u32 {
        self.process_id
    }

    /// Asks Windows now.
    pub fn state(&self) -> State {
        self.shared.state(0)
    }

    /// Waits for the end of the program, at most this long, and says how it stands.
    pub fn wait(&self, longest: Duration) -> State {
        // The largest number means "without a limit" to Windows.
        let millis = longest.as_millis().min(u128::from(u32::MAX - 1));
        self.shared.state(millis as u32)
    }

    /// Passes keys or pasted text, as UTF-8 bytes. It returns when the console has taken
    /// them, not when the program has read them.
    pub fn write(&self, bytes: &[u8]) -> Result<(), PtyError> {
        if let State::Ended(_) = self.state() {
            return Err(PtyError::Ended);
        }
        lock(&self.input)
            .write_all(bytes)
            .map_err(|e| PtyError::Windows {
                what: "WriteFile",
                code: e.raw_os_error().unwrap_or(0),
            })
    }

    /// The same as Ctrl+C on the keyboard. The program decides what to do with it.
    pub fn interrupt(&self) -> Result<(), PtyError> {
        self.write(&[CTRL_C])
    }

    pub fn resize(&self, size: Size) -> Result<(), PtyError> {
        let size = size.check()?;
        match lock(&self.shared.console).as_ref() {
            Some(console) => console.resize(size),
            None => Err(PtyError::Ended),
        }
    }

    /// Ends the program and everything it started, without asking them. The event
    /// [`Event::Ended`] follows, with the code [`ENDED_BY_DESK`].
    pub fn end(&self) -> Result<(), PtyError> {
        self.shared.job.end(ENDED_BY_DESK)
    }

    /// Whether this process is the program itself, or anything that it started. Asked of Windows
    /// now; when it gives no answer: no. The caller opens the handle, for
    /// `PROCESS_QUERY_LIMITED_INFORMATION`, and keeps it open: the number of a process that has
    /// ended can be given to another.
    pub fn holds(&self, process: BorrowedHandle<'_>) -> bool {
        self.shared.job.holds(process)
    }

    /// The numbers of the processes that run in its group, and the processor time of all that was
    /// ever in it. Nothing when Windows gives no answer.
    pub fn load(&self) -> Option<(Vec<u32>, Duration)> {
        self.shared.job.list().zip(self.shared.job.used())
    }

    /// How many processes of the session are running: the program and what it started.
    /// Can be above zero after the program has ended by itself.
    pub fn running(&self) -> Result<u32, PtyError> {
        self.shared.job.running()
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.end();
    }
}

/// Sends on what the console writes, until the console closes. When nobody receives any
/// more it goes on reading, so that the console can close.
fn pass_on(mut output: File, outlet: &Mutex<Outlet>) {
    let mut piece = vec![0; PIECE];
    loop {
        match output.read(&mut piece) {
            Ok(0) | Err(_) => return,
            Ok(n) => lock(outlet).pass(&piece[..n]),
        }
    }
}

/// The program has ended. The console closes when all in it have left, and then the reader tells
/// the end. One that joins it while it is closing is not told to go, and holds it open for as long
/// as it runs itself: then the end is told from here, once nothing has come for a while.
fn tell_without_the_console(shared: &Shared, outlet: &Mutex<Outlet>) {
    let ended = Instant::now();
    // With nobody left the console closes by itself, however busy the computer is.
    while shared.job.running() != Ok(0) {
        let mut outlet = lock(outlet);
        if outlet.to.is_none() {
            return;
        }
        let rest = outlet.last.max(ended).elapsed();
        if rest >= REST {
            return outlet.end(shared.state(0));
        }
        drop(outlet);
        std::thread::sleep((REST - rest).min(Duration::from_millis(250)));
    }
}
