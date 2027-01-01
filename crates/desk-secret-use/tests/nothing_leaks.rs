//! Looks for a made-up value in everything that is left: what the session got, what the window was
//! told, what was written down, and every file in the folders and in TEMP.
mod common;

use common::{COMMAND, DESK_SECRET, KEY, OTHER, beats as beats_in, desk_that_waits, until};
use desk_secret_use::Answer;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

/// Half of the value as it is, in the text of Windows and in digits, in small letters.
fn forms(value: &str) -> Vec<Vec<u8>> {
    let half = value.len().div_ceil(2);
    let mut all = Vec::new();
    for piece in value.to_lowercase().as_bytes().windows(half) {
        all.push(piece.to_vec());
        all.push(piece.iter().flat_map(|&b| [b, 0]).collect());
    }
    for piece in value.as_bytes().windows(half) {
        all.push(piece.iter().flat_map(|b| format!("{b:02x}").into_bytes()).collect());
    }
    all
}

fn holds(bytes: &[u8], value: &str) -> bool {
    let bytes = bytes.to_ascii_lowercase();
    forms(value).iter().any(|form| bytes.windows(form.len()).any(|w| w == form))
}

fn look_into(folder: &Path, looked: &mut usize) {
    for entry in fs::read_dir(folder).unwrap().flatten() {
        let path = entry.path();
        assert!(!holds(path.to_string_lossy().as_bytes(), KEY), "{path:?}");
        if path.is_dir() {
            look_into(&path, looked);
        } else {
            // What another program holds is not ours.
            let Ok(bytes) = fs::read(&path) else { continue };
            *looked += 1;
            assert!(!holds(&bytes, KEY) && !holds(&bytes, OTHER), "{path:?}");
        }
    }
}

#[test]
fn the_look_itself_finds_what_it_looks_for() {
    let wide: Vec<u8> = KEY.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let digits: String = KEY.bytes().map(|b| format!("{b:02X}")).collect();
    for left in [KEY.as_bytes(), &KEY.as_bytes()[3..20], &wide, digits.as_bytes()] {
        assert!(holds(left, KEY));
    }
    assert!(!holds(&KEY.as_bytes()[..10], KEY));
}

#[test]
fn no_value_is_left_anywhere() {
    let desk = desk_that_waits(Duration::from_millis(1500));
    // TEMP of the commands is looked into too.
    let temp = desk.root.join("temp");
    fs::create_dir(&temp).unwrap();
    let number = desk.secret("Ключ", KEY, 1);
    desk.secret("Друг", OTHER, 1);
    desk.secret("Чужд", OTHER, 2);
    let talk = desk.session("А", 1);
    let (yes, no) = (Answer::Once, Answer::No);
    let mut left: Vec<String> = Vec::new();
    let mut run = |answer: Option<Answer>, arguments: &[&str]| {
        desk.person.will_say(answer.as_slice());
        let done = talk.run(arguments);
        left.extend([done.output, done.errors]);
    };
    let two = ["run", "--as", "SHOP_KEY=Ключ", "--as", "B=Друг", "--", COMMAND];
    let with = |rest: &[&'static str]| [&two[..], rest].concat();

    run(None, &["list"]);
    run(None, &["--help"]);
    run(Some(yes), &with(&["say", "SHOP_KEY"]));
    run(Some(yes), &with(&["say", "B"]));
    run(Some(yes), &with(&["slowly", "SHOP_KEY"]));
    run(Some(yes), &with(&["nothing"]));
    run(Some(no), &with(&["say", "SHOP_KEY", "2"]));
    run(None, &with(&["say", "SHOP_KEY", "3"]));
    run(None, &["run", "--as", "PATH=Ключ", "--", COMMAND]);
    run(None, &["run", "--as", "K=Чужд", "--", COMMAND]);
    run(None, &["run", "--as", "K=Ключ", "--", "no-such-program"]);
    desk.uses().let_ask_again("А");
    // One that is stopped in the middle.
    let beats = desk.root.join("beats");
    desk.person.will_say(&[yes]);
    let stopped = talk
        .begin(&with(&["beats"]).into_iter().chain([beats.to_str().unwrap()]).collect::<Vec<_>>());
    until("it runs", || beats_in(&beats) && !desk.uses().running().is_empty());
    desk.uses().stop(desk.uses().running()[0].number);
    left.push(format!("{:?}", talk.result(stopped)));
    left.push(format!("{:?}{:?}", desk.person.questions(), desk.person.news()));

    // The session has the value already, for example because he pasted it there once, and writes it
    // into the command. The record must not keep it.
    let wanted = format!("K={number}");
    desk.person.will_say(&[yes, no]);
    for place in ["1", "2"] {
        let done = talk.run(&["run", "--as", &wanted, "--", COMMAND, "arguments", place, KEY]);
        left.extend([done.output, done.errors]);
    }
    let written = desk.written();
    assert_eq!(written.iter().filter(|l| l.command.iter().any(|w| w == "[Ключ]")).count(), 2);
    left.push(format!("{written:?}"));

    let stranger = Command::new(DESK_SECRET).arg("list").output().unwrap();
    left.push(format!("{stranger:?}"));

    for text in &left {
        assert!(!holds(text.as_bytes(), KEY) && !holds(text.as_bytes(), OTHER), "{text}");
    }
    let mut looked = 0;
    look_into(&desk.root, &mut looked);
    assert!(looked >= 3, "{looked}");
    assert!(desk.data.join("secret-uses.jsonl").is_file());
}
