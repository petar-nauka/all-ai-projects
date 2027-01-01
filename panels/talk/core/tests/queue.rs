//! One message that waits for the end of a turn: when it goes, when it stays, and what is left of
//! it after the closing. A made-up program that is not Codex, as in `maker.rs`.

use desk_talk::kept::{Files, Form, Keep, Record};
use desk_talk::{Held, LastTurn, Line, Mark, Message, Picture, Queue, Spot};
use std::path::Path;

const FORM: Form = Form { name: "parrot", first: "parrot-kept 1" };

fn message(text: &str) -> Message {
    Message { line: Line { text: text.into(), ..Line::default() }, ..Message::default() }
}

/// With everything that a message can have.
fn full() -> Message {
    let file =
        Spot { at: 6, name: "а.md".into(), path: "а.md".into(), whole: "C:\\п\\а.md".into() };
    let line =
        Line { text: "виж @а.md".into(), skills: vec!["ум".into()], files: vec![file] };
    let picture = Picture { name: "б.png".into(), url: "data:image/png;base64,AAAA".into() };
    Message { line, pictures: vec![picture], mark: Mark::new("x") }
}

fn waiting(text: &str) -> Queue {
    let mut queue = Queue::default();
    queue.put(message(text)).unwrap();
    queue
}

fn held(queue: &Queue) -> Option<Held> {
    queue.shown().expect("it is not lost").held
}

#[test]
fn it_goes_once_when_the_turn_ends_well() {
    let mut queue = waiting("после");
    assert_eq!(queue.shown().unwrap().text, "после");
    assert_eq!(queue.over(LastTurn::Done, false), Some(message("после")));
    let shown = queue.shown().unwrap();
    assert!(shown.goes && shown.held.is_none());
    // However many times the end is told, and whatever the person presses meanwhile.
    assert_eq!(queue.over(LastTurn::Done, false), None);
    assert!(queue.take().is_err());
    assert!(queue.put(message("друго")).is_err());
    queue.sent();
    assert_eq!(queue.shown(), None);
    assert_eq!(queue.over(LastTurn::Done, false), None);
}

#[test]
fn every_other_end_holds_it_and_a_later_good_one_does_not_let_it_go() {
    for (how, asks, why) in [
        (LastTurn::Interrupted, false, Held::Stopped),
        (LastTurn::Failed, false, Held::Failed),
        (LastTurn::Lost, false, Held::Lost),
        (LastTurn::Done, true, Held::Asks),
    ] {
        let mut queue = waiting("после");
        assert_eq!(queue.over(how, asks), None);
        assert_eq!(held(&queue), Some(why.clone()));
        assert_eq!(queue.over(LastTurn::Done, false), None, "{why:?}");
        assert_eq!(held(&queue), Some(why), "the first reason stays");
        assert_eq!(queue.take(), Ok(message("после")), "it waits for a press");
        assert_eq!(queue.shown(), None);
    }
}

/// The press comes before the end, and a turn can still end well after it.
#[test]
fn after_a_press_on_stop_it_stays_also_when_the_turn_ended_well() {
    let mut queue = waiting("после");
    queue.hold(Held::Stopped);
    assert_eq!(queue.over(LastTurn::Done, false), None);
    assert_eq!(held(&queue), Some(Held::Stopped));
}

#[test]
fn there_is_place_for_one_and_none_for_nothing() {
    let mut queue = Queue::default();
    assert!(queue.put(message(" \n")).is_err());
    assert!(queue.take().is_err());
    let picture = Message { line: Line::default(), ..full() };
    queue.put(picture).unwrap();
    assert!(queue.put(message("второ")).is_err());
    assert_eq!(queue.shown().unwrap().pictures, ["б.png"]);
}

#[test]
fn what_could_not_be_sent_is_back_with_the_reason() {
    let mut queue = waiting("после");
    queue.over(LastTurn::Done, false).unwrap();
    queue.back("Ходът е задържан.".into());
    assert_eq!(held(&queue), Some(Held::Refused { why: "Ходът е задържан.".into() }));
    assert_eq!(queue.over(LastTurn::Done, false), None);
    // A late word about one that is not on its way changes nothing.
    queue.sent();
    assert_eq!(queue.take(), Ok(message("после")));
}

#[test]
fn in_another_conversation_it_does_not_go_by_itself() {
    let mut queue = waiting("после");
    queue.over(LastTurn::Failed, false);
    queue.hold(Held::Left);
    assert_eq!(held(&queue), Some(Held::Left), "this counts more than how the turn ended");
}

/// The page is told of it only when it is written: what is seen on the queue is on the disk.
#[test]
fn a_new_one_is_not_seen_before_it_is_written() {
    let mut queue = waiting("после");
    assert_eq!(queue.seen(), None);
    assert_eq!(queue.shown().unwrap().text, "после", "what is to be written has it");
    let first = queue.number();
    assert!(queue.written(first), "that is news for the page");
    assert_eq!(queue.seen(), queue.shown());
    assert!(!queue.written(first), "and it is news once");

    // Somebody wrote what was there before this one: it is still not on the disk.
    queue.take().unwrap();
    queue.put(message("друго")).unwrap();
    assert!(!queue.written(first));
    assert_eq!(queue.seen(), None);

    // The turn ended while it was being written: it goes, and is seen when that is written.
    assert!(queue.over(LastTurn::Done, false).is_some());
    assert_eq!(queue.seen(), None);
    assert!(queue.written(queue.number()));
    assert!(queue.seen().unwrap().goes);
}

/// It is given to the page for a press of the person, and until the page says where it stands now
/// the disk has it as one that is on its way.
#[test]
fn one_that_was_given_is_not_seen_and_stays_on_the_disk_until_it_has_left() {
    for held in [false, true] {
        let mut queue = waiting("после");
        queue.written(queue.number());
        if held {
            queue.hold(Held::Stopped);
        }
        assert_eq!(queue.give(), Ok(message("после")));
        assert!(queue.is_given());
        assert_eq!(queue.seen(), None);
        let shown = queue.shown().unwrap();
        assert!(shown.goes && shown.held.is_none());
        // It does not go by itself, is not given twice, and nothing else changes it.
        assert_eq!(queue.over(LastTurn::Done, false), None);
        assert!(queue.give().is_err() && queue.take().is_err());
        queue.hold(Held::Left);
        queue.sent();
        queue.back("не".into());
        assert!(queue.is_given());
        queue.left();
        assert_eq!((queue.shown(), queue.is_given()), (None, false));
    }

    // The page that got it is gone: the next one is not refused, and does not leave with it.
    let mut queue = waiting("после");
    queue.give().unwrap();
    queue.put(message("друго")).unwrap();
    queue.left();
    assert_eq!(queue.shown().unwrap().text, "друго");

    // One that goes by itself is not given any more, and there is nothing to give.
    let mut queue = waiting("после");
    queue.over(LastTurn::Done, false).unwrap();
    assert!(queue.give().unwrap_err().contains("тръгна"));
    queue.left();
    assert!(queue.shown().is_some());
    assert!(Queue::default().give().is_err());
}

fn record(folder: &Path) -> Record {
    let keep = Keep { folder: folder.into(), account: "a".into(), account_name: "А".into() };
    Record::of(keep, "place", FORM).unwrap()
}

/// As a program that was closed and opened again.
fn again(folder: &Path) -> Queue {
    let mut queue = Queue::default();
    queue.restore(record(folder).read_queue().unwrap());
    queue
}

#[test]
fn after_the_closing_it_is_there_and_is_not_sent() {
    let folder = tempfile::tempdir().unwrap();
    let mut queue = Queue::default();
    queue.put(full()).unwrap();
    record(folder.path()).write_queue(|| queue.shown()).unwrap();

    let mut back = again(folder.path());
    let shown = back.shown().unwrap();
    assert_eq!(shown.held, Some(Held::Closed));
    assert_eq!(
        (&*shown.text, &shown.skills, &shown.files),
        ("виж @а.md", &full().line.skills, &full().line.files)
    );
    assert!(shown.lost, "a picture is not written on the disk, and that is said");
    assert_eq!(shown.pictures, ["б.png"]);
    assert_eq!(back.over(LastTurn::Done, false), None);
    let taken = back.take().unwrap();
    assert_eq!((taken.line, taken.pictures), (full().line, vec![]));

    let name = std::fs::read_dir(folder.path()).unwrap().next().unwrap().unwrap().path();
    let text = std::fs::read_to_string(&name).unwrap();
    assert!(!text.contains("base64"), "{text}");
    // Off the queue it is off the disk too.
    let record = record(folder.path());
    record.read_queue().unwrap();
    record.write_queue(|| back.shown()).unwrap();
    assert_eq!(again(folder.path()).shown(), None);
    assert!(!name.exists());
}

#[test]
fn a_closing_while_it_goes_leaves_it_unclear_and_unsent() {
    let folder = tempfile::tempdir().unwrap();
    let mut queue = waiting("после");
    queue.over(LastTurn::Done, false).unwrap();
    record(folder.path()).write_queue(|| queue.shown()).unwrap();
    let mut back = again(folder.path());
    assert_eq!(held(&back), Some(Held::Unsure));
    assert_eq!(back.over(LastTurn::Done, false), None);

    // The same when it was given to a page that went with the program.
    let mut queue = waiting("после");
    queue.give().unwrap();
    record(folder.path()).write_queue(|| queue.shown()).unwrap();
    assert_eq!(held(&again(folder.path())), Some(Held::Unsure));

    // One that was held already keeps its reason.
    let mut queue = waiting("после");
    queue.hold(Held::Stopped);
    record(folder.path()).write_queue(|| queue.shown()).unwrap();
    assert_eq!(held(&again(folder.path())), Some(Held::Stopped));
}

#[test]
fn a_damaged_one_is_told_and_a_forgotten_place_has_none() {
    let folder = tempfile::tempdir().unwrap();
    record(folder.path()).write_queue(|| waiting("после").shown()).unwrap();
    let name = std::fs::read_dir(folder.path()).unwrap().next().unwrap().unwrap().path();
    let text = std::fs::read_to_string(&name).unwrap();
    std::fs::write(&name, text.replace("после", "преди")).unwrap();
    assert!(record(folder.path()).read_queue().is_err());
    assert!(record(folder.path()).read_queue().unwrap().is_none(), "told once");

    record(folder.path()).write_queue(|| waiting("после").shown()).unwrap();
    Files::of(folder.path(), "place", FORM).unwrap().remove().unwrap();
    assert!(!name.exists());
    record(folder.path()).write_queue(|| waiting("после").shown()).unwrap();
    desk_talk::kept::remove_kept(folder.path(), FORM).unwrap();
    assert!(!folder.path().exists());
}

/// After the last keeping of a place nothing of it is written.
#[test]
fn nothing_is_written_after_the_end() {
    let folder = tempfile::tempdir().unwrap();
    let record = record(folder.path());
    record.write_queue(|| waiting("после").shown()).unwrap();
    record.write(true, |_| None);
    record.write_queue(|| None).unwrap();
    assert!(again(folder.path()).shown().is_some());
}
