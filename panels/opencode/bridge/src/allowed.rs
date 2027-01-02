//! What the person allowed until the end of the session, and what may be allowed so at all. It lives
//! here and nowhere else: not on the disk, not in OpenCode, which hears „once“ each time.

use desk_opencode::{Tool, is_inside, is_read_unasked, searches_inside};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::hash_map::RandomState;
use std::fs;
use std::hash::BuildHasher;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// One thing that was allowed so. Two are the same only when nothing in them differs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Allowed {
    /// These words in this folder, and no others. `seen` stands for what was in the files that they
    /// name: with another content it is another thing, and is asked for.
    Command { command: String, folder: String, seen: String },
    /// The searches of helpers in the project. Those of the conversation itself ask nothing anyway.
    Searches,
}

/// The fields of `shell` in 2.6.7, and `description`, which only tells. Another one is not known here.
const FIELDS: [&str; 5] = ["command", "workdir", "timeout", "background", "description"];

impl Allowed {
    /// What „until the end of the session“ would mean for this request. Nothing: it is not offered.
    pub fn of(tool: &Tool, project: &Path, outside: bool) -> Option<Self> {
        if outside {
            return None;
        }
        if searches_inside(tool, project) {
            return Some(Self::Searches);
        }
        let Some(Value::Object(input)) = &tool.input else { return None };
        let is_known = input.keys().all(|name| FIELDS.contains(&name.as_str()));
        // A helper asks for each command: what was allowed was said to the conversation.
        if tool.name.as_deref() != Some("shell") || tool.helper.is_some() || !is_known {
            return None;
        }
        if input.get("background").is_some_and(|value| *value != Value::Bool(false)) {
            return None;
        }
        let command = input.get("command")?.as_str()?;
        let (shown, folder) = match input.get("workdir") {
            None => (project.display().to_string(), project.to_path_buf()),
            Some(given) => {
                let given = given.as_str().filter(|given| is_inside(given, project))?;
                (given.into(), project.join(given))
            }
        };
        let seen = seen(&files_of(command, &folder, project)?)?;
        Some(Self::Command { command: command.into(), folder: shown, seen })
    }

    /// The same words in the same folder, whatever the files hold.
    pub fn is_again(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Command { command, folder, .. },
                Self::Command { command: words, folder: place, .. },
            ) => command == words && folder == place,
            _ => self == other,
        }
    }
}

/// A command that is known here. Everything that is not in it is asked for each time, so what is missing
/// costs a press and nothing more.
struct Known {
    begins: &'static [&'static str],
    options: &'static [&'static str],
    /// Options after which one word stands.
    valued: &'static [&'static str],
    /// One of these has to be there.
    needs: &'static [&'static str],
}

const LISTS: [&str; 4] = ["get-childitem", "gci", "dir", "ls"];
const LIST_OPTIONS: &[&str] = &["-force", "-recurse", "-name", "-file", "-directory"];
const CARGO: &[&str] = &[
    "--workspace",
    "--all-targets",
    "--all-features",
    "--no-default-features",
    "--release",
    "--locked",
    "--offline",
    "--lib",
    "--bins",
    "--tests",
    "--examples",
    "--no-run",
    "--quiet",
    "-q",
];
const CARGO_VALUED: &[&str] = &["-p", "--package", "--test", "--bin", "--features", "-j"];
const PYTEST: &[&str] = &["-q", "-v", "-vv", "-x", "-s"];
/// Only names and counts: the text of a change can be that of a file with keys.
const NAMES: &[&str] = &["--stat", "--shortstat", "--name-only", "--name-status"];

const fn known(begins: &'static [&'static str], options: &'static [&'static str]) -> Known {
    Known { begins, options, valued: &[], needs: &[] }
}

const KNOWN: &[Known] = &[
    known(&["git", "status"], &["-s", "--short", "-b", "--branch", "--porcelain"]),
    Known {
        needs: NAMES,
        ..known(
            &["git", "diff"],
            &["--stat", "--shortstat", "--name-only", "--name-status", "--cached", "--staged"],
        )
    },
    Known {
        valued: &["-n"],
        ..known(
            &["git", "log"],
            &[
                "--oneline",
                "--stat",
                "--shortstat",
                "--name-only",
                "--name-status",
                "--graph",
                "--all",
                "--decorate",
                "--no-merges",
                "--reverse",
            ],
        )
    },
    Known { valued: CARGO_VALUED, ..known(&["cargo", "test"], CARGO) },
    Known { valued: CARGO_VALUED, ..known(&["cargo", "check"], CARGO) },
    Known { valued: CARGO_VALUED, ..known(&["cargo", "clippy"], CARGO) },
    Known { valued: CARGO_VALUED, ..known(&["cargo", "build"], CARGO) },
    known(&["node", "--test"], &["--test-only"]),
    Known { valued: &["-k"], ..known(&["py", "-m", "pytest"], PYTEST) },
    Known { valued: &["-k"], ..known(&["python", "-m", "pytest"], PYTEST) },
    Known { valued: &["-k"], ..known(&["pytest"], PYTEST) },
    Known { valued: &["-p", "--project"], ..known(&["tsc", "--noEmit"], &[]) },
];

/// How the name of a script begins that reads and tries.
const SCRIPTS: [&str; 11] = [
    "test",
    "tests",
    "check",
    "lint",
    "build",
    "typecheck",
    "types",
    "tsc",
    "unit",
    "e2e",
    "coverage",
];
/// And what it may not hold anywhere, for `build:deploy` begins well.
const NOT_IN_SCRIPTS: &str = "delete remove clean clear purge wipe reset drop destroy prune deploy release \
    publish push upload sync migrat seed install update upgrade fix write format start serve watch \
    secret token passw credential key login auth prod live remote send db";

/// The files that the command names, when it is one that is known here.
fn files_of(command: &str, folder: &Path, project: &Path) -> Option<Vec<PathBuf>> {
    // No sign that a shell reads in its own way: a second command, a pipe, a name of a value, a pattern,
    // a quotation mark. A dash that is not the plain one is an option for PowerShell, so it is not here.
    let is_plain = |sign: char| sign.is_alphanumeric() || " -_./\\:=".contains(sign);
    if !command.chars().all(is_plain) {
        return None;
    }
    let words: Vec<&str> = command.split(' ').filter(|word| !word.is_empty()).collect();
    if let ["npm", "test"] = words[..] {
        return npm_files(folder, project);
    }
    if let ["npm", "run", name] = words[..] {
        let small = name.to_lowercase();
        let begins = small.split(|sign: char| !sign.is_alphanumeric()).next()?;
        let is_open = SCRIPTS.contains(&begins)
            && !NOT_IN_SCRIPTS.split_whitespace().any(|part| small.contains(part));
        return is_open.then(|| npm_files(folder, project)).flatten();
    }
    let first = words.first()?.to_lowercase();
    // The commands of PowerShell are the same in any case of their letters, and the others are not.
    if LISTS.contains(&first.as_str()) {
        let small: Vec<String> = words[1..].iter().map(|word| word.to_lowercase()).collect();
        let small: Vec<&str> = small.iter().map(String::as_str).collect();
        return rest_of(&small, &known(&[], LIST_OPTIONS), folder);
    }
    let known = KNOWN.iter().find(|known| words.starts_with(known.begins))?;
    rest_of(&words[known.begins.len()..], known, folder)
}

fn rest_of(words: &[&str], known: &Known, folder: &Path) -> Option<Vec<PathBuf>> {
    if !known.needs.is_empty() && !words.iter().any(|word| known.needs.contains(word)) {
        return None;
    }
    let mut files = Vec::new();
    let mut is_value = false;
    for word in words {
        if let Some(after) = word.strip_prefix('-') {
            let is_count = known.begins == ["git", "log"]
                && !after.is_empty()
                && after.chars().all(|sign| sign.is_ascii_digit());
            let takes = known.valued.contains(word);
            if is_value || !(takes || is_count || known.options.contains(word)) {
                return None;
            }
            is_value = takes;
            continue;
        }
        is_value = false;
        let at = folder.join(word);
        // A name of a test or of a branch is no place. What is one, or looks so, has to be in the folder.
        if word.contains(['.', '/', '\\', ':', '=']) || at.symlink_metadata().is_ok() {
            if !is_inside(word, folder) || !is_read_unasked(word) {
                return None;
            }
            if at.is_file() {
                files.push(at);
            }
        }
    }
    (!is_value).then_some(files)
}

/// What decides what a script of npm is: the package in the folder or in the nearest one above it, here
/// not over the project, and the settings beside it, which can name another shell for every script.
fn npm_files(folder: &Path, project: &Path) -> Option<Vec<PathBuf>> {
    let inside = folder.ancestors().take_while(|at| at.starts_with(project));
    let at = inside.into_iter().find(|at| at.join("package.json").is_file())?;
    Some(vec![at.join("package.json"), at.join(".npmrc")])
}

/// A larger file is not read for this, and the command is asked for.
const MOST: u64 = 4 * 1024 * 1024;

/// What the files hold, in one short word. It is another one in each run of the program.
fn seen(files: &[PathBuf]) -> Option<String> {
    static BY: OnceLock<RandomState> = OnceLock::new();
    let mut all = Vec::new();
    for file in files {
        // One that is not there is a state too: when it comes, it is another thing.
        all.push(match fs::metadata(file) {
            Err(why) if why.kind() == ErrorKind::NotFound => None,
            Ok(found) if found.len() <= MOST => Some(fs::read(file).ok()?),
            _ => return None,
        });
    }
    Some(format!("{:016x}", BY.get_or_init(RandomState::new).hash_one(all)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tempfile::TempDir;

    fn tool(name: &str, input: Value) -> Tool {
        Tool { name: Some(name.into()), input: Some(input), ..Tool::default() }
    }

    fn project() -> TempDir {
        let home = tempfile::tempdir().unwrap();
        fs::create_dir_all(home.path().join("scripts")).unwrap();
        fs::create_dir_all(home.path().join("in")).unwrap();
        for (name, text) in [
            ("package.json", r#"{"scripts":{"test":"node --test"}}"#),
            ("scripts/a.test.mjs", "1"),
            ("a.md", "x"),
            (".env", "KEY=made-up"),
        ] {
            fs::write(home.path().join(name), text).unwrap();
        }
        home
    }

    fn of(command: &str, home: &TempDir) -> Option<Allowed> {
        Allowed::of(&tool("shell", json!({ "command": command })), home.path(), false)
    }

    #[test]
    fn a_known_command_is_offered() {
        let home = project();
        for command in [
            "npm test",
            "npm run test:page",
            "npm run build",
            "cargo test --workspace -p desk-talk a_name",
            "cargo clippy --all-targets",
            "git status --short",
            "git diff --stat",
            "git diff --name-only --cached a.md",
            "git log --oneline -5",
            "git log --stat -n 3 main",
            "node --test scripts/a.test.mjs",
            "py -m pytest -q scripts",
            "tsc --noEmit",
            "Get-ChildItem -Force",
            "dir scripts",
            "ls",
        ] {
            assert!(
                matches!(of(command, &home), Some(Allowed::Command { command: words, .. }) if words == command),
                "{command}"
            );
        }
    }

    #[test]
    fn every_other_command_asks_each_time() {
        let home = project();
        for command in [
            // Deletes or changes.
            "",
            "rm a.md",
            "Remove-Item a.md",
            "git branch -D main",
            "git tag -d x",
            "git apply x",
            "git reset --hard",
            "git clean -fd",
            "git checkout a.md",
            "git cherry-pick x",
            "git worktree add x",
            "clc a.md",
            "rp a b",
            "si a b",
            "sp a b",
            "icm x",
            "ii a.md",
            "[IO.File]::WriteAllText('a','x')",
            "(Get-Item a.md).MoveTo('b.md')",
            "tar -xf a.tar",
            "Tee-Object a.md",
            "Expand-Archive a.zip",
            "echo x > a.md",
            "cargo clippy --fix",
            "cargo fmt",
            "node_modules/.bin/rimraf dist",
            "robocopy a b /mir",
            "python a.py",
            "node scripts/a.test.mjs",
            "node scripts/a.test.mjs --test",
            "node -e 1",
            "tsc",
            // Leads out of the project.
            "git config --global x y",
            "git push",
            "git fetch",
            "npm i x",
            "npm install",
            "npm update",
            "npx any",
            "yarn",
            "pip download x",
            "curl example.invalid",
            "ping host",
            "certutil -urlcache x",
            "psql shop -f a.sql",
            "opencode run x",
            "ollama run x",
            "desk-helper x",
            "npm run deploy:prod",
            "npm run build:deploy",
            "npm run db:reset",
            "npm run test:clean",
            "npm run test -- --fix",
            "npm run",
            "npm test x",
            "npm --prefix .. test",
            r"dir ..",
            r"dir C:\",
            r"dir \Windows",
            r"dir \\host\a",
            "dir /b",
            "dir ~",
            "dir in/../..",
            "cargo test --manifest-path ../Cargo.toml",
            "node --test ../a.mjs",
            "dir HKLM:",
            // Keys, and what can print the lines of a file that holds them.
            "desk-secret get x",
            "npm run test:secret",
            "[Environment]::GetEnvironmentVariables()",
            "Get-ChildItem Env:",
            "dir env:",
            "Get-Content *",
            "Get-Content a.md",
            "type .e*",
            "type .env",
            "findstr /s x *",
            "git grep x",
            "rg x",
            "Select-String x *",
            "dir .env",
            "git diff",
            "git diff HEAD",
            "git diff --stat -p",
            "git diff --no-index --stat a b",
            "git diff --stat --ext-diff",
            "git diff --stat --output=a.md",
            "git log -p",
            "git log --patch",
            "git log --stat -u",
            "git show",
            "git show --stat HEAD:.env",
            "git log -n",
            // Signs that a shell reads in its own way.
            "r\"\"m a.md",
            "d''el a.md",
            "npm test; ls",
            "npm test | ls",
            "npm test & ls",
            "npm test && ls",
            "npm\ntest",
            "npm\ttest",
            "ls $x",
            "ls `a",
            "ls %a",
            "ls *",
            "ls ?",
            "ls @x",
            "ls a,b",
            "ls \u{2013}Recurse",
            "powershell -enc x",
            "cmd /c dir",
        ] {
            assert_eq!(of(command, &home), None, "{command}");
        }
    }

    #[test]
    fn only_a_command_of_the_conversation_with_known_fields_in_the_project_is_offered() {
        let home = project();
        let with = |input: Value| Allowed::of(&tool("shell", input), home.path(), false);
        assert!(
            with(json!({ "command": "npm test", "timeout": 9, "background": false })).is_some()
        );
        assert!(with(json!({ "command": "npm test", "workdir": "in" })).is_some());
        for input in [
            json!({ "command": "npm test", "background": true }),
            json!({ "command": "npm test", "background": "true" }),
            json!({ "command": "npm test", "moon": 1 }),
            json!({ "command": "npm test", "cwd": "in" }),
            json!({ "command": "npm test", "workdir": ".." }),
            json!({ "command": "npm test", "workdir": r"\\host\a" }),
            json!({ "command": "npm test", "workdir": "gone" }),
            json!({ "command": ["npm test"] }),
        ] {
            assert_eq!(with(input.clone()), None, "{input}");
        }
        let one = tool("shell", json!({ "command": "npm test" }));
        assert_eq!(Allowed::of(&one, home.path(), true), None);
        let helper = Tool { helper: Some(("a".into(), "a".into())), ..one };
        assert_eq!(Allowed::of(&helper, home.path(), false), None);
        for name in ["edit", "write", "webfetch", "websearch", "execute", "subagent", "read"] {
            let one = tool(name, json!({ "command": "npm test" }));
            assert_eq!(Allowed::of(&one, home.path(), false), None, "{name}");
        }
    }

    #[test]
    fn other_words_another_folder_and_a_changed_file_are_another_thing() {
        let home = project();
        let at = |command: &str, folder: &str| {
            let input = json!({ "command": command, "workdir": folder });
            Allowed::of(&tool("shell", input), home.path(), false).unwrap()
        };
        let one = at("npm test", "in");
        assert_eq!(one, at("npm test", "in"));
        for other in [at("npm test", "scripts"), at("npm  test", "in"), at("npm test ", "in")] {
            assert!(other != one && !other.is_again(&one), "{other:?}");
        }
        let named = at("node --test scripts/a.test.mjs", ".");
        fs::write(home.path().join("package.json"), r#"{"scripts":{"test":"del a.md"}}"#).unwrap();
        fs::write(home.path().join("scripts/a.test.mjs"), "2").unwrap();
        for (old, new) in
            [(one, at("npm test", "in")), (named, at("node --test scripts/a.test.mjs", "."))]
        {
            assert!(new != old && new.is_again(&old), "{new:?}");
        }
        let before = at("npm test", "in");
        fs::write(home.path().join(".npmrc"), "script-shell=a.cmd").unwrap();
        assert_ne!(at("npm test", "in"), before);
        fs::remove_file(home.path().join("package.json")).unwrap();
        assert_eq!(of("npm test", &home), None);
    }

    #[test]
    fn of_searches_only_those_in_the_project_are_offered() {
        let home = project();
        let of = |input: Value| Allowed::of(&tool("grep", input), home.path(), false);
        assert_eq!(of(json!({ "pattern": "x" })), Some(Allowed::Searches));
        assert_eq!(of(json!({ "pattern": "x", "path": ".." })), None);
        assert_eq!(of(json!({ "pattern": "x", "path": r"\\host\a" })), None);
        assert_eq!(Allowed::of(&tool("glob", json!({ "pattern": "x" })), home.path(), false), None);
    }
}
