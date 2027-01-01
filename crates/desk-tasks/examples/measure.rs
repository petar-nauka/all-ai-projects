//! The time of one decision of the queue and the size of the database. Run with --release.

use desk_tasks::{By, DATABASE_FILE, Draft, Order, Outcome, Proof, State, Take, Tasks, Worker};
use std::time::Instant;

fn main() {
    let place = std::env::temp_dir().join(format!("desk-tasks-measure-{}", std::process::id()));
    for count in [25, 1000] {
        let folder = place.join(count.to_string());
        let tasks = Tasks::open(&folder).unwrap();
        fill(&tasks, count);
        let mut times: Vec<_> = (0..200)
            .map(|_| {
                let begun = Instant::now();
                assert_eq!(tasks.queue().unwrap().may_start.len(), 4);
                begun.elapsed()
            })
            .collect();
        times.sort();
        println!("{count} in the queue: median {:?}, longest {:?}", times[100], times[199]);
    }
    let folder = place.join("finished");
    let tasks = Tasks::open(&folder).unwrap();
    fill(&tasks, 1000);
    let mut slowest = std::time::Duration::ZERO;
    let begun = Instant::now();
    while let Some(&next) = tasks.queue().unwrap().may_start.first() {
        let one = Instant::now();
        let Take::Taken(run) = tasks.take(next).unwrap() else { panic!() };
        slowest = slowest.max(one.elapsed());
        tasks.works(run).unwrap();
        let proofs = vec![Proof { accept: 0, text: "12 passed, 0 failed".into() }];
        let files = vec!["src/search/ranking.php".into()];
        // About as much as one screen of text.
        let text = "Точните номера вече са първи. ".repeat(50);
        tasks.result(run, &Outcome { text, files, proofs }).unwrap();
        tasks.prove(next, &Proof { accept: 0, text: "видях го".into() }, &[]).unwrap();
        tasks.accept(next, By::Person).unwrap();
    }
    println!(
        "1000 tasks from the queue to done: {:?}; slowest `take` {slowest:?}",
        begun.elapsed()
    );
    let begun = Instant::now();
    assert_eq!(tasks.queue().unwrap(), Default::default());
    println!("the queue beside 1000 finished: {:?}", begun.elapsed());
    let begun = Instant::now();
    let all: Vec<_> = (1..=5).flat_map(|p| tasks.tasks(p).unwrap()).collect();
    assert!(all.len() == 1000 && all.iter().all(|t| t.state == State::Done));
    println!("all 1000 with their texts: {:?}", begun.elapsed());
    drop(tasks);
    let size = std::fs::metadata(folder.join(DATABASE_FILE)).unwrap().len();
    println!("the database with 1000 finished: {} KB", size / 1024);
    std::fs::remove_dir_all(place).unwrap();
}

/// Five projects; each task may change two files and every third depends on the one before.
fn fill(tasks: &Tasks, count: usize) {
    for project in 0..5 {
        let folder = format!(r"C:\Проекти\Проект {project}");
        tasks.set_project(project as i64 + 1, &folder, Some(project as i64 * 1000)).unwrap();
        let orders: Vec<_> = (0..count / 5)
            .map(|n| Order {
                draft: Draft {
                    name: format!("Задача {n}"),
                    goal: "Провери как търсачката подрежда точни номера. ".repeat(6),
                    expected: "За всяка заявка позиция преди и след".into(),
                    files: vec![format!("src/part{n}/a.php"), format!("docs/{n}.md")],
                    depends: if n % 25 % 3 == 2 {
                        vec![format!("Задача {}", n - 1)]
                    } else {
                        vec![]
                    },
                    accept: vec!["Тестовете минават".into()],
                },
                worker: Worker { session: (project * 1000 + n) as i64, account: "a".into() },
                own_copy: false,
            })
            .collect();
        for (n, part) in orders.chunks(25).enumerate() {
            let key = format!("{project}-{n}");
            tasks.approve(&key, project as i64 + 1, By::Person, part).unwrap();
        }
    }
}
