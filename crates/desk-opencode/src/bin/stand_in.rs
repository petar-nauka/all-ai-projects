//! Plays `opencode acp` for the tests. What it does is said by the text of the message.

use serde_json::{Value, json};
use std::io::{BufRead, Read, Write, stdin, stdout};
use std::net::TcpStream;
use std::path::PathBuf;

fn say(message: &Value) {
    let mut out = stdout().lock();
    writeln!(out, "{message}").and_then(|()| out.flush()).unwrap();
}

fn update(update: &Value) {
    let params = json!({ "sessionId": "talk-1", "update": update });
    say(&json!({ "jsonrpc": "2.0", "method": "session/update", "params": params }));
}

fn text(kind: &str, text: &str) {
    update(&json!({ "sessionUpdate": kind, "content": { "type": "text", "text": text } }));
}

/// The first line of what the relay answers.
fn ask_the_model(conversation: &str) -> String {
    whole_answer(conversation).lines().next().unwrap_or_default().into()
}

fn settings() -> Value {
    let folder = PathBuf::from(std::env::var_os("OPENCODE_CONFIG_DIR").unwrap());
    let settings = std::fs::read(folder.join("opencode.json")).unwrap();
    serde_json::from_slice(&settings).unwrap()
}

/// Asks the relay as the real one does, with what stands in the settings.
fn whole_answer(conversation: &str) -> String {
    let settings = settings();
    let to = &settings["providers"]["desk-ollama"]["settings"];
    let address = to["baseURL"].as_str().unwrap();
    let host = address.strip_prefix("http://").unwrap().strip_suffix("/v1").unwrap();
    let word = to["apiKey"].as_str().unwrap();
    let body = r#"{"model":"made-up","messages":[]}"#;
    let mut stream = TcpStream::connect(host).unwrap();
    let length = body.len();
    let named = match conversation {
        "" => String::new(),
        id => format!("x-opencode-session-id: {id}\r\n"),
    };
    write!(stream, "POST /v1/chat/completions HTTP/1.1\r\nHost: {host}\r\nAuthorization: Bearer {word}\r\n{named}Content-Length: {length}\r\n\r\n{body}").unwrap();
    let mut answer = String::new();
    let _ = stream.read_to_string(&mut answer);
    answer
}

fn main() {
    let mut turn = Value::Null;
    let end = |id: &Value, why: &str| {
        say(&json!({ "jsonrpc": "2.0", "id": id, "result": { "stopReason": why } }));
    };
    for line in stdin().lock().lines() {
        let message: Value = serde_json::from_str(&line.unwrap()).unwrap();
        let (id, params) = (&message["id"], &message["params"]);
        let answer = |result: Value| say(&json!({ "jsonrpc": "2.0", "id": id, "result": result }));
        match message["method"].as_str() {
            Some("initialize") => {
                let version = std::env::var("STAND_IN_VERSION").unwrap_or("2.6.7".into());
                answer(json!({ "protocolVersion": 1, "agentInfo": { "version": version } }));
            }
            Some("session/new") => {
                text("agent_message_chunk", &ask_the_model("talk-1"));
                answer(json!({ "sessionId": "talk-1" }));
            }
            Some("session/load") => {
                text("user_message_chunk", "earlier");
                answer(json!({}));
            }
            Some("session/resume") => answer(json!({})),
            Some("session/prompt") => {
                turn = id.clone();
                match params["prompt"][0]["text"].as_str().unwrap() {
                    "hello" => {
                        text("agent_message_chunk", "здравей");
                        end(id, "end_turn");
                    }
                    "model" => {
                        text("agent_message_chunk", &ask_the_model("talk-1"));
                        end(id, "end_turn");
                    }
                    "whole" => {
                        text("agent_message_chunk", &whole_answer("talk-1"));
                        end(id, "end_turn");
                    }
                    "nameless" => {
                        text("agent_message_chunk", &ask_the_model(""));
                        end(id, "end_turn");
                    }
                    "stray" => {
                        text("agent_message_chunk", &ask_the_model("talk-2"));
                        std::thread::sleep(std::time::Duration::from_secs(9));
                    }
                    // What its settings name to be read with the rules of the project, the last of them.
                    "told" => {
                        let all = settings()["instructions"].clone();
                        let last = all.as_array().unwrap().last().and_then(Value::as_str);
                        let told = last.map(|path| std::fs::read_to_string(path).unwrap());
                        let set = std::env::var("FOR_THIS_RUN").unwrap_or_default();
                        text(
                            "agent_message_chunk",
                            &format!("{set}: {}", told.unwrap_or_default()),
                        );
                        end(id, "end_turn");
                    }
                    "where" => {
                        let here = std::env::current_dir().unwrap();
                        let all: Vec<_> =
                            std::env::vars().map(|(n, v)| format!("{n}={v}")).collect();
                        text(
                            "agent_message_chunk",
                            &format!("{}\n{}", here.display(), all.join("\n")),
                        );
                        end(id, "end_turn");
                    }
                    "ask" => say(&json!({
                        "jsonrpc": "2.0", "id": 0, "method": "session/request_permission",
                        "params": { "sessionId": "talk-1", "toolCall": {
                            "toolCallId": "c1", "name": "shell", "title": "dir", "kind": "execute", "rawInput": { "command": "dir" },
                            "_meta": { "opencode/child-session": { "id": "h1", "title": "помощник" } },
                        }},
                    })),
                    "own" => say(&json!({
                        "jsonrpc": "2.0", "id": 0, "method": "session/request_permission",
                        "params": { "sessionId": "talk-1", "toolCall": {
                            "toolCallId": "c1", "name": "shell", "title": "dir", "kind": "execute", "rawInput": { "command": "dir" },
                        }},
                    })),
                    "search" => say(&json!({
                        "jsonrpc": "2.0", "id": 0, "method": "session/request_permission",
                        "params": { "sessionId": "talk-1", "toolCall": {
                            "toolCallId": "c1", "name": "grep", "title": "x", "kind": "search", "rawInput": { "pattern": "x" },
                        }},
                    })),
                    // It starts something that goes on, and does not listen to a stop.
                    #[expect(clippy::zombie_processes, reason = "it is to be left behind")]
                    "hang" | "leave" => {
                        let mut ping = std::process::Command::new(r"C:\Windows\System32\PING.EXE");
                        ping.args(["-n", "60", "127.0.0.1"]).stdout(std::process::Stdio::null());
                        ping.spawn().unwrap();
                        if params["prompt"][0]["text"] == "leave" {
                            end(id, "end_turn");
                        }
                    }
                    "helper" => {
                        let child = |event: Value| {
                            let mut all = json!({ "childSessionId": "h1", "title": "помощник" });
                            all.as_object_mut().unwrap().extend(event.as_object().unwrap().clone());
                            let method = "opencode/session/child_update";
                            say(&json!({ "jsonrpc": "2.0", "method": method, "params": all }));
                        };
                        child(json!({ "type": "status", "status": "running" }));
                        end(id, "end_turn");
                        std::thread::sleep(std::time::Duration::from_secs(4));
                        let meta = json!({ "opencode/child-session": { "id": "h1", "title": "помощник" } });
                        child(json!({ "type": "update", "update": {
                            "sessionUpdate": "tool_call", "toolCallId": "h1:c1", "title": "dir", "_meta": meta,
                        }}));
                        child(json!({ "type": "status", "status": "completed" }));
                    }
                    "die" => {
                        eprintln!("last words");
                        std::process::exit(3);
                    }
                    other => panic!("{other}"),
                }
            }
            // The answer of the person.
            None if id == 0 => {
                let yes = message["result"]["outcome"]["optionId"] == "once";
                end(&turn, if yes { "end_turn" } else { "cancelled" });
            }
            _ => {}
        }
    }
}
