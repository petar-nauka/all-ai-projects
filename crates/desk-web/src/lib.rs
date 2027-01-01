//! One request through WinHTTP, the part of Windows for it: the certificates and the proxy are those
//! of Windows. The answer is given on in pieces as it comes, and all can be broken off at any moment.
//! It is led nowhere, logs in nowhere, keeps no cookie and asks nothing a second time.
#![cfg(windows)]

mod address;

pub use address::{Address, Ask, Head, Reply, Secret, Verb, Waits, ask_address};

use std::cell::UnsafeCell;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::GetLastError;
use windows_sys::Win32::Networking::WinHttp::{
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ACCESS_TYPE_NO_PROXY, WINHTTP_ADDREQ_FLAG_ADD,
    WINHTTP_ASYNC_RESULT, WINHTTP_CALLBACK_STATUS_DATA_AVAILABLE,
    WINHTTP_CALLBACK_STATUS_HANDLE_CLOSING, WINHTTP_CALLBACK_STATUS_HEADERS_AVAILABLE,
    WINHTTP_CALLBACK_STATUS_READ_COMPLETE, WINHTTP_CALLBACK_STATUS_REQUEST_ERROR,
    WINHTTP_CALLBACK_STATUS_SENDREQUEST_COMPLETE, WINHTTP_DISABLE_AUTHENTICATION,
    WINHTTP_DISABLE_COOKIES, WINHTTP_DISABLE_KEEP_ALIVE, WINHTTP_DISABLE_REDIRECTS,
    WINHTTP_FLAG_ASYNC, WINHTTP_FLAG_SECURE, WINHTTP_OPTION_CONTEXT_VALUE,
    WINHTTP_OPTION_DISABLE_FEATURE, WINHTTP_OPTION_RECEIVE_RESPONSE_TIMEOUT,
    WINHTTP_QUERY_CONTENT_LENGTH, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_LOCATION,
    WINHTTP_QUERY_STATUS_CODE, WinHttpAddRequestHeaders, WinHttpCloseHandle, WinHttpConnect,
    WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable, WinHttpQueryHeaders,
    WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption,
    WinHttpSetStatusCallback, WinHttpSetTimeouts,
};

/// How often it is looked whether nobody wants the answer any more.
const TICK: Duration = Duration::from_millis(100);
const PIECE: usize = 16 * 1024;
/// What is heard of WinHTTP: the words that `hear` knows, each a sign of its own.
const WORDS: u32 = WINHTTP_CALLBACK_STATUS_HANDLE_CLOSING
    | WINHTTP_CALLBACK_STATUS_SENDREQUEST_COMPLETE
    | WINHTTP_CALLBACK_STATUS_HEADERS_AVAILABLE
    | WINHTTP_CALLBACK_STATUS_DATA_AVAILABLE
    | WINHTTP_CALLBACK_STATUS_READ_COMPLETE
    | WINHTTP_CALLBACK_STATUS_REQUEST_ERROR;
/// With these two nothing has left the computer: the name was not found, or nobody took the call.
const NAME_NOT_RESOLVED: u32 = 12007;
const CANNOT_CONNECT: u32 = 12029;

/// Who is asked. A name on the web can only stand in the source, never in a file or a setting. What the user has
/// written himself has a door of its own, [`ask_address`], and never becomes one of these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Server {
    /// By `https` alone, with a certificate that Windows trusts.
    Web(&'static str),
    /// One of ours on this computer, for the tests and the trials: 127.0.0.1 and this port, never
    /// through a proxy.
    Here(u16),
}

impl Server {
    fn host(self) -> &'static str {
        match self {
            Self::Web(host) => host,
            Self::Here(_) => "127.0.0.1",
        }
    }

    fn port(self) -> u16 {
        match self {
            Self::Web(_) => 443,
            Self::Here(port) => port,
        }
    }

    /// What an address of this server begins with.
    pub fn start(self) -> String {
        match self {
            Self::Web(host) => format!("https://{host}"),
            Self::Here(port) => format!("http://127.0.0.1:{port}"),
        }
    }
}

/// What is asked.
#[derive(Clone, Copy)]
pub struct Request<'a> {
    /// The name of the program that asks, for `User-Agent`.
    pub name: &'a str,
    /// With the slash that it begins with.
    pub path: &'a str,
    pub headers: &'a [(&'a str, &'a str)],
    /// Goes as `Authorization: Bearer …`, without the spaces and new lines around it. What is made of it
    /// here is wiped.
    pub key: Option<&'a str>,
    /// With a body it is a `POST`, without one a `GET`.
    pub body: Option<&'a [u8]>,
}

/// How long it is waited.
#[derive(Debug, Clone, Copy)]
pub struct Patience {
    /// For each step: the name of the server, the connection, the sending, each piece of the answer.
    pub step: Duration,
    /// For all of it.
    pub all: Duration,
}

/// How it ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// The server said that this is all, or closed.
    Whole,
    /// The one who takes the pieces wants no more.
    Enough,
    /// Nobody wants the answer any more.
    Stopped,
    /// The time was over.
    Late,
    /// The connection broke, or its certificate is not trusted. The server may have heard the request.
    Broken,
    /// Nothing has left the computer.
    NotSent,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Answer {
    /// `None` when it did not come to an answer.
    pub status: Option<u32>,
    /// Where it wants to lead. Nobody goes there.
    pub location: Option<String>,
    pub end: End,
}

/// Where to, for both doors.
struct To<'a> {
    host: &'a str,
    port: u16,
    /// By `https`, else in the open: only to this computer.
    secure: bool,
    /// Never through a proxy.
    here: bool,
}

/// What goes there, for both doors.
struct Goes<'a> {
    name: &'a str,
    path: &'a str,
    verb: &'a str,
    headers: &'a [(&'a str, &'a str)],
    /// What stands before the key in its line, and the key.
    key: Option<(String, &'a str)>,
    body: &'a [u8],
    /// How long the name and the connection may take, each.
    begin: Duration,
}

/// Asks once and waits. Never call it on the thread of a window. `stop` is asked ten times a second;
/// `take` gets the status and each piece, and says whether it wants more.
pub fn ask(
    server: Server,
    request: &Request,
    patience: Patience,
    stop: &dyn Fn() -> bool,
    take: &mut dyn FnMut(u32, &[u8]) -> bool,
) -> Answer {
    let mut answer = Answer { status: None, location: None, end: End::NotSent };
    let to = To {
        host: server.host(),
        port: server.port(),
        secure: matches!(server, Server::Web(_)),
        here: matches!(server, Server::Here(_)),
    };
    let goes = Goes {
        name: request.name,
        path: request.path,
        verb: if request.body.is_some() { "POST" } else { "GET" },
        headers: request.headers,
        key: request.key.map(|key| ("Authorization: Bearer ".into(), key)),
        body: request.body.unwrap_or_default(),
        begin: patience.step,
    };
    if let Some(open) = Open::new(&to, &goes, patience) {
        let mut head = |open: &Open, status: u32| {
            answer.status = Some(status);
            if (300..400).contains(&status) {
                answer.location = open.text(WINHTTP_QUERY_LOCATION, None);
            }
        };
        let end = open.carry(stop, &mut head, take).unwrap_or_else(|end| end);
        answer.end = end;
    }
    answer
}

/// What WinHTTP says from a thread of its own.
enum Heard {
    Sent,
    Head,
    There(u32),
    Read(u32),
    Failed(u32),
}

/// What both sides use. WinHTTP has a share of it until its last word about the request, so all that
/// it reads and writes is there also after nobody waits any more.
struct Shared {
    heard: Mutex<Option<Heard>>,
    changed: Condvar,
    body: Vec<u8>,
    piece: UnsafeCell<[u8; PIECE]>,
}

// SAFETY: `piece` alone is not safe to share by itself. It is written by WinHTTP between a call to read
// and the word that it was read, and looked at here only after that word and before the next call.
unsafe impl Sync for Shared {}

/// One of WinHTTP, closed when it is let go.
struct Handle(*mut c_void);

impl Handle {
    fn new(given: *mut c_void) -> Option<Self> {
        (!given.is_null()).then_some(Self(given))
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: only `new` makes one, from a handle that WinHTTP gave and that nobody else has; it
        // is closed here and nowhere else. What still goes on with it ends by that.
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// SAFETY: WinHTTP calls it, with the context that `Open::new` gave: nothing, or a share of `Shared`
/// that is given back at the last word about the handle, and only there.
unsafe extern "system" fn hear(
    _: *mut c_void,
    context: usize,
    status: u32,
    about: *mut c_void,
    length: u32,
) {
    let shared = context as *const Shared;
    if shared.is_null() {
        return;
    }
    let heard = match status {
        WINHTTP_CALLBACK_STATUS_HANDLE_CLOSING => {
            // SAFETY: the last word about this handle; the share is that of `Arc::into_raw`.
            drop(unsafe { Arc::from_raw(shared) });
            return;
        }
        WINHTTP_CALLBACK_STATUS_SENDREQUEST_COMPLETE => Heard::Sent,
        WINHTTP_CALLBACK_STATUS_HEADERS_AVAILABLE => Heard::Head,
        // SAFETY: with this word there is a number of four bytes.
        WINHTTP_CALLBACK_STATUS_DATA_AVAILABLE => Heard::There(unsafe { *about.cast::<u32>() }),
        WINHTTP_CALLBACK_STATUS_READ_COMPLETE => Heard::Read(length),
        // SAFETY: with this word there is this structure.
        WINHTTP_CALLBACK_STATUS_REQUEST_ERROR => {
            Heard::Failed(unsafe { (*about.cast::<WINHTTP_ASYNC_RESULT>()).dwError })
        }
        _ => return,
    };
    // SAFETY: the share of WinHTTP is given back only above.
    let shared = unsafe { &*shared };
    *shared.heard.lock().unwrap_or_else(PoisonError::into_inner) = Some(heard);
    shared.changed.notify_all();
}

/// A request that is ready to go. The names are closed in this order: the request, the connection,
/// the session.
struct Open {
    request: Handle,
    _there: Handle,
    _session: Handle,
    shared: Arc<Shared>,
    step: Duration,
    until: Instant,
}

impl Open {
    fn new(to: &To, asked: &Goes, patience: Patience) -> Option<Self> {
        let until = Instant::now() + patience.all;
        // Nothing here can end a line and begin another.
        let plain = |text: &str| text.bytes().all(|b| (0x20..0x7f).contains(&b));
        let headers = asked.headers.iter();
        // One that was pasted can end with a new line.
        let key = asked.key.as_ref().map(|(before, key)| (before.as_str(), key.trim()));
        let both = key.iter().flat_map(|(before, key)| [*before, *key]);
        let mut texts = headers.flat_map(|(name, value)| [*name, *value]).chain(both);
        let path = asked.path.starts_with('/') && asked.path.bytes().all(|b| b.is_ascii_graphic());
        if !path || !plain(asked.name) || !texts.all(plain) {
            return None;
        }
        let (name, host, path) = (wide(asked.name), wide(to.host), wide(asked.path));
        let verb = wide(asked.verb);
        let secure = if to.secure { WINHTTP_FLAG_SECURE } else { 0 };
        let way = if to.here {
            WINHTTP_ACCESS_TYPE_NO_PROXY
        } else {
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY
        };
        let in_ms = |time: Duration| i32::try_from(time.as_millis()).unwrap_or(i32::MAX);
        let (begin, ms) = (in_ms(asked.begin), in_ms(patience.step));

        // SAFETY: the name ends with a zero and lives through the call; the two that are null may be.
        let session =
            unsafe { WinHttpOpen(name.as_ptr(), way, null(), null(), WINHTTP_FLAG_ASYNC) };
        let session = Handle::new(session)?;
        // SAFETY: the session is open. The function is there as long as the program, and what is made
        // of this session has it too.
        unsafe { WinHttpSetStatusCallback(session.0, Some(hear), WORDS, 0) };
        // SAFETY: the session is open, the rest are numbers.
        let good = unsafe { WinHttpSetTimeouts(session.0, begin, begin, ms, ms) };
        (good != 0).then_some(())?;
        // SAFETY: the session is open, the host ends with a zero and lives through the call.
        let there = unsafe { WinHttpConnect(session.0, host.as_ptr(), to.port, 0) };
        let there = Handle::new(there)?;
        // SAFETY: the connection is open, both texts end with a zero and live through the call, and
        // those that are null may be.
        let request = Handle::new(unsafe {
            let (verb, path) = (verb.as_ptr(), path.as_ptr());
            WinHttpOpenRequest(there.0, verb, path, null(), null(), null(), secure)
        })?;
        // The last: else Windows keeps the connection and takes it for the next request, also over a
        // new session. When the server has let go of it, that request breaks or waits out its time.
        let off = WINHTTP_DISABLE_COOKIES
            | WINHTTP_DISABLE_REDIRECTS
            | WINHTTP_DISABLE_AUTHENTICATION
            | WINHTTP_DISABLE_KEEP_ALIVE;
        set(&request, WINHTTP_OPTION_DISABLE_FEATURE, &off)?;
        set(&request, WINHTTP_OPTION_RECEIVE_RESPONSE_TIMEOUT, &ms.unsigned_abs())?;
        for (name, value) in asked.headers {
            add(&request, &mut wide(&format!("{name}: {value}\r\n")))?;
        }
        if let Some((before, key)) = key {
            // In one piece: a text that grows leaves its earlier pieces in memory.
            let mut line = Vec::with_capacity(before.len() + key.len() + 3);
            line.extend(before.encode_utf16().chain(key.encode_utf16()));
            line.extend([13, 10, 0]);
            let added = add(&request, &mut line);
            wipe(&mut line);
            added?;
        }
        let shared = Arc::new(Shared {
            heard: Mutex::new(None),
            changed: Condvar::new(),
            body: asked.body.to_vec(),
            piece: UnsafeCell::new([0; PIECE]),
        });
        let own = Arc::into_raw(shared.clone());
        if set(&request, WINHTTP_OPTION_CONTEXT_VALUE, &(own as usize)).is_none() {
            // SAFETY: WinHTTP did not take the share, so nobody else gives it back.
            drop(unsafe { Arc::from_raw(own) });
            return None;
        }
        Some(Self { request, _there: there, _session: session, shared, step: patience.step, until })
    }

    fn carry(
        &self,
        stop: &dyn Fn() -> bool,
        head: &mut dyn FnMut(&Self, u32),
        take: &mut dyn FnMut(u32, &[u8]) -> bool,
    ) -> Result<End, End> {
        let request = self.request.0;
        let body = &self.shared.body;
        let (at, length) = match u32::try_from(body.len()) {
            Ok(0) => (null(), 0),
            Ok(length) => (body.as_ptr().cast::<c_void>(), length),
            Err(_) => return Err(End::NotSent),
        };
        if stop() {
            return Err(End::Stopped);
        }
        let context = Arc::as_ptr(&self.shared) as usize;
        // SAFETY: the request is open. The body lives in what is shared until the last word about the
        // request; the context is the share that was given with the option.
        let sent = self.wait(stop, || unsafe {
            WinHttpSendRequest(request, null(), 0, at, length, length, context)
        });
        match sent {
            Ok(Heard::Sent) => {}
            Ok(Heard::Failed(NAME_NOT_RESOLVED | CANNOT_CONNECT)) => return Err(End::NotSent),
            Ok(_) => return Err(End::Broken),
            Err(end) => return Err(end),
        }
        // SAFETY: the request was sent; the second has to be null.
        let came = self.wait(stop, || unsafe { WinHttpReceiveResponse(request, null_mut()) })?;
        if !matches!(came, Heard::Head) {
            return Err(End::Broken);
        }
        let status = self.number(WINHTTP_QUERY_STATUS_CODE).ok_or(End::Broken)?;
        head(self, status);
        // When the other side goes in the middle, Windows says the same as at the end.
        let long = self.number(WINHTTP_QUERY_CONTENT_LENGTH);
        let mut got = 0_u64;
        let over = |got: u64| {
            if long.is_none_or(|long| got >= u64::from(long)) { End::Whole } else { End::Broken }
        };
        loop {
            // Asked first, because a read may wait until the whole piece is full.
            // SAFETY: the answer has come; the number comes with the word, so the second is null.
            let there =
                self.wait(stop, || unsafe { WinHttpQueryDataAvailable(request, null_mut()) })?;
            let most = match there {
                Heard::There(0) => return Ok(over(got)),
                Heard::There(there) => there.min(PIECE as u32),
                _ => return Err(End::Broken),
            };
            let to = self.shared.piece.get();
            // SAFETY: the piece has room for `most` bytes and lives in what is shared until the last
            // word about the request; nobody looks at it before the word that it was read.
            let read = self
                .wait(stop, || unsafe { WinHttpReadData(request, to.cast(), most, null_mut()) })?;
            let read = match read {
                Heard::Read(0) => return Ok(over(got)),
                Heard::Read(read) => read as usize,
                _ => return Err(End::Broken),
            };
            // SAFETY: the read is over, and the next begins after this look.
            let piece = unsafe { &*to };
            got += read as u64;
            if !take(status, piece.get(..read).ok_or(End::Broken)?) {
                return Ok(End::Enough);
            }
        }
    }

    /// Begins one thing and waits for the word about it. What came before is forgotten first, because
    /// the word can come before `begin` is back.
    fn wait(&self, stop: &dyn Fn() -> bool, begin: impl FnOnce() -> i32) -> Result<Heard, End> {
        let lock = || self.shared.heard.lock().unwrap_or_else(PoisonError::into_inner);
        *lock() = None;
        if begin() == 0 {
            // SAFETY: only reads the number of the last error of this thread.
            return Ok(Heard::Failed(unsafe { GetLastError() }));
        }
        let until = self.until.min(Instant::now() + self.step);
        let mut heard = lock();
        loop {
            if let Some(heard) = heard.take() {
                return Ok(heard);
            }
            if stop() {
                return Err(End::Stopped);
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(End::Late);
            }
            let waited = self.shared.changed.wait_timeout(heard, left.min(TICK));
            heard = waited.unwrap_or_else(PoisonError::into_inner).0;
        }
    }

    /// A number that the answer says before its body; `None` when it does not say it.
    fn number(&self, what: u32) -> Option<u32> {
        let (mut number, mut size) = (0_u32, size_of::<u32>() as u32);
        let what = what | WINHTTP_QUERY_FLAG_NUMBER;
        // SAFETY: the answer has come; it is asked for as a number, and there are four bytes for it,
        // as the size says. The two that are null may be.
        let good = unsafe {
            let to = (&raw mut number).cast();
            WinHttpQueryHeaders(self.request.0, what, null(), to, &raw mut size, null_mut())
        };
        (good != 0).then_some(number)
    }

    /// A line that the answer says before its body. `name`: with `WINHTTP_QUERY_CUSTOM`.
    fn text(&self, what: u32, name: Option<&str>) -> Option<String> {
        let mut to = [0_u16; 2048];
        let name = name.map(wide);
        let name = name.as_ref().map_or(null(), |name| name.as_ptr());
        let mut size = size_of_val(&to) as u32;
        // SAFETY: the answer has come, and there is as much room for the text as the size says, in
        // bytes. One that is longer is an error and is not written. The name is null or ends with a zero
        // and lives through the call.
        let good = unsafe {
            let place = to.as_mut_ptr().cast();
            WinHttpQueryHeaders(self.request.0, what, name, place, &raw mut size, null_mut())
        };
        // The size is now that of the text, without the zero at its end.
        let text = to.get(..size as usize / 2)?;
        if good == 0 { None } else { String::from_utf16(text).ok() }
    }
}

fn set<T: Copy>(request: &Handle, option: u32, value: &T) -> Option<()> {
    let size = size_of::<T>() as u32;
    // SAFETY: the request is open; each option here takes one number of this size, which lives through
    // the call.
    let good = unsafe { WinHttpSetOption(request.0, option, (&raw const *value).cast(), size) };
    (good != 0).then_some(())
}

/// One line of a header, with a zero at its end. WinHTTP makes a copy of its own.
fn add(request: &Handle, line: &mut [u16]) -> Option<()> {
    // SAFETY: the request is open and was not sent; the line ends with a zero, which the length of all
    // ones says, and lives through the call.
    let good = unsafe {
        WinHttpAddRequestHeaders(request.0, line.as_ptr(), u32::MAX, WINHTTP_ADDREQ_FLAG_ADD)
    };
    (good != 0).then_some(())
}

fn wipe(place: &mut [u16]) {
    for one in place {
        // SAFETY: the reference is valid for a write, which the compiler does not leave out.
        unsafe { std::ptr::write_volatile(one, 0) };
    }
}
