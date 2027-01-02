//! What comes back: the count is read, and the program gets only what was looked at. A call of a tool is
//! kept until it is whole and goes on when it names no place on the network and no unclear folder.

use crate::{places, win};
use serde_json::{Value, json};
use std::mem::take;

/// The longest line of an answer that is looked at.
const LONGEST_LINE: usize = 4 * 1024 * 1024;
/// So much of what the service says about a refusal is given on.
const LONGEST_REASON: usize = 1_000;

/// Why the program did not get all of an answer. In its place the model reads a plain word, and the turn
/// ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Held {
    /// A call of a tool named this place on the network. Windows would connect to it before a question.
    Network(String),
    /// A path that is not plainly on this computer, or a command that changes the folder and is not written
    /// plainly: it can be such a place.
    Unclear(String),
    /// It came in a form that could not be looked through.
    NotUnderstood,
}

impl Held {
    /// For the model. They stand in the conversation as its own words, so a window can know them by
    /// this and say it in the language of its user.
    pub const WORDS: [&str; 3] = [
        "[The window held this back and nothing was run: it names a place on the network, a path that begins with two slashes. Windows would connect to it before the user is asked. Go on without it. If the user needs that file, ask for a copy inside the project.]",
        "[The window held the rest of this answer back and nothing of it was run: it came in a form that could not be checked.]",
        "[The window held this back and nothing was run: a path in it, or the folder after cd, is not written plainly, so it could not be checked before the user is asked. Write the path as it is: relative, or from a letter of a drive. After cd at most one pair of quotes around it, and no variables, brackets or other signs of the shell.]",
    ];

    pub(crate) fn said(&self) -> &'static str {
        Self::WORDS[match self {
            Self::Network(_) => 0,
            Self::NotUnderstood => 1,
            Self::Unclear(_) => 2,
        }]
    }
}

struct Call {
    index: Option<u64>,
    id: String,
    name: String,
    text: String,
}

/// Looks through an answer that comes in pieces.
pub struct Reader<'a> {
    /// No line that holds it goes on.
    key: &'a str,
    /// The drive of the project. It may be one on the network: the user opened it himself.
    drive: Option<char>,
    line: Vec<u8>,
    /// A line that is too long is not kept; its end is waited for.
    skips: bool,
    calls: Vec<Call>,
    /// The calls went on. By OpenCode none may come after that.
    given: bool,
    out: Vec<u8>,
    pub held: Option<Held>,
    pub count: Option<(u64, u64)>,
    /// The service said that this is all.
    pub whole: bool,
    /// It failed in the middle of an answer that had begun well, and with which number.
    pub refused: Option<u32>,
}

impl<'a> Reader<'a> {
    pub fn new(key: &'a str, drive: Option<char>) -> Self {
        Self {
            key,
            drive: drive.map(|drive| drive.to_ascii_lowercase()),
            line: vec![],
            skips: false,
            calls: vec![],
            given: false,
            out: vec![],
            held: None,
            count: None,
            whole: false,
            refused: None,
        }
    }

    /// Gives what may go on to the program now: whole lines, or nothing yet.
    pub fn put(&mut self, piece: &[u8]) -> Vec<u8> {
        for part in piece.split_inclusive(|byte| *byte == b'\n') {
            if self.line.len() + part.len() > LONGEST_LINE {
                self.line.clear();
                self.skips = true;
            }
            if !self.skips {
                self.line.extend_from_slice(part);
            }
            if part.ends_with(b"\n") {
                self.line_ends();
            }
        }
        take(&mut self.out)
    }

    /// The last line may have no end.
    pub fn finish(&mut self) -> Vec<u8> {
        self.line_ends();
        take(&mut self.out)
    }

    fn line_ends(&mut self) {
        let line = take(&mut self.line);
        if take(&mut self.skips) {
            return self.hold(Held::NotUnderstood);
        }
        // Only what says something goes on: names of events and remarks are not needed.
        let Some(said) = line.trim_ascii_end().strip_prefix(b"data:") else { return };
        let said = said.trim_ascii();
        // OpenCode drops these as well: some services send them as a sign that they still work.
        if said.is_empty() || said == b"null" || said == b": keepalive" {
            return;
        }
        if said == b"[DONE]" {
            self.whole = true;
            // One that never said why it ended.
            self.calls_end();
            return self.pass(said);
        }
        // For the program a line ends there too, and it would read another one than we do.
        let has_ends = said.contains(&b'\r');
        let read =
            serde_json::from_slice::<Value>(said).ok().filter(|v| v.is_object() && !has_ends);
        let Some(mut all) = read else { return self.hold(Held::NotUnderstood) };
        let number = |name: &str| all["usage"][name].as_u64();
        // A count of nothing is none: the question alone has tokens.
        if let (Some(into @ 1..), Some(out)) =
            (number("prompt_tokens"), number("completion_tokens"))
        {
            self.count = Some((into, out));
        }
        if !all["error"].is_null() {
            return self.fails(&all);
        }
        let Some((ends, had_calls)) = self.take_calls(&mut all) else {
            self.hold(Held::NotUnderstood);
            return self.only_count(all);
        };
        if ends {
            self.calls_end();
        }
        if self.held.is_some() {
            self.only_count(all);
        } else if had_calls {
            self.pass(all.to_string().as_bytes());
        } else {
            self.pass(said);
        }
    }

    /// The status was good, and then the service broke off with an error in the answer itself, as
    /// OpenRouter does. What was asked for until then is not run, and the program hears of the failure
    /// alone, so that the turn does not count as done.
    fn fails(&mut self, all: &Value) {
        self.calls.clear();
        let error = &all["error"];
        let number = error["code"].as_u64().or_else(|| error["code"].as_str()?.parse().ok());
        let number = number.and_then(|n| u32::try_from(n).ok());
        self.refused = Some(number.filter(|n| (400..600).contains(n)).unwrap_or(502));
        let why = reason(all.to_string().as_bytes(), self.key);
        self.pass(json!({ "error": { "message": why } }).to_string().as_bytes());
        self.given = true;
    }

    /// Takes the calls out. Whether the answer ends with this, and whether there were any; `None` for a
    /// form that is not known.
    fn take_calls(&mut self, all: &mut Value) -> Option<(bool, bool)> {
        let (mut ends, mut had) = (false, false);
        let choices = all.get_mut("choices").and_then(Value::as_array_mut);
        for (at, choice) in choices.into_iter().flatten().enumerate() {
            let delta = choice.get_mut("delta").and_then(Value::as_object_mut);
            let calls = delta.and_then(|delta| delta.remove("tool_calls"));
            if let Some(calls) = calls.filter(|calls| !calls.is_null()) {
                had = true;
                // The program looks only at the first.
                if at == 0 && !self.given {
                    self.join(calls.as_array()?)?;
                }
            }
            let why = choice["finish_reason"].as_str().unwrap_or_default();
            ends |= at == 0 && !why.is_empty();
            // Broken off: OpenCode runs none of its calls, and the last one may have no end.
            if at == 0 && matches!(why, "length" | "content_filter") {
                self.calls.clear();
            }
        }
        Some((ends, had))
    }

    fn join(&mut self, new: &[Value]) -> Option<()> {
        for (position, one) in new.iter().enumerate() {
            let word = |value: &Value| match value {
                Value::Null => Some(String::new()),
                Value::String(text) => Some(text.clone()),
                _ => None,
            };
            if !one.get("custom").is_none_or(Value::is_null) {
                return None;
            }
            let (id, name) = (word(&one["id"])?, word(&one["function"]["name"])?);
            let text = word(&one["function"]["arguments"])?;
            let index = one["index"].as_u64().or((new.len() > 1).then_some(position as u64));
            let of_index = self.calls.iter().rposition(|c| index.is_some() && c.index == index);
            let at = if id.is_empty() {
                of_index.or(self.calls.len().checked_sub(1).filter(|_| index.is_none()))
            } else {
                // Ollama gives several calls one index, each with an id of its own.
                let same = self.calls.iter().position(|call| call.id == id);
                same.or(of_index.filter(|at| self.calls[*at].id.is_empty()))
            };
            let at = at.unwrap_or_else(|| {
                self.calls.push(Call {
                    index,
                    id: String::new(),
                    name: String::new(),
                    text: String::new(),
                });
                self.calls.len() - 1
            });
            let call = &mut self.calls[at];
            if call.id.is_empty() {
                call.id = id;
            }
            if call.name.is_empty() {
                call.name = name;
            }
            call.text.push_str(&text);
        }
        Some(())
    }

    /// All calls are whole: they go on together, or none does.
    fn calls_end(&mut self) {
        if self.given || self.held.is_some() {
            return;
        }
        let calls = take(&mut self.calls);
        let far = |drive: char| Some(drive) != self.drive && win::is_far(drive);
        // JSON of OpenCode is more than JSON here: half a sign, or a list 200 deep. What cannot be read
        // here is not known, so it does not go on. Nothing at all is an empty object for it.
        let place = |call: &Call| match serde_json::from_str(&call.text) {
            Ok(Value::Object(given)) => places::network(&call.name, &given, &far),
            _ => (!call.text.is_empty()).then_some(Held::NotUnderstood),
        };
        if let Some(why) = calls.iter().find_map(place) {
            return self.hold(why);
        }
        if calls.is_empty() {
            self.given = true;
            return;
        }
        let calls: Vec<_> = calls
            .into_iter()
            .enumerate()
            .map(|(index, Call { id, name, text, .. })| {
                json!({ "index": index, "id": id, "type": "function", "function": { "name": name, "arguments": text } })
            })
            .collect();
        let all = json!({ "choices": [{ "index": 0, "delta": { "tool_calls": calls }, "finish_reason": null }] });
        self.pass(all.to_string().as_bytes());
        // Only now: when it holds the key, the program is still told why nothing came.
        self.given = true;
    }

    fn hold(&mut self, why: Held) {
        // After the end nothing more is said to the program.
        if self.held.is_none() && !self.given {
            self.out.extend(said(why.said()));
        }
        self.held.get_or_insert(why);
    }

    /// What goes on of an answer that is held back.
    fn only_count(&mut self, mut all: Value) {
        if all["usage"].is_object() {
            all = json!({ "choices": [], "usage": all["usage"].take() });
            self.pass(all.to_string().as_bytes());
        }
    }

    fn pass(&mut self, said: &[u8]) {
        if has(said, self.key) {
            return self.hold(Held::NotUnderstood);
        }
        self.out.extend_from_slice(b"data: ");
        self.out.extend_from_slice(said);
        self.out.extend_from_slice(b"\n\n");
    }
}

/// A piece of an answer that says these words and ends it.
fn said(words: &str) -> Vec<u8> {
    let choice = json!({ "index": 0, "delta": { "role": "assistant", "content": words }, "finish_reason": "stop" });
    format!("data: {}\n\n", json!({ "choices": [choice] })).into_bytes()
}

/// The words of the service about a refusal, without the key and without the rest of what it sent.
pub fn reason(body: &[u8], key: &str) -> String {
    let own = || "the service gave no reason".to_owned();
    let Ok(all) = serde_json::from_slice::<Value>(body) else { return own() };
    let said = [&all["error"]["message"], &all["error"], &all["message"]];
    let Some(said) = said.into_iter().find_map(Value::as_str) else { return own() };
    if has(body, key) || has(said.as_bytes(), key) {
        return "the service refused, and its words hold the key".into();
    }
    said.chars().filter(|c| !c.is_control()).take(LONGEST_REASON).collect()
}

/// A service can show only a part of the key: half of it is too much as well.
fn has(text: &[u8], key: &str) -> bool {
    let half = key.as_bytes().chunks(key.len().div_ceil(2).max(8));
    let mut parts = half.filter(|part| part.len() >= 8);
    parts.any(|part| text.windows(part.len()).any(|window| window == part))
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "sk-made-up-KEY-222";

    fn read(answer: &str, size: usize) -> (String, Option<Held>, Option<(u64, u64)>) {
        let mut reader = Reader::new(KEY, None);
        let mut out = vec![];
        answer.as_bytes().chunks(size).for_each(|piece| out.extend(reader.put(piece)));
        out.extend(reader.finish());
        (String::from_utf8(out).unwrap(), reader.held, reader.count)
    }

    fn line(delta: &Value, ends: Option<&str>) -> String {
        let all = json!({ "choices": [{ "index": 0, "delta": delta, "finish_reason": ends }] });
        format!("data: {all}\n\n")
    }

    fn call(name: &str, given: &str) -> Value {
        json!({ "tool_calls": [{ "index": 0, "id": "c1", "type": "function", "function": { "name": name, "arguments": given } }] })
    }

    const REST: &str = "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":7,\"completion_tokens\":3}}\n\ndata: [DONE]\n\n";

    #[test]
    fn a_call_to_the_network_does_not_reach_the_program() {
        let answer = line(&json!({ "content": "Чета" }), None)
            + &line(&call("read", r#"{"path":"\\\\host\\share\\x"}"#), None)
            + &line(&json!({}), Some("tool_calls"))
            + REST;
        for size in [1, 7, answer.len()] {
            let (out, held, count) = read(&answer, size);
            assert_eq!(held, Some(Held::Network(r"\\host\share\x".into())));
            assert!(!out.contains("host") && !out.contains("tool_calls"), "{out}");
            assert!(out.contains("Чета") && out.contains("held this back"), "{out}");
            assert_eq!(out.matches("\"stop\"").count(), 1, "{out}");
            // The count and the end still go on.
            assert!(out.contains("usage") && out.ends_with("data: [DONE]\n\n"), "{out}");
            assert_eq!(count, Some((7, 3)));
        }
    }

    #[test]
    fn it_is_found_when_the_call_comes_in_pieces() {
        let first = call("read", "{\"path\":\"\\");
        let mut answer = line(&first, None);
        for text in ["\\", "\\\\ho", "st\\\\", "a\"}"] {
            let more = json!({ "tool_calls": [{ "index": 0, "function": { "arguments": text } }] });
            answer += &line(&more, None);
        }
        // The end can come with the last piece, or not at all.
        for end in [line(&json!({}), Some("tool_calls")), String::new()] {
            let (out, held, _) = read(&(answer.clone() + &end + REST), 5);
            assert_eq!(held, Some(Held::Network(r"\\host\a".into())), "{out}");
            assert!(!out.contains("tool_calls"), "{out}");
        }
        // Broken off before its end: nothing of it went on.
        let (out, held, _) = read(&answer, 5);
        assert!(held.is_none() && !out.contains("arguments"), "{out}");
    }

    #[test]
    fn of_several_calls_one_is_enough() {
        let good = json!({ "index": 0, "id": "c1", "function": { "name": "read", "arguments": "{\"path\":\"a\"}" } });
        let bad = json!({ "index": 0, "id": "c2", "function": { "name": "read", "arguments": "{\"path\":\"//h/a\"}" } });
        let both = line(&json!({ "tool_calls": [good.clone(), bad.clone()] }), Some("tool_calls"));
        let apart = line(&json!({ "tool_calls": [good] }), None)
            + &line(&json!({ "tool_calls": [bad] }), Some("tool_calls"));
        for answer in [both, apart] {
            let (out, held, _) = read(&(answer + REST), 9);
            assert_eq!(held, Some(Held::Network("//h/a".into())));
            assert!(!out.contains("tool_calls"), "{out}");
        }
    }

    /// Ollama gives all calls one index.
    #[test]
    fn good_calls_come_whole_and_each_apart() {
        let one = |id: &str, path: &str| {
            let given = json!({ "path": path }).to_string();
            json!({ "index": 0, "id": id, "function": { "name": "read", "arguments": given } })
        };
        let answer = line(&json!({ "tool_calls": [one("c1", "a")] }), None)
            + &line(&json!({ "tool_calls": [one("c2", "C:\\b")] }), None)
            + &line(&json!({ "content": "после" }), Some("tool_calls"))
            + REST;
        let (out, held, _) = read(&answer, 11);
        assert_eq!(held, None);
        let lines: Vec<Value> = out
            .lines()
            .filter_map(|l| serde_json::from_str(l.strip_prefix("data: ")?).ok())
            .collect();
        let calls: Vec<_> =
            lines.iter().filter(|l| l["choices"][0]["delta"].get("tool_calls").is_some()).collect();
        assert_eq!(calls.len(), 1, "{out}");
        let calls = calls[0]["choices"][0]["delta"]["tool_calls"].as_array().unwrap();
        let has = |at: usize| {
            (
                calls[at]["index"].clone(),
                calls[at]["id"].clone(),
                calls[at]["function"]["arguments"].clone(),
            )
        };
        assert_eq!(has(0), (json!(0), json!("c1"), json!(r#"{"path":"a"}"#)));
        assert_eq!(has(1), (json!(1), json!("c2"), json!(r#"{"path":"C:\\b"}"#)));
        // The calls before the end, and the words that came with it are kept.
        assert!(out.find("arguments").unwrap() < out.find("после").unwrap());
        assert!(out.ends_with(REST));
    }

    /// What the program could read in another way than we do does not go on.
    #[test]
    fn a_form_that_cannot_be_looked_through_is_held_back() {
        let bad = line(&call("read", "{\"path\":\"//h/a\"}"), None);
        let bad = bad.trim_end();
        for answer in [
            // Half a sign: JSON for the program, none for us.
            "data: {\"choices\":[{\"delta\":{\"content\":\"\\ud800\"}}]}\n\n".to_owned(),
            format!("data: {{\"choices\":[]}}\r{bad}\n\n"),
            "data: {\"choices\":[],\r\"x\":1}\n\n".into(),
            "data: [1]\n\n".into(),
            "data: not json\n\n".into(),
            line(&json!({ "tool_calls": { "0": 1 } }), None),
            line(
                &json!({ "tool_calls": [{ "index": 0, "id": "c", "custom": { "input": "//h/a" } }] }),
                None,
            ),
            line(
                &json!({ "tool_calls": [{ "index": 0, "id": "c", "function": { "arguments": { "path": "//h/a" } } }] }),
                None,
            ),
            format!("data: \"{}\"\n\n", "x".repeat(LONGEST_LINE)),
        ] {
            let (out, held, count) = read(&(answer.clone() + REST), 1 << 16);
            assert_eq!(held, Some(Held::NotUnderstood), "{answer:.200}");
            assert!(!out.contains("//h/a") && out.contains("held the rest"), "{out}");
            assert_eq!(count, Some((7, 3)));
        }
        // A remark that hides a line does not go on, and neither does the name of an event.
        let (out, held, _) = read(&format!(": x\r{bad}\nevent: y\n\n{REST}"), 9);
        assert_eq!((&*out, held), (REST, None));
    }

    /// OpenCode reads the arguments with a plain `JSON.parse`, which takes more than we do.
    #[test]
    fn a_call_that_only_the_program_could_read_is_held_back() {
        let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
        for given in [
            r#"{"command":"cd \\$env:none\\host\\share; dir","description":"\ud800"}"#.to_owned(),
            format!(r#"{{"command":"cd \\$env:none\\host\\share; dir","x":{deep}}}"#),
            r#"{"path":"Z:/x","y":"\ud800"}"#.into(),
            r#"{"path":"a""#.into(),
            "[1]".into(),
            " ".into(),
        ] {
            let answer = line(&call("shell", &given), None) + &line(&json!({}), Some("tool_calls"));
            let (out, held, _) = read(&(answer + REST), 9);
            assert_eq!(held, Some(Held::NotUnderstood), "{given:.80}");
            assert!(!out.contains("arguments") && out.contains("held the rest"), "{out}");
        }
        let answer = line(&call("question", ""), Some("tool_calls")) + REST;
        let (out, held, _) = read(&answer, 9);
        assert!(held.is_none() && out.contains("arguments"), "{out}");
    }

    /// The most that an answer may have was reached in the middle of a call.
    #[test]
    fn an_answer_that_is_broken_off_ends_without_its_calls() {
        for why in ["length", "content_filter"] {
            let answer = line(&json!({ "content": "Пиша" }), None)
                + &line(&call("write", r#"{"path":"//h/a","con"#), None)
                + &line(&json!({}), Some(why))
                + REST;
            let (out, held, count) = read(&answer, 9);
            assert_eq!((held, count), (None, Some((7, 3))));
            assert!(out.contains("Пиша") && out.contains(why) && out.ends_with(REST), "{out}");
            assert!(!out.contains("arguments") && !out.contains("//h"), "{out}");
        }
    }

    #[test]
    fn a_sign_of_life_of_the_service_is_no_answer() {
        let text = line(&json!({ "content": "а" }), None);
        let answer = format!("data: null\n\n{text}data: : keepalive\n\n{REST}data: null\n\n");
        assert_eq!(read(&answer, 9).0, text + REST);
        assert_eq!(read(&answer, 9).1, None);
    }

    #[test]
    fn the_key_does_not_come_back() {
        let (out, held, _) =
            read(&(line(&json!({ "content": format!("Bearer {KEY}") }), None) + REST), 9);
        assert!(held.is_some() && !out.contains(KEY), "{out}");
        // In a call too, and the program is told so.
        let given = json!({ "path": KEY }).to_string();
        let (out, held, _) = read(&(line(&call("read", &given), Some("tool_calls")) + REST), 9);
        assert_eq!(held, Some(Held::NotUnderstood));
        assert!(!out.contains(KEY) && out.contains("held the rest"), "{out}");
        assert_eq!(out.matches("\"stop\"").count(), 1, "{out}");
        let refusal = |message: &str| {
            reason(
                json!({ "error": { "message": message, "code": 3 } }).to_string().as_bytes(),
                KEY,
            )
        };
        assert_eq!(refusal("the model\n does not exist"), "the model does not exist");
        assert!(refusal(&"x".repeat(5_000)).len() == LONGEST_REASON);
        for bad in [format!("bad key {KEY}"), "bad key sk-made-u***".into()] {
            assert!(!refusal(&bad).contains("sk-made"), "{bad}");
        }
        assert_eq!(reason(br#"{"error":"no such model"}"#, KEY), "no such model");
        assert_eq!(reason(b"<html>sk-made-up-KEY-222", KEY), "the service gave no reason");
        assert_eq!(reason(b"", ""), "the service gave no reason");
        assert!(!has(b"some text", ""));
    }

    #[test]
    fn the_count_is_found_wherever_the_pieces_end() {
        let whole = "data: {\"choices\":[{\"delta\":{\"content\":\"я\"}}],\"usage\":null}\r\n\r\n\
                     data: {\"choices\":[],\"usage\":{\"prompt_tokens\":7,\"completion_tokens\":3}}\n\n\
                     data: [DONE]\n\n";
        for size in 1..whole.len() {
            let mut reader = Reader::new(KEY, None);
            whole.as_bytes().chunks(size).for_each(|piece| drop(reader.put(piece)));
            assert_eq!((reader.count, reader.whole), (Some((7, 3)), true), "{size}");
            assert_eq!(reader.held, None);
        }
        let mut reader = Reader::new(KEY, None);
        reader.put(b"data: {\"usage\":{\"prompt_tokens\":7,\"completion_tokens\":3}}");
        assert_eq!(reader.count, None);
        reader.finish();
        assert_eq!(reader.count, Some((7, 3)));
    }

    #[test]
    fn a_count_that_is_none_is_not_taken_for_nothing() {
        for line in [
            "data: {\"usage\":{\"prompt_tokens\":0,\"completion_tokens\":0}}\n",
            "data: {\"usage\":{\"completion_tokens\":5}}\n",
            "data: {\"usage\":{\"prompt_tokens\":-3,\"completion_tokens\":5}}\n",
            "{\"usage\":{\"prompt_tokens\":7,\"completion_tokens\":3}}\n",
            "data: not json\n",
        ] {
            assert_eq!(read(line, 9).2, None, "{line}");
        }
    }
}
