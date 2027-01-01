//! Looks for a made-up value and a made-up password in everything that the library prints, says, names or writes, and in
//! all memory that is given back while it works.
use desk_secrets::{Change, Clipboard, Copier, Cost, Hidden, Project, SecretError, Store};
use std::alloc::{GlobalAlloc, Layout, System};
use std::panic::AssertUnwindSafe;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use std::{env, fs, panic};
use tempfile::tempdir;

const VALUE: &str = "example-9f2c-not-real-7be1";
const PASSWORD: &str = "four-0b5e-made-up-words-c31d";
/// As it stands in a text of Windows: so it is given to Argon2.
const WIDE: [u8; PASSWORD.len() * 2] = {
    let (mut wide, mut n) = ([0; PASSWORD.len() * 2], 0);
    while n < PASSWORD.len() {
        wide[n * 2] = PASSWORD.as_bytes()[n];
        n += 1;
    }
    wide
};
/// Set for the run whose output is looked at.
const FOLDER: &str = "DESK_SECRETS_TEST_FOLDER";

/// Looks into each piece of memory before it is given back.
struct Watched;

static LET_GO_IN_CLEAR: AtomicUsize = AtomicUsize::new(0);

// SAFETY: `System` does the work; the look only reads what is still the caller's.
unsafe impl GlobalAlloc for Watched {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: given on as it came. Zeros, so that an old piece is not found twice.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, place: *mut u8, layout: Layout) {
        // SAFETY: the piece has this size, and all of it was written by `alloc`.
        let bytes = unsafe { std::slice::from_raw_parts(place, layout.size()) };
        if [VALUE.as_bytes(), PASSWORD.as_bytes(), &WIDE].iter().any(|what| holds(bytes, what)) {
            LET_GO_IN_CLEAR.fetch_add(1, Ordering::SeqCst);
        }
        // SAFETY: given on as it came.
        unsafe { System.dealloc(place, layout) }
    }
}

#[global_allocator]
static MEMORY: Watched = Watched;

fn holds(bytes: &[u8], what: &[u8]) -> bool {
    bytes.windows(what.len()).any(|w| w == what)
}

/// The value and the password as text, as the text of Windows, and in digits.
fn forms() -> Vec<Vec<u8>> {
    [VALUE, PASSWORD].into_iter().flat_map(forms_of).collect()
}

fn forms_of(text: &str) -> [Vec<u8>; 4] {
    let digits = |upper: bool| {
        let one = |b: u8| if upper { format!("{b:02X}") } else { format!("{b:02x}") };
        text.bytes().map(one).collect::<String>().into_bytes()
    };
    let windows = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    [text.into(), windows, digits(false), digits(true)]
}

fn hidden() -> Hidden {
    Hidden::new(VALUE.into())
}

fn password() -> Hidden {
    Hidden::new(PASSWORD.into())
}

/// The lock: on, a wrong password, open, another password, off, and what it refuses.
fn lock_and_all(store: &Store, one: i64) {
    let wrong = || Hidden::new([PASSWORD, "!"].concat());
    let short = Hidden::new("short".into());
    let mut refused = vec![
        store.set_password(&short, &short).unwrap_err(),
        store.set_password(&password(), &wrong()).unwrap_err(),
        store.unlock(&password()).unwrap_err(),
    ];
    store.set_password(&password(), &password()).unwrap();
    refused.push(store.set_password(&password(), &password()).unwrap_err());
    refused.push(store.value(one).unwrap_err());
    refused.push(store.unlock(&wrong()).unwrap_err());
    store.unlock(&password()).unwrap();
    println!("{store:?} {store:#?} {:?} {:?}", store.state(), store.value(one));
    println!("{:?}", store.change(one, Change { ask: Some(false), ..Change::default() }));
    store.add("Locked", &hidden(), vec![], false).unwrap();
    store.change_password(&password(), &wrong(), &wrong()).unwrap();
    store.change_password(&wrong(), &password(), &password()).unwrap();
    store.remove_password(&password()).unwrap();
    store.set_password(&password(), &password()).unwrap();
    refused.extend((0..6).map(|_| store.remove_password(&wrong()).unwrap_err()));
    println!("{:?}", store.put_locked_aside());
    for e in &refused {
        println!("{e} {e:?} {e:#?}");
    }
    let while_typed = panic::catch_unwind(|| {
        let password = password();
        assert!(password.expose().is_empty(), "with {password:?} in hand");
    });
    let over_it = panic::catch_unwind(AssertUnwindSafe(|| store.unlock(&password()).unwrap()));
    assert!(while_typed.is_err() && over_it.is_err());
}

/// Holds the value as the real one does, and lets nothing through at the end.
struct Refuses(bool);

impl Clipboard for Refuses {
    fn put(&mut self, _: &Hidden) -> Result<(), SecretError> {
        if self.0 { Err(SecretError::Busy) } else { Ok(()) }
    }

    fn clear(&mut self, _: &Hidden) -> Result<(), SecretError> {
        Err(SecretError::Windows(5))
    }
}

/// Everything that the library can do and refuse, with each answer printed in every way.
fn all_of_it(folder: &Path) {
    let store = Store::at(folder).with_cost(Cost { memory: 64, rounds: 1, lanes: 1 });
    let project = Project { number: 1, folder: r"C:\Example".into() };
    let file = folder.join("secrets.desk");

    let one = store.add("Shop", &hidden(), vec![project.clone()], true).unwrap();
    println!("{store:?} {store:#?} {:#?}", store.list());
    println!("{:?} {:#?}", hidden(), store.value(one));
    let with_value = || Change { value: Some(hidden()), ..Change::default() };
    println!("{:#?}", with_value());
    println!("{:#?}", store.change(one, with_value()));

    let long = Hidden::new(VALUE.repeat(3000));
    // Made in one piece: a text that grows leaves its earlier pieces behind.
    let zero = Hidden::new([VALUE, "\0"].concat());
    let mut refused = vec![
        store.add("", &hidden(), vec![], false).unwrap_err(),
        store.add(&"n".repeat(500), &hidden(), vec![], false).unwrap_err(),
        store.add("shop", &hidden(), vec![], false).unwrap_err(),
        store.add("New", &long, vec![], false).unwrap_err(),
        store.add("New", &zero, vec![], false).unwrap_err(),
        store.change(99, with_value()).unwrap_err(),
        store.value(99).unwrap_err(),
    ];
    let good = fs::read(&file).unwrap();
    for bad in [&good[..good.len() / 2], b"project-desk-secrets 9\n", b"{}"] {
        fs::write(&file, bad).unwrap();
        refused.push(store.add("New", &hidden(), vec![], false).unwrap_err());
        refused.push(store.value(one).unwrap_err());
    }
    fs::write(&file, &good).unwrap();

    for busy in [false, true] {
        let copier = Copier::new(Refuses(busy), Duration::from_millis(20));
        let copied = copier.copy(one, store.value(one).unwrap());
        println!("{copier:?} {copied:?} {:?} {:?}", copier.holds(), copier.clear());
    }
    for e in &refused {
        println!("{e} {e:?} {e:#?}");
    }

    // A panic with the value in hand, and one over an answer that holds it.
    let while_held = panic::catch_unwind(AssertUnwindSafe(|| {
        let value = store.value(one).unwrap();
        assert!(value.expose().is_empty(), "with {value:?} in hand");
    }));
    let over_it = panic::catch_unwind(AssertUnwindSafe(|| store.value(one).unwrap_err()));
    assert!(while_held.is_err() && over_it.is_err());
    lock_and_all(&store, one);
    println!("all of it ran");
}

/// Does its work only in the run that the other test starts.
#[test]
fn the_run_that_is_looked_at() {
    if let Some(folder) = env::var_os(FOLDER) {
        all_of_it(Path::new(&folder));
        // The copier's thread lets its value go a moment after.
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(LET_GO_IN_CLEAR.load(Ordering::SeqCst), 0, "memory was given back unwiped");
    }
}

#[test]
fn the_value_is_nowhere() {
    let folder = tempdir().unwrap();
    let run = Command::new(env::current_exe().unwrap())
        .args(["--exact", "the_run_that_is_looked_at", "--nocapture", "--test-threads=1"])
        .env(FOLDER, folder.path())
        .env("RUST_BACKTRACE", "full")
        .output()
        .unwrap();
    let said = [run.stdout, run.stderr].concat();
    // Said without the output: it is what may hold the value.
    let leaks = forms().iter().filter(|form| holds(&said, form)).count();
    assert_eq!(leaks, 0, "the value or the password was printed");
    let text = String::from_utf8_lossy(&said);
    assert!(run.status.success() && text.contains("all of it ran"), "{text}");
    assert!(text.contains("Hidden(…)") && text.contains("panicked at"), "{text}");

    let files: Vec<_> = fs::read_dir(folder.path()).unwrap().map(|e| e.unwrap().path()).collect();
    assert!(files.len() >= 2);
    for file in files {
        let bytes = fs::read(&file).unwrap();
        let name = file.to_string_lossy().into_owned();
        for form in forms() {
            assert!(!holds(&bytes, &form) && !holds(name.as_bytes(), &form), "in {name}");
        }
        assert!(
            !holds(&bytes, b"Shop") && !holds(&bytes, b"Locked") && !holds(&bytes, b"Example"),
            "a name in {name}"
        );
    }
}

/// The look itself: it finds a value that is not wiped, so its silence above means something.
#[test]
fn the_look_into_memory_finds_what_is_not_wiped() {
    if env::var_os(FOLDER).is_some() {
        return;
    }
    let before = LET_GO_IN_CLEAR.load(Ordering::SeqCst);
    drop(std::hint::black_box(String::from(VALUE)));
    drop(std::hint::black_box(String::from(PASSWORD)));
    drop(std::hint::black_box(WIDE.to_vec()));
    assert!(LET_GO_IN_CLEAR.load(Ordering::SeqCst) >= before + 3);
}
