//! Whether a Codex that this library was not tried with has the messages that the library was written for.
//! Codex describes them itself: `codex app-server generate-json-schema`, which starts no server, needs no
//! login and asks no model. What is said to it has to be taken there as it is written here, and what is read
//! from it has to be there in the form that is read. What is new there is no matter.
//!
//! **It sees the form of the messages and not what Codex does.** A Codex that does something without asking
//! and says nothing of it looks the same here. So who uses the library asks the person first.

use crate::message::{Approvals, KNOWN_REQUESTS, Message, Reviewer, Rules, Sandbox};
use crate::review::Target;
use crate::server::CHECKED_VERSIONS;
use crate::win::{self, Now};
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::os::windows::io::OwnedHandle;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The description of 0.180.0 has 5 MB. One that goes past these is none.
const MOST_BYTES: u64 = 64 * 1024 * 1024;
const MOST_FILES: u32 = 5_000;
/// How often it is looked at while it is written, in milliseconds.
const EACH: u32 = 50;
/// Some parts of a description hold themselves.
const DEEPEST: u8 = 32;

/// What the process that writes the description gets of the variables of the account: none of them can be a
/// key.
const PLAIN: [&str; 6] = ["SystemRoot", "windir", "SystemDrive", "PATH", "TEMP", "TMP"];

/// A whole version, newer than each that was tried. Not one for trial, such as `0.181.0-alpha.3`.
pub fn is_newer(version: &str) -> bool {
    let mut parts = version.split('.').map(str::parse::<u32>);
    match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(Ok(a)), Some(Ok(b)), Some(Ok(_)), None) => {
            CHECKED_VERSIONS.iter().all(|tried| (a, b) > *tried)
        }
        _ => false,
    }
}

/// Starts this Codex for its description alone and compares. `place` is a folder that is not there yet: it is
/// the home of Codex meanwhile, and is gone afterwards. Codex takes none in the folder for temporary files. Also
/// when Codex gives no description, or not in time, the answer is no.
pub fn is_known(
    program: &Path,
    first_arguments: &[OsString],
    variables: &[(OsString, OsString)],
    place: &Path,
    patience: Duration,
) -> bool {
    /// Takes it away again, also after a failure.
    struct Place<'a>(&'a Path);
    impl Drop for Place<'_> {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(self.0);
        }
    }
    let (home, out) = (place.join("home"), place.join("out"));
    if let Some(above) = place.parent()
        && fs::create_dir_all(above).is_err()
    {
        return false;
    }
    if fs::create_dir(place).is_err() {
        return false;
    }
    let _gone = Place(place);
    if fs::create_dir(&home).and_then(|()| fs::create_dir(&out)).is_err() {
        return false;
    }
    let plain = |name: &OsString| PLAIN.iter().any(|one| name.eq_ignore_ascii_case(one));
    let mut command = Command::new(program);
    command
        .args(first_arguments)
        .args(["app-server", "generate-json-schema", "--out"])
        .arg(&out)
        .current_dir(&home)
        .env_clear()
        .envs(variables.iter().filter(|(name, _)| plain(name)).map(|(name, value)| (name, value)))
        .env("CODEX_HOME", &home)
        .env("USERPROFILE", &home)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let Ok((child, job)) = win::start(&mut command) else { return false };
    let process = OwnedHandle::from(child);
    let until = Instant::now() + patience;
    let ended = loop {
        let now = win::wait(&process, EACH);
        if now != Now::Runs || Instant::now() > until || !is_small(&out) {
            break now;
        }
    };
    // Also what it may have left behind: nobody writes there while it is read.
    job.end(0);
    win::wait(&process, 2_000);
    ended == Now::Ended(0) && is_small(&out) && describes_ours(&out)
}

/// Not through a link: what it leads to is not written here.
fn is_small(folder: &Path) -> bool {
    fn add(folder: &Path, files: &mut u32, bytes: &mut u64) {
        for one in fs::read_dir(folder).into_iter().flatten().flatten() {
            *files += 1;
            if *files > MOST_FILES || *bytes > MOST_BYTES {
                return;
            }
            match one.metadata() {
                Ok(about) if about.is_dir() => add(&one.path(), files, bytes),
                Ok(about) => *bytes += about.len(),
                // It is being written.
                Err(_) => {}
            }
        }
    }
    let (mut files, mut bytes) = (0, 0);
    add(folder, &mut files, &mut bytes);
    files <= MOST_FILES && bytes <= MOST_BYTES
}

/// Whether the description in this folder has all that the library says and reads.
pub fn describes_ours(folder: &Path) -> bool {
    missing(folder).is_empty()
}

/// What of ours is not in it, in words for whoever writes the library.
pub fn missing(folder: &Path) -> Vec<String> {
    let mut all = vec![];
    let schema = |name: &str| {
        let file = folder.join(name).with_extension("json");
        fs::read(file).ok().and_then(|text| serde_json::from_slice(&text).ok()).map(Schema)
    };
    let mut each = |name: &str, look: &mut dyn FnMut(&Schema, &mut Vec<String>)| match schema(name)
    {
        Some(schema) => look(&schema, &mut all),
        None => all.push(format!("it does not describe {name}")),
    };
    each("ClientRequest", &mut |schema, all| {
        for (method, params) in says() {
            let line = json!({ "id": 1, "method": method, "params": params });
            if !schema.takes(&line, &schema.0, DEEPEST) {
                all.push(format!("it does not take {line}"));
            }
        }
    });
    for (name, answer) in answers() {
        each(name, &mut |schema, all| {
            if !schema.takes(&answer, &schema.0, DEEPEST) {
                all.push(format!("it does not take {name}: {answer}"));
            }
        });
    }
    for (name, parts) in READS {
        each(name, &mut |schema, all| {
            schema.has(&schema.0, name, parts, all);
        });
    }
    for (name, messages) in [("ServerRequest", ASKS), ("ServerNotification", TELLS)] {
        each(name, &mut |schema, all| {
            for (method, parts) in messages {
                match schema.method(method) {
                    Some(message) => {
                        schema.has(&message["properties"]["params"], method, parts, all)
                    }
                    None => all.push(format!("there is no {method}")),
                }
            }
        });
    }
    all
}

/// Each call of the library, as `server.rs` writes it.
fn says() -> Vec<(&'static str, Value)> {
    let folder = PathBuf::from(r"C:\one");
    let mut all = vec![
        ("initialize", json!({ "clientInfo": { "name": "n", "title": "t", "version": "1" } })),
        ("account/read", json!({})),
        ("account/rateLimits/read", json!({ "excludeResetCreditDetails": true })),
        ("turn/interrupt", json!({ "threadId": "1", "turnId": "2" })),
        ("thread/compact/start", json!({ "threadId": "1" })),
        ("thread/read", json!({ "threadId": "1", "includeTurns": true })),
        (
            "thread/list",
            json!({ "cwd": [folder], "limit": 1, "sortKey": "recency_at", "cursor": "c" }),
        ),
        ("model/list", json!({ "cursor": "c" })),
        ("skills/list", json!({ "cwds": [folder] })),
        ("fuzzyFileSearch", json!({ "query": "q", "roots": [folder] })),
        ("config/read", json!({ "cwd": folder, "includeLayers": true, "excludeOrigins": true })),
        ("windowsSandbox/readiness", Value::Null),
    ];
    for reviewer in [Reviewer::Person, Reviewer::Codex] {
        for approvals in
            [None, Some(Approvals::Untrusted), Some(Approvals::OnRequest), Some(Approvals::Never)]
        {
            for sandbox in [
                None,
                Some(Sandbox::ReadOnly),
                Some(Sandbox::WorkspaceWrite),
                Some(Sandbox::FullAccess),
            ] {
                let model = Some("m".into());
                let rules = Rules { folder: folder.clone(), reviewer, approvals, sandbox, model };
                let mut params = rules.params();
                all.push(("thread/start", params.clone()));
                params["threadId"] = "1".into();
                all.push(("thread/resume", params));
            }
        }
    }
    let message = Message {
        text: "t".into(),
        pictures: vec!["data:image/png;base64,".into()],
        skills: vec![("s".into(), r"C:\one".into())],
        model: Some("m".into()),
        effort: Some("high".into()),
    };
    all.push(("turn/start", message.params("1")));
    let mut more = Message { model: None, effort: None, ..message }.params("1");
    more["expectedTurnId"] = "2".into();
    all.push(("turn/steer", more));
    let commit = Target::Commit { sha: "c".into(), title: Some("t".into()) };
    let reviews = [Target::Uncommitted, Target::Branch("b".into()), commit];
    all.extend(reviews.iter().filter_map(|what| Some(("review/start", what.params("1")?))));
    all
}

/// Each answer of the person, as [`Codex::answer`](crate::Codex::answer) and
/// [`Codex::reply`](crate::Codex::reply) write it.
fn answers() -> Vec<(&'static str, Value)> {
    let mut all = vec![
        ("PermissionsRequestApprovalResponse", json!({ "permissions": {}, "scope": "turn" })),
        ("ToolRequestUserInputResponse", json!({ "answers": { "a": { "answers": ["b"] } } })),
        ("McpServerElicitationRequestResponse", json!({ "action": "accept", "content": {} })),
    ];
    for decision in ["accept", "decline", "cancel"] {
        let answer = json!({ "decision": decision });
        all.push(("CommandExecutionRequestApprovalResponse", answer.clone()));
        all.push(("FileChangeRequestApprovalResponse", answer));
        all.push(("McpServerElicitationRequestResponse", json!({ "action": decision })));
    }
    all
}

/// The form in which something is read.
#[derive(Clone, Copy)]
enum Is {
    Text,
    Number,
    Flag,
    List,
    Object,
    /// It is there, and who reads it takes more than one form.
    There,
    /// At least these words.
    Words(&'static [&'static str]),
}
use Is::{Flag, List, Number, Object, Text, There, Words};

/// Where it stands and what it is. `[]` is each of a list, and `item<plan>` the one among several forms whose
/// `type` is `plan`.
type Parts = &'static [(&'static str, Is)];

const REVIEWER: Is = Words(&["user", "auto_review"]);
const APPROVALS: Is = Words(&["untrusted", "on-request", "never"]);

const OPEN: Parts = &[
    ("approvalsReviewer", REVIEWER),
    ("approvalPolicy", APPROVALS),
    ("sandbox<readOnly>", Object),
    ("sandbox<workspaceWrite>", Object),
    ("sandbox<dangerFullAccess>", Object),
    ("model", Text),
    ("cwd", Text),
    ("thread.id", Text),
    ("thread.turns[].items", List),
];
const A_TURN: Parts = &[("turn.id", Text)];

const READS: [(&str, Parts); 14] = [
    ("v1/InitializeResponse", &[("userAgent", Text)]),
    (
        "v2/GetAccountResponse",
        &[("requiresOpenaiAuth", Flag), ("account<chatgpt>.planType", There)],
    ),
    ("v2/ThreadStartResponse", OPEN),
    ("v2/ThreadResumeResponse", OPEN),
    ("v2/TurnStartResponse", A_TURN),
    ("v2/ReviewStartResponse", A_TURN),
    ("v2/ModelListResponse", &[("data[].model", Text), ("data[].supportedReasoningEfforts", List)]),
    ("v2/SkillsListResponse", &[("data[].skills[].name", Text)]),
    ("v2/GetAccountRateLimitsResponse", &[("rateLimits.primary.usedPercent", Number)]),
    ("FuzzyFileSearchResponse", &[("files[].path", Text)]),
    (
        "v2/WindowsSandboxReadinessResponse",
        &[("status", Words(&["ready", "updateRequired", "notConfigured"]))],
    ),
    (
        "v2/ConfigReadResponse",
        &[("config", There), ("layers[].name", There), ("layers[].config", There)],
    ),
    ("v2/ThreadListResponse", &[("data[].id", Text)]),
    ("v2/ThreadReadResponse", &[("thread.turns[].items", List)]),
];

const A_REQUEST: [(&str, Is); 3] = [("threadId", Text), ("turnId", Text), ("itemId", Text)];
const ASKS: &[(&str, Parts)] = &[
    (
        KNOWN_REQUESTS[0],
        &[
            A_REQUEST[0],
            A_REQUEST[1],
            A_REQUEST[2],
            ("reason", Text),
            ("command", Text),
            ("cwd", There),
        ],
    ),
    (
        KNOWN_REQUESTS[1],
        &[A_REQUEST[0], A_REQUEST[1], A_REQUEST[2], ("reason", Text), ("grantRoot", There)],
    ),
    (KNOWN_REQUESTS[2], &[A_REQUEST[0], A_REQUEST[1], A_REQUEST[2], ("permissions", Object)]),
    (
        KNOWN_REQUESTS[3],
        &[
            A_REQUEST[0],
            A_REQUEST[1],
            A_REQUEST[2],
            ("isBlocking", Flag),
            ("questions[].id", Text),
            ("questions[].question", Text),
            ("questions[].options[].label", Text),
        ],
    ),
    (KNOWN_REQUESTS[4], &[("threadId", Text), ("serverName", Text), ("message", Text)]),
];

const AN_ITEM: Parts = &[
    ("threadId", Text),
    ("turnId", Text),
    ("item<commandExecution>.command", Text),
    ("item<commandExecution>.cwd", There),
    ("item<commandExecution>.status", There),
    ("item<fileChange>.changes", List),
    ("item<agentMessage>.text", Text),
    ("item<mcpToolCall>.server", Text),
];
const TELLS: &[(&str, Parts)] = &[
    (
        "thread/settings/updated",
        &[
            ("threadId", Text),
            ("threadSettings.approvalsReviewer", REVIEWER),
            ("threadSettings.approvalPolicy", APPROVALS),
            ("threadSettings.sandboxPolicy<readOnly>", Object),
            ("threadSettings.sandboxPolicy<workspaceWrite>", Object),
            ("threadSettings.sandboxPolicy<dangerFullAccess>", Object),
            ("threadSettings.model", Text),
        ],
    ),
    (
        "thread/status/changed",
        &[
            ("threadId", Text),
            ("status<active>.activeFlags[]", Words(&["waitingOnApproval", "waitingOnUserInput"])),
        ],
    ),
    ("turn/started", &[("threadId", Text), ("turn.id", Text)]),
    (
        "turn/completed",
        &[
            ("threadId", Text),
            ("turn.id", Text),
            ("turn.status", Words(&["completed", "interrupted", "failed"])),
        ],
    ),
    ("item/agentMessage/delta", &[("turnId", Text), ("itemId", Text), ("delta", Text)]),
    ("item/started", AN_ITEM),
    ("item/completed", AN_ITEM),
    ("item/autoApprovalReview/started", &[("threadId", Text), ("turnId", Text)]),
    ("item/autoApprovalReview/completed", &[("threadId", Text), ("turnId", Text)]),
    ("error", &[("turnId", Text), ("error.message", Text), ("willRetry", Flag)]),
    ("serverRequest/resolved", &[("requestId", There)]),
    ("account/updated", &[]),
    ("thread/tokenUsage/updated", &[("tokenUsage.last.totalTokens", Number)]),
];

/// As much of JSON Schema as a description of Codex uses. What is new in it is taken for what it is not: then
/// the Codex is not known.
struct Schema(Value);

/// The names that an object may have by a schema. `None`: any.
type Names = Option<BTreeSet<String>>;

impl Schema {
    fn at<'a>(&'a self, schema: &'a Value) -> &'a Value {
        let mut now = schema;
        for _ in 0..DEEPEST {
            let Some(to) = now["$ref"].as_str() else { return now };
            now = to.strip_prefix('#').and_then(|to| self.0.pointer(to)).unwrap_or(&Value::Null);
        }
        &Value::Null
    }

    /// The schema itself and each of its alternatives.
    fn forms<'a>(&'a self, schema: &'a Value, deep: u8, all: &mut Vec<&'a Value>) {
        let schema = self.at(schema);
        if deep == 0 || schema.is_null() {
            return;
        }
        all.push(schema);
        for word in ["anyOf", "oneOf", "allOf"] {
            for one in schema[word].as_array().into_iter().flatten() {
                self.forms(one, deep - 1, all);
            }
        }
    }

    fn reach<'a>(&'a self, from: &'a Value, path: &str) -> Vec<&'a Value> {
        let all_of = |schemas: Vec<&'a Value>| {
            let mut all = vec![];
            schemas.into_iter().for_each(|one| self.forms(one, DEEPEST, &mut all));
            all
        };
        let mut now = all_of(vec![from]);
        for step in path.split('.') {
            let (step, each) = step.strip_suffix("[]").map_or((step, false), |step| (step, true));
            let (name, kind) = match step.strip_suffix('>').and_then(|step| step.split_once('<')) {
                Some((name, kind)) => (name, Some(kind)),
                None => (step, None),
            };
            now = all_of(now.iter().map(|form| &form["properties"][name]).collect());
            if each {
                now = all_of(now.iter().map(|form| &form["items"]).collect());
            }
            if let Some(kind) = kind {
                now.retain(|form| {
                    let words = self.at(&form["properties"]["type"])["enum"].as_array();
                    words.is_some_and(|words| words.iter().any(|word| word == kind))
                });
            }
        }
        now
    }

    fn has(&self, from: &Value, whose: &str, parts: Parts, all: &mut Vec<String>) {
        for (path, is) in parts {
            let forms = self.reach(from, path);
            let typed = |name: &str| {
                forms.iter().any(|form| match &form["type"] {
                    Value::Array(many) => many.iter().any(|one| one == name),
                    one => one == name,
                })
            };
            let fits = match is {
                Text => typed("string"),
                Number => typed("integer") || typed("number"),
                Flag => typed("boolean"),
                List => typed("array"),
                Object => typed("object"),
                There => !forms.is_empty(),
                Words(words) => words.iter().all(|word| {
                    let lists = forms.iter().filter_map(|form| form["enum"].as_array());
                    lists.flatten().any(|one| one == word)
                }),
            };
            if !fits {
                all.push(format!("{whose}: {path} is not as it is read"));
            }
        }
    }

    fn method(&self, name: &str) -> Option<&Value> {
        let mut all = self.0["oneOf"].as_array()?.iter().map(|one| self.at(one));
        all.find(|one| self.at(&one["properties"]["method"])["enum"][0] == name)
    }

    /// The value fits, and has no name that the schema does not know: Codex would pass over it in silence.
    fn takes(&self, value: &Value, schema: &Value, deep: u8) -> bool {
        let Some(names) = self.names(value, schema, deep) else { return false };
        match (names, value.as_object()) {
            (Some(names), Some(object)) => object.keys().all(|name| names.contains(name)),
            _ => true,
        }
    }

    /// Nothing when it does not fit. Otherwise the names that the schema and its alternatives know.
    fn names(&self, value: &Value, schema: &Value, deep: u8) -> Option<Names> {
        let schema = self.at(schema);
        if deep == 0 || !(schema.is_object() || *schema == true) {
            return None;
        }
        let Some(schema) = schema.as_object() else { return Some(None) };
        let words = ["description", "default", "title"];
        if schema.keys().all(|word| words.contains(&&**word)) {
            return Some(None);
        }
        let types: &[Value] = match schema.get("type") {
            None => &[],
            Some(Value::Array(many)) => many,
            Some(one) => std::slice::from_ref(one),
        };
        if !types.is_empty()
            && !types.iter().any(|one| one.as_str().is_some_and(|one| is(value, one)))
        {
            return None;
        }
        if let Some(allowed) = schema.get("enum")
            && !allowed.as_array().is_some_and(|all| all.contains(value))
        {
            return None;
        }
        let mut names = Some(BTreeSet::new());
        if let Some(object) = value.as_object() {
            names = self.of_object(object, schema, deep)?;
        }
        if let (Some(list), Some(each)) = (value.as_array(), schema.get("items"))
            && !list.iter().all(|one| self.takes(one, each, deep - 1))
        {
            return None;
        }
        let mut join = |more: Names| match (&mut names, more) {
            (Some(names), Some(more)) => names.extend(more),
            _ => names = None,
        };
        for one in schema.get("allOf").and_then(Value::as_array).into_iter().flatten() {
            join(self.names(value, one, deep - 1)?);
        }
        for word in ["oneOf", "anyOf"] {
            let Some(all) = schema.get(word).and_then(Value::as_array) else { continue };
            let mut fit = all.iter().filter_map(|one| self.names(value, one, deep - 1)).peekable();
            fit.peek()?;
            fit.for_each(&mut join);
        }
        Some(names)
    }

    fn of_object(
        &self,
        object: &Map<String, Value>,
        schema: &Map<String, Value>,
        deep: u8,
    ) -> Option<Names> {
        for name in schema.get("required").and_then(Value::as_array).into_iter().flatten() {
            object.get(name.as_str()?)?;
        }
        let mut names = BTreeSet::new();
        for (name, inner) in
            schema.get("properties").and_then(Value::as_object).into_iter().flatten()
        {
            names.insert(name.clone());
            if object.get(name).is_some_and(|value| !self.takes(value, inner, deep - 1)) {
                return None;
            }
        }
        match schema.get("additionalProperties") {
            Some(Value::Bool(true)) => Some(None),
            Some(others @ Value::Object(_)) => {
                let mut free = object.iter().filter(|(name, _)| !names.contains(*name));
                free.all(|(_, value)| self.takes(value, others, deep - 1)).then_some(None)
            }
            _ => Some(Some(names)),
        }
    }
}

fn is(value: &Value, kind: &str) -> bool {
    match kind {
        "null" => value.is_null(),
        "boolean" => value.is_boolean(),
        "integer" => value.is_i64() || value.is_u64(),
        "number" => value.is_number(),
        "string" => value.is_string(),
        "array" => value.is_array(),
        "object" => value.is_object(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::KNOWN_NOTIFICATIONS;

    #[test]
    fn only_a_whole_newer_version_can_be_let_in() {
        for newer in ["0.181.0", "0.200.3", "1.0.0"] {
            assert!(is_newer(newer), "{newer}");
        }
        for other in
            ["0.180.0", "0.180.9", "0.179.4", "0.181.0-alpha.34", "0.181", "0.181.0.1", "x", ""]
        {
            assert!(!is_newer(other), "{other}");
        }
    }

    /// A new call in `server.rs` or a new message in `message.rs` has to be written here too.
    #[test]
    fn nothing_that_the_library_uses_is_left_out() {
        let server = include_str!("server.rs");
        let (said, mut seen) = (says(), 0);
        for before in
            ["const CALL: &str = \"", "self.call(\"", "codex.call(\"", "self.conversation(\""]
        {
            for rest in server.split(before).skip(1) {
                let call = rest.split('"').next().unwrap();
                assert!(said.iter().any(|(method, _)| *method == call), "{call}");
                seen += 1;
            }
        }
        assert!(seen >= 17, "the calls are written in another way: {seen}");
        for name in KNOWN_NOTIFICATIONS {
            // These two only fill a line of the panel, and without them it stays empty.
            let only_shown = ["model/rerouted", "account/rateLimits/updated"].contains(&name);
            assert!(only_shown || TELLS.iter().any(|(method, _)| *method == name), "{name}");
        }
    }
}
