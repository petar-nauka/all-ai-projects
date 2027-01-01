//! A project goes out into one file, and the file is checked.

mod common;

use common::*;
use desk_parcel::form::{self, About, Known, Project, Why};
use desk_parcel::{Choice, Count, Disk, Password, Refused, Room, Save, Step};
use serde_json::Value;
use std::cell::Cell;
use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::rc::Rc;

fn go(_: Step) -> bool {
    true
}

fn with_git() -> Choice {
    Choice { git: true, ..Choice::default() }
}

fn about(file: &Path) -> About {
    serde_json::from_slice(&parts(file)[form::ABOUT]).unwrap()
}

fn out_of(file: &Path) -> Vec<(String, Why)> {
    about(file).left_out.into_iter().map(|l| (l.path, l.why)).collect()
}

#[test]
fn a_project_goes_into_one_file_with_its_files_its_sessions_and_its_texts() {
    let place = Place::full();
    let file = place.save(&place.rows(), Some(&Choice::default()));
    assert_eq!(file, place.stick().join("Водород.zip"));
    assert_eq!(fs::read_dir(place.stick()).unwrap().count(), 1, "nothing beside it");

    let parts = parts(&file);
    let about = about(&file);
    let marks: Vec<_> = about.project.sessions.iter().map(|s| s.id.clone()).collect();
    let mut names: Vec<String> = [
        "ПРОЧЕТИ.txt",
        "parcel.json",
        "sums.json",
        "files/план.md",
        "files/папка/бележки ѝ.txt",
        "files/празен.txt",
        "files/празна папка/",
        "files/.env.example",
        "files/target/цели.md",
        "kept/terminals/plain-1.kept",
    ]
    .map(String::from)
    .into();
    names.push(format!("kept/terminals/session-{}.kept", marks[0]));
    names.push(format!("kept/conversations/codex-{}.kept", marks[1]));
    names.push(format!("pictures/{}/1700000000001.png", marks[0]));
    let draft = parts.keys().find(|name| name.starts_with("drafts/")).unwrap().clone();
    names.push(draft.clone());
    assert_eq!(parts.keys().cloned().collect::<BTreeSet<_>>(), names.into_iter().collect());
    assert_eq!(parts["files/папка/бележки ѝ.txt"], "бележка\r\n".as_bytes());
    assert!(String::from_utf8_lossy(&parts[&draft]).ends_with("незаписано"));
    assert!(String::from_utf8_lossy(&parts["ПРОЧЕТИ.txt"]).contains("„Водород“"));

    assert_eq!(
        about.project.renamed(|mark| marks.iter().position(|m| m == mark)),
        place.rows().renamed(|id| Some((*id - 11) as usize))
    );
    assert_eq!((about.form, about.computer.name.as_str()), (1, "ПЪРВИ"));
    assert!(about.before.is_empty());
}

#[test]
fn nothing_that_must_stay_is_in_the_file() {
    let place = Place::full().with_git();
    let mut rows = place.rows();
    rows.allowed.push(account("Codex", EMAIL));
    rows.sessions[0].name = format!("Писмо до {EMAIL}");
    let file = place.save(&rows, Some(&with_git()));

    let small = |text: &str| text.to_lowercase();
    let plain = |bytes: &[u8]| {
        // As a person sees it: without the colours and the ends of lines.
        let text = String::from_utf8_lossy(bytes).replace('\n', "");
        let mut parts = text.split('\u{1b}');
        let first = parts.next().unwrap_or_default().to_string();
        first + &parts.map(|p| p.split_once('m').map_or("", |(_, rest)| rest)).collect::<String>()
    };
    let raw = String::from_utf8_lossy(&fs::read(&file).unwrap()).into_owned();
    for wrong in [EMAIL, LOGIN, SECRET, OTHER, "github.com/a/b.git:", "C:\\\\Users", "данни"] {
        assert!(!small(&raw).contains(&small(wrong)), "{wrong} in the file as it is");
        for (name, bytes) in parts(&file) {
            assert!(!small(&name).contains(&small(wrong)), "{wrong} in a name: {name}");
            assert!(!small(&plain(&bytes)).contains(&small(wrong)), "{wrong} in {name}");
        }
    }
    let parts = parts(&file);
    assert!(parts.contains_key("git/.git/HEAD"));
    let config = String::from_utf8(parts["git/.git/config"].clone()).unwrap();
    assert!(
        config.contains("https://github.com/a/b.git") && config.contains("autocrlf"),
        "{config}"
    );
    assert!(!parts.keys().any(|name| name.contains("hooks")));
}

#[test]
fn the_fields_are_a_fixed_list() {
    fn keys(value: &Value, before: &str, all: &mut BTreeSet<String>) {
        match value {
            Value::Object(map) => map.iter().for_each(|(k, v)| {
                all.insert(format!("{before}{k}"));
                keys(v, &format!("{before}{k}."), all);
            }),
            Value::Array(list) => list.iter().for_each(|v| keys(v, before, all)),
            _ => {}
        }
    }
    let place = Place::full();
    let file = place.save(&place.rows(), Some(&Choice::default()));
    let mut all = BTreeSet::new();
    keys(&serde_json::from_slice(&parts(&file)[form::ABOUT]).unwrap(), "", &mut all);
    let wanted = "form program at computer computer.mark computer.name number before mark files git \
        left_out left_out.path left_out.why project project.name project.group project.folder \
        project.account project.account.program project.account.name project.allowed \
        project.allowed.program project.allowed.name project.panels project.panels.widths \
        project.panels.folded project.left project.left.plain project.left.plain.number \
        project.left.plain.name project.left.shown project.left.tasks project.left.changes \
        project.left.table project.left.halves project.left.halves.session project.left.halves.terminal \
        project.left.part project.open project.open.folders project.open.files project.open.front \
        project.sessions project.sessions.id project.sessions.name project.sessions.account \
        project.sessions.account.program project.sessions.account.name project.sessions.way \
        project.sessions.closed project.sessions.lead project.sessions.chosen \
        project.sessions.model project.sessions.effort project.sessions.used \
        project.sessions.started project.sessions.conversation";
    let wanted: BTreeSet<_> = wanted.split_whitespace().map(String::from).collect();
    assert_eq!(all, wanted, "a new field needs a decision: does it hold anything private?");
}

#[test]
fn before_he_saves_he_sees_what_stays_out_and_what_is_asked() {
    let place = Place::full().with_git();
    let count = place.parcels().count(&place.folder(), &mut go).unwrap();
    let names = |found: &[desk_parcel::Found]| -> Vec<String> {
        found.iter().map(|f| f.path.clone()).collect()
    };
    assert_eq!(names(&count.again), ["node_modules"]);
    assert_eq!(count.again[0].len, "module.exports = 1".len() as u64);
    assert_eq!((count.again[0].many, count.keys[0].many), (1, 1));
    assert_eq!(names(&count.keys), [".env", "под/server.key"]);
    assert_eq!(names(&count.git), [".git"]);
    assert_eq!(count.files.len(), 5);
    let left: Vec<_> = count.left_out.iter().map(|l| (l.path.as_str(), l.why)).collect();
    for wanted in
        [("auth.json", Why::Login), ("връзка", Why::Link), (".git/hooks", Why::GitProgram)]
    {
        assert!(left.contains(&wanted), "{wanted:?} in {left:?}");
    }
    let heavy = count.heavy(5);
    assert_eq!(heavy[0].path, "target");
    assert!(heavy.iter().all(|f| f.len > 0));
}

/// Also the size of what is not in the folder of the project.
#[test]
fn before_he_saves_he_sees_how_much_the_sessions_have_kept() {
    let place = Place::full();
    let rows = place.rows();
    let all = place.parcels().kept(1, &rows).unwrap();
    let own = ["kept/terminals", "kept/conversations", "pictures", "drafts"];
    let there: Vec<u64> = own
        .iter()
        .flat_map(|name| fs::read_dir(place.data().join(name).join("project-1")).unwrap())
        .map(|entry| entry.unwrap().metadata().unwrap().len())
        .collect();
    assert_eq!((all.many, all.len), (there.len(), there.iter().sum()));
    assert_eq!(all.many, 6);
    let nothing = place.parcels().kept(7, &rows).unwrap();
    assert_eq!((nothing.many, nothing.len), (0, 0));
}

/// What is said of the file before it is written, and what it is then: open, and locked.
fn said_and_written(
    place: &Place,
    rows: &Project<i64>,
    accounts: &[Known],
    files: Option<&Choice>,
) -> [(u64, u64); 2] {
    let parcels = place.parcels();
    let password = Password::new("Made-up.Pass 12".into());
    [None, Some(&password)].map(|password| {
        let count = match files {
            Some(choice) => parcels.count(&place.folder(), &mut go).unwrap().chosen(choice),
            None => Count::default(),
        };
        let kept = parcels.kept(1, rows).unwrap();
        let said = parcels.most(&count, kept, rows, password.is_some());
        let what = Save { password, accounts: accounts.into(), ..place.what(rows, files) };
        let saved = parcels.save(&what, &place.stick().join("размер.zip"), &mut go).unwrap();
        assert_eq!(saved.len, fs::metadata(&saved.path).unwrap().len());
        (said, saved.len)
    })
}

/// „Най-много“ is a promise, also where nothing packs and the names are longer than the files.
#[test]
fn the_file_is_never_larger_than_was_said() {
    let usual = |place: &Place, files: Option<&Choice>| {
        said_and_written(place, &place.rows(), &known(), files)
    };
    let all = || Choice {
        git: true,
        keys: vec![".env".into()],
        again: vec!["node_modules".into()],
        ..Choice::default()
    };
    let mut told = vec![];
    let mut tell = |what: &'static str, sizes: [(u64, u64); 2]| told.push((what, sizes));

    let small = Place::full().with_git();
    tell("only the texts", usual(&small, None));
    tell("a small project", usual(&small, Some(&Choice::default())));
    tell("all of a small project", usual(&small, Some(&all())));

    let long = Place::full();
    let folder = long.folder().join(name_of(1, 80)).join(name_of(2, 80));
    for n in 0..200 {
        write(&folder.join(name_of(1000 + n, 80)), "");
        fs::create_dir(folder.join(name_of(2000 + n, 80))).unwrap();
    }
    tell("long names of files with nothing in them", usual(&long, Some(&Choice::default())));

    let out = Place::full();
    for n in 0..800 {
        write(&out.folder().join(format!("ключове/{}.key", name_of(n, 80))), SECRET);
    }
    tell("much that stays out", usual(&out, Some(&Choice::default())));

    let noise = Place::full();
    for len in (0..120).chain([1000, 31_744, 32_768, 65_536, 200_000, 1_000_000]) {
        write(&noise.folder().join(format!("n/{len}")), noise_of(len as u32, len));
    }
    tell("what does not pack", usual(&noise, Some(&Choice::default())));

    // Each conversation names its account, and in the file by a name that is longer.
    let talks = Place::full();
    let mut rows = talks.rows();
    rows.sessions = (100..180).map(|id| session(id, "С", rows.account.clone(), "x")).collect();
    let accounts = [Known { id: "c".into(), account: account("Claude Code", &name_of(5, 80)) }];
    for id in 100..180 {
        talks.talk(1, &format!("session-{id}"), "c", "");
    }
    tell("many short conversations", said_and_written(&talks, &rows, &accounts, None));

    // Nothing else in the file is as long as the names of these.
    let drafts = Place::full();
    for n in 0..300 {
        drafts.draft(1, &format!("{n}.md"), "x");
    }
    tell("many short drafts", usual(&drafts, None));

    for (what, sizes) in &told {
        for (said, written) in sizes {
            println!("{what}: said {said}, written {written}");
        }
    }
    let broken: Vec<_> =
        told.iter().filter(|(_, all)| all.iter().any(|(said, len)| len > said)).collect();
    assert!(broken.is_empty(), "larger than was said: {broken:?}");
}

/// A folder that is made again is only counted, and what is in it is named when it is ticked: also
/// a link and a folder with nothing in it, which are no files.
#[test]
fn a_folder_that_is_only_counted_has_room_for_all_that_is_in_it() {
    let place = Place::full();
    let of_again = || place.parcels().count(&place.folder(), &mut go).unwrap().again.remove(0);
    let before = of_again();
    let name = name_of(1, 80);
    fs::create_dir(place.folder().join("node_modules").join(&name)).unwrap();
    let with_folder = of_again();
    junction(&place.folder().join("node_modules/връзка"), &place.folder().join("папка"));
    let with_link = of_again();
    for more in [&with_folder, &with_link] {
        assert_eq!((more.many, more.len), (before.many, before.len));
    }
    assert!(with_folder.frame > before.frame + 3 * name.len() as u64);
    assert!(with_link.frame > with_folder.frame + 100);
}

#[test]
fn a_ticked_key_goes_in_and_a_login_never() {
    let place = Place::full();
    let choice = Choice {
        keys: vec![".env".into(), "auth.json".into()],
        again: vec!["node_modules".into()],
        without: vec!["папка".into()],
        ..Choice::default()
    };
    let file = place.save(&place.rows(), Some(&choice));
    let parts = parts(&file);
    assert_eq!(parts["files/.env"], SECRET.as_bytes());
    assert!(parts.contains_key("files/node_modules/x/index.js"));
    assert!(
        !parts.keys().any(|name| name.contains("auth.json") || name.starts_with("files/папка"))
    );
    let left = out_of(&file);
    for wanted in [
        ("auth.json", Why::Login),
        ("под/server.key", Why::Key),
        ("папка", Why::NotChosen),
        ("връзка", Why::Link),
    ] {
        assert!(left.contains(&(wanted.0.into(), wanted.1)), "{wanted:?} in {left:?}");
    }
}

#[test]
fn without_the_tick_no_file_of_the_project_goes() {
    let place = Place::full().with_git();
    let file = place.save(&place.rows(), None);
    let about = about(&file);
    assert!(!about.files && !about.git);
    assert!(
        !parts(&file).keys().any(|name| name.starts_with("files/") || name.starts_with("git/"))
    );
    assert!(parts(&file).keys().any(|name| name.starts_with("kept/")));
}

#[test]
fn the_history_works_when_it_is_taken_out() {
    let place = Place::full().with_git();
    let file = place.save(&place.rows(), Some(&with_git()));
    let there = place.all.path().join("там");
    for (name, bytes) in parts(&file) {
        let Some(name) = name.strip_prefix("git/") else { continue };
        if name.ends_with('/') {
            fs::create_dir_all(there.join(name)).unwrap();
        } else {
            write(&there.join(name), bytes);
        }
    }
    git_in(&there, &["fsck", "--strict"]);
    assert_eq!(git_in(&there, &["log", "--format=%s"]).trim(), "проба");
    assert_eq!(
        git_in(&there, &["config", "remote.origin.url"]).trim(),
        "https://github.com/a/b.git"
    );
}

#[test]
fn a_file_that_does_not_open_is_named_and_he_may_go_on_without_it() {
    let place = Place::full();
    let held = place.folder().join("план.md");
    let _held = OpenOptions::new().read(true).share_mode(0).open(&held).unwrap();
    let (rows, to) = (place.rows(), place.stick().join("а.zip"));
    let refused = place.parcels().save(&place.what(&rows, Some(&Choice::default())), &to, &mut go);
    assert!(
        matches!(&refused, Err(Refused::NotRead(files)) if files == &["план.md"]),
        "{refused:?}"
    );
    assert_eq!(fs::read_dir(place.stick()).unwrap().count(), 0);

    let choice = Choice::default();
    let what = Save { without_unread: true, ..place.what(&rows, Some(&choice)) };
    let to = place.stick().join("Без него.zip");
    let file = place.parcels().save(&what, &to, &mut go).unwrap().path;
    assert!(out_of(&file).contains(&("план.md".into(), Why::Unread)));
    assert!(parts(&file).contains_key("files/празен.txt"));
}

#[test]
fn a_file_that_grows_while_it_is_read_goes_in_whole() {
    let place = Place::full();
    let path = place.folder().join("дълъг.txt");
    fs::write(&path, "а".repeat(200_000)).unwrap();
    let grown = Cell::new(false);
    let mut tell = |step: Step| {
        if step.done > 100_000 && !grown.replace(true) {
            OpenOptions::new()
                .append(true)
                .open(&path)
                .unwrap()
                .write_all("край".as_bytes())
                .unwrap();
        }
        true
    };
    let rows = place.rows();
    let saved = place.parcels().save(
        &place.what(&rows, Some(&Choice::default())),
        &place.stick().join("а.zip"),
        &mut tell,
    );
    let file = saved.unwrap().path;
    assert!(grown.get());
    assert!(parts(&file)["files/дълъг.txt"].ends_with("край".as_bytes()));
}

#[test]
fn a_history_in_which_git_writes_is_not_taken() {
    let place = Place::full().with_git();
    // Does not become smaller by packing: the second half of the bytes is in the history.
    let mut seed = 1_u32;
    let big = std::iter::repeat_with(|| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 24) as u8
    });
    write(&place.folder().join("голям.bin"), big.take(200_000).collect::<Vec<_>>());
    place.commit("голям.bin");
    let rows = place.rows();
    let to = place.stick().join("а.zip");
    let save = |tell: &mut dyn FnMut(Step) -> bool| {
        place.parcels().save(&place.what(&rows, Some(&with_git())), &to, tell)
    };
    let lock = place.folder().join(".git/index.lock");
    fs::write(&lock, "").unwrap();
    assert!(matches!(save(&mut go), Err(Refused::GitWorks)));
    fs::remove_file(&lock).unwrap();

    let writes = Cell::new(0);
    let refused = save(&mut |_| {
        writes.set(writes.get() + 1);
        write(&place.folder().join(".git/refs/heads/нов"), format!("{:040}\n", writes.get()));
        true
    });
    assert!(matches!(refused, Err(Refused::GitWorks)), "{refused:?}");
    assert_eq!(fs::read_dir(place.stick()).unwrap().count(), 0);

    // Once only: then it is read anew, and what came meanwhile is in it.
    let branch = place.folder().join(".git/refs/heads/нов");
    fs::remove_file(&branch).unwrap();
    let begun = Cell::new(false);
    let saved = save(&mut |step| {
        if step.done > 250_000 && !begun.replace(true) {
            write(&branch, format!("{:040}\n", 1));
        }
        true
    });
    assert!(begun.get());
    assert!(parts(&saved.unwrap().path).contains_key("git/.git/refs/heads/нов"));
}

#[test]
fn a_history_in_the_middle_of_a_merge_stays_out_and_is_named() {
    let place = Place::full().with_git();
    write(&place.folder().join(".git/MERGE_HEAD"), format!("{:040}\n", 0));
    let count = place.parcels().count(&place.folder(), &mut go).unwrap();
    assert!(count.git.is_empty());
    let file = place.save(&place.rows(), Some(&with_git()));
    assert!(out_of(&file).contains(&(".git".into(), Why::GitNotWhole)));
    assert!(!about(&file).git);
}

/// A disk that takes so many bytes and then is gone, with this much free room.
struct Stick {
    takes: Rc<Cell<u64>>,
    room: Room,
}

impl Disk for Stick {
    fn room(&self, _: &Path) -> io::Result<Room> {
        Ok(self.room.clone())
    }
    fn takes(&self, bytes: u64) -> io::Result<()> {
        let left = self.takes.get().checked_sub(bytes).ok_or(io::ErrorKind::StorageFull)?;
        self.takes.set(left);
        Ok(())
    }
}

fn stick(takes: u64, free: u64, most: Option<u64>) -> Stick {
    Stick { takes: Rc::new(Cell::new(takes)), room: Room { free, most, volume: "Z:".into() } }
}

#[test]
fn a_disk_that_fails_leaves_no_file_and_says_so() {
    let place = Place::full();
    let whole = fs::metadata(place.save(&place.rows(), Some(&Choice::default()))).unwrap().len();
    let before = snapshot(&place.stick());
    let rows = place.rows();
    for takes in [0, 1, 100, whole / 2, whole - 300, whole - 1] {
        let parcels = place.parcels().on(Box::new(stick(takes, u64::MAX, None)));
        let refused = parcels.save(
            &place.what(&rows, Some(&Choice::default())),
            &place.stick().join("б.zip"),
            &mut go,
        );
        assert!(matches!(refused, Err(Refused::Broke)), "{takes}: {refused:?}");
        assert!(snapshot(&place.stick()) == before, "{takes}");
    }
}

#[test]
fn too_little_room_is_told_before_the_first_byte() {
    let place = Place::full();
    let rows = place.rows();
    for (disk, small) in [(stick(0, 500, None), true), (stick(0, u64::MAX, Some(500)), false)] {
        let refused = place.parcels().on(Box::new(disk)).save(
            &place.what(&rows, Some(&Choice::default())),
            &place.stick().join("б.zip"),
            &mut go,
        );
        match refused {
            Err(Refused::NoRoom { free: 500, needed }) if small => assert!(needed > 500),
            Err(Refused::TooLargeForDisk) if !small => {}
            other => panic!("{other:?}"),
        }
        assert_eq!(fs::read_dir(place.stick()).unwrap().count(), 0);
    }
}

#[test]
fn a_file_that_is_there_stays_and_a_stop_leaves_nothing() {
    let place = Place::full();
    let rows = place.rows();
    let first = place.save(&rows, None);
    let bytes = fs::read(&first).unwrap();
    let second = place.save(&rows, None);
    assert_eq!(second, place.stick().join("Водород (2).zip"));
    assert_eq!(fs::read(&first).unwrap(), bytes);

    let before = snapshot(&place.stick());
    for stop in [1, 2, 5, 9] {
        let mut steps = 0;
        let mut tell = |_| {
            steps += 1;
            steps < stop
        };
        let refused =
            place.parcels().save(&place.what(&rows, None), &place.stick().join("в.zip"), &mut tell);
        assert!(matches!(refused, Err(Refused::Stopped)), "{stop}: {refused:?}");
    }
    assert!(snapshot(&place.stick()) == before);
}

#[test]
fn a_damaged_text_stays_here_and_is_counted() {
    let place = Place::full();
    let path = place.data().join("kept/terminals/project-1/terminal-session-11.kept");
    let mut bytes = fs::read(&path).unwrap();
    bytes.push(b'x');
    fs::write(&path, &bytes).unwrap();
    let file = place.save(&place.rows(), None);
    assert!(!parts(&file).keys().any(|name| name.starts_with("kept/terminals/session-")));
    assert!(out_of(&file).contains(&("Преглед".into(), Why::Damaged)));
    assert_eq!(fs::read(&path).unwrap(), bytes, "and it is not touched");
}

#[test]
fn a_check_says_what_is_in_the_file_and_touches_nothing() {
    let place = Place::full().with_git();
    let file = place.save(&place.rows(), Some(&with_git()));
    let before = (snapshot(&place.data()), snapshot(&place.stick()));
    let mut steps = vec![];
    let parcel = place.parcels().check(&file, &mut |step| {
        steps.push((step.done, step.all));
        true
    });
    let parcel = parcel.unwrap();
    assert_eq!(parcel.about.project.name, "Водород");
    assert_eq!((parcel.files(), parcel.about.project.sessions.len()), (5, 3));
    assert!(parcel.unknown.is_empty());
    assert_eq!(steps.last().map(|(done, all)| done == all), Some(true));
    assert!((snapshot(&place.data()), snapshot(&place.stick())) == before);
}

#[test]
fn what_is_not_whole_or_not_ours_is_refused_in_its_own_words() {
    let place = Place::full();
    let good = fs::read(place.save(&place.rows(), Some(&Choice::default()))).unwrap();
    let file = place.stick().join("друг.zip");
    let check = |bytes: &[u8]| {
        fs::write(&file, bytes).unwrap();
        place.parcels().check(&file, &mut go)
    };
    assert!(check(&good).is_ok());
    let whole = parts(&file);
    for len in (1..good.len()).step_by(97).chain(good.len() - 30..good.len()) {
        let refused = check(&good[..len]);
        assert!(matches!(refused, Err(Refused::Cut | Refused::Foreign)), "{len}: {refused:?}");
        assert!(len < 100 || matches!(refused, Err(Refused::Cut)), "{len}: {refused:?}");
    }
    for at in (0..good.len()).step_by(13) {
        let mut bad = good.clone();
        bad[at] ^= 0x40;
        // What the packing itself leaves unused may differ: then every part is still the same.
        assert!(check(&bad).is_err() || parts(&file) == whole, "byte {at}");
    }
    assert!(matches!(check(b""), Err(Refused::Foreign)));
    assert!(matches!(check("просто текст".as_bytes()), Err(Refused::Foreign)));
    assert!(matches!(
        place.parcels().check(&place.stick().join("няма.zip"), &mut go),
        Err(Refused::NoFile)
    ));

    let all = whole;
    let other = place.stick().join("нов.zip");
    sealed(&other, &all, 2);
    assert!(matches!(place.parcels().check(&other, &mut go), Err(Refused::Newer)));
    sealed(&other, &all, 1);
    assert!(
        place.parcels().check(&other, &mut go).is_ok(),
        "the stand-in makes a file that is good"
    );
}

#[test]
fn a_part_that_is_not_known_is_named() {
    let place = Place::full();
    let mut all = parts(&place.save(&place.rows(), None));
    all.insert(form::TASKS.into(), b"[]".into());
    let file = place.stick().join("нов.zip");
    sealed(&file, &all, 1);
    assert_eq!(place.parcels().check(&file, &mut go).unwrap().unknown, [form::TASKS]);
}

#[test]
fn a_path_that_leads_away_is_refused() {
    let place = Place::full().with_git();
    let all = parts(&place.save(&place.rows(), Some(&with_git())));
    let file = place.stick().join("лош.zip");
    for name in [
        "files/../../навън.txt",
        "files/C:/навън.txt",
        "files//сървър/a",
        "files/a\\..\\..\\b",
        "files/план.md:скрито",
        "files/NUL",
        "files/край.",
        "files/край ",
        "files/ПЛАН.md",
        "files/план.md/под.txt",
        "files/.git/hooks/post-checkout",
        "files/под/.GIT/config",
        "files/GIT~1/config",
        "git/.git/hooks/post-checkout",
        "git/.git/modules/a/config",
        "git/.git/objects/info/alternates",
        "git/.git/../../a",
        "git/HEAD",
        "kept/terminals/session-нещо.kept",
        "kept/terminals/../../project-desk.sqlite",
        "kept/conversations/codex-нещо.kept",
        "pictures/нещо/1.exe",
        "drafts/нещо.draft",
        "../навън",
        "/навън",
    ] {
        let mut bad = all.clone();
        bad.insert(name.into(), b"x".into());
        sealed(&file, &bad, 1);
        let refused = place.parcels().check(&file, &mut go);
        assert!(matches!(refused, Err(Refused::Outside(_))), "{name}: {refused:?}");
    }
}

/// His texts are in the data folder, also when he removed the project or its disk is away.
#[test]
fn the_texts_go_out_without_the_folder_of_the_project() {
    let place = Place::full();
    let rows = place.rows();
    fs::rename(place.folder(), place.all.path().join("преместена")).unwrap();
    let file = place.save(&rows, None);
    assert!(parts(&file).keys().any(|name| name.starts_with("kept/terminals/")));
    let choice = Choice::default();
    let to = place.stick().join("второ.zip");
    let saved = place.parcels().save(&place.what(&rows, Some(&choice)), &to, &mut |_| true);
    assert!(matches!(saved, Err(Refused::NoFolder)), "{saved:?}");
}

#[test]
fn the_second_file_knows_the_first() {
    let place = Place::full();
    let first = about(&place.save(&place.rows(), None));
    let second = about(&place.save(&place.rows(), None));
    assert_eq!(second.before, [first.number.as_str()]);
    assert_ne!(second.number, first.number);
    assert_eq!((&second.mark, &second.computer), (&first.mark, &first.computer));
    let marks =
        |about: &About| about.project.sessions.iter().map(|s| s.id.clone()).collect::<Vec<_>>();
    assert_eq!(marks(&second), marks(&first));
}
