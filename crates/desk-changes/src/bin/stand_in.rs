//! For the tests: the program that a repository would like to have started, and a Git that
//! never answers. What it does is said by variables and never by its arguments.

use std::fs::OpenOptions;
use std::io::Write;
use std::process::{Command, id};

fn main() {
    let note = |file: &str, line: String| {
        let mut file = OpenOptions::new().create(true).append(true).open(file).expect("the file");
        writeln!(file, "{line}").expect("a line");
    };
    if let Ok(mark) = std::env::var("DESK_STAND_IN_MARK") {
        note(&mark, std::env::args().collect::<Vec<_>>().join(" "));
    }
    if let Ok(slow) = std::env::var("DESK_STAND_IN_SLOW") {
        note(&slow, id().to_string());
        // As `cmd\git.exe` does: the one that works is a child of the one that was started.
        if std::env::args().nth(1).as_deref() != Some("child") {
            let me = std::env::current_exe().expect("my path");
            let _ = Command::new(me).arg("child").status();
        }
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
}
