//! On projects that each test makes for itself in the temporary folder. Git gets an empty file as the
//! settings of the user and none of the computer.

mod common;

use common::*;
use desk_versions::{Ask, Disk, Kind, Left, Middle, Refused, Room, Versions, Why};
use std::fs::{self, OpenOptions};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

fn left(all: &[Left]) -> Vec<(&str, bool, Why)> {
    all.iter().map(|left| (left.path.as_str(), left.folder, left.why)).collect()
}

fn paths(all: &[desk_versions::Change]) -> Vec<&str> {
    all.iter().map(|change| change.path.as_str()).collect()
}

fn holds(all: &[u8], what: &str) -> bool {
    all.windows(what.len()).any(|some| some == what.as_bytes())
}

#[test]
fn a_version_holds_the_bytes_and_says_what_it_left_out() {
    let place = Place::with(&[
        (".gitignore", "node_modules/\n*.log\n"),
        (".gitattributes", "* text eol=crlf\n"),
        ("а.md", "едно\nдве\n"),
        ("под/б.txt", "\u{feff}с марка\r\n"),
        (".env", "KEY=НИКОГА-1\n"),
    ]);
    place.write("нов.md", "нов");
    place.write("под/ключ.pem", "НИКОГА-2");
    place.write("credentials.ts", "export {}");
    place.write("данни.sqlite", "НИКОГА-3");
    place.write("данни.sqlite-wal", "НИКОГА-4");
    place.write("node_modules/a/b.js", "НИКОГА-5");
    place.write("под/а.log", "НИКОГА-6");
    fs::create_dir_all(place.root.join("uploads/празна")).unwrap();
    let before = whole(&place.root);
    let done = place.keep("  работи входът ");
    assert_eq!(whole(&place.root), before, "the project and its .git are as they were");

    assert_eq!(
        left(&done.left),
        [
            (".env", false, Why::Key),
            ("node_modules", true, Why::Ignored),
            ("данни.sqlite", false, Why::Database),
            ("данни.sqlite-wal", false, Why::Database),
            ("под/а.log", false, Why::Ignored),
            ("под/ключ.pem", false, Why::Key),
        ]
    );
    assert_eq!((done.files, done.perhaps), (6, vec!["credentials.ts".to_owned()]));
    assert!(done.moved.is_empty());
    // No filter of Git and no ends of lines: the bytes.
    assert_eq!(place.file(done.number, "а.md").unwrap(), "едно\nдве\n".as_bytes());
    assert_eq!(place.file(done.number, "под/б.txt").unwrap(), "\u{feff}с марка\r\n".as_bytes());
    assert_eq!(place.file(done.number, ".env"), None);
    assert!(!holds(&place.all_bytes(), "НИКОГА"));

    let listed = place.versions.list(ONE).unwrap();
    let [one] = &*listed.versions else { panic!("{listed:?}") };
    assert_eq!((one.name.as_str(), one.files, &one.kind), ("работи входът", 6, &Kind::Asked));
    assert_eq!(one.branch.as_deref(), Some("главен"));
    assert_eq!(one.commit.as_deref(), Some(place.run(&["rev-parse", "HEAD"]).trim()));
    assert_eq!((one.frees, one.frees), (listed.bytes, done.added));
    assert_eq!(place.versions.left(ONE, done.number).unwrap(), done.left);
    let same = place.compare(done.number);
    assert_eq!((same.same, same.gone.len(), same.changed.len(), same.come.len()), (6, 0, 0, 0));
    assert!(same.blocked.is_empty(), "{same:?}");
}

#[test]
fn without_git_all_goes_but_what_programs_make_again() {
    let place = Place::plain(&[
        ("а.md", "1"),
        ("package.json", "{}"),
        ("node_modules/a.js", "1"),
        ("dist/a.js", "1"),
        ("скрито.log", "1"),
    ]);
    let done = place.keep("");
    assert_eq!(
        left(&done.left),
        [("dist", true, Why::MadeAgain), ("node_modules", true, Why::MadeAgain)]
    );
    assert_eq!(done.files, 3);
    let about = place.versions.list(ONE).unwrap().versions.remove(0);
    assert_eq!((about.branch, about.commit), (None, None));
}

#[test]
fn a_project_that_a_larger_repository_does_not_see_is_kept_all_the_same() {
    let mut place = Place::with(&[(".gitignore", "скрито/\n"), ("скрито/вътре/а.md", "1")]);
    place.root = place.root.join("скрито/вътре");
    assert_eq!(place.keep("").files, 1);
}

#[test]
fn a_second_version_adds_only_what_is_new_and_a_removal_takes_only_what_nobody_needs() {
    let place = Place::with(&[("а.md", "а"), ("б.md", "същото"), ("в.md", "същото")]);
    let first = place.keep("първа");
    place.write("а.md", "ново");
    let second = place.keep("втора");
    assert!(second.number > first.number);
    assert!(second.added > 0 && second.added < first.added, "{first:?} {second:?}");
    let listed = place.versions.list(ONE).unwrap();
    assert_eq!(listed.versions.iter().map(|v| &*v.name).collect::<Vec<_>>(), ["втора", "първа"]);
    assert!(listed.versions.iter().all(|v| v.frees > 0 && v.frees < listed.bytes));

    let frees = listed.versions[1].frees;
    assert_eq!(place.versions.remove(ONE, first.number), Ok(frees));
    assert_eq!(place.versions.remove(ONE, first.number), Err(Refused::NoVersion));
    for path in ["а.md", "б.md", "в.md"] {
        assert!(place.file(second.number, path).is_some(), "{path}");
    }
    assert!(place.versions.remove(ONE, second.number).unwrap() > 0);
    assert_eq!(place.versions.list(ONE).unwrap(), Default::default());

    place.keep("трета");
    place.versions.remove_all(ONE).unwrap();
    place.versions.remove_all(ONE).unwrap();
    assert!(!place.data.join("versions/project-7").exists());
}

#[test]
fn the_list_says_what_goes_what_changes_and_what_comes() {
    let place = Place::with(&[
        (".gitignore", "тежко/\n"),
        ("стои.md", "1"),
        ("сменен.md", "1"),
        ("махнат.md", "1"),
        ("Readme.md", "1"),
        ("файл", "1"),
        ("папка/вътре.md", "1"),
        ("тежко/а.bin", "1"),
    ]);
    let done = place.keep("");
    place.write("сменен.md", "2");
    place.remove("махнат.md");
    place.write("нов.md", "2");
    place.write("тежко/б.bin", "2");
    fs::rename(place.root.join("Readme.md"), place.root.join("README.md")).unwrap();
    // A file that became a folder, and a folder that became a file.
    place.remove("файл");
    place.write("файл/вътре.md", "2");
    place.remove("папка/вътре.md");
    fs::remove_dir(place.root.join("папка")).unwrap();
    place.write("папка", "2");
    let all = place.compare(done.number);
    assert_eq!(paths(&all.gone), ["нов.md", "папка", "файл/вътре.md"]);
    assert_eq!(paths(&all.changed), ["Readme.md", "сменен.md"]);
    assert_eq!(paths(&all.come), ["махнат.md", "папка/вътре.md", "файл"]);
    assert_eq!(all.changed[0].was.as_deref(), Some("README.md"));
    assert_eq!(all.changed[0].now, all.changed[0].then);
    assert_eq!((all.same, all.blocked.len()), (2, 0), "{all:?}");
    assert_eq!(place.compare(done.number), all, "the same twice");
    place.write("нов.md", "3");
    assert_ne!(place.compare(done.number), all, "the press belongs to the list that was read");
}

/// Ignored then and followed now: it was there all the time. The other way: it is changed, not gone.
#[test]
fn what_was_named_as_left_out_does_not_disappear() {
    let place = Place::with(&[(".gitignore", "скрито/\n*.tmp\n"), ("а.md", "1"), ("б.cfg", "1")]);
    place.write("скрито/стар.md", "1");
    place.write("в.tmp", "1");
    let done = place.keep("");
    place.write(".gitignore", "*.cfg\n");
    place.write("скрито/нов.md", "1");
    place.write("б.cfg", "2");
    let all = place.compare(done.number);
    assert_eq!(paths(&all.gone), [] as [&str; 0]);
    assert_eq!(paths(&all.changed), [".gitignore", "б.cfg"]);
    assert_eq!(left(&all.stays), [("в.tmp", false, Why::Ignored), ("скрито", true, Why::Ignored)]);
}

#[test]
fn what_lies_outside_or_is_a_repository_of_its_own_is_neither_kept_nor_touched() {
    let place = Place::with(&[("а.md", "1"), ("под/б.md", "1")]);
    let outside = place.folder.path().join("чуждо");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("б.md"), "ТАЙНА").unwrap();
    place.junction("връзка", &outside);
    place.write("вътрешен/в.md", "1");
    place.try_run(&["init", "-q", place.root.join("вътрешен").to_str().unwrap()]);
    for part in ["HEAD", "objects/a", "refs/b"] {
        place.write(&format!("архив.git/{part}"), "1");
    }
    let done = place.keep("");
    assert_eq!(
        left(&done.left),
        [
            ("архив.git", true, Why::Repository),
            ("връзка", false, Why::Link),
            ("вътрешен", true, Why::Repository),
        ]
    );
    assert!(!holds(&place.all_bytes(), "ТАЙНА"));

    // A link that took the place of a folder since.
    place.remove("под/б.md");
    fs::remove_dir(place.root.join("под")).unwrap();
    place.junction("под", &outside);
    let all = place.compare(done.number);
    assert_eq!(left(&all.blocked), [("под/б.md", false, Why::Link)]);
    assert!(all.gone.is_empty() && all.changed.is_empty() && all.come.is_empty());
}

#[test]
fn in_the_middle_of_a_merge_each_path_is_kept_once() {
    let place = Place::with(&[("а.md", "едно\n")]);
    place.run(&["checkout", "-q", "-b", "друг"]);
    place.write("а.md", "две\n");
    place.commit();
    place.run(&["checkout", "-q", "главен"]);
    place.write("а.md", "три\n");
    place.commit();
    assert!(!place.try_run(&["merge", "друг"]).status.success());
    let done = place.keep("");
    assert_eq!(done.files, 1);
    assert_eq!(place.compare(done.number).git.unwrap().middle, Some(Middle::Merge));
}

/// Here the portable program lies in its own project, as it does in this one.
#[test]
fn the_program_and_its_data_are_left_out_wherever_they_lie() {
    let mut place = Place::plain(&[("а.md", "1"), ("program/app.exe", "1"), ("data/x.json", "1")]);
    place.data = place.root.join("data");
    place.versions = Versions::of(&place.data, &[place.root.join("program")], place.git.clone());
    let done = place.keep("");
    assert_eq!(left(&done.left), [("data", true, Why::Program), ("program", true, Why::Program)]);
    assert_eq!(place.keep("").files, 1, "the versions are not in the version");
    let inside = place.versions.keep(ONE, &place.data, &Ask::default(), &mut |_| true);
    assert_eq!(inside, Err(Refused::OfTheProgram));
}

#[test]
fn a_locked_file_is_named_and_stays_out_only_when_he_says_so() {
    let place = Place::with(&[("а.md", "1"), ("б.md", "1")]);
    let held = OpenOptions::new().read(true).share_mode(0).open(place.root.join("б.md")).unwrap();
    let refused = place.try_keep(&Ask::default());
    assert_eq!(refused, Err(Refused::Unread { paths: vec!["б.md".into()] }));
    assert!(!place.data.join("versions/project-7").exists());
    let ask = Ask { without: vec!["б.md".into()], ..Ask::default() };
    let done = place.try_keep(&ask).unwrap();
    assert_eq!(left(&done.left), [("б.md", false, Why::Unread)]);
    drop(held);
    let all = place.compare(done.number);
    assert!(all.gone.is_empty() && all.stays.len() == 1, "{all:?}");
}

#[test]
fn what_comes_or_changes_while_it_is_kept_is_in_the_version_or_named() {
    let place = Place::with(&[("а.md", "1"), ("б.md", "1")]);
    let mut once = false;
    let root = place.root.clone();
    let done = place
        .versions
        .keep(ONE, &root, &Ask::default(), &mut |step| {
            if step.packs && !once {
                once = true;
                fs::write(root.join("дошъл.md"), "дошъл").unwrap();
                fs::write(root.join("а.md"), "друго").unwrap();
            }
            true
        })
        .unwrap();
    assert!(once);
    assert_eq!(done.files, 3, "{done:?}");
    assert_eq!(done.moved, ["а.md"]);
    assert_eq!(place.file(done.number, "дошъл.md").unwrap(), "дошъл".as_bytes());
}

#[test]
fn a_work_that_is_given_up_leaves_nothing() {
    let place = Place::with(&[("а.md", "1"), ("б.md", "2"), ("в.md", "3")]);
    let steps = AtomicU64::new(0);
    let count = |_| {
        steps.fetch_add(1, Ordering::Relaxed);
        true
    };
    place.versions.keep(ONE, &place.root, &Ask::default(), &mut { count }).unwrap();
    place.versions.remove_all(ONE).unwrap();
    for last in 0..steps.into_inner() {
        let mut at = 0;
        let mut go = |_| {
            at += 1;
            at <= last
        };
        let refused = place.versions.keep(ONE, &place.root, &Ask::default(), &mut go);
        assert_eq!(refused, Err(Refused::Stopped), "{last}");
        assert!(!place.data.join("versions/project-7").exists(), "{last}");
    }
}

/// It takes so many pieces and names, and then no more.
struct Full {
    left: AtomicU64,
    free: u64,
}

impl Full {
    fn one(&self) -> io::Result<()> {
        let left = self.left.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1));
        // ERROR_DISK_FULL
        left.map(drop).map_err(|_| io::Error::from_raw_os_error(112))
    }
}

impl Disk for Full {
    fn room(&self, folder: &Path) -> io::Result<Room> {
        Ok(Room { free: self.free, most: None, volume: folder.into() })
    }
    fn takes(&self, _: u64) -> io::Result<()> {
        self.one()
    }
    fn moves(&self, _: &Path) -> io::Result<()> {
        self.one()
    }
}

#[test]
fn a_disk_that_is_full_leaves_the_earlier_versions_whole() {
    let mut place = Place::with(&[("а.md", "1"), ("б.md", "2")]);
    let first = place.keep("");
    let before = whole(&place.data);
    place.write("а.md", "друго");
    place.write("в.md", "ново");
    let mut failed = 0;
    loop {
        let full = Full { left: failed.into(), free: u64::MAX };
        place.versions = Versions::of(&place.data, &[], place.git.clone()).on(full);
        match place.try_keep(&Ask::default()) {
            Ok(_) => break,
            Err(refused) => assert_eq!(refused, Refused::Disk { code: 112 }, "{failed}"),
        }
        assert_eq!(whole(&place.data), before, "{failed}");
        failed += 1;
    }
    assert!(failed > 4, "{failed}");
    assert!(place.file(first.number, "а.md").is_some());

    place.write("г.md", "ново 2");
    place.versions = Versions::of(&place.data, &[], place.git.clone())
        .on(Full { left: u64::MAX.into(), free: 5 });
    let refused = place.try_keep(&Ask::default());
    assert!(matches!(refused, Err(Refused::NoRoom { free: 5, .. })), "{refused:?}");
}

#[test]
fn a_damaged_version_is_said_and_then_no_contents_are_removed() {
    let place = Place::with(&[("а.md", "1")]);
    let first = place.keep("първа");
    place.write("а.md", "2");
    let second = place.keep("втора");
    let file = place.data.join(format!("versions/project-7/{}.json", first.number));
    let text = fs::read_to_string(&file).unwrap();
    fs::write(&file, text.replace("а.md", "../а.md")).unwrap();
    let listed = place.versions.list(ONE).unwrap();
    assert_eq!((listed.damaged, listed.versions[0].frees), (vec![first.number], 0));
    let compared = place.versions.compare(ONE, first.number, &place.root, &mut |_| true);
    assert_eq!(compared, Err(Refused::Damaged));
    assert_eq!(place.versions.remove(ONE, second.number), Ok(0));
    // With the damaged one gone, what was waiting goes too.
    assert!(place.versions.remove(ONE, first.number).unwrap() > 0);

    let third = place.keep("трета");
    let content = whole(&place.data.join("versions/project-7/contents"));
    fs::write(content.keys().next().unwrap(), "друго").unwrap();
    assert_eq!(place.versions.file(ONE, third.number, "а.md", 10), Err(Refused::Damaged));
}

/// A version is a file on the disk: one that somebody made by hand names no place outside the project.
#[test]
fn no_path_of_a_version_leads_out_or_into_git() {
    use sha2::{Digest, Sha256};
    let place = Place::with(&[("а.md", "1")]);
    let done = place.keep("");
    let file = place.data.join(format!("versions/project-7/{}.json", done.number));
    let text = fs::read_to_string(&file).unwrap();
    let json = text.lines().next().unwrap();
    let put = |json: &str| {
        let sum: String = Sha256::digest(json).iter().map(|b| format!("{b:02x}")).collect();
        fs::write(&file, format!("{json}\n{sum}\n")).unwrap();
        place.versions.compare(ONE, done.number, &place.root, &mut |_| true)
    };
    assert!(put(json).is_ok());
    for bad in ["../а.md", "C:/а.md", ".git/config", "под/.GIT/hooks/x", "git~1/config", "а.md:x"]
    {
        assert_eq!(put(&json.replace("а.md", bad)), Err(Refused::Damaged), "{bad}");
    }
    assert_eq!(put(&json.replace("\"form\":1", "\"form\":3")), Err(Refused::Newer));
}

#[test]
fn a_path_of_any_length_and_any_letters_is_kept() {
    let long = format!("{0}/{0}/{0}/ѝ „кавички“ 😀.md", "дълго име на папка ".repeat(5).trim());
    let place = Place::plain(&[("а.md", "1")]);
    let root = place.root.canonicalize().unwrap();
    let full = root.join(long.replace('/', "\\"));
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(&full, "дълго").unwrap();
    let done = place.keep("");
    assert_eq!(place.file(done.number, &long).unwrap(), "дълго".as_bytes());
    fs::remove_file(full).unwrap();
    assert_eq!(paths(&place.compare(done.number).come), [long]);
}

/// No question that could write, and no other program.
#[test]
fn git_is_asked_only_what_cannot_change_anything() {
    let code = include_str!("../src/look.rs").to_owned() + include_str!("../src/keep.rs");
    assert!(!code.contains("Command"), "only desk-changes asks Git");
    let asked = include_str!("../../desk-changes/src/git.rs");
    let listed =
        &asked[asked.find("pub fn listed").unwrap()..asked.find("/// The two texts").unwrap()];
    let first = |line: &str| line.split("&[\"").nth(1)?.split('"').next().map(str::to_owned);
    let mut all: Vec<_> = listed.lines().filter_map(first).collect();
    all.sort();
    all.dedup();
    assert_eq!(all, ["--", "--cached", "--others", "check-ignore", "rev-parse", "symbolic-ref"]);
    assert!(listed.contains("[\"ls-files\", \"-z\", \"--exclude-standard\"]"));
}

/// `cargo test --release -- --ignored --nocapture`: how long a large project takes.
#[test]
#[ignore = "about 300 MB"]
fn a_large_project() {
    let place = Place::plain(&[]);
    let mut seed = 1_u32;
    for n in 0..7000 {
        let text: Vec<u8> = (0..42_000)
            .map(|at| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                // Half of it packs, as code does.
                if at % 64 < 32 { b' ' + (at % 64) as u8 } else { b'a' + (seed >> 24) as u8 % 26 }
            })
            .collect();
        place.write(&format!("част {}/файл {n}.txt", n / 100), text);
    }
    for name in ["първа", "втора"] {
        let at = std::time::Instant::now();
        let done = place.keep(name);
        println!("{name}: {} files, {} MB added, {:?}", done.files, done.added >> 20, at.elapsed());
        let at = std::time::Instant::now();
        place.compare(done.number);
        println!("compared: {:?}", at.elapsed());
    }
}
