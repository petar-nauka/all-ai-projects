//! The relay itself: who is heard, what goes on, and what is counted.

use crate::answer::{Held, Reader, reason};
use crate::body::bounded;
use crate::count::{Count, Ended, Price};
use crate::http::{self, Head};
use crate::win::{self, Process};
use desk_web::{End, Patience, Request, Server, ask};
use std::io::{BufReader, Read, Result, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

const PATH: &str = "/chat/completions";
const NOT_FOR_YOU: &str = "not for you";
const NOT_OURS: &str = "only the conversation that the user sees goes through here";
/// How long the program may take to say what it wants, and to take a piece of the answer.
const TALK: Duration = Duration::from_secs(30);
/// For all that a stranger does.
const BRIEF: Duration = Duration::from_secs(1);
/// Strangers have places of their own, so that they take none from the program.
const STRANGERS: usize = 8;
/// Helpers of the program ask at the same time. More than these are not of its making.
const AT_ONCE: usize = 32;
/// So much of an answer that is not a good one is read.
const LONGEST_REFUSAL: usize = 256 * 1024;

/// What is let through, for the whole life of the relay. Not `Debug` on purpose: it holds the key.
pub struct Rules {
    pub to: Server,
    /// What the address of the service begins with after its name, such as `/v1`.
    pub start: &'static str,
    /// The name of the program that asks, for `User-Agent`.
    pub name: &'static str,
    pub key: String,
    pub model: String,
    /// So many tokens an answer may have.
    pub most: u32,
    pub price: Price,
    pub patience: Patience,
    /// The drive of the project: a path on it goes through also when it stands for a place on the network.
    pub drive: Option<char>,
}

impl Drop for Rules {
    fn drop(&mut self) {
        win::wipe(&mut self.key);
    }
}

struct Shared {
    rules: Rules,
    word: String,
    port: u16,
    /// Until the owner names them, nobody is answered.
    only: Mutex<Vec<Process>>,
    /// The conversation of the owner and its helpers. Until it is named, none is answered.
    ours: Mutex<Vec<String>>,
    /// Another one that asked, and the stops until then, until the owner has heard of it.
    strayed: Mutex<Option<(String, u64)>>,
    /// Questions that named no conversation, until the owner has heard of them.
    unnamed: AtomicU32,
    /// What did not go on, until the owner has heard of it.
    held: Mutex<Vec<Held>>,
    count: Mutex<Count>,
    changed: Box<dyn Fn() + Send + Sync>,
    /// Nothing passes while it is closed.
    open: AtomicBool,
    /// Grows with each stop: what began before it is broken off.
    stops: AtomicU64,
    over: AtomicBool,
    talking: AtomicUsize,
    strangers: AtomicUsize,
}

/// Dropping it breaks off what goes on and lets nobody in any more.
pub struct Relay {
    shared: Arc<Shared>,
}

/// A poisoned lock only means that another thread panicked; what it holds is sound.
fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Relay {
    /// `changed` is called on a thread of the relay each time the count is another one. It must be
    /// short, and may ask for the count.
    pub fn start(rules: Rules, changed: impl Fn() + Send + Sync + 'static) -> Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let port = listener.local_addr()?.port();
        let shared = Arc::new(Shared {
            rules,
            word: win::random_word()?,
            port,
            only: Mutex::default(),
            ours: Mutex::default(),
            strayed: Mutex::default(),
            unnamed: AtomicU32::new(0),
            held: Mutex::default(),
            count: Mutex::default(),
            changed: Box::new(changed),
            open: AtomicBool::new(true),
            stops: AtomicU64::new(0),
            over: AtomicBool::new(false),
            talking: AtomicUsize::new(0),
            strangers: AtomicUsize::new(0),
        });
        let heard = shared.clone();
        thread::Builder::new().name("relay".into()).spawn(move || heard.listen(&listener))?;
        Ok(Self { shared })
    }

    /// The address for the program, as its settings want it.
    pub fn address(&self) -> String {
        format!("http://127.0.0.1:{}{}", self.shared.port, self.shared.rules.start)
    }

    /// What the program gives in place of a key.
    pub fn word(&self) -> &str {
        &self.shared.word
    }

    /// From now on those of these processes that fit are answered, and no others; gives how many. Each
    /// is held first and only then looked at, so that Windows cannot give its number to another.
    pub fn answer_only(&self, processes: &[u32], fits: impl Fn(u32) -> bool) -> usize {
        // One that cannot be held has ended.
        let held = processes.iter().filter_map(|id| Process::hold(*id).ok());
        let all: Vec<_> = held.filter(|process| fits(process.id) && process.runs()).collect();
        let count = all.len();
        *lock(&self.shared.only) = all;
        count
    }

    /// Only this conversation is answered, and its helpers with theirs. When another one asks, `changed`
    /// is called, and [`Relay::strayed`] names it.
    pub fn answer_for(&self, conversation: &str) {
        let mut ours = lock(&self.shared.ours);
        // Helpers that are known stay so when the same conversation is opened again.
        if ours.first().is_none_or(|first| first != conversation) {
            *ours = vec![conversation.into()];
        }
    }

    /// A conversation that is not ours and asked the model. It got no answer. Said once, and not after a
    /// stop: what asked before it has ended with it.
    pub fn strayed(&self) -> Option<String> {
        let (id, stops) = lock(&self.shared.strayed).take()?;
        (stops == self.shared.stops.load(Ordering::SeqCst)).then_some(id)
    }

    /// How many questions named no conversation since this was asked last. They got no answer.
    pub fn unnamed(&self) -> u32 {
        self.shared.unnamed.swap(0, Ordering::SeqCst)
    }

    /// What was held back since this was asked last, and why.
    pub fn held(&self) -> Vec<Held> {
        std::mem::take(&mut lock(&self.shared.held))
    }

    pub fn answer_nobody(&self) {
        lock(&self.shared.only).clear();
    }

    pub fn count(&self) -> Count {
        *lock(&self.shared.count)
    }

    /// Breaks off all that goes on, and lets nothing through until [`Relay::open`].
    pub fn close(&self) {
        self.shared.open.store(false, Ordering::SeqCst);
        self.shared.stops.fetch_add(1, Ordering::SeqCst);
    }

    pub fn open(&self) {
        self.shared.open.store(true, Ordering::SeqCst);
    }
}

impl Drop for Relay {
    fn drop(&mut self) {
        self.shared.over.store(true, Ordering::SeqCst);
        self.close();
        self.answer_nobody();
        // Wakes the one that listens, so that it sees that it is over.
        let _ = TcpStream::connect((Ipv4Addr::LOCALHOST, self.shared.port));
    }
}

/// Counts those that talk now.
struct Talks {
    shared: Arc<Shared>,
    known: bool,
}

impl Talks {
    /// `None` when there is no place. Only the one that listens calls it.
    fn begin(shared: &Arc<Shared>, known: bool) -> Option<Self> {
        let (talking, most) = shared.places(known);
        if talking.load(Ordering::SeqCst) >= most {
            return None;
        }
        talking.fetch_add(1, Ordering::SeqCst);
        Some(Self { shared: shared.clone(), known })
    }
}

impl Drop for Talks {
    fn drop(&mut self) {
        self.shared.places(self.known).0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Shared {
    fn places(&self, known: bool) -> (&AtomicUsize, usize) {
        if known { (&self.talking, AT_ONCE) } else { (&self.strangers, STRANGERS) }
    }

    fn listen(self: Arc<Self>, listener: &TcpListener) {
        loop {
            let came = listener.accept();
            if self.over.load(Ordering::SeqCst) {
                return;
            }
            let Ok((stream, from)) = came else {
                thread::sleep(Duration::from_millis(50));
                continue;
            };
            let known = self.knows(from);
            let Some(talks) = Talks::begin(&self, known) else { continue };
            let one = thread::Builder::new().name("relay, one".into());
            let _ = one.spawn(move || {
                let _ = if known { talks.shared.talk(&stream) } else { send_away(&stream) };
                let _ = stream.shutdown(Shutdown::Both);
            });
        }
    }

    /// Whether the other end is one of those that are answered. Asked first, before a byte is read.
    fn knows(&self, from: SocketAddr) -> bool {
        let Some(who) = win::at_the_other_end(from, self.port) else { return false };
        lock(&self.only).iter().any(|process| process.id == who && process.runs())
    }

    /// Whether it is the conversation of the owner, a helper of it, or a helper of a helper: each of them
    /// asks before one of its own can.
    fn is_ours(&self, conversation: &str, helps: Option<&String>) -> bool {
        let mut ours = lock(&self.ours);
        let has = |id: &str| ours.iter().any(|one| one == id);
        if has(conversation) {
            return true;
        }
        let is_helper = helps.is_some_and(|id| has(id));
        if is_helper {
            ours.push(conversation.into());
        }
        is_helper
    }

    fn talk(&self, stream: &TcpStream) -> Result<()> {
        stream.set_read_timeout(Some(TALK))?;
        stream.set_write_timeout(Some(TALK))?;
        stream.set_nodelay(true)?;
        let mut to = stream;
        let mut reader = BufReader::new(stream);
        let stops = self.stops.load(Ordering::SeqCst);
        let Some(head) = Head::read(&mut reader)? else { return Ok(()) };
        if !head.is_for(self.port, &self.word) {
            return http::refuse(&mut to, 403, NOT_FOR_YOU);
        }
        if head.method != "POST" || head.path != format!("{}{PATH}", self.rules.start) {
            return http::refuse(&mut to, 404, "only a conversation goes through here");
        }
        // One that names no conversation, such as a question of a script, is refused and told.
        let Some(conversation) = &head.conversation else {
            self.unnamed.fetch_add(1, Ordering::SeqCst);
            (self.changed)();
            return http::refuse(&mut to, 403, NOT_OURS);
        };
        if !self.is_ours(conversation, head.helps.as_ref()) {
            *lock(&self.strayed) = Some((conversation.clone(), stops));
            (self.changed)();
            return http::refuse(&mut to, 403, NOT_OURS);
        }
        if head.waits {
            to.write_all(b"HTTP/1.1 100 Continue\r\n\r\n")?;
        }
        let body = head.body(&mut reader)?;
        let Some(body) = bounded(&body, &self.rules.model, self.rules.most) else {
            return http::refuse(&mut to, 403, "only the chosen model goes through here");
        };
        self.pass(stream, &body)
    }

    fn pass(&self, stream: &TcpStream, body: &[u8]) -> Result<()> {
        let mut to = stream;
        // The number first: a stop that comes between the two is then seen by `stop`.
        let stops = self.stops.load(Ordering::SeqCst);
        if !self.open.load(Ordering::SeqCst) {
            return http::refuse(&mut to, 403, "stopped by the user");
        }
        let stop = || self.stops.load(Ordering::SeqCst) != stops || is_gone(stream);
        let rules = &self.rules;
        // A token is never shorter than a byte, and the service puts its own around the conversation.
        let at_most = rules.price.of(body.len() as u64 + 1_000, rules.most.into());
        lock(&self.count).begin(at_most);
        (self.changed)();

        let path = format!("{}{PATH}", rules.start);
        let request = Request {
            name: rules.name,
            path: &path,
            headers: &[("Content-Type", "application/json"), ("Accept", "text/event-stream")],
            key: Some(&rules.key),
            body: Some(body),
        };
        let (mut reader, mut began, mut good) = (Reader::new(&rules.key, rules.drive), false, true);
        let mut refusal = Vec::new();
        let answer = ask(rules.to, &request, rules.patience, &stop, &mut |status, piece| {
            if status != 200 {
                refusal.extend_from_slice(piece);
                return refusal.len() < LONGEST_REFUSAL;
            }
            if !began {
                began = true;
                good = http::begin(&mut to).is_ok();
            }
            good = good && http::piece(&mut to, &reader.put(piece)).is_ok();
            good
        });
        let rest = reader.finish();
        if began {
            good = good && http::piece(&mut to, &rest).is_ok();
        }
        let counted =
            reader.count.map_or(Ended::Unknown, |(into, out)| Ended::Counted { into, out });
        let ended = match (answer.end, answer.status) {
            (End::NotSent, _) => Ended::NotSent,
            (_, Some(status @ 400..500)) => Ended::Refused(status),
            // Some services count with each piece: the count of a part is too low.
            (End::Whole, _) => counted,
            _ if reader.whole => counted,
            _ => Ended::Unknown,
        };
        lock(&self.held).extend(reader.held.take());
        lock(&self.count).end(ended, rules.price, at_most);
        (self.changed)();

        match (began, answer.end, answer.status) {
            (true, End::Whole | End::Enough, _) if good => http::end(&mut to),
            (true, ..) => Ok(()),
            // One that wants to lead elsewhere is not followed.
            (false, End::Whole | End::Enough, Some(status @ 400..600)) => {
                http::refuse(&mut to, status, &reason(&refusal, &rules.key))
            }
            (false, End::NotSent, _) => http::refuse(&mut to, 502, "the service was not reached"),
            (false, End::Stopped, _) => http::refuse(&mut to, 403, "stopped by the user"),
            (false, ..) => http::refuse(&mut to, 502, "the service did not answer"),
        }
    }
}

/// A stranger is told so at once. What it says is not looked at, only taken off for a moment: Windows
/// would else throw away our answer with it.
fn send_away(stream: &TcpStream) -> Result<()> {
    let (begun, mut piece) = (Instant::now(), [0; 4096]);
    let (mut to, mut from) = (stream, stream);
    stream.set_write_timeout(Some(BRIEF))?;
    http::refuse(&mut to, 403, NOT_FOR_YOU)?;
    stream.shutdown(Shutdown::Write)?;
    while let Some(left) = BRIEF.checked_sub(begun.elapsed()).filter(|left| !left.is_zero()) {
        stream.set_read_timeout(Some(left))?;
        if from.read(&mut piece)? == 0 {
            break;
        }
    }
    Ok(())
}

/// Whether the program has let go of the connection, so that nobody pays for an answer that nobody
/// takes. It has said all, so nothing more can come from it.
fn is_gone(stream: &TcpStream) -> bool {
    if stream.set_nonblocking(true).is_err() {
        return true;
    }
    let gone = match stream.peek(&mut [0]) {
        Ok(more) => more == 0,
        Err(e) => e.kind() != std::io::ErrorKind::WouldBlock,
    };
    stream.set_nonblocking(false).is_err() || gone
}
