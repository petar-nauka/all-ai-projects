//! Who approves: the mode at the start, a change of it in the conversation, and what Claude Code
//! says of it by itself.

mod common;

use common::{NUMBER, Run, a_folder, a_start};
use desk_claude::{
    Answer, Choice, Claude, Conversation, Decision, Denied, Event, Mode, Notice, background_of,
    mode_of,
};
use serde_json::{Value, json};

fn run(modes: &[&str], conversation: Conversation, mode: Mode) -> Run {
    let home = a_folder();
    let mut start = a_start(modes, home.path());
    start.conversation = conversation;
    let choice = Choice { mode, ..Choice::default() };
    let (claude, events) = Claude::start_with(&start, &choice).unwrap();
    Run { claude, events, home }
}

/// The mode that Claude Code names at the start of its first turn.
fn told(events: &[Event]) -> Option<String> {
    let started =
        |e: &Event| if let Event::Started(s) = e { s.permission_mode.clone() } else { None };
    events.iter().find_map(started)
}

fn answered(run: &Run) -> Answer {
    let events = run.until(|e| matches!(e, Event::ModeAnswered(_)));
    let Some(Event::ModeAnswered(answer)) = events.last() else { unreachable!() };
    answer.clone()
}

fn notices(events: &[Event]) -> impl Iterator<Item = &Notice> {
    events.iter().filter_map(|e| if let Event::Notice(n) = e { Some(n) } else { None })
}

#[test]
fn the_mode_is_said_at_every_start_and_it_is_the_person_when_nothing_is_chosen() {
    assert_eq!(Choice::default().mode, Mode::Asks);
    for (mode, name, says) in [(Mode::Asks, "manual", "default"), (Mode::Auto, "auto", "auto")] {
        for conversation in [Conversation::New(NUMBER.into()), Conversation::GoOn(NUMBER.into())] {
            let run = run(&["started"], conversation, mode);
            run.claude.send("hello").unwrap();
            let (events, _) = run.turn();
            assert_eq!(told(&events).as_deref(), Some(says));
            assert!(mode.is(says) && mode.is(name));
            let text = std::fs::read_to_string(run.home.path().join("started.json")).unwrap();
            let started: Value = serde_json::from_str(&text).unwrap();
            let all = started["arguments"].as_array().unwrap();
            let given: Vec<_> = all
                .windows(2)
                .filter(|two| two[0] == "--permission-mode")
                .map(|two| &two[1])
                .collect();
            assert_eq!(given, [name], "once, and only this one");
        }
    }
}

#[test]
fn a_name_of_another_mode_is_neither_of_the_two() {
    for name in
        ["bypassPermissions", "dontAsk", "acceptEdits", "plan", "", "Auto", "of a later one"]
    {
        assert!(!Mode::Asks.is(name) && !Mode::Auto.is(name), "{name}");
    }
    assert!(!Mode::Asks.is("auto") && !Mode::Auto.is("manual") && !Mode::Auto.is("default"));
}

#[test]
fn a_change_holds_from_the_next_turn_in_the_same_conversation() {
    let run = run(&[], Conversation::New(NUMBER.into()), Mode::Asks);
    run.claude.send("works").unwrap();
    let asked = run.permission();
    run.claude.answer(&asked.id, &Decision::Allow).unwrap();
    run.turn();
    run.claude.set_mode(Mode::Auto).unwrap();
    assert_eq!(answered(&run).mode(), Some("auto"));
    assert_eq!(
        run.sent().last().unwrap()["request"],
        json!({ "subtype": "set_permission_mode", "mode": "auto" })
    );
    run.claude.send("works").unwrap();
    let (events, end) = run.turn();
    assert!(!events.iter().any(|e| matches!(e, Event::Permission(_))));
    assert_eq!(end.text.as_deref(), Some("Written."));
    run.claude.set_mode(Mode::Asks).unwrap();
    let back = answered(&run);
    assert!(Mode::Asks.is(back.mode().unwrap()), "{:?}", back.mode());
    run.claude.send("works").unwrap();
    run.permission();
    assert!(run.claude.unknown().is_empty(), "{:?}", run.claude.unknown());
}

#[test]
fn a_refused_change_gives_the_words_and_nothing_has_changed() {
    let run = run(&["no-auto"], Conversation::New(NUMBER.into()), Mode::Asks);
    run.claude.set_mode(Mode::Auto).unwrap();
    let answer = answered(&run);
    assert_eq!(answer.mode(), None);
    assert!(answer.0.unwrap_err().contains("auto mode unavailable for this model"));
    run.claude.send("works").unwrap();
    run.permission();
}

/// The page: where it is not available Claude Code starts in the mode that asks.
#[test]
fn a_start_without_the_auto_mode_says_so_only_with_the_first_turn() {
    let run = run(&["no-auto"], Conversation::New(NUMBER.into()), Mode::Auto);
    run.until(|e| matches!(e, Event::Greeting(_)));
    assert!(run.events.try_recv().is_err(), "it said something");
    run.claude.send("hello").unwrap();
    let (events, _) = run.turn();
    assert_eq!(told(&events).as_deref(), Some("default"));
}

#[test]
fn a_mode_that_is_left_without_a_word_of_the_person_is_told() {
    let run = run(&[], Conversation::New(NUMBER.into()), Mode::Auto);
    run.claude.send("loses-auto").unwrap();
    let events = run.until(|e| matches!(e, Event::Permission(_)));
    let modes: Vec<_> = notices(&events).filter_map(mode_of).collect();
    assert_eq!(modes, ["default"]);
    // A status about something else says nothing of the mode, and no other line does.
    for (kind, line) in [
        ("system/status", json!({ "status": "compacting" })),
        ("system/informational", json!({ "permissionMode": "auto" })),
    ] {
        assert_eq!(mode_of(&Notice { kind: kind.into(), line }), None);
    }
}

#[test]
fn what_claude_code_stops_by_itself_is_told_with_its_reason() {
    let run = run(&[], Conversation::New(NUMBER.into()), Mode::Auto);
    run.claude.send("blocked").unwrap();
    let (events, _) = run.turn();
    let denied: Vec<_> = notices(&events).filter_map(Denied::read).collect();
    assert_eq!(denied.len(), 1);
    let one = &denied[0];
    assert_eq!((&*one.tool, one.tool_use.as_deref()), ("Bash", Some("b1")));
    assert_eq!(one.by.as_deref(), Some("classifier"));
    assert_eq!(one.why, "It would overwrite the history of others.");
    assert_eq!(format!("{one:?}"), "Denied { .. }", "its words are not for a log");
    // Without a reason: what Claude reads about it.
    let line = json!({ "tool_name": "Write", "message": "Denied by a rule." });
    let bare = Denied::read(&Notice { kind: "system/permission_denied".into(), line }).unwrap();
    assert_eq!((&*bare.why, bare.by), ("Denied by a rule.", None));
}

#[test]
fn an_answer_that_does_not_come_holds_nothing_else() {
    let run = run(&["mute-mode"], Conversation::New(NUMBER.into()), Mode::Asks);
    run.claude.set_mode(Mode::Auto).unwrap();
    run.claude.send("hello").unwrap();
    let (events, _) = run.turn();
    assert!(!events.iter().any(|e| matches!(e, Event::ModeAnswered(_))));
    // Neither is the answer to a stop taken for one to the mode.
    run.claude.send("long").unwrap();
    run.until(|e| matches!(e, Event::TextPart(_)));
    run.claude.stop().unwrap();
    let events = run.until(|e| matches!(e, Event::StopAnswered(_)));
    assert!(!events.iter().any(|e| matches!(e, Event::ModeAnswered(_))));
}

#[test]
fn what_works_in_the_background_is_counted_without_claude_codes_own() {
    let run = run(&[], Conversation::New(NUMBER.into()), Mode::Auto);
    run.claude.send("background").unwrap();
    let (events, _) = run.turn();
    let counts: Vec<_> = notices(&events).filter_map(background_of).collect();
    assert_eq!(counts, [1]);
    let of = |kind: &str, line| background_of(&Notice { kind: kind.into(), line });
    let kind = "system/background_tasks_changed";
    assert_eq!(of(kind, json!({ "tasks": [] })), Some(0));
    assert_eq!(of(kind, json!({})), None);
    assert_eq!(of("system/task_started", json!({ "tasks": [{}] })), None);
}
