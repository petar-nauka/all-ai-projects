//! The file of the secrets, with made-up values in folders of the test.
use desk_secrets::{
    Change, For, Hidden, LONGEST_NAME, LONGEST_NOTE, LONGEST_VALUE, Project, SecretError, Store,
};
use std::fs;
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::thread;
use std::time::Duration;
use tempfile::{TempDir, tempdir};

const VALUE: &str = "example-shop-key-not-real";

fn hidden(text: &str) -> Hidden {
    Hidden::new(text.into())
}

fn project(number: i64, folder: &str) -> Project {
    Project { number, folder: folder.into() }
}

fn begun() -> (TempDir, Store) {
    let folder = tempdir().unwrap();
    let store = Store::at(folder.path());
    (folder, store)
}

fn file(folder: &TempDir) -> std::path::PathBuf {
    folder.path().join("secrets.desk")
}

fn names(folder: &Path) -> Vec<String> {
    let all = fs::read_dir(folder).unwrap();
    let mut names: Vec<_> = all.map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

#[test]
fn a_look_makes_nothing() {
    let folder = tempdir().unwrap();
    let place = folder.path().join("not there");
    let store = Store::at(&place);
    assert!(store.list().unwrap().is_empty());
    assert!(matches!(store.value(1), Err(SecretError::NoSecret)));
    assert!(!place.exists());
    store.add("Магазин", &hidden(VALUE), vec![], false).unwrap();
    assert_eq!(names(&place), ["secrets.desk", "secrets.lock"]);
}

#[test]
fn kept_listed_and_given() {
    let (folder, store) = begun();
    let shop = project(3, r"C:\Проекти\Магазин");
    let one = store.add("  Ключ за магазина ", &hidden(VALUE), vec![shop.clone()], true).unwrap();
    let two = store.add("Сайт", &hidden("example-two-not-real"), vec![], false).unwrap();

    // Another program, later.
    let store = Store::at(folder.path());
    let list = store.list().unwrap();
    assert_eq!(list.iter().map(|e| e.number).collect::<Vec<_>>(), [one, two]);
    assert_eq!(list[0].name, "Ключ за магазина");
    assert!(list[0].ask && !list[1].ask);
    assert!(list[0].changed > 1_700_000_000_000 && list[0].changed == list[0].value_since);
    assert_eq!(store.value(one).unwrap().expose(), VALUE);
    assert_eq!(store.value(two).unwrap().expose(), "example-two-not-real");

    assert!(list[0].is_for(&shop));
    assert!(!list[0].is_for(&project(3, r"C:\Друго")), "the same number in another database");
    assert!(!list[0].is_for(&project(4, r"C:\Проекти\Магазин")));
    assert!(!list[1].is_for(&shop));
}

#[test]
fn one_for_all_projects_is_for_those_that_come_later_too() {
    let (_folder, store) = begun();
    let shop = project(3, r"C:\Проекти\Магазин");
    let one = store.add("Общ", &hidden(VALUE), For::All, false).unwrap();
    let entry = || store.list().unwrap().remove(0);
    assert!(entry().is_for(&shop) && entry().is_for(&project(99, r"D:\Утре")));
    store.change(one, Change { name: Some("Друг".into()), ..Change::default() }).unwrap();
    assert_eq!(entry().projects, For::All);

    let whom = |whom| Change { projects: Some(whom), ..Change::default() };
    store.change(one, whom(For::Chosen(vec![shop.clone()]))).unwrap();
    assert!(entry().is_for(&shop) && !entry().is_for(&project(99, r"D:\Утре")));
    store.change(one, whom(For::All)).unwrap();
    assert_eq!(entry().projects, For::All);
}

/// The entry that means all in the file, given as a project by a list that is wrong.
#[test]
fn no_list_of_projects_can_mean_all() {
    let (_folder, store) = begun();
    let (mark, shop) = (project(0, "всички проекти *"), project(3, r"C:\Проекти\Магазин"));
    let one = store.add("One", &hidden(VALUE), vec![mark.clone()], false).unwrap();
    let entry = || store.list().unwrap().remove(0);
    assert_eq!(entry().projects, For::Chosen(vec![]));
    assert!(!entry().is_for(&shop) && !entry().is_for(&mark));
    let both = Change { projects: Some(vec![mark, shop.clone()].into()), ..Change::default() };
    store.change(one, both).unwrap();
    assert_eq!(entry().projects, For::Chosen(vec![shop]));
}

#[test]
fn a_value_comes_back_exactly() {
    let (_folder, store) = begun();
    let long = "я".repeat(LONGEST_VALUE / 2);
    let all =
        ["x", " with a space at each end ", "\ttwo\nlines\r\nand more\n", "🔑\u{feff}", &long];
    for (n, value) in all.iter().enumerate() {
        let number = store.add(&format!("Secret {n}"), &hidden(value), vec![], false).unwrap();
        assert!(store.value(number).unwrap().expose() == *value, "number {n}");
    }
}

#[test]
fn only_what_is_named_changes() {
    let (_folder, store) = begun();
    let one = store.add("One", &hidden(VALUE), vec![project(1, "a")], false).unwrap();
    let before = store.list().unwrap().remove(0);
    thread::sleep(Duration::from_millis(5));

    let name = Change { name: Some("Another".into()), ..Change::default() };
    let after = store.change(one, name).unwrap();
    assert_eq!(
        (after.name.as_str(), &after.projects, after.ask),
        ("Another", &before.projects, false)
    );
    assert!(after.changed > before.changed && after.value_since == before.value_since);
    assert_eq!(store.value(one).unwrap().expose(), VALUE);

    let rest = Change {
        value: Some(hidden("example-newer-not-real")),
        projects: Some(For::Chosen(vec![])),
        ask: Some(true),
        ..Change::default()
    };
    let after = store.change(one, rest).unwrap();
    assert_eq!((after.name.as_str(), after.ask), ("Another", true));
    assert_eq!(after.projects, For::Chosen(vec![]));
    assert_eq!(after.changed, after.value_since);
    assert_eq!(store.list().unwrap(), [after]);
    assert_eq!(store.value(one).unwrap().expose(), "example-newer-not-real");
}

#[test]
fn a_removed_one_is_gone_and_its_number_too() {
    let (folder, store) = begun();
    let one = store.add("One", &hidden(VALUE), vec![], false).unwrap();
    let full = fs::metadata(file(&folder)).unwrap().len();
    store.remove(one).unwrap();
    assert!(store.list().unwrap().is_empty());
    assert!(matches!(store.value(one), Err(SecretError::NoSecret)));
    assert!(matches!(store.remove(one), Err(SecretError::NoSecret)));
    assert!(matches!(store.change(one, Change::default()), Err(SecretError::NoSecret)));
    assert!(
        fs::metadata(file(&folder)).unwrap().len() < full / 2,
        "the value is in the file still"
    );
    assert_eq!(names(folder.path()), ["secrets.desk", "secrets.lock"]);
    assert!(store.add("One", &hidden(VALUE), vec![], false).unwrap() > one);
}

#[test]
fn what_cannot_be_kept_is_refused_and_changes_nothing() {
    let (folder, store) = begun();
    let one = store.add("Магазин", &hidden(VALUE), vec![], false).unwrap();
    store.add("Сайт", &hidden(VALUE), vec![], false).unwrap();
    let before = fs::read(file(&folder)).unwrap();
    let add = |name: &str, value: &str| store.add(name, &hidden(value), vec![], false).unwrap_err();
    let rename = |name: &str| {
        store.change(one, Change { name: Some(name.into()), ..Change::default() }).unwrap_err()
    };
    let revalue = |value: &str| {
        store.change(one, Change { value: Some(hidden(value)), ..Change::default() }).unwrap_err()
    };
    let long = "я".repeat(LONGEST_NAME + 1);

    assert!(matches!(add("", VALUE), SecretError::NoName));
    assert!(matches!(add(" \t ", VALUE), SecretError::NoName));
    assert!(matches!(add("two\nlines", VALUE), SecretError::NoName));
    assert!(matches!(add(&long, VALUE), SecretError::LongName));
    assert!(matches!(add("МАГАЗИН", VALUE), SecretError::NameTaken));
    assert!(matches!(add("New", ""), SecretError::NoValue));
    assert!(matches!(add("New", "a\0b"), SecretError::BadValue));
    assert!(matches!(add("New", &"x".repeat(LONGEST_VALUE + 1)), SecretError::LongValue));
    assert!(matches!(rename("  "), SecretError::NoName));
    assert!(matches!(rename("сайт"), SecretError::NameTaken));
    assert!(matches!(revalue(""), SecretError::NoValue));
    assert_eq!(fs::read(file(&folder)).unwrap(), before);

    // Its own name in other letters is no other secret.
    let own = Change { name: Some("магазин".into()), ..Change::default() };
    assert_eq!(store.change(one, own).unwrap().name, "магазин");
}

/// Each of them refuses, and the file stays as it was, to the byte.
fn nothing_goes_over(folder: &TempDir, store: &Store, what: &str) {
    let before = fs::read(file(folder)).unwrap();
    assert!(store.list().is_err(), "{what}: list");
    assert!(store.value(1).is_err(), "{what}: value");
    assert!(store.add("New", &hidden(VALUE), vec![], false).is_err(), "{what}: add");
    assert!(store.change(1, Change::default()).is_err(), "{what}: change");
    assert!(store.remove(1).is_err(), "{what}: remove");
    assert_eq!(fs::read(file(folder)).unwrap(), before, "{what}");
}

#[test]
fn a_damaged_file_is_never_written_over() {
    let (folder, store) = begun();
    store.add("One", &hidden(VALUE), vec![], false).unwrap();
    let good = fs::read(file(&folder)).unwrap();
    for long in [0, 1, 10, 21, 22, 23, 60, good.len() / 2, good.len() - 1] {
        fs::write(file(&folder), &good[..long]).unwrap();
        nothing_goes_over(&folder, &store, &format!("cut at {long}"));
        let said = store.list();
        assert!(matches!(said, Err(SecretError::Damaged)), "cut at {long}: {said:?}");
    }
    let mut other = good.clone();
    let middle = other.len() / 2;
    other[middle] ^= 0x40;
    for (what, bytes) in
        [("changed", other), ("zeros", vec![0; good.len()]), ("text", b"{}\n".into())]
    {
        fs::write(file(&folder), bytes).unwrap();
        nothing_goes_over(&folder, &store, what);
    }
    fs::write(file(&folder), &good).unwrap();
    assert_eq!(store.value(1).unwrap().expose(), VALUE);
}

/// As if another user of Windows had made it: the name of the key is one that is not here.
fn of_another_user(folder: &TempDir) -> Vec<u8> {
    let mut bytes = fs::read(file(folder)).unwrap();
    let sealed = bytes.iter().position(|b| *b == b'\n').unwrap() + 1;
    bytes[sealed + 24..sealed + 40].copy_from_slice(&[0x5a; 16]);
    fs::write(file(folder), &bytes).unwrap();
    bytes
}

#[test]
fn a_file_of_another_user_is_told_apart_and_can_be_put_aside() {
    let (folder, store) = begun();
    store.add("One", &hidden(VALUE), vec![], false).unwrap();
    assert!(matches!(store.put_aside(), Err(SecretError::Opens)));

    let first = of_another_user(&folder);
    nothing_goes_over(&folder, &store, "another user");
    assert!(matches!(store.list(), Err(SecretError::NotOpened)));
    assert_eq!(store.put_aside().unwrap(), "secrets.not-opened-1.desk");
    assert!(store.list().unwrap().is_empty());
    assert!(matches!(store.put_aside(), Err(SecretError::Opens)));

    store.add("Two", &hidden(VALUE), vec![], false).unwrap();
    let second = of_another_user(&folder);
    assert_eq!(store.put_aside().unwrap(), "secrets.not-opened-2.desk");
    assert_eq!(fs::read(folder.path().join("secrets.not-opened-1.desk")).unwrap(), first);
    assert_eq!(fs::read(folder.path().join("secrets.not-opened-2.desk")).unwrap(), second);
}

#[test]
fn a_file_that_windows_does_not_give_is_no_empty_list() {
    let (folder, store) = begun();
    store.add("One", &hidden(VALUE), vec![], false).unwrap();
    let before = fs::read(file(&folder)).unwrap();
    let held = fs::OpenOptions::new().read(true).share_mode(0).open(file(&folder)).unwrap();
    assert!(matches!(store.list(), Err(SecretError::Busy)));
    assert!(matches!(store.add("Two", &hidden(VALUE), vec![], false), Err(SecretError::Busy)));
    assert!(matches!(store.put_aside(), Err(SecretError::Busy)));
    drop(held);
    assert_eq!(fs::read(file(&folder)).unwrap(), before);

    // A reader that lets others read, but not replace.
    let held = fs::OpenOptions::new().read(true).share_mode(1).open(file(&folder)).unwrap();
    assert!(store.add("Two", &hidden(VALUE), vec![], false).is_err());
    drop(held);
    assert_eq!(fs::read(file(&folder)).unwrap(), before);
    assert_eq!(names(folder.path()), ["secrets.desk", "secrets.lock"], "the next file stayed");

    // A folder with the name of the file.
    let (folder, store) = begun();
    fs::create_dir(file(&folder)).unwrap();
    assert!(matches!(store.list(), Err(SecretError::Disk(_))));
    assert!(matches!(store.add("One", &hidden(VALUE), vec![], false), Err(SecretError::Disk(_))));
}

#[test]
fn a_write_that_was_cut_harms_nothing() {
    let (folder, store) = begun();
    let one = store.add("One", &hidden(VALUE), vec![], false).unwrap();
    fs::write(folder.path().join("secrets.desk.new"), b"project-desk-secrets 1\nhalf").unwrap();
    assert_eq!(store.value(one).unwrap().expose(), VALUE);
    store.add("Two", &hidden(VALUE), vec![], false).unwrap();
    assert_eq!(store.list().unwrap().len(), 2);
    assert_eq!(names(folder.path()), ["secrets.desk", "secrets.lock"]);
}

#[test]
fn many_write_at_once_and_none_is_lost() {
    let (folder, store) = begun();
    let writers: Vec<_> = (0..8)
        .map(|writer| {
            let store = Store::at(folder.path());
            thread::spawn(move || {
                for n in 0..5 {
                    store.add(&format!("{writer}-{n}"), &hidden(VALUE), vec![], false).unwrap();
                    // A list that is read while others write is never an empty one.
                    assert!(store.list().unwrap().len() > n);
                }
            })
        })
        .collect();
    writers.into_iter().for_each(|w| w.join().unwrap());
    let list = store.list().unwrap();
    assert_eq!(list.len(), 40);
    let numbers: std::collections::BTreeSet<_> = list.iter().map(|e| e.number).collect();
    assert_eq!(numbers.len(), 40);
}

#[test]
fn a_note_is_kept_beside_the_value_and_told() {
    let (folder, store) = begun();
    let note = "заглавка X-N8N-API-KEY";
    let one = store
        .add_told("n8n", (" https://n8n.example.com ", note), &hidden(VALUE), For::All, false)
        .unwrap();
    let two = store.add("Без", &hidden(VALUE), vec![], false).unwrap();
    let store = Store::at(folder.path());
    let notes = || store.list().unwrap().into_iter().map(|e| e.note).collect::<Vec<_>>();
    assert_eq!(notes(), [note, ""]);
    assert_eq!(store.list().unwrap()[0].address, "https://n8n.example.com");

    let renamed = Change { name: Some("Друго".into()), ..Change::default() };
    assert_eq!(store.change(one, renamed).unwrap().note, note, "it stays when it is not named");
    let other = Change { note: Some("друга".into()), ..Change::default() };
    assert_eq!(store.change(two, other).unwrap().note, "друга");
    let none = Change { note: Some(String::new()), ..Change::default() };
    store.change(one, none).unwrap();
    assert_eq!(notes(), ["", "друга"]);
    let moved = Change { address: Some("https://new.example.com".into()), ..Change::default() };
    assert_eq!(store.change(one, moved).unwrap().address, "https://new.example.com");
    assert_eq!(store.value(one).unwrap().expose(), VALUE);
}

#[test]
fn a_note_that_cannot_be_told_changes_nothing() {
    let (folder, store) = begun();
    let one = store.add("Магазин", &hidden(VALUE), vec![], false).unwrap();
    let before = fs::read(file(&folder)).unwrap();
    let note = |note: &str| {
        store.change(one, Change { note: Some(note.into()), ..Change::default() }).unwrap_err()
    };
    assert!(matches!(note("two\nlines"), SecretError::BadNote));
    assert!(matches!(note(&"я".repeat(LONGEST_NOTE + 1)), SecretError::LongNote));
    let address = Change { address: Some(format!("https://x/?key={VALUE}")), ..Change::default() };
    assert!(matches!(store.change(one, address).unwrap_err(), SecretError::ValueInNote));
    // He has pasted the key into the wrong field.
    assert!(matches!(note(&format!("ключ {VALUE}")), SecretError::ValueInNote));
    let new = store.add_told("Нов", (VALUE, ""), &hidden(VALUE), vec![], false).unwrap_err();
    assert!(matches!(new, SecretError::ValueInNote));
    let named = store.add(VALUE, &hidden(VALUE), vec![], false).unwrap_err();
    assert!(matches!(named, SecretError::ValueInNote));
    let named = Change { name: Some(format!("К {VALUE}")), ..Change::default() };
    assert!(matches!(store.change(one, named).unwrap_err(), SecretError::ValueInNote));
    assert_eq!(fs::read(file(&folder)).unwrap(), before);

    // As it stands in an address. What only looks so is left as it is.
    let by_percent = ("https://x/?100%&key=ab%2bcd%2Fef%3D%3D", "");
    let new = store.add_told("Нов", by_percent, &hidden("ab+cd/ef=="), vec![], false).unwrap_err();
    assert!(matches!(new, SecretError::ValueInNote));

    // And a value that stands in the note already.
    let note = Change { note: Some("виж example-new-not-real".into()), ..Change::default() };
    store.change(one, note).unwrap();
    let value = Change { value: Some(hidden("example-new-not-real")), ..Change::default() };
    assert!(matches!(store.change(one, value).unwrap_err(), SecretError::ValueInNote));
    assert_eq!(store.value(one).unwrap().expose(), VALUE);
}
