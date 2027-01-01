//! What a `.gitignore` keeps out of Git, and what the settings of Git in a project would start, as far
//! as this library asks. Git is not started.

use std::fs;
use std::path::{Path, PathBuf};

/// More of a project is not looked through.
const MOST: usize = 20_000;
/// The settings of a project are far smaller.
const LARGEST: u64 = 1024 * 1024;

const YES: [&str; 4] = ["true", "yes", "on", "1"];
const NO: [&str; 5] = ["false", "no", "off", "0", ""];

/// Whether these lines keep a `.env` in the folder of the project out of Git. As in Git the last line that speaks
/// of it holds. What is not read here, such as `[a-z]`, counts for nothing when it keeps out, and counts when it
/// lets in: the worst is a word too much.
pub fn keeps_env(text: &str) -> bool {
    let mut keeps = false;
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.trim_end_matches(' ');
        let (lets_in, name) = match line.strip_prefix('!') {
            Some(name) => (true, name),
            None => (false, line),
        };
        // Of the folder of the project itself: `/.env` and `**/.env` say the same there.
        let name = name.strip_prefix('/').unwrap_or(name);
        let name = name.strip_prefix("**/").unwrap_or(name).to_lowercase();
        // `.env/` speaks only of a folder.
        if name.is_empty() || line.starts_with('#') || name.contains('/') {
            continue;
        }
        if name.contains(['[', '\\']) {
            keeps &= !lets_in;
        } else if is_like(name.as_bytes(), b".env") {
            keeps = !lets_in;
        }
    }
    keeps
}

/// `*` and `?`, without folders.
fn is_like(pattern: &[u8], name: &[u8]) -> bool {
    match (pattern, name) {
        ([], []) => true,
        ([b'*', rest @ ..], _) => (0..=name.len()).any(|at| is_like(rest, &name[at..])),
        ([b'?', rest @ ..], [_, name @ ..]) => is_like(rest, name),
        ([a, rest @ ..], [b, name @ ..]) => a == b && is_like(rest, name),
        _ => false,
    }
}

/// Whether something is there that the `.gitignore` of the harness keeps out: a file with keys, the list of names, or
/// what lies in the internal folders. What does not open, or is too much to look through, counts as such.
pub fn guards(base: &Path) -> bool {
    let is_there = |path: &str| base.join(path).symlink_metadata().is_ok();
    let has_more = |path: &str| {
        base.join(path).read_dir().is_ok_and(|mut all| {
            all.any(|one| one.is_ok_and(|one| !one.file_name().eq_ignore_ascii_case("README.md")))
        })
    };
    is_there("checks/keep-out.txt")
        || has_more("inbox")
        || has_more("knowledge/sources")
        || has_keys(base)
}

fn has_keys(base: &Path) -> bool {
    let (mut folders, mut count) = (vec![base.to_path_buf()], 0);
    while let Some(at) = folders.pop() {
        let Ok(all) = fs::read_dir(at) else { return true };
        for one in all {
            let Ok(one) = one else { return true };
            let name = one.file_name().to_string_lossy().to_lowercase();
            count += 1;
            if count > MOST || is_of_keys(&name) {
                return true;
            }
            // A link is no folder here.
            if one.file_type().is_ok_and(|kind| kind.is_dir())
                && ![".git", "node_modules"].contains(&name.as_str())
            {
                folders.push(one.path());
            }
        }
    }
    false
}

/// `.env`, `*.env` and `.env.*`, but not the example.
fn is_of_keys(name: &str) -> bool {
    name.ends_with(".env") || (name.starts_with(".env.") && name != ".env.example")
}

/// By which line of its settings Git would start a program when the check asks it, and in which file.
/// The check runs `ls-files`, `check-ignore`, `log -1` and `remote`. Tried with Git 2.52: a watcher of
/// files is started by the first two, a `program` that checks signatures by the third, and when an
/// object is missing in a clone in part, what fetches it. An `[include]` can bring any of them.
pub fn starts(base: &Path) -> Option<(String, Option<String>)> {
    for folder in base.ancestors() {
        let dot = folder.join(".git");
        let mut places = vec![];
        if dot.is_dir() {
            places.push(dot);
        } else if dot.symlink_metadata().is_ok() {
            let text = fs::read(&dot).unwrap_or_default();
            let text = String::from_utf8_lossy(&text);
            match text.strip_prefix("gitdir:").and_then(|to| led(folder, to)) {
                Some(place) => places.push(place),
                None => return Some((named(base, &dot), None)),
            }
        } else if folder.join("HEAD").is_file() && folder.join("objects").is_dir() {
            // A repository without files, which can name this folder as the place for them.
            places.push(folder.to_path_buf());
        }
        // The settings of a second folder with files stand in the first.
        if let Some(to) =
            places.first().and_then(|at| fs::read_to_string(at.join("commondir")).ok())
        {
            match led(&places[0], &to) {
                Some(place) => places.push(place),
                None => return Some((named(base, &places[0].join("commondir")), None)),
            }
        }
        for file in places.iter().flat_map(|at| [at.join("config"), at.join("config.worktree")]) {
            let Ok(about) = file.metadata() else { continue };
            let bytes = (about.len() <= LARGEST).then(|| fs::read(&file).ok()).flatten();
            let Some(bytes) = bytes else { return Some((named(base, &file), None)) };
            if let Some(line) = line_that_starts(&String::from_utf8_lossy(&bytes)) {
                return Some((named(base, &file), Some(line)));
            }
        }
        // Git looks further up when this is none.
        if places.iter().any(|at| at.join("HEAD").symlink_metadata().is_ok()) {
            break;
        }
    }
    None
}

/// Not to another computer: to look there would already be too much.
fn led(from: &Path, to: &str) -> Option<PathBuf> {
    let to = to.trim();
    let far = to.is_empty() || to.starts_with(['/', '\\']);
    (!far).then(|| from.join(to))
}

fn named(base: &Path, file: &Path) -> String {
    file.strip_prefix(base).unwrap_or(file).display().to_string().replace('\\', "/")
}

/// Whatever part it stands in: the parts are not read. The worst is a word too much.
fn line_that_starts(text: &str) -> Option<String> {
    text.split('\n').map(str::trim).find_map(|line| {
        let low = line.to_lowercase();
        let is = |name: &str, harmless: &[&str]| {
            low.match_indices(name).any(|(at, _)| {
                let (before, after) = (&low[..at], low[at + name.len()..].trim_start());
                let value = match after.strip_prefix('=') {
                    Some(value) => value.split(['#', ';']).next().unwrap_or_default().trim(),
                    None if after.is_empty() || after.starts_with(['#', ';']) => "true",
                    None => return false,
                };
                !before.ends_with(|c: char| c.is_alphanumeric() || c == '-')
                    && !harmless.contains(&value)
            })
        };
        let starts = !low.starts_with(['#', ';'])
            && (low.contains("[include")
                || is("fsmonitor", &[&YES[..], &NO].concat())
                || is("program", &[""])
                || is("promisor", &NO)
                || is("partialclone", &[""])
                || is("partialclonefilter", &[]));
        starts.then(|| line.chars().filter(|c| !c.is_control()).take(120).collect())
    })
}
