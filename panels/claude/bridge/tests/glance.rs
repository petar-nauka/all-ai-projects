//! A request that is read and answered outside the conversation, on its row in „Общ преглед“: a "yes" goes only
//! to what was read. The stand-in of Claude Code runs for real. **Nothing here is the real Claude Code.**

mod common;

use common::*;
use desk_claude_talk::{Glance, LastTurn, Opening, Server, Waits};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

/// A request with the fields that were measured with 2.1.358. `input` and `more` stand over them.
fn asks(n: u32, command: &str, input: &Value, more: &Value) -> Value {
    let mut given = json!({ "command": command, "description": "опит" });
    let mut request = json!({ "subtype": "can_use_tool", "tool_name": "Bash", "display_name": "Bash",
        "tool_use_id": format!("t{n}"), "description": "опит", "permission_suggestions": [],
        "blocked_path": null, "decision_reason_type": "other", "server_policy_ask_only": false });
    for (to, from) in [(&mut given, input), (&mut request, more)] {
        to.as_object_mut().unwrap().extend(from.as_object().unwrap().clone());
    }
    request["input"] = given;
    json!({ "type": "control_request", "request_id": format!("more-{n}"), "request": request })
}

fn plain(n: u32, command: &str) -> Value {
    asks(n, command, &json!({}), &json!({}))
}

fn glance(desk: &Desk) -> Option<Glance> {
    desk.talks().glance(WINDOW, PLACE)
}

/// What stands on the row, once it is as `holds` says.
fn read(desk: &Desk, holds: impl Fn(&Glance) -> bool) -> Glance {
    let end = Instant::now() + PATIENCE;
    loop {
        let now = glance(desk);
        if let Some(now) = now.clone().filter(|now| holds(now)) {
            return now;
        }
        assert!(Instant::now() < end, "never on the row: {now:#?}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn answer(desk: &Desk, seen: &Glance, allows: bool) -> Result<(), String> {
    desk.talks().decide_seen(WINDOW, PLACE, seen, allows)
}

/// The stand-in says these lines in a turn.
fn says(desk: &Desk, panel: &Panel, lines: &[Value]) {
    desk.plays(lines);
    desk.say("say");
    over(panel, LastTurn::Done);
}

#[test]
fn a_plain_command_is_allowed_once_as_it_was_asked() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    assert_eq!(glance(&desk), None);
    says(&desk, &panel, &[plain(1, "git add .\ngit status")]);
    let seen = read(&desk, Glance::may);
    assert_eq!(seen.command.as_deref(), Some("git add .\ngit status"));
    assert_eq!((seen.reason.as_deref(), seen.ends, seen.behind), (Some("опит"), false, 0));
    answer(&desk, &seen, true).unwrap();
    assert!(answer(&desk, &seen, true).is_err() && answer(&desk, &seen, false).is_err());
    assert_eq!((glance(&desk), state(&panel, seen.number)), (None, Waits::Accepted));
    let sent = desk.answers_until_now(&panel);
    assert_eq!(sent.len(), 1, "{sent:#?}");
    let input = json!({ "command": "git add .\ngit status", "description": "опит" });
    assert_eq!(
        sent[0]["response"]["response"],
        json!({ "behavior": "allow", "updatedInput": input })
    );
}

#[test]
fn a_press_for_what_was_taken_back_answers_nothing() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    says(&desk, &panel, &[plain(1, "dir")]);
    let old = read(&desk, Glance::may);
    let gone = json!({ "type": "control_cancel_request", "request_id": "more-1" });
    says(&desk, &panel, &[gone, plain(2, "del *")]);
    let new = read(&desk, |now| now.command.as_deref() == Some("del *"));
    for allows in [true, false] {
        assert!(answer(&desk, &old, allows).unwrap_err().contains("вече е друго"));
    }
    assert_eq!((glance(&desk), state(&panel, new.number)), (Some(new), Waits::Waiting));
    assert_eq!(desk.answers_until_now(&panel), [] as [Value; 0]);
}

#[test]
fn what_was_answered_in_the_session_is_not_answered_again() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    says(&desk, &panel, &[plain(1, "dir"), plain(2, "dir")]);
    let seen = read(&desk, |now| now.behind == 1);
    desk.talks().refuse(WINDOW, PLACE, seen.number, "").unwrap();
    // The second asks for the same, and is not the one that was read.
    assert!(answer(&desk, &seen, true).is_err());
    assert_eq!(desk.standing().waiting, 1);
    assert_eq!(desk.answers_until_now(&panel).len(), 1);
}

#[test]
fn two_presses_at_once_are_one_answer() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    says(&desk, &panel, &[plain(1, "dir")]);
    let seen = read(&desk, Glance::may);
    let good = std::thread::scope(|s| {
        let (desk, seen) = (&desk, &seen);
        let all: Vec<_> =
            [true, false, true, false].map(|a| s.spawn(move || answer(desk, seen, a))).into();
        all.into_iter().map(|one| one.join().unwrap()).filter(Result::is_ok).count()
    });
    assert_eq!(good, 1);
    assert_eq!(desk.answers_until_now(&panel).len(), 1);
}

#[test]
fn the_same_number_in_a_conversation_opened_again_is_another_request() {
    let mut desk = Desk::new(&["remembers"]);
    let panel = desk.started();
    says(&desk, &panel, &[plain(1, "dir")]);
    let old = read(&desk, Glance::may);
    desk.again();
    // What was kept goes on after a press and not by itself.
    let panel = desk.open(Opening::default());
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.until("the program again", |s| (s.top.server == Server::Alive).then_some(()));
    says(&desk, &panel, &[plain(1, "dir")]);
    let new = read(&desk, Glance::may);
    assert_ne!(old.talk, new.talk);
    assert!(answer(&desk, &old, true).is_err());
    answer(&desk, &new, true).unwrap();
}

#[test]
fn what_the_card_has_more_of_gets_only_a_no_here() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    let inside = desk.what().project.join("нова");
    let none = json!({});
    for (n, (input, more, may)) in [
        // MEASURED: a folder that the command makes in the project is named too.
        (&none, json!({ "blocked_path": inside }), true),
        (&none, json!({ "blocked_path": r"C:\друго" }), false),
        (&none, json!({ "agent_id": "helper" }), false),
        (&none, json!({ "of_a_later_version": 5 }), false),
        (&json!({ "dangerouslyDisableSandbox": true }), none.clone(), false),
        (&json!({ "run_in_background": true }), none.clone(), false),
        (&json!({ "timeout": "дълго" }), none.clone(), false),
        (&json!({ "command": "dir \u{202e}x" }), none.clone(), false),
        (&json!({ "command": "a".repeat(601) }), none.clone(), false),
    ]
    .into_iter()
    .enumerate()
    {
        says(&desk, &panel, &[asks(n as u32 + 1, "dir", input, &more)]);
        let seen = read(&desk, |_| true);
        assert_eq!(seen.may(), may, "{seen:#?}");
        // Not shown cut, and a "yes" that came all the same goes nowhere.
        assert_eq!(seen.command.is_some(), may);
        assert!(may || answer(&desk, &seen, true).is_err());
        answer(&desk, &seen, false).unwrap();
        assert_eq!(state(&panel, seen.number), Waits::Declined);
    }
}

#[test]
fn files_are_named_and_only_refused() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("allow");
    let seen = read(&desk, |_| true);
    assert_eq!((seen.may(), &*seen.files), (false, &["trial.txt".to_string()][..]));
    assert!(answer(&desk, &seen, true).is_err());
    answer(&desk, &seen, false).unwrap();
    over(&panel, LastTurn::Done);
    assert_eq!(answers(&panel), said(&["Refused: Човекът отказа, без да каже защо."]));
}
