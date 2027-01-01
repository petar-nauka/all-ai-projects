//! As `desk-claude-stand-in.exe`, the only program that the window of a trial starts for a
//! conversation with Claude Code: it gives the place to the stand-in of the library
//! `desk-claude`, which lies beside it as `desk-claude-plays.exe`.
//!
//! The modes of that one are the words of `stand-in.txt` in the folder of the account. A turn
//! that is one word of `answers.rs` becomes its play `say`, which repeats what is written here
//! into `say.jsonl`.

use crate::answers;
use serde_json::{Value, json};
use std::ffi::OsString;
use std::io::{BufRead, Write};
use std::path::Path;
use std::process::{Command, Stdio};

const PLAYS: &str = "desk-claude-plays.exe";

pub fn is_asked() -> bool {
    let me = std::env::current_exe().unwrap_or_default();
    me.file_stem()
        .is_some_and(|name| name.eq_ignore_ascii_case("desk-claude-stand-in"))
}

/// Ends when the stand-in ends, with the same code.
pub fn play() -> Result<i32, Box<dyn std::error::Error>> {
    let home = std::env::var_os("CLAUDE_CONFIG_DIR").ok_or("CLAUDE_CONFIG_DIR is not set")?;
    let home = Path::new(&home).to_path_buf();
    let modes = std::fs::read_to_string(home.join("stand-in.txt")).unwrap_or_default();
    let given: Vec<OsString> = std::env::args_os().skip(1).collect();
    let mut plays = Command::new(std::env::current_exe()?.with_file_name(PLAYS))
        .args(modes.split_whitespace())
        .args(given)
        .stdin(Stdio::piped())
        .spawn()?;
    let mut to_it = plays.stdin.take().ok_or("the stand-in has no input")?;
    // It can end by itself, and nobody closes the input of this one then.
    std::thread::spawn(move || -> Result<(), std::io::Error> {
        for line in std::io::stdin().lock().lines() {
            let mut line = line?;
            if let Some((said, message)) = said_as(&line) {
                std::fs::write(home.join("say.jsonl"), said)?;
                line = message;
            }
            writeln!(to_it, "{line}")?;
            to_it.flush()?;
        }
        Ok(())
    });
    Ok(plays.wait()?.code().unwrap_or(1))
}

/// For a message that is one word of `answers.rs`: the line that answers it, and the message
/// that asks for that line. Anything else goes on as it came.
fn said_as(line: &str) -> Option<(String, String)> {
    let mut message: Value = serde_json::from_str(line).ok()?;
    if message["type"] != "user" {
        return None;
    }
    let content = &message["message"]["content"];
    let text = match content.as_array().map(Vec::as_slice) {
        Some([one]) => one["text"].as_str(),
        Some(_) => None,
        None => content.as_str(),
    };
    let answer = answers::answer(text?.trim())?;
    let said = json!({ "type": "assistant", "parent_tool_use_id": null, "message": { "id": "m1",
        "role": "assistant", "model": "stand-in", "content": [{ "type": "text", "text": answer }] } });
    message["message"]["content"] = "say".into();
    Some((format!("{said}\n"), message.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_of_the_tasks_is_answered_with_its_text() {
        let whole = json!({ "type": "user", "uuid": "u1", "parent_tool_use_id": null,
            "message": { "role": "user", "content": [{ "type": "text", "text": " result\n" }] } });
        let short = json!({ "type": "user", "uuid": "u1", "parent_tool_use_id": null,
            "message": { "role": "user", "content": "result" } });
        for message in [whole, short] {
            let (said, asks) = said_as(&message.to_string()).unwrap();
            assert!(said.ends_with('\n'));
            let said: Value = serde_json::from_str(&said).unwrap();
            let text = &said["message"]["content"][0]["text"];
            assert_eq!(text.as_str(), answers::answer("result").as_deref());
            let asks: Value = serde_json::from_str(&asks).unwrap();
            assert_eq!(
                (&asks["uuid"], &asks["type"]),
                (&json!("u1"), &json!("user"))
            );
            assert_eq!(asks["message"]["content"], "say");
        }
    }

    #[test]
    fn all_other_lines_go_on_as_they_came() {
        for line in [
            r#"{"type":"user","message":{"role":"user","content":"allow"}}"#,
            r#"{"type":"user","message":{"role":"user","content":[{"type":"text","text":"result"},{"type":"image"}]}}"#,
            r#"{"type":"control_response","response":{"content":"result"}}"#,
            "not a line of it",
        ] {
            assert_eq!(said_as(line), None, "{line}");
        }
    }
}
