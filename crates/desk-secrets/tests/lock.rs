//! The lock by a password, with made-up values in folders of the test.
use desk_secrets::{Change, Cost, For, Hidden, Project, SecretError, State, Store};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;
use tempfile::{TempDir, tempdir};

const VALUE: &str = "example-shop-key-not-real";
const OTHER: &str = "example-site-key-not-real";
const PASSWORD: &str = "четири къси думи тук";
const NEXT: &str = "пет други къси думи там";
/// So that a test does not wait.
const LITTLE: Cost = Cost { memory: 64, rounds: 1, lanes: 1 };

fn hidden(text: &str) -> Hidden {
    Hidden::new(text.into())
}

fn shop() -> Project {
    Project { number: 1, folder: r"C:\Проекти\Магазин".into() }
}

fn at(folder: &Path) -> Store {
    Store::at(folder).with_cost(LITTLE)
}

fn set(store: &Store) {
    store.set_password(&hidden(PASSWORD), &hidden(PASSWORD)).unwrap();
}

fn unlock(store: &Store) {
    store.unlock(&hidden(PASSWORD)).unwrap();
}

/// Two keys, no lock.
fn begun() -> (TempDir, Store, i64, i64) {
    let folder = tempdir().unwrap();
    let store = at(folder.path());
    let one = store.add("Магазин", &hidden(VALUE), vec![shop()], true).unwrap();
    let two = store.add("Общ", &hidden(OTHER), For::All, false).unwrap();
    (folder, store, one, two)
}

fn bytes(folder: &TempDir) -> Vec<u8> {
    fs::read(folder.path().join("secrets.desk")).unwrap()
}

fn names(folder: &TempDir) -> Vec<String> {
    let all = fs::read_dir(folder.path()).unwrap();
    let mut names: Vec<_> = all.map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

/// Nothing gives a value or changes something, and the names are seen.
fn is_locked(folder: &TempDir, store: &Store, one: i64) {
    let before = bytes(folder);
    assert_eq!(store.state().unwrap(), State::Locked);
    assert!(store.list().unwrap().iter().any(|entry| entry.number == one));
    assert!(matches!(store.value(one), Err(SecretError::Locked)));
    assert!(matches!(store.add("New", &hidden(VALUE), vec![], false), Err(SecretError::Locked)));
    assert!(matches!(store.change(one, Change::default()), Err(SecretError::Locked)));
    assert!(matches!(store.remove(one), Err(SecretError::Locked)));
    assert_eq!(bytes(folder), before);
}

#[test]
fn on_and_off_and_no_key_is_lost() {
    let (folder, store, one, two) = begun();
    let before = store.list().unwrap();
    assert_eq!(store.state().unwrap(), State::Off);
    set(&store);
    assert!(bytes(&folder).starts_with(b"project-desk-secrets 2\n"));
    assert_eq!(store.list().unwrap(), before);
    is_locked(&folder, &store, one);
    // Another program, later.
    let later = at(folder.path());
    is_locked(&folder, &later, one);
    unlock(&later);
    assert_eq!(later.state().unwrap(), State::Open);
    assert_eq!(later.value(one).unwrap().expose(), VALUE);
    assert_eq!(later.value(two).unwrap().expose(), OTHER);
    is_locked(&folder, &store, one);

    later.remove_password(&hidden(PASSWORD)).unwrap();
    assert!(bytes(&folder).starts_with(b"project-desk-secrets 1\n"));
    for store in [&store, &later] {
        assert_eq!(store.state().unwrap(), State::Off);
        assert_eq!(store.list().unwrap(), before);
        assert_eq!(store.value(one).unwrap().expose(), VALUE);
        assert_eq!(store.value(two).unwrap().expose(), OTHER);
    }
    assert_eq!(names(&folder), ["secrets.desk", "secrets.lock"], "no copy stays");
}

#[test]
fn a_store_with_no_keys_can_have_a_lock_too() {
    let folder = tempdir().unwrap();
    let store = at(&folder.path().join("not there"));
    set(&store);
    assert_eq!(store.state().unwrap(), State::Locked);
    unlock(&store);
    let one = store.add("One", &hidden(VALUE), vec![], false).unwrap();
    assert_eq!(store.value(one).unwrap().expose(), VALUE);
}

#[test]
fn a_wrong_password_opens_and_changes_nothing() {
    let (folder, store, one, _) = begun();
    let plain = bytes(&folder);
    let short = store.set_password(&hidden("къса"), &hidden("къса"));
    assert!(matches!(short, Err(SecretError::ShortPassword)));
    let differ = store.set_password(&hidden(PASSWORD), &hidden(NEXT));
    assert!(matches!(differ, Err(SecretError::PasswordsDiffer)));
    assert!(matches!(store.unlock(&hidden(PASSWORD)), Err(SecretError::NoLock)));
    assert!(matches!(store.remove_password(&hidden(PASSWORD)), Err(SecretError::NoLock)));
    assert!(matches!(store.put_locked_aside(), Err(SecretError::NoLock)));
    assert_eq!(bytes(&folder), plain);

    set(&store);
    let locked = bytes(&folder);
    let again = store.set_password(&hidden(NEXT), &hidden(NEXT));
    assert!(matches!(again, Err(SecretError::HasLock)));
    let wrong = [
        store.unlock(&hidden(NEXT)),
        store.unlock(&hidden("")),
        store.change_password(&hidden(NEXT), &hidden(NEXT), &hidden(NEXT)),
        store.remove_password(&hidden(NEXT)),
        store.unlock(&hidden("четири къси думи тук ")),
    ];
    for (n, said) in wrong.into_iter().enumerate() {
        assert!(matches!(said, Err(SecretError::WrongPassword)), "{n}: {said:?}");
    }
    assert_eq!(bytes(&folder), locked);
    is_locked(&folder, &store, one);
    // The sixth waits, also with the right one, for each copy of the store and for each way.
    let clone = store.clone();
    assert!(matches!(clone.unlock(&hidden(PASSWORD)), Err(SecretError::Wait(_))));
    assert!(matches!(store.remove_password(&hidden(PASSWORD)), Err(SecretError::Wait(_))));
    assert_eq!(bytes(&folder), locked);
}

#[test]
fn while_it_is_open_all_works_as_without_it() {
    let (folder, store, one, two) = begun();
    set(&store);
    unlock(&store);
    let three = store.add("Трети", &hidden("example-three-not-real"), vec![shop()], false).unwrap();
    let mut entry = store.list().unwrap().remove(0);
    for change in [
        Change { name: Some("Друго име".into()), ..Change::default() },
        Change { projects: Some(For::All), ..Change::default() },
        Change { ask: Some(false), ..Change::default() },
        Change { note: Some("за магазина".into()), ..Change::default() },
    ] {
        entry = store.change(one, change).unwrap();
        assert_eq!(store.value(one).unwrap().expose(), VALUE);
    }
    assert_eq!((entry.name.as_str(), &entry.projects, entry.ask), ("Друго име", &For::All, false));
    let since = entry.value_since;
    let value = Change { value: Some(hidden(OTHER)), ..Change::default() };
    assert!(store.change(one, value).unwrap().value_since >= since);
    assert_eq!(store.value(one).unwrap().expose(), OTHER);
    assert!(matches!(
        store.add("трети", &hidden(VALUE), vec![], false),
        Err(SecretError::NameTaken)
    ));
    store.remove(two).unwrap();
    assert!(matches!(store.value(two), Err(SecretError::NoSecret)));

    // All of it is there for who comes later with the password.
    let later = at(folder.path());
    is_locked(&folder, &later, three);
    unlock(&later);
    assert_eq!(later.value(one).unwrap().expose(), OTHER);
    assert_eq!(later.value(three).unwrap().expose(), "example-three-not-real");
    assert_eq!(names(&folder), ["secrets.desk", "secrets.lock"]);
}

#[test]
fn it_locks_for_all_copies_of_the_store() {
    let (folder, store, one, _) = begun();
    set(&store);
    let session = store.clone();
    unlock(&store);
    assert_eq!(session.value(one).unwrap().expose(), VALUE);
    session.lock_now();
    is_locked(&folder, &store, one);
    // A store that is made anew has a lock of its own, and is not open when the other one is.
    unlock(&store);
    assert_eq!(session.state().unwrap(), State::Open);
    assert_eq!(at(folder.path()).state().unwrap(), State::Locked);
}

#[test]
fn another_password_shuts_the_old_one_out_everywhere() {
    let (folder, store, one, two) = begun();
    set(&store);
    let elsewhere = at(folder.path());
    unlock(&elsewhere);
    let old = bytes(&folder);
    store.change_password(&hidden(PASSWORD), &hidden(NEXT), &hidden(NEXT)).unwrap();
    is_locked(&folder, &store, one);
    is_locked(&folder, &elsewhere, one);
    assert!(matches!(store.unlock(&hidden(PASSWORD)), Err(SecretError::WrongPassword)));
    store.unlock(&hidden(NEXT)).unwrap();
    assert_eq!(store.value(one).unwrap().expose(), VALUE);
    store.change(two, Change { value: Some(hidden(VALUE)), ..Change::default() }).unwrap();

    // An old copy of the file, put back: it opens with its own password and to what was in it then.
    let new = bytes(&folder);
    fs::write(folder.path().join("secrets.desk"), old).unwrap();
    assert!(matches!(store.value(two), Err(SecretError::Locked)));
    unlock(&elsewhere);
    assert_eq!(elsewhere.value(two).unwrap().expose(), OTHER);
    fs::write(folder.path().join("secrets.desk"), new).unwrap();
}

#[test]
fn with_a_forgotten_password_a_new_file_can_be_begun() {
    let (folder, store, one, _) = begun();
    set(&store);
    assert!(matches!(store.put_aside(), Err(SecretError::Opens)), "that is for what does not open");
    let locked = bytes(&folder);
    assert_eq!(store.put_locked_aside().unwrap(), "secrets.locked-1.desk");
    assert_eq!(fs::read(folder.path().join("secrets.locked-1.desk")).unwrap(), locked);
    assert_eq!(store.state().unwrap(), State::Off);
    assert!(store.list().unwrap().is_empty());

    // He remembers it.
    fs::rename(folder.path().join("secrets.locked-1.desk"), folder.path().join("secrets.desk"))
        .unwrap();
    unlock(&store);
    assert_eq!(store.value(one).unwrap().expose(), VALUE);
}

/// Sessions ask while he switches the lock on and off. What they get is the key or „locked“, never a
/// file between two states; and after the lock is on, nobody gets the key without the password.
#[test]
fn between_two_writes_nobody_gets_a_key_that_is_locked() {
    let (folder, store, one, _) = begun();
    let (done, given, refused) = (AtomicBool::new(false), AtomicUsize::new(0), AtomicUsize::new(0));
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                let session = at(folder.path());
                while !done.load(Ordering::SeqCst) {
                    match session.value(one) {
                        Ok(value) => {
                            assert_eq!(value.expose(), VALUE);
                            given.fetch_add(1, Ordering::SeqCst);
                        }
                        Err(SecretError::Locked) => {
                            refused.fetch_add(1, Ordering::SeqCst);
                        }
                        Err(SecretError::Busy) => {}
                        Err(other) => panic!("{other:?}"),
                    }
                    assert_eq!(session.list().map_or(2, |list| list.len()), 2);
                    thread::sleep(Duration::from_millis(1));
                }
            });
        }
        let work = || {
            for _ in 0..10 {
                set(&store);
                for _ in 0..5 {
                    assert!(matches!(at(folder.path()).value(one), Err(SecretError::Locked)));
                }
                store.remove_password(&hidden(PASSWORD)).unwrap();
                assert_eq!(store.value(one).unwrap().expose(), VALUE);
            }
        };
        let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work));
        done.store(true, Ordering::SeqCst);
        ended.unwrap();
    });
    assert!(given.into_inner() > 0 && refused.into_inner() > 0);
    assert_eq!(names(&folder), ["secrets.desk", "secrets.lock"]);
}

#[test]
fn what_is_left_of_a_cut_write_is_removed_only_beside_a_file_that_opens() {
    let (folder, store, one, _) = begun();
    let next = folder.path().join("secrets.desk.new");
    let file = folder.path().join("secrets.desk");
    store.tidy().unwrap();
    // The lock was being switched off: this one holds the keys without it.
    let plain = bytes(&folder);
    set(&store);
    fs::write(&next, &plain).unwrap();
    store.tidy().unwrap();
    assert_eq!(names(&folder), ["secrets.desk", "secrets.lock"]);
    unlock(&store);
    assert_eq!(store.value(one).unwrap().expose(), VALUE);

    // Without a good file beside it, it may be all that is left.
    fs::write(&next, &plain).unwrap();
    let locked = bytes(&folder);
    fs::write(&file, b"broken").unwrap();
    store.tidy().unwrap();
    assert_eq!(fs::read(&next).unwrap(), plain);
    fs::remove_file(&file).unwrap();
    store.tidy().unwrap();
    assert_eq!(fs::read(&next).unwrap(), plain);
    fs::write(&file, locked).unwrap();
    store.tidy().unwrap();
    assert!(!next.exists());
}
