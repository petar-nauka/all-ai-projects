//! What the page is told and what it may do, with made-up values and a stand-in for the clipboard.
use desk_secrets_bridge::{
    Clipboard, Cost, Draft, Hidden, Known, Lock, Passwords, SecretError, SecretsDesk, Store, Tick,
};
use std::collections::BTreeSet;
use std::fs;
use std::sync::{Arc, Mutex};
use tempfile::{TempDir, tempdir};

const VALUE: &str = "example-shop-key-not-real";

#[derive(Clone, Default)]
struct StandIn(Arc<Mutex<(Option<String>, bool)>>);

impl Clipboard for StandIn {
    fn put(&mut self, value: &Hidden) -> Result<(), SecretError> {
        let mut place = self.0.lock().unwrap();
        if place.1 {
            return Err(SecretError::Busy);
        }
        place.0 = Some(value.expose().into());
        Ok(())
    }

    fn clear(&mut self, value: &Hidden) -> Result<(), SecretError> {
        let mut place = self.0.lock().unwrap();
        if place.1 {
            return Err(SecretError::Busy);
        }
        if place.0.as_deref() == Some(value.expose()) {
            place.0 = None;
        }
        Ok(())
    }
}

type Projects = Arc<Mutex<Vec<Known>>>;

fn known(number: i64, name: &str) -> Known {
    Known { number, name: name.into(), folder: format!(r"C:\Example\{name}") }
}

fn tick(number: i64, name: &str) -> Tick {
    Tick { number, folder: known(number, name).folder }
}

fn begun() -> (TempDir, SecretsDesk, StandIn, Projects) {
    let folder = tempdir().unwrap();
    let place = StandIn::default();
    let projects = Projects::new(Mutex::new(vec![known(1, "Shop"), known(2, "Site")]));
    let told = Arc::clone(&projects);
    let ask = move || told.lock().unwrap().clone();
    let desk = SecretsDesk::new(Store::at(folder.path()), place.clone(), ask);
    (folder, desk, place, projects)
}

fn draft(name: &str, value: Option<&str>, projects: Vec<Tick>) -> Draft {
    Draft {
        name: name.into(),
        address: String::new(),
        note: String::new(),
        value: value.map(Into::into),
        all: false,
        projects,
        ask: false,
    }
}

fn for_all(name: &str, value: Option<&str>, projects: Vec<Tick>) -> Draft {
    Draft { all: true, ..draft(name, value, projects) }
}

fn kind<T: std::fmt::Debug>(done: Result<T, desk_secrets_bridge::Trouble>) -> &'static str {
    done.unwrap_err().kind
}

#[test]
fn the_list_holds_no_value() {
    let (_folder, desk, ..) = begun();
    let number = desk.keep(None, draft("Shop key", Some(VALUE), vec![tick(1, "Shop")])).unwrap();
    let page = serde_json::to_string(&desk.list().unwrap()).unwrap();
    assert!(page.contains("Shop key") && page.contains("valueSince"), "{page}");
    assert!(!page.contains(VALUE));
    assert_eq!(desk.show(number).unwrap(), VALUE);
}

#[test]
fn a_secret_says_which_accounts_are_paid_with_it() {
    let (_folder, desk, ..) = begun();
    let desk = desk.paying(|number| if number == 1 { vec!["Ollama".into()] } else { vec![] });
    for name in ["One", "Two"] {
        desk.keep(None, draft(name, Some(VALUE), vec![])).unwrap();
    }
    let rows = desk.list().unwrap().secrets;
    for row in &rows {
        let paid: &[String] = if row.number == 1 { &["Ollama".into()] } else { &[] };
        assert_eq!(row.accounts, paid, "{}", row.name);
    }
    assert!(rows.iter().any(|row| row.number == 1));
}

#[test]
fn the_address_and_the_note_are_kept_and_changed_without_the_value() {
    let (_folder, desk, ..) = begun();
    let with = |address: &str, note: &str, value| Draft {
        address: address.into(),
        note: note.into(),
        ..for_all("n8n", value, vec![])
    };
    let of = || desk.list().unwrap().secrets.remove(0);
    let first = with("https://n8n.example.com", "header X-N8N-API-KEY", Some(VALUE));
    let number = desk.keep(None, first).unwrap();
    assert_eq!((&*of().address, &*of().note), ("https://n8n.example.com", "header X-N8N-API-KEY"));
    let since = of().value_since;
    desk.keep(Some(number), with("https://new.example.com", "", None)).unwrap();
    assert_eq!((&*of().address, &*of().note), ("https://new.example.com", ""));
    assert_eq!(of().value_since, since);

    // Sessions see both, so the value may not stand there, not even one that was kept before.
    for draft in [with(VALUE, "", None), with("", &format!("x {VALUE}"), None)] {
        assert_eq!(kind(desk.keep(Some(number), draft)), "valueInNote");
    }
    let named = draft(VALUE, None, vec![]);
    assert_eq!(kind(desk.keep(Some(number), named)), "valueInNote");
    assert_eq!(kind(desk.keep(Some(number), with("", "a\nb", None))), "badNote");
    assert_eq!(kind(desk.keep(Some(number), with("", &"x".repeat(1000), None))), "longNote");
    assert_eq!(of().address, "https://new.example.com");
}

#[test]
fn a_form_without_a_value_leaves_the_old_one() {
    let (_folder, desk, ..) = begun();
    let number = desk.keep(None, draft("One", Some(VALUE), vec![])).unwrap();
    assert_eq!(desk.keep(Some(number), draft("Two", None, vec![tick(2, "Site")])), Ok(number));
    assert_eq!(desk.show(number).unwrap(), VALUE);
    let row = desk.list().unwrap().secrets.remove(0);
    assert_eq!((row.name.as_str(), row.projects), ("Two", vec![tick(2, "Site")]));
    assert_eq!(kind(desk.keep(None, draft("New", None, vec![]))), "noValue");
    assert_eq!(kind(desk.keep(Some(number), draft("Two", Some(""), vec![]))), "noValue");
    assert_eq!(kind(desk.keep(Some(99), draft("New", None, vec![]))), "noSecret");
}

#[test]
fn only_projects_of_the_window_and_those_it_had() {
    let (_folder, desk, _, projects) = begun();
    let both = vec![tick(1, "Shop"), tick(2, "Site"), tick(1, "Shop")];
    let number = desk.keep(None, draft("One", Some(VALUE), both)).unwrap();
    let ticks = || desk.list().unwrap().secrets.remove(0).projects;
    assert_eq!(ticks(), [tick(1, "Shop"), tick(2, "Site")]);

    for stranger in [tick(3, "Shop"), tick(1, "Elsewhere")] {
        let given = desk.keep(None, draft("New", Some(VALUE), vec![stranger.clone()]));
        assert_eq!(kind(given), "noProject");
        assert_eq!(kind(desk.keep(Some(number), draft("One", None, vec![stranger]))), "noProject");
    }

    // The second project is gone from the window. Its tick stays until it is taken off.
    projects.lock().unwrap().remove(1);
    desk.keep(Some(number), draft("One", None, ticks())).unwrap();
    assert_eq!(ticks().len(), 2);
    desk.keep(Some(number), draft("One", None, vec![tick(1, "Shop")])).unwrap();
    assert_eq!(
        kind(desk.keep(Some(number), draft("One", None, vec![tick(2, "Site")]))),
        "noProject"
    );
}

#[test]
fn for_all_is_said_by_itself_and_by_no_tick() {
    let (_folder, desk, _, projects) = begun();
    let number = desk.keep(None, for_all("One", Some(VALUE), vec![tick(1, "Shop")])).unwrap();
    let whom = || {
        let row = desk.list().unwrap().secrets.remove(0);
        (row.all, row.projects)
    };
    assert_eq!(whom(), (true, vec![]));
    let page = serde_json::to_string(&desk.list().unwrap()).unwrap();
    assert!(page.contains(r#""all":true,"projects":[]"#) && !page.contains("всички"), "{page}");

    // The entry of the file, as if a page or a project could name it.
    let mark = || Tick { number: 0, folder: "всички проекти *".into() };
    assert_eq!(kind(desk.keep(Some(number), draft("One", None, vec![mark()]))), "noProject");
    assert_eq!(kind(desk.keep(None, draft("Two", Some(VALUE), vec![mark()]))), "noProject");
    assert_eq!(whom(), (true, vec![]));
    let stranger = Known { number: 0, name: "Чужд".into(), folder: mark().folder };
    projects.lock().unwrap().push(stranger);
    desk.keep(Some(number), draft("One", None, vec![mark(), tick(2, "Site")])).unwrap();
    assert_eq!(whom(), (false, vec![tick(2, "Site")]));

    // A project that goes takes nothing with it and opens nothing.
    projects.lock().unwrap().clear();
    assert_eq!(whom(), (false, vec![tick(2, "Site")]));
    desk.keep(Some(number), draft("One", None, vec![])).unwrap();
    assert_eq!(whom(), (false, vec![]));
    assert!(
        serde_json::from_str::<Draft>(r#"{"name":"a","value":null,"projects":[],"ask":false}"#)
            .is_err()
    );
}

#[test]
fn a_change_and_a_removal_are_told_and_nothing_else() {
    let folder = tempdir().unwrap();
    let told = Arc::new(Mutex::new(0));
    let count = Arc::clone(&told);
    let desk = SecretsDesk::new(Store::at(folder.path()), StandIn::default(), Vec::new)
        .telling(move || *count.lock().unwrap() += 1);
    let number = desk.keep(None, draft("One", Some(VALUE), vec![])).unwrap();
    desk.list().unwrap();
    assert_eq!(*told.lock().unwrap(), 0);
    desk.keep(Some(number), for_all("One", None, vec![])).unwrap();
    assert_eq!(*told.lock().unwrap(), 1);
    assert_eq!(kind(desk.keep(Some(99), draft("Two", None, vec![]))), "noSecret");
    assert_eq!(*told.lock().unwrap(), 1);
    desk.remove(number).unwrap();
    assert_eq!(*told.lock().unwrap(), 2);
}

#[test]
fn the_copy_does_not_go_through_the_page() {
    let (_folder, desk, place, _) = begun();
    let number = desk.keep(None, draft("One", Some(VALUE), vec![])).unwrap();
    assert_eq!(desk.copied(), None);
    desk.copy(number).unwrap();
    assert_eq!(place.0.lock().unwrap().0.as_deref(), Some(VALUE));
    let waits = desk.copied().unwrap();
    assert!(waits.number == number && waits.left > 29_000 && waits.left <= 30_000);
    assert!(!serde_json::to_string(&waits).unwrap().contains(VALUE));

    place.0.lock().unwrap().1 = true;
    assert_eq!(kind(desk.clear()), "clipboardBusy");
    assert_eq!(kind(desk.copy(number)), "clipboardBusy");
    place.0.lock().unwrap().1 = false;
    desk.clear().unwrap();
    assert_eq!((desk.copied(), place.0.lock().unwrap().0.clone()), (None, None));
    assert_eq!(kind(desk.copy(99)), "noSecret");
}

#[test]
fn a_file_that_does_not_open_is_said_and_can_be_put_aside() {
    let (folder, desk, ..) = begun();
    desk.keep(None, draft("One", Some(VALUE), vec![])).unwrap();
    assert_eq!(kind(desk.put_aside()), "opens");
    fs::write(folder.path().join("secrets.desk"), "something else\n").unwrap();
    assert_eq!(kind(desk.list()), "damaged");
    assert_eq!(kind(desk.keep(None, draft("Two", Some(VALUE), vec![]))), "damaged");
    assert_eq!(desk.put_aside().unwrap(), "secrets.not-opened-1.desk");
    assert!(desk.list().unwrap().secrets.is_empty());
    fs::write(folder.path().join("secrets.desk"), "project-desk-secrets 3\n").unwrap();
    assert_eq!(kind(desk.list()), "newer");
    assert_eq!(kind(desk.put_aside()), "newer");
}

const PASSWORD: &str = "четири къси думи тук";
const NEXT: &str = "пет други къси думи там";

/// With a lock that costs little, so that a test does not wait.
fn with_a_lock() -> (TempDir, SecretsDesk, i64) {
    with_a_lock_and(StandIn::default())
}

fn with_a_lock_and(place: StandIn) -> (TempDir, SecretsDesk, i64) {
    let folder = tempdir().unwrap();
    let store = Store::at(folder.path()).with_cost(Cost { memory: 64, rounds: 1, lanes: 1 });
    let desk = SecretsDesk::new(store, place, Vec::new).staying(|| BTreeSet::from([1, 7]));
    let number = desk.keep(None, draft("One", Some(VALUE), vec![])).unwrap();
    assert_eq!(desk.list().unwrap().lock, Lock::Off);
    desk.lock_anew(passwords(None, Some(PASSWORD), Some(PASSWORD))).unwrap();
    (folder, desk, number)
}

fn passwords(old: Option<&str>, new: Option<&str>, again: Option<&str>) -> Passwords {
    let [old, new, again] = [old, new, again].map(|one| one.map(Into::into));
    Passwords { old, new, again, hello: false }
}

#[test]
fn locked_the_page_has_the_names_and_nothing_else() {
    let (_folder, desk, number) = with_a_lock();
    let page = desk.list().unwrap();
    assert_eq!((page.lock, page.secrets[0].name.as_str()), (Lock::Locked { stays: 2 }, "One"));
    assert_eq!(kind(desk.show(number)), "locked");
    assert_eq!(kind(desk.copy(number)), "locked");
    assert_eq!(kind(desk.remove(number)), "locked");
    assert_eq!(kind(desk.keep(None, draft("Two", Some(VALUE), vec![]))), "locked");
    assert_eq!(kind(desk.keep(Some(number), draft("Two", None, vec![]))), "locked");
    assert_eq!(kind(desk.unlock("нещо съвсем друго".into())), "wrongPassword");
    desk.unlock(PASSWORD.into()).unwrap();
    assert_eq!(desk.list().unwrap().lock, Lock::Open { stays: 2 });
    assert_eq!(desk.show(number).unwrap(), VALUE);
    desk.lock_now();
    assert_eq!(kind(desk.show(number)), "locked");
}

#[test]
fn that_windows_is_not_heard_is_told_to_the_page() {
    let (_folder, desk, _) = with_a_lock();
    assert!(desk.list().unwrap().with_windows);
    assert!(!desk.hearing(|| false).list().unwrap().with_windows);
}

#[test]
fn a_copy_goes_when_they_are_locked() {
    let place = StandIn::default();
    let (_folder, desk, number) = with_a_lock_and(place.clone());
    desk.unlock(PASSWORD.into()).unwrap();
    desk.copy(number).unwrap();
    assert_eq!(place.0.lock().unwrap().0.as_deref(), Some(VALUE));
    // Another program holds the clipboard at that moment.
    place.0.lock().unwrap().1 = true;
    desk.lock_now();
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert!(desk.copied().is_some_and(|copied| copied.late));
    place.0.lock().unwrap().1 = false;
    let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while desk.copied().is_some() {
        assert!(std::time::Instant::now() < end, "it stays");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(place.0.lock().unwrap().0, None);
}

#[test]
fn another_password_and_none_at_all() {
    let (_folder, desk, number) = with_a_lock();
    let wrong = [
        (passwords(None, Some(NEXT), Some(NEXT)), "hasLock"),
        (passwords(Some("не е тази парола"), Some(NEXT), Some(NEXT)), "wrongPassword"),
        (passwords(Some(PASSWORD), Some(NEXT), Some(PASSWORD)), "passwordsDiffer"),
        (passwords(Some(PASSWORD), Some(NEXT), None), "passwordsDiffer"),
        (passwords(Some(PASSWORD), Some("къса"), Some("къса")), "shortPassword"),
        (passwords(None, None, None), "wrongPassword"),
    ];
    for (given, why) in wrong {
        assert_eq!(kind(desk.lock_anew(given)), why);
    }
    desk.lock_anew(passwords(Some(PASSWORD), Some(NEXT), Some(NEXT))).unwrap();
    assert_eq!(kind(desk.unlock(PASSWORD.into())), "wrongPassword");
    desk.lock_anew(passwords(Some(NEXT), None, None)).unwrap();
    assert_eq!(desk.list().unwrap().lock, Lock::Off);
    assert_eq!(desk.show(number).unwrap(), VALUE);
}

#[test]
fn a_file_with_a_forgotten_password_goes_aside_and_the_sessions_hear_of_it() {
    let (folder, desk, _) = with_a_lock();
    let told = Arc::new(Mutex::new(0));
    let count = Arc::clone(&told);
    let desk = desk.telling(move || *count.lock().unwrap() += 1);
    let name = desk.put_locked_aside().unwrap();
    assert!(folder.path().join(name).is_file());
    assert_eq!(*told.lock().unwrap(), 1);
    let page = desk.list().unwrap();
    assert!(page.secrets.is_empty() && page.lock == Lock::Off);
    assert_eq!(kind(desk.put_locked_aside()), "noLock");
}
