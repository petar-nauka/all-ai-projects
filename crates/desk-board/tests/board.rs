//! The reading and the check, on a made-up shop. Each case spoils one thing in it.

use desk_board::{Fault, NoCopy, Report, Time, check, check_here, mark, read};
use desk_files::Root;
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

const LETTERS: &str = "# Писма\n\n## До фотографа\n\n```\nЗдравей\n# не е заглавие\n```\n\n## До склада\n\n```\nДобър ден\n```\n";

struct Place {
    all: tempfile::TempDir,
    root: Root,
}

fn shop() -> Value {
    serde_json::from_str(include_str!("form/shop.json")).unwrap()
}

/// A project with these files, and beside it one that is not its own.
fn place() -> Place {
    let all = tempfile::tempdir().unwrap();
    let folder = all.path().join("Магазин с интервал");
    fs::create_dir(&folder).unwrap();
    for (file, text) in [
        ("писма.md", LETTERS),
        ("бележки.md", "# Доставка\n"),
        (".env", "```\nK=1\n```\n"),
        ("../отвън.txt", "чуждо"),
    ] {
        fs::write(folder.join(file), text).unwrap();
    }
    Place { root: Root::open(&folder).unwrap(), all }
}

impl Place {
    fn file(&self) -> std::path::PathBuf {
        self.all.path().join("Магазин с интервал/tablo.json")
    }

    fn put(&self, board: &Value) {
        fs::write(self.file(), board.to_string()).unwrap();
    }

    fn checked(&self, board: &Value) -> Report {
        self.put(board);
        check(&read(&self.root, &[]).unwrap().unwrap(), &self.root, now())
    }
}

fn now() -> Time {
    Time::read("2026-12-28 18:00").unwrap()
}

/// Puts `to` at `at`, and takes it away when it is `null`.
fn with(at: &str, to: Value) -> Value {
    let mut board = shop();
    let (parent, name) = at.rsplit_once('/').unwrap();
    let parent = board.pointer_mut(parent).unwrap();
    match (parent, to) {
        (Value::Object(map), Value::Null) => drop(map.remove(name)),
        (Value::Object(map), to) => drop(map.insert(name.into(), to)),
        (Value::Array(all), to) => all[name.parse::<usize>().unwrap()] = to,
        _ => panic!("{at}"),
    }
    board
}

fn from_file(from: Value) -> Value {
    let mut board = with("/tasks/0/copy", Value::Null);
    board["tasks"][0]["copy_from"] = from;
    board
}

#[test]
fn a_good_board_is_read_whole_and_nothing_is_said_of_it() {
    let place = place();
    assert_eq!(place.checked(&shop()), Report::default());
    let found = read(&place.root, &[]).unwrap().unwrap();
    assert!(found.gaps.is_empty());
    let board = found.board;
    assert_eq!((board.tasks.len(), board.stale_days), (2, 3));
    assert_eq!(board.tasks[0].numbers[0].n, "12", "a number is a text on the page");
    assert!(board.tasks[1].choices[0].best && !board.tasks[1].choices[1].best);
    assert_eq!(board.done.iter().map(|one| one.live).collect::<Vec<_>>(), [false, true]);
}

#[test]
fn each_broken_rule_is_named() {
    let place = place();
    let mut four = shop();
    for i in 0..3 {
        let mut one = four["tasks"][0].clone();
        one["id"] = json!(format!("още-{i}"));
        four["tasks"].as_array_mut().unwrap().push(one);
    }
    let mut twice = shop();
    twice["tasks"][1]["id"] = json!("pismo");
    let long = vec!["дума"; 21].join(" ");
    for (board, says) in [
        (four, "at most 3"),
        (twice, "two tasks with one id"),
        (with("/lead", json!(long)), "a sentence of 21 words"),
        (
            with("/tasks/0/title", json!("Прати днес на фотографа целия списък с чая без снимки")),
            "at most 9",
        ),
        (with("/tasks/0/more/0", json!("Записано е като e8a4e61.")), "word for a machine"),
        (with("/tasks/0/why", json!("Сменя се index.html на магазина.")), "word for a machine"),
        (with("/lead", json!("Чака deploy.")), "word for a machine"),
        (with("/tasks/1/choices", Value::Null), "no choices"),
        (with("/tasks/1/choices/0/best", Value::Null), "best"),
        (with("/tasks/1/choices/1/copy", Value::Null), "no ready answer"),
        (with("/tasks/1/because", Value::Null), "because"),
        (with("/tasks/0/ask", json!([])), "ask"),
        (with("/tasks/0/ask/0", json!("Да добавя ли нещо?")), "question of yours"),
        (with("/tasks/0/copy", Value::Null), "no text to copy"),
        (with("/tasks/0/kind", json!("Помисли")), "kind is"),
        (with("/tasks/0/when", json!("днес")), "when is"),
        (with("/tasks/0/topic", json!("друга")), "no topic"),
        (with("/tasks/0/source", json!("няма.md")), "no file"),
        (with("/tasks/0/if_not", Value::Null), "if_not"),
        (with("/health", Value::Null), "health"),
        (with("/health/state", json!("green")), "ok or bad"),
        (with("/updated", json!("2026-12-29 10:00")), "in the future"),
        (with("/updated", json!("28 декември")), "updated is"),
        (with("/done/0/seen", json!("почти")), "seen is"),
        (with("/next/0/needs", json!("няма")), "not there"),
        (with("/paths/0/stations/2/s", json!("you")), "more than one station"),
        (with("/paths/0/stations/2/s", json!("later")), "a station with s"),
        (with("/paths/0/task", json!("няма")), "no task"),
        (with("/auto/0/state", json!("да")), "ok or bad"),
        (with("/links/0/href", json!("няма.md")), "no file"),
        (from_file(json!({ "file": "няма.md" })), "no such file"),
        (from_file(json!({ "file": "писма.md", "heading": "До никого" })), "no such heading"),
        (
            from_file(json!({ "file": "писма.md", "heading": "До склада", "block": 1 })),
            "no such block",
        ),
    ] {
        let report = place.checked(&board);
        assert_eq!(
            report.errors.iter().filter(|one| one.contains(says)).count(),
            1,
            "{says}: {report:#?}"
        );
        assert_eq!(report.errors.len(), 1, "{says}: and nothing else: {report:#?}");
    }
}

#[test]
fn what_is_allowed_passes() {
    let place = place();
    let mut bare = shop();
    bare["tasks"] = json!([]);
    for name in ["done", "next", "auto", "paths", "words", "links"] {
        bare.as_object_mut().unwrap().remove(name);
    }
    let mut own = with("/done/0/seen", json!("клиентът го вижда"));
    own["seen"] = json!({ "live": ["клиентът го вижда"] });
    let mut english = with("/tasks/0/kind", json!("Send"));
    english["done"][0]["seen"] = json!("not checked yet");
    for board in
        [bare, own, english, from_file(json!({ "file": "писма.md", "heading": "До склада" }))]
    {
        assert_eq!(place.checked(&board), Report::default());
    }
    let mut jargon = with("/lead", json!("Клас 5 е готов."));
    jargon["jargon"] = json!([["клас [0-9]", "какво прави"], ["(?<=x)y", "-"]]);
    let report = place.checked(&jargon);
    assert!(report.errors[0].contains("какво прави"), "{report:#?}");
    assert!(report.warns[0].contains("not read here"), "{report:#?}");
}

#[test]
fn a_text_from_outside_says_where_it_is_from_and_one_with_keys_is_left_out() {
    let place = place();
    let read = || read(&place.root, &[]).unwrap().unwrap();
    let outside = place.all.path().join("отвън.txt");
    for file in ["../отвън.txt", outside.to_str().unwrap()] {
        assert_eq!(place.checked(&from_file(json!({ "file": file }))), Report::default());
        let copy = &read().board.tasks[0].copy;
        assert_eq!(copy.text, "чуждо");
        assert!(
            copy.outside.as_ref().is_some_and(|path| path.ends_with(r"\отвън.txt")),
            "{copy:?}"
        );
    }
    place.put(&from_file(json!({ "file": "писма.md" })));
    assert_eq!(read().board.tasks[0].copy.outside, None);
    for (file, why) in [(".env", NoCopy::Keys), (r"\\192.0.2.1\share\писмо.txt", NoCopy::Far)]
    {
        let report = place.checked(&from_file(json!({ "file": file })));
        assert!(report.errors.is_empty() && report.warns.len() == 1, "{report:#?}");
        let found = read();
        assert_eq!((found.board.tasks.len(), &found.board.tasks[0].copy.fault), (2, &Some(why)));
        assert!(!serde_json::to_string(&found).unwrap().contains("K=1"));
    }
    fs::write(place.all.path().join("празен.txt"), "\n").unwrap();
    fs::write(place.all.path().join("без блок.md"), "# Писма\n").unwrap();
    fs::write(place.all.path().join("стар.txt"), [0xcf, 0xe8, 0xf1]).unwrap();
    for file in ["../няма.txt", "../няма/я.md", "../празен.txt", "../без блок.md", "../стар.txt"]
    {
        let report = place.checked(&from_file(json!({ "file": file })));
        assert!(report.errors.is_empty() && report.warns.len() == 1, "{file}: {report:#?}");
        assert!(report.warns[0].contains("outside the project"), "{file}: {report:#?}");
    }
    for at in ["/tasks/0/source", "/links/0/href"] {
        let report = place.checked(&with(at, json!("../няма.md")));
        assert!(report.errors.is_empty() && report.warns.len() == 1, "{at}: {report:#?}");
    }
    let mut both = from_file(json!({ "file": "няма.md" }));
    both["tasks"][0]["copy"] = json!("друг текст");
    place.put(&both);
    assert_eq!(mark(&place.root), Some(read().mark), "the same, without the files that it names");
    assert_eq!(read().board.tasks[0].copy.text, "", "what stands beside it is not what was meant");
}

#[test]
fn a_board_with_gaps_is_still_shown_and_the_gaps_are_named() {
    let place = place();
    let mut board = with("/tasks/0/if_not", Value::Null);
    board["tasks"][1] = json!("не е задача");
    board["health"]["proof"] = json!(5);
    place.put(&board);
    let found = read(&place.root, &[]).unwrap().unwrap();
    assert_eq!(found.board.tasks.len(), 1);
    let gaps: Vec<_> = found.gaps.iter().map(|gap| (&*gap.at, &*gap.field, &*gap.of)).collect();
    assert!(gaps.contains(&("tasks[0]", "if_not", "Прати списъка на фотографа")), "{gaps:?}");
    assert!(
        gaps.contains(&("", "tasks[1]", "")) && gaps.contains(&("health", "proof", "")),
        "{gaps:?}"
    );
}

#[test]
fn a_file_that_is_no_board_says_what_it_is() {
    let place = place();
    assert_eq!(read(&place.root, &[]).unwrap().map(|found| found.mark), None, "there is none yet");
    for (bytes, fault) in [
        (&b"{\n\"project\": \n"[..], Fault::Broken { line: 3 }),
        (b"[1]", Fault::NotBoard),
        (b"\xff\xfe\x00", Fault::NotText),
        (&[b' '; 1024 * 1024 + 1], Fault::TooLarge),
    ] {
        fs::write(place.file(), bytes).unwrap();
        assert_eq!(read(&place.root, &[]).unwrap_err(), fault);
    }
    place.put(&shop());
    let own = place.file().with_file_name(".claude").join("skills/tablo");
    fs::create_dir_all(&own).unwrap();
    fs::write(own.join("tablo.py"), "").unwrap();
    assert_eq!(read(&place.root, &[]).unwrap_err(), Fault::Own);
}

#[test]
fn the_mark_is_of_all_but_the_hour() {
    let place = place();
    let mark = |board: &Value| {
        place.put(board);
        read(&place.root, &[]).unwrap().unwrap().mark
    };
    let first = mark(&shop());
    assert_eq!(mark(&with("/updated", json!("сега"))), first);
    assert_ne!(mark(&with("/tasks/0/copy", json!("друго"))), first);
}

#[test]
fn the_check_writes_the_hour_and_nothing_else() {
    let place = place();
    let text =
        include_str!("form/shop.json").replace("2026-12-28 16:55", "сега").replace('\n', "\r\n");
    fs::write(place.file(), &text).unwrap();
    assert_eq!(check_here(&place.root, now()).unwrap().unwrap(), Report::default());
    assert_eq!(fs::read_to_string(place.file()).unwrap(), text.replace("сега", "2026-12-28 18:00"));
    // With something to change it stays as it was: the hour would say that it was looked at.
    let bad = text.replace("\"В срок е\"", "\"\"");
    fs::write(place.file(), &bad).unwrap();
    assert!(!check_here(&place.root, now()).unwrap().unwrap().errors.is_empty());
    assert_eq!(fs::read_to_string(place.file()).unwrap(), bad);
}

#[test]
fn a_page_that_is_older_says_so() {
    let place = place();
    place.put(&shop());
    let page = place.file().with_file_name("TABLO.html");
    fs::write(&page, "").unwrap();
    let older = || read(&place.root, &[]).unwrap().unwrap().page.is_some();
    assert!(!older(), "they were written together");
    let hour = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    fs::File::options().write(true).open(&page).unwrap().set_modified(hour).unwrap();
    assert!(older());
    assert!(Path::new(&page).exists());
}
