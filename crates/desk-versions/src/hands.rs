//! The files and folders that a return holds, moves and gives back.

use crate::back::above;
use crate::compare::Is;
use crate::keep::{Work, or_stopped};
use crate::look::{STAGE, place};
use crate::store::{Kept, Store, check, sum_of};
use crate::{Refused, Step, win};
use desk_parcel::disk::{self, Disk, Guarded};
use desk_parcel::names::folded;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

/// An antivirus or a search lets a file go in less.
const PATIENCE: Duration = Duration::from_secs(1);
/// Beside what the new files take.
const SPARE: u64 = 16 << 20;
/// In the hidden folder: what was there, and what comes.
const OLD: &str = "old-";
const NEW: &str = "new-";

/// One file that a return touches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub path: String,
    /// The name that it has now, when only the size of its letters is another.
    pub was: Option<String>,
    pub now: Option<Is>,
    pub then: Option<Is>,
}

impl Part {
    /// Under which it is there now.
    pub fn name(&self) -> &str {
        self.was.as_ref().unwrap_or(&self.path)
    }

    /// The way back. `is_new`: the new file is there, otherwise none is.
    pub fn turned(&self, is_new: bool) -> Self {
        Self {
            path: self.name().into(),
            was: self.was.is_some().then(|| self.path.clone()).filter(|_| is_new),
            now: self.then.clone().filter(|_| is_new),
            then: self.now.clone(),
        }
    }
}

/// Why it did not go on. But for `Half` everything is where it was.
#[derive(Debug)]
pub enum Fault {
    Refused(Refused),
    /// This one is not as the list says.
    Changed(String),
    /// These could not be put back.
    Half(Vec<String>),
}

impl From<Refused> for Fault {
    fn from(why: Refused) -> Self {
        Self::Refused(why)
    }
}

impl From<io::Error> for Fault {
    fn from(e: io::Error) -> Self {
        Self::Refused(or_stopped(e))
    }
}

/// What was done, for the way back.
enum Did {
    Moved { part: usize, new: bool, from: PathBuf },
    Made(String),
    Cleared(String),
}

pub struct Hands<'a> {
    root: &'a Path,
    disk: &'a dyn Disk,
    /// By the folded path; that of the project is the empty one.
    folders: HashMap<String, File>,
    /// By the number of the part: what was there, and what comes.
    old: HashMap<usize, File>,
    new: HashMap<usize, File>,
    stage: PathBuf,
    did: Vec<Did>,
}

/// Opens all of them, and waits a moment for those that somebody else has.
fn open_all<'p, T>(
    paths: impl Iterator<Item = (T, &'p str)>,
    open: impl Fn(&str) -> Result<File, Fault>,
) -> Result<Vec<(T, File)>, Fault> {
    let begun = Instant::now();
    let (mut held, mut waits) = (vec![], paths.collect::<Vec<_>>());
    loop {
        let mut still = vec![];
        for (id, path) in waits {
            match open(path) {
                Ok(file) => held.push((id, file)),
                Err(Fault::Refused(Refused::Held { .. })) => still.push((id, path)),
                Err(why) => return Err(why),
            }
        }
        waits = still;
        if waits.is_empty() {
            return Ok(held);
        }
        if begun.elapsed() > PATIENCE {
            let paths = waits.into_iter().map(|(_, path)| path.into()).collect();
            return Err(Refused::Held { paths }.into());
        }
        thread::sleep(Duration::from_millis(50));
    }
}

fn not_opened(e: io::Error, path: &str) -> Fault {
    let paths = vec![path.to_owned()];
    match e.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => Fault::Changed(path.into()),
        _ if win::is_held(&e) => Refused::Held { paths }.into(),
        ErrorKind::PermissionDenied => Refused::Unread { paths }.into(),
        _ => e.into(),
    }
}

/// Exactly there, and not through a link.
fn lies_at(file: &File, at: &Path) -> io::Result<bool> {
    Ok(folded(&win::lies(file)?.to_string_lossy()) == folded(&at.to_string_lossy()))
}

fn hold_file(root: &Path, path: &str) -> Result<File, Fault> {
    let at = place(root, path);
    let file = win::hold(&at).map_err(|e| not_opened(e, path))?;
    let is = file.metadata()?.is_file() && lies_at(&file, &at)?;
    if is { Ok(file) } else { Err(Fault::Changed(path.into())) }
}

fn hold_folder(root: &Path, path: &str) -> Result<File, Fault> {
    let at = place(root, path);
    let folder = win::hold_folder(&at).map_err(|e| not_opened(e, path))?;
    let about = folder.metadata()?;
    let is = about.is_dir() && !about.is_symlink() && lies_at(&folder, &at)?;
    if is { Ok(folder) } else { Err(Fault::Changed(path.into())) }
}

fn sum_held(mut file: &File, work: &mut Work) -> io::Result<Is> {
    file.seek(SeekFrom::Start(0))?;
    let (len, sum) = sum_of(file, &mut |piece| work.on(piece.len() as u64))?;
    Ok(Is { len, sum })
}

impl<'a> Hands<'a> {
    /// Takes each file that is there and each folder on the way to one, and looks that they are those of
    /// the list.
    pub fn hold(
        root: &'a Path,
        disk: &'a dyn Disk,
        parts: &[Part],
        work: &mut Work,
    ) -> Result<Self, Fault> {
        let mut ways = HashMap::from([(String::new(), "")]);
        for part in parts {
            for folder in above(&part.path) {
                // A file in the place of a folder is a part of its own.
                let known = folded(folder);
                if !ways.contains_key(&known) && !place(root, folder).is_dir() {
                    break;
                }
                ways.insert(known, folder);
            }
        }
        let folders = open_all(ways.into_iter(), |path| hold_folder(root, path))?;
        let there = parts.iter().enumerate().filter(|(_, part)| part.now.is_some());
        let old = open_all(there.map(|(n, part)| (n, part.name())), |path| hold_file(root, path))?;
        for (n, file) in &old {
            if Some(sum_held(file, work)?) != parts[*n].now {
                return Err(Fault::Changed(parts[*n].name().into()));
            }
        }
        Ok(Self {
            root,
            disk,
            folders: folders.into_iter().collect(),
            old: old.into_iter().collect(),
            new: HashMap::new(),
            stage: PathBuf::new(),
            did: vec![],
        })
    }

    /// The folders that the new files need and that are not there, the outer ones first.
    pub fn to_make(&self, parts: &[Part]) -> Vec<String> {
        let mut all = vec![];
        for part in parts.iter().filter(|part| part.then.is_some()) {
            for folder in above(&part.path) {
                let known = folded(folder);
                let new = all.iter().all(|one: &String| folded(one) != known);
                if new && !self.folders.contains_key(&known) {
                    all.push(folder.to_owned());
                }
            }
        }
        all
    }

    /// Makes the hidden folder and in it all new files, whole and on the disk. Before that it looks that
    /// each file that will go is in the store: nothing is moved that is not there too.
    pub fn stage(
        &mut self,
        store: &Store,
        name: &str,
        parts: &[Part],
        work: &mut Work,
    ) -> Result<(), Fault> {
        for now in parts.iter().filter_map(|part| part.now.as_ref()) {
            check(&store.content(&now.sum), &now.sum, now.len, &mut io::sink())?;
            work.on(0)?;
        }
        let all = parts.iter().filter_map(|part| part.then.as_ref()).map(|is| is.len).sum();
        let (needed, free) = (all + SPARE, self.disk.room(self.root)?.free);
        if needed > free {
            return Err(Refused::NoRoom { needed, free }.into());
        }
        work.step = Step { packs: true, done: 0, all };

        let stage = self.root.join(name);
        self.disk.moves(&stage)?;
        // It is an error when one is there.
        fs::create_dir(&stage)?;
        disk::hide(&stage)?;
        self.folders.insert(folded(name), hold_folder(self.root, name)?);
        // Git sees nothing of it meanwhile.
        fs::write(stage.join(".gitignore"), "*\n")?;
        let mut made = vec![];
        for (n, part) in parts.iter().enumerate() {
            let Some(then) = &part.then else { continue };
            let at = stage.join(format!("{NEW}{n}"));
            let mut to = Guarded { file: File::create_new(&at)?, disk: self.disk };
            let (len, sum) = (then.len, then.sum.clone());
            store.unpack(&Kept { path: part.path.clone(), len, sum, moved: false }, &mut to)?;
            made.push(at);
            work.on(len)?;
        }
        disk::settle(&made)?;
        let names: Vec<_> = (0..parts.len())
            .filter(|n| parts[*n].then.is_some())
            .map(|n| (n, format!("{name}/{NEW}{n}")))
            .collect();
        let new = open_all(names.iter().map(|(n, path)| (*n, path.as_str())), |path| {
            hold_file(self.root, path)
        })?;
        for (n, _) in &new {
            // From the disk itself, and nobody can write in it any more.
            let read = disk::read(&stage.join(format!("{NEW}{n}")))?;
            let (len, sum) = sum_of(read, &mut |_| work.on(0))?;
            if Some(Is { len, sum }) != parts[*n].then {
                return Err(Refused::Disk { code: 0 }.into());
            }
        }
        self.new = new.into_iter().collect();
        self.stage = stage;
        Ok(())
    }

    /// Moves all of them, or puts back what it has moved.
    pub fn exchange(&mut self, parts: &[Part]) -> Result<(), Fault> {
        let Err(why) = self.forward(parts) else { return Ok(()) };
        let half = self.back(parts);
        Err(if half.is_empty() { why } else { Fault::Half(half) })
    }

    fn forward(&mut self, parts: &[Part]) -> Result<(), Fault> {
        let all = || parts.iter().enumerate();
        for (n, part) in all().filter(|(_, part)| part.then.is_none()) {
            self.aside(n, part)?;
        }
        for (_, part) in all().filter(|(_, part)| part.now.is_none() && part.then.is_some()) {
            if place(self.root, &part.path).is_dir() {
                self.clear(&part.path)?;
            }
        }
        for (n, part) in all().filter(|(_, part)| part.now.is_some() && part.then.is_some()) {
            self.aside(n, part)?;
            self.comes(n, part)?;
        }
        for (n, part) in all().filter(|(_, part)| part.now.is_none() && part.then.is_some()) {
            for folder in above(&part.path) {
                self.make(folder)?;
            }
            self.comes(n, part)?;
        }
        Ok(())
    }

    fn aside(&mut self, n: usize, part: &Part) -> Result<(), Fault> {
        let (from, to) = (place(self.root, part.name()), self.stage.join(format!("{OLD}{n}")));
        self.disk.moves(&to)?;
        win::name(&self.old[&n], &to)?;
        self.did.push(Did::Moved { part: n, new: false, from });
        Ok(())
    }

    /// It never takes the place of another file.
    fn comes(&mut self, n: usize, part: &Part) -> Result<(), Fault> {
        let (from, to) = (self.stage.join(format!("{NEW}{n}")), place(self.root, &part.path));
        self.disk.moves(&to)?;
        win::name(&self.new[&n], &to).map_err(|e| match e.kind() {
            ErrorKind::AlreadyExists => Fault::Changed(part.path.clone()),
            _ => e.into(),
        })?;
        self.did.push(Did::Moved { part: n, new: true, from });
        Ok(())
    }

    pub fn make(&mut self, folder: &str) -> Result<(), Fault> {
        let known = folded(folder);
        if self.folders.contains_key(&known) {
            return Ok(());
        }
        let at = place(self.root, folder);
        self.disk.moves(&at)?;
        match fs::create_dir(&at) {
            Ok(()) => self.did.push(Did::Made(folder.into())),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.into()),
        }
        self.folders.insert(known, hold_folder(self.root, folder)?);
        Ok(())
    }

    /// A folder in the place of a file. Only folders are in it by now; with anything else it stays.
    fn clear(&mut self, folder: &str) -> Result<(), Fault> {
        let at = place(self.root, folder);
        for entry in fs::read_dir(&at)? {
            let entry = entry?;
            let path = format!("{folder}/{}", entry.file_name().to_string_lossy());
            if !entry.file_type()?.is_dir() {
                return Err(Fault::Changed(path));
            }
            self.clear(&path)?;
        }
        self.disk.moves(&at)?;
        // Nobody can remove what is held, and so neither can we.
        self.folders.remove(&folded(folder));
        fs::remove_dir(&at).map_err(|e| not_opened(e, folder))?;
        self.did.push(Did::Cleared(folder.into()));
        Ok(())
    }

    /// Gives the files that are not where they were.
    fn back(&mut self, parts: &[Part]) -> Vec<String> {
        // Folders that are there again and could not be held: a link may stand in their place.
        let (mut half, mut loose) = (vec![], Vec::<String>::new());
        while let Some(did) = self.did.pop() {
            match did {
                Did::Moved { part, new, from } => {
                    let file = if new { &self.new[&part] } else { &self.old[&part] };
                    let open = !new
                        && above(parts[part].name()).any(|folder| loose.contains(&folded(folder)));
                    let moved = !open
                        && self.disk.moves(&from).and_then(|()| win::name(file, &from)).is_ok();
                    if !moved {
                        half.push(parts[part].path.clone());
                    }
                }
                Did::Made(folder) => {
                    self.folders.remove(&folded(&folder));
                    // With something of somebody else in it, it stays.
                    let _ = fs::remove_dir(place(self.root, &folder));
                }
                Did::Cleared(folder) => {
                    if above(&folder).any(|one| loose.contains(&folded(one))) {
                        loose.push(folded(&folder));
                        continue;
                    }
                    let _ = fs::create_dir(place(self.root, &folder));
                    match hold_folder(self.root, &folder) {
                        Ok(held) => _ = self.folders.insert(folded(&folder), held),
                        Err(_) => loose.push(folded(&folder)),
                    }
                }
            }
        }
        half.sort();
        half.dedup();
        half
    }
}

/// Removes a hidden folder of ours. What was put aside goes only when the store holds it.
pub fn sweep_stage(root: &Path, store: &Store, disk: &dyn Disk, name: &str) -> Result<(), Fault> {
    let at = root.join(name);
    match at.symlink_metadata() {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Ok(about) if name.starts_with(STAGE) && about.is_dir() => {}
        _ => return Err(Fault::Changed(name.into())),
    }
    let held = hold_folder(root, name)?;
    let mut go = |_| true;
    let mut work = Work { go: &mut go, step: Step { packs: false, done: 0, all: 0 } };
    let (mut ignores, mut stays) = (None, None);
    for entry in fs::read_dir(&at)? {
        let entry = entry?;
        let file = entry.file_name().to_string_lossy().into_owned();
        let path = format!("{name}/{file}");
        if file == ".gitignore" {
            ignores = Some(path);
            continue;
        }
        let mut one = || -> Result<(), Fault> {
            let held = hold_file(root, &path)?;
            if file.starts_with(OLD) {
                let is = sum_held(&held, &mut work)?;
                check(&store.content(&is.sum), &is.sum, is.len, &mut io::sink())?;
            } else if !file.starts_with(NEW) {
                return Err(Fault::Changed(path.clone()));
            }
            disk.moves(&place(root, &path))?;
            Ok(win::remove(held)?)
        };
        stays = one().err().or(stays);
    }
    if let Some(why) = stays {
        return Err(why);
    }
    // The last, so that Git never sees the rest.
    if let Some(path) = ignores {
        win::remove(hold_file(root, &path)?)?;
    }
    drop(held);
    disk.moves(&at)?;
    Ok(fs::remove_dir(&at)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::for_git;
    use std::process::Command;

    /// The folders on the way are held before it, so a return does not come so far.
    #[test]
    fn a_file_that_lies_somewhere_else_is_not_held() {
        let (place, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let root = place.path().canonicalize().unwrap();
        for folder in [&*root, other.path()] {
            fs::write(folder.join("а.md"), "1").unwrap();
        }
        let link = [root.join("връзка"), other.path().canonicalize().unwrap()];
        let made = Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args(link.iter().map(|path| for_git(path)))
            .output();
        assert!(made.unwrap().status.success());
        assert!(hold_file(&root, "а.md").is_ok());
        let held = hold_file(&root, "връзка/а.md");
        assert!(matches!(&held, Err(Fault::Changed(path)) if path == "връзка/а.md"), "{held:?}");
    }
}
