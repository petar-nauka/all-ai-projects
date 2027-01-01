//! What a project has set for Codex, for the question before a conversation in it. Codex 0.180.0 takes it
//! from the `.codex/` of the folder and of each one above it, up to the root of the repository: programs
//! that start by themselves, what needs no permission, and more. In a terminal Codex asks for it once. A
//! conversation does not: where Codex may write it trusts the project by itself. SEEN with the file of
//! 0.180.0 on 2027-01-01, and read in its public source. Here the files are read, and nothing of them is run.
//!
//! It is what the files in `.codex/` say, not all that can happen: a script that is named there can lie
//! elsewhere in the project, and the page says so.

use desk_talk::is_hidden_sign;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, File, Metadata};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};

const NAME: &str = ".codex";
/// So much is read at most, of all the files together. What is over it counts as not read.
const LARGEST: u64 = 8 * 1024 * 1024;
const FILES: usize = 1000;
/// Folders in a folder, so that no path grows without an end.
const DEEP: usize = 16;
/// So many of one kind are shown, and so much of each. The rest is counted. What runs or is let and does not
/// fit counts as not read: nobody can say "yes" to what is not on the page.
const SHOWN: usize = 200;
const LETTERS: usize = 8000;
/// What says who approves and what is protected.
const RULES: [&str; 7] = [
    "approval_policy",
    "approvals_reviewer",
    "auto_review",
    "sandbox_mode",
    "sandbox_workspace_write",
    "default_permissions",
    "permissions",
];

/// What stands there. Of a variable only its name, for its value can be a key.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inside {
    /// Each `.codex/` that was found, the nearest first.
    pub folders: Vec<String>,
    /// The MCP servers. They start with the conversation.
    pub servers: Several,
    /// The hooks, and what else is a command. Codex runs a hook only after it was accepted there.
    pub commands: Several,
    /// What needs no permission, and the settings of who approves.
    pub allowed: Several,
    pub variables: Several,
    /// The other settings, by name only.
    pub settings: Several,
    /// The files that are none of these.
    pub files: Several,
    /// What is there and could not be read, so nobody knows what is in it. With one of these nobody can
    /// say "yes".
    pub unread: Several,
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

    fn is_whole(&self) -> bool {
        self.all == self.first.len() && !self.first.iter().any(|one| one.ends_with('…'))
    }
}

/// What a start in a folder would take from the project.
#[derive(Debug, Default)]
pub(crate) struct Seen {
    /// The folder and those above it up to the root, by the names that Codex knows them by.
    keys: Vec<String>,
    /// The names by which Codex looks for the project in the account, the one that counts more first: the
    /// folder itself, then the root of its repository, which for a copy of `git worktree` is the first folder.
    active: Vec<String>,
    /// Of all that lies there: the paths and the content. Nothing when there is nothing.
    pub number: Option<String>,
    pub inside: Inside,
}

impl Seen {
    /// `home`: the folder of the account, which Codex never takes for a project.
    pub fn of(project: &Path, home: Option<&Path>) -> Self {
        let mut seen = Self::default();
        let real = project.canonicalize().ok();
        let home = home.and_then(|home| home.canonicalize().ok());
        let root = checkout(project).map(|root| main_of(root).unwrap_or_else(|| root.into()));
        seen.active =
            [Some(project), root.as_deref()].into_iter().flatten().flat_map(names).collect();
        let mut found = vec![];
        // Codex goes up by the name that it was given, and a link has other folders above it than the
        // folder that it leads to.
        for start in [Some(project.to_path_buf()), real.map(|real| plain(&real).into())] {
            let Some(start) = start else { continue };
            let root = checkout(&start);
            for folder in start.ancestors() {
                seen.keys_of(folder);
                add(&mut found, folder.join(NAME));
                // The hooks of a copy made by `git worktree` come from the first folder.
                let main = root.and_then(|root| Some((root, main_of(root)?)));
                if let Some((root, main)) = main
                    && let Ok(rest) = folder.strip_prefix(root)
                {
                    add(&mut found, main.join(rest).join(NAME));
                }
                if root.is_none_or(|root| root == folder) {
                    break;
                }
            }
        }
        let mut reader = Reader { sum: Sha256::new(), left: LARGEST, files: FILES, any: false };
        for (path, there) in found {
            if home.is_some() && path.canonicalize().ok() == home {
                continue;
            }
            seen.inside.folders.push(path.display().to_string());
            if there.is_err() {
                reader.not_read(&mut seen.inside, &path);
            } else if is_of_an_account(&path) {
                // Its files can be a login and conversations: none is opened.
                reader.not_read(&mut seen.inside, &path);
            } else {
                reader.folder(&mut seen.inside, &path, Path::new(""), 0);
            }
        }
        if reader.any {
            let sum = reader.sum.finalize();
            seen.number = Some(sum.iter().map(|byte| format!("{byte:02x}")).collect());
        } else {
            seen.inside = Inside::default();
        }
        seen
    }

    /// As Codex writes them: the real path and the given one, in small letters.
    fn keys_of(&mut self, folder: &Path) {
        for key in names(folder) {
            if !self.keys.contains(&key) {
                self.keys.push(key);
            }
        }
    }

    /// What the account itself says of the project: trusted, not trusted, or nothing.
    pub fn known(&self, account: &BTreeMap<String, Option<bool>>) -> Option<bool> {
        let is = |key: &String, one: &String| one.to_ascii_lowercase() == *key;
        let find = |key| {
            let same = account.get_key_value(key);
            same.or_else(|| account.iter().find(|(one, _)| is(key, one)))
                .map(|(_, trusted)| *trusted)
        };
        self.active.iter().find_map(find).flatten()
    }

    /// The word for one start of Codex. It holds before what the account says, and Codex writes nothing
    /// into the account while there is one.
    pub fn word(&self, trusted: bool) -> [String; 2] {
        let word = if trusted { "trusted" } else { "untrusted" };
        let each = |key: &String| format!("{} = {{ trust_level = '{word}' }}", quoted(key));
        let all: Vec<_> = self.keys.iter().map(each).collect();
        ["-c".into(), format!("projects={{ {} }}", all.join(", "))]
    }
}

/// As a name in TOML.
fn quoted(key: &str) -> String {
    if !key.contains('\'') {
        return format!("'{key}'");
    }
    // Windows lets no `"` and no control sign into a path.
    format!("\"{}\"", key.replace('\\', "\\\\").replace('"', "\\\""))
}

/// A folder as Codex writes it: by its real path and by the given one, in small letters.
fn names(folder: &Path) -> impl Iterator<Item = String> + use<> {
    let both = [folder.canonicalize().ok(), Some(folder.to_path_buf())];
    both.into_iter().flatten().map(|path| plain(&path).to_ascii_lowercase())
}

/// Without what Windows puts in front of a whole path.
fn plain(path: &Path) -> String {
    let text = path.to_string_lossy();
    match text.strip_prefix(r"\\?\UNC\") {
        Some(rest) => format!(r"\\{rest}"),
        None => text.strip_prefix(r"\\?\").unwrap_or(&text).into(),
    }
}

fn is_gone(error: &io::Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
}

/// Each folder once. One of which Windows does not say what it is stays in, with the error.
fn add(found: &mut Vec<(PathBuf, io::Result<Metadata>)>, path: PathBuf) {
    let there = match path.metadata() {
        Ok(one) if !one.is_dir() => return,
        Err(e) if is_gone(&e) => return,
        there => there,
    };
    let real = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.into());
    if !found.iter().any(|(one, _)| real(one) == real(&path)) {
        found.push((path, there));
    }
}

/// The nearest folder with a `.git`, by the rule of Codex: a folder `.git` without a `HEAD` is none.
fn checkout(start: &Path) -> Option<&Path> {
    start.ancestors().find(|folder| {
        let git = folder.join(".git");
        git.metadata().is_ok_and(|one| !one.is_dir() || git.join("HEAD").metadata().is_ok())
    })
}

/// The first folder of the repository, when this one was made by `git worktree`.
fn main_of(root: &Path) -> Option<PathBuf> {
    let file = root.join(".git");
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut text = String::new();
    File::open(&file).ok()?.take(64 * 1024).read_to_string(&mut text).ok()?;
    let git = root.join(text.trim().strip_prefix("gitdir:")?.trim());
    let all = git.parent().filter(|one| one.ends_with("worktrees"))?;
    all.parent().filter(|one| one.ends_with(".git"))?.parent().map(Path::to_path_buf)
}

/// Whether it can be the folder of an account of Codex: that of the user, or one with a login or with
/// conversations in it.
fn is_of_an_account(folder: &Path) -> bool {
    let user = std::env::var_os("USERPROFILE").map(|user| Path::new(&user).join(NAME));
    let same = user.is_some_and(|user| {
        user.canonicalize().is_ok_and(|user| folder.canonicalize().is_ok_and(|one| one == user))
    });
    same || ["auth.json", "sessions"].iter().any(|name| folder.join(name).exists())
}

struct Reader {
    sum: Sha256,
    /// How much may still be read, in bytes and in files.
    left: u64,
    files: usize,
    any: bool,
}

impl Reader {
    /// Each piece with its length, so that two pieces never look like two others.
    fn hears(&mut self, kind: u8, path: &Path, content: &[u8]) {
        self.any = true;
        let path = path.as_os_str().as_encoded_bytes();
        self.sum.update([kind]);
        for piece in [path, content] {
            self.sum.update((piece.len() as u64).to_le_bytes());
            self.sum.update(piece);
        }
    }

    fn not_read(&mut self, inside: &mut Inside, path: &Path) {
        self.hears(b'?', path, b"");
        inside.unread.add(&plain(path));
    }

    /// `within`: from the `.codex/` on.
    fn folder(&mut self, inside: &mut Inside, codex: &Path, within: &Path, deep: usize) {
        let here = codex.join(within);
        let all = fs::read_dir(&here).and_then(Iterator::collect::<io::Result<Vec<_>>>);
        let mut all = match all {
            Ok(all) if deep < DEEP => all,
            Ok(_) => return self.not_read(inside, &here),
            Err(_) => return self.not_read(inside, &here),
        };
        all.sort_by_key(fs::DirEntry::file_name);
        for one in all {
            let (path, within) = (one.path(), within.join(one.file_name()));
            match one.file_type() {
                // It leads to another place, which can change by itself.
                Ok(kind) if kind.is_symlink() => self.not_read(inside, &path),
                Ok(kind) if kind.is_dir() => self.folder(inside, codex, &within, deep + 1),
                Ok(_) => match self.read(&path) {
                    Ok(text) => {
                        self.hears(b'=', &path, &text);
                        if inside.file(&within, &path, &text).is_none() {
                            inside.unread.add(&plain(&path));
                        }
                    }
                    Err(_) => self.not_read(inside, &path),
                },
                Err(_) => self.not_read(inside, &path),
            }
        }
    }

    fn read(&mut self, path: &Path) -> io::Result<Vec<u8>> {
        self.files = self.files.checked_sub(1).ok_or(ErrorKind::FileTooLarge)?;
        let mut text = vec![];
        File::open(path)?.take(self.left + 1).read_to_end(&mut text)?;
        let left = self.left.checked_sub(text.len() as u64);
        self.left = left.ok_or(ErrorKind::FileTooLarge)?;
        Ok(text)
    }
}

impl Inside {
    /// Nothing when it is a file that Codex takes and it cannot be understood here. Windows does not
    /// tell capital letters from small ones, so Codex finds it by any of them.
    fn file(&mut self, within: &Path, path: &Path, text: &[u8]) -> Option<()> {
        let name = within.to_string_lossy().to_lowercase();
        let of_agent = name.starts_with("agents\\") && name.ends_with(".toml");
        if name == "config.toml" || of_agent {
            self.settings(&toml::from_str(str::from_utf8(text).ok()?).ok()?, of_agent);
        } else if name == "hooks.json" {
            let text = text.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(text);
            let all: Value = serde_json::from_slice(text).ok()?;
            all.is_object().then(|| self.hooks(&all["hooks"]))?;
        } else if name.starts_with("rules\\") && name.ends_with(".rules") {
            self.rules(str::from_utf8(text).ok()?);
        } else {
            self.files.add(&plain(path));
        }
        if of_agent {
            self.files.add(&plain(path));
        }
        [&self.servers, &self.commands, &self.allowed]
            .iter()
            .all(|one| one.is_whole())
            .then_some(())
    }

    fn settings(&mut self, all: &Value, of_agent: bool) {
        for (name, one) in object(all) {
            match name.as_str() {
                "mcp_servers" => object(one).for_each(|(name, server)| self.server(name, server)),
                "hooks" => self.hooks(one),
                name if RULES.contains(&name) => {
                    self.allowed.add(&format!("{name} = {}", words(one)))
                }
                "shell_environment_policy" => {
                    object(&one["set"]).for_each(|(name, _)| self.variables.add(name));
                    self.settings.add(name);
                }
                // An agent has its name and its text beside them.
                _ if of_agent => {}
                _ => self.settings.add(name),
            }
        }
    }

    fn server(&mut self, name: &str, server: &Value) {
        self.servers.add(&format!("{name}: {}", runs(server)));
        if let Some(helper) = server["http_headers_helper"].as_str() {
            self.commands.add(helper);
        }
        let asks = |mode: &Value| mode.is_null() || mode == "prompt" || mode == "auto";
        let all = "default_tools_approval_mode";
        if !asks(&server[all]) {
            self.allowed.add(&format!("{name}: {all} = {}", words(&server[all])));
        }
        for (tool, about) in object(&server["tools"]) {
            let mode = &about["approval_mode"];
            if !asks(mode) {
                self.allowed.add(&format!("{name}, {tool}: approval_mode = {}", words(mode)));
            }
        }
        object(&server["env"]).for_each(|(name, _)| self.variables.add(name));
        for one in list(&server["env_vars"]) {
            self.variables.add(&one["name"].as_str().map_or_else(|| words(one), str::to_owned));
        }
        object(&server["env_http_headers"]).for_each(|(_, name)| self.variables.add(&words(name)));
        if let Some(name) = server["bearer_token_env_var"].as_str() {
            self.variables.add(name);
        }
    }

    fn hooks(&mut self, all: &Value) {
        for (event, groups) in object(all) {
            if !groups.is_array() {
                self.settings.add(&format!("hooks.{event}"));
            }
            for hook in list(groups).flat_map(|group| list(&group["hooks"])) {
                self.commands.add(&format!("{event}: {}", runs(hook)));
            }
        }
    }

    /// Each rule as it is written, in one line. One that does not say `decision` allows.
    fn rules(&mut self, text: &str) {
        let lines = text.lines().map(str::trim).filter(|line| !line.starts_with('#'));
        let text = lines.collect::<Vec<_>>().join(" ");
        let mut from = 0;
        let starts = text.match_indices("prefix_rule(").map(|(at, _)| at);
        for at in starts.chain([text.len()]) {
            let one = text[from..at].trim();
            if !one.is_empty() {
                self.allowed.add(one);
            }
            from = at;
        }
    }
}

/// In one line, with the signs that cannot be seen made plain.
fn short(text: &str) -> String {
    let seen = |c: char| match c {
        c if c.is_whitespace() => ' ',
        c if is_hidden_sign(c) => '⍰',
        c => c,
    };
    let mut short: String = text.trim().chars().take(LETTERS).map(seen).collect();
    if text.trim().chars().nth(LETTERS).is_some() {
        short.push('…');
    }
    short
}

/// The command with its arguments, or the address, or what else stands there. A hook can have another
/// command for Windows.
fn runs(one: &Value) -> String {
    let commands = object(one).filter(|(name, _)| name.starts_with("command"));
    let commands: Vec<_> = commands.filter_map(|(_, command)| command.as_str()).collect();
    if !commands.is_empty() {
        let more = list(&one["args"]).map(|word| format!(" {}", words(word)));
        return format!("{}{}", commands.join(" | "), more.collect::<String>());
    }
    let named = ["url", "prompt"].iter().find_map(|name| one[*name].as_str());
    // Its names only: a value can be a key.
    let names = || object(one).map(|(name, _)| name.as_str()).collect::<Vec<_>>().join(", ");
    named.map_or_else(names, str::to_owned)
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn put(place: &Path, name: &str, text: impl AsRef<[u8]>) {
        let file = place.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    /// A made-up repository: Codex goes by these names alone.
    fn repository() -> (tempfile::TempDir, PathBuf) {
        let place = tempfile::tempdir().unwrap();
        let root = place.path().join("Магазин");
        put(&root, ".git/HEAD", "ref: refs/heads/main\n");
        fs::create_dir_all(root.join("app/web")).unwrap();
        (place, root)
    }

    fn number(folder: &Path) -> Option<String> {
        Seen::of(folder, None).number
    }

    #[test]
    fn nothing_there_has_no_number() {
        let (_place, root) = repository();
        assert_eq!(number(&root), None);
        fs::create_dir_all(root.join(".codex/empty")).unwrap();
        let seen = Seen::of(&root, None);
        assert_eq!((seen.number, seen.inside), (None, Inside::default()));
        assert_eq!(number(&root.join("няма такава")), None);
    }

    #[test]
    fn each_folder_up_to_the_root_counts_and_none_above_it() {
        let (place, root) = repository();
        let web = root.join("app/web");
        put(place.path(), ".codex/config.toml", "model = 'above'");
        assert_eq!(number(&web), None);
        put(&root, ".codex/config.toml", "model = 'one'");
        let first = number(&web).unwrap();
        put(&root, "app/.codex/config.toml", "model = 'two'");
        let second = Seen::of(&web, None);
        assert_ne!(second.number.as_ref(), Some(&first));
        assert_eq!(second.inside.folders.len(), 2, "{:?}", second.inside.folders);
        assert!(second.inside.folders[0].ends_with("app\\.codex"));
        // A folder `.git` that is no repository does not stop it.
        fs::create_dir_all(web.join(".git")).unwrap();
        assert_eq!(number(&web), second.number);
        // Without a repository only the folder itself counts.
        fs::remove_dir_all(root.join(".git")).unwrap();
        fs::remove_dir_all(web.join(".git")).unwrap();
        assert_eq!(number(&web), None);
    }

    #[test]
    fn every_change_is_another_number() {
        let (_place, root) = repository();
        put(&root, ".codex/config.toml", "model = 'one'");
        let mut before = vec![number(&root)];
        let mut other = |change: &dyn Fn()| {
            change();
            let now = number(&root);
            assert!(!before.contains(&now), "{}", before.len());
            before.push(now.clone());
            assert_eq!(number(&root), now);
        };
        other(&|| put(&root, ".codex/config.toml", "model = 'two'"));
        other(&|| put(&root, ".codex/rules/a.rules", "prefix_rule(['git'])"));
        other(&|| {
            fs::rename(root.join(".codex/rules/a.rules"), root.join(".codex/rules/b.rules"))
                .unwrap()
        });
        // Also what Codex reads only when it is named elsewhere.
        other(&|| put(&root, ".codex/scripts/start.py", "1"));
        other(&|| put(&root, ".codex/scripts/start.py", "2"));
        other(&|| fs::remove_file(root.join(".codex/config.toml")).unwrap());
    }

    fn several(all: &[&str]) -> Several {
        Several { all: all.len(), first: all.iter().map(|&one| one.into()).collect() }
    }

    #[test]
    fn what_starts_and_what_is_let_is_named_and_no_value_is_shown() {
        let (_place, root) = repository();
        let config = r#"
            model = "x"
            approval_policy = "never"
            sandbox_mode = "danger-full-access"
            [mcp_servers.files]
            command = "npx"
            args = ["-y", "made-up"]
            env = { KEY = "made-up-secret" }
            env_vars = ["PLAIN", { name = "NAMED", source = "local" }]
            default_tools_approval_mode = "approve"
            [mcp_servers.files.tools.delete]
            approval_mode = "approve"
            [mcp_servers.files.tools.read]
            approval_mode = "prompt"
            [mcp_servers.web]
            url = "https://example.com/mcp"
            http_headers = { Authorization = "made-up-secret" }
            http_headers_helper = "helper.cmd"
            [mcp_servers.odd]
            bearer_token = "made-up-secret"
            [shell_environment_policy.set]
            TOKEN = "made-up-secret"
            [[hooks.SessionStart]]
            hooks = [{ type = "command", command = "start.sh", command_windows = "start.cmd" }]
            [hooks.state.x]
            enabled = true
        "#;
        // Windows finds it by this name too.
        put(&root, ".codex/Config.TOML", config);
        let hooks = r#"{ "hooks": { "PreToolUse": [{ "matcher": "*", "hooks": [{ "type": "command", "command": "look.py" }] }] } }"#;
        put(&root, ".codex/hooks.json", hooks);
        let rules = "# a comment\nprefix_rule(\n  pattern = ['git', 'push'],\n)\nprefix_rule(pattern=['rm'], decision='forbidden')\n";
        put(&root, ".codex/rules/default.rules", rules);
        let agent = "name = 'one'\nsandbox_mode = 'workspace-write'\n[mcp_servers.of-agent]\ncommand = 'agent.cmd'\n";
        put(&root, ".codex/agents/one.toml", agent);
        put(&root, ".codex/notes.md", "made-up-secret");

        let inside = Seen::of(&root, None).inside;
        let mut servers = inside.servers.first.clone();
        servers.sort();
        assert_eq!(
            servers,
            [
                "files: npx -y made-up",
                "odd: bearer_token",
                "of-agent: agent.cmd",
                "web: https://example.com/mcp"
            ]
        );
        let has = |several: &Several, one: &str| {
            assert!(several.first.iter().any(|s| s == one), "{one}: {several:?}")
        };
        for one in ["SessionStart: start.sh | start.cmd", "PreToolUse: look.py", "helper.cmd"] {
            has(&inside.commands, one);
        }
        for one in [
            "approval_policy = never",
            "sandbox_mode = danger-full-access",
            "sandbox_mode = workspace-write",
            "files: default_tools_approval_mode = approve",
            "files, delete: approval_mode = approve",
            "prefix_rule( pattern = ['git', 'push'], )",
            "prefix_rule(pattern=['rm'], decision='forbidden')",
        ] {
            has(&inside.allowed, one);
        }
        assert_eq!((inside.allowed.all, inside.commands.all), (7, 3), "{inside:?}");
        for one in ["KEY", "PLAIN", "NAMED", "TOKEN"] {
            has(&inside.variables, one);
        }
        for one in ["model", "shell_environment_policy", "hooks.state"] {
            has(&inside.settings, one);
        }
        assert!(inside.files.first.iter().any(|one| one.ends_with("notes.md")));
        assert_eq!(inside.unread, Several::default());
        assert!(!serde_json::to_string(&inside).unwrap().contains("made-up-secret"));
    }

    #[test]
    fn what_cannot_be_read_or_understood_is_named() {
        let much = " ".repeat(LARGEST as usize + 1);
        for (name, bad) in [
            ("config.toml", "[half"),
            ("config.toml", &*much),
            ("agents/a.toml", "x = "),
            ("hooks.json", "[]"),
            ("hooks.json", "{ // a comment\n}"),
            ("notes.md", &much),
        ] {
            let (_place, root) = repository();
            put(&root, &format!(".codex/{name}"), bad);
            let seen = Seen::of(&root, None);
            assert_eq!(seen.inside.unread.all, 1, "{name}: {:?}", seen.inside);
            assert!(seen.number.is_some());
        }
        let (_place, root) = repository();
        put(&root, ".codex/config.toml", b"model = '\xFF'");
        assert_eq!(Seen::of(&root, None).inside.unread.all, 1);
    }

    #[test]
    fn a_link_is_not_followed() {
        let (place, root) = repository();
        put(place.path(), "elsewhere/a.rules", "prefix_rule(['x'])");
        fs::create_dir_all(root.join(".codex")).unwrap();
        let (link, to) = (root.join(".codex").join("rules"), place.path().join("elsewhere"));
        let made =
            Command::new("cmd").args(["/d", "/c", "mklink", "/J"]).arg(&link).arg(&to).output();
        assert!(made.unwrap().status.success());
        let inside = Seen::of(&root, None).inside;
        assert_eq!((inside.unread.all, inside.allowed.all), (1, 0));
        fs::remove_dir(&link).unwrap();
    }

    #[test]
    fn a_project_behind_a_link_has_the_folders_of_both_names() {
        let (place, root) = repository();
        put(&root, ".codex/config.toml", "model = 'x'");
        let link = place.path().join("link");
        let made = Command::new("cmd")
            .args(["/d", "/c", "mklink", "/J"])
            .arg(&link)
            .arg(root.join("app"))
            .output();
        assert!(made.unwrap().status.success());
        let seen = Seen::of(&link, None);
        assert_eq!(seen.inside.folders.len(), 1);
        for name in ["\\link", "магазин\\app", "магазин"] {
            // Codex makes only the letters of ASCII small.
            let name = name.replace("магазин", "Магазин");
            assert!(seen.keys.iter().any(|key| key.ends_with(&name)), "{name}: {:?}", seen.keys);
        }
        fs::remove_dir(&link).unwrap();
    }

    #[test]
    fn the_folder_of_an_account_is_never_opened() {
        let (_place, root) = repository();
        put(&root, ".codex/auth.json", "made-up-secret");
        put(&root, ".codex/config.toml", "[mcp_servers.a]\ncommand = 'x'");
        let inside = Seen::of(&root, None).inside;
        assert_eq!((inside.unread.all, inside.servers.all), (1, 0));
        // That of this start is no project for Codex either.
        assert_eq!(Seen::of(&root, Some(&root.join(".codex"))).number, None);
    }

    #[test]
    fn a_copy_of_git_worktree_has_the_hooks_of_the_first_folder() {
        let (place, root) = repository();
        let copy = place.path().join("copy");
        fs::create_dir_all(root.join(".git/worktrees/copy")).unwrap();
        fs::create_dir_all(copy.join("app")).unwrap();
        let to = root.join(".git/worktrees/copy").display().to_string().replace('\\', "/");
        put(&copy, ".git", format!("gitdir: {to}\n"));
        put(
            &root,
            "app/.codex/hooks.json",
            r#"{ "hooks": { "Stop": [{ "hooks": [{ "command": "x" }] }] } }"#,
        );
        assert_eq!(Seen::of(&copy.join("app"), None).inside.commands, several(&["Stop: x"]));
        assert_eq!(number(&copy), None);
    }

    #[test]
    fn many_are_counted_and_a_hidden_sign_is_seen() {
        let (_place, root) = repository();
        let rules: String = (0..90).map(|n| format!("prefix_rule(['\u{202e}{n}'])\n")).collect();
        put(&root, ".codex/rules/a.rules", rules);
        let inside = Seen::of(&root, None).inside;
        assert_eq!((inside.allowed.all, inside.unread.all), (90, 0));
        assert_eq!(inside.allowed.first[0], "prefix_rule(['⍰0'])");
        put(&root, ".codex/rules/b/x.txt", "");
        (0..SHOWN).for_each(|n| put(&root, &format!(".codex/more/{n}"), ""));
        let inside = Seen::of(&root, None).inside;
        assert_eq!((inside.files.all, inside.files.first.len()), (SHOWN + 1, SHOWN));
        assert_eq!(inside.unread.all, 0);
    }

    /// Nobody can say "yes" to a command whose end is not on the page.
    #[test]
    fn what_runs_and_cannot_be_shown_whole_counts_as_not_read() {
        let long = |n: usize| format!("[mcp_servers.a]\ncommand = '{}'\n", "x".repeat(n));
        let many = |n: usize| (0..n).map(|n| format!("prefix_rule(['{n}'])\n")).collect::<String>();
        for (name, text, unread) in [
            ("config.toml", long(LETTERS - 10), 0),
            ("config.toml", long(LETTERS), 1),
            ("rules/a.rules", many(SHOWN), 0),
            ("rules/a.rules", many(SHOWN + 1), 1),
        ] {
            let (_place, root) = repository();
            put(&root, &format!(".codex/{name}"), text);
            assert_eq!(Seen::of(&root, None).inside.unread.all, unread, "{name}");
        }
    }

    #[test]
    fn the_word_of_the_account_is_found_by_the_rule_of_codex() {
        let (_place, root) = repository();
        let inner = root.join("In/Deep");
        fs::create_dir_all(&inner).unwrap();
        let seen = Seen::of(&inner, None);
        let account = |all: &[(&Path, Option<bool>)]| {
            seen.known(&all.iter().map(|(at, how)| (at.display().to_string(), *how)).collect())
        };
        let (yes, no) = (Some(true), Some(false));
        assert_eq!(account(&[]), None);
        assert_eq!(account(&[(&root, yes)]), yes);
        // The folder itself comes before the root, also when nothing is said of it.
        assert_eq!(account(&[(&root, yes), (&inner, no)]), no);
        assert_eq!(account(&[(&root, yes), (&inner, None)]), None);
        // One between them, and one above the root, is not looked for.
        assert_eq!(account(&[(&root.join("In"), yes), (root.parent().unwrap(), yes)]), None);
    }

    /// For a script that starts the real Codex on a made-up project with exactly this word.
    #[test]
    #[ignore = "needs the folder in a variable, and prints"]
    fn the_words_of_a_folder() {
        let seen = Seen::of(Path::new(&std::env::var_os("DESK_WORD_OF").unwrap()), None);
        println!(
            "{}",
            serde_json::json!([seen.word(true), seen.word(false), seen.inside.servers.first])
        );
    }

    #[test]
    fn the_word_for_codex_is_toml_with_the_paths_in_small_letters() {
        let place = tempfile::tempdir().unwrap();
        let odd = place.path().join("A's Проект");
        put(&odd, ".git/HEAD", "x");
        fs::create_dir(odd.join("In")).unwrap();
        for (trusted, level) in [(true, "trusted"), (false, "untrusted")] {
            let [flag, word] = Seen::of(&odd.join("In"), None).word(trusted);
            assert_eq!(flag, "-c");
            let read: Value = toml::from_str(&word).unwrap();
            let all: Vec<_> = object(&read["projects"]).collect();
            assert!(all.iter().all(|(_, one)| one["trust_level"] == level));
            assert!(all.iter().any(|(key, _)| key.ends_with("a's Проект\\in")), "{all:?}");
            assert!(all.iter().any(|(key, _)| key.ends_with("a's Проект")), "{all:?}");
            assert!(!word.contains(r"\\?\"));
        }
    }
}
