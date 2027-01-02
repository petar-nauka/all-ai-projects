//! Compares the library with the description that the Codex on this computer writes of
//! itself. Run it after every update of Codex: `cargo test --test description`.
//!
//! It starts the real Codex for its version and its description only: no server, no login
//! and no model. What the stand-in says is held to the same description.
//!
//! With `DESK_CODEX_DESCRIPTION` set to a folder with an earlier description, in `stable` and
//! `experimental`, no Codex is started. The name of the folder ends with the version.

mod common;

use common::schema::Schema;
use common::{Run, installed, rules};
use desk_codex::{
    Account, Approval, Approvals, Asked, CHECKED_VERSIONS, Cause, ConversationState, Decision,
    Error, Event, KNOWN_NOTIFICATIONS, KNOWN_REQUESTS, Kind, Limit, Message, Origin, Past,
    Reviewer, Sandbox, Target, TurnEnd,
};
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

/// The calls of the library, each with the file that describes its answer.
const CALLS: [(&str, &str); 17] = [
    ("initialize", "v1/InitializeResponse"),
    ("account/read", "v2/GetAccountResponse"),
    ("thread/start", "v2/ThreadStartResponse"),
    ("thread/resume", "v2/ThreadResumeResponse"),
    ("turn/start", "v2/TurnStartResponse"),
    ("turn/interrupt", "v2/TurnInterruptResponse"),
    ("model/list", "v2/ModelListResponse"),
    ("skills/list", "v2/SkillsListResponse"),
    ("thread/compact/start", "v2/ThreadCompactStartResponse"),
    ("turn/steer", "v2/TurnSteerResponse"),
    ("account/rateLimits/read", "v2/GetAccountRateLimitsResponse"),
    ("fuzzyFileSearch", "FuzzyFileSearchResponse"),
    ("review/start", "v2/ReviewStartResponse"),
    ("windowsSandbox/readiness", "v2/WindowsSandboxReadinessResponse"),
    ("config/read", "v2/ConfigReadResponse"),
    ("thread/list", "v2/ThreadListResponse"),
    ("thread/read", "v2/ThreadReadResponse"),
];

fn ask_codex(home: &Path, arguments: &[&str]) -> String {
    let codex = installed::codex();
    let answer = Command::new(&codex.program)
        .args(&codex.first_arguments)
        .args(arguments)
        .current_dir(home)
        .env_clear()
        .envs(installed::variables(home))
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let errors = String::from_utf8_lossy(&answer.stderr);
    assert!(answer.status.success(), "Codex refused {arguments:?}: {errors}");
    String::from_utf8(answer.stdout).unwrap()
}

/// The version and the folder with the description, made once for all tests of this file.
fn description() -> &'static (String, PathBuf) {
    static MADE: OnceLock<(String, PathBuf)> = OnceLock::new();
    MADE.get_or_init(|| {
        if let Some(kept) = std::env::var_os("DESK_CODEX_DESCRIPTION") {
            let kept = PathBuf::from(kept);
            let name = kept.file_name().unwrap().to_str().unwrap();
            return (format!("codex-cli {}", name.rsplit('-').next().unwrap()), kept);
        }
        let home = installed::new_folder("description-home");
        let folder = installed::new_folder("description");
        let version = ask_codex(&home, &["--version"]);
        for (edition, more) in [(STABLE, None), (EXPERIMENTAL, Some("--experimental"))] {
            let out = folder.join(edition);
            let mut arguments = vec!["app-server", "generate-json-schema", "--out"];
            arguments.push(out.to_str().unwrap());
            arguments.extend(more);
            ask_codex(&home, &arguments);
        }
        (version.trim().into(), folder)
    })
}

/// What the library says is held to the first. Codex describes some fields only in the second
/// and sends them all the same, so what Codex says is held to that one as well.
const STABLE: &str = "stable";
const EXPERIMENTAL: &str = "experimental";

fn schema(edition: &str, name: &str) -> Schema {
    let file = description().1.join(edition).join(name).with_extension("json");
    let text = fs::read(&file).unwrap_or_else(|_| panic!("Codex describes no {name} any more"));
    Schema(serde_json::from_slice(&text).unwrap())
}

#[test]
fn the_version_is_one_that_was_checked() {
    let version = &description().0;
    let known =
        CHECKED_VERSIONS.iter().any(|(a, b)| version.starts_with(&format!("codex-cli {a}.{b}.")));
    assert!(known, "{version} is new here: see what the other tests of this file say");
}

/// What a Codex that was not tried is held to, held to this one.
#[test]
fn what_a_newer_codex_has_to_have_is_in_this_one() {
    let missing = desk_codex::missing(&description().1.join(STABLE));
    assert!(missing.is_empty(), "{missing:#?}");
}

/// One line for each message: its name and its fields, `*` for one that is always there.
fn names() -> String {
    let mut all = String::new();
    for kind in ["ClientRequest", "ClientNotification", "ServerRequest", "ServerNotification"] {
        let schema = schema(STABLE, kind);
        let mut lines = BTreeSet::new();
        for (method, message) in schema.methods() {
            let params = &message["properties"]["params"];
            let params = match params["$ref"].as_str() {
                Some(name) => schema.definition(name.rsplit('/').next().unwrap()),
                None => params,
            };
            let mut line = format!("{kind} {method}:");
            for name in params["properties"].as_object().into_iter().flat_map(|p| p.keys()) {
                let required =
                    params["required"].as_array().is_some_and(|r| r.contains(&json!(name)));
                write!(line, " {name}{}", if required { "*" } else { "" }).unwrap();
            }
            lines.insert(line);
        }
        for line in lines {
            writeln!(all, "{line}").unwrap();
        }
    }
    all
}

#[test]
fn nothing_is_new_and_nothing_is_gone() {
    let kept = include_str!("names-0.180.txt");
    let now = names();
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join("names.txt");
    fs::write(&file, &now).unwrap();
    let (was, is): (BTreeSet<_>, BTreeSet<_>) = (kept.lines().collect(), now.lines().collect());
    let mut changes = String::new();
    was.difference(&is).for_each(|line| writeln!(changes, "- {line}").unwrap());
    is.difference(&was).for_each(|line| writeln!(changes, "+ {line}").unwrap());
    assert!(
        changes.is_empty(),
        "{} describes itself in another way (- was, + is):\n{changes}\
         When this is read and the library follows it, {} becomes the new list.",
        description().0,
        file.display(),
    );
}

#[test]
fn the_names_that_the_library_knows_exist() {
    let requests = schema(STABLE, "ServerRequest");
    let notifications = schema(STABLE, "ServerNotification");
    for name in KNOWN_REQUESTS {
        assert!(requests.method(name).is_some(), "Codex has no request {name} any more");
    }
    for name in KNOWN_NOTIFICATIONS {
        assert!(notifications.method(name).is_some(), "Codex has no notification {name} any more");
    }
}

/// The lines that the stand-in kept, with who said them.
fn record(run: &Run) -> Vec<(bool, String)> {
    let text = fs::read_to_string(run.home.path().join("record.jsonl")).unwrap();
    text.lines()
        .map(|line| {
            let (who, line) = line.split_once(' ').unwrap();
            (who == "client", line.into())
        })
        .collect()
}

/// Holds every line to the description. The names in `made_up` are wrong on purpose.
/// `codex` is the description for what Codex says.
fn hold(codex: &str, record: &[(bool, String)], made_up: &[&str]) -> HashMap<String, usize> {
    let [requests, notifications] =
        ["ClientRequest", "ClientNotification"].map(|name| schema(STABLE, name));
    let [asks, tells, error] =
        ["ServerRequest", "ServerNotification", "JSONRPCError"].map(|name| schema(codex, name));
    let decisions: HashMap<_, _> = KNOWN_REQUESTS
        .iter()
        .map(|name| {
            let params = asks.method(name).unwrap()["properties"]["params"]["$ref"].as_str();
            let params = params.unwrap().rsplit('/').next().unwrap();
            (*name, schema(STABLE, &params.replace("Params", "Response")))
        })
        .collect();
    let answers: HashMap<_, _> = CALLS.map(|(call, file)| (call, schema(codex, file))).into();
    // The two sides count their requests apart.
    let mut calls = HashMap::<String, String>::new();
    let mut asked = HashMap::<String, String>::new();
    let mut seen = HashMap::new();
    for (client, line) in record {
        if made_up.iter().any(|m| line.contains(m)) {
            continue;
        }
        let message: Value = serde_json::from_str(line).unwrap();
        let id = message["id"].to_string();
        let result = &message["result"];
        let (what, held) = match (client, message["method"].as_str()) {
            (true, Some(method)) if message.get("id").is_some() => {
                calls.insert(id, method.to_owned());
                (method, requests.check(&message))
            }
            (true, Some(method)) => (method, notifications.check(&message)),
            (true, None) => ("a decision", decisions[asked[&id].as_str()].check(result)),
            (false, Some(method)) if message.get("id").is_some() => {
                asked.insert(id, method.to_owned());
                (method, asks.check(&message))
            }
            (false, Some(method)) => (method, tells.check(&message)),
            (false, None) if message.get("error").is_some() => ("error", error.check(&message)),
            (false, None) => ("an answer", answers[calls[&id].as_str()].check(result)),
        };
        if let Err(why) = held {
            panic!("{what} is not as Codex describes it: {why}\n{line}");
        }
        *seen.entry(what.into()).or_default() += 1;
    }
    seen
}

#[test]
fn every_line_of_the_plays_is_as_described() {
    let run = Run::new(&["record", "fill", "reroute", "holds"]);
    let codex = &run.codex;
    codex.account().unwrap();
    for account in [
        json!({ "type": "chatgpt", "email": "a@example.com", "planType": "business", "workspaceName": "Работа" }),
        json!({ "type": "apiKey" }),
    ] {
        let given = json!({ "account": account, "requiresOpenaiAuth": true });
        fs::write(run.home.path().join("account.json"), given.to_string()).unwrap();
        codex.account().unwrap();
        assert_eq!(codex.limits().is_ok(), account["type"] == "chatgpt");
    }
    assert!(!codex.find_files(run.home.path(), "json").unwrap().is_empty());
    let mut rules = rules(run.home.path());
    for reviewer in [Reviewer::Codex, Reviewer::Person] {
        for approvals in [None, Some(Approvals::OnRequest), Some(Approvals::Never)] {
            for sandbox in [None, Some(Sandbox::WorkspaceWrite), Some(Sandbox::FullAccess)] {
                rules.reviewer = reviewer;
                rules.approvals = approvals;
                rules.sandbox = sandbox;
                rules.model = approvals.map(|_| "a-model".into());
                codex.new_conversation(&rules).unwrap();
            }
        }
    }
    let id = run.conversation().id;
    codex.models().unwrap();
    let skill = codex.skills(run.home.path()).unwrap().remove(0);
    for text in ["formats", "bad", "small", "which", "big", ""] {
        let what = Message {
            text: text.into(),
            pictures: vec!["data:image/png;base64,AAAA".into()],
            skills: vec![(skill.name.clone(), skill.path.clone())],
            model: Some("stand-in-max".into()),
            effort: Some("high".into()),
        };
        codex.start_turn_with(&id, &what).unwrap();
        run.rest();
    }
    codex.compact(&id).unwrap();
    run.rest();
    let turn = codex.start_turn(&id, "wait").unwrap();
    let what = Message {
        text: "more".into(),
        pictures: vec!["data:image/png;base64,AAAA".into()],
        skills: vec![(skill.name.clone(), skill.path.clone())],
        model: Some("stand-in-max".into()),
        effort: Some("high".into()),
    };
    codex.steer(&id, "another", &what).unwrap_err();
    codex.steer(&id, &turn, &what).unwrap();
    run.rest();
    codex.steer(&id, &turn, &what).unwrap_err();
    for text in ["parts", "review", "fail", "refused", "withdrawn", "strange"] {
        run.turn(&id, text);
    }
    for text in ["command", "change", "permissions"] {
        for decision in [Decision::Accept, Decision::Decline, Decision::Cancel] {
            codex.start_turn(&id, text).unwrap();
            run.until(|e| matches!(e, Event::Approval(_)));
            codex.answer(&codex.waiting()[0].id, decision).unwrap();
            run.rest();
        }
    }
    for text in ["echo", "account"] {
        run.turn(&id, text);
    }
    for text in ["ask-command", "ask-files", "ask-network", "ask-permissions"] {
        for decision in [Decision::Accept, Decision::Decline, Decision::Cancel] {
            codex.start_turn(&id, text).unwrap();
            run.until(|e| matches!(e, Event::Approval(_)));
            codex.answer(&codex.waiting()[0].id, decision).unwrap();
            run.rest();
        }
    }
    for (reviewer, approvals) in
        [(Reviewer::Codex, Approvals::OnRequest), (Reviewer::Person, Approvals::Never)]
    {
        rules.reviewer = reviewer;
        rules.approvals = Some(approvals);
        codex.new_conversation(&rules).unwrap();
        for text in ["command", "ask-command", "ask-files", "ask-network", "ask-permissions"] {
            run.turn(&id, text);
        }
    }
    run.conversation();
    codex.start_turn(&id, "ask-question").unwrap();
    let mut events = run.until(|e| matches!(e, Event::Question(_)));
    let Some(Event::Question(question)) = events.pop() else { unreachable!() };
    let answers = question.parts.iter().map(|p| (p.id.clone(), vec!["Син".into()])).collect();
    codex.reply(&question.id, &answers).unwrap();
    run.rest();
    for text in ["ask-form", "long"] {
        let turn = codex.start_turn(&id, text).unwrap();
        codex.interrupt(&id, &turn).unwrap();
        run.rest();
    }
    let turn = codex.start_turn(&id, "wait").unwrap();
    codex.interrupt(&id, &turn).unwrap();
    run.rest();
    codex.has_sandbox().unwrap();
    assert_eq!(codex.named(run.home.path()), Ok(desk_codex::Named::default()));
    for what in [
        Target::Uncommitted,
        Target::Branch("main".into()),
        Target::Commit { sha: "1234567deadbeef".into(), title: Some("А".into()) },
        Target::Commit { sha: "1234567deadbeef".into(), title: None },
    ] {
        codex.review(&id, &what).unwrap();
        run.rest();
    }
    codex.resume(&id, &rules).unwrap();
    codex.resume("another", &rules).unwrap_err();
    let page = codex.past(&[run.home.path()], None).unwrap();
    assert_eq!((page.all[0].id.as_str(), page.all.len(), page.next.is_some()), (&*id, 1, false));
    assert!(!codex.read_past(&id).unwrap().history.is_empty());
    codex.past(&[run.home.path()], Some("1")).unwrap();
    codex.read_past("another").unwrap_err();
    codex.start_turn(&id, "crash").unwrap();
    run.until(|e| matches!(e, Event::Ended(_)));

    let seen = hold(STABLE, &record(&run), &["made-up", "asleep", "9999", "no message"]);
    for (call, _) in CALLS {
        assert!(seen.contains_key(call), "{call} was not tried");
    }
    assert_eq!((seen["initialized"], seen["a decision"]), (1, 22));
    // Three were asked for; the others go with the "cancel" of a permission.
    assert_eq!(seen["turn/interrupt"], 5);
}

#[test]
fn every_review_is_as_described() {
    for play in ["five", "none", "outside", "odd", "prose", "many", "blind", "empty", "fail"] {
        let run = Run::new(&["record", &format!("review={play}")]);
        let id = run.conversation().id;
        run.codex.review(&id, &Target::Uncommitted).unwrap();
        run.rest();
        run.codex.resume(&id, &rules(run.home.path())).unwrap();
        let seen = hold(STABLE, &record(&run), &[]);
        assert_eq!((seen["review/start"], seen["turn/completed"]), (1, 1), "{play}");
    }
}

#[test]
fn a_turn_with_ten_steps_is_as_described() {
    let run = Run::new(&["record", "quick"]);
    let id = run.conversation().id;
    for text in ["steps", "steps-fail"] {
        run.turn(&id, text);
    }
    run.codex.resume(&id, &rules(run.home.path())).unwrap();
    let all = record(&run);
    let seen = hold(STABLE, &all, &[]);
    assert_eq!((seen["error"], seen["turn/completed"]), (1, 2));
    // Ten steps in the first; the second is over in the middle.
    let mut steps = vec![0];
    for (_, line) in &all {
        let said: Value = serde_json::from_str(line).unwrap();
        let kind = &said["params"]["item"]["type"];
        match said["method"].as_str() {
            Some("item/completed") if kind != "agentMessage" => *steps.last_mut().unwrap() += 1,
            Some("turn/completed") => steps.push(0),
            _ => {}
        }
    }
    assert_eq!(steps, [10, 5, 0]);
}

#[test]
fn a_turn_with_a_model_that_is_gone_is_as_described() {
    let run = Run::new(&["record", "takes-any", "gone-model"]);
    let id = run.conversation().id;
    run.turn(&id, "hello");
    let seen = hold(STABLE, &record(&run), &[]);
    assert_eq!((seen["error"], seen["turn/completed"]), (1, 1));
}

/// Lets the stand-in say these messages and gives the event for each.
fn said(run: &Run, conversation: &str, messages: &[Value]) -> Vec<Event> {
    let lines: Vec<String> = messages.iter().map(Value::to_string).collect();
    fs::write(run.home.path().join("say.jsonl"), lines.join("\n")).unwrap();
    run.codex.start_turn(conversation, "say").unwrap();
    run.until(|e| matches!(e, Event::TurnStarted { .. }));
    let events = messages.iter().map(|_| run.next()).collect();
    assert!(matches!(run.next(), Event::TurnEnded { .. }));
    run.next();
    events
}

#[test]
fn every_form_of_a_known_notification_is_understood() {
    for edition in [STABLE, EXPERIMENTAL] {
        notifications_are_understood(&schema(edition, "ServerNotification"));
    }
}

fn notifications_are_understood(schema: &Schema) {
    let run = Run::new(&[]);
    let id = run.conversation().id;
    for name in KNOWN_NOTIFICATIONS {
        if name == "serverRequest/resolved" {
            continue; // With the approvals below.
        }
        let forms = schema.examples(schema.method(name).unwrap());
        for form in &forms {
            schema.check(form).unwrap_or_else(|e| panic!("the test made a wrong {name}: {e}"));
        }
        for (form, event) in forms.iter().zip(said(&run, &id, &forms)) {
            let p = &form["params"];
            // A turn that has ended is not at work; if Codex says so, it is kept as unknown.
            let is_contradiction = name == "turn/completed" && p["turn"]["status"] == "inProgress";
            assert_eq!(matches!(event, Event::Unknown(_)), is_contradiction, "{form}\n{event:?}");
            assert!(says_the_same(&event, p), "{form}\n{event:?}");
        }
    }
}

/// The word for a login that is no longer taken stands in the description, at both places, and
/// no other reason is taken for it.
#[test]
fn a_refused_login_is_known_by_the_word_of_the_description() {
    for edition in [STABLE, EXPERIMENTAL] {
        let schema = schema(edition, "ServerNotification");
        let run = Run::new(&[]);
        let id = run.conversation().id;
        for name in ["error", "turn/completed"] {
            // A turn of its own for each form, so that none is taken for another.
            let mut forms = schema.examples(schema.method(name).unwrap());
            // The forms change one thing at a time; the end of the turn goes with each reason.
            let mut over = forms.clone();
            for form in &mut over {
                match name {
                    "error" => form["params"]["willRetry"] = false.into(),
                    _ => form["params"]["turn"]["status"] = "failed".into(),
                }
            }
            forms.extend(over);
            for (i, form) in forms.iter_mut().enumerate() {
                let turn = format!("{name} {i}");
                match name {
                    "error" => form["params"]["turnId"] = turn.into(),
                    _ => form["params"]["turn"]["id"] = turn.into(),
                }
                schema.check(form).unwrap();
            }
            said(&run, &id, &forms);
            let mut found = 0;
            for (i, form) in forms.iter().enumerate() {
                let p = &form["params"];
                let (error, over) = match name {
                    "error" => (&p["error"], p["willRetry"] == false),
                    _ => (&p["turn"]["error"], p["turn"]["status"] == "failed"),
                };
                let refused = over && error["codexErrorInfo"] == "unauthorized";
                assert_eq!(run.codex.login_refused(&format!("{name} {i}")), refused, "{form}");
                found += usize::from(refused);
            }
            let all = forms.len();
            assert!(found > 0 && found < all / 2, "{name}: {found} of {all}");
        }
    }
}

/// Every reason of the description that says something to a person has a kind here, and the names
/// that are used are in the description.
#[test]
fn the_kinds_of_failure_are_those_of_the_description() {
    // Of these Codex says nothing that would help.
    const PLAIN: [&str; 5] = [
        "other",
        "sandboxError",
        "threadRollbackFailed",
        "tooManyDenials",
        "activeTurnNotSteerable",
    ];
    for edition in [STABLE, EXPERIMENTAL] {
        let schema = schema(edition, "ServerNotification");
        let run = Run::new(&[]);
        let id = run.conversation().id;
        let mut forms = schema.examples(schema.method("turn/completed").unwrap());
        forms.retain(|form| !form["params"]["turn"]["error"]["codexErrorInfo"].is_null());
        for (i, form) in forms.iter_mut().enumerate() {
            form["params"]["turn"]["status"] = "failed".into();
            form["params"]["turn"]["id"] = format!("failed {i}").into();
        }
        let (mut plain, mut kinds) = (vec![], vec![]);
        for (form, event) in forms.iter().zip(said(&run, &id, &forms)) {
            let info = &form["params"]["turn"]["error"]["codexErrorInfo"];
            let first = info.as_object().and_then(|all| all.keys().next());
            let name = info.as_str().or(first.map(String::as_str)).unwrap_or("any").to_owned();
            let Event::TurnEnded { end: TurnEnd::Failed { cause, .. }, .. } = event else {
                panic!("{form}: {event:?}")
            };
            match cause {
                Cause::Other => plain.push(name),
                _ => kinds.push(format!("{cause:?}")),
            }
        }
        // The description also leaves room for a name that is not there yet: an example of it has
        // the path of the field, or none.
        plain
            .retain(|name| name != "any" && !name.contains('/') && !PLAIN.contains(&name.as_str()));
        assert_eq!(plain, [""; 0], "{edition:?}: a reason without a kind");
        kinds.sort();
        kinds.dedup();
        assert_eq!(kinds, ["Connection", "Full", "Limit", "Login", "Model", "Refused", "Service"]);
    }
}

fn says_the_same(event: &Event, p: &Value) -> bool {
    let same = |c: &String, t: &String| p["threadId"] == **c && p["turnId"] == **t;
    match event {
        Event::Conversation { conversation, state } => {
            let status = &p["status"];
            let has = |flag: &str| {
                status["activeFlags"].as_array().is_some_and(|f| f.contains(&json!(flag)))
            };
            let kind = match state {
                ConversationState::NotLoaded => "notLoaded",
                ConversationState::Idle => "idle",
                ConversationState::Error => "systemError",
                ConversationState::Active { for_approval, for_answer } => {
                    if (*for_approval, *for_answer)
                        != (has("waitingOnApproval"), has("waitingOnUserInput"))
                    {
                        return false;
                    }
                    "active"
                }
            };
            p["threadId"] == **conversation && status["type"] == kind
        }
        Event::Rules { conversation, reviewer, approvals, sandbox } => {
            let settings = &p["threadSettings"];
            let person = settings["approvalsReviewer"] == "user";
            p["threadId"] == **conversation
                && person == (*reviewer == Some(Reviewer::Person))
                && settings["approvalPolicy"] == *approvals
                && settings["sandboxPolicy"] == *sandbox
        }
        Event::TurnStarted { conversation, turn } => {
            p["threadId"] == **conversation && p["turn"]["id"] == **turn
        }
        Event::TurnEnded { conversation, turn, end } => {
            let said = match end {
                TurnEnd::Completed => "completed",
                TurnEnd::Interrupted => "interrupted",
                TurnEnd::Failed { why, .. } => {
                    let message = p["turn"]["error"]["message"].as_str();
                    if message.unwrap_or_default() != why {
                        return false;
                    }
                    "failed"
                }
            };
            p["threadId"] == **conversation
                && p["turn"]["id"] == **turn
                && p["turn"]["status"] == said
        }
        Event::Text { conversation, turn, item, text } => {
            same(conversation, turn) && p["itemId"] == **item && p["delta"] == **text
        }
        Event::Item { conversation, turn, item, .. } => {
            same(conversation, turn) && p["item"] == *item
        }
        Event::SelfReview { conversation, turn, review, .. } => {
            same(conversation, turn) && p == review
        }
        Event::Trouble { conversation, turn, message, goes_on } => {
            same(conversation, turn)
                && p["error"]["message"] == **message
                && p["willRetry"] == *goes_on
        }
        Event::Fill { conversation, turn, used, whole, total, last } => {
            let usage = &p["tokenUsage"];
            let is = |tokens: &Option<desk_codex::Tokens>, p: &Value| {
                tokens.is_some_and(|t| {
                    p["inputTokens"] == t.input
                        && p["cachedInputTokens"] == t.cached
                        && p["outputTokens"] == t.output
                })
            };
            same(conversation, turn)
                && usage["last"]["totalTokens"] == *used
                && usage["modelContextWindow"].as_u64() == *whole
                && is(total, &usage["total"])
                && is(last, &usage["last"])
        }
        Event::Rerouted { conversation, turn, model } => {
            same(conversation, turn) && p["toModel"] == **model
        }
        Event::Limits(limit) => is_the_limit(limit, &p["rateLimits"]),
        Event::AccountChanged => true,
        Event::Unknown(unknown) => unknown.message["params"] == *p,
        Event::Approval(_) | Event::Question(_) | Event::RequestGone(_) | Event::Ended(_) => false,
    }
}

/// Every field that the library reads, beside the one that Codex describes.
fn is_the_limit(limit: &Limit, p: &Value) -> bool {
    let window = |w: Option<desk_codex::Window>, p: &Value| {
        w.map_or(p.is_null(), |w| {
            p["usedPercent"] == w.used_percent
                && p["resetsAt"].as_i64() == w.resets_at
                && p["windowDurationMins"].as_i64() == w.minutes
        })
    };
    let own = limit.own.as_ref().map_or(p["individualLimit"].is_null(), |own| {
        let p = &p["individualLimit"];
        p["used"] == *own.used
            && p["limit"] == *own.limit
            && p["unit"].as_str().unwrap_or("credit") == own.unit
            && p["remainingPercent"] == own.remaining_percent
            && p["resetsAt"] == own.resets_at
    });
    let credits = limit.credits.as_ref().map_or(p["credits"].is_null(), |credits| {
        let p = &p["credits"];
        p["hasCredits"] == credits.has
            && p["unlimited"] == credits.unlimited
            && p["balance"].as_str() == credits.balance.as_deref()
    });
    window(limit.primary, &p["primary"])
        && window(limit.secondary, &p["secondary"])
        && own
        && credits
        && p["limitId"].as_str().unwrap_or("codex") == limit.id
        && p["limitName"].as_str() == limit.name.as_deref()
        && p["rateLimitReachedType"].as_str() == limit.reached.as_deref()
        && p["spendControlReached"].as_bool() == limit.spending_reached
}

#[test]
fn every_form_of_an_approval_is_understood_and_can_be_answered() {
    for edition in [STABLE, EXPERIMENTAL] {
        approvals_are_understood(
            &schema(edition, "ServerRequest"),
            &schema(edition, "ServerNotification"),
        );
    }
}

fn approvals_are_understood(requests: &Schema, tells: &Schema) {
    let run = Run::new(&["record"]);
    let id = run.conversation().id;
    for name in KNOWN_REQUESTS.into_iter().filter(|name| ![QUESTION, OF_SERVER].contains(name)) {
        let forms = requests.examples(requests.method(name).unwrap());
        for (i, form) in forms.iter().enumerate() {
            requests.check(form).unwrap_or_else(|e| panic!("the test made a wrong {name}: {e}"));
            let mut form = form.clone();
            // Both kinds of number, each only once.
            form["id"] = if i % 2 == 0 { i.into() } else { i.to_string().into() };
            let Event::Approval(approval) = said(&run, &id, &[form.clone()]).remove(0) else {
                panic!("not an approval: {form}")
            };
            assert!(asks_the_same(&approval, &form["params"]), "{form}\n{approval:?}");
            if i == 0 {
                let optional = match &approval.asked {
                    Asked::Command { command, folder, .. } => command.is_some() && folder.is_some(),
                    Asked::FileChange { root } => root.is_some(),
                    Asked::Permissions(_) => true,
                    of_server => panic!("{of_server:?}"),
                };
                assert!(optional && approval.reason.is_some(), "a field has moved: {form}");
            }
            if i % 3 == 2 {
                // Codex takes it back.
                let params = json!({ "threadId": "a", "requestId": form["id"] });
                let gone = json!({ "method": "serverRequest/resolved", "params": params });
                tells.check(&gone).unwrap();
                assert_eq!(said(&run, &id, &[gone]), [Event::RequestGone(approval.id)]);
            } else {
                let decision = [Decision::Accept, Decision::Decline][i % 3];
                run.codex.answer(&approval.id, decision).unwrap();
            }
            assert_eq!(run.codex.waiting(), []);
        }
    }
    // So that the last answer is written before the record is read.
    run.codex.account().unwrap();
    assert!(hold(EXPERIMENTAL, &record(&run), &[])["a decision"] > 20);
}

const QUESTION: &str = "item/tool/requestUserInput";
const OF_SERVER: &str = "mcpServer/elicitation/request";

/// What an MCP server asks through Codex. That a tool is asked about in this form stands in its
/// source and not in its description, so here only the forms are held.
#[test]
fn every_form_of_what_a_server_asks_is_shown_and_can_be_answered() {
    for edition in [STABLE, EXPERIMENTAL] {
        let requests = schema(edition, "ServerRequest");
        let run = Run::new(&["record"]);
        let id = run.conversation().id;
        for (i, form) in requests.examples(requests.method(OF_SERVER).unwrap()).iter().enumerate() {
            requests.check(form).unwrap();
            let mut form = form.clone();
            form["id"] = i.into();
            let approval = match said(&run, &id, &[form.clone()]).remove(0) {
                Event::Approval(approval) => approval,
                // A mode that the library does not know. It is shown as it is.
                Event::Unknown { .. } => continue,
                other => panic!("{form}\n{other:?}"),
            };
            let Asked::OfServer { server, message, page } = &approval.asked else {
                panic!("{form}\n{approval:?}")
            };
            let p = &form["params"];
            assert_eq!(p["serverName"], **server);
            assert_eq!(p["message"], **message);
            assert_eq!(p["url"].as_str(), page.as_deref());
            run.codex.answer(&approval.id, Decision::Decline).unwrap();
        }
        run.codex.account().unwrap();
        hold(edition, &record(&run), &[]);
    }
}

#[test]
fn every_form_of_a_question_is_understood_and_can_be_answered() {
    for edition in [STABLE, EXPERIMENTAL] {
        let requests = schema(edition, "ServerRequest");
        let run = Run::new(&["record"]);
        let id = run.conversation().id;
        for (i, form) in requests.examples(requests.method(QUESTION).unwrap()).iter().enumerate() {
            requests.check(form).unwrap();
            let mut form = form.clone();
            form["id"] = i.into();
            let Event::Question(question) = said(&run, &id, &[form.clone()]).remove(0) else {
                panic!("not a question: {form}")
            };
            let p = &form["params"];
            assert_eq!(p["threadId"], question.conversation);
            assert_eq!(p["turnId"], question.turn);
            assert_eq!(p["itemId"], question.item);
            assert_eq!(p["isBlocking"], question.blocking);
            let parts: Vec<Value> = question
                .parts
                .iter()
                .map(|part| {
                    let choice = |c: &desk_codex::Choice| {
                        json!({ "label": c.label, "description": c.description })
                    };
                    json!({
                        "id": part.id, "header": part.header, "question": part.text,
                        "isOther": part.other, "isSecret": part.secret,
                        "options": part.choices.iter().map(choice).collect::<Vec<_>>(),
                    })
                })
                .collect();
            let mut expected = p["questions"].clone();
            for one in expected.as_array_mut().unwrap() {
                // What is left out means "no" and "none".
                for (name, none) in
                    [("isOther", json!(false)), ("isSecret", json!(false)), ("options", json!([]))]
                {
                    if one[name].is_null() {
                        one[name] = none;
                    }
                }
            }
            assert_eq!(expected, Value::from(parts));
            let answers = question.parts.iter().map(|p| (p.id.clone(), vec!["a".into()]));
            run.codex.reply(&question.id, &answers.collect()).unwrap();
        }
        // So that the last answer is written before the record is read.
        run.codex.account().unwrap();
        assert!(hold(edition, &record(&run), &[])["a decision"] > 5);
    }
}

fn asks_the_same(approval: &Approval, p: &Value) -> bool {
    let same = |field: &Option<String>, name: &str| p[name].as_str() == field.as_deref();
    let asked = match &approval.asked {
        Asked::Command { kind, command, folder } => {
            // Codex says that a kind that is left out is a command.
            let expected = match p["kind"].as_str() {
                None | Some("command") => Kind::Run,
                Some("writeStdin") => Kind::Input,
                Some(other) => Kind::Other(other.into()),
            };
            *kind == expected && same(command, "command") && same(folder, "cwd")
        }
        Asked::FileChange { root } => same(root, "grantRoot"),
        Asked::Permissions(wanted) => p["permissions"] == *wanted,
        Asked::Tool { .. } | Asked::OfServer { .. } => false,
    };
    asked
        && same(&approval.reason, "reason")
        && p["threadId"] == *approval.conversation
        && p["turnId"] == *approval.turn
        && p["itemId"] == *approval.item
        && approval.request == *p
}

#[test]
fn every_form_of_an_answer_is_understood() {
    for edition in [STABLE, EXPERIMENTAL] {
        answers_are_understood(edition);
    }
}

fn answers_are_understood(edition: &str) {
    let run = Run::new(&[]);
    let rules = rules(run.home.path());
    let given = |call: &str| -> Vec<Value> {
        let (_, file) = CALLS.iter().find(|(name, _)| *name == call).unwrap();
        let schema = schema(edition, file);
        let forms = schema.examples(&schema.0);
        for form in &forms {
            schema.check(form).unwrap_or_else(|e| panic!("the test made a wrong {call}: {e}"));
        }
        forms
    };
    let next = |answer: &Value| {
        fs::write(run.home.path().join("answer.json"), answer.to_string()).unwrap();
    };
    for call in ["thread/start", "thread/resume"] {
        for answer in given(call) {
            next(&answer);
            let open = match call {
                "thread/start" => run.codex.new_conversation(&rules),
                _ => run.codex.resume("a", &rules),
            };
            match open {
                Ok(open) => {
                    assert_eq!(answer["approvalsReviewer"], "user");
                    assert_eq!(answer["thread"]["id"], open.id);
                    assert_eq!(answer["cwd"], open.folder.to_str().unwrap());
                    assert_eq!(answer["model"], open.model);
                    assert_eq!(answer["thread"]["turns"], Value::from(open.history));
                }
                Err(Error::OtherReviewer { .. }) => {
                    assert_ne!(answer["approvalsReviewer"], "user");
                }
                Err(e) => panic!("{e:?}: {answer}"),
            }
        }
    }
    for answer in given("turn/start") {
        next(&answer);
        assert_eq!(answer["turn"]["id"], run.codex.start_turn("a", "b").unwrap());
    }
    for answer in given("account/rateLimits/read") {
        next(&answer);
        let all = run.codex.limits().unwrap_or_else(|e| panic!("{e:?}: {answer}"));
        assert!(is_the_limit(&all[0], &answer["rateLimits"]), "{answer}\n{all:?}");
        let more = answer["rateLimitsByLimitId"].as_object();
        let more = more.map_or(0, |m| m.keys().filter(|id| **id != all[0].id).count());
        assert_eq!(all.len(), 1 + more, "{answer}");
        for limit in &all[1..] {
            let mut p = answer["rateLimitsByLimitId"][&limit.id].clone();
            p["limitId"] = limit.id.clone().into();
            assert!(is_the_limit(limit, &p), "{answer}\n{all:?}");
        }
    }
    let mut origins = BTreeSet::new();
    let mut is_the_past = |past: &Past, t: &Value| {
        let source = &t["source"];
        let origin = match &past.origin {
            Origin::Terminal => source == "cli",
            Origin::Program => source == "vscode" || source == "appServer",
            Origin::Exec => source == "exec",
            Origin::Itself(word) => {
                let of = &source["subAgent"];
                of == word.as_str() || of.get(word).is_some()
            }
            Origin::Other(word) => source == word.as_str() || source["custom"] == word.as_str(),
        };
        origins.insert(format!("{:?}", past.origin));
        let at = t["recencyAt"].as_i64().or_else(|| t["updatedAt"].as_i64());
        origin
            && t["id"] == *past.id
            && t["cwd"] == past.folder.to_str().unwrap()
            && t["name"].as_str() == past.name.as_deref()
            && t["preview"] == *past.first_words
            && at == Some(past.at)
            && t["model"].as_str() == past.model.as_deref()
            && t["forkedFromId"].is_string() == past.copy
    };
    for answer in given("thread/list") {
        next(&answer);
        let page = run.codex.past(&[run.home.path()], None).unwrap();
        let said = answer["data"].as_array().unwrap();
        assert_eq!((page.unread, page.all.len()), (0, said.len()), "{answer}");
        assert_eq!(page.next.as_deref(), answer["nextCursor"].as_str());
        for (past, said) in page.all.iter().zip(said) {
            assert!(is_the_past(past, said), "{said}\n{past:?}");
        }
    }
    for answer in given("thread/read") {
        next(&answer);
        let talk = run.codex.read_past("a").unwrap();
        let thread = &answer["thread"];
        assert!(is_the_past(&talk.of, thread), "{thread}\n{talk:?}");
        assert_eq!(thread["reasoningEffort"].as_str(), talk.effort.as_deref());
        assert_eq!(thread["turns"], Value::from(talk.history));
    }
    assert!(origins.len() > 6, "{origins:?}");
    let mut found = 0;
    for answer in given("fuzzyFileSearch") {
        next(&answer);
        let all = run.codex.find_files(run.home.path(), "a").unwrap();
        let all: Vec<Value> = all
            .iter()
            .map(|f| {
                let kind = if f.is_folder { "directory" } else { "file" };
                json!([f.name, f.path.to_str().unwrap(), kind])
            })
            .collect();
        let said = answer["files"].as_array().unwrap().iter();
        let said = said.map(|f| json!([f["file_name"], f["path"], f["match_type"]]));
        assert_eq!(all, said.collect::<Vec<_>>());
        found += all.len();
    }
    assert!(found > 1, "no file was among the answers");
    let mut kinds = BTreeSet::new();
    for answer in given("account/read") {
        next(&answer);
        let a = &answer["account"];
        let field = |name: &str| a[name].as_str().map(String::from);
        kinds.insert(a["type"].to_string());
        let expected = match a["type"].as_str() {
            None => Account::None { needed: answer["requiresOpenaiAuth"] == true },
            Some("chatgpt") => Account::Chatgpt {
                email: field("email"),
                plan: field("planType").unwrap(),
                workspace: field("workspaceName"),
            },
            Some("apiKey") => Account::ApiKey,
            Some(other) => Account::Other(other.into()),
        };
        assert_eq!(run.codex.account(), Ok(expected), "{answer}");
    }
    // The fields that the window shows, and the kinds of account, are still there.
    let account = schema(edition, "v2/GetAccountResponse");
    let chatgpt = account.definition("Account")["oneOf"].as_array().unwrap();
    let chatgpt = chatgpt.iter().find(|a| a["properties"]["type"]["enum"][0] == "chatgpt").unwrap();
    for name in ["email", "planType", "workspaceName"] {
        assert!(chatgpt["properties"].get(name).is_some(), "the account has no {name} any more");
    }
    assert!(kinds.contains("\"apiKey\""), "{kinds:?}");
}

#[test]
#[ignore = "needs target/real.log, which `cargo run --example real` writes"]
fn what_the_real_server_said_is_as_described() {
    let log = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/real.log");
    let lines: Vec<(bool, String)> = fs::read_to_string(log)
        .expect("no record of the real server")
        .lines()
        .filter_map(|line| line.split_once(' '))
        .filter(|(who, _)| *who != "process")
        .map(|(who, line)| (who == "desk", line.into()))
        .collect();
    println!("{:?}", hold(EXPERIMENTAL, &lines, &[]));
}
