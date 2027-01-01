//! A store with a lock before the program of 0.4.0: he may go back to it with the lock on. What
//! stands in `v0_4_0` is the source of that program, word for word (commit bc3ff46).
#![allow(dead_code)]
#[path = "v0_4_0/error.rs"]
mod error;
#[path = "v0_4_0/hidden.rs"]
mod hidden;
#[path = "v0_4_0/sealed.rs"]
mod sealed;
#[path = "v0_4_0/store.rs"]
mod store;

use desk_secrets::{Cost, For, Hidden, Project, Store};
use error::SecretError;
use std::fs;
use tempfile::tempdir;

const VALUE: &str = "example-shop-key-not-real";
const PASSWORD: &str = "four short words here";

fn password() -> Hidden {
    Hidden::new(PASSWORD.into())
}

#[test]
fn the_older_program_leaves_it_alone_and_opens_it_again_when_the_lock_is_off() {
    let folder = tempdir().unwrap();
    let file = folder.path().join("secrets.desk");
    let new = Store::at(folder.path()).with_cost(Cost { memory: 64, rounds: 1, lanes: 1 });
    let old = store::Store::at(folder.path());
    let shop = Project { number: 1, folder: r"C:\Проекти\Магазин".into() };
    let one = new.add("Магазин", &Hidden::new(VALUE.into()), vec![shop], true).unwrap();
    let two = new.add("Общ ключ", &Hidden::new(VALUE.into()), For::All, false).unwrap();
    let before = old.list().unwrap();

    new.set_password(&password(), &password()).unwrap();
    let locked = fs::read(&file).unwrap();
    let value = || hidden::Hidden::new(VALUE.into());
    assert!(matches!(old.list(), Err(SecretError::Newer)));
    assert!(matches!(old.value(one), Err(SecretError::Newer)));
    assert!(matches!(old.add("Друг", &value(), vec![], false), Err(SecretError::Newer)));
    assert!(matches!(old.change(one, store::Change::default()), Err(SecretError::Newer)));
    assert!(matches!(old.remove(one), Err(SecretError::Newer)));
    assert!(matches!(old.put_aside(), Err(SecretError::Newer)));
    assert_eq!(fs::read(&file).unwrap(), locked);

    new.remove_password(&password()).unwrap();
    assert_eq!(old.list().unwrap(), before);
    for number in [one, two] {
        assert_eq!(old.value(number).unwrap().expose(), VALUE);
    }
    // Nothing of the lock is left in it, and the older one works on.
    let bytes = fs::read(&file).unwrap();
    let sealed = bytes.strip_prefix(b"project-desk-secrets 1\n").unwrap();
    let text = sealed::unseal(sealed, "Project Desk, the file of the secrets").unwrap();
    assert!(!String::from_utf8(text).unwrap().contains("lock"));
    let three = old.add("Друг", &value(), vec![], false).unwrap();
    assert_eq!(new.value(three).unwrap().expose(), VALUE);
}
