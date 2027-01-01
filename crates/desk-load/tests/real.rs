//! With real processes: how much they hold is known. The groups are given by hand here; that Windows
//! gives the same ones is tried in `desk-pty`, `desk-claude` and `desk-codex`.

use desk_load::{Group, Load, Loads, Row};
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// One test after the other: what one starts is in the rest of the other, too.
fn alone() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    ONE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Ended when dropped, also when the test fails.
struct StandIn(Child);

impl StandIn {
    fn new(megabytes: usize, works: bool) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_desk-load-stand-in"));
        command.arg(megabytes.to_string()).args(works.then_some("works"));
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let mut said = String::new();
        BufReader::new(child.stdout.as_mut().unwrap()).read_line(&mut said).unwrap();
        assert_eq!(said.trim(), "ready");
        Self(child)
    }

    fn group(&self, run: u64, place: &str, used: Duration) -> Group {
        let first = self.0.id();
        Group { run, place: place.into(), first, members: vec![first], used, ..Group::default() }
    }
}

impl Drop for StandIn {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn megabytes(row: &Row) -> u64 {
    row.memory >> 20
}

fn read(loads: &mut Loads, groups: &[Group]) -> Load {
    loads.read(std::process::id(), groups).unwrap()
}

#[test]
fn three_programs_of_a_known_size() {
    let _alone = alone();
    let (small, large, mine) =
        (StandIn::new(50, false), StandIn::new(300, false), StandIn::new(120, false));
    let groups =
        [small.group(1, "session-1", Duration::ZERO), large.group(2, "session-2", Duration::ZERO)];
    let mut loads = Loads::default();
    let load = read(&mut loads, &groups);
    println!("{load:#?}");
    let is = |row: &Row, size: u64| (size..size + 15).contains(&megabytes(row));
    assert!(is(&load.places[0], 50) && is(&load.places[1], 300));
    // This program, and the third that it has started for itself.
    assert!((120..200).contains(&megabytes(&load.rest)));
    assert_eq!(load.rest.started.iter().map(|p| p.count).sum::<usize>(), 1);
    assert!(load.computer.memory > load.places[1].memory);

    drop((large, mine));
    let load = read(&mut loads, &groups);
    assert!(is(&load.places[0], 50) && load.places[1].memory == 0);
    assert!(load.rest.started.is_empty());
}

#[test]
fn one_that_works_has_a_share_of_the_processor() {
    let _alone = alone();
    let (rests, works) = (StandIn::new(1, false), StandIn::new(1, true));
    let mut loads = Loads::default();
    // Both are the window's own here, so their time is read for each process.
    let first = read(&mut loads, &[]);
    assert_eq!((first.rest.part, first.computer.part), (None, None));
    std::thread::sleep(Duration::from_millis(1500));
    let with = read(&mut loads, &[]).rest.part.unwrap();
    drop(works);
    loads.forget();
    assert_eq!(read(&mut loads, &[]).rest.part, None, "it begins anew");
    std::thread::sleep(Duration::from_millis(1500));
    let without = read(&mut loads, &[]).rest.part.unwrap();
    drop(rests);
    let one = 1.0 / std::thread::available_parallelism().unwrap().get() as f64;
    println!("one processor is {one:.3}; with it {with:.3}, without it {without:.3}");
    assert!(with > one * 0.5 && with < one * 1.5 && without < one * 0.2);
}
