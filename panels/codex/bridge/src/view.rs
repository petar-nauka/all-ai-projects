//! What the panel shows, in the words of the web side. The bridge keeps it, so that a panel
//! can leave the page and come back.

use crate::inside::Inside;
use desk_codex::{
    Account, Asked, ConversationState, Kind, Part, Review, Reviewer, Sandbox, Target,
};
use desk_talk::above::{self, Goes};
use desk_talk::{
    Ask, Beside, By, Change, Earlier, Field, Fill, How, LastTurn, Mark, Named, OfServer, Picture,
    Place, Queued, Ran, Request, Rests, Sent, Server, Turn, Waits, Wrote, files, holds_more,
    one_of,
};
use serde::de::IntoDeserializer;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// The line of states and facts above the conversation.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Top {
    pub server: Server,
    /// Of Codex, as it said itself.
    pub version: Option<String>,
    /// The library was not tried with this version, and the person has let it in.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub untried: bool,
    pub problem: Option<Problem>,
    pub account: Option<Who>,
    /// Why the next turn does not begin.
    pub hold: Option<Hold>,
    /// The host was asked about the account and has not said yes. It shows the question to the
    /// person, so the panel shows none of its own.
    pub waits_for_account: bool,
    pub conversation: Option<Open>,
    /// What holds now, by the last answer of Codex. It lives here alone and is written nowhere: every
    /// start and every other conversation begins with the person.
    #[serde(skip_serializing_if = "Approves::is_person")]
    pub approves: Approves,
    /// Codex is being started again with this one, and nothing is sent until it has answered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asked_approves: Option<Approves>,
    /// The person approves again when the turn that goes on is over, before the next message.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub after_turn: bool,
    pub state: Option<Doing>,
    pub turn: Option<Turn>,
    /// How the last turn ended, since this server was started; nothing while one goes on.
    pub last: Option<LastTurn>,
    /// Why it failed, by one of the names of [`Told::why`](crate::Told::why).
    pub why: Option<Word>,
    /// How many requests and questions wait for the person.
    pub waiting: usize,
    /// Messages of Codex that are not understood, by name.
    pub unknown: BTreeMap<String, u64>,
    /// What the person chose for the next turns.
    pub choice: Choice,
    /// How much of what the model can hold the conversation takes, once Codex has said it.
    pub fill: Option<Fill>,
    /// The choice that was kept from an earlier time is no longer offered, and was dropped.
    /// Until the next message or the next choice.
    pub gone: Option<Gone>,
    /// The text of another computer that can go with the first message: see [`Letter::above`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub above: Option<Goes>,
    /// How much of its limits the account has used. `None` while Codex has not said it for the
    /// login that is confirmed now.
    pub limits: Option<Limits>,
    /// The turn that goes on makes the conversation shorter, and takes no message.
    pub compacts: bool,
    /// The turn that goes on is a review of this. It takes no message either.
    pub reviews: Option<Reviewed>,
    /// The second agent of Codex is deciding on a request. It can take minutes, and until then the command
    /// that waits for it looks as if it has begun.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub decides: bool,
    /// Nothing was started yet, and nothing starts before the press of the person.
    pub rests: Option<Rests>,
    /// What the project has set for Codex waits for the answer of the person, and nothing starts before it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asks_trust: Option<AsksTrust>,
    /// The answer that this start of Codex goes by: whether it uses what the project has set. Nothing when
    /// nothing is set there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uses_project: Option<bool>,
    /// Codex is not on this computer, as it was looked for last: nothing starts.
    pub missing: bool,
    /// What stands in the conversation is from before the program was closed, until Codex has
    /// returned to it.
    pub earlier: Option<Earlier>,
    /// Why something from before the closing is not shown.
    pub unread: Option<String>,
    /// Why the conversation, as it stands now, is not on the disk.
    pub unkept: Option<String>,
    /// The message that waits for the end of the turn, or was not sent then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queued: Option<Queued>,
}

/// The question about what a project has set for Codex.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AsksTrust {
    pub folder: String,
    pub inside: Inside,
    /// The person has answered for this folder before, and something there is no longer the same.
    pub again: bool,
}

/// One of a few fixed words. It has a name of its own, because serde would borrow a `&str`.
pub(crate) type Word = &'static str;

/// What stands in a conversation with Codex.
pub type Entry = desk_talk::Entry<Own>;
pub type Update = desk_talk::Update<Top, Own>;

/// The kinds that are of Codex alone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Own {
    /// The person asked for a review.
    Review { of: Reviewed, sent: Sent },
    /// What a review ended with.
    Findings {
        form: Form,
        /// The words of Codex about the whole. Markdown.
        words: String,
        parts: Vec<Piece>,
    },
    /// Codex decided on a request of its own. Nothing more is known of one in a form that is not known
    /// here, and of one from the time when the person was to decide.
    SelfReview {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        decided: Option<Decided>,
    },
}

/// What the reviewer inside Codex decided.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decided {
    /// `command`, `input`, `files`, `network`, `tool` or `permissions`.
    pub what: String,
    /// The command, the files, the address, the tool.
    pub about: String,
    /// `approved`, `denied`, `timedOut` or `aborted`: only with the first one it was done.
    pub how: String,
    /// In the words of the reviewer.
    pub why: Option<String>,
}

/// Codex calls the form of these notices unstable. Nothing when anything in it is new.
pub fn decided(params: &Value) -> Option<Decided> {
    let (action, review) = (&params["action"], &params["review"]);
    let text = |name: &str| action[name].as_str().map(String::from);
    let all = |name: &str, between: &str| {
        let parts = action[name].as_array()?.iter().map(Value::as_str).collect::<Option<Vec<_>>>();
        parts.map(|parts| parts.join(between))
    };
    let (what, about) = match action["type"].as_str()? {
        "command" => ("command", text("command")?),
        "execve" => ("command", all("argv", " ")?),
        "writeStdin" => ("input", text("stdin")?),
        "applyPatch" => ("files", all("files", ", ")?),
        "networkAccess" => ("network", text("target")?),
        "mcpToolCall" => ("tool", format!("{}: {}", text("server")?, text("toolName")?)),
        "requestPermissions" => ("permissions", text("reason").unwrap_or_default()),
        _ => return None,
    };
    let how = review["status"].as_str()?;
    if !["approved", "denied", "timedOut", "aborted"].contains(&how) {
        return None;
    }
    let why = review["rationale"].as_str().filter(|why| !why.trim().is_empty());
    Some(Decided { what: what.into(), about, how: how.into(), why: why.map(Into::into) })
}

/// Who approves what Codex wants to do, from the narrowest to the widest.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "camelCase")]
pub enum Approves {
    /// Every request comes to the person.
    #[default]
    Person,
    /// A second agent of Codex decides in the place of the person.
    Codex,
    /// Nobody is asked, and there is no sandbox.
    All,
}

impl Approves {
    #[allow(clippy::trivially_copy_pass_by_ref, reason = "serde asks for it")]
    pub(crate) fn is_person(&self) -> bool {
        *self == Self::Person
    }

    /// Which of the three these rules are, by what Codex says of a conversation. Nothing for a
    /// mixture, and for names that are not known here.
    pub(crate) fn of(open: &Open) -> Option<Self> {
        let asks = open.approvals == "on-request" || open.approvals == "untrusted";
        match (open.reviewer, asks, !is_open(&open.sandbox)) {
            ("person", true, true) => Some(Self::Person),
            ("codex", true, true) => Some(Self::Codex),
            ("person", false, false) if open.approvals == "never" => Some(Self::All),
            _ => None,
        }
    }

    /// Whether these rules allow more than this choice.
    pub(crate) fn is_passed_by(self, open: &Open) -> bool {
        self != Self::All && Self::of(open).is_none_or(|now| now > self)
    }
}

/// Whether nothing holds what a command does. A kind that is not known here counts as such.
pub(crate) fn is_open(sandbox: &Value) -> bool {
    !matches!(sandbox["type"].as_str(), Some("readOnly" | "workspaceWrite"))
}

impl desk_talk::Own for Own {
    fn over(&mut self) {
        if let Self::Review { sent, .. } = self
            && *sent == Sent::Sending
        {
            *sent = Sent::Unsure;
        }
    }

    fn says(&self) -> Option<String> {
        let Self::Findings { words, parts, .. } = self else { return None };
        let part = |piece: &Piece| match piece {
            Piece::Finding { title, body, .. } => format!("{title}\n{body}"),
            Piece::Text { text } => text.clone(),
        };
        let all: Vec<_> = std::iter::once(words.clone()).chain(parts.iter().map(part)).collect();
        Some(all.join("\n"))
    }
}

fn who_reviews<'de, D: Deserializer<'de>>(from: D) -> Result<Word, D::Error> {
    one_of(from, &[reviewer(Reviewer::Person), reviewer(Reviewer::Codex)])
}

fn which_sandbox<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Word>, D::Error> {
    let Some(word) = Option::<String>::deserialize(from)? else { return Ok(None) };
    let known = [Sandbox::ReadOnly, Sandbox::WorkspaceWrite].map(sandbox);
    one_of(word.into_deserializer(), &known).map(Some)
}

/// What is reviewed, for the person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "what", rename_all = "camelCase")]
pub enum Reviewed {
    /// What is not committed.
    Changes,
    Commit {
        short: String,
        title: String,
    },
    Branch {
        name: String,
    },
    /// Another kind, in the words of Codex.
    Other {
        words: String,
    },
}

impl From<Target> for Reviewed {
    fn from(target: Target) -> Self {
        match target {
            Target::Uncommitted => Self::Changes,
            Target::Commit { sha, title } => {
                let short = sha.chars().take(7).collect();
                Self::Commit { short, title: title.unwrap_or_default() }
            }
            Target::Branch(name) => Self::Branch { name },
            Target::Other(words) => Self::Other { words },
        }
    }
}

/// What the person asks to be reviewed, out of what [`Reviewable`] offered last.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "what", rename_all = "camelCase")]
pub enum Wanted {
    Changes,
    /// By [`Commit::sha`].
    Commit {
        sha: String,
    },
    Branch {
        name: String,
    },
}

/// What can be reviewed now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reviewable {
    pub repository: Repository,
    /// Whether Codex can read the changes, by what it says of its sandbox on this Windows: in a
    /// review it asks nobody, and without a sandbox it then refuses its own commands. `None`: it
    /// did not say.
    pub reads: Option<bool>,
}

/// The repository of a project, by the words of Git.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum Repository {
    None,
    /// There is no Git on this computer, or not where programs are looked for.
    NoGit,
    /// Git did not say, and why.
    Unclear {
        why: String,
    },
    Here {
        /// The folder of the repository, when the project is only a part of it.
        top: Option<String>,
        /// The open branch, if one is open.
        branch: Option<String>,
        /// Files with changes that are not committed, and new ones (a new folder is one).
        changed: usize,
        new: usize,
        /// The newest first.
        commits: Vec<Commit>,
        branches: Vec<Branch>,
        /// There are more branches than these.
        more: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Commit {
    pub sha: String,
    pub short: String,
    pub title: String,
    /// In seconds since 1970.
    pub at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Branch {
    pub name: String,
    /// How many commits the open branch has that this one has not. `None`: Git did not say.
    pub own: Option<u32>,
}

/// How much of its limits the account has used, as Codex gives it. Nothing here is reckoned.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Limits {
    /// The usual limit first.
    pub all: Vec<Limit>,
    /// Codex answered, and this login has no limit that it can tell.
    pub none: bool,
    /// Why the last reading gave nothing. What was read before it stays, with its time.
    pub why: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Limit {
    pub id: String,
    pub name: Option<String>,
    pub primary: Option<Window>,
    pub secondary: Option<Window>,
    /// A limit of spending of this person in a workspace.
    pub own: Option<Spending>,
    pub credits: Option<Credits>,
    /// Which limit is reached, by the name that Codex gives it.
    pub reached: Option<String>,
    pub spending_reached: Option<bool>,
}

/// Every time here is in seconds since 1970.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Window {
    pub used_percent: i64,
    pub resets_at: Option<i64>,
    pub minutes: Option<i64>,
    /// When Codex said it.
    pub at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Spending {
    pub used: String,
    /// A number, or `unlimited`.
    pub limit: String,
    pub unit: String,
    pub remaining_percent: i64,
    pub resets_at: i64,
    pub at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Credits {
    pub has: bool,
    pub unlimited: bool,
    pub balance: Option<String>,
}

impl Limit {
    /// What Codex said at this time.
    pub(crate) fn of(limit: desk_codex::Limit, at: i64) -> Self {
        let window = |w: desk_codex::Window| Window {
            used_percent: w.used_percent,
            resets_at: w.resets_at,
            minutes: w.minutes,
            at,
        };
        Self {
            id: limit.id,
            name: limit.name,
            primary: limit.primary.map(window),
            secondary: limit.secondary.map(window),
            own: limit.own.map(|s| Spending {
                used: s.used,
                limit: s.limit,
                unit: s.unit,
                remaining_percent: s.remaining_percent,
                resets_at: s.resets_at,
                at,
            }),
            credits: limit.credits.map(|c| Credits {
                has: c.has,
                unlimited: c.unlimited,
                balance: c.balance,
            }),
            reached: limit.reached,
            spending_reached: limit.spending_reached,
        }
    }

    fn is_empty(&self) -> bool {
        self.primary.is_none()
            && self.secondary.is_none()
            && self.own.is_none()
            && self.reached.is_none()
            && self.spending_reached != Some(true)
    }

    /// Codex describes what it sends by itself as sparse: what is not in it stays as it was.
    fn take(&mut self, new: Self) {
        fn put<T>(old: &mut Option<T>, new: Option<T>) {
            if new.is_some() {
                *old = new;
            }
        }
        put(&mut self.name, new.name);
        put(&mut self.primary, new.primary);
        put(&mut self.secondary, new.secondary);
        put(&mut self.own, new.own);
        put(&mut self.credits, new.credits);
        put(&mut self.reached, new.reached);
        put(&mut self.spending_reached, new.spending_reached);
    }
}

impl Limits {
    /// A whole answer.
    pub(crate) fn of(all: Vec<Limit>) -> Self {
        let none = all.iter().all(Limit::is_empty);
        Self { all, none, why: None }
    }

    /// One that Codex sent by itself.
    pub(crate) fn take(&mut self, new: Limit) {
        match self.all.iter_mut().find(|old| old.id == new.id) {
            Some(old) => old.take(new),
            None => self.all.push(new),
        }
        self.none = self.all.iter().all(Limit::is_empty);
    }
}

/// A kept choice that is not in the list of Codex any more.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Gone {
    pub model: String,
    /// Only this is gone, and the model is still offered.
    pub effort: Option<String>,
    /// What goes on in its place.
    pub now: By,
}

/// The model and the effort that the person chose. What is `None` was not chosen, and Codex
/// goes on with what it has.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Choice {
    pub model: Option<String>,
    pub effort: Option<String>,
}

/// A model that Codex offers for this account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    pub model: String,
    pub name: String,
    pub description: String,
    pub is_default: bool,
    /// The name of each and what Codex says of it.
    pub efforts: Vec<(String, String)>,
    pub default_effort: String,
    /// It takes pictures.
    pub pictures: bool,
}

impl From<desk_codex::Model> for Offer {
    fn from(model: desk_codex::Model) -> Self {
        Self {
            model: model.model,
            name: model.name,
            description: model.description,
            is_default: model.is_default,
            efforts: model.efforts.into_iter().map(|e| (e.effort, e.description)).collect(),
            default_effort: model.default_effort,
            pictures: model.pictures,
        }
    }
}

/// A skill that can be named in a message. Its path stays here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Skill {
    pub name: String,
    pub description: String,
    pub scope: String,
    #[serde(skip)]
    pub(crate) path: String,
}

impl From<desk_codex::Skill> for Skill {
    fn from(skill: desk_codex::Skill) -> Self {
        let desk_codex::Skill { name, description, path, scope, .. } = skill;
        Self { name, description, scope, path }
    }
}

/// What the person sends.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Letter {
    pub text: String,
    pub pictures: Vec<Picture>,
    /// By name, from the list that [`Talks::skills`](crate::Talks::skills) gave.
    pub skills: Vec<String>,
    /// In the order of the text, from [`Talks::find_files`](crate::Talks::find_files).
    pub files: Vec<Named>,
    /// The person gives Codex also the text of another computer that stands above.
    pub above: bool,
    /// Its name for [`Talks::outcome`](crate::Talks::outcome). Codex does not get it.
    pub mark: Option<Mark>,
    /// Who approved when it was decided to send it. It does not go when that is another one now.
    pub under: Option<Approves>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Problem {
    /// The library cannot speak with this version of Codex.
    Version {
        found: Option<String>,
        /// The versions that it was tried with.
        checked: Vec<String>,
        /// It is a newer one, and its description does not have all that the library uses, or it gave none.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        differs: bool,
    },
    /// A newer version than those that were tried. Its messages are known, and it waits for the person: see
    /// [`Talks::let_in`](crate::Talks::let_in).
    Untried {
        found: String,
        /// Of the file that was looked at: the answer is for this one.
        #[serde(skip)]
        number: String,
    },
    /// Nobody is logged in.
    Login,
    /// Codex would let somebody else than the person decide.
    Reviewer,
    /// Codex did not take who approves. Nothing was sent.
    NotTaken {
        wanted: Approves,
        /// Its words, when it refused.
        why: Option<String>,
        /// The rules that it answered with instead.
        got: Option<Got>,
    },
    /// The earlier conversation cannot be opened.
    Return {
        why: String,
    },
    Other {
        why: String,
    },
}

/// The rules of a conversation in the words of Codex.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Got {
    pub reviewer: Word,
    pub approvals: Value,
    pub sandbox: String,
}

impl From<&Open> for Got {
    fn from(open: &Open) -> Self {
        let sandbox = open.sandbox["type"].as_str().unwrap_or_default().into();
        Self { reviewer: open.reviewer, approvals: open.approvals.clone(), sandbox }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Hold {
    /// The login has changed and Codex is being asked for the new one.
    AccountChecked,
    /// Another account than the one that the person has seen.
    AccountChanged,
    /// Codex did not say who is logged in.
    AccountUnknown,
    /// Codex says that it holds rules that allow more than the person chose.
    Reviewer,
}

/// Who is logged in. A part that Codex does not give is empty, never left out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Who {
    Nobody,
    Chatgpt { email: Option<String>, plan: String, workspace: Option<String> },
    ApiKey,
    Other { name: String },
}

impl From<Account> for Who {
    fn from(account: Account) -> Self {
        match account {
            Account::None { .. } => Self::Nobody,
            Account::Chatgpt { email, plan, workspace } => Self::Chatgpt { email, plan, workspace },
            Account::ApiKey => Self::ApiKey,
            Account::Other(name) => Self::Other { name },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Open {
    /// Its number, for a return after Project Desk was closed.
    pub id: String,
    pub folder: String,
    pub model: String,
    /// How long the model thinks. `None`: Codex does not say.
    pub effort: Option<String>,
    /// `person`, `codex` or `other`. The last is never kept.
    #[serde(deserialize_with = "who_reviews")]
    pub reviewer: Word,
    /// When Codex asks, in its own words.
    pub approvals: Value,
    /// The sandbox that was asked for, and what Codex says it is.
    #[serde(deserialize_with = "which_sandbox")]
    pub sandbox_asked: Option<Word>,
    pub sandbox: Value,
}

/// One that Codex names and this version does not know.
pub(crate) const OTHER: Word = "other";

pub fn reviewer(who: Reviewer) -> &'static str {
    match who {
        Reviewer::Person => "person",
        Reviewer::Codex => "codex",
    }
}

pub fn sandbox(what: Sandbox) -> &'static str {
    match what {
        Sandbox::ReadOnly => "readOnly",
        Sandbox::WorkspaceWrite => "workspaceWrite",
        Sandbox::FullAccess => "dangerFullAccess",
    }
}

/// Of the conversation, by the last event about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Doing {
    NotLoaded,
    Idle,
    Works,
    WaitsForApproval,
    WaitsForAnswer,
    Error,
}

impl From<ConversationState> for Doing {
    fn from(state: ConversationState) -> Self {
        match state {
            ConversationState::NotLoaded => Self::NotLoaded,
            ConversationState::Idle => Self::Idle,
            ConversationState::Active { for_approval: true, .. } => Self::WaitsForApproval,
            ConversationState::Active { for_answer: true, .. } => Self::WaitsForAnswer,
            ConversationState::Active { .. } => Self::Works,
            ConversationState::Error => Self::Error,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Form {
    /// There are findings.
    List,
    /// Codex named none.
    Nothing,
    /// Codex named none, and none of its commands went well, so nobody can say that it has read
    /// the changes.
    Unread,
    /// Codex named none in a review of an earlier time, and how its commands went is not kept.
    Earlier,
    /// Words in which there may be findings, in a form that is not known here.
    Words,
    /// It ended and said nothing.
    Silent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Piece {
    Finding {
        title: String,
        /// From 0, the gravest, to 3. `None`: Codex did not say.
        grave: Option<u8>,
        place: Place,
        from: u32,
        to: u32,
        /// Markdown.
        body: String,
    },
    /// Something between the findings in a form that is not known here.
    Text { text: String },
}

/// What a review ended with, for the conversation. `read`: whether a command of it went well;
/// `None` when nobody knows any more. Nothing for a review that did not say anything.
pub(crate) fn findings(project: &Path, review: Review, read: Option<bool>) -> Option<Entry> {
    let (words, parts) = match review {
        Review::Empty => return None,
        Review::Words(words) => {
            let form = match read {
                _ if !is_plain(&words) => Form::Words,
                Some(false) => Form::Unread,
                Some(true) => Form::Nothing,
                None => Form::Earlier,
            };
            return Some(Entry::Own(Own::Findings { form, words, parts: vec![] }));
        }
        Review::Found { words, parts } => (words, parts),
    };
    let mut places = BTreeMap::new();
    let parts = parts.into_iter().map(|part| match part {
        desk_codex::Piece::Text(text) => Piece::Text { text },
        desk_codex::Piece::Finding(f) => {
            let place = places.entry(f.path).or_insert_with_key(|path| files::place(project, path));
            Piece::Finding {
                title: f.title,
                grave: f.grave,
                place: place.clone(),
                from: f.from,
                to: f.to,
                body: f.body,
            }
        }
    });
    Some(Entry::Own(Own::Findings { form: Form::List, words, parts: parts.collect() }))
}

/// One paragraph with nothing in it that looks like a list or a mark of a finding: so Codex
/// writes when it found nothing.
fn is_plain(words: &str) -> bool {
    let listed = |line: &str| {
        let line = line.trim_start();
        let number = line.trim_start_matches(|c: char| c.is_ascii_digit());
        line.starts_with(['-', '*', '+', '#', '|', '>', '•', '`', '{', '['])
            || (number.len() < line.len() && number.starts_with(['.', ')']))
    };
    let marked = |n| words.contains(&format!("[P{n}]"));
    words.chars().count() <= 1_200
        && !words.contains("\n\n")
        && !words.lines().any(listed)
        && !(0..4).any(marked)
}

/// The changes of files in an item of Codex.
pub fn changes(item: &Value) -> Vec<Change> {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let changes = item["changes"].as_array().into_iter().flatten();
    changes
        .map(|c| Change {
            path: text(&c["path"]),
            how: text(&c["kind"]["type"]),
            to: c["kind"]["move_path"].as_str().map(Into::into),
            diff: text(&c["diff"]),
        })
        .collect()
}

/// What the files of an item of Codex became, now that it has written them.
pub fn wrote(item: &Value) -> Vec<Wrote> {
    let one = |change: Change| {
        let how = match (&*change.how, &change.to) {
            ("add", _) => How::Made,
            ("delete", _) => How::Deleted,
            ("update", Some(_)) => How::Moved,
            ("update", None) => How::Changed,
            // A kind that is not known here: that it is written is all that is known.
            _ => How::Whole,
        };
        Wrote { path: change.path, how, to: change.to }
    };
    changes(item).into_iter().map(one).collect()
}

/// How a command of Codex ended, and its number. `stopped`: the turn is being stopped.
/// `codex app-server generate-json-schema` of 0.180.0 has these words of its state.
pub fn ran(item: &Value, stopped: bool) -> (Ran, Option<i64>) {
    let code = item["exitCode"].as_i64();
    let end = match (item["status"].as_str(), code) {
        (Some("declined"), _) => Ran::Refused,
        (Some("completed"), Some(0)) => Ran::Good,
        _ if stopped => Ran::Interrupted,
        (Some("completed" | "failed"), Some(_)) => Ran::Failed,
        // Without a number nothing says that it ran to its end.
        _ => Ran::Unknown,
    };
    (end, code)
}

/// The name of an MCP server for the person. One that the host gave, whose names are in `own`, is without the
/// ending that is new with each start; of any other it is said that it is not from the host.
fn server_name(name: &str, own: &[String]) -> (String, bool) {
    if !own.iter().any(|one| one == name) {
        return (name.into(), true);
    }
    (name.rsplit_once('-').map_or(name, |(before, _)| before).into(), false)
}

/// A request of Codex for approval, whole.
pub fn request(
    number: u32,
    approval: &desk_codex::Approval,
    elsewhere: bool,
    own: &[String],
) -> Request {
    let mut request = Request {
        number,
        what: String::new(),
        reason: approval.reason.clone(),
        command: None,
        folder: None,
        root: None,
        network: approval.request.get("networkApprovalContext").filter(|n| !n.is_null()).cloned(),
        permissions: None,
        changes: vec![],
        server: None,
        elsewhere,
        raw: approval.request.clone(),
        state: Waits::Waiting,
    };
    match &approval.asked {
        Asked::Command { kind, command, folder } => {
            request.what = match kind {
                Kind::Run => "command".into(),
                Kind::Input => "input".into(),
                Kind::Other(name) => name.clone(),
            };
            request.command.clone_from(command);
            request.folder.clone_from(folder);
        }
        Asked::FileChange { root } => {
            request.what = "files".into();
            request.root.clone_from(root);
        }
        Asked::Permissions(wanted) => {
            request.what = "permissions".into();
            request.folder = approval.request["cwd"].as_str().map(Into::into);
            request.permissions = Some(wanted.clone());
        }
        Asked::Tool { server, tool, message, title, about, arguments } => {
            // READ in the source of 0.180.0, `build_mcp_tool_approval_fallback_message`.
            let usual = format!("Allow the {server} MCP server to run tool \"{tool}\"?");
            let (name, foreign) = server_name(server, own);
            request.what = "tool".into();
            request.server = Some(Box::new(OfServer {
                name,
                foreign,
                tool: Some(tool.clone()),
                title: title.clone(),
                words: about.clone(),
                question: Some(message.clone()).filter(|message| *message != usual),
                given: Some(arguments.clone()).filter(|given| !given.is_null()),
                page: None,
                yes: approval.can_accept(),
            }));
        }
        Asked::OfServer { server, message, page } => {
            let (name, foreign) = server_name(server, own);
            request.what = "serverAsks".into();
            request.server = Some(Box::new(OfServer {
                name,
                foreign,
                tool: None,
                title: None,
                words: Some(message.clone()),
                question: None,
                given: None,
                page: page.clone(),
                yes: approval.can_accept(),
            }));
        }
    }
    request
}

/// What the row of „Общ преглед“ has to know of a request beside the common card. A field that a later
/// version brings is not known here, and then the card is opened.
pub fn beside(request: &Request) -> Beside {
    // `codex app-server generate-json-schema --experimental` of 0.180.0. Not among them, so that the card is
    // opened: `additionalPermissions`, `environmentId`, which says that it runs elsewhere, and
    // `networkApprovalContext`, with what is proposed for it.
    // A folder outside the project takes no "yes" away: the card does not warn of it, and the row names it.
    const KNOWN: [(&str, Field); 12] = [
        ("threadId", Field::Text),
        ("turnId", Field::Text),
        ("itemId", Field::Text),
        ("approvalId", Field::Text),
        ("startedAtMs", Field::Number),
        ("kind", Field::Text),
        ("command", Field::Text),
        ("cwd", Field::Text),
        ("reason", Field::Text),
        ("commandActions", Field::Any),
        ("availableDecisions", Field::Any),
        ("proposedExecpolicyAmendment", Field::Any),
    ];
    let can = &request.raw["availableDecisions"];
    let no_yes = can.as_array().is_some_and(|all| !all.iter().any(|one| one == "accept"));
    Beside { more: no_yes || holds_more(&request.raw, &KNOWN), ..Beside::default() }
}

/// A part of a question of Codex.
pub fn ask(part: Part) -> Ask {
    Ask {
        id: part.id,
        header: part.header,
        text: part.text,
        choices: part.choices.into_iter().map(|c| (c.label, c.description)).collect(),
        other: part.other,
        secret: part.secret,
        answer: None,
    }
}

/// What an item of Codex is in the conversation. Nothing for what has no place in it, such
/// as the thoughts of the model and the person's own words, which are there already.
pub fn entry(item: &Value) -> Option<Entry> {
    let text = |name: &str| item[name].as_str().unwrap_or_default().to_owned();
    let did = |what: &str, text: String| Some(Entry::Did { what: what.into(), text, end: None });
    match item["type"].as_str()? {
        "userMessage" | "reasoning" | "hookPrompt" => None,
        "agentMessage" => Some(Entry::Answer { text: text("text"), finished: true, by: None }),
        "commandExecution" => Some(Entry::Command {
            command: text("command"),
            folder: text("cwd"),
            status: text("status"),
            code: item["exitCode"].as_i64(),
        }),
        "fileChange" => Some(Entry::Files { changes: changes(item), status: text("status") }),
        "webSearch" => did("webSearch", text("query")),
        "mcpToolCall" => Some(Entry::Did {
            what: "mcpToolCall".into(),
            text: format!("{}: {}", text("server"), text("tool")),
            // So it ends too when the person did not allow it.
            end: (item["status"] == "failed").then(|| "failed".into()),
        }),
        "plan" => did("plan", text("text")),
        other => did(other, String::new()),
    }
}

/// What the person sent in an earlier turn.
pub fn words(item: &Value) -> Option<Entry> {
    if item["type"] != "userMessage" {
        return None;
    }
    let content = item["content"].as_array()?;
    let texts = content.iter().filter_map(|c| c["text"].as_str());
    let skills = content.iter().filter(|c| c["type"] == "skill").filter_map(|c| c["name"].as_str());
    let pictures = content.iter().filter(|c| c["type"] == "image" || c["type"] == "localImage");
    Some(Entry::Person {
        // What was given with it stands above, and is not of the person.
        text: above::without(&texts.collect::<Vec<_>>().join("\n")).into(),
        sent: Sent::Yes,
        // Codex does not keep the names.
        pictures: pictures.map(|_| String::new()).collect(),
        skills: skills.map(Into::into).collect(),
        // Codex kept the text with the paths in it.
        files: vec![],
        middle: false,
        mark: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_words_are_taken_for_nothing_found() {
        for plain in
            ["Не виждам грешка.", "Първо изречение.\nВторо, в 2026. година.", "Готово за 5 минути."]
        {
            assert!(is_plain(plain), "{plain}");
        }
        for other in [
            "Две неща:\n\n1. Едно",
            "Ето:\n- едно",
            "Ето:\n2) едно",
            "[P1] Пази се",
            "Има [P2] тук",
            "# Преглед",
            "{\"findings\": 3}",
            &"а".repeat(1_201),
        ] {
            assert!(!is_plain(other), "{other}");
        }
    }
}
