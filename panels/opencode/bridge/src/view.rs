//! What a conversation with OpenCode is to the page, beside what every conversation has: the model that
//! is paid, the cost so far, what works now, and the steps of its helpers.

use crate::allowed::Allowed;
use crate::diff;
use desk_opencode::{Count, Held, HelperState, Tool, Works, is_read_unasked};
use desk_talk::{
    Beside, Change, Earlier, Field, LastTurn, Mark, Named, Picture, Request, Rests, Server, Turn,
    Waits, holds_more, is_hidden_sign,
};
use desk_words::text;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub type Entry = desk_talk::Entry<Own>;
pub type Update = desk_talk::Update<Top, Own>;
/// One of a few fixed words, for the page and for the host.
pub type Word = &'static str;

/// Why there is no conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Problem {
    /// Another version than the one whose locks were tried.
    Version {
        found: Option<String>,
        checked: Word,
    },
    /// Settings of an organisation are on this computer.
    Managed {
        place: String,
    },
    /// OpenCode began a conversation of its own that is not seen here, and was ended.
    Strayed,
    /// The host gave no key: there is none, or it may not be used now.
    Key,
    /// OpenCode does not give this conversation back.
    Return {
        why: String,
    },
    Other {
        why: String,
    },
}

/// The model that answers, by whom, and its price.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Paid {
    pub model: String,
    /// The service, as the person knows it.
    pub service: String,
    /// It works on this computer.
    pub here: bool,
    /// Of what goes in and of what comes out, in thousandths of a dollar for a million tokens. Nothing when
    /// it is not known.
    pub price: Option<[u32; 2]>,
    /// The day on which the price was written down, as it is shown. Empty for one that the place says.
    pub priced: String,
}

/// The count of the relay. The costs are in billionths of a dollar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Spent {
    pub cost: u64,
    pub into: u64,
    pub out: u64,
    /// Questions for which the service gave no count, and the most that they can have cost.
    pub unknown: u32,
    pub unknown_at_most: u64,
}

impl Spent {
    pub(crate) fn and(self, count: &Count) -> Self {
        Self {
            cost: self.cost.saturating_add(count.cost),
            into: self.into.saturating_add(count.into),
            out: self.out.saturating_add(count.out),
            unknown: self.unknown.saturating_add(count.unknown),
            unknown_at_most: self.unknown_at_most.saturating_add(count.unknown_at_most),
        }
    }

    /// Each part only grows, and an older count can come after a newer one.
    pub(crate) fn or_more(self, other: Self) -> Self {
        Self {
            cost: self.cost.max(other.cost),
            into: self.into.max(other.into),
            out: self.out.max(other.out),
            unknown: self.unknown.max(other.unknown),
            unknown_at_most: self.unknown_at_most.max(other.unknown_at_most),
        }
    }
}

/// The opened conversation, also on the disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Open {
    pub id: String,
    pub model: String,
    pub spent: Spent,
    /// `spent` is not from the beginning of the conversation: an earlier part was not kept here.
    #[serde(default)]
    pub partly: bool,
}

/// [`Works`] for the page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Doing {
    pub asks: u32,
    pub commands: u32,
    pub helpers: u32,
}

impl From<Works> for Doing {
    fn from(works: Works) -> Self {
        Self { asks: works.asks, commands: works.commands, helpers: works.helpers }
    }
}

/// What a request for permission has beside the common card.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct About {
    /// The name of the helper that asks.
    pub helper: Option<String>,
    /// It is a step of a script, and OpenCode does not say which. A "no" ends that step and not the turn.
    pub in_script: bool,
    /// It leads out of the folder of the project. For a change there OpenCode asks twice.
    pub outside: bool,
    /// The command goes on after the turn, until it ends or is stopped.
    pub background: bool,
    /// What can be allowed until the end of the session with this request.
    pub session: Option<Allowed>,
}

/// How everything stands, in one line above the conversation.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Top {
    pub server: Server,
    pub turn: Option<Turn>,
    pub rests: Option<Rests>,
    pub earlier: Option<Earlier>,
    pub unread: Option<String>,
    pub unkept: Option<String>,
    pub missing: bool,
    pub problem: Option<Problem>,
    pub paid: Paid,
    pub conversation: Option<Open>,
    /// Works now, also after the turn has ended.
    pub works: Doing,
    /// It thinks, and says nothing yet.
    pub thinks: bool,
    /// The person has stopped all of it. The next message starts OpenCode again.
    pub sleeps: bool,
    /// That start goes on now. It can take 20 seconds.
    pub wakes: bool,
    /// By the numbers of the requests that wait.
    pub about: BTreeMap<u32, About>,
    pub last: Option<LastTurn>,
    /// Why the last turn failed: see `Told::why`.
    pub why: Option<Word>,
    /// What asks nothing until the end of the session, in the order in which it was allowed.
    pub allowed: Vec<Allowed>,
    /// OpenCode has no search in the text of files: see `desk_opencode::Event::NoSearch`.
    pub no_search: bool,
    /// What came from OpenCode and is not known here, by its name.
    pub unknown: BTreeMap<String, u32>,
}

/// A message of the person.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Letter {
    pub text: String,
    pub files: Vec<Named>,
    /// None is taken now: with one the message is refused.
    pub pictures: Vec<Picture>,
    /// Its name for [`Talks::outcome`](crate::Talks::outcome). OpenCode does not get it.
    pub mark: Option<Mark>,
}

/// The kinds that only OpenCode has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Own {
    /// What it did with a tool that is neither a command nor a change.
    Step {
        tool: String,
        about: String,
        status: String,
        /// A search in one file that is not searched here. `about` is then that file.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        shut: bool,
    },
    /// A helper of its own, with what it did and said.
    Helper {
        id: String,
        title: String,
        /// `works`, `done`, `stopped`, `failed`, or `endUnknown` after a closing.
        state: String,
        why: String,
        steps: Vec<String>,
        text: String,
    },
    /// What went on after a turn was stopped by the person.
    StoppedRest,
    /// The relay did not let something through to OpenCode. `why`: `network` with the place,
    /// `unclear` with what stood after a change of the folder,
    /// or `notUnderstood`.
    HeldBack { why: String, place: String },
}

impl From<Held> for Own {
    fn from(held: Held) -> Self {
        let (why, place) = match held {
            Held::Network(place) => ("network", place),
            Held::Unclear(written) => ("unclear", written),
            Held::NotUnderstood => ("notUnderstood", String::new()),
        };
        Self::HeldBack { why: why.into(), place }
    }
}

/// What the relay put in place of an answer is for the model. The person reads why in an entry of its own.
pub(crate) fn for_person(said: &str) -> String {
    let short = text(
        "[Спряно от програмата, преди да се изпълни.]",
        "[Held back by the app before it ran.]",
    );
    Held::WORDS.iter().fold(said.to_owned(), |said, words| said.replace(words, short))
}

impl desk_talk::Own for Own {
    fn over(&mut self) {
        match self {
            Self::Step { status, .. } if status == "inProgress" => *status = "endUnknown".into(),
            Self::Helper { state, .. } if state == "works" => *state = "endUnknown".into(),
            _ => {}
        }
    }

    fn says(&self) -> Option<String> {
        match self {
            Self::Helper { text, .. } if !text.is_empty() => Some(text.clone()),
            _ => None,
        }
    }
}

/// One line, short, with nothing in it that hides.
pub(crate) fn short(text: &str) -> String {
    const LONGEST: usize = 200;
    let seen = |c: char| match c {
        c if c.is_whitespace() => ' ',
        c if is_hidden_sign(c) => '⍰',
        c => c,
    };
    let mut short: String = text.trim().chars().take(LONGEST).map(seen).collect();
    if text.trim().chars().count() > LONGEST {
        short.push('…');
    }
    short
}

/// The state and the words for the page.
pub(crate) fn of_helper(state: HelperState) -> (Word, String) {
    match state {
        HelperState::Works => ("works", String::new()),
        HelperState::Done => ("done", String::new()),
        HelperState::Stopped => ("stopped", String::new()),
        HelperState::Failed(why) => ("failed", why),
    }
}

/// Puts what is new about a tool over what was known of it.
pub(crate) fn merge(old: &mut Tool, new: Tool) {
    let Tool { id, name, title, kind, status, input, content, places, helper } = new;
    old.id = id;
    old.name = name.or(old.name.take());
    old.title = title.or(old.title.take());
    old.kind = kind.or(old.kind.take());
    old.status = status.or(old.status.take());
    // At first it comes empty, while the model still writes it.
    old.input = input.filter(|i| i.as_object().is_none_or(|i| !i.is_empty())).or(old.input.take());
    if !content.is_empty() {
        old.content = content;
    }
    if !places.is_empty() {
        old.places = places;
    }
    old.helper = helper.or(old.helper.take());
}

/// The older names are those of files of an earlier version.
pub(crate) fn name_of(tool: &Tool) -> String {
    let name = tool.name.as_deref().unwrap_or_default().to_lowercase();
    match &*name {
        "bash" => "shell".into(),
        "task" => "subagent".into(),
        "apply_patch" => "patch".into(),
        "" => tool.kind.as_deref().unwrap_or("other").into(),
        _ => name,
    }
}

pub(crate) fn is_script(tool: &Tool) -> bool {
    name_of(tool) == "execute"
}

fn input<'a>(tool: &'a Tool, names: &[&str]) -> Option<&'a str> {
    let input = tool.input.as_ref()?;
    names.iter().find_map(|name| input[*name].as_str()).filter(|text| !text.trim().is_empty())
}

pub(crate) fn command(tool: &Tool) -> Option<&str> {
    (name_of(tool) == "shell").then(|| input(tool, &["command", "cmd"])).flatten()
}

/// Where a command runs, when it is said.
pub(crate) fn folder_of(tool: &Tool) -> Option<String> {
    let place = tool.places.first().cloned();
    place.or_else(|| input(tool, &["workdir", "cwd"]).map(Into::into))
}

fn changes(tool: &Tool) -> Vec<Change> {
    let patch = input(tool, &["patchText"]).unwrap_or_default();
    // An emptied file and one that goes look the same in what the protocol gives.
    let goes = |path: &str| {
        let path = path.replace('\\', "/").to_lowercase();
        let named = patch.lines().filter_map(|line| line.strip_prefix("*** Delete File: "));
        named
            .map(|one| one.trim().replace('\\', "/").to_lowercase())
            .any(|one| path.ends_with(&one))
    };
    let of = |one: &Value| {
        let (path, new) = (one["path"].as_str()?, one["newText"].as_str()?);
        let old = one["oldText"].as_str();
        let how = match old {
            None => "add",
            Some(_) if new.is_empty() && goes(path) => "delete",
            Some(_) => "update",
        };
        let diff = diff::lines(old.unwrap_or_default(), new);
        Some(Change { path: path.into(), how: how.into(), to: None, diff })
    };
    let given: Vec<_> =
        tool.content.iter().filter(|c| c["type"] == "diff").filter_map(of).collect();
    if !given.is_empty() {
        return given;
    }
    // Without a picture of the file before, only what the model wrote is known.
    let Some(path) = input(tool, &["path", "filePath"]) else { return vec![] };
    let text = |name: &str| tool.input.as_ref().and_then(|input| input[name].as_str());
    let (how, diff) = match &*name_of(tool) {
        "write" => match text("content") {
            Some(content) => ("whole", diff::lines("", content)),
            None => return vec![],
        },
        "edit" => match (text("oldString"), text("newString")) {
            (Some(old), Some(new)) => ("update", diff::lines(old, new)),
            _ => return vec![],
        },
        _ => return vec![],
    };
    vec![Change { path: path.into(), how: how.into(), to: None, diff }]
}

/// What a tool was asked for, in one short line.
fn about(tool: &Tool) -> String {
    const TELLS: [&str; 9] =
        ["pattern", "path", "filePath", "url", "query", "description", "name", "prompt", "code"];
    let said = input(tool, &TELLS).map(short);
    let other = tool.title.as_deref().filter(|title| Some(*title) != tool.name.as_deref());
    said.or_else(|| other.map(short)).unwrap_or_default()
}

/// In the words of the common page. `declined`: the person said no.
pub(crate) fn status(tool: &Tool, declined: bool) -> Word {
    match tool.status.as_deref() {
        Some("completed") => "completed",
        Some("failed") if declined => "declined",
        Some("failed") => "failed",
        Some("endUnknown") => "endUnknown",
        _ => "inProgress",
    }
}

/// Whether our search refuses this one file by its name: `may_be_seen` in `desk-opencode`.
fn is_not_searched(path: &Path, project: &Path) -> bool {
    !is_read_unasked(&path.strip_prefix(project).unwrap_or(path).to_string_lossy())
}

/// What it does or did with a tool. Nothing while the model still writes what it wants of it.
pub(crate) fn step(tool: &Tool, declined: bool, project: &Path) -> Option<Entry> {
    let status: String = status(tool, declined).into();
    if tool.input.is_none() && status == "inProgress" {
        return None;
    }
    if let Some(command) = command(tool) {
        let folder = input(tool, &["workdir", "cwd"]).map(Into::into);
        let folder = folder.unwrap_or_else(|| project.display().to_string());
        return Some(Entry::Command { command: command.into(), folder, status, code: None });
    }
    let changes = changes(tool);
    if !changes.is_empty() {
        return Some(Entry::Files { changes, status });
    }
    let name = name_of(tool);
    let shut = input(tool, &["path"]).filter(|path| {
        name == "grep" && status == "failed" && is_not_searched(Path::new(path), project)
    });
    let about = shut.map_or_else(|| about(tool), short);
    Some(Entry::Own(Own::Step { tool: name, about, status, shut: shut.is_some() }))
}

/// The same in one line, for what a helper did.
pub(crate) fn line(tool: &Tool) -> Option<String> {
    tool.input.as_ref()?;
    let about = command(tool).map(short).unwrap_or_else(|| about(tool));
    Some(format!("{}: {about}", name_of(tool)))
}

fn is_outside(place: &str, project: &Path) -> bool {
    // Without a look at the disk: a link that leads out is seen by OpenCode, and it asks.
    let parts = |path: &Path| -> Vec<String> {
        path.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).collect()
    };
    let (place, project) = (parts(Path::new(place)), parts(project));
    !place.starts_with(&project) || place.iter().any(|part| part == "..")
}

/// A request for permission, whole. OpenCode gives no reason, and none is made up.
pub(crate) fn request(number: u32, tool: &Tool, project: &Path) -> (Entry, About) {
    let name = name_of(tool);
    let (command, changes) = (command(tool), changes(tool));
    let what = match (&command, &*name) {
        (Some(_), _) | (None, "shell") => "command".into(),
        _ if !changes.is_empty() || matches!(&*name, "write" | "edit" | "patch") => "files".into(),
        // The name of the tool: the page has the words for it, in `words.ts`.
        _ => short(&name),
    };
    // What the common card has no place for stands where a command would.
    let shown = command.or_else(|| match &*name {
        "read" => input(tool, &["path", "filePath"]),
        "grep" | "glob" => input(tool, &["pattern"]),
        "webfetch" => input(tool, &["url"]),
        "websearch" => input(tool, &["query"]),
        "subagent" => input(tool, &["prompt", "description"]),
        "execute" => input(tool, &["code"]),
        "external_directory" => input(tool, &["parentDir", "filepath", "path"]),
        _ => None,
    });
    let searches = matches!(&*name, "grep" | "glob");
    // Where it looks, also when OpenCode names no place for the question.
    let looks_in = || {
        let path = input(tool, &["path"]).unwrap_or_default();
        project.join(path).components().collect::<PathBuf>().display().to_string()
    };
    let place = tool.places.first().cloned().or_else(|| searches.then(looks_in));
    let folder = match &*name {
        "shell" => folder_of(tool),
        _ => place.filter(|_| what != "files" && name != "read"),
    };
    let about = About {
        helper: tool.helper.as_ref().map(|(_, title)| short(title)),
        in_script: name == "execute",
        outside: tool.places.iter().chain(&folder).any(|place| is_outside(place, project)),
        background: tool.input.as_ref().is_some_and(|input| input["background"] == true),
        session: None,
    };
    let session = Allowed::of(tool, project, about.outside);
    let about = About { session, ..about };
    let raw = json!({
        "name": tool.name, "title": tool.title, "kind": tool.kind, "input": tool.input,
        "content": tool.content, "locations": tool.places, "helper": tool.helper,
    });
    let entry = Entry::Request(Request {
        number,
        what,
        reason: None,
        command: shown.map(Into::into),
        folder,
        root: None,
        network: None,
        permissions: None,
        changes,
        server: None,
        // That a helper asks is said in the words of this panel, with its name.
        elsewhere: false,
        raw,
        state: Waits::Waiting,
    });
    (entry, about)
}

/// What the row of „Общ преглед“ has to know of a request beside the common card. `unknown`: OpenCode said
/// more than the library reads. A field that a later version brings is not known here either, and then the
/// card is opened.
pub(crate) fn beside(request: &Request, about: Option<&About>, unknown: bool) -> Beside {
    let input = &request.raw["input"];
    let same = |name: &str, shown: &Option<String>| {
        input[name].as_str().is_none_or(|one| Some(one) == shown.as_deref())
    };
    // Where it runs is what stands on the row, and so is what it runs.
    let said = ["workdir", "cwd"].into_iter().all(|name| same(name, &request.folder))
        && ["command", "cmd"].into_iter().all(|name| same(name, &request.command));
    // `background` is looked at in `About`, and how long it may take widens nothing.
    const KNOWN: [(&str, Field); 7] = [
        ("command", Field::Text),
        ("cmd", Field::Text),
        ("workdir", Field::Text),
        ("cwd", Field::Text),
        ("description", Field::Text),
        ("timeout", Field::Number),
        ("background", Field::Flag),
    ];
    let content = request.raw["content"].as_array().is_some_and(|all| !all.is_empty());
    Beside {
        // Words of the model about its own command.
        reason: input["description"].as_str().map(Into::into),
        helper: about.is_some_and(|about| about.helper.is_some()),
        // Without what stands beside the request nobody can say that all is well.
        warns: about.is_none_or(|about| about.outside || about.in_script || about.background),
        more: unknown || !said || content || holds_more(input, &KNOWN),
        ends: about.is_none_or(|about| !about.in_script),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_count_takes_nothing_away() {
        let of = |into, out| Spent { into, out, ..Spent::default() };
        assert_eq!(of(12, 3).or_more(of(10, 0)), of(12, 3));
        assert_eq!(of(12, 3).or_more(of(20, 3)), of(20, 3));
    }

    fn tool(name: &str, input: Value) -> Tool {
        Tool { id: "c".into(), name: Some(name.into()), input: Some(input), ..Tool::default() }
    }

    fn asked(tool: &Tool) -> (Request, About) {
        match request(1, tool, Path::new(r"C:\проект")) {
            (Entry::Request(request), about) => (request, about),
            (other, _) => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_row_knows_when_there_is_more_to_a_command() {
        let of = |input: Value| {
            let mut given = json!({ "command": "dir", "workdir": r"C:\проект", "description": "опит", "timeout": 5 });
            given.as_object_mut().unwrap().extend(input.as_object().unwrap().clone());
            Tool { places: vec![r"C:\проект".into()], ..tool("shell", given) }
        };
        let plain = of(json!({}));
        let (request, about) = asked(&plain);
        let reason = Some("опит".to_string());
        let good = Beside { reason, ends: true, ..Beside::default() };
        assert_eq!(beside(&request, Some(&about), false), good);
        assert!(beside(&request, Some(&about), true).more);
        assert!(beside(&request, None, false).warns, "nobody can say that all is well");
        for (input, warns) in [
            // The place that OpenCode names is inside, and the folder where it runs is not.
            (json!({ "workdir": r"C:\друго" }), false),
            (json!({ "background": true }), true),
            (json!({ "cmd": "del *" }), false),
            (json!({ "ofALaterVersion": 5 }), false),
            // A known name in a form that nobody here reads.
            (json!({ "cmd": ["del", "*"] }), false),
            (json!({ "workdir": { "path": r"C:\друго" } }), false),
            (json!({ "background": 1 }), false),
            (json!({ "background": "true" }), false),
            (json!({ "description": ["опит"] }), false),
            (json!({ "timeout": "дълго" }), false),
        ] {
            let (request, about) = asked(&of(input.clone()));
            let beside = beside(&request, Some(&about), false);
            assert!(
                if warns { beside.warns } else { beside.more || beside.warns },
                "{input}: {beside:?}"
            );
        }
        let (request, about) = asked(&Tool { helper: Some(("h".into(), String::new())), ..plain });
        assert!(beside(&request, Some(&about), false).helper, "also one without a title");
    }

    #[test]
    fn a_change_is_shown_with_what_goes_and_what_comes() {
        let mut one = tool("edit", json!({ "path": "а.md" }));
        one.content = vec![
            json!({ "type": "diff", "path": r"C:\проект\а.md", "oldText": "1\n2\n", "newText": "1\n3\n" }),
        ];
        one.places = vec![r"C:\проект\а.md".into()];
        let (request, about) = asked(&one);
        assert_eq!(
            (&*request.what, &*request.changes[0].how, &*request.changes[0].diff),
            ("files", "update", " 1\n-2\n+3\n")
        );
        assert_eq!(about, About::default());
    }

    #[test]
    fn a_file_that_goes_is_told_from_an_emptied_one() {
        let gone =
            json!({ "type": "diff", "path": r"C:\проект\в\а.md", "oldText": "1\n", "newText": "" });
        for (patch, how) in
            [("*** Delete File: в/а.md", "delete"), ("*** Update File: в/а.md", "update")]
        {
            let mut one = tool("patch", json!({ "patchText": patch }));
            one.content = vec![gone.clone()];
            assert_eq!(asked(&one).0.changes[0].how, how);
        }
    }

    #[test]
    fn a_change_outside_with_nothing_to_show_says_what_the_model_wrote() {
        let mut one = tool("write", json!({ "path": r"C:\друга\а.md", "content": "ново\n" }));
        one.places = vec![r"C:\друга\а.md".into()];
        let (request, about) = asked(&one);
        assert_eq!((&*request.changes[0].how, &*request.changes[0].diff), ("whole", "+ново\n"));
        assert!(about.outside);
        for (place, outside) in
            [(r"c:\ПРОЕКТ\в\а.md", false), (r"C:\проект2\а.md", true), (r"C:\проект\..\а.md", true)]
        {
            assert_eq!(is_outside(place, Path::new(r"C:\проект")), outside, "{place}");
        }
    }

    #[test]
    fn a_search_names_its_words_and_its_folder() {
        let (request, _) = asked(&tool("grep", json!({ "pattern": "парола" })));
        assert_eq!(request.command.as_deref(), Some("парола"));
        assert_eq!(request.folder.as_deref(), Some(r"C:\проект"));
        assert_eq!(request.what, "grep");
        for (path, folder, outside) in [
            (".", r"C:\проект", false),
            ("в", r"C:\проект\в", false),
            ("..", r"C:\проект\..", true),
            (r"C:\друга", r"C:\друга", true),
        ] {
            let (request, about) = asked(&tool("grep", json!({ "pattern": "а", "path": path })));
            assert_eq!((request.folder.as_deref(), about.outside), (Some(folder), outside));
        }
    }

    #[test]
    fn a_search_in_a_file_with_keys_names_the_file_and_says_that_it_is_shut() {
        let project = Path::new(r"C:\проект");
        let did = |path: &str, status: &str| {
            let mut one = tool("grep", json!({ "pattern": "парола", "path": path }));
            one.status = Some(status.into());
            let Some(Entry::Own(Own::Step { about, shut, .. })) = step(&one, false, project) else {
                panic!()
            };
            (about, shut)
        };
        for path in [".env", r"C:\проект\config\.env.local", "а/key.pem"] {
            assert_eq!(did(path, "failed"), (path.into(), true));
            assert_eq!(did(path, "completed"), ("парола".into(), false));
        }
        for path in [".", "src", "а.md", ".env.example"] {
            assert_eq!(did(path, "failed"), ("парола".into(), false), "{path}");
        }
    }

    #[test]
    fn a_helper_shows_all_that_it_is_told_to_do() {
        let long = "прочети ".repeat(100);
        let mut one = tool("subagent", json!({ "description": "д", "prompt": long }));
        one.helper = Some(("h".into(), "помощник".into()));
        let (request, about) = asked(&one);
        assert_eq!(request.command, Some(long));
        assert_eq!(about.helper.as_deref(), Some("помощник"));
    }

    #[test]
    fn a_step_waits_for_what_it_is_about_and_keeps_it() {
        let project = Path::new(r"C:\проект");
        let read = |line: Value| Tool::read(&line);
        let mut one = Tool::default();
        merge(
            &mut one,
            read(
                json!({ "toolCallId": "c", "name": "shell", "status": "pending", "rawInput": {} }),
            ),
        );
        assert_eq!(step(&one, false, project), None);
        merge(
            &mut one,
            read(
                json!({ "toolCallId": "c", "status": "in_progress", "rawInput": { "command": "dir" } }),
            ),
        );
        merge(&mut one, read(json!({ "toolCallId": "c", "status": "completed" })));
        let Some(Entry::Command { command, folder, status, .. }) = step(&one, false, project)
        else {
            panic!("no command");
        };
        assert_eq!((&*command, &*folder, &*status), ("dir", r"C:\проект", "completed"));
        one.status = Some("failed".into());
        let Some(Entry::Command { status, .. }) = step(&one, true, project) else { panic!() };
        assert_eq!(status, "declined");
    }

    #[test]
    fn a_kept_word_that_was_not_over_says_so() {
        use desk_talk::Own as _;
        let mut one = Own::Helper {
            id: "h".into(),
            title: "п".into(),
            state: "works".into(),
            why: String::new(),
            steps: vec![],
            text: "казах".into(),
        };
        one.over();
        assert!(matches!(&one, Own::Helper { state, .. } if state == "endUnknown"));
        assert_eq!(one.says().as_deref(), Some("казах"));
        let line = serde_json::to_string(&Entry::Own(one.clone())).unwrap();
        assert_eq!(serde_json::from_str::<Entry>(&line).unwrap(), Entry::Own(one));
    }
}
