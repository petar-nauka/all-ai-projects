//! The door for a written address, against a server of our own on this computer.
#![cfg(windows)]

use desk_web::{Address, Ask, End, Head, Reply, Secret, Verb, Waits, ask_address};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

const LONG: Duration = Duration::from_secs(20);
const WAITS: Waits = Waits { begin: LONG, step: LONG, all: LONG };
const PLAIN: Ask =
    Ask { name: "made-up", verb: Verb::Post, headers: &[], key: None, body: b"{}", line: "X-One" };

#[test]
fn only_https_or_this_computer() {
    for good in [
        "https://n8n.example.com/mcp-server/http",
        "https://n8n.example.com:5678/mcp?mode=read",
        "https://example.com",
        "https://[2001:db8::1]:8443/x",
        "http://localhost:5678/mcp",
        "http://127.0.0.1/x",
        "http://[::1]:5678/",
    ] {
        assert!(Address::of(good).is_some(), "{good}");
    }
    for bad in [
        "http://192.168.1.5:5678/mcp",
        "http://example.com/",
        "http://localhost.example.com/",
        "http://127.0.0.1.example.com/",
        "http://127.0.0.1@example.com/",
        "https://user:word@example.com/",
        "https://localhost@example.com/",
        "https://example.com\\@localhost/",
        "https://example.com/#a",
        "https://example.com:0/",
        "https://example.com:99999/",
        "https://exa mple.com/",
        "https:///x",
        "ftp://example.com/",
        "example.com",
    ] {
        assert_eq!(Address::of(bad), None, "{bad}");
    }
}

/// One answer, and what was asked.
fn server(on: &str, answer: &'static str) -> (Address, Receiver<String>) {
    let listener = TcpListener::bind(on).unwrap();
    let port = listener.local_addr().unwrap().port();
    let host = on.rsplit_once(':').unwrap().0;
    let address = Address::of(&format!("http://{host}:{port}/mcp?a=1")).unwrap();
    let (tell, told) = channel();
    thread::spawn(move || {
        for one in listener.incoming() {
            let mut one = one.unwrap();
            one.set_read_timeout(Some(Duration::from_millis(500))).unwrap();
            let (mut all, mut byte) = (Vec::new(), [0]);
            while !all.ends_with(b"\r\n\r\n{}") && matches!(one.read(&mut byte), Ok(1)) {
                all.push(byte[0]);
            }
            let _ = tell.send(String::from_utf8(all).unwrap());
            let _ = one.write_all(answer.as_bytes());
        }
    });
    (address, told)
}

fn all(address: &Address, ask: &Ask) -> (Reply, String) {
    let mut text = Vec::new();
    let reply = ask_address(address, ask, WAITS, &|| false, &mut |_, piece| {
        text.extend_from_slice(piece);
        true
    });
    (reply, String::from_utf8(text).unwrap())
}

const GOOD: &str = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nx-one: 7-a\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok";

#[test]
fn it_goes_with_its_headers_and_the_key_in_its_own_line() {
    for on in ["127.0.0.1:0", "[::1]:0"] {
        let (address, told) = server(on, GOOD);
        let key = Some(Secret { header: "Authorization", bearer: true, value: "made-up-1" });
        let (reply, text) = all(&address, &Ask { headers: &[("X-Two", "2")], key, ..PLAIN });
        let head = Head {
            status: 200,
            kind: Some("text/event-stream".into()),
            line: Some("7-a".into()),
            leads_to: None,
        };
        assert_eq!((reply, text.as_str()), (Reply { head: Some(head), end: End::Whole }, "ok"));
        let heard = told.recv().unwrap();
        assert!(heard.starts_with("POST /mcp?a=1 HTTP/1.1\r\n"), "{heard}");
        assert!(heard.contains("\r\nAuthorization: Bearer made-up-1\r\n"), "{heard}");
        assert!(heard.contains("\r\nX-Two: 2\r\n"), "{heard}");
    }
    let (address, told) = server("127.0.0.1:0", GOOD);
    let key = Some(Secret { header: "X-Key", bearer: false, value: "made-up-1" });
    let (reply, _) = all(&address, &Ask { verb: Verb::Delete, key, body: b"", ..PLAIN });
    assert_eq!(reply.end, End::Whole);
    let heard = told.recv().unwrap();
    assert!(heard.starts_with("DELETE ") && heard.contains("\r\nX-Key: made-up-1\r\n"), "{heard}");
}

#[test]
fn a_page_under_an_address_is_asked_with_get() {
    let base = Address::of("https://api.example.com/v1").unwrap();
    assert_eq!(base.under("/models"), Address::of("https://api.example.com/v1/models"));
    let bare = Address::of("https://api.example.com").unwrap();
    assert_eq!(bare.under("/models"), Address::of("https://api.example.com/models"));
    for bad in ["models", "/a?b", "/a b", "/a#b", "/a\\b", ""] {
        assert_eq!(base.under(bad), None, "{bad}");
    }
    assert_eq!(Address::of("https://api.example.com/v1?a=1").unwrap().under("/models"), None);

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let (_, told) = server(&format!("127.0.0.1:{port}"), GOOD);
    let here = Address::of(&format!("http://127.0.0.1:{port}/v1")).unwrap();
    let asked = Ask { verb: Verb::Get, body: b"", ..PLAIN };
    let (reply, _) = all(&here.under("/models").unwrap(), &asked);
    assert_eq!(reply.end, End::Whole);
    let heard = told.recv().unwrap();
    assert!(heard.starts_with("GET /v1/models HTTP/1.1\r\n"), "{heard}");
}

#[test]
fn it_is_led_nowhere_with_the_key() {
    let (elsewhere, asked) = server("127.0.0.1:0", GOOD);
    let _ = elsewhere;
    for status in ["301", "302", "307", "308", "401"] {
        let answer = format!(
            "HTTP/1.1 {status} X\r\nLocation: http://127.0.0.1:1/\r\nWWW-Authenticate: Negotiate\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        );
        let (address, told) = server("127.0.0.1:0", answer.leak());
        let key = Some(Secret { header: "Authorization", bearer: true, value: "made-up-1" });
        let (reply, _) = all(&address, &Ask { key, ..PLAIN });
        let head = reply.head.unwrap();
        assert_eq!(head.status.to_string(), status);
        assert_eq!(head.leads_to.is_some(), status < "400");
        assert_eq!((told.recv().is_ok(), told.try_iter().count()), (true, 0), "asked once");
    }
    assert_eq!(asked.try_iter().count(), 0);
}

#[test]
fn a_line_that_is_two_does_not_go() {
    let (address, told) = server("127.0.0.1:0", GOOD);
    let key = |header, value| Some(Secret { header, bearer: false, value });
    for bad in [
        Ask { headers: &[("X-A: 1\r\nX-B", "2")], ..PLAIN },
        Ask { headers: &[("X-A", "1\r\nX-B: 2")], ..PLAIN },
        Ask { headers: &[("X A", "1")], ..PLAIN },
        Ask { key: key("X-Key", "a\r\nX-B: 2"), ..PLAIN },
        Ask { key: key("X-Key: a\r\nX-B", "2"), ..PLAIN },
        Ask { key: key("", "2"), ..PLAIN },
    ] {
        let (reply, _) = all(&address, &bad);
        assert_eq!(reply, Reply { head: None, end: End::NotSent });
    }
    assert_eq!(told.try_iter().count(), 0);
}
