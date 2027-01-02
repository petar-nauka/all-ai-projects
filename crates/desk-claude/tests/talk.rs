//! One conversation with the stand-in, from the start of the program to its end. What passes here
//! says nothing yet about a real Claude Code.

mod common;

use common::{
    NUMBER, PATIENCE, Run, a_folder, a_start, is_gone_soon, is_running, kinds, opened, text_of,
};
use desk_claude::{
    Block, Claude, Conversation, Decision, ENDED_BY_DESK, Error, Event, Permission, Speaker, State,
    Tokens,
};
use serde_json::{Value, json};
use std::os::windows::io::{AsHandle, OwnedHandle};
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

fn started(run: &Run) -> Value {
    run.turn();
    let text = std::fs::read_to_string(run.home.path().join("started.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn start_error(change: impl FnOnce(&mut desk_claude::Start)) -> Error {
    let home = a_folder();
    let mut start = a_start(&[], home.path());
    change(&mut start);
    Claude::start(&start).err().expect("it started")
}

// The start.

#[test]
fn the_program_gets_what_the_caller_gave_and_nothing_else() {
    let home = a_folder();
    let start = a_start(&["started"], home.path());
    let given: Vec<Value> = start
        .variables
        .iter()
        .map(|(n, v)| json!([n.to_str().unwrap(), v.to_str().unwrap()]))
        .collect();
    let folder = home.path().to_str().unwrap().to_owned();
    let run = Run::in_home(&["started"], home);
    run.claude.send("hello").unwrap();
    let started = started(&run);
    let mut seen = started["variables"].as_array().unwrap().clone();
    let (mut given, name) = (given, |v: &Value| v[0].as_str().unwrap().to_ascii_uppercase());
    seen.sort_by_key(name);
    given.sort_by_key(name);
    assert_eq!(seen, given);
    assert_eq!(started["folder"], folder);
    assert_eq!(
        started["arguments"],
        json!([
            "started",
            "-p",
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
            "--verbose",
            "--include-partial-messages",
            "--permission-mode",
            "manual",
            "--permission-prompt-tool",
            "stdio",
            "--session-id",
            NUMBER
        ])
    );
}

#[test]
fn an_earlier_conversation_is_gone_on_with() {
    let home = a_folder();
    let mut start = a_start(&["started"], home.path());
    start.conversation = Conversation::GoOn(NUMBER.into());
    let (claude, events) = Claude::start(&start).unwrap();
    let run = Run { claude, events, home };
    run.claude.send("hello").unwrap();
    let started = started(&run);
    let arguments = started["arguments"].as_array().unwrap();
    assert_eq!(arguments[arguments.len() - 2..], [json!("--resume"), json!(NUMBER)]);
    assert!(!arguments.contains(&json!("--session-id")));
}

#[test]
fn a_bad_start_is_refused_before_anything_runs() {
    assert_eq!(start_error(|s| s.program = "claude.exe".into()), Error::ProgramNotAFullPath);
    assert_eq!(start_error(|s| s.program = r"C:\no\such.exe".into()), Error::ProgramMissing);
    assert_eq!(start_error(|s| s.folder = "here".into()), Error::FolderNotAFullPath);
    assert_eq!(start_error(|s| s.folder = r"C:\no\such folder".into()), Error::FolderMissing);
    let home = a_folder();
    let script = home.path().join("claude.cmd");
    std::fs::write(&script, "exit").unwrap();
    assert_eq!(start_error(|s| s.program = script), Error::NotAnExe);
    let text = home.path().join("text.exe");
    std::fs::write(&text, "no program").unwrap();
    assert!(matches!(start_error(|s| s.program = text), Error::Windows(Some(_))));
}

#[test]
fn only_a_number_of_a_conversation_is_taken() {
    for bad in [
        "",
        "--resume",
        "the last one",
        "550e8400-e29b-41d4-a716-44665544000",
        "550e8400-e29b-41d4-a716-4466554400000",
        "550e8400ee29b-41d4-a716-446655440000",
        "550e8400-e29b-41d4-a716-44665544000g",
        "550e8400-e29b-41d4-a716-44665544000г",
    ] {
        assert_eq!(
            start_error(|s| s.conversation = Conversation::New(bad.into())),
            Error::NotANumber
        );
        assert_eq!(
            start_error(|s| s.conversation = Conversation::GoOn(bad.into())),
            Error::NotANumber
        );
    }
}

#[test]
fn a_program_that_ends_at_once_says_why() {
    let run = Run::new(&["bad-flag"]);
    let Event::Ended(end) = run.next() else { panic!("something came before the end") };
    assert_eq!(end.code, Some(1));
    assert!(end.last_words.contains("unknown option"));
    assert!(run.events.recv_timeout(PATIENCE).is_err());
    assert_eq!(run.claude.state(), State::Ended(1));
    assert_eq!(run.claude.send("hello"), Err(Error::Ended));
    assert_eq!(run.claude.stop(), Err(Error::Ended));
}

// What comes.

#[test]
fn an_answer_comes_in_parts_and_in_its_order() {
    let run = Run::with("здравей „ти“ \"и\" \\ и\nнов ред");
    let (events, end) = run.turn();
    assert_eq!(
        kinds(&events),
        ["Greeting", "Started", "StreamPart", "TextPart", "Message", "StreamPart", "TurnEnded"]
    );
    let words = "You wrote: здравей „ти“ \"и\" \\ и\nнов ред";
    assert_eq!(text_of(&events), words);
    assert_eq!(events.iter().filter(|e| matches!(e, Event::TextPart(_))).count(), 3);
    let whole = events.iter().find_map(|e| if let Event::Message(m) = e { Some(m) } else { None });
    let whole = whole.unwrap();
    assert_eq!((whole.from, &whole.helper_of, &whole.error), (Speaker::Claude, &None, &None));
    assert!(whole.blocks == [Block::Text(words.into())]);
    assert_eq!((&*end.kind, end.is_error, end.text.as_deref()), ("success", false, Some(words)));
    let usage = json!({ "input_tokens": 3, "output_tokens": 4, "cache_creation_input_tokens": 10,
        "cache_read_input_tokens": 100 });
    assert_eq!(end.usage, usage);
    let turn = Tokens { input: 3, written: 10, read: 100, output: 4 };
    assert_eq!(end.tokens, Some(turn));
    let small = Tokens { input: 1, output: 1, ..Tokens::default() };
    assert_eq!(end.all, [("stand-in-large".into(), turn), ("stand-in-small".into(), small)]);
    assert_eq!(end.cost_usd, Some(0.25));
    assert!(run.claude.unknown().is_empty());
}

#[test]
fn claude_code_says_about_itself_at_the_start() {
    let run = Run::with("hello");
    let events = run.until(|e| matches!(e, Event::Started(_)));
    let Event::Greeting(greeting) = &events[0] else { panic!("no greeting") };
    assert_eq!(greeting.0.as_ref().unwrap()["commands"], json!([]));
    let Some(Event::Started(about)) = events.last() else { unreachable!() };
    assert_eq!(about.conversation.as_deref(), Some(NUMBER));
    assert_eq!(about.version.as_deref(), Some("0.0.0-stand-in"));
    assert_eq!(about.model.as_deref(), Some("stand-in"));
    assert_eq!(about.permission_mode.as_deref(), Some("default"));
    assert_eq!(about.tools, ["Write"]);
    assert_eq!(about.capabilities, ["interrupt_receipt_v1"]);
    assert_eq!(about.line["apiKeySource"], "none");
}

#[test]
fn the_text_is_sent_in_the_form_of_the_source() {
    let run = Run::with("hello");
    run.turn();
    let sent = run.sent();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0]["type"], "control_request");
    assert_eq!(sent[0]["request"], json!({ "subtype": "initialize", "hooks": null }));
    assert!(sent[0]["request_id"].is_string());
    assert_eq!(
        sent[1],
        json!({ "type": "user", "message": { "role": "user", "content": "hello" },
            "parent_tool_use_id": null, "session_id": "" })
    );
}

#[test]
fn an_empty_text_is_not_sent() {
    let run = Run::new(&[]);
    assert_eq!(run.claude.send(" \n\t"), Err(Error::NoWords));
    run.claude.send("hello").unwrap();
    run.turn();
    assert_eq!(run.sent().len(), 2);
}

#[test]
fn the_conversation_goes_on_turn_after_turn() {
    let run = Run::with("one");
    assert_eq!(run.turn().1.text.as_deref(), Some("You wrote: one"));
    run.claude.send("two").unwrap();
    let (events, end) = run.turn();
    assert_eq!(end.text.as_deref(), Some("You wrote: two"));
    assert!(!kinds(&events).contains(&"Started".into()));
}

#[test]
fn a_turn_that_starts_by_itself_is_given_too() {
    let run = Run::with("twice");
    assert_eq!(run.turn().1.text.as_deref(), Some("First."));
    assert_eq!(run.turn().1.text.as_deref(), Some("By itself."));
}

#[test]
fn a_tool_and_its_result_are_given() {
    let run = Run::with("tool");
    let (events, _) = run.turn();
    let messages: Vec<_> = events
        .iter()
        .filter_map(|e| if let Event::Message(m) = e { Some(m) } else { None })
        .collect();
    let input = json!({ "file_path": "a" });
    assert!(
        messages[0].blocks
            == [
                Block::Thinking("I should look.".into()),
                Block::Text("I look.".into()),
                Block::ToolUse { id: "t1".into(), name: "Read".into(), input },
                Block::Other(json!({ "type": "of_a_later_version" })),
            ]
    );
    assert_eq!(messages[1].from, Speaker::User);
    let content = json!("one line");
    assert!(
        messages[1].blocks == [Block::ToolResult { id: "t1".into(), is_error: false, content }]
    );
}

#[test]
fn what_a_helper_says_is_told_apart() {
    let (events, _) = Run::with("helper").turn();
    let of: Vec<_> = events
        .iter()
        .filter_map(|e| if let Event::Message(m) = e { Some(m.helper_of.as_deref()) } else { None })
        .collect();
    assert_eq!(of, [Some("t9"), None]);
}

#[test]
fn an_error_ends_the_turn_and_not_the_conversation() {
    let run = Run::with("fail");
    let (_, end) = run.turn();
    assert_eq!((&*end.kind, end.is_error), ("error_during_execution", true));
    assert_eq!((end.errors, end.text), (vec!["it went wrong".to_owned()], None));
    run.claude.send("still there?").unwrap();
    assert!(!run.turn().1.is_error);
}

#[test]
fn a_request_that_is_made_again_is_told() {
    let (events, _) = Run::with("retry").turn();
    let again = events.iter().find_map(|e| if let Event::Retry(r) = e { Some(r) } else { None });
    let again = again.unwrap();
    assert_eq!((again.attempt, again.of, again.wait_ms), (Some(1), Some(10), Some(500)));
    assert_eq!(again.error.as_deref(), Some("overloaded"));
}

#[test]
fn a_missing_login_is_an_error_in_the_words_of_the_page() {
    let run = Run::new(&["no-login"]);
    run.claude.send("hello").unwrap();
    let (events, end) = run.turn();
    assert_eq!((&*end.kind, end.is_error), ("success", true));
    assert_eq!(end.text.as_deref(), Some("Not logged in · Please run /login"));
    assert!(events.iter().any(|e| matches!(e, Event::Message(m)
        if m.error.as_deref() == Some("authentication_failed"))));
}

#[test]
fn a_hook_can_speak_before_the_start() {
    let run = Run::new(&["hook"]);
    run.claude.send("hello").unwrap();
    let (events, _) = run.turn();
    let Event::Notice(notice) = &events[0] else { panic!("the hook was not first") };
    assert_eq!(notice.kind, "system/hook_started");
    assert_eq!(notice.line["hook_name"], "SessionStart");
}

#[test]
fn without_an_answer_to_the_first_request_the_conversation_goes_on() {
    let run = Run::new(&["mute"]);
    run.claude.send("hello").unwrap();
    let (events, end) = run.turn();
    assert!(!kinds(&events).contains(&"Greeting".into()));
    assert_eq!(end.text.as_deref(), Some("You wrote: hello"));

    let run = Run::new(&["refuses"]);
    run.claude.send("hello").unwrap();
    let Event::Greeting(greeting) = run.next() else { panic!("no greeting") };
    assert_eq!(greeting.0, Err("not in this version".to_owned()));
    assert!(!run.turn().1.is_error);
}

// Permission.

#[test]
fn a_request_for_permission_comes_whole() {
    let run = Run::with("allow");
    let asked = run.permission();
    assert_eq!(asked.tool, "Write");
    assert_eq!(asked.input, json!({ "file_path": "trial.txt", "content": "ready" }));
    assert_eq!(asked.reason.as_deref(), Some("it writes a file"));
    assert_eq!(asked.tool_use.as_deref(), Some("t1"));
    assert_eq!((&asked.helper, &asked.blocked_path), (&None, &None));
    assert_eq!(asked.line["request"]["of_a_later_version"], 5);
    assert!(run.claude.waiting() == [asked]);
}

#[test]
fn an_allowed_request_goes_on_exactly_as_it_was_asked() {
    let run = Run::with("allow");
    let asked = run.permission();
    run.claude.answer(&asked.id, &Decision::Allow).unwrap();
    assert_eq!(run.turn().1.text.as_deref(), Some("It is written."));
    assert_eq!(
        run.sent()[2],
        json!({ "type": "control_response", "response": {
            "subtype": "success", "request_id": "ask-1",
            "response": { "behavior": "allow", "updatedInput": asked.input },
        }})
    );
    assert!(run.claude.waiting().is_empty());
}

#[test]
fn a_refused_request_takes_the_words_with_it() {
    let run = Run::with("allow");
    let asked = run.permission();
    run.claude.answer(&asked.id, &Decision::Refuse("не тук".into())).unwrap();
    let (events, end) = run.turn();
    assert_eq!(end.text.as_deref(), Some("Refused: не тук"));
    assert!(events.iter().any(|e| matches!(e, Event::Message(m)
        if matches!(m.blocks[..], [Block::ToolResult { is_error: true, .. }]))));
    assert_eq!(
        run.sent()[2]["response"]["response"],
        json!({ "behavior": "deny", "message": "не тук" })
    );
}

#[test]
fn a_refusal_without_words_is_not_sent_and_the_request_still_waits() {
    let run = Run::with("allow");
    let asked = run.permission();
    assert_eq!(run.claude.answer(&asked.id, &Decision::Refuse(" ".into())), Err(Error::NoWords));
    assert_eq!(run.claude.waiting().len(), 1);
    run.claude.answer(&asked.id, &Decision::Refuse("no".into())).unwrap();
    run.turn();
    assert_eq!(run.sent().len(), 3);
}

#[test]
fn a_request_is_answered_once() {
    let run = Run::with("allow");
    let asked = run.permission();
    run.claude.answer(&asked.id, &Decision::Refuse("no".into())).unwrap();
    assert_eq!(run.claude.answer(&asked.id, &Decision::Allow), Err(Error::NotWaiting));
    run.turn();
    assert_eq!(run.sent().len(), 3);
}

/// What Claude asked, with the answers of a person beside it. DOCUMENTED:
/// `agent-sdk/user-input`, "Response format".
fn answered(asked: &Permission, answers: Value) -> Value {
    let mut input = asked.input.clone();
    input["answers"] = answers;
    input
}

#[test]
fn a_question_comes_whole_and_the_answer_of_a_person_goes_back() {
    let run = Run::with("question");
    let asked = run.permission();
    assert_eq!(asked.tool, "AskUserQuestion");
    let questions = asked.input["questions"].as_array().unwrap();
    assert_eq!(questions[0]["options"][1]["label"], "Зелен");
    assert_eq!(
        (&questions[0]["multiSelect"], &questions[1]["multiSelect"]),
        (&json!(false), &json!(true))
    );
    assert!(asked.input.get("answers").is_none());

    let input = answered(
        &asked,
        json!({ "Кой цвят?": "нещо \"свое\"\nна два реда", "Кои части?": ["Увод", "Край"] }),
    );
    run.claude.answer(&asked.id, &Decision::AllowWith(input.clone())).unwrap();
    assert_eq!(
        run.turn().1.text.as_deref(),
        Some("Кой цвят? нещо \"свое\"\nна два реда; Кои части? Увод, Край")
    );
    assert_eq!(
        run.sent()[2],
        json!({ "type": "control_response", "response": {
            "subtype": "success", "request_id": "ask-1",
            "response": { "behavior": "allow", "updatedInput": input },
        }})
    );
    assert_eq!(input["questions"], asked.input["questions"]);
    assert!(run.claude.waiting().is_empty());
}

#[test]
fn an_answer_that_is_no_input_is_not_sent_and_the_question_still_waits() {
    let run = Run::with("question");
    let asked = run.permission();
    for wrong in [json!(null), json!("Зелен"), json!(["Зелен"]), json!(1)] {
        let answer = run.claude.answer(&asked.id, &Decision::AllowWith(wrong));
        assert_eq!(answer, Err(Error::NotAnInput));
    }
    only_the_two(&run);
    assert!(run.claude.waiting() == [asked.clone()]);
    let input = answered(&asked, json!({ "Кой цвят?": "Син" }));
    run.claude.answer(&asked.id, &Decision::AllowWith(input.clone())).unwrap();
    assert_eq!(run.turn().1.text.as_deref(), Some("Кой цвят? Син; Кои части? no answer"));
    let again = run.claude.answer(&asked.id, &Decision::AllowWith(input));
    assert_eq!(again, Err(Error::NotWaiting));
}

#[test]
fn a_question_that_is_only_allowed_gets_no_answer_made_up() {
    let run = Run::with("question");
    let asked = run.permission();
    run.claude.answer(&asked.id, &Decision::Allow).unwrap();
    let end = run.turn().1;
    assert_eq!(end.text.as_deref(), Some("Кой цвят? no answer; Кои части? no answer"));
    assert_eq!(run.sent()[2]["response"]["response"]["updatedInput"], asked.input);
}

#[test]
fn a_question_can_be_refused_with_words() {
    let run = Run::with("question");
    let asked = run.permission();
    run.claude.answer(&asked.id, &Decision::Refuse("после".into())).unwrap();
    assert_eq!(run.turn().1.text.as_deref(), Some("Refused: после"));
}

/// Everything that went to the program, when nobody answers: the first request and the text.
fn only_the_two(run: &Run) {
    let sent = run.sent();
    let kinds: Vec<_> = sent.iter().map(|line| line["type"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["control_request", "user"]);
}

#[test]
fn nobody_answers_and_nothing_is_answered() {
    let runs = ["allow", "question"].map(Run::with);
    for run in &runs {
        run.permission();
    }
    for run in &runs {
        assert!(run.events.recv_timeout(Duration::from_secs(4)).is_err());
        only_the_two(run);
        assert_eq!(run.claude.waiting().len(), 1);
        assert_eq!(run.claude.state(), State::Alive);
    }
}

#[test]
fn a_question_is_not_answered_at_a_stop_nor_at_the_end() {
    let run = Run::with("question");
    let asked = run.permission();
    run.claude.stop().unwrap();
    run.turn();
    assert!(run.claude.waiting().is_empty());
    let input = answered(&asked, json!({ "Кой цвят?": "Син" }));
    let late = run.claude.answer(&asked.id, &Decision::AllowWith(input.clone()));
    assert_eq!(late, Err(Error::NotWaiting));

    run.claude.send("question").unwrap();
    let asked = run.permission();
    run.claude.close(PATIENCE);
    run.until(|e| matches!(e, Event::Ended(_)));
    let late = run.claude.answer(&asked.id, &Decision::AllowWith(input));
    assert_eq!(late, Err(Error::Ended));
    assert!(run.sent().iter().all(|line| line["type"] != "control_response"));
}

#[test]
fn a_request_is_not_answered_when_the_input_is_closed() {
    let run = Run::with("allow");
    let asked = run.permission();
    run.claude.close(PATIENCE);
    let events = run.until(|e| matches!(e, Event::Ended(_)));
    assert_eq!(kinds(&events), ["Ended"]);
    assert_eq!(run.claude.state(), State::Ended(0));
    only_the_two(&run);
    assert!(run.claude.waiting().is_empty());
    assert_eq!(run.claude.answer(&asked.id, &Decision::Allow), Err(Error::Ended));
}

#[test]
fn a_request_is_not_answered_when_the_program_is_ended() {
    let run = Run::with("allow");
    let asked = run.permission();
    run.claude.end();
    run.until(|e| matches!(e, Event::Ended(_)));
    only_the_two(&run);
    assert!(run.claude.waiting().is_empty());
    assert_eq!(run.claude.answer(&asked.id, &Decision::Allow), Err(Error::Ended));
}

#[test]
fn a_request_is_not_answered_when_the_library_is_dropped() {
    let Run { claude, events, home } = Run::with("allow");
    while !matches!(events.recv_timeout(PATIENCE).unwrap(), Event::Permission(_)) {}
    drop(claude);
    while !matches!(events.recv_timeout(PATIENCE).unwrap(), Event::Ended(_)) {}
    let sent = std::fs::read_to_string(home.path().join("record.jsonl")).unwrap();
    assert_eq!(sent.lines().count(), 2);
}

#[test]
fn a_withdrawn_request_waits_no_more() {
    let run = Run::with("withdrawn");
    let asked = run.permission();
    assert_eq!(run.next(), Event::Withdrawn(asked.id.clone()));
    run.turn();
    assert!(run.claude.waiting().is_empty());
    assert_eq!(run.claude.answer(&asked.id, &Decision::Allow), Err(Error::NotWaiting));
    only_the_two(&run);
}

// The stop and the end.

#[test]
fn a_stop_ends_the_turn_and_not_the_program() {
    let run = Run::with("long");
    run.until(|e| matches!(e, Event::TextPart(_)));
    run.claude.stop().unwrap();
    let (events, end) = run.turn();
    assert!(events.iter().any(|e| matches!(e, Event::StopAnswered(a)
        if a.0 == Ok(json!({ "still_queued": [] })))));
    assert!(end.is_error);
    let sent = run.sent();
    assert_eq!(sent[2]["request"], json!({ "subtype": "interrupt" }));
    assert_ne!(sent[2]["request_id"], sent[0]["request_id"]);
    assert_eq!(run.claude.state(), State::Alive);
    run.claude.send("go on").unwrap();
    assert_eq!(run.turn().1.text.as_deref(), Some("You wrote: go on"));
}

#[test]
fn a_stop_while_a_request_waits_does_not_answer_it() {
    let run = Run::with("allow");
    let asked = run.permission();
    run.claude.stop().unwrap();
    let (events, _) = run.turn();
    assert!(events.contains(&Event::Withdrawn(asked.id)));
    let sent = run.sent();
    assert_eq!(sent.len(), 3);
    assert_eq!(sent[2]["type"], "control_request");
}

#[test]
fn the_program_ends_with_everything_it_started() {
    let run = Run::new(&["child"]);
    run.claude.send("long").unwrap();
    run.until(|e| matches!(e, Event::TextPart(_)));
    let (me, child) = (run.claude.id(), run.child());
    assert!(is_running(me) && is_running(child));
    run.claude.end();
    assert!(is_gone_soon(me) && is_gone_soon(child));
    let events = run.until(|e| matches!(e, Event::Ended(_)));
    assert!(matches!(events.last(), Some(Event::Ended(e)) if e.code == Some(ENDED_BY_DESK)));
    assert_eq!(run.claude.state(), State::Ended(ENDED_BY_DESK));
}

#[test]
fn what_is_dropped_leaves_nothing_behind() {
    let run = Run::new(&["child"]);
    let (me, child) = (run.claude.id(), run.child());
    drop(run.claude);
    assert!(is_gone_soon(me) && is_gone_soon(child));
}

#[test]
fn a_program_holds_what_it_started_and_nothing_else() {
    let (one, two) = (Run::new(&["child"]), Run::new(&["child"]));
    let of = |run: &Run| [run.claude.id(), run.child()].map(opened);
    let asked = |run: &Run, all: &[OwnedHandle]| -> Vec<bool> {
        all.iter().map(|process| run.claude.holds(process.as_handle())).collect()
    };
    let (first, second) = (of(&one), of(&two));
    assert_eq!((asked(&one, &first), asked(&one, &second)), (vec![true; 2], vec![false; 2]));
    assert_eq!((asked(&two, &first), asked(&two, &second)), (vec![false; 2], vec![true; 2]));
    assert_eq!(asked(&one, &[opened(std::process::id())]), [false]);
    // A handle that is no process: Windows has no answer, and that is a no.
    let file = std::fs::File::open(std::env::current_exe().unwrap()).unwrap();
    assert!(!one.claude.holds(file.as_handle()));
}

#[test]
fn a_child_that_outlives_the_program_is_ended_too() {
    let run = Run::new(&["child"]);
    let child = run.child();
    run.claude.send("crash").unwrap();
    let events = run.until(|e| matches!(e, Event::Ended(_)));
    assert!(matches!(events.last(), Some(Event::Ended(e)) if e.code == Some(7)));
    assert!(is_gone_soon(child));
}

#[test]
fn a_closed_input_lets_the_program_end_by_itself() {
    let run = Run::with("hello");
    run.turn();
    run.claude.close(PATIENCE);
    assert_eq!(run.claude.state(), State::Ended(0));
    assert!(matches!(run.next(), Event::Ended(e) if e.code == Some(0)));
    assert_eq!(run.claude.send("hello"), Err(Error::Ended));
}

#[test]
fn a_program_that_does_not_end_in_time_is_ended() {
    let run = Run::new(&["lingers"]);
    run.claude.send("hello").unwrap();
    run.turn();
    let start = Instant::now();
    run.claude.close(Duration::from_millis(300));
    assert!(is_gone_soon(run.claude.id()));
    assert!(start.elapsed() < Duration::from_secs(10));
    assert!(matches!(run.next(), Event::Ended(e) if e.code == Some(ENDED_BY_DESK)));
}

#[test]
fn a_program_that_ends_in_the_middle_is_told_last() {
    let run = Run::with("crash");
    let events = run.until(|e| matches!(e, Event::Ended(_)));
    assert_eq!(text_of(&events), "Half an ans");
    let Some(Event::Ended(end)) = events.last() else { unreachable!() };
    assert_eq!((end.code, &*end.last_words), (Some(7), "something broke"));
    assert!(run.events.recv_timeout(PATIENCE).is_err());
    assert_eq!(run.claude.send("hello"), Err(Error::Ended));
}

// What the library does not know.

#[test]
fn unknown_lines_are_given_on_and_the_conversation_goes_on() {
    let run = Run::with("strange");
    let (events, end) = run.turn();
    // The broken end of the turn is unknown and ends nothing.
    assert_eq!(end.text.as_deref(), Some("After it."));
    let unknown: Vec<_> = events
        .iter()
        .filter_map(|e| if let Event::Unknown(u) = e { Some(u) } else { None })
        .collect();
    let kinds: Vec<_> = unknown.iter().map(|u| &*u.kind).collect();
    let expected = [
        "of_a_later_version",
        "system/also_new",
        "unnamed",
        "assistant",
        "result",
        "control_response",
        "unnamed",
    ];
    assert_eq!(kinds, expected);
    assert_eq!(unknown[0].line["text"], "something new");
    assert_eq!(unknown[2].line["type"], "of a kind, with a private word");
    assert_eq!(unknown[6].line, json!([1, 2]));
    assert!(unknown.iter().all(|u| u.request.is_none()));
    let counted = run.claude.unknown();
    assert_eq!((counted["unnamed"], counted["system/also_new"]), (2, 1));
    assert_eq!(counted.values().sum::<u64>(), 7);
}

#[test]
fn a_line_that_is_no_json_is_counted_and_named() {
    let run = Run::with("broken");
    let (events, end) = run.turn();
    assert_eq!(end.text.as_deref(), Some("After it."));
    let broken: Vec<_> = events
        .iter()
        .filter_map(|e| if let Event::Broken(b) = e { Some(b) } else { None })
        .collect();
    // Before them came the greeting and the start; the empty line between them is a line too.
    assert_eq!((broken[0].number, broken[1].number, broken.len()), (3, 5, 2));
    assert_eq!(broken[0].text, "{\"type\": \"assistant\", \"mess");
    assert_eq!(broken[1].text, "\u{1b}[31mplain words");
    assert_eq!(run.claude.unknown()["not JSON"], 2);
}

#[test]
fn a_line_that_is_cut_off_by_the_end_is_not_lost() {
    let run = Run::with("cut");
    let events = run.until(|e| matches!(e, Event::Ended(_)));
    assert!(
        matches!(&events[events.len() - 2], Event::Broken(b) if b.text == "{\"type\": \"assist")
    );
}

#[test]
fn a_request_of_an_unknown_kind_is_not_answered_by_the_library() {
    let run = Run::with("odd-request");
    let events = run.until(|e| matches!(e, Event::Unknown(_)));
    let Some(Event::Unknown(odd)) = events.last() else { unreachable!() };
    assert_eq!(odd.kind, "control_request/request_user_dialog");
    let id = odd.request.clone().unwrap();
    assert!(run.events.recv_timeout(Duration::from_secs(1)).is_err());
    only_the_two(&run);
    assert!(run.claude.waiting().is_empty());
    // It is no request for permission, so it cannot be allowed.
    assert_eq!(run.claude.answer(&id, &Decision::Allow), Err(Error::NotWaiting));
    assert_eq!(run.claude.cannot_answer(&id, ""), Err(Error::NoWords));
    run.claude.cannot_answer(&id, "not here").unwrap();
    assert_eq!(run.turn().1.text.as_deref(), Some("not here"));
    assert_eq!(
        run.sent()[2],
        json!({ "type": "control_response", "response":
            { "subtype": "error", "request_id": "odd-1", "error": "not here" } })
    );
    assert_eq!(run.claude.cannot_answer(&id, "not here"), Err(Error::NotWaiting));
}

#[test]
fn a_request_for_permission_cannot_be_put_aside_as_unknown() {
    let run = Run::with("allow");
    let asked = run.permission();
    assert_eq!(run.claude.cannot_answer(&asked.id, "no"), Err(Error::NotWaiting));
    assert_eq!(run.claude.waiting().len(), 1);
}

fn say(lines: &str) -> Vec<Event> {
    let run = Run::new(&[]);
    std::fs::write(run.home.path().join("say.jsonl"), lines).unwrap();
    run.claude.send("say").unwrap();
    run.turn().0
}

#[test]
fn a_request_for_permission_with_another_form_is_unknown_and_not_lost() {
    for request in [
        r#"{"subtype":"can_use_tool","input":{}}"#,
        r#"{"subtype":"can_use_tool","tool_name":"Write"}"#,
        r#"{"subtype":"can_use_tool","tool_name":"Write","input":"a text"}"#,
    ] {
        let line = format!(r#"{{"type":"control_request","request_id":"x","request":{request}}}"#);
        let events = say(&format!("{line}\n"));
        assert!(events.iter().any(|e| matches!(e, Event::Unknown(u) if u.request.is_some()
            && u.kind == "control_request/can_use_tool")));
        assert!(!events.iter().any(|e| matches!(e, Event::Permission(_))));
    }
    let events = say("{\"type\":\"control_request\",\"request\":{\"subtype\":\"can_use_tool\"}}\n");
    assert!(events.iter().any(|e| matches!(e, Event::Unknown(u) if u.request.is_none())));
}

#[test]
fn every_known_notice_is_known() {
    let mut lines = String::new();
    for name in desk_claude::KNOWN_NOTICES {
        let line = match name.split_once('/') {
            Some(("stream_event", kind)) => {
                json!({ "type": "stream_event", "event": { "type": kind } })
            }
            Some((kind, subtype)) => json!({ "type": kind, "subtype": subtype }),
            None => json!({ "type": name }),
        };
        lines += &format!("{line}\n");
    }
    let events = say(&lines);
    let seen: Vec<_> = events
        .iter()
        .filter_map(|e| if let Event::Notice(n) = e { Some(&*n.kind) } else { None })
        .collect();
    assert_eq!(seen, desk_claude::KNOWN_NOTICES);
}

#[test]
fn the_steps_of_the_stream_are_told_apart() {
    let step = |event: Value| format!("{}\n", json!({ "type": "stream_event", "event": event }));
    let delta = |delta: Value| step(json!({ "type": "content_block_delta", "delta": delta }));
    let events = say(&[
        delta(json!({ "type": "text_delta", "text": "a" })),
        delta(json!({ "type": "thinking_delta", "thinking": "b" })),
        // Without its text it is no part of a text, and it is not lost.
        delta(json!({ "type": "text_delta" })),
        step(json!({ "type": "message_stop" })),
        step(json!({ "type": "of_a_later_version" })),
    ]
    .concat());
    let seen: Vec<_> = events
        .iter()
        .filter_map(|e| match e {
            Event::TextPart(p) => Some(format!("text {}", p.text)),
            Event::StreamPart(p) => Some(p.kind.clone()),
            Event::Unknown(u) => Some(format!("unknown {}", u.kind)),
            _ => None,
        })
        .collect();
    let expected = [
        "text a",
        "content_block_delta/thinking_delta",
        "content_block_delta/text_delta",
        "message_stop",
        "unknown stream_event/of_a_later_version",
    ];
    assert_eq!(seen, expected);
}

#[test]
fn an_end_that_does_not_say_if_it_is_good_goes_by_its_name() {
    for (kind, is_error) in [("success", false), ("error_max_turns", true)] {
        let events = say(&format!("{}\n", json!({ "type": "result", "subtype": kind })));
        let Some(Event::TurnEnded(end)) = events.last() else { unreachable!() };
        assert_eq!((&*end.kind, end.is_error), (kind, is_error));
    }
}

// Nothing of a conversation in a log.

const SECRET: &str = "тайна-7391";

/// A conversation with everything that can hold a word. Run by the test below in a process of its
/// own, so that all that is written can be read.
#[test]
#[ignore = "started by nothing_of_a_conversation_is_written_anywhere"]
fn a_talk_with_a_secret() {
    let run = Run::new(&[]);
    let mut shown = String::new();
    let look = |events: &[Event], shown: &mut String| *shown += &format!("{events:?}\n");
    run.claude.send(SECRET).unwrap();
    look(&run.turn().0, &mut shown);
    std::fs::write(
        run.home.path().join("say.jsonl"),
        format!(
            "{SECRET}\n{}\n{}\n{}\n{}\n",
            json!({ "type": SECRET }),
            json!({ "type": "system", "subtype": SECRET }),
            json!({ "type": "stream_event", "event": { "type": "content_block_delta",
                "delta": { "type": "thinking_delta", "thinking": SECRET } } }),
            json!({ "type": "stream_event", "event": { "type": SECRET } }),
        ),
    )
    .unwrap();
    run.claude.send("say").unwrap();
    look(&run.turn().0, &mut shown);
    for text in ["tool", "strange", "retry", "fail"] {
        run.claude.send(text).unwrap();
        look(&run.turn().0, &mut shown);
    }
    run.claude.send("allow").unwrap();
    let asked = run.permission();
    let refuse = Decision::Refuse(SECRET.into());
    let changed = Decision::AllowWith(json!({ "answers": { SECRET: SECRET } }));
    shown += &format!("{asked:?} {refuse:?} {changed:?} {:?}", run.claude.unknown());
    run.claude.answer(&asked.id, &refuse).unwrap();
    look(&run.turn().0, &mut shown);
    run.claude.close(PATIENCE);
    look(&[run.next()], &mut shown);
    for error in [run.claude.send(SECRET), run.claude.answer(&asked.id, &refuse)] {
        shown += &format!("{error:?} {}", error.unwrap_err());
    }
    let home = run.home.path().to_str().unwrap();
    for word in [SECRET, home, "example.org", "I should look", "something new", "wrong"] {
        assert!(!shown.contains(word), "a word of the conversation is shown");
    }
}

/// Every file below this folder whose name or content holds the word.
fn holds(folder: &Path, word: &str, found: &mut Vec<String>) {
    for file in std::fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            holds(&path, word, found);
        }
        let inside = std::fs::read(&path).unwrap_or_default();
        if name.contains(word) || String::from_utf8_lossy(&inside).contains(word) {
            found.push(name);
        }
    }
}

#[test]
fn nothing_of_a_conversation_is_written_anywhere() {
    let place = a_folder();
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.args(["--exact", "a_talk_with_a_secret", "--ignored", "--nocapture"]);
    // Whatever is written into the folder of the moment or among the temporary files is seen.
    command.current_dir(place.path()).env("TEMP", place.path()).env("TMP", place.path());
    let output = command.output().unwrap();
    let written = String::from_utf8_lossy(&[output.stdout, output.stderr].concat()).into_owned();
    assert!(output.status.success(), "{written}");
    assert!(written.contains("1 passed"), "{written}");
    assert!(!written.contains(SECRET), "a text of a message was written out");
    let mut found = vec![];
    holds(place.path(), SECRET, &mut found);
    assert!(found.is_empty(), "a text of a message is in {found:?}");
}
