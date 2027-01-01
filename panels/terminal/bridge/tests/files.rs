//! Which path of a text in a terminal is a file of its folder, on a real disk, in a folder of
//! these tests.

use desk_terminal::{Found, find_file};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A project with a space and Cyrillic letters in its path, and a folder beside it.
fn project(name: &str) -> PathBuf {
    let all = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("files").join(name);
    // A link inside is removed as a link: what it leads to stays.
    let _ = fs::remove_dir_all(&all);
    let folder = all.join("Моят проект");
    for (file, text) in [
        ("README.md", "a"),
        ("src/App.svelte", "b"),
        ("Нова папка/бележки 1.md", "c"),
        ("../beside/secret.txt", "d"),
        ("../Моят проект 2/other.txt", "e"),
    ] {
        let path = folder.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    folder
}

fn one(folder: &Path, path: &str) -> Option<String> {
    find_file(folder, &[path.into()]).map(|found| {
        assert_eq!(found.at, 0);
        assert!(fs::metadata(&found.whole).unwrap().is_file(), "{}", found.whole);
        found.path
    })
}

fn junction(at: &Path, to: &Path) {
    let made = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(at).arg(to).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
}

#[test]
fn a_file_is_found_from_the_folder_and_from_the_root_of_the_disk() {
    let folder = project("found");
    let root = folder.to_str().unwrap();
    for (path, is) in [
        ("README.md".into(), "README.md"),
        ("src/App.svelte".into(), "src/App.svelte"),
        (r"src\App.svelte".into(), "src/App.svelte"),
        (r".\src/.\App.svelte".into(), "src/App.svelte"),
        ("src/../README.md".into(), "README.md"),
        ("Нова папка/бележки 1.md".into(), "Нова папка/бележки 1.md"),
        (format!(r"{root}\README.md"), "README.md"),
        (format!("{}/src/App.svelte", root.replace('\\', "/")), "src/App.svelte"),
        (format!(r"{}\readme.MD", root.to_uppercase()), "readme.MD"),
        (r"..\Моят проект\README.md".into(), "README.md"),
        // Without its letter a path from the root is on the disk of the folder.
        (format!(r"{}\README.md", &root[2..]), "README.md"),
    ] {
        assert_eq!(one(&folder, &path).as_deref(), Some(is), "{path}");
    }
}

#[test]
fn the_first_that_is_a_file_is_the_answer() {
    let folder = project("first");
    let asked = ["src", "няма.md", "README.md", "src/App.svelte"].map(String::from);
    let found = find_file(&folder, &asked);
    let whole = folder.join("README.md").to_str().unwrap().to_owned();
    assert_eq!(found, Some(Found { at: 2, path: "README.md".into(), whole }));
    assert_eq!(find_file(&folder, &[]), None);
}

#[test]
fn what_is_no_file_of_the_folder_is_not_found() {
    let folder = project("out");
    let beside = folder.parent().unwrap().to_str().unwrap().to_owned();
    for path in [
        "".into(),
        ".".into(),
        "src".into(),
        "src/".into(),
        "няма.md".into(),
        "README.md/x".into(),
        "../beside/secret.txt".into(),
        "src/../../beside/secret.txt".into(),
        format!(r"{beside}\beside\secret.txt"),
        // Another folder whose name only begins in the same way.
        format!(r"{beside}\Моят проект 2\other.txt"),
        r"C:\Windows\win.ini".into(),
        r"\Windows\win.ini".into(),
        "/Windows/win.ini".into(),
    ] {
        assert_eq!(one(&folder, &path), None, "{path}");
    }
}

/// A name of another computer would be asked over the network, with the name of the user.
#[test]
fn no_other_computer_and_no_device_is_asked() {
    let folder = project("names");
    let root = folder.to_str().unwrap();
    for path in [
        r"\\localhost\c$\Windows\win.ini".into(),
        "//localhost/c$/Windows/win.ini".into(),
        format!(r"\\?\{root}\README.md"),
        format!(r"\\.\{root}\README.md"),
        "README.md:stream".into(),
        "README.md::$DATA".into(),
        "C:README.md".into(),
        "NUL".into(),
        "src/con.txt".into(),
        "README.md.".into(),
        "README.md ".into(),
        "READ*.md".into(),
        "README.md\0".into(),
        "README\u{202e}.md".into(),
    ] {
        assert_eq!(one(&folder, &path), None, "{path:?}");
    }
}

#[test]
fn a_link_that_stays_inside_is_followed_and_one_that_leads_out_is_not() {
    let folder = project("links");
    let out = folder.parent().unwrap().join("beside");
    junction(&folder.join("inner"), &folder.join("src"));
    junction(&folder.join("outer"), &out);
    junction(&folder.join("around"), &folder.join("inner"));
    junction(&folder.join("circle"), &folder.join("circle 2"));
    junction(&folder.join("circle 2"), &folder.join("circle"));
    assert_eq!(one(&folder, "inner/App.svelte").as_deref(), Some("inner/App.svelte"));
    assert_eq!(one(&folder, "around/App.svelte").as_deref(), Some("around/App.svelte"));
    assert!(fs::metadata(folder.join("outer/secret.txt")).unwrap().is_file(), "it is there");
    assert_eq!(one(&folder, "outer/secret.txt"), None);
    assert_eq!(one(&folder, "circle/secret.txt"), None);
}

/// The folder of the terminal can be a link itself; a program can write either of its paths.
#[test]
fn the_folder_can_be_reached_through_a_link() {
    let folder = project("through");
    let link = folder.parent().unwrap().join("link");
    junction(&link, &folder);
    for from in [&folder, &link] {
        let path = format!(r"{}\src\App.svelte", from.display());
        assert_eq!(one(&link, &path).as_deref(), Some("src/App.svelte"), "{path}");
    }
    assert_eq!(one(&link, "../beside/secret.txt"), None);
}

/// Without the right to make one, Windows refuses: the test says so and does nothing.
#[test]
fn a_link_of_a_single_file_is_held_to_the_same() {
    let folder = project("single");
    let make = |name: &str, to: &str| std::os::windows::fs::symlink_file(to, folder.join(name));
    if let Err(e) = make("out.txt", r"..\beside\secret.txt") {
        println!("not tried: {e}");
        return;
    }
    make("in.txt", r"src\App.svelte").unwrap();
    assert_eq!(one(&folder, "out.txt"), None);
    assert_eq!(one(&folder, "in.txt").as_deref(), Some("in.txt"));
}
