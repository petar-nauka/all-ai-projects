use desk_files::*;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

struct Place {
    _temp: TempDir,
    dir: PathBuf,
    root: Root,
}

fn place() -> Place {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("Проект");
    fs::create_dir_all(dir.join("Статии/Вътре")).unwrap();
    fs::write(dir.join("Статии/а.md"), "едно").unwrap();
    let root = Root::open(&dir).unwrap();
    Place { _temp: temp, dir, root }
}

fn folder(p: &Place, path: &str) -> Watched {
    let seen = p.root.list(Path::new(path)).unwrap().stamp();
    Watched { path: path.into(), seen: Some(seen) }
}

fn version(p: &Place, path: &str) -> Version {
    match p.root.read(Path::new(path), 1000).unwrap() {
        Opened::Text(t) => t.version,
        other => panic!("{other:?}"),
    }
}

fn file(p: &Place, path: &str) -> Watched {
    Watched { path: path.into(), seen: Some(version(p, path).stamp()) }
}

fn change(path: &str, gone: bool) -> Vec<(PathBuf, bool)> {
    vec![(path.into(), gone)]
}

fn look(watch: &mut Watch) -> Vec<(PathBuf, bool)> {
    watch.look().into_iter().map(|c| (c.path, c.now.is_none())).collect()
}

/// The clock of the disk has steps; a change in the same step could look the same.
fn later() {
    std::thread::sleep(std::time::Duration::from_millis(20));
}

#[test]
fn what_is_made_renamed_or_removed_in_a_folder_is_told_once() {
    let p = place();
    let mut watch = p.root.watch(vec![folder(&p, ""), folder(&p, "Статии")]).unwrap();
    assert_eq!(look(&mut watch), []);
    let inside = p.dir.join("Статии");
    let steps: [&dyn Fn(); 5] = [
        &|| fs::write(inside.join("нов.md"), "").unwrap(),
        &|| fs::rename(inside.join("нов.md"), inside.join("друг.md")).unwrap(),
        &|| fs::remove_file(inside.join("друг.md")).unwrap(),
        &|| fs::create_dir(inside.join("Нова")).unwrap(),
        &|| (0..500).for_each(|i| fs::write(inside.join(format!("{i}.md")), "").unwrap()),
    ];
    for step in steps {
        later();
        step();
        assert_eq!(look(&mut watch), change("Статии", false));
        assert_eq!(look(&mut watch), []);
    }
}

#[test]
fn a_folder_that_is_not_open_is_not_looked_at() {
    let p = place();
    let mut watch = p.root.watch(vec![folder(&p, ""), folder(&p, "Статии")]).unwrap();
    later();
    fs::write(p.dir.join("Статии/Вътре/нов.md"), "").unwrap();
    assert_eq!(look(&mut watch), []);
}

#[test]
fn a_file_with_another_text_is_told() {
    let p = place();
    let mut watch = p.root.watch(vec![file(&p, "Статии/а.md")]).unwrap();
    assert_eq!(look(&mut watch), []);
    later();
    fs::write(p.dir.join("Статии/а.md"), "двеe").unwrap();
    let now = version(&p, "Статии/а.md").stamp();
    assert_eq!(watch.look(), [Change { path: "Статии/а.md".into(), now: Some(now) }]);
    assert_eq!(watch.look(), []);
}

#[test]
fn a_change_between_the_reading_and_the_watching_is_not_lost() {
    let p = place();
    let what = vec![folder(&p, "Статии"), file(&p, "Статии/а.md")];
    later();
    fs::write(p.dir.join("Статии/нов.md"), "").unwrap();
    fs::write(p.dir.join("Статии/а.md"), "друго").unwrap();
    assert_eq!(p.root.watch(what).unwrap().look().len(), 2);
}

#[test]
fn the_own_save_is_no_change_of_the_file() {
    let p = place();
    let read = version(&p, "Статии/а.md");
    let saved = p.root.save(Path::new("Статии/а.md"), &read, "мое").unwrap();
    let new = p.root.create_text(Path::new("нов.md"), "мое", false, LineEndings::Lf).unwrap();
    let what = [("Статии/а.md", saved), ("нов.md", new)]
        .map(|(path, v)| Watched { path: path.into(), seen: Some(v.stamp()) });
    assert_eq!(p.root.watch(what.into()).unwrap().look(), []);
}

/// A program often saves by removing the old file and giving its name to a new one.
#[test]
fn a_file_is_gone_only_when_it_is_missing_twice() {
    let p = place();
    let path = p.dir.join("Статии/а.md");
    let mut watch = p.root.watch(vec![file(&p, "Статии/а.md")]).unwrap();
    fs::remove_file(&path).unwrap();
    assert_eq!(look(&mut watch), []);
    later();
    fs::write(&path, "нов").unwrap();
    assert_eq!(look(&mut watch), change("Статии/а.md", false));

    fs::remove_file(&path).unwrap();
    assert_eq!(look(&mut watch), []);
    assert_eq!(look(&mut watch), change("Статии/а.md", true));
    assert_eq!(look(&mut watch), []);
    fs::write(&path, "пак").unwrap();
    assert_eq!(look(&mut watch), change("Статии/а.md", false), "it is back");
}

#[test]
fn a_folder_that_is_gone_is_told_with_what_was_in_it() {
    let p = place();
    let what = vec![folder(&p, "Статии"), file(&p, "Статии/а.md")];
    let mut watch = p.root.watch(what).unwrap();
    fs::rename(p.dir.join("Статии"), p.dir.join("Архив")).unwrap();
    watch.look();
    let gone = look(&mut watch);
    assert_eq!(gone, [change("Статии", true), change("Статии/а.md", true)].concat());
}

/// The usual way to watch in Windows keeps the folder open, and then no program can rename
/// the folder above it.
#[test]
fn watching_stands_in_the_way_of_nobody() {
    let p = place();
    let what = vec![folder(&p, "Статии/Вътре"), file(&p, "Статии/а.md")];
    let mut watch = p.root.watch(what).unwrap();
    watch.look();
    fs::rename(p.dir.join("Статии"), p.dir.join("Архив")).unwrap();
    fs::remove_dir(p.dir.join("Архив/Вътре")).unwrap();
}

#[test]
fn what_leaves_the_root_is_not_watched() {
    let p = place();
    for path in ["../чужд.md", r"C:\Windows"] {
        let what = vec![Watched { path: path.into(), seen: None }];
        assert!(matches!(p.root.watch(what), Err(FileError::OutsideRoot)), "{path}");
    }
}

/// Whoever looks again at a folder does so also in the middle of a save. The file that a save
/// writes first is not for people to see.
#[test]
fn the_temporary_file_of_a_save_is_never_seen() {
    let p = place();
    let done = std::sync::atomic::AtomicBool::new(false);
    let never = std::sync::atomic::AtomicBool::new(false);
    let search = Search { words: ".tmp", skip: &[], portion: 100 };
    let seen = std::thread::scope(|s| {
        s.spawn(|| {
            let path = Path::new("Статии/а.md");
            let mut read = version(&p, "Статии/а.md");
            for i in 0..150 {
                read = p.root.save(path, &read, &format!("{i}")).unwrap();
            }
            done.store(true, std::sync::atomic::Ordering::Relaxed);
        });
        let mut seen = vec![];
        while !done.load(std::sync::atomic::Ordering::Relaxed) {
            let level = p.root.list(Path::new("Статии")).unwrap();
            assert_eq!(level.len(), 2, "the file itself is there in every moment");
            seen.extend(level.portion(0, 100).iter().map(|e| e.name.clone()));
            let found = |part: Vec<Found>| seen.extend(part.into_iter().map(|f| f.path.into()));
            p.root.search(&search, &never, found).unwrap();
        }
        seen
    });
    let mut strange: Vec<_> = seen.iter().filter(|n| *n != "а.md" && *n != "Вътре").collect();
    strange.dedup();
    assert!(strange.is_empty(), "{} of {}: {:?}", strange.len(), seen.len(), strange.last());
    // One that a program left behind when it was stopped is shown.
    fs::write(p.dir.join(".desk-1-0.tmp"), "").unwrap();
    assert_eq!(p.root.list(Path::new("")).unwrap().len(), 2);
}
