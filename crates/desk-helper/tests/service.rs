//! Against a made-up service on this computer. Ollama is never asked here, and the key is made up.
#![cfg(windows)]

use desk_helper::{Came, Ended, Patience, Server, Task, left_of_plan, model, send};
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

const KEY: &str = "made-up-key-0123456789";
const SHORT: Patience = Patience { step: Duration::from_millis(800), all: Duration::from_secs(5) };
const LONG: Patience = Patience { step: Duration::from_secs(30), all: Duration::from_secs(60) };

/// Gives each request as its head and its body.
fn service(plays: impl Fn(TcpStream) + Send + 'static) -> (Server, Receiver<(String, String)>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let here = Server::Here(listener.local_addr().unwrap().port());
    let (tell, told) = channel();
    thread::spawn(move || {
        for one in listener.incoming() {
            let mut one = one.unwrap();
            let _ = tell.send(request(&mut one));
            plays(one);
        }
    });
    (here, told)
}

fn request(one: &mut TcpStream) -> (String, String) {
    one.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let (mut head, mut byte) = (Vec::new(), [0]);
    while !head.ends_with(b"\r\n\r\n") && matches!(one.read(&mut byte), Ok(1)) {
        head.push(byte[0]);
    }
    let head = String::from_utf8(head).unwrap();
    let length = head.lines().find_map(|l| l.strip_prefix("Content-Length: "));
    let mut body = vec![0; length.map_or(0, |l| l.parse().unwrap())];
    one.read_exact(&mut body).unwrap();
    (head, String::from_utf8(body).unwrap())
}

const BEGIN: &str =
    "HTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\nConnection: close\r\n\r\n";

fn say(one: &mut TcpStream, what: &str) {
    let _ = one.write_all(what.as_bytes());
    let _ = one.flush();
}

fn ask(server: Server, patience: Patience, think: bool) -> (Came, String) {
    let task =
        Task {
            model: model("mimo-v2.6-flash").unwrap(), text: "Напиши\nфункция", most: 50, think
        };
    let mut text = String::new();
    let came = send(server, KEY, &task, patience, &|| false, &mut |piece| text += piece);
    (came, text)
}

fn said(lines: &'static str) -> (Came, String) {
    let (here, _told) = service(move |mut one| say(&mut one, &format!("{BEGIN}{lines}")));
    ask(here, LONG, false)
}

fn came(ended: Ended, into: Option<u64>, out: Option<u64>) -> Came {
    Came { ended, into, out, thought: false }
}

#[test]
fn a_task_goes_out_once_and_its_answer_comes_in_pieces() {
    let (here, told) = service(|mut one| {
        say(&mut one, BEGIN);
        // The pieces of the network are not those of the lines, and a letter can be cut in two.
        let lines = "{\"message\":{\"role\":\"assistant\",\"content\":\"Ето \"},\"done\":false}\n{\"message\":{\"content\":\"го\"}}\n{\"message\":{\"content\":\"\"},\"done\":true,\"done_reason\":\"stop\",\"prompt_eval_count\":21,\"eval_count\":7}\n";
        for piece in lines.as_bytes().chunks(37) {
            let _ = one.write_all(piece);
            let _ = one.flush();
            thread::sleep(Duration::from_millis(5));
        }
    });
    let (got, text) = ask(here, LONG, false);
    assert_eq!((got, text.as_str()), (came(Ended::Whole, Some(21), Some(7)), "Ето го"));
    let (head, body) = told.recv().unwrap();
    assert!(head.starts_with("POST /api/chat HTTP/1.1\r\n"), "{head}");
    assert!(head.contains(&format!("Authorization: Bearer {KEY}\r\n")), "{head}");
    assert!(head.contains("User-Agent: Project-Desk\r\n"), "{head}");
    assert!(!body.contains(KEY));
    let body: Value = serde_json::from_str(&body).unwrap();
    let expected = serde_json::json!({
        "model": "mimo-v2.6-flash",
        "stream": true,
        "think": false,
        "options": { "num_predict": 50, "temperature": 0.2 },
        "messages": [{ "role": "user", "content": "Напиши\nфункция" }],
    });
    assert_eq!(body, expected);

    ask(here, LONG, true);
    let (_, body) = told.recv().unwrap();
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap()["think"], Value::Null);
    assert_eq!(told.try_iter().count(), 0);
}

#[test]
fn only_the_last_word_with_a_count_is_a_count() {
    let half = "{\"message\":{\"content\":\"half\"},\"prompt_eval_count\":3,\"eval_count\":1}\n";
    for (end, expected) in [
        // It broke off.
        ("", came(Ended::Cut, None, None)),
        // The last word, without a new line after it.
        (
            "{\"done\":true,\"done_reason\":\"stop\",\"prompt_eval_count\":9,\"eval_count\":4}",
            came(Ended::Whole, Some(9), Some(4)),
        ),
        (
            "{\"done\":true,\"done_reason\":\"length\",\"prompt_eval_count\":9,\"eval_count\":50}\n",
            came(Ended::AtMost, Some(9), Some(50)),
        ),
        ("{\"done\":true,\"done_reason\":\"stop\"}\n", came(Ended::Whole, None, None)),
        (
            "{\"done\":true,\"done_reason\":\"stop\",\"prompt_eval_count\":0,\"eval_count\":0}\n",
            came(Ended::Whole, None, None),
        ),
        (
            "{\"done\":true,\"done_reason\":\"stop\",\"eval_count\":4}\n",
            came(Ended::Whole, None, Some(4)),
        ),
        ("{\"done\":true,\"done_reason\":\"load\"}\n", came(Ended::Cut, None, None)),
        (
            "{\"done\":true,\"done_reason\":\"stop\",\"eval_count\":-4}\n",
            came(Ended::Strange, None, None),
        ),
        ("{\"done\":tr", came(Ended::Strange, None, None)),
        ("<html>\n", came(Ended::Strange, None, None)),
        (
            "{\"error\":\"an error was\\nencountered\"}\n",
            came(Ended::Failed("an error was encountered".into()), None, None),
        ),
        // What comes after the end is not of it.
        (
            "{\"done\":true,\"done_reason\":\"stop\",\"prompt_eval_count\":9,\"eval_count\":4}\n{\"message\":{\"content\":\" more\"}}\n",
            came(Ended::Whole, Some(9), Some(4)),
        ),
    ] {
        let lines = Box::leak(format!("{half}{end}").into_boxed_str());
        assert_eq!(said(lines), (expected, "half".into()), "{end}");
    }
}

#[test]
fn no_order_for_a_terminal_is_in_the_text_and_the_thinking_is_told_apart() {
    let lines = "{\"message\":{\"thinking\":\"hm\",\"content\":\"\"}}\n{\"message\":{\"content\":\"a\\u001b[2J\\r\\n\\tb\\u009b\"}}\n";
    let (got, text) = said(lines);
    assert_eq!(text, "a[2J\n\tb");
    assert!(got.thought);
}

#[test]
fn a_refusal_comes_with_its_words_and_is_not_repeated() {
    for (status, more) in [
        (400, ""),
        (401, ""),
        (402, ""),
        (429, "Retry-After: 0\r\n"),
        (500, ""),
        (302, "Location: http://127.0.0.1:1/x\r\n"),
    ] {
        let (here, told) = service(move |mut one| {
            let body = "{\"error\":\"not now\"}";
            say(
                &mut one,
                &format!(
                    "HTTP/1.1 {status} No\r\n{more}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                ),
            );
        });
        let (got, text) = ask(here, LONG, false);
        assert_eq!(
            (got, text.as_str()),
            (came(Ended::Refused(status, "not now".into()), None, None), "")
        );
        assert_eq!(told.try_iter().count(), 1, "{status}");
    }
}

#[test]
fn a_service_that_is_silent_or_too_slow_is_left() {
    let (here, _told) = service(|mut one| {
        say(&mut one, &format!("{BEGIN}{{\"message\":{{\"content\":\"one\"}}}}\n"));
        thread::sleep(Duration::from_secs(4));
    });
    let (got, text) = ask(here, SHORT, false);
    // By our clock, or by that of Windows a moment before.
    assert!(matches!(got.ended, Ended::Late | Ended::Cut), "{got:?}");
    assert_eq!((got.into, got.out, text.as_str()), (None, None, "one"));

    // Nobody is there at all.
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    assert_eq!(ask(Server::Here(port), LONG, false).0, came(Ended::NotSent, None, None));
}

#[test]
fn what_is_left_of_the_plan_is_asked_for_or_not_known() {
    let (here, told) = service(|mut one| {
        let body = "{\"included\":{\"balance_usd\":30,\"allowance_usd\":60}}";
        say(&mut one, &format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}", body.len()));
    });
    assert_eq!(left_of_plan(here, KEY, &|| false), Ok(50.0));
    assert!(told.recv().unwrap().0.starts_with("GET /api/balance HTTP/1.1\r\n"));
    let (here, _told) =
        service(|mut one| say(&mut one, "HTTP/1.1 429 No\r\nContent-Length: 0\r\n\r\n"));
    assert_eq!(left_of_plan(here, KEY, &|| false), Err(429));
    let (here, _told) =
        service(|mut one| say(&mut one, "HTTP/1.1 200 OK\r\nContent-Length: 90\r\n\r\n{}"));
    assert_eq!(left_of_plan(here, KEY, &|| false), Err(0));
}
