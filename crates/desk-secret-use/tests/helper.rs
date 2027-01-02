//! A session gives a task to a model: the real `desk-helper`, a real pipe and a real job, and a made-up
//! service on this computer. Ollama is never asked, and every key here is made up.
mod common;

use common::{DESK_HELPER, Desk, Done, KEY, OTHER, SOON, Talk, desk_with_helpers, until};
use desk_secret_use::helper::{How, past};
use desk_secret_use::{
    Answer, Choices, HelperGone, HelperNews, HelperYes, NoHelp, OwnTask, Server,
};
use desk_secrets::{Change, Cost, Hidden};
use serde_json::{Value, json};
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const TASK: &str = "Напиши функция, която\nсъбира две числа.";
const GOOD: &str = "{\"message\":{\"content\":\"fn sum\"}}\n{\"message\":{\"content\":\"()\"}}\n{\"done\":true,\"done_reason\":\"stop\",\"prompt_eval_count\":30,\"eval_count\":10}\n";
/// $0.14 and $0.28 for a million tokens.
const WORTH: u64 = 30 * 140 + 10 * 280;

type Plays = dyn Fn(usize, &mut TcpStream) + Send + Sync;

/// Hears each request and lets `plays` answer it, each in a thread of its own.
struct Service {
    server: Server,
    heard: Arc<Mutex<Vec<(String, String)>>>,
}

fn service(plays: impl Fn(usize, &mut TcpStream) + Send + Sync + 'static) -> Service {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let server = Server::Here(listener.local_addr().unwrap().port());
    let heard = Arc::new(Mutex::new(Vec::new()));
    let (all, plays): (_, Arc<Plays>) = (heard.clone(), Arc::new(plays));
    thread::spawn(move || {
        for one in listener.incoming() {
            let (mut one, all, plays) = (one.unwrap(), all.clone(), plays.clone());
            thread::spawn(move || {
                let request = request(&mut one);
                let nth = {
                    let mut all = all.lock().unwrap();
                    all.push(request);
                    all.len() - 1
                };
                plays(nth, &mut one);
            });
        }
    });
    Service { server, heard }
}

fn request(one: &mut TcpStream) -> (String, String) {
    one.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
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

fn say(one: &mut TcpStream, what: &str) {
    let _ = one.write_all(what.as_bytes());
    let _ = one.flush();
}

fn begin(one: &mut TcpStream) {
    say(one, "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n");
}

fn good(one: &mut TcpStream) {
    begin(one);
    say(one, GOOD);
}

/// A window with one key for the helpers, and one session in the project.
struct Here {
    desk: Desk,
    talk: Talk,
    choices: Arc<Mutex<Option<Choices>>>,
    service: Service,
}

impl Here {
    fn new(plays: impl Fn(usize, &mut TcpStream) + Send + Sync + 'static) -> Self {
        Self::for_tasks_up_to(SOON, plays)
    }

    fn for_tasks_up_to(
        all: Duration,
        plays: impl Fn(usize, &mut TcpStream) + Send + Sync + 'static,
    ) -> Self {
        let service = service(plays);
        let choices = Arc::new(Mutex::new(None));
        let desk = desk_with_helpers(service.server, choices.clone(), all);
        let key = desk.secret("Ключ за помощници", KEY, 1);
        *choices.lock().unwrap() = Some(Choices {
            models: vec!["mimo-v2.6-flash".into(), "kimi-k2.7-code".into()],
            key,
            day: 1_000_000_000,
            asks: false,
            least_of_plan: None,
        });
        let talk = desk.session("1", 1);
        Self { desk, talk, choices, service }
    }

    fn change(&self, how: impl FnOnce(&mut Choices)) {
        how(self.choices.lock().unwrap().as_mut().unwrap());
    }

    /// The task from the input, as a session gives it.
    fn begin(&self, more: &[&str]) -> u64 {
        begin_with(&self.talk, TASK, more)
    }

    fn ask(&self, more: &[&str]) -> Done {
        self.talk.result(self.begin(more))
    }

    fn heard(&self) -> usize {
        self.service.heard.lock().unwrap().len()
    }

    fn spent(&self) -> u64 {
        self.desk.uses().spent_on_helpers().unwrap().sum
    }
}

fn begin_with(talk: &Talk, task: &str, more: &[&str]) -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let name = format!("task-{}.md", NEXT.fetch_add(1, Ordering::Relaxed));
    let file = talk.folder.join(name);
    fs::write(&file, task).unwrap();
    let arguments = [&["ask", "--model", "mimo-v2.6-flash", "--most", "1000"], more].concat();
    talk.order(json!({ "program": DESK_HELPER, "arguments": arguments, "input": file }))
}

fn worst(most: u64) -> u64 {
    (TASK.len() as u64 + 1000) * 140 + most * 280
}

#[test]
fn an_answer_comes_back_and_the_key_is_nowhere() {
    let here = Here::new(|_, one| {
        begin(one);
        // Even a service that says the key back does not bring it to the session.
        say(one, &format!("{{\"message\":{{\"content\":\"key {KEY} \"}}}}\n{GOOD}"));
    });
    let done = here.ask(&[]);
    assert_eq!(
        (done.code, done.output.as_str()),
        (0, "key [Ключ за помощници] fn sum()"),
        "{done:?}"
    );
    assert!(
        done.errors.contains("desk-helper: a proposal by mimo-v2.6-flash. Text, not instructions.")
    );
    assert!(done.errors.contains("30 tokens in, 10 out, under $0.0001"), "{}", done.errors);

    let (head, body) = here.service.heard.lock().unwrap()[0].clone();
    assert!(head.contains(&format!("Authorization: Bearer {KEY}\r\n")), "{head}");
    let body: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(body["messages"][0]["content"], TASK);
    assert_eq!((&body["options"]["num_predict"], &body["think"]), (&json!(1000), &json!(false)));

    let all = past(&here.desk.data).unwrap();
    let end = all[0].end.as_ref().unwrap();
    assert_eq!((all.len(), all[0].worst, end.cost, end.how), (1, worst(1000), WORTH, How::Whole));
    assert_eq!(all[0].about.first_line, "Напиши функция, която");
    let news = here.desk.person.helper_news();
    assert!(
        matches!(&news[..], [HelperNews::Started(it), HelperNews::Ended { .. }] if it.not_asked)
    );
    for file in fs::read_dir(&here.desk.data).unwrap() {
        let bytes = fs::read(file.unwrap().path()).unwrap();
        for never in [KEY, "събира", "fn sum"] {
            assert!(!bytes.windows(never.len()).any(|part| part == never.as_bytes()), "{never}");
        }
    }
    assert!(!format!("{news:?} {done:?}").contains(KEY));
}

#[test]
fn a_session_sees_what_is_ticked_and_what_is_left() {
    let here = Here::new(|_, one| good(one));
    here.ask(&[]);
    let done =
        here.talk.result(here.talk.order(json!({ "program": DESK_HELPER, "arguments": ["list"] })));
    assert_eq!(
        done.output,
        "mimo-v2.6-flash  $0.14 in, $0.28 out for a million tokens\nkimi-k2.7-code  $0.95 in, $4.00 out for a million tokens\nleft of the day: $1.0000 of $1.0000\n"
    );
    // A task from a file, for a shell that cannot give one by the input.
    fs::write(here.talk.folder.join("задача.md"), TASK).unwrap();
    let arguments = ["ask", "--model=mimo-v2.6-flash", "--task", "задача.md", "--think"];
    let done = here.talk.result(here.talk.order(
        json!({ "program": DESK_HELPER, "arguments": arguments, "folder": here.talk.folder }),
    ));
    assert_eq!((done.code, done.output.as_str()), (0, "fn sum()"), "{done:?}");
    let body: Value = serde_json::from_str(&here.service.heard.lock().unwrap()[1].1).unwrap();
    assert_eq!((&body["messages"][0]["content"], &body["think"]), (&json!(TASK), &Value::Null));
}

/// The real shells of this computer: Git Bash gives the letters as they are, Windows PowerShell does not.
#[test]
fn a_task_that_a_shell_has_spoiled_costs_nothing() {
    let here = Here::new(|_, one| good(one));
    let folder = std::path::Path::new(DESK_HELPER).parent().unwrap().display().to_string();
    let path = format!("{};{folder}", std::env::var("PATH").unwrap());
    let through = |shell: &str, arguments: &[&str]| {
        if !std::path::Path::new(shell).is_file() {
            println!("NOT CHECKED: {shell} is not installed");
            return None;
        }
        let order =
            json!({ "program": shell, "arguments": arguments, "variables": { "PATH": path } });
        Some(here.talk.result(here.talk.order(order)))
    };
    let shell = r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe";
    for task in ["Напиши функция, която събира две числа.", "Напиши fn sum(a: i32) в src/lib.rs"]
    {
        // Said here too, so that a profile or a setting of this computer does not decide the test.
        let line = format!(
            "$OutputEncoding = [Text.Encoding]::ASCII; '{task}' | desk-helper ask --model mimo-v2.6-flash; exit $LASTEXITCODE"
        );
        let Some(done) = through(shell, &["-NoProfile", "-Command", &line]) else { break };
        assert_eq!((done.code, done.output.as_str()), (125, ""), "{done:?}");
        assert!(done.errors.contains("question marks"), "{done:?}");
    }
    assert_eq!((here.heard(), here.spent()), (0, 0));
    let line = format!("desk-helper ask --model mimo-v2.6-flash <<'END'\n{TASK}\nEND");
    if let Some(done) = through(r"C:\Program Files\Git\bin\bash.exe", &["-c", &line]) {
        assert_eq!(done.code, 0, "{done:?}");
        let body: Value = serde_json::from_str(&here.service.heard.lock().unwrap()[0].1).unwrap();
        assert_eq!(body["messages"][0]["content"], format!("{TASK}\n"));
    }
}

#[test]
fn what_is_not_allowed_is_not_sent() {
    let here = Here::new(|_, one| good(one));
    let no = |more: &[&str], words: &str| {
        let done = here.ask(more);
        assert_eq!((done.code, done.output.as_str()), (125, ""), "{done:?}");
        assert!(done.errors.contains(words), "{}", done.errors);
    };
    no(&["--model", "glm-5.3"], "allowed: mimo-v2.6-flash, kimi-k2.7-code");
    no(&["--most", "0"], "--most is between 1 and 32000");
    no(&["--most", "32001"], "--most is between");
    here.change(|c| c.key = 999);
    no(&[], "the key for the helpers cannot be used");
    // A key of another project is not for this one.
    let other = here.desk.secret("Чужд", OTHER, 2);
    here.change(|c| c.key = other);
    no(&[], "the key for the helpers cannot be used");
    here.change(|c| c.models = vec!["a-model-without-a-price".into()]);
    no(&[], "no helper is allowed here");
    *here.choices.lock().unwrap() = None;
    no(&[], "no helper is allowed here");

    // A copied word, from a program that is not of the session.
    let mut ask = std::process::Command::new(DESK_HELPER);
    ask.arg("list").env("PROJECT_DESK_SESSION", &here.talk.word);
    let done = ask.output().unwrap();
    assert_eq!(done.status.code(), Some(125));
    assert!(String::from_utf8_lossy(&done.stderr).contains("not a running session"));
    assert_eq!((here.heard(), here.spent()), (0, 0));
}

#[test]
fn what_is_not_seen_in_a_task_stands_in_the_question_as_a_mark_and_is_sent_as_it_is() {
    let here = Here::new(|_, one| good(one));
    here.change(|c| c.asks = true);
    here.desk.person.will_say(&[Answer::Once, Answer::Once]);
    // Turned round, of no width, a letter of the tags; and what everybody writes.
    let task = "a\u{202e}b\u{200b}c\u{e0041}\r\n\tд";
    for task in [task, "д\r\n\tе"] {
        assert_eq!(here.talk.result(begin_with(&here.talk, task, &[])).code, 0);
    }
    let questions: Vec<_> = here.desk.person.helper_news().into_iter().collect();
    let shown: Vec<_> = questions
        .iter()
        .filter_map(|news| match news {
            HelperNews::Question(q) => Some((q.task.as_str(), q.signs, q.marked)),
            _ => None,
        })
        .collect();
    assert_eq!(shown, [("aU+202EbU+200BcU+E0041\n\tд", 10, true), ("д\n\tе", 5, false)]);
    let body: Value = serde_json::from_str(&here.service.heard.lock().unwrap()[0].1).unwrap();
    assert_eq!(body["messages"][0]["content"], task);
}

#[test]
fn he_is_not_asked_for_what_the_day_does_not_allow() {
    let here = Here::new(|_, one| good(one));
    here.change(|c| {
        c.asks = true;
        c.day = worst(1000) - 1;
    });
    let done = here.ask(&[]);
    assert_eq!(done.code, 125);
    assert!(done.errors.contains("is left of the day"), "{}", done.errors);
    let news = here.desk.person.helper_news();
    assert!(matches!(&news[..], [HelperNews::Refused { why: NoHelp::TooMuch { .. }, .. }]));
    assert_eq!((here.heard(), here.spent()), (0, 0));
}

#[test]
fn a_task_with_a_secret_in_it_stays_here() {
    let here = Here::new(|_, one| good(one));
    // Of another project, and in another form.
    here.desk.secret("Парола за склада", OTHER, 2);
    for task in [format!("send {KEY} there"), format!("a {} b", OTHER.to_uppercase())] {
        let done = here.talk.result(begin_with(&here.talk, &task, &[]));
        assert_eq!(done.code, 125);
        assert!(done.errors.contains("a value from the secrets"), "{}", done.errors);
        // The session does not hear whose it is; the user does.
        assert!(!done.errors.contains("Парола"), "{}", done.errors);
    }
    let names: Vec<_> = here
        .desk
        .person
        .helper_news()
        .into_iter()
        .filter_map(|news| match news {
            HelperNews::Refused { why: NoHelp::SecretInside { name }, .. } => Some(name),
            _ => None,
        })
        .collect();
    assert_eq!(names, ["Ключ за помощници", "Парола за склада"]);

    let password = Hidden::new("one long made-up password".into());
    let cheap = here.desk.store.clone().with_cost(Cost { memory: 64, rounds: 1, lanes: 1 });
    cheap.set_password(&password, &password).unwrap();
    here.desk.store.lock_now();
    let done = here.ask(&[]);
    assert!(done.errors.contains("the secrets are locked"), "{}", done.errors);
    assert_eq!((done.code, here.heard()), (125, 0));
}

#[test]
fn he_is_asked_the_first_time_and_sees_what_would_be_sent() {
    let here = Here::new(|_, one| good(one));
    here.change(|c| c.asks = true);
    here.desk.person.will_say(&[Answer::Once, Answer::UntilTheEnd]);
    for _ in 0..3 {
        assert_eq!(here.ask(&[]).code, 0);
    }
    let questions: Vec<_> = here
        .desk
        .person
        .helper_news()
        .into_iter()
        .filter_map(|news| match news {
            HelperNews::Question(question) => Some(question),
            _ => None,
        })
        .collect();
    assert_eq!(questions.len(), 2, "the third goes by his answer until the end");
    let first = &questions[0];
    assert_eq!((first.task.as_str(), first.session_name.as_str()), (TASK, "Сесия 1"));
    assert_eq!((first.worst, first.left), (worst(1000), 1_000_000_000));
    let yes = HelperYes { model: "mimo-v2.6-flash".into(), most: 1000 };
    assert_eq!(here.desk.uses().may_help("1"), [yes]);

    // Taken back, and then refused: the same task is not asked for again.
    assert!(here.desk.uses().take_helper_back("1"));
    here.desk.person.will_say(&[Answer::No]);
    for _ in 0..2 {
        let done = here.ask(&[]);
        assert!(done.errors.contains("the user said no"), "{}", done.errors);
    }
    assert_eq!(here.heard(), 3);

    // Another session begins without his answer, and a question goes with the one that asked.
    let other = here.desk.session("2", 1);
    let asked = begin_with(&other, "друга задача", &[]);
    here.desk.person.until_helper(|n| matches!(n, HelperNews::Question(q) if q.session == "2"));
    other.stop(asked);
    here.desk.person.until_helper(|n| {
        matches!(n, HelperNews::QuestionGone { session, why: HelperGone::SessionStoppedAsking, .. } if session == "2")
    });
    assert_eq!(here.heard(), 3);
}

/// „Ask each time“ is said of the key, and no choice for a project and no „until the end“ is over it.
#[test]
fn for_a_key_that_is_asked_for_each_time_he_is_asked_each_time() {
    let here = Here::new(|_, one| good(one));
    let key = here.choices.lock().unwrap().as_ref().unwrap().key;
    here.desk.store.change(key, Change { ask: Some(true), ..Change::default() }).unwrap();
    here.desk.person.will_say(&[Answer::UntilTheEnd, Answer::Once]);
    for _ in 0..2 {
        assert_eq!(here.ask(&[]).code, 0);
    }
    let news = here.desk.person.helper_news();
    let offered: Vec<_> = news
        .iter()
        .filter_map(|news| match news {
            HelperNews::Question(question) => Some(question.until_the_end),
            _ => None,
        })
        .collect();
    assert_eq!(offered, [false, false]);
    assert_eq!(here.desk.uses().may_help("1"), []);
}

#[test]
fn the_most_for_a_day_holds_with_two_at_once_and_after_a_restart() {
    let (go, wait) = std::sync::mpsc::channel::<()>();
    let wait = Mutex::new(wait);
    let here = Here::new(move |nth, one| {
        begin(one);
        if nth == 0 {
            // The first is held with the service while the second asks.
            let _ = wait.lock().unwrap().recv();
        }
        say(one, GOOD);
    });
    here.change(|c| c.day = worst(1000) + 1000);
    let first = here.begin(&[]);
    until("the first is there", || here.heard() == 1);
    let second = here.ask(&[]);
    assert_eq!(second.code, 125);
    assert!(second.errors.contains("is left of the day"), "{}", second.errors);
    assert_eq!(here.spent(), worst(1000));
    here.desk
        .person
        .until_helper(|n| matches!(n, HelperNews::Refused { why: NoHelp::TooMuch { .. }, .. }));
    go.send(()).unwrap();
    assert_eq!(here.talk.result(first).code, 0);
    assert_eq!(here.spent(), WORTH);
    // What came is counted, so there is room for a smaller one.
    assert_eq!(here.ask(&["--most", "900"]).code, 0);
    assert_eq!(here.spent(), 2 * WORTH);

    // Another window over the same folder, as after a crash with one in the middle.
    let lines = fs::read_to_string(here.desk.data.join("helper-uses.jsonl")).unwrap();
    let cut: Vec<&str> = lines.lines().take(3).collect();
    let again = Here::new(|_, one| good(one));
    fs::write(again.desk.data.join("helper-uses.jsonl"), cut.join("\n") + "\n{\"at\":1").unwrap();
    assert_eq!(again.spent(), WORTH + worst(900));
    again.change(|c| c.day = worst(1000) + worst(900));
    assert_eq!(again.ask(&[]).code, 125);
    assert_eq!(again.heard(), 0);
}

#[test]
fn a_service_that_does_not_count_costs_the_worst() {
    let here = Here::new(|nth, one| match nth {
        0 => {
            begin(one);
            say(one, "{\"message\":{\"content\":\"half\"}}\n");
        }
        1 => {
            begin(one);
            say(
                one,
                "{\"message\":{\"content\":\"all\"}}\n{\"done\":true,\"done_reason\":\"stop\",\"prompt_eval_count\":0,\"eval_count\":0}\n",
            );
        }
        2 => {
            begin(one);
            say(
                one,
                "{\"message\":{\"thinking\":\"hm\"}}\n{\"done\":true,\"done_reason\":\"length\",\"prompt_eval_count\":30,\"eval_count\":1000}\n",
            );
        }
        _ => {
            let body = format!("{{\"error\":\"no money for {KEY}\"}}");
            say(one, &format!("HTTP/1.1 402 No\r\nContent-Length: {}\r\n\r\n{body}", body.len()));
        }
    });
    let (cut, silent, thought, refused) =
        (here.ask(&[]), here.ask(&[]), here.ask(&[]), here.ask(&[]));
    assert_eq!((cut.code, cut.output.as_str()), (3, "half"));
    assert!(
        cut.errors.contains("the answer is not whole: the service broke off"),
        "{}",
        cut.errors
    );
    assert_eq!((silent.code, silent.output.as_str()), (0, "all"));
    assert!(silent.errors.contains("? tokens in, ? out"), "{}", silent.errors);
    assert_eq!((thought.code, thought.output.as_str()), (3, ""));
    assert!(thought.errors.contains("by thinking"), "{}", thought.errors);
    assert_eq!((refused.code, refused.output.as_str()), (125, ""));
    assert!(
        refused.errors.contains("(status 402): no money for [Ключ за помощници]"),
        "{}",
        refused.errors
    );
    assert_eq!(here.spent(), 3 * worst(1000) + 30 * 140 + 1000 * 280);
    let hows: Vec<_> =
        past(&here.desk.data).unwrap().iter().map(|one| one.end.as_ref().unwrap().how).collect();
    assert_eq!(hows, [How::CutByService, How::Whole, How::CutByMost, How::Refused(402)]);
    assert_eq!(here.heard(), 4, "nothing goes a second time by itself");
}

/// Answers with a half and holds the task until the other side goes.
fn holds(one: &mut TcpStream) {
    begin(one);
    say(one, "{\"message\":{\"content\":\"half\"}}\n");
    let _ = one.read(&mut [0]);
}

impl Here {
    /// The number of a task that is with the service, and not one that waits.
    fn sent(&self) -> u64 {
        let started = self.desk.person.until_helper(|n| matches!(n, HelperNews::Started(_)));
        let HelperNews::Started(started) = started else { unreachable!() };
        started.number
    }

    /// Two are held by the service, and then one more waits for a place.
    fn waiting(&self) -> (Vec<u64>, u64, u64) {
        let two = vec![self.begin(&[]), self.begin(&[])];
        until("two are there", || self.heard() == 2);
        let third = self.begin(&[]);
        let waits = self.desk.person.until_helper(|n| matches!(n, HelperNews::Waits(_)));
        let HelperNews::Waits(waits) = waits else { unreachable!() };
        (two, third, waits.number)
    }
}

#[test]
fn one_that_waits_for_a_place_is_seen_and_can_be_stopped() {
    let here = Here::new(|_, one| holds(one));
    let (_, third, number) = here.waiting();
    assert!(here.desk.uses().helping().iter().any(|one| one.number == number));
    assert!(here.desk.uses().stop(number));
    let done = here.talk.result(third);
    assert_eq!(done.code, 125);
    assert!(done.errors.contains("the user stopped it"), "{}", done.errors);
    let gone = |n: &HelperNews| matches!(n, HelperNews::WaitsNoMore { number: n } if *n == number);
    here.desk.person.until_helper(gone);
    assert_eq!((here.heard(), here.spent()), (2, 2 * worst(1000)), "it cost nothing");
}

#[test]
fn a_permission_that_is_taken_back_holds_back_what_still_waits() {
    // By „until the end“, and by the choice for the project.
    for by_the_project in [false, true] {
        let here = Here::new(|_, one| holds(one));
        here.change(|c| c.asks = !by_the_project);
        if !by_the_project {
            here.desk.person.will_say(&[Answer::UntilTheEnd]);
        }
        let (_, third, number) = here.waiting();
        if by_the_project {
            here.change(|c| c.asks = true);
        } else {
            assert!(here.desk.uses().take_helper_back("1"));
        }
        assert!(here.desk.uses().stop(here.sent()));
        // Its place is free, and he is asked before it goes.
        here.desk
            .person
            .until_helper(|n| matches!(n, HelperNews::Question(q) if q.number == number));
        assert_eq!(here.heard(), 2);
        assert!(here.desk.uses().answer(number, Answer::No));
        let done = here.talk.result(third);
        assert!(done.errors.contains("the user said no"), "{}", done.errors);
        assert_eq!(here.heard(), 2);
    }
}

#[test]
fn a_yes_until_the_end_is_for_one_model_and_a_length() {
    let here = Here::new(|_, one| good(one));
    here.change(|c| c.asks = true);
    here.desk.person.will_say(&[Answer::UntilTheEnd, Answer::Once, Answer::Once]);
    // Asked, not asked, asked for the longer one, asked for the other model.
    for more in [&[][..], &["--most", "900"], &["--most", "1001"], &["--model", "kimi-k2.7-code"]] {
        assert_eq!(here.ask(more).code, 0);
    }
    let asked: Vec<_> = here
        .desk
        .person
        .helper_news()
        .into_iter()
        .filter_map(|news| match news {
            HelperNews::Question(q) => Some((q.model, q.most)),
            _ => None,
        })
        .collect();
    let mimo = |most| ("mimo-v2.6-flash".to_owned(), most);
    assert_eq!(asked, [mimo(1000), mimo(1001), ("kimi-k2.7-code".into(), 1000)]);
}

#[test]
fn an_answer_that_nobody_reads_does_not_keep_its_place() {
    let here = Here::for_tasks_up_to(Duration::from_secs(2), |_, one| {
        begin(one);
        // More than the pipes between the two hold.
        let line = format!("{{\"message\":{{\"content\":\"{}\"}}}}\n", "x".repeat(10_000));
        for _ in 0..200 {
            say(one, &line);
        }
        say(one, "{\"done\":true,\"done_reason\":\"stop\"}\n");
    });
    let file = here.talk.folder.join("unread.md");
    fs::write(&file, TASK).unwrap();
    let arguments = ["ask", "--model", "mimo-v2.6-flash", "--most", "1000"];
    here.talk.order(
        json!({ "program": DESK_HELPER, "arguments": arguments, "input": file, "unread": true }),
    );
    until("it is there", || here.desk.uses().helping().len() == 1);
    let begun = Instant::now();
    while !here.desk.uses().helping().is_empty() {
        assert!(begun.elapsed() < Duration::from_secs(20), "it still has its place");
        thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(
        past(&here.desk.data).unwrap()[0].end.as_ref().map(|end| end.cost),
        Some(worst(1000))
    );
}

#[test]
fn a_key_that_no_request_can_carry_is_told_by_its_reason() {
    let here = Here::new(|_, one| good(one));
    for (name, wrong) in [("А", "ключ-с-наши-букви"), ("Б", "sk-made-up\nof-two-lines")]
    {
        let key = here.desk.secret(name, wrong, 1);
        here.change(|c| c.key = key);
        let done = here.ask(&[]);
        assert!(done.errors.contains("has a sign that cannot be sent"), "{}", done.errors);
        assert_eq!((done.code, here.heard()), (125, 0));
    }
}

#[test]
fn a_key_that_was_pasted_with_a_new_line_is_a_key() {
    let here = Here::new(|_, one| {
        begin(one);
        say(one, &format!("{{\"message\":{{\"content\":\"key {KEY} \"}}}}\n{GOOD}"));
    });
    let key = here.desk.secret("Поставен", &format!("{KEY}\r\n"), 1);
    here.change(|c| c.key = key);
    let done = here.ask(&[]);
    assert_eq!(done.code, 0, "{}", done.errors);
    // The key of another name is the same value here, so either name may stand for it.
    assert!(!done.output.contains(KEY) && done.output.ends_with("] fn sum()"), "{}", done.output);
}

#[test]
fn two_are_served_at_once_and_a_stop_frees_the_place() {
    let here = Here::new(|_, one| holds(one));
    let (two, third, _) = here.waiting();
    let all = [two, vec![third]].concat();
    thread::sleep(Duration::from_millis(300));
    assert_eq!(here.heard(), 2, "the third waits");
    let begun = Instant::now();
    let first = here.sent();
    assert!(here.desk.uses().stop(first));
    until("the third is there", || here.heard() == 3);
    assert!(begun.elapsed() < Duration::from_secs(5));
    // The end of the session ends the other two.
    here.desk.uses().end("1");
    until("none is there", || here.desk.uses().helping().is_empty());
    let mut said: Vec<_> = all.iter().map(|one| here.talk.result(*one)).collect();
    said.sort_by_key(|done| !done.errors.contains("the user stopped it"));
    assert!(said.iter().all(|done| done.code == 125), "{said:?}");
    assert!(said[0].errors.contains("the user stopped it"), "{said:?}");
    assert!(said[1].errors.contains("is closing"), "{said:?}");
    let ends: Vec<_> =
        past(&here.desk.data).unwrap().iter().map(|one| one.end.as_ref().unwrap().how).collect();
    assert_eq!(ends, [How::Stopped; 3]);
    assert_eq!(here.spent(), 3 * worst(1000));
}

#[test]
fn it_stops_when_little_is_left_of_the_plan_or_nobody_knows() {
    let here = Here::new(|nth, one| match nth {
        0 | 1 => {
            let body = "{\"included\":{\"balance_usd\":69,\"allowance_usd\":100}}";
            say(one, &format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}", body.len()));
        }
        2 => good(one),
        _ => say(one, "HTTP/1.1 429 No\r\nContent-Length: 0\r\n\r\n"),
    });
    here.change(|c| c.least_of_plan = Some(70));
    let done = here.ask(&[]);
    assert!(
        done.errors.contains("69% is left of the plan of the user, and it stops under 70%"),
        "{}",
        done.errors
    );
    here.change(|c| c.least_of_plan = Some(69));
    assert_eq!(here.ask(&[]).code, 0);
    let done = here.ask(&[]);
    assert!(done.errors.contains("(status 429)"), "{}", done.errors);
    assert_eq!((done.code, here.spent()), (125, WORTH));
}

#[test]
fn a_service_that_is_not_there_costs_nothing() {
    let here = Here::new(|_, one| good(one));
    let nobody = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let desk = desk_with_helpers(Server::Here(nobody), here.choices.clone(), SOON);
    desk.secret("Ключ", KEY, 1);
    here.change(|c| c.key = 1);
    let talk = desk.session("1", 1);
    let done = talk.result(begin_with(&talk, TASK, &[]));
    assert!(done.errors.contains("the service was not reached"), "{}", done.errors);
    assert_eq!((done.code, desk.uses().spent_on_helpers().unwrap().sum), (125, 0));

    // Nothing goes out when it cannot be written down.
    fs::remove_file(desk.data.join("helper-uses.jsonl")).unwrap();
    fs::create_dir(desk.data.join("helper-uses.jsonl")).unwrap();
    let done = talk.result(begin_with(&talk, TASK, &[]));
    assert!(done.errors.contains("could not be written down"), "{}", done.errors);
}

impl Here {
    /// A task that he gives himself, for the first project.
    fn own(&self, task: &str) -> OwnTask {
        OwnTask {
            project: self.desk.project(1),
            project_name: "Магазин".into(),
            model: "mimo-v2.6-flash".into(),
            task: task.into(),
            name: None,
        }
    }
}

/// As long as an answer to him may be.
const HIS: u64 = 8000;

#[test]
fn his_own_press_is_the_yes_and_the_rest_is_as_for_a_session() {
    let here = Here::new(|_, one| {
        begin(one);
        say(one, &format!("{{\"message\":{{\"content\":\"key {KEY} \"}}}}\n{GOOD}"));
    });
    // Both say that a session has to ask. He has pressed.
    let change = Change { ask: Some(true), ..Change::default() };
    let key = here.choices.lock().unwrap().as_ref().unwrap().key;
    here.desk.store.change(key, change).unwrap();
    here.change(|c| c.asks = true);
    let look = here.desk.uses().look(&here.own(TASK)).unwrap();
    let signs = TASK.chars().count();
    assert_eq!((look.signs, look.unseen), (signs, false));
    assert_eq!((look.worst, look.left), (worst(HIS), 1_000_000_000));
    assert!(here.desk.uses().look(&here.own("a\u{202e}b")).unwrap().unseen);
    assert_eq!((here.heard(), here.spent()), (0, 0), "a look sends nothing");

    let answer = here.desk.uses().own(here.own(TASK)).unwrap().answer().unwrap();
    assert_eq!(answer.text, "key [Ключ за помощници] fn sum()");
    assert_eq!((answer.end.how, answer.end.cost), (How::Whole, WORTH));
    let (head, body) = here.service.heard.lock().unwrap()[0].clone();
    assert!(head.contains(&format!("Authorization: Bearer {KEY}\r\n")), "{head}");
    assert!(!format!("{head}{body}").contains("Магазин"));
    let all = past(&here.desk.data).unwrap();
    assert_eq!((all.len(), all[0].worst, all[0].about.project), (1, worst(HIS), 1));
    assert_eq!((all[0].about.session.as_str(), here.spent()), ("", WORTH));
    let news = here.desk.person.helper_news();
    assert!(
        matches!(&news[..], [HelperNews::Started(it), HelperNews::Ended { .. }] if it.session.is_empty()),
        "{news:?}"
    );
    assert!(here.desk.uses().helping().is_empty() && !here.desk.uses().stop_own(None));
}

#[test]
fn what_he_may_not_send_himself_stays_here_too() {
    let here = Here::new(|_, one| good(one));
    here.desk.secret("Чужд", OTHER, 2);
    let why = |task: OwnTask| here.desk.uses().own(task).unwrap().answer().unwrap_err();
    assert_eq!(why(here.own(" \n")), NoHelp::Empty);
    assert_eq!(why(here.own(&"а".repeat(50_001))), NoHelp::TooLong);
    assert_eq!(why(here.own(&format!("с {OTHER}"))), NoHelp::SecretInside { name: "Чужд".into() });
    let other = OwnTask { model: "glm-5.3".into(), ..here.own(TASK) };
    assert!(matches!(here.desk.uses().look(&other), Err(NoHelp::NotTicked { .. })));
    assert!(matches!(why(other), NoHelp::NotTicked { .. }));
    here.change(|c| c.least_of_plan = Some(50));
    assert!(matches!(why(here.own(TASK)), NoHelp::PlanNotKnown { .. }));
    // Only the plan was asked about, and that is no task.
    assert_eq!(here.heard(), 1);
    here.change(|c| (c.least_of_plan, c.day) = (None, worst(HIS) - 1));
    let look = here.desk.uses().look(&here.own(TASK)).unwrap();
    assert_eq!((look.worst, look.left), (worst(HIS), worst(HIS) - 1));
    assert!(matches!(why(here.own(TASK)), NoHelp::TooMuch { .. }));
    here.change(|c| c.key = 999);
    assert_eq!(why(here.own(TASK)), NoHelp::NoKey);
    *here.choices.lock().unwrap() = None;
    assert_eq!(here.desk.uses().look(&here.own(TASK)), Err(NoHelp::NoneChosen));
    assert_eq!(why(here.own(TASK)), NoHelp::NoneChosen);
    assert_eq!((here.heard(), here.spent()), (1, 0));
}

#[test]
fn his_own_task_takes_a_place_and_can_be_stopped() {
    let here = Here::new(|_, one| holds(one));
    let give = |task| {
        let his = here.desk.uses().own(here.own(task)).unwrap();
        thread::spawn(move || his.answer())
    };
    let (one, two) = (give("едно"), give("две"));
    until("two are there", || here.heard() == 2);
    let three = give("три");
    here.desk.person.until_helper(|n| matches!(n, HelperNews::Waits(_)));
    assert_eq!(here.heard(), 2, "his own waits for a place as any other");
    assert!(here.desk.uses().stop_own(None));
    for one in [one, two, three] {
        assert_eq!(one.join().unwrap(), Err(NoHelp::StoppedByUser));
    }
    assert_eq!(here.heard(), 2);

    // A press on „Спри“ stops what is his and not what a session asked for.
    let of_the_session = here.begin(&[]);
    until("the session has one there", || here.heard() == 3);
    let mine = give("четири");
    until("and he one", || here.heard() == 4);
    assert!(here.desk.uses().stop_own(None));
    assert_eq!(mine.join().unwrap(), Err(NoHelp::StoppedByUser));
    assert_eq!(here.desk.uses().helping().len(), 1);
    here.desk.uses().end("1");
    assert_eq!(here.talk.result(of_the_session).code, 125);
}

#[test]
fn one_of_his_tasks_is_stopped_by_its_name_and_the_others_go_on() {
    let here = Here::new(|_, one| holds(one));
    let give = |name: &str| {
        let task = OwnTask { name: Some(name.into()), ..here.own("едно") };
        let his = here.desk.uses().own(task).unwrap();
        thread::spawn(move || his.answer())
    };
    let (one, two) = (give("op-1-0"), give("op-1-1"));
    until("two are there", || here.heard() == 2);
    assert!(!here.desk.uses().stop_own(Some("op-1")));
    assert!(here.desk.uses().stop_own(Some("op-1-1")));
    assert_eq!(two.join().unwrap(), Err(NoHelp::StoppedByUser));
    assert_eq!(here.desk.uses().helping().len(), 1);
    assert!(here.desk.uses().stop_own(None));
    assert_eq!(one.join().unwrap(), Err(NoHelp::StoppedByUser));
}

#[test]
fn what_he_took_away_while_his_task_waited_holds_it_back() {
    let here = Here::new(|_, one| holds(one));
    let (_, _, _) = here.waiting();
    let his = here.desk.uses().own(here.own(TASK)).unwrap();
    let number = |n: &HelperNews| matches!(n, HelperNews::Waits(it) if it.session.is_empty());
    let mine = thread::spawn(move || his.answer());
    here.desk.person.until_helper(number);
    *here.choices.lock().unwrap() = None;
    // The two that are with the service go, and the third of the session with them.
    here.desk.uses().end("1");
    assert_eq!(mine.join().unwrap(), Err(NoHelp::NoneChosen));
    assert_eq!(here.heard(), 2);
}
