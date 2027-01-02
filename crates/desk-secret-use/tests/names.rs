//! The names in a `.env`, asked through real programs and pipes, from made-up files. What is a name has its tests
//! beside `src/names.rs`.
mod common;

use common::{Desk, KEY, NAMES, desk};
use desk_secret_use::{News, Refusal};
use std::fs;
use std::os::windows::fs::symlink_file;
use std::path::{Path, PathBuf};
use std::process::Command;

const VALUE: &str = "made-up-value-91";
const AFTER: &str =
    "Only what is surely a name is given, never a value. So the list may not be whole.\n";

fn folder(desk: &Desk, number: i64) -> PathBuf {
    desk.project(number).folder.into()
}

fn env(folder: &Path, file: &str, text: &str) {
    let file = folder.join(file);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn told(desk: &Desk) -> Vec<String> {
    let words = |news| match news {
        News::Named { words, .. } => Some(words),
        _ => None,
    };
    desk.person.news().into_iter().filter_map(words).collect()
}

#[test]
fn the_names_come_without_the_values_and_he_is_told_once() {
    let desk = desk();
    let own = folder(&desk, 1);
    env(
        &own,
        ".env",
        &format!("SHOP_URL={VALUE}\n# hidden={VALUE}\nSHOP_KEY=\"{VALUE}\nhidden={VALUE}\"\n"),
    );
    env(&own, "b.env.local", &format!("OTHER={VALUE}"));
    env(&own, ".env.example", "EXAMPLE=1");
    env(&own, "app/server/.env", &format!("PORT={VALUE}"));
    let session = desk.session(NAMES, 1);
    let done = session.run(&["names"]);
    let wanted = format!(".env\n  SHOP_URL\n  SHOP_KEY\nb.env.local\n  OTHER\n{AFTER}");
    assert_eq!((done.output.as_str(), done.code), (wanted.as_str(), 0), "{}", done.errors);
    assert_eq!(session.run(&["names", "."]).output, wanted);
    let words = told(&desk);
    assert_eq!(words.len(), 1, "{words:?}");
    assert!(
        words[0].contains("Сесия names") && words[0].contains(".env, b.env.local"),
        "{words:?}"
    );

    for written in ["app/server", r"app\server\", "./app/SERVER/"] {
        let done = session.run(&["names", written]);
        assert!(done.output.ends_with(&format!("/.env\n  PORT\n{AFTER}")), "{written}: {done:?}");
    }
    let words = told(&desk);
    assert!(words.len() == 2 && words[1].contains("app/server/.env"), "{words:?}");
    assert!(
        words.iter().all(|words| !words.contains("PORT") && !words.contains("SHOP")),
        "{words:?}"
    );
    assert!(desk.person.questions().is_empty() && desk.written().is_empty());
}

#[test]
fn a_session_that_reads_the_file_itself_gets_nothing() {
    let desk = desk();
    env(&folder(&desk, 1), ".env", "SHOP_KEY=1");
    let done = desk.session("А", 1).run(&["names"]);
    assert_eq!((done.output.as_str(), done.code), ("", 125));
    assert!(done.errors.contains(&Refusal::NotForThisSession.to_string()), "{}", done.errors);
    assert!(desk.person.news().is_empty());
}

#[test]
fn nothing_outside_the_project_is_looked_at() {
    let desk = desk();
    let (own, other) = (folder(&desk, 1), folder(&desk, 2));
    env(&other, ".env", "FOREIGN=1");
    fs::create_dir(own.join("д")).unwrap();
    let junction = own.join("връзка");
    let made = Command::new("cmd")
        .args(["/c", "mklink", "/j"])
        .args([&junction, &other])
        .output()
        .unwrap();
    assert!(made.status.success(), "{made:?}");
    let session = desk.session(NAMES, 1);
    let (up, whole) = ("../Проект 2", other.to_str().unwrap());
    for written in [
        up,
        r"д\..\..\Проект 2",
        whole,
        "връзка",
        "няма",
        "д:x",
        r"\\?\C:\Windows",
        r"\\localhost\c$",
    ] {
        let done = session.run(&["names", written]);
        assert_eq!((done.output.as_str(), done.code), ("", 125), "{written}");
        assert!(done.errors.contains("no such folder"), "{written}: {}", done.errors);
    }
    // A second name of the same file.
    fs::hard_link(other.join(".env"), own.join("a.env")).unwrap();
    env(&own, "b.env", &"x".repeat((1 << 20) + 1));
    env(&own, "в.env/file", "HIDDEN=1");
    let mut wanted = "a.env: not read\nb.env: not read\n".to_owned();
    // Needs a right that not every user of Windows has.
    if symlink_file(other.join(".env"), own.join("c.env")).is_ok() {
        wanted += "c.env: not read\n";
    } else {
        println!("NOT CHECKED: a link to a file");
    }
    assert_eq!(session.run(&["names"]).output, wanted + AFTER);
    assert!(told(&desk).is_empty());
    assert!(session.run(&["names", "д"]).output.starts_with("no .env in this folder"));
    fs::remove_dir(junction).unwrap();
}

#[test]
fn a_key_of_his_that_stands_as_a_name_is_left_out() {
    let desk = desk();
    let key = "kept_value_for_a_shop";
    desk.secret("Ключ", key, 2);
    desk.secret("Друг", KEY, 1);
    env(&folder(&desk, 1), ".env", &format!("SHOP=1\n{key}=1\nDB_HOST=1"));
    let done = desk.session(NAMES, 1).run(&["names"]);
    assert_eq!(done.output, format!(".env\n  SHOP\n  DB_HOST\n{AFTER}"));
}

#[test]
fn more_than_one_folder_is_not_understood() {
    let desk = desk();
    let done = desk.session(NAMES, 1).run(&["names", "a", "b"]);
    assert_eq!((done.output.as_str(), done.code), ("", 125));
}
