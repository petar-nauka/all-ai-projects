//! Against a server of our own on this computer. Nobody on the web is asked here.
#![cfg(windows)]

use desk_web::{Answer, End, Patience, Request, Server, ask};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

const SHORT: Patience = Patience { step: Duration::from_millis(700), all: Duration::from_secs(4) };
const LONG: Patience = Patience { step: Duration::from_secs(30), all: Duration::from_secs(60) };
const PLAIN: Request =
    Request { name: "some-program", path: "/a", headers: &[], key: None, body: None };

/// Hears one request after another and gives its text. `answers` plays the server.
fn server(answers: impl Fn(TcpStream) + Send + 'static) -> (Server, Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let here = Server::Here(listener.local_addr().unwrap().port());
    let (tell, told) = channel();
    thread::spawn(move || {
        for one in listener.incoming() {
            let mut one = one.unwrap();
            let _ = tell.send(request(&mut one));
            answers(one);
        }
    });
    (here, told)
}

fn request(one: &mut TcpStream) -> String {
    one.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let (mut all, mut byte) = (Vec::new(), [0]);
    let mut wanted = usize::MAX;
    while all.len() < wanted && matches!(one.read(&mut byte), Ok(1)) {
        all.push(byte[0]);
        if wanted == usize::MAX && all.ends_with(b"\r\n\r\n") {
            let head = String::from_utf8(all.clone()).unwrap();
            let length = head.lines().find_map(|l| l.strip_prefix("Content-Length: "));
            wanted = all.len() + length.map_or(0, |l| l.parse::<usize>().unwrap());
        }
    }
    String::from_utf8(all).unwrap()
}

fn say(one: &mut TcpStream, what: &str) {
    let _ = one.write_all(what.as_bytes());
    let _ = one.flush();
}

fn whole(status: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn all(server: Server, request: &Request, patience: Patience) -> (Answer, String) {
    let mut text = Vec::new();
    let answer = ask(server, request, patience, &|| false, &mut |_, piece| {
        text.extend_from_slice(piece);
        true
    });
    (answer, String::from_utf8(text).unwrap())
}

#[test]
fn a_body_goes_out_as_it_is_with_its_headers_and_the_key() {
    let (here, told) = server(|mut one| say(&mut one, &whole("200 OK", "добре")));
    let body = "{\"текст\":\"два\\nреда\"}";
    let headers = [("Content-Type", "application/json")];
    let given =
        Request { key: Some("made-up-1"), headers: &headers, body: Some(body.as_bytes()), ..PLAIN };
    let (answer, text) = all(here, &given, LONG);
    assert_eq!((answer.status, answer.end, text.as_str()), (Some(200), End::Whole, "добре"));
    let heard = told.recv().unwrap();
    let (head, sent) = heard.split_once("\r\n\r\n").unwrap();
    assert_eq!(sent, body);
    let mut lines: Vec<&str> = head.lines().collect();
    assert_eq!(lines.remove(0), "POST /a HTTP/1.1");
    lines.sort_unstable();
    let (length, host) =
        (format!("Content-Length: {}", body.len()), format!("Host: {}", &here.start()[7..]));
    let expected = [
        "Authorization: Bearer made-up-1",
        "Connection: Close",
        &length,
        "Content-Type: application/json",
        &host,
        "User-Agent: some-program",
    ];
    assert_eq!(lines, expected);
}

#[test]
fn a_key_that_was_pasted_goes_without_what_is_around_it() {
    let (here, told) = server(|mut one| say(&mut one, &whole("200 OK", "")));
    for key in ["made-up-1\n", "made-up-1\r\n", " made-up-1 ", "\t\r\nmade-up-1"] {
        assert_eq!(
            all(here, &Request { key: Some(key), ..PLAIN }, LONG).0.end,
            End::Whole,
            "{key:?}"
        );
        let heard = told.recv().unwrap();
        assert!(heard.contains("\r\nAuthorization: Bearer made-up-1\r\n"), "{key:?}: {heard:?}");
    }
}

#[test]
fn the_pieces_come_while_the_answer_is_still_being_written() {
    let (more, wait) = channel::<()>();
    let wait = std::sync::Mutex::new(wait);
    let (here, _told) = server(move |mut one| {
        say(&mut one, "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\none\r\n");
        // Only when the first was taken does the second go.
        wait.lock().unwrap().recv().unwrap();
        say(&mut one, "3\r\ntwo\r\n0\r\n\r\n");
    });
    let mut got = Vec::new();
    let answer = ask(here, &PLAIN, LONG, &|| false, &mut |status, piece| {
        got.push((status, String::from_utf8_lossy(piece).into_owned()));
        let _ = more.send(());
        true
    });
    assert_eq!(answer.end, End::Whole);
    assert_eq!(got, [(200, "one".into()), (200, "two".into())]);
}

#[test]
fn it_is_led_nowhere_and_asks_once() {
    for status in [301, 302, 307, 308, 401, 402, 407, 429, 500, 503] {
        let (here, told) = server(move |mut one| {
            let head = format!(
                "HTTP/1.1 {status} Other\r\nLocation: https://example.com/x\r\nWWW-Authenticate: Negotiate\r\nProxy-Authenticate: Negotiate\r\nRetry-After: 0\r\nContent-Length: 2\r\nConnection: close\r\n\r\nno"
            );
            say(&mut one, &head);
        });
        let (answer, text) = all(here, &PLAIN, SHORT);
        assert_eq!(answer.status, Some(status));
        assert_eq!(answer.location.is_some(), status < 400, "{status}");
        assert_eq!(text, "no");
        assert_eq!(told.try_iter().count(), 1, "{status}");
    }
}

#[test]
fn a_silent_server_is_left_and_so_is_one_that_drips() {
    let begun = Instant::now();
    let (here, _told) = server(|one| {
        thread::sleep(Duration::from_secs(3));
        drop(one);
    });
    let (answer, _) = all(here, &PLAIN, SHORT);
    // By our clock, or by that of Windows a moment before.
    assert!(matches!(answer.end, End::Late | End::Broken), "{answer:?}");
    assert!(begun.elapsed() < Duration::from_secs(3));

    let begun = Instant::now();
    let (here, _told) = server(|mut one| {
        say(&mut one, "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n");
        for _ in 0..40 {
            say(&mut one, "x");
            thread::sleep(Duration::from_millis(200));
        }
    });
    let patience = Patience { all: Duration::from_millis(1500), ..SHORT };
    let (answer, text) = all(here, &PLAIN, patience);
    assert_eq!((answer.status, answer.end), (Some(200), End::Late));
    assert!((2..12).contains(&text.len()), "{text}");
    assert!(begun.elapsed() < Duration::from_secs(4));
}

#[test]
fn it_can_be_broken_off_in_each_step() {
    // Before the head, and between two pieces.
    for first in ["", "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\nhalf"] {
        let (gone, left) = channel();
        let (here, _told) = server(move |mut one| {
            say(&mut one, first);
            // The connection closes, and not only the waiting.
            one.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
            let _ = gone.send(matches!(one.read(&mut [0]), Ok(0) | Err(_)));
        });
        let begun = Instant::now();
        let stop = || begun.elapsed() > Duration::from_millis(500);
        let mut text = String::new();
        let answer = ask(here, &PLAIN, LONG, &stop, &mut |_, piece| {
            text += &String::from_utf8_lossy(piece);
            true
        });
        assert_eq!(answer.end, End::Stopped);
        assert_eq!(text.is_empty(), first.is_empty());
        assert!(begun.elapsed() < Duration::from_secs(3));
        assert!(left.recv_timeout(Duration::from_secs(5)).unwrap());
    }
}

#[test]
fn who_takes_the_pieces_can_have_enough() {
    let (here, _told) = server(|mut one| {
        say(&mut one, "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\nenough");
        thread::sleep(Duration::from_secs(2));
    });
    let answer = ask(here, &PLAIN, LONG, &|| false, &mut |_, _| false);
    assert_eq!((answer.status, answer.end), (Some(200), End::Enough));
}

#[test]
fn a_connection_that_breaks_is_no_end() {
    let (here, _told) = server(|mut one| {
        say(&mut one, "HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\nonly this");
    });
    let (answer, text) = all(here, &PLAIN, SHORT);
    assert_eq!((answer.status, answer.end, text.as_str()), (Some(200), End::Broken, "only this"));
}

#[test]
fn nothing_leaves_when_nobody_is_there_or_a_line_is_not_one() {
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let (answer, _) = all(Server::Here(port), &PLAIN, LONG);
    assert_eq!(answer, Answer { status: None, location: None, end: End::NotSent });

    let (here, told) = server(|mut one| say(&mut one, &whole("200 OK", "")));
    for wrong in [
        Request { key: Some("a\r\nX: y"), ..PLAIN },
        Request { key: Some("ключ"), ..PLAIN },
        Request { headers: &[("A", "b\nc")], ..PLAIN },
        Request { path: "a", ..PLAIN },
        Request { path: "/a b", ..PLAIN },
        Request { name: "a\0b", ..PLAIN },
    ] {
        assert_eq!(all(here, &wrong, LONG).0.end, End::NotSent);
    }
    assert_eq!(told.try_iter().count(), 0);
}

/// A server that keeps each connection. `plays` gets the number of the connection and of the request on
/// it, and says whether it answers; else it closes, after it has heard all of the request.
fn keeper(
    plays: impl Fn(usize, usize) -> bool + Send + Sync + 'static,
) -> (Server, Receiver<(usize, String)>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let here = Server::Here(listener.local_addr().unwrap().port());
    let (tell, told) = channel();
    let plays = std::sync::Arc::new(plays);
    thread::spawn(move || {
        for (connection, one) in listener.incoming().enumerate() {
            let (mut one, tell, plays) = (one.unwrap(), tell.clone(), plays.clone());
            thread::spawn(move || {
                for number in 0.. {
                    let heard = request(&mut one);
                    if heard.is_empty() {
                        return;
                    }
                    let _ = tell.send((connection, heard));
                    if !plays(connection, number) {
                        return;
                    }
                    say(&mut one, "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok");
                }
            });
        }
    });
    (here, told)
}

/// Windows keeps a connection and would take it for the next request, also in another call. When the
/// server has let go of it meanwhile, that request breaks or waits until its time is over.
#[test]
fn a_connection_is_used_once() {
    let (here, told) = keeper(|_, _| true);
    for _ in 0..3 {
        assert_eq!(all(here, &PLAIN, LONG).0.end, End::Whole);
    }
    let connections: Vec<_> = told.try_iter().map(|(connection, _)| connection).collect();
    assert_eq!(connections, [0, 1, 2]);
}

/// A request can be paid for. One that was heard and not answered is not sent again by itself.
#[test]
fn what_was_heard_is_not_sent_twice() {
    let (here, told) = keeper(|connection, number| connection == 0 && number == 0);
    let asked = Request { body: Some(b"first"), ..PLAIN };
    assert_eq!(all(here, &asked, LONG).0.end, End::Whole);
    let asked = Request { body: Some(b"second"), ..PLAIN };
    assert_eq!(all(here, &asked, LONG).0.end, End::Broken);
    thread::sleep(Duration::from_millis(300));
    assert_eq!(told.try_iter().filter(|(_, heard)| heard.ends_with("second")).count(), 1);
}
