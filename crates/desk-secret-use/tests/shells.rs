//! A session does not start `desk-secret` itself: a shell stands between. Here with the real ones of
//! this computer.
mod common;

use common::{COMMAND, DESK_SECRET, KEY, desk};
use desk_secret_use::Answer;
use serde_json::json;
use std::path::{Path, PathBuf};

fn there(places: &[&str]) -> Option<PathBuf> {
    let found = places.iter().map(PathBuf::from).find(|p| p.is_file());
    if found.is_none() {
        println!("NOT CHECKED: none of {places:?} is installed");
    }
    found
}

/// Asks through a shell: by the Cyrillic name, by the number, and with a code at the end.
fn asks_through(shell: &Path, options: &[&str], by_name: &str, by_number: &str) {
    let desk = desk();
    let number = desk.secret("Ключ за магазина", KEY, 1);
    let talk = desk.session("А", 1);
    desk.person.will_say(&[Answer::Once; 2]);
    let own = Path::new(DESK_SECRET);
    let run = |text: &str| {
        let text = text.replace("NUMBER", &number.to_string()).replace("COMMAND", COMMAND);
        let arguments: Vec<&str> = options.iter().copied().chain([text.as_str()]).collect();
        let order = json!({ "program": shell, "arguments": arguments,
            "variables": { "PATH": format!("{};{}", std::env::var("PATH").unwrap(), own.parent().unwrap().display()) } });
        talk.result(talk.order(order))
    };
    let done = run(by_name);
    assert_eq!((done.code, done.output.trim_end()), (0, r#"["a b","ш"]"#), "{done:?}");
    assert_eq!(desk.person.question(0).secrets[0].number, number);
    let done = run(by_number);
    assert_eq!(done.code, 9, "{done:?}");
}

#[test]
fn through_git_bash() {
    let Some(bash) = there(&[r"C:\Program Files\Git\bin\bash.exe"]) else { return };
    asks_through(
        &bash,
        &["-c"],
        r#"desk-secret run --as K="Ключ за магазина" -- COMMAND arguments "a b" "ш""#,
        r#"desk-secret run --as K=NUMBER -- COMMAND exit 9"#,
    );
}

#[test]
fn through_windows_powershell() {
    let Some(shell) = there(&[r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe"]) else {
        return;
    };
    asks_through(
        &shell,
        &["-NoProfile", "-Command"],
        // What comes out goes through the letters of the console, so the two are put back here.
        r#"[Console]::OutputEncoding = [Text.UTF8Encoding]::new(); desk-secret run --as K="Ключ за магазина" -- COMMAND arguments "a b" "ш""#,
        r#"desk-secret run --as K=NUMBER -- COMMAND exit 9; exit $LASTEXITCODE"#,
    );
}

#[test]
fn through_cmd() {
    let Some(shell) = there(&[r"C:\Windows\System32\cmd.exe"]) else { return };
    // The quotes of `cmd /c` are its own matter, so this one is told by the number only.
    let desk = desk();
    let number = desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    desk.person.will_say(&[Answer::Once]);
    let order = json!({ "program": shell, "arguments":
        ["/d", "/c", DESK_SECRET, "run", "--as", format!("K={number}"), "--", COMMAND, "say", "K"] });
    let done = talk.result(talk.order(order));
    assert!(done.output.starts_with("plain [К]\n") && !done.output.contains(KEY), "{done:?}");
}
