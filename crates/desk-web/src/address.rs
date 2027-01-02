//! The door for an address that the user has written himself. Beside the names in the source and not in place of
//! them: nothing here can be made into a [`Server`](crate::Server).

use crate::{End, Goes, Open, Patience, To};
use std::net::IpAddr;
use std::time::Duration;
use windows_sys::Win32::Networking::WinHttp::{
    WINHTTP_QUERY_CONTENT_TYPE, WINHTTP_QUERY_CUSTOM, WINHTTP_QUERY_LOCATION,
};

/// By `https` to any name, with a certificate that Windows trusts. By `http` only to this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    host: String,
    port: u16,
    secure: bool,
    here: bool,
    /// In place of the host, for the connection alone: [`Address::at`].
    goes_to: Option<String>,
    /// With what stands after `?`.
    path: String,
}

impl Address {
    /// `None`: not an address, or one to another computer without `https`, or with a name and a password in it.
    pub fn of(text: &str) -> Option<Self> {
        let (scheme, rest) = text.split_once("://")?;
        if !rest.bytes().all(|b| b.is_ascii_graphic() && !matches!(b, b'#' | b'\\')) {
            return None;
        }
        let secure = match scheme {
            "https" => true,
            "http" => false,
            _ => return None,
        };
        let (place, path) = rest.split_at(rest.find(['/', '?']).unwrap_or(rest.len()));
        // An address of the sixth version stands in brackets, and WinHTTP wants them too.
        let end = if place.starts_with('[') { place.find(']')? + 1 } else { 0 };
        let (host, port) = match place[end..].split_once(':') {
            Some((name, port)) => (&place[..end + name.len()], port.parse().ok()?),
            None => (place, if secure { 443 } else { 80 }),
        };
        let letter = |b: u8| b.is_ascii_alphanumeric() || b"-._[]:".contains(&b);
        let here = host.eq_ignore_ascii_case("localhost") || ["127.0.0.1", "[::1]"].contains(&host);
        if host.is_empty() || port == 0 || !host.bytes().all(letter) || !(secure || here) {
            return None;
        }
        let path = if path.starts_with('/') { path.into() } else { format!("/{path}") };
        Some(Self { host: host.into(), port, secure, here, goes_to: None, path })
    }

    /// A page under this one: `/models` under `https://api.example.com/v1`. `None` when something stands after a
    /// `?` in this one, or `path` is no plain path.
    pub fn under(&self, path: &str) -> Option<Self> {
        let good = path.starts_with('/')
            && path.bytes().all(|b| b.is_ascii_graphic() && !matches!(b, b'#' | b'\\' | b'?'));
        if !good || self.path.contains('?') {
            return None;
        }
        let path = format!("{}{path}", self.path.trim_end_matches('/'));
        Some(Self { path, ..self.clone() })
    }

    /// Its port, when it is on this computer.
    pub fn port_here(&self) -> Option<u16> {
        self.here.then_some(self.port)
    }

    /// Whether a request to it can come to who listens on this address of this computer. One on `::` may take calls
    /// of the fourth version too, so it always counts.
    pub fn reaches(&self, listener: IpAddr) -> bool {
        let any = self.host.eq_ignore_ascii_case("localhost");
        let own: Option<IpAddr> = self.host.trim_matches(['[', ']']).parse().ok();
        match listener {
            _ if !self.here => false,
            IpAddr::V6(listener) if listener.is_unspecified() => true,
            IpAddr::V4(listener) if listener.is_unspecified() => {
                any || own.is_some_and(|own| own.is_ipv4())
            }
            _ => listener.is_loopback() && (any && is_first(listener) || own == Some(listener)),
        }
    }

    /// `localhost` can be either of two addresses, and Windows chooses. So it goes to this one, under the same name.
    /// By `https` nothing changes: there the certificate is for the name.
    pub fn at(&self, place: IpAddr) -> Self {
        let mut one = self.clone();
        if self.host.eq_ignore_ascii_case("localhost") && !self.secure && place.is_loopback() {
            one.goes_to = Some(match place {
                IpAddr::V4(place) => place.to_string(),
                IpAddr::V6(place) => format!("[{place}]"),
            });
        }
        one
    }
}

/// `127.0.0.1` and `::1`. The other loopback addresses have no name.
fn is_first(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(own) => own == std::net::Ipv4Addr::LOCALHOST,
        IpAddr::V6(own) => own == std::net::Ipv6Addr::LOCALHOST,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verb {
    /// Without a body.
    Get,
    Post,
    Delete,
}

/// A key and the line in which it goes. Not `Debug` on purpose. What is made of it here is wiped.
#[derive(Clone, Copy)]
pub struct Secret<'a> {
    pub header: &'a str,
    /// `Bearer ` stands before it.
    pub bearer: bool,
    pub value: &'a str,
}

/// What is asked.
#[derive(Clone, Copy)]
pub struct Ask<'a> {
    /// The name of the program that asks, for `User-Agent`.
    pub name: &'a str,
    pub verb: Verb,
    pub headers: &'a [(&'a str, &'a str)],
    pub key: Option<Secret<'a>>,
    pub body: &'a [u8],
    /// The name of one line of the answer that is wanted, as [`Head::line`].
    pub line: &'a str,
}

/// How long it is waited.
#[derive(Debug, Clone, Copy)]
pub struct Waits {
    /// For the name and for the connection, each.
    pub begin: Duration,
    /// For the beginning of the answer, and between two pieces of it.
    pub step: Duration,
    /// For all of it.
    pub all: Duration,
}

/// What an answer says before its body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Head {
    pub status: u32,
    /// What the body is.
    pub kind: Option<String>,
    pub line: Option<String>,
    /// Where it wants to lead. Nobody goes there.
    pub leads_to: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Reply {
    /// `None` when it did not come to an answer.
    pub head: Option<Head>,
    pub end: End,
}

/// As [`ask`](crate::ask): once, led nowhere, and never on the thread of a window. The key goes to this address
/// and to no other.
pub fn ask_address(
    address: &Address,
    ask: &Ask,
    waits: Waits,
    stop: &dyn Fn() -> bool,
    take: &mut dyn FnMut(&Head, &[u8]) -> bool,
) -> Reply {
    let host = address.goes_to.as_deref().unwrap_or(&address.host);
    let to = To { host, port: address.port, secure: address.secure, here: address.here };
    let name = format!("{}:{}", address.host, address.port);
    let mut headers = ask.headers.to_vec();
    if address.goes_to.is_some() {
        headers.push(("Host", &name));
    }
    // A header with other signs could be two.
    let plain = |name: &str| {
        !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
    };
    let mut names = ask.headers.iter().map(|(name, _)| *name).chain(ask.key.map(|key| key.header));
    let goes = Goes {
        name: ask.name,
        path: &address.path,
        verb: match ask.verb {
            Verb::Get => "GET",
            Verb::Post => "POST",
            Verb::Delete => "DELETE",
        },
        headers: &headers,
        key: ask.key.map(|key| {
            let before = if key.bearer { "Bearer " } else { "" };
            (format!("{}: {before}", key.header), key.value)
        }),
        body: ask.body,
        begin: waits.begin,
    };
    let patience = Patience { step: waits.step, all: waits.all };
    let open = names.all(plain).then(|| Open::new(&to, &goes, patience)).flatten();
    let Some(open) = open else { return Reply { head: None, end: End::NotSent } };
    let head = std::cell::RefCell::new(None);
    let mut heads = |open: &Open, status: u32| {
        *head.borrow_mut() = Some(Head {
            status,
            kind: open.text(WINHTTP_QUERY_CONTENT_TYPE, None),
            line: open.text(WINHTTP_QUERY_CUSTOM, Some(ask.line)),
            leads_to: (300..400)
                .contains(&status)
                .then(|| open.text(WINHTTP_QUERY_LOCATION, None))
                .flatten(),
        });
    };
    let mut take = |_: u32, piece: &[u8]| head.borrow().as_ref().is_some_and(|h| take(h, piece));
    let end = open.carry(stop, &mut heads, &mut take).unwrap_or_else(|end| end);
    drop(open);
    Reply { head: head.into_inner(), end }
}
