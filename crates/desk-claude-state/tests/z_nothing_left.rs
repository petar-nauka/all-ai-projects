//! Runs last: no program of the other tests is still there.

use std::process::Command;
use std::time::Duration;

#[test]
fn no_program_of_the_tests_is_left() {
    let mut left = String::new();
    for _ in 0..25 {
        let list = Command::new("tasklist").args(["/fo", "csv", "/nh"]).output().unwrap();
        let list = String::from_utf8_lossy(&list.stdout).into_owned();
        assert!(list.contains("tasklist.exe"), "the list can be read");
        let ours = |line: &&str| line.contains("desk-claude-");
        left = list.lines().filter(ours).collect::<Vec<_>>().join("\n");
        if left.is_empty() {
            return;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    panic!("{left}");
}
