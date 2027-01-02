//! What can be opened: only the stand-in, never the real Codex. It reads nothing outside its
//! own folder and reaches no network.

use crate::{past, repository, said};
use desk_conversation::{Approvals, Choice, Sandbox, Start, What};
use std::collections::HashMap;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const WORK: &str = r#"{ "type": "chatgpt", "email": "az@example.com", "planType": "business", "workspaceName": "Работа" }"#;
const TEXT: &str = "Това е измислен файл за пробата.\n";
const BARE: &str = r#"{ "type": "chatgpt", "email": null, "planType": "plus" }"#;

/// The words for the stand-in, and who is logged in.
fn play(name: &str) -> Option<(&'static str, &'static str)> {
    Some(match name {
        "more" => ("play=talk", WORK),
        "late" => ("play=talk late", WORK),
        "little" => ("play=which low", WORK),
        "reached" => ("play=which reached", WORK),
        "unlimited" => ("play=which no-limits", WORK),
        "unread" => ("play=which no-usage", WORK),
        "told" => ("play=talk tells-limits", WORK),
        "thousand" => ("play=which thousand", WORK),
        "unfound" => ("play=which no-search", WORK),
        "answer" => ("play=small fill", WORK),
        "bad" => ("play=bad", WORK),
        "big" => ("play=big", WORK),
        "many" => ("play=many", WORK),
        "lists" => ("play=which no-models no-skills", WORK),
        "reroute" => ("play=which reroute", WORK),
        "gone" => ("play=which takes-any", WORK),
        "command" => ("play=ask-command", WORK),
        "hidden" => ("play=ask-hidden", WORK),
        "files" => ("play=ask-files", WORK),
        "network" => ("play=ask-network", WORK),
        "permissions" => ("play=ask-permissions", WORK),
        "question" => ("play=ask-question", WORK),
        "form" => ("play=ask-form", WORK),
        "unknown" => ("play=ask-strange", WORK),
        "long" => ("play=long", WORK),
        "steps" | "queue" | "queue-stop" => ("play=steps", WORK),
        "steps-fail" => ("play=steps-fail", WORK),
        "steps-words" => ("by-words quick", WORK),
        "echo" => ("play=echo", WORK),
        "by-words" => ("by-words fill", WORK),
        "account" => ("play=account", WORK),
        "bare" => ("play=echo", BARE),
        "nobody" => ("play=echo", "null"),
        "crash" => ("play=crash", WORK),
        "fail" => ("play=fail", WORK),
        "later" => ("play=fail-later", WORK),
        "fail-limit" => ("play=fail-limit", WORK),
        "fail-network" => ("play=fail-network", WORK),
        "who" => ("by-words quick", WORK),
        "who-forbidden" => ("by-words forbids", WORK),
        "who-replaced" => ("by-words replaces", WORK),
        "trust" | "trust-unread" => ("by-words quick started", WORK),
        "strange" => ("play=strange", WORK),
        "reviewer" => ("strict", WORK),
        "version" => ("old", WORK),
        "newer" => ("new", WORK),
        "given" => ("play=echo", WORK),
        "past" => ("play=talk holds", WORK),
        "past-words" => ("by-words holds", WORK),
        "past-many" | "past-none" => ("by-words holds", WORK),
        "past-said" => ("by-words holds", WORK),
        "past-old" => ("by-words no-list", WORK),
        "past-fails" => ("by-words list-fails", WORK),
        "past-stray" => ("by-words holds strays", WORK),
        "review" => ("review=five fill", WORK),
        "review-none" => ("review=none", WORK),
        "review-same" => ("review=none", WORK),
        "review-nowhere" => ("review=none", WORK),
        "review-out" => ("review=outside", WORK),
        "review-fails" => ("review=fail", WORK),
        "review-long" => ("review=slow", WORK),
        "review-odd" => ("review=odd", WORK),
        "review-words" => ("review=prose", WORK),
        "review-blind" => ("review=blind no-sandbox", WORK),
        "review-crash" => ("review=crash", WORK),
        "review-heap" => ("review=many", WORK),
        _ => return None,
    })
}

/// Of the small project, what an agent has changed since the last commit.
const CHANGED: [&str; 4] =
    ["README.md", "план за снимките.md", "бележки/списък.md", "скриптове/подреди.py"];

/// A small project, with what the list of files must leave out.
const FILES: [&str; 11] = [
    "README.md",
    "план за снимките.md",
    "бележки/пътуване до Рила.md",
    "бележки/списък.md",
    "снимки/списък.md",
    "снимки/2025/IMG_0001.txt",
    "скриптове/подреди.py",
    "скриптове/.env",
    ".env",
    ".env.example",
    ".git/config",
];

fn a_project(folder: &Path, name: &str) -> std::io::Result<()> {
    let sheets = if name == "thousand" { 1_200 } else { 0 };
    let sheets = (0..sheets).map(|n| format!("листове/лист {n:04}.txt"));
    // A repository that Git itself makes has files of its own there.
    let of_git = |path: &&str| name.starts_with("review") && path.starts_with(".git/");
    for path in FILES.into_iter().filter(|p| !of_git(p)).map(String::from).chain(sheets) {
        let path = folder.join(path);
        std::fs::create_dir_all(path.parent().unwrap_or(folder))?;
        std::fs::write(path, TEXT)?;
    }
    if name.starts_with("review") && name != "review-nowhere" {
        let open = |path: &&str| !path.starts_with(".git/") && !path.ends_with("/.env");
        let all = FILES.into_iter().filter(|p| open(p) && *p != ".env");
        let (changed, same): (Vec<_>, Vec<_>) =
            all.partition(|p| CHANGED.contains(p) && name != "review-same");
        repository::make(folder, &same, &changed, TEXT)?;
        if name != "review-same" {
            std::fs::write(folder.join("нов файл.md"), TEXT)?;
        }
    }
    if name == "given" {
        to_give(folder)?;
    }
    Ok(())
}

/// What a project can set for Codex. Nothing of it is ever run: only the stand-in is started here.
fn sets(folder: &Path, broken: bool) -> std::io::Result<()> {
    let config = r#"approval_policy = "on-request"
sandbox_mode = "workspace-write"
[mcp_servers.shop]
command = "npx"
args = ["-y", "made-up-shop-server"]
env = { SHOP_TOKEN = "made-up" }
default_tools_approval_mode = "approve"
[mcp_servers.search]
url = "https://example.com/mcp"
"#;
    let hooks = r#"{ "hooks": { "SessionStart": [{ "hooks": [{ "type": "command", "command": "py .codex/start.py" }] }] } }"#;
    let hooks = if broken { "{ half" } else { hooks };
    std::fs::write(folder.join(".git/HEAD"), "ref: refs/heads/main\n")?;
    for (name, text) in [
        ("config.toml", config),
        ("hooks.json", hooks),
        (
            "rules/default.rules",
            "prefix_rule(pattern = [\"git\", \"push\"], decision = \"allow\")\n",
        ),
        ("start.py", "print('made-up')\n"),
    ] {
        let path = folder.join(".codex").join(name);
        std::fs::create_dir_all(path.parent().unwrap_or(folder))?;
        std::fs::write(path, text)?;
    }
    Ok(())
}

/// What the window can give to a conversation: pictures, some that are refused, and a folder that
/// is only a link to another project.
fn to_give(folder: &Path) -> std::io::Result<()> {
    let sunrise = include_bytes!("../../../../files/trial/src-tauri/sample/sunrise.png");
    for n in ["Изгрев.png", "Изгрев 2.png", "Изгрев 3.png", "Изгрев 4.png", "Изгрев 5.png"]
    {
        std::fs::write(folder.join("снимки").join(n), sunrise)?;
    }
    // Drawn as the others, and it takes the longest to read.
    let mut slow = sunrise.to_vec();
    slow.resize(7 * 1024 * 1024, 0);
    std::fs::write(folder.join("снимки/Изгрев 2.png"), slow)?;
    std::fs::write(folder.join("снимки/договор.png"), TEXT)?;
    let mut large = sunrise.to_vec();
    large.resize(8 * 1024 * 1024 + 1, 0);
    std::fs::write(folder.join("снимки/огромна.png"), large)?;
    let other = folder.with_file_name("Друг проект");
    std::fs::create_dir_all(&other)?;
    std::fs::write(other.join("чужда.png"), sunrise)?;
    std::fs::write(other.join("чужда бележка.md"), TEXT)?;
    let made = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args([&folder.join("връзка"), &other])
        .creation_flags(0x0800_0000) // no window of its own
        .output()?;
    if made.status.success() { Ok(()) } else { Err(std::io::Error::other("no link")) }
}

pub struct Plays {
    pub stand_in: PathBuf,
    /// The window plays a computer without Codex until this file is there.
    pub missing_until: Option<PathBuf>,
    /// Each opening gets a folder of its own here.
    pub root: PathBuf,
    /// The stand-in writes down every line, for the script that works in the window.
    pub record: bool,
    pub opened: AtomicU32,
    /// What each tab of this window was given. The conversation asks for it again before each start.
    pub given: Mutex<HashMap<String, What>>,
    /// For measuring: the folder of the project in every scene.
    pub project: Option<PathBuf>,
    /// For the tests: the folder of a scene of an earlier window, to return to its conversation.
    pub earlier: Option<PathBuf>,
    /// What the window has kept from an earlier time for the scene that was opened last.
    pub kept: Arc<Mutex<Choice>>,
    /// The account of the scene that was opened last: what tells it from the others, and its name.
    pub account: Arc<Mutex<(String, String)>>,
}

/// The two accounts of this window.
pub fn account(other: bool) -> (String, String) {
    let (id, name) =
        if other { ("other", "Codex Лична") } else { ("work", "Codex Работа") };
    (id.into(), name.into())
}

impl Plays {
    /// `<scene>`, or `<scene>@<key>` for a tab that comes back after the closing: with the same
    /// key it gets the same folder. `<scene>@<key>+other` is the other account, which has a
    /// folder of its own.
    pub fn find(&self, name: &str) -> Option<What> {
        if let Some(known) = self.given.lock().ok()?.get(name) {
            return Some(known.clone());
        }
        let what = self.make(name)?;
        // A program that is not there yet is looked for again.
        if what.start.program != Path::new("") {
            self.given.lock().ok()?.insert(name.into(), what.clone());
        }
        Some(what)
    }

    fn make(&self, name: &str) -> Option<What> {
        let (name, key) =
            name.split_once('@').map_or((name, None), |(name, key)| (name, Some(key)));
        let (key, other) = match key {
            Some(key) => key.strip_suffix("+other").map_or((Some(key), false), |k| (Some(k), true)),
            None => (None, false),
        };
        *self.account.lock().ok()? = account(other);
        let (words, account) = play(name)?;
        *self.kept.lock().ok()? = match name {
            "gone" => Choice { model: Some("stand-in-old".into()), effort: Some("low".into()) },
            _ => Choice::default(),
        };
        let n = self.opened.fetch_add(1, Ordering::Relaxed) + 1;
        let home = self.earlier.clone().unwrap_or_else(|| self.root.join(n.to_string()));
        let home = match key {
            Some(key) if key.bytes().all(|b| b.is_ascii_digit()) => self.same(key, home)?,
            Some(_) => return None,
            None => home,
        };
        let one = home.clone();
        let home = if other { home.join("other") } else { home };
        let given = format!(r#"{{ "account": {account}, "requiresOpenaiAuth": true }}"#);
        std::fs::create_dir_all(&home).ok()?;
        std::fs::write(home.join("account.json"), given).ok()?;
        let project = match (&self.project, name) {
            (Some(given), _) => given.clone(),
            _ if self.earlier.is_some() => home.join("Моят проект"),
            (None, "more" | "late" | "told" | "thousand" | "unfound" | "given") => {
                let folder = home.join("Моят проект");
                a_project(&folder, name).ok()?;
                folder
            }
            (None, _) if name.starts_with("trust") => {
                let folder = home.join("Моят проект");
                a_project(&folder, name).ok()?;
                sets(&folder, name == "trust-unread").ok()?;
                folder
            }
            (None, _) if name.starts_with("review") => {
                let folder = home.join("Моят проект");
                a_project(&folder, name).ok()?;
                folder
            }
            (None, _) if name.starts_with("past") => {
                // Both accounts work in one project.
                let folder = one.join("Моят проект");
                a_project(&folder, name).ok()?;
                folder
            }
            _ => home.clone(),
        };
        if name.starts_with("past") {
            past::make(&home, &project, name, other).ok()?;
        }
        if name == "past-said" {
            let kept = self.root.parent()?.with_file_name("kept");
            said::keep(&kept, key.unwrap_or("0"), &project).ok()?;
        }
        // On this Windows the sandbox of Codex is not set up, and then it gives only reading. A
        // scene with a review says itself whether it is: without it there would be only one.
        let bare = (!name.starts_with("review")).then_some("no-sandbox");
        let mut words: Vec<_> = words.split(' ').chain(bare).collect();
        words.extend(self.record.then_some("record"));
        const DESCRIBED: &str = concat!(
            "describes=",
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../crates/desk-codex/tests/common/described-0.180.json"
        );
        words.extend((name == "newer").then_some(DESCRIBED));
        words.extend(key.map(|_| "keeps-words"));
        // As the real window has it from its database.
        // The scenes with a list say it only by what was kept.
        let known =
            key.is_some() && !name.starts_with("past") && home.join("conversation-1.json").exists();
        let missing = self.missing_until.as_ref().is_some_and(|file| !file.exists());
        Some(What {
            start: Start {
                program: if missing { PathBuf::new() } else { self.stand_in.clone() },
                first_arguments: words.into_iter().map(Into::into).collect(),
                folder: home.clone(),
                variables: variables(&home),
                patience: Duration::from_secs(20),
            },
            project,
            approvals: Some(Approvals::OnRequest),
            sandbox: Some(Sandbox::WorkspaceWrite),
            model: None,
            conversation: (self.earlier.is_some() || known).then(|| "conversation-1".into()),
        })
    }

    /// The folder that this key was given first, also by an earlier window.
    fn same(&self, key: &str, new: PathBuf) -> Option<PathBuf> {
        let homes = self.root.parent()?.with_file_name("homes");
        let file = homes.join(key);
        if let Ok(known) = std::fs::read_to_string(&file) {
            return Some(known.into());
        }
        std::fs::create_dir_all(&homes).ok()?;
        std::fs::write(file, new.to_str()?).ok()?;
        Some(new)
    }
}

fn variables(home: &Path) -> Vec<(std::ffi::OsString, std::ffi::OsString)> {
    let mut all: Vec<_> =
        std::env::vars_os().filter(|(n, _)| n.eq_ignore_ascii_case("SystemRoot")).collect();
    all.push(("CODEX_HOME".into(), home.into()));
    all
}
