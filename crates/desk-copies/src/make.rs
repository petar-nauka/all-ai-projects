//! Makes a copy: a version, a folder filled from it, the files that he ticked, and a Git of its own.

use crate::record::{Brought, Record, Stage, named, short};
use crate::{Copies, Copy, Go, git};
use desk_changes::{Stop, Unseen};
use desk_keys_in_files::{Kind, kind};
use desk_parcel::names::folded;
use desk_versions::{Ask as Keep, Left, Refused, State, Why};
use serde::Serialize;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ask {
    /// That of the session.
    pub name: String,
    /// Files with keys, and ignored ones, that he ticked for the copies of this project, by their paths.
    pub with: Vec<String>,
    /// He was told how much it is.
    pub much: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Made {
    pub copy: Copy,
    pub files: usize,
    pub bytes: u64,
    /// The longest path in it, with its folder, in the signs that Windows counts. From 260 on some programs
    /// do not open it.
    pub longest: usize,
    /// Of the files that he ticked these are not in it.
    pub without: Vec<String>,
    /// What else the project has and the copy has not.
    pub left: Vec<Left>,
}

/// One ticked file. `false`: it is not there, or it is none that may go.
fn bring(project: &Path, copy: &Path, path: &str, left: &[Left]) -> Result<bool, Refused> {
    let may = |one: &Left| {
        folded(&one.path) == folded(path)
            && !one.folder
            && matches!(one.why, Why::Key | Why::Ignored)
    };
    if kind(path) == Some(Kind::Login) || !desk_parcel::names::plain(path) || !left.iter().any(may)
    {
        return Ok(false);
    }
    // A link, also one of the folders on the way, leads to another name.
    let from = project.join(path.replace('/', "\\"));
    let real = match from.canonicalize() {
        Ok(real) if folded(&real.to_string_lossy()) == folded(&from.to_string_lossy()) => real,
        _ => return Ok(false),
    };
    let to = copy.join(path.replace('/', "\\"));
    if to.symlink_metadata().is_ok() {
        return Ok(false);
    }
    fs::create_dir_all(to.parent().unwrap_or(copy))?;
    fs::copy(real, to)?;
    Ok(true)
}

impl Copies {
    /// A new copy of the project as it is now. What stops in the middle leaves nothing.
    pub fn make(&self, project: i64, folder: &Path, ask: &Ask, go: Go) -> Result<Made, Refused> {
        let _alone = self.alone();
        let root = folder.canonicalize().map_err(|_| Refused::NoFolder)?;
        let git = match self.git.standing(&git::plain(&root), &Stop::default()) {
            Ok(_) => true,
            Err(Unseen::NoRepository | Unseen::NoGit) => false,
            Err(Unseen::Refused { why }) => return Err(Refused::Git { why }),
            Err(Unseen::Stopped) => return Err(Refused::Stopped),
        };
        fs::create_dir_all(&self.folder)?;
        let number = self.next()?;
        let of = root.file_name().unwrap_or_default().to_string_lossy();
        let mut one = Record {
            form: 0,
            number,
            project,
            name: ask.name.trim().into(),
            folder: format!("{}-{}", named(number), short(&of)),
            is: Stage::Making,
            git,
            first: None,
            start: State::default(),
            brought: vec![],
            earlier: Default::default(),
            returned: false,
            spent: vec![],
            laid: vec![],
            asked: vec![],
            rest: None,
        };
        // First: what is there without a record is removed by nobody.
        self.write(&one)?;
        let made = self.fill(&mut one, &root, ask, go);
        if made.is_err() {
            // The next start of the program tries it again.
            let _ = self.undo(&one);
        }
        made
    }

    /// Never one that was there: a program that was told to trust a folder remembers it by its name.
    fn next(&self) -> Result<u64, Refused> {
        let mut taken: Vec<String> = vec![];
        for entry in fs::read_dir(&self.folder)? {
            let name = entry?.file_name().to_string_lossy().into_owned();
            taken.push(name.split(['-', '.']).next().unwrap_or_default().into());
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let known = taken.iter().filter_map(|name| u64::from_str_radix(name, 36).ok()).max();
        Ok(known.map_or(now, |known| now.max(known.saturating_add(1))))
    }

    fn fill(&self, one: &mut Record, root: &Path, ask: &Ask, go: Go) -> Result<Made, Refused> {
        let keep = Keep { copy: Some(one.name.clone()), much: ask.much, ..Keep::default() };
        let kept = self.versions.keep(one.project, root, &keep, &mut *go)?;
        one.first = Some(kept.number);
        self.write(one)?;

        let copy = self.folder.join(&one.folder);
        fs::create_dir(&copy)?;
        let copy = copy.canonicalize()?;
        one.start = self.versions.lay_out(one.project, kept.number, &copy, &mut *go)?;
        let (mut with, mut without) = (vec![], vec![]);
        for path in &ask.with {
            let came = bring(root, &copy, path, &one.start.left)?;
            let to = if came { &mut with } else { &mut without };
            to.push(path.clone());
            if came {
                let is = copy.join(path.replace('/', "\\")).metadata()?;
                let (len, at) = (is.len(), is.modified().ok());
                one.brought.push(Brought { path: path.clone(), len, at });
            }
        }
        if one.git {
            git::begin(&self.git, root, &copy, one.start.files.keys(), &with, &mut *go)?;
        }
        one.is = Stage::Ready;
        self.write(one)?;

        let here = git::plain(&copy).as_os_str().to_string_lossy().encode_utf16().count() + 1;
        let long = one.start.files.keys().chain(&with).map(|path| path.encode_utf16().count());
        let came = |left: &Left| with.iter().any(|path| folded(path) == folded(&left.path));
        Ok(Made {
            copy: self.shown(one),
            files: one.start.files.len(),
            bytes: one.start.files.values().map(|is| is.len).sum(),
            longest: here + long.max().unwrap_or(0),
            without,
            left: one.start.left.iter().filter(|left| !came(left)).cloned().collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    /// The list says that it may come: a folder on the way became a link after the list was read.
    #[test]
    fn nothing_comes_through_a_link_and_nothing_is_written_over() {
        let place = tempfile::tempdir().unwrap();
        let [project, copy, other] = ["проект", "копие", "друга"].map(|name| {
            let folder = place.path().join(name);
            fs::create_dir(&folder).unwrap();
            folder.canonicalize().unwrap()
        });
        fs::write(other.join("а.env"), "KEY=НИКОГА").unwrap();
        fs::write(project.join("а.env"), "KEY=ИЗМИСЛЕН").unwrap();
        let made = Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([git::plain(&project.join("връзка")), git::plain(&other)])
            .output();
        assert!(made.unwrap().status.success());
        let left = ["връзка/а.env", "а.env"].map(|path| Left {
            path: path.into(),
            folder: false,
            why: Why::Key,
        });
        assert_eq!(bring(&project, &copy, "връзка/а.env", &left), Ok(false));
        assert_eq!(fs::read_dir(&copy).unwrap().count(), 0);

        assert_eq!(bring(&project, &copy, "а.env", &left), Ok(true));
        fs::write(copy.join("а.env"), "друго").unwrap();
        assert_eq!(bring(&project, &copy, "а.env", &left), Ok(false));
        assert_eq!(fs::read_to_string(copy.join("а.env")).unwrap(), "друго");
    }
}
