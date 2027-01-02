//! The library against the stand-in: a real process, real pipes, no Codex and no model.

mod common;

use common::{
    PATIENCE, Run, a_folder, a_start, error_of, is_gone_soon, is_running, me, opened, rules,
};
use desk_codex::{
    Account, Approvals, Asked, Cause, Codex, ConversationState, Decision, ENDED_BY_DESK, Error,
    Event, Found, Kind, Limit, Message, Named, Origin, PAST_PAGE, Piece, Review, Reviewer, Sandbox,
    Settings, State, Target, TurnEnd, is_known,
};
use serde_json::json;
use std::os::windows::io::{AsHandle, OwnedHandle};
use std::path::Path;
use std::time::{Duration, Instant};

fn texts(events: &[Event]) -> Vec<&str> {
    events
        .iter()
        .filter_map(|e| if let Event::Text { text, .. } = e { Some(text.as_str()) } else { None })
        .collect()
}

/// The text of the last finished answer.
fn answer(events: &[Event]) -> String {
    let text = |e: &Event| match e {
        Event::Item { finished: true, item, .. } => item["text"].as_str().map(String::from),
        _ => None,
    };
    events.iter().rev().find_map(text).expect("no finished answer")
}

/// Starts this turn and waits until its approval is there.
fn asked(run: &Run, conversation: &str, text: &str) -> desk_codex::Approval {
    run.codex.start_turn(conversation, text).unwrap();
    match run.until(|e| matches!(e, Event::Approval(_))).pop() {
        Some(Event::Approval(approval)) => approval,
        _ => unreachable!(),
    }
}

#[test]
fn the_server_gets_what_the_caller_gave_and_nothing_else() {
    // This process has many more variables, and they must stay here.
    assert!(std::env::var_os("PATH").is_some());
    let home = a_folder();
    let folder = home.path().join("проект с интервал");
    std::fs::create_dir(&folder).unwrap();
    let mut start = a_start(&["started", "две думи", r#"a "b" \"#], home.path());
    start.folder.clone_from(&folder);
    start.variables.push(("ПРОБА".into(), "ѝ № 5".into()));
    let (codex, _events) = Codex::start(&start, &me()).unwrap();
    let text = std::fs::read(home.path().join("started.json")).unwrap();
    let started: serde_json::Value = serde_json::from_slice(&text).unwrap();
    assert_eq!(started["arguments"], json!(["started", "две думи", r#"a "b" \"#, "app-server"]));
    assert_eq!(started["folder"], json!(folder));
    assert_eq!(started["process"], codex.process_id());
    let sorted = |mut all: Vec<(String, String)>| {
        all.sort();
        all
    };
    let given = start
        .variables
        .iter()
        .map(|(n, v)| (n.to_str().unwrap().to_owned(), v.to_str().unwrap().to_owned()));
    let got: Vec<(String, String)> = serde_json::from_value(started["variables"].clone()).unwrap();
    assert_eq!(sorted(got), sorted(given.collect()));
}

#[test]
fn an_answer_comes_in_parts() {
    let run = Run::new(&[]);
    let conversation = run.conversation();
    let (events, end) = run.turn(&conversation.id, "parts");
    assert_eq!(texts(&events), ["Щъркелът ", "ѝ каза: ", "„Ю“ № 5"]);
    assert_eq!(answer(&events), "Щъркелът ѝ каза: „Ю“ № 5");
    assert_eq!(end, TurnEnd::Completed);
    let working = ConversationState::Active { for_approval: false, for_answer: false };
    let id = conversation.id;
    assert_eq!(events[0], Event::Conversation { conversation: id.clone(), state: working });
    assert!(matches!(&events[1], Event::TurnStarted { turn, .. } if turn == "turn-1"));
    assert_eq!(
        run.next(),
        Event::Conversation { conversation: id, state: ConversationState::Idle }
    );
}

#[test]
fn a_command_waits_until_somebody_decides() {
    let run = Run::new(&[]);
    let conversation = run.conversation();
    let approval = asked(&run, &conversation.id, "command");
    assert_eq!(
        approval.asked,
        Asked::Command {
            kind: Kind::Run,
            command: Some("echo ѝ".into()),
            folder: Some(r"C:\проект".into())
        }
    );
    assert_eq!(approval.reason.as_deref(), Some("опит"));
    // Nobody answers for the person, however long it takes.
    assert!(run.events.recv_timeout(Duration::from_secs(2)).is_err());
    assert_eq!(run.codex.waiting(), std::slice::from_ref(&approval));
    run.codex.answer(&approval.id, Decision::Accept).unwrap();
    assert_eq!(run.codex.waiting(), []);
    let (events, _) = run.rest();
    assert_eq!(answer(&events), r#"command: {"decision":"accept"}"#);
    // The confirmation of our own answer is no news.
    assert!(!events.iter().any(|e| matches!(e, Event::RequestGone(_))));
    assert_eq!(run.codex.answer(&approval.id, Decision::Accept), Err(Error::NotWaiting));
}

#[test]
fn every_decision_reaches_codex_in_its_own_words() {
    use Decision::{Accept, Cancel, Decline};
    let run = Run::new(&[]);
    let id = run.conversation().id;
    for (text, decision, expected) in [
        ("command", Decline, r#"command: {"decision":"decline"}"#),
        ("command", Cancel, r#"command: {"decision":"cancel"}"#),
        ("change", Accept, r#"change: {"decision":"accept"}"#),
        ("change", Decline, r#"change: {"decision":"decline"}"#),
        ("change", Cancel, r#"change: {"decision":"cancel"}"#),
        (
            "permissions",
            Accept,
            r#"permissions: {"permissions":{"network":{"enabled":true}},"scope":"turn"}"#,
        ),
        ("permissions", Decline, r#"permissions: {"permissions":{},"scope":"turn"}"#),
        ("permissions", Cancel, r#"permissions: {"permissions":{},"scope":"turn"}"#),
    ] {
        let approval = asked(&run, &id, text);
        run.codex.answer(&approval.id, decision).unwrap();
        assert_eq!(answer(&run.rest().0), expected);
    }
}

#[test]
fn a_question_waits_and_gets_the_answers_of_a_person() {
    let run = Run::new(&["play=ask-question"]);
    let id = run.conversation().id;
    run.codex.start_turn(&id, "anything").unwrap();
    let events = run.until(|e| matches!(e, Event::Question(_)));
    let Some(Event::Question(question)) = events.last() else { unreachable!() };
    assert!(question.blocking);
    let [colour, name] = &question.parts[..] else { panic!("{question:?}") };
    assert_eq!((colour.id.as_str(), colour.other, colour.secret), ("colour", true, false));
    assert_eq!(colour.choices[1].label, "Син");
    assert_eq!((name.text.as_str(), name.other), ("Как да се казва новият файл?", false));
    assert_eq!(name.choices, []);
    assert!(run.events.recv_timeout(Duration::from_secs(1)).is_err());
    // It is no approval and cannot be answered like one.
    assert_eq!(run.codex.waiting(), []);
    assert_eq!(run.codex.answer(&question.id, Decision::Accept), Err(Error::NotWaiting));
    let answers = [("colour".into(), vec!["Син".into()]), ("name".into(), vec!["ѝ № 5".into()])];
    run.codex.reply(&question.id, &answers.into()).unwrap();
    let (events, _) = run.rest();
    assert_eq!(answer(&events), "Записах: Син, ѝ № 5.");
    assert_eq!(run.codex.reply(&question.id, &[].into()), Err(Error::NotWaiting));
}

/// The answers that the client gave to the requests of the server.
fn answers(run: &Run) -> Vec<serde_json::Value> {
    // So that the last one is written before the record is read.
    run.codex.account().unwrap();
    let record = std::fs::read_to_string(run.home.path().join("record.jsonl")).unwrap();
    let said = record.lines().filter_map(|line| line.strip_prefix("client "));
    let said = said.map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap());
    said.filter_map(|one| one.get("result").cloned()).collect()
}

/// The form of 0.180.0, from its published source: the library starts no server of the user.
#[test]
fn a_tool_of_a_server_waits_for_the_word_of_a_person() {
    let run = Run::new(&["record"]);
    let id = run.conversation().id;
    for (decision, sent, end) in [
        (Decision::Accept, json!({ "action": "accept", "content": {} }), TurnEnd::Completed),
        (Decision::Decline, json!({ "action": "decline" }), TurnEnd::Completed),
        (Decision::Cancel, json!({ "action": "cancel" }), TurnEnd::Interrupted),
    ] {
        let approval = asked(&run, &id, "ask-tool");
        let Asked::Tool { server, tool, message, title, about, arguments } = &approval.asked else {
            panic!("{approval:?}")
        };
        assert_eq!((&**server, &**tool), ("склад", "order"));
        assert_eq!(message, "Allow the склад MCP server to run tool \"order\"?");
        assert_eq!(title.as_deref(), Some("Поръчка"));
        assert_eq!(about.as_deref(), Some("Поръчва стока от склада."));
        assert_eq!(arguments["брой"], 3);
        assert!(approval.can_accept() && approval.request["_meta"]["persist"].is_array());
        assert!(run.events.recv_timeout(Duration::from_millis(500)).is_err());
        assert_eq!(run.codex.waiting(), std::slice::from_ref(&approval));
        run.codex.answer(&approval.id, decision).unwrap();
        assert_eq!(run.rest().1, end);
        // Nothing of it holds for the next one: it is asked again.
        assert_eq!(answers(&run).last(), Some(&sent));
    }
}

#[test]
fn a_question_that_a_server_dresses_as_a_tool_keeps_its_own_words() {
    let run = Run::new(&["record"]);
    let id = run.conversation().id;
    let approval = asked(&run, &id, "ask-other");
    let Asked::Tool { server, tool, message, .. } = &approval.asked else { panic!("{approval:?}") };
    assert_eq!((&**server, &**tool, &**message), ("календар", "look", "Да изтрия ли всичко?"));
    run.codex.answer(&approval.id, Decision::Decline).unwrap();
    assert_eq!(run.rest().1, TurnEnd::Completed);
}

#[test]
fn a_question_of_a_server_gets_a_yes_only_when_it_asks_for_nothing_more() {
    let run = Run::new(&["record"]);
    let id = run.conversation().id;
    for (play, can, words) in [
        ("ask-sure", true, "Да изтрия ли срещата?"),
        ("ask-form", false, "Кой ден?"),
        // It has the signs of a tool, and wants something written.
        ("ask-dressed", false, "Коя е паролата?"),
        ("ask-page", false, "Влез в календара си."),
    ] {
        let approval = asked(&run, &id, play);
        let Asked::OfServer { server, message, page } = &approval.asked else {
            panic!("{approval:?}")
        };
        assert_eq!((&**server, &**message, approval.can_accept()), ("календар", words, can));
        assert_eq!(page.as_deref(), (play == "ask-page").then_some("https://example.com/login"));
        if !can {
            let no = run.codex.answer(&approval.id, Decision::Accept);
            assert_eq!(no, Err(Error::CannotAccept), "{play}");
            // It still waits.
            assert_eq!(run.codex.waiting().len(), 1);
        }
        run.codex.answer(&approval.id, Decision::Decline).unwrap();
        assert_eq!(run.rest().1, TurnEnd::Completed);
        assert_eq!(answers(&run).last(), Some(&json!({ "action": "decline" })));
    }
}

#[test]
fn a_request_that_nobody_can_answer_is_kept_until_the_turn_is_stopped() {
    let run = Run::new(&["play=ask-strange"]);
    let id = run.conversation().id;
    let turn = run.codex.start_turn(&id, "anything").unwrap();
    let mut events = run.until(|e| matches!(e, Event::Unknown(_)));
    let Some(Event::Unknown(unknown)) = events.pop() else { unreachable!() };
    assert_eq!(unknown.method, "mcpServer/elicitation/request");
    let request = unknown.request.expect("Codex waits for it");
    assert!(run.events.recv_timeout(Duration::from_secs(1)).is_err());
    run.codex.interrupt(&id, &turn).unwrap();
    let (events, end) = run.rest();
    assert!(events.contains(&Event::RequestGone(request)));
    assert_eq!(end, TurnEnd::Interrupted);
}

#[test]
fn an_approval_that_codex_withdraws_waits_no_more() {
    let run = Run::new(&[]);
    let approval = asked(&run, &run.conversation().id, "withdrawn");
    let (events, _) = run.rest();
    assert!(events.contains(&Event::RequestGone(approval.id.clone())));
    assert_eq!(run.codex.waiting(), []);
    assert_eq!(run.codex.answer(&approval.id, Decision::Accept), Err(Error::NotWaiting));
}

#[test]
fn a_turn_is_interrupted_in_the_middle() {
    let run = Run::new(&[]);
    let id = run.conversation().id;
    let turn = run.codex.start_turn(&id, "wait").unwrap();
    run.until(|e| matches!(e, Event::Text { .. }));
    run.codex.interrupt(&id, &turn).unwrap();
    assert_eq!(run.rest().1, TurnEnd::Interrupted);
    // The conversation goes on.
    assert_eq!(run.turn(&id, "hello").1, TurnEnd::Completed);
}

#[test]
fn an_interruption_clears_the_approval_that_waits() {
    let run = Run::new(&[]);
    let id = run.conversation().id;
    let approval = asked(&run, &id, "command");
    run.codex.interrupt(&id, &approval.turn).unwrap();
    let (events, end) = run.rest();
    assert_eq!(end, TurnEnd::Interrupted);
    assert!(events.contains(&Event::RequestGone(approval.id)));
    assert_eq!(run.codex.waiting(), []);
}

#[test]
fn a_conversation_is_returned_to_after_a_restart() {
    let run = Run::new(&[]);
    let id = run.conversation().id;
    run.turn(&id, "parts");
    run.codex.close(PATIENCE);
    assert_eq!(run.codex.state(), State::Ended(0));
    let run = Run::in_home(&[], run.home);
    let open = run.codex.resume(&id, &rules(run.home.path())).unwrap();
    assert_eq!((open.id.as_str(), open.history.len()), (id.as_str(), 1));
    assert_eq!(open.history[0]["items"][0]["text"], "Щъркелът ѝ каза: „Ю“ № 5");
    assert_eq!(run.turn(&id, "hello").1, TurnEnd::Completed);
    let error = run.codex.resume("another", &rules(run.home.path())).unwrap_err();
    assert!(matches!(error, Error::Refused { call: "thread/resume", code: -32600, .. }));
}

#[test]
fn the_account_is_read() {
    let run = Run::new(&[]);
    assert_eq!(run.codex.account(), Ok(Account::None { needed: true }));
    let work = Account::Chatgpt {
        email: Some("a@example.com".into()),
        plan: "business".into(),
        workspace: Some("Работа".into()),
    };
    let bare = Account::Chatgpt { email: None, plan: "plus".into(), workspace: None };
    for (account, expected) in [
        (
            json!({ "type": "chatgpt", "email": "a@example.com", "planType": "business", "workspaceName": "Работа" }),
            work,
        ),
        (json!({ "type": "chatgpt", "email": null, "planType": "plus" }), bare),
        (json!({ "type": "apiKey" }), Account::ApiKey),
        (json!({ "type": "gcp" }), Account::Other("gcp".into())),
    ] {
        let given = json!({ "account": account, "requiresOpenaiAuth": true });
        std::fs::write(run.home.path().join("account.json"), given.to_string()).unwrap();
        assert_eq!(run.codex.account(), Ok(expected));
    }
}

#[test]
fn the_reviewer_is_the_one_that_was_asked_for() {
    let run = Run::new(&[]);
    let mut rules = rules(run.home.path());
    assert_eq!(run.codex.new_conversation(&rules).unwrap().reviewer, Reviewer::Person);
    rules.reviewer = Reviewer::Codex;
    let open = run.codex.new_conversation(&rules).unwrap();
    assert_eq!(open.reviewer, Reviewer::Codex);
    let (events, _) = run.turn(&open.id, "review");
    let seen: Vec<bool> = events
        .iter()
        .filter_map(|e| match e {
            Event::SelfReview { finished, .. } => Some(*finished),
            _ => None,
        })
        .collect();
    assert_eq!(seen, [false, true]);
}

#[test]
fn another_reviewer_than_asked_is_an_error() {
    let run = Run::new(&["strict"]);
    let error = run.codex.new_conversation(&rules(run.home.path())).unwrap_err();
    let conversation = "conversation-1".into();
    assert_eq!(error, Error::OtherReviewer { conversation, asked: Reviewer::Person });
}

#[test]
fn a_sudden_end_is_told_to_everybody_who_waits() {
    let run = Run::new(&[]);
    let id = run.conversation().id;
    run.codex.start_turn(&id, "crash").unwrap();
    let mut events = run.until(|e| matches!(e, Event::Ended(_)));
    let Some(Event::Ended(end)) = events.pop() else { unreachable!() };
    assert_eq!((end.code, end.last_words.as_str()), (Some(9), "the stand-in crashes"));
    assert_eq!(texts(&events), ["нещо се "]);
    assert_eq!(run.codex.state(), State::Ended(9));
    assert_eq!(run.codex.account(), Err(Error::Ended));
    assert_eq!(run.codex.waiting(), []);
    assert!(run.events.recv().is_err(), "something came after the end");
}

#[test]
fn a_server_that_cannot_be_heard_is_ended() {
    let run = Run::new(&[]);
    run.codex.start_turn(&run.conversation().id, "hang-up").unwrap();
    let events = run.until(|e| matches!(e, Event::Ended(_)));
    let Some(Event::Ended(end)) = events.last() else { unreachable!() };
    assert_eq!(end.code, Some(ENDED_BY_DESK));
}

#[test]
fn what_is_not_understood_is_kept_and_counted() {
    let run = Run::new(&[]);
    let (events, end) = run.turn(&run.conversation().id, "strange");
    assert_eq!((end, answer(&events).as_str()), (TurnEnd::Completed, "още съм тук"));
    let kept: Vec<_> = events
        .iter()
        .filter_map(|e| if let Event::Unknown(u) = e { Some(u) } else { None })
        .collect();
    let names: Vec<_> = kept.iter().map(|u| u.method.as_str()).collect();
    let expected = [
        "not a message",
        "thread/made-up",
        "thread/made-up",
        "item/made-up/request",
        "thread/status/changed",
        "late answer",
    ];
    assert_eq!(names, expected);
    assert_eq!(kept[0].message, "this is no message {");
    assert_eq!(kept[3].message["id"], "a");
    let waits: Vec<_> = kept.iter().map(|u| u.request.is_some()).collect();
    assert_eq!(waits, [false, false, false, true, false, false]);
    let counted = run.codex.unknown();
    assert_eq!((counted["thread/made-up"], counted.values().sum::<u64>()), (2, 6));
}

#[test]
fn trouble_in_a_turn_is_told_with_the_words_of_codex() {
    let run = Run::new(&[]);
    let (events, end) = run.turn(&run.conversation().id, "fail");
    let why = "the limit is reached".to_string();
    assert_eq!(end, TurnEnd::Failed { why, cause: Cause::Other });
    let trouble = |e: &Event| matches!(e, Event::Trouble { goes_on: false, message, .. } if message == "the limit is reached");
    assert!(events.iter().any(trouble));
}

/// The first turn of these plays fails, and the next one goes well.
#[test]
fn a_failed_turn_says_what_kind_of_failure_it_is() {
    for (play, words, is) in [
        ("fail-limit", "usage limit", Cause::Limit),
        ("fail-network", "stream disconnected", Cause::Connection),
        ("refused", "log in again", Cause::Login),
    ] {
        let run = Run::new(&[]);
        let id = run.conversation().id;
        let (_, end) = run.turn(&id, play);
        let TurnEnd::Failed { why, cause } = end else { panic!("{play}: {end:?}") };
        assert!(why.contains(words) && cause == is, "{play}: {why}, {cause:?}");
        if play != "refused" {
            assert_eq!(run.turn(&id, play).1, TurnEnd::Completed, "{play}");
        }
    }
}

#[test]
fn a_turn_that_failed_because_of_the_login_is_known_from_the_others() {
    let run = Run::new(&[]);
    let id = run.conversation().id;
    let turns = ["fail", "refused", "echo"].map(|play| {
        let (events, end) = run.turn(&id, play);
        let turn = events.iter().find_map(|e| match e {
            Event::TurnStarted { turn, .. } => Some(turn.clone()),
            _ => None,
        });
        (run.codex.login_refused(&turn.unwrap()), matches!(end, TurnEnd::Failed { .. }))
    });
    assert_eq!(turns, [(false, true), (true, true), (false, false)]);
    assert!(!run.codex.login_refused("another"));
}

#[test]
fn the_answer_about_the_account_is_given_whole() {
    let run = Run::new(&[]);
    let given = json!({
        "account": { "type": "chatgpt", "email": "a@example.com", "planType": "plus", "new": [1] },
        "requiresOpenaiAuth": true, "alsoNew": "ѝ",
    });
    std::fs::write(run.home.path().join("account.json"), given.to_string()).unwrap();
    let (account, answer) = run.codex.account_with_answer().unwrap();
    assert_eq!(serde_json::from_str::<serde_json::Value>(&answer).unwrap(), given);
    assert_eq!(Ok(account), run.codex.account());
}

#[test]
fn a_slow_server_is_waited_for() {
    let run = Run::new(&["slow"]);
    let start = Instant::now();
    assert_eq!(run.codex.account(), Ok(Account::None { needed: true }));
    assert!(start.elapsed() >= Duration::from_secs(4));
}

#[test]
fn a_late_answer_is_not_lost_and_breaks_nothing() {
    let home = a_folder();
    let start = desk_codex::Start {
        // Shorter than the answer takes, and long enough for a start on a busy computer.
        patience: Duration::from_secs(3),
        ..a_start(&["slow"], home.path())
    };
    let (codex, events) = Codex::start(&start, &me()).unwrap();
    assert_eq!(codex.account(), Err(Error::NoAnswer("account/read")));
    let Event::Unknown(late) = events.recv_timeout(PATIENCE).unwrap() else { panic!() };
    assert_eq!(late.method, "late answer");
    assert_eq!(late.message["result"]["requiresOpenaiAuth"], true);
    codex.new_conversation(&rules(home.path())).unwrap();
}

#[test]
fn a_call_ends_when_the_server_is_ended_meanwhile() {
    let run = Run::new(&["mute"]);
    std::thread::scope(|s| {
        let call = s.spawn(|| run.codex.account());
        std::thread::sleep(Duration::from_millis(300));
        run.codex.end();
        assert_eq!(call.join().unwrap(), Err(Error::Ended));
    });
}

#[test]
fn another_version_gives_a_clear_answer() {
    assert_eq!(error_of(&["old"]), Error::Version(Some("0.130.0".into())));
    assert_eq!(Run::new(&[]).codex.version(), (0, 180, 0));
    assert_eq!(error_of(&["nameless"]), Error::Version(None));
}

#[test]
fn a_server_that_does_not_start_says_why() {
    let Error::DidNotStart(end) = error_of(&["broken"]) else { panic!() };
    assert_eq!(end.code, Some(3));
    assert_eq!(end.last_words, "the configuration cannot be read");
}

#[test]
fn a_bad_start_is_refused_before_anything_runs() {
    let home = a_folder();
    let good = a_start(&[], home.path());
    let missing = home.path().join("няма.exe");
    let file = home.path().join("codex.cmd");
    std::fs::write(&file, "").unwrap();
    for (program, folder, expected) in [
        ("codex.exe".into(), good.folder.clone(), Error::NotAFullPath("codex.exe".into())),
        (missing.clone(), good.folder.clone(), Error::ProgramMissing(missing)),
        (file.clone(), good.folder.clone(), Error::NotAnExe(file)),
        (
            good.program.clone(),
            home.path().join("няма"),
            Error::FolderMissing(home.path().join("няма")),
        ),
    ] {
        let start = desk_codex::Start { program, folder, ..good.clone() };
        assert_eq!(Codex::start(&start, &me()).err(), Some(expected));
    }
}

#[test]
fn a_server_holds_what_it_started_and_nothing_else() {
    let (one, two) = (Run::new(&["child"]), Run::new(&["child"]));
    let of = |run: &Run| {
        let child = std::fs::read_to_string(run.home.path().join("child")).unwrap();
        [run.codex.process_id(), child.parse().unwrap()].map(opened)
    };
    let asked = |run: &Run, all: &[OwnedHandle]| -> Vec<bool> {
        all.iter().map(|process| run.codex.holds(process.as_handle())).collect()
    };
    let (first, second) = (of(&one), of(&two));
    assert_eq!((asked(&one, &first), asked(&one, &second)), (vec![true; 2], vec![false; 2]));
    assert_eq!((asked(&two, &first), asked(&two, &second)), (vec![false; 2], vec![true; 2]));
    assert_eq!(asked(&one, &[opened(std::process::id())]), [false]);
    // A handle that is no process: Windows has no answer, and that is a no.
    let file = std::fs::File::open(std::env::current_exe().unwrap()).unwrap();
    assert!(!one.codex.holds(file.as_handle()));
}

#[test]
fn everything_ends_with_the_server() {
    let child = |run: &Run| -> u32 {
        std::fs::read_to_string(run.home.path().join("child")).unwrap().parse().unwrap()
    };
    // Dropped, ended, closed politely, and crashed by itself.
    let run = Run::new(&["child"]);
    let id = child(&run);
    assert!(is_running(id));
    drop(run.codex);
    assert!(is_gone_soon(id));

    let run = Run::new(&["child"]);
    let id = child(&run);
    run.codex.end();
    assert!(is_gone_soon(id));
    assert_eq!(run.codex.state(), State::Ended(ENDED_BY_DESK));

    let run = Run::new(&["child"]);
    let id = child(&run);
    run.codex.close(PATIENCE);
    assert_eq!(run.codex.state(), State::Ended(0));
    assert!(is_gone_soon(id));
    assert!(matches!(run.next(), Event::Ended(end) if end.code == Some(0)));

    let run = Run::new(&["child"]);
    let id = child(&run);
    run.codex.start_turn(&run.conversation().id, "crash").unwrap();
    assert!(is_gone_soon(id));
}

fn with(text: &str, model: Option<&str>, effort: Option<&str>) -> Message {
    let own = |word: Option<&str>| word.map(Into::into);
    Message { text: text.into(), model: own(model), effort: own(effort), ..Message::default() }
}

/// What the client said with this name, in order.
fn said(run: &Run, method: &str) -> Vec<serde_json::Value> {
    let record = std::fs::read_to_string(run.home.path().join("record.jsonl")).unwrap();
    record
        .lines()
        .filter_map(|line| line.strip_prefix("client "))
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .filter(|message| message["method"] == method)
        .map(|message| message["params"].clone())
        .collect()
}

#[test]
fn the_models_come_from_all_pages_in_the_order_of_codex() {
    let run = Run::new(&["record"]);
    let models = run.codex.models().unwrap();
    let names: Vec<_> = models.iter().map(|m| (m.model.as_str(), m.name.as_str())).collect();
    let expected = [
        ("stand-in", "Stand-in"),
        ("stand-in-max", "Stand-in Max"),
        ("stand-in-mini", "Stand-in Mini"),
    ];
    assert_eq!(names, expected);
    assert_eq!(models.iter().map(|m| m.is_default).collect::<Vec<_>>(), [true, false, false]);
    assert_eq!(models.iter().map(|m| m.pictures).collect::<Vec<_>>(), [true, true, false]);
    let efforts: Vec<_> = models[1].efforts.iter().map(|e| e.effort.as_str()).collect();
    assert_eq!(efforts, ["medium", "high", "xhigh"]);
    assert_eq!(models[1].efforts[0].description, "Thinks medium");
    assert_eq!(models[1].default_effort, "high");
    assert_eq!(models[0].description, "Made up, for everyday work.");
    assert_eq!(said(&run, "model/list"), [json!({}), json!({ "cursor": "2" })]);
}

/// A hidden model is not for a choice, one that lacks a name is not guessed at, and one that
/// does not say what it takes, takes pictures: so the description of Codex has it.
#[test]
fn a_model_that_cannot_be_offered_is_left_out() {
    let run = Run::new(&[]);
    let model = |name: &str| {
        json!({
            "id": name, "model": name, "displayName": name, "description": "", "hidden": false,
            "isDefault": false, "defaultReasoningEffort": "low", "supportedReasoningEfforts": [],
        })
    };
    let (good, mut hidden, mut nameless) = (model("good"), model("hidden"), model("nameless"));
    hidden["hidden"] = true.into();
    nameless["displayName"] = serde_json::Value::Null;
    let answer = json!({ "data": [hidden, nameless, good] });
    std::fs::write(run.home.path().join("answer.json"), answer.to_string()).unwrap();
    let models = run.codex.models().unwrap();
    assert_eq!(models.len(), 1);
    assert_eq!((models[0].model.as_str(), models[0].pictures), ("good", true));
}

#[test]
fn a_server_that_always_has_one_more_page_is_not_asked_for_ever() {
    let run = Run::new(&["record", "endless"]);
    assert_eq!(run.codex.models().unwrap().len(), 60);
    assert_eq!(said(&run, "model/list").len(), 20);
}

#[test]
fn a_list_that_cannot_be_given_is_an_error_and_the_conversation_goes_on() {
    let run = Run::new(&["no-models", "no-skills"]);
    let id = run.conversation().id;
    let refused = |call: &str, what: &str, error: Error| {
        let message = format!("the list of {what} cannot be read");
        assert!(
            matches!(&error, Error::Refused { call: c, message: m, .. } if *c == call && *m == message),
            "{error:?}"
        );
    };
    refused("model/list", "models", run.codex.models().unwrap_err());
    refused("skills/list", "skills", run.codex.skills(run.home.path()).unwrap_err());
    assert_eq!(run.turn(&id, "hello").1, TurnEnd::Completed);
}

#[test]
fn a_model_and_an_effort_hold_for_the_turn_and_for_those_after_it() {
    let run = Run::new(&["record"]);
    let open = run.conversation();
    assert_eq!((open.model.as_str(), open.effort.as_deref()), ("stand-in", Some("medium")));
    let id = open.id;
    assert_eq!(run.codex.settings(&id), None);
    let which = |what: &Message| {
        run.codex.start_turn_with(&id, what).unwrap();
        answer(&run.rest().0)
    };
    let max = "Отговори моделът `stand-in-max` с усилие `xhigh`.";
    assert_eq!(which(&with("which", Some("stand-in-max"), Some("xhigh"))), max);
    let now = Settings { model: "stand-in-max".into(), effort: Some("xhigh".into()) };
    assert_eq!(run.codex.settings(&id), Some(now.clone()));
    assert_eq!(which(&with("which", None, None)), max);
    // What does not go with the model is refused, begins no turn and changes nothing.
    for (model, effort) in [(Some("nobody"), Some("low")), (None, Some("low"))] {
        let error = run.codex.start_turn_with(&id, &with("which", model, effort)).unwrap_err();
        let Error::Refused { call: "turn/start", message, .. } = error else { panic!("{error:?}") };
        assert!(message.starts_with("invalid thread settings override: "), "{message}");
    }
    assert_eq!(run.codex.settings(&id), Some(now));
    assert_eq!(run.codex.settings("another"), None);
    assert_eq!(which(&with("which", None, None)), max);
    // What was not chosen is not named, so that Codex keeps its own.
    let turns = said(&run, "turn/start");
    assert_eq!(turns[0]["model"], "stand-in-max");
    assert_eq!(turns[0]["effort"], "xhigh");
    let bare = json!({ "threadId": id, "input": [{ "type": "text", "text": "which" }] });
    assert_eq!(turns[1], bare);
}

#[test]
fn pictures_and_skills_go_with_the_text_in_the_words_of_codex() {
    let run = Run::new(&["record"]);
    let id = run.conversation().id;
    let skills = run.codex.skills(run.home.path()).unwrap();
    let names: Vec<_> =
        skills.iter().map(|s| (s.name.as_str(), s.scope.as_str(), s.enabled)).collect();
    assert_eq!(
        names,
        [("otchet", "repo", true), ("snimki", "user", true), ("spryan", "user", false)]
    );
    assert_eq!(skills[1].description, "Подрежда снимки по месеци.");
    assert_eq!(said(&run, "skills/list"), [json!({ "cwds": [run.home.path()] })]);
    let picture = "data:image/png;base64,AAAA";
    let skill = (skills[0].name.clone(), skills[0].path.clone());
    let what = Message {
        text: "$otchet".into(),
        pictures: vec![picture.into()],
        skills: vec![skill.clone()],
        ..Message::default()
    };
    run.codex.start_turn_with(&id, &what).unwrap();
    run.rest();
    let only = Message { pictures: vec![picture.into()], ..Message::default() };
    run.codex.start_turn_with(&id, &only).unwrap();
    run.rest();
    let turns = said(&run, "turn/start");
    assert_eq!(
        turns[0]["input"],
        json!([
            { "type": "text", "text": "$otchet" },
            { "type": "image", "url": picture },
            { "type": "skill", "name": skill.0, "path": skill.1 },
        ])
    );
    assert_eq!(turns[1]["input"], json!([{ "type": "image", "url": picture }]));
}

/// The interface of a skill has words for people, and they come before its own.
#[test]
fn the_short_words_of_a_skill_are_taken_when_it_has_them() {
    let run = Run::new(&[]);
    let skill = json!({
        "name": "a", "description": "long words for the model", "enabled": true, "scope": "user",
        "path": "C:\\a", "interface": { "shortDescription": "short" },
    });
    let answer = json!({ "data": [{ "cwd": "C:\\", "errors": [], "skills": [skill] }] });
    std::fs::write(run.home.path().join("answer.json"), answer.to_string()).unwrap();
    assert_eq!(run.codex.skills(run.home.path()).unwrap()[0].description, "short");
}

#[test]
fn a_conversation_is_made_shorter_in_a_turn_of_its_own() {
    let run = Run::new(&["fill"]);
    let id = run.conversation().id;
    let fill = |events: &[Event]| {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Fill { used, whole, .. } => Some((*used, *whole)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(fill(&run.turn(&id, "hello").0), [(41_000, Some(200_000))]);
    run.codex.compact(&id).unwrap();
    let (events, end) = run.rest();
    assert_eq!(end, TurnEnd::Completed);
    assert_eq!(fill(&events)[0], (9_000, Some(200_000)));
    let is_it = |e: &Event| matches!(e, Event::Item { item, finished: true, .. } if item["type"] == "contextCompaction");
    assert!(events.iter().any(is_it));
}

/// As the source of Codex reads: the name is taken, and only the turn tells that it is wrong.
#[test]
fn a_model_that_codex_takes_without_having_it_fails_the_turn() {
    let run = Run::new(&["takes-any"]);
    let id = run.conversation().id;
    let what = Message { text: "a".into(), model: Some("gone".into()), ..Message::default() };
    for _ in 0..2 {
        run.codex.start_turn_with(&id, &what).unwrap();
        let (_, end) = run.rest();
        assert!(
            matches!(end, TurnEnd::Failed { why, cause: Cause::Model } if why.contains("`gone` does not exist"))
        );
    }
    let what = Message { model: Some("stand-in".into()), ..what };
    run.codex.start_turn_with(&id, &what).unwrap();
    assert_eq!(run.rest().1, TurnEnd::Completed);
}

#[test]
fn a_turn_that_went_to_another_model_says_so() {
    let run = Run::new(&["reroute"]);
    let conversation = run.conversation().id;
    let (events, _) = run.turn(&conversation, "hello");
    let (turn, model) = ("turn-1".into(), "stand-in-mini".into());
    assert!(events.contains(&Event::Rerouted { conversation, turn, model }));
}

#[test]
fn a_message_is_added_to_the_turn_that_goes_on() {
    let run = Run::new(&["record"]);
    let id = run.conversation().id;
    let turn = run.codex.start_turn(&id, "wait").unwrap();
    let what = Message {
        text: "и видеата".into(),
        pictures: vec!["data:image/png;base64,AAAA".into()],
        model: Some("stand-in-max".into()),
        ..Message::default()
    };
    run.codex.steer(&id, &turn, &what).unwrap();
    let (events, end) = run.rest();
    assert_eq!(end, TurnEnd::Completed);
    assert_eq!(answer(&events), "Видях какво добави: „и видеата“. Вземам го предвид.");
    // The model of a turn is not changed in its middle.
    let record = std::fs::read_to_string(run.home.path().join("record.jsonl")).unwrap();
    let sent = record.lines().find(|l| l.contains("turn/steer")).unwrap();
    assert!(!sent.contains("stand-in-max") && sent.contains("data:image/png"), "{sent}");
}

#[test]
fn a_message_that_comes_too_late_or_to_another_turn_is_refused() {
    let what = Message { text: "a".into(), ..Message::default() };
    let refusal = |run: &Run, id: &str, turn: &str| match run.codex.steer(id, turn, &what) {
        Err(Error::Refused { message, .. }) => message,
        other => panic!("{other:?}"),
    };
    let run = Run::new(&["late"]);
    let id = run.conversation().id;
    assert_eq!(refusal(&run, &id, "turn-1"), "no active turn to steer");
    let turn = run.codex.start_turn(&id, "wait").unwrap();
    assert_eq!(refusal(&run, &id, &turn), "no active turn to steer");
    assert_eq!(run.rest().1, TurnEnd::Completed);

    let run = Run::new(&["slow-compact"]);
    let id = run.conversation().id;
    let turn = run.codex.start_turn(&id, "wait").unwrap();
    let other = "expected active turn id `another` but found `turn-1`";
    assert_eq!(refusal(&run, &id, "another"), other);
    run.codex.interrupt(&id, &turn).unwrap();
    run.rest();
    run.codex.compact(&id).unwrap();
    run.until(|e| matches!(e, Event::TurnStarted { .. }));
    assert_eq!(refusal(&run, &id, "turn-2"), "cannot steer a compact turn");
}

const CHATGPT: &str = r#"{ "account": { "type": "chatgpt", "email": "az@example.com", "planType": "plus" }, "requiresOpenaiAuth": true }"#;

fn logged_in(modes: &[&str], account: &str) -> Run {
    let home = a_folder();
    std::fs::write(home.path().join("account.json"), account).unwrap();
    Run::in_home(modes, home)
}

#[test]
fn how_much_is_used_is_given_as_codex_says_it() {
    let run = logged_in(&["tells-limits"], CHATGPT);
    let all = run.codex.limits().unwrap();
    let [Limit { id, primary: Some(five), secondary: Some(week), .. }] = &all[..] else {
        panic!("{all:?}")
    };
    assert_eq!((&**id, five.used_percent, five.minutes), ("codex", 37, Some(300)));
    assert_eq!((week.used_percent, week.minutes), (12, Some(10_080)));
    // What comes by itself says only what is new.
    let id = run.conversation().id;
    let (events, _) = run.turn(&id, "hello");
    let told = events.iter().find_map(|e| if let Event::Limits(l) = e { Some(l) } else { None });
    let told = told.unwrap();
    assert_eq!((told.primary.unwrap().used_percent, told.secondary), (61, None));
    assert_eq!(run.codex.unknown(), [].into());

    let none = logged_in(&["no-limits"], CHATGPT).codex.limits().unwrap();
    assert_eq!(none, [Limit { id: "codex".into(), ..Limit::default() }]);
    for (modes, account, says) in [
        (
            &[][..],
            r#"{ "account": { "type": "apiKey" }, "requiresOpenaiAuth": true }"#,
            "chatgpt authentication required",
        ),
        (&["no-usage"], CHATGPT, "the network is down"),
    ] {
        let why = logged_in(modes, account).codex.limits().unwrap_err();
        assert!(
            matches!(&why, Error::Refused { message, .. } if message.contains(says)),
            "{why:?}"
        );
    }

    // An answer in another form is no answer, and not an account without limits.
    let run = logged_in(&[], CHATGPT);
    for strange in ["{}", r#"{ "rateLimits": { "primary": { "usedPercent": "много" } } }"#] {
        std::fs::write(run.home.path().join("limits.json"), strange).unwrap();
        let why = run.codex.limits().unwrap_err();
        assert!(matches!(why, Error::Form("account/rateLimits/read")), "{why:?}");
    }
}

#[test]
fn files_are_found_by_letters_of_their_path() {
    let run = Run::new(&[]);
    let folder = run.home.path().join("проект");
    std::fs::create_dir_all(folder.join("бележки")).unwrap();
    for name in ["План за снимките.md", "бележки/план.txt", "друго.txt"]
    {
        std::fs::write(folder.join(name), "").unwrap();
    }
    let find = |letters: &str| run.codex.find_files(&folder, letters).unwrap();
    let paths = |all: Vec<Found>| -> Vec<String> {
        all.into_iter().map(|f| f.path.to_str().unwrap().into()).collect()
    };
    assert_eq!(paths(find("план")), ["бележки\\план.txt", "План за снимките.md"]);
    let folder_too = find("бележ");
    assert_eq!((&*folder_too[0].name, folder_too[0].is_folder), ("бележки", true));
    assert!(find("няма такъв").is_empty() && find("").is_empty());
    let why = run.codex.find_files(Path::new("проект"), "а").unwrap_err();
    assert!(matches!(why, Error::NotAFullPath(_)));
    let refused = Run::new(&["no-search"]);
    refused.codex.find_files(&folder, "а").unwrap_err();
}

/// The parts of a formatted answer make the whole of it, letter by letter.
#[test]
fn a_formatted_answer_in_small_parts_is_the_same_text() {
    let run = Run::new(&[]);
    let id = run.conversation().id;
    let (events, _) = run.turn(&id, "small");
    assert!(texts(&events).len() > 100);
    let whole = texts(&events).concat();
    assert_eq!(whole, answer(&events));
    assert_eq!(whole, answer(&run.turn(&id, "formats").0));
    assert!(whole.ends_with("\n\nОтговори моделът `stand-in` с усилие `medium`."), "{whole}");
}

#[test]
fn a_review_ends_under_its_own_number_and_says_what_it_found() {
    let run = Run::new(&["review=five", "record"]);
    let id = run.conversation().id;
    let turn = run.codex.review(&id, &Target::Uncommitted).unwrap();
    let (events, end) = run.rest();
    assert_eq!(end, TurnEnd::Completed);
    // The one inside begins, and the review ends.
    let begun = events.iter().find_map(|e| match e {
        Event::TurnStarted { turn, .. } => Some(turn.clone()),
        _ => None,
    });
    assert_ne!(begun.unwrap(), turn);
    assert!(events.iter().any(|e| matches!(e, Event::TurnEnded { turn: t, .. } if *t == turn)));
    let text = events.iter().find_map(|e| match e {
        Event::Item { item, finished: true, .. } if item["type"] == "exitedReviewMode" => {
            item["review"].as_str().map(String::from)
        }
        _ => None,
    });
    let Review::Found { words, parts } = Review::read(&text.unwrap()) else { panic!() };
    assert!(words.starts_with("Скриптът спира"));
    let graves: Vec<_> = parts
        .iter()
        .map(|p| if let Piece::Finding(f) = p { f.grave } else { panic!("{p:?}") })
        .collect();
    assert_eq!(graves, [Some(0), Some(1), Some(2), Some(3), None]);
    let asked =
        json!({ "threadId": id, "target": { "type": "uncommittedChanges" }, "delivery": "inline" });
    assert_eq!(said(&run, "review/start"), [asked]);
}

#[test]
fn a_review_takes_no_message_and_can_be_stopped_by_both_of_its_numbers() {
    for inside in [false, true] {
        let run = Run::new(&["review=slow"]);
        let id = run.conversation().id;
        let turn = run.codex.review(&id, &Target::Branch("main".into())).unwrap();
        run.until(|e| matches!(e, Event::TurnStarted { .. }));
        let what = Message { text: "a".into(), ..Message::default() };
        let Err(Error::Refused { message, .. }) = run.codex.steer(&id, &turn, &what) else {
            panic!()
        };
        assert_eq!(message, "cannot steer a review turn");
        let number = if inside { format!("inside-{turn}") } else { turn };
        run.codex.interrupt(&id, &number).unwrap();
        assert_eq!(run.rest().1, TurnEnd::Interrupted);
    }
}

#[test]
fn what_cannot_be_asked_for_is_not_sent() {
    let run = Run::new(&["record"]);
    let id = run.conversation().id;
    run.codex.review(&id, &Target::Other("current changes".into())).unwrap_err();
    assert_eq!(said(&run, "review/start").len(), 0);
    let commit = |title| Target::Commit { sha: "a1b2c3d4e5".into(), title };
    for what in [commit(Some("Подреди".into())), commit(None), Target::Branch("проба".into())]
    {
        run.codex.review(&id, &what).unwrap();
        run.until(|e| matches!(e, Event::TurnEnded { .. }));
    }
    let targets: Vec<_> =
        said(&run, "review/start").iter().map(|params| params["target"].clone()).collect();
    assert_eq!(
        targets,
        [
            json!({ "type": "commit", "sha": "a1b2c3d4e5", "title": "Подреди" }),
            json!({ "type": "commit", "sha": "a1b2c3d4e5", "title": null }),
            json!({ "type": "baseBranch", "branch": "проба" }),
        ]
    );
    let run = Run::new(&["review=refuse"]);
    let id = run.conversation().id;
    let error = run.codex.review(&id, &Target::Uncommitted).unwrap_err();
    assert!(matches!(error, Error::Refused { call: "review/start", .. }), "{error:?}");
}

#[test]
fn codex_says_whether_it_has_a_sandbox() {
    assert_eq!(Run::new(&[]).codex.has_sandbox(), Ok(true));
    assert_eq!(Run::new(&["no-sandbox"]).codex.has_sandbox(), Ok(false));
}

#[test]
fn codex_says_what_its_settings_name() {
    let run = Run::new(&["-c", "projects={ 'c:\\shop' = { trust_level = 'trusted' } }"]);
    let named = |text: &str| {
        std::fs::write(run.home.path().join("config.toml"), text).unwrap();
        run.codex.named(run.home.path()).unwrap()
    };
    // The word of this start is not one of the account.
    assert_eq!(named(""), Named::default());
    assert!(named("sandbox_mode = \"read-only\"\n").sandbox);
    let account = "[projects.'C:\\Shop']\ntrust_level = \"untrusted\"\n[projects.'c:\\a']\ntrust_level = \"trusted\"\n";
    let projects = [(r"C:\Shop".into(), Some(false)), (r"c:\a".into(), Some(true))].into();
    assert_eq!(named(account), Named { sandbox: false, projects });
}

/// Conversations as `conversations.json` of the stand-in has them, each with one turn.
fn held(run: &Run, all: &[serde_json::Value]) {
    let turn = json!([{ "id": "t", "status": "completed", "items": [
        { "type": "agentMessage", "id": "a", "text": "отговор" }
    ] }]);
    for one in all {
        let file = run.home.path().join(format!("{}.json", one["id"].as_str().unwrap()));
        std::fs::write(file, turn.to_string()).unwrap();
    }
    let list = serde_json::Value::from(all.to_vec()).to_string();
    std::fs::write(run.home.path().join("conversations.json"), list).unwrap();
}

fn ids(page: &desk_codex::PastPage) -> Vec<&str> {
    page.all.iter().map(|one| one.id.as_str()).collect()
}

#[test]
fn the_earlier_conversations_of_a_folder_come_newest_first() {
    let run = Run::new(&["record"]);
    let (here, below) = (run.home.path(), run.home.path().join("вътре"));
    held(
        &run,
        &[
            json!({ "id": "old", "cwd": here, "recencyAt": 10, "preview": "Първо\nи второ", "source": "cli" }),
            json!({ "id": "new", "cwd": here, "recencyAt": 30, "name": "Име", "preview": "Ред", "model": "stand-in-max" }),
            json!({ "id": "below", "cwd": below, "recencyAt": 40, "preview": "под нея" }),
            json!({ "id": "copy", "cwd": here, "updatedAt": 20, "preview": "", "forkedFromId": "new" }),
            json!({ "id": "helper", "cwd": here, "recencyAt": 50, "preview": "x", "source": { "subAgent": "review" } }),
        ],
    );
    let page = run.codex.past(&[here], None).unwrap();
    assert_eq!(
        (ids(&page), page.next.as_ref(), page.unread),
        (vec!["new", "copy", "old"], None, 0)
    );
    let [new, copy, old] = &page.all[..] else { unreachable!() };
    assert_eq!((new.name.as_deref(), new.model.as_deref()), (Some("Име"), Some("stand-in-max")));
    assert_eq!((copy.copy, copy.at, copy.name.as_ref(), new.copy), (true, 20, None, false));
    assert_eq!((&old.origin, &new.origin), (&Origin::Terminal, &Origin::Program));
    assert_eq!((old.first_words.as_str(), old.folder.as_path()), ("Първо\nи второ", here));
    // Several names of the same folder are asked for in one go.
    assert_eq!(ids(&run.codex.past(&[here, &below], None).unwrap()).len(), 4);
    assert_eq!(said(&run, "thread/list")[0]["sortKey"], "recency_at");
}

/// Without a folder Codex would give the conversations of every project.
#[test]
fn a_list_is_never_asked_for_without_a_folder() {
    let run = Run::new(&["record"]);
    for folders in [&[][..], &[Path::new("вътре")], &[run.home.path(), Path::new("")]] {
        assert!(matches!(run.codex.past(folders, None), Err(Error::NotAFullPath(_))));
    }
    run.codex.account().unwrap();
    assert_eq!(said(&run, "thread/list").len(), 0);
}

#[test]
fn many_conversations_come_in_parts() {
    let run = Run::new(&["record"]);
    let one = |n: usize| json!({ "id": format!("c{n}"), "cwd": run.home.path(), "recencyAt": 1_000 - n, "preview": "x" });
    let count = 2 * PAST_PAGE + 1;
    held(&run, &(0..count).map(one).collect::<Vec<_>>());
    let (mut all, mut after) = (vec![], None);
    loop {
        let page = run.codex.past(&[run.home.path()], after.as_deref()).unwrap();
        assert!(page.all.len() <= PAST_PAGE);
        all.extend(page.all.into_iter().map(|p| p.id));
        after = page.next;
        if after.is_none() {
            break;
        }
    }
    assert_eq!(all, (0..count).map(|n| format!("c{n}")).collect::<Vec<_>>());
    assert_eq!(said(&run, "thread/list").len(), 3);
}

#[test]
fn an_earlier_conversation_is_read_and_not_opened() {
    let run = Run::new(&["record"]);
    let model = json!("stand-in-max");
    held(
        &run,
        &[
            json!({ "id": "one", "cwd": run.home.path(), "recencyAt": 7, "preview": "Ред", "model": model, "reasoningEffort": "high" }),
        ],
    );
    let talk = run.codex.read_past("one").unwrap();
    assert_eq!((talk.of.id.as_str(), talk.of.at, talk.effort.as_deref()), ("one", 7, Some("high")));
    assert_eq!(talk.history[0]["items"][0]["text"], "отговор");
    let gone = run.codex.read_past("another").unwrap_err();
    assert!(
        matches!(&gone, Error::Refused { call: "thread/read", message, .. } if message.contains("not loaded")),
        "{gone:?}"
    );
    assert_eq!(said(&run, "thread/resume").len() + said(&run, "thread/start").len(), 0);
}

#[test]
fn a_codex_without_the_list_says_so_and_the_conversation_goes_on() {
    for mode in ["no-list", "list-fails"] {
        let run = Run::new(&[mode]);
        let id = run.conversation().id;
        let error = run.codex.past(&[run.home.path()], None).unwrap_err();
        assert!(matches!(error, Error::Refused { call: "thread/list", .. }), "{error:?}");
        assert_eq!(run.turn(&id, "hello").1, TurnEnd::Completed);
    }
}

#[test]
fn what_is_not_understood_in_a_list_is_counted() {
    let run = Run::new(&[]);
    let good = json!({ "id": "a", "cwd": "C:\\x", "preview": "", "updatedAt": 1, "source": "cli" });
    let mut bad = good.clone();
    bad["cwd"] = 5.into();
    for (answer, seen) in [
        (json!({ "data": [good, bad], "nextCursor": "z" }), Some((1, 1))),
        (json!({ "data": [] }), Some((0, 0))),
        (json!({ "threads": [] }), None),
    ] {
        std::fs::write(run.home.path().join("answer.json"), answer.to_string()).unwrap();
        let page = run.codex.past(&[run.home.path()], None);
        assert_eq!(page.ok().map(|p| (p.all.len(), p.unread)), seen, "{answer}");
    }
}

#[test]
fn a_conversation_that_never_asks_does_it_at_once() {
    let run = Run::new(&["record"]);
    let mut rules = rules(run.home.path());
    rules.approvals = Some(Approvals::Never);
    rules.sandbox = Some(Sandbox::FullAccess);
    let open = run.codex.new_conversation(&rules).unwrap();
    assert_eq!(
        (&open.approvals, &open.sandbox["type"]),
        (&json!("never"), &json!("dangerFullAccess"))
    );
    let (events, end) = run.turn(&open.id, "ask-command");
    assert_eq!(end, TurnEnd::Completed);
    assert!(!events.iter().any(|e| matches!(e, Event::Approval(_))));
    let asked = &said(&run, "thread/start")[0];
    assert_eq!(
        (&asked["approvalPolicy"], &asked["sandbox"]),
        (&json!("never"), &json!("danger-full-access"))
    );
}

#[test]
fn new_rules_of_a_conversation_are_told_whole() {
    let run = Run::new(&["play=say"]);
    let id = run.conversation().id;
    let settings = json!({ "approvalsReviewer": "user", "approvalPolicy": "never", "sandboxPolicy": { "type": "dangerFullAccess" } });
    let line = json!({ "method": "thread/settings/updated", "params": { "threadId": id, "threadSettings": settings } });
    std::fs::write(run.home.path().join("say.jsonl"), line.to_string()).unwrap();
    let (events, _) = run.turn(&id, "anything");
    let new = Event::Rules {
        conversation: id,
        reviewer: Some(Reviewer::Person),
        approvals: json!("never"),
        sandbox: json!({ "type": "dangerFullAccess" }),
    };
    assert!(events.contains(&new), "{events:?}");
}

#[test]
fn new_rules_with_a_reviewer_that_is_not_known_are_told_too() {
    let run = Run::new(&["play=say"]);
    let id = run.conversation().id;
    let settings = json!({ "approvalsReviewer": "somebody", "approvalPolicy": "never", "sandboxPolicy": { "type": "dangerFullAccess" } });
    let line = json!({ "method": "thread/settings/updated", "params": { "threadId": id, "threadSettings": settings } });
    std::fs::write(run.home.path().join("say.jsonl"), line.to_string()).unwrap();
    let (events, _) = run.turn(&id, "anything");
    let of = |e: &Event| matches!(e, Event::Rules { reviewer: None, approvals, .. } if approvals == "never");
    assert!(events.iter().any(of), "{events:?}");
}

const DESCRIBED: &str =
    concat!("describes=", env!("CARGO_MANIFEST_DIR"), "/tests/common/described-0.180.json");

/// What the stand-in with these modes says of itself, held to the library. The folder is gone afterwards.
fn known(modes: &[&str], patience: Duration) -> bool {
    let home = a_folder();
    let mut start = a_start(modes, home.path());
    start.variables.push(("SOME_KEY".into(), "made up".into()));
    let place = home.path().join("new/description");
    let answer =
        is_known(&start.program, &start.first_arguments, &start.variables, &place, patience);
    assert!(!place.exists(), "the folder is left behind");
    answer
}

#[test]
fn a_description_with_all_that_is_used_is_known_and_any_change_in_it_is_not() {
    assert!(known(&[DESCRIBED], PATIENCE));
    for word in [
        "auto_review",
        "approvalsReviewer",
        "on-request",
        "readOnly",
        "sandbox",
        "expectedTurnId",
        "item/commandExecution/requestApproval",
        "thread/settings/updated",
        "sandboxPolicy",
        "decision",
        "cancel",
        "turn",
        "commandExecution",
    ] {
        assert!(!known(&[DESCRIBED, &format!("changed={word}")], PATIENCE), "{word}");
    }
}

#[test]
fn without_a_description_in_time_and_of_a_sane_size_nothing_is_known() {
    assert!(!known(&[], PATIENCE));
    assert!(!known(&[DESCRIBED, "describes-much"], PATIENCE));
    let begun = Instant::now();
    assert!(!known(&[DESCRIBED, "describes-late"], Duration::from_secs(1)));
    assert!(begun.elapsed() < Duration::from_secs(20), "{:?}", begun.elapsed());
}

#[test]
fn whoever_writes_the_description_gets_no_key() {
    let place = a_folder();
    let file = place.path().join("names");
    assert!(known(&[DESCRIBED, &format!("tells={}", file.display())], PATIENCE));
    // Whoever started this test can have written the name of Windows in other letters.
    let names = std::fs::read_to_string(file).unwrap().to_uppercase();
    assert!(names.contains("CODEX_HOME") && names.contains("SYSTEMROOT"), "{names}");
    assert!(!names.contains("SOME_KEY"), "{names}");
}

#[test]
fn a_newer_codex_starts_only_when_it_is_let_in_and_an_older_one_never() {
    let other = |found: &str| Some(Error::Version(Some(found.into())));
    assert_eq!(Some(error_of(&["new"])), other("0.181.0"));
    let home = a_folder();
    let start = |mode| Codex::start_as(&a_start(&[mode], home.path()), &me(), true);
    let (codex, _events) = start("new").unwrap();
    assert_eq!((codex.version(), codex.is_tried()), ((0, 181, 0), false));
    assert_eq!(start("old").err(), other("0.130.0"));
    assert_eq!(start("nameless").err(), Some(Error::Version(None)));
    assert!(start("slow-start").unwrap().0.is_tried());
}
