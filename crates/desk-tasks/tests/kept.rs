//! What the user has typed and not pressed: a proposal that is not approved, and a result that is
//! not saved. And a task that waited for him when the program ended.

mod common;

use common::*;
use desk_tasks::{
    By, COPIES_FOLDER, Cause, DATABASE_FILE, Error, Heard, Outcome, Run, State, Tasks, Unapproved,
    Unfinished, Unsaved,
};
use std::fs;
use std::path::Path;

fn corrected(key: &str, goal: &str) -> Unapproved {
    Unapproved {
        text: "=== ЗАДАЧИ ===\nЗадача: Каталог".into(),
        read: Some("=== ЗАДАЧИ ===".into()),
        key: Some(key.into()),
        changed: true,
        drafts: Some(vec![Unfinished {
            line: 2,
            name: "Каталог".into(),
            goal: goal.into(),
            // As it is typed, also when it is not whole yet.
            files: "src/\n\n  ".into(),
            depends: "#".into(),
            accept: String::new(),
            session: Some(101),
            own_copy: true,
            ..Unfinished::default()
        }]),
    }
}

fn kept(tasks: &Tasks, project: i64) -> Option<Unapproved> {
    tasks.unapproved(project).unwrap().map(|kept| kept.what)
}

/// The files as they are on the disk at this moment, without a proper end.
fn fallen(folder: &Path) -> tempfile::TempDir {
    let fallen = tempfile::tempdir().unwrap();
    for name in [DATABASE_FILE.to_owned(), format!("{DATABASE_FILE}-wal")] {
        fs::copy(folder.join(&name), fallen.path().join(&name)).unwrap();
    }
    fallen
}

#[test]
fn a_proposal_comes_back_as_it_was_after_a_close_and_after_a_fall() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    assert!(kept(&tasks, 1).is_none());
    let whole = corrected("k", "Моя поправка, „№ 40-17 ѝ“");
    tasks.keep_unapproved(1, &whole).unwrap();
    let at = tasks.unapproved(1).unwrap().unwrap().at;
    assert!(at > 1_700_000_000_000, "{at}");

    let other = fallen(folder.path());
    drop(tasks);
    for folder in [folder.path(), other.path()] {
        let tasks = Tasks::open(folder).unwrap();
        let now = tasks.unapproved(1).unwrap().unwrap();
        assert!(now.what == whole && now.at == at);
        // Nothing of it became a task.
        assert_eq!(tasks.tasks(1).unwrap().len(), 0);
    }
}

#[test]
fn two_projects_keep_their_own_and_the_last_text_takes_the_place_of_the_first() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    tasks.keep_unapproved(1, &corrected("a", "първа")).unwrap();
    tasks.keep_unapproved(2, &corrected("b", "друга")).unwrap();
    tasks.keep_unapproved(1, &corrected("a", "втора")).unwrap();
    assert!(kept(&tasks, 1) == Some(corrected("a", "втора")));
    assert!(kept(&tasks, 2) == Some(corrected("b", "друга")));
    assert!(kept(&tasks, 3).is_none());
    tasks.drop_unapproved(1).unwrap();
    // A second time it is gone already.
    tasks.drop_unapproved(1).unwrap();
    assert!(kept(&tasks, 1).is_none());
    assert!(kept(&tasks, 2) == Some(corrected("b", "друга")));
    tasks.forget_project(2).unwrap();
    drop(tasks);
    assert!(kept(&common::tasks(folder.path()), 2).is_none());
}

#[test]
fn an_approved_one_is_gone_with_the_approval_and_does_not_come_back() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let orders = [order(101, draft("Каталог", &[], &[]))];
    tasks.keep_unapproved(1, &corrected("k", "ц")).unwrap();
    tasks.keep_unapproved(2, &corrected("other", "ц")).unwrap();
    // What was refused is still there.
    let bad = [order(101, draft("Каталог", &["../вън"], &[]))];
    assert!(matches!(tasks.approve("k", 1, By::Person, &bad), Err(Error::Drafts(_))));
    assert!(kept(&tasks, 1).is_some());
    // An approval of something else leaves it.
    tasks.approve("another", 1, By::Person, &orders).unwrap();
    assert!(kept(&tasks, 1).is_some());

    tasks.approve("k", 1, By::Person, &orders).unwrap();
    // The end comes at once: the tasks are there and the proposal is not.
    let after = Tasks::open(fallen(folder.path()).path()).unwrap();
    assert_eq!((after.tasks(1).unwrap().len(), kept(&after, 1).is_none()), (2, true));
    // A writing that was on its way when he approved.
    tasks.keep_unapproved(1, &corrected("k", "ц")).unwrap();
    assert!(kept(&tasks, 1).is_none());
    assert!(kept(&tasks, 2).is_some());
}

#[test]
fn an_end_in_the_middle_of_the_writing_leaves_the_earlier_one_whole() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let wal = format!("{DATABASE_FILE}-wal");
    tasks.keep_unapproved(1, &corrected("k", "първа")).unwrap();
    let before = fs::read(folder.path().join(&wal)).unwrap().len();
    let long = "втора ".repeat(5000);
    tasks.keep_unapproved(1, &corrected("k", &long)).unwrap();
    let bytes = fs::read(folder.path().join(&wal)).unwrap();
    assert!(bytes.len() > before + 8 * 4096, "it is written on many pages");
    let (mut first, mut second) = (0, 0);
    for cut in (before..bytes.len()).step_by(1500).chain([bytes.len() - 1, bytes.len()]) {
        let other = tempfile::tempdir().unwrap();
        fs::copy(folder.path().join(DATABASE_FILE), other.path().join(DATABASE_FILE)).unwrap();
        fs::write(other.path().join(&wal), &bytes[..cut]).unwrap();
        let tasks = Tasks::open(other.path()).unwrap();
        let now = kept(&tasks, 1).unwrap();
        if now == corrected("k", "първа") {
            first += 1;
        } else {
            assert!(now == corrected("k", &long), "half of it at {cut}");
            second += 1;
        }
    }
    assert!(first > 8 && second > 0, "{first} {second}");
}

#[test]
fn too_much_and_an_unknown_project_are_said() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    tasks.keep_unapproved(1, &corrected("k", "ц")).unwrap();
    let much = Unapproved { text: "я".repeat(3 << 20), ..Unapproved::default() };
    assert!(matches!(tasks.keep_unapproved(1, &much), Err(Error::Text(_))));
    // The one before it is still there.
    assert!(kept(&tasks, 1) == Some(corrected("k", "ц")));
    assert!(matches!(tasks.keep_unapproved(99, &corrected("k", "ц")), Err(Error::NoProject)));
}

fn typed(text: &str) -> Unsaved {
    Unsaved { text: text.into(), files: "src/a\n".into(), proofs: vec!["  12".into()] }
}

fn unsaved(tasks: &Tasks, number: i64) -> Option<Unsaved> {
    tasks.unsaved(number).unwrap().map(|kept| kept.what)
}

#[test]
fn a_result_that_is_not_saved_comes_back_until_he_saves_it() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let run = start(&tasks, add(&tasks, 1, 101, &[], &[]));
    let other = add(&tasks, 1, 102, &[], &[]);
    assert_eq!(tasks.keep_unsaved(run, &typed("наполовина")).unwrap(), Heard::Changed);
    drop(tasks);
    let tasks = Tasks::open(folder.path()).unwrap();
    assert!(unsaved(&tasks, run.task) == Some(typed("наполовина")));
    assert!(unsaved(&tasks, other).is_none());
    assert_eq!(state(&tasks, run.task), State::Interrupted);
    // It is no result yet.
    assert!(tasks.task(run.task).unwrap().outcome.is_none());

    tasks.result(run, &proved("цял")).unwrap();
    assert!(unsaved(&tasks, run.task).is_none());
    // He changes the saved one and leaves it.
    tasks.keep_unsaved(run, &typed("друг")).unwrap();
    tasks.drop_unsaved(run.task).unwrap();
    assert!(unsaved(&tasks, run.task).is_none());
    // The same result saved again takes it away too.
    tasks.keep_unsaved(run, &typed("друг")).unwrap();
    assert_eq!(tasks.result(run, &proved("цял")).unwrap(), Heard::Same);
    assert!(unsaved(&tasks, run.task).is_none());
}

#[test]
fn a_new_attempt_has_no_result_of_the_earlier_one() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let run = start(&tasks, add(&tasks, 1, 101, &[], &[]));
    tasks.failed(run, "rate_limit").unwrap();
    tasks.keep_unsaved(run, &typed("т")).unwrap();
    tasks.again(run.task, None, "").unwrap();
    assert!(unsaved(&tasks, run.task).is_none());
    let next = take(&tasks, run.task);
    assert_eq!(tasks.keep_unsaved(run, &typed("закъснял")).unwrap(), Heard::Late);
    assert!(unsaved(&tasks, run.task).is_none());
    assert_eq!(tasks.keep_unsaved(next, &typed("нов")).unwrap(), Heard::Changed);
}

#[test]
fn when_the_lead_session_got_a_result_is_remembered() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let run = start(&tasks, add(&tasks, 1, 101, &[], &[]));
    assert!(matches!(tasks.tell_lead(run), Err(Error::Not(State::Working))));
    tasks.result(run, &proved("цял")).unwrap();
    assert_eq!(tasks.told_lead(run.task).unwrap(), None);
    tasks.tell_lead(run).unwrap();
    let at = tasks.told_lead(run.task).unwrap();
    assert!(at.is_some());
    drop(tasks);
    let tasks = Tasks::open(folder.path()).unwrap();
    assert_eq!(tasks.told_lead(run.task).unwrap(), at);
    // Done again: that result is no more.
    tasks.again(run.task, None, "").unwrap();
    assert_eq!(tasks.told_lead(run.task).unwrap(), None);
}

#[test]
fn what_waited_for_him_is_cut_and_says_what_it_asked() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let run = start(&tasks, add(&tasks, 1, 101, &[], &[]));
    tasks.asks(run, "Да продължа ли?").unwrap();
    let waits = |tasks: &Tasks| tasks.queue().unwrap().waits_for_person;
    // In a program that runs nothing of this happens by itself.
    assert_eq!((state(&tasks, run.task), waits(&tasks)), (State::Waiting, vec![run.task]));
    assert!(matches!(Tasks::open(folder.path()), Err(Error::InUse)));
    assert_eq!((state(&tasks, run.task), waits(&tasks)), (State::Waiting, vec![run.task]));

    let tasks = Tasks::open(fallen(folder.path()).path()).unwrap();
    let after = tasks.task(run.task).unwrap();
    assert_eq!((after.state, after.cause), (State::Interrupted, Some(Cause::Restart)));
    assert_eq!(after.question.as_deref(), Some("Да продължа ли?"));
    assert!(waits(&tasks).is_empty());
    // The session that asked is gone, so what it asks now is of another time.
    assert_eq!(tasks.asks(run, "Да продължа ли?").unwrap(), Heard::Late);
    assert_eq!(tasks.works(run).unwrap(), Heard::Late);
    // Its answer can be found in the conversation, or it goes again, and the question goes.
    tasks.result(run, &Outcome { text: "т".into(), ..Outcome::default() }).unwrap();
    assert_eq!(tasks.task(run.task).unwrap().question, None);
}

#[test]
fn erased_and_dropped_texts_are_not_on_the_disk() {
    const TEXT: &str = "VERY-PRIVATE-WORDS";
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let on_disk = || {
        let files = fs::read_dir(folder.path()).unwrap().map(|e| e.unwrap().path());
        let holds = |bytes: Vec<u8>| bytes.windows(TEXT.len()).any(|w| w == TEXT.as_bytes());
        files.filter(|p| p.is_file()).any(|p| fs::read(p).is_ok_and(holds))
    };
    tasks.keep_unapproved(1, &corrected("k", TEXT)).unwrap();
    assert!(on_disk());
    tasks.drop_unapproved(1).unwrap();
    let run = start(&tasks, add(&tasks, 1, 101, &[], &[]));
    tasks.asks(run, TEXT).unwrap();
    tasks.keep_unsaved(run, &typed(TEXT)).unwrap();
    drop(tasks);
    let tasks = Tasks::open(folder.path()).unwrap();
    tasks.erase(run.task).unwrap();
    assert_eq!(tasks.task(run.task).unwrap().question, None);
    drop(tasks);
    assert!(!on_disk());
}

/// The database as the program made it before anything of this was kept.
#[test]
fn an_older_store_opens_with_all_that_it_had() {
    let folder = tempfile::tempdir().unwrap();
    let db = rusqlite::Connection::open(folder.path().join(DATABASE_FILE)).unwrap();
    db.execute_batch(include_str!("common/form-1.sql")).unwrap();
    drop(db);
    let tasks = Tasks::open(folder.path()).unwrap();
    let all = tasks.tasks(1).unwrap();
    let seen: Vec<_> = all.iter().map(|t| (t.name.as_str(), t.state)).collect();
    // The one that waited since then is cut like the one that worked.
    assert_eq!(
        seen,
        [("Каталог", State::Done), ("Класиране", State::Interrupted), ("Проверка", State::Queued)]
    );
    assert_eq!(all[1].question.as_deref(), Some("Кой номер?"));
    assert!(folder.path().join(COPIES_FOLDER).join("form-1-copy-1.sqlite").exists());
    tasks.keep_unapproved(1, &corrected("k", "ц")).unwrap();
    tasks.keep_unsaved(Run { task: 2, attempt: 1 }, &typed("т")).unwrap();
    drop(tasks);
    let tasks = Tasks::open(folder.path()).unwrap();
    assert!(kept(&tasks, 1).is_some() && unsaved(&tasks, 2).is_some());
    assert_eq!(fs::read_dir(folder.path().join(COPIES_FOLDER)).unwrap().count(), 1);
}
