//! Removes a copy. What was not taken from it is kept as a version first, and when that does not go nothing
//! is removed.

use crate::record::{Record, Rest, Stage, named};
use crate::{Copies, Go, differ, made_again};
use desk_parcel::names::folded;
use desk_versions::{Left, Refused, Why, three};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// What of a copy is not in the project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Untaken {
    /// They are kept when the copy is removed.
    pub files: Vec<String>,
    /// These are in no version and go with the copy: keys, databases, large files, links, what Git does not
    /// see. Without the folders of packages and the like.
    pub lost: Vec<Left>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Removed {
    /// `rest`: the version with the files that were not taken. `stays`: a part of the folder could not be
    /// removed yet, and the next start of the program tries again.
    Done { rest: Option<u64>, stays: bool },
    /// Something else is there by now: he has to see that first. Nothing was removed.
    Other { now: Untaken },
}

/// On its way out the folder has this behind its name.
const GOING: &str = ".going";

fn is_held(e: &io::Error) -> bool {
    // No access, which Windows says too when somebody is in the folder; held; locked.
    matches!(e.raw_os_error(), Some(5 | 32 | 33))
}

/// A link goes as a link, in the folder and in its place: what it leads to stays. Files that are only for
/// reading go too, as Git makes them.
fn clear(folder: &Path) -> bool {
    match folder.symlink_metadata() {
        Ok(is) if is.is_symlink() => fs::remove_dir(folder).is_ok(),
        // In the form of `canonicalize` there is no longest path.
        Ok(_) => folder.canonicalize().and_then(fs::remove_dir_all).is_ok(),
        Err(e) => e.kind() == ErrorKind::NotFound,
    }
}

impl Copies {
    /// For the question before the removal.
    pub fn untaken(&self, number: u64, project: &Path, go: Go) -> Result<Untaken, Refused> {
        let _alone = self.alone();
        let mut one = self.read(&named(number))?;
        Ok(self.looked(&mut one, project, go)?.0)
    }

    fn looked(
        &self,
        one: &mut Record,
        project: &Path,
        go: Go,
    ) -> Result<(Untaken, Option<Rest>), Refused> {
        if one.is != Stage::Ready {
            return Err(Refused::NoFolder);
        }
        if !self.folder.join(&one.folder).try_exists()? {
            // He removed it himself.
            return Ok(Default::default());
        }
        // The project went back: what was taken before is perhaps not in it any more. Without the folder of the
        // project there is nothing to ask, and the copy can still go.
        if one.returned
            && let Err(Refused::Stopped) = self.compared(one, project, &mut *go)
        {
            return Err(Refused::Stopped);
        }
        let copy = self.state(one, go)?;
        let unread: Vec<_> = copy
            .left
            .iter()
            .filter(|left| left.why == Why::Unread)
            .map(|l| l.path.clone())
            .collect();
        if !unread.is_empty() {
            return Err(Refused::Unread { paths: unread });
        }
        let files = differ(&three(&one.start, &copy, &one.start));
        let lost = copy.left.iter().filter(|left| !made_again(left)).cloned().collect();
        let rest = (!files.is_empty()).then_some(Rest { version: 0, copy });
        Ok((Untaken { files, lost }, rest))
    }

    /// `read`: what he saw in the question. No session and no terminal may work in the copy.
    pub fn remove(
        &self,
        number: u64,
        project: &Path,
        read: &Untaken,
        go: Go,
    ) -> Result<Removed, Refused> {
        let _alone = self.alone();
        let mut one = self.read(&named(number))?;
        let (now, rest) = self.looked(&mut one, project, &mut *go)?;
        if now != *read {
            return Ok(Removed::Other { now });
        }
        let folder = self.folder.join(&one.folder);
        if let Some(mut rest) = rest {
            // Those that were taken once too: the project can go back to before that, and then they are
            // offered again.
            let has = |path: &&String| {
                let path = folded(path);
                one.earlier.contains_key(&path) || now.files.iter().any(|one| folded(one) == path)
            };
            let mut paths: Vec<_> = rest.copy.files.keys().filter(has).cloned().collect();
            paths.extend(
                now.files.iter().filter(|path| !rest.copy.files.contains_key(*path)).cloned(),
            );
            let kept =
                self.versions.keep_from(one.project, &folder, &rest.copy, &paths, &one.name, go)?;
            rest.version = kept.number;
            one.rest = Some(rest);
        }
        self.discard(&mut one)
    }

    /// The folder takes another name first. That goes only when nobody is in it, so it is either whole and
    /// in its place, or nobody works there any more.
    fn discard(&self, one: &mut Record) -> Result<Removed, Refused> {
        let (folder, going) = (self.folder.join(&one.folder), self.going(one));
        one.is = Stage::Going;
        let gone = self.write(one).and_then(|()| match fs::rename(&folder, &going) {
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            Err(e) if is_held(&e) => {
                Err(Refused::Held { paths: vec![folder.to_string_lossy().into_owned()] })
            }
            done => Ok(done?),
        });
        if let Err(why) = gone {
            self.stays(one)?;
            return Err(why);
        }
        let rest = one.rest.as_ref().map(|rest| rest.version);
        Ok(Removed::Done { rest, stays: !self.go_on(one)? })
    }

    fn going(&self, one: &Record) -> PathBuf {
        self.folder.join(format!("{}{GOING}", one.folder))
    }

    /// The removal did not begin: the copy is as it was.
    fn stays(&self, one: &mut Record) -> Result<(), Refused> {
        one.spent.extend(one.rest.take().map(|rest| rest.version));
        one.is = Stage::Ready;
        self.clean(one);
        self.write(one)
    }

    /// The folder has the other name. `false`: something of it is still there.
    fn go_on(&self, one: &mut Record) -> Result<bool, Refused> {
        if !clear(&self.going(one)) {
            return Ok(false);
        }
        self.clean(one);
        if one.rest.is_some() || !one.spent.is_empty() {
            one.is = Stage::Gone;
            self.write(one)?;
        } else {
            self.forget_versions(one)?;
            self.forget_record(one)?;
        }
        Ok(true)
    }

    fn forget_versions(&self, one: &Record) -> Result<(), Refused> {
        let rest = one.rest.as_ref().map(|rest| rest.version);
        for number in one.first.into_iter().chain(one.spent.iter().copied()).chain(rest) {
            match self.versions.remove(one.project, number) {
                Ok(_) | Err(Refused::NoVersion) => {}
                Err(why) => return Err(why),
            }
        }
        Ok(())
    }

    /// Lets go what was left of a removed copy. Nothing of it can be taken after this.
    pub fn forget(&self, number: u64) -> Result<(), Refused> {
        let _alone = self.alone();
        let one = self.read(&named(number))?;
        if one.is != Stage::Gone {
            return Err(Refused::NoVersion);
        }
        self.forget_versions(&one)?;
        self.forget_record(&one)
    }

    /// With the project itself, **after** it was removed from the program, and before its versions. Nothing is
    /// kept, so he has to be asked before that with what [`Copies::untaken`] says of each. What a program holds
    /// is ended by [`Copies::tidy`] at a later start; the first such trouble is told.
    pub fn forget_all(&self, project: i64) -> Result<(), Refused> {
        let _alone = self.alone();
        let mut done = Ok(());
        for name in self.records()? {
            let Ok(mut one) = self.read(&name) else { continue };
            if one.project != project {
                continue;
            }
            one.is = Stage::Dropped;
            let now = self.write(&one).and_then(|()| self.drop_whole(&one));
            done = done.and(now);
        }
        done
    }

    /// The folder can have either of its names.
    fn drop_whole(&self, one: &Record) -> Result<(), Refused> {
        let (folder, going) = (self.folder.join(&one.folder), self.going(one));
        let held = || Refused::Held { paths: vec![folder.to_string_lossy().into_owned()] };
        match fs::rename(&folder, &going) {
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) if is_held(&e) => return Err(held()),
            done => done?,
        }
        if !clear(&going) {
            return Err(held());
        }
        self.forget_versions(one)?;
        self.forget_record(one)
    }

    /// A copy that was not made to the end.
    pub(crate) fn undo(&self, one: &Record) -> Result<(), Refused> {
        if !clear(&self.folder.join(&one.folder)) {
            return Err(Refused::Held { paths: vec![one.folder.clone()] });
        }
        self.forget_versions(one)?;
        self.forget_record(one)
    }

    /// At the start of the program, before any session: what a sudden end left half made or half removed.
    pub fn tidy(&self) -> Result<(), Refused> {
        let _alone = self.alone();
        for name in self.records()? {
            let Ok(mut one) = self.read(&name) else { continue };
            // One that does not go is tried at the next start. The others go on.
            let _ = match one.is {
                Stage::Making => self.undo(&one),
                Stage::Dropped => self.drop_whole(&one),
                // It did not come to the other name.
                Stage::Going if self.folder.join(&one.folder).exists() => self.stays(&mut one),
                Stage::Going => self.go_on(&mut one).map(|_| ()),
                Stage::Gone if one.rest.is_none() => {
                    self.forget_versions(&one).and_then(|()| self.forget_record(&one))
                }
                Stage::Ready | Stage::Gone if one.spent.is_empty() => Ok(()),
                Stage::Ready | Stage::Gone => {
                    self.clean(&mut one);
                    self.write(&one)
                }
            };
        }
        Ok(())
    }
}
