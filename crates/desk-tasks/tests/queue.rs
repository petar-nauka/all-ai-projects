//! What may start, what waits and why.

mod common;

use common::*;
use desk_tasks::{By, Error, Heard, InWork, Limits, State, Take, Why};

#[test]
fn four_in_all_and_two_in_a_project() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    let of = |project: i64| -> Vec<i64> {
        (1..=3).map(|n| add(&tasks, project, project * 100 + n, &[], &[])).collect()
    };
    let (a, b, c) = (of(1), of(2), of(3));
    let queue = tasks.queue().unwrap();
    // Turns between the projects, then the order inside each.
    assert_eq!(queue.may_start, [a[0], b[0], c[0], a[1]]);
    let total = Why::Total { limit: 4 };
    assert_eq!(
        queue.waiting,
        [
            (a[2], vec![total.clone(), Why::Project { limit: 2 }]),
            (b[1], vec![total.clone()]),
            (b[2], vec![total.clone()]),
            (c[1], vec![total.clone()]),
            (c[2], vec![total.clone()]),
        ]
    );
    assert!(queue.in_work.is_empty());

    for number in queue.may_start {
        start(&tasks, number);
    }
    let queue = tasks.queue().unwrap();
    assert_eq!((queue.in_work.len(), queue.may_start.len(), queue.waiting.len()), (4, 0, 5));
    // What the queue says, it also holds to.
    let why = vec![total, Why::Project { limit: 2 }];
    assert_eq!(tasks.take(a[2]).unwrap(), Take::NotYet(why));
    assert_eq!(state(&tasks, a[2]), State::Queued);
}

#[test]
fn the_limits_change_while_tasks_run() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    let all: Vec<_> = (0..9).map(|n| add(&tasks, 1, 100 + n, &[], &[])).collect();
    assert_eq!(tasks.queue().unwrap().may_start, all[..2]);
    let limits = |total, in_project| Limits { total, in_project, waiting_counts: false };
    // Seven in one project, as the plan asks.
    tasks.set_limits(limits(7, 7)).unwrap();
    assert_eq!(tasks.queue().unwrap().may_start, all[..7]);
    let runs: Vec<_> = all[..7].iter().map(|n| start(&tasks, *n)).collect();
    // Lower than what runs: nothing stops, and nothing starts until there is room.
    tasks.set_limits(limits(4, 2)).unwrap();
    assert_eq!(tasks.queue().unwrap().in_work.len(), 7);
    for run in &runs[..5] {
        assert!(tasks.queue().unwrap().may_start.is_empty());
        finish(&tasks, *run);
    }
    assert!(tasks.queue().unwrap().may_start.is_empty());
    finish(&tasks, runs[5]);
    assert_eq!(tasks.queue().unwrap().may_start, [all[7]]);
    for wrong in [limits(0, 1), limits(1, 0), limits(101, 1)] {
        assert!(matches!(tasks.set_limits(wrong), Err(Error::BadLimits)));
    }
    assert_eq!(tasks.limits().unwrap(), limits(4, 2));
}

#[test]
fn a_task_waits_until_what_it_depends_on_is_done_and_not_only_ready() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    let first = add(&tasks, 1, 101, &[], &[]);
    let second = add(&tasks, 1, 102, &[], &[&format!("#{first}")]);
    let waits = |state| {
        let queue = tasks.queue().unwrap();
        assert_eq!(queue.waiting, [(second, vec![Why::Depends { task: first, state }])]);
    };
    waits(State::Queued);
    let run = start(&tasks, first);
    waits(State::Working);
    tasks.failed(run, "rate_limit").unwrap();
    waits(State::Failed);
    tasks.again(first, None, "").unwrap();
    let run = start(&tasks, first);
    tasks.result(run, &proved("готово")).unwrap();
    waits(State::Review);
    check(&tasks, first);
    tasks.accept(first, By::Person).unwrap();
    assert_eq!(tasks.queue().unwrap().may_start, [second]);
}

#[test]
fn projects_take_turns_over_time() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    tasks.set_limits(Limits { total: 1, in_project: 1, waiting_counts: false }).unwrap();
    // The first project has many, and they were there first.
    let a: Vec<_> = (0..4).map(|n| add(&tasks, 1, 100 + n, &[], &[])).collect();
    let b: Vec<_> = (0..2).map(|n| add(&tasks, 2, 200 + n, &[], &[])).collect();
    let mut order = vec![];
    while let Some(next) = tasks.queue().unwrap().may_start.first().copied() {
        finish(&tasks, start(&tasks, next));
        order.push(next);
    }
    assert_eq!(order, [a[0], b[0], a[1], b[1], a[2], a[3]]);
}

#[test]
fn the_lead_goes_first_and_steps_aside_for_the_others() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    let others: Vec<_> = (0..3).map(|n| add(&tasks, 1, 100 + n, &[], &[])).collect();
    let lead = add(&tasks, 1, 10, &[], &[]);
    assert_eq!(tasks.queue().unwrap().may_start, [lead, others[0]]);
    let run = start(&tasks, lead);
    let other = start(&tasks, others[0]);
    assert!(tasks.queue().unwrap().may_start.is_empty());
    assert!(matches!(tasks.steps_aside(other), Err(Error::NotLead)));
    assert_eq!(tasks.steps_aside(run).unwrap(), Heard::Changed);
    assert_eq!(tasks.steps_aside(run).unwrap(), Heard::Same);
    let queue = tasks.queue().unwrap();
    assert_eq!(queue.may_start, [others[1]]);
    // It is still in work, and its session gets no second task.
    assert!(queue.in_work.contains(&InWork { task: lead, project: 1, handed: false, aside: true }));
    let second = add(&tasks, 1, 10, &[], &[]);
    let why = tasks.queue().unwrap().waiting.into_iter().find(|w| w.0 == second).unwrap().1;
    assert!(why.contains(&Why::Session { task: lead }));
    // It comes back when it is given the results, also when the places are taken.
    start(&tasks, others[1]);
    assert_eq!(tasks.works(run).unwrap(), Heard::Changed);
    assert_eq!(tasks.queue().unwrap().in_work.len(), 3);
    assert!(tasks.queue().unwrap().may_start.is_empty());
    // Another session leads now.
    tasks.set_project(1, r"C:\Проекти\1", Some(100)).unwrap();
    assert!(matches!(tasks.steps_aside(run), Err(Error::NotLead)));
    assert_eq!(tasks.steps_aside(other).unwrap(), Heard::Changed);
}

#[test]
fn two_tasks_and_one_file() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    let first = add(&tasks, 1, 101, &["src/Ranking.php"], &[]);
    let second = add(&tasks, 1, 102, &["docs", r"SRC\ranking.php"], &[]);
    let queue = tasks.queue().unwrap();
    assert_eq!(queue.may_start, [first]);
    let why = vec![Why::File { file: r"SRC\ranking.php".into(), task: first }];
    assert_eq!(queue.waiting, [(second, why.clone())]);

    let run = start(&tasks, first);
    assert_eq!(tasks.take(second).unwrap(), Take::NotYet(why.clone()));
    // A question in the middle does not free the file.
    tasks.asks(run, "Да продължа ли?").unwrap();
    assert_eq!(tasks.take(second).unwrap(), Take::NotYet(why));
    // A copy of its own does.
    tasks.set_own_copy(second, true).unwrap();
    assert_eq!(tasks.queue().unwrap().may_start, [second]);
    tasks.set_own_copy(second, false).unwrap();
    // So does a result.
    tasks.works(run).unwrap();
    tasks.result(run, &proved("готово")).unwrap();
    assert_eq!(tasks.queue().unwrap().may_start, [second]);
    take(&tasks, second);
    assert!(matches!(tasks.set_own_copy(second, true), Err(Error::Not(State::Queued))));
}

#[test]
fn one_file_seen_from_two_projects() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    tasks.set_project(2, r"c:\проекти\1\docs", None).unwrap();
    let first = add(&tasks, 1, 101, &["docs/a.md"], &[]);
    let second = add(&tasks, 2, 201, &["A.md"], &[]);
    let queue = tasks.queue().unwrap();
    assert_eq!(queue.may_start, [first]);
    assert_eq!(queue.waiting, [(second, vec![Why::File { file: "A.md".into(), task: first }])]);
}

#[test]
fn one_session_has_one_task_at_a_time() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    let first = add(&tasks, 1, 101, &[], &[]);
    let second = add(&tasks, 1, 101, &[], &[]);
    assert_eq!(tasks.queue().unwrap().waiting, [(second, vec![Why::Session { task: first }])]);
    let run = start(&tasks, first);
    tasks.result(run, &proved("готово")).unwrap();
    assert_eq!(tasks.queue().unwrap().may_start, [second]);
}

#[test]
fn a_question_holds_back_only_what_depends_on_it() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    let asks = add(&tasks, 1, 101, &[], &[]);
    let needs = add(&tasks, 1, 102, &[], &[&format!("#{asks}")]);
    let others: Vec<_> = (3..6).map(|n| add(&tasks, 1, 100 + n, &[], &[])).collect();
    let run = start(&tasks, asks);
    start(&tasks, others[0]);
    assert!(tasks.queue().unwrap().may_start.is_empty());
    assert_eq!(tasks.asks(run, "Да ги показвам ли отделно?").unwrap(), Heard::Changed);
    let queue = tasks.queue().unwrap();
    // It gives its place to another.
    assert_eq!((queue.waits_for_person, queue.may_start), (vec![asks], vec![others[1]]));
    let why = Why::Depends { task: asks, state: State::Waiting };
    assert!(queue.waiting.contains(&(needs, vec![why, Why::Project { limit: 2 }])));
    // Unless the setting says that a question keeps the place.
    tasks.set_limits(Limits { waiting_counts: true, ..Limits::default() }).unwrap();
    assert!(tasks.queue().unwrap().may_start.is_empty());
    tasks.set_limits(Limits::default()).unwrap();
    // The answer brings it back though the place was given: work is not held in the middle.
    start(&tasks, others[1]);
    assert_eq!(tasks.works(run).unwrap(), Heard::Changed);
    assert_eq!(tasks.queue().unwrap().in_work.len(), 3);
    assert_eq!(tasks.task(asks).unwrap().question, None);
}
