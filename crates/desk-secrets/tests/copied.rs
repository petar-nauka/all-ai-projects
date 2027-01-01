//! The time of a copy, with a stand-in for the clipboard. The user's is not touched here.
use desk_secrets::{Clipboard, Copier, Hidden, SecretError};
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

#[derive(Default)]
struct Place {
    holds: Option<String>,
    /// Another program has it open.
    busy: bool,
    cleared: usize,
}

#[derive(Clone, Default)]
struct StandIn(Arc<Mutex<Place>>);

impl StandIn {
    fn holds(&self) -> Option<String> {
        self.0.lock().unwrap().holds.clone()
    }

    fn put_by_hand(&self, text: &str) {
        self.0.lock().unwrap().holds = Some(text.into());
    }

    fn busy(&self, busy: bool) {
        self.0.lock().unwrap().busy = busy;
    }
}

impl Clipboard for StandIn {
    fn put(&mut self, value: &Hidden) -> Result<(), SecretError> {
        let mut place = self.0.lock().unwrap();
        if place.busy {
            return Err(SecretError::Busy);
        }
        place.holds = Some(value.expose().into());
        Ok(())
    }

    fn clear(&mut self, value: &Hidden) -> Result<(), SecretError> {
        let mut place = self.0.lock().unwrap();
        if place.busy {
            return Err(SecretError::Busy);
        }
        if place.holds.as_deref() == Some(value.expose()) {
            place.holds = None;
            place.cleared += 1;
        }
        Ok(())
    }
}

const SHORT: Duration = Duration::from_millis(300);

fn hidden(text: &str) -> Hidden {
    Hidden::new(text.into())
}

fn until(what: &str, mut is: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(5);
    while !is() {
        assert!(Instant::now() < end, "never came: {what}");
        sleep(Duration::from_millis(5));
    }
}

#[test]
fn it_goes_when_its_time_is_over_and_not_before() {
    let place = StandIn::default();
    let copier = Copier::new(place.clone(), SHORT);
    assert_eq!(copier.holds(), None);
    let begun = Instant::now();
    assert_eq!(copier.copy(7, hidden("example-one")).unwrap(), SHORT);
    let holds = copier.holds().unwrap();
    assert!(holds.number == 7 && holds.left <= SHORT && !holds.late);
    until("cleared", || place.holds().is_none());
    assert!(begun.elapsed() >= SHORT, "after {:?}", begun.elapsed());
    until("said", || copier.holds().is_none());
}

#[test]
fn what_was_copied_after_it_stays() {
    let place = StandIn::default();
    let copier = Copier::new(place.clone(), SHORT);
    copier.copy(1, hidden("example-one")).unwrap();
    place.put_by_hand("a sentence of a letter");
    until("let go", || copier.holds().is_none());
    assert_eq!(place.holds().as_deref(), Some("a sentence of a letter"));
    assert_eq!(place.0.lock().unwrap().cleared, 0);
}

#[test]
fn a_second_copy_begins_the_time_anew() {
    let place = StandIn::default();
    let copier = Copier::new(place.clone(), SHORT);
    copier.copy(1, hidden("example-one")).unwrap();
    sleep(SHORT / 2);
    let begun = Instant::now();
    copier.copy(2, hidden("example-two")).unwrap();
    assert_eq!(copier.holds().unwrap().number, 2);
    until("cleared", || place.holds().is_none());
    assert!(begun.elapsed() >= SHORT, "after {:?}", begun.elapsed());
    assert_eq!(place.0.lock().unwrap().cleared, 1);
}

#[test]
fn it_goes_at_once_when_asked_and_at_the_end_of_the_program() {
    let place = StandIn::default();
    let copier = Copier::new(place.clone(), Duration::from_secs(60));
    copier.copy(1, hidden("example-one")).unwrap();
    copier.clear().unwrap();
    assert_eq!((place.holds(), copier.holds()), (None, None));
    copier.clear().unwrap();
    copier.copy(1, hidden("example-one")).unwrap();
    drop(copier);
    assert_eq!(place.holds(), None);
}

#[test]
fn a_place_that_another_program_holds_is_said_and_tried_again() {
    let place = StandIn::default();
    let copier = Copier::new(place.clone(), SHORT);
    copier.copy(1, hidden("example-one")).unwrap();
    place.busy(true);
    assert!(matches!(copier.clear(), Err(SecretError::Busy)));
    assert!(matches!(copier.copy(2, hidden("example-two")), Err(SecretError::Busy)));
    assert_eq!(copier.holds().unwrap().number, 1, "the first keeps its time");
    until("said that it is late", || copier.holds().is_some_and(|h| h.late));
    assert_eq!(place.holds().as_deref(), Some("example-one"));
    place.busy(false);
    until("cleared in the end", || place.holds().is_none() && copier.holds().is_none());
}
