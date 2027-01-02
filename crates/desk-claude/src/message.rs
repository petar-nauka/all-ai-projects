//! The lines of Claude Code, and what the caller gets of them.
//!
//! Each form has a label. DOCUMENTED: a page of <https://code.claude.com/docs/en/>, read on
//! 2026-12-28 (`headless`, `agent-sdk/typescript`, `agent-sdk/user-input`, `errors`). SOURCE: read in code and not said by
//! a page; `sdk` is `anthropics/claude-agent-sdk-python` at `6194733` (0.2.205), `2.1.280` is the
//! program file of Claude Code 2.1.280, read as a file and not run. UNVERIFIED: no source says it.
//! FACT would mean seen from a real Claude Code: **no line here has that label yet.**

use crate::about::Usage;
use crate::program::End;
use serde_json::{Value, json};
use std::fmt;

/// The number of a request, as Claude Code gave it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RequestId(pub(crate) String);

/// What comes from Claude Code, in the order in which it came. `Debug` shows only the kind, so
/// that a log of events holds no word of the conversation.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// The answer to the first request, which the library sends at the start. It holds the
    /// commands, the models **and the account with its email**.
    /// SOURCE: sdk `_internal/query.py`, `initialize`.
    Greeting(Answer),
    /// The start of the conversation. DOCUMENTED: `headless`, `system/init`. A hook or a plugin
    /// can speak before it, and it can come again.
    Started(Started),
    /// A piece of the text that is being written. DOCUMENTED: `headless`, `stream_event` with
    /// `text_delta`.
    TextPart(TextPart),
    /// Any other step of the stream: a beginning, an end, a piece of thinking.
    StreamPart(StreamPart),
    /// A whole message: of Claude, with its text and its tools, or with the results of tools.
    Message(Message),
    /// Claude Code asks whether a tool may be used, and stands still until
    /// [`Claude::answer`](crate::Claude::answer).
    Permission(Permission),
    /// A request that does not wait any more. SOURCE: sdk `_internal/query.py`, `control_cancel_request`;
    /// 2.1.280 holds the same name.
    Withdrawn(RequestId),
    /// The answer to [`Claude::stop`](crate::Claude::stop). The end of the turn comes apart from
    /// it. DOCUMENTED: `agent-sdk/typescript`, "SDKControlInterruptResponse", for what is in it;
    /// SOURCE: sdk `_internal/query.py`, for the line.
    StopAnswered(Answer),
    /// The answer to [`Claude::set_mode`](crate::Claude::set_mode). A good one names the mode that
    /// holds now: [`Answer::mode`]. With `Err` the mode is the one of before. DOCUMENTED:
    /// `agent-sdk/permissions`, for the refusal; SOURCE: sdk `_internal/query.py`, for the line.
    ModeAnswered(Answer),
    /// The answer to [`Claude::ask_usage`](crate::Claude::ask_usage), with its number. Nothing when
    /// Claude Code refused, or answered in a form that is not known.
    UsageAnswered(u64, Option<Usage>),
    /// A request to the model failed and is made again. DOCUMENTED: `headless`, `api_retry`.
    Retry(Retry),
    /// The end of a turn. Another one can follow by itself, after work in the background.
    TurnEnded(TurnEnd),
    /// A line whose name is in [`KNOWN_NOTICES`]. It is given on as it is.
    Notice(Notice),
    /// JSON that the library does not know, or a known name with another form.
    Unknown(Unknown),
    /// A line that is no JSON.
    Broken(Broken),
    /// The program has ended. Always the last event.
    Ended(End),
}

/// `Err` holds the words of Claude Code.
#[derive(Clone, PartialEq)]
pub struct Answer(pub Result<Value, String>);

impl Answer {
    /// The mode that a good answer to [`Claude::set_mode`](crate::Claude::set_mode) names. That it is
    /// always named is UNVERIFIED.
    pub fn mode(&self) -> Option<&str> {
        self.0.as_ref().ok()?["mode"].as_str()
    }
}

/// What Claude Code says about itself. DOCUMENTED: `agent-sdk/typescript`, "SDKSystemMessage".
#[derive(Clone, PartialEq)]
pub struct Started {
    /// The number of the conversation, to go on with it later.
    pub conversation: Option<String>,
    pub version: Option<String>,
    pub model: Option<String>,
    pub permission_mode: Option<String>,
    pub tools: Vec<String>,
    /// What this version can do, by name.
    pub capabilities: Vec<String>,
    pub line: Value,
}

#[derive(Clone, PartialEq)]
pub struct TextPart {
    pub text: String,
}

#[derive(Clone, PartialEq)]
pub struct StreamPart {
    /// `content_block_delta/thinking_delta`, `message_stop` and others.
    pub kind: String,
    pub line: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speaker {
    Claude,
    /// A line of the type `user`: Claude Code gives the results of tools under it.
    User,
}

/// DOCUMENTED: `agent-sdk/typescript`, "SDKAssistantMessage" and "SDKUserMessage".
#[derive(Clone, PartialEq)]
pub struct Message {
    pub from: Speaker,
    pub blocks: Vec<Block>,
    /// Set when a helper of Claude speaks and not Claude itself: the tool that started it.
    pub helper_of: Option<String>,
    /// The kind of an error, such as `authentication_failed` or `rate_limit`.
    pub error: Option<String>,
    pub line: Value,
}

/// The kinds of blocks are those of the Messages API, which `agent-sdk/typescript` names as the
/// type of the message.
#[derive(Clone, PartialEq)]
pub enum Block {
    Text(String),
    Thinking(String),
    ToolUse {
        id: String,
        name: String,
        input: Value,
    },
    ToolResult {
        id: String,
        is_error: bool,
        /// A text, or a list of blocks.
        content: Value,
    },
    Other(Value),
}

/// A request for permission, whole. SOURCE: sdk `types.py`, `SDKControlPermissionRequest`; the
/// same names are in 2.1.280, where the request is made (byte 216833641).
#[derive(Clone, PartialEq)]
pub struct Permission {
    pub id: RequestId,
    pub tool: String,
    /// What the tool is to do, complete. An "allow" sends it back unchanged.
    pub input: Value,
    pub title: Option<String>,
    pub description: Option<String>,
    /// Why Claude Code asks.
    pub reason: Option<String>,
    /// The path outside the project that the request is about.
    pub blocked_path: Option<String>,
    /// The block of the message that this request belongs to.
    pub tool_use: Option<String>,
    /// The helper that asks, if it is not Claude itself.
    pub helper: Option<String>,
    pub line: Value,
}

/// The decision of a person.
#[derive(Clone, PartialEq, Eq)]
pub enum Decision {
    /// This once, exactly as it was asked.
    Allow,
    /// This once, with the input as the person changed it: the whole input, which takes the place
    /// of [`Permission::input`]. So goes the answer to a question of Claude (`AskUserQuestion`):
    /// its `questions` as they came, and `answers`, an object with the text of each question and
    /// the chosen label, the labels, or the person's own words.
    /// DOCUMENTED: `agent-sdk/user-input`, "Response format".
    ///
    /// The library does not look at what was changed. Who shows the request says so to the person.
    AllowWith(Value),
    /// With words, which Claude reads.
    Refuse(String),
}

#[derive(Clone, PartialEq)]
pub struct Retry {
    pub attempt: Option<u64>,
    pub of: Option<u64>,
    pub wait_ms: Option<u64>,
    /// The kind of the error, such as `overloaded`.
    pub error: Option<String>,
    pub line: Value,
}

/// DOCUMENTED: `agent-sdk/typescript`, "SDKResultMessage", and `headless`.
#[derive(Clone, PartialEq)]
pub struct TurnEnd {
    /// `success` or the name of an error. **It is `success` also when the request to the model
    /// failed or the login is missing:** `is_error` says that.
    pub kind: String,
    pub is_error: bool,
    pub text: Option<String>,
    pub errors: Vec<String>,
    /// The tokens of this turn, as Claude Code gives them.
    pub usage: Value,
    /// An estimate that Claude Code makes for the whole run, not a bill.
    pub cost_usd: Option<f64>,
    /// By model, everything that the conversation has used until now, with its helpers. Empty in a
    /// version that does not say it. DOCUMENTED: `agent-sdk/cost-tracking`, "modelUsage".
    pub all: Vec<(String, Tokens)>,
    /// What this turn has used, without its helpers.
    pub tokens: Option<Tokens>,
    pub line: Value,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tokens {
    /// New in the questions.
    pub input: u64,
    /// New too, and written into the memory of the service.
    pub written: u64,
    /// Read again from that memory.
    pub read: u64,
    pub output: u64,
}

impl Tokens {
    /// By the names of its fields, in the order of the fields here. Without the first and the last it
    /// says nothing.
    fn of(value: &Value, [input, written, read, output]: [&str; 4]) -> Option<Self> {
        Some(Self {
            input: value[input].as_u64()?,
            written: value[written].as_u64().unwrap_or(0),
            read: value[read].as_u64().unwrap_or(0),
            output: value[output].as_u64()?,
        })
    }
}

const BY_MODEL: [&str; 4] =
    ["inputTokens", "cacheCreationInputTokens", "cacheReadInputTokens", "outputTokens"];
const OF_THE_TURN: [&str; 4] =
    ["input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens", "output_tokens"];

#[derive(Clone, PartialEq)]
pub struct Notice {
    pub kind: String,
    pub line: Value,
}

#[derive(Clone, PartialEq)]
pub struct Unknown {
    /// The name of the line, or `unnamed` when it has none or one that is no plain name.
    pub kind: String,
    /// Set when Claude Code waits for an answer that the library has no form for:
    /// [`Claude::cannot_answer`](crate::Claude::cannot_answer) says so to it.
    pub request: Option<RequestId>,
    pub line: Value,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Broken {
    /// Which line of the output it was, from 1.
    pub number: u64,
    /// For the window and not for a log.
    pub text: String,
}

/// Names that a page or the source gives and that the library does not look into.
/// DOCUMENTED on `agent-sdk/typescript`, except the last: `changelog` gives only its name.
pub const KNOWN_NOTICES: [&str; 30] = [
    "system/background_tasks_changed",
    "system/commands_changed",
    "system/compact_boundary",
    "system/control_request_progress",
    "system/files_persisted",
    "system/hook_progress",
    "system/hook_response",
    "system/hook_started",
    "system/informational",
    "system/local_command_output",
    "system/model_refusal_fallback",
    "system/model_refusal_no_fallback",
    "system/permission_denied",
    "system/plugin_install",
    "system/session_state_changed",
    "system/session_writes_lost",
    "system/status",
    "system/task_notification",
    "system/task_progress",
    "system/task_started",
    "system/task_updated",
    "system/thinking_tokens",
    "system/worker_shutting_down",
    "auth_status",
    "conversation_reset",
    "prompt_suggestion",
    "rate_limit_event",
    "tool_progress",
    "tool_use_summary",
    "keep_alive",
];

macro_rules! silent {
    ($($name:ident)*) => {$(
        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(concat!(stringify!($name), " { .. }"))
            }
        }
    )*};
}
pub(crate) use silent;

silent!(Answer Started TextPart Message Block Permission Decision Retry TurnEnd);

macro_rules! only_kind {
    ($($name:ident)*) => {$(
        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, concat!(stringify!($name), " {{ {} }}"), self.kind)
            }
        }
    )*};
}
only_kind!(StreamPart Notice Unknown);

impl fmt::Debug for Broken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Broken {{ line {} }}", self.number)
    }
}

/// The steps of a stream. DOCUMENTED: `headless` names the lines, and gives their content as the
/// streaming events of the Messages API.
const STEPS: [&str; 7] = [
    "message_start",
    "content_block_start",
    "content_block_delta",
    "content_block_stop",
    "message_delta",
    "message_stop",
    "ping",
];

/// A name that is safe to show and to count by. Anything else could be a word of the conversation.
fn name(of: &Value) -> &str {
    let plain = |s: &&str| {
        (1..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    };
    of.as_str().filter(plain).unwrap_or("unnamed")
}

/// The name of a line, with the name of what is inside it where the first says too little.
pub(crate) fn kind_of(line: &Value) -> String {
    let kind = name(&line["type"]);
    match kind {
        "system" => format!("{kind}/{}", name(&line["subtype"])),
        "stream_event" => format!("{kind}/{}", name(&line["event"]["type"])),
        "control_request" => format!("{kind}/{}", name(&line["request"]["subtype"])),
        _ => kind.into(),
    }
}

pub(crate) fn text(of: &Value) -> Option<String> {
    of.as_str().map(Into::into)
}

pub(crate) fn texts(of: &Value) -> Vec<String> {
    of.as_array().into_iter().flatten().filter_map(text).collect()
}

/// A line that is no request and no answer. `Err` gives back what is not understood.
pub(crate) fn read(line: Value) -> Result<Event, Value> {
    let kind = kind_of(&line);
    let event = match kind.as_str() {
        "system/init" => Some(Event::Started(Started {
            conversation: text(&line["session_id"]),
            version: text(&line["claude_code_version"]),
            model: text(&line["model"]),
            permission_mode: text(&line["permissionMode"]),
            tools: texts(&line["tools"]),
            capabilities: texts(&line["capabilities"]),
            line: line.clone(),
        })),
        "system/api_retry" => Some(Event::Retry(Retry {
            attempt: line["attempt"].as_u64(),
            of: line["max_retries"].as_u64(),
            wait_ms: line["retry_delay_ms"].as_u64(),
            error: text(&line["error"]),
            line: line.clone(),
        })),
        "assistant" => Message::read(Speaker::Claude, &line).map(Event::Message),
        "user" => Message::read(Speaker::User, &line).map(Event::Message),
        "result" => TurnEnd::read(&line).map(Event::TurnEnded),
        _ if line["type"] == "stream_event" => step(&line),
        _ if KNOWN_NOTICES.contains(&&*kind) => {
            return Ok(Event::Notice(Notice { kind, line }));
        }
        _ => None,
    };
    event.ok_or(line)
}

fn step(line: &Value) -> Option<Event> {
    let event = &line["event"];
    let mut kind = event["type"].as_str().filter(|k| STEPS.contains(k))?.to_owned();
    if kind == "content_block_delta" {
        let delta = &event["delta"];
        if let ("text_delta", Some(text)) = (name(&delta["type"]), text(&delta["text"])) {
            return Some(Event::TextPart(TextPart { text }));
        }
        kind = format!("{kind}/{}", name(&delta["type"]));
    }
    Some(Event::StreamPart(StreamPart { kind, line: line.clone() }))
}

impl Message {
    fn read(from: Speaker, line: &Value) -> Option<Self> {
        let blocks = match &line["message"]["content"] {
            Value::String(text) => vec![Block::Text(text.clone())],
            Value::Array(blocks) => blocks.iter().map(Block::read).collect(),
            _ => return None,
        };
        Some(Self {
            from,
            blocks,
            helper_of: text(&line["parent_tool_use_id"]),
            error: text(&line["error"]),
            line: line.clone(),
        })
    }
}

impl Block {
    fn read(block: &Value) -> Self {
        let read = || {
            Some(match block["type"].as_str()? {
                "text" => Self::Text(text(&block["text"])?),
                "thinking" => Self::Thinking(text(&block["thinking"])?),
                "tool_use" => Self::ToolUse {
                    id: text(&block["id"])?,
                    name: text(&block["name"])?,
                    input: block.get("input")?.clone(),
                },
                "tool_result" => Self::ToolResult {
                    id: text(&block["tool_use_id"])?,
                    is_error: block["is_error"] == true,
                    content: block["content"].clone(),
                },
                _ => return None,
            })
        };
        read().unwrap_or_else(|| Self::Other(block.clone()))
    }
}

impl TurnEnd {
    fn read(line: &Value) -> Option<Self> {
        let kind = line["subtype"].as_str()?;
        Some(Self {
            kind: kind.into(),
            // An end that does not say it is good only when it is called so.
            is_error: line["is_error"].as_bool().unwrap_or(kind != "success"),
            text: text(&line["result"]),
            errors: texts(&line["errors"]),
            usage: line["usage"].clone(),
            cost_usd: line["total_cost_usd"].as_f64(),
            all: line["modelUsage"]
                .as_object()
                .into_iter()
                .flatten()
                .filter_map(|(model, used)| Some((model.clone(), Tokens::of(used, BY_MODEL)?)))
                .collect(),
            tokens: Tokens::of(&line["usage"], OF_THE_TURN),
            line: line.clone(),
        })
    }
}

impl Permission {
    /// `None` for a request of another kind, or for one that does not say which tool is to do
    /// what: nobody can decide about that.
    pub(crate) fn read(id: &RequestId, line: &Value) -> Option<Self> {
        let request = &line["request"];
        if request["subtype"] != "can_use_tool" || !request["input"].is_object() {
            return None;
        }
        Some(Self {
            id: id.clone(),
            tool: text(&request["tool_name"])?,
            input: request["input"].clone(),
            title: text(&request["title"]),
            description: text(&request["description"]),
            reason: text(&request["decision_reason"]),
            blocked_path: text(&request["blocked_path"]),
            tool_use: text(&request["tool_use_id"]),
            helper: text(&request["agent_id"]),
            line: line.clone(),
        })
    }

    /// DOCUMENTED: `agent-sdk/typescript`, "PermissionResult", for what is decided, and
    /// `agent-sdk/user-input` for an input that the person changed.
    /// SOURCE: sdk `_internal/query.py` and `_internal/permissions.py`, for the line around it.
    pub(crate) fn answer(&self, decision: &Decision) -> Value {
        let decision = match decision {
            Decision::Allow => json!({ "behavior": "allow", "updatedInput": self.input }),
            Decision::AllowWith(input) => json!({ "behavior": "allow", "updatedInput": input }),
            Decision::Refuse(words) => json!({ "behavior": "deny", "message": words }),
        };
        json!({ "type": "control_response", "response":
            { "subtype": "success", "request_id": self.id.0, "response": decision } })
    }
}

/// SOURCE: sdk `_internal/query.py`, for a request that its program cannot answer.
pub(crate) fn no_answer(id: &RequestId, words: &str) -> Value {
    json!({ "type": "control_response", "response":
        { "subtype": "error", "request_id": id.0, "error": words } })
}

/// SOURCE: sdk `_internal/query.py`, `_send_control_request`.
pub(crate) fn request(id: &str, what: Value) -> Value {
    json!({ "type": "control_request", "request_id": id, "request": what })
}

/// DOCUMENTED: `agent-sdk/typescript`, "SDKUserMessage". The empty number of the conversation is
/// SOURCE: sdk `client.py`.
pub(crate) fn user(content: Value) -> Value {
    json!({ "type": "user", "message": { "role": "user", "content": content },
        "parent_tool_use_id": null, "session_id": "" })
}

/// The answer to a request of the library. SOURCE: sdk `_internal/query.py`, `_read_messages`.
pub(crate) fn answer(line: &Value) -> Answer {
    let response = &line["response"];
    Answer(match response["subtype"].as_str() {
        Some("success") => Ok(response["response"].clone()),
        _ => Err(text(&response["error"]).unwrap_or_default()),
    })
}
