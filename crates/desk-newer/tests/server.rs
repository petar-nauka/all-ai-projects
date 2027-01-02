//! The request against a server of our own on this computer. GitHub is never asked here.

use desk_newer::{Answer, End, Patience, Repository, Server, Version, ask, ask_opencode, end_of};
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const SHORT: Patience =
    Patience { step: Duration::from_millis(600), all: Duration::from_millis(1500) };

struct Here {
    port: u16,
    /// What each request was, line by line.
    heard: Arc<Mutex<Vec<Vec<String>>>>,
}

impl Here {
    /// `answers` gets the number of the request, the port and the connection.
    fn new(answers: impl Fn(usize, u16, TcpStream) + Send + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let heard = Arc::new(Mutex::new(Vec::new()));
        let writes = Arc::clone(&heard);
        thread::spawn(move || {
            for (nth, one) in listener.incoming().enumerate() {
                let mut one = one.unwrap();
                let lines = lines_of(&mut one);
                writes.lock().unwrap().push(lines);
                answers(nth, port, one);
            }
        });
        Self { port, heard }
    }

    fn ask(&self) -> Answer {
        ask(Server::Here(self.port), &repository(), SHORT)
    }

    fn heard(&self) -> Vec<Vec<String>> {
        self.heard.lock().unwrap().clone()
    }
}

fn repository() -> Repository {
    Repository::new("some-account/some-program").unwrap()
}

fn lines_of(one: &mut TcpStream) -> Vec<String> {
    one.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let (mut all, mut byte) = (Vec::new(), [0]);
    while !all.ends_with(b"\r\n\r\n") {
        match one.read(&mut byte) {
            Ok(1) => all.push(byte[0]),
            Ok(_) => break,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
    let text = String::from_utf8(all).unwrap();
    text.lines().filter(|line| !line.is_empty()).map(Into::into).collect()
}

fn whole(status: &str, more: &str, body: &[u8]) -> Vec<u8> {
    let head = format!(
        "HTTP/1.1 {status}\r\n{more}Content-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    [head.as_bytes(), body].concat()
}

/// The other side may have gone already: that is its right.
fn say(mut to: TcpStream, what: &[u8]) {
    let _ = to.write_all(what);
}

#[test]
fn it_says_these_lines_and_no_other() {
    let here = Here::new(|_, _, one| {
        say(one, &whole("200 OK", "Set-Cookie: who=you\r\nETag: \"mark\"\r\n", b"{}"));
    });
    assert_eq!(here.ask(), Answer::Whole(b"{}".to_vec()));
    // The second is the same: no cookie and no mark of the first goes back.
    assert_eq!(here.ask(), Answer::Whole(b"{}".to_vec()));
    let heard = here.heard();
    assert_eq!(heard.len(), 2);
    for mut lines in heard {
        assert_eq!(
            lines.remove(0),
            "GET /repos/some-account/some-program/releases/latest HTTP/1.1"
        );
        lines.sort();
        let host = format!("Host: 127.0.0.1:{}", here.port);
        assert_eq!(
            lines,
            [
                "Accept: application/vnd.github+json",
                "Connection: Close",
                &host,
                "User-Agent: some-program",
                "X-GitHub-Api-Version: 2026-03-10",
            ]
        );
    }
}

#[test]
fn another_status_is_told_by_its_number() {
    for status in [204, 304, 400, 401, 403, 404, 429, 500, 503] {
        let here = Here::new(move |_, _, one| {
            say(one, &whole(&format!("{status} Other"), "WWW-Authenticate: Negotiate\r\n", b""));
        });
        assert_eq!(here.ask(), Answer::Refused(status));
        assert_eq!(here.heard().len(), 1, "nobody logs in: {status}");
    }
}

#[test]
fn a_proxy_that_wants_a_login_gets_none() {
    let here = Here::new(|_, _, one| {
        say(one, &whole("407 Who", "Proxy-Authenticate: NTLM\r\n", b""));
    });
    assert_eq!(here.ask(), Answer::Nobody);
    assert_eq!(here.heard().len(), 1);
}

#[test]
fn it_is_led_once_and_only_to_the_same_server() {
    let here = Here::new(|nth, port, one| {
        let to = format!("Location: http://127.0.0.1:{port}/repositories/7/releases/latest\r\n");
        let answer =
            if nth == 0 { whole("301 Moved", &to, b"") } else { whole("200 OK", "", b"[]") };
        say(one, &answer);
    });
    assert_eq!(here.ask(), Answer::Whole(b"[]".to_vec()));
    let first: Vec<_> = here.heard().iter().map(|lines| lines[0].clone()).collect();
    assert_eq!(first[1], "GET /repositories/7/releases/latest HTTP/1.1");
    assert_eq!(first.len(), 2);

    let circle = Here::new(|_, port, one| {
        let to = format!("Location: http://127.0.0.1:{port}/a\r\n");
        say(one, &whole("302 Found", &to, b""));
    });
    assert_eq!(circle.ask(), Answer::Strange);
    assert_eq!(circle.heard().len(), 2);

    let other = Here::new(|_, _, one| say(one, &whole("200 OK", "", b"{}")));
    let port = other.port;
    for to in [
        format!("http://127.0.0.1:{port}/a"),
        "https://example.invalid/a".into(),
        "/a".into(),
        String::new(),
    ] {
        let leads = Here::new(move |_, _, one| {
            say(one, &whole("307 Elsewhere", &format!("Location: {to}\r\n"), b""));
        });
        assert_eq!(leads.ask(), Answer::Strange);
        assert_eq!(leads.heard().len(), 1);
    }
    assert!(other.heard().is_empty());
}

/// The account was renamed: 0.6.1 asks the old name, and GitHub leads it to the number of the repository.
#[test]
fn a_renamed_account_still_tells_of_the_newest_version() {
    let here = Here::new(|nth, port, one| {
        let to = format!("Location: http://127.0.0.1:{port}/repositories/7/releases/latest\r\n");
        let release = br#"{"tag_name":"v0.6.5","draft":false,"prerelease":false,"body":""}"#;
        let answer = if nth == 0 {
            whole("301 Moved Permanently", &to, br#"{"message":"Moved Permanently"}"#)
        } else {
            whole("200 OK", "", release)
        };
        say(one, &answer);
    });
    let old = Repository::new("an-old-name/some-program").unwrap();
    let (end, release) = end_of(&ask(Server::Here(here.port), &old, SHORT));
    assert_eq!(end, End::Told);
    assert_eq!(Some(release.unwrap().version), Version::new("0.6.5"));
    let first: Vec<_> = here.heard().iter().map(|lines| lines[0].clone()).collect();
    assert_eq!(
        first,
        [
            "GET /repos/an-old-name/some-program/releases/latest HTTP/1.1",
            "GET /repositories/7/releases/latest HTTP/1.1",
        ]
    );
}

#[test]
fn a_very_long_answer_is_not_read_to_its_end() {
    let here = Here::new(|_, _, one| {
        say(one, &whole("200 OK", "", &vec![b' '; 40 * 1024 * 1024]));
    });
    assert_eq!(here.ask(), Answer::Strange);
    let just = Here::new(|_, _, one| say(one, &whole("200 OK", "", &vec![b' '; 1024 * 1024])));
    assert_eq!(just.ask(), Answer::Whole(vec![b' '; 1024 * 1024]));
}

#[test]
fn one_that_is_cut_off_is_no_answer() {
    let here = Here::new(|_, _, one| {
        say(one, b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n{\"tag_name\":");
    });
    assert_eq!(here.ask(), Answer::Nobody);
}

#[test]
fn nobody_there() {
    // The port was ours a moment ago, and now nobody listens.
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    assert_eq!(ask(Server::Here(port), &repository(), SHORT), Answer::Nobody);
}

#[test]
fn one_that_never_answers_and_one_that_never_ends_are_left() {
    let silent = Here::new(|_, _, one| {
        thread::spawn(move || {
            thread::sleep(Duration::from_secs(30));
            drop(one);
        });
    });
    let slowly = Here::new(|_, _, mut one| {
        thread::spawn(move || {
            let _ = one.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\n");
            while one.write_all(b" ").is_ok() {
                thread::sleep(Duration::from_millis(100));
            }
        });
    });
    for here in [silent, slowly] {
        let at = Instant::now();
        assert_eq!(here.ask(), Answer::Nobody);
        assert!(at.elapsed() < Duration::from_secs(10), "{:?}", at.elapsed());
    }
}

#[test]
fn npm_is_asked_for_the_names_of_the_versions_alone() {
    let says = |status: &'static str, body: &'static str| {
        Here::new(move |_, port, mut one| {
            let to = format!("http://127.0.0.1:{port}/other");
            let head = format!(
                "HTTP/1.1 {status}\r\nConnection: close\r\nLocation: {to}\r\nContent-Length: {}\r\n\r\n",
                body.len()
            );
            let _ = one.write_all((head + body).as_bytes());
        })
    };
    let tags = r#"{"beta":"0.0.0-beta-1","latest":"2.7.0"}"#;
    let here = says("200 OK", tags);
    assert_eq!(ask_opencode(Server::Here(here.port), SHORT), Version::new("2.7.0"));
    let heard = here.heard();
    assert_eq!(heard.len(), 1);
    assert!(heard[0][0].starts_with("GET /-/package/@opencode%2fcli-windows-x64/dist-tags "));
    let agent = heard[0].iter().find(|line| line.starts_with("User-Agent: "));
    assert_eq!(agent.map(String::as_str), Some("User-Agent: desktop-client"));
    for (status, body) in [
        ("200 OK", "<html>"),
        ("200 OK", r#"{"latest":"2.7.0-beta.1"}"#),
        ("200 OK", r#"{"latest":7}"#),
        ("404 Not Found", tags),
        ("302 Found", tags),
    ] {
        let here = says(status, body);
        assert_eq!(ask_opencode(Server::Here(here.port), SHORT), None, "{status} {body}");
        assert_eq!(here.heard().len(), 1, "it is not led elsewhere");
    }
}
