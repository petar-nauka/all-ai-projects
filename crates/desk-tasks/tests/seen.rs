//! Commands that were seen to end, files that were seen to be written, and what they vouch for.

mod common;

use common::*;
use desk_tasks::{
    By, Content, Error, FileState, Gap, Heard, Kind, Outcome, Proof, Ran, Run, State, Tasks,
    at_the_run, command_of, moves,
};

fn at(path: &str, hour: i64) -> FileState {
    let is = Content::File { size: 5, hour, born: 0, sum: Some(format!("{path}{hour}")) };
    FileState { path: path.into(), is }
}

/// Ended at `ended`, begun ten earlier.
fn ran(command: &str, good: bool, ended: i64) -> Ran {
    let code = Some(if good { 0 } else { 1 });
    let began = ended - 10;
    Ran {
        id: 0,
        command: command.into(),
        folder: "".into(),
        sure: true,
        good,
        code,
        began,
        at: ended,
    }
}

fn result(files: &[&str]) -> Outcome {
    let files = files.iter().map(|f| (*f).into()).collect();
    Outcome { text: "т".into(), files, proofs: vec![] }
}

/// In work, with one condition that names a command and one that does not.
fn working(tasks: &Tasks) -> Run {
    let mut one = draft("а", &["src"], &[]);
    one.accept = vec!["`npm test` минава".into(), "чете се лесно".into()];
    let key = tasks.new_key().unwrap();
    let number = tasks.approve(&key, 1, By::Person, &[order(101, one)]).unwrap().tasks[0];
    start(tasks, number)
}

#[test]
fn a_condition_names_a_command_only_when_it_is_the_one_thing_in_quotes() {
    for (accept, command) in [
        ("`npm test` минава", Some("npm test")),
        ("Минава: ` cargo test --all `.", Some("cargo test --all")),
        ("npm test минава", None),
        ("`a` и `b`", None),
        ("` `", None),
        ("една ` сама", None),
    ] {
        assert_eq!(command_of(accept), command, "{accept}");
    }
}

#[test]
fn a_command_that_a_condition_names_is_its_check() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let run = working(&tasks);
    let number = run.task;
    let files = [at("src/a", 80), at("src/b", 95)];
    // Other words, or the same ones in another folder, are another command.
    tasks.ran(run, &ran("npm test -- --only a", true, 50), &files).unwrap();
    let elsewhere = Ran { folder: "other".into(), ..ran("npm test", true, 60) };
    tasks.ran(run, &elsewhere, &files).unwrap();
    assert!(tasks.task(number).unwrap().checks.is_empty());
    // Nothing of what is no check is on the disk.
    let secret = "curl -H 'Authorization: Bearer SECRET-WORD'";
    assert_eq!(tasks.ran(run, &ran(secret, true, 70), &files).unwrap(), Heard::Same);
    assert!(!is_on_disk(folder.path(), "SECRET-WORD") && !is_on_disk(folder.path(), "--only"));

    assert_eq!(tasks.ran(run, &ran(" npm test ", true, 100), &files).unwrap(), Heard::Changed);
    let check = tasks.task(number).unwrap().checks.remove(0);
    assert_eq!((check.accept, check.kind, check.at), (0, Kind::Seen, Some(100)));
    assert_eq!((check.text.as_str(), check.ran.as_ref().unwrap().code), ("npm test", Some(0)));
    assert!(check.vouches() && check.again.is_none());
    // b was written while it ran.
    assert_eq!(tasks.checked(number).unwrap()[0].files, [at("src/a", 80)]);

    // The last one takes its place, and a bad one vouches for nothing.
    tasks.ran(run, &ran("npm test", false, 200), &files).unwrap();
    tasks.result(run, &result(&["src/a"])).unwrap();
    let task = tasks.task(number).unwrap();
    assert_eq!((task.checks.len(), task.checks[0].vouches()), (1, false));
    assert_eq!(task.gaps(), [Gap::Proof(0), Gap::Proof(1)]);
    assert!(tasks.checked(number).unwrap().is_empty());
    // An earlier attempt says nothing more.
    let old = Run { attempt: 0, ..run };
    assert_eq!(tasks.ran(old, &ran("npm test", true, 300), &[]).unwrap(), Heard::Late);
    // While it waits for the user, the same command counts again.
    tasks.ran(run, &ran("npm test", true, 400), &files).unwrap();
    assert_eq!(tasks.task(number).unwrap().gaps(), [Gap::Proof(1)]);
    let long = "а".repeat(2001);
    assert!(tasks.ran(run, &ran(&long, true, 500), &[]).is_err());
}

fn is_on_disk(folder: &std::path::Path, word: &str) -> bool {
    let files = std::fs::read_dir(folder).unwrap().map(|one| one.unwrap().path());
    let holds = |bytes: Vec<u8>| bytes.windows(word.len()).any(|part| part == word.as_bytes());
    files.filter(|one| one.is_file()).any(|one| std::fs::read(one).is_ok_and(holds))
}

#[test]
fn a_command_that_may_have_run_elsewhere_can_only_take_away() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let run = working(&tasks);
    let unsure = |good, ended| Ran { sure: false, ..ran("npm test", good, ended) };
    let last = || {
        let check = tasks.task(run.task).unwrap().checks.pop();
        check.and_then(|one| one.ran).map(|ran| (ran.at, ran.good))
    };
    assert_eq!(tasks.ran(run, &unsure(true, 50), &[]).unwrap(), Heard::Same);
    assert_eq!(last(), None);
    tasks.ran(run, &unsure(false, 55), &[]).unwrap();
    assert_eq!(last(), Some((55, false)), "also when nothing was seen before it");
    tasks.ran(run, &ran("npm test", true, 60), &[]).unwrap();
    tasks.ran(run, &unsure(false, 80), &[]).unwrap();
    assert_eq!(last(), Some((80, false)), "a bad end counts, wherever it was");
    tasks.ran(run, &unsure(true, 90), &[]).unwrap();
    assert_eq!(last(), Some((80, false)));
    for (command, may) in [
        ("cd app && dir", true),
        ("Set-Location app", true),
        ("(pushd app)", true),
        ("abcd cd-rom", false),
        ("npm test", false),
    ] {
        assert_eq!(moves(command), may, "{command}");
    }
}

#[test]
fn on_a_copy_of_its_own_no_command_is_a_check_by_itself() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let mut one = draft("а", &["src"], &[]);
    one.accept = vec!["`npm test` минава".into()];
    let key = tasks.new_key().unwrap();
    let order = desk_tasks::Order { own_copy: true, ..order(101, one) };
    let number = tasks.approve(&key, 1, By::Person, &[order]).unwrap().tasks[0];
    let run = start(&tasks, number);
    // In the original, before it went to its copy.
    for good in [true, false] {
        assert_eq!(tasks.ran(run, &ran("npm test", good, 50), &[]).unwrap(), Heard::Same);
    }
    assert!(tasks.task(number).unwrap().checks.is_empty());
    let copy = |good, ended| Ran { folder: "C:/copy".into(), ..ran("npm test", good, ended) };
    tasks.result(run, &result(&[])).unwrap();
    tasks.prove_by(number, 0, &copy(true, 60), &[], &[]).unwrap();
    assert!(tasks.task(number).unwrap().gaps().is_empty());
    // The one that he chose has failed since then, in its own folder.
    assert_eq!(tasks.ran(run, &ran("npm test", false, 70), &[]).unwrap(), Heard::Same);
    assert_eq!(tasks.ran(run, &copy(false, 80), &[]).unwrap(), Heard::Changed);
    assert_eq!(tasks.task(number).unwrap().gaps(), [Gap::Proof(0)]);
}

#[test]
fn what_is_written_while_the_result_waits_is_of_the_last_task() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let first = working(&tasks);
    tasks.result(first, &result(&["src/a"])).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5)); // later than the result of the first
    let second = working(&tasks);
    let turn = tasks.task(second.task).unwrap().began.unwrap();
    let wrote = |path: &str| tasks.wrote(1, Some(101), turn, 9, &[path.into()]).unwrap();
    let own = |number: i64| {
        let all = tasks.writes(number).unwrap().into_iter().filter(|one| one.own);
        all.map(|one| one.path).collect::<Vec<_>>()
    };
    assert_eq!(wrote("src/b"), [second.task]);
    tasks.result(second, &result(&["src/b"])).unwrap();
    assert_eq!(wrote("package.json"), [second.task]);
    assert_eq!(own(second.task), ["package.json", "src/b"]);
    assert!(own(first.task).is_empty(), "it waits too, but it is not the last one");
    tasks.prove(second.task, &Proof { accept: 0, text: "четох".into() }, &[]).unwrap();
    tasks.prove(second.task, &Proof { accept: 1, text: "четох".into() }, &[]).unwrap();
    tasks.accept(second.task, By::Person).unwrap();
    assert_eq!(wrote("src/c"), [first.task]);
}

#[test]
fn the_user_says_which_command_is_the_check() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let run = working(&tasks);
    let number = run.task;
    // Also one that may have run in another folder: he knows it.
    let lint = Ran { sure: false, ..ran("npm run lint", true, 100) };
    let then = [at("src/a", 80)];
    let early = tasks.prove_by(number, 1, &lint, &then, &[]);
    assert!(matches!(early, Err(Error::Not(State::Working))));
    tasks.result(run, &result(&["src/a", "src/old", "src/new"])).unwrap();
    // a is another one now; it was seen when the command ended.
    let now = [at("src/a", 150), at("src/old", 10), at("src/new", 150)];
    tasks.prove_by(number, 1, &lint, &then, &now).unwrap();
    assert_eq!(tasks.checked(number).unwrap()[0].files, [at("src/a", 80), at("src/old", 10)]);
    assert_eq!(tasks.last_files(number).unwrap().len(), 3, "he had them as they are now");
    assert!(tasks.prove_by(number, 2, &lint, &then, &now).is_err());
    let bad = tasks.prove_by(number, 0, &ran("dir", false, 300), &[], &now);
    assert!(matches!(bad, Err(Error::EndedBadly)));
    assert_eq!(tasks.task(number).unwrap().gaps(), [Gap::Proof(0)]);

    // He looked at the later files: the hour of the command stays.
    let check = tasks.task(number).unwrap().checks[0].id;
    tasks.prove_again(number, &[check], &now).unwrap();
    let again = tasks.task(number).unwrap().checks.remove(0);
    assert_eq!(again.at, Some(100));
    assert!(again.again.is_some());
    assert_eq!(tasks.checked(number).unwrap()[0].files.len(), 3);

    // Other words of the result leave it; what he had read goes.
    tasks.prove(number, &Proof { accept: 0, text: "четох".into() }, &[]).unwrap();
    tasks.result(run, &Outcome { text: "друго".into(), ..result(&["src/a"]) }).unwrap();
    let kinds: Vec<_> = tasks.task(number).unwrap().checks.iter().map(|c| c.kind).collect();
    assert_eq!(kinds, [Kind::Seen]);

    tasks.prove(number, &Proof { accept: 0, text: "четох".into() }, &[]).unwrap();
    tasks.accept(number, By::Person).unwrap();
    assert_eq!(tasks.ran(run, &ran("npm test", true, 900), &[]).unwrap(), Heard::Late);
}

#[test]
fn an_earlier_good_end_does_not_hide_a_later_bad_one() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let run = working(&tasks);
    let good = ran("npm test", true, 60);
    tasks.ran(run, &good, &[]).unwrap();
    tasks.ran(run, &ran("npm test", false, 80), &[]).unwrap();
    tasks.result(run, &result(&[])).unwrap();
    for accept in [0, 1] {
        let refused = tasks.prove_by(run.task, accept, &good, &[], &[]);
        assert!(matches!(refused, Err(Error::EndedBadly)));
    }
    assert_eq!(tasks.failed_checks(1, 0).unwrap().len(), 1);
    // One that ended well after it is another word.
    tasks.prove_by(run.task, 0, &ran("npm test", true, 90), &[], &[]).unwrap();
    assert!(tasks.failed_checks(1, 0).unwrap().is_empty());
}

#[test]
fn the_files_stay_as_he_last_had_them() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let run = working(&tasks);
    let number = run.task;
    tasks.result(run, &result(&["src/a"])).unwrap();
    tasks.keep_last(number, &[at("src/a", 10)]).unwrap();
    // The result is saved once more, with another file: nobody has shown him the first again.
    tasks.keep_last(number, &[at("src/a", 20), at("src/b", 20)]).unwrap();
    assert_eq!(tasks.last_files(number).unwrap(), [at("src/a", 10), at("src/b", 20)]);
    let read = Proof { accept: 1, text: "четох".into() };
    tasks.prove(number, &read, &[at("src/a", 30)]).unwrap();
    assert_eq!(tasks.last_files(number).unwrap(), [at("src/a", 30)]);
    tasks.again(number, None, "").unwrap();
    assert!(tasks.last_files(number).unwrap().is_empty());
}

#[test]
fn files_that_only_the_result_names_were_there_when_they_are_older() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let run = working(&tasks);
    let number = run.task;
    tasks.ran(run, &ran("npm test", true, 100), &[at("src/a", 80)]).unwrap();
    tasks.result(run, &result(&["src/A", "src/old", "src/late"])).unwrap();
    let gone = FileState { path: "src/gone".into(), is: Content::Gone };
    let now = [at("src/A", 400), at("src/old", 10), at("src/late", 91), gone];
    tasks.complete_seen(number, &now).unwrap();
    let mut a = at("src/a", 80);
    a.path = "src/A".into();
    assert_eq!(tasks.checked(number).unwrap()[0].files, [a, at("src/old", 10)]);
    assert!(at_the_run(90, &[], &[at("x", 91)]).is_empty());
    // Copied there later, with the hour of its writing.
    let mut copied = at("x", 10);
    if let Content::File { born, .. } = &mut copied.is {
        *born = 91;
    }
    assert!(at_the_run(90, &[], &[copied]).is_empty());
}

#[test]
fn who_wrote_a_file_last_is_known_only_when_it_was_seen() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let run = working(&tasks);
    let number = run.task;
    let began = tasks.task(number).unwrap().began.unwrap();
    let wrote =
        |session, turn, at, path: &str| tasks.wrote(1, session, turn, at, &[path.into()]).unwrap();
    assert!(wrote(Some(101), began - 1, 1, "src/before").is_empty(), "a turn from before the task");
    assert_eq!(wrote(Some(101), began, 2, "src/a"), [number]);
    assert!(wrote(Some(202), began, 3, "src/other").is_empty(), "nobody asked about that one");
    assert_eq!(wrote(Some(202), began, 4, "SRC/A"), [number]);
    let seen = |number| {
        let all = tasks.writes(number).unwrap().into_iter();
        all.map(|one| (one.path, one.session, one.at, one.own)).collect::<Vec<_>>()
    };
    assert_eq!(seen(number), [("src/a".to_owned(), Some(202), 4, true)]);
    tasks.result(run, &result(&["src/a", "src/b"])).unwrap();
    // The user, in the editor; and the same session, for something else.
    wrote(None, 0, 5, "src/b");
    assert_eq!(wrote(Some(101), began + 9, 6, "src/a"), [number]);
    let b = ("src/b".to_owned(), None, 5, false);
    assert_eq!(seen(number), [("src/a".to_owned(), Some(101), 6, true), b]);
    assert!(tasks.wrote(2, Some(101), began, 7, &["src/a".into()]).unwrap().is_empty());
    assert_eq!(seen(number)[0].2, 6, "another project");
    tasks.again(number, None, "").unwrap();
    assert!(seen(number).is_empty());
}

#[test]
fn a_check_that_failed_is_told_until_something_later_holds() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = common::tasks(folder.path());
    let run = working(&tasks);
    let number = run.task;
    let failed = |since| {
        let all = tasks.failed_checks(1, since).unwrap().into_iter();
        all.map(|one| (one.task, one.session, one.at)).collect::<Vec<_>>()
    };
    // Not a check of anything.
    tasks.ran(run, &ran("npm run lint", false, 100), &[]).unwrap();
    assert!(failed(0).is_empty());
    tasks.ran(run, &ran("npm test", false, 200), &[]).unwrap();
    assert_eq!(failed(0), [(number, 101, 200)]);
    assert!(failed(200).is_empty(), "he was here then");
    assert!(tasks.failed_checks(2, 0).unwrap().is_empty());
    tasks.ran(run, &ran("npm test", true, 300), &[]).unwrap();
    assert!(failed(0).is_empty());
    tasks.ran(run, &ran("npm test", false, 400), &[]).unwrap();
    tasks.result(run, &result(&[])).unwrap();
    tasks.prove(number, &Proof { accept: 0, text: "четох".into() }, &[]).unwrap();
    assert!(failed(0).is_empty(), "he has checked it himself since");
}
