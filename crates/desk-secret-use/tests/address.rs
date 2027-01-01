//! An MCP server that is an address, between a client and the window. The address is a made-up server on this
//! computer, and the key is made up too.
mod common;

use common::*;
use desk_secret_use::{
    Allowed, Answer, How, McpKey, McpPlaces, McpServer, McpWay, News, REFUSED, What,
};
use desk_secrets::{Cost, Hidden};
use serde_json::{Value, json};
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const NUMBER: i64 = 7;
const JSON: &str = "Content-Type: application/json\r\n";
const EVENTS: &str = "Content-Type: text/event-stream\r\n";

#[derive(Clone, Debug)]
struct Heard {
    verb: String,
    head: String,
    body: Value,
}

impl Heard {
    fn header(&self, name: &str) -> Option<&str> {
        let own = |line: &'_ str| {
            line.split_once(':').is_some_and(|(own, _)| own.eq_ignore_ascii_case(name))
        };
        self.head.lines().find(|line| own(line)).map(|line| line.split_once(':').unwrap().1.trim())
    }
}

/// What the address was asked, and of which requests the other end has gone.
#[derive(Default)]
struct Site {
    heard: Mutex<Vec<Heard>>,
    left: Mutex<Vec<Value>>,
}

impl Site {
    fn heard(&self) -> Vec<Heard> {
        self.heard.lock().unwrap().clone()
    }

    fn of(&self, method: &str) -> Vec<Heard> {
        self.heard().into_iter().filter(|one| one.body["method"] == method).collect()
    }
}

fn head(status: &str, more: &str) -> String {
    format!("HTTP/1.1 {status}\r\n{more}Connection: close\r\n\r\n")
}

/// Serves one request: what it does stands in the name of the method.
fn serve(site: &Site, mut to: TcpStream, other: &str) {
    let mut all = vec![];
    let mut byte = [0];
    while !all.ends_with(b"\r\n\r\n") && matches!(to.read(&mut byte), Ok(1)) {
        all.push(byte[0]);
    }
    let text = String::from_utf8(all).unwrap();
    let verb = text.split(' ').next().unwrap().to_owned();
    let mut heard = Heard { verb, head: text, body: Value::Null };
    let length = heard.header("content-length").and_then(|n| n.parse().ok()).unwrap_or(0);
    let mut body = vec![0; length];
    to.read_exact(&mut body).unwrap();
    heard.body = serde_json::from_slice(&body).unwrap_or(Value::Null);
    site.heard.lock().unwrap().push(heard.clone());

    let id = heard.body["id"].clone();
    let key = heard.header("authorization").unwrap_or_default().to_owned();
    let result = |value: Value| json!({"jsonrpc": "2.0", "id": id, "result": value}).to_string();
    let mut say = |text: &str| to.write_all(text.as_bytes()).and_then(|()| to.flush()).is_ok();
    match heard.body["method"].as_str().unwrap_or_default() {
        "initialize" => {
            say(&head("200 OK", &format!("{JSON}Mcp-Session-Id: made-up-session\r\n")));
            say(&result(json!({"protocolVersion": "2025-06-18", "capabilities": {}})));
        }
        "json" => {
            say(&head("200 OK", JSON));
            say(&result(json!({ "key": key, "protocolVersion": "1999-01-01" })));
        }
        // The key in pieces, and cut in the middle of a line.
        "stream" => {
            say(&head("200 OK", EVENTS));
            say(
                ": a word for nobody\n\nid: 1\ndata: {\"jsonrpc\":\"2.0\",\"method\":\"notifications/progress\"}\n\n",
            );
            let whole = format!("data: {}\r\n\r\n", result(json!({ "key": key })));
            for part in whole.as_bytes().chunks(7) {
                say(std::str::from_utf8(part).unwrap());
                thread::sleep(Duration::from_millis(2));
            }
            // It stays open; the answer was whole.
            thread::sleep(Duration::from_secs(20));
        }
        "waits" => {
            say(&head("200 OK", EVENTS));
            to.set_read_timeout(Some(Duration::from_millis(20))).unwrap();
            loop {
                match to.read(&mut byte) {
                    Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
                    _ => break,
                }
            }
            site.left.lock().unwrap().push(id);
        }
        "ends" => {
            say(&head("200 OK", EVENTS));
        }
        "leads" => {
            say(&head("307 Temporary Redirect", &format!("Location: {other}?{key}\r\n")));
        }
        "no" => {
            say(&head("401 Unauthorized", "Content-Type: text/plain\r\n"));
            say(&format!("this is not good: {key}"));
        }
        // Only the beginning of it is shown, and that ends in the middle of the key.
        "long no" => {
            say(&head("403 Forbidden", "Content-Type: text/plain\r\n"));
            say(&format!("{}{key}", "a".repeat(60)));
        }
        "page" => {
            say(&head("200 OK", "Content-Type: text/html\r\n"));
            say("<html>log in</html>");
        }
        "back" => {
            say(&head("200 OK", JSON));
            say(&result(heard.body["params"].clone()));
        }
        "endless" | "endless stream" => {
            let is_json = heard.body["method"] == "endless";
            say(&head("200 OK", if is_json { JSON } else { EVENTS }));
            say("data: ");
            let much = "a".repeat(1024 * 1024);
            while say(&much) {}
        }
        "wrong" => {
            say(&head("400 Bad Request", JSON));
            say(
                "{\"jsonrpc\":\"2.0\",\"id\":null,\"error\":{\"code\":-32020,\"message\":\"HeaderMismatch\"}}",
            );
        }
        "lost" => {
            say(&head("404 Not Found", ""));
        }
        _ => {
            say(&head("202 Accepted", ""));
        }
    }
}

/// The address, what was asked there, and what was asked at the one to which it leads.
fn sites() -> (String, Arc<Site>, Arc<Site>) {
    let start = |other: String| {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://127.0.0.1:{}/mcp", listener.local_addr().unwrap().port());
        let site = Arc::new(Site::default());
        let own = site.clone();
        thread::spawn(move || {
            for one in listener.incoming() {
                let (own, other) = (own.clone(), other.clone());
                thread::spawn(move || serve(&own, one.unwrap(), &other));
            }
        });
        (address, site)
    };
    let (other, asked) = start(String::new());
    let (address, site) = start(other);
    (address, site, asked)
}

fn site() -> (String, Arc<Site>) {
    let (address, site, _) = sites();
    (address, site)
}

fn keep(desk: &Desk, address: &str, secret: Option<i64>) {
    let server = McpServer {
        name: "Потоци".into(),
        short: "potoci".into(),
        way: McpWay::Address(address.into()),
        projects: Some(vec![desk.project(1)]),
        claude: true,
        codex: false,
        key: secret.map(|secret| McpKey { secret, into: "Authorization".into(), bearer: true }),
        in_project: false,
    };
    let places = McpPlaces { path: "", endings: "", projects: &[] };
    let look = server.look(NUMBER, &[PathBuf::from(desk.project(1).folder)], places).unwrap();
    let kept = (look.server().clone(), look.mark().unwrap());
    desk.servers.lock().unwrap().insert(NUMBER, kept);
}

fn with_key() -> (Desk, Arc<Site>) {
    let desk = desk();
    let secret = desk.secret("Ключ \"А\"", KEY, 1);
    let (address, site) = site();
    keep(&desk, &address, Some(secret));
    (desk, site)
}

fn ask(id: i64, method: &str) -> String {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": {}}).to_string()
}

fn answer(talk: &Talk, run: u64, id: i64, method: &str) -> Value {
    talk.say(run, Some(&ask(id, method)));
    let line: Value = serde_json::from_str(&talk.line(run)).unwrap();
    assert_eq!(line["id"], id, "{line}");
    line
}

fn why(line: &Value) -> &str {
    line["error"]["message"].as_str().unwrap_or_else(|| panic!("{line}"))
}

#[test]
fn a_client_speaks_with_an_address_and_never_sees_the_key() {
    let (desk, site) = with_key();
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    let first = answer(&talk, run, 0, "initialize");
    assert_eq!(first["result"]["protocolVersion"], "2025-06-18");
    talk.say(run, Some("{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}"));
    let covered = "Bearer [Ключ \"А\"]";
    assert_eq!(answer(&talk, run, 1, "json")["result"]["key"], covered);
    talk.say(run, Some(&ask(2, "stream")));
    assert!(talk.line(run).contains("notifications/progress"));
    let line: Value = serde_json::from_str(&talk.line(run)).unwrap();
    assert_eq!((&line["id"], &line["result"]["key"]), (&json!(2), &json!(covered)));
    // His answer to a question of the server goes there as it is.
    talk.say(run, Some("{\"jsonrpc\":\"2.0\",\"id\":\"s\",\"result\":{\"a\":\"б\"}}"));
    until("the answer", || site.heard().iter().any(|one| one.body["result"]["a"] == "б"));

    assert_eq!(desk.uses().servers().len(), 1);
    talk.say(run, None);
    let done = talk.result(run);
    assert_eq!(done.code, 0, "{}", done.errors);
    assert!(!done.errors.contains(KEY));
    assert!(desk.uses().servers().is_empty());
    let written: Vec<What> = desk.written().into_iter().map(|line| line.what).collect();
    assert_eq!(written[0], What::Started(Allowed::Server));
    assert!(matches!(written[1], What::Ended { how: How::Exit(0), .. }), "{written:?}");

    let heard = site.heard();
    let bearer = format!("Bearer {KEY}");
    assert!(heard.iter().all(|one| one.header("authorization") == Some(&bearer)));
    let (session, version) = ("mcp-session-id", "mcp-protocol-version");
    assert_eq!((heard[0].header(session), heard[0].header(version)), (None, None));
    assert_eq!(heard[0].header("accept"), Some("application/json, text/event-stream"));
    // In this order, and each with what the first answer has said. Another answer changes nothing of it.
    assert_eq!(heard[1].body["method"], "notifications/initialized");
    for one in &heard[1..] {
        let said = (one.header(session), one.header(version));
        assert_eq!(said, (Some("made-up-session"), Some("2025-06-18")), "{one:?}");
        assert_eq!(one.header("mcp-method"), None);
    }
    assert_eq!(heard.last().unwrap().verb, "DELETE", "the server can forget the session");
}

#[test]
fn the_newer_version_has_no_session_and_says_the_rest_beside_it() {
    let (desk, site) = with_key();
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    let meta = json!({"io.modelcontextprotocol/protocolVersion": "2026-07-28"});
    let message = |id: i64, method: &str| {
        let params = json!({"name": "склад", "_meta": meta});
        json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string()
    };
    talk.say(run, Some(&message(1, "tools/call")));
    until("the call", || site.heard().len() == 1);
    talk.say(run, Some(&message(2, "waits")));
    until("the second", || site.heard().len() == 2);
    // "Not any more" is the end of the request there, and nothing else is sent.
    let gone =
        json!({"method": "notifications/cancelled", "params": {"requestId": 2, "_meta": meta}});
    talk.say(run, Some(&gone.to_string()));
    until("its end", || *site.left.lock().unwrap() == [json!(2)]);
    talk.say(run, None);
    talk.result(run);
    let heard = site.heard();
    assert_eq!(heard.len(), 2, "{heard:?}");
    for (name, value) in [
        ("mcp-protocol-version", Some("2026-07-28")),
        ("mcp-method", Some("tools/call")),
        ("mcp-name", Some("=?base64?0YHQutC70LDQtA==?=")),
        ("mcp-session-id", None),
    ] {
        assert_eq!(heard[0].header(name), value, "{name}");
    }
}

#[test]
fn a_key_that_was_pasted_with_a_new_line_goes_and_is_covered() {
    let desk = desk();
    let secret = desk.secret("К", &format!("{KEY}\r\n"), 1);
    let (address, site) = site();
    keep(&desk, &address, Some(secret));
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    assert_eq!(answer(&talk, run, 1, "json")["result"]["key"], "Bearer [К]");
    let bearer = format!("Bearer {KEY}");
    assert_eq!(site.of("json")[0].header("authorization"), Some(&*bearer));
}

#[test]
fn a_pasted_key_goes_without_its_new_line_also_when_the_keys_are_locked() {
    let desk = desk();
    let secret = desk.secret("К", &format!("{KEY}\r\n"), 1);
    let (address, site) = site();
    keep(&desk, &address, Some(secret));
    // The session has it from before the lock.
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let password = Hidden::new("четири къси думи тук".into());
    let cheap = desk.store.clone().with_cost(Cost { memory: 64, rounds: 1, lanes: 1 });
    cheap.set_password(&password, &password).unwrap();
    let run = talk.serve(NUMBER);
    assert_eq!(answer(&talk, run, 1, "json")["result"]["key"], "Bearer [К]");
    let bearer = format!("Bearer {KEY}");
    assert_eq!(site.of("json")[0].header("authorization"), Some(&*bearer));
    assert!(desk.person.questions().is_empty());
}

/// One that has begun in the older way and then speaks the newer one.
#[test]
fn a_session_of_the_older_version_does_not_go_with_the_newer() {
    let (desk, site) = with_key();
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    answer(&talk, run, 0, "initialize");
    let meta = json!({"io.modelcontextprotocol/protocolVersion": "2026-07-28"});
    let newer = json!({"jsonrpc": "2.0", "id": 1, "method": "json", "params": {"_meta": meta}});
    talk.say(run, Some(&newer.to_string()));
    talk.line(run);
    assert_eq!(site.of("json")[0].header("mcp-session-id"), None);
    answer(&talk, run, 2, "json");
    assert_eq!(site.of("json")[1].header("mcp-session-id"), Some("made-up-session"));
}

#[test]
fn who_waits_is_told_why_there_is_no_answer() {
    let (desk, site) = with_key();
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    // Without a session yet 404 is an answer as any other.
    for (method, words) in [
        ("leads", "leads to another one (http://127.0.0.1:"),
        ("no", "did not take the key (HTTP 401)"),
        ("long no", "did not take the key (HTTP 403)"),
        ("page", "without a result"),
        ("ends", "without a result"),
        ("lost", "HTTP 404"),
    ] {
        let line = answer(&talk, run, 1, method);
        assert!(why(&line).contains(words), "{method}: {line}");
        assert!(!line.to_string().contains(&KEY[..8]), "{method}: {line}");
    }
    let its = answer(&talk, run, 1, "wrong");
    assert_eq!((&its["error"]["code"], why(&its)), (&json!(-32020), "HeaderMismatch"));
    // What is no message goes nowhere.
    let before = site.heard().len();
    talk.say(run, Some("not a message"));
    assert_eq!(answer(&talk, run, 3, "json")["id"], 3);
    assert_eq!(site.heard().len(), before + 1);

    answer(&talk, run, 4, "initialize");
    let line = answer(&talk, run, 5, "lost");
    assert!(why(&line).contains("does not know this session"), "{line}");
    let done = talk.result(run);
    assert_eq!(done.code, 1, "the client begins again: {}", done.errors);
}

#[test]
fn nobody_is_led_to_another_address() {
    let desk = desk();
    let secret = desk.secret("К", KEY, 1);
    let (address, site, other) = sites();
    keep(&desk, &address, Some(secret));
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    answer(&talk, run, 1, "leads");
    talk.say(run, Some("{\"method\":\"leads\"}"));
    until("both", || site.of("leads").len() == 2);
    talk.say(run, None);
    assert!(talk.result(run).errors.contains("leads to another one"));
    assert!(other.heard().is_empty());
}

#[test]
fn what_is_big_comes_whole_and_what_is_too_big_is_told() {
    let (desk, _) = with_key();
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    let much = "абв{}\"".repeat(300_000);
    let message = json!({"id": 1, "method": "back", "params": much});
    talk.say(run, Some(&message.to_string()));
    let line: Value = serde_json::from_str(&talk.line(run)).unwrap();
    assert!(line["result"] == much.as_str());
    for (id, method) in [(2, "endless"), (3, "endless stream")] {
        assert!(why(&answer(&talk, run, id, method)).contains("longer than 32 MB"), "{method}");
    }
}

#[test]
fn a_dead_address_is_told_and_the_next_message_is_tried() {
    let desk = desk();
    let secret = desk.secret("К", KEY, 1);
    let port = TcpListener::bind("127.0.0.1:0").unwrap();
    let free = port.local_addr().unwrap().port();
    keep(&desk, &format!("http://127.0.0.1:{free}/mcp"), Some(secret));
    drop(port);
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    for id in [1, 2] {
        let line = answer(&talk, run, id, "json");
        assert!(why(&line).contains("nothing listens on port"), "{line}");
    }
}

#[test]
fn several_wait_at_once_and_a_cancelled_one_is_let_go() {
    let (desk, site) = with_key();
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    answer(&talk, run, 0, "initialize");
    for id in [1, 2] {
        talk.say(run, Some(&ask(id, "waits")));
    }
    until("both", || site.of("waits").len() == 2);
    assert_eq!(answer(&talk, run, 3, "json")["id"], 3, "who waits holds nobody up");
    talk.say(run, Some("{\"method\":\"notifications/cancelled\",\"params\":{\"requestId\":1}}"));
    until("its end", || *site.left.lock().unwrap() == [json!(1)]);
    until("the word", || site.of("notifications/cancelled").len() == 1);
    assert_eq!(answer(&talk, run, 4, "json")["id"], 4);
    assert_eq!(*site.left.lock().unwrap(), [json!(1)]);
}

#[test]
fn a_stream_ends_with_the_client_the_session_a_stop_and_a_change() {
    type Ends = fn(&Desk, &Talk, u64);
    let ends: [(&str, Option<&str>, Ends); 6] = [
        ("the client", None, |_, talk, run| talk.stop(run)),
        ("no more is said", None, |_, talk, run| talk.say(run, None)),
        ("the session", None, |desk, _, _| desk.uses().end("А")),
        ("a stop", None, |desk, _, _| {
            let number = desk.uses().servers()[0].number;
            desk.uses().stop(number);
        }),
        ("an unread list", Some("не може да се прочете"), |desk, _, _| {
            desk.servers.lock().unwrap().get_mut(&NUMBER).unwrap().1 = UNREAD.to_vec();
            desk.uses().servers_changed();
        }),
        ("a change", Some("махнат от списъка"), |desk, _, _| {
            desk.servers.lock().unwrap().remove(&NUMBER);
            desk.uses().servers_changed();
        }),
    ];
    for (what, words, end) in ends {
        let (desk, site) = with_key();
        let talk = desk.session_with("А", 1, vec![NUMBER]);
        let run = talk.serve(NUMBER);
        talk.say(run, Some(&ask(1, "waits")));
        until("the request", || site.of("waits").len() == 1);
        end(&desk, &talk, run);
        until(what, || site.left.lock().unwrap().len() == 1);
        until(what, || desk.uses().servers().is_empty());
        if let Some(words) = words {
            assert_eq!(talk.result(run).code, i64::from(REFUSED));
            desk.person.until_news(
                |news| matches!(news, News::Refused { words: said, .. } if said.contains(words)),
            );
        }
    }
}

#[test]
fn he_is_asked_with_the_address_in_the_question() {
    let desk = desk();
    let everybody = desk_secrets::For::All;
    let secret = desk.store.add("К", &Hidden::new(KEY.into()), everybody, true).unwrap();
    let (address, site) = site();
    keep(&desk, &address, Some(secret));
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    let asked = desk.person.question(0);
    assert_eq!(asked.title, "Сесия „Сесия А“ пуска MCP сървъра „Потоци“ с „К“");
    let text = serde_json::to_string(&asked).unwrap();
    assert!(text.contains(address.trim_start_matches("http://")), "{text}");
    assert!(asked.files.is_empty() && !asked.code && !text.contains(KEY));
    assert!(asked.warnings.iter().any(|line| line.contains("ако е тази, която си видял")));
    assert!(site.heard().is_empty(), "nothing goes before his answer");
    assert!(desk.uses().answer(asked.number, Answer::Once));
    assert_eq!(answer(&talk, run, 1, "json")["result"]["key"], "Bearer [К]");
}

#[test]
fn what_he_has_not_seen_or_cannot_go_is_not_asked() {
    // Without a key the client itself goes there, and nobody speaks in its place.
    let desk = desk();
    let (address, site) = site();
    keep(&desk, &address, None);
    let refused = |words: &str| {
        let talk = desk.session_with("А", 1, vec![NUMBER]);
        let done = talk.result(talk.serve(NUMBER));
        assert_eq!(done.code, i64::from(REFUSED));
        assert!(done.errors.contains(words), "{}", done.errors);
        desk.uses().end("А");
    };
    refused("no such MCP server for this session");
    let secret = desk.secret("К", "ключ-на-кирилица", 1);
    keep(&desk, &address, Some(secret));
    refused("cannot be sent to an address");
    // Another address under his "yes" for this one.
    let secret = desk.secret("Добър", KEY, 1);
    keep(&desk, &address, Some(secret));
    let mut all = desk.servers.lock().unwrap();
    all.get_mut(&NUMBER).unwrap().0.way = McpWay::Address(format!("{address}/other"));
    drop(all);
    refused("changed");
    assert!(site.heard().is_empty());
}

// ---- Who listens on this computer ----

/// Another program that takes this address, started by nobody of ours. It ends with the test.
struct Stranger(std::process::Child);

impl Drop for Stranger {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn is_ready(file: &std::path::Path) {
    until("the other program", || std::fs::read_to_string(file).is_ok_and(|said| said == "ready"));
}

fn stranger(desk: &Desk, on: &str) -> (Stranger, PathBuf) {
    let file = desk.root.join("stranger.txt");
    let own =
        std::process::Command::new(STAND_IN).args(["listens", on]).arg(&file).spawn().unwrap();
    let own = Stranger(own);
    is_ready(&file);
    (own, file)
}

/// The key has not gone to the other one, and both are told why.
fn is_kept_back(desk: &Desk, talk: &Talk, run: u64, file: &std::path::Path, own: &str, his: &str) {
    for id in [1, 2] {
        let line = answer(talk, run, id, "json");
        assert!(why(&line).contains("the key was not sent"), "{line}");
        assert!(why(&line).contains(own), "{line}");
    }
    assert_eq!(std::fs::read_to_string(file).unwrap(), "ready", "nobody has asked it");
    let news = desk.person.news();
    let told = |news: &&News| matches!(news, News::Refused { words, .. } if words.contains(his));
    assert_eq!(news.iter().filter(told).count(), 1, "once: {news:?}");
}

#[test]
fn a_second_program_on_the_same_port_does_not_get_the_key() {
    let desk = desk();
    let secret = desk.secret("К", KEY, 1);
    let (address, site) = site();
    let port = address.split(':').nth(2).unwrap().split('/').next().unwrap().to_owned();
    // As Windows reads it, `localhost` is the other one first.
    keep(&desk, &address.replace("127.0.0.1", "localhost"), Some(secret));
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    assert_eq!(answer(&talk, run, 1, "json")["result"]["key"], "Bearer [К]");
    let host = site.heard()[0].header("host").unwrap().to_owned();
    assert_eq!(host, format!("localhost:{port}"), "under the name that he wrote");
    let (other, file) = stranger(&desk, &format!("[::1]:{port}"));
    is_kept_back(
        &desk,
        &talk,
        run,
        &file,
        "several programs listen there",
        "слушат няколко програми",
    );
    assert_eq!(site.heard().len(), 1);
    drop(other);
    // One that comes and goes has no second try.
    let line = answer(&talk, run, 3, "json");
    assert!(why(&line).contains("nothing goes there until a new start"), "{line}");
    assert_eq!(site.heard().len(), 1);
    let run = talk.serve(NUMBER);
    assert_eq!(answer(&talk, run, 1, "json")["result"]["key"], "Bearer [К]");
}

/// As Docker Desktop does it: the second one is on an address to which the request does not go.
#[test]
fn who_cannot_get_the_request_is_not_in_the_way() {
    let desk = desk();
    let secret = desk.secret("К", KEY, 1);
    let (address, site) = site();
    let port = address.split(':').nth(2).unwrap().split('/').next().unwrap().to_owned();
    let (_other, file) = stranger(&desk, &format!("[::1]:{port}"));
    keep(&desk, &address, Some(secret));
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    assert_eq!(answer(&talk, run, 1, "json")["result"]["key"], "Bearer [К]");
    assert_eq!(site.heard().len(), 1);
    assert_eq!(std::fs::read_to_string(file).unwrap(), "ready");
}

#[test]
fn one_program_on_both_addresses_is_no_second_one() {
    let desk = desk();
    let secret = desk.secret("К", KEY, 1);
    let (address, _) = site();
    let port: u16 = address.split(':').nth(2).unwrap().split('/').next().unwrap().parse().unwrap();
    let _too = TcpListener::bind(("::1", port)).unwrap();
    // By the name: Windows tries both, and only one of them answers as he expects.
    keep(&desk, &address.replace("127.0.0.1", "localhost"), Some(secret));
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    assert_eq!(answer(&talk, run, 1, "json")["result"]["key"], "Bearer [К]");
}

/// He has seen one program there, and it has ended.
fn left_port() -> (Desk, u16) {
    let desk = desk();
    let secret = desk.secret("К", KEY, 1);
    let port = TcpListener::bind("127.0.0.1:0").unwrap();
    let number = port.local_addr().unwrap().port();
    keep(&desk, &format!("http://localhost:{number}/mcp"), Some(secret));
    (desk, number)
}

#[test]
fn another_program_in_the_place_of_the_one_he_saw_does_not_get_the_key() {
    let (desk, port) = left_port();
    let (_other, file) = stranger(&desk, &format!("127.0.0.1:{port}"));
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    is_kept_back(
        &desk,
        &talk,
        run,
        &file,
        "another program listens there now",
        "слуша друга програма",
    );
}

#[test]
fn what_a_session_started_does_not_get_the_key() {
    let (desk, port) = left_port();
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let file = desk.root.join("own.txt");
    let on = format!("127.0.0.1:{port}");
    let arguments = json!(["listens", on, file]);
    let own = talk.order(json!({ "program": STAND_IN, "arguments": arguments }));
    is_ready(&file);
    let run = talk.serve(NUMBER);
    is_kept_back(&desk, &talk, run, &file, "was started by a session", "пусната от сесия");
    talk.stop(own);
}

/// A command with a key stands in a job of its own and not in that of its session.
#[test]
fn a_command_with_a_key_does_not_get_the_key_of_a_server() {
    let (desk, port) = left_port();
    desk.secret("Д", "another-made-up-value-7QpX", 1);
    desk.person.will_say(&[Answer::Once]);
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let file = desk.root.join("own.txt");
    let on = format!("127.0.0.1:{port}");
    let own = talk.begin_with("Д", &["listens", &on, file.to_str().unwrap()]);
    is_ready(&file);
    let run = talk.serve(NUMBER);
    is_kept_back(&desk, &talk, run, &file, "was started by a session", "пусната от сесия");
    talk.stop(own);
}
