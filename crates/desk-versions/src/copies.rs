//! What a copy of the project for one session needs from the versions: its filling, the state of a folder,
//! a version of chosen files only, and the taking of such files into the project. The copies themselves,
//! their names and their start are kept by their own crate.

use crate::back::Goal;
use crate::compare::{Is, Stands, stands};
use crate::hands::{Fault, Part};
use crate::keep::{Packing, Work, gone, or_stopped};
use crate::look::{Left, STAGE, Seen, Why, for_git, is_database, is_key, open, place, within};
use crate::store::{Kept, Kind, Version, check, good, sum_of};
use crate::three::{Line, State, Three, three};
use crate::win::{Quiet, lies};
use crate::{Done, Go, LARGE, Refused, Step, Versions, Went};
use desk_changes::{Standing, Stop};
use desk_keys_in_files::{in_env, kind};
use desk_parcel::disk::{self, Guarded};
use desk_parcel::names::folded;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

/// Beside what the files of a copy take.
const SPARE: u64 = 64 << 20;
/// So many wait together until the disk has them.
const TOGETHER: usize = 128;

/// Which folder is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Root<'a> {
    Project(&'a Path),
    /// One that lies directly in `copies/` of the data folder. It is the only one there that is read.
    Copy(&'a Path),
}

/// What he chose from a copy.
#[derive(Debug, Clone, Copy)]
pub struct Taking<'a> {
    /// Of the copy, as the user knows it.
    pub name: &'a str,
    pub start: &'a State,
    pub copy: &'a State,
    /// The list that he has seen: with any other one nothing is done.
    pub read: &'a Three,
    /// Of its lines, by their path. Files that have to go with one go by themselves.
    pub paths: &'a [String],
}

/// How much a copy of a project would be.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Size {
    pub files: usize,
    pub bytes: u64,
    /// The longest path in the folder, in the signs that Windows counts.
    pub longest: usize,
    /// What would be missing. What did not open stands here too.
    pub left: Vec<Left>,
}

fn is_ours(path: &str) -> bool {
    good(path) && !is_key(path) && !folded(path).starts_with(&folded(STAGE))
}

/// Reads all of it. `None`: it is not there any more.
fn read(root: &Path, path: &str, work: &mut Work) -> Result<Option<Is>, Fault> {
    let read =
        open(root, path).and_then(|file| sum_of(file, &mut |piece| work.on(piece.len() as u64)));
    match read {
        Ok((len, sum)) => Ok(Some(Is { len, sum })),
        Err(e) if gone(&e) => Ok(None),
        Err(e) => match or_stopped(e) {
            Refused::Stopped => Err(Refused::Stopped.into()),
            _ => Err(Fault::Changed(path.into())),
        },
    }
}

impl Versions {
    /// The data folder and all in it stay closed, but for exactly the folder of one copy.
    fn copy(&self, folder: &Path) -> Result<PathBuf, Refused> {
        let root = folder.canonicalize().map_err(|_| Refused::NoFolder)?;
        if !root.is_dir() {
            return Err(Refused::NoFolder);
        }
        // Both are canonical: a link in `copies`, and one in its place, lead elsewhere.
        let copies = self.copies().ok_or(Refused::OfTheProgram)?;
        if root.parent() == Some(&*copies) { Ok(root) } else { Err(Refused::OfTheProgram) }
    }

    fn copies(&self) -> Option<PathBuf> {
        Some(self.folder.parent()?.canonicalize().ok()?.join("copies"))
    }

    /// What a version of a project would hold now, for a sentence before a copy is made. No file is opened.
    pub fn size(&self, folder: &Path) -> Result<Size, Refused> {
        let _quiet = Quiet::now();
        let root = self.root(folder)?;
        let Seen { files, empty, mut left, unread, .. } =
            self.seen(&root, &Stop::default(), &mut || true)?;
        if unread.iter().any(String::is_empty) {
            return Err(Refused::Unread { paths: vec![root.to_string_lossy().into_owned()] });
        }
        let closed = unread.into_iter().map(|path| Left { path, folder: true, why: Why::Unread });
        left.extend(closed);
        left.sort();
        let paths = files.iter().map(|file| &file.path).chain(&empty);
        Ok(Size {
            files: files.len(),
            bytes: files.iter().map(|file| file.len).sum(),
            longest: paths.map(|path| path.encode_utf16().count()).max().unwrap_or_default(),
            left,
        })
    }

    /// The files of a folder as they are now. A file of `start` that is there is always read, also when Git
    /// no longer lists it: otherwise it would count as gone.
    pub fn state(&self, root: Root, start: Option<&State>, go: Go) -> Result<State, Refused> {
        let _quiet = Quiet::now();
        Ok(self.state_of_folder(root, start, go)?.1)
    }

    fn state_of_folder(
        &self,
        root: Root,
        start: Option<&State>,
        go: Go,
    ) -> Result<(PathBuf, State, Option<Standing>), Refused> {
        let none = Step { packs: false, done: 0, all: 0 };
        let mut on = || go(none);
        let (root, seen) = match root {
            Root::Project(folder) => {
                let root = self.root(folder)?;
                let seen = self.seen(&root, &Stop::default(), &mut on)?;
                (root, seen)
            }
            Root::Copy(folder) => {
                let root = self.copy(folder)?;
                // One above would be asked otherwise, and for it a copy can be something to ignore.
                let own = root.join(".git").symlink_metadata().is_ok();
                let mut git = self.git.clone();
                if let Some(copies) = self.copies() {
                    git.set("GIT_CEILING_DIRECTORIES", for_git(&copies));
                }
                let seen = self.seen_by(own.then_some(&git), &root, &Stop::default(), &mut on)?;
                (root, seen)
            }
        };
        if seen.unread.iter().any(String::is_empty) {
            return Err(Refused::Unread { paths: vec![root.to_string_lossy().into_owned()] });
        }
        let Seen { files: found, empty, mut left, unread, git } = seen;
        let mut all: Vec<_> = found.into_iter().map(|file| (file.path, file.len)).collect();
        let has: HashSet<_> = all.iter().map(|(path, _)| folded(path)).collect();
        for path in start.iter().flat_map(|start| start.files.keys()) {
            if !has.contains(&folded(path)) {
                all.extend(unlisted(&root, path, &left));
            }
        }

        let mut work =
            Work { go, step: Step { all: all.iter().map(|(_, len)| len).sum(), ..none } };
        let mut files = BTreeMap::new();
        let mut closed: Vec<_> = unread.into_iter().map(|path| (path, true)).collect();
        for (path, _) in all {
            match read(&root, &path, &mut work) {
                Ok(Some(is)) => _ = files.insert(path, is),
                Ok(None) => {}
                Err(Fault::Refused(why)) => return Err(why),
                Err(_) => closed.push((path, false)),
            }
        }
        let read: HashSet<_> = files.keys().map(|path| folded(path)).collect();
        let why = Why::Unread;
        for (path, folder) in closed {
            // It said "ignored" before, or nothing.
            left.retain(|left| left.path != path);
            left.push(Left { folder: folder && place(&root, &path).is_dir(), path, why });
        }
        left.retain(|left| !read.contains(&folded(&left.path)));
        left.sort();
        Ok((root, State { files, empty, left }, git))
    }

    /// What a version holds.
    pub fn state_of(&self, project: i64, number: u64) -> Result<State, Refused> {
        let Version { files, empty, left, .. } = self.store(project).read(number)?;
        let files = files.into_iter().map(|Kept { path, len, sum, .. }| (path, Is { len, sum }));
        Ok(State { files: files.collect(), empty, left })
    }

    /// Fills an empty folder of a copy with a version, and says what is in it now: the start of the copy.
    /// What stops in the middle stays there as it is, and is removed by the one who made the folder.
    pub fn lay_out(
        &self,
        project: i64,
        number: u64,
        into: &Path,
        go: Go,
    ) -> Result<State, Refused> {
        let _alone = self.alone();
        let _quiet = Quiet::now();
        let root = self.copy(into)?;
        if let Some(there) = fs::read_dir(&root)?.next() {
            let paths = vec![there?.file_name().to_string_lossy().into_owned()];
            return Err(Refused::Blocked { paths });
        }
        let store = self.store(project);
        let mut version = store.read_whole(number)?;
        // By the list of today: an older version can hold what is a key now.
        let (files, keys): (Vec<_>, _) = version.files.into_iter().partition(|f| !is_key(&f.path));
        let keys = keys.into_iter().map(|file| file.path);
        version.left.extend(keys.map(|path| Left { path, folder: false, why: Why::Key }));
        version.left.sort();

        let all = files.iter().map(|file| file.len).sum();
        let (needed, free) = (all + SPARE, self.disk.room(&root)?.free);
        if needed > free {
            return Err(Refused::NoRoom { needed, free });
        }
        let mut work = Work { go, step: Step { packs: true, done: 0, all } };
        for some in files.chunks(TOGETHER) {
            let mut made = vec![];
            for file in some {
                let at = place(&root, &file.path);
                fs::create_dir_all(at.parent().unwrap_or(&root))?;
                let mut to = Guarded { file: File::create_new(&at)?, disk: &*self.disk };
                store.unpack(file, &mut to)?;
                made.push(at);
                work.on(file.len).map_err(or_stopped)?;
            }
            disk::settle(&made)?;
            for (file, at) in some.iter().zip(&made) {
                let (len, sum) =
                    sum_of(disk::read(at)?, &mut |_| work.on(0)).map_err(or_stopped)?;
                if (len, &sum) != (file.len, &file.sum) {
                    return Err(Refused::Disk { code: 0 });
                }
            }
        }
        for folder in &version.empty {
            fs::create_dir_all(place(&root, folder))?;
        }
        let files = files.into_iter().map(|Kept { path, len, sum, .. }| (path, Is { len, sum }));
        Ok(State { files: files.collect(), empty: version.empty, left: version.left })
    }

    /// Keeps these files of a copy, and only when they are as in `read`. One that is gone there has to be
    /// gone still. Nobody can return to such a version: see [`Versions::take`].
    pub fn keep_from(
        &self,
        project: i64,
        copy: &Path,
        read: &State,
        paths: &[String],
        name: &str,
        go: Go,
    ) -> Result<Done, Refused> {
        let _alone = self.alone();
        let _quiet = Quiet::now();
        let root = self.copy(copy)?;
        if paths.is_empty() {
            return Err(Refused::Nothing);
        }
        let (mut files, mut seen, mut other) = (vec![], HashSet::new(), vec![]);
        for path in paths.iter().filter(|path| seen.insert(folded(path))) {
            if !is_ours(path) {
                return Err(Refused::Blocked { paths: vec![path.clone()] });
            }
            match read.files.get(path) {
                Some(Is { len, sum }) => {
                    let (path, sum) = (path.clone(), sum.clone());
                    files.push(Kept { path, len: *len, sum, moved: false });
                }
                None => match stands(&root, path) {
                    Stands::Nothing | Stands::Folder | Stands::Above(_) => {}
                    _ => other.push(path.clone()),
                },
            }
        }
        if !other.is_empty() {
            return Err(Refused::Moved { paths: other });
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));

        let made = self.of_project(project);
        let fresh = !made.exists();
        fs::create_dir_all(&made)?;
        let done = self.pack_some(project, &root, files, read, name, go);
        if fresh && done.is_err() {
            // Only when nothing is in it.
            let _ = fs::remove_dir(made.join("contents"));
            let _ = fs::remove_dir(&made);
        }
        done
    }

    fn pack_some(
        &self,
        project: i64,
        root: &Path,
        files: Vec<Kept>,
        state: &State,
        name: &str,
        go: Go,
    ) -> Result<Done, Refused> {
        let store = self.store(project);
        let all = files.iter().map(|file| file.len).sum();
        let mut work = Work { go, step: Step { packs: false, done: 0, all } };
        // All are read, also those whose contents are in the store: the copy may have changed since.
        let (mut other, mut new, mut has) = (vec![], vec![], HashSet::new());
        for file in &files {
            let want = Is { len: file.len, sum: file.sum.clone() };
            match read(root, &file.path, &mut work) {
                Ok(Some(is)) if is == want => {}
                Err(Fault::Refused(why)) => return Err(why),
                _ => {
                    other.push(file.path.clone());
                    continue;
                }
            }
            if has.insert(&file.sum) {
                // The copy can be removed after this, so it has to be there for sure.
                let at = store.content(&file.sum);
                if check(&at, &file.sum, file.len, &mut io::sink()).is_err() {
                    new.push(file);
                }
            }
        }
        if !other.is_empty() {
            return Err(Refused::Moved { paths: other });
        }
        let bytes = new.iter().map(|file| file.len).sum();
        let (needed, free) = (bytes + SPARE, self.disk.room(&store.0)?.free);
        if needed > free {
            return Err(Refused::NoRoom { needed, free });
        }
        work.step = Step { packs: true, done: 0, all: bytes };
        let mut packing = Packing::begin(&store, &*self.disk)?;
        for file in new {
            let moved = || Refused::Moved { paths: vec![file.path.clone()] };
            let from = open(root, &file.path).map_err(|_| moved())?;
            if packing.pack(from, &mut work)? != (file.len, file.sum.clone()) {
                return Err(moved());
            }
        }
        let version = Version {
            form: 0,
            number: store.next()?,
            name: String::new(),
            kind: Kind::FromCopy { name: name.trim().into() },
            branch: None,
            commit: None,
            files,
            // The end of a taking asks it which folders stay with nothing in them.
            empty: state.empty.clone(),
            left: state.left.clone(),
        };
        packing.end(&version)?;
        let perhaps = version.files.iter().filter(|file| kind(&file.path).is_some());
        Ok(Done {
            number: version.number,
            files: version.files.len(),
            added: packing.added,
            perhaps: perhaps.map(|file| file.path.clone()).collect(),
            moved: vec![],
            left: version.left,
        })
    }

    /// Puts the chosen files of a copy into the project: a return, but of these alone. Their contents come
    /// from the version `number`, which [`Versions::keep_from`] made. What was there is kept first. The
    /// folder of the copy is not needed.
    pub fn take(
        &self,
        project: i64,
        number: u64,
        folder: &Path,
        what: &Taking,
        go: Go,
    ) -> Result<Went, Refused> {
        let _alone = self.alone();
        let quiet = Quiet::now();
        let root = self.root(folder)?;
        let store = self.store(project);
        let earlier = self.settled(&root, &store, &mut *go)?;
        let version = store.read(number)?;
        let look = |go: Go| -> Result<(Three, Option<Standing>), Refused> {
            let (_, now, git) =
                self.state_of_folder(Root::Project(folder), Some(what.start), go)?;
            Ok((three(what.start, what.copy, &now), git))
        };
        let (now, git) = look(&mut *go)?;
        if let Some(what) = git.as_ref().and_then(|git| git.middle) {
            return Err(Refused::Middle { what });
        }
        if now != *what.read {
            return Err(Refused::OtherThree { now: now.into() });
        }
        let parts = chosen(&now, what.paths)?;
        if parts.is_empty() {
            return Err(Refused::Same);
        }
        let holds: HashMap<_, _> =
            version.files.iter().map(|file| (folded(&file.path), (file.len, &file.sum))).collect();
        let lacks = |part: &&Part| {
            let then = part.then.as_ref().map(|is| (is.len, &is.sum));
            then.is_some() && then.as_ref() != holds.get(&folded(&part.path))
        };
        let paths: Vec<_> = parts.iter().filter(lacks).map(|part| part.path.clone()).collect();
        if !paths.is_empty() {
            return Err(Refused::Moved { paths });
        }

        let name = what.name.to_owned();
        let goal = Goal {
            version: &version,
            git: &git,
            kind: Kind::BeforeTaking { version: number, name: name.clone() },
            taking: Some(name),
        };
        match self.carry(project, &root, &store, &goal, parts, earlier, quiet, &mut *go) {
            Ok(went) => Ok(went),
            Err(Fault::Refused(why)) => Err(why),
            Err(Fault::Half(paths)) => Err(Refused::Held { paths }),
            // Somebody was faster than the holding.
            Err(Fault::Changed(_)) => Err(Refused::OtherThree { now: look(go)?.0.into() }),
        }
    }
}

/// A file of the start that is there and that Git or we do not list any more, with the name that it has.
/// Nothing: it is not there, or it is left out for another reason.
fn unlisted(root: &Path, path: &str, left: &[Left]) -> Option<(String, u64)> {
    let known = folded(path);
    let name = path.rsplit('/').next().unwrap_or_default();
    let why = left.iter().find(|left| within(&known, &folded(&left.path))).map(|l| l.why);
    let only_unlisted = matches!(why, None | Some(Why::Ignored | Why::MadeAgain | Why::Late));
    if !only_unlisted || is_key(path) || in_env(path) || is_database(name) || !good(path) {
        return None;
    }
    if !matches!(stands(root, path), Stands::File) {
        return None;
    }
    let Ok(file) = open(root, path) else {
        // It is said as one that did not open.
        return Some((path.into(), 0));
    };
    let (len, lies) = (file.metadata().ok()?.len(), lies(&file).ok()?);
    let called = lies.strip_prefix(root).ok()?.to_str()?.replace('\\', "/");
    (len <= LARGE).then_some((called, len))
}

/// The lines with these paths, and the files that have to go with them.
fn chosen(list: &Three, paths: &[String]) -> Result<Vec<Part>, Refused> {
    let lines = [&list.gone, &list.changed, &list.come, &list.both];
    let all: HashMap<_, &Line> =
        lines.into_iter().flatten().map(|line| (folded(&line.path), line)).collect();
    let (mut parts, mut blocked) = (BTreeMap::new(), vec![]);
    let mut wait: Vec<_> = paths.iter().collect();
    while let Some(path) = wait.pop() {
        let known = folded(path);
        if parts.contains_key(&known) {
            continue;
        }
        let Some(line) = all.get(&known).filter(|line| is_ours(&line.path)) else {
            blocked.push(path.clone());
            continue;
        };
        wait.extend(&line.needs);
        let (path, was) = (line.path.clone(), line.was.clone());
        let (now, then) = (line.project.clone(), line.copy.clone());
        parts.insert(known, Part { path, was, now, then });
    }
    if blocked.is_empty() {
        Ok(parts.into_values().collect())
    } else {
        Err(Refused::Blocked { paths: blocked })
    }
}
