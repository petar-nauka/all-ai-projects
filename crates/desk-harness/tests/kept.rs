use desk_harness::{FILE, Fault, Level, Offers, Pressed, Put, is_python};
use std::ffi::OsString;
use std::fs;
use tempfile::tempdir;

#[test]
fn not_now_holds_until_the_next_start_and_the_second_one_for_good() {
    let data = tempdir().unwrap();
    let first = Offers::new(data.path());
    assert!(first.asks().unwrap().is_empty());
    assert!(!data.path().join(FILE).exists());
    first.added(7).unwrap();
    first.added(8).unwrap();
    assert_eq!(first.asks().unwrap(), [7, 8]);
    first.not_now(7).unwrap();
    first.not_now(7).unwrap();
    assert_eq!(first.asks().unwrap(), [8]);
    let second = Offers::new(data.path());
    assert_eq!(second.asks().unwrap(), [7, 8], "it comes back once more");
    second.not_now(7).unwrap();
    assert_eq!(Offers::new(data.path()).asks().unwrap(), [8]);
}

#[test]
fn never_for_one_and_never_for_any() {
    let data = tempdir().unwrap();
    let offers = Offers::new(data.path());
    offers.added(1).unwrap();
    offers.added(2).unwrap();
    offers.never(1).unwrap();
    assert_eq!(Offers::new(data.path()).asks().unwrap(), [2]);
    offers.never_any().unwrap();
    offers.added(3).unwrap();
    assert!(Offers::new(data.path()).asks().unwrap().is_empty());
}

#[test]
fn what_a_press_made_is_there_after_a_restart_and_goes_with_the_project() {
    let data = tempdir().unwrap();
    let offers = Offers::new(data.path());
    let files = vec![Put { path: "AGENTS.md".into(), sum: "00".into() }];
    let pressed = Pressed { level: Level::Small, files, folders: vec!["checks".into()] };
    offers.added(1).unwrap();
    offers.pressed(1, &pressed).unwrap();
    let offers = Offers::new(data.path());
    assert_eq!(offers.made(1).unwrap().as_ref(), Some(&pressed));
    offers.put_back(1, None).unwrap();
    assert_eq!(offers.made(1).unwrap(), None);
    offers.put_back(1, Some(pressed)).unwrap();
    offers.without_project(1).unwrap();
    assert_eq!((offers.made(1).unwrap(), offers.asks().unwrap()), (None, vec![]));
}

#[test]
fn a_file_that_does_not_open_is_not_written_over() {
    for (text, fault) in [("{", Fault::Damaged), (r#"{"form":2}"#, Fault::Newer)] {
        let data = tempdir().unwrap();
        fs::write(data.path().join(FILE), text).unwrap();
        let offers = Offers::new(data.path());
        assert_eq!(offers.asks(), Err(fault.clone()));
        assert_eq!(offers.added(1), Err(fault));
        assert_eq!(fs::read_to_string(data.path().join(FILE)).unwrap(), text);
    }
}

#[test]
fn a_python_that_only_opens_the_store_is_none() {
    let dir = tempdir().unwrap();
    let make = |path: &str| {
        let file = dir.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "").unwrap();
    };
    make("WindowsApps/python.exe");
    make("празна/друго.exe");
    make("Python311/python.exe");
    let of = |names: &[&str]| -> OsString {
        std::env::join_paths(names.iter().map(|name| dir.path().join(name))).unwrap()
    };
    assert!(!is_python(&of(&["WindowsApps", "празна", "няма"])));
    assert!(is_python(&of(&["WindowsApps", "Python311"])));
    make("WindowsApps/PythonSoftwareFoundation.Python.3.13_x/python.exe");
    assert!(is_python(&of(&["WindowsApps"])));
    assert!(!is_python(".".as_ref()), "only a whole path");
}
