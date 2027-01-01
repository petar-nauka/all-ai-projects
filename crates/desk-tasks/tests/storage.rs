//! What stays after a restart, and a database that is not as it should be.

mod common;

use common::*;
use desk_tasks::{
    By, COPIES_FOLDER, Cause, Content, DATABASE_FILE, Error, FileState, Heard, Limits, Outcome,
    Proof, State, Take, Tasks,
};
use std::fs;
use std::path::Path;

#[test]
fn a_restart_in_every_state() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    tasks.set_limits(Limits { total: 9, in_project: 9, waiting_counts: false }).unwrap();
    let new = |n: i64| add(&tasks, 1, 100 + n, &[], &[]);
    let queued = new(1);
    let needs = add(&tasks, 1, 102, &[], &[&format!("#{queued}")]);
    let handed = take(&tasks, new(3));
    let working = start(&tasks, new(4));
    let aside = start(&tasks, add(&tasks, 1, 10, &[], &[]));
    tasks.steps_aside(aside).unwrap();
    let waiting = start(&tasks, new(5));
    tasks.asks(waiting, "Да продължа ли?").unwrap();
    let review = start(&tasks, new(6));
    tasks.result(review, &Outcome { text: "т".into(), ..Outcome::default() }).unwrap();
    let done = start(&tasks, new(7));
    finish(&tasks, done);
    let failed = start(&tasks, new(8));
    tasks.failed(failed, "server_error").unwrap();
    let stopped = new(9);
    tasks.stop(stopped).unwrap();
    let before = tasks.tasks(1).unwrap();
    let queue = tasks.queue().unwrap();
    assert_eq!(queue.may_start, [queued]);
    drop(tasks);

    let tasks = Tasks::open(folder.path()).unwrap();
    let after = tasks.tasks(1).unwrap();
    let was_in_work = [handed, working, aside, waiting];
    for (before, after) in before.iter().zip(&after) {
        if was_in_work.iter().any(|run| run.task == after.number) {
            assert_eq!((after.state, after.cause), (State::Interrupted, Some(Cause::Restart)));
            assert_eq!((after.handed, after.aside), (false, false));
            assert_eq!(before.question, after.question);
        } else {
            assert!(before == after, "{before:?}\n{after:?}");
        }
    }
    let queue = tasks.queue().unwrap();
    assert_eq!((queue.in_work.len(), queue.may_start), (0, vec![queued]));
    assert_eq!((queue.waiting.len(), queue.waiting[0].0), (1, needs));
    assert!(queue.waits_for_person.is_empty());
    assert_eq!(tasks.limits().unwrap().total, 9);
    // Opening it again runs nothing, and neither does an event of the time before.
    for run in was_in_work {
        assert_eq!(tasks.take(run.task).unwrap(), Take::Known(State::Interrupted));
        assert_eq!(tasks.works(run).unwrap(), Heard::Late);
        assert_eq!(tasks.task(run.task).unwrap().attempt, 1);
    }
    // A result that is found in the conversation is taken, and only the user starts it again.
    assert_eq!(tasks.result(working, &proved("намерено")).unwrap(), Heard::Changed);
    assert_eq!(tasks.again(handed.task, None, "").unwrap(), Heard::Changed);
    assert_eq!(take(&tasks, handed.task).attempt, 2);
}

#[test]
fn a_program_that_falls_leaves_the_same() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let run = take(&tasks, add(&tasks, 1, 101, &[], &[]));
    // The files as they are on the disk at this moment, without a proper end.
    let fallen = tempfile::tempdir().unwrap();
    for name in [DATABASE_FILE.to_owned(), format!("{DATABASE_FILE}-wal")] {
        fs::copy(folder.path().join(&name), fallen.path().join(&name)).unwrap();
    }
    let tasks = Tasks::open(fallen.path()).unwrap();
    assert_eq!(state(&tasks, run.task), State::Interrupted);
    assert_eq!(tasks.take(run.task).unwrap(), Take::Known(State::Interrupted));
}

#[test]
fn a_second_window_is_refused_and_changes_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let run = start(&tasks, add(&tasks, 1, 101, &[], &[]));
    assert!(matches!(Tasks::open(folder.path()), Err(Error::InUse)));
    assert_eq!(state(&tasks, run.task), State::Working);
    drop(tasks);
    assert!(Tasks::open(folder.path()).is_ok());
}

fn refused_as_it_is(folder: &Path, expected: fn(&Error) -> bool) {
    let file = folder.join(DATABASE_FILE);
    let before = fs::read(&file).unwrap();
    let error = Tasks::open(folder).map(|_| ()).unwrap_err();
    assert!(expected(&error), "{error:?}");
    assert!(fs::read(&file).unwrap() == before, "the file was changed");
    let beside: Vec<_> = fs::read_dir(folder).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(beside, [DATABASE_FILE], "nothing beside it");
}

#[test]
fn a_damaged_database_is_said_and_left_as_it_is() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    for n in 0..200 {
        add(&tasks, 1, n, &["src"], &[]);
    }
    drop(tasks);
    let file = folder.path().join(DATABASE_FILE);
    let whole = fs::read(&file).unwrap();
    let damaged = |e: &Error| matches!(e, Error::Damaged);

    // No database at all; the beginning gone; a hole in the middle; the end gone.
    fs::write(&file, "това не е база").unwrap();
    refused_as_it_is(folder.path(), damaged);
    let mut bytes = whole.clone();
    bytes[..100].fill(0);
    fs::write(&file, &bytes).unwrap();
    refused_as_it_is(folder.path(), damaged);
    let mut bytes = whole.clone();
    let middle = bytes.len() / 2;
    bytes[middle..middle + 8192].fill(0xAA);
    fs::write(&file, &bytes).unwrap();
    refused_as_it_is(folder.path(), damaged);
    fs::write(&file, &whole[..middle / 4096 * 4096]).unwrap();
    refused_as_it_is(folder.path(), damaged);

    // Any page, also one that an opening does not read by itself.
    for page in 0..whole.len() / 4096 {
        let mut bytes = whole.clone();
        bytes[page * 4096..][..4096].fill(0xAA);
        fs::write(&file, &bytes).unwrap();
        refused_as_it_is(folder.path(), damaged);
    }

    fs::write(&file, &whole).unwrap();
    assert_eq!(Tasks::open(folder.path()).unwrap().tasks(1).unwrap().len(), 200);
}

#[test]
fn a_database_of_someone_else_and_a_later_one_are_left_alone() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join(DATABASE_FILE);
    let db = rusqlite::Connection::open(&file).unwrap();
    db.execute_batch("CREATE TABLE notes (text TEXT)").unwrap();
    drop(db);
    refused_as_it_is(folder.path(), |e| matches!(e, Error::Damaged));

    fs::remove_file(&file).unwrap();
    drop(common::tasks(folder.path()));
    let db = rusqlite::Connection::open(&file).unwrap();
    db.pragma_update(None, "user_version", 99).unwrap();
    db.close().unwrap();
    refused_as_it_is(folder.path(), |e| matches!(e, Error::Newer));
}

#[test]
fn the_database_is_never_in_a_project() {
    let project = tempfile::tempdir().unwrap();
    let folder = project.path().join("Данни");
    let tasks = Tasks::open(&folder).unwrap();
    let path = project.path().to_str().unwrap();
    for inside in [path.to_owned(), path.to_uppercase(), folder.to_str().unwrap().into()] {
        assert!(matches!(tasks.set_project(1, &inside, None), Err(Error::InsideProject)));
    }
    tasks.set_project(1, &format!("{path}2"), None).unwrap();
    tasks.set_project(2, folder.join("вътре").to_str().unwrap(), None).unwrap();
}

#[test]
fn a_number_is_never_used_again() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let first = add(&tasks, 1, 101, &[], &[]);
    let last = add(&tasks, 1, 102, &[], &[&format!("#{first}")]);
    let run = start(&tasks, first);
    assert!(matches!(tasks.forget_project(1), Err(Error::Not(State::Working))));
    finish(&tasks, run);
    tasks.forget_project(1).unwrap();
    assert!(matches!(tasks.forget_project(1), Err(Error::NoProject)));
    assert!(matches!(tasks.task(last), Err(Error::NoTask)));
    drop(tasks);
    let tasks = common::tasks(folder.path());
    assert_eq!(add(&tasks, 1, 101, &[], &[]), last + 1);
}

#[test]
fn erased_texts_are_not_on_the_disk() {
    const TEXT: &str = "VERY-PRIVATE-WORDS";
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let mut one = draft(TEXT, &[TEXT], &[]);
    (one.goal, one.expected, one.accept) = (TEXT.into(), TEXT.into(), vec![TEXT.into()]);
    let number = tasks.approve("k", 1, By::Person, &[order(101, one)]).unwrap().tasks[0];
    let next = add(&tasks, 1, 102, &[], &[&format!("#{number}")]);
    assert!(matches!(tasks.erase(number), Err(Error::Not(State::Queued))));
    let run = start(&tasks, number);
    tasks.asks(run, TEXT).unwrap();
    tasks.works(run).unwrap();
    let mut outcome = proved(TEXT);
    outcome.files = vec![TEXT.into()];
    tasks.result(run, &outcome).unwrap();
    let file = FileState { path: TEXT.into(), is: Content::Gone };
    tasks.prove(number, &Proof { accept: 0, text: TEXT.into() }, &[file]).unwrap();
    tasks.accept(number, By::Person).unwrap();
    let on_disk = || {
        let files = fs::read_dir(folder.path()).unwrap().map(|e| e.unwrap().path());
        let holds = |bytes: Vec<u8>| bytes.windows(TEXT.len()).any(|w| w == TEXT.as_bytes());
        files.filter(|p| p.is_file()).any(|p| fs::read(p).is_ok_and(holds))
    };
    tasks.erase(number).unwrap();
    // What depended on it still may start.
    assert_eq!(tasks.queue().unwrap().may_start, [next]);
    assert_eq!(state(&tasks, number), State::Done);
    drop(tasks);
    assert!(!on_disk());

    // The texts of a task that was erased are gone for a new attempt too.
    let tasks = common::tasks(folder.path());
    tasks.stop(next).unwrap();
    tasks.erase(next).unwrap();
    assert!(matches!(tasks.again(next, None, ""), Err(Error::Text(_))));
}

#[test]
fn a_new_database_makes_no_copy() {
    let folder = tempfile::tempdir().unwrap();
    drop(Tasks::open(&folder.path().join("ново/място")).unwrap());
    assert!(!folder.path().join("ново/място").join(COPIES_FOLDER).exists());
}
