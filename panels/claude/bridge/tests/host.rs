//! What the window decides about a conversation: the number that it has for it, and whether Claude
//! Code may be started for it now. Only the stand-in is started, and no test looks at a state after a
//! wait of fixed length.

mod common;

use common::*;
use desk_claude_talk::{Entry, First, LastTurn, Opening, Own, Problem, Rests, Server, Told};
use serde_json::Value;
use std::io::Write;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const WAITS: Opening = Opening { waits: true, keep: true };
const HERE: &str = "main a";

fn alive(panel: &Panel) {
    panel.until("the program", |s| (s.top.server == Server::Alive).then_some(()));
}

fn was_started(desk: &Desk) -> bool {
    desk.home().join("started.json").exists()
}

fn forget_the_start(desk: &Desk) {
    std::fs::remove_file(desk.home().join("started.json")).unwrap();
}

/// The number with which the program was started last, and by which argument. It says so itself, a
/// moment after its start.
fn began_with(desk: &Desk) -> (String, String) {
    let end = Instant::now() + PATIENCE;
    let started: Value = loop {
        let file = std::fs::read(desk.home().join("started.json"));
        if let Some(whole) = file.ok().and_then(|file| serde_json::from_slice(&file).ok()) {
            break whole;
        }
        assert!(Instant::now() < end, "it was not started");
        std::thread::sleep(Duration::from_millis(5));
    };
    let all: Vec<String> = serde_json::from_value(started["arguments"].clone()).unwrap();
    let at = all.iter().position(|a| a == "--resume" || a == "--session-id").unwrap();
    (all[at].clone(), all[at + 1].clone())
}

fn resumed(id: &str) -> (String, String) {
    ("--resume".into(), id.into())
}

/// A conversation that Claude Code knows and this window has no text of. Gives its number.
fn unseen(desk: &mut Desk) -> String {
    let panel = desk.open(Opening { waits: false, keep: false });
    alive(&panel);
    desk.say("отпреди");
    over(&panel, LastTurn::Done);
    let id = desk.standing().conversation.unwrap();
    desk.again();
    forget_the_start(desk);
    *desk.number.lock().unwrap() = Some(id.clone());
    id
}

/// One that is kept, and handed over to a terminal. Gives its number.
fn in_a_terminal(desk: &Desk) -> (Panel, String) {
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    let id = desk.talks().hand_over(WINDOW, PLACE).unwrap();
    forget_the_start(desk);
    (panel, id)
}

/// In the terminal another conversation has begun, as after `/clear`.
const ANOTHER: &str = "00000000-0000-4000-8000-00000000000c";

fn another_in_the_terminal(desk: &Desk) {
    let known = desk.home().join("talks.txt");
    let mut known = std::fs::OpenOptions::new().append(true).open(known).unwrap();
    writeln!(known, "{ANOTHER}").unwrap();
    *desk.number.lock().unwrap() = Some(ANOTHER.into());
}

fn of_own(s: &Shown) -> Vec<&Own> {
    let all = s.entries.iter();
    all.filter_map(|e| if let Entry::Own(own) = e { Some(own) } else { None }).collect()
}

// ---- The number of the window ----

#[test]
fn a_conversation_that_only_the_window_knows_goes_on_at_a_press() {
    let mut desk = Desk::new(&["remembers", "started"]);
    let id = unseen(&mut desk);
    // Also in a place that would start at once.
    for how in [Opening::default(), WAITS] {
        let panel = desk.open(how);
        panel.see(|s| {
            assert_eq!((s.top.rests, s.top.earlier.is_none()), (Some(Rests::Returns), true));
            assert_eq!(s.top.conversation.as_ref().map(|c| &*c.id), Some(&*id));
            assert!(s.entries.is_empty());
        });
    }
    assert!(!was_started(&desk), "it started without a press");
    assert!(desk.talks().standing(WINDOW).is_empty(), "nothing was started, nothing is told");

    let panel = desk.open(WAITS);
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    // That there is more than stands here is said once, and nothing about a number of turns.
    let more = [Entry::Own(Own::Unseen { other: false })];
    panel.until("that it goes on", |s| (s.entries == more).then_some(()));
    assert_eq!(began_with(&desk), resumed(&id));
    desk.say("още");
    over(&panel, LastTurn::Done);
    assert_eq!(desk.standing().conversation, Some(id.clone()));
    panel.see(|s| assert_eq!(s.entries[0], more[0]));

    // From here on it is kept as every other one.
    desk.again();
    let panel = desk.open(WAITS);
    panel.see(|s| {
        assert!(s.top.earlier.is_some());
        assert_eq!((s.top.rests, &s.entries[0]), (Some(Rests::Returns), &more[0]));
    });
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.until("that it came back", |s| {
        (s.entries.last() == Some(&Entry::Returned { turns: 1 })).then_some(())
    });
    assert_eq!(began_with(&desk), resumed(&id));
}

#[test]
fn a_new_one_can_begin_in_the_place_of_the_one_that_only_the_window_knows() {
    let mut desk = Desk::new(&["remembers", "started"]);
    let id = unseen(&mut desk);
    let panel = desk.open(WAITS);
    desk.talks().start(WINDOW, PLACE, true).unwrap();
    alive(&panel);
    let (how, number) = began_with(&desk);
    assert_eq!(how, "--session-id");
    assert_ne!(number, id);
    assert_eq!(desk.standing().conversation, None, "nothing was said in it yet");
    desk.say("отначало");
    over(&panel, LastTurn::Done);
    panel.see(|s| assert!(of_own(s).is_empty(), "{:#?}", s.entries));
    assert_eq!(desk.standing().conversation, Some(number));
}

#[test]
fn a_number_that_claude_code_no_longer_has_is_told_in_plain_words() {
    let desk = Desk::new(&["remembers", "started"]);
    *desk.number.lock().unwrap() = Some(ANOTHER.into());
    let panel = desk.open(WAITS);
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.until("the problem", |s| (s.top.problem == Some(Problem::Gone)).then_some(()));
    panel.see(|s| {
        let goes_on =
            |e: &Entry| matches!(e, Entry::Own(Own::Unseen { .. }) | Entry::Returned { .. });
        assert!(!s.entries.iter().any(goes_on), "{:#?}", s.entries);
        assert_eq!((s.top.last, s.top.why), (None, None));
    });
    desk.talks().start(WINDOW, PLACE, true).unwrap();
    alive(&panel);
}

/// `closed`: the window was closed while the conversation was in the terminal.
fn comes_back_as_another(closed: bool) {
    let mut desk = Desk::new(&["remembers", "started"]);
    let (mut panel, id) = in_a_terminal(&desk);
    another_in_the_terminal(&desk);
    if closed {
        desk.again();
        panel = desk.open(WAITS);
        panel.see(|s| {
            assert_eq!(s.top.conversation.as_ref().map(|c| (&*c.id, c.handed)), Some((&*id, true)))
        });
    }
    desk.talks().take_back(WINDOW, PLACE).unwrap();
    let before = panel.see(|s| {
        let open = s.top.conversation.as_ref().unwrap();
        assert_eq!((&*open.id, open.handed), (ANOTHER, false));
        // What was read stays, and what follows is told as another conversation, not as the same.
        assert_eq!(answers_of(s), ["You wrote: здравей"]);
        assert_eq!(of_own(s), [&Own::Handed { back: false }, &Own::Unseen { other: true }]);
        s.entries.clone()
    });
    assert!(!was_started(&desk), "taking it back starts nothing");
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.until("that it came back", |s| {
        (s.top.server == Server::Alive && s.top.earlier.is_none()).then_some(())
    });
    assert_eq!(began_with(&desk), resumed(ANOTHER));
    desk.say("още");
    over(&panel, LastTurn::Done);
    // How many turns of the first one stand above says nothing of the second.
    panel.see(|s| {
        assert_eq!(s.entries[..before.len()], before[..]);
        assert!(!s.entries.iter().any(|e| matches!(e, Entry::Returned { .. })), "{:#?}", s.entries);
    });
    assert_eq!(desk.standing().conversation.as_deref(), Some(ANOTHER));

    // After a closing it is told once, and the turns are counted from there.
    desk.again();
    let panel = desk.open(WAITS);
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.until("that it came back", |s| {
        (s.entries.last() == Some(&Entry::Returned { turns: 1 })).then_some(())
    });
    panel.see(|s| assert_eq!(of_own(s).len(), 2));
}

fn answers_of(s: &Shown) -> Vec<&str> {
    let all = s.entries.iter();
    all.filter_map(|e| if let Entry::Answer { text, .. } = e { Some(&**text) } else { None })
        .collect()
}

#[test]
fn another_conversation_that_began_in_the_terminal_is_the_one_that_goes_on() {
    comes_back_as_another(false);
}

#[test]
fn also_when_the_window_was_closed_meanwhile() {
    comes_back_as_another(true);
}

#[test]
fn a_kept_one_that_is_not_the_one_of_the_window_stays_to_be_read_only() {
    let mut desk = Desk::new(&["remembers", "started"]);
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    another_in_the_terminal(&desk);
    forget_the_start(&desk);
    // Looking at it changes nothing on the disk, so it is told once however often it is opened.
    for _ in 0..2 {
        desk.again();
        let panel = desk.open(WAITS);
        panel.see(|s| {
            assert_eq!(answers_of(s), ["You wrote: здравей"]);
            assert_eq!(of_own(s), [&Own::Unseen { other: true }]);
            assert_eq!(s.top.rests, Some(Rests::Returns));
        });
    }
    let panel = desk.open(WAITS);
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    alive(&panel);
    assert_eq!(began_with(&desk), resumed(ANOTHER));
}

#[test]
fn the_same_number_changes_nothing() {
    let mut desk = Desk::new(&["remembers", "started"]);
    let (_, id) = in_a_terminal(&desk);
    *desk.number.lock().unwrap() = Some(id.clone());
    desk.again();
    let panel = desk.open(WAITS);
    desk.talks().take_back(WINDOW, PLACE).unwrap();
    panel.see(|s| {
        assert_eq!(of_own(s), [&Own::Handed { back: false }, &Own::Handed { back: true }]);
        assert_eq!(s.top.conversation.as_ref().unwrap().id, id);
    });
}

// ---- The question before a start ----

/// What the window was asked, and what it says.
#[derive(Default)]
struct Window {
    asked: Mutex<Vec<String>>,
    agrees: Mutex<bool>,
}

impl Window {
    fn of(desk: &mut Desk) -> Arc<Self> {
        let window = Arc::<Self>::default();
        let of = Arc::clone(&window);
        let home = desk.home();
        desk.may = Some(Arc::new(move |window, place| {
            assert!(!home.join("started.json").exists(), "it was started before the answer");
            of.asked.lock().unwrap().push(format!("{window} {place}"));
            *of.agrees.lock().unwrap()
        }));
        desk.again();
        window
    }

    fn says(&self, yes: bool) {
        *self.agrees.lock().unwrap() = yes;
    }

    fn asked(&self) -> Vec<String> {
        std::mem::take(&mut self.asked.lock().unwrap())
    }
}

fn not_let(panel: &Panel) {
    panel
        .until("the no of the window", |s| (s.top.problem == Some(Problem::Account)).then_some(()));
}

#[test]
fn nothing_is_started_until_the_window_agrees() {
    let mut desk = Desk::new(&["started"]);
    let window = Window::of(&mut desk);
    // A place that starts by itself, and a press.
    let panel = desk.open(Opening::default());
    not_let(&panel);
    assert_eq!(window.asked(), [HERE]);
    for fresh in [false, true] {
        desk.talks().start(WINDOW, PLACE, fresh).unwrap();
        not_let(&panel);
        assert_eq!(window.asked(), [HERE]);
    }
    panel.see(|s| {
        assert!(matches!(s.top.server, Server::Ended { asked: true, .. }), "{:?}", s.top.server);
        assert_eq!(s.top.rests, Some(Rests::New), "it can be pressed again");
    });
    assert!(!was_started(&desk));
    assert!(desk.talks().say(WINDOW, PLACE, "x").is_err());

    window.says(true);
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    alive(&panel);
    panel.see(|s| assert_eq!((&s.top.problem, s.top.rests), (&None, None)));
    assert_eq!(window.asked(), [HERE]);
    desk.say("здравей");
    over(&panel, LastTurn::Done);
}

#[test]
fn every_start_is_asked_about_and_a_kept_conversation_stays_as_it_was() {
    let mut desk = Desk::new(&["remembers", "started"]);
    let window = Window::of(&mut desk);
    window.says(true);
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    let id = desk.standing().conversation.unwrap();
    desk.talks().end(WINDOW, PLACE).unwrap();
    panel.until("the end", |s| matches!(s.top.server, Server::Ended { .. }).then_some(()));
    window.asked();
    forget_the_start(&desk);
    window.says(false);
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    not_let(&panel);

    desk.again();
    let panel = desk.open(WAITS);
    let before = panel.see(|s| s.entries.clone());
    assert_eq!(window.asked(), [HERE], "looking at it asks nothing");
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    not_let(&panel);
    panel.see(|s| {
        assert_eq!(s.entries, before);
        assert_eq!((s.top.rests, s.top.earlier.is_some()), (Some(Rests::Returns), true));
    });
    assert!(!was_started(&desk));
    window.says(true);
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    alive(&panel);
    assert_eq!(window.asked(), [HERE, HERE]);
    assert_eq!(began_with(&desk), resumed(&id));
}

/// What the window knew when the question about the folder came can be old at the "yes".
#[test]
fn the_window_is_asked_after_the_question_about_the_folder_and_once() {
    let mut desk = Desk::asks(&["started"]);
    let window = Window::of(&mut desk);
    window.says(true);
    let panel = desk.open(Opening::default());
    panel.until("the question", |s| s.top.asks_trust.clone());
    desk.talks().trust(WINDOW, PLACE, false).unwrap();
    assert!(window.asked().is_empty());
    desk.talks().start(WINDOW, PLACE, false).unwrap();
    panel.until("the question", |s| s.top.asks_trust.clone());
    assert!(window.asked().is_empty());
    desk.talks().trust(WINDOW, PLACE, true).unwrap();
    alive(&panel);
    assert_eq!(window.asked(), [HERE]);
}

/// Claude Code can take seconds to say who is logged in.
#[test]
fn while_the_window_is_asked_the_others_go_on_and_a_closing_starts_nothing() {
    let mut desk = Desk::new(&["started"]);
    let (came, asked) = channel();
    let (answer, answers) = channel::<bool>();
    let answers = Mutex::new(answers);
    desk.may = Some(Arc::new(move |_, _| {
        came.send(()).unwrap();
        answers.lock().unwrap().recv().unwrap()
    }));
    desk.again();
    let panel = desk.open(Opening::default());
    asked.recv_timeout(PATIENCE).unwrap();
    // The window goes on: it can ask here, and it sees that something is on its way.
    assert_eq!(desk.standing().server, Server::Starting);
    panel.until("that it is on its way", |s| (s.top.server == Server::Starting).then_some(()));
    assert!(desk.talks().start(WINDOW, PLACE, false).is_err(), "one start at a time");
    assert!(desk.talks().hand_over(WINDOW, PLACE).is_err());
    desk.talks().close(WINDOW, PLACE);
    answer.send(true).unwrap();
    // Another one, asked after it, is through: the first has had its time.
    let again = desk.open(WAITS);
    let talks = Arc::clone(desk.talks());
    let pressed = std::thread::spawn(move || talks.start(WINDOW, PLACE, false));
    asked.recv_timeout(PATIENCE).unwrap();
    assert!(!was_started(&desk), "a closed one was started");
    answer.send(true).unwrap();
    pressed.join().unwrap().unwrap();
    alive(&again);
    desk.say("здравей");
    over(&again, LastTurn::Done);
    // Each start sends this once.
    let first = |line: &&Value| line["request"]["subtype"] == "initialize";
    assert_eq!(desk.record("control_request").iter().filter(first).count(), 1);
}

// ---- What waits, for the mark of the window ----

#[test]
fn the_window_is_told_what_kind_of_thing_waits_and_when_nothing_does() {
    let waits = |t: &Told| t.first.clone();
    let desk = Desk::asks(&["started"]);
    let panel = desk.open(Opening::default());
    panel.until("the question about the folder", |s| s.top.asks_trust.clone());
    let one = desk.told("the folder", |t| waits(t).is_some());
    assert_eq!(waits(&one), Some(First::Folder));
    // Nothing runs while it waits: the window counts an account as at work by its program.
    let now = one.now.unwrap();
    assert!(!matches!(now.server, Server::Starting | Server::Alive), "{:?}", now.server);
    assert!(!was_started(&desk));
    desk.told.lock().unwrap().clear();
    desk.talks().trust(WINDOW, PLACE, true).unwrap();
    alive(&panel);
    desk.told("that nothing waits", |t| waits(t).is_none());

    desk.say("allow");
    let one = desk.told("the permission", |t| matches!(waits(t), Some(First::Permission { .. })));
    assert_eq!(waits(&one), Some(First::Permission { tool: "Write".into() }));
    desk.told.lock().unwrap().clear();
    desk.talks().stop(WINDOW, PLACE).unwrap();
    over(&panel, LastTurn::Interrupted);
    desk.told("that nothing waits", |t| waits(t).is_none());

    desk.say("question");
    desk.told("the question", |t| waits(t) == Some(First::Question));
    desk.talks().stop(WINDOW, PLACE).unwrap();
    over(&panel, LastTurn::Interrupted);
    desk.say("odd-request");
    desk.told("of a kind that nobody knows", |t| waits(t) == Some(First::Strange));
}
