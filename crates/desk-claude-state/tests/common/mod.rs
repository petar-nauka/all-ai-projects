//! What the tests share: a stand-in that is told what happens, and the examples of events.
#![allow(dead_code)]

use desk_claude_state::{Change, Hearing, Listener, State, Ticket};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc::Receiver;
use std::time::Duration;

pub const PROGRAM: &str = env!("CARGO_BIN_EXE_desk-claude-event");
pub const VERSION: (u32, u32, u32) = (2, 1, 280);
/// Stands for every text of a conversation in the examples.
pub const SECRET: &str = "SECRET";

pub fn listener() -> (Listener, Receiver<Change>) {
    Listener::new(Path::new(PROGRAM)).unwrap()
}

/// The examples, by the name of the event: the fields of version 2.1.280, and `Interrupt`.
pub fn examples() -> serde_json::Map<String, Value> {
    serde_json::from_str(include_str!("events.json")).unwrap()
}

/// The example of an event, with some fields changed.
pub fn event(name: &str, with: Value) -> Value {
    let mut event = examples().get(name).cloned().unwrap_or_else(|| json!({}));
    event["hook_event_name"] = json!(name);
    for (key, value) in with.as_object().unwrap() {
        event[key] = value.clone();
    }
    event
}

/// The program and the arguments that Claude Code would run for an event.
pub fn hook(hearing: &Hearing) -> (String, Vec<String>) {
    let hook = &hearing.settings["hooks"]["Stop"][0]["hooks"][0];
    let arguments = hook["args"].as_array().unwrap();
    let arguments = arguments.iter().map(|a| a.as_str().unwrap().into()).collect();
    (hook["command"].as_str().unwrap().into(), arguments)
}

/// Runs the small program for one event, as Claude Code does.
pub fn small(arguments: &[String]) -> Child {
    Command::new(PROGRAM)
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

pub struct StandIn {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
}

impl StandIn {
    pub fn start(hearing: &Hearing, conversation: &str, folder: &Path, account: &Path) -> Self {
        let mut arguments: Vec<OsString> = vec!["--session-id".into(), conversation.into()];
        arguments.extend(hearing.arguments.iter().cloned());
        let mut child = Command::new(env!("CARGO_BIN_EXE_desk-claude-stand-in"))
            .args(arguments)
            .envs(hearing.variables.iter().cloned())
            .env("CLAUDE_CONFIG_DIR", account)
            .current_dir(folder)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        Self { input: child.stdin.take(), child, output }
    }

    /// One event. When this returns, every program that was run for it has ended: how many
    /// they were, and how long the slowest took.
    pub fn say(&mut self, name: &str, with: Value) -> (usize, Duration) {
        writeln!(self.input.as_mut().unwrap(), "{}", event(name, with)).unwrap();
        let mut line = String::new();
        self.output.read_line(&mut line).unwrap();
        let answer: Value = serde_json::from_str(&line).unwrap();
        let ran = answer["ran"].as_array().unwrap();
        let slowest = ran.iter().map(|one| {
            // Anything else would be a decision, or a text for the model.
            assert_eq!((&one["code"], &one["said"]), (&json!(0), &json!("")), "{name}");
            one["millis"].as_u64().unwrap()
        });
        (ran.len(), Duration::from_millis(slowest.max().unwrap_or(0)))
    }
}

impl Drop for StandIn {
    fn drop(&mut self) {
        drop(self.input.take());
        let _ = self.child.wait();
    }
}

pub fn state(listener: &Listener, ticket: &Ticket) -> State {
    listener.standing(ticket).unwrap().state
}

/// Everything under a folder.
pub fn everything(folder: &Path) -> Vec<std::path::PathBuf> {
    let mut found = vec![];
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(everything(&path));
        }
        found.push(path);
    }
    found
}
