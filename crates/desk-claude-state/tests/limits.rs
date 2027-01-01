//! The status line that tells the limits: what is taken from what Claude Code gives, and the way
//! through the two shells that Claude Code uses for it.

mod common;

use common::*;
use desk_claude_state::{
    LIMITS_PROGRAM, LONGEST, Listener, Used, Window, condense_limits, pipe_of,
};
use serde_json::{Value, json};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

const LIMITS: &str = env!("CARGO_BIN_EXE_desk-claude-limits");
/// What the start of a process may take on a busy computer, over the limit of the program.
const START: Duration = Duration::from_secs(4);

/// The fields of the page `statusline`, "Available data", read on 2026-12-30. The texts are made up.
fn given() -> Value {
    json!({
        "session_id": "c-1",
        "transcript_path": format!(r"C:\{SECRET}\c-1.jsonl"),
        "cwd": format!(r"C:\{SECRET}"),
        "model": { "id": "claude-opus-5-6", "display_name": "Opus" },
        "workspace": { "current_dir": format!(r"C:\{SECRET}"), "project_dir": format!(r"C:\{SECRET}") },
        "version": "2.1.358",
        "cost": { "total_cost_usd": 0.01, "total_duration_ms": 45_000 },
        "context_window": { "used_percentage": 8, "remaining_percentage": 92 },
        "rate_limits": {
            "five_hour": { "used_percentage": 42.5, "resets_at": 2_000_000_000 },
            "seven_day": { "used_percentage": 12, "resets_at": 2_000_500_000 },
        },
    })
}

fn condensed(given: &Value) -> Option<Value> {
    let line = condense_limits(given.to_string().as_bytes(), "t")?;
    Some(serde_json::from_str(&line).unwrap())
}

const FIVE: Window = Window { minutes: 300, used: 42.5, resets_at: 2_000_000_000 };
const WEEK: Window = Window { minutes: 10_080, used: 12.0, resets_at: 2_000_500_000 };

#[test]
fn only_the_limits_are_passed_on() {
    let expected = r#"{"ticket":"t","limits":[{"minutes":300,"used":42.5,"resets_at":2000000000},{"minutes":10080,"used":12.0,"resets_at":2000500000}]}"#;
    let line = condense_limits(given().to_string().as_bytes(), "t").unwrap();
    assert_eq!(line, expected);
}

#[test]
fn a_window_that_is_missing_or_strange_does_not_hide_the_other() {
    for strange in [
        Value::Null,
        json!({}),
        json!({ "used_percentage": 42 }),
        json!({ "used_percentage": null, "resets_at": 2_000_000_000 }),
        json!({ "used_percentage": "42", "resets_at": 2_000_000_000 }),
        json!({ "used_percentage": -1, "resets_at": 2_000_000_000 }),
        json!({ "used_percentage": 101, "resets_at": 2_000_000_000 }),
        json!({ "used_percentage": 42, "resets_at": 0 }),
        json!("42%"),
    ] {
        let mut given = given();
        given["rate_limits"]["five_hour"] = strange.clone();
        let line = condensed(&given).unwrap();
        assert_eq!(line["limits"].as_array().unwrap().len(), 1, "{strange}");
        assert_eq!(line["limits"][0]["minutes"], 10_080);
    }
}

#[test]
fn nothing_is_passed_on_without_them_or_when_it_is_cut() {
    let mut without = given();
    without.as_object_mut().unwrap().remove("rate_limits");
    assert_eq!(condensed(&without), None);
    for none in [Value::Null, json!({}), json!([]), json!(5), json!({ "seven_day_opus": {} })] {
        without["rate_limits"] = none;
        assert_eq!(condensed(&without), None);
    }
    let whole = given().to_string();
    for cut in [0, 1, whole.len() / 2, whole.len() - 1] {
        assert_eq!(condense_limits(&whole.as_bytes()[..cut], "t"), None, "{cut}");
    }
    assert_eq!(condense_limits(&b"\xff\xfe"[..], "t"), None);
    // The ticket comes from Project Desk; a wrong one makes no line that is too long.
    assert_eq!(condense_limits(whole.as_bytes(), &"x".repeat(200_000)), None);
}

#[test]
fn a_very_long_one_is_read_and_stays_short() {
    let mut long = given();
    long["workspace"]["added_dirs"] = json!(vec!["x".repeat(1000); 3000]);
    let line = condense_limits(long.to_string().as_bytes(), "t").unwrap();
    assert!(line.len() < 200, "{line}");
}

#[test]
fn only_a_plain_name_is_a_pipe() {
    assert_eq!(pipe_of("project-desk-1").as_deref(), Some(r"\\.\pipe\project-desk-1"));
    for wrong in ["", r"\\.\pipe\x", r"C:\file", "a b", r"..\x", "a/b", "файл"] {
        assert_eq!(pipe_of(wrong), None, "{wrong}");
    }
}

fn status_line(listener: &Listener) -> (desk_claude_state::Ticket, String) {
    let hearing = listener.expect_with(None, VERSION, true).unwrap();
    let line = &hearing.settings["statusLine"];
    assert_eq!(line["type"], "command");
    let command = line["command"].as_str().unwrap().to_owned();
    (hearing.ticket, command)
}

#[test]
fn a_start_has_it_only_when_it_was_asked_for() {
    let (listener, _changes) = listener();
    let plain = listener.expect(None, VERSION).unwrap();
    assert_eq!(plain.settings.as_object().unwrap().len(), 1);
    let (_, command) = status_line(&listener);
    // Words that Git Bash and PowerShell read in the same way.
    let words: Vec<_> = command.split(' ').collect();
    assert_eq!((words.len(), words[0]), (3, LIMITS_PROGRAM));
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-';
    assert!(words.iter().all(|word| !word.is_empty() && word.chars().all(plain)), "{command}");
    assert!(pipe_of(words[1]).is_some());
}

/// The two shells to which Claude Code gives the command.
fn shells() -> Vec<(&'static str, PathBuf, Vec<&'static str>)> {
    let (files, windows) = (std::env::var("ProgramFiles"), std::env::var("SystemRoot"));
    let bash = Path::new(&files.unwrap()).join(r"Git\bin\bash.exe");
    let shell = r"System32\WindowsPowerShell\v1.0\powershell.exe";
    let all = [
        ("Git Bash", bash, vec!["-c"]),
        (
            "PowerShell",
            Path::new(&windows.unwrap()).join(shell),
            vec!["-NoProfile", "-NonInteractive", "-Command"],
        ),
    ];
    let there = all.into_iter().filter(|(name, program, _)| {
        let there = program.is_file();
        if !there {
            println!("skipped, it is not on this computer: {name}");
        }
        there
    });
    there.collect()
}

fn next(limits: &Receiver<Used>) -> Used {
    limits.recv_timeout(Duration::from_secs(5)).expect("it was not heard")
}

#[test]
fn both_shells_start_it_from_a_folder_with_a_space_and_it_says_nothing() {
    let all = tempfile::Builder::new().prefix("папка с интервал ").tempdir().unwrap();
    std::fs::copy(LIMITS, all.path().join(format!("{LIMITS_PROGRAM}.exe"))).unwrap();
    let (listener, _changes) = listener();
    let limits = listener.limits().unwrap();
    assert!(listener.limits().is_none(), "once");
    let mut path = std::env::var_os("PATH").unwrap();
    path.push(";");
    path.push(all.path());
    let shells = shells();
    assert!(!shells.is_empty());
    for (name, program, options) in shells {
        let (ticket, command) = status_line(&listener);
        let begun = Instant::now();
        let mut child = Command::new(program)
            .args(options)
            .arg(&command)
            .env("PATH", &path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(given().to_string().as_bytes()).unwrap();
        silent(&child.wait_with_output().unwrap());
        println!("{name}: {:?}", begun.elapsed());
        assert_eq!(next(&limits), Used { ticket, windows: vec![FIVE, WEEK] }, "{name}");
    }
}

fn silent(output: &Output) {
    assert_eq!(output.status.code(), Some(0));
    let said = [&output.stdout, &output.stderr].map(|s| String::from_utf8_lossy(s).into_owned());
    assert_eq!(said, ["", ""]);
}

/// Runs it as a shell does, and gives how long it took.
fn small(arguments: &[&str], input: &[u8], ends: bool) -> Duration {
    let begun = Instant::now();
    let mut child = Command::new(LIMITS)
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut held = child.stdin.take().unwrap();
    let _ = held.write_all(input);
    let held = (!ends).then_some(held);
    silent(&child.wait_with_output().unwrap());
    drop(held);
    begun.elapsed()
}

#[test]
fn it_ends_in_time_whatever_is_wrong() {
    let given = given().to_string();
    let gone = ["project-desk-not-there", "ticket"];
    let took = small(&gone, given.as_bytes(), true);
    assert!(took < LONGEST, "it does not wait for what is not there: {took:?}");
    for arguments in [&[][..], &gone[..1], &[r"C:\file", "ticket"]] {
        assert!(small(arguments, given.as_bytes(), true) < LONGEST);
    }
    let (listener, _changes) = listener();
    let limits = listener.limits().unwrap();
    let (_, command) = status_line(&listener);
    let words: Vec<_> = command.split(' ').skip(1).collect();
    assert!(small(&words, &given.as_bytes()[..given.len() / 2], true) < LONGEST);
    // Its input stays open: it ends by itself.
    assert!(small(&words, b"{\"rate_limits\":", false) < LONGEST + START);
    assert!(limits.try_recv().is_err());
}

#[test]
fn what_a_stranger_says_and_what_is_not_sound_goes_nowhere() {
    let (listener, changes) = listener();
    let limits = listener.limits().unwrap();
    let (ticket, command) = status_line(&listener);
    let words: Vec<_> = command.split(' ').collect();
    small(&[words[1], "guess"], given().to_string().as_bytes(), true);
    assert_eq!((listener.counts().strangers, listener.counts().invalid), (1, 0));
    let pipe = pipe_of(words[1]).unwrap();
    for wrong in [
        json!({ "ticket": words[2], "limits": [] }),
        json!({ "ticket": words[2], "limits": [{ "minutes": 300, "used": 142.0, "resets_at": 5 }] }),
        json!({ "ticket": words[2], "limits": [{ "minutes": 7, "used": 42.0, "resets_at": 5 }] }),
        json!({ "ticket": words[2], "limits": [], "more": 1 }),
    ] {
        desk_claude_state::hand_over(&pipe, &wrong.to_string()).unwrap();
    }
    assert_eq!(listener.counts().invalid, 4);
    assert!(limits.try_recv().is_err());

    // It changes nothing in how the session stands, and an event still does.
    small(&words[1..], given().to_string().as_bytes(), true);
    assert_eq!(next(&limits).ticket, ticket);
    assert!(changes.try_recv().is_err());
    listener.forget(&ticket);
    small(&words[1..], given().to_string().as_bytes(), true);
    assert!(limits.try_recv().is_err(), "a start that was forgotten is a stranger");
}
