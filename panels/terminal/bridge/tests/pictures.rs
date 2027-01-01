//! The pasted pictures of a terminal, on a real disk, in a folder of these tests.

use desk_terminal::{LARGEST_PICTURE, MOST_PICTURES, PictureError, Pictures, remove_pictures};
use std::collections::HashSet;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nmade up";

/// An empty folder for one test, with a space and Cyrillic letters in its path.
fn pictures(name: &str) -> (Pictures, PathBuf) {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("снимки тук").join(name);
    let _ = fs::remove_dir_all(&folder);
    let inside = folder.clone();
    (Pictures::new(move |_| Some(inside.clone())), folder)
}

fn count(folder: &Path) -> usize {
    fs::read_dir(folder).map_or(0, |all| all.count())
}

#[test]
fn a_picture_becomes_a_file_with_its_own_kind() {
    let (pictures, folder) = pictures("kinds");
    let all: [(&[u8], &str); 5] = [
        (PNG, "png"),
        (b"\xff\xd8\xff\xe0 made up", "jpg"),
        (b"GIF89a made up", "gif"),
        (b"GIF87a made up", "gif"),
        (b"RIFF\x10\0\0\0WEBPVP8 ", "webp"),
    ];
    for (picture, kind) in all {
        let path = pictures.keep("project-17", picture).unwrap();
        assert!(path.is_absolute());
        assert_eq!(path.parent().unwrap(), folder);
        assert_eq!(path.extension().unwrap(), kind);
        assert_eq!(fs::read(path).unwrap(), picture);
    }
    assert_eq!(count(&folder), all.len(), "each has a file of its own");
}

#[test]
fn what_is_no_picture_is_not_written() {
    let (pictures, folder) = pictures("other");
    for other in [&b""[..], b"text", b"BM\x10\0\0\0", b"<svg/>", b"RIFF\x10\0\0\0WAVE", b"\x89PNG"]
    {
        assert!(matches!(pictures.keep("a", other), Err(PictureError::NotPicture)));
    }
    assert_eq!(count(&folder), 0);
}

#[test]
fn the_largest_goes_in_and_one_byte_more_does_not() {
    let (pictures, folder) = pictures("large");
    let mut picture = PNG.to_vec();
    picture.resize(LARGEST_PICTURE, 0);
    pictures.keep("a", &picture).unwrap();
    picture.push(0);
    assert!(matches!(pictures.keep("a", &picture), Err(PictureError::TooLarge)));
    assert_eq!(count(&folder), 1);
}

#[test]
fn a_place_has_a_limit_of_its_own_for_all_its_pictures() {
    let (pictures, folder) = pictures("full");
    let first = pictures.keep("a", PNG).unwrap();
    // As large as they may be together with one more, and then a byte larger.
    let most = MOST_PICTURES - PNG.len() as u64;
    File::options().write(true).open(&first).unwrap().set_len(most).unwrap();
    let second = pictures.keep("a", PNG).unwrap();
    assert!(matches!(pictures.keep("a", PNG), Err(PictureError::Full)));
    pictures.keep("b", PNG).unwrap();
    assert_eq!(count(&folder), 3);
    fs::remove_file(second).unwrap();
    pictures.keep("a", PNG).unwrap();
    pictures.forget("a").unwrap();
    pictures.keep("a", PNG).unwrap();
}

#[test]
fn each_place_has_its_own_and_none_leads_out_of_the_folder() {
    let (pictures, folder) = pictures("places");
    let places = [
        "a", "A", "_41", "..", r"..\..\a", "a/b", "a.1", "a.1.png", "con", "Щ", "a b", "O'x", "C:x",
    ];
    let mut names = HashSet::new();
    for place in places {
        let path = pictures.keep(place, PNG).unwrap();
        assert_eq!(path.parent().unwrap(), folder);
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        assert!(
            name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)),
            "{name} has a sign that a program can take for something else"
        );
        names.insert(name.split('.').next().unwrap().to_lowercase());
    }
    assert_eq!(names.len(), places.len());
    for (gone, place) in places.iter().enumerate() {
        pictures.forget(place).unwrap();
        assert_eq!(count(&folder), places.len() - gone - 1, "{place} takes only its own");
    }
    for bad in [String::new(), "x".repeat(300)] {
        assert!(matches!(pictures.keep(&bad, PNG), Err(PictureError::BadPlace)));
    }
}

#[test]
fn a_removal_takes_only_what_was_kept_here() {
    let (pictures, folder) = pictures("remove");
    pictures.forget("a").unwrap();
    remove_pictures(&folder).unwrap();
    pictures.keep("a", PNG).unwrap();
    pictures.keep("b", PNG).unwrap();
    let others =
        ["mine.png", "picture-a.png", "picture-a.x1.png", "picture-a.1.txt", "terminal-a.kept"];
    for other in others {
        fs::write(folder.join(other), "x").unwrap();
    }
    fs::create_dir(folder.join("picture-a.1.png")).unwrap();
    pictures.forget("a").unwrap();
    assert_eq!(count(&folder), others.len() + 2);
    remove_pictures(&folder).unwrap();
    assert_eq!(count(&folder), others.len() + 1);
    for other in others {
        fs::remove_file(folder.join(other)).unwrap();
    }
    fs::remove_dir(folder.join("picture-a.1.png")).unwrap();
    pictures.keep("a", PNG).unwrap();
    remove_pictures(&folder).unwrap();
    assert!(!folder.exists());
}

#[test]
fn a_place_without_a_folder_keeps_none() {
    let none = Pictures::new(|_| None);
    assert!(matches!(none.keep("a", PNG), Err(PictureError::NoFolder)));
    none.forget("a").unwrap();
}

#[test]
fn many_at_once_get_a_file_each() {
    let (pictures, folder) = pictures("many");
    let pictures = Arc::new(pictures);
    let all: Vec<_> = (0..8)
        .map(|_| {
            let pictures = Arc::clone(&pictures);
            std::thread::spawn(move || (0..10).for_each(|_| drop(pictures.keep("a", PNG).unwrap())))
        })
        .collect();
    all.into_iter().for_each(|one| one.join().unwrap());
    assert_eq!(count(&folder), 80);
}

#[test]
fn a_file_that_is_there_is_never_written_over() {
    let (pictures, folder) = pictures("taken");
    fs::create_dir_all(&folder).unwrap();
    let now = || SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();
    // Every name of two seconds to come is taken when the picture comes. On a busy computer the
    // time can pass before the files are there, or before the picture is: then once more, later.
    let mut later = 1000;
    let (taken, path) = loop {
        let from = now() + later;
        let taken: Vec<_> =
            (from..from + 2000).map(|n| folder.join(format!("picture-a.{n}.png"))).collect();
        taken.iter().for_each(|path| fs::write(path, "").unwrap());
        let in_time = now() < from + 50;
        while now() < from + 50 {
            std::thread::sleep(Duration::from_millis(10));
        }
        let path = pictures.keep("a", PNG).unwrap();
        if in_time && now() < from + 2000 {
            break (taken, path);
        }
        later *= 2;
        assert!(later < 64_000, "no picture came while its names were taken, in 6 rounds");
    };
    assert!(!taken.contains(&path));
    assert!(taken.iter().all(|path| fs::metadata(path).unwrap().len() == 0));
}
