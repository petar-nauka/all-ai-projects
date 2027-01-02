//! Plays `opencode acp` for the tests of the bridge and for the trial window. The first word of a
//! message says what happens. The forms are those that 2.6.7 was seen to send. It changes no file; of
//! what it tells only the asking of the model and the waiting command are real.

use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, Read, Write, stdin, stdout};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const TALK: &str = "ses_play";
/// For the tests. A start after a stop takes so many milliseconds.
const SLOW: &str = "PLAY_SLOW";
const VERSION: &str = "PLAY_VERSION";
/// It has no conversation from before.
const FORGETS: &str = "PLAY_FORGETS";

fn say(message: &Value) {
    let mut out = stdout().lock();
    let _ = writeln!(out, "{message}").and_then(|()| out.flush());
}

fn wait(ms: u64) {
    thread::sleep(Duration::from_millis(ms));
}

fn update(update: &Value) {
    let params = json!({ "sessionId": TALK, "update": update });
    say(&json!({ "jsonrpc": "2.0", "method": "session/update", "params": params }));
}

fn speak(text: &str) {
    update(&json!({
        "sessionUpdate": "agent_message_chunk", "content": { "type": "text", "text": text },
    }));
}

/// In pieces, as a model does.
fn tell(text: &str) {
    for piece in text.split_inclusive(' ') {
        speak(piece);
        wait(15);
    }
}

fn think() {
    let content = json!({ "type": "text", "text": "Мисля…" });
    update(&json!({ "sessionUpdate": "agent_thought_chunk", "content": content }));
    wait(300);
}

static HELPERS: AtomicU64 = AtomicU64::new(0);

/// Another one for each helper, also after another start of this program. One works at a time.
fn helper_id() -> String {
    format!("ses_helper_{}_{}", std::process::id(), HELPERS.load(Ordering::Relaxed))
}

const HELPER: &str = "Провери връзките";

fn meta() -> Value {
    json!({ "opencode/child-session": { "id": helper_id(), "title": HELPER } })
}

fn child(event: Value) {
    let mut all = json!({ "childSessionId": helper_id(), "title": HELPER });
    if let (Some(all), Some(event)) = (all.as_object_mut(), event.as_object()) {
        all.extend(event.clone());
    }
    say(&json!({ "jsonrpc": "2.0", "method": "opencode/session/child_update", "params": all }));
}

/// Asks the relay as the real one does, with what stands in the settings.
fn ask_the_model(about: &str) -> u16 {
    ask_as(&format!("x-opencode-session-id: {TALK}\r\n"), about)
}

fn ask_as(who: &str, about: &str) -> u16 {
    answer_to(who, about).split(' ').nth(1).and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// All that the relay answers, with its head.
fn answer_to(who: &str, about: &str) -> String {
    let asked = || -> Option<String> {
        let folder = PathBuf::from(std::env::var_os("OPENCODE_CONFIG_DIR")?);
        let settings = std::fs::read(folder.join("opencode.json")).ok()?;
        let settings: Value = serde_json::from_slice(&settings).ok()?;
        let to = &settings["providers"]["desk-ollama"]["settings"];
        let host = to["baseURL"].as_str()?.strip_prefix("http://")?.strip_suffix("/v1")?;
        let word = to["apiKey"].as_str()?;
        let models = settings["providers"]["desk-ollama"]["models"].as_object()?;
        let model = models.keys().next()?;
        let body = json!({ "model": model, "messages": [{ "role": "user", "content": about }] });
        let body = body.to_string();
        let mut stream = TcpStream::connect(host).ok()?;
        let length = body.len();
        write!(stream, "POST /v1/chat/completions HTTP/1.1\r\nHost: {host}\r\nAuthorization: Bearer {word}\r\n{who}Content-Length: {length}\r\n\r\n{body}").ok()?;
        let mut answer = String::new();
        let _ = stream.read_to_string(&mut answer);
        Some(answer)
    };
    asked().unwrap_or_default()
}

#[derive(Default)]
struct Play {
    last: AtomicU64,
    asked: Mutex<HashMap<u64, Sender<bool>>>,
    /// The project comes with the conversation: it is not started there.
    project: Mutex<PathBuf>,
}

impl Play {
    fn next(&self) -> u64 {
        self.last.fetch_add(1, Ordering::SeqCst)
    }

    fn call(&self) -> String {
        format!("call_{}", self.next())
    }

    /// Waits for the person.
    fn may(&self, tool: &Value) -> bool {
        let (tell, answer) = channel();
        let id = self.next();
        self.asked.lock().unwrap().insert(id, tell);
        say(&json!({
            "jsonrpc": "2.0", "id": id, "method": "session/request_permission",
            "params": { "sessionId": TALK, "toolCall": tool },
        }));
        answer.recv().unwrap_or(false)
    }

    /// One tool from its beginning to its end. `false`: the person refused.
    fn tool(&self, name: &str, kind: &str, input: &Value, seen: &Value) -> bool {
        let id = self.call();
        let title = input["command"].as_str().unwrap_or(name);
        update(&json!({
            "sessionUpdate": "tool_call", "toolCallId": id, "name": name, "title": name, "kind": kind,
            "status": "pending", "rawInput": {},
        }));
        wait(80);
        let mut asks = json!({
            "toolCallId": id, "name": name, "title": title, "kind": kind, "status": "pending", "rawInput": input,
        });
        if let (Some(asks), Some(seen)) = (asks.as_object_mut(), seen.as_object()) {
            asks.extend(seen.clone());
        }
        update(&json!({
            "sessionUpdate": "tool_call_update", "toolCallId": id, "title": title, "kind": kind,
            "status": "in_progress", "rawInput": input,
        }));
        let yes = self.may(&asks);
        let mut end = json!({
            "sessionUpdate": "tool_call_update", "toolCallId": id, "status": if yes { "completed" } else { "failed" },
        });
        if yes && let Some(content) = seen.get("content") {
            end["content"] = content.clone();
        }
        update(&end);
        yes
    }

    /// Gives how the turn ended.
    fn turn(&self, text: &str) -> &'static str {
        let here = self.project.lock().unwrap().clone();
        let at = |name: &str| here.join(name).display().to_string();
        let who = format!("x-opencode-session-id: {TALK}\r\n");
        if text.starts_with("падни бавно") {
            // It goes down while the service still thinks.
            let (who, text) = (who.clone(), text.to_owned());
            thread::spawn(move || answer_to(&who, &text));
            thread::sleep(Duration::from_millis(500));
            std::process::exit(3);
        }
        let answer = answer_to(&who, text);
        if !answer.starts_with("HTTP/1.1 200") {
            return "refused";
        }
        let word = text.split_whitespace().next().unwrap_or_default().to_lowercase();
        let refused = "cancelled";
        match &*word {
            "команда" => {
                think();
                tell("Искам да видя какво има в папката. ");
                let input = json!({ "command": "Get-ChildItem -Force", "description": "Показва файловете" });
                let places = json!({ "locations": [{ "path": here.display().to_string() }] });
                if !self.tool("shell", "execute", &input, &places) {
                    return refused;
                }
                ask_the_model(text);
                tell("В папката има **два** файла: `план.md` и `списък.md`.");
            }
            "промяна" => {
                tell("Поправям заглавието. ");
                let path = at("план.md");
                let old = "# План\n\n1. Купи семена\n2. Полей\n3. Окопай\n4. Чакай\n5. Бери\n";
                let new = old
                    .replace("2. Полей", "2. Полей сутрин")
                    .replace("# План", "# План за градината");
                let seen = json!({
                    "locations": [{ "path": path }],
                    "content": [{ "type": "diff", "path": path, "oldText": old, "newText": new }],
                });
                let input = json!({ "path": "план.md", "oldString": "2. Полей", "newString": "2. Полей сутрин" });
                if !self.tool("edit", "edit", &input, &seen) {
                    return refused;
                }
                ask_the_model(text);
                tell("Готово, заглавието е ново.");
            }
            "навън" => {
                let path = here.parent().unwrap_or(&here).join("чужда.md").display().to_string();
                let input = json!({ "path": path, "content": "ново\n" });
                let place = json!({ "locations": [{ "path": path }] });
                let whole = json!({
                    "locations": [{ "path": path }],
                    "content": [{ "type": "diff", "path": path, "oldText": null, "newText": "ново\n" }],
                });
                for seen in [place, whole] {
                    if !self.tool("write", "edit", &input, &seen) {
                        return refused;
                    }
                }
                tell("Записах го извън проекта.");
            }
            "търси" => {
                if !self.tool(
                    "grep",
                    "search",
                    &json!({ "pattern": "семена", "path": "." }),
                    &json!({}),
                ) {
                    return refused;
                }
                tell("Думата е в `план.md`.");
            }
            "скрипт" => {
                let input = json!({ "code": "await tools.write({ path: 'а.md', content: 'x' })\nawait tools.shell({ command: 'dir' })" });
                let first = self.tool("execute", "other", &input, &json!({}));
                let second = self.tool("execute", "other", &input, &json!({}));
                tell(&format!(
                    "Скриптът свърши. Разрешени стъпки: {}.",
                    u8::from(first) + u8::from(second)
                ));
            }
            "помощник" => {
                let input = json!({ "agent": "general", "description": HELPER, "prompt": "Прочети всички файлове и кажи кои връзки не водят никъде." });
                if !self.tool("subagent", "think", &input, &json!({})) {
                    return refused;
                }
                HELPERS.fetch_add(1, Ordering::Relaxed);
                child(json!({ "type": "status", "status": "running" }));
                tell("Пуснах помощник. Ще кажа, когато свърши.");
                let about = text.to_owned();
                thread::spawn(move || {
                    let who = format!(
                        "x-opencode-session-id: {}\r\nx-opencode-parent-session-id: {TALK}\r\n",
                        helper_id()
                    );
                    for name in ["план.md", "списък.md"] {
                        wait(1500);
                        ask_as(&who, &about);
                        let mut tool = json!({ "sessionUpdate": "tool_call", "toolCallId": format!("h:{name}"), "name": "read", "title": name, "kind": "read", "status": "in_progress", "rawInput": { "path": name } });
                        tool["_meta"] = meta();
                        child(json!({ "type": "update", "update": tool }));
                    }
                    wait(1500);
                    let said = json!({ "sessionUpdate": "agent_message_chunk", "content": { "type": "text", "text": "Една връзка не води никъде." }, "_meta": meta() });
                    child(json!({ "type": "update", "update": said }));
                    child(json!({ "type": "status", "status": "completed" }));
                    ask_the_model(&about);
                    tell("Помощникът свърши: една връзка в `план.md` не води никъде.");
                });
            }
            // By a tool of its own OpenCode begins a conversation that nobody sees.
            "друг" => {
                ask_as("x-opencode-session-id: ses_other\r\n", text);
                wait(9000);
            }
            // It starts something that goes on, as a server would.
            "остава" => {
                let input = json!({ "command": "ping -n 120 127.0.0.1", "background": true });
                if !self.tool("shell", "execute", &input, &json!({})) {
                    return refused;
                }
                let mut ping = std::process::Command::new(r"C:\Windows\System32\PING.EXE");
                ping.args(["-n", "120", "127.0.0.1"]).stdout(std::process::Stdio::null());
                let _ = ping.spawn();
                tell("Командата работи и след отговора.");
            }
            "дълго" => {
                for n in 1..=400 {
                    tell(&format!("Ред {n} от дългия отговор. "));
                }
            }
            "твърде" => {
                tell("Това е само началото");
                return "max_tokens";
            }
            "падни" => {
                eprintln!("последни думи");
                std::process::exit(3);
            }
            // The words of the model, as the relay let them through.
            "мрежа" => {
                let lines = answer.lines().filter_map(|line| line.strip_prefix("data: "));
                for one in lines.filter_map(|line| serde_json::from_str::<Value>(line).ok()) {
                    if let Some(said) = one["choices"][0]["delta"]["content"].as_str() {
                        speak(said);
                    }
                }
            }
            "връзка" => tell("Виж [страницата](https://example.com/) и `код`."),
            _ => tell(&format!("Получих: „{text}“")),
        }
        "end_turn"
    }
}

fn main() {
    let play = Arc::new(Play::default());
    for line in stdin().lock().lines() {
        let Some(message) = line.ok().and_then(|l| serde_json::from_str::<Value>(&l).ok()) else {
            return;
        };
        let (id, params) = (message["id"].clone(), &message["params"]);
        if let Some(project) = params["cwd"].as_str() {
            *play.project.lock().unwrap() = project.into();
        }
        let answer = |result: Value| say(&json!({ "jsonrpc": "2.0", "id": id, "result": result }));
        match message["method"].as_str() {
            Some("initialize") => {
                let version = std::env::var(VERSION).unwrap_or("2.6.7".into());
                answer(json!({ "protocolVersion": 1, "agentInfo": { "version": version } }));
            }
            Some("session/new") => answer(json!({ "sessionId": TALK })),
            Some("session/load") if std::env::var_os(FORGETS).is_some() => {
                let error = json!({ "code": -32602, "message": "Session not found" });
                say(&json!({ "jsonrpc": "2.0", "id": id, "error": error }));
            }
            Some("session/load") => {
                let asked = json!({ "type": "text", "text": "по-ранен въпрос" });
                update(&json!({ "sessionUpdate": "user_message_chunk", "content": asked }));
                speak("по-ранен отговор");
                answer(json!({}));
            }
            Some("session/resume") => {
                wait(std::env::var(SLOW).ok().and_then(|ms| ms.parse().ok()).unwrap_or(0));
                answer(json!({}));
            }
            Some("session/prompt") => {
                let text = params["prompt"][0]["text"].as_str().unwrap_or_default().to_owned();
                let play = Arc::clone(&play);
                thread::spawn(move || {
                    let end = play.turn(&text);
                    let result = match end {
                        "refused" => {
                            json!({ "error": { "code": -32603, "message": "the service refused" } })
                        }
                        end => json!({ "result": { "stopReason": end } }),
                    };
                    let mut all = json!({ "jsonrpc": "2.0", "id": id });
                    if let (Some(all), Some(result)) = (all.as_object_mut(), result.as_object()) {
                        all.extend(result.clone());
                    }
                    say(&all);
                });
            }
            // The answer of the person.
            None => {
                let waits = id.as_u64().and_then(|id| play.asked.lock().unwrap().remove(&id));
                if let Some(waits) = waits {
                    let yes = message["result"]["outcome"]["optionId"] == "once";
                    let _ = waits.send(yes);
                }
            }
            _ => {}
        }
    }
}
