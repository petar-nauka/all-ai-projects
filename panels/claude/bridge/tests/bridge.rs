//! The bridge without a window: the stand-in of Claude Code runs for real, and the panel is played
//! by a copy that knows only what the bridge has sent it. **Nothing here is the real Claude Code.**
//! No test looks at a state after a wait of fixed length: each waits for what it expects.

mod common;

use common::*;
use desk_claude_talk::{
    Entry, Inside, LastTurn, Line, Opening, Own, Problem, Rests, Sent, Server, Told, Turn, Waits,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

// ---- The rows of the table, and the turn ----

#[test]
fn an_answer_comes_in_parts_and_is_one_answer() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    assert_eq!(answers(&panel), said(&["You wrote: здравей"]));
    panel.see(|s| {
        let Entry::Person { text, sent, .. } = &s.entries[0] else { panic!() };
        assert_eq!((&**text, sent), ("здравей", &Sent::Yes));
        let [_, Entry::Answer { by, .. }, Entry::Worked { .. }] = &s.entries[..] else { panic!() };
        assert_eq!(by.as_ref().unwrap().model, "stand-in");
    });
    assert_eq!(desk.standing().last, Some(LastTurn::Done));
    assert_eq!(desk.record("user").len(), 1);
}

#[test]
fn a_whole_message_takes_the_place_of_its_own_parts_only() {
    let desk = Desk::new(&["play=say"]);
    desk.plays(&[
        step("content_block_start"),
        part("Пър"),
        part("во"),
        step("content_block_stop"),
        step("content_block_start"),
        part("Вто"),
        claude(json!([{ "type": "text", "text": "Първо." }])),
        part("ро"),
        claude(json!([{ "type": "text", "text": "Второ." }])),
        claude(json!([{ "type": "text", "text": "Без части." }])),
        step("content_block_start"),
        part("Без края"),
    ]);
    let panel = desk.started();
    desk.say("x");
    over(&panel, LastTurn::Done);
    assert_eq!(answers(&panel), said(&["Първо.", "Второ.", "Без части.", "Без края"]));
}

#[test]
fn the_use_of_a_tool_and_its_result_are_one_line() {
    let desk = Desk::new(&["play=say"]);
    let uses = |id: &str, name: &str, input: Value| {
        claude(json!([{ "type": "tool_use", "id": id, "name": name, "input": input }]))
    };
    desk.plays(&[
        uses("1", "Bash", json!({ "command": "dir" })),
        result_of("1", false),
        uses("2", "Edit", json!({ "file_path": "а", "old_string": "1", "new_string": "2" })),
        result_of("2", true),
        uses("3", "Read", json!({ "file_path": "б" })),
        result_of("of nobody", false),
    ]);
    let panel = desk.started();
    desk.say("x");
    over(&panel, LastTurn::Done);
    panel.see(|s| {
        let [
            _,
            Entry::Command { status, .. },
            Entry::Files { status: files, .. },
            read,
            strange,
            Entry::Worked { .. },
        ] = &s.entries[..]
        else {
            panic!("{:#?}", s.entries)
        };
        assert_eq!((&**status, &**files), ("completed", "failed"));
        let end = Some("endUnknown".into());
        let text = "б (започна, краят не се знае)".into();
        assert_eq!(read, &Entry::Did { what: "Read".into(), text, end });
        let names = BTreeMap::from([("user/tool_result".into(), 1)]);
        assert_eq!(strange, &Entry::Own(Own::Strange { names, broken: 0 }));
    });
}

#[test]
fn a_tool_of_the_stand_in_stands_between_the_two_answers() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("tool");
    over(&panel, LastTurn::Done);
    assert_eq!(answers(&panel), said(&["I look.", "Seen."]));
    panel.see(|s| {
        let did = Entry::Did { what: "Read".into(), text: "a".into(), end: None };
        assert_eq!(s.entries[2], did, "{:#?}", s.entries);
    });
}

#[test]
fn a_helper_is_not_taken_for_claude() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("helper");
    over(&panel, LastTurn::Done);
    assert_eq!(answers(&panel), said(&["Above."]));
    let helper = Entry::Own(Own::Helper { text: "Below.".into() });
    panel.see(|s| assert!(s.entries.contains(&helper)));
}

#[test]
fn a_turn_that_begins_by_itself_is_a_turn() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("twice");
    panel.until("both", |s| {
        let over = s.top.turn.is_none() && s.top.last == Some(LastTurn::Done);
        // Each of the two with its own end.
        (over && s.entries.len() == 5).then_some(())
    });
    assert_eq!(answers(&panel), said(&["First.", "By itself."]));
}

#[test]
fn what_stands_only_in_the_end_of_the_turn_is_shown() {
    let desk = Desk::new(&["play=say"]);
    desk.plays(&[json!({ "type": "result", "subtype": "success", "is_error": false,
        "result": "Само тук." })]);
    let panel = desk.started();
    desk.say("/нещо");
    over(&panel, LastTurn::Done);
    assert_eq!(answers(&panel), said(&["Само тук."]));
}

#[test]
fn a_failed_turn_is_told_as_a_failure_everywhere() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("fail");
    over(&panel, LastTurn::Failed);
    panel.see(|s| {
        let last = s.entries.last().unwrap();
        assert_eq!(last, &Entry::TurnEnded { how: "failed", why: "it went wrong".into() });
        assert_eq!(s.top.why, Some("error_during_execution"));
    });
    assert_eq!(desk.standing().last, Some(LastTurn::Failed));
    let failed = |t: &Told| t.now.as_ref().is_some_and(|n| n.last == Some(LastTurn::Failed));
    assert_eq!(desk.told("the failure", failed).why, Some("error_during_execution"));
    // The program goes on, and the failure is no word about the next turn.
    desk.say("още");
    over(&panel, LastTurn::Done);
    panel.see(|s| assert_eq!(s.top.why, None));
}

/// The end is called a success, and only `is_error` says otherwise.
#[test]
fn a_missing_login_is_a_failure_and_is_said_once() {
    let desk = Desk::new(&["no-login"]);
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Failed);
    panel.see(|s| {
        let why = "Not logged in · Please run /login".into();
        assert_eq!(s.entries[1..], [Entry::TurnEnded { how: "failed", why }]);
        assert_eq!(s.top.why, Some("authentication_failed"));
    });
}

#[test]
fn a_retry_is_trouble_that_goes_on() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("retry");
    over(&panel, LastTurn::Done);
    panel.see(|s| {
        let why = "Заявката към модела не успя. Услугата е претоварена.".into();
        assert_eq!(s.entries[1], Entry::Trouble { why, goes_on: true });
    });
    assert_eq!(answers(&panel), said(&["At last."]));
}

#[test]
fn what_is_not_understood_is_told_and_its_words_are_not() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("strange");
    over(&panel, LastTurn::Done);
    panel.see(|s| {
        let Entry::Own(Own::Strange { names, broken: 0 }) = &s.entries[1] else {
            panic!("{:#?}", s.entries)
        };
        assert_eq!(names.values().sum::<u64>(), 7);
        assert_eq!(names["of_a_later_version"], 1);
        assert_eq!(&s.top.unknown, names);
        assert!(!format!("{names:?}").contains("private"));
    });
    assert_eq!(answers(&panel), said(&["After it."]));
    desk.say("broken");
    over(&panel, LastTurn::Done);
    panel.see(|s| {
        let broken = Own::Strange { names: BTreeMap::new(), broken: 2 };
        assert_eq!(s.entries[5], Entry::Own(broken), "{:#?}", s.entries);
        assert_eq!(s.top.unknown["not JSON"], 2);
    });
}

#[test]
fn a_first_request_that_is_refused_is_told() {
    let desk = Desk::new(&["refuses"]);
    let panel = desk.started();
    let why = "Claude Code отказа първата заявка. not in this version".to_owned();
    let trouble = Entry::Trouble { why, goes_on: false };
    panel.until("the trouble", |s| s.entries.contains(&trouble).then_some(()));
}

// ---- Requests for permission ----

#[test]
fn a_request_is_shown_whole_and_allowed_exactly_as_it_was_asked() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("allow");
    let asked = request(&panel);
    assert_eq!((&*asked.what, &*asked.changes[0].path), ("files", "trial.txt"));
    assert_eq!(asked.changes[0].diff, "+ready\n");
    assert_eq!(asked.reason.as_deref(), Some("it writes a file"));
    let input = json!({ "file_path": "trial.txt", "content": "ready" });
    assert_eq!((&asked.raw["input"], &asked.raw["of_a_later_version"]), (&input, &json!(5)));
    assert_eq!(desk.standing().waiting, 1);
    assert_eq!(desk.talks().asks(WINDOW, PLACE).as_deref(), Some("trial.txt"));
    assert_eq!(desk.record("control_response"), [] as [Value; 0]);

    desk.talks().allow(WINDOW, PLACE, asked.number).unwrap();
    // The second press, also of the other button.
    assert!(desk.talks().allow(WINDOW, PLACE, asked.number).is_err());
    assert!(desk.talks().refuse(WINDOW, PLACE, asked.number, "не").is_err());
    over(&panel, LastTurn::Done);
    assert_eq!(state(&panel, asked.number), Waits::Accepted);
    assert_eq!(answers(&panel), said(&["It is written."]));
    let sent = desk.answers_until_now(&panel);
    assert_eq!(sent.len(), 1, "{sent:#?}");
    let allowed = json!({ "behavior": "allow", "updatedInput": input });
    assert_eq!(sent[0]["response"]["response"], allowed);
    panel.see(|s| {
        let Entry::Files { status, .. } = &s.entries[1] else { panic!("{:#?}", s.entries) };
        assert_eq!(status, "completed");
    });
}

/// What a request holds beside what the card has a place for is said on it, and nothing is said when
/// there is nothing more.
#[test]
fn a_request_with_more_in_it_than_the_card_shows_says_so() {
    let desk = Desk::new(&["play=say"]);
    let line = |n: usize, tool: &str, input: Value, blocked: Value| {
        json!({ "type": "control_request", "request_id": format!("more-{n}"), "request": {
            "subtype": "can_use_tool", "tool_name": tool, "input": input, "tool_use_id": format!("m{n}"),
            "blocked_path": blocked } })
    };
    let edit = |more: bool| json!({ "file_path": "а.md", "old_string": "1", "new_string": "2", "replace_all": more });
    let unsafe_one = json!({ "command": "dir", "dangerouslyDisableSandbox": true });
    desk.plays(&[
        line(1, "Bash", json!({ "command": "dir", "description": "списък" }), Value::Null),
        line(2, "Bash", unsafe_one, Value::Null),
        line(3, "Edit", edit(false), Value::Null),
        line(4, "Edit", edit(true), Value::Null),
        line(5, "Write", json!({ "file_path": "б", "content": "" }), json!("C:\\друго")),
    ]);
    let panel = desk.started();
    desk.say("питай");
    over(&panel, LastTurn::Done);
    let more = panel.see(|s| {
        let asked = s.entries.iter().filter_map(|e| match e {
            Entry::Request(one) => Some(one.permissions.clone()),
            _ => None,
        });
        asked.collect::<Vec<_>>()
    });
    assert_eq!(
        more,
        [
            None,
            Some(json!({ "dangerouslyDisableSandbox": true })),
            None,
            Some(json!({ "replace_all": true })),
            Some(json!({ "blocked_path": "C:\\друго" })),
        ]
    );
}

#[test]
fn a_refusal_carries_the_words_of_the_person() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("allow");
    let asked = request(&panel);
    desk.talks().refuse(WINDOW, PLACE, asked.number, " не там ").unwrap();
    over(&panel, LastTurn::Done);
    assert_eq!(state(&panel, asked.number), Waits::Declined);
    assert_eq!(answers(&panel), said(&["Refused: не там"]));
    panel.see(|s| {
        assert!(s.entries.contains(&Entry::Own(Own::Words { words: "не там".into() })));
        let Entry::Files { status, .. } = &s.entries[1] else { panic!("{:#?}", s.entries) };
        assert_eq!(status, "declined");
    });
    // Without words Claude still reads that it was the person.
    desk.say("allow");
    let asked = request(&panel);
    desk.talks().refuse(WINDOW, PLACE, asked.number, " ").unwrap();
    over(&panel, LastTurn::Done);
    assert_eq!(answers(&panel)[1].0, "Refused: Човекът отказа, без да каже защо.");
    panel.see(|s| {
        let words = s.entries.iter().filter(|e| matches!(e, Entry::Own(Own::Words { .. })));
        assert_eq!(words.count(), 1);
    });
}

/// The panel leaves, comes back, and the place is closed: none of these is an answer.
#[test]
fn a_request_that_nobody_answers_goes_on_waiting() {
    let mut desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("allow");
    let asked = request(&panel);
    desk.talks().leave(WINDOW, PLACE, 1);
    let panel = desk.open(Opening::default());
    assert_eq!(request(&panel).number, asked.number);
    // A message for the turn that waits is refused and answers nothing.
    assert!(desk.talks().say(WINDOW, PLACE, "още").is_err());
    desk.shut();
    assert_eq!(desk.record("control_response"), [] as [Value; 0]);
}

/// „Спри хода“ on the card: Claude Code takes the request back itself.
#[test]
fn a_stop_answers_no_request_and_the_program_goes_on() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("allow");
    let asked = request(&panel);
    desk.talks().stop(WINDOW, PLACE).unwrap();
    desk.talks().stop(WINDOW, PLACE).unwrap();
    over(&panel, LastTurn::Interrupted);
    assert_eq!(state(&panel, asked.number), Waits::Cancelled);
    assert_eq!(desk.standing().waiting, 0);
    // The program goes on.
    assert_eq!(desk.answers_until_now(&panel), [] as [Value; 0]);
    assert_eq!(answers(&panel), said(&["You wrote: още"]));
    let stops = desk.record("control_request");
    let stops = stops.iter().filter(|line| line["request"]["subtype"] == "interrupt");
    assert_eq!(stops.count(), 1);
}

#[test]
fn a_request_that_is_taken_back_waits_no_more() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("withdrawn");
    over(&panel, LastTurn::Done);
    assert_eq!(state(&panel, 1), Waits::Gone);
    assert!(desk.talks().allow(WINDOW, PLACE, 1).is_err());
    assert_eq!(desk.answers_until_now(&panel), [] as [Value; 0]);
}

#[test]
fn a_request_of_an_unknown_kind_waits_until_the_person_says_so() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("odd-request");
    let (number, method) = panel.until("the request", |s| match s.entries.last() {
        Some(Entry::Cannot { number, method, state: Waits::Waiting, .. }) => {
            Some((*number, method.clone()))
        }
        _ => None,
    });
    assert_eq!(method, "control_request/request_user_dialog");
    // It has no „Разреши“ and no „Откажи“.
    assert!(desk.talks().allow(WINDOW, PLACE, number).is_err());
    assert!(desk.talks().refuse(WINDOW, PLACE, number, "не").is_err());
    assert_eq!(desk.record("control_response"), [] as [Value; 0]);
    desk.talks().cannot(WINDOW, PLACE, number).unwrap();
    over(&panel, LastTurn::Done);
    assert_eq!(answers(&panel), said(&["Този прозорец няма отговор на такъв въпрос."]));
    assert_eq!(state(&panel, number), Waits::Declined);
}

// ---- A question of Claude ----

fn question(panel: &Panel) -> (u32, Vec<desk_claude_talk::Ask>) {
    panel.until("a question", |s| match s.entries.last() {
        Some(Entry::Question { number, parts, state: Waits::Waiting, .. }) => {
            Some((*number, parts.clone()))
        }
        _ => None,
    })
}

#[test]
fn a_question_is_answered_with_what_the_person_chose() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("question");
    let (number, parts) = question(&panel);
    assert_eq!((&*parts[0].text, &*parts[1].text), ("Кой цвят?", "Кои части?"));
    let labels: Vec<_> = parts[0].choices.iter().map(|(label, _)| &**label).collect();
    assert_eq!(labels, ["Син", "Зелен"]);
    assert!(desk.talks().allow(WINDOW, PLACE, number).is_err());
    let some = BTreeMap::from([("0".to_owned(), "Зелен".to_owned())]);
    assert!(desk.talks().reply(WINDOW, PLACE, number, &some).is_err());
    assert_eq!(state(&panel, number), Waits::Waiting);
    let mut all = some;
    all.insert("1".into(), "Увод, Край".into());
    desk.talks().reply(WINDOW, PLACE, number, &all).unwrap();
    assert!(desk.talks().reply(WINDOW, PLACE, number, &all).is_err());
    over(&panel, LastTurn::Done);
    assert_eq!(answers(&panel), said(&["Кой цвят? Зелен; Кои части? Увод, Край"]));
    let sent = desk.answers_until_now(&panel);
    assert_eq!(sent.len(), 1);
    let given = &sent[0]["response"]["response"]["updatedInput"]["answers"];
    assert_eq!(given, &json!({ "Кой цвят?": "Зелен", "Кои части?": ["Увод", "Край"] }));
    panel.see(|s| {
        let of = |e: &Entry| match e {
            Entry::Question { parts, state, .. } => Some((parts.clone(), *state)),
            _ => None,
        };
        let (parts, state) = s.entries.iter().find_map(of).unwrap();
        assert_eq!(state, Waits::Answered);
        assert_eq!(parts[1].answer.as_deref(), Some("Увод, Край"));
    });
}

#[test]
fn a_question_can_be_refused_with_words() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("question");
    let (number, _) = question(&panel);
    desk.talks().refuse(WINDOW, PLACE, number, "избери ти").unwrap();
    over(&panel, LastTurn::Done);
    assert_eq!(state(&panel, number), Waits::Declined);
    assert_eq!(answers(&panel), said(&["Refused: избери ти"]));
}

// ---- The stop and the end ----

#[test]
fn a_stop_in_the_middle_is_told_as_stopped_by_the_person() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("long");
    // It really grows, and is not given whole each time.
    panel.until("a text that grows", |s| (s.grew > 5).then_some(()));
    panel.see(|s| assert_eq!(s.top.turn, Some(Turn::Works)));
    desk.talks().stop(WINDOW, PLACE).unwrap();
    over(&panel, LastTurn::Interrupted);
    panel.see(|s| {
        let last = s.entries.last().unwrap();
        assert_eq!(last, &Entry::TurnEnded { how: "interrupted", why: String::new() });
        assert_eq!(s.top.server, Server::Alive);
    });
    let all = answers(&panel);
    assert!(all[0].0.starts_with("more more ") && all[0].1, "{all:?}");
    desk.say("още");
    over(&panel, LastTurn::Done);
}

#[test]
fn a_program_that_ends_in_the_middle_loses_the_turn() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("crash");
    over(&panel, LastTurn::Lost);
    let ended = |s: &Shown| match &s.top.server {
        Server::Ended { code, asked, last_words } => Some((*code, *asked, last_words.clone())),
        _ => None,
    };
    let ended = panel.until("the end", ended);
    assert_eq!(ended, (Some(7), false, "something broke".into()));
    panel.see(|s| {
        assert_eq!(s.entries.last(), Some(&Entry::TurnEnded { how: "lost", why: String::new() }));
        assert_eq!(s.top.why, Some("server_ended"));
    });
    assert_eq!(answers(&panel), said(&["Half an ans"]));
    assert!(desk.talks().say(WINDOW, PLACE, "още").is_err());
    // A new one is empty, and nothing is sent in it by itself.
    desk.talks().start(WINDOW, PLACE, true).unwrap();
    panel.until("the new program", |s| {
        (s.top.server == Server::Alive && s.entries.is_empty()).then_some(())
    });
    desk.say("отначало");
    over(&panel, LastTurn::Done);
    assert_eq!(desk.record("user").len(), 2);
}

#[test]
fn a_request_of_a_program_that_ended_waits_no_more() {
    let desk = Desk::new(&["play=allow"]);
    let panel = desk.started();
    desk.say("x");
    let asked = request(&panel);
    desk.talks().end(WINDOW, PLACE).unwrap();
    over(&panel, LastTurn::Lost);
    assert_eq!(state(&panel, asked.number), Waits::Gone);
    panel.see(|s| assert!(matches!(s.top.server, Server::Ended { asked: true, .. })));
    assert!(desk.talks().allow(WINDOW, PLACE, asked.number).is_err());
    assert_eq!(desk.record("control_response"), [] as [Value; 0]);
}

#[test]
fn a_program_that_does_not_take_its_arguments_shows_its_last_words() {
    let desk = Desk::new(&["bad-flag"]);
    let panel = desk.open(Opening::default());
    let words = panel.until("the end", |s| match &s.top.server {
        Server::Ended { asked: false, last_words, .. } => Some(last_words.clone()),
        _ => None,
    });
    assert_eq!(words, "error: unknown option '--of-a-later-version'");
}

/// Then it could act without asking: the mode is fixed, and a "yes" of the person is always needed.
#[test]
fn a_mode_that_does_not_ask_the_person_ends_the_program() {
    let desk = Desk::new(&["play=say"]);
    desk.plays(&[
        json!({ "type": "system", "subtype": "init", "permissionMode": "bypassPermissions" }),
        part("действам сам"),
    ]);
    let panel = desk.started();
    desk.say("x");
    panel.until("the end", |s| {
        matches!(s.top.server, Server::Ended { asked: true, .. }).then_some(())
    });
    let problem = Problem::Mode { mode: "bypassPermissions".into() };
    panel.see(|s| assert_eq!(s.top.problem, Some(problem)));
    assert!(desk.talks().say(WINDOW, PLACE, "още").is_err());
}

// ---- The question about the folder ----

#[test]
fn nothing_is_started_before_the_yes_for_the_folder() {
    let mut desk = Desk::asks(&["started"]);
    let started = desk.home().join("started.json");
    let panel = desk.open(Opening::default());
    let folder = panel.until("the question", |s| s.top.asks_trust.clone());
    assert_eq!(Path::new(&folder), desk.root.path().join("project"));
    assert_eq!(desk.standing().waiting, 1);
    assert!(desk.talks().say(WINDOW, PLACE, "x").is_err());
    panel.see(|s| assert_eq!(s.top.folder_has, Some(Inside::default())));
    // What stands in the folder is read anew with each question.
    let servers = r#"{"mcpServers": {"files": {"command": "made-up.cmd"}}}"#;
    std::fs::write(Path::new(&folder).join(".mcp.json"), servers).unwrap();
    desk.talks().trust(WINDOW, PLACE, false).unwrap();
    panel.see(|s| assert_eq!((s.top.rests, &s.top.asks_trust), (Some(Rests::New), &None)));
    panel.see(|s| assert_eq!(s.top.folder_has, None));
    // The start asks again, and a "no" is not remembered as anything.
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.see(|s| {
        let servers = s.top.folder_has.as_ref().map(|has| has.servers.first.clone());
        assert_eq!(servers, Some(vec!["files: made-up.cmd".into()]));
    });
    assert!(!started.exists() && !desk.root.path().join("trusted").exists());

    desk.talks().trust(WINDOW, PLACE, true).unwrap();
    assert!(desk.talks().trust(WINDOW, PLACE, true).is_err());
    panel.until("the program", |s| (s.top.server == Server::Alive).then_some(()));
    desk.say("x");
    over(&panel, LastTurn::Done);
    let how: Value = serde_json::from_slice(&std::fs::read(&started).unwrap()).unwrap();
    let all: Vec<_> = how["arguments"].as_array().unwrap().iter().flat_map(Value::as_str).collect();
    assert!(all.windows(2).any(|two| two == ["--permission-mode", "manual"]), "{all:?}");

    // The window is opened again: the folder is known, and another one is not.
    desk.again();
    desk.talks().forget(WINDOW, PLACE).unwrap();
    desk.started();
    desk.again();
    let mut other = desk.what();
    other.project = desk.root.path().join("project/inside");
    std::fs::create_dir(&other.project).unwrap();
    let asked = Panel::default();
    let to = asked.clone();
    let send = move |update| {
        to.take(update);
        true
    };
    desk.talks().open(WINDOW, "b", Opening::default(), move || Some(other.clone()), send).unwrap();
    asked.see(|s| assert!(s.top.asks_trust.is_some()));
}

#[test]
fn a_yes_that_cannot_be_remembered_starts_nothing() {
    let desk = Desk::asks(&["started"]);
    // A folder stands where the file would be.
    std::fs::create_dir(desk.root.path().join("trusted")).unwrap();
    let panel = desk.open(Opening::default());
    panel.until("the question", |s| s.top.asks_trust.clone());
    let why = desk.talks().trust(WINDOW, PLACE, true).unwrap_err();
    assert!(why.contains("нищо не е пуснато"), "{why}");
    panel.see(|s| assert_eq!(s.top.rests, Some(Rests::New)));
    assert!(!desk.home().join("started.json").exists());
}

// ---- What is kept ----

#[test]
fn a_conversation_is_shown_after_the_closing_and_nothing_is_sent_again() {
    let mut desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    let line = Line { text: "недовършено".into(), ..Line::default() };
    desk.talks().typed(WINDOW, PLACE, line.clone()).unwrap();
    let before = panel.see(|s| s.entries.clone());
    desk.again();
    // Also a place that would start at once.
    let panel = desk.open(Opening::default());
    panel.see(|s| {
        assert_eq!(s.entries, before);
        assert_eq!((s.top.rests, s.top.earlier.is_some()), (Some(Rests::Returns), true));
        assert_eq!(s.typed, Some(line));
    });
    assert!(desk.talks().standing(WINDOW).is_empty());
    assert!(desk.talks().say(WINDOW, PLACE, "още").is_err());
    desk.talks().start(WINDOW, PLACE, true).unwrap();
    panel.until("the new one", |s| {
        (s.top.server == Server::Alive && s.entries.is_empty()).then_some(())
    });
    // What was kept is replaced by the first message, and not before.
    desk.again();
    let panel = desk.open(Opening::default());
    panel.see(|s| assert_eq!(s.entries, before));
    desk.talks().start(WINDOW, PLACE, true).unwrap();
    panel.until("the new one", |s| (s.top.server == Server::Alive).then_some(()));
    desk.say("второ");
    over(&panel, LastTurn::Done);
    let sent = desk.record("user");
    let texts: Vec<_> = sent.iter().map(|line| &line["message"]["content"]).collect();
    assert_eq!(texts, ["здравей", "второ"]);
}

/// The first panel can be gone before it is told, and a page that is loaded again knows nothing. The
/// page takes it once.
#[test]
fn every_panel_is_given_the_typed_line_that_is_on_the_disk_until_it_is_empty() {
    let mut desk = Desk::new(&[]);
    let typed =
        |desk: &Desk| desk.open(Opening { waits: true, keep: true }).see(|s| s.typed.clone());
    let write = |desk: &Desk, text: &str| {
        let line = Line { text: text.into(), ..Line::default() };
        desk.talks().typed(WINDOW, PLACE, line.clone()).unwrap();
        line
    };
    assert_eq!(typed(&desk), None);
    let line = write(&desk, "недовършено");
    assert_eq!(typed(&desk), Some(line.clone()), "typed since the start, and the page is new");
    desk.again();
    assert_eq!(typed(&desk), Some(line.clone()));
    assert_eq!(typed(&desk), Some(line), "the panel before it had it too");
    let line = write(&desk, "друго");
    assert_eq!(typed(&desk), Some(line), "the newest, and not the one of before the closing");
    write(&desk, "");
    assert_eq!(typed(&desk), None);
    desk.again();
    assert_eq!(typed(&desk), None);
}

#[test]
fn a_turn_that_the_closing_cut_is_told_so_and_not_sent_again() {
    let mut desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("allow");
    let asked = request(&panel);
    desk.again();
    let panel = desk.open(Opening { waits: true, keep: true });
    assert_eq!(state(&panel, asked.number), Waits::Gone);
    panel.see(|s| {
        let last = s.entries.last();
        assert!(matches!(last, Some(Entry::TurnEnded { how: "interrupted", .. })), "{last:?}");
    });
    assert_eq!((desk.record("user").len(), desk.record("control_response").len()), (1, 0));
}

#[test]
fn a_missing_program_is_told_and_what_is_kept_is_still_shown() {
    let mut desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    desk.again();
    let there = desk.root.path().join("claude.exe");
    desk.program = there.clone();
    let panel = desk.open(Opening::default());
    panel.see(|s| {
        assert!(s.top.missing);
        assert_eq!(s.entries.len(), 3);
    });
    let why = desk.talks().start(WINDOW, PLACE, true).unwrap_err();
    assert!(why.contains("не е намерен"), "{why}");
    panel.see(|s| assert_eq!(s.entries.len(), 3));
    // With the press it is looked for again, and goes on.
    std::fs::copy(stand_in(), &there).unwrap();
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.until("the conversation", |s| s.top.earlier.is_none().then_some(()));
    panel.see(|s| assert_eq!((s.top.missing, s.entries.len()), (false, 4)));
    desk.shut();
}

#[test]
fn a_program_that_windows_cannot_start_leaves_what_is_read() {
    let mut desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    desk.again();
    desk.program = desk.root.path().join("claude.exe");
    std::fs::write(&desk.program, "no program").unwrap();
    let panel = desk.open(Opening::default());
    desk.talks().start(WINDOW, PLACE, true).unwrap();
    panel.see(|s| {
        assert_eq!((&s.top.server, s.entries.len()), (&Server::Failed, 3));
        let Some(Problem::Start { why }) = &s.top.problem else { panic!() };
        assert!(why.starts_with("Windows отказа"), "{why}");
    });
}

// ---- What may not get out ----

const SECRET: &str = "тайнадума";

/// The files that the bridge wrote, without the home of the stand-in, which writes down what it hears.
fn written(folder: &Path, all: &mut Vec<PathBuf>) {
    for one in std::fs::read_dir(folder).unwrap() {
        let path = one.unwrap().path();
        if path.is_dir() {
            if path.file_name().unwrap() != "home" {
                written(&path, all);
            }
        } else {
            all.push(path);
        }
    }
}

#[test]
fn a_word_of_the_conversation_is_only_in_what_is_kept() {
    let mut desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say(SECRET);
    over(&panel, LastTurn::Done);
    let mut errors = vec![];
    desk.say("allow");
    let asked = request(&panel);
    let talks = Arc::clone(desk.talks());
    errors.push(talks.say(WINDOW, PLACE, SECRET).unwrap_err());
    talks.refuse(WINDOW, PLACE, asked.number, SECRET).unwrap();
    errors.push(talks.refuse(WINDOW, PLACE, asked.number, SECRET).unwrap_err());
    over(&panel, LastTurn::Done);
    desk.say("crash");
    over(&panel, LastTurn::Lost);
    errors.push(talks.say(WINDOW, PLACE, SECRET).unwrap_err());
    errors.push(talks.start("other", SECRET, true).unwrap_err());
    drop(talks);
    desk.shut();
    let project = desk.root.path().display().to_string();
    let all = format!("{errors:?} {:?}", desk.told.lock().unwrap());
    // What the program said last can hold a path.
    for word in [SECRET, "Refused", "something broke", &project, &project.replace('\\', "\\\\")] {
        assert!(!all.contains(word), "{word} in {all}");
    }
    let mut files = vec![];
    written(desk.root.path(), &mut files);
    let names: Vec<_> = files.iter().map(|f| f.file_name().unwrap().to_str().unwrap()).collect();
    assert_eq!(names.len(), 2, "{names:?}");
    for file in &files {
        let text = std::fs::read_to_string(file).unwrap();
        let kept = file.parent().unwrap().ends_with("kept");
        assert_eq!(text.contains(SECRET), kept, "{}", file.display());
        assert!(!file.display().to_string().contains(SECRET));
    }
}

/// Neither the bridge nor the trial window says anything to a log or to the console.
#[test]
fn the_bridge_has_no_way_to_a_log() {
    let mut files = vec![];
    for folder in ["src", "../trial/src-tauri/src"] {
        written(&Path::new(env!("CARGO_MANIFEST_DIR")).join(folder), &mut files);
    }
    assert!(files.len() >= 6, "{files:?}");
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for way in [
            "println!",
            "print!",
            "dbg!",
            "log::",
            "tracing",
            "OutputDebugString",
            "stderr",
            "stdout",
        ] {
            assert!(!text.contains(way), "{way} in {}", file.display());
        }
    }
}
