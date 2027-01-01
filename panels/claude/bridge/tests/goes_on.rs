//! A conversation that goes on: after the closing, with pictures and files, with another model,
//! after a message that waited, and with a terminal in between. As in `bridge.rs`, only the
//! stand-in is started, and no test looks at a state after a wait of fixed length.

mod common;

use common::*;
use desk_claude_talk::{
    Choice, Command, Entry, Held, LastTurn, Letter, Limit, Line, Message, Named, Opening, Own,
    Picture, Problem, Queued, Rests, Sent, Server, Talks, Trusted, Turn, Waits, Who, kept_who,
};
use desk_talk::above::Goes;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

/// A PNG of one point, whole.
const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

const WAITS: Opening = Opening { waits: true, keep: true };

fn alive(panel: &Panel) {
    panel.until("the program", |s| (s.top.server == Server::Alive).then_some(()));
}

/// The words of the persons in the order in which the program got them, without the pictures.
fn sent(desk: &Desk) -> Vec<Value> {
    desk.record("user").iter().map(|line| line["message"]["content"].clone()).collect()
}

/// The program is there a moment before it has written them down.
fn arguments(desk: &Desk) -> Vec<String> {
    let read = || {
        let started = std::fs::read(desk.home().join("started.json")).ok()?;
        serde_json::from_slice::<Value>(&started).ok()
    };
    let wait = |_: &i32| std::thread::sleep(std::time::Duration::from_millis(20));
    let started = (0..500).inspect(wait).find_map(|_| read()).expect("no started.json");
    serde_json::from_value(started["arguments"].clone()).unwrap()
}

fn after<'a>(all: &'a [String], name: &str) -> Option<&'a str> {
    all.iter().position(|a| a == name).map(|at| &*all[at + 1])
}

/// One conversation with a turn that ended well, and the window opened again. Gives its number.
fn kept(desk: &mut Desk) -> String {
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    let id = desk.standing().conversation.unwrap();
    desk.again();
    id
}

// ---- Going on ----

#[test]
fn a_kept_conversation_goes_on_after_a_press_and_not_before() {
    let mut desk = Desk::new(&["remembers", "started"]);
    let id = kept(&mut desk);
    std::fs::remove_file(desk.home().join("started.json")).unwrap();
    // Also a place that would start at once, and also when its panel comes back.
    for how in [Opening::default(), WAITS] {
        let panel = desk.open(how);
        panel.see(|s| {
            assert_eq!((s.top.rests, s.top.earlier.is_some()), (Some(Rests::Returns), true));
            assert!(matches!(s.top.server, Server::Ended { .. }));
        });
    }
    assert!(desk.talks().say(WINDOW, PLACE, "още").is_err());
    assert!(!desk.home().join("started.json").exists(), "it started without a press");

    let panel = desk.open(WAITS);
    let before = panel.see(|s| s.entries.clone());
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    // Claude Code gave it back, and that is told once.
    panel.until("that it came back", |s| {
        (s.top.earlier.is_none() && s.entries.len() == before.len() + 1).then_some(())
    });
    panel.see(|s| {
        assert_eq!(s.entries[..before.len()], before[..]);
        assert_eq!(s.entries.last(), Some(&Entry::Returned { turns: 1 }));
        assert_eq!((s.top.rests, &s.top.server), (None, &Server::Alive));
    });
    assert_eq!(after(&arguments(&desk), "--resume"), Some(&*id));
    assert_eq!(sent(&desk), ["здравей"], "what was kept was sent again");
    desk.say("още");
    over(&panel, LastTurn::Done);
    assert_eq!(sent(&desk), ["здравей", "още"]);
    assert_eq!(desk.standing().conversation, Some(id));
    let returned = |e: &&Entry| matches!(e, Entry::Returned { .. });
    panel.see(|s| assert_eq!(s.entries.iter().filter(returned).count(), 1));

    // And once more, with all of it.
    desk.again();
    let again = desk.open(WAITS);
    again.see(|s| assert_eq!(s.top.rests, Some(Rests::Returns)));
    assert_eq!(answers(&again), said(&["You wrote: здравей", "You wrote: още"]));
}

/// The conversation that is kept here goes to another computer and comes back as one of its own, as
/// `desk-parcel` writes it: with a line at the end, and with a number that nobody here may ask for.
/// `more` was said on the other computer.
fn brought(desk: &Desk, knows: bool, more: &[Entry]) -> Vec<Entry> {
    put_line(desk, Entry::Brought { knows, turns: 0, given: false, whole: false }, more)
}

fn put_line(desk: &Desk, line: Entry, more: &[Entry]) -> Vec<Entry> {
    let form = desk_talk::kept::Form { name: "claude", first: "desk-claude-kept 1" };
    let files = desk_talk::kept::Files::of(&desk.root.path().join("kept"), PLACE, form).unwrap();
    let kept = files.read::<Value, Value, Own>().unwrap().unwrap();
    let (mut head, mut entries) = (kept.head, kept.entries);
    head.open["id"] = FOREIGN.into();
    entries.extend_from_slice(more);
    entries.push(line);
    files.write(&desk_talk::kept::body(head, &entries)).unwrap();
    entries
}

const FOREIGN: &str = "00000000-0000-4000-8000-00000000000f";

/// Who approves is chosen on this computer: another one says nothing about it.
#[test]
fn a_text_of_another_computer_does_not_bring_who_approves() {
    let mut desk = Desk::new(&["remembers"]);
    let panel = desk.started();
    desk.talks().approves(WINDOW, PLACE, Who::Claude).unwrap();
    panel.until("the change", |s| (s.top.who == Who::Claude).then_some(()));
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    desk.shut();
    assert!(desk.on_disk("kept").contains(r#""approves":"claude""#));
    let folder = desk.root.path().join("kept");
    assert_eq!(kept_who(&folder, PLACE), Some(Who::Claude));
    brought(&desk, false, &[]);
    // „Нов разговор“ asks so, without opening it.
    assert_eq!(kept_who(&folder, PLACE), None);
    desk.again();
    desk.open(WAITS).see(|s| {
        assert!(s.top.earlier.as_ref().unwrap().brought);
        assert_eq!(s.top.who, Who::Person);
    });
}

/// One of the other computer: its number is not asked for, and its text is not lost at the new
/// start.
#[test]
fn a_text_of_another_computer_stays_above_the_new_conversation() {
    let mut desk = Desk::new(&["remembers", "started"]);
    let here = kept(&mut desk);
    let was = brought(&desk, false, &[]);
    let on_disk = desk.on_disk("kept");
    std::fs::remove_file(desk.home().join("started.json")).unwrap();
    // Also a place that would start at once.
    for how in [Opening::default(), WAITS] {
        desk.open(how).see(|s| {
            assert_eq!((&s.entries, s.top.rests), (&was, Some(Rests::New)));
            assert!(s.top.earlier.as_ref().unwrap().brought && s.top.conversation.is_none());
        });
    }
    assert!(!desk.home().join("started.json").exists(), "it started without a press");
    assert!(desk.talks().hand_over(WINDOW, PLACE).is_err(), "there is nothing for a terminal");

    // Nothing was said in the new one yet: the text is on the disk as it came.
    let panel = desk.open(WAITS);
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    alive(&panel);
    panel.see(|s| assert_eq!((&s.entries, &s.top.earlier, s.top.rests), (&was, &None, None)));
    assert_eq!(after(&arguments(&desk), "--resume"), None);
    assert_eq!(desk.standing().conversation, None);
    desk.again();
    assert_eq!(desk.on_disk("kept"), on_disk);

    let panel = desk.open(WAITS);
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    alive(&panel);
    desk.say("оттук");
    over(&panel, LastTurn::Done);
    let number = desk.standing().conversation.unwrap();
    assert!(number != here && number != FOREIGN);
    let all = panel.see(|s| s.entries.clone());
    assert_eq!(all[..was.len()], was);
    assert_eq!(answers(&panel), said(&["You wrote: здравей", "You wrote: оттук"]));

    // After the next closing the new one goes on, with all of it above.
    desk.again();
    *desk.number.lock().unwrap() = Some(number.clone());
    let panel = desk.open(WAITS);
    panel.see(|s| {
        assert_eq!((&s.entries, s.top.rests), (&all, Some(Rests::Returns)));
        assert!(!s.top.earlier.as_ref().unwrap().brought);
    });
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.until("that it came back", |s| (s.entries.len() == all.len() + 1).then_some(()));
    panel.see(|s| {
        assert_eq!(s.entries[..all.len()], all);
        assert_eq!(s.entries.last(), Some(&Entry::Returned { turns: 1 }));
    });
    assert_eq!(after(&arguments(&desk), "--resume"), Some(&*number));
}

/// By a tick at the first message Claude gets the text too. The page shows only what the person
/// wrote, and nobody can give it twice.
#[test]
fn the_text_of_another_computer_goes_with_the_first_message_when_the_person_says_so() {
    let mut desk = Desk::new(&["remembers", "started"]);
    kept(&mut desk);
    let was = brought(&desk, false, &[]);
    let gives = |text: &str| Letter { above: true, ..letter(text, vec![], vec![]) };
    let panel = desk.open(WAITS);
    panel.see(|s| assert_eq!(s.top.above, None));
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    alive(&panel);
    let all = Some(Goes { goes: 2, of: 2 });
    panel.see(|s| assert_eq!(s.top.above, all));

    // A command is no message: it goes without the text, and the text can still go.
    let before = sent(&desk).len();
    assert!(desk.talks().say_with(WINDOW, PLACE, gives("/model opus")).is_err());
    assert_eq!(sent(&desk).len(), before);
    desk.say("/model opus");
    over(&panel, LastTurn::Done);
    panel.see(|s| assert_eq!(s.top.above, all));

    desk.talks().say_with(WINDOW, PLACE, gives("оттук")).unwrap();
    over(&panel, LastTurn::Done);
    let told = sent(&desk).last().unwrap().as_str().unwrap().to_owned();
    assert!(told.starts_with("оттук\n\n<earlier-conversation-0>\n"), "{told}");
    assert!(told.contains("[Person]\nздравей\n\n[Answer]\nYou wrote: здравей"), "{told}");
    panel.see(|s| {
        assert_eq!(s.top.above, None);
        assert_eq!(s.entries[..was.len() - 1], was[..was.len() - 1]);
        let line = Entry::Brought { knows: false, turns: 0, given: true, whole: false };
        assert_eq!(s.entries[was.len() - 1], line);
        let shown = |e: &&Entry| matches!(e, Entry::Person { text, .. } if text == "оттук");
        assert_eq!(s.entries.iter().filter(shown).count(), 1);
    });
    assert!(desk.talks().say_with(WINDOW, PLACE, gives("пак")).is_err());

    // The line is on the disk as it stands, and after the closing nothing is offered.
    let entries = panel.see(|s| s.entries.clone());
    desk.again();
    let panel = desk.open(WAITS);
    panel.see(|s| assert_eq!(s.entries, entries));
}

/// Nothing goes without the tick, and then it is not offered any more.
#[test]
fn without_the_tick_the_message_goes_as_it_was_written() {
    let mut desk = Desk::new(&["remembers"]);
    kept(&mut desk);
    brought(&desk, false, &[]);
    let panel = desk.open(WAITS);
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    alive(&panel);
    desk.say("оттук");
    over(&panel, LastTurn::Done);
    assert_eq!(sent(&desk).last().unwrap(), "оттук");
    panel.see(|s| assert_eq!(s.top.above, None));
}

/// Claude Code ended before anything was said, and is started again in the same window.
#[test]
fn the_text_of_another_computer_stays_when_claude_code_ends_before_the_first_message() {
    let mut desk = Desk::new(&["remembers"]);
    kept(&mut desk);
    let was = brought(&desk, false, &[]);
    let panel = desk.open(WAITS);
    for _ in 0..2 {
        desk.talks().start(WINDOW, PLACE, false).unwrap();
        alive(&panel);
        panel.see(|s| {
            assert_eq!(s.entries, was);
            assert_eq!(s.top.above, Some(Goes { goes: 2, of: 2 }));
        });
        desk.talks().end(WINDOW, PLACE).unwrap();
        panel.until("the end", |s| matches!(s.top.server, Server::Ended { .. }).then_some(()));
    }
}

/// The session was here before: it keeps its own number, and Claude Code knows only its own part.
#[test]
fn a_session_that_took_a_text_of_another_computer_goes_on_with_its_own_number() {
    let mut desk = Desk::new(&["remembers", "started"]);
    let id = kept(&mut desk);
    let there =
        Entry::Answer { text: "казано на другия".into(), finished: true, by: None };
    let was = brought(&desk, true, &[there]);
    *desk.number.lock().unwrap() = Some(id.clone());
    // Also when nothing was said between two closings.
    for _ in 0..2 {
        let panel = desk.open(WAITS);
        panel.see(|s| {
            assert_eq!((&s.entries, s.top.rests), (&was, Some(Rests::Returns)));
            assert!(s.top.earlier.as_ref().unwrap().brought);
        });
        desk.talks().start(WINDOW, PLACE, false).unwrap();
        panel.until("that it came back", |s| {
            (s.top.server == Server::Alive && s.top.earlier.is_none()).then_some(())
        });
        // The line says already what a return would say.
        panel.see(|s| assert_eq!(s.entries, was));
        assert_eq!(after(&arguments(&desk), "--resume"), Some(&*id));
        desk.again();
    }
    let panel = desk.open(WAITS);
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    alive(&panel);
    desk.say("и тук");
    over(&panel, LastTurn::Done);
    assert_eq!(desk.standing().conversation, Some(id));
    panel.see(|s| assert_eq!(s.entries[..was.len()], was));
}

const WHOLE: Entry = Entry::Brought { knows: true, turns: 0, given: false, whole: true };

/// Its record came too: the same conversation goes on, and nothing is offered to be given.
#[test]
fn a_conversation_whose_record_came_goes_on_and_is_known_whole() {
    let mut desk = Desk::new(&["remembers", "started"]);
    let id = kept(&mut desk);
    let was = put_line(&desk, WHOLE, &[]);
    *desk.number.lock().unwrap() = Some(id.clone());
    for _ in 0..2 {
        let panel = desk.open(WAITS);
        panel.see(|s| assert_eq!((&s.entries, s.top.rests), (&was, Some(Rests::Returns))));
        desk.talks().start(WINDOW, PLACE, false).unwrap();
        panel.until("that it came back", |s| {
            (s.top.server == Server::Alive && s.top.earlier.is_none()).then_some(())
        });
        panel.see(|s| assert_eq!((&s.entries, s.top.above), (&was, None)));
        assert_eq!(after(&arguments(&desk), "--resume"), Some(&*id));
        desk.again();
    }
}

/// Claude Code of this computer did not take the record: the text stays, a new conversation begins
/// under it, and the text can be given to that one.
#[test]
fn when_a_record_that_came_is_not_taken_the_text_can_still_be_given() {
    let mut desk = Desk::new(&["remembers"]);
    let id = kept(&mut desk);
    let was = put_line(&desk, WHOLE, &[]);
    *desk.number.lock().unwrap() = Some(id.clone());
    std::fs::remove_file(desk.home().join("talks.txt")).unwrap();
    let panel = desk.open(WAITS);
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.until("the problem", |s| (s.top.problem == Some(Problem::Gone)).then_some(()));
    panel.see(|s| assert_eq!(s.entries, was));
    desk.talks().start(WINDOW, PLACE, true).unwrap();
    alive(&panel);
    panel.see(|s| {
        let (line, text) = s.entries.split_last().unwrap();
        assert_eq!(text, &was[..was.len() - 1]);
        assert_eq!(*line, Entry::Brought { knows: false, turns: 0, given: false, whole: false });
        assert_eq!(s.top.above, Some(Goes { goes: 2, of: 2 }));
    });
    let gives = Letter { above: true, ..letter("оттук", vec![], vec![]) };
    desk.talks().say_with(WINDOW, PLACE, gives).unwrap();
    over(&panel, LastTurn::Done);
    let told = sent(&desk).last().unwrap().as_str().unwrap().to_owned();
    assert!(told.contains("[Person]\nздравей"), "{told}");
    assert_ne!(desk.standing().conversation, Some(id));
}

/// A new one that the person asks for is empty, as always.
#[test]
fn a_new_conversation_in_its_place_leaves_the_text_of_another_computer() {
    let mut desk = Desk::new(&["remembers", "started"]);
    kept(&mut desk);
    brought(&desk, false, &[]);
    let panel = desk.open(WAITS);
    desk.talks().start(WINDOW, PLACE, true).unwrap();
    alive(&panel);
    panel.see(|s| assert_eq!(s.entries, []));
}

#[test]
fn a_conversation_that_claude_code_no_longer_has_is_told_in_plain_words() {
    let mut desk = Desk::new(&["remembers"]);
    let id = kept(&mut desk);
    std::fs::remove_file(desk.home().join("talks.txt")).unwrap();
    let panel = desk.open(WAITS);
    let before = panel.see(|s| s.entries.clone());
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.until("the problem", |s| (s.top.problem == Some(Problem::Gone)).then_some(()));
    panel.see(|s| {
        // What was read stays, and nowhere is it a sudden end.
        assert_eq!(s.entries, before);
        assert!(s.top.earlier.is_some());
        assert_eq!((s.top.last, s.top.why, s.top.turn), (None, None, None));
        let quiet = Server::Ended { code: Some(1), asked: true, last_words: String::new() };
        assert_eq!(s.top.server, quiet);
    });
    // It is not tried again by a press of the same button, and a new one is offered.
    assert!(desk.talks().start(WINDOW, PLACE, false).is_err());
    desk.talks().start(WINDOW, PLACE, true).unwrap();
    panel.until("the new one", |s| {
        (s.top.server == Server::Alive && s.entries.is_empty()).then_some(())
    });
    desk.say("отначало");
    over(&panel, LastTurn::Done);
    assert_ne!(desk.standing().conversation, Some(id));
    let bad = |t: &desk_claude_talk::Told| {
        t.why.is_some()
            || t.now
                .as_ref()
                .is_some_and(|n| matches!(n.server, Server::Ended { asked: false, .. }))
    };
    assert!(!desk.told.lock().unwrap().iter().any(bad), "it was told as a failure");
}

/// The person can be quicker than the answer of Claude Code.
#[test]
fn a_message_to_a_conversation_that_is_gone_was_not_received() {
    let mut desk = Desk::new(&["remembers", "slow-start"]);
    kept(&mut desk);
    std::fs::remove_file(desk.home().join("talks.txt")).unwrap();
    let panel = desk.open(WAITS);
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    alive(&panel);
    desk.say("бързо");
    panel.until("the problem", |s| (s.top.problem == Some(Problem::Gone)).then_some(()));
    panel.see(|s| {
        let Some(Entry::Person { sent, .. }) = s.entries.last() else { panic!("{:#?}", s.entries) };
        assert!(matches!(sent, Sent::Refused { .. }), "{sent:?}");
        assert_eq!((s.top.last, s.top.turn), (None, None));
    });
}

#[test]
fn a_kept_conversation_asks_about_the_folder_as_a_first_start_does() {
    let mut desk = Desk::new(&["remembers", "started"]);
    let id = kept(&mut desk);
    std::fs::remove_file(desk.home().join("started.json")).unwrap();
    std::fs::remove_file(desk.root.path().join("trusted")).unwrap();
    desk.again();
    let panel = desk.open(WAITS);
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.see(|s| assert!(s.top.asks_trust.is_some()));
    assert!(!desk.home().join("started.json").exists());
    desk.talks().trust(WINDOW, PLACE, false).unwrap();
    panel.see(|s| assert_eq!(s.top.rests, Some(Rests::Returns)));
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    desk.talks().trust(WINDOW, PLACE, true).unwrap();
    // The "yes" goes on with the same conversation and does not begin a new one.
    panel.until("that it came back", |s| s.top.earlier.is_none().then_some(()));
    panel.see(|s| assert_eq!(s.entries.last(), Some(&Entry::Returned { turns: 1 })));
    assert_eq!(after(&arguments(&desk), "--resume"), Some(&*id));
}

#[test]
fn a_program_that_ended_can_go_on_with_the_same_conversation() {
    let desk = Desk::new(&["remembers", "started"]);
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    let id = desk.standing().conversation.unwrap();
    desk.say("crash");
    over(&panel, LastTurn::Lost);
    let count = panel.see(|s| s.entries.len());
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.until("that it came back", |s| {
        matches!(s.entries.last(), Some(Entry::Returned { .. })).then_some(())
    });
    panel.see(|s| assert_eq!(s.entries.len(), count + 1));
    assert_eq!(after(&arguments(&desk), "--resume"), Some(&*id));
    assert_eq!(sent(&desk), ["здравей", "crash"]);
}

#[test]
fn a_conversation_in_which_nothing_was_said_begins_anew() {
    let desk = Desk::new(&["remembers", "started"]);
    let panel = desk.started();
    desk.talks().end(WINDOW, PLACE).unwrap();
    panel.until("the end", |s| matches!(s.top.server, Server::Ended { .. }).then_some(()));
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    alive(&panel);
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    assert_eq!(after(&arguments(&desk), "--resume"), None);
}

// ---- Pictures and files ----

fn picture(name: &str, url: String) -> Picture {
    Picture { name: name.into(), url }
}

fn letter(text: &str, pictures: Vec<Picture>, files: Vec<Named>) -> Letter {
    Letter { text: text.into(), pictures, files, ..Letter::default() }
}

#[test]
fn a_picture_goes_with_its_message() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    let one = picture("снимка.png", format!("data:image/png;base64,{PNG}"));
    desk.talks().say_with(WINDOW, PLACE, letter("Какво е?", vec![one], vec![])).unwrap();
    over(&panel, LastTurn::Done);
    assert_eq!(
        sent(&desk),
        [json!([
            { "type": "text", "text": "Какво е?" },
            { "type": "image", "source":
                { "type": "base64", "media_type": "image/png", "data": PNG } },
        ])]
    );
    panel.see(|s| {
        let Entry::Person { pictures, .. } = &s.entries[0] else { panic!() };
        assert_eq!(pictures, &["снимка.png"]);
    });
}

#[test]
fn a_picture_that_is_refused_sends_nothing() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    let png = || picture("а.png", format!("data:image/png;base64,{PNG}"));
    let wide = {
        // The same head with a width of 9000 points.
        let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        bytes.extend(9000u32.to_be_bytes());
        bytes.extend(1u32.to_be_bytes());
        bytes.extend([8; 7]);
        base64(&bytes)
    };
    for (bad, word) in [
        (vec![picture("а.bmp", format!("data:image/bmp;base64,{PNG}"))], "PNG"),
        (vec![picture("а.gif", format!("data:image/gif;base64,{PNG}"))], "а.gif"),
        (vec![picture("а.png", "data:image/png;base64,AAAA".into())], "а.png"),
        (vec![picture("а.png", "C:\\снимка.png".into())], "PNG"),
        (vec![png(), picture("дълга.png", format!("data:image/png;base64,{wide}"))], "8000"),
        ((0..21).map(|_| png()).collect(), "20"),
    ] {
        let why = desk.talks().say_with(WINDOW, PLACE, letter("x", bad, vec![])).unwrap_err();
        assert!(why.contains(word), "{word}: {why}");
        assert!(!why.contains(&PNG[..20]), "the bytes are in the error");
    }
    panel.see(|s| assert_eq!((s.entries.len(), s.top.turn), (0, None)));
    desk.say("край");
    over(&panel, LastTurn::Done);
    assert_eq!(sent(&desk), ["край"]);
}

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for three in bytes.chunks(3) {
        let n = (0..3).fold(0, |n, i| n << 8 | u32::from(*three.get(i).unwrap_or(&0)));
        for i in 0..4 {
            let sign = char::from(LETTERS[(n >> (18 - 6 * i)) as usize & 63]);
            out.push(if i <= three.len() { sign } else { '=' });
        }
    }
    out
}

fn project(desk: &Desk) {
    let at = desk.root.path().join("project");
    for (name, text) in [
        ("бележки.md", "1"),
        ("под папка/Бележки втори.md", "2"),
        ("src/main.rs", "3"),
        ("node_modules/бележки.js", "4"),
        (".git/бележки", "5"),
        (".env", "KEY=1"),
    ] {
        let path = at.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    std::fs::write(desk.root.path().join("бележки отвън.md"), "6").unwrap();
}

#[test]
fn files_are_found_in_the_project_and_nowhere_else() {
    let desk = Desk::new(&[]);
    project(&desk);
    desk.started();
    let found = |letters: &str| {
        let all = desk.talks().find_files(WINDOW, PLACE, letters).unwrap();
        assert!(!all.more);
        all.files.into_iter().map(|one| one.path).collect::<Vec<_>>()
    };
    assert_eq!(
        found("БЕЛЕЖ"),
        ["бележки.md", "под папка/Бележки втори.md", "node_modules/бележки.js"]
    );
    assert_eq!(found("src/ma"), ["src/main.rs"]);
    assert_eq!(found("отвън"), [] as [&str; 0]);
    assert_eq!(found("env"), [] as [&str; 0]);
    assert_eq!(found(".."), [] as [&str; 0]);
    let whole = |path: &str| {
        let one = desk.talks().name_file(WINDOW, PLACE, path)?;
        Ok::<_, String>(one.path)
    };
    assert_eq!(whole("src\\main.rs").unwrap(), "src/main.rs");
    for bad in ["../бележки отвън.md", ".env", ".git/бележки", "няма.md", "C:\\Windows\\win.ini"]
    {
        assert!(whole(bad).is_err(), "{bad}");
    }
}

#[test]
fn a_file_goes_as_an_at_and_its_path() {
    let desk = Desk::new(&[]);
    project(&desk);
    let panel = desk.started();
    let named =
        |at: usize, name: &str, path: &str| Named { at, name: name.into(), path: path.into() };
    let text = "Виж @main.rs, и @Бележки втори.md";
    let files = vec![
        named(4, "main.rs", "src/main.rs"),
        named(16, "Бележки втори.md", "под папка/Бележки втори.md"),
    ];
    desk.talks().say_with(WINDOW, PLACE, letter(text, vec![], files)).unwrap();
    over(&panel, LastTurn::Done);
    assert_eq!(sent(&desk), ["Виж @src/main.rs , и @\"под папка/Бележки втори.md\""]);
    panel.see(|s| {
        let Entry::Person { text: shown, files, .. } = &s.entries[0] else { panic!() };
        assert_eq!(shown, text);
        assert!(files[0].ends_with("src\\main.rs"), "{files:?}");
    });
    // One that is gone meanwhile, and one outside.
    for path in ["няма.md", "../бележки отвън.md"] {
        let bad = letter("@x", vec![], vec![named(0, "x", path)]);
        assert!(desk.talks().say_with(WINDOW, PLACE, bad).is_err());
    }
    assert_eq!(sent(&desk).len(), 1);
}

#[test]
fn a_picture_of_the_project_is_given_and_another_file_is_not() {
    let desk = Desk::new(&[]);
    project(&desk);
    desk.started();
    let png = b"\x89PNG\r\n\x1a\nrest";
    std::fs::write(desk.root.path().join("project/а.png"), png).unwrap();
    std::fs::write(desk.root.path().join("б.png"), png).unwrap();
    assert_eq!(desk.talks().project_picture(WINDOW, PLACE, "а.png").unwrap(), png);
    for bad in ["../б.png", ".env", "src/main.rs"] {
        assert!(desk.talks().project_picture(WINDOW, PLACE, bad).is_err(), "{bad}");
    }
}

// ---- What it says of itself, the model and the limit ----

#[test]
fn what_claude_code_says_of_itself_is_shown_without_the_account() {
    let desk = Desk::new(&["commands"]);
    let panel = desk.started();
    panel.until("the commands", |s| (!s.top.commands.is_empty()).then_some(()));
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    panel.see(|s| {
        let of = |name: &str| s.top.commands.iter().find(|c| c.name == name).unwrap().clone();
        assert_eq!(
            of("compact"),
            Command {
                name: "compact".into(),
                description: "Clear history but keep a summary".into(),
                hint: "[instructions]".into(),
                terminal: false,
            }
        );
        // The list and the page both say it of this one.
        assert!(of("login").terminal);
        assert_eq!(s.top.models[0].value, "opus");
        let open = s.top.conversation.as_ref().unwrap();
        assert_eq!(
            (open.model.as_deref(), open.mode.as_deref()),
            (Some("stand-in"), Some("default"))
        );
        let all =
            serde_json::to_string(&s.top).unwrap() + &serde_json::to_string(&s.entries).unwrap();
        assert!(!all.contains("example.org") && !all.contains("somebody"), "{all}");
    });
    assert!(!format!("{:?}", desk.told.lock().unwrap()).contains("example.org"));
    desk.say("commands-changed");
    over(&panel, LastTurn::Done);
    panel.see(|s| {
        let names: Vec<_> = s.top.commands.iter().map(|c| &*c.name).collect();
        assert_eq!(names, ["compact", "нова"]);
    });
}

fn choice(model: Option<&str>, effort: Option<&str>) -> Choice {
    Choice { model: model.map(Into::into), effort: effort.map(Into::into) }
}

#[test]
fn a_choice_before_the_start_goes_with_it() {
    let desk = Desk::new(&["started"]);
    let panel = desk.open(WAITS);
    desk.talks().choose(WINDOW, PLACE, choice(Some("opus"), Some("high"))).unwrap();
    panel.see(|s| assert_eq!(s.top.choice, choice(Some("opus"), Some("high"))));
    for bad in
        [choice(Some("--resume"), None), choice(Some("a b"), None), choice(None, Some("най"))]
    {
        assert!(desk.talks().choose(WINDOW, PLACE, bad).is_err());
    }
    assert!(!desk.home().join("started.json").exists(), "a choice starts nothing");
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    alive(&panel);
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    let all = arguments(&desk);
    assert_eq!((after(&all, "--model"), after(&all, "--effort")), (Some("opus"), Some("high")));
    panel.see(|s| {
        assert_eq!(s.top.conversation.as_ref().unwrap().model.as_deref(), Some("opus"));
        assert_eq!(s.top.asked_model, None);
    });
}

#[test]
fn a_choice_in_a_conversation_is_the_message_of_the_page() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    panel.see(|s| assert_eq!(s.top.answers, None));
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    let model = |s: &Shown| s.top.conversation.as_ref().unwrap().model.clone().unwrap();
    desk.talks().choose(WINDOW, PLACE, choice(Some("sonnet"), None)).unwrap();
    over(&panel, LastTurn::Done);
    panel.see(|s| {
        // Shown as asked for, until an answer says which model it is.
        assert_eq!((&*model(s), s.top.asked_model.as_deref()), ("stand-in", Some("sonnet")));
        assert_eq!(s.top.answers.as_deref(), Some("stand-in"));
    });
    desk.say("още");
    over(&panel, LastTurn::Done);
    panel.see(|s| {
        assert_eq!((&*model(s), &s.top.asked_model), ("sonnet", &None));
        assert_eq!(s.top.answers.as_deref(), Some("sonnet"));
    });
    desk.talks().choose(WINDOW, PLACE, choice(None, Some("low"))).unwrap();
    over(&panel, LastTurn::Done);
    assert_eq!(sent(&desk), ["здравей", "/model sonnet", "още", "/effort low"]);
    panel.see(|s| assert_eq!(s.top.choice, choice(Some("sonnet"), Some("low"))));
    // Not in the middle of a turn.
    desk.say("allow");
    request(&panel);
    assert!(desk.talks().choose(WINDOW, PLACE, choice(Some("opus"), None)).is_err());
}

/// The menu says that it holds for this conversation, and a closing does not end a conversation.
#[test]
fn a_chosen_effort_is_there_after_the_closing_and_goes_with_the_next_start() {
    let mut desk = Desk::new(&["remembers", "started"]);
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    desk.talks().choose(WINDOW, PLACE, choice(None, Some("low"))).unwrap();
    over(&panel, LastTurn::Done);
    let chosen = |panel: &Panel| panel.see(|s| s.top.choice.effort.clone());
    desk.again();
    let panel = desk.open(WAITS);
    assert_eq!(chosen(&panel).as_deref(), Some("low"));
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    // By then this program, and not the one before it, has written how it was started.
    panel.until("that it came back", |s| s.top.earlier.is_none().then_some(()));
    // The model is that of the conversation, and Claude Code has it itself.
    let all = arguments(&desk);
    assert_eq!((after(&all, "--effort"), after(&all, "--model")), (Some("low"), None));
    assert_eq!(sent(&desk), ["здравей", "/effort low"], "what was kept was sent again");

    // Chosen while nothing works here, and closed before „Продължи“: another one, and none.
    for effort in [Some("max"), None] {
        desk.again();
        let panel = desk.open(WAITS);
        let words = panel.see(|s| s.entries.clone());
        desk.talks().choose(WINDOW, PLACE, choice(None, effort)).unwrap();
        desk.again();
        let panel = desk.open(WAITS);
        assert_eq!(chosen(&panel).as_deref(), effort);
        panel.see(|s| assert_eq!((&s.entries, s.top.rests), (&words, Some(Rests::Returns))));
    }
}

#[test]
fn a_model_that_claude_code_refuses_is_told_as_refused() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.talks().choose(WINDOW, PLACE, choice(Some("claude-made-up"), None)).unwrap();
    over(&panel, LastTurn::Done);
    panel.see(|s| {
        let refused = Own::Refused {
            name: "claude-made-up".into(),
            words: "Model 'claude-made-up' not found".into(),
        };
        assert!(s.entries.contains(&Entry::Own(refused)), "{:#?}", s.entries);
        assert_eq!((&s.top.choice, &s.top.asked_model), (&Choice::default(), &None));
        assert!(!s.entries.iter().any(|e| matches!(e, Entry::Answer { .. })), "said twice");
    });
    // The program is still on its old model.
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    let model = panel.see(|s| s.top.conversation.as_ref().unwrap().model.clone());
    assert_eq!(model.as_deref(), Some("stand-in"));
}

#[test]
fn a_model_refused_at_the_start_fails_the_turn_with_its_words_and_can_be_changed() {
    let desk = Desk::new(&[]);
    let panel = desk.open(WAITS);
    desk.talks().choose(WINDOW, PLACE, choice(Some("claude-made-up"), None)).unwrap();
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    alive(&panel);
    desk.say("здравей");
    over(&panel, LastTurn::Failed);
    panel.see(|s| {
        assert_eq!(s.top.why, Some("model_not_found"));
        assert_eq!(s.top.choice.model, None, "the next start would fail too");
        let Some(Entry::TurnEnded { how: "failed", why }) = s.entries.last() else { panic!() };
        assert!(
            why.starts_with("Моделът не е намерен.") && why.contains("claude-made-up"),
            "{why}"
        );
    });
}

#[test]
fn a_failure_of_another_service_is_told_by_its_key_and_its_credit() {
    let mut desk = Desk::new(&[]);
    desk.service = Some("Ollama".into());
    let panel = desk.started();
    for (say, first, own) in [
        ("limit-hit", "Ollama спря заявките", "session limit"),
        ("no-credit", "Кредитът ти в Ollama не стига", "Credit balance is too low"),
        ("no-network", "Няма връзка с Ollama", "Unable to connect to API"),
    ] {
        desk.say(say);
        over(&panel, LastTurn::Failed);
        panel.see(|s| {
            let Some(Entry::TurnEnded { how: "failed", why }) = s.entries.last() else {
                panic!("{:#?}", s.entries)
            };
            assert!(why.starts_with(first) && why.contains(own), "{why}");
            assert!(!why.contains("абонамент"), "{why}");
        });
    }
    let mut desk = Desk::new(&["no-login"]);
    desk.service = Some("Ollama".into());
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Failed);
    panel.see(|s| {
        assert_eq!(s.top.why, Some("authentication_failed"));
        let Some(Entry::TurnEnded { why, .. }) = s.entries.last() else { panic!() };
        assert!(why.starts_with("Ollama не прие ключа"), "{why}");
    });
}

#[test]
fn the_limit_is_told_and_a_turn_that_it_ended_is_a_failure() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("limit-near");
    over(&panel, LastTurn::Done);
    panel.see(|s| {
        let [Limit { status, kind, used, resets_at, needs_credits: false }] = &s.top.limits[..]
        else {
            panic!("{:?}", s.top.limits)
        };
        assert_eq!(
            (&**status, kind.as_deref(), *used),
            ("allowed_warning", Some("five_hour"), Some(0.91))
        );
        assert!(resets_at.is_some());
        assert!(!s.top.notices.contains_key("rate_limit_event"));
    });
    let told = || {
        let all = desk.talks().limits(WINDOW, PLACE);
        all.iter().map(|one| (one.status.clone(), one.used)).collect::<Vec<_>>()
    };
    assert_eq!(told(), [("allowed_warning".into(), Some(0.91))]);
    desk.say("limit-hit");
    over(&panel, LastTurn::Failed);
    panel.see(|s| {
        assert_eq!((s.top.limits.len(), &*s.top.limits[0].status), (1, "rejected"));
        assert_eq!(s.top.why, Some("rate_limit"));
        let Some(Entry::TurnEnded { how: "failed", why }) = s.entries.last() else {
            panic!("{:#?}", s.entries)
        };
        assert!(why.starts_with("Лимитът на абонамента е стигнат."), "{why}");
    });
    assert_eq!(desk.standing().last, Some(LastTurn::Failed));
}

#[test]
fn an_event_of_a_limit_in_another_form_is_counted_and_not_drawn() {
    let desk = Desk::new(&["play=say"]);
    desk.plays(&[json!({ "type": "rate_limit_event", "rate_limit_info": { "left": 5 } })]);
    let panel = desk.started();
    desk.say("x");
    over(&panel, LastTurn::Done);
    panel.see(|s| {
        assert!(s.top.limits.is_empty());
        assert_eq!(s.top.notices["rate_limit_event"], 1);
    });
}

// ---- The queue and a message in the middle ----

fn message(text: &str) -> Message {
    Message { line: Line { text: text.into(), ..Line::default() }, ..Message::default() }
}

fn held(panel: &Panel) -> Held {
    panel.until("that it stays", |s| s.top.queued.as_ref()?.held.clone())
}

#[test]
fn a_queued_message_goes_once_after_a_turn_that_ended_well() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    assert!(desk.talks().queue(WINDOW, PLACE, message("рано")).is_err(), "there is no turn");
    desk.say("allow");
    let asked = request(&panel);
    let one = Message {
        pictures: vec![picture("а.png", format!("data:image/png;base64,{PNG}"))],
        ..message("после")
    };
    desk.talks().queue(WINDOW, PLACE, one).unwrap();
    assert!(desk.talks().queue(WINDOW, PLACE, message("второ")).is_err());
    assert_eq!(sent(&desk), ["allow"]);
    desk.talks().allow(WINDOW, PLACE, asked.number).unwrap();
    panel.until("its answer", |s| {
        let end = matches!(s.entries.last(), Some(Entry::Worked { .. }));
        (end && s.top.queued.is_none() && answers_of(s).len() == 2).then_some(())
    });
    let all = sent(&desk);
    assert_eq!(all.len(), 2);
    assert_eq!((&all[1][0]["text"], &all[1][1]["type"]), (&json!("после"), &json!("image")));
}

/// The host knows which messages are paid. The turn that has begun ends by itself.
#[test]
fn no_message_goes_once_the_host_says_no() {
    let mut desk = Desk::new(&[]);
    desk.service = Some("Ollama".into());
    let panel = desk.started();
    desk.say("allow");
    let asked = request(&panel);
    desk.talks().queue(WINDOW, PLACE, message("после")).unwrap();
    desk.pays.store(false, Ordering::SeqCst);
    let no = "Акаунтът вече не е разрешен.";
    let say = |text: &str| desk.talks().say(WINDOW, PLACE, text);
    assert_eq!(desk.talks().add(WINDOW, PLACE, "още".into()), Err(no.into()));
    desk.talks().allow(WINDOW, PLACE, asked.number).unwrap();
    over(&panel, LastTurn::Done);
    assert_eq!(held(&panel), Held::Refused { why: no.into() });
    assert_eq!(say("здравей"), Err(no.into()));
    assert_eq!(sent(&desk), ["allow"]);

    // The queue waits for a press also after the yes.
    desk.pays.store(true, Ordering::SeqCst);
    say("здравей").unwrap();
    over(&panel, LastTurn::Done);
    assert_eq!(sent(&desk), ["allow", "здравей"]);

    // With a login too: it can be one that is paid by use.
    let desk = Desk::new(&[]);
    desk.pays.store(false, Ordering::SeqCst);
    let _panel = desk.started();
    assert_eq!(desk.talks().say(WINDOW, PLACE, "здравей"), Err(no.into()));
    assert!(sent(&desk).is_empty());
}

fn answers_of(s: &Shown) -> Vec<&str> {
    let of = |e: &'_ Entry| matches!(e, Entry::Answer { .. });
    s.entries
        .iter()
        .filter(|e| of(e))
        .map(|e| match e {
            Entry::Answer { text, .. } => &**text,
            _ => unreachable!(),
        })
        .collect()
}

#[test]
fn a_queued_message_stays_after_every_other_end() {
    for (text, end, why) in
        [("long", LastTurn::Interrupted, Held::Stopped), ("play-crash", LastTurn::Lost, Held::Lost)]
    {
        let desk = Desk::new(&[]);
        let panel = desk.started();
        desk.say(if text == "long" { "long" } else { "allow" });
        if text == "long" {
            panel.until("a text", |s| (s.grew > 0).then_some(()));
        } else {
            request(&panel);
        }
        desk.talks().queue(WINDOW, PLACE, message("после")).unwrap();
        if text == "long" {
            desk.talks().stop(WINDOW, PLACE).unwrap();
        } else {
            desk.talks().end(WINDOW, PLACE).unwrap();
        }
        over(&panel, end);
        assert_eq!(held(&panel), why);
        let before = desk.record("user").len();
        assert_eq!(before, 1);
        // Only a press takes it off, whole.
        assert_eq!(desk.talks().unqueue(WINDOW, PLACE).unwrap(), message("после"));
        assert!(desk.talks().unqueue(WINDOW, PLACE).is_err());
        assert_eq!(desk.record("user").len(), 1);
    }
}

/// The turn can end well a moment after the stop was pressed: it still does not go.
#[test]
fn a_press_of_the_stop_holds_the_queue_whatever_the_end_is() {
    let desk = Desk::new(&["play=say"]);
    let panel = desk.started();
    desk.plays(&[]);
    // The turn asks first, and its end comes only with the answer.
    drop(panel);
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("allow");
    request(&panel);
    desk.talks().queue(WINDOW, PLACE, message("после")).unwrap();
    desk.talks().stop(WINDOW, PLACE).unwrap();
    // At once, before any end came.
    assert_eq!(panel.see(|s| s.top.queued.as_ref().unwrap().held.clone()), Some(Held::Stopped));
    assert!(desk.talks().queue(WINDOW, PLACE, message("друго")).is_err());
    over(&panel, LastTurn::Interrupted);
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    assert_eq!(sent(&desk), ["allow", "здравей"]);
}

#[test]
fn a_queued_message_is_there_after_the_closing_and_does_not_go() {
    let mut desk = Desk::new(&["remembers"]);
    let panel = desk.started();
    desk.say("allow");
    request(&panel);
    desk.talks().queue(WINDOW, PLACE, message("после")).unwrap();
    desk.again();
    let panel = desk.open(WAITS);
    assert_eq!(held(&panel), Held::Closed);
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.until("that it came back", |s| s.top.earlier.is_none().then_some(()));
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    assert_eq!(sent(&desk), ["allow", "здравей"]);
    assert_eq!(held(&panel), Held::Closed);
}

/// What the disk had at the moment when the panel was told how the queue stands.
struct Moment {
    queued: Option<Queued>,
    queue: String,
    kept: String,
}

/// A panel that looks at the disk each time it is told something. With a turn that waits for a "yes".
fn watched(desk: &Desk) -> (Panel, Arc<Mutex<Vec<Moment>>>) {
    let moments = Arc::<Mutex<Vec<Moment>>>::default();
    let (all, queue, kept) = (Arc::clone(&moments), desk.file("queue"), desk.file("kept"));
    let panel = desk.open_with(Opening::default(), move |update| {
        let Some(top) = &update.top else { return };
        let read = |file: &Path| std::fs::read_to_string(file).unwrap_or_default();
        let now = Moment { queued: top.queued.clone(), queue: read(&queue), kept: read(&kept) };
        all.lock().unwrap().push(now);
    });
    alive(&panel);
    desk.say("allow");
    request(&panel);
    (panel, moments)
}

/// A message is put on the queue and goes at the end of the turn. What the panel was told of it, and
/// what the disk had each time.
fn a_message_goes() -> Vec<Moment> {
    let desk = Desk::new(&[]);
    let (panel, moments) = watched(&desk);
    let asked = request(&panel);
    desk.talks().queue(WINDOW, PLACE, message("после")).unwrap();
    let queued = panel.see(|s| s.top.queued.clone());
    assert_eq!(queued.unwrap().text, "после", "it is seen when the command is over");
    desk.talks().allow(WINDOW, PLACE, asked.number).unwrap();
    let went = |e: &Entry| matches!(e, Entry::Person { text, .. } if text == "после");
    panel.until("that it went", |s| {
        (s.top.queued.is_none() && s.entries.iter().any(went)).then_some(())
    });
    std::mem::take(&mut *moments.lock().unwrap())
}

/// A sudden end can come at any moment: what is seen on the queue is not lost by it.
#[test]
fn a_message_is_on_the_disk_before_it_is_seen_on_the_queue() {
    let moments = a_message_goes();
    let seen: Vec<_> = moments.iter().filter(|m| m.queued.is_some()).collect();
    assert!(!seen.is_empty());
    for (n, one) in seen.iter().enumerate() {
        assert!(one.queue.contains("после"), "told {n}: on the page and not on the disk");
    }
}

#[test]
fn what_became_of_a_message_is_on_the_disk_before_it_leaves_the_queue() {
    let moments = a_message_goes();
    let last = moments.iter().rposition(|m| m.queued.is_some()).unwrap();
    let left = &moments[last + 1];
    assert!(left.kept.contains("после"), "off the queue, and not in the conversation on the disk");
}

/// The page has it then, and nobody else: a sudden end takes the page with it.
#[test]
fn a_message_that_was_taken_off_the_queue_is_not_lost_by_a_sudden_end() {
    let mut desk = Desk::new(&["remembers"]);
    let (panel, _) = watched(&desk);
    desk.talks().queue(WINDOW, PLACE, message("после")).unwrap();
    desk.talks().stop(WINDOW, PLACE).unwrap();
    over(&panel, LastTurn::Interrupted);
    assert_eq!(desk.talks().unqueue(WINDOW, PLACE).unwrap(), message("после"));
    assert_eq!(panel.see(|s| s.top.queued.clone()), None, "off the page it is at once");
    assert!(desk.talks().unqueue(WINDOW, PLACE).is_err(), "and it is given once");
    desk.after_a_crash();
    let panel = desk.open(WAITS);
    let queued = panel.see(|s| s.top.queued.clone()).expect("it is nowhere");
    assert_eq!((&*queued.text, queued.held), ("после", Some(Held::Unsure)));
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.until("that it came back", |s| s.top.earlier.is_none().then_some(()));
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    assert_eq!(sent(&desk), ["allow", "здравей"], "and it does not go by itself");
}

/// Only what the page says after it, and only when it is on the disk, takes the message off it.
#[test]
fn a_message_leaves_the_disk_when_the_line_or_the_conversation_has_it() {
    let desk = Desk::new(&[]);
    let (panel, _) = watched(&desk);
    let line = |text: &str| Line { text: text.into(), ..Line::default() };
    let on_the_queue = || desk.file("queue").exists();
    desk.talks().queue(WINDOW, PLACE, message("после")).unwrap();

    // Into the line. What was typed before the press can be told after it.
    desk.talks().unqueue(WINDOW, PLACE).unwrap();
    desk.talks().typed(WINDOW, PLACE, line("и още")).unwrap();
    assert!(on_the_queue());
    std::fs::create_dir(desk.file("line-new")).unwrap();
    assert!(desk.talks().moved(WINDOW, PLACE, line("после\nи още")).is_err());
    assert!(on_the_queue(), "the disk did not take the line");
    std::fs::remove_dir(desk.file("line-new")).unwrap();
    desk.talks().moved(WINDOW, PLACE, line("после\nи още")).unwrap();
    assert!(!on_the_queue());
    assert!(desk.on_disk("line").contains("после"));

    // Into the conversation, and the disk takes that only the second time.
    desk.talks().queue(WINDOW, PLACE, message("трето")).unwrap();
    desk.talks().unqueue(WINDOW, PLACE).unwrap();
    std::fs::create_dir(desk.file("kept-new")).unwrap();
    desk.talks().add(WINDOW, PLACE, letter("трето", vec![], vec![])).unwrap();
    desk.talks().moved(WINDOW, PLACE, Line::default()).unwrap();
    assert!(on_the_queue(), "the disk did not take the conversation");
    std::fs::remove_dir(desk.file("kept-new")).unwrap();
    desk.talks().moved(WINDOW, PLACE, Line::default()).unwrap();
    assert!(!on_the_queue());
    assert!(desk.on_disk("kept").contains("трето"));

    // With nothing taken off it is only the line, and what waits stays.
    desk.talks().queue(WINDOW, PLACE, message("четвърто")).unwrap();
    desk.talks().moved(WINDOW, PLACE, Line::default()).unwrap();
    assert!(on_the_queue());
    assert_eq!(panel.see(|s| s.top.queued.clone()).unwrap().text, "четвърто");
}

#[test]
fn a_message_that_the_disk_does_not_take_is_on_the_queue_and_that_is_said() {
    let desk = Desk::new(&[]);
    let (panel, _) = watched(&desk);
    std::fs::create_dir(desk.file("queue-new")).unwrap();
    desk.talks().queue(WINDOW, PLACE, message("после")).unwrap();
    let (queued, unkept) = panel.see(|s| (s.top.queued.clone(), s.top.unkept.clone()));
    assert_eq!(queued.unwrap().text, "после");
    assert!(unkept.unwrap().contains("Съобщението на опашката не е запазено"));
    std::fs::remove_dir(desk.file("queue-new")).unwrap();
}

/// Sent and not written as sent, it would wait again after a sudden end, and go a second time.
#[test]
fn a_message_whose_going_cannot_be_kept_does_not_go() {
    let desk = Desk::new(&[]);
    let (panel, _) = watched(&desk);
    let asked = request(&panel);
    desk.talks().queue(WINDOW, PLACE, message("после")).unwrap();
    std::fs::create_dir(desk.file("queue-new")).unwrap();
    desk.talks().allow(WINDOW, PLACE, asked.number).unwrap();
    let why = held(&panel);
    assert!(matches!(&why, Held::Refused { why } if why.contains("Дискът")), "{why:?}");
    std::fs::remove_dir(desk.file("queue-new")).unwrap();
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    assert_eq!(sent(&desk), ["allow", "здравей"]);
}

/// Where nothing is kept there is nothing to wait for.
#[test]
fn a_message_is_on_the_queue_also_where_nothing_is_kept() {
    let mut desk = Desk::new(&[]);
    desk.shut();
    let talks = Talks::new(Trusted::at(desk.root.path().join("trusted")));
    desk.talks = Some(Arc::new(talks));
    let (panel, _) = watched(&desk);
    desk.talks().queue(WINDOW, PLACE, message("после")).unwrap();
    assert_eq!(panel.see(|s| s.top.queued.clone()).unwrap().text, "после");
    assert_eq!(desk.talks().unqueue(WINDOW, PLACE).unwrap(), message("после"));
    assert_eq!(panel.see(|s| s.top.queued.clone()), None);
    desk.talks().moved(WINDOW, PLACE, Line::default()).unwrap();
    desk.talks().queue(WINDOW, PLACE, message("друго")).unwrap();
    assert_eq!(panel.see(|s| s.top.queued.clone()).unwrap().text, "друго");
}

#[test]
fn a_message_in_the_middle_is_added_and_begins_no_turn() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    assert!(desk.talks().add(WINDOW, PLACE, letter("рано", vec![], vec![])).is_err());
    desk.say("allow");
    let asked = request(&panel);
    desk.talks().add(WINDOW, PLACE, letter("и това", vec![], vec![])).unwrap();
    let of = |s: &Shown| {
        s.entries.iter().find_map(|e| match e {
            Entry::Person { text, sent, middle: true, .. } => Some((text.clone(), sent.clone())),
            _ => None,
        })
    };
    panel.see(|s| assert_eq!(of(s), Some(("и това".into(), Sent::Sending))));
    // By a number, so that a stop can name it.
    let line = desk.record("user");
    assert!(line.len() == 1 || line[1]["uuid"].is_string());
    let one = picture("а.png", format!("data:image/png;base64,{PNG}"));
    let why = desk.talks().add(WINDOW, PLACE, letter("x", vec![one], vec![])).unwrap_err();
    assert!(why.contains("опашката"), "{why}");
    desk.talks().allow(WINDOW, PLACE, asked.number).unwrap();
    over(&panel, LastTurn::Done);
    panel.see(|s| assert_eq!(of(s).unwrap().1, Sent::Yes));
    assert_eq!(answers(&panel), said(&["It is written. And you wrote: и това"]));
    assert_eq!(desk.record("user").len(), 2);
}

#[test]
fn a_stop_cancels_what_was_added_and_says_that_it_was_not_read() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("allow");
    request(&panel);
    desk.talks().add(WINDOW, PLACE, letter("и това", vec![], vec![])).unwrap();
    desk.talks().stop(WINDOW, PLACE).unwrap();
    over(&panel, LastTurn::Interrupted);
    panel.see(|s| {
        // With its text: nobody gives it back into the line.
        let unread = Entry::Own(Own::NotRead { text: "и това".into() });
        assert!(s.entries.contains(&unread), "{:#?}", s.entries);
    });
    // No turn begins by itself after a stop.
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    assert_eq!(answers(&panel), said(&["You wrote: здравей"]));
}

// ---- A terminal in between ----

#[test]
fn a_conversation_in_a_terminal_starts_nothing_here_until_it_is_taken_back() {
    let mut desk = Desk::new(&["remembers", "started"]);
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    let id = desk.standing().conversation.unwrap();
    assert_eq!(desk.talks().hand_over(WINDOW, PLACE).unwrap(), id);
    // The program has ended when the number is given.
    panel.see(|s| {
        assert!(matches!(s.top.server, Server::Ended { asked: true, .. }), "{:?}", s.top.server);
        assert!(s.top.conversation.as_ref().unwrap().handed);
        assert_eq!(s.entries.last(), Some(&Entry::Own(Own::Handed { back: false })));
    });
    assert!(desk.standing().handed);
    std::fs::remove_file(desk.home().join("started.json")).unwrap();
    let nothing = |desk: &Desk| {
        for fresh in [false, true] {
            let why = desk.talks().start(WINDOW, PLACE, fresh).unwrap_err();
            assert!(why.contains("терминал"), "{why}");
        }
        assert!(desk.talks().say(WINDOW, PLACE, "x").unwrap_err().contains("терминал"));
        assert!(desk.talks().hand_over(WINDOW, PLACE).is_err());
        assert!(!desk.home().join("started.json").exists());
    };
    nothing(&desk);
    // Also after the window was closed and opened, and also in a place that starts at once.
    desk.again();
    let panel = desk.open(Opening::default());
    panel.see(|s| {
        assert!(s.top.conversation.as_ref().unwrap().handed);
        assert_eq!(s.top.rests, None);
    });
    nothing(&desk);

    desk.talks().take_back(WINDOW, PLACE).unwrap();
    assert!(desk.talks().take_back(WINDOW, PLACE).is_err());
    panel.see(|s| {
        assert!(!s.top.conversation.as_ref().unwrap().handed);
        assert_eq!(s.entries.last(), Some(&Entry::Own(Own::Handed { back: true })));
        assert_eq!(s.top.rests, Some(Rests::Returns));
    });
    assert!(!desk.home().join("started.json").exists(), "taking it back starts nothing");
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.until("that it came back", |s| s.top.earlier.is_none().then_some(()));
    assert_eq!(after(&arguments(&desk), "--resume"), Some(&*id));
    desk.say("още");
    over(&panel, LastTurn::Done);
}

#[test]
fn what_is_at_work_or_empty_is_not_handed_over() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    assert!(desk.talks().hand_over(WINDOW, PLACE).is_err(), "nothing was said in it");
    desk.say("allow");
    let asked = request(&panel);
    assert!(desk.talks().hand_over(WINDOW, PLACE).is_err(), "a request waits");
    panel.see(|s| assert_eq!(s.top.turn, Some(Turn::Works)));
    assert_eq!(state(&panel, asked.number), Waits::Waiting);
    assert!(desk.talks().take_back(WINDOW, PLACE).is_err());
}

#[test]
fn a_conversation_that_was_never_started_here_can_be_handed_over() {
    let mut desk = Desk::new(&["remembers", "started"]);
    let id = kept(&mut desk);
    std::fs::remove_file(desk.home().join("started.json")).unwrap();
    let panel = desk.open(WAITS);
    assert_eq!(desk.talks().hand_over(WINDOW, PLACE).unwrap(), id);
    panel.see(|s| assert_eq!((s.top.rests, s.top.earlier.is_some()), (None, true)));
    desk.again();
    let panel = desk.open(WAITS);
    panel.see(|s| assert!(s.top.conversation.as_ref().unwrap().handed));
    assert!(!desk.home().join("started.json").exists());
}

#[test]
fn one_that_no_panel_shows_is_there_to_be_handed_over_and_a_panel_loses_nothing() {
    let mut desk = Desk::new(&["remembers", "started"]);
    let id = kept(&mut desk);
    std::fs::remove_file(desk.home().join("started.json")).unwrap();
    assert!(desk.talks().hand_over(WINDOW, PLACE).is_err(), "it is not open");
    let there = |desk: &Desk| {
        let what = desk.what();
        desk.talks().rest_at(WINDOW, PLACE, move || Some(what.clone())).unwrap();
    };
    there(&desk);
    assert_eq!(desk.talks().hand_over(WINDOW, PLACE).unwrap(), id);
    assert!(!desk.home().join("started.json").exists(), "nothing was started");

    desk.talks().take_back(WINDOW, PLACE).unwrap();
    let panel = desk.open(WAITS);
    there(&desk);
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.until("that it came back", |s| s.top.earlier.is_none().then_some(()));
    there(&desk);
    desk.say("още");
    over(&panel, LastTurn::Done);
}

/// The page takes the new panel first and lets the old one leave after it.
#[test]
fn a_panel_from_before_the_closing_of_its_place_takes_no_other_with_it() {
    let desk = Desk::new(&["remembers"]);
    let what = desk.what();
    let old = desk.talks().open(WINDOW, PLACE, WAITS, move || Some(what.clone()), |_| true);
    desk.talks().close(WINDOW, PLACE);
    let panel = desk.open(WAITS);
    desk.talks().leave(WINDOW, PLACE, old.unwrap());
    desk.talks().start(WINDOW, PLACE, true).unwrap();
    alive(&panel);
    desk.say("здравей");
    over(&panel, LastTurn::Done);
}

// ---- What may not get out ----

/// The files outside the home of the stand-in, which writes down what it hears.
fn files(folder: &Path, all: &mut Vec<std::path::PathBuf>) {
    for one in std::fs::read_dir(folder).unwrap() {
        let path = one.unwrap().path();
        if !path.is_dir() {
            all.push(path);
        } else if path.file_name().unwrap() != "home" {
            files(&path, all);
        }
    }
}

#[test]
fn a_picture_and_the_account_are_in_no_file_and_no_error() {
    let mut desk = Desk::new(&["commands"]);
    let panel = desk.started();
    let one = || picture("а.png", format!("data:image/png;base64,{PNG}"));
    desk.talks().say_with(WINDOW, PLACE, letter("allow", vec![one()], vec![])).unwrap();
    over(&panel, LastTurn::Done);
    desk.say("allow");
    request(&panel);
    desk.talks()
        .queue(WINDOW, PLACE, Message { pictures: vec![one()], ..message("после") })
        .unwrap();
    let errors = [
        desk.talks()
            .queue(WINDOW, PLACE, Message { pictures: vec![one()], ..message("x") })
            .unwrap_err(),
        desk.talks().say_with(WINDOW, PLACE, letter("x", vec![one()], vec![])).unwrap_err(),
    ];
    desk.shut();
    let mut all = vec![];
    files(desk.root.path(), &mut all);
    assert!(all.iter().any(|f| f.extension().is_some()), "nothing was kept");
    let told = format!("{errors:?} {:?}", desk.told.lock().unwrap());
    for word in [&PNG[..24], "example.org"] {
        assert!(!told.contains(word), "{word}");
        for file in &all {
            let text = String::from_utf8_lossy(&std::fs::read(file).unwrap()).into_owned();
            assert!(!text.contains(word), "{word} in {}", file.display());
        }
    }
}
