//! The test client. It stands in for Claude Code and Codex: it says which folder and
//! which profile it sees. Without a terminal it prints an empty line when it is up and, when its
//! input is closed, one JSON object; in a terminal it
//! prints the same in short lines and waits for words such as `echo <text>` or `exit <code>`.
//! It changes nothing but who is logged in with it, when it is told to: see `account.rs`.
//!
//! Given `--settings`, it tells its events as Claude Code does, each at a word typed into it,
//! or some seconds later with `after <seconds> <word>`: see `events.rs`.
//!
//! At `propose`, `faults` and `result` it answers as a session of the tasks: see `answers.rs`.
//!
//! Started as `claude auth login` or `codex login` it is only a login: it waits for a name
//! instead of a page in the browser, and ends when somebody is logged in.
//!
//! In a terminal, with a file `received.txt` in the folder of its account, it is a program
//! that understands a paste, as Claude Code and Codex do: see `paste.rs`. It obeys the same
//! words there.
//!
//! With a file `no-conversation.txt` in the folder of its account it cannot return to a
//! conversation: it says so and ends with 1.
//!
//! Under the name `git.exe` it writes down what is asked of Git and lets the real one answer: see
//! `git.rs`.
//!
//! Asked as `codex app-server generate-json-schema` it describes itself by the words of `codex.describes`.
//! Started as `codex app-server` it gives the place to the stand-in of the library
//! `desk-codex`, `desk-codex-stand-in.exe` beside it, which plays that server. Under the name
//! `desk-claude-stand-in.exe` it gives it to that of `desk-claude`: see `claude.rs`.

mod account;
mod answers;
mod claude;
mod events;
mod git;
mod paste;

use desk_core::report::{ClientReport, MARKER_FILE, ProfileVariable};
use std::io::{BufRead, IsTerminal, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use uuid::Uuid;

/// Written here again on purpose, and not taken from `desk_core`: a family that the
/// launcher forgot would then be seen by the client.
const FAMILIES: [&str; 5] = ["CLAUDE", "ANTHROPIC", "CODEX", "OPENAI", "OLLAMA"];
const PROFILE_VARIABLES: [&str; 2] = ["CLAUDE_CONFIG_DIR", "CODEX_HOME"];

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
}

fn marker(folder: &Path) -> Option<String> {
    let text = std::fs::read_to_string(folder.join(MARKER_FILE)).ok()?;
    Some(text.trim().chars().take(80).collect())
}

/// The answer to `--version` in place of a real program, for the tests. In the place of Codex it is
/// the checked one, else each new session with it would begin in a terminal; a trial that wants
/// another writes it in `codex.version` beside the program.
fn version() -> String {
    let own = std::env::current_exe().unwrap_or_default();
    if own.file_stem().is_none_or(|name| name != "codex") {
        return "9.8.7 (test client)".into();
    }
    let given = std::fs::read_to_string(own.with_extension("version"));
    format!("codex-cli {}", given.as_deref().unwrap_or("0.180.0").trim())
}

/// The names, sorted, that say something about an account or an update. Never a value.
fn family_names() -> Vec<String> {
    let mut names: Vec<String> = std::env::vars_os()
        .map(|(name, _)| name.to_string_lossy().into_owned())
        .filter(|name| {
            let name = name.to_ascii_uppercase();
            FAMILIES.iter().any(|f| name.starts_with(f))
        })
        .collect();
    names.sort();
    names
}

fn profile_variables() -> Vec<ProfileVariable> {
    let seen = PROFILE_VARIABLES.iter().filter_map(|name| {
        let folder = std::env::var_os(name)?;
        Some(ProfileVariable {
            name: name.to_string(),
            marker: marker(Path::new(&folder)),
            folder: folder.to_string_lossy().into_owned(),
        })
    });
    seen.collect()
}

const STAND_IN: &str = "desk-codex-stand-in.exe";

/// The stand-in plays the server; its modes are the words of `stand-in.txt` in the folder of
/// the account. It names each new conversation `conversation-1`. The real Codex gives a UUID,
/// and Project Desk returns to nothing else, so here a new one is opened as one that is
/// already there under a UUID, and empty. A turn that is one word of `answers.rs` becomes its
/// play `say`, which repeats what is written here into `say.jsonl`.
fn as_server() -> Result<(), Box<dyn std::error::Error>> {
    let home = std::env::var_os("CODEX_HOME").ok_or("CODEX_HOME is not set")?;
    let home = Path::new(&home);
    let words = std::fs::read_to_string(home.join("stand-in.txt")).unwrap_or_default();
    let mut server = Command::new(std::env::current_exe()?.with_file_name(STAND_IN))
        .args(words.split_whitespace())
        // What stands before `app-server`, and it too: the stand-in writes down how it was started.
        .args(std::env::args_os().skip(1))
        .stdin(Stdio::piped())
        .spawn()?;
    let mut to_server = server.stdin.take().ok_or("the stand-in has no input")?;
    // When it ends by itself, so does this one, with the same code.
    let end = std::thread::spawn(move || -> () {
        let code = server.wait().ok().and_then(|end| end.code());
        std::process::exit(code.unwrap_or(1))
    });
    let mut turns = 0;
    for line in std::io::stdin().lock().lines() {
        let mut line = line?;
        let mut message: serde_json::Value = serde_json::from_str(&line)?;
        if message["method"] == "turn/start" {
            // The stand-in counts them the same way.
            turns += 1;
            let text = &message["params"]["input"][0]["text"];
            if let Some(answer) = text.as_str().map(str::trim).and_then(answers::answer) {
                let item =
                    serde_json::json!({ "type": "agentMessage", "id": "answer-1", "text": answer });
                let told = serde_json::json!({ "method": "item/completed", "emittedAtMs": 1, "params": {
                    "threadId": message["params"]["threadId"], "turnId": format!("turn-{turns}"), "item": item, "completedAtMs": 1 } });
                std::fs::write(home.join("say.jsonl"), format!("{told}\n"))?;
                message["params"]["input"][0]["text"] = "say".into();
                line = message.to_string();
            }
        }
        if message["method"] == "thread/start" {
            let id = Uuid::new_v4().to_string();
            std::fs::write(home.join(&id).with_extension("json"), "[]")?;
            message["method"] = "thread/resume".into();
            message["params"]["threadId"] = id.into();
            line = message.to_string();
        }
        writeln!(to_server, "{line}")?;
        to_server.flush()?;
    }
    drop(to_server);
    end.join()
        .map_err(|_| "the stand-in was not waited for".into())
}

/// The login alone. Whoever is typed is logged in; Ctrl+C or anything unknown is no login.
fn only_a_login() -> Result<(), Box<dyn std::error::Error>> {
    println!("[login only]");
    for v in profile_variables() {
        println!("[{}]", v.marker.unwrap_or_default());
    }
    println!("Кой влиза?");
    let mut who = String::new();
    std::io::stdin().read_line(&mut who)?;
    println!("<login {}>", account::log_in(who.trim())?);
    Ok(())
}

fn in_a_terminal() -> std::io::Result<()> {
    let working = std::env::current_dir()?;
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let mut events = events::Events::of(&arguments);
    println!("[ready]");
    println!("[{}]", events::without_settings(&arguments).join(" "));
    println!("[{}]", working.file_name().unwrap_or_default().display());
    for v in profile_variables() {
        println!("[{}]", v.marker.unwrap_or_default());
    }
    println!("[{}]", family_names().join(" "));
    println!(
        "[updates off: {}]",
        ["DISABLE_UPDATES", "DISABLE_AUTOUPDATER"]
            .iter()
            .all(|name| std::env::var_os(name).is_some())
    );
    println!("[events: {}]", events.count());
    let home = PROFILE_VARIABLES.iter().find_map(std::env::var_os);
    if let Some(record) = home.map(|h| Path::new(&h).join(paste::RECORD))
        && record.exists()
    {
        return paste::run(&record, |line| obey(line, &mut events));
    }
    for line in std::io::stdin().lock().lines() {
        obey(&line?, &mut events)?;
    }
    Ok(())
}

/// In the folder of the account: it has no earlier conversation any more.
const FORGOT: &str = "no-conversation.txt";

/// The conversation that cannot be continued, in the words of Claude Code (errors on
/// code.claude.com, read on 2026-12-28).
fn forgotten(arguments: &[String]) -> Option<String> {
    let home = std::env::var_os("CLAUDE_CONFIG_DIR")?;
    let at = arguments.iter().position(|a| a == "--resume")?;
    let number = arguments.get(at + 1)?;
    let gone = Path::new(&home).join(FORGOT).exists();
    gone.then(|| format!("No conversation found with session ID: {number}"))
}

/// One line that the user has typed.
fn obey(line: &str, events: &mut events::Events) -> std::io::Result<()> {
    match line.split_once(' ').unwrap_or((line.trim(), "")) {
        ("echo", text) => println!("<{text}>"),
        // A program that goes on writing while the user is elsewhere.
        ("count", to) => {
            for n in 1..=to.trim().parse().unwrap_or(0) {
                println!("<count {n}>");
                std::thread::sleep(Duration::from_millis(100));
            }
        }
        // A long text at once, as after hours of work.
        ("rows", to) => {
            for n in 1..=to.trim().parse().unwrap_or(0) {
                println!("{n:05} Папката „Снимки“ е подредена по години и по месеци, без загуби.");
            }
            println!("<rows {to}>");
        }
        // `limits bash 42 12`: what a real one gives its status line after an answer.
        ("limits", rest) => {
            let mut rest = rest.split_whitespace();
            let mut next = || rest.next().unwrap_or("-");
            let (shell, used) = (next(), [next(), next()]);
            match events.status_line(shell, used)? {
                Some(said) => println!("<limits told [{said}]>"),
                None => println!("<limits: no status line>"),
            }
        }
        ("login", who) => match account::log_in(who.trim()) {
            Ok(who) => println!("<login {who}>"),
            Err(why) => println!("<{why}>"),
        },
        ("exit", code) => {
            let code = code.trim().parse().unwrap_or(1);
            // The real one says goodbye when the user ends it, and not when it falls.
            if code == 0 {
                events.play("bye")?;
            }
            std::process::exit(code)
        }
        // Nobody waits for it: the window ends it.
        #[allow(clippy::zombie_processes)]
        ("child", _) => {
            Command::new(std::env::current_exe()?)
                .arg("--sleep")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .spawn()?;
            println!("<child>");
        }
        // Writes a file as a tool of Claude Code would, and tells it.
        ("writes", file) => {
            std::fs::write(file, "Докъде съм: измислен запис.\n")?;
            events.wrote(file)?;
            println!("<writes {file}>");
        }
        // So that something happens in a session while the user looks at another one.
        ("after", rest) => {
            let (seconds, word) = rest.trim().split_once(' ').unwrap_or((rest, ""));
            println!("<after>");
            std::thread::sleep(Duration::from_secs(seconds.parse().unwrap_or(0)));
            tell(events, word.trim())?;
        }
        (word, _) => tell(events, word.trim())?,
    }
    Ok(())
}

fn tell(events: &mut events::Events, word: &str) -> std::io::Result<()> {
    if let Some(answer) = answers::answer(word) {
        events.play("work")?;
        println!("{}", answers::in_a_terminal(&answer));
        events.play("done")?;
        return Ok(());
    }
    match events.play(word)? {
        Some(at) => println!("<{word} {at}>"),
        None => println!("<?>"),
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if git::is_asked() {
        std::process::exit(git::pass_on()?);
    }
    if claude::is_asked() {
        std::process::exit(claude::play()?);
    }
    if std::env::args_os().nth(1).is_some_and(|a| a == "--version") {
        println!("{}", version());
        return Ok(());
    }
    if std::env::args_os().nth(1).is_some_and(|a| a == "--sleep") {
        std::thread::sleep(Duration::from_secs(60));
        return Ok(());
    }
    let given: Vec<_> = std::env::args().skip(1).collect();
    if given == ["auth", "status", "--json"] {
        let (answer, code) = account::status(&family_names());
        println!("{answer}");
        std::process::exit(code);
    }
    if given == ["auth", "login"] || given == ["login"] {
        return only_a_login();
    }
    if let [first, who] = &given[..]
        && first == "--log-in"
    {
        println!("{}", account::log_in(who)?);
        return Ok(());
    }
    if std::env::args_os().any(|a| a == "generate-json-schema") {
        // What it says of itself stands beside it, one word on a line, as `codex.version` does.
        let beside = std::env::current_exe()?.with_file_name("codex.describes");
        let words = std::fs::read_to_string(beside).unwrap_or_default();
        let done = Command::new(std::env::current_exe()?.with_file_name(STAND_IN))
            .args(words.lines())
            .args(std::env::args_os().skip(1))
            .status()?;
        std::process::exit(done.code().unwrap_or(1));
    }
    if std::env::args_os()
        .next_back()
        .is_some_and(|a| a == "app-server")
    {
        return as_server();
    }
    if std::io::stdin().is_terminal() {
        if let Some(why) = forgotten(&given) {
            eprintln!("{why}");
            std::process::exit(1);
        }
        return Ok(in_a_terminal()?);
    }
    let started_ms = now_ms();
    let working = std::env::current_dir()?;

    // An empty line says that it is up. Then it stays until whoever started it closes its input, so
    // that all that were started together are up at one moment. Without an input it goes on at once.
    println!();
    std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink())?;
    let report = ClientReport {
        working_marker: marker(&working),
        working_folder: working.to_string_lossy().into_owned(),
        profile_variables: profile_variables(),
        family_names: family_names(),
        started_ms,
        ended_ms: now_ms(),
    };
    println!("{}", serde_json::to_string(&report)?);
    Ok(())
}
