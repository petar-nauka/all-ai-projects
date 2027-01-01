//! A session while the secrets are locked with a password.
mod common;

use common::*;
use desk_secret_use::{Allowed, Answer, News, What};
use desk_secrets::{Change, Cost, Hidden, SecretError, Store};

fn password() -> Hidden {
    Hidden::new("четири къси думи тук".into())
}

/// It costs little, so that a test does not wait. It is locked after this.
fn lock(store: &Store) {
    let cheap = store.clone().with_cost(Cost { memory: 64, rounds: 1, lanes: 1 });
    cheap.set_password(&password(), &password()).unwrap();
}

fn unlock(store: &Store) {
    store.unlock(&password()).unwrap();
}

#[test]
fn he_reads_first_and_opens_them_with_his_answer() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    lock(&desk.store);
    assert!(talk.run(&["list"]).output.contains("К"), "the names need no password");

    // With the value in the command, which nobody can see before they are open.
    let run = talk.begin_with("К", &["arguments", KEY]);
    let number = desk.person.question(0).number;
    assert!(!talk.is_done(run));
    unlock(&desk.store);
    desk.uses().answer(number, Answer::Once);
    let done = talk.result(run);
    assert_eq!(done.code, 0, "{}", done.errors);
    assert!(!done.output.contains(KEY));
    let written = desk.written();
    assert_eq!(written[0].what, What::Started(Allowed::Once));
    assert!(written[0].command.contains(&"[К]".into()), "{:?}", written[0].command);
}

#[test]
fn without_the_password_nothing_runs_and_the_record_holds_no_argument() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    lock(&desk.store);
    desk.person.will_say(&[Answer::Once, Answer::No]);
    let done = talk.with("К", &["arguments", KEY]);
    assert_eq!(done.code, 125);
    assert!(done.errors.contains("the secrets are locked and the user did not open them"));
    desk.person.until_news(
        |n| matches!(n, News::Refused { words, .. } if words.starts_with("„Тайни“ се заключи")),
    );
    talk.with("К", &["arguments", KEY]);
    let written = desk.written();
    assert_eq!(written[1].what, What::SaidNo);
    for line in &written {
        assert_eq!((line.command.len(), line.command[1].as_str()), (2, "…"), "{line:?}");
    }
}

#[test]
fn what_he_allowed_until_the_end_goes_on_and_nothing_else_does() {
    let desk = desk();
    let number = desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    desk.person.will_say(&[Answer::UntilTheEnd]);
    assert_eq!(talk.with("К", &["exit", "1"]).code, 1);
    assert_eq!(desk.uses().staying(), [number].into());

    // Switched on after his "yes", and then locked: both are the same for the session.
    lock(&desk.store);
    assert!(matches!(desk.store.value(number), Err(SecretError::Locked)));
    assert_eq!(talk.with("К", &["exit", "2"]).code, 2);
    assert_eq!(desk.person.questions().len(), 1);

    // Code is asked about each time, and then the key is not taken from what was kept.
    desk.person.will_say(&[Answer::Once, Answer::Once]);
    assert!(talk.with("К", &["arguments", "a; b"]).errors.contains("locked"));
    assert!(desk.session("Б", 1).with("К", &["exit", "3"]).errors.contains("locked"));
    assert_eq!(desk.person.questions().len(), 3);

    // Taken back, it is gone from the memory too.
    assert!(desk.uses().take_back("А", number));
    assert!(desk.uses().staying().is_empty());
    desk.person.will_say(&[Answer::Once]);
    assert!(talk.with("К", &["exit", "2"]).errors.contains("locked"));
}

#[test]
fn a_secret_that_he_changed_gives_its_old_value_to_nobody() {
    let desk = desk();
    let number = desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    desk.person.will_say(&[Answer::UntilTheEnd]);
    assert_eq!(talk.with("К", &["exit", "1"]).code, 1);
    let new = Change { value: Some(Hidden::new(OTHER.into())), ..Change::default() };
    desk.store.change(number, new).unwrap();
    desk.uses().store_changed();
    assert_eq!(desk.uses().allowed("А"), [number], "his yes stays");
    assert!(desk.uses().staying().is_empty());

    lock(&desk.store);
    let run = talk.begin_with("К", &["exit", "4"]);
    let question = desk.person.question(1);
    unlock(&desk.store);
    desk.uses().answer(question.number, Answer::UntilTheEnd);
    assert_eq!(talk.result(run).code, 4);
    desk.store.lock_now();
    assert_eq!(talk.with("К", &["exit", "5"]).code, 5);
    assert_eq!(desk.person.questions().len(), 2);
}

#[test]
fn it_goes_with_the_session() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    desk.person.will_say(&[Answer::UntilTheEnd]);
    talk.with("К", &["exit", "1"]);
    assert_eq!(desk.uses().staying().len(), 1);
    desk.uses().end("А");
    assert!(desk.uses().staying().is_empty());
}
