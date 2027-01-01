//! Starts the Codex that is installed, once, in an empty folder of its own, for the first
//! exchange and for the question who is logged in. No login, no conversation, no turn.
//!
//! `cargo run --example real`. What passed between the two is kept in `target/real.log`.

#[path = "../tests/common/installed.rs"]
mod installed;

use desk_codex::{Codex, Me, Start};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write, stdin, stdout};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn main() {
    let mut arguments = std::env::args_os().skip(1);
    if arguments.next().is_some_and(|a| a == "between") {
        return between(arguments.collect());
    }
    let home = installed::new_folder("real-home");
    let codex = installed::codex();
    let log = home.with_file_name("real.log");
    let mut first_arguments = vec!["between".into(), log.into(), codex.program.into()];
    first_arguments.extend(codex.first_arguments);
    let start = Start {
        program: std::env::current_exe().unwrap(),
        first_arguments,
        folder: home.clone(),
        variables: installed::variables(&home),
        patience: Duration::from_secs(60),
    };
    let me =
        Me { name: "project-desk".into(), title: "Project Desk".into(), version: "0.1.0".into() };
    let begin = Instant::now();
    let (codex, events) = match Codex::start(&start, &me) {
        Ok(started) => started,
        Err(e) => return println!("it did not start: {e:?}"),
    };
    println!("version {:?} after {:?}", codex.version(), begin.elapsed());
    println!("account {:?} after {:?}", codex.account(), begin.elapsed());
    while let Ok(event) = events.recv_timeout(Duration::from_secs(5)) {
        println!("{event:?}");
    }
    println!("not understood {:?}", codex.unknown());
    let begin = Instant::now();
    codex.close(Duration::from_secs(20));
    println!("closed in {:?}: {:?}", begin.elapsed(), codex.state());
    println!("{:?}", events.recv_timeout(Duration::from_secs(20)));
}

/// Stands between the library and Codex and writes down every line.
fn between(arguments: Vec<std::ffi::OsString>) {
    let log = File::create(Path::new(&arguments[0])).unwrap();
    let mut codex = Command::new(&arguments[1])
        .args(&arguments[2..])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    println_to(&log, "process", codex.id().to_string().as_bytes());
    let (input, output) = (codex.stdin.take().unwrap(), codex.stdout.take().unwrap());
    let to_codex = log.try_clone().unwrap();
    std::thread::spawn(move || pass(stdin(), input, &to_codex, "desk"));
    pass(output, stdout(), &log, "codex");
    std::process::exit(codex.wait().unwrap().code().unwrap_or(-1));
}

fn pass(from: impl Read, mut to: impl Write, log: &File, who: &str) {
    for line in BufReader::new(from).split(b'\n').map_while(Result::ok) {
        println_to(log, who, &line);
        if to.write_all(&line).and_then(|()| to.write_all(b"\n")).and_then(|()| to.flush()).is_err()
        {
            return;
        }
    }
}

fn println_to(mut log: &File, who: &str, line: &[u8]) {
    log.write_all(&[who.as_bytes(), b" ", line, b"\n"].concat()).unwrap();
}
