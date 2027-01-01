//! How much of the limits is used, asked by the host in a conversation that has nothing to do. As in
//! `bridge.rs`, only the stand-in is started, and every number is made up.

mod common;

use common::*;
use desk_claude_talk::{LastTurn, Of, Opening, Usage, Who};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

/// Stands in the parts of the answer that nobody reads.
const PRIVATE: &str = "98765.25";

fn told(desk: &Desk, words: &str) {
    std::fs::write(desk.home().join("usage.json"), words).unwrap();
}

fn answer() -> Value {
    json!({
        "session": { "total_cost_usd": 98_765.25 },
        "subscription_type": PRIVATE,
        "rate_limits_available": true,
        "rate_limits": {
            "five_hour": { "utilization": 21, "resets_at": "2026-12-31T02:20:00Z" },
            "seven_day": { "utilization": 8, "resets_at": null },
            "model_scoped": [{ "display_name": format!("Fa\u{202e}ble\n{}", "x".repeat(300)),
                "utilization": 2, "resets_at": null }],
            "extra_usage": { "is_enabled": true, "used_credits": 98_765.25 },
        },
    })
}

fn ask(desk: &Desk, number: u64) -> bool {
    desk.talks().ask_limits(WINDOW, PLACE, number)
}

/// Asks as soon as it may be asked.
fn asks(desk: &Desk, number: u64) {
    let end = Instant::now() + PATIENCE;
    while !ask(desk, number) {
        assert!(Instant::now() < end, "it may never be asked");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn answered(desk: &Desk, number: u64) -> Option<Usage> {
    let end = Instant::now() + PATIENCE;
    loop {
        match desk.talks().usage(WINDOW, PLACE) {
            Some((of, usage)) if of == number => return usage,
            _ => assert!(Instant::now() < end, "no answer to {number}"),
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn questions(desk: &Desk) -> usize {
    let all = desk.record("control_request");
    all.iter().filter(|line| line["request"]["subtype"] == "get_usage").count()
}

#[test]
fn the_numbers_are_for_the_host_and_nothing_stands_in_the_conversation() {
    let desk = Desk::new(&[]);
    told(&desk, &answer().to_string());
    let panel = desk.started();
    asks(&desk, 5);
    let usage = answered(&desk, 5).unwrap();
    let used: Vec<_> = usage.limits.iter().map(|one| (one.used, one.resets_at)).collect();
    assert_eq!(used, [(21.0, Some(1_798_683_600)), (8.0, None), (2.0, None)]);
    let Of::Model(name) = &usage.limits[2].of else { panic!("the model") };
    assert_eq!(name.chars().count(), 41, "{name}");
    assert!(name.starts_with("Fa⍰ble xx") && name.ends_with('…'), "{name}");
    panel.see(|s| {
        assert!(s.entries.is_empty() && s.top.unknown.is_empty() && s.top.notices.is_empty());
        assert!(s.top.limits.is_empty() && s.top.turn.is_none());
    });
    assert_eq!(desk.record("user"), [] as [Value; 0]);
}

/// The answer also holds what the session costs and more of the account.
#[test]
fn nothing_else_of_the_answer_is_kept_shown_or_told() {
    let desk = Desk::new(&[]);
    told(&desk, &answer().to_string());
    let panel = desk.started();
    asks(&desk, 1);
    let usage = answered(&desk, 1);
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    desk.talks().close(WINDOW, PLACE);
    let shown = panel.see(|s| format!("{:?} {:?}", s.top, s.entries));
    let heard = format!("{:?} {usage:?}", desk.told.lock().unwrap());
    let mut all = vec![("the panel", shown), ("the host", heard)];
    for end in ["kept", "line", "queue"] {
        all.push((end, desk.on_disk(end)));
    }
    assert!(all.iter().any(|(_, text)| text.contains("здравей")), "nothing was looked at");
    for (place, text) in all {
        for private in [PRIVATE, "98765", "total_cost", "five_hour", "ble xx"] {
            assert!(!text.contains(private), "{private} in {place}");
        }
    }
}

#[test]
fn it_is_never_asked_in_the_middle_of_a_turn_nor_while_the_person_is_asked() {
    let desk = Desk::new(&[]);
    told(&desk, &answer().to_string());
    let panel = desk.started();
    asks(&desk, 1);
    answered(&desk, 1);
    desk.say("allow");
    assert!(!ask(&desk, 2), "right after a message");
    let asked = request(&panel);
    assert!(!ask(&desk, 2), "while a permission waits");
    desk.talks().allow(WINDOW, PLACE, asked.number).unwrap();
    over(&panel, LastTurn::Done);
    assert_eq!(questions(&desk), 1);
    assert!(ask(&desk, 3), "the turn is over");
    assert!(answered(&desk, 3).is_some());
}

#[test]
fn it_is_not_asked_before_the_greeting_nor_before_it_is_certain_who_approves() {
    let desk = Desk::new(&["mute"]);
    let _panel = desk.started();
    std::thread::sleep(Duration::from_millis(300));
    assert!(!ask(&desk, 1));
    assert_eq!(questions(&desk), 0);

    let desk = Desk::new(&["mute-mode"]);
    let panel = desk.open(Opening { waits: true, keep: true });
    assert!(!ask(&desk, 1), "nothing runs");
    desk.talks().approves(WINDOW, PLACE, Who::Claude).unwrap();
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.until("that it asks who approves", |s| s.top.asked_who);
    std::thread::sleep(Duration::from_millis(300));
    assert!(!ask(&desk, 1));
    assert_eq!(questions(&desk), 0);
}

/// Without a word of its own the host would not know when it may ask.
#[test]
fn the_host_hears_the_greeting_and_the_answer() {
    let desk = Desk::new(&[]);
    told(&desk, &answer().to_string());
    let _panel = desk.started();
    let heard = || desk.told.lock().unwrap().len();
    asks(&desk, 1);
    answered(&desk, 1);
    std::thread::sleep(Duration::from_millis(200));
    let before = heard();
    assert!(before >= 3, "the start, the greeting and the answer: {before}");
    // The same numbers with the number of another question are news too: they are of now.
    asks(&desk, 2);
    answered(&desk, 2);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(heard(), before + 1);
}

#[test]
fn a_refusal_a_silence_and_an_end_leave_the_conversation_as_it_was() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    asks(&desk, 1);
    assert_eq!(answered(&desk, 1), None);
    told(&desk, "mute");
    asks(&desk, 2);
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    // The message, its answer and how long it worked: nothing of the questions.
    panel.see(|s| assert_eq!(s.entries.len(), 3, "{:?}", s.entries));
    assert_eq!(desk.talks().usage(WINDOW, PLACE), Some((1, None)));
    desk.talks().end(WINDOW, PLACE).unwrap();
    assert!(!ask(&desk, 3), "it was ended");
}

/// Its model is paid from a credit, and the login of the account is not there.
#[test]
fn a_session_with_another_service_is_never_asked() {
    let mut desk = Desk::new(&[]);
    desk.service = Some("Ollama".into());
    told(&desk, &answer().to_string());
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    std::thread::sleep(Duration::from_millis(200));
    assert!(!ask(&desk, 1));
    assert_eq!(questions(&desk), 0);
    assert_eq!(desk.talks().usage(WINDOW, PLACE), None);
}
