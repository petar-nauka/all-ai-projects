//! How much of its limits the account has used, as Claude Code in a terminal tells it. It tells it
//! to one program only, the command of its status line, and only after its first answer in the
//! session. DOCUMENTED: `statusline`, "Available data", read on 2026-12-30.

use crate::board::Ticket;
use crate::message::LONGEST_LINE;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The small program, by its name alone. Claude Code gives the command of a status line to Git Bash
/// or to PowerShell, and no form of a path with a space in it means the same in both. So its folder
/// has to be on the PATH of the session.
pub const LIMITS_PROGRAM: &str = "desk-claude-limits";

const PIPES: &str = r"\\.\pipe\";

/// The windows of time that are passed on, in the words of Claude Code, with their minutes.
const WINDOWS: [(&str, u32); 2] = [("five_hour", 300), ("seven_day", 10_080)];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Window {
    /// How long it is.
    pub minutes: u32,
    /// How much of it is used, in percent, as Claude Code gives it.
    pub used: f64,
    /// When it begins anew, in seconds since 1970.
    pub resets_at: i64,
}

/// What one start of Claude Code said of the limits of its account.
#[derive(Debug, Clone, PartialEq)]
pub struct Used {
    pub ticket: Ticket,
    pub windows: Vec<Window>,
}

/// Only this is looked at. All else in what Claude Code gives, the paths among it, is passed over
/// while reading.
#[derive(Deserialize)]
struct Given {
    rate_limits: Option<Value>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    ticket: String,
    limits: Vec<Window>,
}

impl Window {
    fn is_sound(&self) -> bool {
        WINDOWS.iter().any(|(_, minutes)| *minutes == self.minutes)
            && (0.0..=100.0).contains(&self.used)
            && self.resets_at > 0
    }
}

/// The one line, without its end, that is passed on for what the status line is given. `None` when
/// no window is in it: before the first answer, for a login without such limits, and for what is
/// cut or is something else.
pub fn condense_limits(given: impl std::io::Read, ticket: &str) -> Option<String> {
    let given: Given = serde_json::from_reader(given).ok()?;
    let all = given.rate_limits?;
    let window = |(name, minutes): (&str, u32)| {
        // Each can be missing by itself, and one that is not understood does not hide the other.
        let one = Window {
            minutes,
            used: all[name]["used_percentage"].as_f64()?,
            resets_at: all[name]["resets_at"].as_f64()? as i64,
        };
        one.is_sound().then_some(one)
    };
    let limits: Vec<_> = WINDOWS.into_iter().filter_map(window).collect();
    if limits.is_empty() {
        return None;
    }
    let line = serde_json::to_string(&Line { ticket: ticket.into(), limits }).ok()?;
    (line.len() < LONGEST_LINE).then_some(line)
}

/// `None` for a line that is an event, and for one that is not valid.
pub(crate) fn read(line: &str) -> Option<Used> {
    let line: Line = serde_json::from_str(line).ok()?;
    let sound = !line.limits.is_empty() && line.limits.iter().all(Window::is_sound);
    sound.then_some(Used { ticket: Ticket(line.ticket), windows: line.limits })
}

/// The status line of one start: the program, the name of the pipe and the ticket. All are words
/// that no shell reads in another way.
pub(crate) fn status_line(pipe: &str, ticket: &str) -> Value {
    let pipe = pipe.strip_prefix(PIPES).unwrap_or(pipe);
    serde_json::json!({ "type": "command", "command": format!("{LIMITS_PROGRAM} {pipe} {ticket}") })
}

/// The whole name of the pipe that a status line names. A path of any other kind is no pipe.
pub fn pipe_of(name: &str) -> Option<String> {
    let fits = |c: char| c.is_ascii_alphanumeric() || c == '-';
    (!name.is_empty() && name.chars().all(fits)).then(|| format!("{PIPES}{name}"))
}
