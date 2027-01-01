//! Whole sessions: the stand-in runs the small program, and the state follows.

mod common;

use common::*;
use desk_claude_state::{End, For, State};
use serde_json::json;

#[test]
fn a_session_from_its_start_to_its_end() {
    let (listener, changes) = listener();
    let (account, folder) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let hearing = listener.expect(Some("c-1"), VERSION).unwrap();
    let ticket = &hearing.ticket;
    let mut claude = StandIn::start(&hearing, "c-1", folder.path(), account.path());
    // The process is alive and has said nothing.
    assert_eq!(state(&listener, ticket), State::NotKnown);

    let permission = State::Waits { what: For::Permission { tool: Some("Bash".into()) }, more: 0 };
    let over = State::Over { how: End::Done, background: 1 };
    let ended = State::Ended { why: Some("prompt_input_exit".into()) };
    let mut told = vec![];
    for (name, with, expected) in [
        ("SessionStart", json!({}), State::Ready),
        ("UserPromptSubmit", json!({}), State::Works),
        ("PermissionRequest", json!({}), permission),
        ("PostToolBatch", json!({}), State::Works),
        ("Stop", json!({}), over),
        ("UserPromptSubmit", json!({}), State::Works),
        ("StopFailure", json!({}), State::Failed { why: "rate_limit".into() }),
        ("SessionEnd", json!({}), ended),
    ] {
        assert_eq!(claude.say(name, with).0, 1, "{name}");
        // The small program has ended, so the state is already the new one.
        assert_eq!(state(&listener, ticket), expected, "{name}");
        told.push(expected);
    }
    drop(claude);
    listener.ended(ticket);

    let standing = listener.standing(ticket).unwrap();
    assert_eq!(standing.conversation.as_deref(), Some("c-1"));
    let there = std::fs::canonicalize(standing.folder.unwrap()).unwrap();
    assert_eq!(there, std::fs::canonicalize(folder.path()).unwrap());
    // Every change was told, once and in order.
    let news: Vec<_> = changes.try_iter().collect();
    assert!(news.iter().all(|c| c.ticket == *ticket));
    assert_eq!(news.into_iter().map(|c| c.standing.state).collect::<Vec<_>>(), told);
    assert_eq!(listener.counts(), Default::default());
    assert!(everything(account.path()).is_empty(), "the folder of the account");
    assert!(everything(folder.path()).is_empty(), "the folder of the project");
}

#[test]
fn only_the_events_that_are_needed_start_a_program() {
    let (listener, _changes) = listener();
    let folder = tempfile::tempdir().unwrap();
    let hearing = listener.expect(None, VERSION).unwrap();
    let mut claude = StandIn::start(&hearing, "c-1", folder.path(), folder.path());
    for name in examples().keys() {
        let asked = desk_claude_state::EVENTS.iter().any(|(event, _)| event == name);
        // `PreToolUse` is asked for, but not for the tool of the example.
        let expected = usize::from(asked && name != "PreToolUse");
        assert_eq!(claude.say(name, json!({})).0, expected, "{name}");
    }
    let hearing = listener.expect(None, VERSION).unwrap();
    let mut claude = StandIn::start(&hearing, "c-2", folder.path(), folder.path());
    assert_eq!(claude.say("PreToolUse", json!({ "tool_name": "AskUserQuestion" })).0, 1);
    assert_eq!(state(&listener, &hearing.ticket), State::Waits { what: For::Answer, more: 0 });
}

#[test]
fn an_interruption_is_asked_for_only_where_it_is_known() {
    let (listener, _changes) = listener();
    let folder = tempfile::tempdir().unwrap();
    for (version, ran) in [((2, 1, 334), 0), ((2, 1, 335), 1), ((2, 2, 0), 1)] {
        let hearing = listener.expect(None, version).unwrap();
        let mut claude = StandIn::start(&hearing, "c-1", folder.path(), folder.path());
        assert_eq!(claude.say("Interrupt", json!({})).0, ran, "{version:?}");
    }
}

#[test]
fn four_sessions_of_four_accounts_do_not_mix() {
    let (listener, changes) = listener();
    let folder = tempfile::tempdir().unwrap();
    let mut tickets = vec![];
    std::thread::scope(|scope| {
        for n in 0..4 {
            let hearing = listener.expect(None, VERSION).unwrap();
            tickets.push(hearing.ticket.clone());
            let (listener, folder) = (&listener, folder.path());
            scope.spawn(move || {
                let account = tempfile::tempdir().unwrap();
                // Two of them have the same number, as two copies of one conversation would.
                let number = format!("c-{}", n / 2);
                let mut claude = StandIn::start(&hearing, &number, folder, account.path());
                let tool = format!("mcp__server__tool_{n}");
                for round in 0..10 {
                    claude.say("UserPromptSubmit", json!({}));
                    assert_eq!(state(listener, &hearing.ticket), State::Works, "{n} {round}");
                    claude.say("PermissionRequest", json!({ "tool_name": tool }));
                    let what = For::Permission { tool: Some(tool.clone()) };
                    let waits = State::Waits { what, more: 0 };
                    assert_eq!(state(listener, &hearing.ticket), waits, "{n} {round}");
                }
                // Each stays in a state of its own.
                match n {
                    0 => claude.say("Stop", json!({ "background_tasks": [] })),
                    1 => claude.say("StopFailure", json!({ "error": "server_error" })),
                    2 => claude.say("PostToolBatch", json!({})),
                    _ => claude.say("SessionEnd", json!({ "reason": "other" })),
                };
                assert!(everything(account.path()).is_empty());
            });
        }
    });
    let states: Vec<_> = tickets.iter().map(|t| state(&listener, t)).collect();
    assert_eq!(
        states,
        [
            State::Over { how: End::Done, background: 0 },
            State::Failed { why: "server_error".into() },
            State::Works,
            State::Ended { why: Some("other".into()) },
        ]
    );
    assert_eq!(changes.try_iter().count(), 4 * 21);
    assert_eq!(listener.counts(), Default::default());
}

#[test]
fn another_conversation_in_the_same_process_keeps_its_place() {
    let (listener, _changes) = listener();
    let folder = tempfile::tempdir().unwrap();
    let hearing = listener.expect(Some("c-1"), VERSION).unwrap();
    let mut claude = StandIn::start(&hearing, "c-1", folder.path(), folder.path());
    claude.say("SessionStart", json!({}));
    claude.say("SessionEnd", json!({ "reason": "clear" }));
    claude.say("SessionStart", json!({ "source": "clear", "session_id": "c-2" }));
    claude.say("UserPromptSubmit", json!({}));
    let standing = listener.standing(&hearing.ticket).unwrap();
    assert_eq!(standing.state, State::Works);
    assert_eq!(standing.conversation.as_deref(), Some("c-2"));
}

#[test]
fn a_session_that_is_forgotten_is_a_stranger() {
    let (listener, changes) = listener();
    let folder = tempfile::tempdir().unwrap();
    let hearing = listener.expect(None, VERSION).unwrap();
    let mut claude = StandIn::start(&hearing, "c-1", folder.path(), folder.path());
    listener.forget(&hearing.ticket);
    claude.say("Stop", json!({}));
    assert_eq!(listener.standing(&hearing.ticket), None);
    assert_eq!(listener.counts().strangers, 1);
    assert_eq!(changes.try_iter().count(), 0);
}
