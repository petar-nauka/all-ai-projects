//! Runs last: cargo takes the test files by name, one after another.

mod common;

use common::{Watched, helper, processes};

#[test]
fn no_helper_is_left_running() {
    // Those of this copy of the library that run now: what begins later is of another run.
    let left: Vec<_> = processes()
        .into_iter()
        .filter(|(_, _, name)| name == "desk-pty-helper.exe")
        .filter_map(|(id, ..)| Watched::of(id))
        .filter(|process| process.path().is_some_and(|path| path == helper()))
        .collect();
    for process in left {
        process.is_gone();
    }
}
