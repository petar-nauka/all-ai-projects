//! An MCP server that is an address and gets a key. The client speaks with it as with a program, through
//! `desk-mcp`; the window asks the address, puts the key in, and gives the answers on without it.
//!
//! The key goes to the address that he has seen and nowhere else: nobody is followed to another one. What the
//! server begins by itself, outside of an answer, is not fetched.
use super::*;
use crate::command::readable;
use crate::mcp::here::{self, NoOwner, Who};
use crate::mcp::web::{self, Events, Message};
use crate::mcp::{McpKey, McpServer};
use crate::question::NotThere;
use crate::replace::Wiped;
use desk_web::{Address, Ask, End, Head, Reply, Secret, Verb, Waits, ask_address};
use serde_json::Value;
use std::sync::atomic::AtomicBool;
use std::thread::Scope;

/// Requests of one client that wait at the same time.
const MOST_AT_ONCE: usize = 64;
/// A tool may work for long before it says something.
const FOR_AN_ANSWER: Waits = Waits {
    begin: Duration::from_secs(30),
    step: Duration::from_secs(10 * 60),
    all: Duration::from_secs(60 * 60),
};
/// The server only has to take it.
const FOR_A_WORD: Waits = Waits {
    begin: Duration::from_secs(15),
    step: Duration::from_secs(15),
    all: Duration::from_secs(30),
};
const FOR_THE_LAST: Waits = Waits {
    begin: Duration::from_secs(2),
    step: Duration::from_secs(2),
    all: Duration::from_secs(2),
};
/// After the client has said that it says no more.
const TO_END: Duration = Duration::from_secs(3);
/// Of what the server says beside a "no".
const SHOWN: usize = 500;

/// In memory only, and gone with the connection.
#[derive(Default, Clone)]
struct Agreed {
    version: Option<String>,
    session: Option<String>,
}

struct Waiting {
    asks: Vec<Value>,
    stop: Arc<AtomicBool>,
}

/// Where it goes.
pub(super) struct Goal<'a> {
    pub server: &'a McpServer,
    /// The program or the service that he saw listening there, when it is on this computer.
    pub listener: Option<PathBuf>,
    pub address: &'a str,
    pub key: &'a McpKey,
}

struct Way<'a> {
    inner: &'a Inner,
    asked: &'a Asked,
    to: Goal<'a>,
    address: Address,
    value: &'a Hidden,
    forms: &'a Arc<Forms>,
    agreed: Mutex<Agreed>,
    waiting: Mutex<Vec<Waiting>>,
    /// Nothing is given any more.
    over: AtomicBool,
    /// The server does not know the session any more, and only a new start begins another.
    lost: AtomicBool,
    /// He knows that the key was kept back.
    told: AtomicBool,
    /// Somebody else was in the place of his server. From then on nothing goes there until a new start: whoever comes
    /// and goes on the port would otherwise have as many tries as there are requests.
    shut: OnceLock<String>,
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Inner {
    /// Carries both ways until the client, the session or the window ends, or he stops it.
    pub(super) fn speak_over_the_web(
        &self,
        asked: &Asked,
        to: Goal<'_>,
        value: &Hidden,
        forms: &Arc<Forms>,
    ) -> How {
        let (Ok(drained), Some(address)) = (Event::new(), Address::of(to.address)) else {
            return How::Exit(1);
        };
        let way = Way {
            inner: self,
            asked,
            to,
            address,
            value,
            forms,
            agreed: Mutex::default(),
            waiting: Mutex::default(),
            over: AtomicBool::new(false),
            lost: AtomicBool::new(false),
            told: AtomicBool::new(false),
            shut: OnceLock::new(),
        };
        let silent = AtomicBool::new(false);
        let how = thread::scope(|threads| {
            let (way, silent, drained) = (&way, &silent, &drained);
            threads.spawn(move || {
                let mut line = vec![];
                while let Some(piece) = self.piece(asked, drained) {
                    if piece.is_empty() {
                        break;
                    }
                    for part in piece.split_inclusive(|byte| *byte == b'\n') {
                        line.extend_from_slice(part);
                        if line.len() > web::MOST {
                            way.note("a message was too long, so the connection has ended");
                            way.lost.store(true, Ordering::Release);
                            return;
                        }
                        if line.ends_with(b"\n") {
                            way.take(threads, std::mem::take(&mut line));
                        }
                    }
                }
                silent.store(true, Ordering::Release);
            });
            let mut last = None;
            let how = loop {
                thread::sleep(TICK);
                if let Some(why) = self.gone(asked) {
                    break why;
                }
                if way.lost.load(Ordering::Acquire) && lock(&way.waiting).is_empty() {
                    break How::Exit(1);
                }
                if silent.load(Ordering::Acquire) {
                    let until = *last.get_or_insert_with(|| Instant::now() + TO_END);
                    if lock(&way.waiting).is_empty() {
                        break How::Exit(0);
                    }
                    if Instant::now() >= until {
                        break How::AskerGone;
                    }
                }
            };
            way.over.store(true, Ordering::Release);
            drained.set();
            if how == How::AskerGone {
                // Nobody waits for a thread that still gives something to who does not read it.
                asked.halt.set(how);
            }
            how
        });
        if matches!(how, How::Exit(0) | How::AskerGone) {
            way.says_that_it_ends();
        }
        how
    }
}

impl<'a> Way<'a> {
    /// One line of the client. What only tells something goes before the next line is read, so that the server hears
    /// it in this order; who waits for an answer holds nobody up.
    fn take<'s>(&'s self, threads: &'s Scope<'s, '_>, line: Vec<u8>) {
        let line = line.trim_ascii().to_vec();
        if line.is_empty() {
            return;
        }
        let Some(message) = web::read(&line) else {
            return self.note("a line that is no message was not sent");
        };
        if let Some(number) = &message.cancels {
            for one in lock(&self.waiting).iter().filter(|one| one.asks.contains(number)) {
                one.stop.store(true, Ordering::Release);
            }
            // In the newer version the end of the request is the word for it, and there is no other.
            if lock(&self.agreed).version.is_some() {
                self.send(&line, &message, &AtomicBool::new(false));
            }
            return;
        }
        if message.asks.is_empty() {
            return self.send(&line, &message, &AtomicBool::new(false));
        }
        let stop = Arc::new(AtomicBool::new(false));
        {
            let mut waiting = lock(&self.waiting);
            if waiting.len() >= MOST_AT_ONCE {
                drop(waiting);
                return self.fail(&message.asks, "too many requests at once");
            }
            waiting.push(Waiting { asks: message.asks.clone(), stop: stop.clone() });
        }
        threads.spawn(move || {
            self.send(&line, &message, &stop);
            lock(&self.waiting).retain(|one| !Arc::ptr_eq(&one.stop, &stop));
        });
    }

    fn send(&self, line: &[u8], message: &Message, cancelled: &AtomicBool) {
        let agreed = lock(&self.agreed).clone();
        let is_new = message.version.is_some();
        let mut headers = vec![
            ("Content-Type", "application/json"),
            ("Accept", "application/json, text/event-stream"),
        ];
        let version =
            message.version.as_ref().or(agreed.version.as_ref()).filter(|_| !message.opens);
        headers.extend(version.map(|version| ("MCP-Protocol-Version", &**version)));
        let session = agreed.session.as_ref().filter(|_| !is_new && !message.opens);
        headers.extend(session.map(|session| ("Mcp-Session-Id", &**session)));
        headers.extend(message.headers.iter().map(|(name, value)| (*name, &**value)));

        let ended = || {
            cancelled.load(Ordering::Acquire)
                || self.over.load(Ordering::Acquire)
                || self.asked.halt.why.get().is_some()
        };
        let mut left = message.asks.clone();
        let (mut events, mut body) = (Events::default(), Wiped(vec![]));
        let mut too_long = false;
        let waits = if left.is_empty() { FOR_A_WORD } else { FOR_AN_ANSWER };
        let mut take = |head: &Head, piece: &[u8]| {
            if !is_stream(head) {
                too_long = body.0.len() + piece.len() > web::MOST;
                if !too_long {
                    body.0.extend_from_slice(piece);
                }
                return !too_long;
            }
            // For a word there is nothing to be answered.
            if left.is_empty() {
                return false;
            }
            self.begins(message, head);
            let Some(whole) = events.put(piece) else {
                too_long = true;
                return false;
            };
            for one in whole {
                if ended() || !self.give_on(one, message, &mut left) {
                    return false;
                }
            }
            !left.is_empty()
        };
        let reply = self.ask(Verb::Post, &headers, line, waits, &ended, &mut take);
        if ended() {
            return;
        }
        let reply = match reply {
            Ok(reply) => reply,
            Err(why) => return self.fail_or_note(&left, &why),
        };
        let Some(head) = &reply.head else {
            return self.fail_or_note(&left, no_answer(reply.end));
        };
        if session.is_some() && head.status == 404 {
            self.lost.store(true, Ordering::Release);
            return self.fail_or_note(
                &left,
                "the server does not know this session any more; start it again: /mcp, Reconnect",
            );
        }
        if !(200..300).contains(&head.status) {
            return self.refused(head, &body.0, &left);
        }
        if left.is_empty() {
            return;
        }
        self.begins(message, head);
        if !is_stream(head) && reply.end == End::Whole {
            self.give_on(std::mem::take(&mut body.0), message, &mut left);
        }
        if !left.is_empty() {
            let why = match reply.end {
                _ if too_long => "the answer is longer than 32 MB, so it was left",
                End::Whole | End::Enough => "the server has ended its answer without a result",
                end => no_answer(end),
            };
            self.fail(&left, why);
        }
    }

    /// The address to which the key may go now. On this computer another program can take the place of his server at
    /// any time, so it is looked at before each request; `localhost` becomes the address that was looked at.
    fn may_go(&self) -> Result<Address, String> {
        let Some(port) = self.address.port_here() else { return Ok(self.address.clone()) };
        if let Some(why) = self.shut.get() {
            return Err(why.clone());
        }
        let name = |file: &Path| readable(&file.file_name().unwrap_or_default().to_string_lossy());
        let small = |path: &Path| path.to_string_lossy().to_lowercase();
        let why = match here::owner(&self.address) {
            Err(NoOwner::Nobody) => {
                return Err(format!(
                    "nothing listens on port {port} of this computer; nothing was sent"
                ));
            }
            Err(NoOwner::Several(names)) => NotThere::Several(readable(&names)),
            Err(NoOwner::Unknown) => NotThere::Unknown,
            Ok(one) => match &one.who {
                Who::Program(process, file) if self.inner.is_of_a_session(process) => {
                    NotThere::OfASession(name(file))
                }
                who if self.to.listener.as_deref().map(small) == Some(small(&who.kept())) => {
                    return Ok(self.address.at(one.at));
                }
                Who::Program(_, file) => NotThere::Another(name(file)),
                Who::Service(name) => NotThere::Another(readable(name)),
            },
        };
        if !self.told.swap(true, Ordering::AcqRel) {
            let session = &self.asked.session;
            let own = self.inner.name(self.asked);
            let words = question::key_kept_back(&self.to.server.name, &own, port, &why);
            self.inner.window.tell(News::Refused { session: session.id.clone(), words });
        }
        let is_another = why != NotThere::Unknown;
        let why = match why {
            NotThere::Several(names) => format!("several programs listen there ({names})"),
            NotThere::OfASession(name) => {
                format!("{name}, which listens there, was started by a session")
            }
            NotThere::Another(name) => {
                format!("another program listens there now ({name}) than the one that the user saw")
            }
            NotThere::Unknown => "Windows does not say which program listens there".into(),
        };
        let after = if is_another { "; nothing goes there until a new start" } else { "" };
        let why = format!(
            "the key was not sent to port {port} of this computer: {why}{after}; talk to the user"
        );
        if is_another {
            _ = self.shut.set(why.clone());
        }
        Err(why)
    }

    fn ask(
        &self,
        verb: Verb,
        headers: &[(&str, &str)],
        body: &[u8],
        waits: Waits,
        stop: &dyn Fn() -> bool,
        take: &mut dyn FnMut(&Head, &[u8]) -> bool,
    ) -> Result<Reply, String> {
        let address = self.may_go()?;
        let own = self.to.key;
        let key = Secret { header: &own.into, bearer: own.bearer, value: self.value.expose() };
        let name = desk_words::NAME;
        let ask = Ask { name, verb, headers, key: Some(key), body, line: "Mcp-Session-Id" };
        Ok(ask_address(&address, &ask, waits, stop, take))
    }

    /// The number of the session comes with the first answer, before its body.
    fn begins(&self, message: &Message, head: &Head) {
        if message.opens {
            lock(&self.agreed).session = web::session(head.line.as_deref());
        }
    }

    /// One message of the server. False when nobody takes it.
    fn give_on(&self, said: Vec<u8>, to: &Message, left: &mut Vec<Value>) -> bool {
        // Of what is no message nothing is said here: whoever waits is told at the end.
        let Some(line) = web::as_line(said).map(Wiped) else { return true };
        let (answers, version) = web::answers(&line.0);
        if to.opens && version.is_some() {
            lock(&self.agreed).version = version;
        }
        left.retain(|id| !answers.contains(id));
        self.give_line(&line.0)
    }

    fn give_line(&self, line: &[u8]) -> bool {
        let (mut cleaner, mut out) = (Cleaner::new(self.forms.clone()), vec![]);
        cleaner.put(line, &mut out);
        cleaner.finish(&mut out);
        out.push(b'\n');
        self.inner.give(self.asked, Kind::Output, &out)
    }

    fn refused(&self, head: &Head, body: &[u8], left: &[Value]) {
        let own: Vec<_> = left.iter().filter_map(|id| web::its_error(id, body)).collect();
        if !left.is_empty() && own.len() == left.len() {
            own.iter().for_each(|line| _ = self.give_line(line));
            return;
        }
        let status = head.status;
        let clean = |text: &str| {
            let text: String = self.forms.clean(text).chars().take(SHOWN).collect();
            readable(&text)
        };
        let mut why = match (status, &head.leads_to) {
            (_, Some(to)) => format!(
                "the address leads to another one ({}), and the key does not go there; the user can write that one in the list of the MCP servers",
                clean(to)
            ),
            (401 | 403, _) => {
                format!("the address did not take the key (HTTP {status}); talk to the user")
            }
            _ => format!("the address answered with HTTP {status}"),
        };
        let words = String::from_utf8_lossy(body);
        let is_page = words.trim_start().starts_with('<');
        if !words.trim().is_empty() && !is_page && head.leads_to.is_none() {
            why += &format!("; it says: {}", clean(&words));
        }
        self.fail_or_note(left, &why);
    }

    fn fail_or_note(&self, asks: &[Value], why: &str) {
        if asks.is_empty() {
            self.note(why);
        }
        self.fail(asks, why);
    }

    fn fail(&self, asks: &[Value], why: &str) {
        for id in asks {
            self.give_line(&web::failed(id, why));
        }
    }

    /// For the record that the client keeps of its servers.
    fn note(&self, why: &str) {
        self.inner.give(self.asked, Kind::Note, self.forms.clean(why).as_bytes());
    }

    /// Asked for by the older version: the server can forget the session. Whether it does is no matter here.
    fn says_that_it_ends(&self) {
        let agreed = lock(&self.agreed).clone();
        let Some(session) = agreed.session else { return };
        let mut headers = vec![("Mcp-Session-Id", &*session)];
        headers.extend(agreed.version.as_deref().map(|version| ("MCP-Protocol-Version", version)));
        // Where the key may not go any more, nothing is said.
        let _ = self.ask(Verb::Delete, &headers, b"", FOR_THE_LAST, &|| false, &mut |_, _| false);
    }
}

fn is_stream(head: &Head) -> bool {
    let kind = head.kind.as_deref().unwrap_or_default().trim_start().to_ascii_lowercase();
    (200..300).contains(&head.status) && kind.starts_with("text/event-stream")
}

fn no_answer(end: End) -> &'static str {
    match end {
        End::NotSent => "the address cannot be reached; nothing was sent",
        End::Late => "the address did not answer in time; it may have done what was asked",
        _ => {
            "the connection with the address broke, or Windows does not trust its certificate; it may have done what was asked"
        }
    }
}
