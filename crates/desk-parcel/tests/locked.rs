//! A project in a file that is locked with a password. Every password here is made up.

mod common;

use common::desk::*;
use common::*;
use desk_parcel::form::{self, Why};
use desk_parcel::{
    Choice, Disk, Password, Refused, Resumed, Room, SMALL, Step, Take, locked_file_name,
};
use std::cell::{Cell, RefCell};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Seek, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const PASSWORD: &str = "Made-up.Pass 12";

fn password(text: &str) -> Password {
    Password::new(text.into())
}

fn with_git() -> Choice {
    Choice { git: true, ..Choice::default() }
}

fn saved(place: &Place, disk: Option<Box<dyn Disk>>, choice: &Choice) -> Result<PathBuf, Refused> {
    saved_with(place, disk, choice, false)
}

fn saved_with(
    place: &Place,
    disk: Option<Box<dyn Disk>>,
    choice: &Choice,
    without_unread: bool,
) -> Result<PathBuf, Refused> {
    let (rows, password) = (place.rows(), password(PASSWORD));
    let what = desk_parcel::Save {
        password: Some(&password),
        without_unread,
        ..place.what(&rows, Some(choice))
    };
    let parcels = match disk {
        Some(disk) => place.parcels().on(disk),
        None => place.parcels(),
    };
    let to = place.stick().join(locked_file_name("2026-12-29 23-58"));
    Ok(parcels.save(&what, &to, &mut go)?.path)
}

fn locked(place: &Place) -> PathBuf {
    saved(place, None, &with_git()).unwrap()
}

/// What is in the file, by the reader of 7-Zip. Nothing when it does not take the password.
fn by_seven_zip(file: &Path, password: &str) -> Option<Vec<u8>> {
    let done = Command::new(r"C:\Program Files\7-Zip\7z.exe")
        .args(["x", "-so", "-bso0", "-bsp0", "-bse0"])
        .arg(format!("-p{password}"))
        .arg(file)
        .arg("project.zip")
        .stdin(Stdio::null())
        .output()
        .expect("7-Zip is installed");
    done.status.success().then_some(done.stdout)
}

/// The same by the program that is a part of Windows. It is started in the folder of the file, and
/// the name is in Latin letters: with another one it does not find the file.
fn by_windows(file: &Path, password: &str) -> Option<Vec<u8>> {
    let done = Command::new(r"C:\Windows\System32\tar.exe")
        .current_dir(file.parent().unwrap())
        .arg("-xOf")
        .arg(file.file_name().unwrap())
        .args(["--passphrase", password, "project.zip"])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success() || said.contains("Incorrect passphrase"), "{said}");
    done.status.success().then_some(done.stdout)
}

fn holds(bytes: &[u8], what: &[u8]) -> bool {
    bytes.windows(what.len()).any(|w| w == what)
}

#[test]
fn it_comes_in_with_its_password_as_one_that_is_not_locked() {
    let first = Desk::first();
    let (file, open) = (locked(&first.place), first.save());
    let come = |desk: &mut Desk, file: &Path, password: Option<&Password>| {
        let parcels = desk.place.parcels();
        let parcel = match password {
            Some(password) => parcels.check_with(file, password, &mut go),
            None => parcels.check(file, &mut go),
        };
        let parcel = parcel.unwrap();
        let all = parcels.compare(&parcel, &desk.here(), &mut go).unwrap();
        let mut table = desk.table.clone();
        let brought = parcels.bring(&parcel, &desk.here(), &all, &[], &mut table, &mut go);
        desk.table = table;
        let brought = brought.unwrap();
        (brought.project, brought.files, brought.sessions, brought.stayed)
    };
    let (mut one, mut other) = (Desk::second(), Desk::second());
    let same = come(&mut one, &file, Some(&password(PASSWORD)));
    assert_eq!(same, come(&mut other, &open, None));
    let folder = |desk: &Desk| {
        let mut all = snapshot(&desk.folder());
        // Its remote has no name here, and the rest is the same.
        all.retain(|name, _| !name.starts_with(".git/logs"));
        all
    };
    assert!(folder(&one) == folder(&other));
    assert_eq!(one.rows(), other.rows());
    one.place.git(&["fsck", "--strict"]);
    // A password for a file that has none changes nothing.
    come(&mut Desk::second(), &open, Some(&password("друга")));
}

#[test]
fn without_the_password_it_says_only_what_it_is() {
    let place = Place::full().with_git();
    let file = locked(&place);
    let names: Vec<_> = parts_of(&file).into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["README.txt", "project.zip"]);
    let bytes = fs::read(&file).unwrap();
    for word in [
        "Водород",
        "План",
        "план.md",
        "бележк",
        "Преглед",
        "Превод",
        "Климат",
        "Служебен",
        "ПЪРВИ",
        "parcel.json",
        "sums.json",
        "files/",
        ".git",
        "main",
        "главен",
        "0000-11",
        PASSWORD,
        EMAIL,
        LOGIN,
        SECRET,
        OTHER,
    ] {
        assert!(!holds(&bytes, word.as_bytes()), "{word}");
    }
    let refused = place.parcels().check(&file, &mut go);
    assert!(matches!(refused, Err(Refused::Locked)), "{refused:?}");
    let name = locked_file_name("2026-12-29 23-58");
    assert_eq!(name, concat!(desk_words::name!(), " 2026-12-29 23-58.zip"));
}

/// The first part, and how long every part is.
fn parts_of(file: &Path) -> Vec<(String, u64)> {
    let reader = desk_parcel::zip::Reader::open(File::open(file).unwrap()).unwrap();
    reader.parts.iter().map(|p| (p.name.clone(), p.len)).collect()
}

#[test]
fn two_programs_that_are_not_ours_open_it_and_what_is_in_it_is_the_usual_file() {
    let place = Place::full().with_git();
    let file = locked(&place);
    for opens in [by_seven_zip, by_windows] {
        let inner = opens(&file, PASSWORD).expect("it opens");
        let out = place.stick().join("изваден.zip");
        fs::write(&out, inner).unwrap();
        let parcel = place.parcels().check(&out, &mut go).unwrap();
        assert_eq!((parcel.files(), parcel.about.project.name.as_str()), (5, "Водород"));
        assert_eq!(parts(&out)["files/план.md"], "# План\n".as_bytes());
        assert!(opens(&file, "Made-up.Pass 13").is_none());
    }
}

#[test]
fn a_wrong_password_is_told_from_a_file_that_is_damaged() {
    let place = Place::full();
    let file = locked(&place);
    let check = |text: &str| place.parcels().check_with(&file, &password(text), &mut go);
    for wrong in ["", "Made-up.Pass 13", "made-up.Pass 12", "Made-up.Pass 12 ", "Маде-уп.Пасс 12"]
    {
        let refused = check(wrong);
        assert!(matches!(refused, Err(Refused::WrongPassword)), "{wrong}: {refused:?}");
    }
    assert!(check(PASSWORD).is_ok());
    let good = fs::read(&file).unwrap();
    let step = good.len() / 97;
    for at in (0..good.len()).step_by(step).chain(good.len() - 200..good.len()) {
        let mut bad = good.clone();
        bad[at] ^= 0x10;
        fs::write(&file, &bad).unwrap();
        let refused = check(PASSWORD).unwrap_err();
        assert!(!matches!(refused, Refused::WrongPassword | Refused::Disk(_)), "{at}: {refused:?}");
    }
    for len in [good.len() - 1, good.len() / 2, 300] {
        fs::write(&file, &good[..len]).unwrap();
        assert!(matches!(check(PASSWORD), Err(Refused::Cut)), "{len}");
    }
}

#[test]
fn a_file_that_changed_after_the_check_is_not_taken() {
    let first = Desk::first();
    let file = locked(&first.place);
    let desk = Desk::second();
    let parcels = desk.place.parcels();
    let parcel = parcels.check_with(&file, &password(PASSWORD), &mut go).unwrap();
    let all = parcels.compare(&parcel, &desk.here(), &mut go).unwrap();
    let (good, before) = (fs::read(&file).unwrap(), desk.all());
    let other = {
        first.put("план.md", "друг");
        fs::read(locked(&first.place)).unwrap()
    };
    let one = |at: usize| {
        let mut bad = good.clone();
        bad[at] ^= 1;
        bad
    };
    let bads = (0..good.len()).step_by(good.len() / 60).map(one).chain([other]);
    for (n, bad) in bads.enumerate() {
        fs::write(&file, bad).unwrap();
        let mut table = desk.table.clone();
        let done = parcels.bring(&parcel, &desk.here(), &all, &[], &mut table, &mut go);
        assert!(
            done.is_err_and(|e| !matches!(e, Refused::WrongPassword | Refused::Disk(_))),
            "{n}"
        );
        assert!(desk.all() == before && table == desk.table);
        desk.clean();
    }
}

#[test]
fn a_password_that_would_not_hold_is_refused_before_anything_is_written() {
    let place = Place::full();
    let rows = place.rows();
    let save = |text: &str| {
        let password = password(text);
        let what = desk_parcel::Save { password: Some(&password), ..place.what(&rows, None) };
        place.parcels().save(&what, &place.stick().join("a.zip"), &mut go)
    };
    for short in ["", "a", "Made-up.Pas"] {
        assert!(matches!(save(short), Err(Refused::ShortPassword)), "{short}");
    }
    for other in ["измислена дума", "Made-up.Pass\t12", " Made-up.Pass 12", "Made-up.Pass 12 "]
    {
        assert!(matches!(save(other), Err(Refused::PasswordSigns)), "{other}");
    }
    let long = |len| "Made-up.Pass".chars().cycle().take(len).collect::<String>();
    assert!(matches!(save(&long(100)), Err(Refused::LongPassword)));
    assert_eq!(fs::read_dir(place.stick()).unwrap().count(), 0);
    assert!(save("Made-up.Pass").is_ok());
    // 7-Zip says "Wrong password" to a longer one, although it is the right one.
    let longest = save(&long(99)).unwrap().path;
    assert!(by_seven_zip(&longest, &long(99)).is_some());
    assert!(by_windows(&longest, &long(99)).is_some());
}

#[test]
fn a_made_up_password_is_long_plain_and_never_the_same() {
    let all: Vec<_> = (0..200).map(|_| Password::made_up().unwrap()).collect();
    let mut signs = std::collections::BTreeSet::new();
    for one in &all {
        one.good().unwrap();
        let groups: Vec<_> = one.expose().split('-').collect();
        assert_eq!(groups.iter().map(|g| g.len()).collect::<Vec<_>>(), [4; 4]);
        signs.extend(groups.concat().chars());
    }
    assert_eq!(signs.iter().collect::<String>(), "23456789abcdefghjkmnpqrstuvwxyz");
    let different: std::collections::BTreeSet<_> = all.iter().map(|p| p.expose()).collect();
    assert_eq!(different.len(), 200);
    let place = Place::full();
    let rows = place.rows();
    let what = desk_parcel::Save { password: Some(&all[0]), ..place.what(&rows, None) };
    let file = place.parcels().save(&what, &place.stick().join("а.zip"), &mut go).unwrap().path;
    assert!(by_seven_zip(&file, all[0].expose()).is_some());
}

#[test]
fn two_files_with_one_password_have_nothing_in_common() {
    let place = Place::full();
    let bytes = [locked(&place), locked(&place)].map(|file| fs::read(file).unwrap());
    // The bytes of the locked part itself, after the open one.
    let [a, b] = bytes.map(|b| b[1500..b.len() - 400].to_vec());
    let same = a.windows(8).filter(|w| holds(&b, w)).count();
    assert_eq!(same, 0);
}

/// Every file below, with its path.
fn all_files(root: &Path) -> Vec<(String, Vec<u8>)> {
    snapshot(root).into_iter().collect()
}

#[test]
fn the_password_is_nowhere_after_a_sudden_end_and_the_next_start_needs_none() {
    let first = Desk::first();
    let mut second = Desk::second();
    second.take(&first.save(), |_| {}).unwrap();
    first.put("план.md", "оттам");
    first.put("нов.md", "оттам");
    let file = locked(&first.place);
    let password = password(PASSWORD);
    let plan = second.folder().join("план.md");
    let parcels = second.place.parcels().on(Box::new(EndsAt(plan)));
    let parcel = parcels.check_with(&file, &password, &mut go).unwrap();
    assert_eq!(format!("{password:?} {password:#?}"), "Password(…) Password(…)");
    let said = format!("{parcel:?} {parcel:#?}");
    assert!(!said.contains(PASSWORD) && said.contains("Key(…)"), "{said}");
    let mut all = parcels.compare(&parcel, &second.here(), &mut go).unwrap();
    all.iter_mut().for_each(|d| d.take = Some(Take::There));
    let mut table = second.table.clone();
    let ended = catch_unwind(AssertUnwindSafe(|| {
        parcels.bring(&parcel, &second.here(), &all, &[], &mut table, &mut go).unwrap();
    }));
    assert!(ended.is_err());
    second.table = table;

    let nowhere = |desk: &Desk| {
        let wide: Vec<u8> = PASSWORD.encode_utf16().flat_map(u16::to_le_bytes).collect();
        for (name, bytes) in all_files(desk.place.all.path()) {
            assert!(!holds(&bytes, PASSWORD.as_bytes()) && !holds(&bytes, &wide), "{name}");
        }
    };
    nowhere(&second);
    drop((parcel, password));
    let resumed = second.place.parcels().resume(&mut second.table).unwrap();
    assert!(matches!(resumed, Resumed::Finished(brought) if brought.stayed.is_empty()));
    assert_eq!(second.text("план.md").unwrap(), "оттам");
    second.clean();
    nowhere(&second);
    // What was replaced is on this disk beside the project itself: it opens without a password.
    assert_eq!(second.replaced()["files/план.md"], "# План\n".as_bytes());
}

/// The program ends when this file is to get its name.
struct EndsAt(PathBuf);

fn plenty() -> Room {
    Room { free: u64::MAX, most: None, volume: "Z:".into() }
}

impl Disk for EndsAt {
    fn room(&self, _: &Path) -> io::Result<Room> {
        Ok(plenty())
    }
    fn moves(&self, to: &Path) -> io::Result<()> {
        assert_ne!(to, self.0);
        Ok(())
    }
}

/// A disk that looks at each writing, may do something then, and may stop taking.
struct Watched<F: Fn(u64) -> bool>(Cell<u64>, F);

impl<F: Fn(u64) -> bool> Disk for Watched<F> {
    fn room(&self, _: &Path) -> io::Result<Room> {
        Ok(plenty())
    }
    fn takes(&self, bytes: u64) -> io::Result<()> {
        self.0.set(self.0.get() + bytes);
        (self.1)(self.0.get()).then_some(()).ok_or(io::ErrorKind::StorageFull.into())
    }
}

#[test]
fn nothing_of_it_is_ever_open_on_the_stick() {
    let place = Place::full();
    let (stick, seen) = (place.stick(), RefCell::new(0));
    let look = {
        let stick = stick.clone();
        move |_| {
            for (name, bytes) in all_files(&stick) {
                assert!(!holds(&bytes, b"files/") && !holds(&bytes, b"parcel.json"), "{name}");
                *seen.borrow_mut() += 1;
            }
            true
        }
    };
    let file = saved(&place, Some(Box::new(Watched(Cell::new(0), look))), &Choice::default());
    let whole = fs::metadata(file.unwrap()).unwrap().len();
    fs::remove_dir_all(&stick).unwrap();
    for after in [0, 100, whole / 2, whole - 300, whole - 1] {
        let disk = Watched(Cell::new(0), move |written| written <= after);
        let refused = saved(&place, Some(Box::new(disk)), &Choice::default());
        assert!(matches!(refused, Err(Refused::Broke)), "{after}: {refused:?}");
        assert_eq!(fs::read_dir(place.stick()).unwrap().count(), 0, "{after}");
    }
}

/// Bytes that do not become fewer by packing.
fn noise(len: usize) -> Vec<u8> {
    let mut seed = 1_u32;
    let next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 24) as u8
    };
    std::iter::repeat_with(next).take(len).collect()
}

/// A file that is too large to be read into memory at once.
fn large(place: &Place) -> PathBuf {
    let path = place.folder().join("голям.bin");
    write(&path, noise(SMALL as usize + 100_000));
    path
}

#[test]
fn a_large_file_goes_in_and_comes_out_the_same() {
    let place = Place::full();
    let bytes = fs::read(large(&place)).unwrap();
    // Packed already, and not.
    write(&place.folder().join("голям.mp4"), &bytes);
    let file = saved(&place, None, &Choice::default()).unwrap();
    let out = place.stick().join("изваден.zip");
    fs::write(&out, by_seven_zip(&file, PASSWORD).unwrap()).unwrap();
    let all = parts(&out);
    assert!(all["files/голям.bin"] == bytes && all["files/голям.mp4"] == bytes);
}

/// It is read twice: once for its sum and its length, and once to be written.
#[test]
fn a_large_file_that_changes_between_its_two_readings_is_named() {
    let place = Place::full();
    let path = large(&place);
    let changes = |path: PathBuf| {
        let n = Cell::new(0_u8);
        Watched(Cell::new(0), move |written| {
            // Its first part is on the disk already, so it cannot be begun anew.
            if written > SMALL / 2 {
                let mut file = OpenOptions::new().write(true).open(&path).unwrap();
                n.set(n.get().wrapping_add(1));
                file.seek(io::SeekFrom::End(-1)).unwrap();
                file.write_all(&[n.get()]).unwrap();
            }
            true
        })
    };
    let refused = saved(&place, Some(Box::new(changes(path.clone()))), &Choice::default());
    assert!(
        matches!(&refused, Err(Refused::NotRead(files)) if files == &["голям.bin"]),
        "{refused:?}"
    );
    assert_eq!(fs::read_dir(place.stick()).unwrap().count(), 0);

    let disk = Some(Box::new(changes(path)) as Box<dyn Disk>);
    let file = saved_with(&place, disk, &Choice::default(), true).unwrap();
    let parcel = place.parcels().check_with(&file, &password(PASSWORD), &mut go).unwrap();
    let left = &parcel.about.left_out;
    assert!(left.contains(&form::LeftOut { path: "голям.bin".into(), why: Why::Unread }));
    let names: Vec<_> = parcel.sums.parts.iter().map(|p| p.name.as_str()).collect();
    assert!(names.contains(&"files/план.md") && !names.contains(&"files/голям.bin"));
}

#[test]
fn a_history_that_changes_while_it_goes_out_is_begun_anew() {
    let place = Place::full().with_git();
    write(&place.folder().join("голям.bin"), noise(200_000));
    place.commit("голям.bin");
    let branch = place.folder().join(".git/refs/heads/нов");
    let (rows, password) = (place.rows(), password(PASSWORD));
    let choice = with_git();
    let what = desk_parcel::Save { password: Some(&password), ..place.what(&rows, Some(&choice)) };
    let save = |tell: &mut dyn FnMut(Step) -> bool| {
        place.parcels().save(&what, &place.stick().join("а.zip"), tell)
    };
    // The second half of the bytes is in the history.
    let begun = Cell::new(false);
    let saved = save(&mut |step| {
        if step.done > 250_000 && !begun.replace(true) {
            write(&branch, format!("{:040}\n", 1));
        }
        true
    });
    assert!(begun.get());
    let file = saved.unwrap().path;
    let parcel = place.parcels().check_with(&file, &password, &mut go).unwrap();
    assert!(parcel.sums.parts.iter().any(|p| p.name == "git/.git/refs/heads/нов"));

    let writes = Cell::new(0);
    let refused = save(&mut |_| {
        writes.set(writes.get() + 1);
        write(&branch, format!("{:040}\n", writes.get()));
        true
    });
    assert!(matches!(refused, Err(Refused::GitWorks)), "{refused:?}");
    assert_eq!(fs::read_dir(place.stick()).unwrap().count(), 1);
}
