//! What a file from another computer has replaced: the texts of the sessions stand apart, so they
//! can be deleted without the files of the project, and it is said how something is put back.

mod common;

use common::desk::*;
use common::*;
use desk_parcel::{Choice, Difference, Disk, Goes, Refused, Room, Take, remove_replaced_texts};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn from_the_file(d: &mut Difference) {
    if d.ways().contains(&Take::There) {
        d.take = Some(Take::There);
    }
}

/// The first computer, the second with its stick, and a file on it in which a file of the project, the text of two sessions and a
/// draft are others.
fn with_other_things() -> (Desk, Desk, PathBuf) {
    let (first, second) = Desk::two();
    second.put("план.md", "оттам");
    second.place.terminal(5, &second.at("Преглед"), "продължен там\n");
    second.place.talk(5, &second.at("Превод"), "codex-work", "друг отговор");
    second.place.draft(5, "папка/бележки ѝ.txt", "чернова оттам");
    let file = second.save();
    (first, second, file)
}

fn names(parts: &BTreeMap<String, Vec<u8>>) -> BTreeSet<&str> {
    parts.keys().filter_map(|name| name.split_once('/')).map(|(area, _)| area).collect()
}

fn readme(parts: &BTreeMap<String, Vec<u8>>) -> String {
    String::from_utf8(parts["ПРОЧЕТИ.txt"].clone()).unwrap()
}

#[test]
fn the_texts_of_the_sessions_stand_apart_from_the_files() {
    let (mut desk, _second, file) = with_other_things();
    let brought = desk.take(&file, from_the_file).unwrap();
    assert_eq!(brought.stayed, Vec::<String>::new());

    let (files, texts) = (parts(&brought.replaced.unwrap()), parts(&brought.texts.unwrap()));
    assert_eq!(files["files/план.md"], "# План\n".as_bytes());
    assert_eq!(names(&files), ["drafts", "files"].into());
    assert_eq!(names(&texts), ["kept"].into());
    let all: String = texts.values().map(|text| String::from_utf8_lossy(text)).collect();
    assert!(all.contains("Welcome") && all.contains("готово е"), "{all}");
    desk.clean();
}

#[test]
fn only_what_was_replaced_has_a_file() {
    let (mut desk, _second, file) = with_other_things();
    let brought = desk.take(&file, |d| {
        d.take = Some(if is_file(d) { Take::There } else { Take::Here });
    });
    let brought = brought.unwrap();
    assert!(brought.replaced.is_some_and(|path| path.is_file()));
    assert_eq!(brought.texts, None);

    let (mut desk, _second, file) = with_other_things();
    let brought = desk.take(&file, |d| {
        d.take = Some(if d.name == "Преглед" { Take::There } else { Take::Here });
    });
    let brought = brought.unwrap();
    assert_eq!(brought.replaced, None);
    assert!(brought.texts.is_some_and(|path| path.is_file()));
}

#[test]
fn the_texts_can_be_deleted_and_the_files_stay() {
    let (mut desk, _second, file) = with_other_things();
    let data = desk.place.data();
    remove_replaced_texts(&data).unwrap();
    assert!(!data.join("replaced").exists(), "nothing is made for it");

    let brought = desk.take(&file, from_the_file).unwrap();
    let (files, texts) = (brought.replaced.unwrap(), brought.texts.unwrap());
    // What he has put there himself is not ours.
    let his = texts.with_file_name("мое.txt");
    fs::write(&his, "негово").unwrap();
    let kept = fs::read(&files).unwrap();
    remove_replaced_texts(&data).unwrap();
    assert!(!texts.exists() && his.exists());
    assert_eq!(fs::read(&files).unwrap(), kept);
    let left = snapshot(&data.join("replaced"));
    let holds = |text: &str| {
        let all = left.keys().filter(|name| name.ends_with(".zip"));
        let mut all = all.flat_map(|name| parts(&data.join("replaced").join(name)));
        all.any(|(_, part)| String::from_utf8_lossy(&part).contains(text))
    };
    assert!(holds("# План") && !holds("Welcome") && !holds("готово е"));
    remove_replaced_texts(&data).unwrap();
}

#[test]
fn it_says_how_a_file_is_put_back_and_what_can_only_be_read() {
    let (mut desk, _second, file) = with_other_things();
    let brought = desk.take(&file, from_the_file).unwrap();
    let files = readme(&parts(&brought.replaced.unwrap()));
    let texts = readme(&parts(&brought.texts.unwrap()));
    assert!(files.contains("Как да върнеш файл"), "{files}");
    assert!(files.contains("„files“") && files.contains("папката на проекта"), "{files}");
    assert!(files.contains("Чернова се чете тук, но не се връща в програмата."), "{files}");
    assert!(!files.contains("сесия") && !files.contains("сесиите"), "{files}");
    assert!(texts.contains("Чете се тук, но не се връща в програмата."), "{texts}");
    assert!(texts.contains("„Преглед“") && texts.contains("„Превод“"), "{texts}");
}

#[test]
fn what_was_replaced_before_is_found_again() {
    let (mut desk, _second, file) = with_other_things();
    let parcels = desk.place.parcels();
    assert_eq!(parcels.replaced_before(), None);
    let brought = desk.take(&file, from_the_file).unwrap();
    let (files, texts) = (brought.replaced.unwrap(), brought.texts.unwrap());
    assert_eq!(parcels.replaced_before(), Some(files.clone()));
    // The newest one, and nothing that is not ours.
    let newer = files.with_file_name("Водород 2099-01-01 10-00.zip");
    fs::write(&newer, "").unwrap();
    fs::write(files.with_file_name("мое.txt"), "негово").unwrap();
    assert_eq!(parcels.replaced_before(), Some(newer.clone()));
    // The texts alone are found too.
    fs::remove_file(files).unwrap();
    fs::remove_file(newer).unwrap();
    assert_eq!(parcels.replaced_before(), Some(texts));
}

/// The copy of the texts is lost before anything is replaced: then nothing is.
#[test]
fn no_text_is_replaced_that_is_not_kept() {
    let (mut desk, _second, file) = with_other_things();
    let before = (desk.all(), desk.table.clone());
    let mut all = desk.compare(&file);
    all.iter_mut().for_each(from_the_file);
    let parcels = desk.place.parcels().on(Box::new(TakesTheTexts(desk.place.data())));
    let refused = desk.bring(&parcels, &file, &all);
    assert!(matches!(refused, Err(Refused::Lost)), "{refused:?}");
    assert!((desk.all(), desk.table.clone()) == before);
    assert!(!desk.place.data().join("replaced").exists(), "nor a copy of what stayed");
    desk.clean();
}

/// Takes the copy of the texts away, right before it gets its place.
struct TakesTheTexts(PathBuf);

impl Disk for TakesTheTexts {
    fn room(&self, _: &Path) -> io::Result<Room> {
        Ok(Room { free: u64::MAX, most: None, volume: "C:\\".into() })
    }
    fn moves(&self, to: &Path) -> io::Result<()> {
        if to.ends_with("carried/going.json") {
            for entry in fs::read_dir(self.0.join("carried"))?.map(Result::unwrap) {
                let _ = fs::remove_file(entry.path().join("texts"));
            }
        }
        Ok(())
    }
}

/// One rule for the page before the saving and for the saving itself.
#[test]
fn it_is_known_before_the_saving_which_draft_goes_in() {
    let place = Place::full();
    place.draft(1, "под/server.key", SECRET);
    place.draft(1, "auth.json", LOGIN);
    place.draft(1, ".env.example", "КЛЮЧ=");
    let said = place.parcels().drafts_go(1).unwrap();
    let said: BTreeMap<_, _> = said.iter().map(|one| (one.path.as_str(), one.goes)).collect();
    let wanted = [
        (".env.example", Goes::Always),
        ("auth.json", Goes::Never),
        ("secrets.yaml", Goes::WithTick),
        ("папка/бележки ѝ.txt", Goes::Always),
        ("под/server.key", Goes::WithTick),
    ];
    assert_eq!(said, BTreeMap::from(wanted));
    assert_eq!(place.parcels().drafts_go(3).unwrap(), []);

    // What the saving itself does, without a tick and with one.
    let rows = place.rows();
    let without: BTreeSet<_> = drafts_in(&place.save(&rows, None));
    assert_eq!(without, BTreeSet::from([".env.example".into(), "папка/бележки ѝ.txt".into()]));
    let choice = Choice { keys: vec!["под/server.key".into()], ..Choice::default() };
    let with: BTreeSet<_> = drafts_in(&place.save(&rows, Some(&choice)));
    assert_eq!(with.difference(&without).collect::<Vec<_>>(), ["под/server.key"]);
}

fn drafts_in(file: &Path) -> BTreeSet<String> {
    let parts = parts(file).into_iter().filter(|(name, _)| name.starts_with("drafts/"));
    let third = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap().lines().nth(2).unwrap().into();
    parts.map(|(_, bytes)| third(bytes)).collect()
}
