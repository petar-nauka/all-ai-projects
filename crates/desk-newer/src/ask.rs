//! Whom to ask, and what its answer is. The request itself goes by `desk-web`.

use crate::read::Version;
use desk_web::{End, Request};
use std::time::{Duration, Instant};

/// The form of the answer that was read about on 2026-12-31:
/// <https://docs.github.com/en/rest/releases/releases>.
const HEADERS: [(&str, &str); 2] =
    [("Accept", "application/vnd.github+json"), ("X-GitHub-Api-Version", "2026-03-10")];
/// More than this is no answer to the question.
const MOST: usize = 1024 * 1024;
/// The names of the versions of OpenCode for Windows at npm, and nothing else of it: about a hundred bytes,
/// `{"latest":"2.7.0",…}`. The form was read on 2027-01-01.
const OPENCODE: &str = "/-/package/@opencode%2fcli-windows-x64/dist-tags";

/// `account/name`, as GitHub writes them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repository {
    account: String,
    name: String,
}

impl Repository {
    /// Only letters, digits and the three signs that GitHub allows: so it can stand in an address and
    /// in a header as it is.
    pub fn new(given: &str) -> Option<Self> {
        let good = |part: &str| {
            let sign = |b: u8| b.is_ascii_alphanumeric() || b"-_.".contains(&b);
            !part.is_empty() && part.bytes().all(sign) && !part.bytes().all(|b| b == b'.')
        };
        let (account, name) = given.split_once('/')?;
        (good(account) && good(name)).then(|| Self { account: account.into(), name: name.into() })
    }

    /// The page of the latest release, for the browser of the user. Made here and never taken from an
    /// answer: <https://docs.github.com/en/repositories/releasing-projects-on-github/linking-to-releases>.
    pub fn page(&self) -> String {
        format!("https://github.com/{}/{}/releases/latest", self.account, self.name)
    }

    fn path(&self) -> String {
        format!("/repos/{}/{}/releases/latest", self.account, self.name)
    }
}

/// Who is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Server {
    /// By `https` alone, with a certificate that Windows trusts.
    GitHub,
    /// The registry of npm, as `GitHub` is asked.
    Npm,
    /// One of ours on this computer, for the tests and the trials: 127.0.0.1 and this port, never
    /// through a proxy.
    Here(u16),
}

impl Server {
    fn there(self) -> desk_web::Server {
        match self {
            Self::GitHub => desk_web::Server::Web("api.github.com"),
            Self::Npm => desk_web::Server::Web("registry.npmjs.org"),
            Self::Here(port) => desk_web::Server::Here(port),
        }
    }

    /// The path of an address that leads to this same server; nothing for any other.
    fn path_of(self, address: &str) -> Option<&str> {
        let path = address.strip_prefix(&self.there().start())?;
        let plain = path.bytes().all(|b| b.is_ascii_graphic());
        (path.starts_with('/') && plain).then_some(path)
    }
}

/// How long it is waited.
#[derive(Debug, Clone, Copy)]
pub struct Patience {
    /// For each step: the name of the server, the connection, the sending, each piece of the answer.
    pub step: Duration,
    /// For all of it, also when it is led elsewhere.
    pub all: Duration,
}

impl Default for Patience {
    fn default() -> Self {
        Self { step: Duration::from_secs(10), all: Duration::from_secs(30) }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    /// Status 200, and what came with it.
    Whole(Vec<u8>),
    /// Any other status.
    Refused(u32),
    /// Nobody answered, or not to the end, or not with a certificate that Windows trusts.
    Nobody,
    /// Too long, or it leads somewhere else.
    Strange,
}

/// Asks once. Waits for the network: never call it on the thread of a window.
pub fn ask(server: Server, repository: &Repository, patience: Patience) -> Answer {
    let until = Instant::now() + patience.all;
    let mut path = repository.path();
    // GitHub says that any request may be led elsewhere. Once is enough, and only to itself.
    for _ in 0..2 {
        let left = until.saturating_duration_since(Instant::now());
        let patience = desk_web::Patience { step: patience.step, all: left };
        match once(server, &path, &repository.name, patience) {
            Some(Got::Led(address)) => match server.path_of(&address) {
                Some(other) => path = other.to_owned(),
                None => return Answer::Strange,
            },
            Some(Got::Answer(answer)) => return answer,
            None => return Answer::Nobody,
        }
    }
    Answer::Strange
}

/// The newest version of OpenCode, as npm says it. Asks once, and goes nowhere else. Nothing when it did not say
/// one that is surely a number: then there is nothing to tell. Waits for the network, as [`ask`].
pub fn ask_opencode(server: Server, patience: Patience) -> Option<Version> {
    let headers = [("Accept", "application/json")];
    // The name says nothing of the user, and not which program this is.
    let request = Request {
        name: "desktop-client",
        path: OPENCODE,
        headers: &headers,
        key: None,
        body: None,
    };
    let patience = desk_web::Patience { step: patience.step, all: patience.all };
    let mut all = Vec::new();
    let came =
        desk_web::ask(server.there(), &request, patience, &|| false, &mut |status, piece| {
            all.extend_from_slice(piece);
            status == 200 && all.len() <= MOST
        });
    if came.status != Some(200) || came.end != End::Whole {
        return None;
    }
    let said: serde_json::Value = serde_json::from_slice(&all).ok()?;
    Version::new(said["latest"].as_str()?)
}

enum Got {
    Answer(Answer),
    Led(String),
}

/// `None` is that nobody answered.
fn once(server: Server, path: &str, name: &str, patience: desk_web::Patience) -> Option<Got> {
    let request = Request { name, path, headers: &HEADERS, key: None, body: None };
    let mut all = Vec::new();
    let came =
        desk_web::ask(server.there(), &request, patience, &|| false, &mut |status, piece| {
            // Of any other answer the status is enough.
            if status == 200 {
                all.extend_from_slice(piece);
            }
            status == 200 && all.len() <= MOST
        });
    Some(match (came.status?, came.end) {
        (200, End::Whole) => Got::Answer(Answer::Whole(all)),
        (200, End::Enough) => Got::Answer(Answer::Strange),
        (200, _) => return None,
        (301 | 302 | 307 | 308, _) => match came.location {
            Some(address) => Got::Led(address),
            None => Got::Answer(Answer::Strange),
        },
        // A proxy that wants to know who asks: nobody is told that, and GitHub was not reached.
        (407, _) => return None,
        (other, _) => Got::Answer(Answer::Refused(other)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repository() -> Repository {
        Repository::new("some-account/Some.Program_2").unwrap()
    }

    /// The only place where it is seen without a request that GitHub is asked, how, and for what.
    #[test]
    fn github_is_asked_by_https_at_one_address() {
        let server = Server::GitHub;
        assert_eq!(
            server.there().start() + &repository().path(),
            "https://api.github.com/repos/some-account/Some.Program_2/releases/latest"
        );
        assert_eq!(
            repository().page(),
            "https://github.com/some-account/Some.Program_2/releases/latest"
        );
    }

    #[test]
    fn npm_is_asked_by_https_at_one_address() {
        assert_eq!(
            Server::Npm.there().start() + OPENCODE,
            "https://registry.npmjs.org/-/package/@opencode%2fcli-windows-x64/dist-tags"
        );
    }

    #[test]
    fn only_a_name_that_github_could_have_given() {
        for wrong in [
            "",
            "/",
            "a/",
            "/b",
            "a",
            "a/b/c",
            "a/..",
            "./b",
            "а/б",
            "a b/c",
            "a/b?c",
            "a/b#c",
            "a/b\r\nX: y",
            "a/b\0",
            "a/%2e",
            "a@b/c",
            "a:b/c",
        ] {
            assert_eq!(Repository::new(wrong), None, "{wrong:?}");
        }
    }

    #[test]
    fn it_is_led_only_to_the_same_server() {
        let path = |to| Server::GitHub.path_of(to);
        assert_eq!(
            path("https://api.github.com/repositories/7/releases/latest"),
            Some("/repositories/7/releases/latest")
        );
        for other in [
            "http://api.github.com/a",
            "https://api.github.com.example/a",
            "https://api.github.com@example.com/a",
            "https://api.github.com:444/a",
            "https://github.com/a",
            "https://api.github.com",
            "/a",
            "//example.com/a",
            "",
            "https://api.github.com/a b",
            "https://api.github.com/a\r\nX: y",
        ] {
            assert_eq!(path(other), None, "{other:?}");
        }
    }
}
