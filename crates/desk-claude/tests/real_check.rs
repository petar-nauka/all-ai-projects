//! The two real checks, run against the stand-in. The programs themselves are not run here: only
//! the user runs them.

mod common;
#[path = "../examples/common/mod.rs"]
mod real;

use common::{a_folder, a_start, is_gone_soon};
use desk_claude::Conversation;
use std::ffi::OsString;
use std::path::Path;
use std::time::{Duration, Instant};

const LONG: Duration = Duration::from_secs(20);

fn answer(modes: &[&str], longest: Duration) -> (String, common::TempDir) {
    let home = a_folder();
    let mut out = vec![];
    real::answer(&a_start(modes, home.path()), &mut out, longest);
    (String::from_utf8(out).unwrap(), home)
}

fn permission(modes: &[&str]) -> (String, common::TempDir) {
    let home = a_folder();
    let mut out = vec![];
    real::permission(&a_start(modes, home.path()), &mut out, LONG, Duration::from_secs(1));
    (String::from_utf8(out).unwrap(), home)
}

fn sent(home: &Path) -> usize {
    std::fs::read_to_string(home.join("record.jsonl")).unwrap().lines().count()
}

#[test]
fn the_answer_is_shown_part_by_part() {
    let (shown, home) = answer(&[], LONG);
    assert!(shown.starts_with(&format!("Изпратено: {}\n", real::ANSWER)));
    assert!(shown.contains("Claude Code 0.0.0-stand-in, модел stand-in\n"));
    assert_eq!(shown.matches("  част: ").count(), 3);
    assert!(shown.contains("Край на отговора, без грешка.\n"));
    assert!(shown.contains("\"TextPart\": 3") && shown.contains("Неразбрани редове: {}"));
    assert!(shown.ends_with("Край на програмата: Ended(0)\n"));
    // The greeting holds the email of the account.
    assert!(!shown.contains('@'));
    assert_eq!(sent(home.path()), 2);
}

#[test]
fn a_missing_login_a_crash_and_silence_are_said() {
    assert!(answer(&["no-login"], LONG).0.contains("Край с грешка (success): Not logged in"));
    assert!(answer(&["play=fail"], LONG).0.contains("(error_during_execution): it went wrong"));
    assert!(answer(&["play=crash"], LONG).0.contains("код Some(7): something broke"));
    let shown = answer(&["play=silent"], Duration::from_secs(1)).0;
    assert!(shown.contains("Времето изтече") && !shown.contains("Край на отговора"));
}

#[test]
fn a_request_for_permission_is_shown_and_not_answered() {
    let begin = Instant::now();
    let (shown, home) = permission(&["play=allow", "child"]);
    assert!(shown.contains("Дойде искане за разрешение: инструмент Write\n"));
    assert!(shown.contains("Искането още чака: да\n"));
    assert!(shown.contains("Файлът trial.txt е създаден: не\n"));
    assert_eq!(sent(home.path()), 2);
    let child = std::fs::read_to_string(home.path().join("child")).unwrap().parse().unwrap();
    assert!(is_gone_soon(child));
    assert!(begin.elapsed() < Duration::from_secs(15));
}

#[test]
fn without_a_request_it_says_so_and_a_file_is_seen() {
    let (shown, _home) = permission(&[]);
    assert!(shown.contains("Не дойде искане за разрешение.\n"));
    let home = a_folder();
    std::fs::write(home.path().join("trial.txt"), "ready").unwrap();
    let mut out = vec![];
    real::permission(&a_start(&[], home.path()), &mut out, LONG, Duration::ZERO);
    assert!(String::from_utf8(out).unwrap().contains("trial.txt е създаден: ДА\n"));
}

/// A computer that is made up, with an account of Project Desk in a folder of the test.
fn a_computer(place: &Path) -> Vec<(OsString, OsString)> {
    let place = place.to_str().unwrap();
    [
        ("LocalAppData", place),
        ("APPDATA", r"C:\roaming"),
        ("Path", r"C:\bin"),
        ("ANTHROPIC_API_KEY", "a key"),
        ("CLAUDE_CODE_OAUTH_TOKEN", "a token"),
        ("CLAUDE_CONFIG_DIR", r"C:\daily"),
        ("CLAUDECODE", "1"),
        ("SOMETHING", "else"),
    ]
    .map(|(n, v)| (n.into(), v.into()))
    .to_vec()
}

#[test]
fn the_account_is_one_of_project_desk_and_no_key_of_the_computer_goes_with_it() {
    let place = a_folder();
    let data = place.path().join("Project Desk");
    std::fs::create_dir_all(data.join(r"profiles\claude-work")).unwrap();
    let start =
        real::start_for(Some("claude-work"), &a_computer(place.path()), place.path()).unwrap();
    let variables: Vec<_> = start
        .variables
        .iter()
        .map(|(n, v)| (n.to_str().unwrap(), v.to_str().unwrap().to_owned()))
        .collect();
    let path = |p: &Path| p.to_str().unwrap().to_owned();
    assert_eq!(
        variables,
        [
            ("LocalAppData", path(place.path())),
            ("APPDATA", r"C:\roaming".into()),
            ("Path", r"C:\bin".into()),
            ("CLAUDE_CONFIG_DIR", path(&data.join(r"profiles\claude-work"))),
            ("ANTHROPIC_CONFIG_DIR", path(&data.join(r"anthropic\claude-work"))),
            ("DISABLE_UPDATES", "1".into()),
            ("DISABLE_AUTOUPDATER", "1".into()),
        ]
    );
    assert_eq!(
        path(&start.program),
        r"C:\roaming\npm\node_modules\@anthropic-ai\claude-code\bin\claude.exe"
    );
    assert!(matches!(&start.conversation, Conversation::New(n) if n.len() == 36));
}

#[test]
fn without_an_account_nothing_is_started() {
    let place = a_folder();
    let computer = a_computer(place.path());
    for account in [None, Some(""), Some("codex-work"), Some(r"..\claude-work")] {
        let why = real::start_for(account, &computer, place.path()).err().unwrap();
        assert!(why.starts_with("Нищо не е изпратено. Добави"));
    }
    let why = real::start_for(Some("claude-work"), &computer, place.path()).err().unwrap();
    assert!(why.contains("този акаунт го няма"));
}

#[test]
fn a_number_is_new_each_time_and_is_taken_by_the_library() {
    let numbers: std::collections::HashSet<_> = (0..200).map(|_| real::a_number()).collect();
    assert_eq!(numbers.len(), 200);
    let home = a_folder();
    for number in numbers.into_iter().take(3) {
        assert_eq!(&number[14..15], "4");
        let mut start = a_start(&["bad-flag"], home.path());
        start.conversation = Conversation::New(number);
        assert!(desk_claude::Claude::start(&start).is_ok());
    }
}
