//! This store and that of 0.3.0 on one file: he may go back to the older program, and forward again.
//! What stands in `v0_3_0` is the source of that program, word for word (commit bdf3646).
#![allow(dead_code)]
#[path = "v0_3_0/error.rs"]
mod error;
#[path = "v0_3_0/hidden.rs"]
mod hidden;
#[path = "v0_3_0/sealed.rs"]
mod sealed;
#[path = "v0_3_0/store.rs"]
mod store;

use desk_secrets::{Change, Cost, For, Hidden, Project, Store};
use error::SecretError;
use tempfile::{TempDir, tempdir};

const VALUE: &str = "example-shop-key-not-real";
const NEWER: &str = "example-newer-not-real";

fn shop() -> Project {
    Project { number: 1, folder: r"C:\Проекти\Магазин".into() }
}

fn site() -> Project {
    Project { number: 2, folder: r"C:\Проекти\Сайт".into() }
}

fn older(project: Project) -> store::Project {
    store::Project { number: project.number, folder: project.folder }
}

/// The two programs, and a key for all projects that the newer one has made.
fn begun() -> (TempDir, Store, store::Store, i64) {
    let folder = tempdir().unwrap();
    let (new, old) = (Store::at(folder.path()), store::Store::at(folder.path()));
    let number = new.add("Общ ключ", &Hidden::new(VALUE.into()), For::All, false).unwrap();
    (folder, new, old, number)
}

fn whom(store: &Store) -> For {
    store.list().unwrap().remove(0).projects
}

#[test]
fn the_older_program_has_the_key_and_gives_it_to_no_project() {
    let (_folder, new, old, number) = begun();
    let seen = old.list().unwrap().remove(0);
    assert_eq!((seen.number, seen.name.as_str(), seen.ask), (number, "Общ ключ", false));
    assert_eq!(old.value(number).unwrap().expose(), VALUE);
    assert!(!seen.is_for(&older(shop())) && !seen.is_for(&older(site())));
    assert_eq!(seen.projects.len(), 1, "he sees it there as one project, with a tick");
    assert_eq!(whom(&new), For::All);
}

#[test]
fn what_the_older_one_changes_beside_the_ticks_leaves_it_for_all() {
    let (_folder, new, old, number) = begun();
    // Its form gives the ticks back as they came.
    let change = store::Change {
        name: Some("Друго име".into()),
        value: Some(hidden::Hidden::new(NEWER.into())),
        projects: Some(old.list().unwrap().remove(0).projects),
        ask: Some(true),
    };
    old.change(number, change).unwrap();
    old.add("Друг", &hidden::Hidden::new(VALUE.into()), vec![older(shop())], false).unwrap();
    let list = new.list().unwrap();
    assert_eq!((list[0].name.as_str(), list[0].ask), ("Друго име", true));
    assert_eq!(new.value(number).unwrap().expose(), NEWER);
    assert_eq!(list[0].projects, For::All);
    assert_eq!(list[1].projects, For::Chosen(vec![shop()]));
}

#[test]
fn a_tick_taken_off_in_the_older_one_does_not_come_back() {
    let (_folder, new, old, number) = begun();
    let ticks = |some| store::Change { projects: Some(some), ..store::Change::default() };
    old.change(number, ticks(vec![older(shop())])).unwrap();
    assert_eq!(whom(&new), For::Chosen(vec![shop()]));
    old.change(number, ticks(vec![])).unwrap();
    assert_eq!(whom(&new), For::Chosen(vec![]));
}

#[test]
fn a_project_ticked_beside_it_in_the_older_one_is_the_one_that_counts() {
    let (_folder, new, old, number) = begun();
    let mut both = old.list().unwrap().remove(0).projects;
    both.push(older(shop()));
    old.change(number, store::Change { projects: Some(both), ..store::Change::default() }).unwrap();
    assert_eq!(whom(&new), For::Chosen(vec![shop()]));
    let entry = new.list().unwrap().remove(0);
    assert!(entry.is_for(&shop()) && !entry.is_for(&site()));
    // Also after a change here that says nothing of the projects.
    new.change(number, Change { ask: Some(true), ..Change::default() }).unwrap();
    assert_eq!(whom(&new), For::Chosen(vec![shop()]));
}

/// `older_lock.rs` does the rest of it with 0.4.0.
#[test]
fn a_store_with_a_lock_is_left_alone_by_the_older_one() {
    let (folder, new, old, number) = begun();
    let new = new.with_cost(Cost { memory: 64, rounds: 1, lanes: 1 });
    let password = || Hidden::new("four short words here".into());
    new.set_password(&password(), &password()).unwrap();
    let before = std::fs::read(folder.path().join("secrets.desk")).unwrap();
    assert!(matches!(old.list(), Err(SecretError::Newer)));
    assert!(matches!(old.value(number), Err(SecretError::Newer)));
    assert!(matches!(old.remove(number), Err(SecretError::Newer)));
    assert_eq!(std::fs::read(folder.path().join("secrets.desk")).unwrap(), before);
    new.remove_password(&password()).unwrap();
    assert_eq!(old.value(number).unwrap().expose(), VALUE);
}

#[test]
fn the_keys_of_the_older_one_stay_for_their_projects() {
    let folder = tempdir().unwrap();
    let (new, old) = (Store::at(folder.path()), store::Store::at(folder.path()));
    let value = || hidden::Hidden::new(VALUE.into());
    old.add("За никого", &value(), vec![], false).unwrap();
    let one = old.add("За един", &value(), vec![older(shop())], false).unwrap();
    let whom = |store: &Store| -> Vec<For> {
        store.list().unwrap().into_iter().map(|entry| entry.projects).collect()
    };
    let as_before = [For::Chosen(vec![]), For::Chosen(vec![shop()])];
    assert_eq!(whom(&new), as_before);
    new.change(one, Change { name: Some("Друго".into()), ..Change::default() }).unwrap();
    assert_eq!(whom(&new), as_before);
    let seen = old.list().unwrap().remove(1);
    assert!(seen.name == "Друго" && seen.is_for(&older(shop())) && !seen.is_for(&older(site())));
}

#[test]
fn the_older_one_keeps_a_note_that_it_does_not_know() {
    let (_folder, new, old, number) = begun();
    new.change(number, Change { note: Some("за магазина".into()), ..Change::default() }).unwrap();
    let change =
        store::Change { name: Some("Друго име".into()), ..store::Change::default() };
    old.change(number, change).unwrap();
    let seen = new.list().unwrap().remove(0);
    assert_eq!((seen.name.as_str(), seen.note.as_str()), ("Друго име", "за магазина"));
    assert_eq!(new.value(number).unwrap().expose(), VALUE);
}
