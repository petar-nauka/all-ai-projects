//! The side of Project Desk: the pipe, and who may speak in it.

use crate::board::{Board, Change, Counts, Standing, Ticket};
use crate::limits::{self, Used};
use crate::message::LONGEST_LINE;
use crate::win::{Event, Pipe, secret};
use crate::{LONGEST, settings};
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};

/// How many programs can hand over an event at the same moment. The others wait a little.
const ENDS: u32 = 4;

/// What to add to one start of Claude Code.
pub struct Hearing {
    pub ticket: Ticket,
    /// `--settings` and its value. Claude Code takes this option once: a start that has
    /// settings of its own joins them with [`Hearing::settings`] instead.
    pub arguments: Vec<OsString>,
    /// None are needed. Here so that a start need not change if that does.
    pub variables: Vec<(OsString, OsString)>,
    pub settings: serde_json::Value,
}

struct Shared {
    board: Mutex<Board>,
    news: Mutex<Sender<Change>>,
    used: Mutex<Sender<Used>>,
    stop: Event,
}

impl Shared {
    fn board(&self) -> MutexGuard<'_, Board> {
        self.board.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn tell(&self, change: Option<Change>) {
        if let Some(change) = change {
            let news = self.news.lock().unwrap_or_else(PoisonError::into_inner);
            // Nobody listens any more: the states can still be asked for.
            let _ = news.send(change);
        }
    }

    /// What a start said of its limits, when it is one of ours.
    fn tell_used(&self, used: Used) {
        if self.board().knows(&used.ticket.0) {
            let _ = self.used.lock().unwrap_or_else(PoisonError::into_inner).send(used);
        }
    }
}

/// Hears all Claude Code sessions of one run of Project Desk.
pub struct Listener {
    program: PathBuf,
    pipe: String,
    shared: Arc<Shared>,
    threads: Vec<JoinHandle<()>>,
    used: Mutex<Option<Receiver<Used>>>,
}

impl Listener {
    /// `program` is the full path of `desk-claude-event.exe`. The pipe gets a new name.
    pub fn new(program: &Path) -> io::Result<(Self, Receiver<Change>)> {
        if !program.is_absolute() || !program.is_file() {
            let why = format!("the program for the events is not there: {}", program.display());
            return Err(io::Error::new(io::ErrorKind::NotFound, why));
        }
        let pipe = format!(r"\\.\pipe\project-desk-{}", secret()?);
        let (news, changes) = channel();
        let (used, limits) = channel();
        let shared = Arc::new(Shared {
            board: Mutex::default(),
            news: Mutex::new(news),
            used: Mutex::new(used),
            stop: Event::new()?,
        });
        let mut listener = Self {
            program: program.into(),
            pipe: pipe.clone(),
            shared,
            threads: vec![],
            used: Mutex::new(Some(limits)),
        };
        for end in Pipe::all(&pipe, ENDS)? {
            let shared = Arc::clone(&listener.shared);
            let thread = std::thread::Builder::new().name("claude-events".into());
            listener.threads.push(thread.spawn(move || listen(&end, &shared))?);
        }
        Ok((listener, changes))
    }

    /// Before each start of Claude Code. `conversation` is its number, if it is known;
    /// `version` is that of the installed program.
    pub fn expect(
        &self,
        conversation: Option<&str>,
        version: (u32, u32, u32),
    ) -> io::Result<Hearing> {
        self.expect_with(conversation, version, false)
    }

    /// The same. With `limits` this start also gets a status line of ours, which tells how much of
    /// the limits is used: one that the person has set for Claude Code is then not seen. The folder
    /// of [`LIMITS_PROGRAM`](crate::LIMITS_PROGRAM) has to be on its PATH.
    pub fn expect_with(
        &self,
        conversation: Option<&str>,
        version: (u32, u32, u32),
        limits: bool,
    ) -> io::Result<Hearing> {
        let ticket = secret()?;
        self.shared.board().expect(&ticket, conversation, SystemTime::now());
        let mut settings = settings::hooks(&self.program, &self.pipe, &ticket, version);
        if limits {
            settings["statusLine"] = limits::status_line(&self.pipe, &ticket);
        }
        Ok(Hearing {
            ticket: Ticket(ticket),
            arguments: vec!["--settings".into(), settings.to_string().into()],
            variables: vec![],
            settings,
        })
    }

    /// What the starts say of the limits of their accounts. Once: the second time there is nothing.
    pub fn limits(&self) -> Option<Receiver<Used>> {
        self.used.lock().unwrap_or_else(PoisonError::into_inner).take()
    }

    pub fn standing(&self, ticket: &Ticket) -> Option<Standing> {
        self.shared.board().standing(&ticket.0)
    }

    /// The files that the tools of this start wrote since then, the last one at the end. All that
    /// was before a change of the standing is here when the change is told. Whether each of them
    /// was really written is to be seen on the disk.
    pub fn wrote(&self, ticket: &Ticket, since: SystemTime) -> Vec<PathBuf> {
        self.shared.board().wrote(&ticket.0, since)
    }

    /// The process of this start is gone: Windows said so, not Claude Code.
    pub fn ended(&self, ticket: &Ticket) {
        let change = self.shared.board().ended(&ticket.0, SystemTime::now());
        self.shared.tell(change);
    }

    /// Later events of this start are those of a stranger.
    pub fn forget(&self, ticket: &Ticket) {
        self.shared.board().forget(&ticket.0);
    }

    pub fn counts(&self) -> Counts {
        self.shared.board().counts().clone()
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.shared.stop.set();
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

fn listen(end: &Pipe, shared: &Shared) {
    loop {
        match end.wait(&shared.stop) {
            Ok(false) => return,
            Ok(true) => {
                if let Some(line) = line(end, &shared.stop) {
                    if let Some(used) = limits::read(&line) {
                        shared.tell_used(used);
                    } else {
                        // Told while the board is held, so that the news come in its order.
                        let mut board = shared.board();
                        let change = board.take(&line, SystemTime::now());
                        shared.tell(change);
                        drop(board);
                    }
                    // Only now does the small program end and Claude Code go on: the next
                    // event cannot overtake this one.
                    let _ = end.write(b"\n", LONGEST, &shared.stop);
                    // Until it has read that and gone.
                    let _ = end.read(&mut [0], LONGEST, &shared.stop);
                }
            }
            // It came and went before it was heard.
            Err(_) => std::thread::sleep(Duration::from_millis(1)),
        }
        end.leave();
    }
}

/// One whole line, or an empty one, which is not valid, if its end does not come in time.
/// `None` if nothing came.
fn line(end: &Pipe, stop: &Event) -> Option<String> {
    let begun = Instant::now();
    let mut all = vec![];
    let mut part = [0; 4096];
    loop {
        let left = LONGEST.saturating_sub(begun.elapsed());
        let count = end.read(&mut part, left, stop).ok().flatten().unwrap_or(0);
        all.extend_from_slice(&part[..count]);
        if all.last() == Some(&b'\n') {
            all.pop();
            return Some(String::from_utf8_lossy(&all).into_owned());
        }
        if count == 0 || all.len() > LONGEST_LINE {
            return (!all.is_empty()).then(String::new);
        }
    }
}
