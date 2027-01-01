//! The time to bring one event into the picture and to give the overview. Run with --release.

use desk_overview::{Conversation, LastTurn, Overview, Place, Server, Turn};
use desk_tasks::{By, State, Task, Worker};
use std::hint::black_box;
use std::time::{Duration, Instant};

fn main() {
    for (projects, count) in [(5, 25), (20, 1000)] {
        let mut desk = Overview::new();
        desk.set_sessions((0..count).map(|session| Place {
            session,
            project: session % projects,
            account: "codex-work".into(),
        }));
        // One task for each session, so that the search for its task is measured too.
        for session in 0..count {
            desk.task(&task(session, session % projects));
        }
        let (mut event, mut picture) = (vec![], vec![]);
        for n in 0..20_000 {
            let session = n * 7 % count;
            let (turn, waiting, last) = match (n / count + n) % 4 {
                0 => (Some(Turn::Works), 0, None),
                1 => (Some(Turn::Works), 1, None),
                2 => (None, 0, Some(LastTurn::Done)),
                _ => (None, 0, Some(LastTurn::Failed)),
            };
            let now = Conversation { server: Server::Alive, turn, waiting, last, why: None };
            let begun = Instant::now();
            black_box(desk.codex(session, &now, n));
            event.push(begun.elapsed());
            if n % 10 == 0 {
                let begun = Instant::now();
                black_box(desk.entries());
                for project in 0..projects {
                    black_box(desk.counts(project));
                }
                picture.push(begun.elapsed());
            }
        }
        println!("{count} sessions and as many tasks, {} entries", desk.entries().len());
        show("one event", event);
        show("overview and all counts", picture);
    }
}

fn show(what: &str, mut times: Vec<Duration>) {
    times.sort();
    let at = |part: f64| times[(times.len() as f64 * part) as usize];
    println!(
        "  {what}: median {:?}, 99 of 100 {:?}, longest {:?}",
        at(0.5),
        at(0.99),
        at(0.999_99)
    );
}

fn task(number: i64, project: i64) -> Task {
    Task {
        number,
        project,
        name: "Каталог".into(),
        goal: "Прочети".into(),
        expected: "Списък".into(),
        files: vec![],
        accept: vec!["Има списък".into()],
        depends: vec![],
        given_by: By::Person,
        worker: Worker { session: number, account: "codex-work".into() },
        own_copy: false,
        state: State::Review,
        handed: false,
        aside: false,
        attempt: 1,
        question: None,
        cause: None,
        failure: None,
        note: None,
        outcome: None,
        checked_by: None,
        began: None,
        checks: vec![],
        unfollowed: false,
        changed_at: number,
    }
}
