//! The relay with a made-up service on this computer and a made-up key. The program that is answered
//! is this test itself; the stranger is `curl.exe` of Windows, with everything right but who it is.
#![cfg(windows)]

use desk_relay::{Address, Count, Goal, Held, Patience, Price, Relay, Rules, Server, Service};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::Command;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

const KEY: &str = "sk-made-up-KEY-222";
const LONG: Duration = Duration::from_secs(10);
const GOOD: &str = "data: {\"choices\":[{\"delta\":{\"content\":\"да\"}}]}\n\n\
                    data: {\"choices\":[],\"usage\":{\"prompt_tokens\":1000,\"completion_tokens\":100}}\n\n\
                    data: [DONE]\n\n";

/// What the service heard: the head and the body.
type Heard = (String, String);

/// Each request is given to `play`, on a thread of its own, with the connection to answer on.
fn service(play: impl Fn(&mut TcpStream) + Send + Sync + 'static) -> (u16, Receiver<Heard>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (heard, receiver): (Sender<Heard>, _) = channel();
    let play = std::sync::Arc::new(play);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let (mut stream, heard, play) = (stream.unwrap(), heard.clone(), play.clone());
            thread::spawn(move || {
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut head = String::new();
                while !head.ends_with("\r\n\r\n") {
                    if reader.read_line(&mut head).unwrap_or(0) == 0 {
                        return;
                    }
                }
                let length = head.lines().find_map(|l| {
                    l.to_ascii_lowercase()
                        .strip_prefix("content-length: ")
                        .map(|n| n.parse().unwrap())
                });
                let mut body = vec![0; length.unwrap_or(0)];
                reader.read_exact(&mut body).unwrap();
                let _ = heard.send((head, String::from_utf8(body).unwrap()));
                play(&mut stream);
            });
        }
    });
    (port, receiver)
}

fn answer(status: u32, body: &'static str) -> impl Fn(&mut TcpStream) + Send + Sync + 'static {
    move |stream| {
        let length = body.len();
        let _ = write!(stream, "HTTP/1.1 {status} X\r\nContent-Length: {length}\r\n\r\n{body}");
    }
}

fn ollama(port: u16) -> Service {
    Service::new("Ollama", Goal::Known(Server::Here(port), "/v1/chat/completions".into()))
}

fn relay_to(port: u16) -> Relay {
    relay_by(ollama(port), Some(KEY), Some(Price { input: 150, output: 500 }))
}

fn relay_by(to: Service, key: Option<&str>, price: Option<Price>) -> Relay {
    let relay = Relay::start(
        Rules {
            to,
            name: "Project-Desk",
            key: key.map(String::from),
            model: "ours".into(),
            most: 1_000,
            price,
            patience: Patience { step: LONG, all: LONG },
            drive: None,
        },
        || {},
    )
    .unwrap();
    assert_eq!(relay.answer_only(&[std::process::id()], |_| true), 1);
    relay.answer_for("ours");
    relay
}

const ASKED: &str = r#"{"model":"ours","messages":[{"role":"user","content":"здравей"}]}"#;

fn ask(relay: &Relay, word: &str, path: &str, body: &str) -> TcpStream {
    ask_as(relay, "X-OpenCode-Session-Id: ours\r\n", word, path, body)
}

fn ask_as(relay: &Relay, who: &str, word: &str, path: &str, body: &str) -> TcpStream {
    let address = relay.address();
    let host = address.strip_prefix("http://").unwrap().strip_suffix("/v1").unwrap();
    let mut stream = TcpStream::connect(host).unwrap();
    stream.set_read_timeout(Some(LONG)).unwrap();
    write!(
        stream,
        "POST /v1{path} HTTP/1.1\r\nHost: {host}\r\nAuthorization: Bearer {word}\r\n{who}Content-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    stream
}

fn all(mut stream: TcpStream) -> String {
    let mut answer = Vec::new();
    let _ = stream.read_to_end(&mut answer);
    String::from_utf8_lossy(&answer).into_owned()
}

fn good(relay: &Relay) -> String {
    all(ask(relay, relay.word(), "/chat/completions", ASKED))
}

/// Waits until the count is as it is wanted.
fn until(relay: &Relay, what: impl Fn(&Count) -> bool) -> Count {
    let begun = Instant::now();
    loop {
        let count = relay.count();
        if what(&count) {
            return count;
        }
        assert!(begun.elapsed() < LONG, "{count:?}");
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn the_key_goes_to_the_service_and_only_there() {
    let (port, heard) = service(answer(200, GOOD));
    let relay = relay_to(port);
    let came = good(&relay);
    assert!(came.starts_with("HTTP/1.1 200") && came.ends_with("0\r\n\r\n"), "{came}");
    assert!(came.contains("[DONE]") && !came.contains(KEY));
    let (head, body) = heard.recv_timeout(LONG).unwrap();
    assert!(head.starts_with("POST /v1/chat/completions "), "{head}");
    assert!(head.contains(&format!("Authorization: Bearer {KEY}")), "{head}");
    assert!(!head.contains(relay.word()) && !body.contains(relay.word()));
    assert!(body.contains("здравей") && body.contains(r#""max_tokens":1000"#), "{body}");
    let count = until(&relay, |c| c.running == 0);
    assert_eq!((count.counted, count.into, count.out, count.cost), (1, 1000, 100, 200_000));
    assert_eq!((count.unknown, count.refused), (0, 0));
}

#[test]
fn whoever_does_not_belong_is_refused_and_the_service_hears_nothing() {
    let (port, heard) = service(answer(200, GOOD));
    let relay = relay_to(port);
    let w = relay.word();
    let other = ASKED.replace("ours", "kimi-k3");
    for (word, path, body, status) in [
        ("wrong", "/chat/completions", ASKED, "403"),
        ("", "/chat/completions", ASKED, "403"),
        (KEY, "/chat/completions", ASKED, "403"),
        (w, "/models", ASKED, "404"),
        (w, "/chat/completions?x=1", ASKED, "404"),
        (w, "/chat/completions", &other, "403"),
        (w, "/chat/completions", "not json", "403"),
    ] {
        let came = all(ask(&relay, word, path, body));
        assert!(came.starts_with(&format!("HTTP/1.1 {status}")), "{path}: {came}");
    }
    assert!(heard.try_recv().is_err());
    assert_eq!(relay.count(), Count::default());
}

/// The narrowing: a command that the program runs can find the address and the word.
#[test]
fn a_stranger_with_the_right_word_is_refused() {
    let (port, heard) = service(answer(200, GOOD));
    let relay = relay_to(port);
    let curl = || {
        let out = Command::new(r"C:\Windows\System32\curl.exe")
            .args(["-s", "-m", "10", "-w", " %{http_code}", "-d", ASKED])
            .args(["-H", &format!("Authorization: Bearer {}", relay.word())])
            .args(["-H", "X-OpenCode-Session-Id: ours"])
            .arg(format!("{}/chat/completions", relay.address()))
            .env_clear()
            .env("SystemRoot", r"C:\Windows")
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let came = curl();
    assert!(came.ends_with(" 403") && !came.contains("[DONE]"), "{came}");
    assert!(heard.try_recv().is_err());
    // The same question from the one that is answered goes through, so it was who, and not what.
    assert!(good(&relay).contains("[DONE]"));
    // Nobody at all is answered when nobody is named.
    relay.answer_nobody();
    assert!(good(&relay).starts_with("HTTP/1.1 403"));
}

#[test]
fn before_its_processes_are_named_nobody_is_answered() {
    let (port, heard) = service(answer(200, GOOD));
    let rules = Rules {
        to: ollama(port),
        name: "Project-Desk",
        key: Some(KEY.into()),
        model: "ours".into(),
        most: 10,
        price: Some(Price { input: 1, output: 1 }),
        patience: Patience { step: LONG, all: LONG },
        drive: None,
    };
    let relay = Relay::start(rules, || {}).unwrap();
    assert!(good(&relay).starts_with("HTTP/1.1 403"));
    assert!(heard.try_recv().is_err());
}

#[test]
fn the_answer_comes_in_pieces_as_the_service_gives_it() {
    let (go, wait) = channel::<()>();
    let wait = std::sync::Mutex::new(wait);
    let (port, _heard) = service(move |stream| {
        write!(
            stream,
            "HTTP/1.1 200 X\r\nTransfer-Encoding: chunked\r\n\r\ne\r\ndata: {{\"a\":1}}\n\r\n"
        )
        .unwrap();
        wait.lock().unwrap().recv_timeout(LONG).unwrap();
        let _ = write!(stream, "e\r\ndata: {{\"a\":2}}\n\r\n0\r\n\r\n");
    });
    let relay = relay_to(port);
    let mut stream = ask(&relay, relay.word(), "/chat/completions", ASKED);
    let (mut came, mut piece) = (String::new(), [0; 512]);
    while !came.contains("\"a\":1") {
        let n = stream.read(&mut piece).unwrap();
        assert!(n > 0, "{came}");
        came.push_str(&String::from_utf8_lossy(&piece[..n]));
    }
    assert_eq!(relay.count().running, 1);
    go.send(()).unwrap();
    assert!(all(stream).contains("\"a\":2"));
}

/// Each piece of a call goes on without the call. OpenCode breaks off when nothing has come for 15 minutes.
#[test]
fn while_a_call_is_kept_the_program_hears_that_something_comes() {
    let (go, wait) = channel::<()>();
    let wait = std::sync::Mutex::new(wait);
    let (port, _heard) = service(move |stream| {
        let piece = "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c\",\"function\":{\"name\":\"read\",\"arguments\":\"{\"}}]}}]}\n\n";
        let head = "HTTP/1.1 200 X\r\nTransfer-Encoding: chunked\r\n\r\n";
        write!(stream, "{head}{:x}\r\n{piece}\r\n", piece.len()).unwrap();
        wait.lock().unwrap().recv_timeout(LONG).unwrap();
        let _ = write!(stream, "0\r\n\r\n");
    });
    let relay = relay_to(port);
    let mut stream = ask(&relay, relay.word(), "/chat/completions", ASKED);
    let (mut came, mut piece) = (String::new(), [0; 512]);
    while !came.contains("\"delta\":{}") {
        let n = stream.read(&mut piece).unwrap();
        assert!(n > 0, "{came}");
        came.push_str(&String::from_utf8_lossy(&piece[..n]));
    }
    go.send(()).unwrap();
    assert!(!all(stream).contains("arguments") && !came.contains("arguments"));
}

#[test]
fn what_the_service_does_not_count_is_unknown_and_not_nothing() {
    let (port, _heard) = service(answer(200, "data: {\"choices\":[]}\n\ndata: [DONE]\n\n"));
    let relay = relay_to(port);
    good(&relay);
    let count = until(&relay, |c| c.running == 0);
    assert_eq!((count.counted, count.cost, count.unknown), (0, 0, 1));
    // At least 1,000 tokens in and all of 1,000 out.
    assert!(count.unknown_at_most > 1_000 * 150 + 1_000 * 500, "{count:?}");
}

#[test]
fn a_refusal_of_the_service_is_given_on_with_its_words() {
    let (port, _heard) = service(answer(402, "{\"error\":\"no credit\"}"));
    let relay = relay_to(port);
    let came = good(&relay);
    assert!(came.starts_with("HTTP/1.1 402") && came.contains("no credit"), "{came}");
    let count = until(&relay, |c| c.running == 0);
    assert_eq!(
        (count.refused, count.last_refusal, count.unknown, count.cost),
        (1, Some(402), 0, 0)
    );
}

#[test]
fn a_service_that_is_not_there_costs_nothing() {
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let relay = relay_to(port);
    assert!(good(&relay).starts_with("HTTP/1.1 502"));
    assert_eq!(until(&relay, |c| c.running == 0), Count::default());
}

/// Windows keeps a connection for the next request. When the service has let go of it meanwhile, that
/// request breaks, or waits until its time is over: seen in one of a hundred.
#[test]
fn each_request_has_a_connection_of_its_own() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (came, connections) = channel();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let (mut stream, came) = (stream.unwrap(), came.clone());
            came.send(()).unwrap();
            // It answers as long as the other side asks here.
            thread::spawn(move || {
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                loop {
                    let (mut line, mut length) = (String::new(), 0);
                    while !line.ends_with("\n\r\n") {
                        let from = line.len();
                        if reader.read_line(&mut line).unwrap_or(0) == 0 {
                            return;
                        }
                        let one = line[from..].to_ascii_lowercase();
                        if let Some(n) = one.strip_prefix("content-length: ") {
                            length = n.trim().parse().unwrap();
                        }
                    }
                    reader.read_exact(&mut vec![0; length]).unwrap();
                    answer(200, GOOD)(&mut stream);
                }
            });
        }
    });
    let relay = relay_to(port);
    for _ in 0..3 {
        assert!(good(&relay).contains("[DONE]"));
    }
    assert_eq!(connections.try_iter().count(), 3);
}

#[test]
fn a_service_that_leads_elsewhere_is_not_followed() {
    let (other, elsewhere) = service(answer(200, GOOD));
    let (port, _heard) = service(move |stream| {
        let _ = write!(
            stream,
            "HTTP/1.1 307 X\r\nLocation: http://127.0.0.1:{other}/v1/chat/completions\r\nContent-Length: 0\r\n\r\n"
        );
    });
    let relay = relay_to(port);
    assert!(good(&relay).starts_with("HTTP/1.1 502"));
    assert!(elsewhere.try_recv().is_err());
}

#[test]
fn an_answer_that_breaks_is_not_taken_for_a_whole_one() {
    let (port, _heard) = service(|stream| {
        let _ =
            write!(stream, "HTTP/1.1 200 X\r\nContent-Length: 500\r\n\r\ndata: {{\"a\":1}}\n\n");
    });
    let relay = relay_to(port);
    let came = good(&relay);
    assert!(came.contains("\"a\":1") && !came.ends_with("0\r\n\r\n"), "{came}");
    assert_eq!(until(&relay, |c| c.running == 0).unknown, 1);
}

/// A service that says one word and then waits until the connection is gone; it tells when.
fn slow() -> (u16, Receiver<Heard>, Receiver<Instant>) {
    let (gone, receiver) = channel();
    let (port, heard) = service(move |stream| {
        let _ = write!(
            stream,
            "HTTP/1.1 200 X\r\nTransfer-Encoding: chunked\r\n\r\ne\r\ndata: {{\"a\":1}}\n\r\n"
        );
        let _ = stream.read(&mut [0; 1]);
        let _ = gone.send(Instant::now());
    });
    (port, heard, receiver)
}

#[test]
fn closing_breaks_off_what_goes_on_and_lets_nothing_in_until_it_is_opened() {
    let (port, heard, gone) = slow();
    let relay = relay_to(port);
    let streams: Vec<_> =
        (0..3).map(|_| ask(&relay, relay.word(), "/chat/completions", ASKED)).collect();
    (0..3).for_each(|_| drop(heard.recv_timeout(LONG).unwrap()));
    until(&relay, |c| c.running == 3);
    let closed = Instant::now();
    relay.close();
    for _ in 0..3 {
        assert!(gone.recv_timeout(LONG).unwrap() - closed < Duration::from_secs(1));
    }
    streams.into_iter().for_each(|stream| assert!(!all(stream).ends_with("0\r\n\r\n")));
    assert_eq!(until(&relay, |c| c.running == 0).unknown, 3);

    assert!(good(&relay).contains("stopped by the user"));
    assert!(heard.try_recv().is_err());
    relay.open();
    let _again = ask(&relay, relay.word(), "/chat/completions", ASKED);
    heard.recv_timeout(LONG).unwrap();
}

#[test]
fn when_the_program_goes_the_service_is_let_go() {
    let (port, heard, gone) = slow();
    let relay = relay_to(port);
    let stream = ask(&relay, relay.word(), "/chat/completions", ASKED);
    heard.recv_timeout(LONG).unwrap();
    until(&relay, |c| c.running == 1);
    let left = Instant::now();
    drop(stream);
    assert!(gone.recv_timeout(LONG).unwrap() - left < Duration::from_secs(1));
    assert_eq!(until(&relay, |c| c.running == 0).unknown, 1);
}

#[test]
fn when_it_is_dropped_nothing_goes_on_and_the_port_is_free() {
    let (port, heard, gone) = slow();
    let relay = relay_to(port);
    let _stream = ask(&relay, relay.word(), "/chat/completions", ASKED);
    heard.recv_timeout(LONG).unwrap();
    let address = relay.address();
    drop(relay);
    gone.recv_timeout(LONG).unwrap();
    let host = address.strip_prefix("http://").unwrap().strip_suffix("/v1").unwrap().to_owned();
    let begun = Instant::now();
    while TcpStream::connect(&host).is_ok() {
        assert!(begun.elapsed() < LONG);
        thread::sleep(Duration::from_millis(20));
    }
}

/// One that opens a connection and says nothing must not keep the others out.
#[test]
fn a_silent_one_holds_nobody() {
    let (port, _heard) = service(answer(200, GOOD));
    let relay = relay_to(port);
    let host = relay.address();
    let host = host.strip_prefix("http://").unwrap().strip_suffix("/v1").unwrap();
    let _silent: Vec<_> = (0..10).map(|_| TcpStream::connect(host).unwrap()).collect();
    assert!(good(&relay).contains("[DONE]"));
}

/// Ends with the test, also with one that fails.
struct Killed(std::process::Child);

impl Drop for Killed {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Any program of this computer can knock, and go on knocking.
#[test]
fn strangers_that_never_finish_keep_nobody_out() {
    let (port, _heard) = service(answer(200, GOOD));
    let relay = relay_to(port);
    let host = relay.address();
    let host = host.strip_prefix("http://").unwrap().strip_suffix("/v1").unwrap();
    let (address, there) = host.split_once(':').unwrap();
    // Another process: 40 connections, and a letter on each every 0.3 seconds.
    let script = format!(
        "$all = 1..40 | %{{ [Net.Sockets.TcpClient]::new('{address}', {there}) }}; 'here'; \
         while ($true) {{ $all | %{{ try {{ $_.GetStream().WriteByte(65) }} catch {{}} }}; Start-Sleep -Milliseconds 300 }}"
    );
    let other = Command::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe")
        .args(["-NoProfile", "-Command", &script])
        .stdout(std::process::Stdio::piped())
        .spawn();
    let mut other = Killed(other.unwrap());
    let mut said = String::new();
    BufReader::new(other.0.stdout.take().unwrap()).read_line(&mut said).unwrap();
    let came: Vec<_> = (0..5)
        .map(|_| {
            thread::sleep(Duration::from_millis(300));
            good(&relay)
        })
        .collect();
    assert!(said.starts_with("here"), "{said}");
    assert!(came.iter().all(|came| came.contains("[DONE]")), "{came:?}");
}

/// Some services count with each piece. What broke off cost more than the last count that came.
#[test]
fn a_count_of_a_part_is_not_taken_for_the_whole() {
    let (port, _heard) = service(|stream| {
        let _ = write!(
            stream,
            "HTTP/1.1 200 X\r\nContent-Length: 500\r\n\r\ndata: {{\"usage\":{{\"prompt_tokens\":7,\"completion_tokens\":1}}}}\n\n"
        );
    });
    let relay = relay_to(port);
    good(&relay);
    let count = until(&relay, |c| c.running == 0);
    assert_eq!((count.counted, count.unknown), (0, 1));
}

/// What is looked at while it is held is what is answered.
#[test]
fn only_one_that_fits_is_answered() {
    let (port, heard) = service(answer(200, GOOD));
    let relay = relay_to(port);
    assert_eq!(relay.answer_only(&[std::process::id()], |_| false), 0);
    assert!(good(&relay).starts_with("HTTP/1.1 403"));
    assert!(heard.try_recv().is_err());
}

/// OpenCode has tools of its own that begin a conversation in any folder, and it asks nobody first.
#[test]
fn only_our_conversation_and_its_helpers_are_answered() {
    let (port, heard) = service(answer(200, GOOD));
    let relay = relay_to(port);
    let as_who = |who: &str| all(ask_as(&relay, who, relay.word(), "/chat/completions", ASKED));
    let id = |id: &str| format!("X-OpenCode-Session-Id: {id}\r\n");
    let below = |one: &str, of: &str| format!("{}X-OpenCode-Parent-Session-Id: {of}\r\n", id(one));
    let is_good = |answer: String| answer.starts_with("HTTP/1.1 200");

    assert!(is_good(as_who(&below("helper", "ours"))));
    assert!(is_good(as_who(&id("helper"))));
    assert!(is_good(as_who(&below("its-own", "helper"))));
    assert_eq!(relay.strayed(), None);
    relay.answer_for("ours");
    assert!(is_good(as_who(&id("helper"))));
    assert_eq!(heard.try_iter().count(), 4);

    for (who, named) in [
        (id("other"), Some("other")),
        (below("other", "another"), Some("other")),
        (id("Ours"), Some("Ours")),
        (String::new(), None),
        (id("ours") + &id("other"), None),
    ] {
        assert!(as_who(&who).starts_with("HTTP/1.1 403"), "{who}");
        assert_eq!(relay.strayed().as_deref(), named, "{who}");
        assert_eq!(relay.unnamed(), u32::from(who.is_empty()), "{who}");
    }
    // One from before a stop does not end what is started after it.
    as_who(&id("other"));
    relay.close();
    assert_eq!(relay.strayed(), None);
    relay.open();
    relay.answer_for("new");
    assert!(!is_good(as_who(&id("ours"))) && !is_good(as_who(&id("helper"))));
    assert_eq!(heard.try_iter().count(), 0);
    assert_eq!(relay.count().counted, 4);
}

/// OpenCode would let Windows connect to that place before it asks.
#[test]
fn a_call_that_names_a_place_on_the_network_is_held_back() {
    let (port, _heard) = service(answer(
        200,
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c\",\"function\":{\"name\":\"read\",\"arguments\":\"{\\\"path\\\":\\\"//host/share/x\\\"}\"}}]}}]}\n\n\
         data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"tool_calls\"}],\"usage\":{\"prompt_tokens\":1000,\"completion_tokens\":100}}\n\n\
         data: [DONE]\n\n",
    ));
    let relay = relay_to(port);
    let came = good(&relay);
    assert!(came.starts_with("HTTP/1.1 200") && came.ends_with("0\r\n\r\n"), "{came}");
    assert!(!came.contains("host/share") && came.contains("held this back"), "{came}");
    assert!(came.contains("[DONE]"), "{came}");
    let count = until(&relay, |c| c.running == 0);
    assert_eq!((count.counted, count.cost, count.running_at_most), (1, 200_000, 0));
    assert_eq!(relay.held(), [Held::Network("//host/share/x".into())]);
    assert_eq!(relay.held(), []);
}

#[test]
fn a_refusal_that_holds_the_key_is_told_in_our_words() {
    let (port, _heard) =
        service(answer(401, "{\"error\":{\"message\":\"bad: sk-made-up-KEY-222\"}}"));
    let relay = relay_to(port);
    let came = good(&relay);
    assert!(came.starts_with("HTTP/1.1 401") && !came.contains("sk-made"), "{came}");
    assert_eq!(until(&relay, |c| c.running == 0).last_refusal, Some(401));
}

/// Until its end the most of it is known, for a window that goes down meanwhile.
#[test]
fn what_is_on_its_way_has_a_most() {
    let (port, heard, _gone) = slow();
    let relay = relay_to(port);
    let _stream = ask(&relay, relay.word(), "/chat/completions", ASKED);
    heard.recv_timeout(LONG).unwrap();
    let count = until(&relay, |c| c.running == 1);
    assert!(count.running_at_most > 1_000 * 150 + 1_000 * 500, "{count:?}");
    relay.close();
    let after = until(&relay, |c| c.running == 0);
    assert_eq!((after.running_at_most, after.unknown_at_most), (0, count.running_at_most));
}

/// A model on this computer, and a platform that the user typed: another way out, and no line for a key
/// where there is none.
#[test]
fn a_written_address_is_asked_and_without_a_key_none_is_sent() {
    for key in [None, Some(KEY)] {
        let (port, heard) = service(answer(200, GOOD));
        let address = format!("http://127.0.0.1:{port}/api/v1/chat/completions");
        let to = Service::new("Моя", Goal::Written(Address::of(&address).unwrap()));
        let relay = relay_by(to, key, None);
        assert!(good(&relay).contains("[DONE]"));
        let (head, body) = heard.recv_timeout(LONG).unwrap();
        assert!(head.starts_with("POST /api/v1/chat/completions "), "{head}");
        let sent = head.to_ascii_lowercase().contains("authorization:");
        assert_eq!((sent, head.contains(KEY)), (key.is_some(), key.is_some()), "{head}");
        assert!(!head.contains(relay.word()) && !body.contains(relay.word()));
        // The tokens are known and the price is not: nothing is said to be free.
        let count = relay.count();
        assert!(count.counted == 1 && count.into > 0 && count.cost == 0);
        assert_eq!((count.unknown_at_most, count.running_at_most), (0, 0));
    }
}

/// OpenRouter says so when a company breaks off: the status was good.
#[test]
fn an_error_inside_a_good_answer_is_a_refusal_and_none_of_its_calls_goes_on() {
    const BROKEN: &str = concat!(
        r#"data: {"choices":[{"index":0,"delta":{"content":"до тук"}}]}"#,
        "\n\n",
        r#"data: {"choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"id":"a","function":{"name":"shell","arguments":"{}"}}]}}]}"#,
        "\n\n",
        r#"data: {"error":{"code":429,"message":"too much sk-made"},"choices":[{"index":0,"delta":{"content":""},"finish_reason":"error"}]}"#,
        "\n\n",
    );
    let (port, _heard) = service(answer(200, BROKEN));
    let relay = relay_to(port);
    let said = good(&relay);
    assert!(said.contains("до тук") && said.contains(r#""error":{"message":"too much"#), "{said}");
    assert!(!said.contains("shell") && !said.contains("finish_reason"), "{said}");
    let count = relay.count();
    assert_eq!((count.refused, count.last_refusal, count.unknown), (1, Some(429), 0));
}
