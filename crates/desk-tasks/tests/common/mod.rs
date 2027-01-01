//! What the tests share: short ways to make projects and tasks.
#![allow(dead_code)]

use desk_tasks::{By, Draft, Order, Outcome, Proof, Run, State, Take, Tasks, Worker};
use std::path::Path;

/// Tasks in a folder of their own, with three projects. The lead sessions are 10, 20 and 30.
pub fn tasks(folder: &Path) -> Tasks {
    let tasks = Tasks::open(folder).unwrap();
    for n in 1..=3 {
        tasks.set_project(n, &format!(r"C:\Проекти\{n}"), Some(n * 10)).unwrap();
    }
    tasks
}

pub fn worker(session: i64) -> Worker {
    Worker { session, account: "claude-personal".into() }
}

pub fn draft(name: &str, files: &[&str], depends: &[&str]) -> Draft {
    let all = |list: &[&str]| list.iter().map(|t| (*t).to_owned()).collect();
    Draft {
        name: name.into(),
        goal: format!("Цел на {name}"),
        expected: "Списък".into(),
        files: all(files),
        depends: all(depends),
        accept: vec!["Тестовете минават".into()],
    }
}

pub fn order(session: i64, draft: Draft) -> Order {
    Order { draft, worker: worker(session), own_copy: false }
}

/// One task, approved by itself.
pub fn add(tasks: &Tasks, project: i64, session: i64, files: &[&str], depends: &[&str]) -> i64 {
    let key = tasks.new_key().unwrap();
    let orders = [order(session, draft("една", files, depends))];
    tasks.approve(&key, project, By::Person, &orders).unwrap().tasks[0]
}

pub fn take(tasks: &Tasks, number: i64) -> Run {
    match tasks.take(number).unwrap() {
        Take::Taken(run) => run,
        other => panic!("{number}: {other:?}"),
    }
}

pub fn start(tasks: &Tasks, number: i64) -> Run {
    let run = take(tasks, number);
    tasks.works(run).unwrap();
    run
}

/// With what the session says of its work.
pub fn proved(text: &str) -> Outcome {
    let proofs = vec![Proof { accept: 0, text: "12 passed".into() }];
    Outcome { text: text.into(), files: vec![], proofs }
}

/// The user has read it himself.
pub fn check(tasks: &Tasks, number: i64) {
    tasks.prove(number, &Proof { accept: 0, text: "Прочетох го".into() }, &[]).unwrap();
}

pub fn finish(tasks: &Tasks, run: Run) {
    tasks.result(run, &proved("готово")).unwrap();
    check(tasks, run.task);
    tasks.accept(run.task, By::Person).unwrap();
}

pub fn state(tasks: &Tasks, number: i64) -> State {
    tasks.task(number).unwrap().state
}
