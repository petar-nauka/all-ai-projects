//! The files of a task on the disk: how they are, and which were written meanwhile. They are only
//! read. The disk may be slow, so nothing here is called while the tasks are held.

use desk_tasks::{Checked, Content, FileState};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, File, Metadata};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// A task with more files than this is not followed.
pub const MOST_FILES: usize = 500;
/// A larger file is not read.
const LARGEST: u64 = 50 << 20;
/// How many names are looked at in the folders of a task, and how many are offered.
const MOST_SEEN: usize = 50_000;
const MOST_OFFERED: usize = 200;
/// What tools write in thousands, and nobody by hand.
const NOT_ENTERED: [&str; 3] = [".git", "node_modules", "target"];

/// What a file is now, beside how it was at the check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum How {
    Changed,
    Gone,
    /// It came into the list after the check.
    Added,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Changed {
    pub path: String,
    pub how: How,
    /// When it was last written or came to its place, in milliseconds since 1970.
    pub hour: Option<i64>,
}

/// What was changed after the last checks, and since the user last had the files before him.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Stale {
    pub files: Vec<Changed>,
    /// The checks, by their id, that are older than a change.
    pub checks: Vec<i64>,
    /// Others, that no check knows of: changed since the result was saved, or since his last press.
    pub since: Vec<Changed>,
}

impl Stale {
    /// All that the page shows him, and that a press of his speaks for.
    pub fn shown(&self) -> impl Iterator<Item = &Changed> {
        self.files.iter().chain(&self.since)
    }
}

/// Files that were written while the task was in work, nobody knows by whom.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Written {
    pub files: Vec<String>,
    /// There were more names than are looked at, or more files than are offered.
    pub more: bool,
}

/// What was read of the files after the commands before: a file with the same size and hour is not
/// read again after each command.
#[derive(Default)]
pub struct Known(HashMap<PathBuf, Content>);

impl Known {
    /// Of so many files; then it begins anew.
    const MOST: usize = 5000;

    /// As [`states`].
    pub fn states(&mut self, folder: &Path, files: &[String]) -> Vec<FileState> {
        if !folder.is_dir() {
            return states(folder, files);
        }
        if self.0.len() > Self::MOST {
            self.0.clear();
        }
        let mut is = |path: &String| {
            let place = folder.join(path);
            let known = self.0.get(&place).filter(|known| !is_unread(known));
            if let Some(known) = known.filter(|known| known.looks_same(&quick(folder, path))) {
                return known.clone();
            }
            let now = whole(folder, path);
            self.0.insert(place, now.clone());
            now
        };
        files.iter().map(|path| FileState { path: path.clone(), is: is(path) }).collect()
    }
}

/// The name of a place in the folder of a project, as a result names it; empty for the folder
/// itself. Nothing for one that is elsewhere. Only the words are compared.
pub fn inside(folder: &str, place: &str) -> Option<String> {
    let folder = parts(folder);
    let mut place = parts(place);
    if place.first().is_none_or(|first| !first.ends_with(':')) {
        return None;
    }
    if place.contains(&"..") {
        return None;
    }
    let same = |(a, b): (&&str, &&str)| a.to_lowercase() == b.to_lowercase();
    let is = place.len() >= folder.len() && folder.iter().zip(&place).all(same);
    is.then(|| place.split_off(folder.len()).join("/"))
}

fn parts(path: &str) -> Vec<&str> {
    let path = path.strip_prefix(r"\\?\").unwrap_or(path);
    path.split(['/', '\\']).filter(|part| !matches!(*part, "" | ".")).collect()
}

/// Every file of the list as it is now, with its content.
pub fn states(folder: &Path, files: &[String]) -> Vec<FileState> {
    let there = folder.is_dir();
    let is = |path: &String| if there { whole(folder, path) } else { Content::Unfollowed };
    files.iter().map(|path| FileState { path: path.clone(), is: is(path) }).collect()
}

/// Reads only the files whose hour is another one than at the check.
pub fn stale(folder: &Path, files: &[String], checked: &[Checked]) -> Stale {
    let mut stale = Stale::default();
    // On a disk that is not here now every file would be gone.
    if checked.is_empty() || !folder.is_dir() {
        return stale;
    }
    let then: Vec<(i64, HashMap<&str, &Content>)> = checked
        .iter()
        .map(|one| (one.check, one.files.iter().map(|f| (f.path.as_str(), &f.is)).collect()))
        .collect();
    for path in files {
        let mut now = quick(folder, path);
        let mut read = false;
        let mut how = None;
        for (check, then) in &then {
            let changed = match then.get(path.as_str()) {
                None => Some(How::Added),
                Some(then) => {
                    if !read && !then.looks_same(&now) && same_size(then, &now) {
                        (now, read) = (whole(folder, path), true);
                    }
                    let gone = now == Content::Gone;
                    (!then.is_same(&now)).then_some(if gone { How::Gone } else { How::Changed })
                }
            };
            if let Some(changed) = changed {
                // That it was changed says more than that it came later.
                how = how.filter(|h| *h != How::Added).or(Some(changed));
                if !stale.checks.contains(check) {
                    stale.checks.push(*check);
                }
            }
        }
        if let Some(how) = how {
            let hour = match now {
                Content::File { hour, born, .. } => Some(hour.max(born)),
                _ => None,
            };
            stale.files.push(Changed { path: path.clone(), how, hour });
        }
    }
    stale
}

/// `last`: the files as the user last had them before him.
pub fn since(folder: &Path, files: &[String], last: Vec<FileState>, stale: &Stale) -> Vec<Changed> {
    if last.is_empty() {
        return vec![];
    }
    let last = Checked { check: 0, files: last };
    let mut found = self::stale(folder, files, &[last]).files;
    found.retain(|one| stale.files.iter().all(|told| told.path != one.path));
    found
}

fn same_size(then: &Content, now: &Content) -> bool {
    match (then, now) {
        (Content::File { size, sum: Some(_), .. }, Content::File { size: now, .. }) => size == now,
        _ => false,
    }
}

/// Without opening it.
fn quick(folder: &Path, path: &str) -> Content {
    match fs::metadata(folder.join(path)) {
        Ok(data) if data.is_file() => {
            Content::File { size: data.len(), hour: hour(&data), born: born(&data), sum: None }
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Content::Gone,
        _ => Content::Unfollowed,
    }
}

fn whole(folder: &Path, path: &str) -> Content {
    // The hour first: what is written while it is read has a later one.
    let mut is = quick(folder, path);
    if let Content::File { size, sum, .. } = &mut is
        && *size <= LARGEST
        && !holds_keys(path)
    {
        *sum = sum_of(&folder.join(path));
    }
    is
}

fn sum_of(path: &Path) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut sum = Sha256::new();
    let mut part = vec![0; 64 << 10];
    loop {
        match file.read(&mut part) {
            Ok(0) => return Some(sum.finalize().iter().map(|b| format!("{b:02x}")).collect()),
            Ok(read) => sum.update(&part[..read]),
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
}

/// Keys and passwords: such a file is never opened here. The same rule as for the drafts, in
/// panels/files/bridge/src/files.rs.
pub fn holds_keys(path: &str) -> bool {
    let name = path.rsplit(['/', '\\']).next().unwrap_or_default().to_lowercase();
    (name == ".env" || name.starts_with(".env.")) && name != ".env.example"
}

/// Whether only its size and hour are known.
pub fn is_unread(is: &Content) -> bool {
    matches!(is, Content::File { sum: None, .. })
}

fn hour(data: &Metadata) -> i64 {
    data.modified().map_or(0, since_1970)
}

/// A copy keeps the hour of the writing and gets this one.
fn born(data: &Metadata) -> i64 {
    data.created().map_or(0, since_1970)
}

fn since_1970(at: SystemTime) -> i64 {
    at.duration_since(UNIX_EPOCH).map_or(0, |t| t.as_millis() as i64)
}

/// The names of tests, and of the settings of the tools that run them. What such a file says
/// decides what a command tries.
pub fn is_of_a_check(path: &str, command: &str) -> bool {
    const SETTINGS: &[&str] = &[
        "package.json",
        "cargo.toml",
        "build.rs",
        "pyproject.toml",
        "setup.cfg",
        "setup.py",
        "tox.ini",
        "pytest.ini",
        "conftest.py",
        "noxfile.py",
        "makefile",
        "justfile",
        "cmakelists.txt",
        "pom.xml",
        "build.gradle",
        "build.gradle.kts",
        "composer.json",
        "phpunit.xml",
        "gemfile",
        "rakefile",
        "deno.json",
    ];
    let path = path.to_lowercase().replace('\\', "/");
    let (folders, name) = path.rsplit_once('/').unwrap_or(("", &path));
    let is_test = |word: &str| matches!(word, "test" | "tests" | "spec" | "specs" | "e2e");
    let words = |text: &str| text.split(|c: char| !c.is_alphanumeric()).any(is_test);
    let config = name.contains(".config.") || name.starts_with("tsconfig");
    let named = command.to_lowercase().contains(name);
    SETTINGS.contains(&name) || config || named || words(name) || words(folders)
}

/// What was written since then, among the files and in the folders that the task may change.
pub fn written(folder: &Path, allowed: &[String], since: i64) -> Written {
    let mut found = Written::default();
    let mut left = MOST_SEEN;
    let mut folders = vec![];
    for name in allowed {
        let name = name.replace('\\', "/");
        let name = name.trim_start_matches("./").trim_end_matches('/');
        let name = if name == "." { "" } else { name };
        match fs::metadata(folder.join(name)) {
            Ok(data) if data.is_dir() => folders.push(name.to_owned()),
            Ok(data) if hour(&data).max(born(&data)) >= since => found.files.push(name.to_owned()),
            _ => {}
        }
    }
    while let Some(inside) = folders.pop() {
        let Ok(entries) = fs::read_dir(folder.join(&inside)) else { continue };
        for entry in entries.flatten() {
            if left == 0 {
                found.more = true;
                break;
            }
            left -= 1;
            let (Ok(name), Ok(kind)) = (entry.file_name().into_string(), entry.file_type()) else {
                continue;
            };
            let path = if inside.is_empty() { name.clone() } else { format!("{inside}/{name}") };
            // A link is neither: it may lead out of the project, or back to where it is.
            if kind.is_dir() {
                if !NOT_ENTERED.contains(&name.to_lowercase().as_str()) {
                    folders.push(path);
                }
            } else if kind.is_file()
                && entry.metadata().is_ok_and(|data| hour(&data).max(born(&data)) >= since)
            {
                found.files.push(path);
            }
        }
    }
    found.files.sort();
    found.files.dedup();
    found.more |= found.files.len() > MOST_OFFERED;
    found.files.truncate(MOST_OFFERED);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_that_decide_what_a_check_tries() {
        for path in [
            "package.json",
            "app/Cargo.toml",
            "vite.config.ts",
            "src/a.test.ts",
            "tests/едно.rs",
            r"src\__tests__\a.js",
            "test_a.py",
            "tsconfig.json",
            "scripts/check.mjs",
        ] {
            assert!(is_of_a_check(path, "node scripts/check.mjs"), "{path}");
        }
        for path in ["src/a.rs", "src/latest.ts", "contest/a.md", "README.md", "scripts/b.mjs"] {
            assert!(!is_of_a_check(path, "node scripts/check.mjs"), "{path}");
        }
    }

    #[test]
    fn a_place_in_a_project_has_the_name_of_the_result() {
        let folder = r"\\?\C:\Проекти\Каталог";
        for (place, name) in [
            (r"C:\Проекти\Каталог\src\a.rs", Some("src/a.rs")),
            ("c:/ПРОЕКТИ/каталог/./src//Ѝ.md", Some("src/Ѝ.md")),
            (r"C:\Проекти\Каталог\", Some("")),
            (r"C:\Проекти\Каталог 2\a.rs", None),
            (r"C:\Проекти\Каталог\..\a.rs", None),
            (r"D:\Проекти\Каталог\a.rs", None),
            ("src/a.rs", None),
            ("/c/Проекти/Каталог/a.rs", None),
            ("", None),
        ] {
            assert_eq!(inside(folder, place).as_deref(), name, "{place}");
        }
    }
}
