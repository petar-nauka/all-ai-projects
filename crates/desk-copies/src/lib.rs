//! Separate copies of a project, each for one session: made from a version, compared with the project,
//! taken from, and removed. What is written in the project is written by `desk-versions`. See README.md.
#![cfg(windows)]

mod gather;
mod git;
mod make;
mod points;
mod record;
mod remove;
mod start;

pub use gather::Gathered;
pub use make::{Ask, Made};
pub use points::{names, points};
pub use remove::{Removed, Untaken};

use desk_changes::Git;
use desk_parcel::names::folded;
use desk_versions::{
    Left, Refused, Root, State, Step, Taking, Three, Versions, Waits, Went, Why, three,
};
use record::{Record, Stage};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// As in `desk-versions`.
pub type Go<'a> = &'a mut dyn FnMut(Step) -> bool;

/// One copy, for a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Copy {
    /// The hour at which it was made, in seconds: also the later one is the larger.
    pub number: u64,
    pub project: i64,
    /// As he knows it.
    pub name: String,
    /// `None`: it was removed, and only the files that were not taken are left, in a version.
    pub folder: Option<PathBuf>,
    /// It has a Git of its own.
    pub git: bool,
    /// The version with what was left of a removed one.
    pub rest: Option<u64>,
    /// Versions that are there only for this copy. „Версии“ does not show them.
    pub hidden: Vec<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Listed {
    /// The newest first.
    pub copies: Vec<Copy>,
    /// These do not open. Nothing of them is removed.
    pub damaged: Vec<String>,
}

/// Packages and the like: nobody misses them, and a page full of them hides the rest.
fn made_again(left: &Left) -> bool {
    left.folder && matches!(left.why, Why::Ignored | Why::MadeAgain | Why::Program)
}

/// The copies of all projects of one data folder.
pub struct Copies {
    /// The folders, and beside each its record.
    folder: PathBuf,
    versions: Arc<Versions>,
    git: Git,
    /// Two works would write one record over the other.
    one: Mutex<()>,
}

/// Which files differ from the start, by any reason: also those that cannot be taken.
fn differ(list: &Three) -> Vec<String> {
    let lines = [&list.gone, &list.changed, &list.come, &list.both];
    let mut all: Vec<_> = lines.into_iter().flatten().map(|line| line.path.clone()).collect();
    all.extend(list.blocked.iter().map(|one| one.path.clone()));
    all.sort();
    all.dedup();
    all
}

impl Copies {
    /// `data`: the data folder of the program, the same as that of the versions.
    pub fn of(data: &Path, versions: Arc<Versions>, git: Git) -> Self {
        Self { folder: data.join("copies"), versions, git, one: Mutex::new(()) }
    }

    fn alone(&self) -> MutexGuard<'_, ()> {
        self.one.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Of one project, or of all.
    pub fn list(&self, project: Option<i64>) -> Result<Listed, Refused> {
        let mut all = Listed::default();
        for name in self.records()? {
            match self.read(&name) {
                Ok(one) if project.is_some_and(|project| project != one.project) => {}
                // One that is on the way is no copy yet, or no more.
                Ok(one) if matches!(one.is, Stage::Making | Stage::Going | Stage::Dropped) => {}
                Ok(one) if one.is == Stage::Gone && one.rest.is_none() => {}
                Ok(one) => all.copies.push(self.shown(&one)),
                Err(Refused::NoFolder) => {}
                Err(_) => all.damaged.push(name),
            }
        }
        all.copies.sort_by_key(|copy| std::cmp::Reverse(copy.number));
        Ok(all)
    }

    fn shown(&self, one: &Record) -> Copy {
        Copy {
            number: one.number,
            project: one.project,
            name: one.name.clone(),
            folder: (one.is == Stage::Ready).then(|| self.folder.join(&one.folder)),
            git: one.git,
            rest: one.rest.as_ref().map(|rest| rest.version),
            hidden: one.first.into_iter().chain(one.spent.iter().copied()).collect(),
        }
    }

    /// Where a session of this copy starts. An error, and never the folder of the project, when the copy is
    /// not there.
    pub fn path(&self, number: u64) -> Result<PathBuf, Refused> {
        let one = self.read(&record::named(number))?;
        let folder = self.folder.join(&one.folder);
        // A link in its place leads somewhere else: no session starts there.
        let own = folder.symlink_metadata().is_ok_and(|is| is.is_dir());
        if one.is == Stage::Ready && own { Ok(folder) } else { Err(Refused::NoFolder) }
    }

    /// The bytes of all that is in it, packages too. No link is followed.
    pub fn size(&self, number: u64) -> Result<u64, Refused> {
        let (mut all, mut wait) = (0, vec![self.path(number)?.canonicalize()?]);
        while let Some(folder) = wait.pop() {
            for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
                match entry.metadata() {
                    Ok(is) if is.is_dir() => wait.push(entry.path()),
                    Ok(is) if is.is_file() => all += is.len(),
                    _ => {}
                }
            }
        }
        Ok(all)
    }

    /// What „Вземи промените“ would do in the project now. Also for a copy that was removed, of what was
    /// left of it.
    pub fn compare(&self, number: u64, project: &Path, go: Go) -> Result<Three, Refused> {
        let _alone = self.alone();
        let mut one = self.read(&record::named(number))?;
        let (_, mut list, also) = self.compared(&mut one, project, go)?;
        list.named.extend(also);
        Ok(list)
    }

    /// What was written in the copy and never comes into the project by itself, where the list does not say it:
    /// the project has one of that name too, or he ticked it and it was changed since. By its name alone.
    fn written(&self, one: &Record, copy: &State, list: &Three) -> Vec<Left> {
        let folder = self.folder.join(&one.folder);
        let as_it_came = |left: &Left| {
            one.brought.iter().any(|came| {
                let is = folder.join(left.path.replace('/', "\\")).metadata();
                folded(&came.path) == folded(&left.path)
                    && is.is_ok_and(|is| is.len() == came.len && is.modified().ok() == came.at)
            })
        };
        let all = copy.left.iter().filter(|left| !made_again(left) && !list.named.contains(left));
        all.filter(|left| !as_it_came(left)).cloned().collect()
    }

    /// The copy as it is now, the list, and what [`Copies::written`] adds to it.
    fn compared(
        &self,
        one: &mut Record,
        project: &Path,
        go: Go,
    ) -> Result<(State, Three, Vec<Left>), Refused> {
        let copy = match (&one.is, &one.rest) {
            (Stage::Ready, _) => self.state(one, &mut *go)?,
            (Stage::Gone, Some(rest)) => rest.copy.clone(),
            _ => return Err(Refused::NoFolder),
        };
        let now = self.versions.state(Root::Project(project), Some(&one.start), go)?;
        // In the middle of a return a file can look as if it was taken.
        if self.versions.waits(one.project) != Some(Waits::Half) {
            let returned = one.returned;
            let moved = one.follow(&copy, &now) || returned != one.returned;
            let list = three(&one.start, &copy, &now);
            if self.ends_asked(one, &list) || moved {
                self.write(one)?;
            }
        }
        let list = three(&one.start, &copy, &now);
        // Of a removed one they are gone.
        let ready = one.is == Stage::Ready;
        let also = if ready { self.written(one, &copy, &list) } else { vec![] };
        Ok((copy, list, also))
    }

    fn state(&self, one: &Record, go: Go) -> Result<State, Refused> {
        let folder = self.folder.join(&one.folder);
        let mut state = self.versions.state(Root::Copy(&folder), Some(&one.start), go)?;
        one.without_laid(&mut state);
        Ok(state)
    }

    /// Puts the chosen files of the list that he has read into the project. What was there is kept first, and
    /// „Отмени вземането“ is a return to that version. The session of the copy has to be at rest, and each one
    /// that works in the project.
    pub fn take(
        &self,
        number: u64,
        project: &Path,
        read: &Three,
        paths: &[String],
        go: Go,
    ) -> Result<Went, Refused> {
        let _alone = self.alone();
        let mut one = self.read(&record::named(number))?;
        let (copy, list, also) = self.compared(&mut one, project, &mut *go)?;
        let mut now = list.clone();
        now.named.extend(also);
        if now != *read {
            return Err(Refused::OtherThree { now: now.into() });
        }
        let version = match &one.rest {
            Some(rest) => rest.version,
            None => {
                let folder = self.folder.join(&one.folder);
                let kept = self.versions.keep_from(
                    one.project,
                    &folder,
                    &copy,
                    paths,
                    &one.name,
                    &mut *go,
                )?;
                one.spent.push(kept.number);
                self.write(&one)?;
                kept.number
            }
        };
        let what = Taking { name: &one.name, start: &one.start, copy: &copy, read: &list, paths };
        let went = self.versions.take(one.project, version, project, &what, go);
        if went.is_ok() {
            one.taken(&list, paths, &copy);
        }
        // Until it is written the earlier start holds: then a file that he changes right after stands as
        // changed in both, and nothing is taken without him.
        self.clean(&mut one);
        let _ = self.write(&one);
        went
    }

    /// Removes the versions of takings that have ended. One that a taking in the middle still needs stays for
    /// the next time.
    fn clean(&self, one: &mut Record) {
        let project = one.project;
        one.spent.retain(|number| {
            !matches!(self.versions.remove(project, *number), Ok(_) | Err(Refused::NoVersion))
        });
    }

    /// **Before every return of the project to a version,** „Отмени вземането“ too. After it a file can be again
    /// as it was before it was taken, and then the copy offers it once more.
    pub fn before_return(&self, project: i64) -> Result<(), Refused> {
        let _alone = self.alone();
        for name in self.records()? {
            // One that does not open offers nothing.
            let Ok(mut one) = self.read(&name) else { continue };
            if one.project == project && !one.returned && !one.earlier.is_empty() {
                one.returned = true;
                self.write(&one)?;
            }
        }
        Ok(())
    }
}
