//! Real files in a temporary folder that each test makes and removes.
use desk_files::*;
use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

const MB: u64 = 1 << 20;

struct Place {
    _temp: tempfile::TempDir,
    dir: PathBuf,
    root: Root,
}

fn place() -> Place {
    let temp = tempfile::tempdir().unwrap();
    // The \\?\ form, so that the tests themselves can use long paths.
    let dir = temp.path().canonicalize().unwrap().join("Проба с интервали");
    fs::create_dir(&dir).unwrap();
    let root = Root::open(&dir).unwrap();
    Place { _temp: temp, dir, root }
}

fn p(s: &str) -> &Path {
    Path::new(s)
}

fn text(root: &Root, file: &str) -> TextFile {
    match root.read(p(file), MB).unwrap() {
        Opened::Text(t) => t,
        other => panic!("{other:?}"),
    }
}

fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<_> =
        fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    v.sort();
    v
}

fn junction(link: &Path, target: &Path) {
    let plain = |p: &Path| p.to_str().unwrap().trim_start_matches(r"\\?\").to_owned();
    let made = std::process::Command::new("cmd")
        .args(["/d", "/c", "mklink", "/J", &plain(link), &plain(target)])
        .output()
        .unwrap();
    assert!(made.status.success(), "the junction was not made");
}

macro_rules! refused {
    ($call:expr, $error:pat) => {
        match $call {
            Err($error) => {}
            other => panic!("expected {}, got {other:?}", stringify!($error)),
        }
    };
}

// ---- allowed roots

#[test]
fn paths_that_leave_the_root_are_refused() {
    let t = place();
    fs::write(t.dir.parent().unwrap().join("тайна.txt"), "x").unwrap();
    for bad in [
        "../тайна.txt",
        r"a\..\..\тайна.txt",
        r"C:\Windows\win.ini",
        r"\Windows",
        r"\\server\share\x",
        "C:x",
    ] {
        refused!(t.root.read(p(bad), MB), FileError::OutsideRoot);
        refused!(t.root.list(p(bad)), FileError::OutsideRoot);
        refused!(t.root.create_file(p(bad)), FileError::OutsideRoot);
        refused!(t.root.create_folder(p(bad)), FileError::OutsideRoot);
        refused!(t.root.rename(p(bad), p("ново")), FileError::OutsideRoot);
    }
    fs::write(t.dir.join("мой.txt"), "x").unwrap();
    refused!(t.root.rename(p("мой.txt"), p("../навън.txt")), FileError::OutsideRoot);
}

#[test]
fn a_neighbour_whose_name_begins_like_the_root_is_outside() {
    let t = place();
    let neighbour = t.dir.with_file_name("Проба с интервали 2");
    fs::create_dir(&neighbour).unwrap();
    junction(&t.dir.join("връзка"), &neighbour);
    refused!(t.root.list(p("връзка")), FileError::OutsideRoot);
}

#[test]
fn a_junction_that_leads_out_is_shown_but_not_followed() {
    let t = place();
    let away = tempfile::tempdir().unwrap();
    fs::write(away.path().join("чужд.md"), "чуждо").unwrap();
    junction(&t.dir.join("навън"), away.path());

    let level = t.root.list(p("")).unwrap();
    assert_eq!(level.portion(0, 9)[0].kind, Kind::Link);
    refused!(t.root.list(p("навън")), FileError::OutsideRoot);
    refused!(t.root.read(p("навън/чужд.md"), MB), FileError::OutsideRoot);
    refused!(t.root.view(p("навън/чужд.md"), Encoding::Utf8, MB), FileError::OutsideRoot);
    refused!(t.root.create_file(p("навън/нов.md")), FileError::OutsideRoot);
    refused!(t.root.create_folder(p("навън/нова")), FileError::OutsideRoot);
    refused!(t.root.rename(p("навън/чужд.md"), p("взет.md")), FileError::OutsideRoot);
    let same = Root::open(away.path()).unwrap();
    let version = text(&same, "чужд.md").version;
    refused!(t.root.save(p("навън/чужд.md"), &version, "x"), FileError::OutsideRoot);
    assert_eq!(names(away.path()), ["чужд.md"]);
}

#[test]
fn a_junction_inside_the_root_works() {
    let t = place();
    fs::create_dir(t.dir.join("папка")).unwrap();
    fs::write(t.dir.join("папка/а.md"), "а").unwrap();
    junction(&t.dir.join("пряк път"), &t.dir.join("папка"));
    assert_eq!(text(&t.root, "пряк път/а.md").text, "а");
}

#[test]
fn a_symbolic_link_that_leads_out_is_refused() {
    let t = place();
    let away = tempfile::tempdir().unwrap();
    fs::write(away.path().join("чужд.md"), "чуждо").unwrap();
    match std::os::windows::fs::symlink_file(away.path().join("чужд.md"), t.dir.join("връзка.md"))
    {
        Err(e) if e.raw_os_error() == Some(1314) => {
            eprintln!("NOT RUN: this Windows user cannot make symbolic links");
        }
        made => {
            made.unwrap();
            refused!(t.root.read(p("връзка.md"), MB), FileError::OutsideRoot);
        }
    }
}

#[test]
fn long_paths_with_cyrillic_and_spaces_work() {
    let t = place();
    let mut rel = PathBuf::new();
    for i in 0..5 {
        rel.push(format!("Много дълго име на папка с интервали и кирилица номер {i}"));
        t.root.create_folder(&rel).unwrap();
    }
    let file = rel.join("бележка.md");
    assert!(file.to_str().unwrap().chars().count() > 260);
    t.root.create_file(&file).unwrap();
    let Opened::Text(empty) = t.root.read(&file, MB).unwrap() else { panic!() };
    t.root.save(&file, &empty.version, "дълъг път\n").unwrap();
    let renamed = rel.join("преименувана.md");
    t.root.rename(&file, &renamed).unwrap();
    assert_eq!(fs::read_to_string(t.dir.join(&renamed)).unwrap(), "дълъг път\n");
    assert_eq!(t.root.list(&rel).unwrap().len(), 1);
}

// ---- listing

#[test]
fn one_level_folders_first_then_names_without_case() {
    let t = place();
    for d in ["яма", "Архив"] {
        fs::create_dir(t.dir.join(d)).unwrap();
    }
    fs::write(t.dir.join("Архив/вътре.md"), "x").unwrap();
    for f in ["б.md", "А.md", "В.md", "a.md", "Z.md"] {
        fs::write(t.dir.join(f), "12345").unwrap();
    }
    let level = t.root.list(p("")).unwrap();
    let got: Vec<_> = level.portion(0, 100).iter().map(|e| e.name.to_str().unwrap()).collect();
    assert_eq!(got, ["Архив", "яма", "a.md", "Z.md", "А.md", "б.md", "В.md"]);
    let file = &level.portion(2, 1)[0];
    assert_eq!((file.kind, file.size), (Kind::File, 5));
    assert_eq!(file.modified, fs::metadata(t.dir.join("a.md")).unwrap().modified().ok());
}

#[test]
fn portions_cover_the_level_once() {
    let t = place();
    for i in 0..25 {
        fs::write(t.dir.join(format!("{i:02}")), "").unwrap();
    }
    let level = t.root.list(p("")).unwrap();
    let sizes: Vec<_> = (0..4).map(|i| level.portion(i * 10, 10).len()).collect();
    assert_eq!(sizes, [10, 10, 5, 0]);
    assert_eq!(level.portion(10, 10)[0].name, OsStr::new("10"));
}

#[test]
fn a_file_or_a_missing_folder_is_not_listed() {
    let t = place();
    fs::write(t.dir.join("а.md"), "").unwrap();
    refused!(t.root.list(p("а.md")), FileError::NotAFolder);
    refused!(t.root.list(p("няма")), FileError::NotFound);
}

// ---- reading

#[test]
fn text_comes_with_mark_endings_and_version() {
    let t = place();
    for (name, bytes, bom, endings) in [
        ("lf", "а\nб\n", false, LineEndings::Lf),
        ("crlf", "а\r\nб\r\n", false, LineEndings::CrLf),
        ("cr", "а\rб\r", false, LineEndings::Cr),
        ("mixed", "а\r\nб\n", false, LineEndings::Mixed),
        ("bom", "\u{feff}а\nб\n", true, LineEndings::Lf),
    ] {
        fs::write(t.dir.join(name), bytes).unwrap();
        let got = text(&t.root, name);
        assert_eq!(
            (got.text.as_str(), got.bom, got.line_endings),
            ("а\nб\n", bom, endings),
            "{name}"
        );
        assert_eq!(got.version.size, bytes.len() as u64);
    }
    fs::write(t.dir.join("ред"), "без край").unwrap();
    assert_eq!(text(&t.root, "ред").line_endings, LineEndings::None);
}

#[test]
fn windows_1251_is_view_only_and_reads_when_chosen() {
    let t = place();
    // "Здравей, Ѝ" has no such letter in windows-1251; this is "Щъркел ѝ" without the last word.
    let bytes = [0xD9, 0xFA, 0xF0, 0xEA, 0xE5, 0xEB, 0x0D, 0x0A];
    fs::write(t.dir.join("стар.txt"), bytes).unwrap();
    let got = t.root.read(p("стар.txt"), MB).unwrap();
    assert!(matches!(got, Opened::ViewOnly(WhyViewOnly::NotUtf8)), "{got:?}");
    let view = t.root.view(p("стар.txt"), Encoding::Windows1251, MB).unwrap();
    assert_eq!((view.text.as_str(), view.truncated), ("Щъркел\r\n", false));
}

#[test]
fn a_file_over_the_limit_is_view_only_and_not_cut_inside_a_letter() {
    let t = place();
    fs::write(t.dir.join("голям.md"), "я".repeat(100)).unwrap();
    let got = t.root.read(p("голям.md"), 199).unwrap();
    assert!(matches!(got, Opened::ViewOnly(WhyViewOnly::TooLarge { size: 200 })), "{got:?}");
    assert!(matches!(t.root.read(p("голям.md"), 200).unwrap(), Opened::Text(_)));
    let view = t.root.view(p("голям.md"), Encoding::Utf8, 51).unwrap();
    assert_eq!((view.text, view.size, view.truncated), ("я".repeat(25), 200, true));
}

#[test]
fn a_folder_is_not_read_as_a_file() {
    let t = place();
    fs::create_dir(t.dir.join("папка")).unwrap();
    refused!(t.root.read(p("папка"), MB), FileError::NotAFile);
    refused!(t.root.read(p("няма.md"), MB), FileError::NotFound);
    refused!(t.root.read(p("няма/няма.md"), MB), FileError::FolderGone);
}

// ---- saving

#[test]
fn mark_and_endings_stay_as_they_were() {
    let t = place();
    for (name, before, after) in [
        ("lf", "а\nб\n", "а\nново\nб\n"),
        ("crlf", "а\r\nб\r\n", "а\r\nново\r\nб\r\n"),
        ("cr", "а\rб\r", "а\rново\rб\r"),
        ("bom crlf", "\u{feff}а\r\nб\r\n", "\u{feff}а\r\nново\r\nб\r\n"),
    ] {
        fs::write(t.dir.join(name), before).unwrap();
        let read = text(&t.root, name);
        t.root.save(p(name), &read.version, "а\nново\nб\n").unwrap();
        assert_eq!(fs::read_to_string(t.dir.join(name)).unwrap(), after, "{name}");
    }
}

#[test]
fn mixed_endings_change_only_where_the_text_was_edited() {
    let t = place();
    fs::write(t.dir.join("смес"), "1\r\n2\n3\r\n4\n5\r\n6\n7\r\nкрай").unwrap();
    let read = text(&t.root, "смес");
    assert_eq!(read.text, "1\n2\n3\n4\n5\n6\n7\nкрай");
    // Two edits far apart; the lines between them were not touched.
    t.root.save(p("смес"), &read.version, "1\nдве\n3\n4\n5\n6\nседем\nкрай").unwrap();
    let got = fs::read_to_string(t.dir.join("смес")).unwrap();
    assert_eq!(got, "1\r\nдве\n3\r\n4\n5\r\n6\nседем\r\nкрай");
}

#[test]
fn the_answer_of_a_save_is_the_version_for_the_next_one() {
    let t = place();
    fs::write(t.dir.join("а.md"), "1\n").unwrap();
    let first = text(&t.root, "а.md").version;
    let second = t.root.save(p("а.md"), &first, "2\n").unwrap();
    t.root.save(p("а.md"), &second, "3\n").unwrap();
    refused!(t.root.save(p("а.md"), &first, "4\n"), FileError::Conflict { .. });
    assert_eq!(fs::read_to_string(t.dir.join("а.md")).unwrap(), "3\n");
}

#[test]
fn a_change_by_another_program_is_a_conflict_and_stays() {
    let t = place();
    let file = t.dir.join("а.md");
    fs::write(&file, "мое\n").unwrap();
    let read = text(&t.root, "а.md");
    // Same length, and the old time put back: only the contents tell.
    let time = fs::metadata(&file).unwrap().modified().unwrap();
    fs::write(&file, "тво\n").unwrap();
    OpenOptions::new().write(true).open(&file).unwrap().set_modified(time).unwrap();
    match t.root.save(p("а.md"), &read.version, "редакция\n") {
        Err(FileError::Conflict { read: was, on_disk }) => {
            assert_eq!(was, read.version);
            assert_eq!(on_disk, text(&t.root, "а.md").version);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(fs::read_to_string(&file).unwrap(), "тво\n");
    assert_eq!(names(&t.dir), ["а.md"]);
}

#[test]
fn a_touched_file_with_the_same_contents_is_no_conflict() {
    let t = place();
    fs::write(t.dir.join("а.md"), "1\n").unwrap();
    let read = text(&t.root, "а.md");
    fs::write(t.dir.join("а.md"), "1\n").unwrap();
    t.root.save(p("а.md"), &read.version, "2\n").unwrap();
}

#[test]
fn a_save_without_a_change_does_not_touch_the_file() {
    let t = place();
    let file = t.dir.join("а.md");
    fs::write(&file, "1\r\n2\n").unwrap();
    let time = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
    OpenOptions::new().write(true).open(&file).unwrap().set_modified(time).unwrap();
    let read = text(&t.root, "а.md");
    t.root.save(p("а.md"), &read.version, &read.text).unwrap();
    assert_eq!(fs::metadata(&file).unwrap().modified().unwrap(), time);
}

#[test]
fn a_read_only_file_is_refused() {
    let t = place();
    let file = t.dir.join("а.md");
    fs::write(&file, "1\n").unwrap();
    let read = text(&t.root, "а.md");
    let set = |on| {
        let mut rights = fs::metadata(&file).unwrap().permissions();
        rights.set_readonly(on);
        fs::set_permissions(&file, rights).unwrap();
    };
    set(true);
    refused!(t.root.save(p("а.md"), &read.version, "2\n"), FileError::ReadOnly);
    assert_eq!((fs::read_to_string(&file).unwrap().as_str(), names(&t.dir).len()), ("1\n", 1));
    set(false);
}

#[test]
fn a_file_held_by_another_program_is_refused() {
    let t = place();
    let file = t.dir.join("а.md");
    fs::write(&file, "1\n").unwrap();
    let read = text(&t.root, "а.md");
    // 0: nobody else may open it. 1: others may read, not replace. 7 with a writer: it is being written.
    for (share, write) in [(0, false), (1, false), (7, true)] {
        let held =
            OpenOptions::new().read(true).write(write).share_mode(share).open(&file).unwrap();
        refused!(t.root.save(p("а.md"), &read.version, "2\n"), FileError::Locked);
        drop(held);
        assert_eq!((fs::read_to_string(&file).unwrap().as_str(), names(&t.dir).len()), ("1\n", 1));
    }
    t.root.save(p("а.md"), &read.version, "2\n").unwrap();
}

#[test]
fn a_file_or_folder_that_is_gone_is_an_error() {
    let t = place();
    fs::create_dir(t.dir.join("папка")).unwrap();
    fs::write(t.dir.join("папка/а.md"), "1\n").unwrap();
    let version = text(&t.root, "папка/а.md").version;
    fs::remove_file(t.dir.join("папка/а.md")).unwrap();
    refused!(t.root.save(p("папка/а.md"), &version, "2\n"), FileError::NotFound);
    fs::remove_dir(t.dir.join("папка")).unwrap();
    refused!(t.root.save(p("папка/а.md"), &version, "2\n"), FileError::FolderGone);
    assert!(names(&t.dir).is_empty());
}

#[test]
fn a_file_that_is_not_utf8_is_not_saved() {
    let t = place();
    fs::write(t.dir.join("стар.txt"), [0xD9, 0xFA]).unwrap();
    fs::write(t.dir.join("същият.txt"), "a").unwrap();
    let mut version = text(&t.root, "същият.txt").version;
    version = match t.root.save(p("стар.txt"), &version, "x") {
        Err(FileError::Conflict { on_disk, .. }) => on_disk,
        other => panic!("{other:?}"),
    };
    refused!(t.root.save(p("стар.txt"), &version, "x"), FileError::NotUtf8);
    assert_eq!(fs::read(t.dir.join("стар.txt")).unwrap(), [0xD9, 0xFA]);
}

#[test]
fn a_save_keeps_what_windows_knows_about_the_file() {
    let t = place();
    let file = t.dir.join("а.md");
    fs::write(&file, "1\n").unwrap();
    fs::write(t.dir.join("а.md:бележка"), "поток").unwrap();
    let before = fs::metadata(&file).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(30));
    let read = text(&t.root, "а.md");
    t.root.save(p("а.md"), &read.version, "2\n").unwrap();
    assert_eq!(fs::metadata(&file).unwrap().creation_time(), before.creation_time());
    assert_eq!(fs::read_to_string(t.dir.join("а.md:бележка")).unwrap(), "поток");
}

// ---- a new file with a text

#[test]
fn a_new_file_gets_the_text_the_mark_and_the_endings() {
    let t = place();
    fs::create_dir(t.dir.join("папка")).unwrap();
    for (name, bom, endings, on_disk) in [
        ("lf.md", false, LineEndings::Lf, "а\nб\n"),
        ("crlf.md", true, LineEndings::CrLf, "\u{feff}а\r\nб\r\n"),
        ("cr.md", false, LineEndings::Cr, "а\rб\r"),
        // Which line had which ending is not known for a new file.
        ("mixed.md", false, LineEndings::Mixed, "а\nб\n"),
        ("none.md", true, LineEndings::None, "\u{feff}а\nб\n"),
    ] {
        let path = Path::new("папка").join(name);
        let version = t.root.create_text(&path, "а\nб\n", bom, endings).unwrap();
        assert_eq!(fs::read_to_string(t.dir.join(&path)).unwrap(), on_disk, "{name}");
        assert_eq!(text(&t.root, path.to_str().unwrap()).version, version, "{name}");
    }
}

#[test]
fn a_new_text_replaces_nothing_and_stays_inside() {
    let t = place();
    fs::write(t.dir.join("а.md"), "старо").unwrap();
    let new = |path: &str| t.root.create_text(p(path), "ново", false, LineEndings::Lf);
    refused!(new("а.md"), FileError::AlreadyExists);
    refused!(new("../навън.md"), FileError::OutsideRoot);
    refused!(new("няма/а.md"), FileError::FolderGone);
    refused!(new("CON.md"), FileError::BadName);
    assert_eq!(fs::read_to_string(t.dir.join("а.md")).unwrap(), "старо");
    assert_eq!(names(&t.dir), ["а.md"]);
}

// ---- creating and renaming

#[test]
fn nothing_that_exists_is_replaced() {
    let t = place();
    t.root.create_folder(p("папка")).unwrap();
    t.root.create_file(p("папка/а.md")).unwrap();
    fs::write(t.dir.join("папка/а.md"), "а").unwrap();
    fs::write(t.dir.join("папка/б.md"), "б").unwrap();
    refused!(t.root.create_file(p("папка/а.md")), FileError::AlreadyExists);
    refused!(t.root.create_folder(p("папка")), FileError::AlreadyExists);
    refused!(t.root.create_folder(p("папка/а.md")), FileError::AlreadyExists);
    refused!(t.root.rename(p("папка/б.md"), p("папка/а.md")), FileError::AlreadyExists);
    assert_eq!(fs::read_to_string(t.dir.join("папка/а.md")).unwrap(), "а");
    assert_eq!(fs::read_to_string(t.dir.join("папка/б.md")).unwrap(), "б");
}

#[test]
fn a_rename_moves_and_can_change_only_the_case() {
    let t = place();
    t.root.create_folder(p("папка")).unwrap();
    t.root.create_file(p("бележка.md")).unwrap();
    t.root.rename(p("бележка.md"), p("Бележка.md")).unwrap();
    assert_eq!(names(&t.dir), ["Бележка.md", "папка"]);
    t.root.rename(p("Бележка.md"), p("папка/б.md")).unwrap();
    t.root.rename(p("папка"), p("Друга")).unwrap();
    assert_eq!(names(&t.dir.join("Друга")), ["б.md"]);
}

#[test]
fn renaming_a_junction_leaves_its_target_alone() {
    let t = place();
    let away = tempfile::tempdir().unwrap();
    fs::write(away.path().join("чужд.md"), "").unwrap();
    junction(&t.dir.join("стар"), away.path());
    t.root.rename(p("стар"), p("нов")).unwrap();
    assert_eq!(t.root.list(p("")).unwrap().portion(0, 9)[0].kind, Kind::Link);
    assert_eq!(names(away.path()), ["чужд.md"]);
}

#[test]
fn names_that_windows_cannot_use_are_refused() {
    let t = place();
    t.root.create_file(p("а.md")).unwrap();
    for bad in ["а.", "а ", "а?", "а|б", "а<", "NUL", "con.txt", "Lpt1.md", "а\tб", ""] {
        refused!(t.root.create_file(p(bad)), FileError::BadName);
        refused!(t.root.create_folder(p(bad)), FileError::BadName);
        refused!(t.root.rename(p("а.md"), p(bad)), FileError::BadName);
    }
    // A colon would write into a hidden stream of the file.
    refused!(t.root.create_file(p("а.md:скрит")), FileError::BadName);
    refused!(t.root.create_file(p("няма/а.md")), FileError::FolderGone);
    refused!(t.root.rename(p(""), p("друго")), FileError::BadName);
    refused!(t.root.rename(p("няма.md"), p("друго")), FileError::NotFound);
    assert_eq!(names(&t.dir), ["а.md"]);
}

// ---- search by name

fn found(root: &Root, words: &str, skip: &[&str]) -> Vec<String> {
    let mut all = vec![];
    let what = Search { words, skip, portion: 2 };
    let end = root
        .search(&what, &AtomicBool::new(false), |part| {
            assert!(!part.is_empty() && part.len() <= 2);
            all.extend(part.into_iter().map(|f| f.path.to_str().unwrap().replace('\\', "/")));
        })
        .unwrap();
    assert_eq!((end.found, end.cancelled), (all.len(), false));
    all.sort();
    all
}

#[test]
fn search_finds_names_without_case_and_skips_heavy_folders() {
    let t = place();
    for d in ["Документи/Стари", "node_modules/x", ".git", "Target"] {
        fs::create_dir_all(t.dir.join(d)).unwrap();
        fs::write(t.dir.join(d).join("ВОДОРОД план.md"), "").unwrap();
    }
    fs::write(t.dir.join("водород.txt"), "").unwrap();
    fs::write(t.dir.join("друго.txt"), "").unwrap();
    assert_eq!(
        found(&t.root, "Водород", DEFAULT_SKIP),
        ["Документи/Стари/ВОДОРОД план.md", "водород.txt"]
    );
    assert_eq!(found(&t.root, "план водо", DEFAULT_SKIP), ["Документи/Стари/ВОДОРОД план.md"]);
    assert_eq!(found(&t.root, "водород", &[]).len(), 5);
    assert_eq!(found(&t.root, "стари", DEFAULT_SKIP), ["Документи/Стари"]);
    assert!(found(&t.root, "  ", DEFAULT_SKIP).is_empty());
}

#[test]
fn search_does_not_go_through_a_junction() {
    let t = place();
    let away = tempfile::tempdir().unwrap();
    fs::write(away.path().join("чужд.md"), "").unwrap();
    junction(&t.dir.join("навън"), away.path());
    junction(&t.dir.join("кръг"), &t.dir);
    assert!(found(&t.root, "чужд", DEFAULT_SKIP).is_empty());
    assert_eq!(found(&t.root, "навън", DEFAULT_SKIP), ["навън"]);
}

#[test]
fn a_cancelled_search_stops() {
    let t = place();
    for i in 0..50 {
        fs::write(t.dir.join(format!("файл {i}")), "").unwrap();
    }
    let cancel = AtomicBool::new(false);
    let mut portions = 0;
    let end = t
        .root
        .search(&Search { words: "файл", skip: &[], portion: 5 }, &cancel, |_| {
            portions += 1;
            cancel.store(true, Ordering::Relaxed);
        })
        .unwrap();
    assert_eq!((portions, end.cancelled, end.found), (1, true, 5));
}
