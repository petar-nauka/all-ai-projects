//! Pictures are given as bytes, by what is in the file and never by its name.
use desk_files::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nthe rest";
const LIMIT: u64 = 1000;

/// A root `Проект`, with a picture beside it that is outside.
fn place() -> (tempfile::TempDir, PathBuf, Root) {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("Проект");
    fs::create_dir(&dir).unwrap();
    fs::write(temp.path().join("чужда.png"), PNG).unwrap();
    let root = Root::open(&dir).unwrap();
    (temp, dir, root)
}

fn picture(root: &Root, path: &str) -> Result<Vec<u8>, FileError> {
    root.picture(Path::new(path), LIMIT)
}

#[test]
fn the_four_kinds_are_given_whole_whatever_the_name_says() {
    let (_temp, dir, root) = place();
    fs::create_dir(dir.join("Снимки")).unwrap();
    let webp: &[u8] = b"RIFF\x10\0\0\0WEBPVP8 ";
    for bytes in [PNG, b"\xff\xd8\xff\xe0 jpeg", b"GIF87a..", b"GIF89a..", webp] {
        for name in ["Снимки/изгрев №1.png", "Снимки/без разширение"]
        {
            fs::write(dir.join(name), bytes).unwrap();
            assert_eq!(picture(&root, name).unwrap(), bytes, "{name}");
        }
    }
}

#[test]
fn another_kind_is_refused_whatever_the_name_says() {
    let (_temp, dir, root) = place();
    let others: [&[u8]; 9] = [
        b"<svg xmlns='http://www.w3.org/2000/svg'><script>alert(1)</script></svg>",
        b"\xef\xbb\xbf<?xml version='1.0'?><svg/>",
        b"<html><script>alert(1)</script></html>",
        b"RIFF\x10\0\0\0WAVEfmt ",
        b"BM a bitmap",
        b"\0\0\x01\0 an icon",
        b"\x89PNG",
        b"GIF",
        b"",
    ];
    for bytes in others {
        for name in ["картина.svg", "картина.png"] {
            fs::write(dir.join(name), bytes).unwrap();
            let given = picture(&root, name);
            assert!(matches!(given, Err(FileError::NotAPicture)), "{bytes:?}: {given:?}");
        }
    }
}

#[test]
fn a_picture_over_the_limit_is_refused() {
    let (_temp, dir, root) = place();
    let mut bytes = PNG.to_vec();
    bytes.resize(LIMIT as usize, 0);
    fs::write(dir.join("а.png"), &bytes).unwrap();
    assert_eq!(picture(&root, "а.png").unwrap().len() as u64, LIMIT);
    bytes.push(0);
    fs::write(dir.join("а.png"), &bytes).unwrap();
    assert!(matches!(picture(&root, "а.png"), Err(FileError::TooLarge)));
}

#[test]
fn a_picture_outside_the_root_is_refused() {
    let (temp, dir, root) = place();
    let outside = temp.path().join("чужда.png");
    for path in ["../чужда.png", r"..\чужда.png", outside.to_str().unwrap()] {
        assert!(matches!(picture(&root, path), Err(FileError::OutsideRoot)), "{path}");
    }
    let away = temp.path().join("Навън");
    fs::create_dir(&away).unwrap();
    fs::write(away.join("а.png"), PNG).unwrap();
    let made = Command::new("cmd")
        .args(["/d", "/c", "mklink", "/J"])
        .args([dir.join("Навън"), away])
        .output()
        .unwrap();
    assert!(made.status.success(), "the junction was not made");
    assert!(matches!(picture(&root, "Навън/а.png"), Err(FileError::OutsideRoot)));
}

#[test]
fn what_is_not_a_file_is_refused() {
    let (_temp, dir, root) = place();
    fs::create_dir(dir.join("папка.png")).unwrap();
    assert!(matches!(picture(&root, "папка.png"), Err(FileError::NotAFile)));
    assert!(matches!(picture(&root, "няма.png"), Err(FileError::NotFound)));
}

#[test]
fn bmp_ico_and_avif_are_given_too() {
    let (_temp, dir, root) = place();
    let kinds: [&[u8]; 4] = [
        b"BM\x46\0\0\0\0\0\0\0\x36\0\0\0",
        b"\0\0\x01\0\x01\0\x10\x10\0\0\x01\0\x20\0",
        b"\0\0\0\x20ftypavif\0\0",
        b"\0\0\0\x20ftypavis\0\0",
    ];
    for bytes in kinds {
        fs::write(dir.join("а"), bytes).unwrap();
        assert_eq!(picture(&root, "а").unwrap(), bytes);
    }
    // What only begins alike: a text, a cursor, a film.
    let others: [&[u8]; 4] = [
        b"BMW is a car and no bitmap",
        b"\0\0\x02\0\x01\0\x10\x10\0\0\x01\0",
        b"\0\0\0\x20ftypisom\0\0",
        b"\0\0\x01\0\x01\0\x10\x10\0\0\x09\0",
    ];
    for bytes in others {
        fs::write(dir.join("а"), bytes).unwrap();
        assert!(matches!(picture(&root, "а"), Err(FileError::NotAPicture)), "{bytes:?}");
    }
}

#[test]
fn what_a_file_is_can_be_asked_without_reading_it_whole() {
    let (_temp, dir, root) = place();
    let mut bytes = PNG.to_vec();
    bytes.resize(LIMIT as usize * 9, 0);
    fs::write(dir.join("а.png"), &bytes).unwrap();
    let about = root.about(Path::new("а.png")).unwrap();
    assert_eq!((about.picture, about.stamp.size), (true, LIMIT * 9));
    let seen = root.view(Path::new("а.png"), Encoding::Utf8, 1).unwrap().stamp;
    assert_eq!(about.stamp, seen, "the same as watching sees");
    fs::write(dir.join("а.png"), "текст").unwrap();
    assert!(!root.about(Path::new("а.png")).unwrap().picture);
    fs::write(dir.join("празен.png"), "").unwrap();
    assert!(!root.about(Path::new("празен.png")).unwrap().picture);
    assert!(matches!(root.about(Path::new("../чужда.png")), Err(FileError::OutsideRoot)));
    assert!(matches!(root.about(Path::new("няма.png")), Err(FileError::NotFound)));
}

#[test]
fn the_real_path_is_written_as_other_programs_write_it() {
    let (temp, dir, root) = place();
    fs::create_dir(dir.join("Статии")).unwrap();
    fs::write(dir.join("Статии/стр №1.html"), "а").unwrap();
    let real = root.real_file(Path::new("Статии/стр №1.html")).unwrap();
    assert!(real.ends_with(r"Проект\Статии\стр №1.html"), "{real:?}");
    assert!(!real.to_str().unwrap().starts_with(r"\\?\"), "{real:?}");
    assert_eq!(fs::read_to_string(real).unwrap(), "а");
    let outside = temp.path().join("чужда.png");
    for path in ["../чужда.png", outside.to_str().unwrap()] {
        assert!(matches!(root.real_file(Path::new(path)), Err(FileError::OutsideRoot)), "{path}");
    }
    assert!(matches!(root.real_file(Path::new("Статии")), Err(FileError::NotAFile)));
}
