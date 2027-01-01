//! The kept text of a terminal, on a real disk, in a folder of these tests.

use desk_terminal::{Keeper, KeptError, LARGEST, remove_kept};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// The most that is waited for one thing.
const PATIENCE: Duration = Duration::from_secs(30);

/// An empty folder for one test.
fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("kept").join(name);
    let _ = fs::remove_dir_all(&folder);
    folder
}

fn keeper(name: &str) -> (Keeper, PathBuf) {
    let folder = folder(name);
    let inside = folder.clone();
    (Keeper::new(move |_| Some(inside.clone())), folder)
}

fn names(folder: &PathBuf) -> Vec<String> {
    let entries = fs::read_dir(folder).map(|all| all.flatten().collect()).unwrap_or(vec![]);
    let mut names: Vec<_> =
        entries.iter().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

const TEXT: &str = "Щъркелът ѝ каза: „Ю“ № 5 — €\n\x1b[0;1;38;2;1;2;3m漢字 🙂\x1b[0m\n\n край";

#[test]
fn a_text_comes_back_as_it_was() {
    let (keeper, folder) = keeper("back");
    assert!(keeper.kept("project-17").unwrap().is_none());
    assert!(keeper.keep("project-17", "earlier", false).unwrap());
    assert!(keeper.keep("project-17", TEXT, true).unwrap());
    let kept = keeper.kept("project-17").unwrap().unwrap();
    assert_eq!((kept.text.as_str(), kept.cut), (TEXT, true));
    assert!(kept.at > 1_700_000_000_000);
    assert_eq!(names(&folder), ["terminal-project-17.kept"]);
}

#[test]
fn each_place_has_a_file_of_its_own_inside_the_folder() {
    let (keeper, folder) = keeper("places");
    let places = ["a", "A", "..", r"..\..\a", "a/b", "a%2Fb", "con", "Щ", "a.kept", "a b", "C:x"];
    for place in places {
        assert!(keeper.keep(place, place, false).unwrap());
    }
    for place in places {
        assert_eq!(keeper.kept(place).unwrap().unwrap().text, place);
    }
    assert_eq!(names(&folder).len(), places.len());
    for bad in [String::new(), "x".repeat(300)] {
        assert!(matches!(keeper.keep(&bad, "x", false), Err(KeptError::BadPlace)));
    }
}

#[test]
fn a_place_that_is_not_kept_is_not_written() {
    let folder = folder("not-kept");
    let inside = folder.clone();
    let keeper = Keeper::new(move |place| (place != "secret").then(|| inside.clone()));
    assert!(!keeper.keep("secret", TEXT, false).unwrap());
    assert!(keeper.kept("secret").unwrap().is_none());
    keeper.forget("secret").unwrap();
    assert!(!folder.exists());
}

#[test]
fn only_text_and_colours_are_written() {
    let (keeper, folder) = keeper("only-text");
    // Each of these a terminal would answer, or obey.
    for bad in [
        "\x1b[c",
        "\x1b[6n",
        "\x1b]10;?\x07",
        "\x1b[?2004h",
        "\x05",
        "\x1bc",
        "\u{9b}6n",
        "\r",
        "\x1b[1",
        "\x1b",
    ] {
        assert!(matches!(keeper.keep("a", bad, false), Err(KeptError::NotText)), "{bad:?}");
    }
    assert!(matches!(keeper.keep("a", &"x".repeat(LARGEST + 1), false), Err(KeptError::TooLarge)));
    assert!(names(&folder).is_empty());
    assert!(keeper.keep("a", &"x".repeat(LARGEST), false).unwrap());
    assert_eq!(keeper.kept("a").unwrap().unwrap().text.len(), LARGEST);
}

#[test]
fn a_damaged_file_is_told_once() {
    let (keeper, folder) = keeper("damaged");
    let file = folder.join("terminal-a.kept");
    keeper.keep("a", TEXT, false).unwrap();
    let whole = fs::read(&file).unwrap();
    let changed = |from: &str, to: &str| {
        String::from_utf8(whole.clone()).unwrap().replacen(from, to, 1).into_bytes()
    };
    let cases = [
        ("empty", vec![]),
        ("half of it", whole[..whole.len() / 2].to_vec()),
        ("without its first line", TEXT.into()),
        ("another letter", changed("край", "Край")),
        ("another form", changed("kept 1", "kept 2")),
        ("not UTF-8", [&whole[..], b"\xff"].concat()),
        ("too large", vec![b'x'; LARGEST + 1000]),
    ];
    for (what, bytes) in cases {
        fs::write(&file, bytes).unwrap();
        let error = keeper.kept("a").unwrap_err();
        assert!(matches!(error, KeptError::Damaged), "{what}");
        assert!(!format!("{error:?}").contains("каза"));
        assert!(keeper.kept("a").unwrap().is_none(), "{what}: told a second time");
    }
    assert_eq!(names(&folder), ["terminal-a.damaged"]);
}

#[test]
fn a_command_with_a_right_sum_is_not_read_either() {
    let (keeper, folder) = keeper("command");
    keeper.keep("a", "x", false).unwrap();
    // The sum of "\x1b[6n", counted here as the library does it.
    let text = "\x1b[6n";
    let sum = text
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |s, b| (s ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    let file = folder.join("terminal-a.kept");
    fs::write(file, format!("desk-terminal-kept 1 1 0 {sum:016x}\n{text}")).unwrap();
    assert!(matches!(keeper.kept("a"), Err(KeptError::Damaged)));
}

#[test]
fn a_writing_that_was_cut_short_leaves_the_earlier_text() {
    let (keeper, folder) = keeper("short");
    keeper.keep("a", TEXT, false).unwrap();
    // What a sudden end in the middle of the writing leaves.
    fs::write(folder.join("terminal-a.kept-new"), "desk-terminal-kept 1 17").unwrap();
    assert_eq!(keeper.kept("a").unwrap().unwrap().text, TEXT);
    keeper.keep("a", "next", false).unwrap();
    assert_eq!(keeper.kept("a").unwrap().unwrap().text, "next");
    assert_eq!(names(&folder), ["terminal-a.kept"]);
}

/// Another reader looks at the file all the time while it is written again and again.
#[test]
fn nobody_sees_half_a_file() {
    let (keeper, folder) = keeper("half");
    let (keeper, file) = (Arc::new(keeper), folder.join("terminal-a.kept"));
    let texts = ["a", "b"].map(|c| c.repeat(1024 * 1024));
    keeper.keep("a", &texts[0], false).unwrap();
    let seen = Arc::new(AtomicUsize::new(0));
    let writing = {
        let (keeper, texts, seen) = (Arc::clone(&keeper), texts.clone(), Arc::clone(&seen));
        std::thread::spawn(move || {
            let from = Instant::now();
            // At least 30 times, and until it was read 10 times meanwhile.
            for n in 0.. {
                if n >= 30 && seen.load(Ordering::SeqCst) >= 10 {
                    return;
                }
                // The other reader can hold the file for a moment.
                while let Err(why) = keeper.keep("a", &texts[n % 2], false) {
                    assert!(from.elapsed() < PATIENCE, "{PATIENCE:?}, {n} times written: {why:?}");
                }
                assert!(from.elapsed() < PATIENCE, "{PATIENCE:?}, read {seen:?} times, not 10");
            }
        })
    };
    while !writing.is_finished() {
        let Ok(all) = fs::read_to_string(&file) else { continue };
        let text = all.split_once('\n').expect("the first line is there").1;
        assert!(texts.iter().any(|t| t == text), "half a file");
        seen.fetch_add(1, Ordering::SeqCst);
    }
    writing.join().unwrap();
}

#[test]
fn forget_removes_one_place_and_remove_kept_all() {
    let (keeper, folder) = keeper("forget");
    for place in ["a", "b", "c"] {
        keeper.keep(place, "x", false).unwrap();
    }
    fs::write(folder.join("terminal-a.kept-new"), "half").unwrap();
    fs::write(folder.join("terminal-a.damaged"), "old").unwrap();
    keeper.forget("a").unwrap();
    keeper.forget("a").unwrap();
    assert_eq!(names(&folder), ["terminal-b.kept", "terminal-c.kept"]);
    fs::write(folder.join("notes.txt"), "not ours").unwrap();
    fs::write(folder.join("terminal-notes.txt"), "not ours").unwrap();
    remove_kept(&folder).unwrap();
    assert_eq!(names(&folder), ["notes.txt", "terminal-notes.txt"]);
    for name in names(&folder) {
        fs::remove_file(folder.join(name)).unwrap();
    }
    remove_kept(&folder).unwrap();
    assert!(!folder.exists());
    remove_kept(&folder).unwrap();
}
