//! Plays Claude Code for the tests. It is no part of the product and calls no model. What it
//! says has the form that the pages and the source give (the labels are in `message.rs`);
//! **nothing here was seen from a real Claude Code**, and the order of its lines is a guess
//! where no page gives one.
//!
//! `stand-in [mode...] -p ...`. The modes: `started` writes how it was started into
//! `started.json`, `child` leaves a process behind, `sleep` is that process, `lingers` goes on
//! after its input is closed, `hook` says something before the start of the conversation,
//! `late` answers the first request after a moment, `mute` never answers it, `refuses` answers it with an error, `no-login` has no
//! login, `bad-flag` ends at once with words on the error output, `play=<name>` makes every turn
//! this play, whatever its text, `commands` gives a list of commands and models at the start,
//! `no-auto` has no auto mode and `no-auto-haiku` none with the model `haiku`, `stays-auto` refuses
//! to leave it, `mute-mode` never answers one, `mute-person` only the one that asks, and `no-name` never names one, `remembers` goes on only with a conversation that
//! had a turn here, and with `slow-start` says so only after the first message. With `forgets` it
//! has none of the earlier ones any more. Every line that it is sent is kept in `record.jsonl` in
//! `CLAUDE_CONFIG_DIR`.
//!
//! How much of the limits is used it refuses to say, as one of an earlier version. With `usage.json` in
//! `CLAUDE_CONFIG_DIR` it answers with what stands there, read at each question; `mute` there is no answer.
//!
//! The text of a message chooses the play: `allow`, `allow-fail`, `allow-allow` for two turns one right after the other, `question`, `withdrawn`, `long`, `strange`, `odd-request`,
//! `broken`, `crash`, `cut`, `retry`, `tool`, `helper`, `twice`, `fail`, `silent`, `say`; any other text is
//! answered in parts. `say` repeats the lines of `say.jsonl` in `CLAUDE_CONFIG_DIR`. `limit-near` and
//! `limit-hit` tell of the limit, `no-credit` and `no-network` fail with their words, `commands-changed` of new commands, `/model x` and `/effort x`
//! change what they name, `works` writes a file and asks before it only when the mode is not
//! `auto`, `blocked` is an action that Claude Code stops by itself, `loses-auto` falls back in the
//! middle of a turn, and `steady` speaks for some seconds and ends well. `background` leaves one task
//! and one of Claude Code's own at work after the turn, `plans` goes into the mode that only plans, and
//! `plan-over` leaves it.
//!
//! A message that comes in the middle of a turn is read after the tool that it waits for, or
//! starts the next turn, as the page on the SDK says.

use serde_json::{Value, json};
use std::cell::Cell;
use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant, SystemTime};

const NO_CREDIT: &str = "Credit balance is too low";
const NO_NETWORK: &str = "Unable to connect to API (ECONNREFUSED)";
/// The names that this one takes for a model. Any other is refused.
const MODELS: [&str; 9] =
    ["default", "best", "fable", "opus", "sonnet", "haiku", "sonnet[1m]", "opus[1m]", "opusplan"];

struct StandIn {
    modes: Vec<String>,
    home: PathBuf,
    conversation: String,
    inbox: Receiver<String>,
    open: bool,
    asked: u64,
    model: String,
    /// By the name that Claude Code gives it.
    mode: &'static str,
    /// What came in the middle of a turn: its number and its text.
    later: VecDeque<(Value, String)>,
    /// How many turns have ended, for the running total. A new start begins from nothing.
    turns: Cell<u64>,
}

fn main() {
    let all: Vec<String> = std::env::args().skip(1).collect();
    if all.first().is_some_and(|m| m == "sleep") {
        return std::thread::sleep(Duration::from_secs(60));
    }
    let at = all.iter().position(|a| a == "-p").expect("no -p");
    let after = |flag: &str| all.iter().position(|a| a == flag).map(|i| all[i + 1].clone());
    let (to_me, inbox) = channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            if to_me.send(line.unwrap()).is_err() {
                return;
            }
        }
    });
    let home = std::env::var_os("CLAUDE_CONFIG_DIR").expect("CLAUDE_CONFIG_DIR is not set");
    let mut me = StandIn {
        modes: all[..at].to_vec(),
        home: home.into(),
        conversation: after("--session-id").or(after("--resume")).expect("no conversation"),
        inbox,
        open: false,
        asked: 0,
        model: after("--model").unwrap_or("stand-in".into()),
        mode: "default",
        later: VecDeque::new(),
        turns: Cell::new(0),
    };
    // One that cannot have it starts in the other, and says nothing of that before the first turn.
    if after("--permission-mode").expect("no mode") == "auto" && me.has_auto() {
        me.mode = "auto";
    }
    if me.is("bad-flag") {
        eprintln!("error: unknown option '--of-a-later-version'");
        std::process::exit(1);
    }
    if me.is("remembers")
        && all.iter().any(|a| a == "--resume")
        && (me.is("forgets") || !me.knows())
    {
        // A caller that is quicker than the answer.
        while me.is("slow-start") && me.hear().is_some_and(|line| line["type"] != "user") {}
        eprintln!("No conversation found with session ID: {}", me.conversation);
        std::process::exit(1);
    }
    if me.is("child") {
        // Nobody waits for it: the test ends it through the group.
        #[allow(clippy::zombie_processes)]
        let child = Command::new(std::env::current_exe().unwrap())
            .arg("sleep")
            .stdin(Stdio::null())
            .spawn()
            .unwrap();
        fs::write(me.home.join("child"), child.id().to_string()).unwrap();
    }
    if me.is("started") {
        let text = |s: std::ffi::OsString| s.into_string().unwrap();
        // Of a key only the name.
        let value = |(n, v): (std::ffi::OsString, std::ffi::OsString)| {
            let name = text(n);
            let is_key = ["KEY", "TOKEN", "SECRET"].iter().any(|k| name.to_uppercase().contains(k));
            let value = if is_key { "not written".into() } else { text(v) };
            [name, value]
        };
        let started = json!({
            "arguments": all,
            "folder": std::env::current_dir().unwrap(),
            "variables": std::env::vars_os().map(value).collect::<Vec<_>>(),
        });
        fs::write(me.home.join("started.json"), started.to_string()).unwrap();
    }
    if me.is("hook") {
        me.say(json!({ "type": "system", "subtype": "hook_started", "hook_name": "SessionStart" }));
    }
    loop {
        while let Some((_, text)) = me.later.pop_front() {
            me.turn(&text);
        }
        let Some(line) = me.hear() else { break };
        me.take(&line);
    }
    if me.is("lingers") {
        std::thread::sleep(Duration::from_secs(60));
    }
}

impl StandIn {
    fn is(&self, mode: &str) -> bool {
        self.modes.iter().any(|m| m == mode)
    }

    fn has_auto(&self) -> bool {
        !self.is("no-auto") && !(self.is("no-auto-haiku") && self.model == "haiku")
    }

    /// Back to the mode that asks, which nobody asked for.
    fn loses_auto(&mut self) {
        self.mode = "default";
        self.say(json!({ "type": "system", "subtype": "status", "status": null,
            "permissionMode": self.mode }));
    }

    fn talks(&self) -> PathBuf {
        self.home.join("talks.txt")
    }

    /// Whether this conversation had a turn here before.
    fn knows(&self) -> bool {
        let talks = fs::read_to_string(self.talks()).unwrap_or_default();
        talks.lines().any(|line| line == self.conversation)
    }

    /// The next line of the caller, written down first. `None` when the input is closed.
    fn hear(&mut self) -> Option<Value> {
        self.inbox.recv().ok().map(|line| self.heard(&line))
    }

    fn heard(&self, line: &str) -> Value {
        let record = self.home.join("record.jsonl");
        let mut record = OpenOptions::new().create(true).append(true).open(record).unwrap();
        record.write_all(format!("{line}\n").as_bytes()).unwrap();
        // By the source of 2.1.280 a line that cannot be read ends the program.
        serde_json::from_str(line).unwrap_or_else(|_| {
            eprintln!("Error parsing streaming input line");
            std::process::exit(1)
        })
    }

    fn say_text(&self, line: &str) {
        let mut out = std::io::stdout().lock();
        out.write_all(line.as_bytes()).and_then(|()| out.flush()).unwrap();
    }

    fn say(&self, mut line: Value) {
        line["session_id"] = json!(self.conversation);
        line["uuid"] = json!("00000000-0000-4000-8000-000000000000");
        self.say_text(&format!("{line}\n"));
    }

    fn take(&mut self, line: &Value) {
        match line["type"].as_str() {
            Some("control_request") => self.asked_by_caller(line),
            Some("user") => self.later.push_back(message_of(line)),
            // An answer that comes too late, or that nobody asked for.
            _ => {}
        }
    }

    fn asked_by_caller(&mut self, line: &Value) {
        let (id, what) = (&line["request_id"], line["request"]["subtype"].as_str().unwrap());
        if what == "initialize" && self.is("late") {
            std::thread::sleep(Duration::from_millis(400));
        }
        let answer = match what {
            "initialize" if self.is("mute") => return,
            "initialize" if self.is("refuses") => {
                json!({ "subtype": "error", "request_id": id, "error": "not in this version" })
            }
            "initialize" => json!({ "subtype": "success", "request_id": id, "response": {
                "commands": if self.is("commands") { commands() } else { json!([]) },
                "models": if self.is("commands") { models() } else { json!([]) },
                "account": { "email": "somebody@example.org" },
            }}),
            "get_usage" => match fs::read_to_string(self.home.join("usage.json")) {
                Ok(words) if words.trim() == "mute" => return,
                Ok(words) => {
                    let words: Value = serde_json::from_str(&words).unwrap();
                    json!({ "subtype": "success", "request_id": id, "response": words })
                }
                Err(_) => {
                    json!({ "subtype": "error", "request_id": id, "error": "not in this version" })
                }
            },
            "interrupt" => {
                let queued: Vec<Value> = self
                    .later
                    .iter()
                    .map(|(id, _)| id.clone())
                    .filter(|id| !id.is_null())
                    .collect();
                let answer = if line["request"]["cancel_queued"] == true {
                    self.later.clear();
                    json!({ "still_queued": [], "cancelled": queued })
                } else {
                    json!({ "still_queued": queued })
                };
                json!({ "subtype": "success", "request_id": id, "response": answer })
            }
            "set_permission_mode" if self.is("mute-mode") => return,
            "set_permission_mode"
                if self.is("mute-person") && line["request"]["mode"] != "auto" =>
            {
                return;
            }
            "set_permission_mode" => {
                let mode = line["request"]["mode"].as_str().unwrap();
                assert!(["manual", "auto"].contains(&mode), "nobody may ask for {mode}");
                // The words are of the page on the permissions of the SDK.
                let why = if mode == "auto" && !self.has_auto() {
                    "auto mode unavailable for this model"
                } else {
                    "not in this trial"
                };
                if self.is("stays-auto") && mode != "auto" || mode == "auto" && !self.has_auto() {
                    json!({ "subtype": "error", "request_id": id,
                        "error": format!("Cannot set permission mode to {mode}: {why}") })
                } else {
                    self.mode = if mode == "auto" { "auto" } else { "default" };
                    let named = json!({ "mode": self.mode });
                    let response = if self.is("no-name") { json!({}) } else { named };
                    json!({ "subtype": "success", "request_id": id, "response": response })
                }
            }
            _ => panic!("an unknown request"),
        };
        self.say_text(&format!("{}\n", json!({ "type": "control_response", "response": answer })));
    }

    fn turn(&mut self, text: &str) {
        if !self.open {
            self.open = true;
            if self.is("remembers") && !self.knows() {
                let mut talks =
                    OpenOptions::new().create(true).append(true).open(self.talks()).unwrap();
                talks.write_all(format!("{}\n", self.conversation).as_bytes()).unwrap();
            }
            let mut line = json!({
                "type": "system", "subtype": "init", "claude_code_version": "0.0.0-stand-in",
                "model": self.model, "permissionMode": self.mode, "apiKeySource": "none",
                "cwd": std::env::current_dir().unwrap(), "tools": ["Write"], "mcp_servers": [],
                "slash_commands": [], "skills": [], "plugins": [], "output_style": "default",
                "capabilities": ["interrupt_receipt_v1"],
            });
            if self.is("commands") {
                line["terminal_slash_commands"] = json!(["login"]);
            }
            if self.is("no-name") {
                line.as_object_mut().unwrap().remove("permissionMode");
            }
            self.say(line);
        }
        if self.is("no-login") {
            // The words are of the page on errors, and that they come as the result is of the page
            // on this mode. The rest of the form is a guess.
            let words = "Not logged in · Please run /login";
            self.message(json!([{ "type": "text", "text": words }]), Some("authentication_failed"));
            return self.result(true, words);
        }
        if self.model != "stand-in" && !MODELS.contains(&&*self.model) {
            // The words are of the page on errors, and the kind of the error of the page on the SDK.
            let words = format!(
                "There's an issue with the selected model ({}). It may not exist or you may not \
                 have access to it. Run /model to pick a different model.",
                self.model
            );
            self.message(json!([{ "type": "text", "text": words }]), Some("model_not_found"));
            return self.result(true, &words);
        }
        if let Some(name) = text.strip_prefix("/model ") {
            // The words of a refusal are of the page on errors; those of a success are a guess.
            let known = MODELS.contains(&name);
            if known {
                self.model = name.into();
                if self.mode == "auto" && !self.has_auto() {
                    self.loses_auto();
                    // Who ends it for that word cuts the answer about the model.
                    std::thread::sleep(Duration::from_millis(400));
                }
            }
            return self.parts(&[&if known {
                format!("Set model to {name} for this session only")
            } else {
                format!("Model '{name}' not found")
            }]);
        }
        if let Some(name) = text.strip_prefix("/effort ") {
            return self.parts(&[&format!("Effort level set to {name}")]);
        }
        // As the stand-in of the terminal: a text can end with `then writes <file>; done`.
        let last = text.lines().last().unwrap_or_default();
        if let Some(rest) = last.strip_prefix("then writes ") {
            let file = std::env::current_dir().unwrap().join(rest.split(';').next().unwrap());
            std::fs::write(&file, "ready").unwrap();
            let input = json!({ "file_path": file, "content": "ready" });
            self.message(
                json!([{ "type": "tool_use", "id": "w2", "name": "Write", "input": input }]),
                None,
            );
            self.tool_result("w2", "written", false);
            return self.parts(&["Written."]);
        }
        // A command that nobody runs: only that it was, and how it ended.
        for (word, bad) in [("runs ", false), ("fails ", true)] {
            if let Some(command) = last.strip_prefix(word) {
                let input = json!({ "command": command });
                self.message(
                    json!([{ "type": "tool_use", "id": "c1", "name": "Bash", "input": input }]),
                    None,
                );
                self.tool_result("c1", if bad { "Exit code 1" } else { "ok" }, bad);
                return self.parts(&["Ran."]);
            }
        }
        let play = self.modes.iter().find_map(|m| m.strip_prefix("play="));
        match play.unwrap_or(text).to_owned().as_str() {
            "allow" => self.ask_and_wait(),
            "allow-allow" => {
                self.ask_and_wait();
                self.ask_and_wait();
            }
            "allow-fail" => {
                let id = self.ask();
                self.wait_for(&id);
                self.failed();
            }
            "works" if self.mode != "auto" => self.ask_and_wait(),
            "works" => {
                let input = json!({ "file_path": "trial.txt", "content": "ready" });
                self.message(
                    json!([{ "type": "tool_use", "id": "w1", "name": "Write", "input": input }]),
                    None,
                );
                self.tool_result("w1", "written", false);
                self.parts(&["Written."]);
            }
            "blocked" => {
                let input = json!({ "command": "git push --force" });
                self.message(
                    json!([{ "type": "tool_use", "id": "b1", "name": "Bash", "input": input }]),
                    None,
                );
                self.say(json!({ "type": "system", "subtype": "permission_denied",
                    "tool_name": "Bash", "tool_use_id": "b1", "decision_reason_type": "classifier",
                    "decision_reason": "It would overwrite the history of others.",
                    "message": "Permission for this action was denied." }));
                self.tool_result("b1", "Permission for this action was denied.", true);
                self.parts(&["I leave it."]);
            }
            "loses-auto" => {
                self.loses_auto();
                self.ask_and_wait();
            }
            "background" => {
                self.say(json!({ "type": "system", "subtype": "background_tasks_changed", "tasks": [
                    { "task_id": "h1", "task_type": "local_agent", "description": "Looks around" },
                    { "task_id": "h2", "task_type": "local_bash", "description": "", "ambient": true },
                ] }));
                self.parts(&["A helper goes on."]);
            }
            "plans" | "plan-over" => {
                let mode = if text == "plans" { "plan" } else { self.mode };
                self.say(json!({ "type": "system", "subtype": "status", "status": null,
                    "permissionMode": mode }));
                self.parts(&["Said."]);
            }
            "question" => self.question(),
            "withdrawn" => {
                let id = self.ask();
                self.say(json!({ "type": "control_cancel_request", "request_id": id }));
                self.parts(&["Never mind."]);
            }
            "long" => self.long(),
            "strange" => {
                self.say(json!({ "type": "of_a_later_version", "text": "something new" }));
                self.say(json!({ "type": "system", "subtype": "also_new", "n": 1 }));
                self.say(json!({ "type": "of a kind, with a private word" }));
                self.say(json!({ "type": "assistant", "message": "not a message" }));
                self.say(json!({ "type": "result" }));
                self.say(json!({ "type": "control_response", "response":
                    { "subtype": "success", "request_id": "of nobody" } }));
                self.say_text("[1, 2]\n");
                self.parts(&["After it."]);
            }
            "odd-request" => {
                self.say(json!({ "type": "control_request", "request_id": "odd-1",
                    "request": { "subtype": "request_user_dialog", "kind": "new" } }));
                let answer = self.wait_for("odd-1");
                self.parts(&[answer["error"].as_str().unwrap_or("no words")]);
            }
            "broken" => {
                self.say_text("{\"type\": \"assistant\", \"mess\n\n\u{1b}[31mplain words\n");
                self.parts(&["After it."]);
            }
            "crash" => {
                self.part("Half an ans");
                eprintln!("something broke");
                std::process::exit(7);
            }
            "cut" => {
                self.say_text("{\"type\": \"assist");
                std::process::exit(7);
            }
            "retry" => {
                self.say(json!({ "type": "system", "subtype": "api_retry", "attempt": 1,
                    "max_retries": 10, "retry_delay_ms": 500, "error_status": 529,
                    "error": "overloaded" }));
                self.parts(&["At last."]);
            }
            "tool" => {
                self.message(
                    json!([
                        { "type": "thinking", "thinking": "I should look." },
                        { "type": "text", "text": "I look." },
                        { "type": "tool_use", "id": "t1", "name": "Read", "input": { "file_path": "a" } },
                        { "type": "of_a_later_version" },
                    ]),
                    None,
                );
                self.tool_result("t1", "one line", false);
                self.parts(&["Seen."]);
            }
            "helper" => {
                self.say(json!({ "type": "assistant", "parent_tool_use_id": "t9",
                    "message": { "role": "assistant", "content": [{ "type": "text", "text": "Below." }] } }));
                self.parts(&["Above."]);
            }
            "twice" => {
                self.parts(&["First."]);
                self.parts(&["By itself."]);
            }
            "steady" => self.steady(),
            "limit-near" => {
                self.limit("allowed_warning", 0.91);
                self.parts(&["Still in time."]);
            }
            "limit-hit" => {
                self.limit("rejected", 1.0);
                let words = "You've hit your session limit · resets 3:45pm";
                self.message(json!([{ "type": "text", "text": words }]), Some("rate_limit"));
                self.result(true, words);
            }
            // The words are of the page on errors; that no kind comes with them is a guess.
            "no-credit" => {
                self.message(json!([{ "type": "text", "text": NO_CREDIT }]), None);
                self.result(true, NO_CREDIT);
            }
            "no-network" => {
                self.message(json!([{ "type": "text", "text": NO_NETWORK }]), None);
                self.result(true, NO_NETWORK);
            }
            "commands-changed" => {
                self.say(json!({ "type": "system", "subtype": "commands_changed", "commands": [
                    commands()[0], { "name": "нова", "description": "", "argumentHint": "" }] }));
                self.parts(&["There is a new one."]);
            }
            "silent" => while self.hear().is_some() {},
            "fail" => self.failed(),
            "say" => {
                let lines = fs::read_to_string(self.home.join("say.jsonl")).unwrap();
                self.say_text(&lines);
                self.result(false, "");
            }
            other => self.parts(&["You ", "wrote: ", other]),
        }
    }

    fn event(&self, event: Value) {
        self.say(json!({ "type": "stream_event", "parent_tool_use_id": null, "event": event }));
    }

    fn part(&self, text: &str) {
        self.event(json!({ "type": "content_block_delta", "index": 0,
            "delta": { "type": "text_delta", "text": text } }));
    }

    fn message(&self, content: Value, error: Option<&str>) {
        let mut line = json!({ "type": "assistant", "parent_tool_use_id": null,
            "message": { "id": "m1", "role": "assistant", "model": self.model,
                "content": content } });
        if let Some(error) = error {
            line["error"] = json!(error);
        }
        self.say(line);
    }

    fn tool_result(&self, id: &str, text: &str, is_error: bool) {
        self.say(json!({ "type": "user", "parent_tool_use_id": null, "message": { "role": "user",
            "content": [{ "type": "tool_result", "tool_use_id": id, "content": text,
                "is_error": is_error }] } }));
    }

    fn result(&self, is_error: bool, text: &str) {
        let turns = self.turns.get() + 1;
        self.turns.set(turns);
        // A helper used the second one: it is not in the numbers of the turn.
        let used = json!({
            "stand-in-large": { "inputTokens": 3 * turns, "outputTokens": 4 * turns,
                "cacheCreationInputTokens": 10 * turns, "cacheReadInputTokens": 100 * turns,
                "webSearchRequests": 0, "costUSD": 0.25, "contextWindow": 200_000 },
            "stand-in-small": { "inputTokens": turns, "outputTokens": turns,
                "cacheCreationInputTokens": 0, "cacheReadInputTokens": 0 },
        });
        self.say(json!({ "type": "result", "subtype": "success", "is_error": is_error,
            "result": text, "num_turns": 1, "duration_ms": 5, "total_cost_usd": 0.25,
            "usage": { "input_tokens": 3, "output_tokens": 4, "cache_creation_input_tokens": 10,
                "cache_read_input_tokens": 100 },
            "modelUsage": used, "permission_denials": [] }));
    }

    /// Two hours from now, in seconds: a guess that the page's "Unix timestamp" allows.
    fn limit(&self, status: &str, used: f64) {
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();
        self.say(json!({ "type": "rate_limit_event", "rate_limit_info": { "status": status,
            "resetsAt": now + 7200, "rateLimitType": "five_hour", "utilization": used } }));
    }

    /// A whole answer in parts, and the end of the turn.
    fn parts(&self, parts: &[&str]) {
        self.event(json!({ "type": "message_start" }));
        for part in parts {
            self.part(part);
        }
        self.message(json!([{ "type": "text", "text": parts.concat() }]), None);
        self.event(json!({ "type": "message_stop" }));
        self.result(false, &parts.concat());
    }

    fn ask(&mut self) -> String {
        let input = json!({ "file_path": "trial.txt", "content": "ready" });
        self.ask_for("Write", input, json!({ "decision_reason": "it writes a file" }))
    }

    fn ask_for(&mut self, name: &str, input: Value, more: Value) -> String {
        self.asked += 1;
        let (id, tool) = (format!("ask-{}", self.asked), format!("t{}", self.asked));
        self.message(
            json!([{ "type": "tool_use", "id": tool, "name": name, "input": input }]),
            None,
        );
        let mut request = json!({
            "subtype": "can_use_tool", "tool_name": name, "display_name": name,
            "input": input, "tool_use_id": tool,
            "permission_suggestions": [], "of_a_later_version": 5,
        });
        for (key, value) in more.as_object().unwrap() {
            request[key] = value.clone();
        }
        self.say(json!({ "type": "control_request", "request_id": id, "request": request }));
        id
    }

    /// Two questions, as the page on questions shows them, and then what came back for each.
    fn question(&mut self) {
        let option = |label: &str| json!({ "label": label, "description": "измислено" });
        let questions = json!([
            { "question": "Кой цвят?", "header": "Цвят", "multiSelect": false,
                "options": [option("Син"), option("Зелен")] },
            { "question": "Кои части?", "header": "Части", "multiSelect": true,
                "options": [option("Увод"), option("Среда"), option("Край")] },
        ]);
        let id = self.ask_for("AskUserQuestion", json!({ "questions": questions }), json!({}));
        let tool = format!("t{}", self.asked);
        let answer = self.wait_for(&id);
        let what = &answer["response"];
        match (answer["subtype"].as_str(), what["behavior"].as_str()) {
            // The questions have to come back as they were, says the page.
            (Some("success"), Some("allow")) if what["updatedInput"]["questions"] == questions => {
                let given = &what["updatedInput"]["answers"];
                let one = |asked: &Value| {
                    let asked = asked["question"].as_str().unwrap();
                    let answer = match &given[asked] {
                        Value::String(text) => text.clone(),
                        Value::Array(all) => {
                            all.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")
                        }
                        _ => "no answer".into(),
                    };
                    format!("{asked} {answer}")
                };
                let all: Vec<String> = questions.as_array().unwrap().iter().map(one).collect();
                self.tool_result(&tool, &all.join("; "), false);
                self.parts(&[&all.join("; ")]);
            }
            (Some("success"), Some("deny")) => {
                let words = what["message"].as_str().expect("a refusal without words");
                self.tool_result(&tool, words, true);
                self.parts(&["Refused: ", words]);
            }
            (Some("success"), _) => self.result(true, "the questions did not come back"),
            (Some("stopped"), _) => self.stopped(),
            _ => {}
        }
    }

    /// Stands still until the answer to this request comes; a stop ends the turn. When the input
    /// is closed the request is cancelled, as the page on this mode says.
    fn wait_for(&mut self, id: &str) -> Value {
        while let Some(line) = self.hear() {
            match line["type"].as_str() {
                Some("control_response") if line["response"]["request_id"] == id => {
                    return line["response"].clone();
                }
                Some("control_request") => {
                    let stop = line["request"]["subtype"] == "interrupt";
                    self.asked_by_caller(&line);
                    if stop {
                        self.say(json!({ "type": "control_cancel_request", "request_id": id }));
                        return json!({ "subtype": "stopped" });
                    }
                }
                Some("user") => self.later.push_back(message_of(&line)),
                _ => {}
            }
        }
        json!({ "subtype": "closed" })
    }

    fn ask_and_wait(&mut self) {
        let id = self.ask();
        let tool = format!("t{}", self.asked);
        let answer = self.wait_for(&id);
        let what = &answer["response"];
        match (answer["subtype"].as_str(), what["behavior"].as_str()) {
            (Some("success"), Some("allow")) if what["updatedInput"].is_object() => {
                self.tool_result(&tool, "written", false);
                let more = self.read_now();
                self.parts(&["It is written.", &more]);
            }
            (Some("success"), Some("deny")) => {
                let words = what["message"].as_str().expect("a refusal without words");
                self.tool_result(&tool, words, true);
                let more = self.read_now();
                self.parts(&["Refused: ", words, &more]);
            }
            (Some("stopped"), _) => self.stopped(),
            _ => {}
        }
    }

    /// What came in the middle, read into this turn.
    fn read_now(&mut self) -> String {
        self.later.drain(..).map(|(_, text)| format!(" And you wrote: {text}")).collect()
    }

    fn failed(&self) {
        self.say(json!({ "type": "result", "subtype": "error_during_execution",
            "is_error": true, "errors": ["it went wrong"], "num_turns": 1,
            "total_cost_usd": 0.0, "usage": {} }));
    }

    fn stopped(&self) {
        self.say(json!({ "type": "result", "subtype": "error_during_execution", "is_error": true,
            "errors": [], "terminal_reason": "aborted_streaming", "num_turns": 1,
            "total_cost_usd": 0.0, "usage": {} }));
    }

    /// Goes on until it is stopped.
    fn long(&mut self) {
        while self.goes_on("more ", 20) {}
    }

    /// Ends well by itself after some seconds, so that a person has time to write in the middle.
    fn steady(&mut self) {
        let begun = Instant::now();
        while begun.elapsed() < Duration::from_secs(8) {
            if !self.goes_on("още ", 250) {
                return;
            }
        }
        let more = self.read_now();
        self.parts(&["Готово.", &more]);
    }

    /// Says a piece and hears for a moment. `false` when the turn has ended.
    fn goes_on(&mut self, piece: &str, millis: u64) -> bool {
        self.part(piece);
        match self.inbox.recv_timeout(Duration::from_millis(millis)) {
            Ok(line) => {
                let line = self.heard(&line);
                if line["type"] == "control_request" {
                    self.asked_by_caller(&line);
                    self.stopped();
                    return false;
                }
                self.take(&line);
                true
            }
            Err(RecvTimeoutError::Timeout) => true,
            Err(RecvTimeoutError::Disconnected) => false,
        }
    }
}

/// The number and the text of a message; a picture is told by its kind and its length.
fn message_of(line: &Value) -> (Value, String) {
    let part = |block: &Value| match block["type"].as_str() {
        Some("text") => block["text"].as_str().unwrap().to_owned(),
        Some("image") if block["source"]["type"] == "base64" => {
            let (kind, data) = (&block["source"]["media_type"], &block["source"]["data"]);
            format!("[{}: {}]", kind.as_str().unwrap(), data.as_str().unwrap().len())
        }
        _ => panic!("an unknown part of a message"),
    };
    let text = match &line["message"]["content"] {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts.iter().map(part).collect::<Vec<_>>().join(" "),
        _ => panic!("the content has another form"),
    };
    (line["uuid"].clone(), text)
}

fn commands() -> Value {
    json!([
        { "name": "compact", "description": "Clear history but keep a summary",
            "argumentHint": "[instructions]", "builtin": true },
        { "name": "context", "description": "Show what fills the context", "argumentHint": "",
            "aliases": ["ctx"], "builtin": true },
        { "name": "login", "description": "Sign in", "argumentHint": "", "builtin": true },
        { "name": "model", "description": "Switch the model", "argumentHint": "[model]",
            "builtin": true },
        { "name": "провери", "description": "Измислена команда на проекта", "argumentHint": "<файл>" },
    ])
}

fn models() -> Value {
    json!([
        { "value": "opus", "resolvedModel": "stand-in-opus", "displayName": "Opus",
            "description": "измислен", "supportsEffort": true,
            "supportedEffortLevels": ["low", "high"] },
        { "value": "sonnet", "displayName": "Sonnet", "description": "измислен" },
    ])
}
