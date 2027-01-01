//! What goes from the small program to Project Desk: one line with the kind of the event and
//! the little that a state needs.

use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

/// Longer lines are refused on both sides. The longest part is the folder.
pub const LONGEST_LINE: usize = 128 * 1024;

/// One tool that was run in a step, as far as it names a file that it writes.
#[derive(Deserialize)]
struct Call {
    tool_name: String,
    tool_input: Named,
}

#[derive(Deserialize)]
struct Named {
    file_path: Option<String>,
    notebook_path: Option<String>,
}

/// The files that the tools of a step were to write. Which of them failed is not said.
fn written(calls: Option<Box<RawValue>>) -> Vec<String> {
    let calls: Vec<Box<RawValue>> =
        calls.and_then(|all| serde_json::from_str(all.get()).ok()).unwrap_or_default();
    let mut files = vec![];
    // One of another form hides no other.
    for call in calls.iter().filter_map(|call| serde_json::from_str::<Call>(call.get()).ok()) {
        let file = match call.tool_name.as_str() {
            "Write" | "Edit" => call.tool_input.file_path,
            "NotebookEdit" => call.tool_input.notebook_path,
            _ => None,
        };
        files.extend(file.filter(|file| !files.contains(file)));
    }
    files
}

/// The fields that are looked at. Everything else that Claude Code gives, the texts
/// among it, is passed over while reading.
#[derive(Deserialize)]
struct Given {
    hook_event_name: String,
    session_id: String,
    #[serde(default)]
    cwd: String,
    agent_id: Option<String>,
    tool_name: Option<String>,
    source: Option<String>,
    reason: Option<String>,
    notification_type: Option<String>,
    /// A kind in `StopFailure`, but a free text in `PostToolUseFailure`. That text can be cut
    /// in the middle of a sign, which is no error here because it is not read.
    error: Option<Box<RawValue>>,
    is_interrupt: Option<bool>,
    background_tasks: Option<Vec<IgnoredAny>>,
    /// Read apart, so that another form of it hides no event.
    tool_calls: Option<Box<RawValue>>,
    /// The model in use. DOCUMENTED: `hooks`, "Common input fields", since 2.1.345.
    model: Option<Box<RawValue>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Passed {
    /// Which start of Claude Code this is.
    pub ticket: String,
    pub event: String,
    pub conversation: String,
    pub folder: String,
    /// The helper agent in which it happened. None for the conversation itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub helper: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    /// One of the words that Claude Code has for a cause, never a sentence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub interrupted: bool,
    /// How many tasks go on after the turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<usize>,
    /// The names of the files that the tools of a step wrote, and nothing of what is in them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wrote: Vec<String>,
    /// The model that Claude Code asked in this turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// One word of a protocol. A sentence is not one, and is not let through.
fn is_word(text: &str) -> bool {
    let fits = |c: char| c.is_ascii_alphanumeric() || "_-.:".contains(c);
    (1..=200).contains(&text.len()) && text.chars().all(fits)
}

/// As `glm-5.4`, `name:cloud`, `hf.co/maker/name` or `claude-opus-4-6[1m]`.
fn is_model(text: &str) -> bool {
    is_word(&text.replace(['/', '[', ']'], "-"))
}

fn word(text: Option<String>) -> Option<String> {
    text.map(|t| if is_word(&t) { t } else { "?".into() })
}

impl Passed {
    /// `None` for what is not an event.
    fn of(given: Given, ticket: &str) -> Option<Self> {
        let event = given.hook_event_name;
        if !is_word(&event) || !is_word(&given.session_id) {
            return None;
        }
        let (mut tool, mut why) = (None, None);
        match event.as_str() {
            "PreToolUse" | "PermissionRequest" => tool = given.tool_name,
            "SessionStart" | "UserPromptSubmit" => why = given.source,
            "SessionEnd" | "Interrupt" => why = given.reason,
            "Notification" => why = given.notification_type,
            "StopFailure" => why = given.error.and_then(|e| serde_json::from_str(e.get()).ok()),
            _ => {}
        }
        // Inside a helper it is the model of the helper.
        let model = given.model.filter(|_| event == "Stop" && given.agent_id.is_none());
        let model = model.and_then(|model| serde_json::from_str::<String>(model.get()).ok());
        Some(Self {
            model: model.filter(|model| is_model(model)),
            ticket: ticket.into(),
            conversation: given.session_id,
            folder: given.cwd,
            helper: word(given.agent_id),
            tool: word(tool),
            why: word(why),
            interrupted: event == "PostToolUseFailure" && given.is_interrupt == Some(true),
            wrote: if event == "PostToolBatch" { written(given.tool_calls) } else { vec![] },
            background: given.background_tasks.filter(|_| event == "Stop").map(|t| t.len()),
            event,
        })
    }

    pub fn read(line: &str) -> Option<Self> {
        let passed: Self = serde_json::from_str(line).ok()?;
        let words = [&passed.helper, &passed.tool, &passed.why];
        let sound = is_word(&passed.event)
            && is_word(&passed.conversation)
            && passed.model.as_deref().is_none_or(is_model)
            && words.into_iter().flatten().all(|w| w == "?" || is_word(w));
        sound.then_some(passed)
    }
}

/// The one line, without its end, that is passed on for an event as Claude Code gives it.
pub fn condense(event: impl std::io::Read, ticket: &str) -> Option<String> {
    let given: Given = serde_json::from_reader(event).ok()?;
    let mut passed = Passed::of(given, ticket)?;
    let line = |passed: &Passed| {
        serde_json::to_string(passed).ok().filter(|line| line.len() < LONGEST_LINE)
    };
    line(&passed).or_else(|| {
        // The state matters more than the names.
        passed.wrote.clear();
        line(&passed)
    })
}
