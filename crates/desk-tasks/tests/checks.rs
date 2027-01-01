//! What the user has checked, and the files as they were then.

mod common;

use common::*;
use desk_tasks::{
    By, Content, Error, FileState, Gap, Heard, Kind, Outcome, Proof, State, Tasks, Worker,
};

fn file(size: u64, hour: i64, sum: Option<&str>) -> Content {
    Content::File { size, hour, born: 0, sum: sum.map(Into::into) }
}

fn states(all: &[(&str, Content)]) -> Vec<FileState> {
    all.iter().map(|(path, is)| FileState { path: (*path).into(), is: is.clone() }).collect()
}

fn proof(accept: usize, text: &str) -> Proof {
    Proof { accept, text: text.into() }
}

/// In review, with two conditions.
fn reviewed(tasks: &Tasks, outcome: &Outcome) -> desk_tasks::Run {
    let mut one = draft("а", &["src"], &[]);
    one.accept = vec!["първо".into(), "второ".into()];
    let key = tasks.new_key().unwrap();
    let number = tasks.approve(&key, 1, By::Person, &[order(101, one)]).unwrap().tasks[0];
    let run = start(tasks, number);
    tasks.result(run, outcome).unwrap();
    run
}

#[test]
fn the_same_content_is_the_same_file() {
    let then = file(5, 100, Some("a"));
    for (now, same) in [
        (file(5, 100, Some("a")), true),
        // Put back by Git, with another hour.
        (file(5, 900, Some("a")), true),
        (file(5, 900, Some("b")), false),
        // Not opened now: another hour is all that is known.
        (file(5, 100, None), true),
        (file(5, 900, None), false),
        (Content::Gone, false),
        (Content::Unfollowed, true),
    ] {
        assert_eq!(then.is_same(&now), same, "{now:?}");
        assert_eq!(now.is_same(&then), same, "{now:?}");
    }
    assert!(Content::Gone.is_same(&Content::Gone));
}

#[test]
fn a_check_keeps_the_files_as_they_were() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let files = vec!["src/a".to_owned(), "src/a".into(), "src/Ѝ.md".into()];
    let outcome = Outcome { text: "т".into(), files, proofs: vec![proof(0, "казано")] };
    let run = reviewed(&tasks, &outcome);
    let number = run.task;
    assert!(tasks.checked(number).unwrap().is_empty(), "what the session says keeps nothing");

    let first = states(&[
        ("src/a", file(1 << 40, 7, None)),
        ("src/a", Content::Gone),
        ("src/Ѝ.md", file(0, 8, Some("е3"))),
        ("src/няма", Content::Gone),
        ("src", Content::Unfollowed),
    ]);
    tasks.prove(number, &proof(0, "видях"), &first).unwrap();
    // The same condition once more, and then the other one.
    let second = states(&[("src/a", file(2, 9, Some("b")))]);
    tasks.prove(number, &proof(0, "пак видях"), &second).unwrap();
    tasks.prove(number, &proof(1, "пуснах го"), &first).unwrap();
    let mut kept = first.clone();
    kept.remove(1);
    kept.sort_by(|a, b| a.path.cmp(&b.path));
    let looked = |tasks: &Tasks| {
        let mut all = tasks.checked(number).unwrap();
        all.iter_mut().for_each(|one| one.files.sort_by(|a, b| a.path.cmp(&b.path)));
        all.into_iter().map(|one| one.files).collect::<Vec<_>>()
    };
    assert_eq!(looked(&tasks), [second.clone(), kept.clone()], "of each condition the last one");
    let task = tasks.task(number).unwrap();
    let all: Vec<_> = task.checks.iter().map(|c| (c.accept, c.text.as_str())).collect();
    assert_eq!(all, [(0, "видях"), (0, "пак видях"), (1, "пуснах го")]);
    assert!(task.checks.iter().all(|c| c.kind == Kind::Own && c.at.is_some()));

    tasks.accept(number, By::Person).unwrap();
    drop(tasks);
    let tasks = common::tasks(folder.path());
    assert_eq!(looked(&tasks), [second, kept.clone()], "after a restart");

    // Done, and a file was changed: he has looked again, at the first condition only.
    assert!(matches!(tasks.prove(number, &proof(0, "х"), &[]), Err(Error::Not(State::Done))));
    tasks.unfollow(number).unwrap();
    assert!(tasks.task(number).unwrap().unfollowed);
    let last = tasks.checked(number).unwrap()[0].check;
    let third = states(&[("src/a", file(3, 10, Some("c")))]);
    let before = tasks.task(number).unwrap();
    tasks.prove_again(number, &[last], &third).unwrap();
    assert_eq!(looked(&tasks), [third, kept]);
    let after = tasks.task(number).unwrap();
    assert!(!after.unfollowed, "a new check is followed");
    assert_eq!((after.state, after.changed_at), (State::Done, before.changed_at));
    assert_eq!(after.checks.len(), 3, "no check was added");
}

#[test]
fn a_check_of_another_task_is_not_touched() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let one = reviewed(&tasks, &proved("т")).task;
    tasks.prove(one, &proof(0, "видях"), &[]).unwrap();
    tasks.accept(one, By::Person).unwrap_err();
    tasks.prove(one, &proof(1, "видях"), &[]).unwrap();
    tasks.accept(one, By::Person).unwrap();
    let other = reviewed(&tasks, &proved("т")).task;
    let check = tasks.checked(one).unwrap()[0].check;
    tasks.prove_again(other, &[check], &states(&[("a", Content::Gone)])).unwrap();
    assert!(tasks.checked(one).unwrap()[0].files.is_empty());
}

#[test]
fn another_result_and_another_attempt_were_checked_by_nobody() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let mut outcome = proved("24 заявки");
    let run = reviewed(&tasks, &outcome);
    let number = run.task;
    let began = tasks.task(number).unwrap().began.unwrap();
    for accept in 0..2 {
        tasks.prove(number, &proof(accept, "видях"), &[]).unwrap();
    }
    // Another list of files, and other words of the session: the checks know their own files.
    outcome.files = vec!["src/a".into()];
    outcome.proofs.clear();
    assert_eq!(tasks.result(run, &outcome).unwrap(), Heard::Changed);
    assert!(tasks.task(number).unwrap().gaps().is_empty());
    outcome.text = "25 заявки".into();
    tasks.result(run, &outcome).unwrap();
    assert_eq!(tasks.task(number).unwrap().gaps(), [Gap::Proof(0), Gap::Proof(1)]);

    tasks.prove(number, &proof(0, "видях"), &[]).unwrap();
    let worker = Worker { session: 102, account: "a".into() };
    tasks.again(number, Some(&worker), "").unwrap();
    assert!(tasks.task(number).unwrap().checks.is_empty());
    std::thread::sleep(std::time::Duration::from_millis(5)); // fixed: the clock has to go on
    take(&tasks, number);
    assert!(tasks.task(number).unwrap().began.unwrap() > began);
}
