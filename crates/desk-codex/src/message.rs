//! What the messages of the protocol mean. A message that does not have the expected form
//! is never guessed at: it becomes [`Event::Unknown`].

use crate::error::Error;
use crate::server::End;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Who decides on an approval. There is no default on purpose: since 0.180.0 Codex decides
/// itself in some conversations if nothing is said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reviewer {
    /// Every request reaches the caller of the library.
    Person,
    /// Codex lets a second agent of its own decide. The caller sees [`Event::SelfReview`].
    Codex,
}

impl Reviewer {
    fn name(self) -> &'static str {
        match self {
            Self::Person => "user",
            Self::Codex => "auto_review",
        }
    }

    fn read(value: &Value) -> Option<Self> {
        match value.as_str()? {
            "user" => Some(Self::Person),
            // The second is the earlier name.
            "auto_review" | "guardian_subagent" => Some(Self::Codex),
            _ => None,
        }
    }
}

/// When Codex asks at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Approvals {
    /// For everything that is not known to be harmless.
    Untrusted,
    /// When the agent needs more than the sandbox allows.
    OnRequest,
    /// It never asks. By the source of 0.180.0 what the sandbox does not allow is then refused, and
    /// with [`Sandbox::FullAccess`] nothing is.
    Never,
}

/// What a command may touch without asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sandbox {
    ReadOnly,
    WorkspaceWrite,
    /// No sandbox at all: whatever the user may do on this computer, and the network.
    FullAccess,
}

/// What the settings of Codex say of who may write in a folder: [`crate::Codex::named`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Named {
    /// They name a sandbox: those of the account, or of a trusted project.
    pub sandbox: bool,
    /// The folders that the account itself names, letter by letter: trusted, not trusted, or without a word.
    /// SEEN with 0.180.0 on 2027-01-01: where no sandbox is named, both words let Codex write there.
    pub projects: BTreeMap<String, Option<bool>>,
}

/// How a conversation is held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rules {
    /// The folder of the project, as a full path.
    pub folder: PathBuf,
    pub reviewer: Reviewer,
    /// `None` leaves it to the settings of the profile. The same for the next two.
    pub approvals: Option<Approvals>,
    pub sandbox: Option<Sandbox>,
    pub model: Option<String>,
}

impl Rules {
    pub(crate) fn params(&self) -> Value {
        let mut params = json!({
            "cwd": self.folder.to_string_lossy(),
            "approvalsReviewer": self.reviewer.name(),
        });
        if let Some(approvals) = self.approvals {
            params["approvalPolicy"] = match approvals {
                Approvals::Untrusted => "untrusted".into(),
                Approvals::OnRequest => "on-request".into(),
                Approvals::Never => "never".into(),
            };
        }
        if let Some(sandbox) = self.sandbox {
            params["sandbox"] = match sandbox {
                Sandbox::ReadOnly => "read-only".into(),
                Sandbox::WorkspaceWrite => "workspace-write".into(),
                Sandbox::FullAccess => "danger-full-access".into(),
            };
        }
        if let Some(model) = &self.model {
            params["model"] = model.as_str().into();
        }
        params
    }
}

/// An open conversation, with the rules that Codex says it follows.
#[derive(Debug, Clone, PartialEq)]
pub struct Conversation {
    /// Its number, for a return to it.
    pub id: String,
    pub folder: PathBuf,
    pub model: String,
    /// How long the model thinks, by the name that Codex gives it. `None`: Codex does not say.
    pub effort: Option<String>,
    pub reviewer: Reviewer,
    /// As Codex writes them: they can be others than those that were asked for. A return without a
    /// sandbox can bring back the one that the conversation had: see the README.
    pub approvals: Value,
    pub sandbox: Value,
    /// The earlier turns, as Codex gives them. Empty for a new conversation.
    pub history: Vec<Value>,
}

impl Conversation {
    pub(crate) fn read(answer: &Value) -> Option<Self> {
        let thread = &answer["thread"];
        Some(Self {
            id: text(&thread["id"])?,
            folder: text(&answer["cwd"])?.into(),
            model: text(&answer["model"])?,
            effort: text(&answer["reasoningEffort"]),
            reviewer: Reviewer::read(&answer["approvalsReviewer"])?,
            approvals: answer.get("approvalPolicy")?.clone(),
            sandbox: answer.get("sandbox")?.clone(),
            history: thread["turns"].as_array()?.clone(),
        })
    }
}

/// What a conversation works with now, as Codex says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub model: String,
    pub effort: Option<String>,
}

impl Settings {
    /// The conversation that these are of comes first.
    pub(crate) fn read(method: &str, params: &Value) -> Option<(String, Self)> {
        let settings = &params["threadSettings"];
        (method == SETTINGS).then_some(())?;
        let new = Self { model: text(&settings["model"])?, effort: text(&settings["effort"]) };
        Some((text(&params["threadId"])?, new))
    }
}

/// A model that this account may use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    /// The name for [`Message::model`].
    pub model: String,
    /// The name for people.
    pub name: String,
    pub description: String,
    /// Codex takes it when nobody chooses.
    pub is_default: bool,
    /// How long it can think, the shortest first, as Codex orders them.
    pub efforts: Vec<Effort>,
    pub default_effort: String,
    /// It takes pictures too.
    pub pictures: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effort {
    /// The name for [`Message::effort`].
    pub effort: String,
    pub description: String,
}

impl Model {
    pub(crate) fn read(model: &Value) -> Option<Self> {
        let effort = |e: &Value| {
            Some(Effort {
                effort: text(&e["reasoningEffort"])?,
                description: text(&e["description"])?,
            })
        };
        Some(Self {
            model: text(&model["model"])?,
            name: text(&model["displayName"])?,
            description: text(&model["description"])?,
            is_default: model["isDefault"].as_bool()?,
            efforts: model["supportedReasoningEfforts"]
                .as_array()?
                .iter()
                .map(effort)
                .collect::<Option<_>>()?,
            default_effort: text(&model["defaultReasoningEffort"])?,
            // Codex says that a list which is left out holds both.
            pictures: model["inputModalities"]
                .as_array()
                .is_none_or(|kinds| kinds.iter().any(|kind| kind == "image")),
        })
    }
}

/// A skill that Codex has for a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    /// Without the `$` that stands before it in a message.
    pub name: String,
    pub description: String,
    pub path: String,
    /// Whose it is: `user`, `repo`, `system` or `admin`.
    pub scope: String,
    pub enabled: bool,
}

impl Skill {
    pub(crate) fn read(skill: &Value) -> Option<Self> {
        let short = text(&skill["interface"]["shortDescription"]);
        Some(Self {
            name: text(&skill["name"])?,
            description: short.or_else(|| text(&skill["description"]))?,
            path: text(&skill["path"])?,
            scope: text(&skill["scope"])?,
            enabled: skill["enabled"].as_bool()?,
        })
    }
}

/// What a turn begins with. What is left out stays as it is in the conversation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Message {
    pub text: String,
    /// Each as a `data:` address. Codex takes no address of the network.
    pub pictures: Vec<String>,
    /// Skills that the text names with `$`: the name and the path.
    pub skills: Vec<(String, String)>,
    /// Both hold for this turn and for those after it.
    pub model: Option<String>,
    pub effort: Option<String>,
}

impl Message {
    pub(crate) fn params(&self, conversation: &str) -> Value {
        let mut input = vec![];
        if !self.text.is_empty() || self.pictures.is_empty() {
            input.push(json!({ "type": "text", "text": self.text }));
        }
        input.extend(self.pictures.iter().map(|url| json!({ "type": "image", "url": url })));
        let skill = |(name, path): &(String, String)| json!({ "type": "skill", "name": name, "path": path });
        input.extend(self.skills.iter().map(skill));
        let mut params = json!({ "threadId": conversation, "input": input });
        for (name, value) in [("model", &self.model), ("effort", &self.effort)] {
            if let Some(value) = value {
                params[name] = value.as_str().into();
            }
        }
        params
    }
}

/// One limit of the account: how much of it is used, as Codex says it. What Codex does not say
/// is `None`, and nothing is reckoned here.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Limit {
    /// `codex` is the usual one.
    pub id: String,
    pub name: Option<String>,
    /// Of the two windows Codex gives the shorter one first.
    pub primary: Option<Window>,
    pub secondary: Option<Window>,
    /// A limit of spending of this person in a workspace.
    pub own: Option<Spending>,
    pub credits: Option<Credits>,
    /// Which limit is reached, by the name that Codex gives it.
    pub reached: Option<String>,
    pub spending_reached: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    pub used_percent: i64,
    /// When it begins again, in seconds since 1970.
    pub resets_at: Option<i64>,
    pub minutes: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spending {
    pub used: String,
    /// A number, or `unlimited`: then the percent means nothing.
    pub limit: String,
    pub unit: String,
    pub remaining_percent: i64,
    pub resets_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credits {
    pub has: bool,
    pub unlimited: bool,
    pub balance: Option<String>,
}

impl Limit {
    pub(crate) fn read(limit: &Value) -> Option<Self> {
        limit.as_object()?;
        // `None` outside: it has not the form that is expected.
        fn part<T>(value: &Value, read: impl Fn(&Value) -> Option<T>) -> Option<Option<T>> {
            if value.is_null() { Some(None) } else { read(value).map(Some) }
        }
        let window = |w: &Value| {
            Some(Window {
                used_percent: w["usedPercent"].as_i64()?,
                resets_at: w["resetsAt"].as_i64(),
                minutes: w["windowDurationMins"].as_i64(),
            })
        };
        let spending = |s: &Value| {
            Some(Spending {
                used: text(&s["used"])?,
                limit: text(&s["limit"])?,
                // Codex says that one which is left out is this.
                unit: text(&s["unit"]).unwrap_or_else(|| "credit".into()),
                remaining_percent: s["remainingPercent"].as_i64()?,
                resets_at: s["resetsAt"].as_i64()?,
            })
        };
        let credits = |c: &Value| {
            Some(Credits {
                has: c["hasCredits"].as_bool()?,
                unlimited: c["unlimited"].as_bool()?,
                balance: text(&c["balance"]),
            })
        };
        Some(Self {
            id: text(&limit["limitId"]).unwrap_or_else(|| USUAL.into()),
            name: text(&limit["limitName"]),
            primary: part(&limit["primary"], window)?,
            secondary: part(&limit["secondary"], window)?,
            own: part(&limit["individualLimit"], spending)?,
            credits: part(&limit["credits"], credits)?,
            reached: text(&limit["rateLimitReachedType"]),
            spending_reached: limit["spendControlReached"].as_bool(),
        })
    }

    /// The usual one first, then the others by their names.
    pub(crate) fn all(answer: &Value) -> Option<Vec<Self>> {
        let first = Self::read(&answer["rateLimits"])?;
        let mut all = vec![first];
        if let Some(more) = answer["rateLimitsByLimitId"].as_object() {
            for (id, limit) in more {
                let limit = Self { id: id.clone(), ..Self::read(limit)? };
                if limit.id != all[0].id {
                    all.push(limit);
                }
            }
        }
        all[1..].sort_by(|a, b| a.id.cmp(&b.id));
        Some(all)
    }
}

/// The name of the usual limit, also when Codex leaves it out.
const USUAL: &str = "codex";

/// A file or a folder that Codex found by a part of its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub name: String,
    /// Below the folder that was searched, as Windows writes it.
    pub path: PathBuf,
    pub is_folder: bool,
}

impl Found {
    pub(crate) fn read(file: &Value) -> Option<Self> {
        let is_folder = match file["match_type"].as_str()? {
            "file" => false,
            "directory" => true,
            _ => return None,
        };
        let (name, path) = (text(&file["file_name"])?, text(&file["path"])?.into());
        Some(Self { name, path, is_folder })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Account {
    /// Nobody is logged in. `needed` is false when the chosen provider needs no login.
    None { needed: bool },
    /// A login with ChatGPT. Codex may leave out the email and the workspace.
    Chatgpt { email: Option<String>, plan: String, workspace: Option<String> },
    /// A key of the API: it is billed apart from any subscription.
    ApiKey,
    /// Another kind, by the name that Codex gives it.
    Other(String),
}

impl Account {
    pub(crate) fn read(answer: &Value) -> Option<Self> {
        let needed = answer["requiresOpenaiAuth"].as_bool()?;
        let account = &answer["account"];
        if account.is_null() {
            return Some(Self::None { needed });
        }
        Some(match account["type"].as_str()? {
            "chatgpt" => Self::Chatgpt {
                email: text(&account["email"]),
                plan: text(&account["planType"])?,
                workspace: text(&account["workspaceName"]),
            },
            "apiKey" => Self::ApiKey,
            other => Self::Other(other.into()),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversationState {
    NotLoaded,
    Idle,
    /// At work. It may at the same time wait for an approval or for an answer.
    Active {
        for_approval: bool,
        for_answer: bool,
    },
    Error,
}

impl ConversationState {
    fn read(status: &Value) -> Option<Self> {
        Some(match status["type"].as_str()? {
            "notLoaded" => Self::NotLoaded,
            "idle" => Self::Idle,
            "systemError" => Self::Error,
            "active" => {
                let (mut for_approval, mut for_answer) = (false, false);
                for flag in status["activeFlags"].as_array()? {
                    match flag.as_str()? {
                        "waitingOnApproval" => for_approval = true,
                        "waitingOnUserInput" => for_answer = true,
                        _ => return None,
                    }
                }
                Self::Active { for_approval, for_answer }
            }
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnEnd {
    Completed,
    Interrupted,
    /// `why` are the words of Codex.
    Failed {
        why: String,
        cause: Cause,
    },
}

/// What kind of failure Codex says that it is, by its `codexErrorInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    /// Of the subscription, of the key, or of the money for it.
    Limit,
    /// The login is no longer taken.
    Login,
    /// The service was not reached, or went away before the end.
    Connection,
    /// The service was reached and could not do it.
    Service,
    /// The service would not do it.
    Refused,
    /// This account does not have the model.
    Model,
    /// The conversation is longer than the model can hold.
    Full,
    /// Codex does not say, or says something that is not known here.
    Other,
}

impl Cause {
    fn read(info: &Value) -> Self {
        let with_more = info.as_object().and_then(|all| all.iter().next());
        let name = info.as_str().or(with_more.map(|(name, _)| name.as_str()));
        match name.unwrap_or_default() {
            "usageLimitExceeded"
            | "sessionBudgetExceeded"
            | "apiKeySpendLimitExceeded"
            | "projectSpendLimitExceeded"
            | "organizationSpendLimitExceeded"
            | "gatewaySpendLimitExceeded"
            | "rateLimitExceeded" => Self::Limit,
            REFUSED_LOGIN => Self::Login,
            // With a number the service has answered.
            "httpConnectionFailed"
            | "responseStreamConnectionFailed"
            | "responseStreamDisconnected"
            | "responseTooManyFailedAttempts" => match with_more {
                Some((_, more)) if more["httpStatusCode"].is_number() => Self::Service,
                _ => Self::Connection,
            },
            "serverOverloaded"
            | "internalServerError"
            | "flexUnavailable"
            | "policyCapacityUnavailable" => Self::Service,
            "badRequest"
            | "cyberPolicy"
            | "bioPolicy"
            | "misalignmentPolicyViolation"
            | "inferenceHookDenied" => Self::Refused,
            "modelNotFound" => Self::Model,
            "contextWindowExceeded" => Self::Full,
            _ => Self::Other,
        }
    }
}

impl TurnEnd {
    fn read(turn: &Value) -> Option<Self> {
        Some(match turn["status"].as_str()? {
            "completed" => Self::Completed,
            "interrupted" => Self::Interrupted,
            "failed" => {
                let error = &turn["error"];
                Self::Failed {
                    why: text(&error["message"]).unwrap_or_default(),
                    cause: Cause::read(&error["codexErrorInfo"]),
                }
            }
            _ => return None,
        })
    }
}

/// The number that Codex gave to a request of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestId(pub(crate) Value);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// A new command.
    Run,
    /// Something typed into a command that runs already.
    Input,
    /// Another kind, by the name that Codex gives it.
    Other(String),
}

/// What Codex asks to be allowed.
#[derive(Debug, Clone, PartialEq)]
pub enum Asked {
    /// To run a command. Codex may leave out the command and the folder, for example when it
    /// asks for the network: `networkApprovalContext` in the request then says for what.
    Command { kind: Kind, command: Option<String>, folder: Option<String> },
    /// To write files. `root` is given when it wants to write under this folder from now on.
    /// The changes themselves are in the [`Event::Item`] with the same number.
    FileChange { root: Option<String> },
    /// To have more rights until the end of the turn, as Codex writes them.
    Permissions(Value),
    /// To run a tool of an MCP server. Codex says `server`; a server that asks a question of its own
    /// can write the rest so that it looks like this, and gets nothing by it but the answer.
    Tool {
        server: String,
        tool: String,
        /// The question itself. Codex has one form of it: another one is of the server.
        message: String,
        title: Option<String>,
        about: Option<String>,
        /// `Null`: Codex names none.
        arguments: Value,
    },
    /// An MCP server asks something of the person, in its own words.
    OfServer {
        server: String,
        message: String,
        /// It wants this page to be opened.
        page: Option<String>,
    },
}

/// A request that waits for a decision. Codex stands still until it gets one.
#[derive(Debug, Clone, PartialEq)]
pub struct Approval {
    pub id: RequestId,
    pub conversation: String,
    /// Empty when Codex does not name it, which happens only with an MCP server.
    pub turn: String,
    /// Empty for an MCP server: Codex does not say it.
    pub item: String,
    pub reason: Option<String>,
    pub asked: Asked,
    /// The whole request as it came: a new kind of danger may be named in a field that the
    /// library does not read.
    pub request: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Once, for this request only.
    Accept,
    /// No, and the agent goes on without it.
    Decline,
    /// No, and the turn is interrupted.
    Cancel,
}

/// Codex asks the person something, with one or more questions. Its own description calls
/// this experimental.
#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    pub id: RequestId,
    pub conversation: String,
    pub turn: String,
    pub item: String,
    /// `false`: Codex goes on without waiting for the answer.
    pub blocking: bool,
    pub parts: Vec<Part>,
    /// The whole request as it came.
    pub request: Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// The answer is given under this name.
    pub id: String,
    pub header: String,
    pub text: String,
    /// Empty when any text is an answer.
    pub choices: Vec<Choice>,
    /// Besides the choices, a text of one's own is an answer too.
    pub other: bool,
    /// The answer must not be shown or kept.
    pub secret: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    /// This is what is sent as the answer.
    pub label: String,
    pub description: String,
}

impl Question {
    pub(crate) fn read(id: &Value, method: &str, params: &Value) -> Option<Self> {
        if method != QUESTION {
            return None;
        }
        // Codex leaves these out when they are false.
        let flag = |value: &Value| if value.is_null() { Some(false) } else { value.as_bool() };
        let choice = |c: &Value| {
            Some(Choice { label: text(&c["label"])?, description: text(&c["description"])? })
        };
        let part = |p: &Value| {
            let choices = match &p["options"] {
                Value::Null => vec![],
                some => some.as_array()?.iter().map(choice).collect::<Option<_>>()?,
            };
            Some(Part {
                id: text(&p["id"])?,
                header: text(&p["header"])?,
                text: text(&p["question"])?,
                choices,
                other: flag(&p["isOther"])?,
                secret: flag(&p["isSecret"])?,
            })
        };
        Some(Self {
            id: RequestId(id.clone()),
            conversation: text(&params["threadId"])?,
            turn: text(&params["turnId"])?,
            item: text(&params["itemId"])?,
            blocking: params["isBlocking"].as_bool()?,
            parts: params["questions"].as_array()?.iter().map(part).collect::<Option<_>>()?,
            request: params.clone(),
        })
    }
}

const COMMAND: &str = "item/commandExecution/requestApproval";
const FILE_CHANGE: &str = "item/fileChange/requestApproval";
const PERMISSIONS: &str = "item/permissions/requestApproval";

const QUESTION: &str = "item/tool/requestUserInput";
/// Of an MCP server, or of Codex itself about a tool of one.
const OF_SERVER: &str = "mcpServer/elicitation/request";

/// The requests of Codex that become a [`Question`], the fourth, or an [`Approval`]. Any
/// other is an [`Unknown`] with an `id`: Codex waits for an answer that nobody can give. So is the last
/// one in a form that is not known here.
pub const KNOWN_REQUESTS: [&str; 5] = [COMMAND, FILE_CHANGE, PERMISSIONS, QUESTION, OF_SERVER];

/// READ in the published source of 0.180.0: `core/src/mcp_tool_call.rs` makes the question about a tool,
/// `protocol/src/mcp_approval_meta.rs` has the names.
fn of_server(params: &Value) -> Option<Asked> {
    let server = text(&params["serverName"])?;
    let meta = &params["_meta"];
    let mode = params["mode"].as_str()?;
    // Codex wants nothing written here. A server that does only looks like it.
    let is_empty =
        params["requestedSchema"]["properties"].as_object().is_some_and(|p| p.is_empty());
    if mode == "form" && is_empty && meta["codex_approval_kind"] == "mcp_tool_call" {
        return Some(Asked::Tool {
            server,
            message: text(&params["message"])?,
            tool: text(&meta["tool_name"])?,
            title: text(&meta["tool_title"]),
            about: text(&meta["tool_description"]),
            arguments: meta["tool_params"].clone(),
        });
    }
    let page = match mode {
        "form" | "openai/form" | "openaiForm" => None,
        "url" => Some(text(&params["url"])?),
        _ => return None,
    };
    Some(Asked::OfServer { server, message: text(&params["message"])?, page })
}

impl Approval {
    pub(crate) fn read(id: &Value, method: &str, params: &Value) -> Option<Self> {
        let asked = match method {
            COMMAND => Asked::Command {
                // Older servers do not name it.
                kind: match params["kind"].as_str() {
                    None | Some("command") => Kind::Run,
                    Some("writeStdin") => Kind::Input,
                    Some(other) => Kind::Other(other.into()),
                },
                command: text(&params["command"]),
                folder: text(&params["cwd"]),
            },
            FILE_CHANGE => Asked::FileChange { root: text(&params["grantRoot"]) },
            PERMISSIONS => Asked::Permissions(params.get("permissions")?.clone()),
            OF_SERVER => of_server(params)?,
            _ => return None,
        };
        let place = |name: &str| match text(&params[name]) {
            None if method == OF_SERVER => Some(String::new()),
            place => place,
        };
        Some(Self {
            id: RequestId(id.clone()),
            conversation: text(&params["threadId"])?,
            turn: place("turnId")?,
            item: place("itemId")?,
            reason: text(&params["reason"]),
            asked,
            request: params.clone(),
        })
    }

    /// Whether a "yes" is an answer: not when a server wants something written or a page opened.
    pub fn can_accept(&self) -> bool {
        let Asked::OfServer { page, .. } = &self.asked else { return true };
        let fields = self.request["requestedSchema"]["properties"].as_object();
        page.is_none() && self.request["mode"] == "form" && fields.is_some_and(|f| f.is_empty())
    }

    pub(crate) fn answer(&self, decision: Decision) -> Value {
        if let Asked::Tool { .. } | Asked::OfServer { .. } = self.asked {
            // `persist` would make it hold for later calls too, and is never sent.
            return match decision {
                Decision::Accept => json!({ "action": "accept", "content": {} }),
                Decision::Decline => json!({ "action": "decline" }),
                Decision::Cancel => json!({ "action": "cancel" }),
            };
        }
        if let Asked::Permissions(wanted) = &self.asked {
            // Here a "no" is an empty list of what is granted.
            let granted = if decision == Decision::Accept { wanted.clone() } else { json!({}) };
            return json!({ "permissions": granted, "scope": "turn" });
        }
        let decision = match decision {
            Decision::Accept => "accept",
            Decision::Decline => "decline",
            Decision::Cancel => "cancel",
        };
        json!({ "decision": decision })
    }
}

/// A message that the library does not understand, as it came.
#[derive(Debug, Clone, PartialEq)]
pub struct Unknown {
    /// Codex waits for an answer to it: see [`KNOWN_REQUESTS`].
    pub request: Option<RequestId>,
    /// For a line that is not a message of the protocol, `not a message`; for an answer that
    /// nobody waits for, `late answer`.
    pub method: String,
    pub message: Value,
}

/// In the words of Codex: `cached` is a part of `input`, and the thinking is a part of `output`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tokens {
    pub input: u64,
    pub cached: u64,
    pub output: u64,
}

impl Tokens {
    fn read(value: &Value) -> Option<Self> {
        Some(Self {
            input: count(&value["inputTokens"])?,
            cached: count(&value["cachedInputTokens"])?,
            output: count(&value["outputTokens"])?,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Conversation {
        conversation: String,
        state: ConversationState,
    },
    /// The rules that the conversation follows from now on; the last two as Codex writes them. With
    /// them the model or its effort may have changed: see [`Codex::settings`](crate::Codex::settings).
    Rules {
        conversation: String,
        /// Nothing: Codex names none, or one that is not known here.
        reviewer: Option<Reviewer>,
        approvals: Value,
        sandbox: Value,
    },
    TurnStarted {
        conversation: String,
        turn: String,
    },
    TurnEnded {
        conversation: String,
        turn: String,
        end: TurnEnd,
    },
    /// The next part of an answer.
    Text {
        conversation: String,
        turn: String,
        item: String,
        text: String,
    },
    /// A message, a command or a change of files begins or is finished. The finished one is
    /// what counts, also for the text of an answer.
    Item {
        conversation: String,
        turn: String,
        finished: bool,
        item: Value,
    },
    /// Waits until [`Codex::answer`](crate::Codex::answer) is called.
    Approval(Approval),
    /// Waits until [`Codex::reply`](crate::Codex::reply) is called.
    Question(Question),
    /// Codex waits for this request no more, and it was not answered here. It can also be the
    /// number of an [`Unknown`] request.
    RequestGone(RequestId),
    /// Codex reviews a request itself, or has finished doing so.
    SelfReview {
        conversation: String,
        turn: String,
        finished: bool,
        review: Value,
    },
    /// Something went wrong in a turn. With `goes_on` Codex tries again by itself.
    Trouble {
        conversation: String,
        turn: String,
        message: String,
        goes_on: bool,
    },
    /// How much of what the model can hold the conversation takes now, in tokens.
    Fill {
        conversation: String,
        turn: String,
        used: u64,
        /// `None`: Codex does not say how much it can hold.
        whole: Option<u64>,
        /// Everything that the conversation has used until now, and its last question.
        total: Option<Tokens>,
        last: Option<Tokens>,
    },
    /// Codex gave this turn to another model than the one of the conversation.
    Rerouted {
        conversation: String,
        turn: String,
        model: String,
    },
    /// Codex says something new of one limit of the account. What is `None` in it is not known
    /// here, and what was known before still holds.
    Limits(Limit),
    /// The login has changed: ask for the account again before the next turn.
    AccountChanged,
    Unknown(Unknown),
    /// The last event, exactly once.
    Ended(End),
}

/// The notifications of Codex that become an event of their own. Any other is an [`Unknown`].
pub const KNOWN_NOTIFICATIONS: [&str; 15] = [
    "thread/status/changed",
    SETTINGS,
    "thread/tokenUsage/updated",
    "model/rerouted",
    "turn/started",
    "turn/completed",
    "item/agentMessage/delta",
    "item/started",
    "item/completed",
    "item/autoApprovalReview/started",
    "item/autoApprovalReview/completed",
    "error",
    "account/updated",
    "account/rateLimits/updated",
    RESOLVED,
];

const SETTINGS: &str = "thread/settings/updated";

/// Handled by the server, which knows what waits.
pub(crate) const RESOLVED: &str = "serverRequest/resolved";

/// `None` for a notification that the library does not know or cannot read.
pub(crate) fn read_notification(method: &str, params: &Value) -> Option<Event> {
    if method == "account/updated" {
        return Some(Event::AccountChanged);
    }
    if method == "account/rateLimits/updated" {
        return Limit::read(&params["rateLimits"]).map(Event::Limits);
    }
    let conversation = text(&params["threadId"])?;
    let turn = || text(&params["turnId"]);
    Some(match method {
        "thread/status/changed" => {
            Event::Conversation { conversation, state: ConversationState::read(&params["status"])? }
        }
        "thread/tokenUsage/updated" => Event::Fill {
            conversation,
            turn: turn()?,
            // Of the last question to the model, which holds the whole conversation.
            used: count(&params["tokenUsage"]["last"]["totalTokens"])?,
            whole: count(&params["tokenUsage"]["modelContextWindow"]),
            total: Tokens::read(&params["tokenUsage"]["total"]),
            last: Tokens::read(&params["tokenUsage"]["last"]),
        },
        "model/rerouted" => {
            Event::Rerouted { conversation, turn: turn()?, model: text(&params["toModel"])? }
        }
        SETTINGS => {
            let settings = &params["threadSettings"];
            Event::Rules {
                conversation,
                reviewer: Reviewer::read(&settings["approvalsReviewer"]),
                approvals: settings["approvalPolicy"].clone(),
                sandbox: settings["sandboxPolicy"].clone(),
            }
        }
        "turn/started" => Event::TurnStarted { conversation, turn: text(&params["turn"]["id"])? },
        "turn/completed" => Event::TurnEnded {
            conversation,
            turn: text(&params["turn"]["id"])?,
            end: TurnEnd::read(&params["turn"])?,
        },
        "item/agentMessage/delta" => Event::Text {
            conversation,
            turn: turn()?,
            item: text(&params["itemId"])?,
            text: text(&params["delta"])?,
        },
        "item/started" | "item/completed" => Event::Item {
            conversation,
            turn: turn()?,
            finished: method == "item/completed",
            item: params.get("item")?.clone(),
        },
        "item/autoApprovalReview/started" | "item/autoApprovalReview/completed" => {
            Event::SelfReview {
                conversation,
                turn: turn()?,
                finished: method == "item/autoApprovalReview/completed",
                review: params.clone(),
            }
        }
        "error" => Event::Trouble {
            conversation,
            turn: turn()?,
            message: text(&params["error"]["message"])?,
            goes_on: params["willRetry"].as_bool()?,
        },
        _ => return None,
    })
}

const REFUSED_LOGIN: &str = "unauthorized";

/// The turn that this notification says has failed because of the login. Codex says it twice:
/// in the `error` after which it does not try again, and in the turn that has failed.
pub(crate) fn login_refused(method: &str, params: &Value) -> Option<String> {
    let (turn, error) = match method {
        "error" if params["willRetry"] == false => (&params["turnId"], &params["error"]),
        "turn/completed" if params["turn"]["status"] == "failed" => {
            (&params["turn"]["id"], &params["turn"]["error"])
        }
        _ => return None,
    };
    text(turn).filter(|_| error["codexErrorInfo"] == REFUSED_LOGIN)
}

/// The version of the server, from the text by which it presents itself to others:
/// `project-desk/0.180.0 (Windows 10.0.26300; x86_64) unknown (project-desk; 0.1.0)`. The name
/// in front is the one that the client gave, so it must not hold a `/`.
pub(crate) fn version(answer: &Value) -> Result<(u32, u32, u32), Error> {
    let presents = answer["userAgent"].as_str().unwrap_or_default();
    let found = presents
        .split_once('/')
        .and_then(|(_, rest)| rest.split_whitespace().next())
        .ok_or(Error::Version(None))?;
    let unknown = || Error::Version(Some(found.into()));
    let mut parts = found.split('.').map(str::parse);
    match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(Ok(a)), Some(Ok(b)), Some(Ok(c)), None) => Ok((a, b, c)),
        _ => Err(unknown()),
    }
}

/// Without `\\?\` in front: many programs do not understand it as their folder.
pub(crate) fn is_full(path: &Path) -> bool {
    path.is_absolute() && !path.as_os_str().to_string_lossy().starts_with(r"\\?\")
}

fn text(value: &Value) -> Option<String> {
    value.as_str().map(Into::into)
}

/// The protocol has a sign before these numbers; less than nothing makes no sense.
fn count(value: &Value) -> Option<u64> {
    value.as_i64().map(|n| n.max(0).unsigned_abs())
}
