//! What a project here has in common with that of a file: for him who says that they are the same
//! one, before anything is taken.

use crate::check::{Area, area};
use crate::compare::{Difference, Here, What, inside};
use crate::{Parcel, Parcels, Refused, check, git};
use serde::Serialize;
use std::collections::HashSet;
use std::{fs, io};

/// Files that projects of different people share word for word: they tell nothing. In small letters.
const SHARED: [&str; 10] = [
    "license",
    "license.md",
    "license.txt",
    "licence",
    "licence.md",
    "licence.txt",
    "copying",
    ".gitignore",
    ".gitattributes",
    ".editorconfig",
];

/// What Git writes down of where it was: longer than this it is not read for a comparison.
const LONGEST: u64 = 4 * 1024 * 1024;

/// The files that are the same in both, those of the file, and those that are here.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Files {
    pub same: usize,
    pub there: usize,
    pub here: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InCommon {
    /// It is this project by its mark: it was saved or taken here before.
    pub known: bool,
    /// The files that are the same in both, those of the file, and those that are here.
    pub same: usize,
    pub there: usize,
    pub here: usize,
    /// The same without the empty files and those that many projects share. An empty file that is
    /// only here, or that has something in it there, is counted here.
    #[serde(skip)]
    pub own: Files,
    /// One record of Git is in the history of both. That there is none is not known for certain.
    pub history: bool,
    /// The project here has a mark, and it is another one.
    pub other: bool,
}

impl InCommon {
    /// Nothing, or almost nothing, says that the two are one project. Three of their own files that
    /// are the same are enough, or more than half of the smaller side where there are few; and
    /// always at least a tenth of it.
    pub fn are_strangers(&self) -> bool {
        let Files { same, there, here } = self.own;
        let fewer = there.min(here);
        let almost_none = fewer == 0 || (same < 3 && same * 2 <= fewer) || same * 10 < fewer;
        !self.known && !self.history && almost_none
    }
}

impl Parcels {
    /// `all` is what [`Parcels::compare`] gave for the two. Nothing is written.
    pub fn common(
        &self,
        parcel: &Parcel,
        here: &Here,
        all: &[Difference],
    ) -> Result<InCommon, Refused> {
        let line = here.project.and_then(|(id, _)| self.line(id, &here.folder));
        let known = line.as_ref().is_some_and(|line| line.mark == parcel.about.mark);
        let file = |d: &Difference| match &d.what {
            What::File(path) => Some(path.clone()),
            _ => None,
        };
        let differs: HashSet<_> =
            all.iter().filter(|d| d.there.is_some()).filter_map(file).collect();
        let mut own = Files::default();
        for part in parcel.sums.parts.iter().filter(|part| part.len > 0) {
            match area(&part.name) {
                Some(Area::File(path)) if !is_shared(path) => {
                    own.there += 1;
                    own.same += usize::from(!differs.contains(path));
                }
                _ => {}
            }
        }
        let is_here = all.iter().filter(|d| d.here.is_some()).filter_map(file);
        own.here = own.same + is_here.filter(|path| !is_shared(path)).count();
        let files = || all.iter().filter(|d| matches!(d.what, What::File(_)));
        let there = if parcel.about.files { parcel.files() } else { 0 };
        let same = there - files().filter(|d| d.there.is_some()).count();
        Ok(InCommon {
            known,
            same,
            there,
            here: same + files().filter(|d| d.here.is_some()).count(),
            own,
            history: known || self.one_history(parcel, here)?,
            other: line.is_some() && !known,
        })
    }

    /// Whether a record of Git is named in the history of the project here and in that of the file.
    fn one_history(&self, parcel: &Parcel, here: &Here) -> Result<bool, Refused> {
        let Some(own) = inside(&here.folder, git::FOLDER).filter(|own| own.is_dir()) else {
            return Ok(false);
        };
        let mut ours = HashSet::new();
        for file in git::look(&own)?.unwrap_or_default().files {
            if names_records(&file.path) && file.len <= LONGEST {
                match fs::read(own.join(&file.path)) {
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                    bytes => ours.extend(records(&bytes?)),
                }
            }
        }
        let theirs = |part: &&crate::form::Part| {
            let path = part.name.strip_prefix("git/.git/");
            path.is_some_and(names_records) && part.len <= LONGEST
        };
        let parts: Vec<_> = parcel.sums.parts.iter().filter(theirs).collect();
        if ours.is_empty() || parts.is_empty() {
            return Ok(false);
        }
        let (mut from, ..) = check::open(parcel)?;
        for part in parts {
            let (bytes, _) = check::small(&mut from, &part.name)?;
            if records(&bytes).iter().any(|record| ours.contains(record)) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

fn is_shared(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path).to_lowercase();
    SHARED.contains(&name.as_str())
}

/// The files of Git, by their paths in `.git`, that say where a branch stands or stood.
fn names_records(path: &str) -> bool {
    let in_folder = ["refs/", "logs/"].iter().any(|folder| path.starts_with(folder));
    in_folder || path == "packed-refs" || path == "HEAD"
}

/// The numbers of the records in such a file. Only zeros stand where there was none before.
fn records(bytes: &[u8]) -> HashSet<Vec<u8>> {
    let words = bytes.split(|b| !b.is_ascii_hexdigit());
    let is_number = |w: &&[u8]| matches!(w.len(), 40 | 64) && w.iter().any(|b| *b != b'0');
    words.filter(is_number).map(<[u8]>::to_vec).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_numbers_of_the_records_are_found_in_what_git_writes() {
        let (none, one, two) = ("0".repeat(40), "ab12".repeat(10), "f".repeat(64));
        let log = format!("{none} {one} Проба <a@example.invalid> 1700000000 +0200\tcommit: x\n");
        assert_eq!(records(log.as_bytes()), [one.clone().into_bytes()].into());
        let packed = format!("# pack-refs with: peeled\n{one} refs/heads/a\n^{two}\n");
        assert_eq!(records(packed.as_bytes()), [one.into_bytes(), two.into_bytes()].into());
        assert!(records("ref: refs/heads/главен\n".as_bytes()).is_empty());
        assert!(records("a".repeat(41).as_bytes()).is_empty());
    }

    #[test]
    fn only_what_says_where_a_branch_stands_is_read() {
        let read = ["HEAD", "packed-refs", "refs/heads/a", "logs/HEAD", "logs/refs/stash"];
        assert!(read.into_iter().all(names_records));
        let not = ["index", "config", "objects/ab/cd", "COMMIT_EDITMSG", "refs", "HEAD.lock"];
        assert!(!not.into_iter().any(names_records));
    }
}
