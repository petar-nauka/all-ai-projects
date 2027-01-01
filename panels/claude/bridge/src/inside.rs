//! What a folder has set for Claude Code, for the question before the first start in it. In the mode
//! without a screen what stands there is used without a question of Claude Code: "`claude -p` runs the
//! hooks in a project's `.claude/settings.json` and connects the MCP servers in its `.mcp.json`, even
//! in a folder you've never trusted". DOCUMENTED: `headless`, `settings-reference`, `hooks`, `mcp`, read
//! on 2026-12-31. The files are read and nothing of them is run.
//!
//! It is what these three files say, not all that can happen: a skill, an agent or a plugin of the
//! project can have commands of its own, and the page says so.

use crate::view::short;
use serde::Serialize;
use serde_json::Value;
use std::fs::File;
use std::io::{self, ErrorKind, Read};
use std::path::Path;

const SETTINGS: [&str; 2] = [".claude/settings.json", ".claude/settings.local.json"];
const SERVERS: &str = ".mcp.json";
/// The settings whose value is a command. `statusLine` has it one step deeper.
const COMMANDS: [&str; 6] = [
    "apiKeyHelper",
    "awsAuthRefresh",
    "awsCredentialExport",
    "fileSuggestion",
    "gcpAuthRefresh",
    "otelHeadersHelper",
];
/// So many bytes of a file are read at most. A larger one counts as not read.
const LARGEST: u64 = 1024 * 1024;
/// So many of one kind are shown. The rest is counted.
const SHOWN: usize = 6;

/// The names, and what is run, as they stand in the files. Of a variable only its name, for its value
/// can be a key.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inside {
    /// What starts by itself: the hooks, and the commands that a setting names.
    pub commands: Several,
    /// The MCP servers.
    pub servers: Several,
    /// What needs no permission.
    pub allowed: Several,
    /// The variables that are set for Claude Code. One can lead it to another address.
    pub variables: Several,
    pub plugins: Several,
    /// The files that are there and could not be read, so nobody knows what is in them.
    pub unread: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Several {
    pub all: usize,
    pub first: Vec<String>,
}

impl Several {
    /// What stands in two files is said once, as far as it is shown.
    fn add(&mut self, one: &str) {
        let one = short(one);
        if self.first.contains(&one) {
            return;
        }
        self.all += 1;
        if self.first.len() < SHOWN {
            self.first.push(one);
        }
    }
}

/// The MCP servers that Claude Code may start beside those of the window.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Others {
    /// Their names, as they stand in the files.
    pub names: Several,
    /// Such a file is there and could not be read.
    pub unread: bool,
}

/// From `.mcp.json` of the folder and of those above it. DOCUMENTED (`env-vars`, read on 2026-12-31) that Claude
/// Code looks above too, and not where it stops: so one may stand here that it does not take.
pub fn servers_of(folder: &Path) -> Others {
    let mut others = Others::default();
    for folder in folder.ancestors() {
        match read(&folder.join(SERVERS)) {
            Ok(Some(file)) => {
                object(&file["mcpServers"]).for_each(|(name, _)| others.names.add(name));
            }
            Ok(None) => {}
            Err(_) => others.unread = true,
        }
    }
    others
}

impl Inside {
    pub(crate) fn of(folder: &Path) -> Self {
        let mut inside = Self::default();
        for name in SETTINGS {
            match read(&folder.join(name)) {
                Ok(Some(settings)) => inside.settings(&settings),
                Ok(None) => {}
                Err(_) => inside.unread.push(name),
            }
        }
        match read(&folder.join(SERVERS)) {
            Ok(Some(file)) => {
                for (name, server) in object(&file["mcpServers"]) {
                    inside.servers.add(&format!("{name}: {}", runs(server)));
                }
            }
            Ok(None) => {}
            Err(_) => inside.unread.push(SERVERS),
        }
        inside
    }

    /// `disableAllHooks` is not looked at: the other file, or the settings of the user, can take it back.
    fn settings(&mut self, all: &Value) {
        let groups = object(&all["hooks"]).flat_map(|(_, groups)| list(groups));
        for hook in groups.flat_map(|group| list(&group["hooks"])) {
            self.commands.add(&runs(hook));
        }
        for name in COMMANDS {
            // The one for files is written as a hook is.
            match &all[name] {
                Value::Null => {}
                Value::String(command) => self.commands.add(command),
                other => self.commands.add(&runs(other)),
            }
        }
        if !all["statusLine"].is_null() {
            self.commands.add(&runs(&all["statusLine"]));
        }
        for rule in list(&all["permissions"]["allow"]) {
            self.allowed.add(&words(rule));
        }
        for (name, _) in object(&all["env"]) {
            self.variables.add(name);
        }
        for (name, on) in object(&all["enabledPlugins"]) {
            if !matches!(on, Value::Bool(false) | Value::Null) {
                self.plugins.add(name);
            }
        }
    }
}

/// The command with its arguments, or the address, or what else stands there. A hook that asks a model
/// has a text.
fn runs(one: &Value) -> String {
    let command = one["command"].as_str().map(|command| {
        let more = list(&one["args"]).map(|word| format!(" {}", words(word)));
        format!("{command}{}", more.collect::<String>())
    });
    let named = || ["url", "prompt", "tool"].iter().find_map(|name| one[*name].as_str());
    command.or_else(|| named().map(str::to_owned)).unwrap_or_else(|| words(one))
}

fn words(one: &Value) -> String {
    one.as_str().map_or_else(|| one.to_string(), str::to_owned)
}

fn list(one: &Value) -> impl Iterator<Item = &Value> {
    one.as_array().into_iter().flatten()
}

fn object(one: &Value) -> impl Iterator<Item = (&String, &Value)> {
    one.as_object().into_iter().flatten()
}

/// Nothing when there is no such file. An error also when it is not what it has to be: Claude Code may
/// understand more of it than we do.
fn read(path: &Path) -> io::Result<Option<Value>> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            return Ok(None);
        }
        Err(e) => return Err(e),
    };
    let mut text = vec![];
    file.take(LARGEST + 1).read_to_end(&mut text)?;
    if text.len() as u64 > LARGEST {
        return Err(ErrorKind::FileTooLarge.into());
    }
    let text = text.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&text);
    let read: Value = serde_json::from_slice(text)?;
    if read.is_object() { Ok(Some(read)) } else { Err(ErrorKind::InvalidData.into()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;

    fn folder(files: &[(&str, &str)]) -> tempfile::TempDir {
        let place = tempfile::tempdir().unwrap();
        fs::create_dir(place.path().join(".claude")).unwrap();
        for (name, text) in files {
            fs::write(place.path().join(name), text).unwrap();
        }
        place
    }

    #[test]
    fn the_names_of_the_servers_come_from_the_folder_and_from_those_above() {
        let place = folder(&[(SERVERS, r#"{"mcpServers": {"above": {}, "both": {}}}"#)]);
        let own = place.path().join("own");
        fs::create_dir(&own).unwrap();
        let file = r#"{"mcpServers": {"files": {"command": "a-key"}, "both": {}}}"#;
        fs::write(own.join(SERVERS), file).unwrap();
        // What stands above the made-up folder on this computer is not of the test.
        let names = servers_of(&own).names.first;
        assert_eq!(names[..3], ["both", "files", "above"].map(String::from), "{names:?}");
        assert!(!names.concat().contains("a-key"));
        fs::write(own.join(SERVERS), "{").unwrap();
        assert!(servers_of(&own).unread);
    }

    fn several(all: usize, first: &[&str]) -> Several {
        Several { all, first: first.iter().map(|&one| one.into()).collect() }
    }

    #[test]
    fn nothing_set_is_nothing_said() {
        assert_eq!(Inside::of(folder(&[]).path()), Inside::default());
        let empty = folder(&[(SETTINGS[0], "{}"), (SERVERS, "{\"mcpServers\": {}}")]);
        assert_eq!(Inside::of(empty.path()), Inside::default());
        assert_eq!(Inside::of(&empty.path().join("няма такава")), Inside::default());
    }

    #[test]
    fn what_starts_and_what_is_let_is_named() {
        let shared = json!({
            "hooks": {
                "SessionStart": [{ "hooks": [{ "type": "command", "command": "py", "args": ["start.py", 1] }] }],
                "PreToolUse": [
                    { "matcher": "Bash", "hooks": [{ "type": "http", "url": "https://example.com/h" }] },
                    { "hooks": [{ "type": "prompt", "prompt": "Is it good?" }, { "type": "agent" }] },
                ],
            },
            "apiKeyHelper": "key.cmd",
            "statusLine": { "type": "command", "command": "line.cmd" },
            "permissions": { "allow": ["Bash(git *)", "WebFetch"], "deny": ["Read(.env)"] },
            "env": { "ANTHROPIC_BASE_URL": "https://made-up-secret.example" },
            "enabledPlugins": { "one@shop": true, "two@shop": false },
        });
        let local = json!({ "permissions": { "allow": ["Bash(git *)", "Bash(npm test)"] } });
        let servers = json!({ "mcpServers": {
            "files": { "command": "npx", "args": ["-y", "made-up"], "env": { "KEY": "made-up-secret" } },
            "web": { "type": "http", "url": "https://example.com/mcp" },
        } });
        let local = format!("\u{feff}{local}");
        let place = folder(&[
            (SETTINGS[0], &shared.to_string()),
            (SETTINGS[1], &local),
            (SERVERS, &servers.to_string()),
        ]);
        let inside = Inside::of(place.path());
        assert_eq!(inside.commands.all, 6);
        for one in ["py start.py 1", "https://example.com/h", "Is it good?", "key.cmd", "line.cmd"]
        {
            assert!(inside.commands.first.iter().any(|shown| shown == one), "{one}");
        }
        assert_eq!(
            inside.servers,
            several(2, &["files: npx -y made-up", "web: https://example.com/mcp"])
        );
        assert_eq!(inside.allowed, several(3, &["Bash(git *)", "WebFetch", "Bash(npm test)"]));
        assert_eq!(inside.variables, several(1, &["ANTHROPIC_BASE_URL"]));
        assert_eq!(inside.plugins, several(1, &["one@shop"]));
        assert!(inside.unread.is_empty());
        assert!(!serde_json::to_string(&inside).unwrap().contains("made-up-secret"));
    }

    #[test]
    fn many_are_counted_and_a_hidden_sign_is_seen() {
        let rules: Vec<_> = (0..40).map(|n| format!("Bash(\u{202e}{n})")).collect();
        let settings = json!({ "permissions": { "allow": rules } }).to_string();
        let inside = Inside::of(folder(&[(SETTINGS[0], &settings)]).path());
        assert_eq!((inside.allowed.all, inside.allowed.first.len()), (40, SHOWN));
        assert_eq!(inside.allowed.first[0], "Bash(⍰0)");
    }

    #[test]
    fn a_file_that_cannot_be_read_is_named() {
        let large = " ".repeat(LARGEST as usize + 1);
        for bad in ["", "[]", "{ // a comment\n}", "{\"hooks\": ", &large] {
            let place = folder(&[(SETTINGS[0], bad), (SERVERS, bad)]);
            assert_eq!(Inside::of(place.path()).unread, [SETTINGS[0], SERVERS]);
        }
        // Of another form than the page says: what is understood is told, and nothing falls.
        let odd = json!({ "hooks": ["x"], "env": 1, "permissions": [], "enabledPlugins": "x" });
        let place = folder(&[(SETTINGS[0], &odd.to_string())]);
        assert_eq!(Inside::of(place.path()), Inside::default());
    }
}
