use desk_files_bridge::*;
use std::ffi::OsString;
use std::fs;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;
use tempfile::TempDir;

struct Place {
    _temp: TempDir,
    dir: PathBuf,
    files: Files,
    root: u32,
}

/// An allowed folder `Проект`, with a file beside it that is outside.
fn place() -> Place {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("Проект");
    fs::create_dir(&dir).unwrap();
    fs::write(temp.path().join("чужд.md"), "чуждо").unwrap();
    let files = Files::default();
    let root = files.allow(&dir).unwrap();
    Place { _temp: temp, dir, files, root }
}

fn code<T: std::fmt::Debug>(answer: Answer<T>) -> &'static str {
    answer.unwrap_err().code
}

fn text(p: &Place, path: &str) -> (String, Mark) {
    match p.files.read(p.root, path).unwrap() {
        Reading::Text { text, version, .. } => (text, version),
        other => panic!("{other:?}"),
    }
}

fn unseen(path: &str) -> Seen {
    Seen { path: path.into(), stamp: String::new() }
}

/// Every call of the bridge that takes a path, with this root and path.
fn every_call(p: &Place, root: u32, path: &str) -> Vec<&'static str> {
    fs::write(p.dir.join("мой.md"), "мое").unwrap();
    let (_, version) = text(p, "мой.md");
    vec![
        code(p.files.list(root, path, |_| panic!("nothing is given"))),
        code(p.files.read(root, path)),
        code(p.files.view(root, path, Shown::Utf8)),
        code(p.files.picture(root, path)),
        code(p.files.about(root, path)),
        code(p.files.open_page(root, path, &|_| panic!("nothing is opened"))),
        code(p.files.save(root, path, version, "x")),
        code(p.files.create_text(root, path, "x", false, Endings::Lf)),
        code(p.files.create_file(root, path)),
        code(p.files.create_folder(root, path)),
        code(p.files.rename(root, path, "ново")),
        code(p.files.rename(root, "мой.md", path)),
        code(p.files.watch(root, Who::Files, 1, vec![unseen(path)], |_| panic!("not watched"))),
    ]
}

#[test]
fn a_path_that_leaves_the_root_is_refused_by_every_call() {
    let p = place();
    let outside = p.dir.parent().unwrap().join("чужд.md");
    for path in ["../чужд.md", r"..\чужд.md", outside.to_str().unwrap(), r"C:\Windows"] {
        assert_eq!(every_call(&p, p.root, path), ["outsideRoot"; 13], "{path}");
    }
    assert_eq!(fs::read_to_string(outside).unwrap(), "чуждо");
}

#[test]
fn an_unknown_root_is_refused_by_every_call() {
    let p = place();
    assert_eq!(every_call(&p, p.root + 1, "мой.md"), ["unknownRoot"; 13]);
    assert_eq!(code(p.files.search(p.root + 1, "мой", 1, |_| ())), "unknownRoot");
    assert_eq!(code(p.files.search_inside(p.root + 1, "мое", 1, |_| ())), "unknownRoot");
}

#[test]
fn a_forgotten_root_is_unknown_and_its_number_does_not_come_back() {
    let p = place();
    p.files.forget(p.root);
    assert_eq!(code(p.files.read(p.root, "мой.md")), "unknownRoot");
    assert_ne!(p.files.allow(&p.dir).unwrap(), p.root);
}

#[test]
fn a_level_comes_in_portions_and_in_order() {
    let p = place();
    fs::create_dir(p.dir.join("Яма")).unwrap();
    for i in 0..1234 {
        fs::write(p.dir.join(format!("Статия {i:04}.md")), "").unwrap();
    }
    let mut portions = vec![];
    let total = p.files.list(p.root, "", |part| portions.push(part)).unwrap();
    assert_eq!(total.count, 1235);
    assert!(portions.len() > 1, "more than one portion");
    assert!(portions.iter().all(|part| !part.is_empty() && part.len() <= PORTION));
    let rows: Vec<_> = portions.concat();
    assert_eq!(rows.len(), 1235);
    assert_eq!((rows[0].name.as_str(), rows[0].kind), ("Яма", What::Folder));
    assert_eq!((rows[1].name.as_str(), rows[1].kind), ("Статия 0000.md", What::File));
    assert_eq!(rows[1234].name, "Статия 1233.md");
}

#[test]
fn a_version_goes_to_the_web_side_and_back() {
    let p = place();
    fs::write(p.dir.join("а.md"), "\u{feff}едно\r\nдве\r\n").unwrap();
    let Reading::Text { text, bom, endings, version } = p.files.read(p.root, "а.md").unwrap()
    else {
        panic!()
    };
    assert_eq!((text.as_str(), bom, endings), ("едно\nдве\n", true, Endings::CrLf));
    let second = p.files.save(p.root, "а.md", version.clone(), "едно\nтри\n").unwrap();
    assert_eq!(fs::read_to_string(p.dir.join("а.md")).unwrap(), "\u{feff}едно\r\nтри\r\n");

    let conflict = p.files.save(p.root, "а.md", version.clone(), "четири\n").unwrap_err();
    assert_eq!(conflict.code, "conflict");
    assert_eq!(conflict.on_disk.unwrap().sha256, second.sha256);

    let broken = Mark { sha256: "ю".repeat(32), ..version };
    assert_eq!(code(p.files.save(p.root, "а.md", broken, "x")), "badVersion");
    assert_eq!(fs::read_to_string(p.dir.join("а.md")).unwrap(), "\u{feff}едно\r\nтри\r\n");
}

#[test]
fn what_cannot_be_edited_is_named_and_can_be_viewed() {
    let p = place();
    fs::write(p.dir.join("стар.txt"), [0xc2, 0xee, 0xe4, 0xe0]).unwrap();
    assert_eq!(p.files.read(p.root, "стар.txt").unwrap(), Reading::NotUtf8);
    let shown = p.files.view(p.root, "стар.txt", Shown::Windows1251).unwrap();
    assert_eq!((shown.text.as_str(), shown.truncated), ("Вода", false));

    fs::write(p.dir.join("голям.md"), vec![b'a'; EDIT_LIMIT as usize + 1]).unwrap();
    let size = EDIT_LIMIT + 1;
    assert_eq!(
        p.files.read(p.root, "голям.md").unwrap(),
        Reading::TooLarge { size, limit: EDIT_LIMIT }
    );
    let shown = p.files.view(p.root, "голям.md", Shown::Utf8).unwrap();
    assert_eq!((shown.text.len() as u64, shown.size, shown.truncated), (VIEW_LIMIT, size, true));
}

#[test]
fn a_picture_is_given_as_it_is_and_what_is_not_one_is_named() {
    let p = place();
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    fs::write(p.dir.join("а.png"), &bytes).unwrap();
    assert_eq!(p.files.picture(p.root, "а.png").unwrap(), bytes);
    bytes.resize(PICTURE_LIMIT as usize + 1, 0);
    fs::write(p.dir.join("голяма.png"), &bytes).unwrap();
    assert_eq!(code(p.files.picture(p.root, "голяма.png")), "tooLarge");
    fs::write(p.dir.join("а.svg"), "<svg><script>alert(1)</script></svg>").unwrap();
    assert_eq!(code(p.files.picture(p.root, "а.svg")), "notAPicture");
}

#[test]
fn creating_and_renaming_replace_nothing() {
    let p = place();
    p.files.create_folder(p.root, "Нова").unwrap();
    p.files.create_file(p.root, "Нова/а.md").unwrap();
    p.files.rename(p.root, "Нова/а.md", "Нова/б.md").unwrap();
    p.files.create_file(p.root, "Нова/а.md").unwrap();
    p.files.create_text(p.root, "Нова/копие.md", "а\n", true, Endings::CrLf).unwrap();
    assert_eq!(fs::read_to_string(p.dir.join("Нова/копие.md")).unwrap(), "\u{feff}а\r\n");
    let again = p.files.create_text(p.root, "Нова/копие.md", "б", false, Endings::Lf);
    assert_eq!(code(again), "alreadyExists");
    assert_eq!(code(p.files.create_file(p.root, "Нова/а.md")), "alreadyExists");
    assert_eq!(code(p.files.rename(p.root, "Нова/а.md", "Нова/б.md")), "alreadyExists");
}

#[test]
fn search_gives_paths_that_can_be_opened() {
    let p = place();
    fs::create_dir_all(p.dir.join("Статии/2026")).unwrap();
    fs::create_dir_all(p.dir.join("node_modules")).unwrap();
    fs::write(p.dir.join("Статии/2026/Водород.md"), "текст").unwrap();
    fs::write(p.dir.join("node_modules/водород.md"), "").unwrap();
    let mut hits = vec![];
    let ended = p.files.search(p.root, "водо .md", 1, |part| hits.extend(part)).unwrap();
    assert_eq!(ended, Ended { cancelled: false, found: 1, unreadable: 0 });
    assert_eq!(hits, [Hit { path: "Статии/2026/Водород.md".into(), kind: What::File }]);
    assert_eq!(text(&p, &hits[0].path).0, "текст");
}

/// The web side waits for as many rows and hits as the answer names, so the numbers must be
/// of what was given.
#[test]
fn a_name_that_is_not_text_is_shown_and_not_found() {
    let p = place();
    let broken = OsString::from_wide(&[0x0436, 0xd800, 0x0436]); // half of a pair
    fs::write(p.dir.join(broken), "").unwrap();
    fs::write(p.dir.join("жж.md"), "").unwrap();
    let mut rows = vec![];
    assert_eq!(p.files.list(p.root, "", |part| rows.extend(part)).unwrap().count, rows.len());
    assert_eq!(rows.iter().filter(|r| r.broken).count(), 1);
    let mut hits = vec![];
    let ended = p.files.search(p.root, "ж", 1, |part| hits.extend(part)).unwrap();
    assert_eq!(hits, [Hit { path: "жж.md".into(), kind: What::File }]);
    assert_eq!(ended.found, 1);
}

/// The first search waits in the middle of its answer until the other thread has done `then`.
fn interrupted(then: impl FnOnce(&Files, u32)) -> Ended {
    let p = place();
    for i in 0..300 {
        fs::write(p.dir.join(format!("{i}.md")), "").unwrap();
    }
    let (started, wait_start) = mpsc::channel();
    let (go_on, wait_go) = mpsc::channel();
    std::thread::scope(|s| {
        let first = s.spawn(|| {
            let mut told = false;
            p.files.search(p.root, ".md", 5, move |_| {
                if !std::mem::replace(&mut told, true) {
                    started.send(()).unwrap();
                    // Not for ever: when `then` fails, nobody says go on.
                    let _ = wait_go.recv_timeout(Duration::from_secs(3));
                }
            })
        });
        wait_start.recv().unwrap();
        then(&p.files, p.root);
        go_on.send(()).unwrap();
        first.join().unwrap().unwrap()
    })
}

#[test]
fn a_search_is_cancelled_by_its_number_only() {
    assert!(interrupted(|files, _| files.cancel_search(5)).cancelled);
    assert!(!interrupted(|files, _| files.cancel_search(4)).cancelled);
}

#[test]
fn a_newer_search_ends_the_older_and_never_the_other_way() {
    let ended = interrupted(|files, root| {
        assert!(!files.search(root, ".md", 6, |_| ()).unwrap().cancelled);
    });
    assert!(ended.cancelled);
    let ended = interrupted(|files, root| {
        // Came late: a newer one is already running.
        assert!(files.search(root, ".md", 4, |_| ()).unwrap().cancelled);
    });
    assert!(!ended.cancelled);
}

/// Watches with turn `turn`, and gives what is told from another thread.
fn watch(p: &Place, who: Who, turn: u64, items: Vec<Seen>) -> mpsc::Receiver<Vec<Changed>> {
    let (tell, told) = mpsc::channel();
    p.files.watch(p.root, who, turn, items, move |part| tell.send(part).is_ok()).unwrap();
    told
}

const SOON: Duration = Duration::from_secs(3);
/// Long enough for two looks.
const A_WHILE: Duration = LOOK_EVERY.saturating_mul(5).checked_div(2).unwrap();

fn seen_folder(p: &Place, path: &str) -> Seen {
    let stamp = p.files.list(p.root, path, |_| ()).unwrap().stamp;
    Seen { path: path.into(), stamp }
}

fn seen_file(p: &Place, path: &str) -> Seen {
    Seen { path: path.into(), stamp: text(p, path).1.stamp }
}

#[test]
fn a_change_is_told_with_the_stamp_that_a_new_reading_gives() {
    let p = place();
    fs::create_dir(p.dir.join("Статии")).unwrap();
    fs::write(p.dir.join("Статии/а.md"), "едно").unwrap();
    let folders = watch(&p, Who::Folders, 1, vec![seen_folder(&p, "Статии")]);
    let files = watch(&p, Who::Files, 1, vec![seen_file(&p, "Статии/а.md")]);
    std::thread::sleep(A_WHILE);
    assert!(folders.try_recv().is_err() && files.try_recv().is_err(), "nothing changed");

    fs::write(p.dir.join("Статии/а.md"), "друго").unwrap();
    fs::write(p.dir.join("Статии/нов.md"), "").unwrap();
    let told = |from: &mpsc::Receiver<Vec<Changed>>| {
        let part = from.recv_timeout(SOON).unwrap();
        assert_eq!(part.len(), 1);
        Seen { path: part[0].path.clone(), stamp: part[0].stamp.clone() }
    };
    assert_eq!(told(&folders), seen_folder(&p, "Статии"));
    assert_eq!(told(&files), seen_file(&p, "Статии/а.md"));

    fs::remove_file(p.dir.join("Статии/а.md")).unwrap();
    assert_eq!(told(&files), unseen("Статии/а.md"), "gone");
}

#[test]
fn what_is_only_for_viewing_is_watched_too() {
    let p = place();
    fs::write(p.dir.join("стар.txt"), [0xc2, 0xee]).unwrap();
    let stamp = p.files.view(p.root, "стар.txt", Shown::Utf8).unwrap().stamp;
    let files = watch(&p, Who::Files, 1, vec![Seen { path: "стар.txt".into(), stamp }]);
    assert!(files.recv_timeout(A_WHILE).is_err());
    fs::write(p.dir.join("стар.txt"), [0xc2]).unwrap();
    assert_eq!(files.recv_timeout(SOON).unwrap()[0].path, "стар.txt");
}

/// The end of a watching is seen by its receiver: the other side of it is dropped.
fn ends(told: &mpsc::Receiver<Vec<Changed>>) {
    assert_eq!(told.recv_timeout(SOON), Err(mpsc::RecvTimeoutError::Disconnected));
}

#[test]
fn a_new_list_ends_the_watching_of_the_old_one() {
    let p = place();
    fs::write(p.dir.join("а.md"), "").unwrap();
    let first = watch(&p, Who::Files, 1, vec![seen_file(&p, "а.md")]);
    let folders = watch(&p, Who::Folders, 1, vec![seen_folder(&p, "")]);
    let second = watch(&p, Who::Files, 3, vec![seen_file(&p, "а.md")]);
    ends(&first);
    ends(&watch(&p, Who::Files, 2, vec![unseen("а.md")])); // came late
    fs::write(p.dir.join("а.md"), "друго").unwrap();
    second.recv_timeout(SOON).unwrap();
    ends(&watch(&p, Who::Files, 4, vec![]));
    ends(&second);
    fs::write(p.dir.join("б.md"), "").unwrap();
    folders.recv_timeout(SOON).expect("the folders are watched apart from the files");
}

#[test]
fn a_forgotten_root_is_watched_no_more() {
    let p = place();
    let other = p.files.allow(&p.dir).unwrap();
    let folders = watch(&p, Who::Folders, 1, vec![seen_folder(&p, "")]);
    p.files.forget(other);
    assert_eq!(folders.recv_timeout(A_WHILE), Err(mpsc::RecvTimeoutError::Timeout));
    p.files.forget(p.root);
    ends(&folders);
}

#[test]
fn a_search_inside_gives_paths_and_places_that_can_be_opened() {
    let p = place();
    fs::create_dir_all(p.dir.join("Статии")).unwrap();
    fs::create_dir_all(p.dir.join("node_modules")).unwrap();
    fs::write(p.dir.join("Статии/а.md"), "нищо\r\nЗа ВОДОРОДА тук\r\n").unwrap();
    fs::write(p.dir.join("node_modules/б.md"), "водорода").unwrap();
    fs::write(p.dir.join("в.bin"), [0, 1, 2]).unwrap();
    fs::write(p.dir.join("г.md"), vec![b'a'; EDIT_LIMIT as usize + 1]).unwrap();
    let broken = OsString::from_wide(&[0x0436, 0xd800]);
    fs::write(p.dir.join(broken), "водорода").unwrap();
    let mut found = vec![];
    let ended = p.files.search_inside(p.root, "водорода", 1, |part| found.extend(part)).unwrap();
    let line = InLine {
        number: 2,
        column: 3,
        before: "За ".into(),
        hit: "ВОДОРОДА".into(),
        after: " тук".into(),
    };
    let lines = vec![line];
    assert_eq!(found, [Inside { path: "Статии/а.md".into(), lines, more: false }]);
    let wanted = EndedInside {
        cancelled: false,
        given: 1,
        found: 1,
        files: 3,
        too_large: 1,
        not_text: 1,
        unreadable: 0,
    };
    assert_eq!(ended, wanted);
}

fn many() -> Place {
    let p = place();
    for i in 0..400 {
        fs::write(p.dir.join(format!("{i}.md")), "дума\n".repeat(20)).unwrap();
    }
    p
}

/// The two kinds of search have nothing to do with each other: a quick opening of a file does
/// not end a long search inside.
#[test]
fn a_search_inside_is_cancelled_by_its_number_or_by_a_newer_one() {
    let p = many();
    let ended = |then: &dyn Fn()| {
        let mut told = false;
        let each = |_| {
            if !std::mem::replace(&mut told, true) {
                then();
            }
        };
        p.files.search_inside(p.root, "дума", 5, each).unwrap()
    };
    let end = ended(&|| {
        p.files.search(p.root, "1", 9, |_| ()).unwrap();
        p.files.cancel_search(10);
        p.files.cancel_search_inside(4);
    });
    assert_eq!((end.cancelled, end.given), (false, 400));
    let p = many();
    let end =
        p.files.search_inside(p.root, "дума", 5, |_| p.files.cancel_search_inside(5)).unwrap();
    assert!(end.cancelled);
    assert!(p.files.search_inside(p.root, "дума", 5, |_| panic!("late")).unwrap().cancelled);
    let end = p.files.search_inside(p.root, "дума", 6, |_| {
        p.files.search_inside(p.root, "няма такава", 7, |_| ()).unwrap();
    });
    assert!(end.unwrap().cancelled);
}

#[test]
fn only_addresses_of_the_web_are_opened() {
    let opened = |address: &str| {
        let seen = std::sync::Mutex::new(vec![]);
        let answer = open_address(address, &|url| {
            seen.lock().unwrap().push(url.to_owned());
            Ok(())
        });
        (answer.map_err(|e| e.code), seen.into_inner().unwrap())
    };
    for (given, wanted) in [
        ("https://example.bg", "https://example.bg/"),
        ("HTTP://example.com/a?b=c#d", "http://example.com/a?b=c#d"),
        // Nothing of what Windows would take for the end of the address stays in it.
        ("https://example.com/\" & calc.exe", "https://example.com/%22%20&%20calc.exe"),
        (
            "https://пример.бг/статия",
            "https://xn--e1afmkfd.xn--90ae/%D1%81%D1%82%D0%B0%D1%82%D0%B8%D1%8F",
        ),
    ] {
        assert_eq!(opened(given), (Ok(()), vec![wanted.to_string()]), "{given}");
    }
    for given in [
        "",
        "статия.md",
        "//example.com",
        "file:///C:/Windows/System32/calc.exe",
        r"C:\Windows\System32\calc.exe",
        r"\\server\share\x.exe",
        "javascript:alert(1)",
        "data:text/html,x",
        "mailto:a@example.com",
        "ms-settings:privacy",
        "https://",
        "https:calc.exe:x",
    ] {
        assert_eq!(opened(given), (Err("notWeb"), vec![]), "{given}");
    }
    let failed = open_address("https://example.bg", &|_| Err(std::io::Error::from_raw_os_error(2)));
    assert!(failed.is_err());
}

#[test]
fn only_a_page_of_the_project_is_opened() {
    let p = place();
    fs::create_dir(p.dir.join("Статии")).unwrap();
    for name in ["Статии/стр №1.html", "Б.HTM", "а.md", "а.exe", "а.html.exe", "а.hta", "html"]
    {
        fs::write(p.dir.join(name), "а").unwrap();
    }
    fs::create_dir(p.dir.join("папка.html")).unwrap();
    let opened = |path: &str| {
        let seen = std::sync::Mutex::new(vec![]);
        let answer = p.files.open_page(p.root, path, &|path| {
            seen.lock().unwrap().push(path.to_owned());
            Ok(())
        });
        (answer.map_err(|e| e.code), seen.into_inner().unwrap())
    };
    for (given, end) in
        [("Статии/стр №1.html", r"\Проект\Статии\стр №1.html"), ("Б.HTM", r"\Проект\Б.HTM")]
    {
        let (answer, seen) = opened(given);
        assert_eq!((answer, seen.len()), (Ok(()), 1), "{given}");
        assert!(seen[0].ends_with(end) && seen[0].get(1..3) == Some(r":\"), "{}", seen[0]);
    }
    for given in ["а.md", "а.exe", "а.html.exe", "а.hta", "html"] {
        assert_eq!(opened(given), (Err("notAPage"), vec![]), "{given}");
    }
    assert_eq!(opened("папка.html"), (Err("notAFile"), vec![]));
    assert_eq!(opened("няма.html"), (Err("notFound"), vec![]));
    assert_eq!(opened("а.exe:.html"), (Err("badName"), vec![]));
    assert_eq!(opened("https://example.com/a.html").0, Err("badName"));
    let failed =
        p.files.open_page(p.root, "Б.HTM", &|_| Err(std::io::Error::from_raw_os_error(2)));
    assert!(failed.is_err());
}

#[test]
fn a_picture_is_known_by_what_is_in_the_file() {
    let p = place();
    fs::write(p.dir.join("а.png"), b"\x89PNG\r\n\x1a\nabcd").unwrap();
    fs::write(p.dir.join("текст.png"), "текст").unwrap();
    let about = p.files.about(p.root, "а.png").unwrap();
    assert_eq!((about.picture, about.size), (true, 12));
    assert_eq!(about.stamp, p.files.view(p.root, "а.png", Shown::Utf8).unwrap().stamp);
    assert!(!p.files.about(p.root, "текст.png").unwrap().picture);
}

/// A second project beside the first, and a folder for the drafts of each.
fn with_drafts() -> (Place, u32, PathBuf) {
    let p = place();
    let data = p.dir.parent().unwrap().join("данни");
    let other = p.dir.parent().unwrap().join("Друг");
    fs::create_dir(&other).unwrap();
    fs::write(p.dir.join("а.md"), "на диска\n").unwrap();
    fs::write(other.join("а.md"), "на диска\n").unwrap();
    let second = p.files.allow(&other).unwrap();
    p.files.keep_drafts(p.root, &data.join("1")).unwrap();
    p.files.keep_drafts(second, &data.join("2")).unwrap();
    (p, second, data)
}

fn draft(p: &Place, path: &str, text: &str) -> Draft {
    let version = text_of(p).1;
    Draft { path: path.into(), text: text.into(), bom: false, endings: Endings::Lf, version }
}

fn text_of(p: &Place) -> (String, Mark) {
    text(p, "а.md")
}

#[test]
fn a_draft_is_kept_for_its_project_only() {
    let (p, second, _) = with_drafts();
    p.files.write_draft(p.root, draft(&p, "а.md", "мое")).unwrap();
    p.files.write_draft(second, draft(&p, "а.md", "друго")).unwrap();
    let mut back = p.files.read_draft(p.root, "а.md").unwrap();
    // A version that came from the page knows the time of the file to the millisecond only.
    back.version.stamp = text_of(&p).1.stamp;
    assert_eq!(back, draft(&p, "а.md", "мое"));
    assert_eq!(p.files.read_draft(second, "а.md").unwrap().text, "друго");
    p.files.remove_draft(p.root, "а.md").unwrap();
    assert_eq!(p.files.list_drafts(p.root).unwrap().drafts, []);
    let left = p.files.list_drafts(second).unwrap();
    assert_eq!((left.drafts.len(), left.damaged, left.unreadable), (1, 0, 0));
    assert_eq!(left.drafts[0].path, "а.md");
    assert_eq!(text_of(&p).0, "на диска\n", "the file is not touched");
    assert_eq!(fs::read_dir(&p.dir).unwrap().count(), 1);
}

#[test]
fn drafts_outlive_a_project_that_is_closed_and_go_with_one_that_is_removed() {
    let (p, second, data) = with_drafts();
    p.files.write_draft(p.root, draft(&p, "а.md", "мое")).unwrap();
    p.files.write_draft(second, draft(&p, "а.md", "друго")).unwrap();
    p.files.forget(p.root);
    assert_eq!(code(p.files.list_drafts(p.root)), "unknownRoot");
    let again = p.files.allow(&p.dir).unwrap();
    assert_eq!(code(p.files.list_drafts(again)), "noDrafts");
    p.files.keep_drafts(again, &data.join("1")).unwrap();
    assert_eq!(p.files.read_draft(again, "а.md").unwrap().text, "мое");
    remove_drafts(&data.join("1")).unwrap();
    assert!(!data.join("1").exists());
    assert_eq!(p.files.list_drafts(second).unwrap().drafts.len(), 1);
}

#[test]
fn no_folder_of_a_project_can_hold_drafts() {
    let (p, second, _) = with_drafts();
    for root in [p.root, second] {
        let refused = p.files.keep_drafts(root, &p.dir.join("чернови")).unwrap_err();
        assert_eq!(Problem::from(refused).code, "insideRoot");
    }
    assert!(!p.dir.join("чернови").exists());
}

#[test]
fn what_gets_no_draft_is_named() {
    let (p, _, data) = with_drafts();
    let refused = |path: &str, text: &str| code(p.files.write_draft(p.root, draft(&p, path, text)));
    let most = "a".repeat(DRAFT_LIMITS.text as usize);
    p.files.write_draft(p.root, draft(&p, "а.md", &most)).unwrap();
    assert_eq!(refused("а.md", &format!("{most}a")), "draftTooLarge");
    for keys in [".env", "Сайт/.ENV", ".env.local", "prod.env", ".env/auth.json"] {
        assert_eq!(refused(keys, "KEY=1"), "draftOfKeys", "{keys}");
    }
    p.files.write_draft(p.root, draft(&p, ".env.example", "KEY=")).unwrap();
    assert_eq!(fs::read_dir(data.join("1")).unwrap().count(), 2);
    assert_eq!(refused("../чужд.md", "а"), "outsideRoot");
    assert_eq!(code(p.files.read_draft(p.root, "../чужд.md")), "outsideRoot");
    assert_eq!(code(p.files.remove_draft(p.root, "../чужд.md")), "outsideRoot");
    assert_eq!(code(p.files.read_draft(p.root, "няма.md")), "notFound");
}

#[test]
fn what_keeps_a_project_is_not_renamed() {
    let p = place();
    for folder in [".git", "Архив/Вътрешен", "Архив/Друга"] {
        fs::create_dir_all(p.dir.join(folder)).unwrap();
    }
    for git in [".git", ".GIT", "./.git"] {
        assert_eq!(code(p.files.rename(p.root, git, "git")), "kept", "{git}");
    }
    assert_eq!(code(p.files.rename(p.root, "", "Друг")), "kept");

    let inner = p.files.allow(&p.dir.join("Архив/Вътрешен")).unwrap();
    assert_eq!(code(p.files.rename(p.root, "Архив", "Стар")), "kept");
    assert_eq!(code(p.files.rename(p.root, "архив/вътрешен", "Стар")), "kept");
    p.files.rename(p.root, "Архив/Друга", "Архив/Трета").unwrap();
    p.files.forget(inner);
    p.files.rename(p.root, "Архив", "Стар").unwrap();
    assert!(p.dir.join("Стар/Вътрешен").is_dir() && p.dir.join(".git").is_dir());
}

/// What would have been given to Windows, one line for each.
#[derive(Default)]
struct Given(std::sync::Mutex<Vec<String>>);

impl Given {
    fn open(&self, what: Outside<'_>) -> std::io::Result<()> {
        self.0.lock().unwrap().push(what.to_string());
        Ok(())
    }

    fn taken(&self) -> Vec<String> {
        std::mem::take(&mut self.0.lock().unwrap())
    }
}

/// A computer with Excel, with Node for `.ts`, and with a program that it calls dangerous.
fn asked(ending: &str) -> Known {
    let program =
        |line: &str| Known { has_program: true, command: Some(line.into()), ..Known::default() };
    match ending {
        "xlsx" | "py" | "md" => program(r#""C:\Office\EXCEL.EXE" "%1""#),
        "ts" => program(r#"C:\Program Files\nodejs\node.exe "%1""#),
        "exe" | "lnk" => Known { dangerous: true, ..program(r#""%1" %*"#) },
        _ => Known::default(),
    }
}

#[test]
fn a_file_goes_to_its_program_and_what_runs_does_not() {
    let p = place();
    fs::create_dir(p.dir.join("Отчети")).unwrap();
    let names = [
        "Отчети/цени, нови.xlsx",
        "Б.XLSX",
        "а.exe",
        "а.xlsx.lnk",
        "а.py",
        "а.ts",
        "а.нищо",
        "Makefile",
        ".env",
    ];
    for name in names {
        fs::write(p.dir.join(name), "а").unwrap();
    }
    let given = Given::default();
    let open = |path: &str| {
        let answer = p.files.open_file(p.root, path, &asked, &|what| given.open(what));
        (answer.map_err(|e| e.code), given.taken())
    };
    for (path, end) in [
        ("Отчети/цени, нови.xlsx", r"\Проект\Отчети\цени, нови.xlsx"),
        ("Б.XLSX", r"\Проект\Б.XLSX"),
    ] {
        let (answer, lines) = open(path);
        assert_eq!((answer, lines.len()), (Ok(()), 1), "{path}");
        assert!(lines[0].starts_with("file ") && lines[0].ends_with(end), "{lines:?}");
        assert!(!lines[0].contains(r"\\?\"), "{lines:?}");
        assert_eq!(p.files.how_opens(p.root, path, &asked), Ok(Opens::Opens));
    }
    for path in ["а.exe", "а.xlsx.lnk", "а.py", "а.ts"] {
        assert_eq!(open(path), (Err("runs"), vec![]), "{path}");
        assert_eq!(p.files.how_opens(p.root, path, &asked), Ok(Opens::Runs), "{path}");
    }
    for path in ["а.нищо", "Makefile", ".env"] {
        assert_eq!(open(path), (Err("noProgram"), vec![]), "{path}");
        assert_eq!(p.files.how_opens(p.root, path, &asked), Ok(Opens::NoProgram), "{path}");
    }
    assert_eq!(open("Отчети"), (Err("notAFile"), vec![]));
    assert_eq!(open("няма.xlsx"), (Err("notFound"), vec![]));
    assert_eq!(open("а.exe:.xlsx"), (Err("badName"), vec![]));
}

#[test]
fn a_name_that_windows_would_read_as_another_is_not_opened() {
    let p = place();
    fs::write(p.dir.join("а.exe"), "а").unwrap();
    // Only the long form of a path can make such names.
    let long = p.dir.canonicalize().unwrap();
    for name in ["а.exe ", "а.xlsx ", "а.exe."] {
        fs::write(long.join(name), "а").unwrap();
        let open = p.files.open_file(p.root, name, &asked, &|_| panic!("opened"));
        assert_eq!(code(open), "badName", "{name:?}");
        let show = p.files.show_in_folder(p.root, name, &|_| panic!("shown"));
        assert_eq!(code(show), "badName", "{name:?}");
        fs::remove_file(long.join(name)).unwrap();
    }
}

#[test]
fn the_answer_of_windows_is_told() {
    let p = place();
    fs::write(p.dir.join("а.xlsx"), "а").unwrap();
    let failed = |number: i32| {
        let open = |_: Outside<'_>| Err(std::io::Error::from_raw_os_error(number));
        code(p.files.open_file(p.root, "а.xlsx", &asked, &open))
    };
    assert_eq!(failed(1155), "noProgram");
    assert_eq!(failed(2), "notFound");
    assert_eq!(failed(5), "accessDenied");
}

#[test]
fn a_file_is_shown_in_its_folder_and_a_folder_is_opened() {
    let p = place();
    fs::create_dir(p.dir.join("Отчети")).unwrap();
    // What runs may be shown: he starts it himself from there.
    fs::write(p.dir.join("Отчети/а.exe"), "а").unwrap();
    let given = Given::default();
    let end = |lines: Vec<String>| {
        assert_eq!(lines.len(), 1);
        let (what, path) = lines[0].split_once(' ').unwrap();
        (what.to_owned(), path[path.find(r"\Проект").unwrap()..].to_owned())
    };
    p.files.show_in_folder(p.root, "Отчети/а.exe", &|what| given.open(what)).unwrap();
    assert_eq!(end(given.taken()), ("shown".into(), r"\Проект\Отчети\а.exe".into()));
    p.files.open_folder(p.root, "Отчети", &|what| given.open(what)).unwrap();
    assert_eq!(end(given.taken()), ("folder".into(), r"\Проект\Отчети".into()));
    p.files.open_folder(p.root, "", &|what| given.open(what)).unwrap();
    assert_eq!(end(given.taken()), ("folder".into(), r"\Проект".into()));
    let not = |answer: Answer<()>| (code(answer), given.taken().len());
    assert_eq!(
        not(p.files.open_folder(p.root, "Отчети/а.exe", &|w| given.open(w))),
        ("notAFolder", 0)
    );
    assert_eq!(not(p.files.show_in_folder(p.root, "", &|w| given.open(w))), ("badName", 0));
    assert_eq!(not(p.files.show_in_folder(p.root, "няма", &|w| given.open(w))), ("notFound", 0));
}

#[test]
fn the_whole_path_is_told_by_the_names_in_the_tree() {
    let p = place();
    fs::create_dir(p.dir.join("Отчети")).unwrap();
    fs::write(p.dir.join("Отчети/цени, нови.xlsx"), "а").unwrap();
    let whole = |path: &str| p.files.whole_path(p.root, path);
    let root = whole("").unwrap();
    assert!(root.ends_with(r"\Проект") && !root.contains(r"\\?\"), "{root}");
    assert_eq!(whole("Отчети"), Ok(format!(r"{root}\Отчети")));
    let file = whole("Отчети/цени, нови.xlsx").unwrap();
    assert_eq!(file, format!(r"{root}\Отчети\цени, нови.xlsx"));
    // What is copied is the file itself.
    assert!(std::path::Path::new(&file).is_file());
    for (path, why) in [("няма", "notFound"), ("няма/а", "folderGone"), ("../а", "outsideRoot")]
    {
        assert_eq!(code(whole(path)), why, "{path}");
    }
}

/// Made with `mklink /J`, which asks for no rights: a link to a folder outside, and one inside.
#[test]
fn a_link_counts_by_what_it_leads_to() {
    let p = place();
    let outside = p.dir.parent().unwrap().join("Извън");
    fs::create_dir(&outside).unwrap();
    fs::create_dir(p.dir.join("Отчети")).unwrap();
    fs::write(outside.join("а.xlsx"), "а").unwrap();
    fs::write(p.dir.join("Отчети/а.xlsx"), "а").unwrap();
    for (link, to) in [("навън", &outside), ("навътре", &p.dir.join("Отчети"))] {
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .args([&p.dir.join(link), to])
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
    }
    let no = |_: Outside<'_>| -> std::io::Result<()> { panic!("opened") };
    for path in ["навън", "навън/а.xlsx"] {
        assert_eq!(code(p.files.open_file(p.root, path, &asked, &no)), "outsideRoot", "{path}");
        assert_eq!(code(p.files.show_in_folder(p.root, path, &no)), "outsideRoot", "{path}");
        assert_eq!(code(p.files.open_folder(p.root, path, &no)), "outsideRoot", "{path}");
        assert_eq!(code(p.files.how_opens(p.root, path, &asked)), "outsideRoot", "{path}");
    }
    // A link has a path of its own in the project. What lies behind one that leads out does not.
    assert!(p.files.whole_path(p.root, "навън").unwrap().ends_with(r"\Проект\навън"));
    assert_eq!(code(p.files.whole_path(p.root, "навън/а.xlsx")), "outsideRoot");
    let given = Given::default();
    p.files.open_file(p.root, "навътре/а.xlsx", &asked, &|what| given.open(what)).unwrap();
    assert!(given.taken()[0].ends_with(r"\Проект\Отчети\а.xlsx"));
    assert_eq!(p.files.how_opens(p.root, "навътре", &asked), Ok(Opens::Folder));
}

#[test]
fn a_path_too_long_for_other_programs_is_said() {
    let p = place();
    let deep = ["а".repeat(120), "б".repeat(120)].join("/");
    let long = p.dir.canonicalize().unwrap();
    fs::create_dir_all(long.join(deep.replace('/', r"\"))).unwrap();
    let path = format!("{deep}/а.xlsx");
    fs::write(long.join(path.replace('/', r"\")), "а").unwrap();
    let open = p.files.open_file(p.root, &path, &asked, &|_| panic!("opened"));
    assert_eq!(code(open), "longPath");
    // So that the folder of the test can go.
    fs::remove_dir_all(long.join("а".repeat(120))).unwrap();
}
