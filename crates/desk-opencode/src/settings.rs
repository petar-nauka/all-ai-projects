//! What OpenCode is told before it starts. Each line that shuts a door was seen to shut it on the real
//! 2.6.7: `work/2026-12-31-opencode-in-window/first-start.md`.

use crate::error::Error;
use crate::win;
use desk_relay::Price;
use serde_json::{Value, json};
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

/// The name under which OpenCode knows the relay.
const PROVIDER: &str = "desk-ollama";
/// The others may read the file while it is open here, and not write or remove it.
const SHARE_READ: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    /// As the service names it, such as `glm-5.3-flash`.
    pub id: String,
    pub price: Price,
    /// So many tokens a conversation may have before OpenCode shortens it.
    pub context: u32,
    /// So many an answer may have. The relay holds to it as well.
    pub output: u32,
}

/// The settings on the disk. While this lives nobody can change them or put others beside them:
/// OpenCode reads them again while it works, and a command that was allowed could open every door.
pub struct Held {
    folder: PathBuf,
    file: Option<File>,
}

impl Held {
    /// The folder for `XDG_CONFIG_HOME`.
    pub fn home(&self) -> &Path {
        &self.folder
    }

    pub fn directory(&self) -> PathBuf {
        self.folder.join("opencode")
    }

    /// An empty folder to start OpenCode in. It looks for `git` and the shell in the folder where it
    /// was started before all others, so that must not be the project.
    pub fn empty(&self) -> PathBuf {
        self.folder.join("work")
    }

    /// A new folder for each session, under `all`.
    pub fn write(all: &Path, text: &str) -> Result<Self, Error> {
        fs::create_dir_all(all)?;
        clear(all);
        let folder = (0..10_000)
            .map(|n| all.join(format!("{}-{n}", std::process::id())))
            .find(|folder| fs::create_dir(folder).is_ok())
            .ok_or_else(|| Error::Windows("no folder for the settings".into()))?;
        let mut held = Self { folder, file: None };
        let directory = held.directory();
        fs::create_dir(&directory)?;
        fs::create_dir(held.empty())?;
        let path = directory.join("opencode.json");
        let mut new = OpenOptions::new().write(true).create_new(true).open(&path)?;
        new.write_all(text.as_bytes())?;
        drop(new);
        held.file = Some(OpenOptions::new().read(true).share_mode(SHARE_READ).open(&path)?);
        // Git reads its own settings from here too, and those can name a program to run.
        win::close_folder(&held.folder)?;
        // Between the two somebody could have been here. From now on nobody can.
        let has = |folder: &Path, count| Ok::<_, Error>(fs::read_dir(folder)?.count() == count);
        let alone = has(&held.folder, 2)? && has(&directory, 1)? && has(&held.empty(), 0)?;
        if !alone || fs::read(&path)? != text.as_bytes() {
            return Err(Error::Windows("the settings were changed by somebody".into()));
        }
        Ok(held)
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        self.file = None;
        // OpenCode was ended a moment ago, and as long as it is not gone Windows keeps its folder.
        for _ in 0..40 {
            if fs::remove_dir_all(&self.folder).is_ok() || !self.folder.exists() {
                return;
            }
            thread::sleep(Duration::from_millis(25));
        }
    }
}

/// Removes what sessions that ended suddenly left. A folder that is in use is held and stays.
fn clear(all: &Path) {
    let Ok(entries) = fs::read_dir(all) else { return };
    for entry in entries.flatten() {
        let old = entry.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        let file = entry.path().join("opencode").join("opencode.json");
        // With no sharing at all it opens only when nobody has it. Without it only the rest was left.
        let free = !file.exists() || OpenOptions::new().read(true).share_mode(0).open(file).is_ok();
        if free && old.is_some_and(|old| old > Duration::from_secs(60)) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

fn rule(action: &str, resource: &str, effect: &str) -> Value {
    json!({ "action": action, "resource": resource, "effect": effect })
}

/// `.env::$DATA` is for Windows the same file as `.env`, and so is `ENV~1`, its short name.
const SECRET: [(&str, &str); 5] = [
    ("*.env", "deny"),
    ("*.env.*", "deny"),
    ("*.env.example", "allow"),
    ("*::*", "deny"),
    ("*~*", "deny"),
];
/// Files that hold keys by custom. They are asked for: to read one sends it to the service. OpenCode
/// compares the whole path without case, so each stands also behind a folder.
const KEYS: [&str; 26] = [
    "*.pem",
    "*.key",
    "*.pfx",
    "*.p12",
    "*.ppk",
    "*.jks",
    "*.keystore",
    "*.kdbx",
    "*.tfvars",
    "*.tfstate",
    ".envrc",
    ".npmrc",
    ".yarnrc*",
    ".netrc",
    "_netrc",
    ".pypirc",
    ".pgpass",
    ".git-credentials",
    ".htpasswd",
    "id_rsa*",
    "id_dsa*",
    "id_ecdsa*",
    "id_ed25519*",
    "credentials*",
    "*credentials.json",
    "*secret*.json",
];
/// By the folder in which they lie.
const KEYS_IN: [&str; 4] = [".git/config", ".docker/config.json", ".aws/*", ".ssh/*"];

fn asks_first() -> impl Iterator<Item = String> {
    let behind = |name: &str| (!name.starts_with('*')).then(|| format!("*/{name}"));
    let all = KEYS.into_iter().chain(KEYS_IN);
    all.flat_map(move |name| [Some(name.to_owned()), behind(name)]).flatten()
}

/// In a larger repository OpenCode takes all of it for the project. What is above ours is asked for.
const ABOVE: &str = "../*";

/// The first lock. The last rule that fits decides. What is not named here is refused, and OpenCode does
/// not even offer it: it has tools that ask nobody, such as one that begins a conversation in any folder.
/// Searching asks: it would print `.env`. Writing and patching go by `edit`.
fn permissions() -> Vec<Value> {
    let mut all = vec![rule("*", "*", "deny")];
    all.extend(
        ["shell", "edit", "grep", "webfetch", "execute", "subagent", "external_directory"]
            .map(|action| rule(action, "*", "ask")),
    );
    all.extend(["read", "glob", "question"].map(|action| rule(action, "*", "allow")));
    all.push(rule("read", ABOVE, "ask"));
    all.extend(asks_first().map(|name| rule("read", &name, "ask")));
    all.extend(SECRET.map(|(what, effect)| rule("read", what, effect)));
    all
}

/// The second lock, which no other settings can open: only our provider, nothing from outside, and a
/// question each time.
fn policies() -> Vec<Value> {
    let mut all = vec![rule("provider.use", "*", "deny"), rule("provider.use", PROVIDER, "allow")];
    all.extend(
        ["websearch.use", "skill.use", "mcp.use", "plugin.use", "experimental.server.pair"]
            .map(|action| rule(action, "*", "deny")),
    );
    all.extend(SECRET.map(|(what, effect)| rule("tool.use", &format!("read:{what}"), effect)));
    all.extend(
        [
            "shell",
            "edit",
            "write",
            "patch",
            "external_directory",
            "webfetch",
            "execute",
            "subagent",
        ]
        .map(|tool| rule("experimental.tool.auto", &format!("{tool}:*"), "deny")),
    );
    all.push(rule("experimental.tool.auto", &format!("read:{ABOVE}"), "deny"));
    all.extend(
        asks_first().map(|name| rule("experimental.tool.auto", &format!("read:{name}"), "deny")),
    );
    all.push(rule("experimental.permission.save", "*", "deny"));
    all
}

/// They go to the model without a question, so a link to a file elsewhere is not followed.
fn is_of(path: &Path, project: &Path) -> bool {
    let real = path.canonicalize().ok().zip(project.canonicalize().ok());
    path.is_file() && real.is_some_and(|(path, project)| path.starts_with(project))
}

pub fn text(address: &str, word: &str, model: &Model, project: &Path) -> String {
    // In dollars for a million tokens. OpenCode shows it on its own; the window takes the count of the relay.
    let dollars = |thousandths: u32| f64::from(thousandths) / 1000.0;
    let one = json!({
        "name": model.id,
        "capabilities": { "tools": true, "input": ["text"], "output": ["text"] },
        "limit": { "context": model.context, "output": model.output },
        "cost": { "input": dollars(model.price.input), "output": dollars(model.price.output) },
    });
    // With the files of the project shut, its own instructions have to be named.
    let rules = ["AGENTS.md", "CLAUDE.md"].map(|name| project.join(name));
    let rules: Vec<_> = rules.into_iter().find(|path| is_of(path, project)).into_iter().collect();
    json!({
        "$schema": "https://opencode.ai/config.json",
        "model": format!("{PROVIDER}/{}", model.id),
        // By itself it would take the one in `SHELL`, such as Git Bash, or a `pwsh` from the path. What the
        // relay holds back was tried with this one, and another reads a line in another way.
        "shell": win::shell(),
        "update": "disable",
        "share": "disabled",
        "automations": false,
        "snapshots": false,
        "formatter": false,
        "lsp": false,
        "warming": false,
        // After an hour of rest it would let go of the project, and read all settings again at the next word.
        "experimental": { "location_idle_timeout": false },
        "instructions": rules,
        "permissions": permissions(),
        "policies": policies(),
        "providers": { PROVIDER: {
            "name": "Ollama",
            "package": "@opencode/ai/providers/openai-compatible",
            "settings": { "baseURL": address, "apiKey": word },
            "models": { &model.id: one },
        }},
    })
    .to_string()
}

/// The variables of the start: those of the caller, without any that OpenCode would take for itself,
/// and ours. `data` is the folder of OpenCode inside our own data.
pub fn variables(
    given: &[(OsString, OsString)],
    data: &Path,
    held: &Held,
) -> Vec<(OsString, OsString)> {
    let is_its_own = |name: &OsString| {
        let name = name.to_string_lossy().to_ascii_uppercase();
        name.starts_with("OPENCODE") || name.starts_with("XDG_") || name == "SHELL"
    };
    let mut all: Vec<_> = given.iter().filter(|(name, _)| !is_its_own(name)).cloned().collect();
    all.extend(
        ["data", "state", "cache"]
            .map(|n| (format!("XDG_{}_HOME", n.to_uppercase()).into(), data.join(n).into())),
    );
    all.push(("XDG_CONFIG_HOME".into(), held.home().into()));
    all.push(("OPENCODE_CONFIG_DIR".into(), held.directory().into()));
    all.extend(SWITCHES.map(|name| (name.into(), "1".into())));
    all
}

const SWITCHES: [&str; 7] = [
    "OPENCODE_CONFIG_PROJECT_DISABLE",
    "OPENCODE_DISABLE_CLAUDE_CODE",
    "OPENCODE_DISABLE_MODELS_FETCH",
    "OPENCODE_DISABLE_FREE_MODELS",
    "OPENCODE_DISABLE_AUTOUPDATE",
    // It would read its settings again when others come, and those of an organisation win.
    "OPENCODE_FILEWATCHER_DISABLE",
    // Windows then does not look for a program in the folder where a command works.
    "NoDefaultCurrentDirectoryInExePath",
];

/// The names of what each start sets by itself, for a host that shows its user what will be started.
pub fn own_variables() -> impl Iterator<Item = &'static str> {
    let folders = ["XDG_DATA_HOME", "XDG_STATE_HOME", "XDG_CACHE_HOME", "XDG_CONFIG_HOME"];
    folders.into_iter().chain(["OPENCODE_CONFIG_DIR"]).chain(SWITCHES)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The door is shut only as long as this holds, whoever runs the command.
    #[test]
    fn nobody_changes_the_settings_or_puts_others_beside_them() {
        let all = tempfile::tempdir().unwrap();
        let held = Held::write(all.path(), "{}").unwrap();
        let directory = held.directory();
        let ours = directory.join("opencode.json");
        assert_eq!(fs::read_to_string(&ours).unwrap(), "{}");
        assert!(fs::write(&ours, "x").is_err());
        assert!(fs::remove_file(&ours).is_err());
        assert!(fs::rename(&ours, all.path().join("away.json")).is_err());
        assert!(fs::write(directory.join("opencode.jsonc"), "x").is_err());
        assert!(fs::create_dir(directory.join("agent")).is_err());
        assert!(fs::create_dir_all(held.home().join("git")).is_err());
        assert!(fs::write(held.empty().join("git.cmd"), "x").is_err());
        assert!(fs::rename(&directory, all.path().join("away")).is_err());
        assert!(fs::rename(held.home(), all.path().join("away")).is_err());
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);

        // Another session has a folder of its own and does not remove this one.
        let other = Held::write(all.path(), "[]").unwrap();
        assert_ne!(other.home(), held.home());
        assert!(ours.is_file());
        // Afterwards nothing is left: the word of the relay stood in it.
        drop((held, other));
        assert_eq!(fs::read_dir(all.path()).unwrap().count(), 0);
    }

    /// As OpenCode does: the last rule that fits, `*` for anything, without case.
    fn effect(path: &str) -> String {
        fn fits(what: &[u8], text: &[u8]) -> bool {
            match what.split_first() {
                None => text.is_empty(),
                Some((b'*', rest)) => (0..=text.len()).any(|at| fits(rest, &text[at..])),
                Some((one, rest)) => {
                    text.first().is_some_and(|c| c.eq_ignore_ascii_case(one))
                        && fits(rest, &text[1..])
                }
            }
        }
        let is_it = |rule: &&Value| {
            ["*", "read"].contains(&rule["action"].as_str().unwrap())
                && fits(rule["resource"].as_str().unwrap().as_bytes(), path.as_bytes())
        };
        permissions().iter().rfind(is_it).unwrap()["effect"].as_str().unwrap().into()
    }

    #[test]
    fn a_file_with_keys_is_asked_for_and_the_env_is_not_read() {
        for name in [
            ".envrc",
            ".npmrc",
            ".netrc",
            ".pypirc",
            "a.pem",
            "server.KEY",
            "a.pfx",
            "a.p12",
            "a.ppk",
            "id_rsa",
            "id_ed25519.pub",
            "credentials.json",
            "my-credentials.json",
            ".git/config",
            ".aws/config",
            ".ssh/known",
            "client_secret.json",
            ".git-credentials",
        ] {
            for path in [name.to_owned(), format!("a/b/{name}"), format!("C:/other/{name}")] {
                assert_eq!(effect(&path), "ask", "{path}");
            }
        }
        for path in [
            "src/main.rs",
            "keys.md",
            "crates/desk-secret/src/lib.rs",
            "README.md",
            "a/npmrc.md",
            "git/config",
            ".env.example",
        ] {
            assert_eq!(effect(path), "allow", "{path}");
        }
        for path in [".env", "a/.env.local", "secret/.env", "a.pem::$DATA", "ID_RSA~1"] {
            assert_eq!(effect(path), "deny", "{path}");
        }
        // The second lock has the same names.
        let auto = policies();
        assert!(asks_first().all(|name| {
            auto.contains(&rule("experimental.tool.auto", &format!("read:{name}"), "deny"))
        }));
    }

    #[test]
    fn rules_that_are_a_link_to_another_place_are_not_named() {
        let all = tempfile::tempdir().unwrap();
        let (project, other) = (all.path().join("project"), all.path().join("other"));
        fs::create_dir(&project).unwrap();
        fs::create_dir(&other).unwrap();
        fs::write(other.join("AGENTS.md"), "x").unwrap();
        fs::write(project.join("CLAUDE.md"), "x").unwrap();
        let price = Price { input: 1, output: 1 };
        let model = Model { id: "m".into(), price, context: 1, output: 1 };
        let named = |project: &Path| {
            let all: Value = serde_json::from_str(&text("a", "w", &model, project)).unwrap();
            all["instructions"].clone()
        };
        assert_eq!(named(&project), json!([project.join("CLAUDE.md")]));
        // A link to a file needs a right that a test has not. For a folder it needs none, and the real
        // place of a file is found in the same way.
        let link = project.join("link");
        let made = std::process::Command::new(r"C:\Windows\System32\cmd.exe")
            .args(["/d", "/c", "mklink", "/J"])
            .args([&link, &other])
            .output();
        assert!(made.unwrap().status.success());
        assert!(link.join("AGENTS.md").is_file() && !is_of(&link.join("AGENTS.md"), &project));
        assert!(is_of(&other.join("AGENTS.md"), &link));

        fs::write(project.join("AGENTS.md"), "x").unwrap();
        assert_eq!(named(&project), json!([project.join("AGENTS.md")]));
    }

    #[test]
    fn variables_of_opencode_that_the_caller_has_do_not_go_along() {
        let all = tempfile::tempdir().unwrap();
        let held = Held::write(all.path(), "{}").unwrap();
        let given = ["PATH", "OPENCODE_CONFIG", "opencode_permission", "Xdg_Data_Home", "Shell"]
            .map(|name| (name.into(), "theirs".into()));
        let got = variables(&given, Path::new(r"C:\data"), &held);
        let theirs: Vec<_> = got.iter().filter(|(_, value)| value == "theirs").collect();
        assert_eq!(theirs, [&("PATH".into(), "theirs".into())]);
        let ours: Vec<_> = got[1..].iter().map(|(name, _)| name.to_str().unwrap()).collect();
        assert_eq!(ours, own_variables().collect::<Vec<_>>());
        assert_eq!(ours.len(), 3 + 2 + 7);
        // Without it other settings win in the middle of a conversation: `build/race.py`.
        assert!(got.contains(&("OPENCODE_FILEWATCHER_DISABLE".into(), "1".into())));
    }
}
