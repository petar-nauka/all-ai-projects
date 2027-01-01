//! What one start of Claude Code is given so that it tells its events.

use serde_json::{Value, json};
use std::path::Path;

/// The events that are asked for, with the tools they are limited to.
///
/// `PreToolUse` is only for the two tools that are themselves a question to the person.
/// `PostToolBatch` comes once after all tools of one step: the nearest sign that a permission
/// was answered. Claude Code has no event for the answer itself.
pub const EVENTS: [(&str, Option<&str>); 13] = [
    ("SessionStart", None),
    ("UserPromptSubmit", None),
    ("PreToolUse", Some("AskUserQuestion|ExitPlanMode")),
    ("PermissionRequest", None),
    ("PostToolBatch", None),
    ("PostToolUseFailure", None),
    ("Elicitation", None),
    ("ElicitationResult", None),
    ("Notification", None),
    ("SubagentStop", None),
    ("Stop", None),
    ("StopFailure", None),
    ("SessionEnd", None),
];

/// The first version with an event for an interruption by the person. An earlier one would
/// warn about a name that it does not know, so it is not asked.
pub const INTERRUPT_SINCE: (u32, u32, u32) = (2, 1, 335);

/// Seconds after which Claude Code itself ends the small program. It ends long before.
const CUT_OFF: u32 = 5;

/// The hooks, in the form of a settings file of Claude Code. The program is started
/// directly, without a shell; the order of the events holds because Claude Code waits for it.
pub(crate) fn hooks(program: &Path, pipe: &str, ticket: &str, version: (u32, u32, u32)) -> Value {
    let run = json!([{
        "type": "command",
        "command": program,
        "args": [pipe, ticket],
        "timeout": CUT_OFF,
    }]);
    let interrupt = (version >= INTERRUPT_SINCE).then_some(("Interrupt", None));
    let all = EVENTS.into_iter().chain(interrupt).map(|(event, tools)| {
        let group = match tools {
            Some(tools) => json!([{ "matcher": tools, "hooks": run }]),
            None => json!([{ "hooks": run }]),
        };
        (event.to_owned(), group)
    });
    json!({ "hooks": all.collect::<serde_json::Map<_, _>>() })
}
