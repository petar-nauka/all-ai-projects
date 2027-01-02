//! „Върни“, on projects that each test makes for itself. A sudden end is a real one: the test starts itself
//! once more and that one ends in the middle.

mod common;

use common::*;
use desk_versions::{
    Ask, Difference, Disk, Kind, Middle, Refused, Room, Settled, Unfinished, Versions, Waits, Went,
};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

/// Each file with its bytes and each folder, by its path. Not what belongs to Git.
type State = BTreeMap<String, Option<Vec<u8>>>;

fn state(root: &Path) -> State {
    let (mut all, mut wait) = (State::new(), vec![root.to_owned()]);
    while let Some(folder) = wait.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.file_name().unwrap() == ".git" {
                continue;
            }
            let name = path.strip_prefix(root).unwrap().to_str().unwrap().replace('\\', "/");
            if path.is_dir() {
                all.insert(name, None);
                wait.push(path);
            } else {
                all.insert(name, Some(fs::read(path).unwrap()));
            }
        }
    }
    all
}

fn files(state: &State) -> Vec<(&String, &Vec<u8>)> {
    state.iter().filter_map(|(path, bytes)| Some((path, bytes.as_ref()?))).collect()
}

/// What a return never touches.
fn stays(place: &Place) {
    place.write(".env", "KEY=НИКОГА");
    place.write("данни.db", "база");
}

fn first(place: &Place) {
    place.write("същ.md", "същият");
    place.write("а.md", "едно");
    place.write("Име.md", "име");
    place.write("стара/дълбоко/х.txt", "ще дойде");
    place.write("място", "файл на мястото на папка");
    place.write("папка/к.txt", "файл в папка");
    fs::create_dir(place.root.join("празна")).unwrap();
}

/// Every way in which a file can be another one.
fn later(place: &Place) {
    place.write("а.md", "две");
    fs::rename(place.root.join("Име.md"), place.root.join("име.md")).unwrap();
    fs::remove_dir_all(place.root.join("стара")).unwrap();
    place.write("нова/дълбоко/н.txt", "ще изчезне");
    place.remove("място");
    place.write("място/в.txt", "ще изчезне");
    fs::create_dir(place.root.join("място/празна")).unwrap();
    fs::remove_dir_all(place.root.join("папка")).unwrap();
    place.write("папка", "файл");
    place.write("празна/нещо.txt", "ще изчезне");
}

/// The version, what the project was then, and what it is now.
fn made(place: &Place) -> (u64, State, State) {
    stays(place);
    first(place);
    let number = place.keep("работи").number;
    let then = state(&place.root);
    later(place);
    (number, then, state(&place.root))
}

impl Place {
    fn back(&self, number: u64) -> Result<Went, Refused> {
        self.back_by(number, &self.compare(number))
    }
    fn back_by(&self, number: u64, read: &Difference) -> Result<Went, Refused> {
        self.versions.go_back(ONE, number, &self.root, read, &mut |_| true)
    }
    fn settle(&self) -> Result<Option<Settled>, Refused> {
        Ok(self.versions.settle(ONE, &self.root, &mut |_| true)?.map(|ended| ended.how))
    }
    fn on(&mut self, disk: impl Disk + Send + Sync + 'static) {
        self.versions = Versions::of(&self.data, &[], self.git.clone()).on(disk);
    }
    fn numbers(&self) -> Vec<u64> {
        self.versions.list(ONE).unwrap().versions.iter().map(|one| one.number).collect()
    }
    fn waits(&self) -> Option<Waits> {
        self.versions.waits(ONE)
    }
    fn text(&self, path: &str) -> Option<String> {
        fs::read_to_string(self.root.join(path)).ok()
    }
    /// The hidden folders of returns.
    fn hidden(&self) -> Vec<PathBuf> {
        let all = fs::read_dir(&self.root).unwrap().map(|entry| entry.unwrap().path());
        all.filter(|path| named(path).starts_with(".desk-versions-")).collect()
    }
    fn plan(&self) -> bool {
        self.data.join("versions/project-7/return.plan").exists()
    }
}

#[test]
fn all_is_as_it_was_then_and_a_return_to_the_version_before_takes_it_back() {
    let place = Place::with(&[("първи.md", "1")]);
    let (number, then, now) = made(&place);
    let went = place.back(number).unwrap();
    assert_eq!((went.gone, went.changed, went.come, went.rest), (4, 2, 3, false));
    assert_eq!(state(&place.root), then);
    assert!(!place.plan());
    let listed = place.versions.list(ONE).unwrap();
    let kind = Kind::Before { version: number, name: "работи".into() };
    assert_eq!((listed.versions[0].number, &listed.versions[0].kind), (went.before, &kind));
    assert_eq!(place.back(number), Err(Refused::Same));

    place.back(went.before).unwrap();
    assert_eq!(files(&state(&place.root)), files(&now));
}

#[test]
fn what_git_has_is_the_same_after_it() {
    let place = Place::with(&[("а.md", "1")]);
    let number = place.keep("").number;
    place.write("а.md", "2");
    place.write("в.md", "2");
    place.run(&["add", "а.md"]);
    let before = whole(&place.root.join(".git"));
    place.back(number).unwrap();
    assert_eq!(whole(&place.root.join(".git")), before);
}

#[test]
fn another_list_than_the_one_that_he_read_changes_nothing() {
    let place = Place::with(&[("а.md", "1")]);
    let number = place.keep("").number;
    place.write("а.md", "2");
    let read = place.compare(number);
    place.write("нов.md", "няма го в списъка");
    let (before, kept) = (whole(&place.root), whole(&place.data));
    let now = place.compare(number);
    assert_eq!(place.back_by(number, &read), Err(Refused::Other { now: now.clone().into() }));
    assert_eq!((whole(&place.root), whole(&place.data)), (before, kept));
    place.back_by(number, &now).unwrap();
    assert!(!place.root.join("нов.md").exists());
}

#[test]
fn what_another_program_holds_is_named_and_nothing_changes() {
    let place = Place::with(&[("а.md", "1"), ("б.md", "1"), ("в.md", "1")]);
    let number = place.keep("").number;
    for path in ["а.md", "б.md", "в.md"] {
        place.write(path, "2");
    }
    let (before, kept) = (whole(&place.root), whole(&place.data));
    let open = |path: &str, writes: bool| {
        OpenOptions::new().read(true).write(writes).open(place.root.join(path)).unwrap()
    };
    // One that only reads and lets others do all is in nobody's way.
    let (reads, one, two) = (open("в.md", false), open("а.md", true), open("б.md", true));
    let Err(Refused::Held { mut paths }) = place.back(number) else { panic!("it was not held") };
    paths.sort();
    assert_eq!(paths, ["а.md", "б.md"]);
    assert_eq!((whole(&place.root), whole(&place.data)), (before, kept));
    drop((one, two));
    place.back(number).unwrap();
    drop(reads);
    assert_eq!(fs::read(place.root.join("в.md")).unwrap(), b"1");
}

/// As a terminal holds the folder in which it stands.
fn stand_in(folder: PathBuf) -> File {
    OpenOptions::new().read(true).share_mode(3).custom_flags(0x0200_0000).open(folder).unwrap()
}

#[test]
fn a_terminal_in_a_folder_prevents_only_what_needs_the_folder_away() {
    let place = Place::plain(&[("а.md", "1")]);
    let number = place.keep("").number;
    place.write("нова/н.txt", "2");
    let held = stand_in(place.root.join("нова"));
    assert_eq!(place.back(number).unwrap().gone, 1);
    assert_eq!(state(&place.root).get("нова"), Some(&None), "the empty folder stays");
    drop(held);

    let place = Place::plain(&[]);
    let (number, _, now) = made(&place);
    let held = stand_in(place.root.join("място"));
    assert_eq!(place.back(number), Err(Refused::Held { paths: vec!["място".into()] }));
    drop(held);
    assert_eq!(state(&place.root), now);
    assert_eq!((place.plan(), place.numbers()), (false, vec![number]));
}

#[test]
fn a_file_only_for_reading_is_changed_too() {
    let place = Place::plain(&[("а.md", "1")]);
    let number = place.keep("").number;
    place.write("а.md", "2");
    place.write("б.md", "2");
    for path in ["а.md", "б.md"] {
        let mut rights = fs::metadata(place.root.join(path)).unwrap().permissions();
        rights.set_readonly(true);
        fs::set_permissions(place.root.join(path), rights).unwrap();
    }
    assert!(!place.back(number).unwrap().rest);
    assert_eq!(files(&state(&place.root)), [(&"а.md".to_owned(), &b"1".to_vec())]);
}

/// The version is from a day when the list of keys did not know that name.
#[test]
fn what_is_a_key_today_is_not_touched_though_the_version_has_it() {
    let place = Place::with(&[("а.md", "1"), ("вход.txt", "KEY=стар")]);
    let number = place.keep("").number;
    let file = place.data.join(format!("versions/project-7/{number}.json"));
    let text = fs::read_to_string(&file).unwrap();
    let json = text.lines().next().unwrap().replace("вход.txt", ".env");
    let sum: String = Sha256::digest(&json).iter().map(|b| format!("{b:02x}")).collect();
    fs::write(&file, format!("{json}\n{sum}\n")).unwrap();
    fs::remove_file(place.root.join("вход.txt")).unwrap();
    for key in [Some("KEY=нов"), None] {
        match key {
            Some(key) => place.write(".env", key),
            None => fs::remove_file(place.root.join(".env")).unwrap(),
        }
        place.write("а.md", "2");
        place.back(number).unwrap();
        assert_eq!(fs::read(place.root.join("а.md")).unwrap(), b"1");
        assert_eq!(fs::read_to_string(place.root.join(".env")).ok().as_deref(), key);
    }
}

#[test]
fn in_the_middle_of_a_merge_and_with_something_in_the_way_nothing_changes() {
    let place = Place::with(&[("а.md", "1"), ("п/б.md", "1")]);
    let number = place.keep("").number;
    place.write("а.md", "2");
    fs::write(place.root.join(".git/index.lock"), "").unwrap();
    assert_eq!(place.back(number), Err(Refused::Middle { what: Middle::Locked }));
    fs::remove_file(place.root.join(".git/index.lock")).unwrap();

    let other = tempfile::tempdir().unwrap();
    fs::write(other.path().join("б.md"), "чужд").unwrap();
    fs::remove_dir_all(place.root.join("п")).unwrap();
    place.junction("п", other.path());
    let refused = place.back(number);
    assert!(
        matches!(&refused, Err(Refused::Blocked { paths }) if paths == &["п/б.md"]),
        "{refused:?}"
    );
    assert_eq!(fs::read(other.path().join("б.md")).unwrap(), "чужд".as_bytes());
    assert_eq!(fs::read(place.root.join("а.md")).unwrap(), b"2");
    assert_eq!(place.numbers(), [number]);
}

#[test]
fn what_git_begins_while_the_files_are_read_is_seen_before_any_moves() {
    for commits in [true, false] {
        let (mut place, number) = two();
        let before = state(&place.root);
        let (root, git) = (place.root.clone(), place.git.clone());
        place.on(Meanwhile(move |to: &Path| {
            // The hidden folder is made after the list was looked at.
            if !named(to).starts_with(".desk-versions-") || to.exists() {
                return Ok(());
            }
            if !commits {
                return fs::write(root.join(".git/index.lock"), "");
            }
            let mut commit = Command::new("git");
            commit.arg("-C").arg(&root).args(["commit", "-q", "--allow-empty", "-m", "друг"]);
            assert!(commit.env_clear().envs(git.variables()).status()?.success());
            Ok(())
        }));
        let refused = place.back(number);
        let right = match &refused {
            Err(Refused::Other { .. }) => commits,
            Err(Refused::Middle { what: Middle::Locked }) => !commits,
            _ => false,
        };
        assert!(right, "{refused:?}");
        assert_eq!((state(&place.root), place.plan()), (before, false));
        assert_eq!(place.numbers(), [number]);
    }
}

#[test]
fn a_damaged_content_that_it_needs_is_said_before_anything_moves() {
    let place = Place::plain(&[("а.md", "1")]);
    let number = place.keep("").number;
    let content = whole(&place.data.join("versions/project-7/contents"));
    fs::write(content.keys().next().unwrap(), "друго").unwrap();
    place.write("а.md", "2");
    let before = whole(&place.root);
    assert_eq!(place.back(number), Err(Refused::Damaged));
    assert_eq!((whole(&place.root), place.plan()), (before, false));
    assert_eq!(place.numbers(), [number]);
}

#[test]
fn a_work_that_is_given_up_changes_nothing() {
    let place = Place::plain(&[]);
    let (number, then, now) = made(&place);
    let read = place.compare(number);
    for last in 0.. {
        let mut at = 0;
        let mut go = |_| {
            at += 1;
            at <= last
        };
        match place.versions.go_back(ONE, number, &place.root, &read, &mut go) {
            Ok(_) => break,
            Err(refused) => assert_eq!(refused, Refused::Stopped, "{last}"),
        }
        assert_eq!(state(&place.root), now, "{last}");
        assert_eq!((place.plan(), place.numbers()), (false, vec![number]), "{last}");
    }
    assert_eq!(state(&place.root), then);
}

/// The `at`-th name that changes fails, or that one and all after it.
struct Fails {
    at: u64,
    asked: AtomicU64,
    for_good: bool,
}

impl Fails {
    fn at(at: u64, for_good: bool) -> Self {
        Self { at, asked: AtomicU64::new(0), for_good }
    }
}

impl Disk for Fails {
    fn room(&self, folder: &Path) -> io::Result<Room> {
        Ok(Room { free: u64::MAX, most: None, volume: folder.into() })
    }
    fn moves(&self, _: &Path) -> io::Result<()> {
        let now = self.asked.fetch_add(1, Ordering::Relaxed);
        let fails = now == self.at || self.for_good && now > self.at;
        // ERROR_DISK_FULL
        if fails { Err(io::Error::from_raw_os_error(112)) } else { Ok(()) }
    }
}

#[test]
fn a_disk_that_fails_once_leaves_all_as_it_was_or_as_it_has_to_be() {
    let (mut refused, mut rests) = (0, 0);
    for at in 0.. {
        let mut place = Place::plain(&[]);
        let (number, then, now) = made(&place);
        let before = whole(&place.root);
        place.on(Fails::at(at, false));
        match place.back(number) {
            Err(why) => {
                assert_eq!(why, Refused::Disk { code: 112 }, "{at}");
                assert_eq!(state(&place.root), now, "{at}");
                assert_eq!(whole(&place.root), before, "the same files with their hours: {at}");
                assert_eq!((place.plan(), place.numbers()), (false, vec![number]), "{at}");
                refused += 1;
            }
            Ok(went) => {
                if went.rest {
                    assert_eq!(
                        (place.waits(), place.settle()),
                        (Some(Waits::Rest), Ok(None)),
                        "{at}"
                    );
                    rests += 1;
                }
                let is = state(&place.root);
                // A folder that it could not take away may stay with nothing in it.
                assert_eq!(files(&is), files(&then), "{at}");
                assert!(!place.plan(), "{at}");
                if is == then && !went.rest && refused > 0 && rests > 0 {
                    break;
                }
            }
        }
        assert!(at < 200);
    }
    assert!(refused > 15, "{refused}");
}

#[test]
fn a_disk_that_goes_away_leaves_a_plan_and_the_next_start_puts_it_right() {
    let mut half = 0;
    for at in 0.. {
        let mut place = Place::plain(&[]);
        let (number, then, now) = made(&place);
        place.on(Fails::at(at, true));
        let went = place.back(number);
        if let Err(Refused::Half { paths, folder, before }) = &went {
            half += 1;
            assert!(!paths.is_empty() && place.root.join(folder).is_dir() && place.plan(), "{at}");
            assert!(place.numbers().contains(before), "{at}");
        }
        place.on(desk_parcel::disk::Windows);
        place.settle().unwrap();
        let is = state(&place.root);
        if went.is_ok() {
            assert_eq!(files(&is), files(&then), "{at}");
        } else {
            assert_eq!(is, now, "{at}");
        }
        assert!(!place.plan(), "{at}");
        if went.is_ok_and(|went| !went.rest) {
            break;
        }
        assert!(at < 200);
    }
    assert!(half > 5, "{half}");
}

/// Ends the program at the `at`-th name that changes, as a loss of power does.
struct Ends(AtomicU64);

const ENDED: i32 = 77;

impl Disk for Ends {
    fn room(&self, folder: &Path) -> io::Result<Room> {
        desk_parcel::disk::Windows.room(folder)
    }
    fn moves(&self, _: &Path) -> io::Result<()> {
        if self.0.fetch_sub(1, Ordering::Relaxed) == 0 {
            std::process::exit(ENDED);
        }
        Ok(())
    }
}

/// Is no test of its own: the second start of this program, by [`ends_at`].
#[test]
fn the_one_that_ends() {
    let Ok(folder) = std::env::var("DESK_TEST_FOLDER") else { return };
    let number = |name: &str| std::env::var(name).unwrap().parse::<u64>().unwrap();
    let folder = PathBuf::from(folder);
    let (root, data) = (folder.join("моят проект"), folder.join("данни"));
    let ends = Ends(number("DESK_TEST_AT").into());
    let versions = Versions::of(&data, &[], git_in(&folder)).on(ends);
    match number("DESK_TEST_VERSION") {
        0 => drop(versions.settle(ONE, &root, &mut |_| true).unwrap()),
        version => {
            let read = versions.compare(ONE, version, &root, &mut |_| true).unwrap();
            versions.go_back(ONE, version, &root, &read, &mut |_| true).unwrap();
        }
    }
}

/// Whether it ended before the work did. Version 0: a settling.
fn ends_at(place: &Place, at: u64, version: u64) -> bool {
    let done = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "the_one_that_ends", "--nocapture"])
        .env("DESK_TEST_FOLDER", place.root.parent().unwrap())
        .env("DESK_TEST_AT", at.to_string())
        .env("DESK_TEST_VERSION", version.to_string())
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&done.stderr).into_owned();
    assert!(done.status.success() || done.status.code() == Some(ENDED), "{text}");
    !done.status.success()
}

#[test]
fn after_a_sudden_end_the_next_start_finishes_it_or_takes_it_back() {
    let mut seen = vec![];
    for at in 0.. {
        let place = Place::plain(&[]);
        let (number, then, now) = made(&place);
        let ended = ends_at(&place, at, number);
        let settled = place.settle().unwrap();
        let is = state(&place.root);
        match settled {
            Some(Settled::TakenBack) => assert_eq!(is, now, "{at}"),
            Some(Settled::Finished) => assert_eq!(is, then, "{at}"),
            None => assert!(is == now || is == then, "{at}: {is:?}"),
        }
        assert!(!place.plan() && place.settle() == Ok(None), "{at}");
        seen.push(settled);
        if !ended {
            break;
        }
        assert!(at < 200);
    }
    for one in [Settled::TakenBack, Settled::Finished] {
        assert!(seen.contains(&Some(one)), "{seen:?}");
    }
}

/// Ended once while it returned, and then again while it was being taken back.
#[test]
fn a_settling_that_ends_suddenly_too_is_settled_by_the_next_one() {
    // Where the first one has to end, so that several files are not in their places.
    let some = (0..).find(|at| {
        let place = Place::plain(&[]);
        let (number, _, now) = made(&place);
        assert!(ends_at(&place, *at, number));
        let is = state(&place.root);
        files(&now).iter().filter(|(path, _)| !is.contains_key(*path)).count() > 2
    });
    for at in 0.. {
        let place = Place::plain(&[]);
        let (number, _, now) = made(&place);
        assert!(ends_at(&place, some.unwrap(), number));
        let ended = ends_at(&place, at, 0);
        place.settle().unwrap();
        assert_eq!(state(&place.root), now, "{at}");
        assert!(!place.plan(), "{at}");
        if !ended {
            assert!(at > 5, "{at}");
            break;
        }
    }
}

fn named(path: &Path) -> String {
    path.file_name().unwrap().to_string_lossy().into_owned()
}

/// Somebody else, at exactly the moment before a name changes.
struct Meanwhile<F>(F);

impl<F: Fn(&Path) -> io::Result<()>> Disk for Meanwhile<F> {
    fn room(&self, folder: &Path) -> io::Result<Room> {
        desk_parcel::disk::Windows.room(folder)
    }
    fn moves(&self, to: &Path) -> io::Result<()> {
        self.0(to)
    }
}

/// Whether it is a file in the hidden folder that is there already, so one that is being cleared.
fn clears(path: &Path, what: &str) -> bool {
    named(path).starts_with(what) && path.exists()
}

fn full() -> io::Result<()> {
    Err(io::Error::from_raw_os_error(112))
}

/// Two files that have changed since the version, and its number.
fn two() -> (Place, u64) {
    let place = Place::with(&[("а.md", "1"), ("б.md", "1")]);
    let number = place.keep("").number;
    place.write("а.md", "2");
    place.write("б.md", "2");
    (place, number)
}

#[test]
fn a_return_that_is_over_is_never_taken_back() {
    let (mut place, number) = two();
    place.on(Meanwhile(|to: &Path| if clears(to, "old-") { full() } else { Ok(()) }));
    assert!(place.back(number).unwrap().rest);
    assert_eq!(place.waits(), Some(Waits::Rest));
    // He works on: a version can be kept, and the one before cannot go yet.
    place.remove("а.md");
    place.write("б.md", "3");
    place.keep("после");
    let before = place.numbers()[1];
    assert!(matches!(place.versions.remove(ONE, before), Err(Refused::Rest { .. })));

    place.on(desk_parcel::disk::Windows);
    assert_eq!(place.settle(), Ok(None));
    assert_eq!((place.text("а.md"), place.text("б.md").as_deref()), (None, Some("3")));
    assert_eq!((place.plan(), place.waits(), place.hidden()), (false, None, vec![]));
    place.versions.remove(ONE, before).unwrap();
}

#[test]
fn a_return_that_failed_and_was_put_back_is_over_too() {
    let (mut place, number) = two();
    let asked = AtomicU64::new(0);
    place.on(Meanwhile(move |to: &Path| {
        let first = named(to) == "б.md" && asked.fetch_add(1, Ordering::Relaxed) == 0;
        if first || clears(to, "new-") { full() } else { Ok(()) }
    }));
    assert_eq!(place.back(number), Err(Refused::Disk { code: 112 }));
    assert_eq!((place.text("а.md").as_deref(), place.waits()), (Some("2"), Some(Waits::Rest)));
    place.remove("а.md");
    place.on(desk_parcel::disk::Windows);
    assert_eq!((place.settle(), place.text("а.md")), (Ok(None), None));
    assert_eq!((place.plan(), place.hidden()), (false, vec![]));
}

/// The mark cannot be written and something stays: then the plan goes, and not his work.
#[test]
fn without_the_mark_there_is_no_plan_either() {
    let (mut place, number) = two();
    let asked = AtomicU64::new(0);
    place.on(Meanwhile(move |to: &Path| {
        let mark = clears(to, "return.plan") && asked.fetch_add(1, Ordering::Relaxed) == 0;
        if mark || clears(to, "old-") { full() } else { Ok(()) }
    }));
    assert!(place.back(number).unwrap().rest);
    assert_eq!((place.plan(), place.waits(), place.hidden().len()), (false, None, 1));
    place.remove("а.md");
    place.on(desk_parcel::disk::Windows);
    assert_eq!((place.settle(), place.text("а.md")), (Ok(None), None));
}

/// Taken back after a sudden end, it has put aside new files, and those are of the version itself.
#[test]
fn the_version_stays_while_its_files_wait_in_a_hidden_folder() {
    let (mut place, number, now) = stopped();
    place.on(Meanwhile(|to: &Path| if clears(to, "old-") { full() } else { Ok(()) }));
    assert_eq!(place.settle(), Ok(Some(Settled::TakenBack)));
    assert_eq!(place.waits(), Some(Waits::Rest));
    let rest = |place: &Place| matches!(place.versions.remove(ONE, number), Err(Refused::Rest { folders }) if !folders.is_empty());
    assert!(rest(&place));
    // Another return carries it on.
    let other = place.keep("друга").number;
    place.write("б.md", "3");
    assert!(place.back(other).unwrap().rest);
    assert!(rest(&place));
    place.on(desk_parcel::disk::Windows);
    assert_eq!((place.settle(), place.plan(), place.hidden()), (Ok(None), false, vec![]));
    place.versions.remove(ONE, number).unwrap();
    assert_eq!(state(&place.root), now);
}

#[test]
fn a_second_return_does_not_forget_the_hidden_folder_of_the_first() {
    let (mut place, number) = two();
    place.on(Meanwhile(|to: &Path| if clears(to, "old-") { full() } else { Ok(()) }));
    let first = place.back(number).unwrap();
    place.write("а.md", "3");
    assert!(place.back(number).unwrap().rest);
    assert_eq!(place.hidden().len(), 2);
    assert!(matches!(place.versions.remove(ONE, first.before), Err(Refused::Rest { .. })));
    place.on(desk_parcel::disk::Windows);
    assert_eq!((place.settle(), place.plan(), place.hidden()), (Ok(None), false, vec![]));
    place.versions.remove(ONE, first.before).unwrap();
}

#[test]
fn while_one_is_half_done_nothing_is_kept_and_nothing_removed() {
    let (place, number, _) = stopped();
    let kept = whole(&place.data);
    assert_eq!(place.waits(), Some(Waits::Half));
    assert!(matches!(place.try_keep(&Ask::default()), Err(Refused::Unfinished { .. })));
    assert!(matches!(place.versions.remove_all(ONE), Err(Refused::Unfinished { .. })));
    assert_eq!(whole(&place.data), kept);
    place.settle().unwrap();
    place.keep("");
    assert!(place.numbers().contains(&number));
    place.versions.remove_all(ONE).unwrap();
    assert!(place.numbers().is_empty());
}

#[test]
fn a_file_of_somebody_else_that_takes_the_name_meanwhile_stays_whole() {
    // In the place of one that changes: the old one cannot go back, and waits in the hidden folder.
    let (mut place, number) = two();
    let other = |to: &Path| if to.exists() { Ok(()) } else { fs::write(to, "чужд") };
    place.on(Meanwhile(move |to: &Path| if named(to) == "а.md" { other(to) } else { Ok(()) }));
    let refused = place.back(number);
    let Err(Refused::Half { paths, folder, before }) = refused else { panic!("{refused:?}") };
    assert_eq!(paths, ["а.md"]);
    assert_eq!(place.text("а.md").as_deref(), Some("чужд"));
    assert_eq!(place.text("б.md").as_deref(), Some("2"));
    let waits = fs::read_dir(place.root.join(folder)).unwrap().map(|entry| entry.unwrap().path());
    let waits: Vec<_> = waits.filter(|path| named(path).starts_with("old-")).collect();
    assert_eq!(waits.iter().map(|path| fs::read(path).unwrap()).collect::<Vec<_>>(), [b"2"]);
    assert_eq!(place.file(before, "а.md").unwrap(), b"2");

    // In the place of one that comes: all is as it was.
    let (mut place, number) = two();
    place.remove("б.md");
    place.on(Meanwhile(move |to: &Path| if named(to) == "б.md" { other(to) } else { Ok(()) }));
    assert!(matches!(place.back(number), Err(Refused::Other { .. })));
    assert_eq!(place.text("б.md").as_deref(), Some("чужд"));
    assert_eq!((place.text("а.md").as_deref(), place.plan()), (Some("2"), false));
}

/// Another file is on the disk than the one that was written there.
struct Spoils(PathBuf);

impl Disk for Spoils {
    fn room(&self, folder: &Path) -> io::Result<Room> {
        desk_parcel::disk::Windows.room(folder)
    }
    fn takes(&self, _: u64) -> io::Result<()> {
        let all = fs::read_dir(&self.0)?.map(|entry| entry.unwrap().path());
        for stage in all.filter(|path| named(path).starts_with(".desk-versions-")) {
            // While the second is written the first is whole already.
            if stage.join("new-1").exists() {
                fs::write(stage.join("new-0"), "друго")?;
            }
        }
        Ok(())
    }
}

#[test]
fn what_the_disk_does_not_give_back_as_it_was_written_does_not_come() {
    let (mut place, number) = two();
    let before = state(&place.root);
    place.on(Spoils(place.root.clone()));
    assert_eq!(place.back(number), Err(Refused::Disk { code: 0 }));
    assert_eq!((state(&place.root), place.plan()), (before, false));
}

#[test]
fn a_link_that_takes_the_name_of_a_folder_meanwhile_leads_nothing_out() {
    let mut place = Place::with(&[("а.md", "1"), ("п/н.md", "1")]);
    let number = place.keep("").number;
    place.write("а.md", "2");
    fs::remove_dir_all(place.root.join("п")).unwrap();
    let outside = tempfile::tempdir().unwrap();
    let (link, to) = (place.root.join("п"), outside.path().to_owned());
    place.on(Meanwhile(move |at: &Path| {
        if named(at) == "п" && !link.exists() {
            junction(&link, &to);
        }
        Ok(())
    }));
    assert!(matches!(place.back(number), Err(Refused::Other { .. })));
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
    assert_eq!((place.text("а.md").as_deref(), place.plan()), (Some("2"), false));
}

#[test]
fn what_the_store_does_not_hold_is_not_cleared() {
    let (mut place, number) = two();
    let contents = place.data.join("versions/project-7/contents");
    // The second time the plan is written all files are in their places, and nothing is cleared yet.
    place.on(Meanwhile(move |to: &Path| {
        if clears(to, "return.plan") {
            for path in whole(&contents).into_keys() {
                fs::write(path, "друго")?;
            }
        }
        Ok(())
    }));
    assert!(place.back(number).unwrap().rest);
    assert_eq!(place.text("а.md").as_deref(), Some("1"));
    place.on(desk_parcel::disk::Windows);
    place.settle().unwrap();
    let [hidden] = &place.hidden()[..] else { panic!("it is not there") };
    let old = whole(hidden).into_iter().filter(|(path, _)| named(path).starts_with("old-"));
    assert_eq!(old.map(|(_, (bytes, _))| bytes).collect::<Vec<_>>(), [b"2", b"2"]);
}

#[test]
fn an_empty_folder_is_not_made_again_through_a_link() {
    let (place, ..) = stopped_with(|place| {
        fs::create_dir_all(place.root.join("к/празна")).unwrap();
        fs::create_dir_all(place.root.join("л/празна")).unwrap();
    });
    for folder in ["к", "л"] {
        fs::remove_dir_all(place.root.join(folder)).unwrap();
    }
    let outside = tempfile::tempdir().unwrap();
    place.junction("к", outside.path());
    assert_eq!(place.settle(), Ok(Some(Settled::TakenBack)));
    assert!(place.root.join("л/празна").is_dir());
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
}

fn stopped() -> (Place, u64, State) {
    stopped_with(|_| ())
}

/// Stopped in the middle, with the changed file of these not as before.
fn stopped_with(more: impl Fn(&Place)) -> (Place, u64, State) {
    for at in 0.. {
        let place = Place::with(&[("а.md", "1"), ("б.md", "1")]);
        more(&place);
        let number = place.keep("").number;
        place.write("а.md", "2");
        place.write("б.md", "2");
        let now = state(&place.root);
        assert!(ends_at(&place, at, number));
        if fs::read(place.root.join("а.md")).is_ok_and(|bytes| bytes == b"1") {
            return (place, number, now);
        }
    }
    unreachable!()
}

#[test]
fn when_he_has_worked_there_since_nothing_moves_until_he_chooses() {
    let (place, number, _) = stopped();
    place.write("б.md", "писано след това");
    let before = state(&place.root);
    let Err(Refused::Unfinished { what }) = place.settle() else { panic!("it was settled") };
    let Unfinished { version, before: kept, paths, commit, .. } = what.clone();
    assert_eq!((version, paths, commit), (number, vec!["б.md".to_owned()], false));
    assert_eq!(state(&place.root), before);
    // Both versions are needed, and another return waits too.
    for one in [number, kept] {
        assert!(matches!(place.versions.remove(ONE, one), Err(Refused::Unfinished { .. })));
    }
    assert_eq!(place.back(number), Err(Refused::Unfinished { what }));

    place.versions.abandon(ONE, &place.root).unwrap();
    assert_eq!(place.settle(), Ok(None));
    place.back(kept).unwrap();
    assert_eq!(fs::read(place.root.join("а.md")).unwrap(), b"2");
    assert_eq!(fs::read(place.root.join("б.md")).unwrap(), b"2");
    place.back(number).unwrap();
}

#[test]
fn what_he_writes_while_it_is_settled_stays_in_its_place() {
    let (place, ..) = stopped();
    let (file, mut asked) = (place.root.join("а.md"), 0);
    // The first file was read already, and the second is being read.
    let settled = place.versions.settle(ONE, &place.root, &mut |_| {
        asked += 1;
        if asked == 2 {
            fs::write(&file, "писано сега").unwrap();
        }
        true
    });
    assert!(
        matches!(&settled, Err(Refused::Unfinished { what }) if what.paths == ["а.md"]),
        "{settled:?}"
    );
    assert_eq!(place.text("а.md").as_deref(), Some("писано сега"));
    assert_eq!(place.text("б.md").as_deref(), Some("2"));
}

#[test]
fn nothing_is_taken_back_when_the_store_does_not_hold_what_goes() {
    let (place, ..) = stopped();
    let sum: String = Sha256::digest("1").iter().map(|b| format!("{b:02x}")).collect();
    let content = place.data.join("versions/project-7/contents").join(&sum[..2]).join(&sum);
    assert!(content.exists());
    fs::write(content, "друго").unwrap();
    let before = state(&place.root);
    assert_eq!(place.settle(), Err(Refused::Damaged));
    assert_eq!(state(&place.root), before);
}

#[test]
fn with_another_commit_since_nothing_moves() {
    let (place, _, _) = stopped();
    place.commit();
    let before = state(&place.root);
    let settled = place.settle();
    assert!(
        matches!(&settled, Err(Refused::Unfinished { what }) if what.commit && what.paths.is_empty()),
        "{settled:?}"
    );
    assert_eq!(state(&place.root), before);
}

#[test]
fn another_return_settles_the_first_one_by_itself() {
    let (place, number, now) = stopped();
    let read = place.compare(number);
    // The list was of the half state, so he sees the right one first.
    let Err(Refused::Other { now: list }) = place.back_by(number, &read) else { panic!("it went") };
    assert_eq!(state(&place.root), now);
    place.back_by(number, &list).unwrap();
    assert_eq!(fs::read(place.root.join("б.md")).unwrap(), b"1");
}

#[test]
fn a_plan_that_somebody_changed_is_not_followed() {
    let (place, ..) = stopped();
    let plan = place.data.join("versions/project-7/return.plan");
    let text = fs::read_to_string(&plan).unwrap();
    let json = text.lines().next().unwrap();
    // Also one whose sum is right: no path of it may lead out of the project.
    let sealed = |from: &str, to: &str| {
        let json = json.replace(from, to);
        let sum: String = Sha256::digest(&json).iter().map(|b| format!("{b:02x}")).collect();
        assert!(json.contains(to));
        format!("{json}\n{sum}\n")
    };
    let before = state(&place.root);
    for other in [
        text.replace("а.md", "../а.md"),
        sealed("\"а.md", "\"../а.md"),
        sealed("\".desk-versions-", "\"../.desk-versions-"),
    ] {
        fs::write(&plan, &other).unwrap();
        assert_eq!(place.settle(), Err(Refused::Damaged), "{other}");
        assert_eq!(state(&place.root), before);
    }
    place.versions.abandon(ONE, &place.root).unwrap();
    assert!(!place.plan());
    assert!(place.try_keep(&Ask::default()).is_ok());
}
