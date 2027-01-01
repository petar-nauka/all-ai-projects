//! What Claude Code says of itself and of the account's limit, read out of the lines that the
//! library gives on. The email of the account is in the same answer and is not read here.
//!
//! The labels are those of `message.rs`; the pages were read on 2026-12-29.

use crate::message::{Answer, Notice, Started, silent, text, texts};
use serde_json::Value;

/// DOCUMENTED: `agent-sdk/typescript`, "SDKControlInitializeResponse".
#[derive(Clone, PartialEq, Eq)]
pub struct About {
    pub commands: Vec<Command>,
    pub models: Vec<Model>,
}

/// DOCUMENTED: `agent-sdk/typescript`, "SlashCommand".
#[derive(Clone, PartialEq, Eq)]
pub struct Command {
    /// Without the `/`.
    pub name: String,
    pub description: String,
    /// What comes after the name, such as `[instructions]`.
    pub hint: String,
    pub aliases: Vec<String>,
    /// It is Claude Code's own. An older version does not say it.
    pub builtin: bool,
}

/// DOCUMENTED: `agent-sdk/typescript`, "ModelInfo".
#[derive(Clone, PartialEq, Eq)]
pub struct Model {
    /// The name to ask for it by.
    pub value: String,
    /// The full name behind it.
    pub resolved: Option<String>,
    pub name: String,
    pub description: String,
    /// Empty when it has none, or when Claude Code does not say.
    pub efforts: Vec<String>,
}

/// The limit of the account. DOCUMENTED: `agent-sdk/typescript`, "SDKRateLimitEvent", and
/// `agent-sdk/python`, "RateLimitInfo", for what each means. The name `rateLimitType` in the line
/// is SOURCE: sdk `_internal/message_parser.py`.
#[derive(Clone, PartialEq)]
pub struct Limit {
    /// `allowed`, `allowed_warning` or `rejected`.
    pub status: String,
    /// `five_hour`, `seven_day`, `seven_day_opus`, `seven_day_sonnet` or `overage`.
    pub kind: Option<String>,
    /// How much of it is used, from 0 to 1.
    pub used: Option<f64>,
    /// When it begins anew, in seconds since 1970.
    pub resets_at: Option<i64>,
    /// The subscription is used up, and Claude Code goes on only when more is bought.
    pub needs_credits: bool,
    pub line: Value,
}

/// The answer about the limits, [`Event::UsageAnswered`](crate::Event::UsageAnswered): how much of each is
/// used, and nothing else of it. What the session costs, the plan and what is bought beside it stand in the
/// same answer; they are not read, and the answer goes no further than this file. SOURCE: `sdk.d.ts` of
/// `@anthropic-ai/claude-agent-sdk` 0.3.358, `SDKControlGetUsageResponse`, read on 2026-12-30.
#[derive(Clone, PartialEq)]
pub struct Usage {
    /// Whether this login has limits of a subscription at all, by the words of Claude Code.
    pub has_limits: bool,
    /// Only those with a number.
    pub limits: Vec<Percent>,
}

#[derive(Clone, PartialEq)]
pub struct Percent {
    pub of: Of,
    /// From 0 to 100. The conversation itself tells it from 0 to 1: see [`Limit::used`].
    pub used: f64,
    /// When it begins anew, in seconds since 1970.
    pub resets_at: Option<i64>,
}

#[derive(Clone, PartialEq, Eq)]
pub enum Of {
    FiveHours,
    Week,
    /// The week of one model, by the name that the server gives it, of any length.
    Model(String),
}

/// More models than this are not read out of one answer.
const MOST_MODELS: usize = 8;

silent!(About Command Denied Model Limit Usage Percent Of);

impl About {
    /// From the answer to the first request, [`Event::Greeting`](crate::Event::Greeting). `None`
    /// when Claude Code refused to answer it.
    pub fn read(greeting: &Answer) -> Option<Self> {
        let answer = greeting.0.as_ref().ok()?;
        let models = answer["models"].as_array().into_iter().flatten();
        Some(Self {
            commands: commands(&answer["commands"]),
            models: models.filter_map(Model::read).collect(),
        })
    }
}

impl Model {
    fn read(of: &Value) -> Option<Self> {
        let value = text(&of["value"])?;
        Some(Self {
            name: text(&of["displayName"]).unwrap_or_else(|| value.clone()),
            resolved: text(&of["resolvedModel"]),
            description: text(&of["description"]).unwrap_or_default(),
            efforts: texts(&of["supportedEffortLevels"]),
            value,
        })
    }
}

fn commands(of: &Value) -> Vec<Command> {
    let read = |of: &Value| {
        Some(Command {
            name: text(&of["name"])?,
            description: text(&of["description"]).unwrap_or_default(),
            hint: text(&of["argumentHint"]).unwrap_or_default(),
            aliases: texts(&of["aliases"]),
            builtin: of["builtin"] == true,
        })
    };
    of.as_array().into_iter().flatten().filter_map(read).collect()
}

/// The whole new list, when this line says that the commands have changed. DOCUMENTED:
/// `agent-sdk/typescript`, "SDKCommandsChangedMessage".
pub fn commands_of(notice: &Notice) -> Option<Vec<Command>> {
    let changed = notice.kind == "system/commands_changed" && notice.line["commands"].is_array();
    changed.then(|| commands(&notice.line["commands"]))
}

/// The mode, when this line says that it has changed: also when nobody asked for that, such as after a
/// change to a model that has no auto mode. DOCUMENTED: `agent-sdk/typescript`, "SDKStatusMessage",
/// `permissionMode`, and `permission-modes`, read on 2026-12-30.
pub fn mode_of(notice: &Notice) -> Option<String> {
    let status = notice.kind == "system/status";
    status.then(|| text(&notice.line["permissionMode"])).flatten()
}

/// How much of what Claude started works in the background now, when this line says it: the line holds
/// all of it each time. What Claude Code runs for itself is not counted. DOCUMENTED:
/// `agent-sdk/typescript`, "SDKBackgroundTasksChangedMessage", read on 2026-12-30.
pub fn background_of(notice: &Notice) -> Option<usize> {
    let changed = notice.kind == "system/background_tasks_changed";
    let tasks = notice.line["tasks"].as_array().filter(|_| changed)?;
    Some(tasks.iter().filter(|one| one["ambient"] != true).count())
}

/// What Claude Code did not let itself do, without asking anybody. DOCUMENTED:
/// `agent-sdk/typescript`, "SDKPermissionDeniedMessage", read on 2026-12-30.
#[derive(Clone, PartialEq, Eq)]
pub struct Denied {
    pub tool: String,
    /// The block of the message that this is about.
    pub tool_use: Option<String>,
    /// `classifier` is the check of the auto mode, `rule` a rule of the settings; there are others.
    pub by: Option<String>,
    /// Why, or else what Claude reads about it.
    pub why: String,
}

impl Denied {
    /// `None` for any other line.
    pub fn read(notice: &Notice) -> Option<Self> {
        if notice.kind != "system/permission_denied" {
            return None;
        }
        let line = &notice.line;
        let why = text(&line["decision_reason"]).filter(|why| !why.trim().is_empty());
        Some(Self {
            tool: text(&line["tool_name"])?,
            tool_use: text(&line["tool_use_id"]),
            by: text(&line["decision_reason_type"]),
            why: why.or_else(|| text(&line["message"])).unwrap_or_default(),
        })
    }
}

impl Started {
    /// The commands that need the terminal of this computer, by name. DOCUMENTED:
    /// `agent-sdk/typescript`, "SDKSystemMessage", `terminal_slash_commands`. An older version
    /// does not say it.
    pub fn only_in_a_terminal(&self) -> Vec<String> {
        texts(&self.line["terminal_slash_commands"])
    }
}

impl Limit {
    /// `None` for any other line, and for one that does not say how it stands.
    pub fn read(notice: &Notice) -> Option<Self> {
        if notice.kind != "rate_limit_event" {
            return None;
        }
        let info = &notice.line["rate_limit_info"];
        Some(Self {
            status: text(&info["status"])?,
            kind: text(&info["rateLimitType"]),
            used: info["utilization"].as_f64(),
            resets_at: info["resetsAt"].as_i64(),
            needs_credits: info["errorCode"] == "credits_required",
            line: notice.line.clone(),
        })
    }
}

impl Usage {
    /// `None` when Claude Code refused, and when it does not say whether there are limits. A number that
    /// is none, or is not between 0 and 100, is left out.
    pub(crate) fn read(answer: &Answer) -> Option<Self> {
        let answer = answer.0.as_ref().ok()?;
        let has_limits = answer["rate_limits_available"].as_bool()?;
        let all = &answer["rate_limits"];
        let percent = |of: Of, row: &Value| {
            let used = row["utilization"].as_f64().filter(|used| (0.0..=100.0).contains(used))?;
            Some(Percent { of, used, resets_at: row["resets_at"].as_str().and_then(seconds) })
        };
        let model = |row: &Value| {
            let name = text(&row["display_name"]).filter(|name| !name.trim().is_empty())?;
            percent(Of::Model(name), row)
        };
        let models = all["model_scoped"].as_array().into_iter().flatten().filter_map(model);
        let both = [(Of::FiveHours, "five_hour"), (Of::Week, "seven_day")];
        let both = both.into_iter().filter_map(|(of, name)| percent(of, &all[name]));
        Some(Self { has_limits, limits: both.chain(models.take(MOST_MODELS)).collect() })
    }
}

/// The seconds since 1970 of a time in ISO 8601, such as `2026-12-31T02:20:00.5Z`, or with `+02:00` at its
/// end, to the nearest one.
fn seconds(text: &str) -> Option<i64> {
    let number = |from: usize, to: usize| -> Option<i64> {
        let part = text.get(from..to)?;
        part.bytes().all(|b| b.is_ascii_digit()).then(|| part.parse().ok())?
    };
    let signs = [(4, "-"), (7, "-"), (10, "T"), (13, ":"), (16, ":")];
    if !signs.iter().all(|&(at, sign)| text.get(at..at + 1) == Some(sign)) {
        return None;
    }
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    let (hour, minute, second) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return None;
    }
    let rest = text.get(19..)?;
    let part = rest.strip_prefix('.').unwrap_or_default();
    let more =
        i64::from(part.as_bytes().first().is_some_and(|digit| (b'5'..=b'9').contains(digit)));
    let zone = part.trim_start_matches(|c: char| c.is_ascii_digit());
    let zone = if rest.starts_with('.') { zone } else { rest };
    let before = match zone.get(..1)? {
        "Z" if zone.len() == 1 => 0,
        sign @ ("+" | "-") if zone.len() == 6 && zone.get(3..4) == Some(":") => {
            let at = text.len() - zone.len();
            let ahead = number(at + 1, at + 3)? * 3600 + number(at + 4, at + 6)? * 60;
            if sign == "+" { ahead } else { -ahead }
        }
        _ => return None,
    };
    // The days since 1970 in the calendar of now, with the year begun in March, so that the day that is
    // not in every year is its last.
    let (year, month) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    let days = 365 * year + year.div_euclid(4) - year.div_euclid(100)
        + year.div_euclid(400)
        + (153 * month + 2) / 5
        + day
        - 1
        - 719_468;
    Some(days * 86_400 + hour * 3600 + minute * 60 + second + more - before)
}

#[cfg(test)]
mod tests {
    use super::seconds;

    #[test]
    fn a_time_with_a_zone_is_read_and_anything_else_is_none() {
        for (text, at) in [
            ("1970-01-01T00:00:00Z", 0),
            ("2000-02-29T12:00:00Z", 951_825_600),
            ("2000-03-01T00:00:00Z", 951_868_800),
            ("2026-12-31T02:20:00Z", 1_798_683_600),
            ("2026-12-31T02:20:00.123456+00:00", 1_798_683_600),
            ("2026-12-31T02:19:59.999Z", 1_798_683_600),
            ("2026-12-31T04:20:00+02:00", 1_798_683_600),
            ("2026-12-30T21:20:00-05:00", 1_798_683_600),
        ] {
            assert_eq!(seconds(text), Some(at), "{text}");
        }
        for text in [
            "",
            "soon",
            "1798683600",
            "2026-12-31",
            "2026-12-31T02:20:00",
            "2026-12-31 02:20:00Z",
            "2026-13-31T02:20:00Z",
            "2026-12-31T24:20:00Z",
            "2026-12-31T02:20:00Zlater",
            "2026-12-31T02:20:00.Zz",
            "2026-12-31T02:20:00+0200",
            "+026-12-31T02:20:00Z",
            "2026-12-31T02:20:00.5",
            "двадесет и шести декември",
        ] {
            assert_eq!(seconds(text), None, "{text}");
        }
    }
}
