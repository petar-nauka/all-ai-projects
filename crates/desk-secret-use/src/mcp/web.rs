//! The messages of MCP over HTTP, without a request: what a line of the client asks for, and which lines an answer
//! is. Nothing of a message is changed: a client that speaks by lines and a server that speaks by requests get
//! each other's words.
//!
//! DOCUMENTED, "Streamable HTTP" of the versions 2025-06-18 and 2026-07-28 of the protocol. The first begins with
//! `initialize` and may give a number of the session; the second has neither, and each message says its version.
use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::{Value, json};

/// Of one message, and of one answer. What is longer is left.
pub(crate) const MOST: usize = 32 * 1024 * 1024;
const LONGEST_SESSION: usize = 1_000;
const OF_A_MESSAGE: &str = "io.modelcontextprotocol/protocolVersion";

/// One line of the client.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Message {
    /// The numbers under which it waits for an answer. None: it only tells something, or answers itself.
    pub asks: Vec<Value>,
    /// It is the first one, and its answer says the version and the number of the session.
    pub opens: bool,
    /// The version that it says itself.
    pub version: Option<String>,
    /// The number of the request that is not wanted any more.
    pub cancels: Option<Value>,
    /// What the newer version wants to see beside the message.
    pub headers: Vec<(&'static str, String)>,
}

#[derive(Deserialize)]
struct Raw {
    id: Option<Value>,
    method: Option<String>,
    params: Option<Value>,
}

/// One message or, in the oldest version, several in one line.
fn each(line: &[u8]) -> Option<Vec<Raw>> {
    if line.trim_ascii_start().starts_with(b"[") {
        serde_json::from_slice(line).ok()
    } else {
        Some(vec![serde_json::from_slice(line).ok()?])
    }
}

/// `None`: it is no message.
pub(crate) fn read(line: &[u8]) -> Option<Message> {
    let mut message = Message::default();
    for raw in each(line)? {
        // An answer to a question of the server.
        let Some(method) = raw.method else { continue };
        let of = |name: &str| raw.params.as_ref().and_then(|params| params.get(name));
        let text = |name: &str| of(name).and_then(Value::as_str);
        message.opens |= method == "initialize";
        if method == "notifications/cancelled" {
            message.cancels = of("requestId").cloned();
        }
        let version = of("_meta").and_then(|meta| meta.get(OF_A_MESSAGE)).and_then(Value::as_str);
        if let Some(version) = version.filter(|text| is_plain(text)) {
            message.version = Some(version.into());
            message.headers.push(("Mcp-Method", as_header(&method)));
            let name = match &*method {
                "tools/call" | "prompts/get" => text("name"),
                "resources/read" => text("uri"),
                _ => None,
            };
            message.headers.extend(name.map(|name| ("Mcp-Name", as_header(name))));
        }
        message.asks.extend(raw.id);
    }
    Some(message)
}

/// Whether a key can stand in a line of a request.
pub(crate) fn fits(value: &str) -> bool {
    value.len() <= 8_000 && is_safe(value)
}

fn is_plain(text: &str) -> bool {
    (1..=64).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_graphic())
}

fn is_safe(text: &str) -> bool {
    text.trim_ascii() == text && text.bytes().all(|b| (0x20..0x7f).contains(&b))
}

/// Other letters go in base64, and so does what already looks like that.
fn as_header(text: &str) -> String {
    if is_safe(text) && !(text.starts_with("=?base64?") && text.ends_with("?=")) {
        return text.into();
    }
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let three = |part: &[u8]| {
        let bits = (0..3).fold(0, |all, n| all << 8 | u32::from(part.get(n).copied().unwrap_or(0)));
        let sign = move |n: u32| char::from(LETTERS[(bits >> (18 - 6 * n)) as usize & 63]);
        let there = part.len() as u32;
        (0..4).map(move |n| if n <= there { sign(n) } else { '=' })
    };
    format!("=?base64?{}?=", text.as_bytes().chunks(3).flat_map(three).collect::<String>())
}

/// The number of the session that an answer may give.
pub(crate) fn session(text: Option<&str>) -> Option<String> {
    let good = |text: &&str| {
        (1..=LONGEST_SESSION).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_graphic())
    };
    text.map(str::trim).filter(good).map(Into::into)
}

/// A message of the server as one line, as the client reads it. `None`: it is none. A line inside a message can only
/// stand where a space can.
pub(crate) fn as_line(mut message: Vec<u8>) -> Option<Vec<u8>> {
    serde_json::from_slice::<IgnoredAny>(&message).ok()?;
    let is_one = matches!(message.trim_ascii_start().first(), Some(b'{' | b'['));
    message.retain(|b| !matches!(b, b'\n' | b'\r'));
    is_one.then_some(message)
}

/// Which requests this line answers. With the version that the server has chosen, in the answer to the first one.
pub(crate) fn answers(line: &[u8]) -> (Vec<Value>, Option<String>) {
    #[derive(Deserialize)]
    struct Answer {
        id: Option<Value>,
        method: Option<IgnoredAny>,
        result: Option<Value>,
    }
    let all = if line.trim_ascii_start().starts_with(b"[") {
        serde_json::from_slice::<Vec<Answer>>(line).unwrap_or_default()
    } else {
        serde_json::from_slice(line).into_iter().collect()
    };
    let mut version = None;
    let mut ids = vec![];
    for one in all.into_iter().filter(|one| one.method.is_none()) {
        let says = one.result.as_ref().and_then(|result| result.get("protocolVersion"));
        version = version.or(says.and_then(Value::as_str).filter(|t| is_plain(t)).map(Into::into));
        ids.extend(one.id);
    }
    (ids, version)
}

/// What the client gets for a request that has no answer.
pub(crate) fn failed(id: &Value, why: &str) -> Vec<u8> {
    // -32000 and below are free for whoever carries the messages.
    refused(id, &json!({ "code": -32000, "message": why }))
}

fn refused(id: &Value, error: &Value) -> Vec<u8> {
    json!({ "jsonrpc": "2.0", "id": id, "error": error }).to_string().into_bytes()
}

/// The same with the words of the server, when what came with its "no" is an error of the protocol. The number is
/// often missing there.
pub(crate) fn its_error(id: &Value, body: &[u8]) -> Option<Vec<u8>> {
    let body: Value = serde_json::from_slice(body).ok()?;
    let error = body.get("error")?;
    let good = error.get("code")?.is_i64() && error.get("message")?.is_string();
    good.then(|| refused(id, error))
}

/// The messages in a stream of events. DOCUMENTED, "Server-sent events" of the HTML standard.
#[derive(Default)]
pub(crate) struct Events {
    line: Vec<u8>,
    data: Vec<u8>,
    /// The event has a name of its own, and so is no message.
    other: bool,
    after_cr: bool,
    begun: bool,
}

impl Events {
    /// The messages that are whole now. `None`: one is too long.
    pub fn put(&mut self, bytes: &[u8]) -> Option<Vec<Vec<u8>>> {
        let mut whole = vec![];
        for &byte in bytes {
            let of_cr = std::mem::replace(&mut self.after_cr, byte == b'\r') && byte == b'\n';
            match byte {
                _ if of_cr => {}
                b'\n' | b'\r' => whole.extend(self.end_of_line()),
                _ if self.line.len() + self.data.len() >= MOST => return None,
                _ => self.line.push(byte),
            }
        }
        Some(whole)
    }

    fn end_of_line(&mut self) -> Option<Vec<u8>> {
        let line = std::mem::take(&mut self.line);
        let first = !std::mem::replace(&mut self.begun, true);
        let line = line.strip_prefix(b"\xef\xbb\xbf").filter(|_| first).unwrap_or(&line);
        if line.is_empty() {
            let (data, other) = (std::mem::take(&mut self.data), std::mem::take(&mut self.other));
            return Some(data).filter(|data| !data.is_empty() && !other);
        }
        let at = line.iter().position(|&b| b == b':').unwrap_or(line.len());
        let (field, value) = line.split_at(at);
        let value = value.strip_prefix(b":").unwrap_or(value);
        let value = value.strip_prefix(b" ").unwrap_or(value);
        match field {
            b"data" => {
                if !self.data.is_empty() {
                    self.data.push(b'\n');
                }
                self.data.extend(value);
            }
            b"event" => self.other = !matches!(value, b"" | b"message"),
            _ => {}
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(message: Value) -> Message {
        read(message.to_string().as_bytes()).unwrap()
    }

    #[test]
    fn what_a_line_asks_for() {
        let first = of(json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {}}));
        assert_eq!(first, Message { asks: vec![json!(0)], opens: true, ..Message::default() });
        assert_eq!(of(json!({"method": "notifications/initialized"})), Message::default());
        assert_eq!(of(json!({"id": "s1", "result": {}})), Message::default(), "his answer");
        let gone = of(json!({"method": "notifications/cancelled", "params": {"requestId": 7}}));
        assert_eq!(gone, Message { cancels: Some(json!(7)), ..Message::default() });
        let two =
            of(json!([{"id": 1, "method": "a"}, {"method": "b"}, {"id": "x", "method": "c"}]));
        assert_eq!(two.asks, [json!(1), json!("x")]);
        for no in ["", "desk", "3", "{\"id\":", "\"{}\""] {
            assert_eq!(read(no.as_bytes()), None, "{no}");
        }
    }

    #[test]
    fn the_newer_version_says_beside_the_message_what_is_in_it() {
        let said = |method: &str, params: Value| {
            let mut params = params;
            params["_meta"] = json!({ OF_A_MESSAGE: "2026-07-28" });
            let message = of(json!({"id": 1, "method": method, "params": params}));
            assert_eq!(message.version.as_deref(), Some("2026-07-28"));
            message.headers
        };
        assert_eq!(said("tools/list", json!({"name": "x"})), [("Mcp-Method", "tools/list".into())]);
        for (method, params, name) in [
            ("tools/call", json!({"name": "stock"}), "stock"),
            ("prompts/get", json!({"name": "склад"}), "=?base64?0YHQutC70LDQtA==?="),
            ("resources/read", json!({"uri": "file:///a b"}), "file:///a b"),
            ("tools/call", json!({"name": " a"}), "=?base64?IGE=?="),
            ("tools/call", json!({"name": "a\r\nX: 1"}), "=?base64?YQ0KWDogMQ==?="),
            ("tools/call", json!({"name": "=?base64?YQ==?="}), "=?base64?PT9iYXNlNjQ/WVE9PT89?="),
        ] {
            let wanted = [("Mcp-Method", method.into()), ("Mcp-Name", name.into())];
            assert_eq!(said(method, params), wanted);
        }
        // Without a version it is of the older one, and one that is two lines is none.
        assert!(
            of(json!({"id": 1, "method": "tools/call", "params": {"name": "a"}}))
                .headers
                .is_empty()
        );
        let bad = json!({"method": "a", "params": {"_meta": {OF_A_MESSAGE: "1\r\nX: 2"}}});
        assert_eq!(of(bad), Message::default());
    }

    #[test]
    fn events_come_whole_however_they_are_cut() {
        let text = "\u{feff}: here\r\nid: 1\r\ndata: {\"a\":\r\ndata:  1}\r\n\r\nevent: ping\ndata: {}\n\nretry: 3\n\ndata:{\"b\":2}\r\revent: message\ndata: {\"c\":3}\n\ndata: {\"cut";
        let wanted: [&[u8]; 3] = [b"{\"a\":\n 1}", b"{\"b\":2}", b"{\"c\":3}"];
        for size in 1..text.len() {
            let mut events = Events::default();
            let all = text.as_bytes().chunks(size).flat_map(|part| events.put(part).unwrap());
            assert_eq!(all.collect::<Vec<_>>(), wanted, "{size}");
        }
    }

    #[test]
    fn an_event_has_a_most() {
        let (mut events, part) = (Events::default(), [b'a'; 64 * 1024]);
        assert!((0..MOST / part.len()).all(|_| events.put(&part).is_some()));
        assert!(events.put(b"a").is_none());
    }

    #[test]
    fn a_message_is_one_line_and_nothing_else_passes_for_one() {
        let line =
            |text: &str| as_line(text.as_bytes().to_vec()).map(|l| String::from_utf8(l).unwrap());
        assert_eq!(line("{\r\n  \"a\": \"б\\n\"\n}\n").unwrap(), "{  \"a\": \"б\\n\"}");
        for no in ["", "<html></html>", "3", "\"a\"", "{} {}", "{\"a\": \"\n\"}"] {
            assert_eq!(line(no), None, "{no}");
        }
    }

    #[test]
    fn whom_an_answer_answers() {
        let of = |value: Value| answers(value.to_string().as_bytes());
        let first = json!({"id": 0, "result": {"protocolVersion": "2025-06-18"}});
        assert_eq!(of(first), (vec![json!(0)], Some("2025-06-18".into())));
        assert_eq!(of(json!({"id": 4, "error": {"code": 1}})), (vec![json!(4)], None));
        // A question of the server can have the same number.
        assert_eq!(of(json!({"id": 4, "method": "sampling/createMessage"})), (vec![], None));
        assert_eq!(of(json!([{"id": 1, "result": 0}, {"id": 2, "result": 0}])).0.len(), 2);
        let its =
            its_error(&json!(9), b"{\"id\":null,\"error\":{\"code\":-32020,\"message\":\"m\"}}");
        let its: Value = serde_json::from_slice(&its.unwrap()).unwrap();
        assert_eq!((&its["id"], &its["error"]["code"]), (&json!(9), &json!(-32020)));
        assert_eq!(its_error(&json!(9), b"{\"error\":\"no\"}"), None);
    }

    #[test]
    fn a_number_of_a_session_is_one_word() {
        assert_eq!(session(Some("7f-a~")).as_deref(), Some("7f-a~"));
        for no in [None, Some(""), Some("a b"), Some("a\r\nb"), Some("ж")] {
            assert_eq!(session(no), None);
        }
        assert_eq!(session(Some(&"a".repeat(LONGEST_SESSION + 1))), None);
        assert!(fits("a b") && !fits("a\n") && !fits("ключ") && !fits(" a"));
    }
}
