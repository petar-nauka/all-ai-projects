//! Tells events as Claude Code does. It reads the settings that it was given, and at a word it
//! runs their commands directly, one after another, with the event on their standard input,
//! and waits for each. What it says is made up; the form is that of Claude Code 2.1.280 and,
//! for `Interrupt`, 2.1.335.

use crate::now_ms;
use serde_json::{Value, json};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use uuid::Uuid;

/// By word, the events that it stands for.
fn events(word: &str) -> Option<Vec<Value>> {
    let tool = |event: &str, name: &str| json!({ "hook_event_name": event, "tool_name": name, "tool_input": {}, "tool_use_id": "toolu_1" });
    let batch = || json!({ "hook_event_name": "PostToolBatch", "tool_calls": [{ "tool_name": "Bash", "tool_input": {}, "tool_use_id": "toolu_1", "tool_response": "" }] });
    let start = |source: &str| json!({ "hook_event_name": "SessionStart", "source": source, "model": "test-client" });
    let end = |reason: &str| json!({ "hook_event_name": "SessionEnd", "reason": reason });
    let model = std::env::var("ANTHROPIC_MODEL").unwrap_or("test-client".into());
    Some(match word {
        "open" => vec![start("startup")],
        "work" => {
            vec![json!({ "hook_event_name": "UserPromptSubmit", "prompt": "Измислен въпрос" })]
        }
        "ask" => vec![tool("PermissionRequest", "Bash")],
        "question" => vec![tool("PreToolUse", "AskUserQuestion")],
        "plan" => vec![tool("PreToolUse", "ExitPlanMode")],
        "helper" => {
            let mut asks = tool("PermissionRequest", "Edit");
            asks["agent_id"] = "a1".into();
            asks["agent_type"] = "Explore".into();
            vec![asks]
        }
        // The user has answered, and the tool has run.
        "answer" => vec![batch()],
        "done" => vec![
            json!({ "hook_event_name": "Stop", "stop_hook_active": false, "last_assistant_message": "Готово.", "background_tasks": [], "session_crons": [], "model": model }),
        ],
        "stop" => {
            vec![json!({ "hook_event_name": "Interrupt", "source": "user", "reason": "stop" })]
        }
        "fail" => vec![json!({ "hook_event_name": "StopFailure", "error": "rate_limit" })],
        // Another conversation in the same process.
        "clear" => vec![end("clear"), start("clear")],
        "bye" => vec![end("prompt_input_exit")],
        _ => return None,
    })
}

const SETTINGS: &str = "--settings";

/// What the user could read: the settings alone are thousands of letters.
pub fn without_settings(arguments: &[String]) -> Vec<&str> {
    let mut left = arguments.iter().map(String::as_str);
    let mut all = vec![];
    while let Some(word) = left.next() {
        if word == SETTINGS {
            left.next();
        } else {
            all.push(word);
        }
    }
    all
}

pub struct Events {
    hooks: Value,
    status_line: Value,
    conversation: String,
}

impl Events {
    pub fn of(arguments: &[String]) -> Self {
        let after = |name: &str| {
            let at = arguments.iter().position(|a| a == name)?;
            arguments.get(at + 1)
        };
        let settings: Value = after(SETTINGS)
            .and_then(|text| serde_json::from_str(text).ok())
            .unwrap_or_default();
        let number = after("--session-id").or_else(|| after("--resume"));
        let number = number.filter(|n| Uuid::try_parse(n).is_ok()).cloned();
        Self {
            hooks: settings["hooks"].clone(),
            status_line: settings["statusLine"].clone(),
            conversation: number.unwrap_or_else(|| Uuid::new_v4().to_string()),
        }
    }

    /// How many events it was asked to tell.
    pub fn count(&self) -> usize {
        self.hooks.as_object().map_or(0, serde_json::Map::len)
    }

    /// Answers with the time at which it began to tell, or with nothing for a word that it
    /// does not know.
    pub fn play(&mut self, word: &str) -> std::io::Result<Option<u128>> {
        let Some(all) = events(word) else {
            return Ok(None);
        };
        self.tell(all).map(Some)
    }

    /// The step in which it wrote this file, with its whole path.
    pub fn wrote(&mut self, file: &str) -> std::io::Result<u128> {
        let path = std::env::current_dir()?.join(file);
        let call = json!({ "tool_name": "Write", "tool_input": { "file_path": path, "content": "x" }, "tool_use_id": "toolu_2", "tool_response": "" });
        self.tell(vec![
            json!({ "hook_event_name": "PostToolBatch", "tool_calls": [call] }),
        ])
    }

    fn tell(&mut self, all: Vec<Value>) -> std::io::Result<u128> {
        let at = now_ms();
        for mut event in all {
            if event["source"] == "clear" {
                self.conversation = Uuid::new_v4().to_string();
            }
            event["session_id"] = json!(self.conversation);
            event["transcript_path"] = json!(format!("{}.jsonl", self.conversation));
            event["cwd"] = json!(std::env::current_dir()?);
            event["permission_mode"] = "default".into();
            for hook in self.hooks_of(&event) {
                run(hook, &event)?;
            }
        }
        Ok(at)
    }

    /// Runs its status line, as Claude Code does after an answer, with this much of the two limits
    /// used. The page `statusline` says that the command goes to Git Bash, and without it to
    /// PowerShell: `shell` says to which. Answers with what the line would show; nothing without one.
    pub fn status_line(&self, shell: &str, used: [&str; 2]) -> std::io::Result<Option<String>> {
        let Some(command) = self.status_line["command"].as_str() else {
            return Ok(None);
        };
        let now = (now_ms() / 1000) as u64;
        let window = |used: &str, more: u64| {
            let used: Option<f64> = used.parse().ok();
            used.map(|used| json!({ "used_percentage": used, "resets_at": now + more }))
        };
        let given = json!({
            "session_id": self.conversation,
            "transcript_path": format!("{}.jsonl", self.conversation),
            "cwd": std::env::current_dir()?,
            "model": { "id": "test-client", "display_name": "Test" },
            "rate_limits": { "five_hour": window(used[0], 9_000), "seven_day": window(used[1], 200_000) },
        });
        let folder = |name: &str| std::env::var_os(name).unwrap_or_default();
        let mut child = if shell == "bash" {
            let bash = Path::new(&folder("ProgramFiles")).join(r"Git\bin\bash.exe");
            let mut bash = Command::new(bash);
            bash.arg("-c");
            bash
        } else {
            let place = r"System32\WindowsPowerShell\v1.0\powershell.exe";
            let mut powershell = Command::new(Path::new(&folder("SystemRoot")).join(place));
            powershell.args(["-NoProfile", "-NonInteractive", "-Command"]);
            powershell
        };
        let mut child = child
            .arg(command)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        if let Some(mut input) = child.stdin.take() {
            let _ = input.write_all(given.to_string().as_bytes());
        }
        let output = child.wait_with_output()?;
        let said = [output.stdout, output.stderr].concat();
        Ok(Some(String::from_utf8_lossy(&said).trim().into()))
    }

    fn hooks_of(&self, event: &Value) -> Vec<&Value> {
        let name = event["hook_event_name"].as_str().unwrap_or_default();
        let tool = event["tool_name"].as_str().unwrap_or_default();
        let groups = self.hooks[name].as_array().into_iter().flatten();
        groups
            .filter(|group| {
                let only = group["matcher"].as_str();
                only.is_none_or(|only| only.split('|').any(|one| one == tool))
            })
            .flat_map(|group| group["hooks"].as_array().into_iter().flatten())
            .collect()
    }
}

fn run(hook: &Value, event: &Value) -> std::io::Result<()> {
    let arguments = hook["args"].as_array().into_iter().flatten();
    let mut child = Command::new(hook["command"].as_str().unwrap_or_default())
        .args(arguments.filter_map(Value::as_str))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    if let Some(mut input) = child.stdin.take() {
        // It may be gone before it has read everything.
        let _ = input.write_all(event.to_string().as_bytes());
    }
    child.wait().map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(all: &[&str]) -> Vec<String> {
        all.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn it_runs_only_the_hooks_of_the_event_and_of_its_tool() {
        let hook = |name: &str| json!([{ "hooks": [{ "command": name }] }]);
        let hooks = json!({ "hooks": {
            "Stop": hook("stop"),
            "PreToolUse": [{ "matcher": "AskUserQuestion|ExitPlanMode", "hooks": [{ "command": "asks" }] }],
        }});
        let events = Events::of(&words(&["--settings", &hooks.to_string()]));
        assert_eq!(events.count(), 2);
        let run = |event: Value| {
            let hooks = events.hooks_of(&event);
            let names = hooks
                .iter()
                .map(|h| h["command"].as_str().unwrap().to_owned());
            names.collect::<Vec<_>>()
        };
        assert_eq!(run(json!({ "hook_event_name": "Stop" })), ["stop"]);
        let tool = |name: &str| json!({ "hook_event_name": "PreToolUse", "tool_name": name });
        assert_eq!(run(tool("ExitPlanMode")), ["asks"]);
        assert_eq!(run(tool("Bash")), [""; 0]);
        assert_eq!(run(json!({ "hook_event_name": "SessionEnd" })), [""; 0]);
    }

    #[test]
    fn the_number_of_the_conversation_comes_from_the_start_and_changes_with_clear() {
        const ID: &str = "0199f3a2-7c11-7d02-9b1e-5a3c2f7e8d10";
        for option in ["--session-id", "--resume"] {
            let mut events = Events::of(&words(&[option, ID, "--settings", "{}"]));
            assert_eq!(events.conversation, ID);
            assert!(events.play("work").unwrap().is_some());
            assert_eq!(events.conversation, ID);
            events.play("clear").unwrap();
            assert_ne!(events.conversation, ID);
        }
        // The list of the program was asked for: `--resume` and nothing after it.
        assert_ne!(
            Events::of(&words(&["--resume", "--settings", "{}"])).conversation,
            "--settings"
        );
        assert_eq!(Events::of(&[]).play("unknown").unwrap(), None);
    }

    #[test]
    fn the_settings_are_not_shown() {
        let all = words(&["--session-id", "1", "--settings", "{}", "last"]);
        assert_eq!(without_settings(&all), ["--session-id", "1", "last"]);
    }
}
