//! The rules for the real programs, tried on stand-ins that Windows really starts: found
//! through the files npm makes, asked for a version, and started as described.

use desk_core::error::DeskError;
use desk_core::profile::{Client, four_logins};
use desk_core::programs::{Installed, Version, Versions, find, look};
use desk_core::report::ClientReport;
use desk_core::start::{Conversation, Way, describe};
use desk_core::store::Store;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Place {
    _all: tempfile::TempDir,
    npm: PathBuf,
    store: Store,
    project: PathBuf,
}

fn place() -> Place {
    let all = tempfile::tempdir().unwrap();
    let make = |name: &str| {
        let folder = all.path().join(name);
        fs::create_dir(&folder).unwrap();
        folder
    };
    let (npm, project) = (make("Моите програми"), make("Проект с интервали"));
    let store = Store {
        root: make("данни"),
    };
    store.prepare(&four_logins()).unwrap();
    Place {
        _all: all,
        npm,
        store,
        project,
    }
}

impl Place {
    /// PATH of the stand-ins first, then the real one: Node is found there.
    fn path(&self) -> OsString {
        let real = std::env::var_os("PATH").unwrap();
        let first = std::iter::once(self.npm.clone());
        std::env::join_paths(first.chain(std::env::split_paths(&real))).unwrap()
    }

    fn claude(&self) -> Installed {
        let exe = self.npm.join(r"node_modules\claude\bin\claude.exe");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::copy(env!("CARGO_BIN_EXE_desk-test-client"), &exe).unwrap();
        let text = "@ECHO off\r\n\"%dp0%\\node_modules\\claude\\bin\\claude.exe\"   %*\r\n";
        fs::write(self.npm.join("claude.cmd"), text).unwrap();
        find(Client::ClaudeCode, &self.path()).unwrap()
    }

    fn codex(&self, script: &str) -> Installed {
        fs::write(self.npm.join("codex.js"), script).unwrap();
        let text = "@ECHO off\r\nSET \"_prog=node\"\r\n\"%_prog%\"  \"%dp0%\\codex.js\" %*\r\n";
        fs::write(self.npm.join("codex.cmd"), text).unwrap();
        find(Client::Codex, &self.path()).unwrap()
    }
}

/// What this process has, and variables that must not reach a program.
fn parent() -> Vec<(OsString, OsString)> {
    let made_up = [
        "ANTHROPIC_API_KEY",
        "ANTHROPIC_PROFILE",
        "CLAUDE_CODE_CHILD_SESSION",
        "OPENAI_API_KEY",
        "OLLAMA_HOST",
    ];
    std::env::vars_os()
        .chain(made_up.map(|n| (n.into(), "made-up".into())))
        .collect()
}

#[test]
fn a_program_behind_a_command_file_says_its_version() {
    let p = place();
    let asked = p.claude().ask_version(&p.store, parent()).unwrap();
    assert_eq!(asked.version, Version(9, 8, 7));
    assert!(asked.at_ms > 1_700_000_000_000);
}

#[test]
fn a_script_is_run_by_node_and_asked_away_from_the_profiles() {
    let p = place();
    let script = r#"
        const home = process.env.CODEX_HOME;
        const seen = Object.keys(process.env).filter((n) => /^(CLAUDE|ANTHROPIC|OPENAI|OLLAMA)/i.test(n));
        const good = process.argv[2] === "--version" && home.endsWith("version-check\\codex") && !seen.length;
        console.log(good ? "codex-cli 1.2.3" : "wrong");
    "#;
    let codex = p.codex(script);
    let asked = codex.ask_version(&p.store, parent()).unwrap();
    assert_eq!(asked.version, Version(1, 2, 3));
}

#[test]
fn a_program_that_fails_or_says_something_else_has_no_version() {
    let p = place();
    for script in ["console.log('hello')", "process.exit(3)"] {
        assert_eq!(
            p.codex(script).ask_version(&p.store, parent()),
            Err(DeskError::VersionNotUnderstood("Codex"))
        );
    }
}

#[test]
fn a_look_before_a_session_tells_a_problem_from_a_warning() {
    let p = place();
    let versions = Versions::default();
    let only_ours = p.npm.clone().into_os_string();
    let seen = look(
        Client::ClaudeCode,
        &only_ours,
        &p.store,
        parent(),
        &versions,
    );
    assert_eq!(seen.version, None);
    assert_eq!(
        seen.problem.unwrap(),
        "Claude Code не е намерен на този компютър."
    );

    p.claude();
    let seen = look(
        Client::ClaudeCode,
        &only_ours,
        &p.store,
        parent(),
        &versions,
    );
    assert_eq!(seen.version.unwrap(), "9.8.7");
    assert_eq!(seen.problem, None);
    // A newer one is no warning. What was tried is named beside it.
    assert_eq!(
        (seen.warning, seen.tried.unwrap()),
        (None, "2.1.358".into())
    );

    p.codex("console.log('codex-cli 0.180.0')");
    let seen = look(Client::Codex, &p.path(), &p.store, parent(), &versions);
    assert_eq!(seen.version.unwrap(), "0.180.0");
    assert_eq!((seen.problem, seen.warning, seen.tried), (None, None, None));

    // It is there, so a session can be made, although it does not say its version.
    p.codex("process.exit(3)");
    let seen = look(Client::Codex, &p.path(), &p.store, parent(), &versions);
    assert_eq!((seen.version, seen.problem), (None, None));
    assert_eq!(seen.warning.unwrap(), "Codex не каза коя версия е.");
}

/// Each start of it is a line more in a file beside it.
const COUNTED: &str = r#"
    require("node:fs").appendFileSync(__dirname + "/starts.txt", "x");
    console.log("codex-cli 0.180.0");
"#;

#[test]
fn a_version_is_asked_once_until_the_program_is_another() {
    let p = place();
    let versions = Versions::default();
    let starts = || fs::read_to_string(p.npm.join("starts.txt")).map_or(0, |t| t.len());
    let codex = p.codex(COUNTED);
    assert_eq!(versions.known(&codex), None);
    assert_eq!(starts(), 0, "what is known is known without a start");
    for _ in 0..3 {
        assert_eq!(
            versions.of(&codex, &p.store, parent()),
            Ok(Version(0, 180, 0))
        );
    }
    assert_eq!(
        (starts(), versions.known(&codex)),
        (1, Some(Version(0, 180, 0)))
    );
    // Updated in its place, while the window is open.
    p.codex(&COUNTED.replace("0.180.0", "0.181.10"));
    assert_eq!(versions.known(&codex), None);
    let seen = look(Client::Codex, &p.path(), &p.store, parent(), &versions);
    assert_eq!(
        (starts(), seen.version.as_deref()),
        (2, Some("0.181.10")),
        "{seen:?}"
    );
}

/// An answer that was not understood is asked for again: it may have been of a moment.
#[test]
fn no_version_is_not_remembered() {
    let p = place();
    let versions = Versions::default();
    let broken = p.codex("process.exit(3)");
    assert!(versions.of(&broken, &p.store, parent()).is_err());
    assert_eq!(versions.known(&broken), None);
}

#[test]
fn a_program_started_as_described_sees_its_own_profile_and_the_project() {
    let p = place();
    let claude = p.claude();
    for profile in four_logins().iter().take(2) {
        let s = describe(
            &p.store,
            profile,
            &claude,
            &p.project,
            Way::Terminal,
            &Conversation::New,
            parent(),
        )
        .unwrap();
        let answer = Command::new(&s.program)
            .args(&s.arguments)
            .current_dir(&s.folder)
            .env_clear()
            .envs(s.variables)
            .output()
            .unwrap();
        let seen: ClientReport = serde_json::from_slice(&answer.stdout).unwrap();
        assert!(seen.working_folder.ends_with("Проект с интервали"));
        assert_eq!(
            seen.family_names,
            ["ANTHROPIC_CONFIG_DIR", "CLAUDE_CONFIG_DIR"]
        );
        let folder = Path::new(&seen.profile_variables[0].folder);
        assert!(folder.ends_with(&profile.id));
        assert!(seen.profile_variables[0].marker.is_some());
    }
}

#[test]
fn arguments_reach_a_script_as_they_were_given() {
    let p = place();
    let codex = p.codex("console.log(JSON.stringify(process.argv.slice(2)))");
    let id = "0199f3a2-7c11-7d02-9b1e-5a3c2f7e8d10";
    let back = Conversation::Return(id.into());
    let s = describe(
        &p.store,
        &four_logins()[2],
        &codex,
        &p.project,
        Way::Terminal,
        &back,
        parent(),
    )
    .unwrap();
    let answer = Command::new(&s.program)
        .args(&s.arguments)
        .output()
        .unwrap();
    let seen: Vec<String> = serde_json::from_slice(&answer.stdout).unwrap();
    let folder = s.folder.to_str().unwrap();
    assert_eq!(seen[..2], ["resume", "--no-daemon"]);
    assert!(seen.contains(&"approvals_reviewer=user".to_string()));
    assert_eq!(seen[seen.len() - 3..], ["--cd", folder, id]);
}
