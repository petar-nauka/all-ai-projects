//! What a conversation with Claude Code has beside what every conversation has: how it stands,
//! the kinds of its own, and what Claude Code asks and does, in the words of the common part.

use crate::inside::Inside;
use desk_claude::{Mode, Of, Permission, Usage};
use desk_talk::above::Goes;
use desk_talk::{
    Ask, Beside, Change, Earlier, Field, How, LastTurn, Queued, Request, Rests, Server, Turn,
    Waits, Wrote, holds_more, is_hidden_sign,
};
use desk_words::{say, text};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub type Entry = desk_talk::Entry<Own>;
pub type Update = desk_talk::Update<Top, Own>;

/// The tool by which Claude asks the person something. DOCUMENTED: `agent-sdk/user-input`.
pub(crate) const QUESTION: &str = "AskUserQuestion";

/// How the conversation stands, for the line above it.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Top {
    pub server: Server,
    pub turn: Option<Turn>,
    /// Nothing was started yet, and only a press starts it: the kept conversation, or a new one.
    pub rests: Option<Rests>,
    pub earlier: Option<Earlier>,
    pub unread: Option<String>,
    pub unkept: Option<String>,
    pub missing: bool,
    /// The person is asked whether Claude Code may be started in this folder, and nothing is
    /// started until the "yes".
    pub asks_trust: Option<String>,
    /// What stands in that folder, while the question does.
    pub folder_has: Option<Inside>,
    pub problem: Option<Problem>,
    pub conversation: Option<Open>,
    /// See [`What::service`](crate::What::service).
    pub service: Option<String>,
    pub waiting: usize,
    /// What was not understood, by its name, since the program was started.
    pub unknown: BTreeMap<String, u64>,
    /// What Claude Code told and the conversation does not show, by its name.
    pub notices: BTreeMap<String, u64>,
    pub last: Option<LastTurn>,
    /// Why the last turn failed: see [`Told::why`](crate::Told::why).
    pub why: Option<&'static str>,
    /// The message that waits for the end of the turn.
    pub queued: Option<Queued>,
    /// The text of another computer that can go with the first message: see
    /// [`Letter::above`](crate::Letter::above).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub above: Option<Goes>,
    /// With what the next start will be made. What the person changed in a conversation, and Claude
    /// Code took, is here too.
    pub choice: Choice,
    /// The model that was asked for in the conversation and has not answered yet.
    pub asked_model: Option<String>,
    /// The model that the last answer names, since the program was started. The one of the
    /// conversation can be only what Claude Code was started with.
    pub answers: Option<String>,
    /// Who approves here, as the person chose it. It goes with every start.
    pub who: Who,
    /// The one that Claude Code was asked for and has not confirmed yet. Until then nothing is sent.
    pub asked_who: Option<Who>,
    /// And that takes longer than it should.
    pub late: bool,
    /// The person chose to approve while a turn works. It is taken when that turn has ended, before
    /// anything new is sent. There is no such wish for „Claude сам“.
    pub after_turn: bool,
    /// How much of what Claude started works in the background, also between the turns.
    pub background: usize,
    /// As Claude Code gave them at the start. Empty until then.
    pub commands: Vec<Command>,
    pub models: Vec<Model>,
    /// What Claude Code told last of each limit of the account.
    pub limits: Vec<Limit>,
}

/// What the person chose. Nothing: Claude Code decides by itself.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Choice {
    pub model: Option<String>,
    pub effort: Option<String>,
}

/// Who approves what Claude Code wants to do. There is no third: see [`desk_claude::Mode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Who {
    /// Every request comes to the person.
    #[default]
    Person,
    /// Claude Code by itself. What it still asks waits for the person, as any other request.
    Claude,
}

impl Who {
    /// The value of `--permission-mode` for it.
    pub fn name(self) -> &'static str {
        self.mode().name()
    }

    pub(crate) fn mode(self) -> Mode {
        match self {
            Self::Person => Mode::Asks,
            Self::Claude => Mode::Auto,
        }
    }
}

/// The levels of effort that the page names. DOCUMENTED: `model-config`, "Adjust effort level", read
/// on 2026-12-29. `ultracode`, which that page calls a setting and no level, is not offered.
pub(crate) const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Command {
    /// Without the `/`.
    pub name: String,
    pub description: String,
    pub hint: String,
    /// It is made for a terminal, and may do nothing here.
    pub terminal: bool,
}

/// The one that the page on this mode names as an example of those that need the terminal.
/// DOCUMENTED: `headless`, the note on commands, read on 2026-12-29.
const TERMINAL: &str = "login";

pub(crate) fn commands(all: Vec<desk_claude::Command>, terminal: &[String]) -> Vec<Command> {
    let of = |one: desk_claude::Command| Command {
        terminal: one.name == TERMINAL || terminal.contains(&one.name),
        name: one.name,
        description: short(&one.description),
        hint: short(&one.hint),
    };
    all.into_iter().map(of).collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Model {
    pub value: String,
    pub name: String,
    pub efforts: Vec<String>,
}

pub(crate) fn models(all: Vec<desk_claude::Model>) -> Vec<Model> {
    let of = |one: desk_claude::Model| Model {
        value: one.value,
        name: short(&one.name),
        efforts: one.efforts,
    };
    all.into_iter().map(of).collect()
}

/// See [`desk_claude::Limit`].
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Limit {
    pub status: String,
    pub kind: Option<String>,
    pub used: Option<f64>,
    /// In seconds since 1970.
    pub resets_at: Option<i64>,
    pub needs_credits: bool,
}

impl From<desk_claude::Limit> for Limit {
    fn from(one: desk_claude::Limit) -> Self {
        Self {
            status: one.status,
            kind: one.kind,
            used: one.used,
            resets_at: one.resets_at,
            needs_credits: one.needs_credits,
        }
    }
}

/// Whether these words are a refusal of a model that was asked for in the conversation. DOCUMENTED:
/// `errors`, "Request errors", read on 2026-12-29: "Model not found", "Model is not a recognized
/// model id", "Couldn't confirm model with the API", "API error when checking the picked model",
/// "Model is restricted by your organization's settings".
pub(crate) fn refuses_model(words: &str) -> bool {
    let words = words.trim();
    let model = words.starts_with("Model ");
    let says = |all: &[&str]| all.iter().any(|one| words.contains(one));
    (model
        && says(&[
            "not found",
            "is not a recognized model id",
            "is restricted by",
            "is not available",
        ]))
        || words.starts_with("Couldn't confirm model")
        || words.ends_with("model not changed")
}

/// Whether these words say that it was taken. The beginning of the first is DOCUMENTED: `errors`,
/// where the default cannot be saved; that of the second is of `changelog`. That every success begins
/// so is UNVERIFIED: with other words nothing is told as chosen.
pub(crate) fn takes(words: &str) -> bool {
    let words = words.trim();
    words.starts_with("Set model to ") || words.starts_with("Effort level set to ")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Problem {
    /// It was not started.
    Start { why: String },
    /// It says that it works in another mode than the person chose, such as one in which it can act
    /// without asking. It was ended. Never the one that only plans: it does less than either.
    Mode { mode: String },
    /// It did not take „Claude сам“ at the start: its words. It was ended before anything was sent.
    NotByItself { words: String },
    /// Claude Code does not have the conversation any more. What is read stays, and only a new one
    /// can begin.
    Gone,
    /// The host did not let it be started: see [`Talks::asking`](crate::Talks::asking).
    Account,
}

/// The opened conversation.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Open {
    /// It is in a terminal now, and nothing is started for it here. Kept on the disk too: a closing
    /// does not bring it back.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub handed: bool,
    /// The number by which Claude Code finds it again.
    pub id: String,
    pub folder: String,
    /// In the words of Claude Code, once it has said them.
    pub version: Option<String>,
    pub model: Option<String>,
    pub mode: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Own {
    /// A helper that Claude started says something.
    Helper { text: String },
    /// What the person said to Claude with a refusal.
    Words { words: String },
    /// Lines that Project Desk does not understand: by their names, and how many had none
    /// because they were no whole lines.
    Strange { names: BTreeMap<String, u64>, broken: u64 },
    /// Claude Code did not take the model that the person asked for: its words.
    Refused { name: String, words: String },
    /// Claude Code did not take „Claude сам“ in the conversation: its words. The person approves, as
    /// before.
    StillAsks { words: String },
    /// Claude Code did not let this be done, and asked nobody. `check`: by the check of the auto mode,
    /// and else by a rule or a setting.
    Blocked { tool: String, check: bool, why: String },
    /// The person added this to a turn, and the turn was stopped before Claude read it.
    NotRead { text: String },
    /// From here on Claude knows more than what stands here: the conversation goes on by the number
    /// that the host has. `other`: it is another one than that above.
    Unseen { other: bool },
    /// The conversation went to a terminal, or came back from it.
    Handed { back: bool },
    /// The person chose anew who approves, and what worked in the background ended with the program.
    Cut,
    /// Claude Code never said in which mode it works: that it is this one is not certain.
    Unnamed { who: Who },
}

impl desk_talk::Own for Own {}

/// How far the use of a tool has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Did {
    Began,
    Good,
    Failed,
    /// The person said no.
    Refused,
    /// The turn or the program ended before its result.
    Unknown,
}

impl Did {
    /// In the words of the common part.
    fn status(self) -> String {
        let word = match self {
            Self::Began => "inProgress",
            Self::Good => "completed",
            Self::Failed => "failed",
            Self::Refused => "declined",
            Self::Unknown => "endUnknown",
        };
        word.into()
    }

    /// Beside a tool that the common part has no line of its own for: only when it did not end well.
    fn end(self) -> Option<String> {
        (self != Self::Good).then(|| self.status())
    }

    /// The same in words, as 0.4.0 kept it in the line: whoever goes back to it still sees it. The page
    /// takes it away. Not needed from 0.6 on.
    fn before(self) -> &'static str {
        match self {
            Self::Began => " (започна)",
            Self::Good => "",
            Self::Failed => " (неуспешно)",
            Self::Refused => " (отказано)",
            Self::Unknown => " (започна, краят не се знае)",
        }
    }
}

/// Whether a tool takes the conversation to a copy of the project or back from it. DOCUMENTED:
/// `EnterWorktree` and `ExitWorktree`. By a part of the name, so that a new one like them counts too.
pub(crate) fn moves(tool: &str) -> bool {
    tool.contains("Worktree")
}

/// The names of the tools and of what goes into them are of the pages of Claude Code.
/// DOCUMENTED: `agent-sdk/typescript`, "Tool Input Types". What has another form is
/// shown as a tool without a line of its own.
pub(crate) fn command(tool: &str, input: &Value) -> Option<String> {
    let runs = matches!(tool, "Bash" | "PowerShell");
    runs.then(|| input["command"].as_str().map(Into::into)).flatten()
}

fn changes(tool: &str, input: &Value) -> Option<Vec<Change>> {
    let path = input["file_path"].as_str()?;
    let signed = |sign: char, text: &str| -> String {
        text.lines().map(|line| format!("{sign}{line}\n")).collect()
    };
    let edit = |one: &Value| {
        let (old, new) = (one["old_string"].as_str()?, one["new_string"].as_str()?);
        Some(signed('-', old) + &signed('+', new))
    };
    let (how, diff) = match tool {
        // Whether there is such a file already is not said.
        "Write" => ("whole", signed('+', input["content"].as_str()?)),
        "Edit" => ("update", edit(input)?),
        _ => return None,
    };
    Some(vec![Change { path: path.into(), how: how.into(), to: None, diff }])
}

/// The file that a tool has written, for the host: also with a tool that has no line of its own here.
/// `more` is what Claude Code says of the result beside the text for Claude, or null. DOCUMENTED:
/// `agent-sdk/typescript`, "Write" and "NotebookEdit" of the output types, read on 2026-12-31.
pub(crate) fn wrote(tool: &str, input: &Value, more: &Value) -> Option<Wrote> {
    let (name, how) = match tool {
        "Write" => match more["type"].as_str() {
            Some("create") => ("file_path", How::Made),
            Some("update") => ("file_path", How::Changed),
            _ => ("file_path", How::Whole),
        },
        "NotebookEdit" if more["error"].as_str().is_some_and(|why| !why.is_empty()) => return None,
        "Edit" => ("file_path", How::Changed),
        "NotebookEdit" => ("notebook_path", How::Changed),
        _ => return None,
    };
    Some(Wrote { path: input[name].as_str()?.into(), how, to: None })
}

/// The names of the models in it come from a server, and stand in one short row.
pub(crate) fn usage(mut told: Usage) -> Usage {
    const LONGEST: usize = 40;
    for one in &mut told.limits {
        if let Of::Model(name) = &mut one.of {
            *name = short_to(name, LONGEST);
        }
    }
    told
}

/// One line, short, with nothing in it that hides.
pub(crate) fn short(text: &str) -> String {
    short_to(text, 200)
}

fn short_to(text: &str, longest: usize) -> String {
    let seen = |c: char| match c {
        c if c.is_whitespace() => ' ',
        c if is_hidden_sign(c) => '⍰',
        c => c,
    };
    let mut short: String = text.trim().chars().take(longest).map(seen).collect();
    if text.trim().chars().count() > longest {
        short.push('…');
    }
    short
}

/// What Claude did with a tool.
pub(crate) fn did(tool: &str, input: &Value, how: Did, folder: &str) -> Entry {
    if let Some(command) = command(tool, input) {
        return Entry::Command { command, folder: folder.into(), status: how.status(), code: None };
    }
    if let Some(changes) = changes(tool, input) {
        return Entry::Files { changes, status: how.status() };
    }
    const TELLS: [&str; 9] = [
        "file_path",
        "path",
        "notebook_path",
        "pattern",
        "url",
        "query",
        "description",
        "skill",
        "prompt",
    ];
    let about = TELLS.iter().find_map(|name| input[*name].as_str()).map(short);
    let about = about.unwrap_or_default();
    let (what, about) = if let Some(outside) = tool.strip_prefix("mcp__") {
        ("mcpToolCall".into(), [short(outside), about].join(" ").trim_end().to_owned())
    } else if tool == "WebSearch" {
        ("webSearch".into(), about)
    } else {
        (short(tool), about)
    };
    Entry::Did { what, text: (about + how.before()).trim_start().into(), end: how.end() }
}

/// A request for permission, whole. What the card has no place for opens the raw request on it.
pub(crate) fn request(number: u32, asked: &Permission) -> Entry {
    let (tool, input) = (&*asked.tool, &asked.input);
    let (command, changes) = (command(tool, input), changes(tool, input));
    let (what, shown): (String, &[&str]) = match (&command, &changes) {
        (Some(_), _) => ("command".into(), &["command", "description"]),
        (_, Some(_)) if tool == "Write" => ("files".into(), &["file_path", "content"]),
        (_, Some(_)) => ("files".into(), &["file_path", "old_string", "new_string"]),
        // No name of the card itself can come from here.
        _ => (say!("инструмент {}", "tool {}", short(tool)), &[]),
    };
    let mut more = Map::new();
    if command.is_some() || changes.is_some() {
        let says = |value: &Value| !value.is_null() && *value != false;
        let fields = input.as_object().into_iter().flatten();
        let rest = fields.filter(|(name, value)| !shown.contains(&&***name) && says(value));
        more.extend(rest.map(|(name, value)| (name.clone(), value.clone())));
    }
    if let Some(path) = &asked.blocked_path {
        more.insert("blocked_path".into(), path.clone().into());
    }
    let words = [
        asked.title.as_deref(),
        asked.description.as_deref(),
        input["description"].as_str().filter(|_| command.is_some()),
        asked.reason.as_deref(),
    ];
    let mut reasons: Vec<&str> = vec![];
    for one in words.into_iter().flatten().filter(|one| !one.trim().is_empty()) {
        if !reasons.contains(&one) {
            reasons.push(one);
        }
    }
    Entry::Request(Request {
        number,
        what,
        reason: (!reasons.is_empty()).then(|| reasons.join(" · ")),
        command,
        folder: None,
        root: None,
        network: None,
        permissions: (!more.is_empty()).then_some(Value::Object(more)),
        changes: changes.unwrap_or_default(),
        server: None,
        elsewhere: asked.helper.is_some(),
        raw: asked.line["request"].clone(),
        state: Waits::Waiting,
    })
}

/// What the row of „Общ преглед“ has to know of a request beside the common card. A field that a later
/// version brings is not known here, and then the card is opened.
pub(crate) fn beside(request: &Request, project: &Path) -> Beside {
    // MEASURED, 2.1.358, a command that was asked about: these came. The title, the reason, its code and the
    // helper are from `types.py` of the SDK and from the texts in the program.
    // A path that it names in the project is known and not said on the row: it widens nothing.
    const KNOWN: [(&str, Field); 14] = [
        ("subtype", Field::Text),
        ("tool_name", Field::Text),
        ("display_name", Field::Text),
        ("tool_use_id", Field::Text),
        ("title", Field::Text),
        ("description", Field::Text),
        ("decision_reason", Field::Text),
        ("decision_reason_type", Field::Text),
        ("decision_reason_code", Field::Text),
        ("decision_reason_rule_source", Field::Text),
        ("agent_id", Field::Text),
        ("blocked_path", Field::Text),
        ("input", Field::Any),
        ("permission_suggestions", Field::Any),
    ];
    // How long it may take is not said either.
    const INPUT: [(&str, Field); 3] =
        [("command", Field::Text), ("description", Field::Text), ("timeout", Field::Number)];
    let raw = &request.raw;
    // MEASURED: a folder that a command makes in the project is named here too.
    let outside = raw["blocked_path"].as_str().is_some_and(|path| !is_inside(path, project));
    Beside {
        warns: outside || raw["input"]["run_in_background"] == true,
        more: holds_more(raw, &KNOWN) || holds_more(&raw["input"], &INPUT),
        ..Beside::default()
    }
}

/// Without a look at the disk. One with `..` in it is not followed, and so it is not inside.
fn is_inside(path: &str, project: &Path) -> bool {
    let parts = |path: &Path| -> Vec<String> {
        path.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).collect()
    };
    let (path, project) = (parts(Path::new(path)), parts(project));
    path.starts_with(&project) && !path.iter().any(|part| part == "..")
}

/// What stands beside the header of a question that takes several answers: the common card has a
/// choice of one.
fn several_words() -> &'static str {
    text(
        "може повече от едно: избери „Друго“ и ги напиши със запетая",
        "more than one is possible: choose “Other” and write them with commas between",
    )
}

/// The questions of Claude with their choices. Nothing when they have another form than the one
/// that the pages give: then the request is shown as it came.
pub(crate) fn questions(input: &Value) -> Option<Vec<Ask>> {
    let all = input["questions"].as_array().filter(|all| !all.is_empty())?;
    let (mut texts, mut parts) = (BTreeSet::new(), vec![]);
    for (at, asked) in all.iter().enumerate() {
        let text = asked["question"].as_str()?;
        // The answers go back by the text.
        if !texts.insert(text) {
            return None;
        }
        let several = asked["multiSelect"] == true;
        let header = asked["header"].as_str().unwrap_or(desk_words::text("Въпрос", "Question"));
        let choice = |one: &Value| {
            let more = one["description"].as_str().unwrap_or_default();
            Some((one["label"].as_str()?.to_owned(), more.to_owned()))
        };
        let choices = asked["options"].as_array().into_iter().flatten().map(choice);
        parts.push(Ask {
            id: at.to_string(),
            header: if several {
                format!("{header} · {}", several_words())
            } else {
                header.into()
            },
            text: text.into(),
            choices: choices.collect::<Option<_>>()?,
            other: true,
            secret: false,
            answer: None,
        });
    }
    Some(parts)
}

/// What goes back to Claude: its own input, as it came, with the answers of the person beside the
/// questions. DOCUMENTED for the SDK: `agent-sdk/user-input`, "Response format". That it holds
/// without the SDK is UNVERIFIED. Nothing when a question has no answer.
pub(crate) fn answered(input: &Value, answers: &BTreeMap<String, String>) -> Option<Value> {
    let all = input["questions"].as_array()?;
    let mut given = Map::new();
    for (at, asked) in all.iter().enumerate() {
        let answer = answers.get(&at.to_string()).map(|a| a.trim()).filter(|a| !a.is_empty())?;
        let labels: Vec<_> = asked["options"].as_array()?.iter().map(|o| &o["label"]).collect();
        let parts: Vec<Value> = answer.split(',').map(|part| part.trim().into()).collect();
        // Only what is wholly made of the choices is a choice of several.
        let several = asked["multiSelect"] == true && parts.iter().all(|p| labels.contains(&p));
        let answer = if several { Value::Array(parts) } else { answer.into() };
        given.insert(asked["question"].as_str()?.into(), answer);
    }
    let mut input = input.clone();
    input["answers"] = Value::Object(given);
    Some(input)
}

/// The names of causes that a host may hear and write down: those of Claude Code that are known,
/// so that no word of a conversation can come among them. The other two are what it means, in both languages.
const CAUSES: [(&str, &str, &str); 13] = [
    (
        "authentication_failed",
        "Входът в Claude Code липсва или вече не важи.",
        "The login in Claude Code is missing or no longer valid.",
    ),
    (
        "billing_error",
        "Има проблем с плащането на абонамента.",
        "There is a problem with the payment of the subscription.",
    ),
    (
        "rate_limit",
        "Лимитът на абонамента е стигнат.",
        "The limit of the subscription has been reached.",
    ),
    ("overloaded", "Услугата е претоварена.", "The service is overloaded."),
    ("server_error", "Услугата отговори с грешка.", "The service answered with an error."),
    ("invalid_request", "Услугата не прие заявката.", "The service did not accept the request."),
    ("model_not_found", "Моделът не е намерен.", "The model was not found."),
    ("max_output_tokens", "Отговорът стана твърде дълъг.", "The answer became too long."),
    (
        "error_during_execution",
        "Claude Code срещна грешка, докато работеше.",
        "Claude Code met an error while it was working.",
    ),
    (
        "error_max_turns",
        "Стигнат е най-големият брой стъпки в един ход.",
        "The largest number of steps in one turn has been reached.",
    ),
    (
        "error_max_budget_usd",
        "Стигната е зададената граница за разход.",
        "The set limit on spending has been reached.",
    ),
    (
        "error_max_structured_output_retries",
        "Отговорът не дойде в исканата форма.",
        "The answer did not come in the form that was asked for.",
    ),
    (
        SERVER_ENDED,
        "Claude Code спря по средата на хода.",
        "Claude Code stopped in the middle of the turn.",
    ),
];
pub(crate) const SERVER_ENDED: &str = "server_ended";
pub(crate) const LIMIT: &str = "rate_limit";
const UNKNOWN: &str = "unknown";

/// The name of a cause for the host, and what it means in words for the person.
pub(crate) fn cause(name: &str) -> (&'static str, Option<&'static str>) {
    let known = CAUSES.iter().find(|(one, ..)| *one == name);
    known.map_or((UNKNOWN, None), |(name, bg, en)| (name, Some(text(bg, en))))
}

/// The same with a model of another service, which is paid from a credit and knows a key and not a
/// login. `said` are the English words of Claude Code. DOCUMENTED: the sentences that are looked for
/// here, `errors`, read on 2026-12-30. Which of the names above comes with them the page does not say.
pub(crate) fn cause_with(service: &str, name: &str, said: &str) -> Option<String> {
    let said = said.to_lowercase();
    let by_words = [
        ("credit balance", "billing_error"),
        ("invalid api key", "authentication_failed"),
        ("request rejected (429)", "rate_limit"),
    ];
    let name = by_words.iter().find(|(words, _)| said.contains(words)).map_or(name, |(_, of)| of);
    if said.contains("unable to connect to api") {
        return Some(say!(
            "Няма връзка с {service}. Виж дали компютърът има интернет.",
            "There is no connection with {service}. See whether the computer has internet."
        ));
    }
    Some(match name {
        "authentication_failed" => {
            say!(
                "{service} не прие ключа. Виж дали още важи и дали е същият в „Тайни“.",
                "{service} did not accept the key. See whether it is still valid and whether it is the same one in “Secrets”."
            )
        }
        "billing_error" => {
            say!(
                "Кредитът ти в {service} не стига или плащането не мина. Натисни „Виж разхода“.",
                "Your credit at {service} is not enough, or the payment did not go through. Press “See the spending”."
            )
        }
        "rate_limit" => say!(
            "{service} спря заявките: стигнат е лимит на услугата или кредитът е свършил. Натисни „Виж разхода“.",
            "{service} stopped the requests: a service limit has been reached or the credit is used up. Press “See the spending”."
        ),
        "model_not_found" => say!(
            "{service} няма този модел или ключът ти няма достъп до него. Друг се избира в „Акаунти“.",
            "{service} does not have this model, or your key has no access to it. Another one is chosen in “Accounts”."
        ),
        other => return cause(other).1.map(Into::into),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn what_claude_did_is_told_by_the_lines_of_the_common_part() {
        let of = |tool: &str, input: Value, how| did(tool, &input, how, "C:\\п");
        assert_eq!(
            of("Bash", json!({ "command": "dir" }), Did::Began),
            Entry::Command {
                command: "dir".into(),
                folder: "C:\\п".into(),
                status: "inProgress".into(),
                code: None
            }
        );
        let input = json!({ "file_path": "а.md", "old_string": "1\n2", "new_string": "3" });
        let Entry::Files { changes, status } = of("Edit", input, Did::Refused) else { panic!() };
        assert_eq!((&*changes[0].diff, &*status), ("-1\n-2\n+3\n", "declined"));
        let input = json!({ "file_path": "а.md", "content": "1\n2" });
        let Entry::Files { changes, .. } = of("Write", input, Did::Good) else { panic!() };
        assert_eq!((&*changes[0].how, &*changes[0].diff), ("whole", "+1\n+2\n"));
        for (tool, input, how, what, text, end) in [
            ("Read", json!({ "file_path": "а" }), Did::Good, "Read", "а", None),
            (
                "Read",
                json!({ "file_path": "а" }),
                Did::Failed,
                "Read",
                "а (неуспешно)",
                Some("failed"),
            ),
            (
                "Read",
                json!({}),
                Did::Unknown,
                "Read",
                "(започна, краят не се знае)",
                Some("endUnknown"),
            ),
            ("Bash", json!({ "other": 1 }), Did::Good, "Bash", "", None),
            ("Edit", json!({ "file_path": "а" }), Did::Good, "Edit", "а", None),
            (
                "mcp__поща__чети",
                json!({ "query": "x" }),
                Did::Good,
                "mcpToolCall",
                "поща__чети x",
                None,
            ),
            ("WebSearch", json!({ "query": "в\nреме" }), Did::Good, "webSearch", "в реме", None),
            ("a\u{202e}b", json!({}), Did::Good, "a⍰b", "", None),
        ] {
            let end = end.map(Into::into);
            assert_eq!(
                of(tool, input, how),
                Entry::Did { what: what.into(), text: text.into(), end }
            );
        }
    }

    fn questions_of(more: Value) -> Value {
        let choice = |label: &str| json!({ "label": label, "description": "" });
        json!({ "questions": [
            { "question": "Кой?", "header": "Цвят", "multiSelect": false, "options": [choice("Син")] },
            { "question": "Кои?", "header": "Части", "multiSelect": true,
                "options": [choice("Увод"), choice("Край")] },
        ], "more": more })
    }

    #[test]
    fn an_answer_goes_back_beside_the_questions_as_they_came() {
        let input = questions_of(json!(5));
        let answers = |of: &[(&str, &str)]| {
            of.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect::<BTreeMap<String, String>>()
        };
        let back = answered(&input, &answers(&[("0", "Син"), ("1", " Увод, Край ")])).unwrap();
        assert_eq!(back["answers"], json!({ "Кой?": "Син", "Кои?": ["Увод", "Край"] }));
        assert_eq!((&back["questions"], &back["more"]), (&input["questions"], &json!(5)));
        // One's own words are not taken for a choice, and a comma in the first question says nothing.
        let back = answered(&input, &answers(&[("0", "Син, но блед"), ("1", "Увод, друго")]));
        assert_eq!(
            back.unwrap()["answers"],
            json!({ "Кой?": "Син, но блед", "Кои?": "Увод, друго" })
        );
        assert_eq!(answered(&input, &answers(&[("0", "Син")])), None);
        assert_eq!(answered(&input, &answers(&[("0", "Син"), ("1", " ")])), None);
    }

    #[test]
    fn questions_of_another_form_are_not_drawn_as_questions() {
        assert_eq!(questions(&questions_of(json!(1))).unwrap().len(), 2);
        let one = json!({ "question": "Кой?", "options": [] });
        for bad in [
            json!({}),
            json!({ "questions": [] }),
            json!({ "questions": [{ "header": "без въпрос" }] }),
            json!({ "questions": [one, one] }),
            json!({ "questions": [{ "question": "Кой?", "options": [{ "name": "друго" }] }] }),
        ] {
            assert_eq!(questions(&bad), None, "{bad}");
        }
    }

    #[test]
    fn only_a_known_name_of_a_cause_goes_out() {
        assert_eq!(cause("rate_limit").0, "rate_limit");
        assert_eq!(cause("a private word"), ("unknown", None));
        // With a service nothing is said of a subscription or of a login.
        for (name, ..) in CAUSES {
            let words = cause_with("Ollama", name, "").unwrap();
            assert!(!words.contains("абонамент") && !words.contains("Входът"), "{words}");
        }
        let of = |name, said| cause_with("Ollama", name, said).unwrap_or_default();
        assert!(of("unknown", "Credit balance is too low").contains("Виж разхода"));
        assert!(of("unknown", "Invalid API key · Fix external API key").contains("не прие ключа"));
        assert!(of("unknown", "API Error: Request rejected (429)").contains("спря заявките"));
        assert!(
            of("unknown", "API Error: Unable to connect to API (x)")
                .contains("Няма връзка с Ollama")
        );
        assert_eq!(cause_with("Ollama", "a private word", "Something else"), None);
    }
}
