//! Windows Hello beside the password, with a stand-in that signs. The real one is asked by no test.
use desk_secrets::{Cost, Hidden, SecretError, Signer, State, Store};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use tempfile::{TempDir, tempdir};

const VALUE: &str = "example-shop-key-not-real";
const PASSWORD: &str = "четири къси думи тук";
const NEXT: &str = "пет други къси думи там";

fn hidden(text: &str) -> Hidden {
    Hidden::new(text.into())
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
enum Way {
    #[default]
    Signs,
    Cancel,
    /// Another signature each time, as with RSA-PSS.
    Differs,
}

#[derive(Debug, Default)]
struct StandIn {
    way: Mutex<Way>,
    keys: Mutex<BTreeSet<String>>,
    asked: AtomicU32,
}

impl StandIn {
    fn does(&self, way: Way) {
        *self.way.lock().unwrap() = way;
    }

    fn asked(&self) -> u32 {
        self.asked.swap(0, Ordering::Relaxed)
    }

    fn keys(&self) -> usize {
        self.keys.lock().unwrap().len()
    }
}

impl Signer for StandIn {
    fn make(&self, name: &str) -> Result<(), SecretError> {
        self.asked.fetch_add(1, Ordering::Relaxed);
        if *self.way.lock().unwrap() == Way::Cancel {
            return Err(SecretError::HelloCancelled);
        }
        self.keys.lock().unwrap().insert(name.into());
        Ok(())
    }

    fn sign(&self, name: &str, text: &[u8]) -> Result<Vec<u8>, SecretError> {
        let turn = self.asked.fetch_add(1, Ordering::Relaxed);
        if !self.keys.lock().unwrap().contains(name) {
            return Err(SecretError::HelloRefused(2));
        }
        match *self.way.lock().unwrap() {
            Way::Signs => Ok(format!("signed {name} {text:?}").into_bytes()),
            Way::Cancel => Err(SecretError::HelloCancelled),
            Way::Differs => Ok(format!("signed {name} {text:?} {turn}").into_bytes()),
        }
    }

    fn forget(&self, name: &str) {
        self.keys.lock().unwrap().remove(name);
    }
}

fn at(folder: &Path, signer: &Arc<StandIn>) -> Store {
    let cheap = Cost { memory: 64, rounds: 1, lanes: 1 };
    Store::at(folder).with_cost(cheap).with_hello(signer.clone())
}

/// One key under a password, and Windows Hello switched on.
fn begun() -> (TempDir, Store, Arc<StandIn>, i64) {
    let (folder, signer) = (tempdir().unwrap(), Arc::new(StandIn::default()));
    let store = at(folder.path(), &signer);
    let number = store.add("Магазин", &hidden(VALUE), vec![], false).unwrap();
    store.set_password(&hidden(PASSWORD), &hidden(PASSWORD)).unwrap();
    assert!(!store.has_hello().unwrap());
    store.set_hello(&hidden(PASSWORD)).unwrap();
    assert_eq!((store.has_hello().unwrap(), signer.asked(), signer.keys()), (true, 3, 1));
    (folder, store, signer, number)
}

fn bytes(folder: &TempDir) -> Vec<u8> {
    fs::read(folder.path().join("secrets.desk")).unwrap()
}

#[test]
fn it_opens_beside_the_password_and_after_a_new_start() {
    let (folder, store, signer, number) = begun();
    assert_eq!(store.state().unwrap(), State::Locked, "switching it on opens nothing");
    store.unlock_by_hello().unwrap();
    assert_eq!(store.value(number).unwrap().expose(), VALUE);
    store.lock_now();
    assert!(matches!(store.value(number), Err(SecretError::Locked)));

    let later = at(folder.path(), &signer);
    later.unlock_by_hello().unwrap();
    assert_eq!(later.value(number).unwrap().expose(), VALUE);
    // The two ways give one key: what is written under the one opens under the other.
    let second = later.add("Втори", &hidden("another-not-real"), vec![], false).unwrap();
    later.lock_now();
    later.unlock(&hidden(PASSWORD)).unwrap();
    assert_eq!(later.value(second).unwrap().expose(), "another-not-real");
    assert!(later.has_hello().unwrap(), "a change of a key leaves it");
}

#[test]
fn it_is_not_switched_on_when_it_would_not_open_later() {
    let (folder, signer) = (tempdir().unwrap(), Arc::new(StandIn::default()));
    let store = at(folder.path(), &signer);
    store.add("Магазин", &hidden(VALUE), vec![], false).unwrap();
    assert!(matches!(store.set_hello(&hidden(PASSWORD)), Err(SecretError::NoLock)));
    store.set_password(&hidden(PASSWORD), &hidden(PASSWORD)).unwrap();
    let before = bytes(&folder);

    let wrong = store.set_hello(&hidden("нещо съвсем друго"));
    assert!(matches!(wrong, Err(SecretError::WrongPassword)));
    assert_eq!(signer.asked(), 0, "he is not asked for a finger after a wrong password");
    // An open lock is not enough for it.
    store.unlock(&hidden(PASSWORD)).unwrap();
    assert!(matches!(store.set_hello(&hidden("нещо друго пак")), Err(SecretError::WrongPassword)));

    signer.does(Way::Differs);
    assert!(matches!(store.set_hello(&hidden(PASSWORD)), Err(SecretError::HelloUnfit)));
    signer.does(Way::Cancel);
    assert!(matches!(store.set_hello(&hidden(PASSWORD)), Err(SecretError::HelloCancelled)));
    assert!(matches!(store.unlock_by_hello(), Err(SecretError::HelloUnfit)));
    assert_eq!((signer.keys(), bytes(&folder)), (0, before), "nothing is left of either");

    let without = Store::at(folder.path());
    assert!(matches!(without.set_hello(&hidden(PASSWORD)), Err(SecretError::HelloUnfit)));
}

#[test]
fn when_it_fails_the_password_still_opens() {
    let (_folder, store, signer, number) = begun();
    signer.does(Way::Cancel);
    assert!(matches!(store.unlock_by_hello(), Err(SecretError::HelloCancelled)));
    // Windows signs in another way one day.
    signer.does(Way::Differs);
    assert!(matches!(store.unlock_by_hello(), Err(SecretError::HelloRefused(0))));
    // The PIN was reset, and the key went with it.
    signer.does(Way::Signs);
    signer.keys.lock().unwrap().clear();
    assert!(matches!(store.unlock_by_hello(), Err(SecretError::HelloRefused(2))));
    assert_eq!(store.state().unwrap(), State::Locked);
    store.unlock(&hidden(PASSWORD)).unwrap();
    assert_eq!(store.value(number).unwrap().expose(), VALUE);
    // On again, with a key of its own.
    store.set_hello(&hidden(PASSWORD)).unwrap();
    store.lock_now();
    store.unlock_by_hello().unwrap();
}

#[test]
fn off_another_password_and_no_password_let_it_go() {
    let (_folder, store, signer, _) = begun();
    // Also while it is locked.
    store.remove_hello().unwrap();
    assert_eq!((store.has_hello().unwrap(), signer.keys()), (false, 0));
    store.remove_hello().unwrap();

    store.set_hello(&hidden(PASSWORD)).unwrap();
    store.set_hello(&hidden(PASSWORD)).unwrap();
    assert_eq!(signer.keys(), 1, "the one before goes");
    let anew = store.change_password(&hidden(PASSWORD), &hidden(NEXT), &hidden(NEXT));
    anew.unwrap();
    assert_eq!((store.has_hello().unwrap(), signer.keys()), (false, 0));

    store.set_hello(&hidden(NEXT)).unwrap();
    store.remove_password(&hidden(NEXT)).unwrap();
    assert_eq!((store.state().unwrap(), signer.keys()), (State::Off, 0));
    assert!(matches!(store.unlock_by_hello(), Err(SecretError::NoLock)));
}

#[test]
fn a_forgotten_password_is_changed_with_it() {
    let (_folder, store, signer, number) = begun();
    signer.asked();
    let short = store.change_password_by_hello(&hidden("къса"), &hidden("къса"));
    assert!(matches!(short, Err(SecretError::ShortPassword)));
    assert_eq!(signer.asked(), 0, "what is wrong with the typing is said before he is asked");
    signer.does(Way::Cancel);
    let closed = store.change_password_by_hello(&hidden(NEXT), &hidden(NEXT));
    assert!(matches!(closed, Err(SecretError::HelloCancelled)));
    signer.does(Way::Signs);
    store.change_password_by_hello(&hidden(NEXT), &hidden(NEXT)).unwrap();
    assert_eq!((store.state().unwrap(), store.has_hello().unwrap()), (State::Locked, false));
    assert!(matches!(store.unlock(&hidden(PASSWORD)), Err(SecretError::WrongPassword)));
    store.unlock(&hidden(NEXT)).unwrap();
    assert_eq!(store.value(number).unwrap().expose(), VALUE);
}

/// Windows is locked while the question of Windows Hello stands there.
#[test]
fn what_is_locked_while_he_is_asked_stays_locked() {
    #[derive(Debug)]
    struct Locks(Arc<StandIn>, Mutex<Option<Store>>);
    impl Signer for Locks {
        fn make(&self, name: &str) -> Result<(), SecretError> {
            self.0.make(name)
        }
        fn sign(&self, name: &str, text: &[u8]) -> Result<Vec<u8>, SecretError> {
            if let Some(store) = &*self.1.lock().unwrap() {
                store.lock_now();
            }
            self.0.sign(name, text)
        }
        fn forget(&self, name: &str) {
            self.0.forget(name);
        }
    }
    let (_folder, store, signer, number) = begun();
    let store = store.with_hello(Arc::new(Locks(signer, Mutex::new(None))));
    let locks = Arc::new(Locks(Arc::new(StandIn::default()), Mutex::new(Some(store.clone()))));
    let watched = store.clone().with_hello(locks.clone());
    watched.set_hello(&hidden(PASSWORD)).unwrap();
    assert!(matches!(watched.unlock_by_hello(), Err(SecretError::Locked)));
    assert!(matches!(store.value(number), Err(SecretError::Locked)));
    *locks.1.lock().unwrap() = None;
    watched.unlock_by_hello().unwrap();
    assert_eq!(store.value(number).unwrap().expose(), VALUE);
}
