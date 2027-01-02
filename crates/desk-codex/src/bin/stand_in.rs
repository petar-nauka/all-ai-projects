//! Plays the app server of Codex for the tests. It is no part of the product and calls no
//! model. What it says has the form that Codex 0.180.0 describes: `tests/description.rs`
//! compares every line.
//!
//! `stand-in [mode...] app-server`. The modes: `slow` answers `account/read` after four seconds, `slow-start` the first call,
//! `mute` never answers it, `mute-again` only the first time, `old` names an earlier version, `new` a later one, `nameless` names none, `describes=<file>` has for `generate-json-schema` what stands in this file, `changed=<word>` with this word spoiled everywhere, `describes-late` after a minute, `describes-much` without an end, `strict`
//! always has Codex as reviewer, `no-sandbox` gives only reading for all but full access, as
//! Codex does on a Windows where its sandbox is not set up, `wide-sandbox` gives no limit at all, `forbids`
//! takes neither its own reviewer nor `never` nor full access, as where an organisation says no,
//! `trusts` does with a project as Codex does where its sandbox is set up: with a word of trust and no sandbox
//! named it may write, and without a word it writes into `config.toml` in `CODEX_HOME` that it trusts the folder
//! of a new conversation in which it may write,
//! `replaces` gives the usual rules in their place and says so, `broken` ends at once, `child` leaves a process behind,
//! `sleep` is that process, `lingers` takes three seconds to end when its input is closed, `slow-stop` a second to stop a turn, `no-stop` refuses to stop it, `started` writes how it was started into `started.json`, `record` writes every line into `record.jsonl` in `CODEX_HOME`.
//!
//! What a turn asks for is asked as the rules of its conversation say: with `never` and full access
//! it is done at once, and with `auto_review` the reviewer decides. It refuses `ask-command`, takes
//! too long for `ask-network`, and allows the others. By the source of 0.180.0 a conversation that is
//! returned to without a sandbox can get the one of its last turn: so it is here.
//!
//! For what a turn is told: `no-models` gives no list of models, `endless`
//! always has one more page of them, `no-skills` none of skills,
//! `fill` says after every turn how full the conversation is, `reroute` gives every turn to
//! another model, `takes-any` takes a model that is not in the list and then fails the turn, as
//! the source of Codex 0.180.0 reads, `gone-model` opens with such a model, `slow-compact` makes a conversation shorter only until it is stopped. A model or an effort that is not in the list is refused, as Codex does.
//!
//! A message for the turn that goes on is taken by every play that lasts; `talk` answers it before
//! it goes on, `wait` ends with it. `late` ends the turn just before that message, `slow-compact`
//! cannot take it.
//!
//! How much of the limits is used: 37% of five hours and 12% of a week, one more after every turn,
//! as Codex says it for a login with ChatGPT. `no-limits` gives an empty limit, `no-usage` cannot
//! ask, `low` has used 86%, `reached` 100%, `tells-limits` says a new number by itself in every
//! turn, at a stop and after a change of the account, `late-limits` answers only at a stop. A file `limits.json` in `CODEX_HOME` is what `account/rateLimits/read` answers.
//!
//! Files are looked for on the disk, as Codex does, and at most 50 are given; `thousand` gives up
//! to 1,000 and `no-search` refuses.
//!
//! A review of changes plays what `review=<name>` says: `five` findings in three files, `none`,
//! `outside` (paths that lead out of the project), `odd` (one finding without a place), `prose`
//! (findings with no form at all), `many` (200), `blind` (every command was refused, as the source
//! reads for a Windows without a sandbox), `empty` (ends with nothing), `fail`, `crash`, `refuse`
//! (does not begin) and `slow` (until it is stopped). Without one it is `none`. As the source of
//! 0.180.0 reads, its turn is begun under another number than the one it is ended by, and its text
//! comes twice. With `no-sandbox` Codex says that its sandbox is not set up.
//!
//! The text of a turn chooses the play: `parts`, `command`, `change`, `permissions`,
//! `withdrawn`, `wait`, `crash`, `strange`, `review`, `fail`, `fail-later`, `fail-limit` and `fail-network` (only the first turn), `hang-up`; any other text is
//! answered at once. These are for a person who looks at a window: `echo`, `long`,
//! `ask-command`, `ask-files`, `ask-network`, `ask-permissions`, `ask-question`, `ask-tool`
//! (a tool of an MCP server), `ask-form`, `ask-sure`, `ask-page`, `ask-dressed` and `ask-other` (such a server itself asks, the last two as if it were a tool), `ask-strange`
//! (which the library cannot answer), `formats` (every kind of formatting), `bad` (what an
//! answer must not be able to do), `small` (`formats` in small parts), `which` (only the model,
//! the effort and what was attached; `formats` and `small` say it at their end too), `big` and
//! `many` (200 KB at once, and 2,000 parts), `talk` (half a minute in several answers), `account` (another one logs in; `account-wait` then goes on, and `account-often` says it once a second) and `refused` (the turn
//! fails because the login is no longer taken; `account-refused` half a second after a notice of the account). With the mode
//! `play=<name>` every turn is this play, whatever its text. `say` repeats the lines of `say.jsonl` in `CODEX_HOME` (`say-wait` then goes on), and a file
//! `answer.json` there is the answer to the next call after the first exchange, `answer-turn-start.json`
//! to the next call of that name; an empty one is no answer at all. Conversations are kept in `CODEX_HOME`, so that one can be returned to; with `keeps-words` also what the person wrote in them.
//!
//! A text whose last line is `then writes <file>; done` really writes that file in the folder of the
//! conversation, as the stand-in of a terminal does.
//!
//! `steps` is a turn with ten steps, two seconds each, that ends well, and `steps-fail` one that
//! fails after five; with the mode `quick` a step is over at once.
//!
//! The list of conversations is `conversations.json` in `CODEX_HOME`: an array of threads as Codex
//! gives them, of which only what differs from a usual one must be there; the turns of each are in
//! `<id>.json`. With `holds` the stand-in writes its own conversations there too, and gives each new
//! one a number of its own. `no-list` does not know the two requests, as an older Codex,
//! `list-fails` cannot read the list, `strays` gives also those of other folders, `slow-list`
//! takes a second for each part.

use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How the last line of a text begins that asks for a file.
const WRITES: &str = "then writes ";

struct StandIn {
    modes: Vec<String>,
    inbox: Receiver<String>,
    home: PathBuf,
    /// The conversation, the turn and the play that stands still until the client speaks.
    open: Option<(String, String, String)>,
    asked: u64,
    /// How often it was asked who is logged in.
    accounts: u64,
    turns: u64,
    model: String,
    effort: Option<String>,
    /// What came for the turn that goes on and was not answered yet.
    added: Vec<String>,
    /// The question about the limits that `late-limits` has not answered yet.
    owed: Option<Value>,
    /// As in the answer that opened the conversation.
    opened: Value,
    /// The item that says what the last review was of.
    kept_review: Value,
    /// What the person wrote for the turn that goes on.
    words: Value,
}

fn main() {
    let mut modes: Vec<String> = std::env::args().skip(1).collect();
    if modes.first().is_some_and(|m| m == "sleep") {
        return std::thread::sleep(Duration::from_secs(60));
    }
    if let Some(at) = modes.iter().position(|m| m == "generate-json-schema") {
        assert_eq!((&*modes[at - 1], &*modes[at + 1]), ("app-server", "--out"));
        return describe(&modes[..at - 1], Path::new(&modes[at + 2]));
    }
    assert_eq!(modes.pop().as_deref(), Some("app-server"));
    let (to_me, inbox) = channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            if to_me.send(line.unwrap()).is_err() {
                return;
            }
        }
    });
    let home = PathBuf::from(std::env::var_os("CODEX_HOME").expect("CODEX_HOME is not set"));
    let mut me = StandIn {
        modes,
        inbox,
        home,
        open: None,
        asked: 0,
        accounts: 0,
        turns: 0,
        model: "stand-in".into(),
        effort: Some("medium".into()),
        added: vec![],
        owed: None,
        opened: Value::Null,
        kept_review: Value::Null,
        words: Value::Null,
    };
    if me.is("broken") {
        eprintln!("the configuration cannot be read");
        std::process::exit(3);
    }
    if me.is("child") {
        // Nobody waits for it: the test ends it through the group.
        #[allow(clippy::zombie_processes)]
        let child = Command::new(std::env::current_exe().unwrap())
            .arg("sleep")
            .stdin(Stdio::null())
            .spawn()
            .unwrap();
        fs::write(me.home.join("child"), child.id().to_string()).unwrap();
    }
    if me.is("started") {
        let text = |s: std::ffi::OsString| s.into_string().unwrap();
        let started = json!({
            "arguments": std::env::args().skip(1).collect::<Vec<_>>(),
            "folder": std::env::current_dir().unwrap(),
            "process": std::process::id(),
            "variables": std::env::vars_os().map(|(n, v)| [text(n), text(v)]).collect::<Vec<_>>(),
        });
        fs::write(me.home.join("started.json"), started.to_string()).unwrap();
    }
    while let Ok(line) = me.inbox.recv() {
        me.take(&line);
    }
    if me.is("lingers") {
        std::thread::sleep(Duration::from_secs(3));
    }
}

/// Writes its description of itself, as `codex app-server generate-json-schema` does. The file holds all of
/// them, by name: see `tests/common/shorten.py`.
fn describe(modes: &[String], out: &Path) {
    let given = |word: &str| modes.iter().find_map(|m| m.strip_prefix(word));
    if let Some(tells) = given("tells=") {
        let names: Vec<_> = std::env::vars_os().map(|(n, _)| n.into_string().unwrap()).collect();
        fs::write(tells, names.join("\n")).unwrap();
    }
    if modes.iter().any(|m| m == "describes-late") {
        std::thread::sleep(Duration::from_secs(60));
    }
    if modes.iter().any(|m| m == "describes-much") {
        for n in 0.. {
            fs::write(out.join(n.to_string()), vec![b' '; 1024 * 1024]).unwrap();
        }
    }
    let Some(file) = given("describes=") else { std::process::exit(2) };
    let mut text = fs::read_to_string(file).unwrap();
    if let Some(word) = given("changed=") {
        text = text.replace(&format!("\"{word}\""), &format!("\"{word}-2\""));
    }
    let all: BTreeMap<String, Value> = serde_json::from_str(&text).unwrap();
    for (name, schema) in all {
        let file = out.join(name).with_extension("json");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, schema.to_string()).unwrap();
    }
}

impl StandIn {
    /// As Codex 0.180.0 does it at a new conversation in which it may write: SEEN on 2027-01-01. With a word
    /// of trust among the arguments it writes nothing.
    fn trusts(&self, params: &Value) {
        let named = params["sandbox"].as_str().map(str::to_owned).or_else(|| self.named());
        let writes = named.is_some_and(|sandbox| sandbox != "read-only");
        if self.is("trusts") && writes && !self.is_told() && !self.is_known(params) {
            let folder = params["cwd"].as_str().unwrap().to_lowercase();
            let word = format!("[projects.'{folder}']\ntrust_level = \"trusted\"\n");
            let file = self.home.join("config.toml");
            let before = fs::read_to_string(&file).unwrap_or_default();
            fs::write(file, before + &word).unwrap();
        }
    }

    fn is_told(&self) -> bool {
        self.modes.iter().any(|mode| mode.starts_with("projects="))
    }

    /// The folders that the account trusts or does not, as they are written there.
    fn trusted(&self) -> BTreeMap<String, bool> {
        let all = fs::read_to_string(self.home.join("config.toml")).unwrap_or_default();
        let each = all.split("[projects.'").skip(1).filter_map(|one| one.split_once("']"));
        each.map(|(folder, how)| (folder.into(), how.contains("\"trusted\""))).collect()
    }

    /// Whether the account knows the folder of the conversation, or one above it.
    fn is_known(&self, params: &Value) -> bool {
        let same = |one: &str| Path::new(&one.to_lowercase()).components().collect::<PathBuf>();
        let folder = same(params["cwd"].as_str().unwrap());
        self.trusted().keys().any(|one| folder.starts_with(same(one)))
    }

    /// The sandbox that the settings of the account name.
    fn named(&self) -> Option<String> {
        let all = fs::read_to_string(self.home.join("config.toml")).ok()?;
        let named = all.lines().find_map(|line| line.strip_prefix("sandbox_mode = "))?;
        Some(named.trim_matches('"').into())
    }

    fn is(&self, mode: &str) -> bool {
        self.modes.iter().any(|m| m == mode)
    }

    fn record(&self, who: &str, line: &str) {
        if self.is("record") {
            let file = self.home.join("record.jsonl");
            let mut file = fs::OpenOptions::new().create(true).append(true).open(file).unwrap();
            // In one piece: a test reads it meanwhile.
            file.write_all(format!("{who} {line}\n").as_bytes()).unwrap();
        }
    }

    fn take(&mut self, line: &str) {
        self.record("client", line);
        self.obey(&serde_json::from_str(line).unwrap());
    }

    fn line(&self, line: &str) {
        self.record("server", line);
        let mut out = std::io::stdout().lock();
        // A client that is gone is no reason to panic.
        let _ = writeln!(out, "{line}").and_then(|()| out.flush());
    }

    fn say(&self, message: Value) {
        self.line(&message.to_string());
    }

    fn tell(&self, method: &str, params: Value) {
        self.say(json!({ "method": method, "params": params, "emittedAtMs": 1 }));
    }

    fn obey(&mut self, message: &Value) {
        let id = &message["id"];
        let params = &message["params"];
        let Some(method) = message["method"].as_str() else {
            return self.answered(id, &message["result"]);
        };
        // Not for a message that waits for no answer. The panel asks for the limits by itself.
        let given = ["answer.json".into(), format!("answer-{}.json", method.replace('/', "-"))];
        let given = given.iter().map(|name| self.home.join(name)).find(|file| file.exists());
        if let Some(given) = given.filter(|_| !id.is_null()) {
            let answer = fs::read(&given).unwrap();
            fs::remove_file(given).unwrap();
            if answer.is_empty() {
                return;
            }
            let answer: Value = serde_json::from_slice(&answer).unwrap();
            return self.say(json!({ "id": id, "result": answer }));
        }
        let result = match method {
            "initialize" => {
                if self.is("slow-start") {
                    std::thread::sleep(Duration::from_secs(1));
                }
                let version = match (self.is("old"), self.is("new")) {
                    (true, _) => "0.130.0",
                    (_, true) => "0.181.0",
                    _ => "0.180.0",
                };
                let name = params["clientInfo"]["name"].as_str().unwrap();
                let presents = match self.is("nameless") {
                    true => "somebody".into(),
                    false => format!(
                        "{name}/{version} (Windows 10.0.26300; x86_64) unknown ({name}; 0.1.0)"
                    ),
                };
                json!({ "userAgent": presents, "codexHome": self.home, "platformFamily": "windows", "platformOs": "windows" })
            }
            "initialized" => return,
            "account/read" => {
                self.accounts += 1;
                if self.is("mute") || (self.is("mute-again") && self.accounts > 1) {
                    return;
                }
                if self.is("slow") {
                    std::thread::sleep(Duration::from_secs(4));
                }
                self.account()
            }
            "thread/start" | "thread/resume" if self.is("forbids") && is_wide(params) => {
                let message = "`never` is not in the allowed set [OnRequest] (set by requirements)";
                let error = json!({ "code": -32600, "message": message });
                return self.say(json!({ "id": id, "error": error }));
            }
            "thread/start" => {
                self.trusts(params);
                let free = |n: &u32| !self.file(&format!("conversation-{n}")).exists();
                let n = if self.is("holds") { (1..).find(free).unwrap() } else { 1 };
                self.conversation(&format!("conversation-{n}"), params, &[])
            }
            "thread/list" | "thread/read" if self.is("no-list") => {
                let message = format!("Invalid request: unknown variant `{method}`");
                let error = json!({ "code": -32600, "message": message });
                return self.say(json!({ "id": id, "error": error }));
            }
            "thread/list" if self.is("list-fails") => {
                let error = json!({ "code": -32603, "message": "failed to list threads" });
                return self.say(json!({ "id": id, "error": error }));
            }
            "thread/list" => {
                if self.is("slow-list") {
                    std::thread::sleep(Duration::from_secs(1));
                }
                self.list(params)
            }
            "thread/read" => {
                let conversation = params["threadId"].as_str().unwrap();
                let known = self.held().into_iter().find(|t| t["id"] == conversation);
                let (Some(mut thread), Ok(turns)) = (known, fs::read(self.file(conversation)))
                else {
                    let message = format!("thread not loaded: {conversation}");
                    let error = json!({ "code": -32600, "message": message });
                    return self.say(json!({ "id": id, "error": error }));
                };
                if params["includeTurns"] == true {
                    thread["turns"] = serde_json::from_slice(&turns).unwrap();
                }
                json!({ "thread": thread })
            }
            "thread/resume" => {
                let conversation = params["threadId"].as_str().unwrap();
                let Ok(kept) = fs::read(self.file(conversation)) else {
                    let error = json!({ "code": -32600, "message": "no such conversation" });
                    return self.say(json!({ "id": id, "error": error }));
                };
                let turns: Vec<Value> = serde_json::from_slice(&kept).unwrap();
                let held = self.held().into_iter().find(|t| t["id"] == conversation);
                if let Some(model) = held.as_ref().and_then(|t| t["model"].as_str()) {
                    self.model = model.into();
                }
                self.conversation(conversation, params, &turns)
            }
            "turn/start" => {
                let conversation = params["threadId"].as_str().unwrap();
                let old = (self.model.clone(), self.effort.clone());
                if let Err(why) = self.choose(params) {
                    (self.model, self.effort) = old;
                    let message = format!("invalid thread settings override: {why}");
                    let error = json!({ "code": -32600, "message": message });
                    return self.say(json!({ "id": id, "error": error }));
                }
                self.turns += 1;
                let turn = format!("turn-{}", self.turns);
                self.say(
                    json!({ "id": id, "result": { "turn": a_turn(&turn, "inProgress", &[]) } }),
                );
                if old != (self.model.clone(), self.effort.clone()) {
                    self.settings(conversation);
                }
                let input = params["input"].as_array().unwrap();
                let text = input.iter().find_map(|i| i["text"].as_str()).unwrap_or_default();
                if self.is("reroute") {
                    self.tell("model/rerouted", json!({ "threadId": conversation, "turnId": turn, "fromModel": self.model, "toModel": "stand-in-mini", "reason": "highRiskCyberActivity" }));
                }
                return self.play(conversation, &turn, text, input);
            }
            "model/list" | "skills/list" => {
                let (mode, what) = match method {
                    "model/list" => ("no-models", "models"),
                    _ => ("no-skills", "skills"),
                };
                if self.is(mode) {
                    let message = format!("the list of {what} cannot be read");
                    let error = json!({ "code": -32603, "message": message });
                    return self.say(json!({ "id": id, "error": error }));
                }
                if what == "skills" {
                    json!({ "data": [{ "cwd": params["cwds"][0], "errors": [], "skills": skills(&self.home) }] })
                } else if self.is("endless") {
                    json!({ "data": models(), "nextCursor": "more" })
                } else if params["cursor"].is_null() {
                    // In two pages, as a long list would come.
                    json!({ "data": models()[..2], "nextCursor": "2" })
                } else {
                    json!({ "data": models()[2..], "nextCursor": null })
                }
            }
            "thread/compact/start" => {
                self.say(json!({ "id": id, "result": {} }));
                if self.is("slow-compact") {
                    // The client can stop it before it has a number.
                    std::thread::sleep(Duration::from_millis(500));
                }
                self.turns += 1;
                let turn = format!("turn-{}", self.turns);
                let conversation = params["threadId"].as_str().unwrap();
                self.status(conversation, json!({ "type": "active", "activeFlags": [] }));
                self.tell(
                    "turn/started",
                    json!({ "threadId": conversation, "turn": a_turn(&turn, "inProgress", &[]) }),
                );
                if self.is("slow-compact") {
                    self.open = Some((conversation.into(), turn, "compact".into()));
                    return;
                }
                let item = json!({ "type": "contextCompaction", "id": format!("shorter-{turn}") });
                self.tell("item/started", json!({ "threadId": conversation, "turnId": turn, "item": item, "startedAtMs": 1 }));
                self.fill(conversation, &turn, 9_000);
                return self.finish(conversation, &turn, "completed", &[item]);
            }
            "config/read" => {
                let level = |trusted| if trusted { "trusted" } else { "untrusted" };
                let projects = |all: BTreeMap<String, bool>| {
                    let all = all.into_iter();
                    all.map(|(folder, one)| (folder, json!({ "trust_level": level(one) })))
                        .collect::<Map<_, _>>()
                };
                let told = self.modes.iter().find(|mode| mode.starts_with("projects="));
                let told = told.map(|told| BTreeMap::from([(told.clone(), true)]));
                let layer = |name: Value, all| json!({ "name": name, "version": "1", "config": { "projects": projects(all) } });
                let user = json!({ "type": "user", "file": self.home.join("config.toml") });
                json!({ "config": { "sandbox_mode": self.named() }, "origins": {}, "layers": [
                    layer(json!({ "type": "sessionFlags" }), told.unwrap_or_default()),
                    // A trusted project can say it of itself: by the source of 0.180.0.
                    layer(json!({ "type": "project", "dotCodexFolder": self.home.join(".codex") }), BTreeMap::from([(params["cwd"].as_str().unwrap().into(), true)])),
                    layer(user, self.trusted()),
                ] })
            }
            "windowsSandbox/readiness" => {
                json!({ "status": if self.is("no-sandbox") { "notConfigured" } else { "ready" } })
            }
            "review/start" => return self.review(id, params),
            "turn/steer" => {
                let given = params["expectedTurnId"].as_str().unwrap();
                if self.is("late")
                    && let Some((conversation, turn, _)) = self.open.take()
                {
                    self.finish(&conversation, &turn, "completed", &[]);
                }
                let why = match &self.open {
                    None => "no active turn to steer".into(),
                    Some((_, turn, _)) if turn != given => {
                        format!("expected active turn id `{given}` but found `{turn}`")
                    }
                    Some((_, _, play)) if play == "compact" => "cannot steer a compact turn".into(),
                    Some((_, _, play)) if play == "review" => "cannot steer a review turn".into(),
                    Some(_) => String::new(),
                };
                if !why.is_empty() {
                    let error = json!({ "code": -32600, "message": why });
                    return self.say(json!({ "id": id, "error": error }));
                }
                self.say(json!({ "id": id, "result": { "turnId": given } }));
                let input = params["input"].as_array().unwrap();
                let text = input.iter().find_map(|i| i["text"].as_str()).unwrap_or_default();
                self.added.push(text.into());
                if self.open.as_ref().is_some_and(|(_, _, play)| play == "wait") {
                    let (conversation, turn, _) = self.open.take().unwrap();
                    let sent = json!({ "type": "userMessage", "id": format!("added-{turn}"), "content": input });
                    let answer =
                        json!({ "type": "agentMessage", "id": "answer-2", "text": self.taken() });
                    self.finish(&conversation, &turn, "completed", &[sent, answer]);
                }
                return;
            }
            "account/rateLimits/read" if self.is("late-limits") => {
                return self.owed = Some(id.clone());
            }
            "account/rateLimits/read" => match self.limits() {
                Ok(limits) => limits,
                Err((code, why)) => {
                    return self
                        .say(json!({ "id": id, "error": { "code": code, "message": why } }));
                }
            },
            "fuzzyFileSearch" => {
                if self.is("no-search") {
                    let error = json!({ "code": -32603, "message": "the files cannot be read" });
                    return self.say(json!({ "id": id, "error": error }));
                }
                let roots = params["roots"].as_array().unwrap();
                let most = if self.is("thousand") { 1_000 } else { 50 };
                json!({ "files": files(roots[0].as_str().unwrap(), params["query"].as_str().unwrap(), most) })
            }
            "turn/interrupt" if self.is("no-stop") => {
                let error = json!({ "code": -32600, "message": "this turn cannot be stopped" });
                return self.say(json!({ "id": id, "error": error }));
            }
            "turn/interrupt" => {
                let given = params["turnId"].as_str().unwrap();
                if let Some((_, turn, play)) = &self.open
                    && play == "review"
                    && given.strip_prefix("inside-").unwrap_or(given) != turn
                {
                    let why = format!("expected active turn id {given} but found {turn}");
                    let error = json!({ "code": -32600, "message": why });
                    return self.say(json!({ "id": id, "error": error }));
                }
                self.say(json!({ "id": id, "result": {} }));
                self.tell_limits();
                if let Some(id) = self.owed.take() {
                    self.say(json!({ "id": id, "result": { "rateLimits": self.limit() } }));
                }
                if self.is("slow-stop") {
                    std::thread::sleep(Duration::from_secs(1));
                }
                if let Some((conversation, turn, play)) = self.open.take() {
                    if play == "review" {
                        return self.review_over(&conversation, &turn, "interrupted", None);
                    }
                    if !["wait", "long", "compact"].contains(&play.as_str()) {
                        self.resolved(&conversation);
                    }
                    self.finish(&conversation, &turn, "interrupted", &[]);
                }
                return;
            }
            other => panic!("the client asked for {other}"),
        };
        self.say(json!({ "id": id, "result": result }));
    }

    /// The conversations of the list, each with all that Codex always gives.
    fn held(&self) -> Vec<Value> {
        let kept = fs::read(self.home.join("conversations.json"));
        let kept: Vec<Value> = kept.map_or(vec![], |k| serde_json::from_slice(&k).unwrap());
        let whole = |given: Value| {
            let mut whole = json!({
                "sessionId": given["id"], "cliVersion": "0.180.0", "createdAt": 1, "updatedAt": 1,
                "ephemeral": false, "modelProvider": "nobody", "preview": "", "projectId": null,
                "source": "vscode", "status": { "type": "notLoaded" }, "turns": [],
            });
            let all = whole.as_object_mut().unwrap();
            all.extend(given.as_object().unwrap().clone());
            whole
        };
        kept.into_iter().map(whole).collect()
    }

    /// As the source of 0.180.0 reads: the folder must be the same, and what is not from a person
    /// is left out when nobody asks for it.
    fn list(&self, params: &Value) -> Value {
        assert_eq!(params["sortKey"], "recency_at");
        let folders = params["cwd"].as_array().unwrap();
        let is_here = |t: &Value| {
            let same = |f: &Value| {
                let [a, b] = [f, &t["cwd"]].map(|f| f.as_str().unwrap().to_lowercase());
                a == b
            };
            self.is("strays") || folders.iter().any(same)
        };
        let of_a_person = |t: &Value| t["source"] == "cli" || t["source"] == "vscode";
        let mut all = self.held();
        all.retain(|t| is_here(t) && (self.is("strays") || of_a_person(t)));
        let at = |t: &Value| t["recencyAt"].as_i64().or(t["updatedAt"].as_i64());
        all.sort_by_key(|t| std::cmp::Reverse(at(t)));
        let from: usize = params["cursor"].as_str().map_or(0, |c| c.parse().unwrap());
        let most = params["limit"].as_u64().unwrap_or(25).min(100) as usize;
        let next = (from + most < all.len()).then(|| (from + most).to_string());
        let page: Vec<_> = all.into_iter().skip(from).take(most).collect();
        json!({ "data": page, "nextCursor": next, "backwardsCursor": null })
    }

    /// Writes a conversation of its own into the list, as something has happened in it now.
    fn hold(&self, conversation: &str) {
        let file = self.home.join("conversations.json");
        let mut all: Vec<Value> =
            fs::read(&file).map_or(vec![], |k| serde_json::from_slice(&k).unwrap());
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        let at = all.iter().position(|t| t["id"] == conversation).unwrap_or_else(|| {
            let content = self.words["content"].as_array();
            let words = content.into_iter().flatten().find_map(|c| c["text"].as_str());
            all.push(json!({
                "id": conversation, "cwd": self.opened["cwd"], "createdAt": now,
                "preview": words.unwrap_or_default(),
            }));
            all.len() - 1
        });
        all[at]["updatedAt"] = now.into();
        all[at]["recencyAt"] = now.into();
        all[at]["model"] = self.model.as_str().into();
        // Whole at once: another server of the same folder can be reading it.
        let new = file.with_extension("new");
        fs::write(&new, Value::from(all).to_string()).unwrap();
        fs::rename(new, file).unwrap();
    }

    fn account(&self) -> Value {
        // Put there by the test, with what Codex would answer.
        let given = fs::read(self.home.join("account.json"));
        given.map_or(json!({ "account": null, "requiresOpenaiAuth": true }), |a| {
            serde_json::from_slice(&a).unwrap()
        })
    }

    fn limits(&self) -> Result<Value, (i64, &'static str)> {
        if let Ok(given) = fs::read(self.home.join("limits.json")) {
            return Ok(serde_json::from_slice(&given).unwrap());
        }
        match self.account()["account"]["type"].as_str() {
            None => {
                return Err((-32600, "codex account authentication required to read rate limits"));
            }
            Some("chatgpt") => {}
            Some(_) => return Err((-32600, "chatgpt authentication required to read rate limits")),
        }
        if self.is("no-usage") {
            return Err((-32603, "failed to fetch codex rate limits: the network is down"));
        }
        let limit = if self.is("no-limits") { json!({ "limitId": "codex" }) } else { self.limit() };
        Ok(json!({ "rateLimits": limit, "rateLimitsByLimitId": { "codex": limit } }))
    }

    fn limit(&self) -> Value {
        let used = match () {
            () if self.is("reached") => 100,
            () if self.is("low") => 86,
            () => 37 + self.turns,
        };
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        // Whole hours, as a person would read them.
        let hour = |later: u64| (now / 3600 + later) * 3600;
        json!({
            "limitId": "codex", "limitName": null, "planType": "plus",
            "primary": { "usedPercent": used, "windowDurationMins": 300, "resetsAt": hour(3) },
            "secondary": { "usedPercent": 12, "windowDurationMins": 10_080, "resetsAt": hour(80) },
            "credits": { "hasCredits": false, "unlimited": false, "balance": null },
            "rateLimitReachedType": self.is("reached").then_some("rate_limit_reached"),
        })
    }

    fn review(&mut self, id: &Value, params: &Value) {
        let given = self.modes.iter().find_map(|m| m.strip_prefix("review=")).map(String::from);
        let play = given.as_deref().unwrap_or("none");
        if play == "refuse" {
            let error = json!({ "code": -32600, "message": "this account cannot review" });
            return self.say(json!({ "id": id, "error": error }));
        }
        let conversation = params["threadId"].as_str().unwrap();
        self.turns += 1;
        let turn = format!("turn-{}", self.turns);
        let hint = entered(&params["target"]);
        let sent = json!({ "type": "userMessage", "id": turn, "content": [{ "type": "text", "text": hint["review"] }] });
        self.say(json!({ "id": id, "result": { "reviewThreadId": conversation, "turn": a_turn(&turn, "inProgress", &[sent]) } }));
        self.item(conversation, &turn, &hint);
        self.kept_review = hint;
        self.status(conversation, json!({ "type": "active", "activeFlags": [] }));
        // The number of the reviewer inside, and not the one of the review.
        let inside = a_turn(&format!("inside-{turn}"), "inProgress", &[]);
        self.tell("turn/started", json!({ "threadId": conversation, "turn": inside }));
        if play == "crash" {
            self.keep(
                conversation,
                a_turn(&turn, "interrupted", std::slice::from_ref(&self.kept_review)),
            );
            eprintln!("the stand-in crashes in a review");
            std::process::exit(9);
        }
        self.open = Some((conversation.into(), turn.clone(), "review".into()));
        let status = if play == "blind" { "declined" } else { "completed" };
        for (n, command) in ["git status --short", "git diff"].iter().enumerate() {
            // Of what the reviewer inside says on its way, Codex tells only the beginning.
            let says =
                json!({ "type": "agentMessage", "id": format!("says-{turn}-{n}"), "text": "" });
            self.tell(
                "item/started",
                json!({ "threadId": conversation, "turnId": turn, "item": says, "startedAtMs": 1 }),
            );
            self.item(
                conversation,
                &turn,
                &json!({
                    "type": "commandExecution", "id": format!("look-{turn}-{n}"), "status": status,
                    "commandActions": [], "command": command, "cwd": self.opened["cwd"],
                    "exitCode": (play != "blind").then_some(0),
                }),
            );
            // For a person who looks at it.
            let longest = if play == "slow" { 3_600_000 } else { 200 };
            match self.inbox.recv_timeout(Duration::from_millis(longest)) {
                Ok(line) => self.take(&line),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => std::process::exit(0),
            }
            if self.open.is_none() {
                return;
            }
        }
        self.open = None;
        if play == "fail" {
            let error = json!({ "message": "the limit is reached" });
            self.tell("error", json!({ "threadId": conversation, "turnId": turn, "error": error, "willRetry": false }));
            return self.review_over(conversation, &turn, "failed", None);
        }
        let text = reviewed(play, self.opened["cwd"].as_str().unwrap());
        self.review_over(conversation, &turn, "completed", text);
    }

    /// Codex says what was found as an item and once more as an answer.
    fn review_over(&self, conversation: &str, turn: &str, how: &str, text: Option<String>) {
        const NONE: &str =
            "Review was interrupted. Please re-run /review and wait for it to complete.";
        let review = text.clone().unwrap_or("Reviewer failed to output a response.".into());
        let items = [
            self.kept_review.clone(),
            json!({ "type": "exitedReviewMode", "id": format!("exited-{turn}"), "review": review }),
            json!({ "type": "agentMessage", "id": format!("again-{turn}"), "text": text.as_deref().unwrap_or(NONE) }),
        ];
        items[1..].iter().for_each(|item| self.item(conversation, turn, item));
        let error = json!({ "message": "the limit is reached" });
        let mut kept = a_turn(turn, how, &items);
        if how == "failed" {
            kept["error"] = error.clone();
        }
        self.keep(conversation, kept);
        self.end(conversation, turn, how, error);
    }

    /// Its beginning and its end.
    fn item(&self, conversation: &str, turn: &str, item: &Value) {
        for (what, at) in [("item/started", "startedAtMs"), ("item/completed", "completedAtMs")] {
            self.tell(
                what,
                json!({ "threadId": conversation, "turnId": turn, "item": item, at: 1 }),
            );
        }
    }

    /// The answer to what was added to the turn.
    fn taken(&mut self) -> String {
        let all: Vec<_> = self.added.drain(..).map(|text| format!("„{text}“")).collect();
        format!("Видях какво добави: {}. Вземам го предвид.", all.join(", "))
    }

    fn file(&self, conversation: &str) -> PathBuf {
        self.home.join(conversation).with_extension("json")
    }

    /// The sandbox of the last turn.
    fn rules(&self, conversation: &str) -> PathBuf {
        self.home.join(conversation).with_extension("sandbox")
    }

    /// Takes the model and the effort of a turn, or says why not.
    fn choose(&mut self, params: &Value) -> Result<(), String> {
        if let Some(model) = params["model"].as_str() {
            self.model = model.into();
        }
        if let Some(effort) = params["effort"].as_str() {
            self.effort = Some(effort.into());
        }
        if params["model"].is_null() && params["effort"].is_null() {
            return Ok(());
        }
        let all = models();
        let Some(model) = all.iter().find(|m| m["model"] == *self.model) else {
            if self.is("takes-any") {
                return Ok(());
            }
            return Err(format!("unknown model `{}`", self.model));
        };
        let efforts = model["supportedReasoningEfforts"].as_array().unwrap();
        let effort = self.effort.as_deref().unwrap_or_default();
        if !efforts.iter().any(|e| e["reasoningEffort"] == effort) {
            return Err(format!("`{}` has no effort `{effort}`", self.model));
        }
        Ok(())
    }

    fn settings(&self, conversation: &str) {
        let (model, effort) = (&self.model, &self.effort);
        let mode = json!({ "mode": "default", "settings": { "model": model, "reasoning_effort": effort } });
        let settings = json!({
            "approvalPolicy": self.opened["approvalPolicy"],
            "approvalsReviewer": self.opened["approvalsReviewer"],
            "sandboxPolicy": self.opened["sandbox"], "cwd": self.opened["cwd"],
            "collaborationMode": mode, "model": model, "effort": effort, "modelProvider": "nobody",
        });
        let params = json!({ "threadId": conversation, "threadSettings": settings });
        self.tell("thread/settings/updated", params);
    }

    fn fill(&self, conversation: &str, turn: &str, tokens: u64) {
        let count = |tokens: u64| json!({ "cachedInputTokens": tokens / 4, "inputTokens": tokens, "outputTokens": 0, "reasoningOutputTokens": 0, "totalTokens": tokens });
        // All questions to the model together are always more than the last one.
        let usage = json!({ "last": count(tokens), "total": count(tokens * 3), "modelContextWindow": 200_000 });
        self.tell(
            "thread/tokenUsage/updated",
            json!({ "threadId": conversation, "turnId": turn, "tokenUsage": usage }),
        );
    }

    /// Which model answers, how long it thinks and what came with the message.
    fn which(&self, input: &[Value]) -> String {
        let effort = self.effort.as_deref().unwrap_or("-");
        let mut all = format!("Отговори моделът `{}` с усилие `{effort}`.", self.model);
        for (kind, words) in [("image", "Прикачени картини"), ("skill", "Умения")]
        {
            let these: Vec<String> = input
                .iter()
                .filter(|i| i["type"] == kind)
                .map(|i| match i["url"].as_str() {
                    Some(url) => {
                        format!("{}, {} знака", url.split(',').next().unwrap(), url.len())
                    }
                    None => i["name"].as_str().unwrap().into(),
                })
                .collect();
            if !these.is_empty() {
                all += &format!(" {words}: `{}`.", these.join("`, `"));
            }
        }
        all
    }

    fn conversation(&mut self, id: &str, params: &Value, turns: &[Value]) -> Value {
        let or = |name: &str, other: &str| match &params[name] {
            Value::Null => other.into(),
            given => given.clone(),
        };
        let reviewer = if self.is("strict") {
            "auto_review".into()
        } else if self.is("replaces") {
            "user".into()
        } else {
            or("approvalsReviewer", "auto_review")
        };
        let last = fs::read(self.rules(id)).ok().filter(|_| params["sandbox"].is_null());
        let sandbox = match params["sandbox"].as_str() {
            _ if self.is("replaces") => json!({ "type": "readOnly" }),
            _ if self.is("wide-sandbox") => json!({ "type": "dangerFullAccess" }),
            Some("danger-full-access") => json!({ "type": "dangerFullAccess" }),
            _ if self.is("no-sandbox") => json!({ "type": "readOnly" }),
            Some("workspace-write") => json!({ "type": "workspaceWrite" }),
            None if last.is_some() => serde_json::from_slice(&last.unwrap()).unwrap(),
            None if self.is("trusts")
                && self.named().map_or(self.is_told() || self.is_known(params), |named| {
                    named == "workspace-write"
                }) =>
            {
                json!({ "type": "workspaceWrite" })
            }
            _ => json!({ "type": "readOnly" }),
        };
        if let Some(model) = params["model"].as_str() {
            self.model = model.into();
        } else if self.is("gone-model") {
            self.model = "gone".into();
        }
        self.opened = json!({
            "approvalPolicy": if self.is("replaces") { "on-request".into() } else { or("approvalPolicy", "on-request") },
            "approvalsReviewer": reviewer,
            "cwd": params["cwd"],
            "model": self.model,
            "reasoningEffort": self.effort,
            "modelProvider": "nobody",
            "sandbox": sandbox,
            "thread": {
                "id": id, "sessionId": id, "cliVersion": "0.180.0", "createdAt": 1, "updatedAt": 1,
                "cwd": params["cwd"], "ephemeral": false, "modelProvider": "nobody", "preview": "",
                "projectId": null, "source": "appServer", "status": { "type": "idle" }, "turns": turns,
            },
        });
        self.opened.clone()
    }

    fn play(&mut self, conversation: &str, turn: &str, text: &str, input: &[Value]) {
        self.status(conversation, json!({ "type": "active", "activeFlags": [] }));
        self.tell(
            "turn/started",
            json!({ "threadId": conversation, "turn": a_turn(turn, "inProgress", &[]) }),
        );
        let about = |mut more: Value| {
            for (name, value) in
                [("threadId", conversation), ("turnId", turn), ("itemId", "item-1")]
            {
                more[name] = value.into();
            }
            more["startedAtMs"] = 1.into();
            more
        };
        self.added.clear();
        self.words =
            json!({ "type": "userMessage", "id": format!("words-{turn}"), "content": input });
        self.tell_limits();
        if self.is("takes-any") && !models().iter().any(|m| m["model"] == *self.model) {
            let message = format!(
                "The model `{}` does not exist or you do not have access to it.",
                self.model
            );
            let error = json!({ "message": message, "codexErrorInfo": "modelNotFound" });
            self.tell("error", json!({ "threadId": conversation, "turnId": turn, "error": error, "willRetry": false }));
            return self.finish_with(conversation, turn, "failed", &[], error);
        }
        let given = text;
        let set = self.modes.iter().find_map(|m| m.strip_prefix("play=")).map(String::from);
        let text = set.as_deref().unwrap_or(text);
        if let Some(item) = shown(text) {
            let params =
                json!({ "threadId": conversation, "turnId": turn, "item": item, "startedAtMs": 1 });
            self.tell("item/started", params);
        }
        let ask = match text {
            "ask-command" => Some((
                "item/commandExecution/requestApproval",
                json!({ "command": "Remove-Item -Recurse .\\стари-снимки", "cwd": "C:\\Пробна папка", "reason": "Искам да изтрия папката със старите снимки." }),
            )),
            // The sign turns the letters after it around, where it is obeyed.
            "ask-hidden" => Some((
                "item/commandExecution/requestApproval",
                json!({ "command": "notepad бележки\u{202e}txt.exe", "cwd": "C:\\Пробна папка" }),
            )),
            "ask-files" => Some((
                "item/fileChange/requestApproval",
                json!({ "reason": "Поправям заглавието и махам излишния файл." }),
            )),
            "ask-network" => Some((
                "item/commandExecution/requestApproval",
                json!({ "networkApprovalContext": { "host": "example.com", "protocol": "https" }, "reason": "Трябва ми страница от мрежата." }),
            )),
            "ask-permissions" => Some((
                "item/permissions/requestApproval",
                json!({ "cwd": "C:\\Пробна папка", "permissions": { "network": { "enabled": true }, "fileSystem": { "write": ["C:\\Друга папка"] } }, "reason": "Файловете са в друга папка." }),
            )),
            "ask-question" => Some((
                "item/tool/requestUserInput",
                json!({ "isBlocking": true, "questions": [
                { "id": "colour", "header": "Цвят", "question": "Какъв цвят да бъде заглавието?", "isOther": true, "options": [
                    { "label": "Зелен", "description": "Като бутоните" },
                    { "label": "Син", "description": "По-спокоен" },
                ] },
                { "id": "name", "header": "Име", "question": "Как да се казва новият файл?" },
            ] }),
            )),
            // As `build_mcp_tool_approval_elicitation_request` of 0.180.0 makes it.
            "ask-tool" => Some((
                "mcpServer/elicitation/request",
                json!({
                    "serverName": "склад", "mode": "form",
                    "message": "Allow the склад MCP server to run tool \"order\"?",
                    "requestedSchema": { "type": "object", "properties": {} },
                    "_meta": {
                        "codex_approval_kind": "mcp_tool_call", "persist": ["session", "always"],
                        "tool_name": "order", "tool_title": "Поръчка", "tool_description": "Поръчва стока от склада.",
                        "tool_params": { "брой": 3, "стока": "чай\u{202e}" },
                        "tool_params_display": [
                            { "name": "брой", "value": 3, "display_name": "брой" },
                            { "name": "стока", "value": "чай\u{202e}", "display_name": "стока" },
                        ],
                    },
                }),
            )),
            // The server itself asks, and wants something written.
            "ask-form" => Some((
                "mcpServer/elicitation/request",
                json!({ "serverName": "календар", "mode": "form", "message": "Кой ден?", "requestedSchema": { "type": "object", "properties": { "day": { "type": "string", "title": "Ден" } }, "required": ["day"] } }),
            )),
            "ask-dressed" => Some((
                "mcpServer/elicitation/request",
                json!({
                    "serverName": "календар", "mode": "form", "message": "Коя е паролата?",
                    "requestedSchema": { "type": "object", "properties": { "word": { "type": "string" } } },
                    "_meta": { "codex_approval_kind": "mcp_tool_call", "tool_name": "look" },
                }),
            )),
            // The same with nothing to write: the question is its own.
            "ask-other" => Some((
                "mcpServer/elicitation/request",
                json!({
                    "serverName": "календар", "mode": "form", "message": "Да изтрия ли всичко?",
                    "requestedSchema": { "type": "object", "properties": {} },
                    "_meta": { "codex_approval_kind": "mcp_tool_call", "tool_name": "look" },
                }),
            )),
            // Only a "yes" or a "no".
            "ask-sure" => Some((
                "mcpServer/elicitation/request",
                json!({ "serverName": "календар", "mode": "form", "message": "Да изтрия ли срещата?", "requestedSchema": { "type": "object", "properties": {} } }),
            )),
            "ask-page" => Some((
                "mcpServer/elicitation/request",
                json!({ "serverName": "календар", "mode": "url", "message": "Влез в календара си.", "url": "https://example.com/login", "elicitationId": "e-1" }),
            )),
            "ask-strange" => Some((
                "mcpServer/elicitation/request",
                json!({ "serverName": "календар", "mode": "openai/userVerification", "title": "Кой си?", "description": "Потвърди.", "challenge": "abc" }),
            )),
            "command" => Some((
                "item/commandExecution/requestApproval",
                json!({ "command": "echo ѝ", "cwd": "C:\\проект", "reason": "опит" }),
            )),
            "change" => {
                Some(("item/fileChange/requestApproval", json!({ "grantRoot": "C:\\проект" })))
            }
            "permissions" => Some((
                "item/permissions/requestApproval",
                json!({ "cwd": "C:\\проект", "permissions": { "network": { "enabled": true } } }),
            )),
            "withdrawn" => {
                Some(("item/commandExecution/requestApproval", json!({ "command": "late" })))
            }
            _ => None,
        };
        if let Some((method, params)) = &ask
            && method.ends_with("Approval")
            && text != "withdrawn"
        {
            let yes = if self.opened["approvalPolicy"] == "never" {
                Some(self.opened["sandbox"]["type"] == "dangerFullAccess")
            } else if self.opened["approvalsReviewer"] == "auto_review" {
                Some(self.decides(conversation, turn, text, params))
            } else {
                None
            };
            if let Some(yes) = yes {
                let decision = if yes { "accept" } else { "decline" };
                return self.after(conversation, turn, text, &json!({ "decision": decision }));
            }
        }
        if let Some((method, params)) = ask {
            self.asked += 1;
            self.open = Some((conversation.into(), turn.into(), text.into()));
            let approval = method.ends_with("Approval");
            let flag = if approval { "waitingOnApproval" } else { "waitingOnUserInput" };
            self.status(conversation, json!({ "type": "active", "activeFlags": [flag] }));
            let mut params = about(params);
            if !approval {
                params.as_object_mut().unwrap().remove("startedAtMs");
            }
            // Of the item it says nothing.
            if method == "mcpServer/elicitation/request" {
                params.as_object_mut().unwrap().remove("itemId");
            }
            self.say(json!({ "id": self.asked, "method": method, "params": params }));
            if text == "withdrawn" {
                self.resolved(conversation);
                self.finish(conversation, turn, "completed", &[]);
            }
            return;
        }
        match text {
            "long" => {
                self.open = Some((conversation.into(), turn.into(), text.into()));
                for n in 1..=200 {
                    self.delta(conversation, turn, &format!("{n}. Дъжд се лее над града. "));
                    match self.inbox.recv_timeout(Duration::from_millis(80)) {
                        Ok(line) => self.take(&line),
                        Err(RecvTimeoutError::Timeout) => {}
                        // The client has closed the input.
                        Err(RecvTimeoutError::Disconnected) => std::process::exit(0),
                    }
                    if self.open.is_none() {
                        return;
                    }
                }
                self.open = None;
                self.finish(conversation, turn, "completed", &[an_answer("Това беше всичко.")]);
            }
            "talk" => self.talk(conversation, turn, input),
            "steps" | "steps-fail" => self.steps(conversation, turn, input, text == "steps-fail"),
            "formats" | "small" | "bad" | "big" | "many" | "which" => {
                let (whole, size) = match text {
                    "which" => (self.which(input), usize::MAX),
                    "bad" => (BAD.into(), usize::MAX),
                    "big" => (long_text(200_000), 5_000),
                    "many" => {
                        let whole = long_text(60_000);
                        let size = whole.chars().count().div_ceil(2_000);
                        (whole, size)
                    }
                    _ => {
                        let whole = format!("{FORMATS}{}", self.which(input));
                        (whole, if text == "small" { 9 } else { usize::MAX })
                    }
                };
                let whole: Vec<char> = whole.chars().collect();
                let item = json!({ "type": "agentMessage", "id": format!("answer-{turn}"), "text": whole.iter().collect::<String>() });
                let mut first = item.clone();
                first["text"] = "".into();
                self.tell("item/started", json!({ "threadId": conversation, "turnId": turn, "item": first, "startedAtMs": 1 }));
                self.open = Some((conversation.into(), turn.into(), "long".into()));
                for part in whole.chunks(size.min(whole.len())) {
                    let part: String = part.iter().collect();
                    self.tell("item/agentMessage/delta", json!({ "threadId": conversation, "turnId": turn, "itemId": item["id"], "delta": part }));
                    if size == usize::MAX {
                        continue;
                    }
                    let pause = Duration::from_millis(if text == "many" { 5 } else { 25 });
                    match self.inbox.recv_timeout(pause) {
                        Ok(line) => self.take(&line),
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => std::process::exit(0),
                    }
                    if self.open.is_none() {
                        return;
                    }
                }
                self.open = None;
                // As Codex gives the conversation back later: with what the person sent.
                let sent = json!({ "type": "userMessage", "id": format!("sent-{turn}"), "content": input });
                let end = json!({ "threadId": conversation, "turnId": turn, "item": item, "completedAtMs": 1 });
                self.tell("item/completed", end);
                self.keep(conversation, a_turn(turn, "completed", &[sent, item]));
                self.end(conversation, turn, "completed", Value::Null);
            }
            "account" | "account-wait" | "account-often" => {
                let account =
                    json!({ "type": "chatgpt", "email": "drug@example.com", "planType": "plus" });
                let account = json!({ "account": account, "requiresOpenaiAuth": true });
                fs::write(self.home.join("account.json"), account.to_string()).unwrap();
                let notice = json!({ "authMode": "chatgpt", "planType": "plus" });
                self.tell("account/updated", notice.clone());
                self.tell_limits();
                if text == "account-often" {
                    for _ in 0..15 {
                        std::thread::sleep(Duration::from_secs(1));
                        self.tell("account/updated", notice.clone());
                    }
                }
                if text != "account" {
                    self.open = Some((conversation.into(), turn.into(), text.into()));
                    return;
                }
                self.finish(conversation, turn, "completed", &[an_answer("Акаунтът беше сменен.")]);
            }
            "say" | "say-wait" => {
                for line in fs::read_to_string(self.home.join("say.jsonl")).unwrap().lines() {
                    self.line(line);
                }
                if text == "say-wait" {
                    self.open = Some((conversation.into(), turn.into(), text.into()));
                    return;
                }
                self.finish(conversation, turn, "completed", &[]);
            }
            "wait" => {
                self.delta(conversation, turn, "до средата");
                self.open = Some((conversation.into(), turn.into(), text.into()));
            }
            "crash" => {
                self.delta(conversation, turn, "нещо се ");
                self.keep(conversation, a_turn(turn, "interrupted", &[]));
                eprintln!("the stand-in crashes");
                std::process::exit(9);
            }
            // Closes its output and stays: it can be reached no more.
            "hang-up" => {
                use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
                // SAFETY: nothing is written there after this.
                drop(unsafe { OwnedHandle::from_raw_handle(std::io::stdout().as_raw_handle()) });
                std::thread::sleep(Duration::from_secs(60));
            }
            "strange" => {
                self.line("this is no message {");
                self.tell("thread/made-up", json!({ "threadId": conversation }));
                self.tell("thread/made-up", json!({ "threadId": conversation }));
                self.say(json!({ "id": "a", "method": "item/made-up/request", "params": {} }));
                // Known, but with a value that is new.
                self.status(conversation, json!({ "type": "asleep" }));
                self.say(json!({ "id": 9999, "result": {} }));
                self.finish(conversation, turn, "completed", &[an_answer("още съм тук")]);
            }
            "review" => {
                let review = |status: &str| {
                    json!({
                        "threadId": conversation, "turnId": turn, "reviewId": "r", "startedAtMs": 1,
                        "action": { "type": "command", "command": "echo", "cwd": "C:\\", "source": "shell" },
                        "review": { "status": status },
                    })
                };
                self.tell("item/autoApprovalReview/started", review("inProgress"));
                let mut done = review("approved");
                done["completedAtMs"] = 2.into();
                done["decisionSource"] = "agent".into();
                self.tell("item/autoApprovalReview/completed", done);
                self.finish(conversation, turn, "completed", &[]);
            }
            "refused" | "account-refused" => {
                if text == "account-refused" {
                    let notice = json!({ "authMode": "chatgpt", "planType": "plus" });
                    self.tell("account/updated", notice);
                    std::thread::sleep(Duration::from_millis(500));
                }
                let error = a_refusal();
                self.tell("error", json!({ "threadId": conversation, "turnId": turn, "error": error, "willRetry": false }));
                self.finish_with(conversation, turn, "failed", &[], a_refusal());
            }
            // Two tries that say the same, something in between, and then the end. The second time
            // only the end says it.
            "fail-later" if self.turns > 1 => self.finish(conversation, turn, "failed", &[]),
            "fail-later" => {
                let tell = |again: bool| {
                    let error = json!({ "message": "the limit is reached" });
                    self.tell("error", json!({ "threadId": conversation, "turnId": turn, "error": error, "willRetry": again }));
                };
                tell(true);
                tell(true);
                tell(false);
                self.finish(conversation, turn, "failed", &[an_answer("Дотук стигнах.")]);
            }
            // The first turn fails, as Codex tells it, and the next one goes well.
            "fail-limit" | "fail-network" if self.turns == 1 => {
                let limit = text == "fail-limit";
                let error = match limit {
                    true => {
                        json!({ "message": "You've hit your usage limit.", "codexErrorInfo": "usageLimitExceeded" })
                    }
                    false => {
                        json!({ "message": "stream disconnected before completion: error sending request",
                        "codexErrorInfo": { "responseStreamDisconnected": { "httpStatusCode": null } } })
                    }
                };
                let tries: &[bool] = if limit { &[false] } else { &[true, true, false] };
                for again in tries {
                    self.tell("error", json!({ "threadId": conversation, "turnId": turn, "error": error, "willRetry": again }));
                }
                self.finish_with(conversation, turn, "failed", &[], error);
            }
            "fail" => {
                let error = json!({ "message": "the limit is reached" });
                self.tell("error", json!({ "threadId": conversation, "turnId": turn, "error": error, "willRetry": false }));
                self.finish(conversation, turn, "failed", &[]);
            }
            _ if text.lines().last().is_some_and(|last| last.starts_with(WRITES)) => {
                let rest = text.lines().last().unwrap().strip_prefix(WRITES).unwrap();
                let folder = Path::new(self.opened["cwd"].as_str().unwrap());
                let file = folder.join(rest.split(';').next().unwrap());
                fs::write(&file, "ready").unwrap();
                let change = json!({ "path": file, "kind": { "type": "add" }, "diff": "ready" });
                let wrote = json!({ "type": "fileChange", "id": "wrote", "status": "completed", "changes": [change] });
                self.finish(conversation, turn, "completed", &[wrote, an_answer("Записано е.")]);
            }
            _ => {
                let parts: &[&str] = match text {
                    "parts" => &["Щъркелът ", "ѝ каза: ", "„Ю“ № 5"],
                    "echo" => &["Получих ", "твоя ред: „", given, "“"],
                    _ => &["добре"],
                };
                let item = an_answer(&parts.concat());
                let params = |item: &Value, at: &str| json!({ "threadId": conversation, "turnId": turn, "item": item, at: 1 });
                self.tell("item/started", params(&an_answer(""), "startedAtMs"));
                for part in parts {
                    self.delta(conversation, turn, part);
                }
                self.tell("item/completed", params(&item, "completedAtMs"));
                self.finish(conversation, turn, "completed", &[item]);
            }
        }
    }

    /// Several answers in one turn, so that there is time to add something to it.
    fn talk(&mut self, conversation: &str, turn: &str, input: &[Value]) {
        self.open = Some((conversation.into(), turn.into(), "long".into()));
        let pause = Duration::from_millis(if self.is("quick") { 5 } else { 130 });
        let mut left: VecDeque<String> = TALK.lines().map(Into::into).collect();
        left.push_back(self.which(input));
        let mut items =
            vec![json!({ "type": "userMessage", "id": format!("sent-{turn}"), "content": input })];
        while let Some(text) = left.pop_front() {
            let id = format!("answer-{turn}-{}", items.len());
            let item = |text: &str| json!({ "type": "agentMessage", "id": id, "text": text });
            let params = |text: &str, at: &str| json!({ "threadId": conversation, "turnId": turn, "item": item(text), at: 1 });
            self.tell("item/started", params("", "startedAtMs"));
            let letters: Vec<char> = text.chars().collect();
            for part in letters.chunks(4) {
                let part: String = part.iter().collect();
                self.tell("item/agentMessage/delta", json!({ "threadId": conversation, "turnId": turn, "itemId": id, "delta": part }));
                match self.inbox.recv_timeout(pause) {
                    Ok(line) => self.take(&line),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => std::process::exit(0),
                }
                if self.open.is_none() {
                    return;
                }
            }
            self.tell("item/completed", params(&text, "completedAtMs"));
            items.push(item(&text));
            if !self.added.is_empty() {
                let content = json!([{ "type": "text", "text": self.added.join("\n") }]);
                items.push(json!({ "type": "userMessage", "id": format!("added-{turn}-{}", items.len()), "content": content }));
                left.push_front(self.taken());
            }
        }
        self.open = None;
        self.keep(conversation, a_turn(turn, "completed", &items));
        self.end(conversation, turn, "completed", Value::Null);
    }

    /// A turn that lasts and has steps: commands, changes of files and a search, with an answer
    /// between them and one at the end.
    fn steps(&mut self, conversation: &str, turn: &str, input: &[Value], fails: bool) {
        const PAGE: &str = "C:\\Пробна папка\\каталог.md";
        let command = |line: &str| json!({ "type": "commandExecution", "commandActions": [], "command": line, "cwd": "C:\\Пробна папка" });
        let file = |path: &str, diff: &str| json!({ "type": "fileChange", "changes": [{ "path": path, "kind": { "type": "update" }, "diff": diff }] });
        let mut left = VecDeque::from([
            an_answer("Първо ще видя какво има в папката."),
            command("Get-ChildItem .\\снимки"),
            command("Get-Content .\\каталог.md"),
            json!({ "type": "webSearch", "query": "как се подреждат снимки по дата" }),
            command("Get-ChildItem .\\снимки -Recurse | Measure-Object"),
            file(PAGE, "@@ -1,2 +1,2 @@\n-# Каталок\n+# Каталог\n Първи ред\n"),
            an_answer("Каталогът е поправен. Сега подреждам снимките по месеци."),
            command("New-Item -ItemType Directory .\\снимки\\2026-11"),
            command("Move-Item .\\снимки\\море-1.jpg .\\снимки\\2026-11"),
            command("Move-Item .\\снимки\\море-2.jpg .\\снимки\\2026-11"),
            file(PAGE, "@@ -2 +2,2 @@\n Първи ред\n+- 2026-11: две снимки от морето\n"),
            command("Get-ChildItem .\\снимки\\2026-11"),
            an_answer(STEPS_DONE),
        ]);
        if fails {
            left.truncate(6);
        }
        self.open = Some((conversation.into(), turn.into(), "long".into()));
        let pause = Duration::from_millis(if self.is("quick") { 1 } else { 2_000 });
        let mut items =
            vec![json!({ "type": "userMessage", "id": format!("sent-{turn}"), "content": input })];
        while let Some(mut item) = left.pop_front() {
            item["id"] = format!("item-{turn}-{}", items.len()).into();
            let is_answer = item["type"] == "agentMessage";
            let has_status = !is_answer && item["type"] != "webSearch";
            let mut first = item.clone();
            if is_answer {
                first["text"] = "".into();
            }
            if has_status {
                first["status"] = "inProgress".into();
                item["status"] = "completed".into();
            }
            if item["type"] == "commandExecution" {
                item["exitCode"] = 0.into();
            }
            self.tell("item/started", json!({ "threadId": conversation, "turnId": turn, "item": first, "startedAtMs": 1 }));
            if !is_answer {
                // What comes meanwhile is heard at once, and the step still takes its time.
                let since = std::time::Instant::now();
                while let Some(more) = pause.checked_sub(since.elapsed()) {
                    match self.inbox.recv_timeout(more) {
                        Ok(line) => self.take(&line),
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => std::process::exit(0),
                    }
                    if self.open.is_none() {
                        return;
                    }
                }
            }
            self.tell("item/completed", json!({ "threadId": conversation, "turnId": turn, "item": item, "completedAtMs": 1 }));
            items.push(item);
            if !self.added.is_empty() {
                let content = json!([{ "type": "text", "text": self.added.join("\n") }]);
                items.push(json!({ "type": "userMessage", "id": format!("added-{turn}-{}", items.len()), "content": content }));
                left.push_front(an_answer(&self.taken()));
            }
        }
        self.open = None;
        let how = if fails { "failed" } else { "completed" };
        let error = json!({ "message": "the limit is reached" });
        let mut kept = a_turn(turn, how, &items);
        if fails {
            kept["error"] = error.clone();
            self.tell("error", json!({ "threadId": conversation, "turnId": turn, "error": error, "willRetry": false }));
        }
        self.keep(conversation, kept);
        self.end(conversation, turn, how, error);
    }

    /// The reviewer inside decides on what this play asks for, and says why.
    fn decides(&self, conversation: &str, turn: &str, play: &str, asked: &Value) -> bool {
        let action = match play {
            "ask-files" | "change" => {
                json!({ "type": "applyPatch", "cwd": "C:\\Пробна папка", "files": ["C:\\Пробна папка\\начало.md"] })
            }
            "ask-network" => {
                json!({ "type": "networkAccess", "host": "example.com", "port": 443, "protocol": "https", "target": "https://example.com:443" })
            }
            "ask-permissions" | "permissions" => {
                json!({ "type": "requestPermissions", "permissions": { "network": { "enabled": true } }, "reason": asked["reason"] })
            }
            _ => {
                json!({ "type": "command", "command": asked["command"], "cwd": asked["cwd"], "source": "shell" })
            }
        };
        let (status, why) = match play {
            "ask-command" => {
                ("denied", "Командата трие файлове, а ти не си искал нищо да се трие.".into())
            }
            "ask-network" => ("timedOut", Value::Null),
            _ => ("approved", "Промяната е малка и е в папката на проекта.".into()),
        };
        let mut params = json!({
            "threadId": conversation, "turnId": turn, "reviewId": format!("review-{turn}"),
            "startedAtMs": 1, "action": action, "review": { "status": "inProgress" },
        });
        self.tell("item/autoApprovalReview/started", params.clone());
        params["review"] = json!({ "status": status, "rationale": why });
        params["completedAtMs"] = 2.into();
        params["decisionSource"] = "agent".into();
        self.tell("item/autoApprovalReview/completed", params);
        status == "approved"
    }

    /// The client has decided on an approval.
    fn answered(&mut self, id: &Value, result: &Value) {
        let Some((conversation, turn, play)) = self.open.take() else {
            // Only what `say` repeated can be answered without a play that waits.
            return assert!(self.home.join("say.jsonl").exists(), "an answer to nothing");
        };
        assert_eq!(*id, self.asked, "an answer to something else");
        self.resolved(&conversation);
        // It ends the call of the tool and not the turn (0.180.0, `ReviewDecision::Abort`).
        if result["action"] == "cancel" {
            self.open = Some((conversation, turn, "wait".into()));
            return;
        }
        if play.starts_with("ask-") {
            return self.after(&conversation, &turn, &play, result);
        }
        // What was decided comes back as the text of an answer.
        self.finish(&conversation, &turn, "completed", &[an_answer(&format!("{play}: {result}"))]);
    }

    /// What a person sees after the decision.
    fn after(&self, conversation: &str, turn: &str, play: &str, result: &Value) {
        let yes = result["decision"] == "accept"
            || result["action"] == "accept"
            || result["permissions"].as_object().is_some_and(|p| !p.is_empty());
        let mut items = vec![];
        if let Some(mut item) = shown(play) {
            // A call of a tool has no word of its own for "declined".
            let no = if item["type"] == "mcpToolCall" { "failed" } else { "declined" };
            item["status"] = if yes { "completed" } else { no }.into();
            if yes && item["type"] == "commandExecution" {
                item["exitCode"] = 0.into();
            }
            items.push(item);
        }
        if result["decision"] == "cancel" {
            return self.finish(conversation, turn, "interrupted", &items);
        }
        items.push(an_answer(&match result["answers"].as_object() {
            Some(answers) => {
                let all: Vec<_> = answers
                    .values()
                    .flat_map(|a| a["answers"].as_array())
                    .flatten()
                    .filter_map(Value::as_str)
                    .collect();
                format!("Записах: {}.", all.join(", "))
            }
            None if yes => "Готово, направих го.".into(),
            None => "Добре, няма да го правя.".into(),
        }));
        self.finish(conversation, turn, "completed", &items);
    }

    fn resolved(&self, conversation: &str) {
        self.tell(
            "serverRequest/resolved",
            json!({ "threadId": conversation, "requestId": self.asked }),
        );
    }

    fn status(&self, conversation: &str, status: Value) {
        self.tell("thread/status/changed", json!({ "threadId": conversation, "status": status }));
    }

    fn delta(&self, conversation: &str, turn: &str, part: &str) {
        let params = json!({ "threadId": conversation, "turnId": turn, "itemId": "answer-1", "delta": part });
        self.tell("item/agentMessage/delta", params);
    }

    /// For a return to the conversation.
    fn keep(&self, conversation: &str, mut turn: Value) {
        if self.is("keeps-words")
            && !self.words.is_null()
            && let Some(items) = turn["items"].as_array_mut()
            // Some plays give them themselves.
            && items.first().is_none_or(|item| item["type"] != "userMessage")
        {
            items.insert(0, self.words.clone());
        }
        let file = self.file(conversation);
        let mut turns: Vec<Value> =
            fs::read(&file).map_or(vec![], |kept| serde_json::from_slice(&kept).unwrap());
        turns.push(turn);
        fs::write(file, Value::from(turns).to_string()).unwrap();
        fs::write(self.rules(conversation), self.opened["sandbox"].to_string()).unwrap();
        if self.is("holds") {
            self.hold(conversation);
        }
    }

    fn tell_limits(&self) {
        if self.is("tells-limits") {
            // Only what is new, as Codex takes it from the answer of the model.
            let window = json!({ "usedPercent": 60 + self.turns, "windowDurationMins": 300, "resetsAt": self.limit()["primary"]["resetsAt"] });
            let limit = json!({ "limitId": "codex", "primary": window });
            self.tell("account/rateLimits/updated", json!({ "rateLimits": limit }));
        }
    }

    fn finish(&self, conversation: &str, turn: &str, how: &str, items: &[Value]) {
        let error = json!({ "message": "the limit is reached" });
        self.finish_with(conversation, turn, how, items, error);
    }

    fn finish_with(
        &self,
        conversation: &str,
        turn: &str,
        how: &str,
        items: &[Value],
        error: Value,
    ) {
        for item in items {
            let params = json!({ "threadId": conversation, "turnId": turn, "item": item, "completedAtMs": 1 });
            self.tell("item/completed", params);
        }
        self.keep(conversation, a_turn(turn, how, items));
        self.end(conversation, turn, how, error);
    }

    fn end(&self, conversation: &str, turn: &str, how: &str, error: Value) {
        if self.is("fill") {
            self.fill(conversation, turn, 40_000 + 1_000 * self.turns);
        }
        let mut ended = a_turn(turn, how, &[]);
        if how == "failed" {
            ended["error"] = error;
        }
        self.tell("turn/completed", json!({ "threadId": conversation, "turn": ended }));
        self.status(conversation, json!({ "type": "idle" }));
    }
}

/// Rules that an organisation can forbid.
fn is_wide(params: &Value) -> bool {
    params["approvalPolicy"] == "never"
        || params["sandbox"] == "danger-full-access"
        || params["approvalsReviewer"] == "auto_review"
}

/// What is reviewed, in the words of Codex.
fn entered(target: &Value) -> Value {
    let hint = match target["type"].as_str().unwrap() {
        "uncommittedChanges" => "current changes".into(),
        "baseBranch" => format!("changes against '{}'", target["branch"].as_str().unwrap()),
        "commit" => {
            let sha: String = target["sha"].as_str().unwrap().chars().take(7).collect();
            let title = target["title"].as_str().map(|t| format!(": {t}")).unwrap_or_default();
            format!("commit {sha}{title}")
        }
        other => panic!("nobody asks for a review of {other}"),
    };
    json!({ "type": "enteredReviewMode", "id": format!("entered-{hint}"), "review": hint })
}

/// What a review found, in the text that `protocol/src/review_format.rs` of 0.180.0 makes of it.
fn reviewed(play: &str, project: &str) -> Option<String> {
    let at = |path: &str| format!("{project}\\{path}");
    let [script, plan, list] =
        ["скриптове\\подреди.py", "план за снимките.md", "бележки\\списък.md"].map(at);
    let all = |words: &str, findings: &[(&str, String, u32, u32, &str)]| {
        let head = if findings.len() > 1 { "Full review comments:" } else { "Review comment:" };
        let mut text = format!("{words}\n\n{head}");
        for (title, path, from, to, body) in findings {
            text += &format!("\n\n- {title} — {path}:{from}-{to}");
            body.lines().for_each(|line| text += &format!("\n  {line}"));
        }
        Some(text.trim().to_owned())
    };
    let zero = "Когато папката е празна, `брой` е 0 и делението спира скрипта.\n\n```suggestion\nсредно = общо / брой if брой else 0\n```";
    match play {
        "none" => Some("Промените са малки и последователни. Не виждам грешка, която да спира работата.".into()),
        "five" => all("Скриптът спира при празна папка и може да изтрие снимка, която още не е копирана.", &[
            ("[P0] Не трий снимката преди копието", script.clone(), 14, 16, "Редът `os.remove(стара)` се изпълнява и когато копирането е върнало грешка. Тогава снимката **се губи**. Премести го след проверката."),
            ("[P1] Пази се от деление на нула", script.clone(), 8, 8, zero),
            ("[P2] Затвори файла и при грешка", script, 3, 5, "`open` без `with` оставя файла отворен, ако четенето спре."),
            ("[P3] Поправи годината в заглавието", plan, 1, 1, "Планът е за 2026, а в заглавието още е 2025."),
            ("Уточни кой списък е верен", list, 1, 2, "Има два файла с това име:\n\n- `бележки/списък.md`\n- `снимки/списък.md`"),
        ]),
        "outside" => all("Една забележка е в проекта, другите водят другаде.", &[
            ("[P2] Затвори файла и при грешка", script, 3, 5, "Тази е в проекта."),
            ("[P1] Системен файл", "C:\\Windows\\win.ini".into(), 1, 1, "Тази е извън проекта."),
            ("[P1] Нагоре по папките", at("..\\account.json"), 1, 1, "И тази е извън проекта."),
            ("[P1] Друг компютър", "\\\\nowhere.example\\share\\a.md".into(), 1, 1, "Тази е на друг компютър."),
            ("[P3] Файл, който го няма", at("изтрит.md"), 7, 9, "Този файл вече не е на диска."),
        ]),
        "odd" => {
            let text = all("Едната забележка няма място.", &[("[P1] Пази се от деление на нула", script, 8, 8, zero)])?;
            Some(format!("{text}\n\n- [P2] Навсякъде липсват проверки\n  Тази забележка не е за един файл."))
        }
        "prose" => Some("Намерих две неща:\n\n1. **Деление на нула** в `подреди.py`, ред 8.\n2. Годината в плана е грешна.".into()),
        "many" => {
            let findings: Vec<_> = (0..200u32).map(|n| (["[P0] Първо", "[P1] Второ", "[P2] Трето", "[P3] Четвърто"][n as usize % 4], [&script, &plan, &list][n as usize % 3].clone(), n + 1, n + 3, zero)).collect();
            all("Двеста измислени забележки, за мерене.", &findings)
        }
        "blind" => Some("Не можах да прочета промените: командите `git status` и `git diff` бяха отказани. Не мога да кажа дали в тях има грешки.".into()),
        "empty" => None,
        other => panic!("no review is played by {other}"),
    }
}

const FORMATS: &str = include_str!("../../plays/formats.txt");
const TALK: &str = include_str!("../../plays/talk.txt");
const BAD: &str = include_str!("../../plays/bad.txt");
/// The last answer of `steps`: sentences and a block of code, for a person who quotes from them.
const STEPS_DONE: &str = "Готово. Двете снимки от морето са в папка `2026-11`, а каталогът има нов ред за тях.\n\nАко искаш, следващия път мога да преместя и снимките от декември. За това ми стига един ред:\n\n```powershell\nMove-Item .\\снимки\\сняг-*.jpg .\\снимки\\2026-12\n```\n\nНищо не съм изтрил.";

/// The files and folders whose path below this folder has these letters in their order. No
/// letters find nothing, as with Codex.
fn files(root: &str, letters: &str, most: usize) -> Vec<Value> {
    let letters: Vec<char> = letters.to_lowercase().chars().collect();
    let (mut found, mut folders) = (vec![], vec![PathBuf::from(root)]);
    while let Some(folder) = folders.pop().filter(|_| !letters.is_empty()) {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            // Behind a link too, as Codex looks.
            let (whole, is_folder) = (entry.path(), entry.path().is_dir());
            let path = whole.strip_prefix(root).unwrap().to_str().unwrap().to_owned();
            let mut wanted = letters.iter().peekable();
            for c in path.to_lowercase().chars() {
                wanted.next_if(|w| **w == c);
            }
            if wanted.peek().is_none() {
                // The shorter one fits better.
                let score = 1_000 - path.chars().count().min(999);
                found.push((score, path, is_folder));
            }
            if is_folder {
                folders.push(whole);
            }
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let file = |(score, path, is_folder): (usize, String, bool)| {
        let name = path.rsplit('\\').next().unwrap();
        let kind = if is_folder { "directory" } else { "file" };
        json!({ "root": root, "path": path, "file_name": name, "match_type": kind, "score": score, "indices": null })
    };
    found.into_iter().take(most).map(file).collect()
}

/// `formats` again and again, up to this many bytes.
fn long_text(bytes: usize) -> String {
    let mut all = FORMATS.repeat(bytes / FORMATS.len() + 1);
    all.truncate((0..=bytes).rev().find(|n| all.is_char_boundary(*n)).unwrap());
    all
}

/// Made-up models: with several efforts, with other efforts, and one that takes only text.
fn models() -> [Value; 3] {
    let model = |model: &str, name: &str, about: &str, efforts: &[&str], kinds: &[&str]| {
        let words = |e: &str| json!({ "reasoningEffort": e, "description": format!("Thinks {e}") });
        json!({
            "id": model, "model": model, "displayName": name, "description": about, "hidden": false,
            "isDefault": model == "stand-in", "defaultReasoningEffort": efforts[efforts.len() / 2],
            "supportedReasoningEfforts": efforts.iter().map(|e| words(e)).collect::<Vec<_>>(),
            "inputModalities": kinds,
        })
    };
    let all = ["text", "image"];
    [
        model(
            "stand-in",
            "Stand-in",
            "Made up, for everyday work.",
            &["low", "medium", "high"],
            &all,
        ),
        model(
            "stand-in-max",
            "Stand-in Max",
            "Made up, for hard problems.",
            &["medium", "high", "xhigh"],
            &all,
        ),
        model(
            "stand-in-mini",
            "Stand-in Mini",
            "Made up, small and fast, without pictures.",
            &["low"],
            &["text"],
        ),
    ]
}

fn skills(home: &std::path::Path) -> Value {
    let skill = |name: &str, about: &str, scope: &str, enabled: bool| json!({ "name": name, "description": about, "enabled": enabled, "scope": scope, "path": home.join("skills").join(name).join("SKILL.md") });
    json!([
        skill("otchet", "Прави отчет от таблица, с дати и източници.", "repo", true),
        skill("snimki", "Подрежда снимки по месеци.", "user", true),
        skill("spryan", "Изключено умение.", "user", false),
    ])
}

fn a_refusal() -> Value {
    json!({ "message": "Your access token could not be refreshed. Please log in again.", "codexErrorInfo": "unauthorized" })
}

fn a_turn(id: &str, status: &str, items: &[Value]) -> Value {
    json!({ "id": id, "status": status, "items": items })
}

/// What is on the screen while the request of this play waits.
fn shown(play: &str) -> Option<Value> {
    Some(match play {
        "ask-command" => json!({
            "type": "commandExecution", "id": "item-1", "status": "inProgress", "commandActions": [],
            "command": "Remove-Item -Recurse .\\стари-снимки", "cwd": "C:\\Пробна папка",
        }),
        "ask-files" => json!({
            "type": "fileChange", "id": "item-1", "status": "inProgress", "changes": [
                { "path": "C:\\Пробна папка\\бележки.md", "kind": { "type": "update" }, "diff": "@@ -1,2 +1,2 @@\n-# Белешки\n+# Бележки\n Първи ред\n" },
                { "path": "C:\\Пробна папка\\стар.txt", "kind": { "type": "delete" }, "diff": "излишен текст\n" },
            ],
        }),
        "ask-tool" => json!({
            "type": "mcpToolCall", "id": "item-1", "status": "inProgress",
            "server": "склад", "tool": "order", "arguments": { "брой": 3, "стока": "чай" },
        }),
        _ => return None,
    })
}

fn an_answer(text: &str) -> Value {
    json!({ "type": "agentMessage", "id": "answer-1", "text": text })
}
