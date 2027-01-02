//! A separate copy of the project: filled, read, and files of it taken into the project. Made-up projects.

mod common;

use common::*;
use desk_versions::{
    Ask, Disk, Done, Ended, Kind, Middle, Refused, Room, Root, Settled, State, Taking, Three,
    Versions, Went, Why, three,
};
use sha2::{Digest, Sha256};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const NAME: &str = "плащане";

/// A project, one copy of it, and the start of both.
struct Two {
    place: Place,
    copy: PathBuf,
    first: u64,
    start: State,
}

fn go() -> impl FnMut(desk_versions::Step) -> bool {
    |_| true
}

fn copy_of(place: &Place, name: &str) -> PathBuf {
    let copy = place.data.join("copies").join(name);
    fs::create_dir_all(&copy).unwrap();
    copy
}

impl Two {
    fn of(place: Place) -> Self {
        let ask = Ask { copy: Some(NAME.into()), ..Ask::default() };
        let first = place.try_keep(&ask).unwrap().number;
        let copy = copy_of(&place, "1");
        let start = place.versions.lay_out(ONE, first, &copy, &mut go()).unwrap();
        Self { place, copy, first, start }
    }
    fn with(files: &[(&str, &str)]) -> Self {
        Self::of(Place::with(files))
    }
    fn write(&self, path: &str, text: &str) {
        let path = self.copy.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    fn remove(&self, path: &str) {
        fs::remove_file(self.copy.join(path)).unwrap();
    }
    fn mine(&self) -> State {
        let root = Root::Copy(&self.copy);
        self.place.versions.state(root, Some(&self.start), &mut go()).unwrap()
    }
    fn list(&self, mine: &State) -> Three {
        let root = Root::Project(&self.place.root);
        let now = self.place.versions.state(root, Some(&self.start), &mut go()).unwrap();
        three(&self.start, mine, &now)
    }
    fn keep_from(&self, mine: &State, paths: &[&str]) -> Result<Done, Refused> {
        let paths = owned(paths);
        self.place.versions.keep_from(ONE, &self.copy, mine, &paths, NAME, &mut go())
    }
    fn take_by(
        &self,
        number: u64,
        mine: &State,
        read: &Three,
        paths: &[&str],
    ) -> Result<Went, Refused> {
        let (start, paths) = (&self.start, &owned(paths)[..]);
        let what = Taking { name: NAME, start, copy: mine, read, paths };
        self.place.versions.take(ONE, number, &self.place.root, &what, &mut go())
    }
    fn take(&self, paths: &[&str]) -> Result<Went, Refused> {
        let mine = self.mine();
        let number = self.keep_from(&mine, paths)?.number;
        self.take_by(number, &mine, &self.list(&mine), paths)
    }
    fn text(&self, path: &str) -> Option<String> {
        fs::read_to_string(self.place.root.join(path)).ok()
    }
}

fn owned(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| path.to_string()).collect()
}

fn paths(lines: &[desk_versions::Line]) -> Vec<&str> {
    lines.iter().map(|line| &*line.path).collect()
}

/// The bytes of all files but those of Git.
fn bytes(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let all = whole(root).into_iter().map(|(path, (bytes, _))| (path, bytes));
    all.filter(|(path, _)| !path.components().any(|one| one.as_os_str() == ".git")).collect()
}

#[test]
fn a_copy_has_the_files_of_the_version_and_no_keys() {
    let place = Place::with(&[("а.md", "1"), ("п/дълбоко/б.md", "2"), (".gitignore", "build/\n")]);
    place.write(".env", "KEY=НИКОГА");
    place.write("build/в.js", "3");
    fs::create_dir(place.root.join("празна")).unwrap();
    let before = whole(&place.root);
    let two = Two::of(place);
    assert_eq!(whole(&two.place.root), before);
    let files: Vec<_> = two.start.files.keys().map(String::as_str).collect();
    assert_eq!(files, [".gitignore", "а.md", "п/дълбоко/б.md"]);
    assert_eq!(whole(&two.copy).len(), 3);
    assert!(two.copy.join("празна").is_dir() && !two.copy.join(".env").exists());
    assert_eq!(two.place.versions.state_of(ONE, two.first), Ok(two.start.clone()));
    let mine = two.mine();
    assert_eq!((&mine.files, &mine.empty), (&two.start.files, &two.start.empty));
    assert_eq!(two.list(&mine), Three { named: vec![], ..Three::default() });

    // Never over something that is there.
    let again = two.place.versions.lay_out(ONE, two.first, &two.copy, &mut go());
    assert!(matches!(again, Err(Refused::Blocked { .. })), "{again:?}");
}

#[test]
fn how_much_a_copy_would_be_is_said_without_opening_a_file() {
    use std::os::windows::fs::OpenOptionsExt;
    let place = Place::with(&[("а.md", "12"), ("п/б😀.md", "345"), (".gitignore", "build/\n")]);
    place.write(".env", "KEY=НИКОГА");
    place.write("build/много/дълъг/път/в.js", "3");
    let all = fs::OpenOptions::new().read(true).share_mode(0).open(place.root.join("а.md"));
    let size = place.versions.size(&place.root).unwrap();
    drop(all.unwrap());
    assert_eq!((size.files, size.bytes, size.longest), (3, 2 + 3 + 7, ".gitignore".len()));
    let left: Vec<_> = size.left.iter().map(|left| (&*left.path, left.folder, left.why)).collect();
    assert_eq!(left, [(".env", false, Why::Key), ("build", true, Why::Ignored)]);
    fs::create_dir(place.root.join("п/празна папка 😀")).unwrap();
    assert_eq!(place.versions.size(&place.root).unwrap().longest, 2 + 15);
    assert!(!place.data.join("versions").exists());
    assert_eq!(place.versions.size(&place.data), Err(Refused::OfTheProgram));
}

#[test]
fn a_damaged_content_does_not_come_into_a_copy() {
    let two = Two::with(&[("а.md", "1")]);
    for path in whole(&two.place.data.join("versions/project-7/contents")).into_keys() {
        fs::write(path, "друго").unwrap();
    }
    let copy = copy_of(&two.place, "2");
    let laid = two.place.versions.lay_out(ONE, two.first, &copy, &mut go());
    assert_eq!(laid, Err(Refused::Damaged));
}

/// The version is from a day when the list of keys did not know that name.
#[test]
fn what_is_a_key_today_does_not_come_into_a_copy() {
    let two = Two::with(&[("а.md", "1"), ("вход.txt", "KEY=стар")]);
    let file = two.place.data.join(format!("versions/project-7/{}.json", two.first));
    let text = fs::read_to_string(&file).unwrap();
    let json = text.lines().next().unwrap().replace("вход.txt", ".env");
    let sum: String = Sha256::digest(&json).iter().map(|b| format!("{b:02x}")).collect();
    fs::write(&file, format!("{json}\n{sum}\n")).unwrap();
    let copy = copy_of(&two.place, "2");
    let start = two.place.versions.lay_out(ONE, two.first, &copy, &mut go()).unwrap();
    assert_eq!(start.files.keys().collect::<Vec<_>>(), ["а.md"]);
    assert!(start.left.iter().any(|left| left.path == ".env" && left.why == Why::Key));
    assert!(copy.join("а.md").exists() && !copy.join(".env").exists());
}

/// Another file is in the copy than the one that was written there.
struct Spoils(PathBuf);

impl Disk for Spoils {
    fn room(&self, folder: &Path) -> io::Result<Room> {
        desk_parcel::disk::Windows.room(folder)
    }
    fn takes(&self, _: u64) -> io::Result<()> {
        // While the second is written the first is whole already.
        if self.0.join("б.md").exists() {
            fs::write(self.0.join("а.md"), "друго")
        } else {
            Ok(())
        }
    }
}

#[test]
fn a_copy_that_the_disk_does_not_give_back_as_it_was_written_is_not_one() {
    let mut two = Two::with(&[("а.md", "1"), ("б.md", "1")]);
    let (copy, git) = (copy_of(&two.place, "2"), two.place.git.clone());
    two.place.versions = Versions::of(&two.place.data, &[], git).on(Spoils(copy.clone()));
    let laid = two.place.versions.lay_out(ONE, two.first, &copy, &mut go());
    assert_eq!(laid, Err(Refused::Disk { code: 0 }));
}

#[test]
fn in_the_data_folder_only_the_folder_of_a_copy_is_open() {
    let two = Two::with(&[("а.md", "1")]);
    let data = &two.place.data;
    fs::create_dir_all(data.join("accounts/1")).unwrap();
    junction(&data.join("copies/проект"), &two.place.root);
    junction(&data.join("copies/сметка"), &data.join("accounts/1"));
    fs::create_dir(two.copy.join("п")).unwrap();
    let state = |root: Root| two.place.versions.state(root, None, &mut go());
    for path in
        ["", "versions", "copies", "copies/1/п", "accounts/1", "copies/проект", "copies/сметка"]
    {
        assert_eq!(state(Root::Copy(&data.join(path))), Err(Refused::OfTheProgram), "{path}");
    }
    assert_eq!(state(Root::Copy(&two.place.root)), Err(Refused::OfTheProgram));
    assert_eq!(state(Root::Project(&two.copy)), Err(Refused::OfTheProgram));
    assert_eq!(state(Root::Copy(&data.join("copies/няма"))), Err(Refused::NoFolder));
    assert!(state(Root::Copy(&two.copy)).is_ok());
}

/// The data folder lies in a repository that ignores it.
#[test]
fn a_repository_above_the_copy_is_not_asked() {
    let two = Two::with(&[("а.md", "1")]);
    fs::write(two.place.data.join(".gitignore"), "*\n").unwrap();
    let mut made = Command::new("git");
    made.arg("-C").arg(&two.place.data).args(["init", "-q"]).env_clear();
    assert!(made.envs(two.place.git.variables()).status().unwrap().success());
    two.write("нов.md", "2");
    assert_eq!(paths(&two.list(&two.mine()).come), ["нов.md"]);
    // One of its own that Git does not know as such.
    fs::create_dir(two.copy.join(".git")).unwrap();
    assert_eq!(paths(&two.list(&two.mine()).come), ["нов.md"]);
}

#[test]
fn a_file_that_git_no_longer_lists_is_not_gone() {
    let two = Two::with(&[("а.md", "1"), ("б.md", "1"), ("п/в.md", "1"), ("п/г.md", "1")]);
    let git = |what: &[&str]| {
        let mut git = Command::new("git");
        git.arg("-C").arg(&two.copy).args(what).env_clear().envs(two.place.git.variables());
        assert!(git.status().unwrap().success());
    };
    git(&["init", "-q"]);
    two.write(".gitignore", "а.md\nп/\nтайно.md\n");
    two.write("п/г.md", "2");
    two.write("тайно.md", "не се предлага");
    let mine = two.mine();
    assert_eq!(
        mine.files.keys().collect::<Vec<_>>(),
        [".gitignore", "а.md", "б.md", "п/в.md", "п/г.md"]
    );
    let list = two.list(&mine);
    assert_eq!((paths(&list.gone), paths(&list.changed)), (vec![], vec!["п/г.md"]));
    assert!(list.named.iter().any(|left| left.path == "тайно.md" && left.why == Why::Ignored));
}

#[test]
fn what_did_not_open_is_said_and_is_not_gone() {
    use std::os::windows::fs::OpenOptionsExt;
    let two = Two::with(&[("а.md", "1"), ("б.md", "1")]);
    let held = fs::OpenOptions::new().read(true).share_mode(0).open(two.copy.join("а.md")).unwrap();
    let mine = two.mine();
    assert!(mine.left.iter().any(|left| left.path == "а.md" && left.why == Why::Unread));
    assert_eq!(two.list(&mine).gone, []);
    drop(held);
}

fn worked() -> Two {
    let two = Two::with(&[
        ("а.md", "1"),
        ("б.md", "1"),
        ("място", "файл"),
        ("общ.md", "1"),
        ("стар/х.md", "1"),
        ("негов.md", "1"),
    ]);
    two.place.write(".env", "KEY=НИКОГА");
    two.write("а.md", "от копието");
    two.remove("стар/х.md");
    fs::remove_dir(two.copy.join("стар")).unwrap();
    two.write("нов/дълбоко/н.md", "нов");
    two.remove("място");
    two.write("място/в.md", "на мястото на файл");
    two.write("общ.md", "от копието");
    two.place.write("общ.md", "от проекта");
    two.place.write("негов.md", "от проекта");
    two
}

const ALL: [&str; 4] = ["а.md", "нов/дълбоко/н.md", "място/в.md", "стар/х.md"];

#[test]
fn only_the_chosen_files_change_and_a_return_takes_them_back() {
    let two = worked();
    let (before, git) = (bytes(&two.place.root), whole(&two.place.root.join(".git")));
    let list = two.list(&two.mine());
    assert_eq!(
        (paths(&list.both), paths(&list.gone)),
        (vec!["общ.md"], vec!["място", "стар/х.md"])
    );
    let went = two.take(&ALL).unwrap();
    // The file in the place of which a folder comes goes by itself.
    assert_eq!((went.gone, went.changed, went.come, went.rest), (2, 1, 2, false));
    assert_eq!(two.text("а.md").as_deref(), Some("от копието"));
    assert_eq!(two.text("място/в.md").as_deref(), Some("на мястото на файл"));
    assert_eq!(two.text("нов/дълбоко/н.md").as_deref(), Some("нов"));
    assert!(!two.place.root.join("стар").exists());
    for path in ["общ.md", "негов.md"] {
        assert_eq!(two.text(path).as_deref(), Some("от проекта"), "{path}");
    }
    assert_eq!(two.text(".env").as_deref(), Some("KEY=НИКОГА"));
    assert_eq!(whole(&two.place.root.join(".git")), git);
    let list = two.list(&two.mine());
    assert_eq!((paths(&list.both), list.come.len() + list.changed.len()), (vec!["общ.md"], 0));

    let listed = two.place.versions.list(ONE).unwrap();
    let taken =
        listed.versions.iter().find(|one| matches!(one.kind, Kind::FromCopy { .. })).unwrap();
    let kind = Kind::BeforeTaking { version: taken.number, name: NAME.into() };
    assert_eq!((listed.versions[0].number, &listed.versions[0].kind), (went.before, &kind));
    let read = two.place.compare(went.before);
    two.place.versions.go_back(ONE, went.before, &two.place.root, &read, &mut go()).unwrap();
    assert_eq!(bytes(&two.place.root), before);
}

#[test]
fn a_file_changed_in_both_is_taken_when_he_says_so_and_without_the_copy() {
    let two = worked();
    let mine = two.mine();
    let number = two.keep_from(&mine, &["общ.md"]).unwrap().number;
    fs::remove_dir_all(&two.copy).unwrap();
    let went = two.take_by(number, &mine, &two.list(&mine), &["общ.md"]).unwrap();
    assert_eq!(two.text("общ.md").as_deref(), Some("от копието"));
    assert_eq!(two.place.file(went.before, "общ.md").unwrap(), "от проекта".as_bytes());
    assert_eq!(two.text("а.md").as_deref(), Some("1"));
}

#[test]
fn a_file_of_the_start_that_the_project_ignores_now_is_taken_too() {
    let two = Two::with(&[("а.md", "1")]);
    two.place.run(&["rm", "-q", "--cached", "а.md"]);
    two.place.write(".gitignore", "а.md\n");
    two.write("а.md", "2");
    let went = two.take(&["а.md"]).unwrap();
    assert_eq!(two.text("а.md").as_deref(), Some("2"));
    assert_eq!(two.place.file(went.before, "а.md").unwrap(), b"1");
}

#[test]
fn nobody_returns_to_a_version_of_chosen_files() {
    let two = worked();
    let number = two.keep_from(&two.mine(), &["а.md"]).unwrap().number;
    let before = whole(&two.place.root);
    let why = Refused::FromCopy { name: NAME.into() };
    let versions = &two.place.versions;
    assert_eq!(versions.compare(ONE, number, &two.place.root, &mut go()), Err(why.clone()));
    let empty = desk_versions::Difference::default();
    let went = versions.go_back(ONE, number, &two.place.root, &empty, &mut go());
    assert_eq!(went, Err(why.clone()));
    let copy = copy_of(&two.place, "2");
    assert_eq!(versions.lay_out(ONE, number, &copy, &mut go()), Err(why));
    assert_eq!(whole(&two.place.root), before);
}

#[test]
fn only_what_is_as_it_was_read_is_kept() {
    let two = worked();
    let mine = two.mine();
    let refused = |paths: &[&str]| two.keep_from(&mine, paths).unwrap_err();
    two.write("а.md", "писано след това");
    two.write("стар/х.md", "пак е тук");
    assert_eq!(refused(&["а.md", "общ.md"]), Refused::Moved { paths: owned(&["а.md"]) });
    assert_eq!(refused(&["стар/х.md"]), Refused::Moved { paths: owned(&["стар/х.md"]) });
    // What was read is in the store already, so nothing would be packed and nothing else would say it.
    two.write("б.md", "и това е писано след това");
    assert_eq!(refused(&["б.md"]), Refused::Moved { paths: owned(&["б.md"]) });
    for path in [".env", "../а.md", ".git/config", ".desk-versions-1/а"] {
        assert_eq!(refused(&[path]), Refused::Blocked { paths: owned(&[path]) });
    }
    assert_eq!(refused(&[]), Refused::Nothing);
    assert_eq!(two.place.versions.list(ONE).unwrap().versions.len(), 1);
}

#[test]
fn with_another_list_or_another_version_nothing_is_taken() {
    let two = worked();
    let mine = two.mine();
    let (read, number) = (two.list(&mine), two.keep_from(&mine, &["а.md"]).unwrap().number);
    let before = bytes(&two.place.root);
    let take = |paths: &[&str]| two.take_by(number, &mine, &read, paths);
    // It is not in the version that was kept.
    assert_eq!(
        take(&["нов/дълбоко/н.md"]),
        Err(Refused::Moved { paths: owned(&["нов/дълбоко/н.md"]) })
    );
    assert_eq!(take(&["негов.md"]), Err(Refused::Blocked { paths: owned(&["негов.md"]) }));
    assert_eq!(take(&[]), Err(Refused::Same));
    assert_eq!(bytes(&two.place.root), before);

    two.place.write("а.md", "и тук");
    let (now, before) = (two.list(&mine), bytes(&two.place.root));
    assert_eq!(paths(&now.both), ["а.md", "общ.md"]);
    assert_eq!(take(&["а.md"]), Err(Refused::OtherThree { now: now.into() }));
    assert_eq!(bytes(&two.place.root), before);
}

/// The list of a copy never has one; here somebody gives such a list.
#[test]
fn a_key_is_not_taken_though_the_list_offers_it() {
    let two = worked();
    let mut mine = two.mine();
    let number = two.keep_from(&mine, &["а.md"]).unwrap().number;
    let is = mine.files["а.md"].clone();
    mine.files.insert("п/.env".into(), is);
    let (read, before) = (two.list(&mine), bytes(&two.place.root));
    assert!(paths(&read.come).contains(&"п/.env"));
    let taken = two.take_by(number, &mine, &read, &["п/.env"]);
    assert_eq!(taken, Err(Refused::Blocked { paths: owned(&["п/.env"]) }));
    assert_eq!(bytes(&two.place.root), before);
}

/// A disk on which nothing can be given a name.
struct Full;

impl Disk for Full {
    fn room(&self, folder: &Path) -> io::Result<Room> {
        desk_parcel::disk::Windows.room(folder)
    }
    fn moves(&self, _: &Path) -> io::Result<()> {
        Err(io::Error::from_raw_os_error(112))
    }
}

#[test]
fn in_the_middle_of_a_merge_a_taking_does_not_begin() {
    let mut two = worked();
    let mine = two.mine();
    let (read, number) = (two.list(&mine), two.keep_from(&mine, &["а.md"]).unwrap().number);
    fs::write(two.place.root.join(".git/index.lock"), "").unwrap();
    let before = bytes(&two.place.root);
    // It is said before anything is written, so this disk is never asked.
    let git = two.place.git.clone();
    two.place.versions = Versions::of(&two.place.data, &[], git).on(Full);
    let taken = two.take_by(number, &mine, &read, &["а.md"]);
    assert_eq!(taken, Err(Refused::Middle { what: Middle::Locked }));
    assert_eq!(bytes(&two.place.root), before);
}

#[test]
fn a_new_file_never_takes_the_place_of_what_is_not_touched() {
    let two = Two::with(&[("а.md", "1"), (".gitignore", "build/\n")]);
    two.write("build", "файл в копието");
    two.place.write("build/в.js", "на проекта");
    let list = two.list(&two.mine());
    assert_eq!(list.blocked.iter().map(|one| &*one.path).collect::<Vec<_>>(), ["build"]);
    assert_eq!(two.take(&["build"]), Err(Refused::Blocked { paths: owned(&["build"]) }));
    assert_eq!(two.text("build/в.js").as_deref(), Some("на проекта"));
}

/// A program that knows no copies says "newer" of these, and not "damaged".
#[test]
fn only_the_versions_of_copies_have_the_next_form() {
    let two = worked();
    let plain = two.place.keep("").number;
    let taken = two.keep_from(&two.mine(), &["а.md"]).unwrap().number;
    for (number, form) in [(plain, 1), (two.first, 2), (taken, 2)] {
        let file = two.place.data.join(format!("versions/project-7/{number}.json"));
        assert!(fs::read_to_string(file).unwrap().starts_with(&format!("{{\"form\":{form},")));
    }
}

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

/// Is no test of its own: the second start of this program, which ends in the middle of a taking.
#[test]
fn the_one_that_ends() {
    let Ok(folder) = std::env::var("DESK_TEST_FOLDER") else { return };
    let number = |name: &str| std::env::var(name).unwrap().parse::<u64>().unwrap();
    let folder = PathBuf::from(folder);
    let (root, data) = (folder.join("моят проект"), folder.join("данни"));
    let versions =
        Versions::of(&data, &[], git_in(&folder)).on(Ends(number("DESK_TEST_AT").into()));
    let start = versions.state_of(ONE, number("DESK_TEST_START")).unwrap();
    let copy = versions.state(Root::Copy(&data.join("copies/1")), Some(&start), &mut go()).unwrap();
    let now = versions.state(Root::Project(&root), Some(&start), &mut go()).unwrap();
    let (read, paths) = (three(&start, &copy, &now), owned(&ALL));
    let what = Taking { name: NAME, start: &start, copy: &copy, read: &read, paths: &paths };
    versions.take(ONE, number("DESK_TEST_VERSION"), &root, &what, &mut go()).unwrap();
}

fn ends_at(two: &Two, at: u64, version: u64) -> bool {
    let done = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "the_one_that_ends", "--nocapture"])
        .env("DESK_TEST_FOLDER", two.place.root.parent().unwrap())
        .env("DESK_TEST_AT", at.to_string())
        .env("DESK_TEST_START", two.first.to_string())
        .env("DESK_TEST_VERSION", version.to_string())
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&done.stderr).into_owned();
    assert!(done.status.success() || done.status.code() == Some(ENDED), "{text}");
    !done.status.success()
}

#[test]
fn a_taking_that_ends_suddenly_is_finished_or_taken_back_and_says_what_it_was() {
    let (mut seen, mut asked) = (vec![], false);
    for at in 0.. {
        let two = worked();
        let version = two.keep_from(&two.mine(), &ALL).unwrap().number;
        let before = bytes(&two.place.root);
        let ended = ends_at(&two, at, version);
        let settle = || two.place.versions.settle(ONE, &two.place.root, &mut go());
        let half =
            two.text("а.md").as_deref() == Some("от копието") && two.text("негов.md").is_some();
        if half && !asked && two.place.versions.waits(ONE) == Some(desk_versions::Waits::Half) {
            // He has written in one of them since: he is asked, and is told that it was a taking.
            two.place.write("а.md", "писано след това");
            let Err(Refused::Unfinished { what }) = settle() else {
                panic!("{at}: it was settled")
            };
            assert_eq!((what.version, what.taking.as_deref()), (version, Some(NAME)));
            two.place.write("а.md", "от копието");
            asked = true;
        }
        let done = settle().unwrap();
        let is = bytes(&two.place.root);
        if let Some(Ended { how, version: of, taking, .. }) = &done {
            assert_eq!((*of, taking.as_deref()), (version, Some(NAME)));
            assert_eq!(is == before, *how == Settled::TakenBack, "{at}");
            seen.push(*how);
        }
        assert!(
            is == before || two.text("място/в.md").is_some() && two.text("стар/х.md").is_none()
        );
        assert_eq!(two.place.versions.waits(ONE), None, "{at}");
        if !ended {
            break;
        }
        assert!(at < 200);
    }
    assert!(
        asked && seen.contains(&Settled::TakenBack) && seen.contains(&Settled::Finished),
        "{seen:?}"
    );
}
