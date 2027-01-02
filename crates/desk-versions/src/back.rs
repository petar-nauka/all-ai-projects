//! „Върни“: puts the files of a project as a version has them. The only part that writes in a project.
//!
//! What is changed is held from before the first change to the last, so nobody can write in it or put a
//! link in its way. A plan in the data folder says what was begun: after a sudden end
//! [`Versions::settle`] finishes it or takes it back, and does neither when somebody has worked there
//! since.

use crate::compare::{Change, Difference, Is, Stands, stands};
use crate::hands::{Fault, Hands, Part, sweep_stage};
use crate::keep::{Ask, Before, Work, or_stopped};
use crate::look::{STAGE, place};
use crate::store::{Kind, Store, Version, good, is_sum, sealed, sum_of, unsealed};
use crate::win::{Quiet, lies};
use crate::{Go, Refused, Step, Versions};
use desk_changes::Standing;
use desk_parcel::disk;
use desk_parcel::names::folded;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::hash::{BuildHasher, RandomState};
use std::io::{self, ErrorKind};
use std::path::Path;

/// The highest that this program knows: 2 is that of a taking, and 1 of a return.
const FORM: u32 = 2;

/// What was done.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Went {
    /// The version that holds what was there: a return to it takes this one back.
    pub before: u64,
    pub gone: usize,
    pub changed: usize,
    pub come: usize,
    /// The files are right, but what was put aside could not be cleared yet. [`Versions::settle`] does it.
    pub rest: bool,
}

/// What became of a return that a sudden end had stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Settled {
    /// All files were in place already.
    Finished,
    /// All is as it was before.
    TakenBack,
}

/// The same, and which one it was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ended {
    pub how: Settled,
    pub version: u64,
    pub before: u64,
    /// The name of the copy from which files were taken. `None`: it was a return.
    pub taking: Option<String>,
}

/// A return that stopped, and somebody has worked there since.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unfinished {
    /// To which he went back.
    pub version: u64,
    /// What was there before.
    pub before: u64,
    /// Neither as before nor as in the version.
    pub paths: Vec<String>,
    /// Git has another commit by now.
    pub commit: bool,
    /// The name of the copy from which files were taken. Such a one is not finished by a return to
    /// `version`: he takes them again, from a new list.
    pub taking: Option<String>,
}

/// Where a return or a taking leads.
pub(crate) struct Goal<'a> {
    pub version: &'a Version,
    /// As it was when the list was made.
    pub git: &'a Option<Standing>,
    /// Of the version that is kept before.
    pub kind: Kind,
    pub taking: Option<String>,
}

/// Written before the first change and removed after the last one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    form: u32,
    version: u64,
    before: u64,
    commit: Option<String>,
    /// The hidden folders in the project, each written here before it is made.
    stages: Vec<String>,
    /// Folders that were not there, the outer ones first.
    makes: Vec<String>,
    parts: Vec<Part>,
    /// How it ended. From then on his files are his own again, and only the hidden folders are cleared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    over: Option<Settled>,
    /// The versions of earlier returns whose hidden folders are still there: see [`Plan::stages`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    earlier: Vec<u64>,
    /// See [`Unfinished::taking`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    taking: Option<String>,
}

impl Plan {
    pub fn needs(&self, number: u64) -> bool {
        self.before == number
            || self.earlier.contains(&number)
            || self.keeps_new() && self.version == number
    }

    /// Taken back after a sudden end: then new files too were put aside, and those are of the version.
    fn keeps_new(&self) -> bool {
        self.over != Some(Settled::Finished)
    }

    pub fn is_over(&self) -> bool {
        self.over.is_some()
    }

    fn unfinished(&self, paths: Vec<String>, commit: bool) -> Refused {
        let (version, before, taking) = (self.version, self.before, self.taking.clone());
        Refused::Unfinished { what: Unfinished { version, before, paths, commit, taking } }
    }

    fn ended(&self, how: Settled) -> Ended {
        Ended { how, version: self.version, before: self.before, taking: self.taking.clone() }
    }
}

impl From<Plan> for Refused {
    fn from(plan: Plan) -> Self {
        if plan.is_over() {
            Self::Rest { folders: plan.stages }
        } else {
            plan.unfinished(vec![], false)
        }
    }
}

/// What a return left for another time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waits {
    /// It stopped in the middle.
    Half,
    /// It is over, and only a hidden folder is to be cleared.
    Rest,
}

const PLAN: &str = "return.plan";

/// The return of this project that has not ended.
pub fn stopped(store: &Store) -> Result<Option<Plan>, Refused> {
    let text = match fs::read_to_string(store.0.join(PLAN)) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) if e.kind() == ErrorKind::InvalidData => return Err(Refused::Damaged),
        text => text?,
    };
    let plan: Plan = unsealed(&text, FORM)?;
    let parts = plan.parts.iter().flat_map(|part| part.was.iter().chain([&part.path]));
    let whole = parts.chain(&plan.makes).all(|path| good(path));
    let sums = plan.parts.iter().flat_map(|part| part.now.iter().chain(&part.then));
    let whole = whole && sums.into_iter().all(|is| is_sum(&is.sum));
    let ours = |name: &String| good(name) && name.starts_with(STAGE) && !name.contains('/');
    if whole && plan.stages.iter().all(ours) { Ok(Some(plan)) } else { Err(Refused::Damaged) }
}

/// Nobody can have made one with this name before.
fn stage_name() -> String {
    format!("{STAGE}{:016x}", RandomState::new().hash_one(std::process::id()))
}

fn part(change: &Change) -> Part {
    let Change { path, was, now, then } = change.clone();
    Part { path, was, now, then }
}

/// The folders above a path, the outer ones first.
pub fn above(path: &str) -> impl DoubleEndedIterator<Item = &str> {
    path.match_indices('/').map(|(end, _)| &path[..end])
}

/// How a file of the plan stands now.
enum Found {
    Old,
    New,
    /// It is not there, and by the plan that can be in the middle.
    Absent,
    Neither,
}

impl Versions {
    /// Puts the files as they are in a version. `read` is the list that he has seen: with any other one
    /// nothing is done. What was there is kept first, as a version of its own. Once the files begin to
    /// move `go` is not asked any more.
    pub fn go_back(
        &self,
        project: i64,
        number: u64,
        folder: &Path,
        read: &Difference,
        go: Go,
    ) -> Result<Went, Refused> {
        let _alone = self.alone();
        let quiet = Quiet::now();
        let root = self.root(folder)?;
        let store = self.store(project);
        let earlier = self.settled(&root, &store, &mut *go)?;
        let version = store.read_whole(number)?;
        let now = self.compare(project, number, folder, &mut *go)?;
        if let Some(what) = now.git.as_ref().and_then(|git| git.middle) {
            return Err(Refused::Middle { what });
        }
        if now != *read {
            return Err(Refused::Other { now: now.into() });
        }
        if !now.blocked.is_empty() {
            return Err(Refused::Blocked {
                paths: now.blocked.into_iter().map(|b| b.path).collect(),
            });
        }
        let parts: Vec<_> =
            now.gone.iter().chain(&now.changed).chain(&now.come).map(part).collect();
        if parts.is_empty() {
            return Err(Refused::Same);
        }

        let kind = Kind::Before { version: number, name: version.name.clone() };
        let goal = Goal { version: &version, git: &now.git, kind, taking: None };
        match self.carry(project, &root, &store, &goal, parts, earlier, quiet, &mut *go) {
            Ok(went) => Ok(went),
            Err(Fault::Refused(why)) => Err(why),
            // `carry` has said it whole already; before the exchange there is none.
            Err(Fault::Half(paths)) => Err(Refused::Held { paths }),
            // Somebody was faster than the holding.
            Err(Fault::Changed(_)) => {
                let now = self.compare(project, number, folder, go)?;
                Err(Refused::Other { now: now.into() })
            }
        }
    }

    /// Before another one: settles what has stopped. Gives the plan of one whose hidden folders are still
    /// there: the new plan takes its place, and they must not be forgotten.
    pub(crate) fn settled(
        &self,
        root: &Path,
        store: &Store,
        go: Go,
    ) -> Result<Option<Plan>, Refused> {
        let Some(mut plan) = stopped(store)? else { return Ok(None) };
        self.settle_it(root, store, &mut plan, go)?;
        stopped(store)
    }

    /// Keeps what is there, and then puts the files as the parts say.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn carry(
        &self,
        project: i64,
        root: &Path,
        store: &Store,
        goal: &Goal,
        parts: Vec<Part>,
        earlier: Option<Plan>,
        quiet: Quiet,
        go: Go,
    ) -> Result<Went, Fault> {
        let all = parts.iter().filter_map(|part| part.now.as_ref()).map(|is| is.len).sum();
        let mut work = Work { go, step: Step { packs: false, done: 0, all } };
        let mut hands = Hands::hold(root, &*self.disk, &parts, &mut work)?;

        let touched: Vec<String> =
            parts.iter().filter(|part| part.now.is_some()).map(|part| part.name().into()).collect();
        let what = Before { kind: goal.kind.clone(), touched: &touched };
        let before =
            self.keep_it(project, root, &Ask::default(), Some(&what), &mut *work.go)?.number;
        let stage = stage_name();
        let (mut stages, mut versions) = (vec![], vec![]);
        if let Some(earlier) = earlier {
            let new = earlier.keeps_new().then_some(earlier.version);
            stages = earlier.stages;
            versions = earlier.earlier;
            versions.push(earlier.before);
            versions.extend(new);
        }
        stages.push(stage.clone());
        let mut plan = Plan {
            form: if goal.taking.is_some() { FORM } else { 1 },
            version: goal.version.number,
            before,
            commit: goal.git.as_ref().and_then(|git| git.commit.clone()),
            stages,
            makes: hands.to_make(&parts),
            parts,
            over: None,
            earlier: versions,
            taking: goal.taking.clone(),
        };
        let moved = (|| -> Result<(), Fault> {
            self.is_kept(store, &plan)?;
            self.write(store, &plan)?;
            hands.stage(store, &stage, &plan.parts, &mut work)?;
            // Git may have begun something while all this was read.
            let git = self.standing(root)?;
            if let Some(what) = git.as_ref().and_then(|git| git.middle) {
                return Err(Refused::Middle { what }.into());
            }
            if git != *goal.git {
                return Err(Fault::Changed(String::new()));
            }
            drop(quiet);
            hands.exchange(&plan.parts)
        })();
        drop(hands);
        match moved {
            Ok(()) => {
                self.fold(root, &plan, Some(goal.version));
                let rest = !self.end(root, store, &mut plan, Settled::Finished);
                let count = |now, then| {
                    let is =
                        |part: &&Part| (part.now.is_some(), part.then.is_some()) == (now, then);
                    plan.parts.iter().filter(is).count()
                };
                let (gone, changed) = (count(true, false), count(true, true));
                Ok(Went { before, gone, changed, come: count(false, true), rest })
            }
            // He needs all of it, and the plan too.
            Err(Fault::Half(paths)) => Err(Refused::Half { paths, folder: stage, before }.into()),
            Err(why) => {
                if self.end(root, store, &mut plan, Settled::TakenBack) {
                    store.forget(before);
                }
                Err(why)
            }
        }
    }

    /// Each file that will be touched is in the version that was kept, with the sum of the list.
    fn is_kept(&self, store: &Store, plan: &Plan) -> Result<(), Fault> {
        let kept = store.read(plan.before)?.files;
        let kept: HashMap<_, _> =
            kept.iter().map(|file| (folded(&file.path), (file.len, &file.sum))).collect();
        for part in &plan.parts {
            let Some(now) = &part.now else { continue };
            if kept.get(&folded(part.name())) != Some(&(now.len, &now.sum)) {
                return Err(Fault::Changed(part.name().into()));
            }
        }
        Ok(())
    }

    fn write(&self, store: &Store, plan: &Plan) -> io::Result<()> {
        let at = store.0.join(PLAN);
        self.disk.moves(&at)?;
        disk::put(&at, sealed(plan)?.as_bytes())?;
        // Its name too has to be on the disk before a file moves: the project may lie on another one.
        OpenOptions::new().write(true).open(&at)?.sync_all()
    }

    /// Removes a folder only when it is one, lies in the project, and has nothing in it.
    fn unmake(&self, root: &Path, folder: &str) -> bool {
        match stands(root, folder) {
            Stands::Nothing => true,
            Stands::Folder => {
                let at = place(root, folder);
                self.disk.moves(&at).and_then(|()| fs::remove_dir(at)).is_ok()
            }
            _ => false,
        }
    }

    /// After the last file: the folders that were emptied.
    fn fold(&self, root: &Path, plan: &Plan, version: Option<&Version>) {
        let empty = version.map(|version| version.empty.iter().map(|path| folded(path)).collect());
        let empty: Vec<String> = empty.unwrap_or_default();
        for part in plan.parts.iter().filter(|part| part.then.is_none()) {
            for folder in above(&part.path).rev() {
                // Only an empty one goes, and only as far up as they are empty.
                if empty.contains(&folded(folder)) || !self.unmake(root, folder) {
                    break;
                }
            }
        }
    }

    /// Every file is where it has to be. That is written down before the clearing: what he does with them
    /// from now on is his, also when something stays. `false`: a part stays, and the plan with it.
    fn end(&self, root: &Path, store: &Store, plan: &mut Plan, how: Settled) -> bool {
        let at = store.0.join(PLAN);
        let mut said = true;
        if !plan.is_over() && at.exists() {
            plan.over = Some(how);
            said = self.write(store, plan).is_ok();
        }
        let cleared = self.clear(root, store, plan);
        if !said && !cleared {
            // A hidden folder that nobody clears is less than a plan by which his later work is taken back.
            let _ = self.disk.moves(&at).and_then(|()| fs::remove_file(at));
        }
        cleared
    }

    fn clear(&self, root: &Path, store: &Store, plan: &Plan) -> bool {
        let clear = |stage: &String| sweep_stage(root, store, &*self.disk, stage).is_ok();
        // Every one, also when the first does not go.
        let all = plan.stages.iter().filter(|stage| !clear(stage)).count() == 0;
        let at = store.0.join(PLAN);
        all && self.disk.moves(&at).is_ok()
            && match fs::remove_file(at) {
                Err(e) => e.kind() == ErrorKind::NotFound,
                Ok(()) => true,
            }
    }

    /// What a return of this project left for [`Versions::settle`]: a look at one file, for the start of
    /// the program.
    pub fn waits(&self, project: i64) -> Option<Waits> {
        match stopped(&self.store(project)) {
            Ok(plan) => plan.map(|plan| if plan.is_over() { Waits::Rest } else { Waits::Half }),
            // What it says is not known, and so it is asked.
            Err(_) => Some(Waits::Half),
        }
    }

    /// At the start of the program, and before another return: ends what a sudden end has stopped.
    /// Nothing moves unless every file is as the plan knows it. Of one that is over only the hidden folders
    /// are cleared, and there is nothing to say of it.
    pub fn settle(&self, project: i64, folder: &Path, go: Go) -> Result<Option<Ended>, Refused> {
        let _alone = self.alone();
        let store = self.store(project);
        let Some(mut plan) = stopped(&store)? else { return Ok(None) };
        let _quiet = Quiet::now();
        self.settle_it(&self.root(folder)?, &store, &mut plan, go)
    }

    fn settle_it(
        &self,
        root: &Path,
        store: &Store,
        plan: &mut Plan,
        go: Go,
    ) -> Result<Option<Ended>, Refused> {
        if plan.is_over() {
            self.clear(root, store, plan);
            return Ok(None);
        }
        let all = plan.parts.iter().filter_map(|part| part.now.as_ref()).map(|is| is.len).sum();
        let mut work = Work { go, step: Step { packs: false, done: 0, all } };
        let (mut back, mut neither, mut finished) = (vec![], vec![], true);
        for part in &plan.parts {
            let is = how(root, part, &mut work)?;
            finished &= match is {
                Found::New => true,
                Found::Absent => part.then.is_none(),
                Found::Old | Found::Neither => false,
            };
            match is {
                Found::New => back.push(part.turned(true)),
                // One that came is not there yet, and one that was there is put back.
                Found::Absent if part.now.is_some() => back.push(part.turned(false)),
                Found::Neither => neither.push(part.path.clone()),
                Found::Old | Found::Absent => {}
            }
        }
        let git = self.standing(root)?;
        let commit = git.as_ref().and_then(|git| git.commit.as_ref()) != plan.commit.as_ref();
        if commit || !neither.is_empty() {
            return Err(plan.unfinished(neither, commit));
        }
        if finished {
            // Without the version only the folders that it names as empty are not known.
            let version = store.read(plan.version).ok();
            self.fold(root, plan, version.as_ref());
            self.end(root, store, plan, Settled::Finished);
            return Ok(Some(plan.ended(Settled::Finished)));
        }
        if let Some(what) = git.and_then(|git| git.middle) {
            return Err(Refused::Middle { what });
        }
        if !back.is_empty() {
            self.take_back(root, store, plan, &back, &mut work)?;
        }
        for folder in plan.makes.iter().rev() {
            // One in which there is something by now stays.
            self.unmake(root, folder);
        }
        if let (Ok(before), Ok(mut hands)) =
            (store.read(plan.before), Hands::hold(root, &*self.disk, &[], &mut work))
        {
            for folder in &before.empty {
                // Each is held when the next one is made in it: none is made through a link.
                let _ = above(folder).chain([&**folder]).try_for_each(|folder| hands.make(folder));
            }
        }
        self.end(root, store, plan, Settled::TakenBack);
        Ok(Some(plan.ended(Settled::TakenBack)))
    }

    /// The plan stays the first one: a second would call the half of it "before".
    fn take_back(
        &self,
        root: &Path,
        store: &Store,
        plan: &mut Plan,
        back: &[Part],
        work: &mut Work,
    ) -> Result<(), Refused> {
        let moved = (|| -> Result<(), Fault> {
            let mut hands = Hands::hold(root, &*self.disk, back, work)?;
            plan.stages.push(stage_name());
            self.write(store, plan)?;
            hands.stage(store, &plan.stages[plan.stages.len() - 1], back, work)?;
            hands.exchange(back)
        })();
        moved.map_err(|why| match why {
            Fault::Refused(why) => why,
            Fault::Changed(path) => plan.unfinished(vec![path], false),
            Fault::Half(paths) => {
                let folder = plan.stages[plan.stages.len() - 1].clone();
                Refused::Half { paths, folder, before: plan.before }
            }
        })
    }

    /// He chose what to do with a return that could not be settled: from now on it is no more in the way,
    /// and both of its versions are ordinary ones. Files that no version holds stay in the hidden folder.
    pub fn abandon(&self, project: i64, folder: &Path) -> Result<(), Refused> {
        let _alone = self.alone();
        let store = self.store(project);
        if let (Ok(Some(plan)), Ok(root)) = (stopped(&store), self.root(folder)) {
            self.clear(&root, &store, &plan);
        }
        match fs::remove_file(store.0.join(PLAN)) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }
}

fn how(root: &Path, part: &Part, work: &mut Work) -> Result<Found, Refused> {
    match stands(root, &part.path) {
        // A folder where a file was, or a file where its folder was: the file itself is not there.
        Stands::Nothing | Stands::Folder | Stands::Above(_) => return Ok(Found::Absent),
        Stands::File => {}
        Stands::Link | Stands::Repository | Stands::Closed => return Ok(Found::Neither),
    }
    let Ok(file) = File::open(place(root, &part.path)) else { return Ok(Found::Neither) };
    let name = lies(&file)?;
    let (len, sum) = match sum_of(file, &mut |piece| work.on(piece.len() as u64)) {
        Ok(read) => read,
        Err(e) if matches!(or_stopped(io::Error::from(e.kind())), Refused::Stopped) => {
            return Err(Refused::Stopped);
        }
        Err(_) => return Ok(Found::Neither),
    };
    let is = Some(Is { len, sum });
    // Only the size of its letters may be another.
    let called = name.file_name() == place(root, &part.path).file_name();
    Ok(match (is == part.now, is == part.then) {
        (true, true) if called => Found::New,
        (true, _) => Found::Old,
        (_, true) => Found::New,
        _ => Found::Neither,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Kept;
    use desk_changes::Git;

    #[test]
    fn nothing_moves_that_the_version_before_does_not_hold() {
        let data = tempfile::tempdir().unwrap();
        let versions = Versions::of(data.path(), &[], Git::here());
        let store = versions.store(7);
        let is = |len, sign: &str| Is { len, sum: sign.repeat(64) };
        let Is { len, sum } = is(1, "a");
        let version = Version {
            form: FORM,
            number: 3,
            name: String::new(),
            kind: Kind::Asked,
            branch: None,
            commit: None,
            files: vec![Kept { path: "а.md".into(), len, sum, moved: false }],
            empty: vec![],
            left: vec![],
        };
        store.write(&version).unwrap();
        let kept = |path: &str, now| {
            let plan = Plan {
                form: FORM,
                version: 2,
                before: 3,
                commit: None,
                stages: vec![],
                makes: vec![],
                parts: vec![Part { path: path.into(), was: None, now: Some(now), then: None }],
                over: None,
                earlier: vec![],
                taking: None,
            };
            versions.is_kept(&store, &plan)
        };
        assert!(kept("а.md", is(1, "a")).is_ok());
        for (path, now) in [("б.md", is(1, "a")), ("а.md", is(1, "b")), ("а.md", is(2, "a"))] {
            assert!(matches!(kept(path, now), Err(Fault::Changed(of)) if of == path), "{path}");
        }
    }
}
