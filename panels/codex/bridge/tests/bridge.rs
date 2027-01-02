//! The bridge without a window: the stand-in of the Codex client runs for real, and the
//! panel is played by a copy that knows only what the bridge has sent it.

use desk_conversation::{
    Act, Approvals, Approves, AsksTrust, By, Choice, Decided, Decision, Deed, Doing, Entry, Fill,
    Form, Found, Glance, Gone, Heard, Held, Hold, Holds, How, Keep, LastTurn, Letter, Limits, Line,
    Load, Mark, Me, Message, Named, NotGiven, NotTaken, Opening, Outcome, Own, PastList, Picked,
    Picture, Piece, Place, Problem, Queued, Ran, Repository, Request, Rests, Reviewable, Reviewed,
    SaidPlace, Sandbox, Sent, Server, Spot, Stage, Standing, Start, Talks, Top, Turn, Update,
    Waits, Wanted, What, Who,
};
use desk_talk::above::Goes;
use serde_json::{Value, json};
use std::io::Write;
use std::os::windows::io::{AsHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

#[path = "../src/running.rs"]
mod running;

const PATIENCE: Duration = Duration::from_secs(30);
const WINDOW: &str = "main";

/// Builds the stand-in once, in a folder of these tests.
fn stand_in() -> &'static Path {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT.get_or_init(|| {
        let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join("stand-in");
        let client =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../crates/desk-codex/Cargo.toml");
        let done = Command::new(env!("CARGO"))
            .args(["build", "-q", "--locked", "--bin", "desk-codex-stand-in", "--manifest-path"])
            .arg(client)
            .arg("--target-dir")
            .arg(&target)
            .status()
            .unwrap();
        assert!(done.success());
        target.join("debug/desk-codex-stand-in.exe").components().collect()
    })
}

fn talks() -> Arc<Talks> {
    Arc::new(Talks::new(Me {
        name: "project-desk".into(),
        title: "Project Desk".into(),
        version: "0.1.0".into(),
    }))
}

const ACCOUNT: &str = r#"{ "type": "chatgpt", "email": "az@example.com", "planType": "business", "workspaceName": "Работа" }"#;

/// A folder of a test in the temporary folder of Windows. Its name is written down before it is
/// used, so that one that a broken run left behind can be told from the folders of others.
struct TempDir(tempfile::TempDir);

impl TempDir {
    fn path(&self) -> &Path {
        self.0.path()
    }
}

impl Drop for TempDir {
    /// A server that has just been ended still holds its folder for a moment.
    fn drop(&mut self) {
        let end = Instant::now() + Duration::from_secs(10);
        while std::fs::remove_dir_all(self.path()).is_err() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

fn a_folder() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    let list = Path::new(env!("CARGO_TARGET_TMPDIR")).join("folders.log");
    let mut list = std::fs::OpenOptions::new().create(true).append(true).open(list).unwrap();
    // In one piece: the tests run side by side.
    list.write_all(format!("{}\n", folder.path().display()).as_bytes()).unwrap();
    TempDir(folder)
}

/// A folder of an account, with somebody logged in.
fn a_home(account: &str) -> TempDir {
    let home = a_folder();
    log_in(&home, account);
    home
}

fn log_in(home: &TempDir, account: &str) {
    let account: Value = serde_json::from_str(account).unwrap();
    let given = json!({ "account": account, "requiresOpenaiAuth": true });
    std::fs::write(home.path().join("account.json"), given.to_string()).unwrap();
}

fn what(modes: &[&str], home: &TempDir) -> What {
    let mut variables: Vec<_> =
        std::env::vars_os().filter(|(n, _)| n.eq_ignore_ascii_case("SystemRoot")).collect();
    variables.push(("CODEX_HOME".into(), home.path().into()));
    What {
        start: Start {
            program: stand_in().into(),
            first_arguments: modes.iter().map(Into::into).collect(),
            folder: home.path().into(),
            variables,
            patience: PATIENCE,
        },
        project: home.path().into(),
        approvals: Some(Approvals::OnRequest),
        sandbox: Some(Sandbox::WorkspaceWrite),
        model: None,
        conversation: None,
    }
}

#[derive(Default)]
struct Shown {
    top: Top,
    /// Without the times of the turns, which are below.
    entries: Vec<Entry>,
    /// As the updates gave it.
    all: Vec<Entry>,
    updates: usize,
}

/// What a panel shows, made only from the updates.
#[derive(Clone, Default)]
struct Panel(Arc<(Mutex<Shown>, Condvar)>);

impl Panel {
    fn take(&self, update: Update) {
        let mut shown = self.0.0.lock().unwrap();
        shown.updates += 1;
        if update.whole {
            shown.all.clear();
        }
        if let Some(top) = update.top {
            shown.top = top;
        }
        for (at, entry) in update.entries {
            if at == shown.all.len() {
                shown.all.push(entry);
            } else {
                shown.all[at] = entry;
            }
        }
        for (at, more) in update.added {
            let Entry::Answer { text, .. } = &mut shown.all[at] else { panic!("no answer") };
            text.push_str(&more);
        }
        let is_time = |e: &&Entry| matches!(e, Entry::Worked { .. });
        shown.entries = shown.all.iter().filter(|e| !is_time(e)).cloned().collect();
        self.0.1.notify_all();
    }

    fn until<T>(&self, what: &str, mut seen: impl FnMut(&Shown) -> Option<T>) -> T {
        let mut shown = self.0.0.lock().unwrap();
        let end = Instant::now() + PATIENCE;
        loop {
            if let Some(found) = seen(&shown) {
                return found;
            }
            let left = end.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "never: {what}\n{:?}\n{:#?}", shown.top, shown.entries);
            shown = self.0.1.wait_timeout(shown, left).unwrap().0;
        }
    }

    fn see<T>(&self, how: impl FnOnce(&Shown) -> T) -> T {
        how(&self.0.0.lock().unwrap())
    }
}

/// One place with its conversation.
struct Seat {
    // Dropped before the folder.
    closes: Closes,
    talks: Arc<Talks>,
    place: String,
    panel: Panel,
    number: u32,
    home: TempDir,
}

/// The server stands in the folder of its seat: it ends first, or the folder is left behind.
struct Closes(Arc<Talks>, String);

impl Drop for Closes {
    fn drop(&mut self) {
        self.0.close(WINDOW, &self.1);
    }
}

impl Seat {
    fn at(talks: &Arc<Talks>, place: &str, modes: &[&str], home: TempDir) -> Self {
        let panel = Panel::default();
        let to = panel.clone();
        let given = what(modes, &home);
        let send = move |update| {
            to.take(update);
            true
        };
        let number = talks.open(WINDOW, place, || Some(given), send).unwrap();
        let closes = Closes(Arc::clone(talks), place.into());
        Self { closes, talks: Arc::clone(talks), place: place.into(), panel, number, home }
    }

    fn new(modes: &[&str]) -> Self {
        let seat = Self::at(&talks(), "a", modes, a_home(ACCOUNT));
        seat.ready();
        seat
    }

    fn ready(&self) {
        self.panel.until("a conversation", |s| {
            (s.top.server == Server::Alive && s.top.state == Some(Doing::Idle)).then_some(())
        });
    }

    fn say(&self, text: &str) {
        self.talks.say(WINDOW, &self.place, text).unwrap();
    }

    /// Until the turn is over.
    fn quiet(&self) {
        self.panel.until("the end of the turn", |s| s.top.turn.is_none().then_some(()));
    }

    fn request(&self) -> Request {
        self.panel.until("a request", |s| {
            s.entries.iter().rev().find_map(|e| match e {
                Entry::Request(r) if r.state == Waits::Waiting => Some(r.clone()),
                _ => None,
            })
        })
    }

    fn decide(&self, number: u32, decision: Decision) {
        self.talks.decide(WINDOW, &self.place, number, decision).unwrap();
    }

    fn answers(&self) -> Vec<String> {
        self.panel.see(|s| {
            let text = |e: &Entry| match e {
                Entry::Answer { text, .. } => Some(text.clone()),
                _ => None,
            };
            s.entries.iter().filter_map(text).collect()
        })
    }

    fn problem(&self) -> Problem {
        self.panel.until("a problem", |s| s.top.problem.clone())
    }

    fn waiting(&self) -> usize {
        self.talks.standing(WINDOW).into_iter().find(|s| s.place == self.place).unwrap().waiting
    }

    /// What the stand-in wrote down, by the side that said it.
    fn record(&self, who: &str) -> Vec<Value> {
        let text = std::fs::read_to_string(self.home.path().join("record.jsonl")).unwrap();
        let lines = whole_lines(&text).lines().filter_map(|l| l.strip_prefix(who));
        lines.map(|l| serde_json::from_str(l).unwrap()).collect()
    }
}

/// The stand-in still writes while a test reads: the last line can be only begun.
fn whole_lines(text: &str) -> &str {
    text.rfind('\n').map_or("", |end| &text[..end])
}

#[test]
fn a_line_that_is_still_being_written_is_not_read() {
    assert_eq!(whole_lines("client {}\nclient {\"id\""), "client {}");
    assert_eq!(whole_lines("client {}\nserver {}\n"), "client {}\nserver {}");
    assert_eq!(whole_lines("client "), "");
}

/// Asked from Windows, not from the library under test.
fn is_running(id: u32) -> bool {
    running::is_running(id, "desk-codex-stand-in.exe")
}

fn is_gone_soon(id: u32) -> bool {
    let end = Instant::now() + PATIENCE;
    while is_running(id) {
        if Instant::now() > end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

fn child(home: &TempDir) -> u32 {
    std::fs::read_to_string(home.path().join("child")).unwrap().parse().unwrap()
}

/// A line with nothing but its text.
fn person(text: &str, sent: Sent) -> Entry {
    let (pictures, skills, files) = (vec![], vec![], vec![]);
    Entry::Person { text: text.into(), sent, pictures, skills, files, middle: false, mark: None }
}

/// The same, sent while Codex worked.
fn added(text: &str, how: Sent) -> Entry {
    let mut entry = person(text, how);
    if let Entry::Person { middle, .. } = &mut entry {
        *middle = true;
    }
    entry
}

#[test]
fn a_line_arrives_whole_and_the_answer_comes_in_parts() {
    let seat = Seat::new(&["play=echo", "record"]);
    seat.panel.see(|s| {
        let account = Who::Chatgpt {
            email: Some("az@example.com".into()),
            plan: "business".into(),
            workspace: Some("Работа".into()),
        };
        assert_eq!(s.top.account, Some(account));
        assert_eq!(s.top.version.as_deref(), Some("0.180.0"));
        let open = s.top.conversation.as_ref().unwrap();
        assert_eq!((open.reviewer, open.sandbox_asked), ("person", Some("workspaceWrite")));
        assert_eq!(open.sandbox["type"], "workspaceWrite");
    });
    const LINE: &str = "Щъркелът ѝ каза: „Ю“ № 5\nвтори ред";
    seat.say(LINE);
    seat.quiet();
    assert_eq!(seat.answers(), [format!("Получих твоя ред: „{LINE}“")]);
    let sent = seat.record("client ");
    let turn = sent.iter().find(|m| m["method"] == "turn/start").unwrap();
    assert_eq!(turn["params"]["input"][0]["text"], LINE);
    let start = sent.iter().find(|m| m["method"] == "thread/start").unwrap();
    assert_eq!(start["params"]["approvalsReviewer"], "user");
    seat.panel.see(|s| {
        assert_eq!(s.entries[0], person(LINE, Sent::Yes));
        assert_eq!(s.entries.len(), 2);
    });
}

#[test]
fn a_long_answer_reaches_the_panel_joined_and_is_interrupted() {
    let seat = Seat::new(&["play=long"]);
    seat.say("разкажи");
    let text = |s: &Shown| match s.entries.get(1) {
        Some(Entry::Answer { text, finished: false, .. }) => Some(text.clone()),
        _ => None,
    };
    let early = seat.panel.until("a part", |s| text(s).filter(|t| t.contains("3. ")));
    assert!(!early.contains("40. "), "it did not come in parts");
    assert_eq!(seat.panel.see(|s| s.top.turn), Some(Turn::Works));
    // One turn at a time.
    assert!(seat.talks.say(WINDOW, "a", "още").is_err());
    seat.talks.stop(WINDOW, "a").unwrap();
    seat.quiet();
    seat.panel.see(|s| {
        let last = s.entries.last().unwrap();
        assert_eq!(*last, Entry::TurnEnded { how: "interrupted", why: String::new() });
        assert_eq!(s.top.server, Server::Alive);
    });
    // Nothing was sent again by itself, and the conversation goes on.
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(seat.panel.see(|s| s.top.turn), None);
    seat.say("пак");
    seat.panel.until("a new turn", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
}

/// Codex says why, and then ends the turn with the same words.
#[test]
fn a_failure_is_said_once() {
    let why = String::from("the limit is reached");
    let seat = Seat::new(&["play=fail"]);
    // The second time it is not taken for the failure of the first.
    for turn in 1..=2 {
        seat.say("опитай");
        seat.quiet();
        let failed = Entry::TurnEnded { how: "failed", why: why.clone() };
        seat.panel.see(|s| {
            assert_eq!(s.entries.len(), 2 * turn);
            assert_eq!(s.entries.last(), Some(&failed));
        });
    }

    let seat = Seat::new(&["play=fail-later"]);
    seat.say("опитай");
    seat.quiet();
    seat.panel.see(|s| {
        assert_eq!(s.entries[1], Entry::Trouble { why: why.clone(), goes_on: false });
        assert!(matches!(&s.entries[2], Entry::Answer { text, .. } if text == "Дотук стигнах."));
        assert_eq!(s.entries[3..], [Entry::TurnEnded { how: "failed", why: String::new() }]);
    });
    // The same words of the turn before are not those of this one.
    seat.say("пак");
    seat.quiet();
    seat.panel.see(|s| assert_eq!(s.entries[5..], [Entry::TurnEnded { how: "failed", why }]));
}

#[test]
fn stop_is_heard_also_before_codex_has_begun() {
    let seat = Seat::new(&["play=long", "record"]);
    std::thread::scope(|scope| {
        scope.spawn(|| seat.say("разкажи"));
        seat.panel.until("it was asked", |s| s.top.turn.map(|_| ()));
        seat.talks.stop(WINDOW, "a").unwrap();
    });
    seat.quiet();
    let interrupted = Entry::TurnEnded { how: "interrupted", why: String::new() };
    assert_eq!(seat.panel.see(|s| s.entries.last().cloned()), Some(interrupted));
    let asked = seat.record("client ").iter().filter(|m| m["method"] == "turn/interrupt").count();
    assert_eq!(asked, 1);
}

/// What was asked for is not what holds.
#[test]
fn the_sandbox_is_the_one_that_codex_names() {
    let seat = Seat::new(&["no-sandbox"]);
    seat.panel.see(|s| {
        let open = s.top.conversation.as_ref().unwrap();
        assert_eq!(open.sandbox_asked, Some("workspaceWrite"));
        assert_eq!(open.sandbox, json!({ "type": "readOnly" }));
    });
}

#[test]
fn a_command_is_shown_whole_and_nothing_answers_for_the_person() {
    let seat = Seat::new(&["play=ask-command", "record"]);
    seat.say("изтрий старите снимки");
    let request = seat.request();
    let asks = || seat.talks.asks(WINDOW, "a");
    assert_eq!(asks().as_deref(), Some(r"Remove-Item -Recurse .\стари-снимки"));
    assert_eq!(seat.talks.asks(WINDOW, "b"), None, "a place that is not there");
    assert_eq!(request.what, "command");
    assert_eq!(request.command.as_deref(), Some(r"Remove-Item -Recurse .\стари-снимки"));
    assert_eq!(request.folder.as_deref(), Some(r"C:\Пробна папка"));
    assert_eq!(request.reason.as_deref(), Some("Искам да изтрия папката със старите снимки."));
    assert_eq!((request.network, request.elsewhere), (None, false));
    assert_eq!(request.raw["threadId"], "conversation-1");
    std::thread::sleep(Duration::from_secs(3));
    assert_eq!(seat.waiting(), 1);
    let answered = |seat: &Seat| seat.record("client ").iter().any(|m| m.get("result").is_some());
    assert!(!answered(&seat), "somebody answered");
    seat.decide(request.number, Decision::Accept);
    seat.quiet();
    assert!(answered(&seat));
    assert_eq!(seat.waiting(), 0);
    assert_eq!(asks(), None, "it was answered");
    assert_eq!(seat.answers(), ["Готово, направих го."]);
    seat.panel.see(|s| {
        assert!(
            s.entries.iter().any(|e| matches!(e, Entry::Request(r) if r.state == Waits::Accepted))
        );
        assert!(s.entries.iter().any(
            |e| matches!(e, Entry::Command { status, code: Some(0), .. } if status == "completed")
        ));
    });
    // The second press finds nothing to answer.
    assert!(seat.talks.decide(WINDOW, "a", request.number, Decision::Accept).is_err());
}

#[test]
fn a_refusal_and_a_cancel_are_two_things() {
    let seat = Seat::new(&["play=ask-command"]);
    seat.say("изтрий");
    seat.decide(seat.request().number, Decision::Decline);
    seat.quiet();
    assert_eq!(seat.answers(), ["Добре, няма да го правя."]);
    seat.say("изтрий");
    seat.decide(seat.request().number, Decision::Cancel);
    seat.quiet();
    seat.panel.see(|s| {
        let last = s.entries.last().unwrap();
        assert_eq!(*last, Entry::TurnEnded { how: "interrupted", why: String::new() });
        let states: Vec<_> = s
            .entries
            .iter()
            .filter_map(|e| if let Entry::Request(r) = e { Some(r.state) } else { None })
            .collect();
        assert_eq!(states, [Waits::Declined, Waits::Cancelled]);
    });
}

#[test]
fn files_the_network_and_permissions_are_shown_with_what_belongs_to_them() {
    let seat = Seat::new(&["play=ask-files"]);
    seat.say("поправи");
    let request = seat.request();
    assert_eq!((request.what.as_str(), request.command), ("files", None));
    let [first, second] = &request.changes[..] else { panic!("{:?}", request.changes) };
    assert_eq!(
        (first.path.as_str(), first.how.as_str()),
        (r"C:\Пробна папка\бележки.md", "update")
    );
    assert!(first.diff.contains("+# Бележки"));
    assert_eq!(second.how, "delete");

    let seat = Seat::new(&["play=ask-network"]);
    seat.say("вземи страницата");
    let request = seat.request();
    assert_eq!((request.what.as_str(), &request.command), ("command", &None));
    assert_eq!(request.network, Some(json!({ "host": "example.com", "protocol": "https" })));

    let seat = Seat::new(&["play=ask-permissions", "record"]);
    seat.say("другата папка");
    let request = seat.request();
    assert_eq!(request.what, "permissions");
    assert_eq!(request.permissions.unwrap()["fileSystem"]["write"][0], r"C:\Друга папка");
    seat.decide(request.number, Decision::Decline);
    seat.quiet();
    let answer = seat.record("client ").into_iter().find(|m| m.get("result").is_some()).unwrap();
    assert_eq!(answer["result"]["permissions"], json!({}));
}

#[test]
fn a_question_gets_the_answers_of_the_person() {
    let seat = Seat::new(&["play=ask-question"]);
    seat.say("направи заглавие");
    let number = seat.panel.until("a question", |s| {
        s.entries.iter().find_map(|e| match e {
            Entry::Question { number, blocking: true, parts, state: Waits::Waiting } => {
                assert_eq!(parts[0].choices[1].0, "Син");
                assert_eq!((parts[0].other, parts[1].choices.len()), (true, 0));
                Some(*number)
            }
            _ => None,
        })
    });
    assert_eq!(seat.waiting(), 1);
    // It is no approval.
    assert!(seat.talks.decide(WINDOW, "a", number, Decision::Accept).is_err());
    let answers = [("colour".into(), "Син".into()), ("name".into(), "ѝ № 5".into())];
    seat.talks.reply(WINDOW, "a", number, &answers.into()).unwrap();
    seat.quiet();
    assert_eq!(seat.answers(), ["Записах: Син, ѝ № 5."]);
    seat.panel.see(|s| {
        let Some(Entry::Question { parts, state, .. }) =
            s.entries.iter().find(|e| matches!(e, Entry::Question { .. }))
        else {
            panic!()
        };
        assert_eq!((*state, parts[1].answer.as_deref()), (Waits::Answered, Some("ѝ № 5")));
    });
}

/// Lets the stand-in say this line, as Codex would.
fn said(seat: &Seat, message: &Value) {
    std::fs::write(seat.home.path().join("say.jsonl"), message.to_string()).unwrap();
    seat.say("say");
}

#[test]
fn a_secret_answer_is_sent_and_not_kept() {
    let seat = Seat::new(&["record"]);
    let part = json!({ "id": "key", "header": "Ключ", "question": "Ключ?", "isSecret": true });
    let params = json!({ "threadId": "conversation-1", "turnId": "turn-1", "itemId": "i", "isBlocking": false, "questions": [part] });
    said(&seat, &json!({ "id": 70, "method": "item/tool/requestUserInput", "params": params }));
    let number = seat.panel.until("a question", |s| {
        s.entries.iter().find_map(|e| match e {
            Entry::Question { number, blocking: false, .. } => Some(*number),
            _ => None,
        })
    });
    seat.talks.reply(WINDOW, "a", number, &[("key".into(), "тайна".into())].into()).unwrap();
    let shown = seat.panel.until("it was answered", |s| {
        let shown = format!("{:?}", s.entries);
        shown.contains("Answered").then_some(shown)
    });
    assert!(!shown.contains("тайна"));
    let start = Instant::now();
    while !seat
        .record("client ")
        .iter()
        .any(|m| m["result"]["answers"]["key"]["answers"][0] == "тайна")
    {
        assert!(start.elapsed() < PATIENCE, "it was not sent");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_tool_of_a_server_is_asked_about_with_what_it_gets() {
    let seat = Seat::new(&["play=ask-tool", "record"]);
    for (decision, state, end) in [
        (Decision::Accept, Waits::Accepted, None),
        (Decision::Decline, Waits::Declined, Some("failed")),
    ] {
        seat.say("поръчай чай");
        let request = seat.request();
        assert_eq!((&*request.what, request.elsewhere), ("tool", false));
        let of = request.server.clone().unwrap();
        assert_eq!((&*of.name, of.tool.as_deref(), of.yes), ("склад", Some("order"), true));
        assert_eq!(of.title.as_deref(), Some("Поръчка"));
        assert_eq!(of.words.as_deref(), Some("Поръчва стока от склада."));
        assert_eq!(of.question, None, "it is the one of Codex itself");
        assert_eq!(of.given.unwrap()["брой"], 3);
        assert_eq!(Entry::Request(request.clone()).asks().as_deref(), Some("склад: order"));
        assert_eq!(seat.waiting(), 1);
        seat.decide(request.number, decision);
        seat.quiet();
        assert_eq!(seat.waiting(), 0);
        let (stands, ended) = seat.panel.see(|s| {
            let stands = s.entries.iter().any(|e| {
                matches!(e, Entry::Request(r) if r.number == request.number && r.state == state)
            });
            let ended = s.entries.iter().rev().find_map(|e| match e {
                Entry::Did { what, end, .. } if what == "mcpToolCall" => Some(end.clone()),
                _ => None,
            });
            (stands, ended)
        });
        assert!(stands);
        assert_eq!(ended.unwrap().as_deref(), end);
    }
    seat.say("поръчай още");
    seat.decide(seat.request().number, Decision::Cancel);
    seat.quiet();
    seat.panel.see(|s| {
        let stopped = |e: &Entry| matches!(e, Entry::TurnEnded { how: "interrupted", .. });
        assert!(s.entries.iter().any(stopped));
    });
}

/// The host gives its MCP servers under names that are good for one start alone.
#[test]
fn each_server_of_codex_gets_what_the_host_says_at_its_start() {
    // One that was left with full access: the first server is ended, and a second one only reads.
    for (mode, to) in [("new", None), ("left wide", Some("conversation-1"))] {
        let (home, panel, talks) = (a_home(ACCOUNT), Panel::default(), talks());
        if to.is_some() {
            let wide = json!({ "type": "dangerFullAccess" }).to_string();
            std::fs::write(home.path().join("conversation-1.json"), "[]").unwrap();
            std::fs::write(home.path().join("conversation-1.sandbox"), wide).unwrap();
        }
        let (page, count) = (panel.clone(), Arc::new(Mutex::new(0)));
        let (given, last) = (what(&["started"], &home), Arc::clone(&count));
        let find = move || {
            let mut count = count.lock().unwrap();
            *count += 1;
            let mut given = given.clone();
            (given.sandbox, given.conversation) = (None, to.map(Into::into));
            given.start.first_arguments.insert(0, format!("mcp_servers.a-{count}.url=1").into());
            Some(given)
        };
        let send = move |update| {
            page.take(update);
            true
        };
        talks.open_where(WINDOW, "a", NOW, find, send).unwrap();
        let _closes = Closes(Arc::clone(&talks), "a".into());
        let ready = || {
            panel.until("a conversation", |s| {
                (s.top.server == Server::Alive && s.top.state == Some(Doing::Idle)).then_some(())
            });
        };
        let got = || {
            let started = std::fs::read(home.path().join("started.json")).unwrap();
            let started: Value = serde_json::from_slice(&started).unwrap();
            started["arguments"][0].as_str().unwrap().to_owned()
        };
        let newest = || format!("mcp_servers.a-{}.url=1", last.lock().unwrap());
        ready();
        assert_eq!(got(), newest(), "{mode}");
        assert!(to.is_none() || *last.lock().unwrap() > 1, "{mode}");
        let mut before = got();
        for again in ["ended and started", "another one approves"] {
            if again.starts_with("ended") {
                talks.end(WINDOW, "a").unwrap();
                panel.until("the end", |s| {
                    matches!(s.top.server, Server::Ended { .. }).then_some(())
                });
                talks.start(WINDOW, "a", false).unwrap();
            } else {
                talks.approves(WINDOW, "a", Approves::Codex, false).unwrap();
                panel.until("the other", |s| (s.top.approves == Approves::Codex).then_some(()));
            }
            ready();
            assert_ne!(got(), before, "{mode}: {again}");
            assert_eq!(got(), newest(), "{mode}: {again}");
            before = got();
        }
    }
}

/// The names of an earlier start are known by now, so none of them goes a second time.
#[test]
fn when_the_host_says_nothing_new_a_start_goes_without_its_servers() {
    for gone in [false, true] {
        let (home, panel, talks) = (a_home(ACCOUNT), Panel::default(), talks());
        let (page, asked) = (panel.clone(), Mutex::new(false));
        let own = ["-c", "mcp_servers.a-1.url=1", "-c", "mcp_servers.a-1.b=2", "-c", "other=3"];
        let given = what(&[&own[..], &["started"]].concat(), &home);
        let find = move || {
            let mut given = given.clone();
            if std::mem::replace(&mut *asked.lock().unwrap(), true) {
                given.start.program = PathBuf::new();
                return gone.then_some(given);
            }
            Some(given)
        };
        let send = move |update| {
            page.take(update);
            true
        };
        let waits = Opening { waits: true, keep: false };
        talks.open_where(WINDOW, "a", waits, find, send).unwrap();
        let _closes = Closes(Arc::clone(&talks), "a".into());
        talks.start(WINDOW, "a", false).unwrap();
        panel.until("a conversation", |s| s.top.conversation.is_some().then_some(()));
        let started = std::fs::read(home.path().join("started.json")).unwrap();
        let started: Value = serde_json::from_slice(&started).unwrap();
        // What comes after these is the word about the project.
        let started = started["arguments"].as_array().unwrap();
        assert_eq!(started[..3], [json!("-c"), json!("other=3"), json!("started")]);
        assert!(!started.iter().any(|one| one.as_str().unwrap().contains("mcp_servers")));
    }
}

#[test]
fn a_server_of_the_host_is_named_without_what_is_new_with_each_start() {
    for (own, name, foreign) in
        [("склад", "склад", false), ("склад-1f2e3d4c", "склад", true), ("другият", "склад", true)]
    {
        let line = format!("mcp_servers.{own}.url=1");
        let seat = Seat::new(&[&line, "play=ask-tool"]);
        seat.say("поръчай");
        let request = seat.request();
        let of = request.server.unwrap();
        assert_eq!((&*of.name, of.foreign), (name, foreign), "{own}");
        // The question is the usual one, by the name that Codex knows.
        assert_eq!(of.question, None);
        seat.decide(request.number, Decision::Decline);
        seat.quiet();
    }
}

#[test]
fn a_question_of_a_server_that_looks_like_a_tool_is_shown_in_its_words() {
    let seat = Seat::new(&["play=ask-other"]);
    seat.say("запиши среща");
    let request = seat.request();
    let of = request.server.unwrap();
    assert_eq!((&*request.what, of.tool.as_deref()), ("tool", Some("look")));
    assert_eq!(of.question.as_deref(), Some("Да изтрия ли всичко?"));
    seat.decide(request.number, Decision::Decline);
    seat.quiet();
}

#[test]
fn a_question_of_a_server_that_wants_words_gets_only_a_no() {
    let seat = Seat::new(&["play=ask-form", "record"]);
    seat.say("запиши среща");
    let request = seat.request();
    let of = request.server.clone().unwrap();
    assert_eq!((&*request.what, &*of.name, of.yes), ("serverAsks", "календар", false));
    assert_eq!(of.words.as_deref(), Some("Кой ден?"));
    assert_eq!(Entry::Request(request.clone()).asks().as_deref(), Some("календар: Кой ден?"));
    let refused = seat.talks.decide(WINDOW, "a", request.number, Decision::Accept).unwrap_err();
    assert!(refused.contains("„да“"), "{refused}");
    // Nothing was marked.
    assert_eq!((seat.request().number, seat.waiting()), (request.number, 1));
    seat.decide(request.number, Decision::Decline);
    seat.quiet();
    assert_eq!(seat.waiting(), 0);
}

#[test]
fn what_cannot_be_answered_here_is_told_and_can_be_stopped() {
    let seat = Seat::new(&["play=ask-strange", "record"]);
    seat.say("запиши среща");
    let raw = seat.panel.until("the request", |s| {
        s.entries.iter().find_map(|e| match e {
            Entry::Cannot { method, raw, state: Waits::Waiting, .. } => {
                assert_eq!(method, "mcpServer/elicitation/request");
                Some(raw.clone())
            }
            _ => None,
        })
    });
    assert_eq!(raw["title"], "Кой си?");
    assert_eq!(seat.waiting(), 1);
    seat.talks.stop(WINDOW, "a").unwrap();
    seat.quiet();
    assert_eq!(seat.waiting(), 0);
    assert!(!seat.record("client ").iter().any(|m| m.get("result").is_some()));
}

#[test]
fn a_request_waits_while_no_panel_is_there() {
    let mut seat = Seat::new(&["play=ask-command"]);
    seat.talks.leave(WINDOW, "a", seat.number);
    let updates = seat.panel.see(|s| s.updates);
    seat.say("изтрий");
    let start = Instant::now();
    while seat.waiting() == 0 {
        assert!(start.elapsed() < PATIENCE);
        std::thread::sleep(Duration::from_millis(20));
    }
    std::thread::sleep(Duration::from_secs(1));
    assert_eq!(seat.waiting(), 1);
    assert_eq!(seat.panel.see(|s| s.updates), updates, "a panel that left still hears");
    // It comes back, and nothing is started again.
    let (panel, before) = (Panel::default(), seat.number);
    let to = panel.clone();
    let send = move |update| {
        to.take(update);
        true
    };
    seat.number = seat.talks.open(WINDOW, "a", || panic!("started again"), send).unwrap();
    seat.panel = panel;
    // The late goodbye of the first panel does not take the second one away.
    seat.talks.leave(WINDOW, "a", before);
    let request = seat.request();
    seat.panel
        .see(|s| assert!(matches!(&s.entries[0], Entry::Person { text, .. } if text == "изтрий")));
    seat.decide(request.number, Decision::Accept);
    seat.quiet();
    assert_eq!(seat.answers(), ["Готово, направих го."]);
}

/// The page takes the new panel first and lets the old one leave after it.
#[test]
fn a_panel_from_before_the_closing_of_its_place_takes_no_other_with_it() {
    let mut seat = Seat::new(&["play=echo"]);
    seat.talks.close(WINDOW, "a");
    let (panel, old) = (Panel::default(), seat.number);
    let (to, given) = (panel.clone(), what(&["play=echo"], &seat.home));
    let send = move |update| {
        to.take(update);
        true
    };
    seat.number = seat.talks.open(WINDOW, "a", || Some(given), send).unwrap();
    seat.panel = panel;
    seat.talks.leave(WINDOW, "a", old);
    seat.ready();
    seat.say("здравей");
    seat.panel.until("the line", |s| (!s.entries.is_empty()).then_some(()));
    seat.quiet();
    assert_eq!(seat.answers().len(), 1);
}

/// As when the page is loaded again: nothing says goodbye, the messages just go nowhere.
#[test]
fn a_request_waits_when_the_page_is_gone_without_a_word() {
    let mut seat = Seat::new(&["play=ask-command"]);
    // The message with the request is the first that is lost.
    let send = |u: Update| u.top.is_none_or(|top| top.waiting == 0);
    seat.number = seat.talks.open(WINDOW, "a", || None, send).unwrap();
    seat.say("изтрий");
    let start = Instant::now();
    while seat.waiting() == 0 {
        assert!(start.elapsed() < PATIENCE);
        std::thread::sleep(Duration::from_millis(20));
    }
    std::thread::sleep(Duration::from_millis(500));
    seat.panel = Panel::default();
    let to = seat.panel.clone();
    let send = move |update| {
        to.take(update);
        true
    };
    seat.talks.open(WINDOW, "a", || None, send).unwrap();
    seat.decide(seat.request().number, Decision::Accept);
    seat.quiet();
    assert_eq!(seat.answers(), ["Готово, направих го."]);
}

#[test]
fn a_request_of_a_server_that_has_ended_waits_no_more() {
    let seat = Seat::new(&["play=ask-command"]);
    seat.say("изтрий");
    let number = seat.request().number;
    seat.talks.end(WINDOW, "a").unwrap();
    seat.panel.until("the end", |s| matches!(s.top.server, Server::Ended { .. }).then_some(()));
    seat.panel.see(|s| {
        assert_eq!(s.top.waiting, 0);
        let gone =
            |e: &Entry| matches!(e, Entry::Request(r) if r.number == number && r.state == Waits::Gone);
        assert!(s.entries.iter().any(gone));
    });
    assert!(seat.talks.decide(WINDOW, "a", number, Decision::Accept).is_err());
}

#[test]
fn two_servers_do_not_mix() {
    let talks = talks();
    let other = r#"{ "type": "chatgpt", "email": "drug@example.com", "planType": "plus" }"#;
    let a = Seat::at(&talks, "a", &["play=ask-command"], a_home(ACCOUNT));
    let b = Seat::at(&talks, "b", &["play=ask-command"], a_home(other));
    a.ready();
    b.ready();
    b.panel.see(|s| {
        let who = Who::Chatgpt {
            email: Some("drug@example.com".into()),
            plan: "plus".into(),
            workspace: None,
        };
        assert_eq!(s.top.account, Some(who));
    });
    a.say("за първия");
    b.say("за втория");
    let (first, second) = (a.request(), b.request());
    a.decide(first.number, Decision::Accept);
    a.quiet();
    assert_eq!((a.waiting(), b.waiting()), (0, 1));
    b.decide(second.number, Decision::Decline);
    b.quiet();
    assert_eq!(a.answers(), ["Готово, направих го."]);
    assert_eq!(b.answers(), ["Добре, няма да го правя."]);
    // Another window reaches neither.
    assert!(talks.say("other", "a", "x").is_err());
    assert_eq!(talks.standing("other"), []);
    talks.close(WINDOW, "a");
    b.say("още работи");
    b.request();
}

#[test]
fn the_account_is_shown_with_its_missing_parts_and_nobody_means_no_work() {
    let bare = r#"{ "type": "chatgpt", "email": null, "planType": "plus" }"#;
    let seat = Seat::at(&talks(), "a", &[], a_home(bare));
    seat.ready();
    let who = Who::Chatgpt { email: None, plan: "plus".into(), workspace: None };
    assert_eq!(seat.panel.see(|s| s.top.account.clone()), Some(who));

    let seat = Seat::at(&talks(), "a", &["record"], a_home("null"));
    assert_eq!(seat.problem(), Problem::Login);
    seat.panel.until("the end", |s| matches!(s.top.server, Server::Ended { .. }).then_some(()));
    assert!(seat.talks.say(WINDOW, "a", "здравей").is_err());
    assert!(!seat.record("client ").iter().any(|m| m["method"] == "thread/start"));
    // After the login a new start is enough.
    log_in(&seat.home, ACCOUNT);
    seat.talks.start(WINDOW, "a", false).unwrap();
    seat.panel.until("the account", |s| (s.top.state == Some(Doing::Idle)).then_some(()));
}

#[test]
fn another_account_holds_the_next_turn_until_it_is_seen() {
    let seat = Seat::new(&["record"]);
    seat.say("account");
    seat.quiet();
    seat.panel.until("the hold", |s| (s.top.hold == Some(Hold::AccountChanged)).then_some(()));
    assert!(!waits_for_account(&seat), "no host is asked, so the panel asks");
    assert!(seat.talks.say(WINDOW, "a", "продължи").is_err());
    let turns =
        |seat: &Seat| seat.record("client ").iter().filter(|m| m["method"] == "turn/start").count();
    assert_eq!(turns(&seat), 1);
    seat.panel.see(|s| {
        assert!(matches!(&s.top.account, Some(Who::Chatgpt { email: Some(e), .. }) if e == "drug@example.com"));
    });
    seat.talks.account_seen(WINDOW, "a").unwrap();
    seat.panel.until("no hold", |s| s.top.hold.is_none().then_some(()));
    seat.say("продължи");
    seat.quiet();
    assert_eq!(turns(&seat), 2);
    // The same account again is no news.
    seat.say("account");
    seat.quiet();
    seat.panel.until("no hold", |s| s.top.hold.is_none().then_some(()));
}

#[test]
fn another_account_after_a_new_start_is_noticed() {
    let seat = Seat::new(&[]);
    seat.talks.end(WINDOW, "a").unwrap();
    seat.panel.until("the end", |s| matches!(s.top.server, Server::Ended { .. }).then_some(()));
    log_in(&seat.home, r#"{ "type": "apiKey" }"#);
    seat.talks.start(WINDOW, "a", false).unwrap();
    seat.panel.until("the conversation", |s| (s.top.state == Some(Doing::Idle)).then_some(()));
    seat.panel.see(|s| {
        assert_eq!((s.top.hold, &s.top.account), (Some(Hold::AccountChanged), &Some(Who::ApiKey)));
    });
}

#[test]
fn another_reviewer_or_version_means_no_turn() {
    let seat = Seat::at(&talks(), "a", &["strict", "record"], a_home(ACCOUNT));
    assert_eq!(seat.problem(), Problem::Reviewer);
    assert!(seat.talks.say(WINDOW, "a", "здравей").is_err());
    assert!(!seat.record("client ").iter().any(|m| m["method"] == "turn/start"));

    let seat = Seat::at(&talks(), "a", &["old"], a_home(ACCOUNT));
    let checked = vec!["0.180".into()];
    assert_eq!(
        seat.problem(),
        Problem::Version { found: Some("0.130.0".into()), checked, differs: false }
    );
    assert_eq!(seat.panel.see(|s| s.top.server.clone()), Server::Failed);

    let seat = Seat::at(&talks(), "a", &["broken"], a_home(ACCOUNT));
    let Problem::Other { why } = seat.problem() else { panic!() };
    assert!(why.contains("the configuration cannot be read"), "{why}");
}

#[test]
fn a_reviewer_that_changes_later_holds_the_next_turn() {
    let (_host, talks) = Host::talks(true);
    let seat = Seat::at(&talks, "a", &[], a_home(ACCOUNT));
    seat.ready();
    let settings = |who: &str| {
        json!({ "method": "thread/settings/updated", "params": {
            "threadId": "conversation-1", "threadSettings": { "approvalsReviewer": who } } })
    };
    said(&seat, &settings("auto_review"));
    seat.quiet();
    seat.panel.until("the hold", |s| (s.top.hold == Some(Hold::Reviewer)).then_some(()));
    seat.panel.see(|s| assert_eq!(s.top.conversation.as_ref().unwrap().reviewer, "codex"));
    assert!(!waits_for_account(&seat), "the host is asked about the account alone");
    assert!(seat.talks.say(WINDOW, "a", "продължи").is_err());
    seat.talks.account_seen(WINDOW, "a").unwrap();
    assert!(seat.talks.say(WINDOW, "a", "продължи").is_err());
}

#[test]
fn a_sudden_end_is_told_and_a_new_start_returns_to_the_conversation() {
    let seat = Seat::new(&["record"]);
    seat.say("здравей");
    seat.quiet();
    seat.say("crash");
    let end = seat.panel.until("the end", |s| match &s.top.server {
        Server::Ended { code, asked, last_words } => Some((*code, *asked, last_words.clone())),
        _ => None,
    });
    assert_eq!(end, (Some(9), false, "the stand-in crashes".into()));
    seat.panel.see(|s| {
        assert_eq!(s.top.turn, None);
        assert_eq!(s.entries.last(), Some(&Entry::TurnEnded { how: "lost", why: String::new() }));
    });
    assert!(seat.talks.say(WINDOW, "a", "ало").is_err());
    seat.talks.start(WINDOW, "a", false).unwrap();
    seat.ready();
    seat.panel.see(|s| {
        assert_eq!(s.entries.last(), Some(&Entry::Returned { turns: 2 }));
        assert!(matches!(&s.entries[0], Entry::Person { text, .. } if text == "здравей"));
    });
    // What was interrupted by the end is not sent again.
    let sent = seat.record("client ");
    assert_eq!(sent.iter().filter(|m| m["method"] == "turn/start").count(), 2);
    let back = sent.iter().find(|m| m["method"] == "thread/resume").unwrap();
    assert_eq!(back["params"]["approvalsReviewer"], "user");
    seat.say("продължаваме");
    seat.quiet();
}

#[test]
fn a_conversation_is_returned_to_after_the_program_was_closed() {
    let seat = Seat::new(&[]);
    seat.say("parts");
    seat.quiet();
    let id = seat.talks.standing(WINDOW)[0].conversation.clone().expect("the number for a return");
    let Seat { talks: first, closes, home, .. } = seat;
    drop((first, closes));

    let again = talks();
    let panel = Panel::default();
    let to = panel.clone();
    let given = What { conversation: Some(id), ..what(&[], &home) };
    let send = move |update| {
        to.take(update);
        true
    };
    again.open(WINDOW, "a", || Some(given), send).unwrap();
    panel.until("the conversation", |s| (s.top.state == Some(Doing::Idle)).then_some(()));
    panel.see(|s| {
        assert!(matches!(&s.entries[0], Entry::Answer { text, .. } if text == "Щъркелът ѝ каза: „Ю“ № 5"));
    });

    // One that Codex does not have is told, and a new one can be begun.
    let given = What { conversation: Some("another".into()), ..what(&[], &home) };
    let panel = Panel::default();
    let to = panel.clone();
    let send = move |update| {
        to.take(update);
        true
    };
    again.open(WINDOW, "b", || Some(given), send).unwrap();
    let why = panel.until("a problem", |s| s.top.problem.clone());
    assert_eq!(why, Problem::Return { why: "no such conversation".into() });
    panel.until("the end", |s| matches!(s.top.server, Server::Ended { .. }).then_some(()));
    again.start(WINDOW, "b", true).unwrap();
    panel.until("the conversation", |s| (s.top.state == Some(Doing::Idle)).then_some(()));
}

/// The button is there before the server that could not return has ended.
#[test]
fn a_new_conversation_does_not_wait_for_the_end_of_the_server_before_it() {
    let home = a_home(ACCOUNT);
    let mut given = what(&["lingers"], &home);
    given.conversation = Some("gone".into());
    let (talks, panel) = (talks(), Panel::default());
    let to = panel.clone();
    let send = move |update| {
        to.take(update);
        true
    };
    let number = talks.open(WINDOW, "a", || Some(given), send).unwrap();
    let closes = Closes(Arc::clone(&talks), "a".into());
    let seat = Seat { closes, talks, place: "a".into(), panel, number, home };
    assert!(matches!(seat.problem(), Problem::Return { .. }));
    seat.panel.see(|s| assert_eq!(s.top.server, Server::Alive));
    seat.talks.start(WINDOW, "a", true).unwrap();
    seat.ready();
    // The end of the first one, which comes later, is no news of this one.
    std::thread::sleep(Duration::from_secs(4));
    seat.say("hello");
    seat.quiet();
    assert_eq!(seat.answers(), ["добре"]);
}

#[test]
fn what_is_not_understood_is_counted_and_raises_nothing() {
    let seat = Seat::new(&[]);
    seat.say("strange");
    seat.quiet();
    seat.panel.see(|s| {
        assert_eq!(s.top.unknown["thread/made-up"], 2);
        assert_eq!(s.top.unknown.values().sum::<u64>(), 6);
        assert_eq!((s.top.problem.clone(), s.top.hold), (None, None));
        // A question among them does not wait for ever: its turn is over.
        assert_eq!(s.top.waiting, 0);
        let gone = |e: &Entry| matches!(e, Entry::Cannot { state: Waits::Gone, .. });
        assert_eq!(s.entries.iter().filter(|e| gone(e)).count(), 1);
    });
}

#[test]
fn an_approval_from_another_conversation_is_not_hidden() {
    let seat = Seat::new(&[]);
    let params = json!({ "threadId": "helper", "turnId": "t", "itemId": "i", "startedAtMs": 1, "command": "dir" });
    let method = "item/commandExecution/requestApproval";
    said(&seat, &json!({ "id": 71, "method": method, "params": params }));
    assert!(seat.request().elsewhere);
}

// ---- Read and answered on the row of „Общ преглед“ ----

/// What stands on the row, once it is as `holds` says.
fn glance(seat: &Seat, holds: impl Fn(&Glance) -> bool) -> Glance {
    let end = std::time::Instant::now() + PATIENCE;
    loop {
        let now = seat.talks.glance(WINDOW, &seat.place);
        if let Some(now) = now.clone().filter(|now| holds(now)) {
            return now;
        }
        assert!(std::time::Instant::now() < end, "never on the row: {now:#?}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn press(seat: &Seat, seen: &Glance, allows: bool) -> Result<(), String> {
    seat.talks.decide_seen(WINDOW, &seat.place, seen, allows)
}

/// A request of Codex in its own conversation.
fn asks(id: u32, what: &str, more: &Value) -> Value {
    let mut params = json!({ "threadId": "conversation-1", "turnId": "t", "itemId": format!("i{id}"), "startedAtMs": 1 });
    params.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    json!({ "id": id, "method": format!("item/{what}/requestApproval"), "params": params })
}

#[test]
fn a_command_read_on_its_row_is_allowed_once() {
    let seat = Seat::new(&["play=ask-command", "record"]);
    seat.say("изтрий старите снимки");
    let seen = glance(&seat, |_| true);
    assert!(seen.may());
    assert_eq!(seen.command.as_deref(), Some(r"Remove-Item -Recurse .\стари-снимки"));
    assert_eq!(seen.folder.as_deref(), Some(r"C:\Пробна папка"));
    let good = std::thread::scope(|s| {
        let all = [true, true, true].map(|yes| {
            let (seat, seen) = (&seat, &seen);
            s.spawn(move || press(seat, seen, yes))
        });
        all.into_iter().map(|one| one.join().unwrap()).filter(Result::is_ok).count()
    });
    assert_eq!(good, 1, "three presses are one answer");
    seat.quiet();
    assert_eq!(seat.answers(), ["Готово, направих го."]);
    let sent = seat.record("client ").iter().filter(|m| m.get("result").is_some()).count();
    assert_eq!(sent, 1);
}

/// Codex asks, and says what it is about later, under the same number.
#[test]
fn a_request_that_changes_under_its_number_is_read_again() {
    let seat = Seat::new(&[]);
    seat.ready();
    said(&seat, &asks(73, "fileChange", &json!({ "reason": "Поправям." })));
    let old = glance(&seat, |_| true);
    assert_eq!((&*old.files, old.may()), (&[][..], false));
    seat.quiet();
    let item = json!({ "type": "fileChange", "id": "i73", "status": "inProgress",
        "changes": [{ "path": "а.md", "kind": { "type": "update" }, "diff": "" }] });
    said(
        &seat,
        &json!({ "method": "item/started",
        "params": { "threadId": "conversation-1", "turnId": "t", "startedAtMs": 1, "item": item } }),
    );
    let new = glance(&seat, |now| !now.files.is_empty());
    assert_eq!(new.number, old.number, "the same number, so a number would not do");
    assert!(press(&seat, &old, false).unwrap_err().contains("вече е друго"));
    assert!(press(&seat, &new, true).is_err(), "files get no yes here");
    assert_eq!(seat.waiting(), 1);
    press(&seat, &new, false).unwrap();
    assert_eq!(seat.waiting(), 0);
}

#[test]
fn a_press_for_what_codex_took_back_answers_nothing() {
    let seat = Seat::new(&[]);
    seat.ready();
    said(&seat, &asks(71, "commandExecution", &json!({ "command": "dir" })));
    let old = glance(&seat, Glance::may);
    seat.quiet();
    let gone = json!({ "method": "serverRequest/resolved",
        "params": { "threadId": "conversation-1", "requestId": 71 } });
    let next = asks(72, "commandExecution", &json!({ "command": "del a" }));
    std::fs::write(seat.home.path().join("say.jsonl"), format!("{gone}\n{next}\n")).unwrap();
    seat.say("say");
    let new = glance(&seat, |now| now.command.as_deref() == Some("del a"));
    assert!(press(&seat, &old, true).is_err() && press(&seat, &old, false).is_err());
    assert_eq!(seat.talks.glance(WINDOW, "a"), Some(new));
}

#[test]
fn what_codex_says_more_of_gets_only_a_no_on_the_row() {
    let seat = Seat::new(&[]);
    seat.ready();
    for (id, more) in (80..).zip([
        json!({ "additionalPermissions": { "network": { "enabled": true } } }),
        json!({ "environmentId": "elsewhere" }),
        json!({ "availableDecisions": ["decline", "cancel"] }),
        json!({ "threadId": "helper" }),
        json!({ "ofALaterVersion": 5 }),
        json!({ "command": null }),
    ]) {
        let mut all = json!({ "command": "dir", "cwd": r"C:\проект" });
        all.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        said(&seat, &asks(id, "commandExecution", &all));
        let seen = glance(&seat, |_| true);
        assert!(!seen.may() && seen.command.is_none(), "{more}: {seen:#?}");
        assert!(press(&seat, &seen, true).is_err());
        press(&seat, &seen, false).unwrap();
        seat.quiet();
    }
    // For the network the card is opened.
    said(
        &seat,
        &asks(
            90,
            "commandExecution",
            &json!({ "networkApprovalContext": { "host": "а.bg", "protocol": "https" } }),
        ),
    );
    seat.request();
    assert_eq!(seat.talks.glance(WINDOW, "a"), None);
}

#[test]
fn closing_ends_everything() {
    let talks = talks();
    let a = Seat::at(&talks, "a", &["child", "play=long"], a_home(ACCOUNT));
    let b = Seat::at(&talks, "b", &["child"], a_home(ACCOUNT));
    let c = Seat::at(&talks, "c", &["child"], a_home(ACCOUNT));
    a.ready();
    b.ready();
    c.ready();
    let children = [&a, &b, &c].map(|seat| child(&seat.home));
    assert!(children.iter().all(|c| is_running(*c)), "{children:?}");

    // On the wish of the person, in the middle of a turn: the conversation stays to be read.
    a.say("разкажи");
    a.panel.until("a part", |s| s.entries.get(1).map(|_| ()));
    talks.end(WINDOW, "a").unwrap();
    a.panel.until("the end", |s| {
        matches!(s.top.server, Server::Ended { asked: true, .. }).then_some(())
    });
    assert!(is_gone_soon(children[0]));
    assert!(a.panel.see(|s| s.entries.len()) >= 3);

    // The place is closed, and then the whole program.
    talks.close(WINDOW, "b");
    assert!(is_gone_soon(children[1]));
    assert_eq!(talks.standing(WINDOW).len(), 2);
    talks.close_all();
    assert!(is_gone_soon(children[2]));
    assert_eq!(talks.standing(WINDOW), []);
}

/// Every change of how the conversations stand, as it was told.
type Told = Arc<(Mutex<Vec<desk_conversation::Told>>, Condvar)>;

fn telling() -> (Arc<Talks>, Told) {
    let told = Told::default();
    let to = Arc::clone(&told);
    let me = Me { name: "project-desk".into(), title: "Project Desk".into(), version: "0".into() };
    let talks = Talks::telling(me, move |one| {
        to.0.lock().unwrap().push(one);
        to.1.notify_all();
    });
    (Arc::new(talks), told)
}

/// All that was told once the last one is as `enough` says. Then the list is empty again.
fn heard(told: &Told, enough: impl Fn(&Option<Standing>) -> bool) -> Vec<Option<Standing>> {
    let all = told.0.lock().unwrap();
    let wait = |all: &mut Vec<desk_conversation::Told>| !all.last().is_some_and(|t| enough(&t.now));
    let (mut all, over) = told.1.wait_timeout_while(all, PATIENCE, wait).unwrap();
    assert!(!over.timed_out(), "{all:#?}");
    all.drain(..).map(|one| one.now).collect()
}

/// How the turns went, in the order in which it was told.
fn turns(told: &[Option<Standing>]) -> Vec<(Option<Turn>, Option<LastTurn>)> {
    let mut all: Vec<_> = told.iter().flatten().map(|now| (now.turn, now.last)).collect();
    all.dedup();
    all
}

fn over(now: &Option<Standing>) -> bool {
    now.as_ref().is_some_and(|now| now.last.is_some())
}

#[test]
fn how_a_turn_ended_is_told_and_kept_until_the_next_one() {
    let (talks, told) = telling();
    let seat = Seat::at(&talks, "a", &[], a_home(ACCOUNT));
    let last = || talks.standing(WINDOW)[0].last;
    let why = || seat.panel.see(|s| s.top.why);
    seat.ready();
    assert_eq!(last(), None);
    let begins = [(None, None), (Some(Turn::Asked), None), (Some(Turn::Works), None)];

    seat.say("здравей");
    // The answer to the start can come after the turn is over. It changes nothing here.
    let all = turns(&heard(&told, over));
    assert_eq!(all[..2], begins[..2]);
    assert_eq!(all.last(), Some(&(None, Some(LastTurn::Done))));

    seat.say("fail");
    let all = turns(&heard(&told, |now| over(now) && now.as_ref().unwrap().turn.is_none()));
    assert_eq!(all.last(), Some(&(None, Some(LastTurn::Failed))));
    assert_eq!(why(), None, "Codex did not say what kind it is");
    assert!(all.contains(&begins[1]), "the next one was asked, and nothing of it ended: {all:?}");

    seat.say("wait");
    seat.panel.until("it works", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
    assert_eq!(last(), None);
    talks.stop(WINDOW, "a").unwrap();
    seat.quiet();
    assert_eq!(last(), Some(LastTurn::Interrupted));

    // An answer without a turn: nobody can say that the line is worked on.
    std::fs::write(seat.home.path().join("answer-turn-start.json"), "{}").unwrap();
    seat.say("още");
    seat.panel.until("the doubt", |s| {
        let unsure = |e: &Entry| matches!(e, Entry::Person { sent: Sent::Unsure, .. });
        s.entries.last().is_some_and(unsure).then_some(())
    });
    assert_eq!((last(), why()), (Some(LastTurn::Failed), Some("no_answer")));

    seat.say("crash");
    seat.panel.until("the end", |s| matches!(s.top.server, Server::Ended { .. }).then_some(()));
    assert_eq!((last(), why()), (Some(LastTurn::Lost), Some("server_ended")));
    // A new server has no turn behind it.
    talks.start(WINDOW, "a", false).unwrap();
    seat.ready();
    assert_eq!((last(), why()), (None, None));
}

/// How the last turn ended and why, as the host heard it last. The host hears it on a thread of
/// its own, some time after the panel.
fn told_last(told: &Told, expected: (Option<LastTurn>, Option<&'static str>)) {
    let end = Instant::now() + PATIENCE;
    loop {
        let last = {
            let all = told.0.lock().unwrap();
            all.last().and_then(|one| Some((one.now.as_ref()?.last, one.why)))
        };
        if last == Some(expected) {
            return;
        }
        assert!(Instant::now() < end, "told {last:?}, and not {expected:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The host and the panel say the same, and nothing is sent again by itself.
#[test]
fn a_failed_turn_is_told_with_its_cause_until_the_next_one_begins() {
    for (play, cause) in [
        ("fail-limit", "rate_limit"),
        ("fail-network", "no_connection"),
        ("refused", "authentication_failed"),
    ] {
        let (talks, told) = telling();
        let seat = Seat::at(&talks, "a", &["record"], a_home(ACCOUNT));
        seat.ready();
        seat.say(play);
        seat.quiet();
        std::thread::sleep(Duration::from_millis(500));
        let failed = (Some(LastTurn::Failed), Some(cause));
        told_last(&told, failed);
        assert_eq!(seat.panel.see(|s| (s.top.last, s.top.why)), failed, "{play}");
        assert_eq!(sent(&seat, "turn/start"), 1, "{play}");
        let ended = |s: &Shown| matches!(s.entries.last(), Some(Entry::TurnEnded { how: "failed", why }) if !why.is_empty());
        assert!(seat.panel.see(ended), "{play}: the words of Codex stay");

        told.0.lock().unwrap().clear();
        seat.say("hello");
        seat.quiet();
        let done = (Some(LastTurn::Done), None);
        told_last(&told, done);
        let all = told.0.lock().unwrap();
        let first = &all[0];
        let now = first.now.as_ref().unwrap();
        assert_eq!((now.turn, now.last, first.why), (Some(Turn::Asked), None, None), "{play}");
        assert_eq!(seat.panel.see(|s| (s.top.last, s.top.why)), done, "{play}");
    }
}

/// What ended a turn is what Codex said first. A second end for the same turn was taken for news,
/// and a turn that had failed was told as one that went well.
#[test]
fn a_second_end_of_the_same_turn_changes_nothing() {
    let (talks, told) = telling();
    let seat = Seat::at(&talks, "a", &[], a_home(ACCOUNT));
    seat.ready();
    let error = json!({ "message": "stream disconnected",
        "codexErrorInfo": { "httpConnectionFailed": { "httpStatusCode": null } } });
    let end = |status: &str, error: &Value| {
        let turn = json!({ "id": "turn-1", "items": [], "status": status, "error": error });
        json!({ "method": "turn/completed", "params": { "threadId": "conversation-1", "turn": turn } })
    };
    // The stand-in itself then ends the turn once more, as one that went well.
    let lines = format!("{}\n{}\n", end("failed", &error), end("interrupted", &Value::Null));
    std::fs::write(seat.home.path().join("say.jsonl"), lines).unwrap();
    seat.say("say");
    seat.quiet();
    std::thread::sleep(Duration::from_millis(500));
    told_last(&told, (Some(LastTurn::Failed), Some("no_connection")));
    let failed = Entry::TurnEnded { how: "failed", why: "stream disconnected".into() };
    seat.panel.see(|s| assert_eq!(s.entries[1..], [failed]));
    // The next one is another turn, and ends as it ends.
    seat.say("hello");
    seat.quiet();
    told_last(&told, (Some(LastTurn::Done), None));
}

/// How often the host is told that one waits while the turn works, when Codex says first the
/// one line and then, after some time, the others at once.
fn told_of_one(seat: &Seat, told: &Told, first: &Value, then: &[Value]) -> usize {
    // Words of another conversation, only to take time: what comes at once is joined.
    let other = json!({ "method": "item/agentMessage/delta",
        "params": { "threadId": "helper", "turnId": "t", "itemId": "i", "delta": "." } });
    let time = format!("{other}\n").repeat(20_000);
    let then: String = then.iter().map(|line| format!("{line}\n")).collect();
    let lines = format!("{first}\n{time}{then}{time}");
    std::fs::write(seat.home.path().join("say.jsonl"), lines).unwrap();
    seat.say("say");
    let all = heard(told, over);
    let works = |now: &&Standing| now.waiting == 1 && now.turn == Some(Turn::Works);
    all.iter().flatten().filter(works).count()
}

/// Codex can take back a request and ask for something else in the same moment. As many wait
/// as before, and the host that shows the first one must hear of it.
#[test]
fn a_request_in_the_place_of_another_is_told() {
    let (talks, told) = telling();
    let request = |id: u32, what: &str, more: Value| {
        let mut params = json!({ "threadId": "conversation-1", "turnId": "t",
            "itemId": format!("i{id}"), "startedAtMs": 1 });
        params.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        json!({ "id": id, "method": format!("item/{what}/requestApproval"), "params": params })
    };
    let command = |id, line: &str| request(id, "commandExecution", json!({ "command": line }));
    let seat = Seat::at(&talks, "a", &[], a_home(ACCOUNT));
    seat.ready();
    let gone = json!({ "method": "serverRequest/resolved",
        "params": { "threadId": "conversation-1", "requestId": 71 } });
    let n = told_of_one(&seat, &told, &command(71, "dir"), &[gone, command(72, "del a")]);
    assert!(n > 1, "the host still shows the first one");
    assert_eq!(talks.asks(WINDOW, "a").as_deref(), Some("del a"));

    // The same request, and only later what it is about.
    let seat = Seat::at(&talks, "b", &[], a_home(ACCOUNT));
    seat.ready();
    let files = request(73, "fileChange", json!({ "reason": "Поправям." }));
    let item = json!({ "type": "fileChange", "id": "i73", "status": "inProgress",
        "changes": [{ "path": "а.md", "kind": { "type": "update" }, "diff": "" }] });
    let item = json!({ "method": "item/started",
        "params": { "threadId": "conversation-1", "turnId": "t", "startedAtMs": 1, "item": item } });
    let n = told_of_one(&seat, &told, &files, &[item]);
    assert_eq!(talks.asks(WINDOW, "b").as_deref(), Some("а.md"));
    assert!(n > 1, "the host still shows the first words");

    // Of two that wait, the earlier one is the first.
    let seat = Seat::at(&talks, "c", &[], a_home(ACCOUNT));
    seat.ready();
    let two = format!("{}\n{}\n", command(74, "dir"), command(75, "del a"));
    std::fs::write(seat.home.path().join("say.jsonl"), two).unwrap();
    seat.say("say");
    seat.quiet();
    assert_eq!((seat.waiting(), talks.asks(WINDOW, "c").as_deref()), (2, Some("dir")));
}

#[test]
fn a_change_is_told_once_and_a_closed_place_too() {
    // With new limits the host hears the same standing once more: that is the test of the limits.
    // Here they are asked for and never come.
    let (talks, told) = telling();
    let modes = ["play=ask-command", "late-limits"];
    let seat = Seat::at(&talks, "a", &modes, a_home(ACCOUNT));
    seat.ready();
    seat.say("изчисти");
    // The number for a return comes with it, or right after: Codex can ask before it has answered
    // that it took the message.
    let asks = |now: &Standing| now.waiting == 1 && now.conversation.is_some();
    let all = heard(&told, |now| now.as_ref().is_some_and(asks));
    assert_eq!(all[0].as_ref().unwrap().server, Server::Starting);
    assert!(all.windows(2).all(|two| two[0] != two[1]), "{all:#?}");
    seat.decide(seat.request().number, Decision::Accept);
    let all = heard(&told, over);
    assert_eq!(all.last().unwrap().as_ref().unwrap().waiting, 0);
    // What was told last is what the question gives.
    assert_eq!(all.last().unwrap().as_ref(), talks.standing(WINDOW).first());

    talks.close(WINDOW, "a");
    assert_eq!(heard(&told, Option::is_none), [None]);
    // The end of the window is no news for it.
    let other = Seat::at(&talks, "b", &["late-limits"], a_home(ACCOUNT));
    other.ready();
    heard(&told, |now| now.as_ref().is_some_and(|now| now.server == Server::Alive));
    talks.close_of(WINDOW);
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(*told.0.lock().unwrap(), []);
}

/// The one who listens may ask again from inside, also while another place is closed.
#[test]
fn the_listener_can_ask_from_inside() {
    let place: Arc<OnceLock<Arc<Talks>>> = Arc::default();
    let (asks, (answered, seen)) = (Arc::clone(&place), std::sync::mpsc::channel());
    let me = Me { name: "project-desk".into(), title: "Project Desk".into(), version: "0".into() };
    let talks = Arc::new(Talks::telling(me, move |_| {
        let _ = answered.send(asks.wait().standing(WINDOW).len());
    }));
    assert!(place.set(Arc::clone(&talks)).is_ok());
    let seat = Seat::at(&talks, "a", &[], a_home(ACCOUNT));
    seat.ready();
    assert_eq!(seen.recv_timeout(PATIENCE), Ok(1));
    talks.close(WINDOW, "a");
    let none = std::iter::from_fn(|| seen.recv_timeout(PATIENCE).ok()).find(|n| *n == 0);
    assert_eq!(none, Some(0));
}

/// A host that says what the test has set, and remembers what it heard.
#[derive(Default)]
struct Host {
    lets: Mutex<bool>,
    heard: Mutex<Vec<String>>,
}

impl Host {
    fn talks(lets: bool) -> (Arc<Host>, Arc<Talks>) {
        let host = Arc::new(Host { lets: lets.into(), heard: Mutex::default() });
        let me = Me { name: "project-desk".into(), title: "Desk".into(), version: "0".into() };
        let asked = Arc::clone(&host);
        let talks = Talks::new(me).asking(move |window, place, heard| {
            assert_eq!(window, WINDOW);
            let heard = match heard {
                Heard::Account(answer) => answer.to_owned(),
                Heard::NoAnswer => "no answer".into(),
                Heard::LoginRefused => "refused".into(),
            };
            asked.heard.lock().unwrap().push(format!("{place}: {heard}"));
            *asked.lets.lock().unwrap()
        });
        (host, Arc::new(talks))
    }

    fn says(&self, lets: bool) {
        *self.lets.lock().unwrap() = lets;
    }

    fn heard(&self) -> Vec<String> {
        std::mem::take(&mut self.heard.lock().unwrap())
    }

    /// Until it has heard something, and how the panel stands after that.
    fn hears(&self) -> Vec<String> {
        let start = Instant::now();
        while self.heard.lock().unwrap().is_empty() {
            assert!(start.elapsed() < PATIENCE, "the host was not asked");
            std::thread::sleep(Duration::from_millis(10));
        }
        self.heard()
    }
}

fn sent(seat: &Seat, method: &str) -> usize {
    seat.record("client ").iter().filter(|m| m["method"] == method).count()
}

/// Whether the panel leaves the question about the account to the host.
fn waits_for_account(seat: &Seat) -> bool {
    seat.panel.see(|s| s.top.waits_for_account)
}

fn is_over(seat: &Seat) {
    seat.panel.until("the end", |s| matches!(s.top.server, Server::Ended { .. }).then_some(()));
}

#[test]
fn without_a_yes_of_the_host_no_conversation_is_opened() {
    let (host, talks) = Host::talks(false);
    let seat = Seat::at(&talks, "a", &["record"], a_home(ACCOUNT));
    let Problem::Other { why } = seat.problem() else { panic!() };
    assert!(why.contains("акаунтът"), "{why}");
    is_over(&seat);
    assert!(waits_for_account(&seat));
    // A panel that comes later is told the same.
    let later = Panel::default();
    let to = later.clone();
    let send = move |update| {
        to.take(update);
        true
    };
    seat.talks.open(WINDOW, "a", || panic!("started again"), send).unwrap();
    assert!(later.see(|s| s.top.waits_for_account));
    let seat = Seat { panel: later, ..seat };
    // It heard the whole answer, for this place.
    let heard = host.heard();
    let given = std::fs::read_to_string(seat.home.path().join("account.json")).unwrap();
    let answer: Value = serde_json::from_str(heard[0].strip_prefix("a: ").unwrap()).unwrap();
    assert_eq!((heard.len(), answer), (1, serde_json::from_str(&given).unwrap()));
    assert!(seat.talks.say(WINDOW, "a", "здравей").is_err());
    // A new start asks again, and so does the button.
    seat.talks.start(WINDOW, "a", false).unwrap();
    seat.problem();
    is_over(&seat);
    seat.talks.account_seen(WINDOW, "a").unwrap();
    assert_eq!(host.heard().len(), 1);
    assert_eq!((sent(&seat, "thread/start"), sent(&seat, "turn/start")), (0, 0));
    host.says(true);
    seat.talks.start(WINDOW, "a", false).unwrap();
    seat.ready();
    assert!(!waits_for_account(&seat));
    seat.say("здравей");
    seat.quiet();
    assert_eq!((sent(&seat, "thread/start"), sent(&seat, "turn/start")), (1, 1));
}

#[test]
fn after_a_change_the_button_only_asks_the_host_again() {
    let (host, talks) = Host::talks(true);
    let seat = Seat::at(&talks, "a", &["record"], a_home(ACCOUNT));
    seat.ready();
    assert_eq!(host.heard().len(), 1);
    host.says(false);
    seat.say("account");
    seat.quiet();
    let held = |s: &Shown| (s.top.hold == Some(Hold::AccountChanged)).then_some(());
    seat.panel.until("the hold", held);
    assert!(waits_for_account(&seat));
    assert!(host.hears().last().unwrap().contains("drug@example.com"));
    // „Видях, продължи с него“ does not go past the host.
    seat.talks.account_seen(WINDOW, "a").unwrap();
    host.hears();
    seat.panel.until("the hold", held);
    assert!(seat.talks.say(WINDOW, "a", "продължи").is_err());
    assert_eq!(sent(&seat, "turn/start"), 1);
    // The same account as before, and the host still says no.
    log_in(&seat.home, ACCOUNT);
    seat.talks.account_seen(WINDOW, "a").unwrap();
    host.hears();
    seat.panel.until("the hold", held);
    host.says(true);
    seat.talks.account_seen(WINDOW, "a").unwrap();
    seat.panel.until("no hold", |s| s.top.hold.is_none().then_some(()));
    assert!(!waits_for_account(&seat));
    seat.say("продължи");
    seat.quiet();
    assert_eq!(sent(&seat, "turn/start"), 2);
    // Another account that the host lets work is no hold, also after a new start.
    seat.say("account");
    seat.quiet();
    seat.panel.until("the other account", |s| {
        let who = format!("{:?}", s.top.account);
        (who.contains("drug@example.com") && s.top.hold.is_none()).then_some(())
    });
    seat.talks.end(WINDOW, "a").unwrap();
    is_over(&seat);
    log_in(&seat.home, ACCOUNT);
    seat.talks.start(WINDOW, "a", false).unwrap();
    seat.ready();
    assert_eq!(seat.panel.see(|s| s.top.hold), None);
}

#[test]
fn a_turn_that_failed_because_of_the_login_holds_the_next_one() {
    let (host, talks) = Host::talks(true);
    let seat = Seat::at(&talks, "a", &["record"], a_home(ACCOUNT));
    seat.ready();
    seat.say("fail");
    seat.quiet();
    host.heard();
    assert_eq!(seat.panel.see(|s| s.top.hold), None);
    host.says(false);
    seat.say("refused");
    seat.quiet();
    // Held in the same moment in which the turn is over.
    assert_eq!(seat.panel.see(|s| s.top.hold), Some(Hold::AccountUnknown));
    assert!(waits_for_account(&seat));
    assert_eq!(host.hears(), ["a: refused"]);
    assert!(seat.talks.say(WINDOW, "a", "продължи").is_err());
    assert_eq!(sent(&seat, "turn/start"), 2);
    host.says(true);
    seat.talks.account_seen(WINDOW, "a").unwrap();
    seat.panel.until("no hold", |s| s.top.hold.is_none().then_some(()));
    seat.say("продължи");
    seat.quiet();

    // Without a host that is asked everything is as it was.
    let seat = Seat::new(&[]);
    seat.say("refused");
    seat.quiet();
    assert_eq!(seat.panel.see(|s| s.top.hold), None);
}

#[test]
fn the_host_hears_that_no_answer_came() {
    let home = a_home(ACCOUNT);
    let (host, talks) = Host::talks(true);
    let mut given = what(&["mute", "record"], &home);
    given.start.patience = Duration::from_secs(3);
    let panel = Panel::default();
    let to = panel.clone();
    let send = move |update| {
        to.take(update);
        true
    };
    talks.open(WINDOW, "a", || Some(given), send).unwrap();
    let problem = panel.until("a problem", |s| s.top.problem.clone());
    assert_eq!(problem, Problem::Other { why: "Codex не отговори навреме.".into() });
    assert_eq!(host.heard(), ["a: no answer"]);
}

fn choice(model: &str, effort: &str) -> Choice {
    Choice { model: Some(model.into()), effort: Some(effort.into()) }
}

fn by(model: &str, effort: &str) -> By {
    By { model: model.into(), effort: Some(effort.into()) }
}

impl Seat {
    fn choose(&self, choice: Choice) -> Result<(), String> {
        self.talks.choose(WINDOW, &self.place, choice)
    }

    /// Who gave each answer.
    fn by(&self) -> Vec<Option<By>> {
        let by = |e: &Entry| match e {
            Entry::Answer { by, .. } => Some(by.clone()),
            _ => None,
        };
        self.panel.see(|s| s.entries.iter().filter_map(by).collect())
    }

    /// What Codex was told with each turn, without the conversation and the input.
    fn told(&self) -> Vec<(Value, Value)> {
        let all = self.record("client ").into_iter().filter(|m| m["method"] == "turn/start");
        all.map(|m| (m["params"]["model"].clone(), m["params"]["effort"].clone())).collect()
    }
}

#[test]
fn a_chosen_model_reaches_the_next_turns_and_each_answer_says_who_gave_it() {
    let seat = Seat::new(&["play=which", "record"]);
    // Nothing is asked before somebody opens the list.
    assert_eq!(sent(&seat, "model/list"), 0);
    seat.panel.see(|s| {
        let open = s.top.conversation.as_ref().unwrap();
        assert_eq!((open.model.as_str(), open.effort.as_deref()), ("stand-in", Some("medium")));
        assert_eq!(s.top.choice, Choice::default());
    });
    // Without the list nothing can be chosen.
    seat.choose(choice("stand-in-max", "high")).unwrap_err();
    let offers = seat.talks.models(WINDOW, "a").unwrap();
    let names: Vec<_> = offers.iter().map(|o| (o.model.as_str(), o.pictures)).collect();
    assert_eq!(names, [("stand-in", true), ("stand-in-max", true), ("stand-in-mini", false)]);
    assert_eq!(seat.talks.models(WINDOW, "a").unwrap(), offers);
    assert_eq!(sent(&seat, "model/list"), 2, "the two pages are asked for once");

    seat.say("a");
    seat.quiet();
    seat.choose(choice("stand-in-max", "xhigh")).unwrap();
    seat.panel
        .until("the choice", |s| (s.top.choice == choice("stand-in-max", "xhigh")).then_some(()));
    for text in ["b", "c"] {
        seat.say(text);
        seat.quiet();
    }
    seat.choose(choice("stand-in", "low")).unwrap();
    seat.say("d");
    seat.quiet();
    let (max, low) = (by("stand-in-max", "xhigh"), by("stand-in", "low"));
    assert_eq!(
        seat.by(),
        [Some(by("stand-in", "medium")), Some(max.clone()), Some(max), Some(low)]
    );
    let answers = seat.answers();
    assert_eq!(answers[2], "Отговори моделът `stand-in-max` с усилие `xhigh`.");
    assert_eq!(answers[3], "Отговори моделът `stand-in` с усилие `low`.");
    // It is told once, and holds.
    let nothing = (Value::Null, Value::Null);
    let told = [nothing.clone(), (json!("stand-in-max"), json!("xhigh")), nothing];
    assert_eq!(seat.told()[..3], told);
    assert_eq!(seat.told()[3], (json!("stand-in"), json!("low")));
    seat.panel.see(|s| {
        let open = s.top.conversation.as_ref().unwrap();
        assert_eq!((open.model.as_str(), open.effort.as_deref()), ("stand-in", Some("low")));
    });
}

#[test]
fn what_is_not_in_the_list_is_not_chosen() {
    let seat = Seat::new(&[]);
    seat.talks.models(WINDOW, "a").unwrap();
    let only = |model: Option<&str>, effort: Option<&str>| Choice {
        model: model.map(Into::into),
        effort: effort.map(Into::into),
    };
    for bad in [
        choice("another", "low"),
        choice("stand-in-mini", "high"),
        only(Some("stand-in"), None),
        only(None, Some("low")),
    ] {
        seat.choose(bad.clone()).expect_err(&format!("{bad:?}"));
    }
    seat.panel.see(|s| assert_eq!(s.top.choice, Choice::default()));
    seat.choose(choice("stand-in-mini", "low")).unwrap();
    seat.choose(Choice::default()).unwrap();
    seat.panel.until("no choice", |s| (s.top.choice == Choice::default()).then_some(()));
}

#[test]
fn without_a_list_the_conversation_goes_on() {
    let seat = Seat::new(&["play=which", "no-models", "no-skills"]);
    let why = seat.talks.models(WINDOW, "a").unwrap_err();
    assert_eq!(why, "Codex отказа: the list of models cannot be read");
    seat.talks.skills(WINDOW, "a").unwrap_err();
    seat.say("a");
    seat.quiet();
    assert_eq!(seat.by(), [Some(by("stand-in", "medium"))]);
    seat.panel.see(|s| assert_eq!(s.top.problem, None));
}

type Choices = Arc<Mutex<Vec<(String, String, Choice)>>>;

/// A host that keeps what was chosen, and begins with this for every place.
fn choosing(first: Choice) -> (Arc<Talks>, Choices) {
    let heard = Choices::default();
    let to = Arc::clone(&heard);
    let me = Me { name: "a".into(), title: "A".into(), version: "1".into() };
    let talks = Talks::new(me).choosing(
        move |window, place| {
            assert_eq!((window, place), (WINDOW, "a"));
            first.clone()
        },
        move |window, place, choice| {
            to.lock().unwrap().push((window.into(), place.into(), choice.clone()));
        },
    );
    (Arc::new(talks), heard)
}

#[test]
fn the_host_keeps_the_choice_and_gives_it_back() {
    let (talks, heard) = choosing(choice("stand-in-max", "high"));
    let seat = Seat::at(&talks, "a", &["play=which", "record"], a_home(ACCOUNT));
    seat.ready();
    seat.panel.see(|s| assert_eq!(s.top.choice, choice("stand-in-max", "high")));
    // What was kept is compared with the list once.
    for _ in 0..2 {
        seat.say("a");
        seat.quiet();
    }
    assert_eq!(seat.by(), [Some(by("stand-in-max", "high")), Some(by("stand-in-max", "high"))]);
    assert_eq!(sent(&seat, "model/list"), 2, "the two pages are asked for once");
    assert!(heard.lock().unwrap().is_empty(), "nothing new was chosen");
    talks.models(WINDOW, "a").unwrap();
    for _ in 0..2 {
        seat.choose(choice("stand-in", "low")).unwrap();
    }
    let new = (WINDOW.into(), "a".into(), choice("stand-in", "low"));
    assert_eq!(*heard.lock().unwrap(), [new], "told once");
    // It outlives the server.
    talks.end(WINDOW, "a").unwrap();
    seat.panel.until("the end", |s| matches!(s.top.server, Server::Ended { .. }).then_some(()));
    seat.panel.see(|s| assert_eq!(s.top.choice, choice("stand-in", "low")));
    talks.start(WINDOW, "a", false).unwrap();
    seat.ready();
    // The list does not: another account may have logged in meanwhile.
    let before = sent(&seat, "model/list");
    seat.say("b");
    seat.quiet();
    assert_eq!(seat.by()[2], Some(by("stand-in", "low")));
    assert_eq!(sent(&seat, "model/list"), before + 2);
}

#[test]
fn a_kept_choice_that_codex_does_not_take_is_dropped_and_told() {
    let (talks, heard) = choosing(choice("gone", "low"));
    let seat = Seat::at(&talks, "a", &["play=which", "no-models"], a_home(ACCOUNT));
    seat.ready();
    seat.say("a");
    let why = seat.panel.until("the refusal", |s| match &s.entries[..] {
        [Entry::Person { sent: Sent::Refused { why, .. }, .. }] => Some(why.clone()),
        _ => None,
    });
    assert_eq!(why, "invalid thread settings override: unknown model `gone`");
    assert_eq!(*heard.lock().unwrap(), [(WINDOW.into(), "a".into(), Choice::default())]);
    seat.panel.see(|s| assert_eq!(s.top.choice, Choice::default()));
    seat.say("b");
    seat.quiet();
    assert_eq!(seat.by(), [Some(by("stand-in", "medium"))]);
}

/// Codex takes a model that it no longer has, and the turn fails: the first turn is not given
/// to it.
#[test]
fn a_kept_choice_that_is_no_longer_offered_is_dropped_before_the_turn() {
    let nothing = (Value::Null, Value::Null);
    let default = (json!("stand-in"), json!("medium"));
    for (kept, modes, effort, now, told) in [
        // The model is gone, or only the effort of it.
        (choice("gone", "low"), &["record"][..], None, by("stand-in", "medium"), nothing.clone()),
        (
            choice("stand-in-max", "low"),
            &["record"],
            Some("low"),
            by("stand-in", "medium"),
            nothing.clone(),
        ),
        // The conversation itself stands on the model that is gone.
        (choice("gone", "low"), &["record", "gone-model"], None, by("stand-in", "medium"), default),
    ] {
        let (talks, heard) = choosing(kept.clone());
        let modes = [&["play=which", "takes-any"], modes].concat();
        let seat = Seat::at(&talks, "a", &modes, a_home(ACCOUNT));
        seat.ready();
        seat.panel.see(|s| assert_eq!((&s.top.choice, &s.top.gone), (&kept, &None)));
        seat.say("a");
        seat.quiet();
        assert_eq!(seat.by(), [Some(now.clone())], "{kept:?}");
        assert_eq!(seat.told(), [told]);
        assert_eq!(*heard.lock().unwrap(), [(WINDOW.into(), "a".into(), Choice::default())]);
        let model = kept.model.unwrap();
        let gone = Gone { model, effort: effort.map(Into::into), now: now.clone() };
        seat.panel.see(|s| {
            assert_eq!(s.top.gone, Some(gone));
            assert_eq!(s.top.choice, Choice::default());
            assert_eq!(s.top.conversation.as_ref().unwrap().model, "stand-in");
        });
        // It is said until the next message, and the list is not asked for again.
        seat.say("b");
        seat.quiet();
        assert_eq!(seat.by(), [Some(now.clone()), Some(now)]);
        assert_eq!(seat.told()[1], nothing);
        assert_eq!(sent(&seat, "model/list"), 2);
        seat.panel.see(|s| assert_eq!(s.top.gone, None));
    }
}

#[test]
fn a_new_choice_ends_what_is_said_of_the_one_that_is_gone() {
    let (talks, _) = choosing(choice("gone", "low"));
    let seat = Seat::at(&talks, "a", &["play=which", "takes-any"], a_home(ACCOUNT));
    seat.ready();
    seat.say("a");
    seat.quiet();
    seat.panel.see(|s| assert!(s.top.gone.is_some()));
    seat.choose(choice("stand-in-max", "high")).unwrap();
    seat.panel.until("the choice", |s| {
        (s.top.gone.is_none() && s.top.choice == choice("stand-in-max", "high")).then_some(())
    });
}

/// As before: the turn is given to the kept model, and what comes of it is shown.
#[test]
fn a_kept_choice_goes_on_when_codex_gives_no_list() {
    let (talks, heard) = choosing(choice("gone", "low"));
    let modes = ["play=which", "takes-any", "no-models", "record"];
    let seat = Seat::at(&talks, "a", &modes, a_home(ACCOUNT));
    seat.ready();
    for n in 1..=2 {
        seat.say("a");
        seat.quiet();
        let failed = |e: &&Entry| matches!(e, Entry::TurnEnded { how: "failed", why } if why.contains("`gone` does not exist"));
        seat.panel.see(|s| {
            assert_eq!(s.entries.iter().filter(failed).count(), n);
            assert_eq!((&s.top.choice, &s.top.gone), (&choice("gone", "low"), &None));
        });
    }
    assert_eq!(seat.told()[0], (json!("gone"), json!("low")));
    assert_eq!(sent(&seat, "model/list"), 1, "asked for once");
    assert!(heard.lock().unwrap().is_empty());
}

/// A choice that was made for one account is looked at again for another.
#[test]
fn after_a_change_of_the_account_the_choice_is_compared_again() {
    let seat = Seat::new(&["play=account", "record"]);
    seat.talks.models(WINDOW, "a").unwrap();
    seat.choose(choice("stand-in-max", "high")).unwrap();
    seat.say("a");
    seat.panel.until("the hold", |s| {
        (s.top.hold == Some(Hold::AccountChanged) && s.top.turn.is_none()).then_some(())
    });
    assert_eq!(sent(&seat, "model/list"), 2);
    seat.talks.account_seen(WINDOW, "a").unwrap();
    seat.panel.until("no hold", |s| s.top.hold.is_none().then_some(()));
    seat.say("b");
    seat.panel.until("the second turn", |s| (s.entries.len() > 3).then_some(()));
    assert_eq!(sent(&seat, "model/list"), 4);
    assert_eq!(seat.told().len(), 2);
}

#[test]
fn a_turn_that_codex_gave_to_another_model_is_shown_as_that_one() {
    let seat = Seat::new(&["play=which", "reroute"]);
    seat.say("a");
    seat.quiet();
    assert_eq!(seat.by(), [Some(by("stand-in-mini", "medium"))]);
    seat.panel.see(|s| assert_eq!(s.top.conversation.as_ref().unwrap().model, "stand-in"));
}

const DOT: &str = "data:image/png;base64,AAAA";

fn picture(url: &str) -> Picture {
    Picture { name: "снимка.png".into(), url: url.into() }
}

#[test]
fn a_picture_and_a_skill_go_with_the_line() {
    let seat = Seat::new(&["play=which", "record"]);
    let say = |text: &str, pictures: Vec<Picture>, skills: &[&str]| {
        let skills = skills.iter().map(|s| (*s).into()).collect();
        seat.talks.say_with(
            WINDOW,
            "a",
            Letter { text: text.into(), pictures, skills, ..Letter::default() },
        )
    };
    // Only a skill that Codex has named.
    say("$otchet", vec![], &["otchet"]).unwrap_err();
    let skills = seat.talks.skills(WINDOW, "a").unwrap();
    let names: Vec<_> = skills.iter().map(|s| (s.name.as_str(), s.scope.as_str())).collect();
    assert_eq!(names, [("otchet", "repo"), ("snimki", "user")], "one is switched off");
    say("$spryan", vec![], &["spryan"]).unwrap_err();
    say("a", vec![picture("https://example.com/a.png")], &[]).unwrap_err();
    say("a", vec![picture(DOT); 6], &[]).unwrap_err();
    say(" ", vec![], &[]).unwrap_err();
    seat.panel.see(|s| assert!(s.entries.is_empty()));

    say("$otchet виж", vec![picture(DOT); 5], &["otchet"]).unwrap();
    seat.quiet();
    say("", vec![picture(DOT)], &[]).unwrap();
    seat.quiet();
    seat.panel.see(|s| {
        let Entry::Person { text, pictures, skills, sent, .. } = &s.entries[0] else { panic!() };
        assert_eq!((text.as_str(), pictures.len(), sent), ("$otchet виж", 5, &Sent::Yes));
        assert_eq!((pictures[0].as_str(), skills[0].as_str()), ("снимка.png", "otchet"));
    });
    let turns: Vec<_> =
        seat.record("client ").into_iter().filter(|m| m["method"] == "turn/start").collect();
    let input = turns[0]["params"]["input"].as_array().unwrap();
    let path = seat.home.path().join("skills/otchet/SKILL.md");
    let path = path.components().collect::<PathBuf>();
    assert_eq!(input.len(), 7);
    assert_eq!(input[1], json!({ "type": "image", "url": DOT }));
    assert_eq!(input[6], json!({ "type": "skill", "name": "otchet", "path": path }));
    assert_eq!(turns[1]["params"]["input"], json!([{ "type": "image", "url": DOT }]));

    // The model that takes only text gets no picture.
    seat.talks.models(WINDOW, "a").unwrap();
    seat.choose(choice("stand-in-mini", "low")).unwrap();
    let why = say("a", vec![picture(DOT)], &[]).unwrap_err();
    assert_eq!(why, "Моделът stand-in-mini не приема картини.");
    say("a", vec![], &[]).unwrap();
}

/// After Project Desk was closed the pictures are counted; what they showed is with Codex.
#[test]
fn an_earlier_turn_with_a_picture_is_shown_as_it_was_sent() {
    let seat = Seat::new(&["play=which"]);
    let letter =
        Letter { text: "виж".into(), pictures: vec![picture(DOT)], ..Letter::default() };
    seat.talks.say_with(WINDOW, "a", letter).unwrap();
    seat.quiet();
    let mut again = what(&["play=which"], &seat.home);
    again.conversation = Some("conversation-1".into());
    let panel = Panel::default();
    let to = panel.clone();
    let send = move |update| {
        to.take(update);
        true
    };
    seat.talks.open(WINDOW, "b", || Some(again), send).unwrap();
    let entries = panel.until("the earlier turn", |s| {
        (s.top.state == Some(Doing::Idle)).then(|| s.entries.clone())
    });
    let Entry::Person { text, sent: Sent::Yes, pictures, .. } = &entries[0] else { panic!() };
    assert_eq!((text.as_str(), pictures), ("виж", &vec![String::new()]));
    assert!(matches!(&entries[1], Entry::Answer { by: None, finished: true, .. }));
}

#[test]
fn a_conversation_is_made_shorter_only_when_there_is_something() {
    let seat = Seat::new(&["fill", "record"]);
    let compact = || seat.talks.compact(WINDOW, "a");
    compact().unwrap_err();
    assert_eq!(sent(&seat, "thread/compact/start"), 0);
    seat.say("a");
    seat.quiet();
    let fill = |used| Some(Fill { used, whole: Some(200_000) });
    seat.panel.until("how full it is", |s| (s.top.fill == fill(41_000)).then_some(()));
    compact().unwrap();
    let shorter = |s: &Shown| {
        let is_it = |e: &Entry| matches!(e, Entry::Did { what, .. } if what == "contextCompaction");
        (s.top.turn.is_none() && s.entries.iter().any(is_it)).then_some(())
    };
    seat.panel.until("the shorter conversation", shorter);
    assert_eq!(sent(&seat, "thread/compact/start"), 1);
    seat.say("wait");
    seat.panel.until("a turn", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
    compact().unwrap_err();
}

/// Codex runs helpers in conversations of their own beside this one.
#[test]
fn how_full_a_helper_is_is_not_said_of_this_conversation() {
    let seat = Seat::new(&[]);
    let line = |conversation: &str, tokens: u64| {
        let count = json!({ "cachedInputTokens": 0, "inputTokens": tokens, "outputTokens": 0,
            "reasoningOutputTokens": 0, "totalTokens": tokens });
        let usage = json!({ "last": count, "total": count, "modelContextWindow": null });
        json!({ "method": "thread/tokenUsage/updated",
            "params": { "threadId": conversation, "turnId": "t", "tokenUsage": usage } })
    };
    let lines = format!("{}\n{}\n", line("conversation-1", 500), line("helper", 7));
    std::fs::write(seat.home.path().join("say.jsonl"), lines).unwrap();
    seat.say("say");
    seat.quiet();
    seat.panel.see(|s| assert_eq!(s.top.fill, Some(Fill { used: 500, whole: None })));
}

/// The number of such a turn comes only with its beginning.
#[test]
fn making_it_shorter_can_be_stopped_before_it_has_a_number() {
    let seat = Seat::new(&["slow-compact", "record"]);
    seat.say("a");
    seat.quiet();
    seat.talks.compact(WINDOW, "a").unwrap();
    seat.talks.stop(WINDOW, "a").unwrap();
    seat.panel.see(|s| assert_eq!(s.top.turn, Some(Turn::Stops)));
    seat.quiet();
    assert_eq!(sent(&seat, "turn/interrupt"), 1);
    seat.panel.see(|s| {
        assert!(matches!(s.entries.last(), Some(Entry::TurnEnded { how: "interrupted", .. })));
    });
}

/// An account that is not confirmed is not used for a list either.
#[test]
fn no_list_is_asked_while_the_account_is_not_seen() {
    let seat = Seat::new(&["play=account", "record"]);
    seat.say("a");
    seat.panel.until("the hold", |s| (s.top.hold == Some(Hold::AccountChanged)).then_some(()));
    seat.quiet();
    seat.talks.models(WINDOW, "a").unwrap_err();
    seat.talks.skills(WINDOW, "a").unwrap_err();
    seat.talks.compact(WINDOW, "a").unwrap_err();
    for method in ["model/list", "skills/list", "thread/compact/start"] {
        assert_eq!(sent(&seat, method), 0, "{method}");
    }
    seat.talks.account_seen(WINDOW, "a").unwrap();
    assert_eq!(seat.talks.models(WINDOW, "a").unwrap().len(), 3);
}

fn letter(text: &str) -> Letter {
    Letter { text: text.into(), ..Letter::default() }
}

impl Seat {
    /// Says it, and waits until Codex works on it.
    fn begin(&self, text: &str) {
        self.say(text);
        self.panel.until("the turn", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
    }

    fn add(&self, text: &str) -> Result<(), String> {
        self.talks.add(WINDOW, &self.place, letter(text))
    }

    fn limits(&self, what: &str, good: impl Fn(&Limits) -> bool) -> Limits {
        self.panel.until(what, |s| s.top.limits.clone().filter(&good))
    }
}

fn used(limits: &Limits) -> Option<i64> {
    Some(limits.all.first()?.primary?.used_percent)
}

#[test]
fn a_message_in_the_middle_of_a_turn_is_added_to_it() {
    let seat = Seat::new(&["record"]);
    seat.talks.models(WINDOW, "a").unwrap();
    seat.choose(choice("stand-in-mini", "low")).unwrap();
    seat.begin("wait");
    // What the model of this turn does not take is refused here as it is before a turn.
    let with_picture = Letter { pictures: vec![picture(DOT)], ..letter("а") };
    let why = seat.talks.add(WINDOW, "a", with_picture).unwrap_err();
    assert_eq!(why, "Моделът stand-in-mini не приема картини.");
    seat.add(" ").unwrap_err();
    seat.panel.until("a part", |s| (s.entries.len() == 2).then_some(()));
    seat.add("и копията").unwrap();
    seat.quiet();
    seat.panel.see(|s| {
        assert_eq!(s.entries[0], person("wait", Sent::Yes));
        assert!(matches!(&s.entries[1], Entry::Answer { text, .. } if text == "до средата"));
        assert_eq!(s.entries[2], added("и копията", Sent::Yes));
        assert_eq!(s.entries.len(), 4);
        assert_eq!(s.top.server, Server::Alive);
    });
    assert_eq!(seat.answers()[1], "Видях какво добави: „и копията“. Вземам го предвид.");
    let all = seat.record("client ");
    let steers: Vec<_> = all.iter().filter(|m| m["method"] == "turn/steer").collect();
    assert_eq!(steers.len(), 1);
    let params = &steers[0]["params"];
    assert_eq!(params["input"], json!([{ "type": "text", "text": "и копията" }]));
    assert!(params["model"].is_null() && params["effort"].is_null());
    assert_eq!(sent(&seat, "turn/start"), 1);
}

#[test]
fn what_comes_too_late_is_not_lost_and_not_sent_as_a_new_turn() {
    let seat = Seat::new(&["late", "record"]);
    let why = seat.add("рано е").unwrap_err();
    assert!(why.contains("„Изпрати“ започва с него нов ход"), "{why}");
    assert_eq!(seat.panel.see(|s| s.entries.len()), 0);
    seat.begin("wait");
    seat.panel.until("a part", |s| (s.entries.len() == 2).then_some(()));
    // Here it still works, and Codex has just finished.
    let why = seat.add("и копията").unwrap_err();
    assert!(why.contains("Ходът вече свърши") && why.contains("Текстът е в полето"), "{why}");
    seat.quiet();
    seat.panel.see(|s| {
        assert_eq!(s.entries[2], added("и копията", Sent::Refused { why, late: false }));
    });
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!((sent(&seat, "turn/start"), sent(&seat, "turn/steer")), (1, 1));
    // It goes as a new turn when the person says so.
    seat.begin("wait");
}

#[test]
fn a_turn_that_makes_it_shorter_takes_no_message() {
    let seat = Seat::new(&["slow-compact", "record"]);
    seat.say("a");
    seat.quiet();
    seat.talks.compact(WINDOW, "a").unwrap();
    seat.panel.until("it works", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
    assert!(seat.panel.see(|s| s.top.compacts));
    let why = seat.add("и копията").unwrap_err();
    assert_eq!(why, "Codex съкращава разговора и сега не приема съобщения.");
    assert_eq!(sent(&seat, "turn/steer"), 0);
    seat.talks.stop(WINDOW, "a").unwrap();
    seat.quiet();
    assert!(!seat.panel.see(|s| s.top.compacts));
    seat.begin("wait");
    assert!(!seat.panel.see(|s| s.top.compacts));
}

#[test]
fn nothing_is_added_while_the_turn_is_stopped_or_the_account_is_held() {
    let seat = Seat::new(&["record", "slow-stop"]);
    seat.begin("wait");
    seat.talks.stop(WINDOW, "a").unwrap();
    assert!(seat.add("и копията").unwrap_err().contains("се прекъсва"));
    seat.quiet();
    seat.say("account");
    seat.panel.until("the hold", |s| (s.top.hold == Some(Hold::AccountChanged)).then_some(()));
    seat.add("и копията").unwrap_err();
    // Another one logs in while a turn goes on: the turn is not stopped, and takes nothing more.
    let seat = Seat::new(&["record"]);
    seat.begin("account-wait");
    seat.panel.until("the hold", |s| (s.top.hold == Some(Hold::AccountChanged)).then_some(()));
    assert!(seat.panel.see(|s| s.top.turn == Some(Turn::Works)));
    assert!(seat.add("и копията").unwrap_err().contains("виж какво пише горе"));
    assert_eq!(sent(&seat, "turn/steer"), 0);
}

#[test]
fn without_an_answer_nobody_says_that_it_was_added() {
    let home = a_home(ACCOUNT);
    let mut given = what(&["record"], &home);
    given.start.patience = Duration::from_secs(3);
    let panel = Panel::default();
    let to = panel.clone();
    let send = move |update| {
        to.take(update);
        true
    };
    let talks = talks();
    talks.open(WINDOW, "a", || Some(given), send).unwrap();
    panel.until("it is open", |s| (s.top.state == Some(Doing::Idle)).then_some(()));
    talks.say(WINDOW, "a", "wait").unwrap();
    panel.until("the turn", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
    std::fs::write(home.path().join("answer-turn-steer.json"), "").unwrap();
    // No error: the text does not go back to the line, or it could be sent twice.
    talks.add(WINDOW, "a", letter("и копията")).unwrap();
    panel.until("the doubt", |s| {
        s.entries.contains(&added("и копията", Sent::Unsure)).then_some(())
    });
}

#[test]
fn an_earlier_turn_shows_what_was_added_to_it() {
    let home = a_home(ACCOUNT);
    let said = |id: &str, text: &str| json!({ "type": "userMessage", "id": id, "content": [{ "type": "text", "text": text }] });
    let answer = json!({ "type": "agentMessage", "id": "c", "text": "добре" });
    let turn = |id: &str, items: Value| json!({ "id": id, "status": "completed", "items": items, "error": null });
    let turns = json!([
        turn("t1", json!([said("a", "подреди"), answer, said("b", "и копията")])),
        turn("t2", json!([said("a", "после")])),
    ]);
    std::fs::write(home.path().join("conversation-1.json"), turns.to_string()).unwrap();
    let mut given = what(&[], &home);
    given.conversation = Some("conversation-1".into());
    let panel = Panel::default();
    let to = panel.clone();
    let send = move |update| {
        to.take(update);
        true
    };
    let talks = talks();
    talks.open(WINDOW, "a", || Some(given), send).unwrap();
    let all = panel.until("the earlier turns", |s| {
        (s.top.state == Some(Doing::Idle)).then(|| s.entries.clone())
    });
    assert_eq!(all[0], person("подреди", Sent::Yes));
    assert_eq!(all[2], added("и копията", Sent::Yes));
    assert_eq!(all[3], person("после", Sent::Yes));
}

#[test]
fn the_limits_are_read_at_the_opening_and_after_each_turn_and_by_no_clock() {
    let seat = Seat::new(&["record"]);
    let first = seat.limits("the limits", |_| true);
    let (one, two) = (first.all[0].primary.unwrap(), first.all[0].secondary.unwrap());
    assert_eq!((one.used_percent, one.minutes), (37, Some(300)));
    assert_eq!((two.used_percent, two.minutes), (12, Some(10_080)));
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
    assert!((now.as_secs().cast_signed() - one.at).abs() < 60);
    assert!(one.resets_at.unwrap() > one.at);
    assert!(!first.none && first.why.is_none());
    std::thread::sleep(Duration::from_secs(2));
    assert_eq!(sent(&seat, "account/rateLimits/read"), 1);
    seat.say("a");
    seat.limits("the limits after the turn", |l| used(l) == Some(38));
    assert_eq!(sent(&seat, "account/rateLimits/read"), 2);
    let all = seat.record("client ");
    let asked = all.iter().find(|m| m["method"] == "account/rateLimits/read").unwrap();
    assert_eq!(asked["params"], json!({ "excludeResetCreditDetails": true }));
    // Of a server that has ended nothing is said.
    seat.talks.end(WINDOW, "a").unwrap();
    is_over(&seat);
    assert_eq!(seat.panel.see(|s| s.top.limits.clone()), None);
}

#[test]
fn what_codex_says_of_the_limits_by_itself_is_joined_to_what_is_known() {
    let seat = Seat::new(&["tells-limits"]);
    let first = seat.limits("the limits", |_| true);
    // The time of each number is its own.
    std::thread::sleep(Duration::from_millis(1_100));
    seat.begin("wait");
    let now = seat.limits("the new number", |l| used(l) == Some(61));
    assert_eq!(now.all.len(), 1);
    assert_eq!(now.all[0].secondary, first.all[0].secondary);
    assert_eq!(now.all[0].credits, first.all[0].credits);
    assert!(now.all[0].primary.unwrap().at > first.all[0].primary.unwrap().at);
}

#[test]
fn the_host_is_told_of_the_limits_also_when_nothing_else_has_changed() {
    let (talks, told) = telling();
    let seat = Seat::at(&talks, "a", &["tells-limits"], a_home(ACCOUNT));
    seat.ready();
    let used_now = || used(&seat.talks.limits(WINDOW, "a")?);
    seat.limits("the limits", |_| true);
    assert_eq!(used_now(), Some(37));
    // They are read after the opening was told, so they come with the same standing once more.
    let none = |all: &mut Vec<desk_conversation::Told>| !all.windows(2).any(|two| two[0] == two[1]);
    let all = told.0.lock().unwrap();
    let (all, over) = told.1.wait_timeout_while(all, PATIENCE, none).unwrap();
    assert!(!over.timed_out(), "{all:#?}");
    drop(all);
    // A number that comes with another change is told with it.
    seat.begin("wait");
    seat.limits("the new number", |l| used(l) == Some(61));
    assert_eq!(used_now(), Some(61));
    seat.talks.close(WINDOW, "a");
    assert_eq!(seat.talks.limits(WINDOW, "a"), None);
}

#[test]
fn an_account_without_limits_and_a_reading_that_fails_are_two_things() {
    let limits = |modes: &[&str], account: &str| {
        let seat = Seat::at(&talks(), "a", modes, a_home(account));
        seat.ready();
        seat.limits("an answer about the limits", |_| true)
    };
    assert!(limits(&["no-limits"], ACCOUNT).none);
    let key = limits(&[], r#"{ "type": "apiKey" }"#);
    assert_eq!(key, Limits { none: true, ..Limits::default() });
    let failed = limits(&["no-usage"], ACCOUNT);
    assert!(!failed.none && failed.all.is_empty());
    assert!(failed.why.unwrap().contains("the network is down"));

    // What was read before stays when the next reading gives nothing.
    let seat = Seat::new(&[]);
    let first = seat.limits("the limits", |_| true);
    std::fs::write(seat.home.path().join("limits.json"), "{}").unwrap();
    seat.say("a");
    let after = seat.limits("the failure", |l| l.why.is_some());
    assert_eq!(after.all, first.all);
}

#[test]
fn the_limits_of_an_account_that_is_not_confirmed_are_not_read_and_not_shown() {
    let seat = Seat::new(&["record"]);
    seat.limits("the limits", |_| true);
    seat.say("account");
    seat.panel.until("the hold", |s| (s.top.hold == Some(Hold::AccountChanged)).then_some(()));
    seat.quiet();
    let asked = sent(&seat, "account/rateLimits/read");
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(seat.panel.see(|s| s.top.limits.clone()), None);
    assert_eq!(sent(&seat, "account/rateLimits/read"), asked);
    seat.talks.account_seen(WINDOW, "a").unwrap();
    seat.limits("the limits of the other account", |_| true);

    // Nor what the turn that still goes on says of them, nor an answer to a question from before.
    for mode in ["tells-limits", "late-limits"] {
        let seat = Seat::new(&[mode]);
        seat.begin("account-wait");
        seat.panel.until("the hold", |s| (s.top.hold == Some(Hold::AccountChanged)).then_some(()));
        seat.talks.stop(WINDOW, "a").unwrap();
        seat.quiet();
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(seat.panel.see(|s| s.top.limits.clone()), None, "{mode}");
    }

    // The same with a host that is asked.
    let (host, talks) = Host::talks(false);
    let seat = Seat::at(&talks, "a", &["record"], a_home(ACCOUNT));
    seat.problem();
    is_over(&seat);
    assert_eq!(sent(&seat, "account/rateLimits/read"), 0);
    host.says(true);
    seat.talks.start(WINDOW, "a", false).unwrap();
    seat.limits("the limits", |_| true);
    host.says(false);
    seat.say("refused");
    seat.panel.until("the hold", |s| (s.top.hold == Some(Hold::AccountUnknown)).then_some(()));
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(seat.panel.see(|s| s.top.limits.clone()), None);
    host.says(true);
    seat.talks.account_seen(WINDOW, "a").unwrap();
    seat.limits("the limits", |_| true);
}

/// The files of a project, with some that must not be named.
fn with_files(seat: &Seat) -> PathBuf {
    let root = seat.home.path().to_path_buf();
    for path in [
        "бележка едно.md",
        "под/бележка едно.md",
        "под/бележка.txt",
        ".env",
        ".env.local",
        ".env.example",
        "под/.ENV",
        ".git/env-бележка",
        // The sign turns the end of the name round, so that it reads „тайнаexe.md“.
        "тайна\u{202e}dm.exe",
    ] {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "нищо").unwrap();
    }
    root
}

fn found(seat: &Seat, letters: &str) -> Vec<String> {
    let found = seat.talks.find_files(WINDOW, "a", letters).unwrap();
    let mut all: Vec<_> = found.files.into_iter().map(|f| f.path).collect();
    all.sort();
    all
}

#[test]
fn a_file_of_the_project_is_found_and_codex_gets_its_whole_path() {
    let seat = Seat::new(&["play=which", "record"]);
    let root = with_files(&seat);
    assert_eq!(found(&seat, ""), [""; 0]);
    assert_eq!(found(&seat, "няма такова"), [""; 0]);
    let all = ["бележка едно.md", "под/бележка едно.md", "под/бележка.txt"];
    assert_eq!(found(&seat, "бележка"), all);
    let search = seat.talks.find_files(WINDOW, "a", "под/бележка едно").unwrap();
    let whole = root.components().chain(Path::new("под/бележка едно.md").components());
    let whole = whole.collect::<PathBuf>().to_str().unwrap().to_owned();
    assert_eq!((&*search.files[0].name, &search.files[0].whole), ("бележка едно.md", &whole));
    assert!(!search.more);

    let named =
        |at, path: &str| Named { at, name: "бележка едно.md".into(), path: path.into() };
    let say =
        |text: &str, files| seat.talks.say_with(WINDOW, "a", Letter { files, ..letter(text) });
    const LINE: &str = "Виж @бележка едно.md и кажи";
    say(LINE, vec![named(4, "под/бележка едно.md")]).unwrap();
    seat.quiet();
    // The conversation keeps what was typed, and the path beside it.
    seat.panel.see(|s| {
        let Entry::Person { text, files, .. } = &s.entries[0] else { panic!() };
        assert_eq!((text.as_str(), files), (LINE, &vec![whole.clone()]));
    });
    let turn = seat.record("client ").into_iter().find(|m| m["method"] == "turn/start").unwrap();
    let text = format!("Виж \"{whole}\" и кажи");
    assert_eq!(turn["params"]["input"], json!([{ "type": "text", "text": text }]));

    // Nothing is sent when it does not stand in the text, or is gone, or was never offered.
    let before = seat.panel.see(|s| s.entries.len());
    say(LINE, vec![named(3, "под/бележка едно.md")]).unwrap_err();
    std::fs::remove_file(root.join("под/бележка едно.md")).unwrap();
    let why = say(LINE, vec![named(4, "под/бележка едно.md")]).unwrap_err();
    assert!(why.contains("под/бележка едно.md"), "{why}");
    for bad in [
        ".env",
        "под/.ENV",
        "под",
        "",
        ".",
        "под/../бележка едно.md",
        "C:/Windows/win.ini",
        ".git/env-бележка",
        ".env::$DATA",
    ] {
        say(LINE, vec![named(4, bad)]).expect_err(bad);
    }
    let many = |n: usize| {
        let files = (0..n).map(|i| named(i * 17, "бележка едно.md")).collect();
        say(&"@бележка едно.md ".repeat(n), files)
    };
    assert!(many(21).unwrap_err().contains("най-много 20"));
    assert_eq!(seat.panel.see(|s| s.entries.len()), before);
    assert_eq!(sent(&seat, "turn/start"), 1);
}

#[test]
fn keys_and_what_lies_outside_the_project_are_not_offered() {
    let seat = Seat::new(&[]);
    let root = with_files(&seat);
    let outside = a_folder();
    std::fs::write(outside.path().join("чужда бележка.md"), "нищо").unwrap();
    let link = |name: &str, to: &Path| {
        let made =
            Command::new("cmd").args(["/c", "mklink", "/J"]).arg(root.join(name)).arg(to).output();
        assert!(made.unwrap().status.success());
    };
    link("навън", outside.path());
    link("вътре", &root.join("под"));
    assert_eq!(found(&seat, "env"), [".env.example"]);
    assert_eq!(found(&seat, "чужда"), [""; 0]);
    assert_eq!(found(&seat, "вътре/бележка"), ["вътре/бележка едно.md", "вътре/бележка.txt"]);
    assert_eq!(found(&seat, "git"), [""; 0]);
    assert_eq!(found(&seat, "тайна"), [""; 0]);

    // The keys under another name. Windows lets not everyone make such a link, and not every
    // disk gives short names: what cannot be made here is said and not tried.
    let named = |path: &str| Named { at: 0, name: "друго".into(), path: path.into() };
    let say = |path: &str| {
        let files = vec![named(path)];
        seat.talks.say_with(WINDOW, "a", Letter { files, ..letter("@друго") })
    };
    match std::os::windows::fs::symlink_file(root.join(".env"), root.join("друго")) {
        Ok(()) => {
            assert_eq!(found(&seat, "друго"), [""; 0]);
            say("друго").unwrap_err();
        }
        Err(why) => println!("NOT TRIED: a link to the keys: {why}"),
    }
    if root.join("ENV~1").exists() {
        say("ENV~1").unwrap_err();
    } else {
        println!("NOT TRIED: the short name of the keys: this disk gives none");
    }
}

/// A folder that only points elsewhere, as anybody can make one.
fn junction(link: &Path, to: &Path) {
    let made = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(link).arg(to).output();
    assert!(made.unwrap().status.success());
}

#[test]
fn bulgarian_quotes_and_dashes_in_a_name_hide_nothing() {
    let seat = Seat::new(&["play=which", "record"]);
    let root = with_files(&seat);
    let file = "Роман „Под игото“ – глава 5….md";
    std::fs::write(root.join(file), "ред").unwrap();
    assert_eq!(found(&seat, "Роман"), [file]);
    assert_eq!(seat.talks.name_file(WINDOW, "a", file).unwrap().path, file);
}

#[test]
fn a_file_that_the_window_points_at_passes_the_checks_of_the_search() {
    let seat = Seat::new(&["play=which", "record"]);
    let root = with_files(&seat);
    let whole = |path: &str| {
        let all = root.components().chain(Path::new(path).components());
        all.collect::<PathBuf>().to_str().unwrap().to_owned()
    };
    let name = |path: &str| seat.talks.name_file(WINDOW, "a", path);
    let note = Found {
        name: "бележка едно.md".into(),
        path: "под/бележка едно.md".into(),
        whole: whole("под/бележка едно.md"),
    };
    // In the folder of the project, or whole: then a file of another project is no mistake that
    // can pass for one of this.
    assert_eq!(name("под/бележка едно.md").unwrap(), note);
    assert_eq!(name("под\\бележка едно.md").unwrap(), note);
    assert_eq!(name(&note.whole).unwrap(), note);
    assert_eq!(name(".env.example").unwrap().path, ".env.example");

    let outside = a_folder();
    std::fs::write(outside.path().join("чужда.md"), "нищо").unwrap();
    let other = outside.path().join("чужда.md").to_str().unwrap().to_owned();
    junction(&root.join("връзка"), outside.path());
    junction(&root.join("към git"), &root.join(".git"));
    junction(&root.join("вътре"), &root.join("под"));
    assert_eq!(name("вътре/бележка.txt").unwrap().path, "вътре/бележка.txt");

    let project = "Файлът не е в папката на проекта.";
    let link = "Това е връзка към място извън папката на проекта.";
    let keys = "Файловете .env пазят ключове и не се дават на сесия.";
    let git = "Файловете в папката .git не се дават на сесия.";
    let gone = "Файлът вече го няма или не се чете.";
    let hidden = "В името има скрит знак, затова файлът не се дава.";
    for (path, why) in [
        ("", project),
        ("..", project),
        ("../чужда.md", project),
        ("под/../../чужда.md", project),
        (&other, project),
        ("C:\\Windows\\win.ini", project),
        ("C:win.ini", project),
        ("\\Windows\\win.ini", project),
        ("\\\\nowhere.example\\share\\a.md", project),
        ("бележка едно.md:скрит", project),
        (&format!("{}\\..\\чужда.md", root.display()), project),
        ("връзка/чужда.md", link),
        ("връзка", link),
        (".env", keys),
        (".ENV", keys),
        (".env.", keys),
        (".env.local", keys),
        ("под/.ENV", keys),
        ("вътре/.env", keys),
        (".git/env-бележка", git),
        (".GIT/env-бележка", git),
        ("към git/env-бележка", git),
        ("под", "Това е папка, а не файл."),
        ("няма.md", gone),
        ("тайна\u{202e}dm.exe", hidden),
    ] {
        assert_eq!(name(path).unwrap_err(), why, "{path}");
        // The search says the same of what is there.
        let picture = seat.talks.project_picture(WINDOW, "a", path).unwrap_err();
        assert_eq!(picture, NotGiven::Words(why.into()), "{path}");
    }
    if root.join("ENV~1").exists() {
        assert_eq!(name("ENV~1").unwrap_err(), keys);
    } else {
        println!("NOT TRIED: the short name of the keys: this disk gives none");
    }
    match std::os::windows::fs::symlink_file(root.join(".env"), root.join("друго")) {
        Ok(()) => assert_eq!(name("друго").unwrap_err(), keys),
        Err(why) => println!("NOT TRIED: a link to the keys: {why}"),
    }

    // What it gave goes in a message, and Codex was not asked for anything before.
    let files = vec![Named { at: 4, name: note.name.clone(), path: note.path.clone() }];
    seat.talks.say_with(WINDOW, "a", Letter { files, ..letter("виж @бележка едно.md") }).unwrap();
    seat.panel.until("the end of the turn", |s| s.top.turn.is_none().then_some(()));
    let turn = seat.record("client ").into_iter().find(|m| m["method"] == "turn/start").unwrap();
    assert_eq!(turn["params"]["input"][0]["text"], format!("виж \"{}\"", note.whole));
    assert_eq!(sent(&seat, "fuzzyFileSearch"), 0, "Codex was not asked for it");
    seat.talks.name_file(WINDOW, "no such place", "под/бележка.txt").unwrap_err();
}

#[test]
fn a_picture_that_the_window_points_at_is_read_as_a_dropped_one() {
    let seat = Seat::new(&["play=which"]);
    let root = with_files(&seat);
    let picture = |path: &str| seat.talks.project_picture(WINDOW, "a", path);
    let png = |length: usize| {
        let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
        bytes.resize(length, 7);
        bytes
    };
    std::fs::write(root.join("под/изгрев.png"), png(100)).unwrap();
    assert_eq!(picture("под/изгрев.png").unwrap(), png(100));
    // By how it begins and not by its name, and with the limit of a dropped one.
    std::fs::write(root.join("договор.png"), "password: измислена").unwrap();
    assert_eq!(picture("договор.png"), Err(NotGiven::Taken(NotTaken::Kind)));
    std::fs::write(root.join("голяма.png"), png(8 * 1024 * 1024 + 1)).unwrap();
    assert_eq!(picture("голяма.png"), Err(NotGiven::Taken(NotTaken::Size)));

    let outside = a_folder();
    std::fs::write(outside.path().join("чужда.png"), png(100)).unwrap();
    junction(&root.join("връзка"), outside.path());
    for path in ["връзка/чужда.png", outside.path().join("чужда.png").to_str().unwrap()]
    {
        assert!(matches!(picture(path), Err(NotGiven::Words(_))), "{path}");
    }
}

#[test]
fn a_search_with_many_files_says_that_there_are_more() {
    let seat = Seat::new(&["thousand"]);
    let many = seat.home.path().join("много");
    std::fs::create_dir(&many).unwrap();
    for n in 0..1_200 {
        std::fs::write(many.join(format!("лист {n}.txt")), "").unwrap();
    }
    let all = seat.talks.find_files(WINDOW, "a", "лист").unwrap();
    assert_eq!((all.files.len(), all.more), (1_000, true));

    // As many as Codex gives at most.
    let seat = Seat::new(&[]);
    let few = seat.home.path().join("петдесет");
    std::fs::create_dir(&few).unwrap();
    for n in 0..50 {
        std::fs::write(few.join(format!("лист {n}.txt")), "").unwrap();
    }
    let all = seat.talks.find_files(WINDOW, "a", "лист").unwrap();
    assert_eq!((all.files.len(), all.more), (50, true));

    let seat = Seat::new(&["no-search"]);
    let why = seat.talks.find_files(WINDOW, "a", "лист").unwrap_err();
    assert_eq!(why, "Codex отказа: the files cannot be read");
    seat.say("account");
    seat.panel.until("the hold", |s| (s.top.hold == Some(Hold::AccountChanged)).then_some(()));
    let why = seat.talks.find_files(WINDOW, "a", "лист").unwrap_err();
    assert!(why.contains("виж какво пише горе"), "{why}");
}

// ---- A review of changes ----

/// Git for making the repositories of these tests, with nothing of the person's own settings.
fn git(place: &Path, arguments: &[&str]) -> String {
    let done = Command::new("git")
        .args(["-c", "core.autocrlf=false", "-c", "user.name=Проба"])
        .args(["-c", "user.email=proba@example.com", "-C"])
        .arg(place)
        .args(arguments)
        .env("GIT_CONFIG_GLOBAL", "NUL")
        .output()
        .unwrap();
    assert!(done.status.success(), "{arguments:?}: {}", String::from_utf8_lossy(&done.stderr));
    String::from_utf8(done.stdout).unwrap().trim().into()
}

fn write(place: &Path, name: &str, text: &str) {
    let file = place.join(name);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

/// Three commits, another branch from the first of them, one changed file and one new.
fn a_repository(place: &Path) {
    std::fs::create_dir_all(place).unwrap();
    git(place, &["init", "-q", "-b", "основен"]);
    write(place, "скриптове/подреди.py", "първи\n");
    write(place, "план за снимките.md", "2025\n");
    write(place, "бележки/списък.md", "едно\n");
    for title in ["Начало", "Втора промяна: с двоеточие", "Трета „промяна“"]
    {
        write(place, "дневник.md", title);
        git(place, &["add", "."]);
        git(place, &["commit", "-q", "-m", title]);
    }
    git(place, &["branch", "опит/нов", "HEAD~2"]);
    git(place, &["branch", "същата"]);
    write(place, "скриптове/подреди.py", "втори\n");
    write(place, "нов файл.md", "");
}

impl Seat {
    /// In a folder of its own, made by `make`.
    fn in_project(modes: &[&str], make: impl FnOnce(&Path)) -> (Self, PathBuf) {
        let home = a_home(ACCOUNT);
        let project = home.path().join("Моят проект");
        std::fs::create_dir(&project).unwrap();
        make(&project);
        let seat = Self::returning(modes, home, &project, None);
        (seat, project)
    }

    fn returning(modes: &[&str], home: TempDir, project: &Path, to: Option<&str>) -> Self {
        let panel = Panel::default();
        let page = panel.clone();
        let mut given = what(modes, &home);
        given.project = project.into();
        given.conversation = to.map(Into::into);
        let talks = talks();
        let send = move |update| {
            page.take(update);
            true
        };
        let number = talks.open(WINDOW, "a", || Some(given), send).unwrap();
        let closes = Closes(Arc::clone(&talks), "a".into());
        let seat = Self { closes, talks, place: "a".into(), panel, number, home };
        seat.ready();
        seat
    }

    fn reviewable(&self) -> Reviewable {
        self.talks.reviewable(WINDOW, &self.place).unwrap()
    }

    fn review(&self, wanted: Wanted) -> Result<(), String> {
        self.talks.review(WINDOW, &self.place, wanted)
    }

    /// A whole review of what is not committed. What it left in the conversation.
    fn reviewed(&self) -> Vec<Entry> {
        self.reviewable();
        self.review(Wanted::Changes).unwrap();
        self.quiet();
        self.panel.see(|s| s.entries.clone())
    }
}

/// How the changes were reviewed, with the commands of Codex left out.
fn without_commands(all: Vec<Entry>) -> Vec<Entry> {
    all.into_iter().filter(|e| !matches!(e, Entry::Command { .. })).collect()
}

fn asked_for_changes() -> Entry {
    Entry::Own(Own::Review { of: Reviewed::Changes, sent: Sent::Yes })
}

fn findings(form: Form, words: &str) -> Entry {
    Entry::Own(Own::Findings { form, words: words.into(), parts: vec![] })
}

const NOT_REVIEWED: &str = "Прегледът не е довършен и от него няма забележки.";

/// Every file below a folder, with what is in it and when it was written.
fn all_of(place: &Path) -> Vec<(PathBuf, Vec<u8>, std::time::SystemTime)> {
    let mut all = vec![];
    for one in std::fs::read_dir(place).unwrap().map(Result::unwrap) {
        if one.file_type().unwrap().is_dir() {
            all.extend(all_of(&one.path()));
        } else {
            let when = one.metadata().unwrap().modified().unwrap();
            all.push((one.path(), std::fs::read(one.path()).unwrap(), when));
        }
    }
    all.sort();
    all
}

#[test]
fn git_says_what_can_be_reviewed_and_changes_nothing() {
    let (seat, project) = Seat::in_project(&["record"], a_repository);
    // The times are other ones than those in the index: a Git that may write would renew it.
    write(&project, "бележки/списък.md", "едно\n");
    let before = all_of(&project);
    let Reviewable { repository, reads } = seat.reviewable();
    assert_eq!(all_of(&project), before);
    assert_eq!(reads, Some(true));
    let Repository::Here { top, branch, changed, new, commits, branches, more } = repository else {
        panic!("{repository:?}")
    };
    assert_eq!((top, branch.as_deref(), changed, new, more), (None, Some("основен"), 1, 1, false));
    let titles: Vec<_> = commits.iter().map(|c| &*c.title).collect();
    assert_eq!(titles, ["Трета „промяна“", "Втора промяна: с двоеточие", "Начало"]);
    assert_eq!(commits[0].sha, git(&project, &["rev-parse", "HEAD"]));
    assert!(commits[0].sha.starts_with(&commits[0].short) && commits[0].at > 1_700_000_000);
    let mut branches: Vec<_> = branches.into_iter().map(|b| (b.name, b.own)).collect();
    branches.sort();
    assert_eq!(branches, [("опит/нов".into(), Some(2)), ("същата".into(), Some(0))]);
    // Nothing was asked of a model.
    for method in ["review/start", "turn/start"] {
        assert_eq!(sent(&seat, method), 0, "{method}");
    }
}

#[test]
fn a_program_that_the_repository_names_to_watch_its_files_is_not_started() {
    let (seat, project) = Seat::in_project(&[], |place| {
        a_repository(place);
        write(place, ".git/watch", "#!/bin/sh\necho started >> .git/watched\nprintf 'a\\0/\\0'\n");
        git(place, &["config", "core.fsmonitor", ".git/watch"]);
    });
    let watched = project.join(".git/watched");
    // Git itself would start it.
    git(&project, &["status"]);
    std::fs::remove_file(&watched).unwrap();
    let Repository::Here { changed: 1, new: 1, .. } = seat.reviewable().repository else {
        panic!()
    };
    assert!(!watched.exists());
}

#[test]
fn where_there_is_nothing_to_review_it_is_told_apart() {
    let state = |make: &dyn Fn(&Path)| {
        let (seat, _) = Seat::in_project(&[], make);
        let state = seat.reviewable().repository;
        seat.review(Wanted::Changes).unwrap_err();
        seat.panel.see(|s| assert_eq!(s.entries, []));
        state
    };
    assert_eq!(state(&|_| {}), Repository::None);
    let empty = state(&|place| drop(git(place, &["init", "-q", "-b", "основен"])));
    let Repository::Here { branch, changed: 0, new: 0, commits, branches, .. } = empty else {
        panic!("{empty:?}")
    };
    assert_eq!((branch.as_deref(), commits.len(), branches.len()), (Some("основен"), 0, 0));
    // Everything is committed, and no branch is open.
    let clean = state(&|place| {
        a_repository(place);
        git(place, &["add", "."]);
        git(place, &["commit", "-q", "-m", "Всичко"]);
        git(place, &["checkout", "-q", "--detach"]);
    });
    let Repository::Here { branch: None, changed: 0, new: 0, commits, branches, .. } = clean else {
        panic!("{clean:?}")
    };
    assert_eq!((commits.len(), branches.len()), (4, 3));
    let broken = state(&|place| {
        a_repository(place);
        write(place, ".git/config", "[core\n");
    });
    assert!(matches!(&broken, Repository::Unclear { why } if why.contains("config")), "{broken:?}");
}

#[test]
fn a_project_that_is_a_part_of_a_repository_names_the_whole() {
    let home = a_home(ACCOUNT);
    let whole = home.path().join("Цялото");
    a_repository(&whole);
    let seat = Seat::returning(&[], home, &whole.join("бележки"), None);
    let Repository::Here { top: Some(top), changed: 1, new: 1, .. } = seat.reviewable().repository
    else {
        panic!("no repository")
    };
    assert!(top.ends_with("\\Цялото"), "{top}");
}

#[test]
fn only_what_git_named_is_reviewed_and_nothing_begins_by_itself() {
    let (seat, project) = Seat::in_project(&["record"], a_repository);
    let commit = |sha: &str| Wanted::Commit { sha: sha.into() };
    let branch = |name: &str| Wanted::Branch { name: name.into() };
    let head = git(&project, &["rev-parse", "HEAD"]);
    // The list was not asked for yet.
    seat.review(Wanted::Changes).unwrap_err();
    seat.reviewable();
    for wanted in [
        commit(""),
        commit(&head[..7]),
        commit("HEAD"),
        branch("основен"),
        branch("--all"),
        branch(""),
    ] {
        seat.review(wanted.clone()).expect_err(&format!("{wanted:?}"));
    }
    assert_eq!(sent(&seat, "review/start"), 0);
    seat.review(commit(&head)).unwrap();
    seat.quiet();
    // For each review the list is read again.
    seat.review(branch("опит/нов")).unwrap_err();
    seat.reviewable();
    seat.review(branch("опит/нов")).unwrap();
    seat.quiet();
    let told: Vec<_> =
        seat.record("client ").into_iter().filter(|m| m["method"] == "review/start").collect();
    assert_eq!(
        told[0]["params"]["target"],
        json!({ "type": "commit", "sha": head, "title": "Трета „промяна“" })
    );
    assert_eq!(told[1]["params"]["target"], json!({ "type": "baseBranch", "branch": "опит/нов" }));
    let of: Vec<_> = seat.panel.see(|s| {
        s.entries
            .iter()
            .filter_map(|e| match e {
                Entry::Own(Own::Review { of, sent: Sent::Yes }) => Some(of.clone()),
                _ => None,
            })
            .collect()
    });
    let short = head[..7].to_owned();
    assert_eq!(
        of,
        [
            Reviewed::Commit { short, title: "Трета „промяна“".into() },
            Reviewed::Branch { name: "опит/нов".into() },
        ]
    );
}

#[test]
fn what_a_review_found_is_a_list_that_leads_to_the_files() {
    let (seat, project) = Seat::in_project(&["review=five"], a_repository);
    let all = seat.reviewed();
    assert_eq!(all[0], asked_for_changes());
    // The text that Codex says once more as an answer does not stand there twice.
    assert_eq!(all.len(), 4, "{all:#?}");
    let Entry::Own(Own::Findings { form: Form::List, words, parts }) = &all[3] else {
        panic!("{all:#?}")
    };
    assert!(words.starts_with("Скриптът спира"));
    let all: Vec<_> = parts
        .iter()
        .map(|part| match part {
            Piece::Finding {
                grave, place: Place::Inside { path, whole }, from, to, body, ..
            } => {
                assert_eq!(*whole, project.join(path.replace('/', "\\")).to_str().unwrap());
                assert!(!body.is_empty());
                (*grave, &**path, *from, *to)
            }
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        all,
        [
            (Some(0), "скриптове/подреди.py", 14, 16),
            (Some(1), "скриптове/подреди.py", 8, 8),
            (Some(2), "скриптове/подреди.py", 3, 5),
            (Some(3), "план за снимките.md", 1, 1),
            (None, "бележки/списък.md", 1, 2),
        ]
    );
    let now = seat.talks.standing(WINDOW).remove(0);
    assert_eq!((now.last, now.conversation.is_some()), (Some(LastTurn::Done), true));
    // The conversation goes on after it.
    seat.say("a");
    seat.quiet();
    assert!(!seat.answers().is_empty());
}

#[test]
fn a_path_that_leads_out_of_the_project_is_only_shown() {
    let (seat, project) = Seat::in_project(&["review=outside"], a_repository);
    let all = seat.reviewed();
    let Some(Entry::Own(Own::Findings { parts, .. })) = all.last() else { panic!("{all:#?}") };
    let places: Vec<_> = parts
        .iter()
        .map(|part| match part {
            Piece::Finding { place, .. } => place.clone(),
            Piece::Text { text } => panic!("{text}"),
        })
        .collect();
    let script = "скриптове/подреди.py";
    let whole = project.join("скриптове\\подреди.py").to_str().unwrap().to_owned();
    let out = |path: &str| Place::Outside { path: path.into() };
    assert_eq!(
        places,
        [
            Place::Inside { path: script.into(), whole },
            out("C:\\Windows\\win.ini"),
            out(&format!("{}\\..\\account.json", project.display())),
            out("\\\\nowhere.example\\share\\a.md"),
            Place::Missing { path: "изтрит.md".into() },
        ]
    );
}

#[test]
fn what_has_no_known_form_is_not_dropped_and_not_called_nothing() {
    let last = |mode: &str| {
        let (seat, _) = Seat::in_project(&[mode], a_repository);
        without_commands(seat.reviewed()).pop().unwrap()
    };
    let form = |entry: &Entry| match entry {
        Entry::Own(Own::Findings { form, words, .. }) => (*form, words.clone()),
        other => panic!("{other:?}"),
    };
    let (is, words) = form(&last("review=none"));
    assert!(is == Form::Nothing && words.starts_with("Промените са малки"));
    let (is, words) = form(&last("review=prose"));
    assert!(is == Form::Words && words.contains("Годината в плана"));
    // Codex read nothing, so its words are no news of the changes.
    let (is, words) = form(&last("review=blind"));
    assert!(is == Form::Unread && words.contains("бяха отказани"));
    assert_eq!(last("review=empty"), findings(Form::Silent, ""));
    let Entry::Own(Own::Findings { form: Form::List, parts, .. }) = last("review=odd") else {
        panic!("no list")
    };
    assert!(matches!(&parts[0], Piece::Finding { .. }));
    let Some(Piece::Text { text }) = parts.last() else { panic!("{parts:#?}") };
    assert!(text.contains("Навсякъде липсват проверки") && text.contains("не е за един файл"));
}

#[test]
fn a_review_that_does_not_come_to_its_end_is_said_once() {
    let (seat, _) = Seat::in_project(&["review=fail"], a_repository);
    let all = without_commands(seat.reviewed());
    let ended = |how, why: &str| Entry::TurnEnded { how, why: why.into() };
    assert_eq!(all, [asked_for_changes(), ended("failed", "the limit is reached")]);
    assert_eq!(seat.talks.standing(WINDOW)[0].last, Some(LastTurn::Failed));

    let (seat, _) = Seat::in_project(&["review=refuse"], a_repository);
    let refused = Sent::Refused { why: "this account cannot review".into(), late: false };
    assert_eq!(seat.reviewed(), [Entry::Own(Own::Review { of: Reviewed::Changes, sent: refused })]);
    assert_eq!(seat.panel.see(|s| s.top.reviews.clone()), None);

    let (seat, _) = Seat::in_project(&["review=crash"], a_repository);
    let all = seat.reviewed();
    assert_eq!(all[1..], [ended("lost", "")]);
}

#[test]
fn a_review_can_be_stopped_and_takes_no_message() {
    let (seat, _) = Seat::in_project(&["review=slow", "record"], a_repository);
    seat.reviewable();
    seat.review(Wanted::Changes).unwrap();
    seat.panel.until("a review", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
    assert_eq!(seat.panel.see(|s| s.top.reviews.clone()), Some(Reviewed::Changes));
    let why = seat.add("и това").unwrap_err();
    assert!(why.contains("преглежда промените"), "{why}");
    assert_eq!(sent(&seat, "turn/steer"), 0);
    // A second one would break off the first.
    seat.talks.reviewable(WINDOW, "a").unwrap_err();
    seat.review(Wanted::Changes).unwrap_err();
    assert_eq!(sent(&seat, "review/start"), 1);
    seat.talks.stop(WINDOW, "a").unwrap();
    seat.quiet();
    assert_eq!(sent(&seat, "turn/interrupt"), 1);
    let all = without_commands(seat.panel.see(|s| s.entries.clone()));
    let stopped = Entry::TurnEnded { how: "interrupted", why: NOT_REVIEWED.into() };
    assert_eq!(all, [asked_for_changes(), stopped]);
    assert_eq!(seat.panel.see(|s| s.top.reviews.clone()), None);
    assert_eq!(seat.talks.standing(WINDOW)[0].last, Some(LastTurn::Interrupted));
}

#[test]
fn a_review_stands_where_it_stood_after_the_program_was_closed() {
    for (mode, ends) in [
        ("review=five", None),
        ("review=prose", None),
        ("review=empty", None),
        ("review=fail", None),
        // Codex keeps that it began, and not how the program ended.
        ("review=crash", Some(Entry::TurnEnded { how: "interrupted", why: NOT_REVIEWED.into() })),
    ] {
        let (seat, project) = Seat::in_project(&[mode], a_repository);
        let mut before = without_commands(seat.reviewed());
        let conversation = seat.talks.standing(WINDOW)[0].conversation.clone().unwrap();
        let Seat { talks, closes, home, .. } = seat;
        drop((talks, closes));
        if let Some(ends) = ends {
            *before.last_mut().unwrap() = ends;
        }
        let seat = Seat::returning(&[], home, &project, Some(&conversation));
        assert_eq!(seat.panel.see(|s| s.entries.clone()), before, "{mode}");
    }
}

#[test]
fn without_a_sandbox_it_is_said_that_codex_can_read_nothing() {
    let (seat, _) = Seat::in_project(&["no-sandbox"], a_repository);
    assert_eq!(seat.reviewable().reads, Some(false));
    // With no limits at all there is no review: it goes only by the rules of the person.
    let (seat, _) = Seat::in_project(&[], a_repository);
    seat.approves(Approves::All).unwrap();
    seat.holds(Approves::All);
    assert!(seat.talks.reviewable(WINDOW, "a").is_err());
}

/// A message is not lost when Codex begins a review that nobody asked for here.
#[test]
fn a_text_of_an_earlier_review_is_not_hidden_when_it_says_something_else() {
    let home = a_home(ACCOUNT);
    let project = home.path().to_owned();
    let says = |id: &str, text: &str| json!({ "type": "agentMessage", "id": id, "text": text });
    let turns = json!([{ "id": "t", "status": "completed", "error": null, "items": [
        { "type": "userMessage", "id": "u", "content": [{ "type": "text", "text": "something of another kind" }] },
        { "type": "enteredReviewMode", "id": "e", "review": "something of another kind" },
        { "type": "exitedReviewMode", "id": "x", "review": "Готово." },
        says("a", "Готово."),
        says("b", "И още нещо."),
    ] }]);
    std::fs::write(home.path().join("conversation-1.json"), turns.to_string()).unwrap();
    let seat = Seat::returning(&[], home, &project, Some("conversation-1"));
    let other = Reviewed::Other { words: "something of another kind".into() };
    seat.panel.see(|s| {
        assert_eq!(
            s.entries[..2],
            [
                Entry::Own(Own::Review { of: other, sent: Sent::Yes }),
                findings(Form::Earlier, "Готово."),
            ]
        );
        assert!(matches!(&s.entries[2], Entry::Answer { text, .. } if text == "И още нещо."));
        assert_eq!(s.entries.len(), 3);
    });
}

/// Two starts of the program one after the other, with the same account folder and the same
/// folder for what is kept.
struct Desk {
    // Dropped first: the last servers end and the last files are written, then the folders go.
    talks: Arc<Talks>,
    home: Arc<TempDir>,
    folder: Arc<TempDir>,
    account: Arc<Mutex<(String, String)>>,
    told: Told,
}

impl Desk {
    fn new() -> Self {
        let account = Arc::new(Mutex::new(("work".into(), "Работа".into())));
        Self::with(Arc::new(a_home(ACCOUNT)), Arc::new(a_folder()), account)
    }

    fn with(
        home: Arc<TempDir>,
        folder: Arc<TempDir>,
        account: Arc<Mutex<(String, String)>>,
    ) -> Self {
        let told: Told = Told::default();
        let heard = told.clone();
        let take = move |one| {
            heard.0.lock().unwrap().push(one);
            heard.1.notify_all();
        };
        let me = Me {
            name: "project-desk".into(),
            title: "Project Desk".into(),
            version: "0.1.0".into(),
        };
        let (at, who) = (folder.path().join("kept"), Arc::clone(&account));
        let talks = Talks::telling(me, take).keeping(move |_, place| {
            let (account, account_name) = who.lock().unwrap().clone();
            (place != "never").then(|| Keep { folder: at.clone(), account, account_name })
        });
        Self { home, folder, account, talks: Arc::new(talks), told }
    }

    /// The program is closed as usual, and started again.
    fn again(self) -> Self {
        self.talks.close_all();
        Self::with(self.home, self.folder, self.account)
    }

    /// The program is started again without having been closed: what the closing writes is
    /// taken back.
    fn after_a_crash(self) -> Self {
        let kept = self.folder.path().join("kept");
        // One that is just being written takes its name between the look and the reading.
        let look = || -> std::io::Result<Vec<_>> {
            let files = std::fs::read_dir(&kept)?.map(|e| e.map(|e| e.path()));
            files.map(|p| p.and_then(|p| Ok((std::fs::read(&p)?, p)))).collect()
        };
        let end = Instant::now() + PATIENCE;
        let files = loop {
            match look() {
                Ok(files) => break files,
                Err(e) => assert!(Instant::now() < end, "the kept files: {e}"),
            }
        };
        self.talks.close_all();
        std::fs::remove_dir_all(&kept).unwrap();
        std::fs::create_dir(&kept).unwrap();
        for (bytes, path) in files {
            std::fs::write(path, bytes).unwrap();
        }
        Self::with(self.home, self.folder, self.account)
    }

    fn file(&self, end: &str) -> PathBuf {
        self.folder.path().join(format!("kept/codex-a.{end}"))
    }

    /// The conversation that is on the disk and when it was written.
    fn on_disk(&self) -> Option<String> {
        std::fs::read_to_string(self.file("kept")).ok()
    }

    fn until_on_disk(&self, what: &str) -> String {
        self.until_file(what, |text| text.contains(what))
    }

    fn until_file(&self, what: &str, good: impl Fn(&str) -> bool) -> String {
        let end = Instant::now() + PATIENCE;
        loop {
            match self.on_disk() {
                Some(text) if good(&text) => return text,
                now => assert!(Instant::now() < end, "never on the disk: {what}\n{now:?}"),
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn open(&self, how: Opening, conversation: Option<&str>) -> Page<'_> {
        self.open_at("a", how, conversation)
    }

    fn open_at(&self, place: &str, how: Opening, conversation: Option<&str>) -> Page<'_> {
        self.open_with(place, how, conversation, &[])
    }

    /// With more modes of the stand-in.
    fn open_with(
        &self,
        place: &str,
        how: Opening,
        conversation: Option<&str>,
        more: &[&str],
    ) -> Page<'_> {
        let (panel, typed) = (Panel::default(), Arc::new(Mutex::new(None)));
        let (to, line) = (panel.clone(), Arc::clone(&typed));
        let send = move |update: Update| {
            if update.typed.is_some() {
                line.lock().unwrap().clone_from(&update.typed);
            }
            to.take(update);
            true
        };
        let modes = [&["record", "keeps-words", "fill"], more].concat();
        let given = What { conversation: conversation.map(Into::into), ..what(&modes, &self.home) };
        self.talks.open_as(WINDOW, place, how, || Some(given), send).unwrap();
        Page { desk: self, place: place.into(), panel, typed }
    }

    /// How many servers were started, by what each is told first.
    fn starts(&self) -> usize {
        self.said("initialize")
    }

    fn said(&self, method: &str) -> usize {
        let text = std::fs::read_to_string(self.home.path().join("record.jsonl"));
        let said = format!("\"method\":\"{method}\"");
        text.map_or(0, |t| {
            t.lines().filter(|l| l.starts_with("client ") && l.contains(&said)).count()
        })
    }
}

struct Page<'a> {
    desk: &'a Desk,
    place: String,
    panel: Panel,
    typed: Arc<Mutex<Option<Line>>>,
}

impl Page<'_> {
    fn ready(&self) {
        self.panel.until("a conversation", |s| {
            (s.top.server == Server::Alive && s.top.state == Some(Doing::Idle)).then_some(())
        });
    }

    fn say(&self, text: &str) {
        self.desk.talks.say(WINDOW, &self.place, text).unwrap();
    }

    /// Says it and waits for the end of the turn.
    fn turn(&self, text: &str) {
        self.say(text);
        self.panel.until("the end of the turn", |s| s.top.turn.is_none().then_some(()));
    }

    fn start(&self, fresh: bool) {
        self.desk.talks.start(WINDOW, &self.place, fresh).unwrap();
    }

    fn waits(&self) -> u32 {
        self.panel.until("a request", |s| {
            s.entries.iter().rev().find_map(|e| match e {
                Entry::Request(r) if r.state == Waits::Waiting => Some(r.number),
                _ => None,
            })
        })
    }

    fn top(&self) -> Top {
        self.panel.see(|s| s.top.clone())
    }

    fn entries(&self) -> Vec<Entry> {
        self.panel.see(|s| s.entries.clone())
    }

    fn problem(&self) -> Problem {
        self.panel.until("a problem", |s| s.top.problem.clone())
    }
}

const WAITS: Opening = Opening { waits: true, keep: true };
const NOW: Opening = Opening { waits: false, keep: true };

fn says(text: &str) -> impl Fn(&Entry) -> bool {
    move |e| matches!(e, Entry::Person { text: t, .. } if t == text)
}

#[test]
fn a_kept_conversation_is_shown_and_nothing_starts() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("formats");
    page.turn("здравей");
    let (was, top) = (page.entries(), page.top());
    let desk = desk.again();
    let on_disk = desk.on_disk().unwrap();

    let page = desk.open(WAITS, None);
    assert_eq!(page.entries(), was);
    let now = page.top();
    assert_eq!(now.rests, Some(Rests::Returns));
    let earlier = now.earlier.unwrap();
    assert_eq!((earlier.cut, earlier.other), (false, None));
    let ago =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
    assert!((ago - 60_000..=ago).contains(&earlier.at.into()));
    assert_eq!((now.account, now.fill), (top.account, top.fill));
    assert_eq!(now.conversation, top.conversation);
    assert_eq!((now.state, now.turn, now.waiting, now.problem), (None, None, 0, None));
    assert!(matches!(now.server, Server::Ended { asked: true, .. }));

    // Nothing starts by itself, nothing can be sent, and the host hears of nothing.
    std::thread::sleep(Duration::from_millis(700));
    assert_eq!(desk.starts(), 1);
    assert!(desk.talks.say(WINDOW, "a", "ало").is_err());
    assert_eq!(desk.talks.standing(WINDOW), []);
    assert_eq!(desk.told.0.lock().unwrap().len(), 0);

    // It is not written again: its time is that of the closing.
    assert_eq!(desk.talks.keep(WINDOW), Vec::<String>::new());
    let desk = desk.again();
    assert_eq!(desk.on_disk().unwrap(), on_disk);
    assert_eq!(desk.starts(), 1);
}

const MISSING: &str = "Codex не е намерен на този компютър.";

/// A place whose program can go and come back, as after an uninstall and an install.
fn open_with_program<'a>(desk: &'a Desk, how: Opening, program: &Arc<Mutex<PathBuf>>) -> Page<'a> {
    let (panel, typed) = (Panel::default(), Arc::new(Mutex::new(None)));
    let (to, line) = (panel.clone(), Arc::clone(&typed));
    let send = move |update: Update| {
        if update.typed.is_some() {
            line.lock().unwrap().clone_from(&update.typed);
        }
        to.take(update);
        true
    };
    let (given, program) = (what(&["record", "keeps-words"], &desk.home), Arc::clone(program));
    let find = move || {
        let start = Start { program: program.lock().unwrap().clone(), ..given.start.clone() };
        Some(What { start, ..given.clone() })
    };
    desk.talks.open_where(WINDOW, "a", how, find, send).unwrap();
    Page { desk, place: "a".into(), panel, typed }
}

#[test]
fn a_kept_conversation_is_shown_without_the_program_and_goes_on_with_it() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    let was = page.entries();
    // The host names no program at all, or one that is not there; it wants to wait, or to start.
    let gone = desk.folder.path().join("codex.exe");
    let mut desk = desk;
    for (program, how) in [(PathBuf::new(), WAITS), (gone.clone(), WAITS), (gone, NOW)] {
        desk = desk.again();
        let program = Arc::new(Mutex::new(program));
        let page = open_with_program(&desk, how, &program);
        assert_eq!(page.entries(), was);
        let top = page.top();
        assert!(top.missing && top.earlier.is_some() && top.problem.is_none(), "{top:#?}");
        assert_eq!(top.rests, Some(Rests::Returns));

        // Nothing is sent, nothing starts, and nothing of what is read goes.
        assert!(desk.talks.say(WINDOW, "a", "ало").is_err());
        for fresh in [false, true] {
            let why = desk.talks.start(WINDOW, "a", fresh).unwrap_err();
            assert!(why.starts_with(MISSING), "{why}");
        }
        assert!(desk.talks.past(WINDOW, "a", None).unwrap_err().starts_with(MISSING));
        assert_eq!((page.entries(), page.top().rests), (was.clone(), Some(Rests::Returns)));
        assert_eq!(desk.starts(), 1);
        let line = Line { text: "недописано".into(), ..Line::default() };
        desk.talks.typed(WINDOW, "a", line).unwrap();
    }

    // The line comes back with the conversation, and with the program both go on.
    desk = desk.again();
    let program = Arc::new(Mutex::new(PathBuf::new()));
    let page = open_with_program(&desk, WAITS, &program);
    assert_eq!(page.typed.lock().unwrap().as_ref().unwrap().text, "недописано");
    *program.lock().unwrap() = stand_in().into();
    page.start(false);
    page.ready();
    assert!(!page.top().missing);
    assert_eq!((desk.said("thread/resume"), desk.said("thread/start")), (1, 1));
    page.turn("пак тук");
    assert_eq!(texts(&page.entries())[..2], ["здравей", "добре"]);
    assert_eq!(texts(&page.entries()).last().unwrap(), &"добре");
}

/// The panel leaves the page and comes back: the program is looked for again without a press.
#[test]
fn a_program_that_is_back_is_seen_when_the_panel_comes_back() {
    let desk = Desk::new();
    let program = Arc::new(Mutex::new(PathBuf::new()));
    let page = open_with_program(&desk, WAITS, &program);
    assert_eq!((page.top().missing, page.top().rests), (true, Some(Rests::New)));
    *program.lock().unwrap() = stand_in().into();
    let page = open_with_program(&desk, WAITS, &program);
    assert_eq!((page.top().missing, page.top().rests), (false, Some(Rests::New)));
    assert_eq!(desk.starts(), 0);
}

#[test]
fn a_program_that_goes_while_the_window_is_open_takes_nothing_with_it() {
    let desk = Desk::new();
    let copy = desk.folder.path().join("codex.exe");
    std::fs::copy(stand_in(), &copy).unwrap();
    let program = Arc::new(Mutex::new(copy.clone()));
    let page = open_with_program(&desk, NOW, &program);
    page.ready();
    page.turn("здравей");
    let was = page.entries();
    desk.talks.end(WINDOW, "a").unwrap();
    page.panel.until("the end", |s| matches!(s.top.server, Server::Ended { .. }).then_some(()));
    let end = Instant::now() + PATIENCE;
    while std::fs::remove_file(&copy).is_err() {
        assert!(Instant::now() < end, "it is still held");
        std::thread::sleep(Duration::from_millis(20));
    }
    for fresh in [false, true] {
        let why = desk.talks.start(WINDOW, "a", fresh).unwrap_err();
        assert!(why.starts_with(MISSING), "{why}");
        assert_eq!((page.entries(), page.top().missing), (was.clone(), true));
    }
    // Installed at another place meanwhile.
    *program.lock().unwrap() = stand_in().into();
    page.start(false);
    page.ready();
    assert_eq!((desk.said("thread/resume"), page.top().missing), (1, false));
    assert_eq!(page.entries()[..was.len()], was);
}

/// The file is of the code of 2026-12-28 (`c85c185`), with every kind of entry.
#[test]
fn a_conversation_that_the_committed_code_kept_is_shown_again() {
    let desk = Desk::new();
    let was = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/committed/codex-a.kept");
    let was = std::fs::read_to_string(was).unwrap().replace("\r\n", "\n");
    std::fs::create_dir(desk.folder.path().join("kept")).unwrap();
    std::fs::write(desk.file("kept"), &was).unwrap();
    let page = desk.open(WAITS, None);
    let (top, entries) = (page.top(), page.entries());
    assert_eq!((top.unread, top.rests), (None, Some(Rests::Returns)));
    assert_eq!(top.conversation.unwrap().id, "conversation-1");
    assert!(top.earlier.unwrap().cut);
    // All of its lines but the first two, and the end of the turn that was cut.
    assert_eq!(entries.len(), was.lines().count() - 2 + 1);
    assert!(matches!(&entries[29], Entry::Own(Own::SelfReview { decided: None })));
    assert!(
        matches!(&entries[31], Entry::TurnEnded { how: "interrupted", why } if !why.is_empty())
    );
    assert_eq!(top.waiting, 0);
}

#[test]
fn a_kept_conversation_goes_on_and_codex_takes_the_place_of_the_copy() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    let desk = desk.again();
    let page = desk.open(WAITS, None);
    page.start(false);
    // The copy is there until Codex has answered.
    assert!(page.entries().iter().any(says("здравей")));
    page.ready();
    assert_eq!((desk.said("thread/resume"), desk.said("thread/start")), (1, 1));
    let top = page.top();
    assert_eq!((top.earlier, top.rests, top.hold), (None, None, None));
    let entries = page.entries();
    let answer = Entry::Answer { text: "добре".into(), finished: true, by: None };
    assert!(says("здравей")(&entries[0]));
    assert_eq!(entries[1..], [answer, Entry::Returned { turns: 1 }]);
    page.turn("и още");
    assert_eq!(page.entries().iter().filter(|e| says("здравей")(e)).count(), 1);
    assert_eq!(desk.talks.standing(WINDOW)[0].conversation.as_deref(), Some("conversation-1"));

    let desk = desk.again();
    let page = desk.open(WAITS, None);
    assert_eq!(page.entries().iter().filter(|e| matches!(e, Entry::Person { .. })).count(), 2);
}

impl Desk {
    /// The conversation that is kept here goes to another computer and comes back as one of its
    /// own, as `desk-parcel` writes it: with this line at the end, and without a number that is
    /// good here. `more` was said on the other computer. Gives what a page then has.
    fn brought(&self, knows: bool, more: &[Entry]) -> Vec<Entry> {
        let form = desk_talk::kept::Form { name: "codex", first: "desk-codex-kept 1" };
        let files = desk_talk::kept::Files::of(&self.folder.path().join("kept"), "a", form);
        let files = files.unwrap();
        let kept = files.read::<Value, Value, Own>().unwrap().unwrap();
        let (mut head, mut entries) = (kept.head, kept.entries);
        // What nobody here may ask for.
        head.open["id"] = "foreign-number".into();
        head.who = None;
        entries.extend_from_slice(more);
        entries.push(Entry::Brought { knows, turns: 0, given: false, whole: false });
        files.write(&desk_talk::kept::body(head, &entries)).unwrap();
        entries.retain(|entry| !matches!(entry, Entry::Worked { .. }));
        entries
    }

    /// Nothing that Codex was ever told holds this.
    fn never_said(&self, what: &str) {
        let text = std::fs::read_to_string(self.home.path().join("record.jsonl")).unwrap();
        assert!(!text.lines().any(|l| l.starts_with("client ") && l.contains(what)), "{what}");
    }
}

/// One of the other computer: neither its number nor an empty one is asked for, and its text is
/// not lost at the new start.
#[test]
fn a_text_of_another_computer_stays_above_the_new_conversation() {
    // Every conversation has a number of its own, as with the real one.
    const HOLDS: &[&str] = &["holds"];
    let desk = Desk::new();
    let page = desk.open_with("a", NOW, None, HOLDS);
    page.ready();
    page.turn("здравей");
    let desk = desk.again();
    let was = desk.brought(false, &[]);
    let on_disk = desk.on_disk();
    let shown = |page: &Page| {
        let top = page.top();
        assert_eq!(
            (page.entries(), top.rests, &top.conversation),
            (was.clone(), Some(Rests::New), &None)
        );
        assert!(top.earlier.unwrap().brought);
        assert_eq!((top.fill, top.unread), (None, None));
    };
    let page = desk.open_with("a", WAITS, None, HOLDS);
    shown(&page);
    assert_eq!((desk.starts(), desk.talks.standing(WINDOW)), (1, vec![]));

    // Nothing was said in the new one yet: the text is on the disk as it came.
    page.start(false);
    page.ready();
    let top = page.top();
    assert_eq!((page.entries(), top.earlier, top.rests), (was.clone(), None, None));
    assert_eq!(desk.talks.standing(WINDOW)[0].conversation, None);
    let desk = desk.again();
    assert_eq!(desk.on_disk(), on_disk);

    let page = desk.open_with("a", WAITS, None, HOLDS);
    shown(&page);
    page.start(false);
    page.ready();
    page.turn("оттук");
    assert_eq!((desk.said("thread/resume"), desk.said("thread/start")), (0, 3));
    let number = desk.talks.standing(WINDOW)[0].conversation.clone().unwrap();
    let all = page.entries();
    assert_eq!(all[..was.len()], was);
    assert!(says("оттук")(&all[was.len()]));

    // And after the next closing Codex gives back only what is below the line.
    let desk = desk.again();
    let page = desk.open_with("a", WAITS, Some(&number), HOLDS);
    assert_eq!((page.entries(), page.top().rests), (all.clone(), Some(Rests::Returns)));
    assert!(!page.top().earlier.unwrap().brought);
    page.start(false);
    page.ready();
    assert_eq!(desk.said("thread/resume"), 1);
    let now = page.entries();
    assert_eq!(now[..was.len()], was);
    assert_eq!(texts(&now), [texts(&was), vec!["оттук", "добре"]].concat());
    assert_eq!(now.last(), Some(&Entry::Returned { turns: 1 }));
    page.turn("и още");
    desk.never_said("foreign-number");
    desk.never_said("\"threadId\":\"\"");
}

/// By a tick at the first message Codex gets the text too. What it gives back after the closing is
/// shown without it: the text stands above already.
#[test]
fn the_text_of_another_computer_goes_with_the_first_message_when_the_person_says_so() {
    const HOLDS: &[&str] = &["holds"];
    let desk = Desk::new();
    let page = desk.open_with("a", NOW, None, HOLDS);
    page.ready();
    page.turn("здравей");
    let desk = desk.again();
    let was = desk.brought(false, &[]);
    let page = desk.open_with("a", WAITS, None, HOLDS);
    assert_eq!(page.top().above, None);
    page.start(false);
    page.ready();
    assert_eq!(page.top().above, Some(Goes { goes: 2, of: 2 }));
    let gives = |text: &str| Letter { above: true, ..letter(text) };
    desk.talks.say_with(WINDOW, "a", gives("оттук")).unwrap();
    page.panel.until("the end of the turn", |s| s.top.turn.is_none().then_some(()));
    let record = std::fs::read_to_string(desk.home.path().join("record.jsonl")).unwrap();
    let told = record.lines().rfind(|l| l.starts_with("client ") && l.contains("turn/start"));
    let told = told.unwrap();
    for part in ["оттук", "<earlier-conversation-0>", "[Person]", "здравей", "[Answer]", "добре"]
    {
        assert!(told.contains(part), "{part}: {told}");
    }
    let line = Entry::Brought { knows: false, turns: 0, given: true, whole: false };
    let above = [&was[..was.len() - 1], std::slice::from_ref(&line)].concat();
    let now = page.entries();
    assert_eq!(now[..was.len()], above);
    assert_eq!(texts(&now), [texts(&was), vec!["оттук", "добре"]].concat());
    assert_eq!(page.top().above, None);
    assert!(desk.talks.say_with(WINDOW, "a", gives("пак")).is_err());

    let number = desk.talks.standing(WINDOW)[0].conversation.clone().unwrap();
    let desk = desk.again();
    let page = desk.open_with("a", WAITS, Some(&number), HOLDS);
    page.start(false);
    page.ready();
    let now = page.entries();
    assert_eq!(now[..was.len()], above);
    assert_eq!(texts(&now), [texts(&was), vec!["оттук", "добре"]].concat());
    assert_eq!(page.top().above, None);
}

/// The session was here before: it keeps its own number, and Codex knows only its own part.
#[test]
fn a_text_of_another_computer_does_not_go_when_codex_gives_back_its_own_part() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    let number = desk.talks.standing(WINDOW)[0].conversation.clone().unwrap();
    let desk = desk.again();
    let there =
        Entry::Answer { text: "казано на другия".into(), finished: true, by: None };
    let was = desk.brought(true, &[there]);
    let [above @ .., _] = &was[..] else { panic!() };
    let line = Entry::Brought { knows: true, turns: 1, given: false, whole: false };

    let mut desk = desk;
    // Also when nothing was said between two closings.
    for _ in 0..2 {
        let page = desk.open(WAITS, Some(&number));
        assert_eq!(page.top().rests, Some(Rests::Returns));
        assert!(page.top().earlier.unwrap().brought);
        assert_eq!(page.entries()[..above.len()], *above);
        page.start(false);
        page.ready();
        assert_eq!(page.entries(), [above, std::slice::from_ref(&line)].concat());
        assert_eq!(page.top().conversation.unwrap().id, number);
        desk = desk.again();
    }
    let page = desk.open(WAITS, Some(&number));
    page.start(false);
    page.ready();
    page.turn("и тук");
    let desk = desk.again();
    let page = desk.open(WAITS, Some(&number));
    page.start(false);
    page.ready();
    let now = page.entries();
    assert_eq!(now[..above.len()], *above);
    assert_eq!(now[above.len()], line);
    assert_eq!(texts(&now[above.len()..]), ["и тук", "добре"]);
    assert_eq!(now.last(), Some(&Entry::Returned { turns: 2 }));
    assert_eq!((desk.said("thread/resume"), desk.said("thread/start")), (4, 1));
    desk.never_said("foreign-number");
}

/// A new one that the person asks for is empty, as always.
#[test]
fn a_new_conversation_in_its_place_leaves_the_text_of_another_computer() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    let desk = desk.again();
    desk.brought(false, &[]);
    let page = desk.open(WAITS, None);
    page.start(true);
    page.ready();
    assert_eq!(page.entries(), []);
}

/// It is on this computer only here: the list of Codex does not have it.
#[test]
fn a_text_of_another_computer_does_not_go_for_one_of_the_list_without_a_question() {
    let desk = Desk::new();
    with_a_past(&desk);
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    let desk = desk.again();
    let was = desk.brought(false, &[]);
    let page = desk.open(WAITS, None);
    let asks = Ok(Picked::Asks { turn: false, waiting: 0, brought: true });
    assert_eq!(page.pick("p1", false), asks);
    assert_eq!(page.entries(), was);
    // Also when something was said below it.
    page.start(false);
    page.ready();
    page.turn("оттук");
    assert_eq!(page.pick("p1", false), asks);
    assert_eq!(page.pick("p1", true), Ok(Picked::Opened));
    assert_eq!(texts(&page.entries()), ["въпрос в p1", "отговор в p1"]);
}

#[test]
fn what_the_closing_cut_is_over_and_cannot_be_answered() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    page.say("command");
    let number = page.waits();
    let desk = desk.again();
    let page = desk.open(WAITS, None);
    let entries = page.entries();
    let [.., Entry::Request(request), Entry::TurnEnded { how, why }] = &entries[..] else {
        panic!("{entries:#?}")
    };
    assert_eq!((request.state, request.command.as_deref()), (Waits::Gone, Some("echo ѝ")));
    assert_eq!((*how, why.is_empty()), ("interrupted", false));
    assert_eq!(page.top().waiting, 0);
    for decision in [Decision::Accept, Decision::Decline, Decision::Cancel] {
        assert!(desk.talks.decide(WINDOW, "a", number, decision).is_err());
    }
    page.start(false);
    page.ready();
    assert!(desk.talks.decide(WINDOW, "a", number, Decision::Accept).is_err());
    let text = std::fs::read_to_string(desk.home.path().join("record.jsonl")).unwrap();
    assert!(!text.contains("\"decision\""), "nothing was decided for the person");
}

#[test]
fn it_is_kept_when_something_happens_and_not_when_nothing_does() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(desk.on_disk(), None, "nothing was said yet");
    page.say("command");
    let number = page.waits();
    let waiting = desk.until_on_disk("\"state\":\"waiting\"");
    assert!(waiting.contains("\"going\":true"));
    assert!(!waiting.contains("startedAtMs"), "the raw words of a request are left out");
    desk.talks.decide(WINDOW, "a", number, Decision::Accept).unwrap();
    desk.until_file("the end", |t| t.contains("\"accepted\"") && t.contains("\"going\":false"));

    std::thread::sleep(Duration::from_millis(500));
    let before = desk.on_disk().unwrap();
    for _ in 0..3 {
        assert_eq!(desk.talks.keep(WINDOW), Vec::<String>::new());
        std::thread::sleep(Duration::from_millis(5));
    }
    desk.talks.close(WINDOW, "a");
    assert_eq!(desk.on_disk().unwrap(), before);
}

/// Two wait and the turn is over: the answer alone is a reason to keep it.
#[test]
fn an_answered_request_is_kept_at_once() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    let request = |id: u32| {
        json!({ "id": id, "method": "item/commandExecution/requestApproval", "params": {
            "threadId": "conversation-1", "turnId": "t", "itemId": format!("i{id}"),
            "startedAtMs": 1, "command": "dir" } })
    };
    let two = format!("{}\n{}\n", request(74), request(75));
    std::fs::write(desk.home.path().join("say.jsonl"), two).unwrap();
    page.turn("say");
    let number = page.waits();
    desk.until_file("two that wait and no turn", |t| {
        t.matches("\"waiting\"").count() == 2 && t.contains("\"going\":false")
    });
    desk.talks.decide(WINDOW, "a", number, Decision::Accept).unwrap();
    desk.until_on_disk("\"accepted\"");
}

#[test]
fn a_sudden_end_loses_only_what_came_after_the_last_keeping() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    page.say("long");
    desk.until_on_disk("\"text\":\"long\"");
    let desk = desk.after_a_crash();
    let page = desk.open(WAITS, None);
    let entries = page.entries();
    assert!(says("здравей")(&entries[0]) && entries.iter().any(says("long")));
    assert!(matches!(entries.last(), Some(Entry::TurnEnded { how: "interrupted", .. })));
}

#[test]
fn one_that_codex_no_longer_has_stays_to_be_read() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    let desk = desk.again();
    let on_disk = desk.on_disk().unwrap();
    std::fs::remove_file(desk.home.path().join("conversation-1.json")).unwrap();
    let page = desk.open(WAITS, Some("conversation-1"));
    page.start(false);
    assert!(matches!(page.problem(), Problem::Return { .. }));
    assert!(page.top().earlier.is_some());
    assert!(says("здравей")(&page.entries()[0]));
    page.panel.until("the end", |s| matches!(s.top.server, Server::Ended { .. }).then_some(()));
    let desk = desk.again();
    assert_eq!(desk.on_disk().unwrap(), on_disk);

    // A new one leaves it on the disk until something is said in it.
    let page = desk.open(WAITS, None);
    page.start(true);
    page.ready();
    assert_eq!((page.entries(), page.top().earlier), (vec![], None));
    desk.talks.keep(WINDOW);
    assert_eq!(desk.on_disk().unwrap(), on_disk);
    page.turn("наново");
    let now = desk.until_on_disk("наново");
    assert!(!now.contains("здравей"));
}

#[test]
fn when_codex_gives_back_nothing_the_copy_stays() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    let desk = desk.again();
    std::fs::write(desk.home.path().join("conversation-1.json"), "[]").unwrap();
    let page = desk.open(WAITS, None);
    let was = page.entries();
    page.start(false);
    page.ready();
    let now = page.entries();
    assert_eq!(
        (&now[..was.len()], &now[was.len()..]),
        (&was[..], &[Entry::Returned { turns: 0 }][..])
    );
}

#[test]
fn another_account_is_said_before_the_start_and_held_after_it() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    *desk.account.lock().unwrap() = ("home".into(), "Лична".into());
    let desk = desk.again();
    let page = desk.open(WAITS, None);
    let other = page.top().earlier.unwrap().other.unwrap();
    assert_eq!((&*other.was, &*other.now), ("Работа", "Лична"));
    assert_eq!(desk.starts(), 1);

    // The same account by its name, and somebody else is logged in.
    *desk.account.lock().unwrap() = ("work".into(), "Работа 2".into());
    let desk = desk.again();
    log_in(&desk.home, &ACCOUNT.replace("az@", "drug@"));
    let page = desk.open(WAITS, None);
    assert_eq!(page.top().earlier.unwrap().other, None, "another name is no other account");
    page.start(false);
    page.panel.until("the hold", |s| (s.top.hold == Some(Hold::AccountChanged)).then_some(()));
    assert!(desk.talks.say(WINDOW, "a", "продължи").is_err());
}

#[test]
fn a_place_that_is_not_kept_leaves_nothing_on_the_disk() {
    let desk = Desk::new();
    let line = Line { text: "тайна".into(), ..Line::default() };
    for (place, keep) in [("a", false), ("never", true)] {
        let page = desk.open_at(place, Opening { waits: false, keep }, None);
        page.ready();
        page.turn("тайна");
        desk.talks.typed(WINDOW, place, line.clone()).unwrap();
        assert_eq!(desk.talks.keep(WINDOW), Vec::<String>::new());
        desk.talks.close(WINDOW, place);
    }
    assert!(!desk.folder.path().join("kept").exists());

    // What was kept before is not shown either, and stays until it is forgotten.
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    let desk = desk.again();
    let page = desk.open(Opening { waits: true, keep: false }, None);
    assert_eq!((page.entries(), page.top().rests), (vec![], Some(Rests::New)));
    desk.talks.close(WINDOW, "a");
    assert!(desk.on_disk().is_some());
    desk.talks.forget(WINDOW, "a").unwrap();
    assert_eq!(desk.on_disk(), None);
}

#[test]
fn a_damaged_file_is_told_once_and_the_conversation_can_go_on() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    let desk = desk.again();
    let damaged = desk.on_disk().unwrap().replace("здравей", "ЗДРАВЕЙ");
    std::fs::write(desk.file("kept"), damaged).unwrap();
    let page = desk.open(WAITS, Some("conversation-1"));
    let top = page.top();
    let why = top.unread.unwrap();
    assert!(why.contains("повреден") && !why.to_lowercase().contains("здравей"), "{why}");
    assert_eq!((page.entries(), top.earlier, top.rests), (vec![], None, Some(Rests::Returns)));
    assert!(desk.file("damaged").exists());
    page.start(false);
    page.ready();
    assert_eq!(page.top().unread, None);
    assert!(says("здравей")(&page.entries()[0]));
    let desk = desk.after_a_crash();
    assert_eq!(desk.open(WAITS, None).top().unread, None, "told once");
}

#[test]
fn the_copy_of_another_conversation_is_not_shown() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    let desk = desk.again();
    let page = desk.open(WAITS, Some("conversation-2"));
    let top = page.top();
    assert_eq!((page.entries(), top.earlier, top.rests), (vec![], None, Some(Rests::Returns)));
}

#[test]
fn without_a_kept_one_it_waits_too_and_begins_at_the_press() {
    let desk = Desk::new();
    let page = desk.open(WAITS, None);
    assert_eq!(page.top().rests, Some(Rests::New));
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(desk.starts(), 0);
    page.start(false);
    page.ready();
    assert_eq!((desk.said("thread/start"), page.top().rests), (1, None));
    assert_eq!(desk.talks.standing(WINDOW).len(), 1);
}

#[test]
fn a_forgotten_place_does_not_come_back() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    // One that is still open is removed too, until something changes in it.
    desk.until_file("the end", |t| t.contains("\"going\":false"));
    std::thread::sleep(Duration::from_millis(200));
    desk.talks.forget(WINDOW, "a").unwrap();
    assert_eq!(desk.on_disk(), None);
    page.say("long");
    desk.until_on_disk("\"text\":\"long\"");
    desk.talks.close(WINDOW, "a");
    desk.talks.forget(WINDOW, "a").unwrap();
    desk.talks.forget(WINDOW, "a").unwrap();
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(std::fs::read_dir(desk.folder.path().join("kept")).unwrap().count(), 0);
}

#[test]
fn a_typed_line_comes_back_after_the_closing_until_it_is_empty() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    let line = Line {
        text: "виж @а.md\nи".into(),
        skills: vec!["s".into()],
        files: vec![Spot {
            at: 4,
            name: "а.md".into(),
            path: "а.md".into(),
            whole: "C:\\а.md".into(),
        }],
    };
    desk.talks.typed(WINDOW, "a", line.clone()).unwrap();
    // Nothing was sent, and a sudden end does not take it.
    let desk = desk.after_a_crash();
    let page = desk.open(WAITS, None);
    assert_eq!(page.typed.lock().unwrap().take(), Some(line));
    // Every panel is given what is on the disk now: the first one can be gone before it is told, and a
    // page that is loaded again knows nothing. The page takes it once.
    let line = Line { text: "друго".into(), ..Line::default() };
    desk.talks.typed(WINDOW, "a", line.clone()).unwrap();
    assert_eq!(*desk.open(WAITS, None).typed.lock().unwrap(), Some(line.clone()));
    assert_eq!(*desk.open(WAITS, None).typed.lock().unwrap(), Some(line));
    desk.talks.typed(WINDOW, "a", Line::default()).unwrap();
    assert_eq!(*desk.open(WAITS, None).typed.lock().unwrap(), None);
    let desk = desk.again();
    assert_eq!(*desk.open(WAITS, None).typed.lock().unwrap(), None);
    assert!(!desk.file("line").exists());
}

#[test]
fn a_folder_that_cannot_be_written_is_said_and_the_conversation_goes_on() {
    let desk = Desk::new();
    std::fs::write(desk.folder.path().join("kept"), "a file stands in its place").unwrap();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    let why = page.panel.until("the reason", |s| s.top.unkept.clone());
    assert!(why.starts_with("Разговорът не е запазен.") && !why.contains("здравей"), "{why}");
    assert_eq!(desk.talks.keep(WINDOW), ["a"]);
    std::fs::remove_file(desk.folder.path().join("kept")).unwrap();
    page.turn("пак");
    page.panel.until("it is kept again", |s| s.top.unkept.is_none().then_some(()));
    desk.until_on_disk("пак");
}

/// Made-up conversations in the account folder of this desk: those of its project, one below it,
/// one of another project, one of a review, and one in a terminal. The last one is the newest.
fn with_a_past(desk: &Desk) {
    past_in(desk.home.path(), desk.home.path());
}

fn past_in(home: &Path, project: &Path) {
    let other = project.join("другаде");
    let all = [
        json!({ "id": "p1", "cwd": project, "recencyAt": 100, "preview": "подреди снимките\nпо месеци", "model": "stand-in-max", "reasoningEffort": "high" }),
        json!({ "id": "p2", "cwd": project, "recencyAt": 200, "preview": "x", "name": "Планът за Рила" }),
        json!({ "id": "below", "cwd": other, "recencyAt": 900, "preview": "чужда тайна" }),
        json!({ "id": "elsewhere", "cwd": "C:\\Друг проект", "recencyAt": 800, "preview": "чужда тайна" }),
        json!({ "id": "review", "cwd": project, "recencyAt": 700, "preview": "x", "source": { "subAgent": "review" } }),
        json!({ "id": "p3", "cwd": project, "recencyAt": 300, "preview": "от терминала", "source": "cli", "forkedFromId": "p1" }),
    ];
    for one in &all {
        let id = one["id"].as_str().unwrap();
        let turns = json!([{ "id": "t1", "status": "completed", "items": [
            { "type": "userMessage", "id": "u", "content": [{ "type": "text", "text": format!("въпрос в {id}") }] },
            { "type": "agentMessage", "id": "a", "text": format!("отговор в {id}") },
        ] }]);
        std::fs::write(home.join(format!("{id}.json")), turns.to_string()).unwrap();
    }
    std::fs::write(home.join("conversations.json"), Value::from(all.to_vec()).to_string()).unwrap();
}

impl Page<'_> {
    fn past(&self) -> PastList {
        self.desk.talks.past(WINDOW, &self.place, None).unwrap()
    }

    fn pick(&self, id: &str, sure: bool) -> Result<Picked, String> {
        self.desk.talks.open_past(WINDOW, &self.place, id, sure)
    }

    fn over(&self) {
        self.panel.until("the end of the turn", |s| s.top.turn.is_none().then_some(()));
    }
}

fn ids(list: &PastList) -> Vec<&str> {
    list.all.iter().map(|one| one.id.as_str()).collect()
}

fn texts(entries: &[Entry]) -> Vec<&str> {
    let mut all = vec![];
    for entry in entries {
        if let Entry::Person { text, .. } | Entry::Answer { text, .. } = entry {
            all.push(text.as_str());
        }
    }
    all
}

#[test]
fn the_list_has_the_conversations_of_this_project_and_is_asked_for_only_by_a_press() {
    let desk = Desk::new();
    with_a_past(&desk);
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    assert_eq!((desk.said("thread/list"), desk.said("thread/read")), (0, 0));
    let list = page.past();
    assert_eq!(ids(&list), ["p3", "p2", "p1"]);
    assert_eq!((list.next.as_ref(), list.strays, list.unread), (None, 0, 0));
    let [three, two, one] = &list.all[..] else { unreachable!() };
    assert_eq!((one.words.as_str(), one.named), ("подреди снимките по месеци", false));
    assert_eq!((one.model.as_deref(), one.at, one.from), (Some("stand-in-max"), 100, None));
    assert_eq!((two.words.as_str(), two.named, two.copy), ("Планът за Рила", true, false));
    assert_eq!((three.from, three.copy), (Some("terminal"), true));
    // The server of the conversation gave it, and no other one was started.
    desk.talks.past_over(WINDOW, "a");
    page.turn("още тук");
    assert_eq!((desk.starts(), desk.said("thread/list")), (1, 1));
    assert!(!desk.until_on_disk("още тук").contains("месеци"));
    let kept = std::fs::read_dir(desk.folder.path().join("kept")).unwrap();
    assert!(kept.count() <= 2, "only this conversation, and the file that is being written");
}

#[test]
fn one_of_another_folder_is_not_shown_and_not_opened_also_when_codex_gives_it() {
    let desk = Desk::new();
    with_a_past(&desk);
    let page = desk.open_with("a", NOW, None, &["strays"]);
    page.ready();
    let list = page.past();
    assert_eq!((ids(&list), list.strays), (vec!["review", "p3", "p2", "p1"], 2));
    assert_eq!(list.all[0].from, Some("codex"));
    let was = page.entries();
    for id in ["below", "elsewhere"] {
        let why = page.pick(id, true).unwrap_err();
        assert!(why.contains("друга папка") && !why.contains("тайна"), "{why}");
    }
    assert_eq!((page.entries(), desk.starts()), (was, 1));
    page.turn("още тук");
}

/// The folder of a project that is reached through a link has two names.
#[test]
fn a_project_behind_a_link_has_the_conversations_of_both_its_names() {
    let desk = Desk::new();
    let (real, link) = (desk.home.path().join("истинска"), desk.home.path().join("връзка"));
    std::fs::create_dir(&real).unwrap();
    let made = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&link).arg(&real).output();
    assert!(made.unwrap().status.success());
    let one = |id: &str, cwd: &Path, at: u32| json!({ "id": id, "cwd": cwd, "recencyAt": at });
    let real = desk_real(&real);
    let all = json!([one("a", &real, 1), one("b", &link, 2), one("c", desk.home.path(), 3)]);
    std::fs::write(desk.home.path().join("conversations.json"), all.to_string()).unwrap();
    let given = What { project: link.clone(), ..what(&[], &desk.home) };
    desk.talks.open_as(WINDOW, "a", WAITS, || Some(given), |_| true).unwrap();
    assert_eq!(ids(&desk.talks.past(WINDOW, "a", None).unwrap()), ["b", "a"]);
    desk.talks.close(WINDOW, "a");
    std::fs::remove_dir(link).unwrap();
}

/// The temporary folder can have a short name itself.
fn desk_real(path: &Path) -> PathBuf {
    let real = path.canonicalize().unwrap();
    real.to_str().unwrap().trim_start_matches("\\\\?\\").into()
}

#[test]
fn another_account_has_a_list_of_its_own() {
    let (one, two) = (Desk::new(), Desk::new());
    with_a_past(&one);
    let page = two.open(NOW, None);
    page.ready();
    assert_eq!(page.past().all, []);
    // Both work in one project; each has only what its own Codex holds.
    past_in(two.home.path(), one.home.path());
    assert_eq!(page.past().all, []);
}

#[test]
fn an_earlier_one_is_put_in_the_place_and_goes_on_at_the_press() {
    let desk = Desk::new();
    with_a_past(&desk);
    let page = desk.open_with("a", NOW, None, &["holds"]);
    page.ready();
    page.turn("здравей");
    let turns = desk.said("turn/start");

    assert_eq!(page.pick("p1", false), Ok(Picked::Opened));
    let top = page.top();
    assert_eq!(texts(&page.entries()), ["въпрос в p1", "отговор в p1"]);
    assert_eq!((top.rests, top.state, top.problem), (Some(Rests::Returns), None, None));
    assert!(matches!(top.server, Server::Ended { asked: true, .. }));
    let earlier = top.earlier.unwrap();
    assert_eq!((earlier.listed, earlier.at, earlier.other), (true, 100_000, None));
    let open = top.conversation.unwrap();
    assert_eq!((open.id.as_str(), open.model.as_str()), ("p1", "stand-in-max"));
    // Nothing starts by itself, nothing is sent, and the copy on the disk is still the one before.
    std::thread::sleep(Duration::from_millis(700));
    assert_eq!((desk.starts(), desk.said("thread/resume")), (1, 0));
    assert_eq!(desk.said("turn/start"), turns);
    assert!(desk.talks.say(WINDOW, "a", "ало").is_err());
    let on_disk = desk.on_disk().unwrap();
    assert!(on_disk.contains("здравей") && on_disk.contains("добре"), "{on_disk}");

    page.start(false);
    page.ready();
    assert_eq!((desk.said("thread/resume"), desk.said("thread/start")), (1, 1));
    let top = page.top();
    assert_eq!((top.earlier, top.rests), (None, None));
    assert_eq!(top.conversation.unwrap().model, "stand-in-max");
    // From here on it is the one that comes back after the closing, also before a message.
    desk.until_on_disk("въпрос в p1");
    page.turn("и още");
    let last = desk.talks.standing(WINDOW);
    assert_eq!(last[0].conversation.as_deref(), Some("p1"));
    let text = desk.until_on_disk("и още");
    assert!(!text.contains("здравей"));

    // The one before is in the list, and the way back is the same.
    let list = page.past();
    assert_eq!(ids(&list), ["p1", "conversation-1", "p3", "p2"]);
    assert_eq!(list.all[1].words, "здравей");
    assert_eq!(page.pick("conversation-1", false), Ok(Picked::Opened));
    assert_eq!(texts(&page.entries()), ["здравей", "добре"]);
    for call in ["thread/archive", "thread/delete", "thread/name/set", "thread/fork"] {
        assert_eq!(desk.said(call), 0);
    }
}

/// Two servers at once could write the same conversation.
#[test]
fn it_goes_on_only_after_the_server_before_it_has_ended() {
    let desk = Desk::new();
    with_a_past(&desk);
    // It takes three seconds to end.
    let page = desk.open_with("a", NOW, None, &["lingers"]);
    page.ready();
    page.turn("здравей");
    page.pick("p1", false).unwrap();
    let from = Instant::now();
    page.start(false);
    page.ready();
    assert!(from.elapsed() > Duration::from_millis(2_500), "{:?}", from.elapsed());
    assert_eq!(texts(&page.entries()), ["въпрос в p1", "отговор в p1"]);
}

#[test]
fn a_turn_that_goes_on_is_not_left_without_a_question() {
    let desk = Desk::new();
    with_a_past(&desk);
    let page = desk.open_with("a", NOW, None, &["holds"]);
    page.ready();
    page.say("long");
    page.panel.until("a part", |s| (!texts(&s.entries).is_empty()).then_some(()));
    page.panel.until("work", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
    assert_eq!(page.pick("p1", false), Ok(Picked::Asks { turn: true, waiting: 0, brought: false }));
    let top = page.top();
    assert_eq!((top.turn, top.rests), (Some(Turn::Works), None));
    assert_eq!((desk.said("thread/read"), desk.said("turn/interrupt")), (0, 0));

    assert_eq!(page.pick("p1", true), Ok(Picked::Opened));
    assert_eq!(texts(&page.entries()), ["въпрос в p1", "отговор в p1"]);
    assert_eq!(page.top().turn, None);
    // What was left is on the disk with its end, and the host heard how it ended.
    assert!(desk.on_disk().unwrap().contains("interrupted"));
    let heard = heard(&desk.told, |now| {
        now.as_ref().is_some_and(|n| matches!(n.server, Server::Ended { .. }))
    });
    let last = heard.last().unwrap().clone().unwrap();
    assert_eq!((last.last, last.turn), (Some(LastTurn::Interrupted), None));
    assert_eq!(last.conversation.as_deref(), Some("conversation-1"));
    // Codex was told to stop it before its input was closed. The next one waits for that.
    page.start(false);
    page.ready();
    assert_eq!((desk.said("turn/interrupt"), desk.said("turn/start")), (1, 1));
    let turns = std::fs::read_to_string(desk.home.path().join("conversation-1.json")).unwrap();
    assert!(turns.contains("interrupted"));
}

#[test]
fn a_request_that_waits_is_not_left_without_a_question() {
    let desk = Desk::new();
    with_a_past(&desk);
    let page = desk.open_with("a", NOW, None, &["holds"]);
    page.ready();
    page.say("ask-command");
    let number = page.waits();
    assert_eq!(page.pick("p1", false), Ok(Picked::Asks { turn: true, waiting: 1, brought: false }));
    assert_eq!(page.waits(), number);
    desk.talks.decide(WINDOW, "a", number, Decision::Decline).unwrap();
    page.over();
    page.say("ask-command");
    page.waits();
    assert_eq!(page.pick("p1", true), Ok(Picked::Opened));
    let top = page.top();
    assert_eq!((top.waiting, top.turn), (0, None));
    assert!(!page.entries().iter().any(|e| matches!(e, Entry::Request(_))));
    assert!(desk.talks.decide(WINDOW, "a", number + 1, Decision::Accept).is_err());
    assert_eq!(desk.talks.asks(WINDOW, "a"), None);
}

#[test]
fn one_that_is_gone_or_refused_changes_nothing() {
    let desk = Desk::new();
    with_a_past(&desk);
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    assert_eq!(page.past().all.len(), 3);
    std::fs::remove_file(desk.home.path().join("p2.json")).unwrap();
    let was = (page.entries(), page.top());
    // While the panel hears of its limits its top may change, so only what matters is compared.
    let same = |page: &Page| {
        let top = page.top();
        assert_eq!((page.entries(), top.conversation), (was.0.clone(), was.1.conversation.clone()));
        assert_eq!((top.server, top.rests), (Server::Alive, None));
    };
    assert!(page.pick("p2", false).unwrap_err().contains("вече го няма"));
    same(&page);
    // An answer that is about another conversation, and one that means nothing.
    let answer = desk.home.path().join("answer-thread-read.json");
    let one = json!({ "id": "p3", "cwd": desk.home.path(), "preview": "", "updatedAt": 1, "source": "cli", "turns": [] });
    for given in [json!({ "thread": one }), json!({ "thread": 5 })] {
        std::fs::write(&answer, given.to_string()).unwrap();
        assert!(page.pick("p1", false).unwrap_err().contains("не разбира"));
        same(&page);
    }
    // The one that stands here already is no change either.
    assert_eq!(page.pick("conversation-1", false), Ok(Picked::Opened));
    same(&page);
    page.turn("още тук");
    assert_eq!(desk.starts(), 1);
}

#[test]
fn a_codex_without_the_list_is_said_in_words_and_the_conversation_goes_on() {
    for (mode, words) in [("no-list", "не дава списък"), ("list-fails", "-32603")] {
        let desk = Desk::new();
        let page = desk.open_with("a", NOW, None, &[mode]);
        page.ready();
        page.turn("здравей");
        let why = desk.talks.past(WINDOW, "a", None).unwrap_err();
        assert!(why.contains(words) && !why.contains("list"), "{why}");
        page.turn("още тук");
        assert_eq!(texts(&page.entries()).len(), 4);
    }
}

#[test]
fn where_codex_is_not_started_a_server_only_reads_and_ends_with_the_list() {
    let desk = Desk::new();
    with_a_past(&desk);
    let page = desk.open(WAITS, None);
    assert_eq!(desk.starts(), 0);
    assert_eq!(ids(&page.past()), ["p3", "p2", "p1"]);
    // Another part, or the list again, starts no other one.
    desk.talks.past(WINDOW, "a", Some("1")).unwrap();
    assert_eq!(desk.starts(), 1);
    for call in
        ["account/read", "thread/start", "thread/resume", "turn/start", "account/rateLimits/read"]
    {
        assert_eq!(desk.said(call), 0, "{call}");
    }
    assert_eq!((page.top().rests, page.top().server), (Some(Rests::New), page.top().server));
    assert_eq!(desk.told.0.lock().unwrap().len(), 0);
    desk.talks.past_over(WINDOW, "a");
    // Closed, it starts again only when somebody asks.
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!((desk.starts(), desk.said("thread/list")), (1, 2));
    assert_eq!(page.past().all.len(), 3);
    assert_eq!(desk.starts(), 2);
    assert_eq!(page.pick("p2", false), Ok(Picked::Opened));
    assert_eq!(texts(&page.entries()), ["въпрос в p2", "отговор в p2"]);
    page.start(false);
    page.ready();
    assert_eq!((desk.starts(), desk.said("thread/resume"), desk.said("thread/start")), (3, 1, 0));
}

#[test]
fn a_server_for_the_list_is_not_left_behind() {
    let home = a_home(ACCOUNT);
    past_in(home.path(), home.path());
    let talks = talks();
    let how = Opening { waits: true, keep: false };
    let open = |modes: &[&str]| {
        let given = what(modes, &home);
        talks.open_as(WINDOW, "a", how, || Some(given), |_| true).unwrap()
    };
    // The list is closed, the panel comes back after a page that is gone, the place is closed.
    let ends: [&dyn Fn(); 3] = [
        &|| talks.past_over(WINDOW, "a"),
        &|| {
            open(&["child"]);
        },
        &|| talks.close(WINDOW, "a"),
    ];
    for end in ends {
        open(&["child"]);
        talks.past(WINDOW, "a", None).unwrap();
        let id = child(&home);
        assert!(is_running(id));
        end();
        assert!(is_gone_soon(id));
        talks.close(WINDOW, "a");
    }
    // Closed while it is still starting: the answer says so, and nothing runs.
    let slow = ["child", "slow-start"];
    open(&slow);
    std::thread::scope(|all| {
        let asked = all.spawn(|| talks.past(WINDOW, "a", None));
        std::thread::sleep(Duration::from_millis(300));
        talks.past_over(WINDOW, "a");
        assert_eq!(asked.join().unwrap().unwrap_err(), "Списъкът беше затворен.");
    });
    assert!(is_gone_soon(child(&home)));
    talks.close(WINDOW, "a");
}

#[test]
fn the_list_waits_for_a_codex_that_is_starting() {
    let desk = Desk::new();
    with_a_past(&desk);
    let page = desk.open_with("a", NOW, None, &["slow-start"]);
    assert_eq!(page.top().server, Server::Starting);
    assert_eq!(page.past().all.len(), 3);
    page.ready();
    assert_eq!(desk.starts(), 1);
}

#[test]
fn one_that_stands_in_another_place_is_not_opened_twice() {
    let desk = Desk::new();
    with_a_past(&desk);
    let one = desk.open(WAITS, None);
    let two = desk.open_at("b", WAITS, None);
    one.pick("p1", false).unwrap();
    let elsewhere: Vec<_> = two.past().all.iter().map(|o| (o.id.clone(), o.elsewhere)).collect();
    assert_eq!(elsewhere, [("p3".into(), false), ("p2".into(), false), ("p1".into(), true)]);
    assert!(two.pick("p1", true).unwrap_err().contains("друга сесия"));
    assert_eq!(two.entries(), []);
    assert_eq!(two.pick("p2", false), Ok(Picked::Opened));
    // The same number in the folder of another account is another conversation.
    let other = Desk::new();
    with_a_past(&other);
    let given = what(&[], &other.home);
    desk.talks.open_as(WINDOW, "c", WAITS, || Some(given), |_| true).unwrap();
    assert_eq!(desk.talks.open_past(WINDOW, "c", "p1", false), Ok(Picked::Opened));
    desk.talks.close(WINDOW, "c");
}

#[test]
fn one_that_goes_between_the_reading_and_the_going_on_stays_to_be_read() {
    let desk = Desk::new();
    with_a_past(&desk);
    let page = desk.open(WAITS, None);
    page.pick("p1", false).unwrap();
    std::fs::remove_file(desk.home.path().join("p1.json")).unwrap();
    page.start(false);
    assert!(matches!(page.problem(), Problem::Return { .. }));
    assert_eq!(texts(&page.entries()), ["въпрос в p1", "отговор в p1"]);
    assert!(page.top().earlier.unwrap().listed);
    // Another one can be taken from there.
    assert_eq!(page.pick("p2", false), Ok(Picked::Opened));
    assert_eq!(texts(&page.entries()), ["въпрос в p2", "отговор в p2"]);
    assert_eq!(page.top().problem, None);
}

#[test]
fn after_a_closing_without_going_on_the_one_before_comes_back() {
    let desk = Desk::new();
    with_a_past(&desk);
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    page.pick("p1", false).unwrap();
    let desk = desk.again();
    let page = desk.open(WAITS, None);
    assert_eq!(texts(&page.entries()), ["здравей", "добре"]);
    assert!(!page.top().earlier.unwrap().listed);
}

/// The host has heard of the place, so it must hear of its end too, also while it rests.
#[test]
fn the_end_of_a_place_with_one_from_the_list_is_told() {
    let desk = Desk::new();
    with_a_past(&desk);
    let page = desk.open(NOW, None);
    page.ready();
    page.pick("p1", false).unwrap();
    desk.talks.close(WINDOW, "a");
    heard(&desk.told, Option::is_none);
}

// ---- How long a turn took ----

impl Shown {
    /// The time of each good turn, with its number.
    fn times(&self) -> Vec<(String, u64)> {
        let time = |e: &Entry| match e {
            Entry::Worked { turn, ms } => Some((turn.clone(), *ms)),
            _ => None,
        };
        self.all.iter().filter_map(time).collect()
    }
}

#[test]
fn a_good_turn_is_measured_from_its_start_to_its_end() {
    let seat = Seat::new(&[]);
    let before = Instant::now();
    seat.begin("wait");
    let works = Instant::now();
    std::thread::sleep(Duration::from_millis(80));
    let least = works.elapsed().as_millis();
    seat.add("и копията").unwrap();
    seat.quiet();
    let most = before.elapsed().as_millis();
    let times = seat.panel.see(Shown::times);
    let [(turn, ms)] = &times[..] else { panic!("{times:?}") };
    assert_eq!(turn, "turn-1");
    assert!((least..=most).contains(&u128::from(*ms)), "{least} {ms} {most}");
    // It stands at the end of the turn.
    assert!(seat.panel.see(|s| matches!(s.all.last(), Some(Entry::Worked { .. }))));
}

#[test]
fn a_turn_that_did_not_end_well_has_no_time() {
    let seat = Seat::new(&[]);
    seat.begin("wait");
    seat.talks.stop(WINDOW, "a").unwrap();
    seat.quiet();
    seat.say("fail");
    seat.quiet();
    assert_eq!(seat.panel.see(Shown::times), []);
    // Neither has one that only makes the conversation shorter, nor a review.
    let seat = Seat::new(&[]);
    seat.say("a");
    seat.quiet();
    seat.talks.compact(WINDOW, "a").unwrap();
    seat.quiet();
    assert_eq!(seat.panel.see(Shown::times).len(), 1);
    let (seat, _) = Seat::in_project(&["review=none"], a_repository);
    seat.reviewable();
    seat.review(Wanted::Changes).unwrap();
    seat.quiet();
    assert_eq!(seat.panel.see(Shown::times), []);
    seat.say("crash");
    seat.quiet();
    assert_eq!(seat.panel.see(Shown::times), []);
}

#[test]
fn the_time_of_an_earlier_turn_is_the_one_that_was_kept_or_that_codex_gives() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    let times = page.panel.see(Shown::times);
    assert_eq!(times.len(), 1);
    let desk = desk.again();
    let page = desk.open(WAITS, None);
    assert_eq!(page.panel.see(Shown::times), times);
    // Codex gives the conversation back, and here it does not know how long that turn took. Of
    // two others it says one, and nothing of the other.
    let file = desk.home.path().join("conversation-1.json");
    let mut turns: Vec<Value> = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    for (id, ms) in [("друг-1", json!(5_000)), ("друг-2", Value::Null)] {
        let items = json!([{ "type": "agentMessage", "id": "a", "text": id }]);
        turns.push(json!({ "id": id, "status": "completed", "durationMs": ms, "items": items }));
    }
    let failed = json!({ "id": "друг-3", "status": "failed", "durationMs": 7, "items": [], "error": { "message": "x" } });
    turns.push(failed);
    std::fs::write(&file, Value::from(turns).to_string()).unwrap();
    page.start(false);
    page.ready();
    let now = page.panel.see(Shown::times);
    assert_eq!(now, [times[0].clone(), ("друг-1".into(), 5_000)]);
}

// ---- A message that waits for the end of the turn ----

fn message(text: &str) -> Message {
    Message { line: Line { text: text.into(), ..Line::default() }, ..Message::default() }
}

impl Seat {
    fn queue(&self, text: &str) -> Result<(), String> {
        self.talks.queue(WINDOW, &self.place, message(text))
    }

    fn queued(&self) -> Option<Queued> {
        self.panel.see(|s| s.top.queued.clone())
    }

    /// Until it is held, and why.
    fn held(&self) -> Held {
        self.panel.until("it is held", |s| s.top.queued.as_ref()?.held.clone())
    }

    /// How many turns were asked for with this text.
    fn asked(&self, text: &str) -> usize {
        let is =
            |m: &&Value| m["method"] == "turn/start" && m["params"]["input"][0]["text"] == text;
        self.record("client ").iter().filter(is).count()
    }
}

/// Until what came before it was heard: the stand-in answers in the order of the questions.
fn after_all(seat: &Seat) {
    seat.talks.find_files(WINDOW, &seat.place, "нищо такова").unwrap();
    seat.panel
        .until("nothing goes", |s| s.top.queued.as_ref().is_none_or(|q| !q.goes).then_some(()));
}

#[test]
fn a_message_on_the_queue_goes_once_when_the_turn_ends_well() {
    let seat = Seat::new(&["record"]);
    assert!(seat.queue("рано").unwrap_err().contains("Ходът вече свърши"));
    seat.begin("wait");
    seat.queue("второ").unwrap();
    let queued = seat.queued().unwrap();
    assert_eq!((&*queued.text, queued.goes, queued.held), ("второ", false, None));
    assert_eq!(seat.asked("второ"), 0);
    assert!(seat.queue("трето").unwrap_err().contains("вече чака"));
    seat.add("и копията").unwrap();
    seat.panel.until("it was answered", |s| {
        let last = matches!(&s.entries[..], [.., person, Entry::Answer { text, .. }]
            if says("второ")(person) && text == "добре");
        (last && s.top.turn.is_none()).then_some(())
    });
    after_all(&seat);
    assert_eq!((seat.queued(), seat.asked("второ")), (None, 1));
    assert_eq!(sent(&seat, "turn/start"), 2);
}

/// Nothing goes after them by itself, also when the next turn ends well.
fn stays(seat: &Seat, why: &Held) {
    assert_eq!(seat.held(), *why);
    seat.quiet();
    after_all(seat);
    assert_eq!(seat.asked("второ"), 0, "{why:?}");
}

#[test]
fn after_a_stop_the_message_stays() {
    let seat = Seat::new(&["record", "slow-stop"]);
    seat.begin("wait");
    seat.queue("второ").unwrap();
    seat.talks.stop(WINDOW, "a").unwrap();
    // From the press on, not only from the end.
    let now = seat.panel.see(|s| (s.top.turn, s.top.queued.clone().unwrap().held));
    assert_eq!(now, (Some(Turn::Stops), Some(Held::Stopped)));
    assert!(seat.queue("трето").is_err());
    stays(&seat, &Held::Stopped);
    seat.say("a");
    stays(&seat, &Held::Stopped);
    // The press of the person takes it off, and then it is nowhere else.
    assert_eq!(seat.talks.unqueue(WINDOW, "a"), Ok(message("второ")));
    assert_eq!(seat.queued(), None);
    assert!(seat.talks.unqueue(WINDOW, "a").is_err());
}

#[test]
fn after_a_turn_that_failed_or_was_cut_the_message_stays() {
    // Codex does not say that it took the first message.
    let home = a_home(ACCOUNT);
    let mut given = what(&["record"], &home);
    given.start.patience = Duration::from_secs(3);
    let talks = talks();
    let panel = Panel::default();
    let to = panel.clone();
    let send = move |update| {
        to.take(update);
        true
    };
    let number = talks.open(WINDOW, "a", || Some(given), send).unwrap();
    let closes = Closes(Arc::clone(&talks), "a".into());
    let seat = Seat { closes, talks, place: "a".into(), panel, number, home };
    seat.ready();
    std::fs::write(seat.home.path().join("answer-turn-start.json"), "").unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| seat.say("първо"));
        seat.panel.until("it was asked", |s| s.top.turn.map(|_| ()));
        seat.queue("второ").unwrap();
    });
    stays(&seat, &Held::Failed);

    // Codex ends in the middle of the turn.
    let seat = Seat::new(&["record"]);
    // Codex can return only to a conversation that has a whole turn.
    seat.say("здравей");
    seat.quiet();
    seat.begin("wait");
    seat.queue("второ").unwrap();
    seat.talks.end(WINDOW, "a").unwrap();
    assert_eq!(seat.held(), Held::Lost);
    seat.talks.start(WINDOW, "a", false).unwrap();
    seat.ready();
    stays(&seat, &Held::Lost);
}

#[test]
fn while_something_waits_for_the_person_the_message_stays() {
    let seat = Seat::new(&["record"]);
    // A request of another conversation of this server: the turn that brought it is over.
    let params = json!({ "threadId": "helper", "turnId": "t", "itemId": "i", "startedAtMs": 1, "command": "dir" });
    said(
        &seat,
        &json!({ "id": 70, "method": "item/commandExecution/requestApproval", "params": params }),
    );
    seat.request();
    seat.quiet();
    seat.begin("wait");
    seat.queue("второ").unwrap();
    seat.add("и копията").unwrap();
    stays(&seat, &Held::Asks);
}

#[test]
fn after_the_closing_the_message_is_there_and_does_not_go() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    // Codex can return only to a conversation that has a whole turn.
    page.turn("начало");
    page.say("wait");
    page.panel.until("it works", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
    desk.talks.queue(WINDOW, "a", message("второ")).unwrap();
    // At once: a sudden end does not take it.
    assert!(std::fs::read_to_string(desk.file("queue")).unwrap().contains("второ"));
    let desk = desk.after_a_crash();
    let page = desk.open(WAITS, None);
    let queued = page.top().queued.unwrap();
    assert_eq!((&*queued.text, queued.held), ("второ", Some(Held::Closed)));
    page.start(false);
    page.ready();
    page.turn("здравей");
    assert_eq!(page.top().queued.unwrap().held, Some(Held::Closed));
    assert_eq!(desk.said("turn/start"), 3);
    assert_eq!(desk.talks.unqueue(WINDOW, "a").unwrap(), message("второ"));
    desk.talks.moved(WINDOW, "a", Line::default()).unwrap();
    assert!(!desk.file("queue").exists());
    let desk = desk.again();
    assert_eq!(desk.open(WAITS, None).top().queued, None);
}

/// What the disk had at the moment when the panel was told how the queue stands.
struct Moment {
    queued: Option<Queued>,
    queue: String,
    kept: String,
}

type Moments = Arc<Mutex<Vec<Moment>>>;

/// A panel that looks at the disk each time it is told something.
fn watched<'a>(desk: &'a Desk, given: What) -> (Page<'a>, Moments) {
    let (panel, moments) = (Panel::default(), Moments::default());
    let (to, all) = (panel.clone(), Arc::clone(&moments));
    let (queue, kept) = (desk.file("queue"), desk.file("kept"));
    let send = move |update: Update| {
        if let Some(top) = &update.top {
            let read = |file: &Path| std::fs::read_to_string(file).unwrap_or_default();
            let queued = top.queued.clone();
            let now = Moment { queued, queue: read(&queue), kept: read(&kept) };
            all.lock().unwrap().push(now);
        }
        to.take(update);
        true
    };
    desk.talks.open_as(WINDOW, "a", NOW, || Some(given), send).unwrap();
    (Page { desk, place: "a".into(), panel, typed: Arc::default() }, moments)
}

const MODES: [&str; 3] = ["record", "keeps-words", "fill"];

/// A turn goes on, and Codex has one before it: only then can it return to the conversation.
fn at_work(page: &Page) {
    page.ready();
    page.turn("начало");
    page.say("wait");
    page.panel.until("it works", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
}

/// A sudden end can come at any moment: what is seen on the queue is not lost by it.
#[test]
fn a_message_is_on_the_disk_before_it_is_seen_on_the_queue() {
    let desk = Desk::new();
    let (page, moments) = watched(&desk, what(&MODES, &desk.home));
    at_work(&page);
    desk.talks.queue(WINDOW, "a", message("второ")).unwrap();
    assert_eq!(page.top().queued.unwrap().text, "второ", "it is seen when the command is over");
    desk.talks.add(WINDOW, "a", letter("и копията")).unwrap();
    page.panel.until("it went", |s| {
        (s.top.queued.is_none() && s.entries.iter().any(says("второ"))).then_some(())
    });
    let moments = moments.lock().unwrap();
    let seen: Vec<_> = moments.iter().filter(|m| m.queued.is_some()).collect();
    assert!(!seen.is_empty());
    for (n, one) in seen.iter().enumerate() {
        assert!(one.queue.contains("второ"), "told {n}: on the page and not on the disk");
    }
}

/// Nobody knows whether Codex got it: then only the conversation here has its words.
#[test]
fn what_became_of_a_message_is_on_the_disk_before_it_leaves_the_queue() {
    let desk = Desk::new();
    let mut given = what(&MODES, &desk.home);
    given.start.patience = Duration::from_secs(3);
    let (page, moments) = watched(&desk, given);
    at_work(&page);
    desk.talks.queue(WINDOW, "a", message("второ")).unwrap();
    std::fs::write(desk.home.path().join("answer-turn-start.json"), "").unwrap();
    desk.talks.add(WINDOW, "a", letter("и копията")).unwrap();
    page.panel.until("nobody knows", |s| {
        let unsure = |e: &Entry| matches!(e, Entry::Person { text, sent: Sent::Unsure, .. } if text == "второ");
        (s.top.queued.is_none() && s.entries.iter().any(unsure)).then_some(())
    });
    let moments = moments.lock().unwrap();
    let last = moments.iter().rposition(|m| m.queued.is_some()).unwrap();
    let left = &moments[last + 1];
    assert!(left.kept.contains("второ"), "off the queue, and not in the conversation on the disk");
}

/// The page has it then, and nobody else: a sudden end takes the page with it.
#[test]
fn a_message_that_was_taken_off_the_queue_is_not_lost_by_a_sudden_end() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    at_work(&page);
    desk.talks.queue(WINDOW, "a", message("второ")).unwrap();
    desk.talks.stop(WINDOW, "a").unwrap();
    page.over();
    assert_eq!(desk.talks.unqueue(WINDOW, "a").unwrap(), message("второ"));
    assert_eq!(page.top().queued, None, "off the page it is at once");
    assert!(desk.talks.unqueue(WINDOW, "a").is_err(), "and it is given once");
    let desk = desk.after_a_crash();
    let page = desk.open(WAITS, None);
    let queued = page.top().queued.expect("it is nowhere");
    assert_eq!((&*queued.text, queued.held), ("второ", Some(Held::Unsure)));
    page.start(false);
    page.ready();
    page.turn("здравей");
    assert_eq!(desk.said("turn/start"), 3, "and it does not go by itself");
}

/// Only what the page says after it, and only when it is on the disk, takes the message off it.
#[test]
fn a_message_leaves_the_disk_when_the_line_or_the_conversation_has_it() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    at_work(&page);
    let line = |text: &str| Line { text: text.into(), ..Line::default() };
    let on_the_queue = || std::fs::read_to_string(desk.file("queue")).is_ok();
    desk.talks.queue(WINDOW, "a", message("второ")).unwrap();

    // Into the line. What was typed before the press can be told after it.
    desk.talks.unqueue(WINDOW, "a").unwrap();
    desk.talks.typed(WINDOW, "a", line("и още")).unwrap();
    assert!(on_the_queue());
    std::fs::create_dir(desk.file("line-new")).unwrap();
    assert!(desk.talks.moved(WINDOW, "a", line("второ\nи още")).is_err());
    assert!(on_the_queue(), "the disk did not take the line");
    std::fs::remove_dir(desk.file("line-new")).unwrap();
    desk.talks.moved(WINDOW, "a", line("второ\nи още")).unwrap();
    assert!(!on_the_queue());
    assert!(std::fs::read_to_string(desk.file("line")).unwrap().contains("второ"));

    // Into the conversation.
    desk.talks.queue(WINDOW, "a", message("трето")).unwrap();
    desk.talks.unqueue(WINDOW, "a").unwrap();
    desk.talks.add(WINDOW, "a", letter("трето")).unwrap();
    page.over();
    desk.until_on_disk("трето");
    desk.talks.moved(WINDOW, "a", line("")).unwrap();
    assert!(!on_the_queue());
    // With nothing taken off it is only the line, and what waits stays.
    page.say("wait");
    page.panel.until("it works", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
    desk.talks.queue(WINDOW, "a", message("четвърто")).unwrap();
    desk.talks.moved(WINDOW, "a", line("")).unwrap();
    assert!(on_the_queue());
    assert_eq!(page.top().queued.unwrap().text, "четвърто");
}

/// The disk takes the line and not the conversation, in which alone the words stand now.
#[test]
fn a_message_that_was_sent_stays_on_the_disk_while_the_conversation_is_not_there() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    at_work(&page);
    desk.talks.queue(WINDOW, "a", message("второ")).unwrap();
    desk.talks.unqueue(WINDOW, "a").unwrap();
    // The conversation is written by another thread, and its file can have this name for a moment.
    let from = Instant::now();
    while let Err(error) = std::fs::create_dir(desk.file("kept-new")) {
        assert!(from.elapsed() < Duration::from_secs(5), "{error}");
        std::thread::sleep(Duration::from_millis(1));
    }
    desk.talks.add(WINDOW, "a", letter("второ")).unwrap();
    desk.talks.moved(WINDOW, "a", Line::default()).unwrap();
    assert!(desk.file("queue").exists());
    std::fs::remove_dir(desk.file("kept-new")).unwrap();
    desk.talks.moved(WINDOW, "a", Line::default()).unwrap();
    assert!(!desk.file("queue").exists());
    assert!(desk.on_disk().unwrap().contains("второ"));
}

#[test]
fn a_message_that_the_disk_does_not_take_is_on_the_queue_and_that_is_said() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    at_work(&page);
    // The folder of the kept texts may not be there yet.
    std::fs::create_dir_all(desk.file("queue-new")).unwrap();
    desk.talks.queue(WINDOW, "a", message("второ")).unwrap();
    let top = page.top();
    assert_eq!(top.queued.unwrap().text, "второ");
    assert!(top.unkept.unwrap().contains("Съобщението на опашката не е запазено"));
    std::fs::remove_dir(desk.file("queue-new")).unwrap();
}

#[test]
fn one_that_was_sent_does_not_come_back_after_the_closing() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.say("wait");
    page.panel.until("it works", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
    desk.talks.queue(WINDOW, "a", message("второ")).unwrap();
    desk.talks.add(WINDOW, "a", letter("и копията")).unwrap();
    page.panel.until("it went", |s| {
        (s.top.queued.is_none() && s.top.turn.is_none() && s.entries.iter().any(says("второ")))
            .then_some(())
    });
    let desk = desk.again();
    let page = desk.open(WAITS, None);
    assert_eq!(page.top().queued, None);
    assert_eq!(page.entries().iter().filter(|e| says("второ")(e)).count(), 1);
    assert!(!desk.file("queue").exists());
}

/// What cannot be written there could be sent once more after a sudden end.
#[test]
fn a_message_whose_going_cannot_be_kept_does_not_go() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.say("wait");
    page.panel.until("it works", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
    desk.talks.queue(WINDOW, "a", message("второ")).unwrap();
    std::fs::create_dir(desk.file("queue-new")).unwrap();
    desk.talks.add(WINDOW, "a", letter("и копията")).unwrap();
    let held = page.panel.until("it is held", |s| s.top.queued.as_ref()?.held.clone());
    assert!(matches!(&held, Held::Refused { why } if why.contains("Дискът")), "{held:?}");
    page.over();
    assert_eq!(desk.said("turn/start"), 1);
    std::fs::remove_dir(desk.file("queue-new")).unwrap();
}

#[test]
fn a_message_that_cannot_be_sent_stays_with_the_reason() {
    let seat = Seat::new(&["record"]);
    let path = seat.home.path().join("план.md");
    std::fs::write(&path, "x").unwrap();
    seat.begin("wait");
    let whole = path.to_string_lossy().into_owned();
    let file = Spot { at: 7, name: "план.md".into(), path: "план.md".into(), whole };
    let line = Line { text: "второ, @план.md".into(), skills: vec![], files: vec![file] };
    let given = Message { line, ..Message::default() };
    seat.talks.queue(WINDOW, "a", given.clone()).unwrap();
    std::fs::remove_file(&path).unwrap();
    seat.add("и копията").unwrap();
    let held = seat.held();
    assert!(matches!(&held, Held::Refused { why } if why.contains("план.md")), "{held:?}");
    seat.quiet();
    assert_eq!(sent(&seat, "turn/start"), 1);
    assert_eq!(seat.talks.unqueue(WINDOW, "a"), Ok(given));
    // What is no picture is refused at once.
    seat.begin("wait");
    let bad =
        Message { pictures: vec![picture("https://example.com/a.png")], ..message("второ") };
    assert!(seat.talks.queue(WINDOW, "a", bad).unwrap_err().contains("8 MB"));
    let good = Message { pictures: vec![picture(DOT)], ..message("с картина") };
    seat.talks.queue(WINDOW, "a", good).unwrap();
    assert_eq!(seat.queued().unwrap().pictures.len(), 1);
    seat.add("и копията").unwrap();
    seat.panel.until("it went", |s| {
        let with = |e: &Entry| matches!(e, Entry::Person { text, pictures, .. } if text == "с картина" && pictures.len() == 1);
        (s.top.turn.is_none() && s.entries.iter().any(with)).then_some(())
    });
}

/// The message was written for the conversation that stood here.
#[test]
fn another_conversation_in_the_place_does_not_get_the_message() {
    let desk = Desk::new();
    with_a_past(&desk);
    let page = desk.open_with("a", NOW, None, &["holds"]);
    page.ready();
    page.say("wait");
    page.panel.until("it works", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
    desk.talks.queue(WINDOW, "a", message("второ")).unwrap();
    assert_eq!(page.pick("p1", true), Ok(Picked::Opened));
    assert_eq!(page.top().queued.unwrap().held, Some(Held::Left));
    page.start(false);
    page.ready();
    page.turn("здравей");
    assert_eq!(page.top().queued.unwrap().held, Some(Held::Left));

    // The same with a new one.
    let page = desk.open_at("b", NOW, None);
    page.ready();
    page.say("wait");
    page.panel.until("it works", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
    desk.talks.queue(WINDOW, "b", message("второ")).unwrap();
    desk.talks.end(WINDOW, "b").unwrap();
    page.panel.until("the end", |s| matches!(s.top.server, Server::Ended { .. }).then_some(()));
    page.start(true);
    page.ready();
    assert_eq!(page.top().queued.unwrap().held, Some(Held::Left));
}

/// What a search in what was said gives until it is over.
fn all_said(desk: &Desk, place: &str, typed: &str) -> (Vec<SaidPlace>, Vec<String>, usize) {
    let number = desk.talks.find_said(WINDOW, place, typed).unwrap();
    let (mut places, mut unread) = (vec![], vec![]);
    loop {
        let part = desk.talks.more_said(WINDOW, place, number).unwrap().expect("not called off");
        places.extend(part.places);
        unread.extend(part.unread);
        if part.end.is_some() {
            return (places, unread, part.searched);
        }
    }
}

/// Everything in the folder of the kept conversations, with what is in it.
fn kept_files(desk: &Desk) -> Vec<(PathBuf, Vec<u8>)> {
    let files = std::fs::read_dir(desk.folder.path().join("kept")).unwrap();
    let paths = files.map(|file| file.unwrap().path());
    let mut all: Vec<_> = paths.map(|p| (p.clone(), std::fs::read(p).unwrap())).collect();
    all.sort();
    all
}

#[test]
fn what_was_said_is_found_and_read_and_nothing_starts() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("Къде е ХИЖА Мальовица?");
    let page = desk.open_at("b", NOW, None);
    page.ready();
    page.turn("нещо друго");
    let desk = desk.again();
    let (files, starts) = (kept_files(&desk), desk.starts());

    let page = desk.open_at("b", WAITS, None);
    let was = page.entries();
    let (found, unread, searched) = all_said(&desk, "b", "мальовица хижа");
    assert_eq!((unread, searched), (vec![], 2));
    let one = found.iter().find(|one| one.person).expect("the words of the person");
    assert_eq!((&*one.place, &*one.words), ("a", "Къде е ХИЖА Мальовица?"));
    let marked: Vec<_> = one.parts.iter().filter(|(_, m)| *m).map(|(t, _)| t.as_str()).collect();
    assert_eq!(marked, ["ХИЖА", "Мальовица"]);

    let copy = desk.talks.read_said(WINDOW, "b", &one.place).unwrap();
    assert_eq!((copy.at, &copy.id), (one.at, &one.id));
    assert!(says("Къде е ХИЖА Мальовица?")(&copy.entries[one.entry]));

    assert_eq!(page.entries(), was, "what stands in the place is as it was");
    assert_eq!((desk.starts(), desk.talks.standing(WINDOW)), (starts, vec![]));
    assert_eq!(kept_files(&desk), files, "nothing is written");
}

#[test]
fn what_was_said_with_another_account_or_in_another_project_is_not_found_and_not_read() {
    let desk = Desk::new();
    for (place, account) in [("theirs", "home"), ("mine", "work")] {
        *desk.account.lock().unwrap() = (account.into(), account.into());
        let page = desk.open_at(place, NOW, None);
        page.ready();
        page.turn("тайна дума");
    }
    // The same account in the folder of another project.
    let project = desk.home.path().join("друг проект");
    std::fs::create_dir(&project).unwrap();
    let given = What { project, ..what(&["record"], &desk.home) };
    let panel = Panel::default();
    let to = panel.clone();
    let send = move |update| {
        to.take(update);
        true
    };
    desk.talks.open_as(WINDOW, "elsewhere", NOW, || Some(given), send).unwrap();
    let page = Page { desk: &desk, place: "elsewhere".into(), panel, typed: Arc::default() };
    page.ready();
    page.turn("тайна дума");
    let desk = desk.again();

    let _page = desk.open_at("mine", WAITS, None);
    let (found, unread, searched) = all_said(&desk, "mine", "тайна");
    assert!(!found.is_empty() && found.iter().all(|one| one.place == "mine"), "{found:?}");
    assert_eq!((unread, searched), (vec![], 1));
    for place in ["theirs", "elsewhere", "няма", "../kept/codex-mine"] {
        let why = desk.talks.read_said(WINDOW, "mine", place).unwrap_err();
        assert!(!why.contains("тайна") && !why.contains("home"), "{why}");
    }
    assert!(desk.talks.read_said(WINDOW, "mine", "mine").is_ok());
}

#[test]
fn a_search_in_what_was_said_is_called_off_by_a_new_one_and_by_every_closing() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    let find = || desk.talks.find_said(WINDOW, "a", "здравей").unwrap();
    let more = |number| desk.talks.more_said(WINDOW, "a", number).unwrap();

    let first = find();
    let second = find();
    assert!(more(first).is_none(), "the new one called it off");
    assert!(more(second).is_some());
    desk.talks.said_over(WINDOW, "a");
    assert!(more(second).is_none(), "the person did");
    let third = find();
    desk.talks.past_over(WINDOW, "a");
    assert!(more(third).is_none(), "the list was closed");
    let fourth = find();
    desk.open(NOW, None);
    assert!(more(fourth).is_none(), "the page is another one");

    assert!(desk.talks.find_said(WINDOW, "a", " \n").is_err(), "without a word nothing is read");
    desk.talks.close(WINDOW, "a");
    assert!(desk.talks.more_said(WINDOW, "a", fourth).is_err());
}

#[test]
fn a_place_that_is_not_kept_has_nothing_to_look_in() {
    let desk = Desk::new();
    let page = desk.open(Opening { waits: true, keep: false }, None);
    let why = desk.talks.find_said(WINDOW, "a", "тайна").unwrap_err();
    assert_eq!(why, "Тази сесия не се пази на диска, затова няма в какво да се търси.");
    assert!(desk.talks.read_said(WINDOW, "a", "a").is_err());
    drop(page);
}

#[test]
fn a_kept_file_that_cannot_be_read_is_named_and_left_where_it_is() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    let desk = desk.again();
    let _page = desk.open_at("b", WAITS, None);
    let damaged = desk.on_disk().unwrap().replace("здравей", "ЗДРАВЕЙ");
    std::fs::write(desk.file("kept"), damaged).unwrap();
    let files = kept_files(&desk);
    let (found, unread, _) = all_said(&desk, "b", "здравей");
    assert_eq!((found, unread), (vec![], vec!["a".to_owned()]));
    let why = desk.talks.read_said(WINDOW, "b", "a").unwrap_err();
    assert!(!why.to_lowercase().contains("здравей"), "{why}");
    assert_eq!(kept_files(&desk), files);
}

// ---- What the host does around a start ----

fn process(id: u32) -> OwnedHandle {
    // SAFETY: a plain call, and the handle is ours alone.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id);
        assert!(!handle.is_null(), "{id}");
        OwnedHandle::from_raw_handle(handle)
    }
}

/// What a host was told of each start, in their order.
#[derive(Default)]
struct Starts {
    /// The places for which it was called just before a start.
    before: Mutex<Vec<String>>,
    after: Mutex<Vec<(u32, Holds, Load)>>,
    /// Which of the guards were dropped.
    over: Mutex<Vec<usize>>,
}

struct Guard(Arc<Starts>, usize);

impl Drop for Guard {
    fn drop(&mut self) {
        self.0.over.lock().unwrap().push(self.1);
    }
}

impl Starts {
    /// `home` is given to each start in place of the folder of its account.
    fn talks(home: Option<&TempDir>) -> (Arc<Self>, Arc<Talks>) {
        let starts: Arc<Self> = Arc::default();
        let (host, home) = (Arc::clone(&starts), home.map(|home| home.path().to_owned()));
        let me = Me { name: "project-desk".into(), title: "Desk".into(), version: "0".into() };
        let talks = Talks::new(me).around(move |place, _, variables| {
            host.before.lock().unwrap().push(place.into());
            if let Some(home) = &home {
                variables.retain(|(name, _)| name != "CODEX_HOME");
                variables.push(("CODEX_HOME".into(), home.into()));
            }
            let host = Arc::clone(&host);
            Box::new(move |id, holds, load| {
                let mut after = host.after.lock().unwrap();
                after.push((id, holds, load));
                Box::new(Guard(Arc::clone(&host), after.len() - 1))
            })
        });
        (starts, Arc::new(talks))
    }

    fn over(&self) -> Vec<usize> {
        self.over.lock().unwrap().clone()
    }

    fn holds(&self, start: usize, process: &OwnedHandle) -> bool {
        self.after.lock().unwrap()[start].1(process.as_handle())
    }

    /// Windows counts a process to its job up to some 20 ms after its end, and the part that listens
    /// lets go of the job only after the guard.
    fn holds_no_more(&self, start: usize, process: &OwnedHandle) {
        let end = Instant::now() + PATIENCE;
        while self.holds(start, process) {
            assert!(Instant::now() < end, "still kept after {PATIENCE:?}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Until these guards were dropped, and no other.
    fn are_over(&self, starts: &[usize]) {
        let end = Instant::now() + PATIENCE;
        while self.over().len() < starts.len() {
            assert!(Instant::now() < end, "kept: {:?}, wanted {starts:?}", self.over());
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(self.over(), starts);
    }
}

#[test]
fn the_host_changes_the_variables_of_each_start_and_hears_which_process_it_is() {
    let other = r#"{ "type": "chatgpt", "email": "drug@example.com", "planType": "plus" }"#;
    let (theirs, home) = (a_home(other), a_home(ACCOUNT));
    let (starts, talks) = Starts::talks(Some(&theirs));
    let seat = Seat::at(&talks, "a", &["child"], home);
    seat.ready();
    let who = seat.panel.see(|s| s.top.account.clone());
    assert!(matches!(who, Some(Who::Chatgpt { email: Some(e), .. }) if e == "drug@example.com"));
    assert_eq!(*starts.before.lock().unwrap(), ["a"]);

    let first = starts.after.lock().unwrap()[0].0;
    assert!(is_running(first));
    let mine = [process(first), process(child(&theirs))];
    let me = process(std::process::id());
    assert!(mine.iter().all(|one| starts.holds(0, one)));
    assert!(!starts.holds(0, &me));
    let members = starts.after.lock().unwrap()[0].2().unwrap().0;
    assert!([first, child(&theirs)].iter().all(|id| members.contains(id)));
    assert!(!members.contains(&std::process::id()));
    assert!(starts.over().is_empty());

    // It ends by itself, and another start is another one.
    seat.say("crash");
    is_over(&seat);
    starts.are_over(&[0]);
    seat.talks.start(WINDOW, "a", false).unwrap();
    seat.ready();
    assert_eq!(*starts.before.lock().unwrap(), ["a", "a"]);
    let second = starts.after.lock().unwrap()[1].0;
    assert!(starts.holds(1, &process(second)) && !starts.holds(0, &process(second)));
    assert_eq!(starts.over(), [0]);
}

#[test]
fn the_guard_of_a_start_is_dropped_once_with_each_way_of_ending() {
    type Way = fn(&Seat);
    let ways: [(&str, Way); 4] = [
        ("end", |s| s.talks.end(WINDOW, "a").unwrap()),
        ("close", |s| s.talks.close(WINDOW, "a")),
        ("close_of", |s| s.talks.close_of(WINDOW)),
        ("close_all", |s| s.talks.close_all()),
    ];
    for (name, way) in ways {
        let (starts, talks) = Starts::talks(None);
        let seat = Seat::at(&talks, "a", &["play=long"], a_home(ACCOUNT));
        seat.ready();
        // Also in the middle of a turn.
        seat.say("разкажи");
        seat.panel.until("a part", |s| s.entries.get(1).map(|_| ()));
        assert!(starts.over().is_empty(), "{name}");
        way(&seat);
        starts.are_over(&[0]);
    }

    // Without a conversation there is nothing for the server to do, and it is ended.
    let (starts, talks) = Starts::talks(None);
    let seat = Seat::at(&talks, "a", &[], a_home("null"));
    assert_eq!(seat.problem(), Problem::Login);
    starts.are_over(&[0]);
}

#[test]
fn what_the_host_keeps_of_a_start_does_not_keep_the_server_running() {
    let (starts, talks) = Starts::talks(None);
    let seat = Seat::at(&talks, "a", &["child"], a_home(ACCOUNT));
    seat.ready();
    let server = starts.after.lock().unwrap()[0].0;
    let (child, held) = (child(&seat.home), process(server));
    talks.close(WINDOW, "a");
    assert!(is_gone_soon(server) && is_gone_soon(child));
    starts.are_over(&[0]);
    starts.holds_no_more(0, &held);
}

/// Nobody works in it: it only reads the list of the earlier conversations.
#[test]
fn a_server_that_only_reads_the_list_is_no_start_for_the_host() {
    let (starts, talks) = Starts::talks(None);
    let (home, panel) = (a_home(ACCOUNT), Panel::default());
    let (given, to) = (what(&[], &home), panel.clone());
    let send = move |update| {
        to.take(update);
        true
    };
    let waits = Opening { waits: true, keep: false };
    talks.open_as(WINDOW, "a", waits, || Some(given), send).unwrap();
    let _closes = Closes(Arc::clone(&talks), "a".into());
    talks.past(WINDOW, "a", None).unwrap();
    assert!(starts.before.lock().unwrap().is_empty());
    talks.start(WINDOW, "a", false).unwrap();
    panel.until("a conversation", |s| (s.top.state == Some(Doing::Idle)).then_some(()));
    assert_eq!(starts.after.lock().unwrap().len(), 1);
}

// ---- Who approves ----

impl Seat {
    /// With the second press, where it is needed.
    fn approves(&self, to: Approves) -> Result<(), String> {
        self.talks.approves(WINDOW, &self.place, to, true)
    }

    /// Until Codex has answered that this one approves, and nothing is being changed.
    fn holds(&self, who: Approves) {
        self.panel.until("who approves", |s| {
            let rests = s.top.asked_approves.is_none() && !s.top.after_turn;
            let open = s.top.server == Server::Alive && s.top.state.is_some();
            (s.top.approves == who && rests && open && s.top.problem.is_none()).then_some(())
        });
    }

    /// The rules in every start and return: the reviewer, the approvals and the sandbox.
    fn rules(&self) -> Vec<[Value; 3]> {
        let of = |m: &Value| {
            ["approvalsReviewer", "approvalPolicy", "sandbox"].map(|name| m["params"][name].clone())
        };
        let opens = |m: &&Value| m["method"] == "thread/start" || m["method"] == "thread/resume";
        self.record("client ").iter().filter(opens).map(of).collect()
    }

    fn decided(&self) -> Vec<Decided> {
        let of = |e: &Entry| match e {
            Entry::Own(Own::SelfReview { decided }) => decided.clone(),
            _ => None,
        };
        self.panel.see(|s| s.entries.iter().filter_map(of).collect())
    }

    fn was_asked(&self) -> bool {
        self.panel.see(|s| s.entries.iter().any(|e| matches!(e, Entry::Request(_))))
    }
}

fn three(reviewer: &str, approvals: &str, sandbox: Option<&str>) -> [Value; 3] {
    [json!(reviewer), json!(approvals), json!(sandbox)]
}

fn usual() -> [Value; 3] {
    three("user", "on-request", Some("workspace-write"))
}

fn everything() -> [Value; 3] {
    three("user", "never", Some("danger-full-access"))
}

/// The host names no sandbox, as the program does.
fn with_no_sandbox_named(modes: &[&str], home: TempDir, to: Option<&str>) -> Seat {
    let panel = Panel::default();
    let page = panel.clone();
    let mut given = what(modes, &home);
    (given.sandbox, given.conversation) = (None, to.map(Into::into));
    let talks = talks();
    let send = move |update| {
        page.take(update);
        true
    };
    let number = talks.open(WINDOW, "a", || Some(given), send).unwrap();
    let closes = Closes(Arc::clone(&talks), "a".into());
    Seat { closes, talks, place: "a".into(), panel, number, home }
}

#[test]
fn everything_is_allowed_only_after_a_second_press() {
    let seat = Seat::new(&["record"]);
    seat.holds(Approves::Person);
    assert!(seat.talks.approves(WINDOW, "a", Approves::All, false).is_err());
    seat.holds(Approves::Person);
    assert_eq!(seat.rules(), [usual()]);
    // The one that holds already starts nothing.
    seat.approves(Approves::Person).unwrap();
    assert_eq!(seat.rules(), [usual()]);
}

#[test]
fn when_everything_is_allowed_nobody_is_asked_until_the_person_takes_it_back() {
    let seat = Seat::new(&["record"]);
    seat.say("здравей");
    seat.quiet();
    let before = seat.panel.see(|s| s.entries.len());
    seat.approves(Approves::All).unwrap();
    assert!(seat.talks.say(WINDOW, "a", "рано").is_err(), "nothing goes until Codex answers");
    seat.holds(Approves::All);
    assert_eq!(seat.panel.see(|s| s.entries.len()), before, "the conversation is as it was");
    assert_eq!(seat.talks.standing(WINDOW)[0].approves, Approves::All);
    seat.say("command");
    seat.quiet();
    assert!(!seat.was_asked());

    seat.approves(Approves::Person).unwrap();
    seat.holds(Approves::Person);
    assert_eq!(seat.rules(), [usual(), everything(), usual()]);
    seat.say("command");
    let request = seat.request();
    seat.decide(request.number, Decision::Decline);
    seat.quiet();
}

#[test]
fn the_reviewer_of_codex_decides_and_each_decision_is_told() {
    let seat = Seat::new(&["record"]);
    seat.approves(Approves::Codex).unwrap();
    seat.holds(Approves::Codex);
    assert_eq!(seat.rules()[1], three("auto_review", "on-request", Some("workspace-write")));
    for text in ["ask-files", "ask-command", "ask-network"] {
        seat.say(text);
        seat.quiet();
    }
    assert!(!seat.was_asked());
    let decided = seat.decided();
    let told: Vec<_> = decided.iter().map(|d| (&*d.what, &*d.how, d.why.is_some())).collect();
    assert_eq!(
        told,
        [("files", "approved", true), ("command", "denied", true), ("network", "timedOut", false)]
    );
    assert_eq!(decided[1].about, "Remove-Item -Recurse .\\стари-снимки");
    assert_eq!(decided[2].about, "https://example.com:443");
}

#[test]
fn from_codex_the_person_approves_after_the_turn_and_before_the_next_message() {
    let seat = Seat::new(&["record"]);
    seat.approves(Approves::Codex).unwrap();
    seat.holds(Approves::Codex);
    seat.begin("wait");
    assert!(seat.approves(Approves::All).is_err(), "not while a turn goes on");
    seat.approves(Approves::Person).unwrap();
    seat.panel.until("it waits", |s| s.top.after_turn.then_some(()));
    // Taken back, and asked for again.
    seat.approves(Approves::Codex).unwrap();
    seat.panel.until("it does not wait", |s| (!s.top.after_turn).then_some(()));
    seat.approves(Approves::Person).unwrap();
    assert!(seat.add("и още").is_err(), "nothing more goes to the reviewer");
    assert_eq!(seat.rules().len(), 2);
    seat.queue("второ").unwrap();
    seat.talks.stop(WINDOW, "a").unwrap();
    seat.holds(Approves::Person);
    assert_eq!(seat.rules()[2], usual());
    assert_eq!(seat.held(), Held::Stopped);
}

#[test]
fn a_message_on_the_queue_goes_by_the_rules_of_the_person() {
    let seat = Seat::new(&["record", "quick"]);
    seat.approves(Approves::Codex).unwrap();
    seat.holds(Approves::Codex);
    seat.begin("talk");
    seat.queue("command").unwrap();
    seat.approves(Approves::Person).unwrap();
    let request = seat.request();
    assert_eq!(seat.panel.see(|s| s.top.approves), Approves::Person);
    assert_eq!((seat.rules().len(), seat.asked("command")), (3, 1));
    seat.decide(request.number, Decision::Decline);
    seat.quiet();
}

#[test]
fn taking_back_that_everything_is_allowed_stops_the_turn_and_what_it_started() {
    let seat = Seat::new(&["record", "child", "slow-stop"]);
    // The stand-in keeps a conversation only when a turn of it has ended.
    seat.say("здравей");
    seat.quiet();
    seat.approves(Approves::All).unwrap();
    seat.holds(Approves::All);
    seat.begin("wait");
    let started = child(&seat.home);
    assert!(is_running(started));
    let press = Instant::now();
    seat.approves(Approves::Person).unwrap();
    assert!(is_gone_soon(started));
    assert!(press.elapsed() < Duration::from_secs(5), "{:?}", press.elapsed());
    seat.holds(Approves::Person);
    seat.panel.see(|s| assert_eq!(s.top.turn, None));
    assert_eq!(seat.rules().last().unwrap(), &usual());
    seat.say("command");
    seat.request();
}

/// A conversation comes back with the sandbox of its last turn when the panel names none. That is only where
/// the account itself has one.
#[test]
fn full_access_of_a_conversation_does_not_come_back_by_itself() {
    let a_home = |account| {
        let home = a_home(account);
        write(home.path(), "config.toml", "sandbox_mode = \"workspace-write\"\n");
        home
    };
    let seat = with_no_sandbox_named(&["record"], a_home(ACCOUNT), None);
    seat.ready();
    seat.say("здравей");
    seat.quiet();
    seat.approves(Approves::All).unwrap();
    seat.holds(Approves::All);
    seat.say("command");
    seat.quiet();
    seat.approves(Approves::Person).unwrap();
    seat.holds(Approves::Person);
    let last = three("user", "on-request", Some("read-only"));
    let first = three("user", "on-request", None);
    assert_eq!(seat.rules(), [first, everything(), last]);

    // Left with full access by a terminal, or by a start that ended suddenly.
    let home = a_home(ACCOUNT);
    std::fs::write(home.path().join("conversation-1.json"), "[]").unwrap();
    let wide = json!({ "type": "dangerFullAccess" }).to_string();
    std::fs::write(home.path().join("conversation-1.sandbox"), wide).unwrap();
    let seat = with_no_sandbox_named(&["record"], home, Some("conversation-1"));
    seat.ready();
    seat.panel.see(|s| {
        let open = s.top.conversation.as_ref().unwrap();
        assert_eq!((s.top.approves, &open.sandbox["type"]), (Approves::Person, &json!("readOnly")));
    });
    assert_eq!(
        seat.rules(),
        [three("user", "on-request", None), three("user", "on-request", Some("read-only"))]
    );
}

#[test]
fn what_codex_does_not_take_is_said_and_nothing_goes() {
    for (mode, has_words) in [("forbids", true), ("replaces", false)] {
        for wanted in [Approves::All, Approves::Codex] {
            let seat = Seat::new(&["record", mode]);
            seat.approves(wanted).unwrap();
            let Problem::NotTaken { wanted: told, why, got } = seat.problem() else {
                panic!("{:?}", seat.problem())
            };
            assert_eq!((told, why.is_some()), (wanted, has_words), "{mode} {got:?}");
            assert_eq!(seat.panel.see(|s| s.top.approves), Approves::Person);
            assert!(seat.talks.say(WINDOW, "a", "здравей").is_err());
            assert_eq!(sent(&seat, "turn/start"), 0);
            seat.approves(Approves::Person).unwrap();
            seat.holds(Approves::Person);
            seat.say("здравей");
            seat.quiet();
        }
    }
}

#[test]
fn rules_that_are_wider_than_the_choice_hold_the_conversation() {
    let seat = Seat::new(&["record"]);
    let wide = json!({ "method": "thread/settings/updated", "params": {
        "threadId": "conversation-1", "threadSettings": {
            "approvalsReviewer": "user", "approvalPolicy": "never",
            "sandboxPolicy": { "type": "dangerFullAccess" } } } });
    said(&seat, &wide);
    seat.panel.until("the hold", |s| (s.top.hold == Some(Hold::Reviewer)).then_some(()));
    seat.quiet();
    assert!(seat.talks.say(WINDOW, "a", "продължи").is_err());
    assert_eq!(seat.panel.see(|s| s.top.approves), Approves::Person, "nobody chose it");
    // The press puts the rules of the person back.
    seat.approves(Approves::Person).unwrap();
    seat.panel.until("no hold", |s| s.top.hold.is_none().then_some(()));
    seat.holds(Approves::Person);
    seat.say("здравей");
    seat.quiet();
}

#[test]
fn the_choice_ends_with_a_sudden_end_another_account_and_a_new_conversation() {
    let all = || {
        let seat = Seat::new(&["record"]);
        seat.say("здравей");
        seat.quiet();
        seat.approves(Approves::All).unwrap();
        seat.holds(Approves::All);
        seat
    };
    let seat = all();
    seat.say("crash");
    seat.panel.until("the end", |s| matches!(s.top.server, Server::Ended { .. }).then_some(()));
    assert_eq!(seat.panel.see(|s| s.top.approves), Approves::Person);
    seat.talks.start(WINDOW, "a", false).unwrap();
    seat.ready();
    seat.holds(Approves::Person);
    assert_eq!(seat.rules().last().unwrap(), &usual());

    let seat = all();
    seat.talks.end(WINDOW, "a").unwrap();
    seat.panel.until("the end", |s| matches!(s.top.server, Server::Ended { .. }).then_some(()));
    seat.talks.start(WINDOW, "a", true).unwrap();
    seat.ready();
    seat.holds(Approves::Person);
    assert_eq!(seat.rules().last().unwrap(), &usual());

    let seat = all();
    seat.say("account");
    seat.panel.until("the other account", |s| {
        (s.top.approves == Approves::Person && s.top.asked_approves.is_none()).then_some(())
    });
    seat.panel.until("a server", |s| (s.top.server == Server::Alive).then_some(()));
    assert_eq!(seat.rules().last().unwrap(), &usual());
}

#[test]
fn a_review_and_a_summary_go_only_by_the_rules_of_the_person() {
    for to in [Approves::Codex, Approves::All] {
        let (seat, _) = Seat::in_project(&["record"], a_repository);
        seat.reviewable();
        seat.say("здравей");
        seat.quiet();
        seat.approves(to).unwrap();
        seat.holds(to);
        assert!(seat.review(Wanted::Changes).is_err());
        assert!(seat.talks.compact(WINDOW, "a").is_err());
        assert_eq!((sent(&seat, "review/start"), sent(&seat, "thread/compact/start")), (0, 0));
    }
}

#[test]
fn nothing_of_the_choice_is_kept() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.turn("здравей");
    desk.talks.approves(WINDOW, "a", Approves::All, true).unwrap();
    let all = |s: &Shown| s.top.approves == Approves::All && s.top.asked_approves.is_none();
    page.panel.until("everything", |s| all(s).then_some(()));
    page.turn("command");
    desk.talks.close(WINDOW, "a");
    let kept = std::fs::read_to_string(desk.file("kept")).unwrap();
    for word in ["never", "dangerFullAccess", "\"all\"", "approves"] {
        assert!(!kept.contains(word), "{word}");
    }
}

/// What Codex tells of the rules of the conversation, at any moment.
fn told(rules: &Value) -> Value {
    json!({ "method": "thread/settings/updated", "params": {
        "threadId": "conversation-1", "threadSettings": rules } })
}

fn told_everything() -> Value {
    told(
        &json!({ "approvalsReviewer": "user", "approvalPolicy": "never", "sandboxPolicy": { "type": "dangerFullAccess" } }),
    )
}

/// Everything is allowed, and a mixture that is no choice of anybody.
fn told_wide() -> [Value; 2] {
    let mixture = json!({ "approvalsReviewer": "user", "approvalPolicy": "on-request", "sandboxPolicy": { "type": "dangerFullAccess" } });
    [told_everything(), told(&mixture)]
}

#[test]
fn what_codex_has_narrowed_is_not_widened_again_without_a_press() {
    let narrow = told(
        &json!({ "approvalsReviewer": "user", "approvalPolicy": "on-request", "sandboxPolicy": { "type": "readOnly" } }),
    );
    for chosen in [Approves::Codex, Approves::All] {
        for wide in told_wide() {
            let seat = Seat::new(&["record"]);
            seat.approves(chosen).unwrap();
            seat.holds(chosen);
            said(&seat, &narrow);
            seat.panel.until("narrower", |s| (s.top.approves == Approves::Person).then_some(()));
            seat.quiet();
            said(&seat, &wide);
            seat.panel.until("the hold", |s| (s.top.hold == Some(Hold::Reviewer)).then_some(()));
            seat.quiet();
            assert!(seat.talks.say(WINDOW, "a", "продължи").is_err());
            // He can choose it again, and only so.
            seat.approves(Approves::Person).unwrap();
            seat.holds(Approves::Person);
            assert_eq!(seat.rules().last().unwrap(), &usual());
        }
    }
}

#[test]
fn a_mixture_under_everything_is_still_shown_as_everything() {
    let seat = Seat::new(&["record"]);
    seat.approves(Approves::All).unwrap();
    seat.holds(Approves::All);
    let [_, mixture] = told_wide();
    said(&seat, &mixture);
    seat.quiet();
    seat.panel.see(|s| {
        assert_eq!(s.top.conversation.as_ref().unwrap().approvals, "on-request");
        assert_eq!((s.top.approves, s.top.hold), (Approves::All, None));
    });
}

#[test]
fn a_turn_that_became_too_wide_is_ended_with_the_server_when_codex_does_not_stop_it() {
    let seat = Seat::new(&["record", "child", "no-stop"]);
    seat.say("здравей");
    seat.quiet();
    let started = child(&seat.home);
    std::fs::write(seat.home.path().join("say.jsonl"), told_everything().to_string()).unwrap();
    let from = Instant::now();
    seat.say("say-wait");
    is_over(&seat);
    assert!(is_gone_soon(started));
    assert!(from.elapsed() < Duration::from_secs(5), "{:?}", from.elapsed());
    seat.panel.see(|s| {
        assert_eq!((s.top.turn, s.top.approves), (None, Approves::Person));
        let says = |e: &Entry| matches!(e, Entry::Trouble { why, goes_on: false } if why.starts_with("Codex не спря хода"));
        assert_eq!(s.entries.iter().filter(|e| says(e)).count(), 1, "{:#?}", s.entries);
    });
    seat.talks.start(WINDOW, "a", false).unwrap();
    seat.ready();
    assert_eq!(seat.rules().last().unwrap(), &usual());
}

#[test]
fn the_way_back_from_rules_that_nobody_chose_is_as_fast_as_from_everything() {
    // It takes three seconds to end by itself.
    let seat = Seat::new(&["record", "child", "lingers"]);
    seat.say("здравей");
    seat.quiet();
    said(&seat, &told_everything());
    seat.panel.until("the hold", |s| (s.top.hold == Some(Hold::Reviewer)).then_some(()));
    seat.quiet();
    let started = child(&seat.home);
    let press = Instant::now();
    seat.approves(Approves::Person).unwrap();
    assert!(is_gone_soon(started));
    assert!(press.elapsed() < Duration::from_millis(2_500), "{:?}", press.elapsed());
    seat.holds(Approves::Person);
}

#[test]
fn everything_is_not_allowed_while_nobody_says_whose_login_it_is() {
    // The second says again and again that the login is another one.
    for says in ["account-wait", "account-often"] {
        let seat = Seat::new(&["record", "child", "mute-again"]);
        seat.say("здравей");
        seat.quiet();
        seat.approves(Approves::All).unwrap();
        seat.holds(Approves::All);
        let started = child(&seat.home);
        let from = Instant::now();
        seat.say(says);
        assert!(is_gone_soon(started));
        assert!(from.elapsed() < Duration::from_secs(12), "{:?}", from.elapsed());
        seat.panel.until("the person", |s| {
            (s.top.approves == Approves::Person && s.top.asked_approves.is_none()).then_some(())
        });
        assert_eq!(seat.rules().last().unwrap(), &usual());
    }
}

#[test]
fn what_is_not_known_of_the_rules_counts_as_wider() {
    let unknown = [
        json!({ "approvalsReviewer": "somebody", "approvalPolicy": "never", "sandboxPolicy": { "type": "dangerFullAccess" } }),
        json!({ "approvalsReviewer": "somebody", "approvalPolicy": "on-request", "sandboxPolicy": { "type": "readOnly" } }),
        // The description of Codex names all three.
        json!({ "approvalsReviewer": "user", "approvalPolicy": "on-request" }),
        json!({ "approvalsReviewer": "user", "sandboxPolicy": { "type": "readOnly" } }),
        json!({}),
    ];
    for rules in unknown {
        let seat = Seat::new(&[]);
        said(&seat, &told(&rules));
        seat.panel.until("the hold", |s| (s.top.hold == Some(Hold::Reviewer)).then_some(()));
        seat.quiet();
        assert!(seat.talks.say(WINDOW, "a", "продължи").is_err(), "{rules}");
    }
}

#[test]
fn a_choice_that_ends_with_the_account_is_not_taken_back_by_a_press() {
    let seat = Seat::new(&["record"]);
    seat.approves(Approves::Codex).unwrap();
    seat.holds(Approves::Codex);
    seat.say("account-wait");
    seat.panel.until("after the turn", |s| s.top.after_turn.then_some(()));
    assert!(seat.approves(Approves::Codex).is_err());
    // A press on „ти“ asks for what comes anyway.
    seat.approves(Approves::Person).unwrap();
    assert!(seat.approves(Approves::Codex).is_err());
    assert!(seat.panel.see(|s| s.top.after_turn));
    seat.talks.stop(WINDOW, "a").unwrap();
    seat.holds(Approves::Person);
    assert_eq!(seat.rules().last().unwrap(), &usual());
}

#[test]
fn what_goes_on_ends_before_the_program_is_looked_for() {
    let desk = Desk::new();
    let copy = desk.folder.path().join("codex.exe");
    std::fs::copy(stand_in(), &copy).unwrap();
    let program = Arc::new(Mutex::new(copy.clone()));
    let page = open_with_program(&desk, NOW, &program);
    page.ready();
    page.turn("здравей");
    desk.talks.approves(WINDOW, "a", Approves::All, true).unwrap();
    let is = |s: &Shown, who| s.top.approves == who && s.top.asked_approves.is_none();
    page.panel.until("everything", |s| is(s, Approves::All).then_some(()));
    page.ready();
    desk.talks.say(WINDOW, "a", "wait").unwrap();
    page.panel.until("the turn", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
    // Windows lets a program that runs be given another name: it is not where it was.
    let aside = desk.folder.path().join("aside.exe");
    std::fs::rename(&copy, &aside).unwrap();
    let looks = program.lock().unwrap();
    std::thread::scope(|all| {
        let press = all.spawn(|| desk.talks.approves(WINDOW, "a", Approves::Person, true));
        let end = Instant::now() + PATIENCE;
        // Only a program that does not run can be taken away.
        while std::fs::remove_file(&aside).is_err() {
            assert!(Instant::now() < end, "it still runs while the program is looked for");
            std::thread::sleep(Duration::from_millis(20));
        }
        let mut looks = looks;
        *looks = stand_in().into();
        drop(looks);
        press.join().unwrap().unwrap();
    });
    page.panel.until("the person", |s| is(s, Approves::Person).then_some(()));
    page.ready();
}

#[test]
fn a_message_goes_only_under_the_choice_that_it_was_sent_by() {
    let seat = Seat::new(&["record"]);
    let say = |under| {
        let letter = Letter { under: Some(under), ..letter("здравей") };
        seat.talks.say_with(WINDOW, "a", letter)
    };
    say(Approves::Person).unwrap();
    seat.quiet();
    seat.approves(Approves::All).unwrap();
    seat.holds(Approves::All);
    let before = seat.panel.see(|s| s.entries.len());
    assert!(say(Approves::Person).is_err());
    assert_eq!(sent(&seat, "turn/start"), 1);
    assert_eq!(seat.panel.see(|s| s.entries.len()), before);
    say(Approves::All).unwrap();
    seat.quiet();
    assert_eq!(sent(&seat, "turn/start"), 2);
}

#[test]
fn a_refused_login_does_not_hide_that_nobody_has_named_the_new_one() {
    let (host, talks) = Host::talks(true);
    let seat = Seat::at(&talks, "a", &["record", "mute-again"], a_home(ACCOUNT));
    seat.ready();
    host.heard();
    seat.say("account-refused");
    seat.quiet();
    assert_eq!(host.hears(), ["a: refused"]);
    // The host lets it go on, but whose login it is has still not been said.
    let asked = |seat: &Seat| sent(seat, "account/read");
    let end = Instant::now() + PATIENCE;
    while asked(&seat) < 3 {
        assert!(Instant::now() < end, "it is not asked again");
        assert!(seat.panel.see(|s| s.top.hold).is_some());
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(seat.panel.see(|s| s.top.hold), Some(Hold::AccountChecked));
    assert!(seat.talks.say(WINDOW, "a", "продължи").is_err());
}

// ---- What became of a message, and what was done ----

fn marked(text: &str, name: &str) -> Letter {
    Letter { mark: Mark::new(name), ..letter(text) }
}

impl Page<'_> {
    /// Says it with a name and waits for the end of the turn.
    fn turn_as(&self, text: &str, name: &str) {
        self.desk.talks.say_with(WINDOW, &self.place, marked(text, name)).unwrap();
        self.over();
    }
}

impl Desk {
    fn outcome(&self, name: &str) -> Option<Outcome> {
        self.talks.outcome(WINDOW, "a", name).unwrap()
    }

    fn stage(&self, name: &str) -> Option<Stage> {
        self.outcome(name).map(|one| one.stage)
    }

    /// Changes what Codex itself has of the conversation.
    fn codex_has(&self, how: impl FnOnce(&mut Vec<Value>)) {
        let file = self.home.path().join("conversation-1.json");
        let mut turns = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        how(&mut turns);
        std::fs::write(&file, Value::from(turns).to_string()).unwrap();
    }
}

/// Lines that Codex says in the first turn with the text `say`.
fn items(items: &[(&str, Value)]) -> String {
    let line = |(method, item): &(&str, Value)| {
        json!({ "method": method, "params": {
            "threadId": "conversation-1", "turnId": "turn-1", "item": item,
            "startedAtMs": 1, "completedAtMs": 1 } })
        .to_string()
            + "\n"
    };
    items.iter().map(line).collect()
}

fn files(id: &str, status: &str, changes: Value) -> Value {
    json!({ "type": "fileChange", "id": id, "status": status, "changes": changes })
}

#[test]
fn a_message_keeps_the_outcome_of_its_own_turn() {
    let desk = Desk::new();
    let page = desk.open_with("a", NOW, None, &["keeps-words"]);
    page.ready();
    let one = |path: &str, kind: Value| json!({ "path": path, "kind": kind, "diff": "" });
    let changes = json!([
        one("а.md", json!({ "type": "add" })),
        one("б.md", json!({ "type": "delete" })),
        one("в.md", json!({ "type": "update", "move_path": "г.md" })),
    ]);
    let answer = json!({ "type": "agentMessage", "id": "m", "text": "Готово е." });
    let said = items(&[
        ("item/completed", files("f1", "completed", changes)),
        ("item/completed", files("f2", "failed", json!([one("д.md", json!({ "type": "add" }))]))),
        ("item/completed", answer),
    ]);
    std::fs::write(desk.home.path().join("say.jsonl"), said).unwrap();
    page.turn_as("say", "a-1");
    let expected = Outcome {
        stage: Stage::Done,
        answer: Some("Готово е.".into()),
        wrote: vec!["а.md".into(), "г.md".into()],
    };
    assert_eq!(desk.outcome("a-1"), Some(expected.clone()));
    assert_eq!(desk.outcome("a-2"), None);
    // Another turn after it, with another answer.
    page.turn("здравей");
    assert_eq!(desk.outcome("a-1"), Some(expected.clone()));
    // The name never goes to Codex.
    let to_codex = std::fs::read_to_string(desk.home.path().join("record.jsonl")).unwrap();
    assert!(!to_codex.contains("a-1"));

    // From the disk, while the place is not open, and in it when it is opened again.
    let desk = desk.again();
    assert_eq!(desk.outcome("a-1"), Some(expected.clone()));
    let page = desk.open_with("a", WAITS, None, &["keeps-words"]);
    assert_eq!(desk.outcome("a-1"), Some(expected));
    // Codex gives its own text of the conversation, in which there are no names.
    page.start(false);
    page.ready();
    assert_eq!(desk.stage("a-1"), Some(Stage::Done));
}

#[test]
fn a_limit_is_told_from_another_failure_and_from_a_stop() {
    for (play, stage) in [
        ("fail-limit", Stage::Limit),
        ("fail-network", Stage::Failed),
        ("refused", Stage::Failed),
        ("crash", Stage::Lost),
    ] {
        let desk = Desk::new();
        let page = desk.open(NOW, None);
        page.ready();
        page.turn_as(play, "x");
        assert_eq!(desk.stage("x"), Some(stage), "{play}");
        let desk = desk.again();
        assert_eq!(desk.stage("x"), Some(stage), "{play}, from the disk");
    }
    // The limit belongs to its own turn only.
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    desk.talks.say_with(WINDOW, "a", marked("wait", "stopped")).unwrap();
    page.panel.until("the turn", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
    assert_eq!(desk.stage("stopped"), Some(Stage::Works));
    desk.talks.stop(WINDOW, "a").unwrap();
    page.over();
    page.turn_as("fail", "failed");
    assert_eq!(desk.stage("stopped"), Some(Stage::Interrupted));
    assert_eq!(desk.stage("failed"), Some(Stage::Failed));
}

#[test]
fn a_message_from_the_queue_has_its_own_outcome() {
    let desk = Desk::new();
    let page = desk.open(NOW, None);
    page.ready();
    page.say("wait");
    page.panel.until("the turn", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
    let later = |text, name| Message { mark: Mark::new(name), ..message(text) };
    desk.talks.queue(WINDOW, "a", later("parts", "later")).unwrap();
    assert_eq!(desk.stage("later"), Some(Stage::Waits));
    desk.talks.add(WINDOW, "a", letter("и още")).unwrap();
    // Asked again and again, and not while the panel is told: then the conversation is locked.
    let end = Instant::now() + PATIENCE;
    let done = loop {
        match desk.outcome("later") {
            Some(one) if one.stage == Stage::Done => break one,
            now => assert!(Instant::now() < end, "{now:?}"),
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(done.answer.as_deref(), Some("Щъркелът ѝ каза: „Ю“ № 5"));
    // One that a stop holds waits for a press, and after that nobody knows it here.
    page.say("wait");
    page.panel.until("the turn", |s| (s.top.turn == Some(Turn::Works)).then_some(()));
    desk.talks.queue(WINDOW, "a", later("друго", "held")).unwrap();
    desk.talks.stop(WINDOW, "a").unwrap();
    page.over();
    assert_eq!(desk.stage("held"), Some(Stage::Held));
    desk.talks.unqueue(WINDOW, "a").unwrap();
    assert_eq!(desk.stage("held"), None);
}

/// Between the end of a turn and the sending Codex can be opened again, for another who approves. The
/// message is never nowhere.
#[test]
fn a_message_that_waits_for_codex_to_open_again_still_waits() {
    let seat = Seat::new(&["record", "quick"]);
    seat.approves(Approves::Codex).unwrap();
    seat.holds(Approves::Codex);
    seat.begin("talk");
    let later = Message { mark: Mark::new("later"), ..message("command") };
    seat.talks.queue(WINDOW, "a", later).unwrap();
    seat.approves(Approves::Person).unwrap();
    let end = Instant::now() + PATIENCE;
    let mut seen = vec![];
    while seen.last() != Some(&Stage::Works) {
        let now = seat.talks.outcome(WINDOW, "a", "later").unwrap();
        let now = now.unwrap_or_else(|| panic!("it is nowhere after {seen:?}")).stage;
        if seen.last() != Some(&now) {
            seen.push(now);
        }
        assert!(Instant::now() < end, "{seen:?}");
    }
    assert_eq!(seen, [Stage::Waits, Stage::Works]);
    let request = seat.request();
    seat.decide(request.number, Decision::Decline);
    seat.quiet();
}

/// The text of Codex has no names in it. Where it is not certain which message it is, the answer is
/// that nobody knows, and never the outcome of another one.
#[test]
fn a_name_goes_back_only_to_its_own_message() {
    let twice = |name: &str| {
        let desk = Desk::new();
        let page = desk.open_with("a", NOW, None, &["keeps-words"]);
        page.ready();
        page.turn("fail");
        page.turn_as("fail", name);
        page.turn("здравей");
        desk.again()
    };
    // The same words, as often as before.
    let desk = twice("x");
    let page = desk.open_with("a", WAITS, Some("conversation-1"), &["keeps-words"]);
    page.start(false);
    page.ready();
    assert_eq!(desk.stage("x"), Some(Stage::Failed));
    let at = |page: &Page| {
        let named = |e: &Entry| matches!(e, Entry::Person { mark: Some(_), .. });
        page.entries().iter().filter(|e| matches!(e, Entry::Person { .. })).position(named)
    };
    assert_eq!(at(&page), Some(1));
    // Somewhere else one more was said with the same words.
    let desk = twice("x");
    desk.codex_has(|turns| turns.insert(0, turns[0].clone()));
    let page = desk.open_with("a", WAITS, Some("conversation-1"), &["keeps-words"]);
    page.start(false);
    page.ready();
    assert_eq!((desk.stage("x"), at(&page)), (None, None));
    // One that ended well is known by the number of its turn, whatever else is there.
    let desk = Desk::new();
    let page = desk.open_with("a", NOW, None, &["keeps-words"]);
    page.ready();
    page.turn("здравей");
    page.turn_as("здравей", "x");
    let desk = desk.again();
    desk.codex_has(|turns| drop(turns.remove(0)));
    let page = desk.open_with("a", WAITS, Some("conversation-1"), &["keeps-words"]);
    page.start(false);
    page.ready();
    assert_eq!((desk.stage("x"), at(&page)), (Some(Stage::Done), Some(0)));
    // And without its turn it is not there, though the same words are.
    let desk = Desk::new();
    let page = desk.open_with("a", NOW, None, &["keeps-words"]);
    page.ready();
    page.turn_as("здравей", "x");
    let desk = desk.again();
    desk.codex_has(|turns| {
        turns[0]["id"] = "друг".into();
        turns[0]["durationMs"] = 5.into();
    });
    let page = desk.open_with("a", WAITS, Some("conversation-1"), &["keeps-words"]);
    page.start(false);
    page.ready();
    assert_eq!((desk.stage("x"), at(&page)), (None, None));
}

#[test]
fn the_host_hears_what_was_done_before_the_end_of_the_turn() {
    enum Heard {
        Did(Deed),
        Over,
    }
    let (to, heard) = std::sync::mpsc::channel();
    let me = Me { name: "project-desk".into(), title: "Project Desk".into(), version: "0".into() };
    let tells = to.clone();
    let talks = Talks::telling(me, move |one| {
        if over(&one.now) {
            let _ = tells.send(Heard::Over);
        }
    });
    let talks = Arc::new(talks.doing(move |window, place, deed| {
        assert_eq!((window, place), (WINDOW, "a"));
        let _ = to.send(Heard::Did(deed));
    }));
    let seat = Seat::at(&talks, "a", &[], a_home(ACCOUNT));
    seat.ready();
    let command = |id: &str, status: &str, code: Value| {
        json!({ "type": "commandExecution", "id": id, "command": format!("git {id}"),
            "cwd": "C:\\проект", "status": status, "exitCode": code })
    };
    let moved =
        json!([{ "path": "а.md", "kind": { "type": "update", "move_path": "б.md" }, "diff": "" }]);
    let said = items(&[
        ("item/started", command("good", "inProgress", Value::Null)),
        ("item/completed", command("good", "completed", json!(0))),
        ("item/completed", command("bad", "failed", json!(3))),
        ("item/completed", command("bad-too", "completed", json!(1))),
        ("item/completed", command("no", "declined", Value::Null)),
        ("item/completed", command("silent", "failed", Value::Null)),
        ("item/started", files("f", "inProgress", moved.clone())),
        ("item/completed", files("f", "completed", moved.clone())),
        ("item/completed", files("g", "declined", moved)),
        ("item/started", command("open", "inProgress", Value::Null)),
    ]);
    std::fs::write(seat.home.path().join("say.jsonl"), said).unwrap();
    seat.say("say");
    let mut ran = vec![];
    let mut wrote = vec![];
    loop {
        match heard.recv_timeout(PATIENCE).unwrap() {
            Heard::Over => break,
            Heard::Did(Deed {
                act: Act::Ran { command, folder, began, end, code },
                turn,
                at,
                ..
            }) => {
                assert_eq!(folder, "C:\\проект");
                assert!(0 < turn && turn <= began && began <= at, "{turn} {began} {at}");
                ran.push((command, end, code));
            }
            Heard::Did(Deed { act: Act::Wrote { files }, .. }) => wrote.extend(files),
            Heard::Did(Deed { act: Act::Moved, .. }) => panic!("Codex names the folder itself"),
        }
    }
    let one = |id: &str, end, code| (format!("git {id}"), end, code);
    assert_eq!(
        ran,
        [
            one("good", Ran::Good, Some(0)),
            one("bad", Ran::Failed, Some(3)),
            one("bad-too", Ran::Failed, Some(1)),
            one("no", Ran::Refused, None),
            one("silent", Ran::Unknown, None),
            one("open", Ran::Unknown, None),
        ]
    );
    let [file] = &wrote[..] else { panic!("{wrote:?}") };
    assert_eq!((&*file.path, file.how, file.to.as_deref()), ("а.md", How::Moved, Some("б.md")));
}

// ---- What the project has set for Codex ----

/// A project with settings of its own, apart from the account, and the file with the answers.
struct Project {
    all: TempDir,
    home: TempDir,
}

const SETS: &str = "[mcp_servers.made-up]\ncommand = 'made-up.cmd'\n";

impl Project {
    /// The conversation is in a folder of the repository, and what is set stands at its root.
    fn new(sets: Option<&str>) -> Self {
        let (all, home) = (a_folder(), a_home(ACCOUNT));
        write(all.path(), "shop/.git/HEAD", "ref: refs/heads/main\n");
        write(all.path(), "shop/app/a.txt", "");
        let project = Self { all, home };
        if let Some(sets) = sets {
            project.sets(sets);
        }
        project
    }

    fn sets(&self, text: &str) {
        write(self.all.path(), "shop/.codex/config.toml", text);
    }

    /// As the program is after each start: only the file with the answers is left.
    fn open(&self, modes: &[&str]) -> (Closes, Arc<Talks>, Panel) {
        self.open_with(modes, Some(Sandbox::WorkspaceWrite))
    }

    fn open_with(&self, modes: &[&str], sandbox: Option<Sandbox>) -> (Closes, Arc<Talks>, Panel) {
        self.open_as(modes, sandbox, None)
    }

    fn open_as(
        &self,
        modes: &[&str],
        sandbox: Option<Sandbox>,
        conversation: Option<String>,
    ) -> (Closes, Arc<Talks>, Panel) {
        let me = Me { name: "project-desk".into(), title: "x".into(), version: "0.1.0".into() };
        let talks = Arc::new(Talks::new(me).trusting(self.all.path().join("data/answers")));
        let panel = Panel::default();
        let to = panel.clone();
        let project = self.all.path().join("shop/app");
        let modes = [&["started", "holds", "keeps-words"], modes].concat();
        let given = What { project, sandbox, conversation, ..what(&modes, &self.home) };
        let send = move |update| {
            to.take(update);
            true
        };
        talks.open(WINDOW, "a", || Some(given), send).unwrap();
        (Closes(Arc::clone(&talks), "a".into()), talks, panel)
    }

    /// The word for Codex at the start that was the last, and nothing when there was none.
    fn word(&self) -> String {
        let how = std::fs::read(self.home.path().join("started.json")).unwrap();
        let how: Value = serde_json::from_slice(&how).unwrap();
        let all: Vec<_> =
            how["arguments"].as_array().unwrap().iter().flat_map(Value::as_str).collect();
        let word = all.iter().find(|one| one.starts_with("projects="));
        word.map(|one| (*one).to_owned()).unwrap_or_default()
    }

    fn was_started(&self) -> bool {
        self.home.path().join("started.json").exists()
    }

    /// Both folders are named, each with this word.
    fn says(&self, word: &str) {
        let said = self.word();
        assert!(said.contains(&format!("shop' = {{ trust_level = '{word}' }}")), "{said}");
        assert!(said.contains(&format!("shop\\app' = {{ trust_level = '{word}' }}")), "{said}");
    }
}

fn asked(panel: &Panel) -> AsksTrust {
    panel.until("the question", |s| s.top.asks_trust.clone())
}

fn opened(panel: &Panel) {
    panel.until("a conversation", |s| (s.top.state == Some(Doing::Idle)).then_some(()));
    panel.see(|s| assert_eq!((&s.top.asks_trust, s.top.waiting), (&None, 0)));
}

#[test]
fn nothing_of_the_project_is_started_before_the_yes_for_what_stands_there() {
    let project = Project::new(Some(SETS));
    let (closes, talks, panel) = project.open(&[]);
    let asks = asked(&panel);
    assert_eq!(Path::new(&asks.folder), project.all.path().join("shop/app"));
    assert_eq!(
        (asks.inside.servers.first, asks.again),
        (vec!["made-up: made-up.cmd".into()], false)
    );
    assert_eq!(talks.standing(WINDOW)[0].waiting, 1);
    assert!(talks.asks(WINDOW, "a").is_some());
    assert!(talks.start(WINDOW, "a", false).is_err() && talks.say(WINDOW, "a", "x").is_err());
    std::thread::sleep(Duration::from_millis(500));
    assert!(!project.was_started());

    talks.trust(WINDOW, "a", Some(true)).unwrap();
    assert!(talks.trust(WINDOW, "a", Some(true)).is_err());
    opened(&panel);
    project.says("trusted");
    panel.see(|s| assert_eq!(s.top.uses_project, Some(true)));
    assert_eq!(talks.asks(WINDOW, "a"), None);
    drop(closes);

    // The same content is not asked about again, and each other content is.
    let (closes, _, panel) = project.open(&[]);
    opened(&panel);
    project.says("trusted");
    drop(closes);
    project.sets(&format!("{SETS}args = ['more']\n"));
    std::fs::remove_file(project.home.path().join("started.json")).unwrap();
    let (_closes, _, panel) = project.open(&[]);
    assert!(asked(&panel).again);
    assert!(!project.was_started());
}

/// The question may stand for minutes: what the host would start with is asked for once more after it.
#[test]
fn after_the_answer_codex_gets_what_the_host_says_then() {
    let project = Project::new(Some(SETS));
    let me = Me { name: "project-desk".into(), title: "x".into(), version: "0.1.0".into() };
    let (talks, panel) = (Arc::new(Talks::new(me)), Panel::default());
    let ticked = Arc::new(Mutex::new("before"));
    let (now, to) = (Arc::clone(&ticked), panel.clone());
    let folder = project.all.path().join("shop/app");
    let given = What { project: folder, ..what(&["started"], &project.home) };
    let find = move || {
        let mut given = given.clone();
        let own = format!("mcp_servers.{}.url=1", now.lock().unwrap());
        given.start.first_arguments.splice(0..0, ["-c".into(), own.into()]);
        Some(given)
    };
    let send = move |update| {
        to.take(update);
        true
    };
    talks.open_where(WINDOW, "a", NOW, find, send).unwrap();
    let _closes = Closes(Arc::clone(&talks), "a".into());
    asked(&panel);
    *ticked.lock().unwrap() = "after";
    talks.trust(WINDOW, "a", Some(true)).unwrap();
    opened(&panel);
    let how = std::fs::read(project.home.path().join("started.json")).unwrap();
    let how: Value = serde_json::from_slice(&how).unwrap();
    assert_eq!(how["arguments"][1], "mcp_servers.after.url=1");
}

#[test]
fn with_a_no_codex_starts_without_what_the_project_has_set() {
    let project = Project::new(Some(SETS));
    let (closes, talks, panel) = project.open(&[]);
    asked(&panel);
    talks.trust(WINDOW, "a", Some(false)).unwrap();
    opened(&panel);
    project.says("untrusted");
    drop(closes);
    let (_closes, talks, panel) = project.open(&["play=long"]);
    opened(&panel);
    panel.see(|s| assert_eq!(s.top.uses_project, Some(false)));

    // It can be taken back, and not in the middle of a turn.
    talks.say(WINDOW, "a", "разкажи").unwrap();
    assert!(talks.trust(WINDOW, "a", None).is_err());
    talks.stop(WINDOW, "a").unwrap();
    panel.until("the end of the turn", |s| s.top.turn.is_none().then_some(()));
    let before = panel.see(|s| s.top.conversation.as_ref().map(|open| open.id.clone()));
    talks.trust(WINDOW, "a", None).unwrap();
    assert!(!asked(&panel).again);
    talks.trust(WINDOW, "a", Some(true)).unwrap();
    opened(&panel);
    project.says("trusted");
    assert_eq!(panel.see(|s| s.top.conversation.as_ref().map(|open| open.id.clone())), before);
}

/// SEEN with 0.180.0: each word of trust, also "untrusted", lets Codex write in the project where the
/// settings name no sandbox and that of Windows is set up. Our word must not give more than there was, and
/// what the account itself says of the project counts as before.
#[test]
fn the_word_of_trust_changes_nothing_of_where_codex_may_write() {
    const NAMES: &str = "sandbox_mode = \"workspace-write\"\n";
    const YES: &str = "trusted";
    const NO: &str = "untrusted";
    for (account, answer, asked_for, holds, word) in [
        // Nobody has said anything: as before it only reads.
        ("", None, Some("read-only"), "readOnly", YES),
        ("", Some(true), Some("read-only"), "readOnly", YES),
        ("", Some(false), Some("read-only"), "readOnly", NO),
        // The account names a sandbox.
        (NAMES, None, None, "workspaceWrite", YES),
        (NAMES, Some(true), None, "workspaceWrite", YES),
        (NAMES, Some(false), Some("read-only"), "readOnly", NO),
        // The account trusts the project, by a "yes" in a terminal or by an earlier conversation.
        (YES, None, None, "workspaceWrite", YES),
        (YES, Some(true), None, "workspaceWrite", YES),
        (YES, Some(false), Some("read-only"), "readOnly", NO),
        // It does not trust it, by a "no" in a terminal. Where nothing is set that word stays.
        (NO, None, None, "workspaceWrite", NO),
        (NO, Some(true), None, "workspaceWrite", YES),
        (NO, Some(false), Some("read-only"), "readOnly", NO),
    ] {
        let case = format!("{account:?} {answer:?}");
        let project = Project::new(answer.map(|_| SETS));
        let root = project.all.path().join("shop").canonicalize().unwrap();
        let root = root.to_str().unwrap().trim_start_matches(r"\\?\");
        let account = match account {
            YES | NO => format!("[projects.'{root}']\ntrust_level = \"{account}\"\n"),
            other => other.into(),
        };
        write(project.home.path(), "config.toml", &account);
        let (_closes, talks, panel) = project.open_with(&["record", "trusts"], None);
        if let Some(yes) = answer {
            asked(&panel);
            talks.trust(WINDOW, "a", Some(yes)).unwrap();
        }
        opened(&panel);
        project.says(word);
        let record = std::fs::read_to_string(project.home.path().join("record.jsonl")).unwrap();
        let said = record.lines().filter_map(|line| line.strip_prefix("client "));
        let said = said.map(|line| serde_json::from_str::<Value>(line).unwrap());
        let starts: Vec<_> = said.filter(|m| m["method"] == "thread/start").collect();
        assert_eq!(starts.len(), 1, "{case}");
        assert_eq!(starts[0]["params"]["sandbox"].as_str(), asked_for, "{case}");
        panel.see(|s| {
            let sandbox = &s.top.conversation.as_ref().unwrap().sandbox;
            assert!(sandbox.to_string().contains(holds), "{case} {sandbox}");
        });
        let now = std::fs::read_to_string(project.home.path().join("config.toml")).unwrap();
        assert_eq!(now, account, "{case}");
    }
}

/// Codex can take seconds to start, and the answer can be taken back meanwhile.
#[test]
fn an_answer_that_is_taken_back_while_codex_starts_is_asked_for_again() {
    for slow in ["slow-start", "slow"] {
        let project = Project::new(Some(SETS));
        let (_closes, talks, panel) = project.open(&[slow]);
        asked(&panel);
        talks.trust(WINDOW, "a", Some(true)).unwrap();
        panel.until("a start", |s| (s.top.uses_project == Some(true)).then_some(()));
        // The one that is ended writes down its word too: first it, and then the next one.
        let from = Instant::now();
        while !project.was_started() {
            assert!(from.elapsed() < PATIENCE, "never started");
            std::thread::sleep(Duration::from_millis(5));
        }
        if slow == "slow" {
            panel.until("a server", |s| (s.top.server == Server::Alive).then_some(()));
        }
        talks.trust(WINDOW, "a", None).unwrap();
        assert!(!asked(&panel).again);
        panel.see(|s| assert_eq!(s.top.uses_project, None));
        talks.trust(WINDOW, "a", Some(false)).unwrap();
        opened(&panel);
        project.says("untrusted");
        panel.see(|s| assert_eq!(s.top.uses_project, Some(false)));
    }
}

/// The number of the host is one that the person has left.
#[test]
fn a_new_conversation_stays_a_new_one_when_the_answer_is_taken_back() {
    let project = Project::new(Some(SETS));
    let (_closes, talks, panel) =
        project.open_as(&["slow-start", "record"], None, Some("gone".into()));
    asked(&panel);
    talks.trust(WINDOW, "a", Some(true)).unwrap();
    panel.until("the refusal", |s| {
        matches!(s.top.server, Server::Ended { .. }).then_some(s.top.problem.is_some())
    });
    talks.start(WINDOW, "a", true).unwrap();
    panel.until("a start", |s| (s.top.uses_project == Some(true)).then_some(()));
    talks.trust(WINDOW, "a", None).unwrap();
    asked(&panel);
    talks.trust(WINDOW, "a", Some(true)).unwrap();
    opened(&panel);
    let record = std::fs::read_to_string(project.home.path().join("record.jsonl")).unwrap();
    let mut calls = record.lines().filter(|line| line.contains("\"thread/"));
    assert!(calls.next_back().unwrap().contains("thread/start"), "{record}");
}

#[test]
fn a_yes_is_not_taken_for_what_cannot_be_read() {
    let project = Project::new(Some("[half"));
    let (_closes, talks, panel) = project.open(&[]);
    assert_eq!(asked(&panel).inside.unread.all, 1);
    assert!(talks.trust(WINDOW, "a", Some(true)).is_err());
    assert!(!project.was_started());
    talks.trust(WINDOW, "a", Some(false)).unwrap();
    opened(&panel);
    project.says("untrusted");
}

/// SEEN with 0.180.0: without a word Codex trusts each project in which it may write, also one with nothing
/// set, and writes that into the account. Then a terminal would no longer ask about what comes later.
#[test]
fn no_start_of_a_conversation_leaves_a_trusted_project_in_the_account() {
    let account = "# mine\nsandbox_mode = \"workspace-write\"\n";
    for sets in [None, Some(SETS)] {
        for (named, answer) in [(None, true), (None, false), (Some(Sandbox::WorkspaceWrite), true)]
        {
            let project = Project::new(sets);
            write(project.home.path(), "config.toml", account);
            let same = |what: &str| {
                let now = std::fs::read(project.home.path().join("config.toml")).unwrap();
                assert_eq!(now, account.as_bytes(), "{what}");
                project.says(if sets.is_none() || answer { "trusted" } else { "untrusted" });
            };
            let (closes, talks, panel) = project.open_with(&["trusts"], named);
            if sets.is_some() {
                asked(&panel);
                talks.trust(WINDOW, "a", Some(answer)).unwrap();
            }
            opened(&panel);
            same("a new conversation");
            let used = panel.see(|s| s.top.uses_project);
            assert_eq!(used, sets.map(|_| answer));
            for (to, sure) in
                [(Approves::Codex, false), (Approves::All, true), (Approves::Person, false)]
            {
                talks.approves(WINDOW, "a", to, sure).unwrap();
                panel.until("the choice", |s| {
                    (s.top.approves == to && s.top.asked_approves.is_none()).then_some(())
                });
                same("another who approves");
            }
            drop(closes);
            let (_closes, _, panel) = project.open_with(&["trusts"], named);
            opened(&panel);
            same("the next start of the program");
        }
    }
}

#[test]
fn what_comes_later_is_asked_about_and_the_choice_waits_for_the_answer() {
    let project = Project::new(None);
    let (_closes, talks, panel) = project.open(&[]);
    opened(&panel);
    talks.say(WINDOW, "a", "x").unwrap();
    panel.until("the end of the turn", |s| (s.top.last.is_some()).then_some(()));
    project.sets(SETS);
    talks.approves(WINDOW, "a", Approves::All, true).unwrap();
    asked(&panel);
    // What held before is what the page shows until then.
    panel.see(|s| {
        assert_eq!((s.top.approves, s.top.asked_approves), (Approves::Person, Some(Approves::All)))
    });
    talks.trust(WINDOW, "a", Some(false)).unwrap();
    panel.until("everything", |s| (s.top.approves == Approves::All).then_some(()));
    project.says("untrusted");
}

#[test]
fn a_question_that_nobody_answers_starts_nothing_also_after_the_end() {
    let project = Project::new(Some(SETS));
    let (_closes, talks, panel) = project.open(&[]);
    asked(&panel);
    talks.end(WINDOW, "a").unwrap();
    panel.see(|s| {
        assert!(matches!(s.top.server, Server::Ended { asked: true, .. }));
        assert_eq!((&s.top.asks_trust, s.top.waiting), (&None, 0));
    });
    assert!(talks.trust(WINDOW, "a", Some(true)).is_err());
    // The next start asks again.
    talks.start(WINDOW, "a", false).unwrap();
    asked(&panel);
    // One that changed while the question was there is asked about once more.
    project.sets("[mcp_servers.other]\ncommand = 'other.cmd'\n");
    talks.trust(WINDOW, "a", Some(true)).unwrap();
    let seen = panel.until("the other question", |s| {
        s.top.asks_trust.clone().filter(|one| one.inside.servers.first == ["other: other.cmd"])
    });
    assert!(seen.again && !project.was_started());
}

const DESCRIBED: &str = concat!(
    "describes=",
    env!("CARGO_MANIFEST_DIR"),
    "/../../../crates/desk-codex/tests/common/described-0.180.json"
);

/// As the host has it: what the person lets in is kept in this file.
fn letting_in(file: &Path) -> Arc<Talks> {
    let me = Me { name: "project-desk".into(), title: "Project Desk".into(), version: "1".into() };
    Arc::new(Talks::new(me).letting_in(file.into()))
}

fn idle(seat: &Seat) {
    seat.panel.until("the conversation", |s| (s.top.state == Some(Doing::Idle)).then_some(()));
}

#[test]
fn a_newer_codex_waits_for_the_person_and_then_is_let_in_for_all() {
    let place = a_folder();
    let file = place.path().join("data/let-in");
    let talks = letting_in(&file);
    let seat = Seat::at(&talks, "a", &["new", "record", DESCRIBED], a_home(ACCOUNT));
    let problem = seat.problem();
    assert!(
        matches!(&problem, Problem::Untried { found, .. } if found == "0.181.0"),
        "{problem:?}"
    );
    let shown = serde_json::to_value(&problem).unwrap();
    assert_eq!(shown, json!({ "kind": "untried", "found": "0.181.0" }));
    assert!(talks.say(WINDOW, "a", "здравей").is_err());
    assert!(!seat.record("client ").iter().any(|m| m["method"] == "account/read"));
    assert!(!file.exists() && !file.with_extension("description").exists());

    talks.let_in(WINDOW, "a").unwrap();
    idle(&seat);
    seat.panel.see(|s| {
        assert_eq!((s.top.untried, s.top.version.as_deref()), (true, Some("0.181.0")));
        assert_eq!(s.top.approves, Approves::Person);
    });
    assert!(talks.let_in(WINDOW, "a").is_err(), "nothing waits for it any more");
    // Another conversation is not asked about it, also after a new start of the program.
    for talks in [talks, letting_in(&file)] {
        idle(&Seat::at(&talks, "b", &["new", DESCRIBED], a_home(ACCOUNT)));
    }
}

#[test]
fn a_newer_codex_that_speaks_otherwise_or_says_nothing_of_itself_is_not_offered() {
    for modes in [&["new", DESCRIBED, "changed=auto_review"][..], &["new"]] {
        let place = a_folder();
        let talks = letting_in(&place.path().join("let-in"));
        let seat = Seat::at(&talks, "a", modes, a_home(ACCOUNT));
        let (found, checked) = (Some("0.181.0".into()), vec!["0.180".into()]);
        assert_eq!(seat.problem(), Problem::Version { found, checked, differs: true });
        assert!(talks.let_in(WINDOW, "a").is_err());
    }
}

#[test]
fn one_that_was_let_in_is_held_to_the_same_rules() {
    let place = a_folder();
    let talks = letting_in(&place.path().join("let-in"));
    let seat = Seat::at(&talks, "a", &["new", "strict", DESCRIBED], a_home(ACCOUNT));
    assert!(matches!(seat.problem(), Problem::Untried { .. }));
    talks.let_in(WINDOW, "a").unwrap();
    seat.panel
        .until("the other reviewer", |s| (s.top.problem == Some(Problem::Reviewer)).then_some(()));
    assert!(talks.say(WINDOW, "a", "здравей").is_err());
}

/// That `total` is the sum of the whole conversation is of the description of its messages.
#[test]
fn the_whole_of_a_conversation_is_told_after_each_turn() {
    use desk_costs::{Otherwise, Says, Sum, Total};
    let used = Arc::new(Mutex::new(vec![]));
    let to = Arc::clone(&used);
    let me =
        Me { name: "project-desk".into(), title: "Project Desk".into(), version: "0.1.0".into() };
    let talks = Talks::new(me).counting(move |place, says| {
        assert_eq!(place, "a");
        to.lock().unwrap().push(says);
    });
    let seat = Seat::at(&Arc::new(talks), "a", &["fill"], a_home(ACCOUNT));
    seat.ready();
    let open = seat.panel.see(|s| s.top.conversation.clone().unwrap());
    let (conversation, model) = (open.id, open.model);
    let sum = |input: u64, cached: u64| Sum {
        sent: Some(input - cached),
        answered: Some(0),
        cached: Some(cached),
        ..Sum::default()
    };
    let after = |tokens: u64| Says {
        conversation: conversation.clone(),
        new: true,
        before: false,
        all: vec![Total {
            counter: String::new(),
            model: model.clone(),
            sum: sum(3 * tokens, 3 * tokens / 4),
        }],
        otherwise: Otherwise::Now(vec![(model.clone(), sum(tokens, tokens / 4))]),
    };
    let heard = || std::mem::take(&mut *used.lock().unwrap());
    // The panel sees the end of a turn before the host does.
    let turn = |text: &str| {
        seat.say(text);
        seat.quiet();
        let end = Instant::now() + PATIENCE;
        while used.lock().unwrap().is_empty() {
            assert!(Instant::now() < end, "never told after {text}");
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    assert_eq!(heard(), [], "nothing was said in it yet");
    turn("a");
    assert_eq!(heard(), [after(41_000)]);
    turn("b");
    assert_eq!(heard(), [after(42_000)]);
    seat.talks.close(WINDOW, "a");
    assert_eq!(heard(), [], "what was told is not told again");
}
