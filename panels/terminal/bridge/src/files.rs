//! Whether a path that a program wrote in a terminal is a file of the folder in which the
//! terminal was started. Nothing outside that folder is asked about: a path is first read as a
//! text, and a link of the file system is followed only when what it says leads inside.

use serde::Serialize;
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};

/// The most that is asked about at once, and the longest path.
const MOST: usize = 32;
const LONGEST: usize = 1024;
/// More links than this in one path are a circle.
const LINKS: usize = 16;

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Found {
    /// Which of the paths it is.
    pub at: usize,
    /// From the folder, with `/`.
    pub path: String,
    /// From the root of the disk.
    pub whole: String,
}

/// The first of these paths that is a file in the folder. Each is written from the folder or
/// from the root of the disk, with `/` or `\`.
pub fn find_file(folder: &Path, asked: &[String]) -> Option<Found> {
    let folder = std::path::absolute(folder).ok()?;
    let given = Parts::of(folder.to_str()?, None)?;
    // The folder can itself be reached through a link: a program may write its other path.
    let real = Parts::of(plain(fs::canonicalize(&folder).ok()?.to_str()?), None)?;
    asked.iter().take(MOST).enumerate().find_map(|(at, path)| {
        let parts = Parts::of(path, Some(&given))?;
        let inside = parts.under(&given).or_else(|| parts.under(&real))?;
        is_file(&real, inside).then(|| Found {
            at,
            path: inside.join("/"),
            whole: folder.join(inside.join("\\")).to_string_lossy().into_owned(),
        })
    })
}

/// Windows writes a whole path with this in front when it is asked for the real one.
fn plain(path: &str) -> &str {
    path.strip_prefix(r"\\?\").unwrap_or(path)
}

/// A path as a disk and the names from its root on.
struct Parts {
    disk: char,
    names: Vec<String>,
}

impl Parts {
    /// Reads it as a text only. `from` is where a path without a root begins. Nothing for a
    /// path on another computer, for a device and for a name that Windows would read as another.
    fn of(path: &str, from: Option<&Parts>) -> Option<Self> {
        let path = path.replace('/', "\\");
        if path.is_empty() || path.chars().count() > LONGEST || path.starts_with(r"\\") {
            return None;
        }
        let mut letters = path.chars();
        let (disk, rest, mut names) = match (letters.next()?, letters.next()) {
            (disk, Some(':')) if disk.is_ascii_alphabetic() => {
                (disk.to_ascii_uppercase(), path[2..].strip_prefix('\\')?, vec![])
            }
            ('\\', _) => (from?.disk, &path[1..], vec![]),
            _ => (from?.disk, &path[..], from?.names.clone()),
        };
        for name in rest.split('\\') {
            match name {
                "" | "." => {}
                ".." => drop(names.pop()?),
                name if sound(name) => names.push(name.to_owned()),
                _ => return None,
            }
        }
        Some(Self { disk, names })
    }

    /// The names after those of the folder, when it is in it.
    fn under(&self, folder: &Parts) -> Option<&[String]> {
        let (first, rest) = self.names.split_at_checked(folder.names.len())?;
        let same = |(a, b): (&String, &String)| a.to_lowercase() == b.to_lowercase();
        (self.disk == folder.disk && first.iter().zip(&folder.names).all(same)).then_some(rest)
    }

    fn path(&self) -> PathBuf {
        PathBuf::from(format!("{}:\\{}", self.disk, self.names.join("\\")))
    }
}

/// A name that Windows takes as it stands: no second stream of a file, no device, no dot or
/// space at the end, which it would leave out, and no letter that is not seen.
fn sound(name: &str) -> bool {
    let bad = |c: char| {
        c.is_control()
            || r#"<>:"|?*"#.contains(c)
            || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}')
    };
    let stem = name.split('.').next().unwrap_or_default().trim_end().to_uppercase();
    let device = matches!(&stem[..], "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
        || ["COM", "LPT"].iter().any(|port| {
            stem.strip_prefix(port).is_some_and(|n| {
                n.chars().count() == 1
                    && n.contains(|c: char| c.is_ascii_digit() || "¹²³".contains(c))
            })
        });
    !name.contains(bad) && !name.ends_with(['.', ' ']) && !device
}

/// Goes from the folder name by name. A link is read and not entered: only when what it says is
/// in the folder does the way go on from there.
fn is_file(folder: &Parts, inside: &[String]) -> bool {
    let mut left: VecDeque<String> = inside.iter().cloned().collect();
    let mut at = Parts { disk: folder.disk, names: folder.names.clone() };
    let mut links = 0;
    let mut file = false;
    while let Some(name) = left.pop_front() {
        let above = Parts { disk: at.disk, names: at.names.clone() };
        at.names.push(name);
        let path = at.path();
        let Ok(found) = fs::symlink_metadata(&path) else { return false };
        file = found.is_file();
        if !found.is_symlink() {
            continue;
        }
        links += 1;
        let to = fs::read_link(&path).ok();
        let to =
            to.as_deref().and_then(Path::to_str).and_then(|to| Parts::of(plain(to), Some(&above)));
        let Some(to) = to.as_ref().and_then(|to| to.under(folder)).filter(|_| links <= LINKS)
        else {
            return false;
        };
        for name in to.iter().rev() {
            left.push_front(name.clone());
        }
        at.names.truncate(folder.names.len());
    }
    file
}
