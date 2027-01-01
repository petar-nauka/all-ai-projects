//! Who approves: the person, or Claude Code by itself. As in `bridge.rs`, only the stand-in is
//! started.

mod common;

use common::*;
use desk_claude_talk::{
    Choice, Entry, Held, LastTurn, Line, Message, Opening, Own, Problem, Request, Rests, Server,
    Turn, Waits, Who, handed_from, kept_who,
};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const WAITS: Opening = Opening { waits: true, keep: true };

fn approves(desk: &Desk, who: Who) -> Result<(), String> {
    desk.talks().approves(WINDOW, PLACE, who)
}

/// The program runs, and it is certain who approves there.
fn certain(panel: &Panel, who: Who) {
    panel.until("that it is confirmed", |s| {
        let top = &s.top;
        let is = top.server == Server::Alive && top.asked_who.is_none() && top.who == who;
        (is && top.problem.is_none()).then_some(())
    });
}

/// A conversation in which it was chosen before the start.
fn by_itself(desk: &Desk) -> Panel {
    let panel = desk.open(WAITS);
    approves(desk, Who::Claude).unwrap();
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    certain(&panel, Who::Claude);
    panel
}

fn mode(panel: &Panel) -> Option<String> {
    panel.see(|s| s.top.conversation.as_ref().and_then(|open| open.mode.clone()))
}

/// The modes that Claude Code was asked for, in their order.
fn asked_for(desk: &Desk) -> Vec<Value> {
    let all = desk.record("control_request");
    let of = |line: &Value| line["request"]["subtype"] == "set_permission_mode";
    all.iter().filter(|line| of(line)).map(|line| line["request"]["mode"].clone()).collect()
}

fn ended(panel: &Panel) -> Problem {
    panel.until("the end and why", |s| {
        let over = matches!(s.top.server, Server::Ended { asked: true, .. });
        s.top.problem.clone().filter(|_| over)
    })
}

fn texts(desk: &Desk) -> Vec<Value> {
    desk.record("user").iter().map(|line| line["message"]["content"].clone()).collect()
}

fn has(panel: &Panel, own: &Own) -> bool {
    panel.see(|s| s.entries.iter().any(|e| matches!(e, Entry::Own(one) if one == own)))
}

#[test]
fn a_new_session_asks_the_person_and_nothing_else_is_asked_for() {
    let desk = Desk::new(&["started"]);
    let panel = desk.started();
    panel.see(|s| assert_eq!((s.top.who, s.top.asked_who), (Who::Person, None)));
    desk.say("works");
    let asked = request(&panel);
    desk.talks().allow(WINDOW, PLACE, asked.number).unwrap();
    over(&panel, LastTurn::Done);
    assert_eq!(mode(&panel).as_deref(), Some("default"));
    assert_eq!(asked_for(&desk), [] as [Value; 0]);
}

#[test]
fn claude_by_itself_is_confirmed_before_the_first_word_and_does_not_stop_at_each_step() {
    let desk = Desk::new(&["started"]);
    let panel = by_itself(&desk);
    assert_eq!(asked_for(&desk), ["auto"]);
    let started: Value =
        serde_json::from_slice(&std::fs::read(desk.home().join("started.json")).unwrap()).unwrap();
    let all = started["arguments"].as_array().unwrap();
    assert!(all.windows(2).any(|two| two == [json!("--permission-mode"), json!("auto")]));
    desk.say("works");
    over(&panel, LastTurn::Done);
    panel.see(|s| assert!(!s.entries.iter().any(|e| matches!(e, Entry::Request(_)))));
    assert_eq!(mode(&panel).as_deref(), Some("auto"));
}

#[test]
fn what_it_still_asks_waits_for_the_person() {
    let desk = Desk::new(&[]);
    let panel = by_itself(&desk);
    desk.say("allow");
    let asked = request(&panel);
    assert_eq!(desk.standing().waiting, 1);
    assert_eq!(desk.record("control_response"), [] as [Value; 0], "somebody answered");
    desk.talks().refuse(WINDOW, PLACE, asked.number, "не").unwrap();
    over(&panel, LastTurn::Done);
    assert_eq!(state(&panel, asked.number), Waits::Declined);
}

#[test]
fn it_changes_in_the_same_conversation_and_program_in_both_directions() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    let number = desk.standing().conversation;
    approves(&desk, Who::Claude).unwrap();
    certain(&panel, Who::Claude);
    desk.say("works");
    over(&panel, LastTurn::Done);
    approves(&desk, Who::Person).unwrap();
    certain(&panel, Who::Person);
    desk.say("works");
    request(&panel);
    assert_eq!(asked_for(&desk), ["auto", "manual"]);
    assert_eq!(desk.standing().conversation, number);
    // Of one program: the first request of each is `initialize`.
    let all = desk.record("control_request");
    assert_eq!(all.iter().filter(|l| l["request"]["subtype"] == "initialize").count(), 1);
}

#[test]
fn it_does_not_change_in_the_middle_of_a_turn() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("allow");
    let asked = request(&panel);
    assert!(approves(&desk, Who::Claude).is_err());
    desk.talks().allow(WINDOW, PLACE, asked.number).unwrap();
    over(&panel, LastTurn::Done);
    panel.see(|s| assert_eq!((s.top.who, s.top.asked_who), (Who::Person, None)));
    assert_eq!(asked_for(&desk), [] as [Value; 0]);
}

#[test]
fn refused_in_the_conversation_the_person_approves_as_before() {
    let desk = Desk::new(&["no-auto"]);
    let panel = desk.started();
    approves(&desk, Who::Claude).unwrap();
    let words = "Cannot set permission mode to auto: auto mode unavailable for this model";
    panel.until("the refusal", |s| s.top.asked_who.is_none().then_some(()));
    assert!(has(&panel, &Own::StillAsks { words: words.into() }));
    certain(&panel, Who::Person);
    desk.say("works");
    request(&panel);
}

#[test]
fn refused_at_the_start_nothing_is_sent_until_the_person_chooses() {
    let desk = Desk::new(&["no-auto", "remembers"]);
    let panel = desk.open(WAITS);
    approves(&desk, Who::Claude).unwrap();
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    let Problem::NotByItself { words } = ended(&panel) else { panic!("another problem") };
    assert!(words.contains("unavailable for this model"), "{words}");
    assert!(desk.talks().say(WINDOW, PLACE, "works").is_err());
    // Once more the same, and the same answer.
    approves(&desk, Who::Claude).unwrap();
    ended(&panel);
    assert_eq!(texts(&desk), [] as [Value; 0]);
    approves(&desk, Who::Person).unwrap();
    certain(&panel, Who::Person);
    desk.say("works");
    request(&panel);
    assert_eq!(asked_for(&desk), ["auto", "auto"]);
}

/// The page: with another model it falls back to the mode that asks, and does not return by itself.
#[test]
fn left_in_the_middle_of_a_turn_it_goes_on_with_nothing_until_the_person_chooses() {
    let desk = Desk::new(&["remembers"]);
    let panel = by_itself(&desk);
    desk.say("loses-auto");
    assert_eq!(ended(&panel), Problem::Mode { mode: "default".into() });
    assert!(desk.talks().say(WINDOW, PLACE, "още").is_err());
    let number = desk.standing().conversation;
    approves(&desk, Who::Person).unwrap();
    certain(&panel, Who::Person);
    assert_eq!(desk.standing().conversation, number, "the conversation was lost");
    assert_eq!(texts(&desk), ["loses-auto"], "something was sent again");
}

#[test]
fn a_model_without_it_is_taken_first_and_then_the_person_chooses() {
    let desk = Desk::new(&["no-auto-haiku", "remembers"]);
    let panel = by_itself(&desk);
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    let haiku = Choice { model: Some("haiku".into()), effort: None };
    desk.talks().choose(WINDOW, PLACE, haiku).unwrap();
    assert_eq!(ended(&panel), Problem::Mode { mode: "default".into() });
    panel.see(|s| {
        assert_eq!(s.top.last, Some(LastTurn::Done), "the change of the model was cut");
        assert_eq!(s.top.choice.model.as_deref(), Some("haiku"));
    });
    approves(&desk, Who::Person).unwrap();
    certain(&panel, Who::Person);
    desk.say("още");
    over(&panel, LastTurn::Done);
    let model = panel.see(|s| s.top.conversation.as_ref().unwrap().model.clone());
    assert_eq!(model.as_deref(), Some("haiku"));
}

/// Any word of Claude Code about the mode is looked at, also one that comes by itself.
#[test]
fn a_mode_that_nobody_chose_ends_it_wherever_it_is_told() {
    for (who, kind, mode) in [
        (Who::Person, "status", "acceptEdits"),
        (Who::Person, "status", "auto"),
        (Who::Person, "init", "auto"),
        (Who::Claude, "status", "bypassPermissions"),
        (Who::Claude, "init", "dontAsk"),
        (Who::Claude, "init", "default"),
        (Who::Claude, "init", "of-a-later-version"),
    ] {
        let desk = Desk::new(&["play=say"]);
        desk.plays(&[json!({ "type": "system", "subtype": kind, "permissionMode": mode })]);
        let panel = desk.open(WAITS);
        approves(&desk, who).unwrap();
        desk.talks().start(WINDOW, PLACE, false).unwrap();
        certain(&panel, who);
        desk.say("x");
        assert_eq!(ended(&panel), Problem::Mode { mode: mode.into() }, "{who:?} {kind}");
        assert!(desk.talks().say(WINDOW, PLACE, "още").is_err());
    }
}

#[test]
fn when_it_does_not_go_back_to_the_person_it_is_ended_and_asks_from_the_next_start() {
    let desk = Desk::new(&["stays-auto", "remembers"]);
    let panel = by_itself(&desk);
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    approves(&desk, Who::Person).unwrap();
    assert_eq!(ended(&panel), Problem::Mode { mode: "auto".into() });
    panel.see(|s| assert_eq!(s.top.who, Who::Person));
    approves(&desk, Who::Person).unwrap();
    certain(&panel, Who::Person);
    desk.say("works");
    request(&panel);
}

#[test]
fn an_answer_that_does_not_come_is_said_and_either_choice_begins_again() {
    let desk = Desk::new(&["mute-mode", "remembers"]);
    let panel = desk.open(WAITS);
    approves(&desk, Who::Claude).unwrap();
    let begun = Instant::now();
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.until("that it is asked", |s| (s.top.asked_who == Some(Who::Claude)).then_some(()));
    let why = desk.talks().say(WINDOW, PLACE, "works").unwrap_err();
    assert!(why.contains("не е потвърдил"), "{why}");
    assert!(approves(&desk, Who::Person).is_err(), "two at once");
    panel.until("that it is late", |s| s.top.late.then_some(()));
    assert!(begun.elapsed() > Duration::from_secs(5), "a slow start is not late yet");
    // The program is not ended by that: it can still answer.
    panel.see(|s| assert_eq!((&s.top.server, &s.top.problem), (&Server::Alive, &None)));
    approves(&desk, Who::Person).unwrap();
    certain(&panel, Who::Person);
    panel.see(|s| assert!(!s.top.late));
    // The same when it is chosen in a conversation that runs: tried again, it starts again.
    for _ in 0..2 {
        approves(&desk, Who::Claude).unwrap();
        panel.until("that it is asked again", |s| {
            (s.top.asked_who == Some(Who::Claude) && !s.top.late).then_some(())
        });
        panel.until("that it is late again", |s| s.top.late.then_some(()));
    }
    approves(&desk, Who::Person).unwrap();
    certain(&panel, Who::Person);
    desk.say("works");
    request(&panel);
    assert_eq!(texts(&desk), ["works"]);
}

#[test]
fn the_choice_is_there_after_the_closing_and_seen_before_anything_starts() {
    let mut desk = Desk::new(&["remembers"]);
    let panel = by_itself(&desk);
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    for crash in [false, true] {
        if crash {
            desk.after_a_crash()
        } else {
            desk.again()
        }
        let panel = desk.open(WAITS);
        panel.see(|s| {
            assert_eq!((s.top.who, s.top.rests), (Who::Claude, Some(Rests::Returns)));
        });
    }
    let panel = desk.open(WAITS);
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    certain(&panel, Who::Claude);
    // Changed at rest: it is kept without a start.
    desk.again();
    let panel = desk.open(WAITS);
    approves(&desk, Who::Person).unwrap();
    panel.see(|s| assert!(matches!(s.top.server, Server::Ended { .. })));
    desk.again();
    desk.open(WAITS).see(|s| assert_eq!(s.top.who, Who::Person));
    assert!(!desk.on_disk("kept").contains("approves"));
}

#[test]
fn what_claude_code_stops_by_itself_stands_in_the_conversation() {
    let desk = Desk::new(&[]);
    let panel = by_itself(&desk);
    desk.say("blocked");
    over(&panel, LastTurn::Done);
    let why = "It would overwrite the history of others.".into();
    assert!(has(&panel, &Own::Blocked { tool: "Bash".into(), check: true, why }));
    panel.see(|s| assert!(s.top.notices.is_empty(), "{:?}", s.top.notices));
}

/// Also when „Claude сам“ and a model were kept from before.
#[test]
fn with_another_service_the_person_approves_always_and_no_model_of_claude_is_chosen() {
    let mut desk = Desk::new(&["remembers"]);
    let panel = by_itself(&desk);
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    desk.service = Some("Ollama".into());
    desk.again();
    let panel = desk.open(WAITS);
    assert!(approves(&desk, Who::Claude).unwrap_err().contains("винаги разрешаваш ти"));
    let opus = Choice { model: Some("opus".into()), effort: None };
    assert!(desk.talks().choose(WINDOW, PLACE, opus).is_err());
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    certain(&panel, Who::Person);
    assert!(approves(&desk, Who::Claude).is_err());
    panel.see(|s| {
        assert_eq!(s.top.service.as_deref(), Some("Ollama"));
        assert_eq!(s.top.choice, Choice::default());
    });
    // Of the person it can be said again.
    approves(&desk, Who::Person).unwrap();

    // Nor does the choice come with a new conversation, as it does with a login.
    desk.talks().close(WINDOW, PLACE);
    desk.talks().forget(WINDOW, PLACE).unwrap();
    desk.talks().will_approve(PLACE, Some(Who::Claude));
    let panel = desk.open(WAITS);
    panel.see(|s| assert_eq!(s.top.who, Who::Person));
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    certain(&panel, Who::Person);
}

#[test]
fn a_terminal_has_the_conversation_and_nothing_is_changed_here() {
    let desk = Desk::new(&["remembers"]);
    let panel = by_itself(&desk);
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    desk.talks().hand_over(WINDOW, PLACE).unwrap();
    assert!(approves(&desk, Who::Person).is_err());
    panel.see(|s| assert_eq!((s.top.who, s.top.turn), (Who::Claude, None::<Turn>)));
}

/// The window is closed, or the program ends suddenly, before Claude Code has answered.
#[test]
fn the_person_is_written_down_at_the_press() {
    for crash in [false, true] {
        let mut desk = Desk::new(&["mute-person", "remembers"]);
        let panel = by_itself(&desk);
        desk.say("здравей");
        over(&panel, LastTurn::Done);
        approves(&desk, Who::Person).unwrap();
        panel.see(|s| {
            assert_eq!((s.top.who, s.top.asked_who), (Who::Claude, Some(Who::Person)));
        });
        if crash {
            desk.after_a_crash()
        } else {
            desk.again()
        }
        desk.open(WAITS).see(|s| assert_eq!(s.top.who, Who::Person, "crash: {crash}"));
    }
}

/// The other way round it is „Claude сам“ only when Claude Code has confirmed it.
#[test]
fn claude_by_itself_is_not_written_down_before_it_is_confirmed() {
    let mut desk = Desk::new(&["mute-mode", "remembers"]);
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    approves(&desk, Who::Claude).unwrap();
    desk.again();
    desk.open(WAITS).see(|s| assert_eq!(s.top.who, Who::Person));
}

#[test]
fn a_new_conversation_in_the_same_place_keeps_the_choice_and_confirms_it() {
    let mut desk = Desk::new(&["remembers"]);
    let panel = by_itself(&desk);
    desk.say("първи");
    over(&panel, LastTurn::Done);
    let first = desk.standing().conversation;
    desk.talks().end(WINDOW, PLACE).unwrap();
    panel.until("the end", |s| matches!(s.top.server, Server::Ended { .. }).then_some(()));
    desk.talks().start(WINDOW, PLACE, true).unwrap();
    certain(&panel, Who::Claude);
    assert_eq!(asked_for(&desk), ["auto", "auto"]);
    // Nothing is said in the new one, so the disk has the first one: the choice is there too.
    approves(&desk, Who::Person).unwrap();
    certain(&panel, Who::Person);
    desk.again();
    let panel = desk.open(WAITS);
    panel.see(|s| {
        assert_eq!(s.top.who, Who::Person);
        assert_eq!(s.top.conversation.as_ref().map(|open| open.id.clone()), first);
        assert!(
            s.entries.iter().any(|e| matches!(e, Entry::Person { text, .. } if text == "първи"))
        );
    });
}

#[test]
fn the_mode_that_only_plans_is_shown_and_cuts_nothing() {
    for who in [Who::Person, Who::Claude] {
        let desk = Desk::new(&[]);
        let panel = desk.open(WAITS);
        approves(&desk, who).unwrap();
        desk.talks().start(WINDOW, PLACE, false).unwrap();
        certain(&panel, who);
        desk.say("plans");
        over(&panel, LastTurn::Done);
        assert_eq!(mode(&panel).as_deref(), Some("plan"));
        certain(&panel, who);
        desk.say("plan-over");
        over(&panel, LastTurn::Done);
        assert_eq!(
            mode(&panel).as_deref(),
            Some(if who == Who::Person { "default" } else { "auto" })
        );
        certain(&panel, who);
    }
}

#[test]
fn after_the_plan_the_mode_is_looked_at_as_always() {
    for (who, after) in
        [(Who::Person, "acceptEdits"), (Who::Person, "auto"), (Who::Claude, "default")]
    {
        let desk = Desk::new(&["play=say"]);
        let status =
            |mode| json!({ "type": "system", "subtype": "status", "permissionMode": mode });
        desk.plays(&[status("plan"), status(after)]);
        let panel = desk.open(WAITS);
        approves(&desk, who).unwrap();
        desk.talks().start(WINDOW, PLACE, false).unwrap();
        certain(&panel, who);
        desk.say("x");
        assert_eq!(ended(&panel), Problem::Mode { mode: after.into() }, "{who:?}");
    }
}

#[test]
fn what_works_in_the_background_ends_when_the_person_begins_to_approve() {
    let desk = Desk::new(&["remembers"]);
    let panel = by_itself(&desk);
    desk.say("background");
    over(&panel, LastTurn::Done);
    panel.see(|s| assert_eq!(s.top.background, 1, "what Claude Code runs for itself is counted"));
    // No turn works, and the window has to know that closing would cut something.
    assert_eq!((desk.standing().turn, desk.standing().background), (None, 1));
    desk.told("something works behind", |told| {
        told.now.as_ref().is_some_and(|now| now.background == 1)
    });
    let number = desk.standing().conversation;
    approves(&desk, Who::Person).unwrap();
    certain(&panel, Who::Person);
    assert!(has(&panel, &Own::Cut));
    panel.see(|s| assert_eq!(s.top.background, 0));
    assert_eq!(desk.standing().background, 0);
    assert_eq!(desk.standing().conversation, number, "the conversation was lost");
    desk.say("works");
    request(&panel);
    // Another program: the first was never asked to change.
    assert_eq!(asked_for(&desk), ["auto"]);
    let all = desk.record("control_request");
    assert_eq!(all.iter().filter(|l| l["request"]["subtype"] == "initialize").count(), 2);
}

/// To „Claude сам“ nothing that asks now can do more than it was allowed.
#[test]
fn what_works_in_the_background_goes_on_when_claude_begins_to_approve() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("background");
    over(&panel, LastTurn::Done);
    approves(&desk, Who::Claude).unwrap();
    certain(&panel, Who::Claude);
    panel.see(|s| assert_eq!(s.top.background, 1));
    assert!(!has(&panel, &Own::Cut));
}

#[test]
fn a_mode_that_claude_code_never_names_is_said_once() {
    for who in [Who::Person, Who::Claude] {
        let desk = Desk::new(&["no-name"]);
        let panel = desk.open(WAITS);
        approves(&desk, who).unwrap();
        desk.talks().start(WINDOW, PLACE, false).unwrap();
        certain(&panel, who);
        for text in ["здравей", "още"] {
            desk.say(text);
            over(&panel, LastTurn::Done);
        }
        let line = Entry::Own(Own::Unnamed { who });
        panel.see(|s| assert_eq!(s.entries.iter().filter(|e| **e == line).count(), 1));
    }
}

#[test]
fn a_terminal_can_know_who_approves_also_after_the_closing() {
    for who in [Who::Person, Who::Claude] {
        let mut desk = Desk::new(&["remembers"]);
        let panel = desk.open(WAITS);
        approves(&desk, who).unwrap();
        desk.talks().start(WINDOW, PLACE, false).unwrap();
        certain(&panel, who);
        desk.say("здравей");
        over(&panel, LastTurn::Done);
        let folder = desk.root.path().join("kept");
        assert_eq!((desk.talks().handed(PLACE), handed_from(&folder, PLACE)), (None, None));
        let number = desk.talks().hand_over(WINDOW, PLACE).unwrap();
        let is = Some((number, who));
        assert_eq!(desk.talks().handed(PLACE), is);
        assert_eq!(handed_from(&folder, PLACE), is);
        desk.again();
        assert_eq!(handed_from(&folder, PLACE), is);
        assert_eq!(handed_from(&folder, "another"), None);
    }
}

/// Nothing was chosen here for a conversation that began in a terminal.
#[test]
fn another_conversation_from_the_terminal_is_of_the_person() {
    const ANOTHER: &str = "00000000-0000-4000-8000-00000000000d";
    for closed in [false, true] {
        let mut desk = Desk::new(&["remembers"]);
        let mut panel = by_itself(&desk);
        desk.say("здравей");
        over(&panel, LastTurn::Done);
        let same = desk.talks().hand_over(WINDOW, PLACE).unwrap();
        *desk.number.lock().unwrap() = Some(same);
        desk.talks().take_back(WINDOW, PLACE).unwrap();
        panel.see(|s| assert_eq!(s.top.who, Who::Claude, "the same conversation"));
        desk.talks().hand_over(WINDOW, PLACE).unwrap();
        *desk.number.lock().unwrap() = Some(ANOTHER.into());
        if closed {
            desk.again();
            panel = desk.open(WAITS);
        }
        desk.talks().take_back(WINDOW, PLACE).unwrap();
        panel.see(|s| assert_eq!(s.top.who, Who::Person, "closed: {closed}"));
        desk.again();
        desk.open(WAITS).see(|s| assert_eq!(s.top.who, Who::Person));
        assert!(!desk.on_disk("kept").contains("approves"));
    }
}

/// The menu of the tab closes the conversation, forgets it, and opens the place again.
#[test]
fn a_new_conversation_from_outside_keeps_the_choice() {
    for who in [Who::Person, Who::Claude] {
        let mut desk = Desk::new(&["remembers"]);
        let panel = desk.open(WAITS);
        approves(&desk, who).unwrap();
        assert_eq!(desk.talks().approver(PLACE), Some(who), "nothing was said yet");
        desk.talks().start(WINDOW, PLACE, false).unwrap();
        certain(&panel, who);
        desk.say("здравей");
        over(&panel, LastTurn::Done);
        let folder = desk.root.path().join("kept");
        // From the conversation that is open, and from what is on the disk after a closing.
        let open = desk.talks().approver(PLACE);
        desk.again();
        assert_eq!(desk.talks().approver(PLACE), None);
        assert_eq!((open, kept_who(&folder, PLACE)), (Some(who), Some(who)));
        desk.talks().will_approve(PLACE, open);
        assert_eq!(desk.talks().approver(PLACE), Some(who));
        desk.talks().forget(WINDOW, PLACE).unwrap();
        let panel = desk.started();
        certain(&panel, who);
        desk.say("works");
        if who == Who::Person {
            request(&panel);
        } else {
            over(&panel, LastTurn::Done);
        }
        // It was for that one conversation.
        desk.talks().close(WINDOW, PLACE);
        desk.talks().forget(WINDOW, PLACE).unwrap();
        desk.open(WAITS).see(|s| assert_eq!(s.top.who, Who::Person));
    }
}

/// What is kept has its own answer, and a choice for a new one does not change it.
#[test]
fn a_choice_for_a_new_conversation_does_not_reach_a_kept_one() {
    let mut desk = Desk::new(&["remembers"]);
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    desk.again();
    desk.talks().will_approve(PLACE, Some(Who::Claude));
    desk.open(WAITS).see(|s| assert_eq!(s.top.who, Who::Person));
    assert_eq!(desk.talks().approver(PLACE), Some(Who::Person));
}

// ---- „ти“ in the middle of a turn ----

/// A turn of „Claude сам“ that stands still at a request until it is answered.
fn in_a_turn(desk: &Desk, text: &str) -> (Panel, Request) {
    let panel = by_itself(desk);
    desk.say(text);
    let asked = request(&panel);
    (panel, asked)
}

fn queue(desk: &Desk, text: &str) {
    let line = Line { text: text.into(), ..Line::default() };
    desk.talks().queue(WINDOW, PLACE, Message { line, ..Message::default() }).unwrap();
}

fn allow(desk: &Desk, asked: &Request) {
    desk.talks().allow(WINDOW, PLACE, asked.number).unwrap();
}

/// What stands there about it: who approves, whether „ти“ waits for the end of the turn.
fn kept(panel: &Panel) -> (Who, bool) {
    panel.see(|s| (s.top.who, s.top.after_turn))
}

fn held(panel: &Panel) -> Held {
    panel.until("that it stays", |s| s.top.queued.as_ref()?.held.clone())
}

/// The messages and the changes of who approves, in the order in which the program got them.
fn order(desk: &Desk) -> Vec<String> {
    let text = std::fs::read_to_string(desk.home().join("record.jsonl")).unwrap();
    let of = |line: &str| {
        let line: Value = serde_json::from_str(line).unwrap();
        let mode = line["request"]["mode"].as_str().map(Into::into);
        mode.or_else(|| line["message"]["content"].as_str().map(Into::into))
    };
    text.lines().filter_map(of).collect()
}

#[test]
fn the_person_pressed_in_a_turn_is_taken_at_its_end_and_before_the_queue() {
    let desk = Desk::new(&[]);
    let (panel, asked) = in_a_turn(&desk, "allow");
    queue(&desk, "works");
    approves(&desk, Who::Person).unwrap();
    approves(&desk, Who::Person).unwrap();
    assert_eq!(kept(&panel), (Who::Claude, true), "it waits, and that is said");
    assert_eq!(asked_for(&desk), ["auto"], "nothing is asked in the middle of the turn");
    allow(&desk, &asked);
    let next = panel.until("the question of the next turn", |s| {
        s.entries.iter().find_map(|e| match e {
            Entry::Request(r) if r.number != asked.number => Some(r.clone()),
            _ => None,
        })
    });
    assert_eq!(kept(&panel), (Who::Person, false));
    assert_eq!(order(&desk), ["auto", "allow", "manual", "works"]);
    allow(&desk, &next);
    over(&panel, LastTurn::Done);
    panel.see(|s| assert_eq!(s.top.queued, None));
}

#[test]
fn it_can_be_taken_back_until_the_turn_ends() {
    let mut desk = Desk::new(&["remembers"]);
    let (panel, asked) = in_a_turn(&desk, "allow");
    approves(&desk, Who::Person).unwrap();
    approves(&desk, Who::Claude).unwrap();
    assert_eq!(kept(&panel), (Who::Claude, false));
    allow(&desk, &asked);
    over(&panel, LastTurn::Done);
    desk.say("works");
    over(&panel, LastTurn::Done);
    assert_eq!(asked_for(&desk), ["auto"]);
    desk.again();
    desk.open(WAITS).see(|s| assert_eq!(s.top.who, Who::Claude));
}

#[test]
fn no_end_of_the_turn_loses_it() {
    for end in [LastTurn::Interrupted, LastTurn::Failed, LastTurn::Lost] {
        let desk = Desk::new(&["remembers"]);
        let text = if end == LastTurn::Failed { "allow-fail" } else { "allow" };
        let (panel, asked) = in_a_turn(&desk, text);
        queue(&desk, "после");
        approves(&desk, Who::Person).unwrap();
        match end {
            LastTurn::Interrupted => desk.talks().stop(WINDOW, PLACE).unwrap(),
            LastTurn::Failed => allow(&desk, &asked),
            _ => desk.talks().end(WINDOW, PLACE).unwrap(),
        }
        over(&panel, end);
        held(&panel);
        panel.until("that the person approves", |s| {
            (s.top.who == Who::Person && s.top.asked_who.is_none()).then_some(())
        });
        assert_eq!(kept(&panel), (Who::Person, false), "{end:?}");
        if end == LastTurn::Lost {
            desk.talks().start(WINDOW, PLACE, false).unwrap();
        }
        certain(&panel, Who::Person);
        assert_eq!(texts(&desk).len(), 1, "{end:?}: the queue went on");
        desk.say("works");
        request(&panel);
    }
}

#[test]
fn closed_before_the_end_of_the_turn_the_person_approves() {
    for crash in [false, true] {
        let mut desk = Desk::new(&["remembers"]);
        let (_panel, _) = in_a_turn(&desk, "allow");
        approves(&desk, Who::Person).unwrap();
        if crash {
            desk.after_a_crash()
        } else {
            desk.again()
        }
        desk.open(WAITS).see(|s| {
            assert_eq!((s.top.who, s.top.after_turn), (Who::Person, false), "crash: {crash}");
        });
    }
}

#[test]
fn claude_by_itself_is_never_kept_for_later() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("allow");
    let asked = request(&panel);
    let why = approves(&desk, Who::Claude).unwrap_err();
    assert!(why.contains("след края на хода"), "{why}");
    assert_eq!(kept(&panel), (Who::Person, false));
    allow(&desk, &asked);
    over(&panel, LastTurn::Done);
    assert_eq!(asked_for(&desk), [] as [Value; 0]);
}

#[test]
fn not_confirmed_the_queue_waits_and_says_why() {
    // It never answers, and it refuses.
    for mode in ["mute-person", "stays-auto"] {
        let desk = Desk::new(&[mode, "remembers"]);
        let (panel, asked) = in_a_turn(&desk, "allow");
        queue(&desk, "works");
        approves(&desk, Who::Person).unwrap();
        allow(&desk, &asked);
        let Held::Refused { why } = held(&panel) else { panic!("{mode}: held for another reason") };
        assert!(why.contains("не е потвърдил"), "{mode}: {why}");
        panel.see(|s| assert!(s.top.late || s.top.problem.is_some(), "{mode}: nothing is said"));
        assert_eq!(texts(&desk), ["allow"], "{mode}");
        // Of the two choices the one that asks: it begins again, and the message still waits.
        if mode == "stays-auto" {
            ended(&panel);
        }
        approves(&desk, Who::Person).unwrap();
        certain(&panel, Who::Person);
        held(&panel);
        assert_eq!(texts(&desk), ["allow"], "{mode}");
    }
}

/// As with a press between two turns: whether that hears of the change nobody says.
#[test]
fn with_something_in_the_background_it_begins_again_and_then_the_queue_goes() {
    let desk = Desk::new(&["remembers"]);
    let panel = by_itself(&desk);
    desk.say("background");
    over(&panel, LastTurn::Done);
    desk.say("allow");
    let asked = request(&panel);
    queue(&desk, "works");
    approves(&desk, Who::Person).unwrap();
    panel.see(|s| assert_eq!(s.top.background, 1, "nothing is cut in the middle of the turn"));
    allow(&desk, &asked);
    panel.until("the question of the next turn", |s| {
        let of = |e: &&Entry| matches!(e, Entry::Request(r) if r.number != asked.number);
        s.entries.iter().find(of).map(|_| ())
    });
    assert_eq!((kept(&panel), has(&panel, &Own::Cut)), ((Who::Person, false), true));
    assert_eq!(order(&desk), ["auto", "background", "allow", "works"]);
    let all = desk.record("control_request");
    assert_eq!(all.iter().filter(|l| l["request"]["subtype"] == "initialize").count(), 2);
}

/// The message leaves the queue in the moment of the press. Either it has begun, and then it is a
/// turn like any other, or the person approves first. It is never held for the change, and nothing
/// is written without a question after „ти“ was taken.
#[test]
fn pressed_when_the_message_of_the_queue_begins_nothing_is_lost() {
    for round in 0..12 {
        let desk = Desk::new(&[]);
        let panel = desk.open_with(WAITS, {
            let talks = Arc::downgrade(desk.talks());
            let pressed = AtomicBool::new(false);
            move |update| {
                let queued = update.top.as_ref().and_then(|top| top.queued.as_ref());
                let goes = queued.is_some_and(|one| one.goes);
                if goes && !pressed.swap(true, Ordering::SeqCst) {
                    let talks = talks.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_micros(300 * round));
                        talks.upgrade().unwrap().approves(WINDOW, PLACE, Who::Person).unwrap();
                    });
                }
            }
        });
        approves(&desk, Who::Claude).unwrap();
        desk.talks().start(WINDOW, PLACE, false).unwrap();
        certain(&panel, Who::Claude);
        desk.say("allow");
        let asked = request(&panel);
        queue(&desk, "works");
        allow(&desk, &asked);
        panel.until("that the person approves", |s| {
            (s.top.who == Who::Person && s.top.asked_who.is_none()).then_some(())
        });
        panel.until("that the message has left", |s| s.top.queued.is_none().then_some(()));
        // It has left when it is handed over; the stand-in writes it down when it reads it.
        let since = Instant::now();
        while order(&desk).len() < 4 && since.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(5));
        }
        let all = order(&desk);
        if all == ["auto", "allow", "manual", "works"] {
            request(&panel);
        } else {
            assert_eq!(all, ["auto", "allow", "works", "manual"], "round {round}");
            over(&panel, LastTurn::Done);
        }
    }
}

/// Claude Code begins the next turn by itself, in the same moment in which the first one ends.
#[test]
fn a_next_turn_that_begins_at_once_does_not_put_it_off() {
    let desk = Desk::new(&[]);
    let (panel, asked) = in_a_turn(&desk, "allow-allow");
    approves(&desk, Who::Person).unwrap();
    allow(&desk, &asked);
    panel.until("the person, and the next turn still works", |s| {
        let person = s.top.who == Who::Person && s.top.asked_who.is_none();
        (person && s.top.turn.is_some() && s.top.waiting == 1).then_some(())
    });
    assert_eq!(kept(&panel), (Who::Person, false));
    let next = request(&panel);
    allow(&desk, &next);
    over(&panel, LastTurn::Done);
}
