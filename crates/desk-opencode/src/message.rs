//! What OpenCode says, as far as the window needs it. The protocol is ACP, version 1; the forms are
//! those that 2.6.7 was seen to send.

use desk_relay::{Count, Held};
use serde_json::Value;

/// A helper that OpenCode started: its number and its name.
type Helper = Option<(String, String)>;

/// All of it can hold parts of the conversation: it is for the window and not for a log.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// A part of an answer. After a turn has ended it can still come: see [`Works`].
    Text {
        text: String,
        helper: Helper,
    },
    Thought(String),
    /// Something that the user said earlier. Only when a conversation is read again.
    Asked(String),
    /// A tool that begins, and each thing that is new about it. What is `None` has not changed.
    Tool(Tool),
    /// Waits until [`crate::OpenCode::answer`].
    Permission(Permission),
    /// It was answered, or nobody waits for the answer any more.
    PermissionGone(u64),
    /// A helper began or ended. Its steps come as `Tool` and `Text` with its number.
    Helper {
        id: String,
        title: String,
        state: HelperState,
    },
    TurnEnded(TurnEnd),
    /// Whether something works now. It comes from Windows and from the relay, since OpenCode does not
    /// say it for what goes on after a turn.
    Works(Works),
    Count(Count),
    /// OpenCode ended without being stopped. The next message starts it again. The last words are its
    /// own, from its error output.
    Ended {
        last_words: String,
    },
    /// Settings of an organisation came while OpenCode ran. They would win over ours, so it was ended
    /// at once, and is not started as long as they are there.
    Managed(&'static str),
    /// OpenCode began a conversation of its own that nobody sees, and it asked the model. It got no
    /// answer, and all of it was ended at once. The next message starts it again.
    Strayed,
    /// The relay did not let this through to OpenCode, and the turn ends. The model reads one of
    /// [`Held::WORDS`] in its place.
    Held(Held),
    /// Our own search could not be made ready, so OpenCode has none in the text of files. Its own would
    /// print `.env`.
    NoSearch,
    /// Not known to the library: for a count of what is missed.
    Other(String),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tool {
    pub id: String,
    pub name: Option<String>,
    pub title: Option<String>,
    /// `read`, `edit`, `execute`, `think` and others.
    pub kind: Option<String>,
    /// `pending`, `in_progress`, `completed`, `failed`.
    pub status: Option<String>,
    pub input: Option<Value>,
    /// Texts and differences of files, as the protocol gives them.
    pub content: Vec<Value>,
    pub places: Vec<String>,
    pub helper: Helper,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Permission {
    pub id: u64,
    pub tool: Tool,
    /// The fields of the request that are not known here, by their names: who shows it can say that there is
    /// more than what is shown.
    pub unknown: Vec<String>,
}

impl Permission {
    /// `params` of `session/request_permission`.
    pub(crate) fn read(id: u64, params: &Value, tool: Tool) -> Self {
        const AROUND: [&str; 3] = ["sessionId", "toolCall", "options"];
        const OF_TOOL: [&str; 9] = [
            "toolCallId",
            "name",
            "title",
            "kind",
            "status",
            "rawInput",
            "content",
            "locations",
            "_meta",
        ];
        const META: [&str; 1] = ["opencode/child-session"];
        let call = &params["toolCall"];
        let others = |of: &Value, known: &[&str]| -> Vec<String> {
            let all = of.as_object().into_iter().flatten();
            let said = all.filter(|(name, value)| !known.contains(&&***name) && !value.is_null());
            said.map(|(name, _)| name.clone()).collect()
        };
        let parts =
            [others(params, &AROUND), others(call, &OF_TOOL), others(&call["_meta"], &META)];
        Self { id, tool, unknown: parts.concat() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnEnd {
    Done,
    /// By [`crate::OpenCode::stop`], or because a permission was refused: OpenCode then ends the turn.
    Stopped,
    /// The answer reached the most that it may have, or the turn the most steps.
    TooLong,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HelperState {
    Works,
    Done,
    Stopped,
    Failed(String),
}

/// Nothing works when all of it is nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Works {
    pub turn: bool,
    /// Requests to the model that are on their way.
    pub asks: u32,
    /// Processes that OpenCode started: commands, also those in the background.
    pub commands: u32,
    /// Helpers that OpenCode says are at work. They go on after the turn, and the main one after them.
    pub helpers: u32,
    /// Permissions that wait for a person. A helper can ask after the turn has ended.
    pub waits: u32,
}

impl Works {
    pub fn is_idle(self) -> bool {
        self == Self::default()
    }
}

fn word(value: &Value) -> Option<String> {
    value.as_str().map(String::from)
}

fn read_helper(from: &Value) -> Helper {
    let helper = &from["_meta"]["opencode/child-session"];
    word(&helper["id"]).map(|id| (id, word(&helper["title"]).unwrap_or_default()))
}

impl Tool {
    pub fn read(from: &Value) -> Self {
        let list = |name: &str| from[name].as_array().cloned().unwrap_or_default();
        Self {
            id: word(&from["toolCallId"]).unwrap_or_default(),
            name: word(&from["name"]),
            title: word(&from["title"]),
            kind: word(&from["kind"]),
            status: word(&from["status"]),
            input: from.get("rawInput").filter(|input| !input.is_null()).cloned(),
            content: list("content"),
            places: list("locations").iter().filter_map(|place| word(&place["path"])).collect(),
            helper: read_helper(from),
        }
    }
}

/// `None` for what the window does not need.
pub fn read_update(update: &Value) -> Option<Event> {
    let text = || word(&update["content"]["text"]).unwrap_or_default();
    let helper = read_helper(update);
    match update["sessionUpdate"].as_str().unwrap_or_default() {
        "agent_message_chunk" => Some(Event::Text { text: text(), helper }),
        // What a helper thinks or was asked is not said by the main one: the card of the helper has it.
        "agent_thought_chunk" | "user_message_chunk" if helper.is_some() => None,
        "agent_thought_chunk" => Some(Event::Thought(text())),
        "user_message_chunk" => Some(Event::Asked(text())),
        "tool_call" | "tool_call_update" => Some(Event::Tool(Tool::read(update))),
        // The cost comes from the relay: OpenCode says nothing without a count, and 0 without a price.
        "usage_update" | "session_info_update" | "available_commands_update" => None,
        "current_mode_update" | "config_option_update" => None,
        other => Some(Event::Other(other.into())),
    }
}

/// OpenCode tells of its helpers by a method of its own, once the client says that it knows it.
pub fn read_child(params: &Value) -> Option<Event> {
    if params["type"] != "status" {
        return read_update(&params["update"]);
    }
    let state = match params["status"].as_str().unwrap_or_default() {
        "created" | "running" => HelperState::Works,
        "completed" => HelperState::Done,
        "interrupted" => HelperState::Stopped,
        _ => HelperState::Failed(word(&params["error"]["message"]).unwrap_or_default()),
    };
    let id = word(&params["childSessionId"])?;
    Some(Event::Helper { id, title: word(&params["title"]).unwrap_or_default(), state })
}

pub fn read_end(answer: &Result<Value, String>) -> TurnEnd {
    match answer {
        Err(why) => TurnEnd::Failed(why.clone()),
        Ok(answer) => match answer["stopReason"].as_str().unwrap_or_default() {
            "end_turn" => TurnEnd::Done,
            "cancelled" => TurnEnd::Stopped,
            "max_tokens" | "max_turn_requests" => TurnEnd::TooLong,
            other => TurnEnd::Failed(other.into()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn what_a_request_says_beside_the_known_is_named() {
        let call = json!({ "toolCallId": "c", "name": "shell", "title": "dir", "kind": "execute", "status": "pending",
            "rawInput": { "command": "dir", "anything": 1 }, "content": [], "locations": [],
            "_meta": { "opencode/child-session": {} } });
        let of = |params: &Value| Permission::read(1, params, Tool::default()).unknown;
        let plain = json!({ "sessionId": "s", "toolCall": call, "options": [] });
        assert_eq!(of(&plain), [] as [&str; 0]);
        let mut more = plain;
        (more["risk"], more["quiet"]) = (json!("high"), Value::Null);
        more["toolCall"]["network"] = json!(true);
        more["toolCall"]["_meta"]["opencode/new"] = json!({});
        assert_eq!(of(&more), ["risk", "network", "opencode/new"]);
    }
}
