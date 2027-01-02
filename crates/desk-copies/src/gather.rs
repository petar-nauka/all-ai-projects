//! A file that both changed, for the session of the copy to bring together. That of the project is laid beside its
//! own, in the copy. No line is joined by the program, and nothing counts as brought together: it is said whether
//! the session changed its file since, and he looks.

use crate::record::{Record, named};
use crate::{Copies, Go};
use desk_parcel::names::folded;
use desk_versions::{Is, Line, Refused, State, Three};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Write};
use std::path::Path;

/// A file of the project that was laid in the copy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Laid {
    pub path: String,
    pub is: Is,
}

/// For which file, and how both were then.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Asked {
    pub path: String,
    /// The laid one.
    pub beside: String,
    pub project: Is,
    pub copy: Is,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gathered {
    pub path: String,
    pub beside: String,
    /// The session, or he, changed the file of the copy since.
    pub changed: bool,
}

fn is_one(one: &str, other: &str) -> bool {
    folded(one) == folded(other)
}

fn line<'a>(list: &'a Three, path: &str) -> Option<&'a Line> {
    list.both.iter().find(|line| is_one(&line.path, path))
}

/// Copies and tells what it was. Nothing that stands there is written over.
fn lay(from: &Path, to: &Path) -> io::Result<Is> {
    let (mut from, mut to) = (File::open(from)?, File::create_new(to)?);
    let (mut sum, mut len, mut piece) = (Sha256::new(), 0, vec![0; 64 * 1024]);
    loop {
        let n = from.read(&mut piece)?;
        if n == 0 {
            break;
        }
        sum.update(&piece[..n]);
        to.write_all(&piece[..n])?;
        len += n as u64;
    }
    to.sync_all()?;
    Ok(Is { len, sum: format!("{:x}", sum.finalize()) })
}

fn is_still(file: &Path, is: &Is) -> io::Result<bool> {
    let about = file.symlink_metadata()?;
    if !about.is_file() || about.len() != is.len {
        return Ok(false);
    }
    let mut sum = Sha256::new();
    io::copy(&mut File::open(file)?, &mut sum)?;
    Ok(format!("{:x}", sum.finalize()) == is.sum)
}

/// `menu.php` gives `menu.from-project.php`, so an editor still knows what it is.
fn name_beside(path: &str, again: usize) -> String {
    let (folder, name) = path.rsplit_once('/').map_or(("", path), |(folder, name)| (folder, name));
    let (stem, end) = match name.rsplit_once('.') {
        Some((stem, end)) if !stem.is_empty() => (stem, format!(".{end}")),
        _ => (name, String::new()),
    };
    let more = if again == 0 { String::new() } else { format!("-{}", again + 1) };
    let slash = if folder.is_empty() { "" } else { "/" };
    format!("{folder}{slash}{stem}.from-project{more}{end}")
}

impl Record {
    /// A laid file is no work of the session while it is as it was laid. One that was changed is.
    pub fn without_laid(&self, state: &mut State) {
        let laid = |path: &str, is: &Is| {
            self.laid.iter().any(|one| one.is == *is && is_one(&one.path, path))
        };
        state.files.retain(|path, is| !laid(path, is));
    }
}

impl Copies {
    /// What he asked ends when the file of the project is another, or when both have the same: then it is no
    /// more what he asked about. The laid file goes with it. Says whether something changed.
    pub(crate) fn ends_asked(&self, one: &mut Record, list: &Three) -> bool {
        let was = (one.asked.len(), one.laid.len());
        one.asked.retain(|asked| {
            line(list, &asked.path).is_some_and(|line| {
                line.copy.is_some() && line.project.as_ref() == Some(&asked.project)
            })
        });
        let folder = self.folder.join(&one.folder);
        let asked = &one.asked;
        one.laid.retain(|laid| {
            if asked.iter().any(|asked| is_one(&asked.beside, &laid.path)) {
                return true;
            }
            let file = folder.join(&laid.path);
            match is_still(&file, &laid.is) {
                // It was changed: from here on it is work of the session, and stands in the list.
                Ok(false) => false,
                Ok(true) => fs::remove_file(&file).is_err(),
                Err(e) => e.kind() != ErrorKind::NotFound,
            }
        });
        was != (one.asked.len(), one.laid.len())
    }

    /// For the lines of this list that both changed.
    pub fn gathered(&self, number: u64, list: &Three) -> Result<Vec<Gathered>, Refused> {
        let _alone = self.alone();
        let one = self.read(&named(number))?;
        let all = one.asked.into_iter().filter_map(|asked| {
            let line = line(list, &asked.path)?;
            (line.project.as_ref() == Some(&asked.project)).then(|| Gathered {
                changed: line.copy.as_ref() != Some(&asked.copy),
                path: line.path.clone(),
                beside: asked.beside,
            })
        });
        Ok(all.collect())
    }

    /// Lays the file of the project beside that of the copy. Nothing else changes: that both changed it stays
    /// said, whatever becomes of the text for the session. Also for a second time.
    pub fn gather(
        &self,
        number: u64,
        project: &Path,
        read: &Three,
        path: &str,
        go: Go,
    ) -> Result<Gathered, Refused> {
        let _alone = self.alone();
        let mut one = self.read(&named(number))?;
        let now = self.compared(&mut one, project, go)?.1;
        if now != *read {
            return Err(Refused::OtherThree { now: now.into() });
        }
        let other = || Refused::Moved { paths: vec![path.to_owned()] };
        let Some(Line { path, was, copy: Some(copy), project: Some(theirs), .. }) =
            line(&now, path)
        else {
            return Err(other());
        };
        let folder = self.folder.join(&one.folder);
        let before = one.asked.iter().position(|asked| is_one(&asked.path, path));
        let still = before.and_then(|at| {
            let beside = one.asked[at].beside.clone();
            is_still(&folder.join(&beside), theirs).is_ok_and(|still| still).then_some(beside)
        });
        let beside = match still {
            Some(beside) => beside,
            None => {
                let free = |name: &String| {
                    let there = folder.join(name).symlink_metadata();
                    there.is_err_and(|e| e.kind() == ErrorKind::NotFound)
                };
                let beside = (0..100).map(|again| name_beside(path, again)).find(free);
                let beside = beside.ok_or_else(other)?;
                // First: after a sudden end it is known what this file is.
                one.laid.push(Laid { path: beside.clone(), is: theirs.clone() });
                self.write(&one)?;
                let to = folder.join(&beside);
                let laid = lay(&project.join(was.as_deref().unwrap_or(path)), &to);
                if !matches!(&laid, Ok(is) if is == theirs) {
                    // Only what was made here: the name was free. Without the record below its line stays, and
                    // the next look clears it.
                    let _ = fs::remove_file(&to);
                    one.laid.pop();
                    self.write(&one)?;
                    laid?;
                    return Err(other());
                }
                beside
            }
        };
        let (path, copy, theirs) = (path.clone(), copy.clone(), theirs.clone());
        one.asked.retain(|asked| !is_one(&asked.path, &path));
        one.asked.push(Asked { path: path.clone(), beside: beside.clone(), project: theirs, copy });
        self.write(&one)?;
        Ok(Gathered { path, beside, changed: false })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_laid_file_keeps_its_kind() {
        for (path, again, is) in [
            ("меню.php", 0, "меню.from-project.php"),
            ("a/b.c/меню.test.js", 1, "a/b.c/меню.test.from-project-2.js"),
            ("a.b/Makefile", 0, "a.b/Makefile.from-project"),
            (".gitignore", 0, ".gitignore.from-project"),
        ] {
            assert_eq!(name_beside(path, again), is);
        }
    }
}
