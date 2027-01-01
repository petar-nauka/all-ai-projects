//! The request to Ollama Cloud and what comes back. The form of both was read on 2026-12-31:
//! <https://docs.ollama.com/api/chat>, <https://docs.ollama.com/api/errors> and
//! <https://docs.ollama.com/api/balance>.
use crate::prices::Model;
use desk_web::{End, Patience, Request, Server, ask};
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;

pub const OLLAMA: Server = Server::Web("ollama.com");
/// Two minutes without a word, or nine in all.
pub const PATIENCE: Patience =
    Patience { step: Duration::from_secs(2 * 60), all: Duration::from_secs(9 * 60) };
/// For the question how much is left of the plan.
const SHORT: Patience = Patience { step: Duration::from_secs(10), all: Duration::from_secs(20) };
const NAME: &str = "Project-Desk";
/// A line longer than this is no answer, and neither is a text.
const LONGEST_LINE: usize = 1024 * 1024;
const LONGEST_ANSWER: usize = 4 * 1024 * 1024;
/// So much is told of why the service refused.
const LONGEST_WORDS: usize = 400;

pub struct Task<'a> {
    pub model: &'static Model,
    pub text: &'a str,
    /// The most tokens of the answer, thinking with them.
    pub most: u32,
    /// Whether the model may think first, as it does by itself. Without it many do small tasks as well,
    /// and none spends all of `most` before the first word.
    pub think: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Came {
    pub ended: Ended,
    /// What the service counted, by its last word. Nothing when there was none, and also for a zero.
    pub into: Option<u64>,
    pub out: Option<u64>,
    /// The model thought. When no text came, that is where the tokens went.
    pub thought: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Ended {
    Whole,
    /// All of `most` was used.
    AtMost,
    /// Without the last word that every whole answer has, or with one that says something else.
    Cut,
    /// The service said in the middle that it cannot go on.
    Failed(String),
    /// What came is no answer of this service.
    Strange,
    /// It was silent for too long, or it took too long in all.
    Late,
    /// Nobody waits for it any more.
    Stopped,
    /// Another status than 200, and the words of the service.
    Refused(u32, String),
    /// Nothing has left the computer.
    NotSent,
}

/// One line of the answer.
#[derive(Deserialize)]
struct Said {
    message: Option<Message>,
    #[serde(default)]
    done: bool,
    done_reason: Option<String>,
    prompt_eval_count: Option<u64>,
    eval_count: Option<u64>,
    error: Option<Value>,
}

#[derive(Deserialize)]
struct Message {
    #[serde(default)]
    content: Option<String>,
    #[serde(default)]
    thinking: Option<String>,
}

/// Sends once and waits. `stop` is asked while it waits, `give` gets the text as it comes. The key goes
/// to the server and nowhere else; what the service says is not looked through for it.
pub fn send(
    server: Server,
    key: &str,
    task: &Task,
    patience: Patience,
    stop: &dyn Fn() -> bool,
    give: &mut dyn FnMut(&str),
) -> Came {
    let mut body = json!({
        "model": task.model.name,
        "stream": true,
        "options": { "num_predict": task.most, "temperature": 0.2 },
        "messages": [{ "role": "user", "content": task.text }],
    });
    if !task.think {
        body["think"] = json!(false);
    }
    let body = body.to_string();
    let request = Request {
        name: NAME,
        path: "/api/chat",
        headers: &[("Content-Type", "application/json")],
        key: Some(key),
        body: Some(body.as_bytes()),
    };
    let mut reader = Reader::default();
    let mut refused = Vec::new();
    let answer = ask(server, &request, patience, stop, &mut |status, piece| {
        if status == 200 {
            reader.put(piece, give)
        } else {
            refused.extend_from_slice(piece);
            refused.len() < LONGEST_LINE
        }
    });
    let ended = match (answer.end, answer.status) {
        (End::Stopped, _) if reader.ended.is_none() => Ended::Stopped,
        (End::NotSent, _) => Ended::NotSent,
        (_, Some(status)) if status != 200 => Ended::Refused(status, words(&refused)),
        (End::Late, _) => reader.ended.take().unwrap_or(Ended::Late),
        _ => {
            reader.finish(give);
            reader.ended.take().unwrap_or(Ended::Cut)
        }
    };
    Came { ended, into: reader.into, out: reader.out, thought: reader.thought }
}

/// Puts the lines together from the pieces.
#[derive(Default)]
struct Reader {
    line: Vec<u8>,
    length: usize,
    ended: Option<Ended>,
    into: Option<u64>,
    out: Option<u64>,
    thought: bool,
}

impl Reader {
    /// Whether more is wanted.
    fn put(&mut self, piece: &[u8], give: &mut dyn FnMut(&str)) -> bool {
        for part in piece.split_inclusive(|byte| *byte == b'\n') {
            self.line.extend_from_slice(part);
            if part.ends_with(b"\n") {
                self.finish(give);
            } else if self.line.len() > LONGEST_LINE {
                self.ended = Some(Ended::Strange);
            }
            if self.ended.is_some() {
                return false;
            }
        }
        true
    }

    /// Reads the line that is there. The last one may have no end.
    fn finish(&mut self, give: &mut dyn FnMut(&str)) {
        let line = std::mem::take(&mut self.line);
        if self.ended.is_some() || line.trim_ascii().is_empty() {
            return;
        }
        let Ok(said) = serde_json::from_slice::<Said>(&line) else {
            self.ended = Some(Ended::Strange);
            return;
        };
        if let Some(error) = said.error {
            self.ended = Some(Ended::Failed(readable(error.as_str().unwrap_or_default())));
            return;
        }
        if let Some(message) = said.message {
            self.thought |= message.thinking.is_some_and(|text| !text.is_empty());
            let text = message.content.unwrap_or_default();
            self.length += text.len();
            if self.length > LONGEST_ANSWER {
                self.ended = Some(Ended::Strange);
                return;
            }
            // Only a text: an order for a terminal has no business in it.
            let text: String =
                text.chars().filter(|c| !c.is_control() || "\n\t".contains(*c)).collect();
            if !text.is_empty() {
                give(&text);
            }
        }
        if said.done {
            self.into = said.prompt_eval_count.filter(|count| *count > 0);
            self.out = said.eval_count.filter(|count| *count > 0);
            self.ended = Some(match said.done_reason.as_deref() {
                Some("stop") => Ended::Whole,
                Some("length") => Ended::AtMost,
                _ => Ended::Cut,
            });
        }
    }
}

/// Why it was refused, from `{"error": "…"}` or from a text.
fn words(body: &[u8]) -> String {
    let said = serde_json::from_slice::<Value>(body).ok();
    let error = said.as_ref().and_then(|said| said["error"].as_str());
    match error {
        Some(error) => readable(error),
        None => readable(&String::from_utf8_lossy(body)),
    }
}

/// In one line and not too long.
fn readable(text: &str) -> String {
    let text: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(LONGEST_WORDS).collect()
}

/// How much is left of what the plan of the account includes, in percent, or a number of the service
/// for why it was not told: 0 when there was no answer that can be read. The service lets it be asked
/// ten times a minute.
pub fn left_of_plan(server: Server, key: &str, stop: &dyn Fn() -> bool) -> Result<f64, u32> {
    let request =
        Request { name: NAME, path: "/api/balance", headers: &[], key: Some(key), body: None };
    let mut body = Vec::new();
    let answer = ask(server, &request, SHORT, stop, &mut |_, piece| {
        body.extend_from_slice(piece);
        body.len() < LONGEST_LINE
    });
    match answer.status {
        Some(200) if answer.end == End::Whole => percent(&body).ok_or(0),
        Some(200) | None => Err(0),
        Some(other) => Err(other),
    }
}

/// There are two forms: with credits it is a sum of dollars, in the older plans two parts, and there the
/// smaller one counts.
fn percent(body: &[u8]) -> Option<f64> {
    let said: Value = serde_json::from_slice(body).ok()?;
    let included = &said["included"];
    let part = |name: &str| included[name]["remaining_percent"].as_f64();
    let credits = || {
        let all = included["allowance_usd"].as_f64().filter(|all| *all > 0.0)?;
        Some(included["balance_usd"].as_f64()? / all * 100.0)
    };
    let left = match (included["session"].is_null(), included["weekly"].is_null()) {
        (true, true) => credits()?,
        (false, true) => part("session")?,
        (true, false) => part("weekly")?,
        (false, false) => part("session")?.min(part("weekly")?),
    };
    left.is_finite().then_some(left)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_left_is_read_in_both_forms_and_guessed_in_none() {
        for (body, left) in [
            (
                r#"{"included":{"balance_usd":72.5,"allowance_usd":100},"purchased":{"balance_usd":25}}"#,
                Some(72.5),
            ),
            (
                r#"{"included":{"session":{"remaining_percent":99.6},"weekly":{"remaining_percent":83.9}}}"#,
                Some(83.9),
            ),
            (r#"{"included":{"weekly":{"remaining_percent":12}}}"#, Some(12.0)),
            (r#"{"included":{"session":{"remaining_percent":99.6},"weekly":{}}}"#, None),
            (r#"{"included":{"balance_usd":0,"allowance_usd":0}}"#, None),
            (r#"{"included":{"balance_usd":"5","allowance_usd":10}}"#, None),
            (r#"{"purchased":{"balance_usd":25}}"#, None),
            ("[]", None),
            ("", None),
        ] {
            assert_eq!(percent(body.as_bytes()), left, "{body}");
        }
    }

    #[test]
    fn the_words_of_a_refusal_are_one_short_line() {
        assert_eq!(words(b"{\"error\":\"no\\r\\n\\u001b[31m such  model\"}"), "no [31m such model");
        assert_eq!(words(b"<html>\n<b>Bad</b>"), "<html> <b>Bad</b>");
        assert_eq!(words("я".repeat(900).as_bytes()).chars().count(), 400);
        assert_eq!(words(b""), "");
    }
}
