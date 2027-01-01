//! Plays Claude Code for the tests. It takes the same arguments, and for each event that it
//! is given on standard input, one JSON object on a line, it does what the pages of Claude
//! Code say: it runs the hooks of that event directly, gives them the event on their
//! standard input, and waits. For each event it prints a line on what came of it.

use serde_json::{Value, json};
use std::io::{BufRead, Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let after = |name: &str| {
        let at = arguments.iter().position(|a| a == name)?;
        arguments.get(at + 1).cloned()
    };
    let settings = after("--settings").expect("--settings");
    let settings: Value = serde_json::from_str(&settings).expect("settings that are JSON");
    let mut conversation = after("--session-id").expect("--session-id");
    let account = std::env::var("CLAUDE_CONFIG_DIR").expect("CLAUDE_CONFIG_DIR");
    let folder = std::env::current_dir().expect("a folder");

    for line in std::io::stdin().lock().lines() {
        let mut event: Value = serde_json::from_str(&line.expect("a line")).expect("an event");
        if let Some(number) = event["session_id"].as_str() {
            conversation = number.into();
        }
        event["session_id"] = json!(conversation);
        event["transcript_path"] = json!(format!(r"{account}\projects\p\{conversation}.jsonl"));
        event["cwd"] = json!(folder);
        event["permission_mode"] = json!("default");
        let name = event["hook_event_name"].as_str().expect("a name").to_owned();
        let groups = settings["hooks"][&name].as_array().cloned().unwrap_or_default();
        let ran: Vec<Value> = groups
            .iter()
            .filter(|group| {
                let tool = event["tool_name"].as_str().unwrap_or_default();
                group["matcher"].as_str().is_none_or(|m| m.split('|').any(|one| one == tool))
            })
            .flat_map(|group| group["hooks"].as_array().cloned().unwrap_or_default())
            .map(|hook| run(&hook, &event))
            .collect();
        println!("{}", json!({ "event": name, "ran": ran }));
    }
}

fn run(hook: &Value, event: &Value) -> Value {
    assert_eq!(hook["type"], "command");
    let arguments = hook["args"].as_array().expect("args: without them it goes to a shell");
    let begun = Instant::now();
    let mut child = Command::new(hook["command"].as_str().expect("a command"))
        .args(arguments.iter().map(|a| a.as_str().expect("a text")))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program of the hook");
    // It may be gone before it has read everything.
    let _ = child.stdin.take().expect("its input").write_all(event.to_string().as_bytes());
    let longest = Duration::from_secs(hook["timeout"].as_u64().expect("a timeout"));
    let code = loop {
        if let Some(status) = child.try_wait().expect("its state") {
            break status.code();
        }
        if begun.elapsed() > longest {
            let _ = child.kill();
            break None;
        }
        std::thread::sleep(Duration::from_millis(1));
    };
    let millis = begun.elapsed().as_millis() as u64;
    let mut said = String::new();
    let _ = child.stdout.take().expect("its output").read_to_string(&mut said);
    let _ = child.stderr.take().expect("its errors").read_to_string(&mut said);
    json!({ "code": code, "said": said, "millis": millis })
}
