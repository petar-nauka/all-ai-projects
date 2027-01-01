//! The files of the project for a message: a list by letters, and the text in which each stands
//! as `@` and its path. Which files may be named at all is the rule of `desk_talk::files`.

use desk_talk::{Named, Search, files};
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// So many are given at once.
const MOST: usize = 50;
/// A project can be larger than anybody waits for: then what was found until now is given, and
/// that there can be more.
const LONGEST: Duration = Duration::from_millis(1_500);
const ENTRIES: usize = 200_000;
/// What others made. It is looked through after everything else, and stands last.
const MADE: [&str; 7] = ["node_modules", "target", "dist", "build", ".venv", "venv", "__pycache__"];

/// The files of this project whose path holds the letters, the nearest first. No link is
/// followed, and nothing is opened.
pub(crate) fn find(project: &Path, letters: &str) -> Search {
    let letters = letters.trim().replace('\\', "/").to_lowercase();
    if letters.is_empty() {
        return Search::default();
    }
    let end = Instant::now() + LONGEST;
    let (mut now, mut later) = (VecDeque::from([(PathBuf::new(), 0)]), VecDeque::new());
    let (mut found, mut seen, mut whole) = (vec![], 0, true);
    'all: while let Some((folder, depth)) = now.pop_front().or_else(|| later.pop_front()) {
        let made =
            folder.components().any(|part| MADE.iter().any(|made| part.as_os_str() == *made));
        for one in fs::read_dir(project.join(&folder)).into_iter().flatten().flatten() {
            seen += 1;
            if seen > ENTRIES || Instant::now() > end {
                whole = false;
                break 'all;
            }
            let (Ok(kind), Ok(name)) = (one.file_type(), one.file_name().into_string()) else {
                continue;
            };
            let path = folder.join(&name);
            if kind.is_dir() {
                match &*name {
                    ".git" => {}
                    name if MADE.contains(&name) => later.push_back((path, depth + 1)),
                    _ if made => later.push_back((path, depth + 1)),
                    _ => now.push_back((path, depth + 1)),
                }
            } else if kind.is_file() {
                let name = name.to_lowercase();
                let within = path.to_string_lossy().replace('\\', "/").to_lowercase();
                let how = if name.starts_with(&letters) {
                    0
                } else if name.contains(&letters) {
                    1
                } else if within.contains(&letters) {
                    2
                } else {
                    continue;
                };
                found.push(((made, how, depth, within), path));
            }
        }
    }
    found.sort();
    let all = files::offered(project, found.iter().map(|(_, path)| &**path).take(4 * MOST), false);
    let more = !whole || all.files.len() > MOST || found.len() > 4 * MOST;
    Search { files: all.files.into_iter().take(MOST).collect(), more }
}

/// The text for Claude Code: each `@name` becomes `@` and the path in the project, with `/`.
/// DOCUMENTED: `common-workflows`, "Reference files and directories", read on 2026-12-29. **How a
/// path with a blank is written no page says:** in quotes, as here, is UNVERIFIED. What stands
/// beside a path is parted from it by a blank, so that it is not taken for a part of it. `None`:
/// the names do not stand where the page says.
pub(crate) fn with_paths(text: &str, files: &[Named]) -> Option<String> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let (mut out, mut from) = (String::with_capacity(text.len()), 0);
    for file in files {
        let name: Vec<u16> = format!("@{}", file.name).encode_utf16().collect();
        let to = file.at.checked_add(name.len())?;
        if file.at < from || units.get(file.at..to)? != name {
            return None;
        }
        out += &String::from_utf16(&units[from..file.at]).ok()?;
        if out.chars().last().is_some_and(|c| !c.is_whitespace()) {
            out.push(' ');
        }
        let path = file.path.replace('\\', "/");
        let plain = |c: char| c.is_alphanumeric() || "/._-".contains(c);
        out += &if path.chars().all(plain) { format!("@{path}") } else { format!("@\"{path}\"") };
        let blank = |unit: &u16| char::from_u32((*unit).into()).is_some_and(char::is_whitespace);
        if units.get(to).is_some_and(|unit| !blank(unit)) {
            out.push(' ');
        }
        from = to;
    }
    Some(out + &String::from_utf16(&units[from..]).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_stands_where_the_name_stood_and_apart_from_its_neighbours() {
        let named = |at, name: &str, path: &str| Named { at, name: name.into(), path: path.into() };
        for (text, files, wanted) in [
            ("@a.md", vec![named(0, "a.md", "б/a.md")], "@б/a.md"),
            ("🙂 (@a.md).", vec![named(4, "a.md", "a.md")], "🙂 ( @a.md )."),
            ("@a.md\nи @a.md", vec![named(0, "a.md", "a.md")], "@a.md\nи @a.md"),
            ("@a b", vec![named(0, "a b", "x/a b")], "@\"x/a b\""),
        ] {
            assert_eq!(with_paths(text, &files).as_deref(), Some(wanted));
        }
        assert_eq!(with_paths("виж @a.md", &[named(3, "a.md", "a.md")]), None);
        assert_eq!(with_paths("a", &[named(9, "a.md", "a.md")]), None);
    }

    #[test]
    fn a_link_is_not_followed_and_many_are_told_as_more() {
        let place = tempfile::tempdir().unwrap();
        let (project, other) = (place.path().join("п"), place.path().join("друго"));
        fs::create_dir_all(&project).unwrap();
        fs::create_dir_all(&other).unwrap();
        fs::write(other.join("тайна.md"), "").unwrap();
        // A junction needs no rights of an administrator.
        let made = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([project.join("връзка"), other])
            .output()
            .unwrap();
        assert!(made.status.success());
        assert_eq!(find(&project, "тайна").files, []);
        for n in 0..=MOST {
            fs::write(project.join(format!("бележка {n}.md")), "").unwrap();
        }
        let many = find(&project, "бележка");
        assert_eq!((many.files.len(), many.more), (MOST, true));
        assert_eq!(find(&project, " "), Search::default());
    }
}
