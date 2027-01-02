//! Makes a version. It reads the project and writes only in the data folder.

use crate::back::stopped;
use crate::look::{Found, Left, Seen, Why, open, place};
use crate::store::{Kept, Kind, Store, Version, check, sum_of};
use crate::win::Quiet;
use crate::{Go, MUCH, Refused, Step, Versions};
use desk_changes::Stop;
use desk_keys_in_files::kind;
use desk_parcel::disk::{self, Guarded};
use desk_parcel::names::folded;
use flate2::Compression;
use flate2::write::ZlibEncoder;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

/// So many wait together until the disk has them: it takes them faster so.
const TOGETHER: usize = 128;
/// Beside what the contents may take.
const SPARE: u64 = 64 << 20;

/// What he asked for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ask {
    pub name: String,
    /// What did not open and may stay out: the paths of [`Refused::Unread`].
    pub without: Vec<String>,
    /// He was told how much it is.
    pub much: bool,
    /// It is the start of the copy with this name.
    pub copy: Option<String>,
}

/// What was kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Done {
    pub number: u64,
    pub files: usize,
    /// What came to the disk, packed.
    pub added: u64,
    pub left: Vec<Left>,
    /// Kept with a name that may be that of a key.
    pub perhaps: Vec<String>,
    /// Somebody wrote in these while they were kept.
    pub moved: Vec<String>,
}

/// What is kept before a return.
pub(crate) struct Before<'a> {
    pub kind: Kind,
    /// Every file that the return touches, also one that would stay out otherwise.
    pub touched: &'a [String],
}

/// A work that can be given up.
pub(crate) struct Work<'a> {
    pub go: Go<'a>,
    pub step: Step,
}

impl Work<'_> {
    pub fn on(&mut self, bytes: u64) -> io::Result<()> {
        self.step.done += bytes;
        if (self.go)(self.step) { Ok(()) } else { Err(ErrorKind::Interrupted.into()) }
    }
}

/// `Interrupted` is ours: a system call that is broken off is asked again below us.
pub(crate) fn or_stopped(e: io::Error) -> Refused {
    if e.kind() == ErrorKind::Interrupted && e.raw_os_error().is_none() {
        Refused::Stopped
    } else {
        e.into()
    }
}

/// Contents on the way: in `new/` until all are there, so that an end in the middle leaves nothing that
/// looks like a part of a version.
pub(crate) struct Packing<'a> {
    store: &'a Store,
    new: PathBuf,
    disk: &'a dyn disk::Disk,
    /// How many were begun: each has a name of its own there.
    begun: u64,
    waits: Vec<(PathBuf, String, u64)>,
    /// By the sum: where it lies now.
    packed: HashMap<String, PathBuf>,
    named: Vec<PathBuf>,
    pub added: u64,
    done: bool,
}

impl<'a> Packing<'a> {
    pub fn begin(store: &'a Store, disk: &'a dyn disk::Disk) -> io::Result<Self> {
        let new = store.0.join("new");
        // What an end in the middle left.
        match fs::remove_dir_all(&new) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
            _ => fs::create_dir_all(&new)?,
        }
        let (waits, packed, named) = (vec![], HashMap::new(), vec![]);
        Ok(Self { store, new, disk, begun: 0, waits, packed, named, added: 0, done: false })
    }

    /// Reads the file once more and packs what it has now.
    pub fn pack(&mut self, file: File, work: &mut Work) -> Result<(u64, String), Refused> {
        let at = self.new.join(self.begun.to_string());
        self.begun += 1;
        let to = Guarded { file: File::create(&at)?, disk: self.disk };
        let mut to = ZlibEncoder::new(to, Compression::fast());
        let (len, sum) = sum_of(file, &mut |piece| {
            to.write_all(piece)?;
            work.on(piece.len() as u64)
        })
        .map_err(or_stopped)?;
        let to = to.finish()?.file;
        self.added += to.metadata()?.len();
        self.waits.push((at, sum.clone(), len));
        if self.waits.len() == TOGETHER {
            self.settle()?;
        }
        Ok((len, sum))
    }

    /// Waits until the disk has them, and reads them back.
    fn settle(&mut self) -> Result<(), Refused> {
        let paths: Vec<_> = self.waits.iter().map(|(at, ..)| at.clone()).collect();
        disk::settle(&paths)?;
        for (at, sum, len) in self.waits.drain(..) {
            check(&at, &sum, len, &mut io::sink())?;
            self.packed.insert(sum, at);
        }
        Ok(())
    }

    /// Gives all of them their names, and then writes the version that names them.
    pub fn end(&mut self, version: &Version) -> Result<(), Refused> {
        self.settle()?;
        for (sum, at) in &self.packed {
            let to = self.store.content(sum);
            fs::create_dir_all(to.parent().unwrap_or(&to))?;
            self.disk.moves(&to)?;
            // A damaged one that was there gives its place.
            let new = !to.exists();
            fs::rename(at, &to)?;
            if new {
                self.named.push(to);
            }
        }
        self.disk.takes(version.files.len() as u64 * 100)?;
        self.store.write(version)?;
        self.done = true;
        Ok(())
    }
}

impl Drop for Packing<'_> {
    fn drop(&mut self) {
        if !self.done {
            for content in &self.named {
                let _ = fs::remove_file(content);
            }
        }
        let _ = fs::remove_dir_all(&self.new);
    }
}

/// Whether a file is not there any more. All else that prevents the reading is said.
pub(crate) fn gone(e: &io::Error) -> bool {
    matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
}

impl Versions {
    /// Keeps the files of a project as they are now.
    pub fn keep(&self, project: i64, folder: &Path, ask: &Ask, go: Go) -> Result<Done, Refused> {
        let _alone = self.alone();
        let _quiet = Quiet::now();
        // Of a half state: what waits in the hidden folder would be missing in it, and nothing would say so.
        if let Some(plan) = stopped(&self.store(project))?.filter(|plan| !plan.is_over()) {
            return Err(plan.into());
        }
        self.keep_it(project, &self.root(folder)?, ask, None, go)
    }

    /// Before a return nobody is asked anything: what does not open and is not touched is named, a large
    /// one is not too much, and an old content that is damaged is packed anew.
    pub(crate) fn keep_it(
        &self,
        project: i64,
        root: &Path,
        ask: &Ask,
        before: Option<&Before>,
        go: Go,
    ) -> Result<Done, Refused> {
        let mut seen = self.look(root, &mut *go)?;
        // By the folded name: a folder can be written otherwise in the version than it is here.
        let all: HashSet<_> =
            before.iter().flat_map(|b| b.touched).map(|path| folded(path)).collect();
        let touched = |path: &String| all.contains(&folded(path));
        let known: HashSet<_> = seen.files.iter().map(|file| folded(&file.path)).collect();
        for path in before.iter().flat_map(|b| b.touched).filter(|p| !known.contains(&folded(p))) {
            seen.files.push(Found::new(path.clone(), &place(root, path).symlink_metadata()?));
        }
        let out = |path: &String| {
            if before.is_some() { !touched(path) } else { ask.without.contains(path) }
        };
        let mut unread: Vec<_> = seen.unread.iter().filter(|path| !out(path)).cloned().collect();

        // First all are read: so it is known how much is new.
        let mut sums = HashMap::new();
        let all = seen.files.iter().map(|file| file.len).sum();
        let mut work = Work { go, step: Step { packs: false, done: 0, all } };
        for file in &seen.files {
            let read = open(root, &file.path)
                .and_then(|from| sum_of(from, &mut |piece| work.on(piece.len() as u64)));
            match read {
                Ok(read) => {
                    sums.insert(file.path.clone(), read);
                }
                Err(e) if matches!(or_stopped(io::Error::from(e.kind())), Refused::Stopped) => {
                    return Err(Refused::Stopped);
                }
                Err(e) if gone(&e) => {}
                Err(_) if out(&file.path) => seen.unread.push(file.path.clone()),
                Err(_) => unread.push(file.path.clone()),
            }
        }
        if !unread.is_empty() {
            return Err(Refused::Unread { paths: unread });
        }
        if sums.is_empty() && before.is_none() {
            return Err(Refused::Nothing);
        }

        let made = self.of_project(project);
        let fresh = !made.exists();
        fs::create_dir_all(&made)?;
        let store = self.store(project);
        let done = self.pack(root, &store, &seen, sums, ask, before, &mut work);
        if fresh && done.is_err() {
            // Only when nothing is in it.
            let _ = fs::remove_dir(store.0.join("contents"));
            let _ = fs::remove_dir(&made);
        }
        done
    }

    fn look(&self, root: &Path, go: Go) -> Result<Seen, Refused> {
        let mut on = || go(Step { packs: false, done: 0, all: 0 });
        self.seen(root, &Stop::default(), &mut on)
    }

    #[allow(clippy::too_many_arguments)]
    fn pack(
        &self,
        root: &Path,
        store: &Store,
        seen: &Seen,
        sums: HashMap<String, (u64, String)>,
        ask: &Ask,
        before: Option<&Before>,
        work: &mut Work,
    ) -> Result<Done, Refused> {
        let mut there = HashMap::new();
        for (len, sum) in sums.values() {
            if there.contains_key(sum) {
                continue;
            }
            let at = store.content(sum);
            // What a return takes away has to be there for sure.
            let is =
                at.exists() && (before.is_none() || check(&at, sum, *len, &mut io::sink()).is_ok());
            there.insert(sum.clone(), (is, *len));
            work.on(0).map_err(or_stopped)?;
        }
        let bytes = there.values().filter(|(there, _)| !there).map(|(_, len)| len).sum();
        if bytes > MUCH && !ask.much && before.is_none() {
            return Err(Refused::Much { bytes });
        }
        let (needed, free) = (bytes + SPARE, self.disk.room(&store.0)?.free);
        if needed > free {
            return Err(Refused::NoRoom { needed, free });
        }

        work.step = Step { packs: true, done: 0, all: bytes };
        let mut packing = Packing::begin(store, &*self.disk)?;
        let mut has: HashSet<String> =
            there.into_iter().filter(|(_, (there, _))| *there).map(|(sum, _)| sum).collect();
        let mut files = HashMap::new();
        for (path, (len, sum)) in sums {
            files.insert(path.clone(), Kept { path, len, sum, moved: false });
        }
        let mut late = vec![];
        let mut list: Vec<Found> = seen.files.clone();
        // The second time for what came while the first was read and packed.
        for again in [false, true] {
            for found in &list {
                let known = files.get(&found.path).map(|kept| kept.sum.clone());
                if known.is_none() && !again || known.is_some_and(|sum| has.contains(&sum)) {
                    continue;
                }
                let packed = open(root, &found.path).map_err(Refused::from);
                match packed.and_then(|file| packing.pack(file, work)) {
                    Ok((len, sum)) => {
                        has.insert(sum.clone());
                        let path = found.path.clone();
                        files.insert(path.clone(), Kept { path, len, sum, moved: false });
                    }
                    Err(Refused::Stopped) => return Err(Refused::Stopped),
                    // It was read a moment ago. What is not in the version is said by name.
                    Err(_) if open(root, &found.path).is_err() => {
                        files.remove(&found.path);
                        if place(root, &found.path).symlink_metadata().is_ok() {
                            late.push(found.path.clone());
                        }
                    }
                    Err(e) => return Err(e),
                }
            }
            if !again {
                let first: HashSet<_> = seen.files.iter().map(|file| &file.path).collect();
                list = self.look(root, &mut *work.go)?.files;
                list.retain(|file| !first.contains(&file.path));
            }
        }

        let last = self.look(root, &mut *work.go)?;
        let was: HashMap<_, _> =
            seen.files.iter().chain(&list).map(|file| (&file.path, file)).collect();
        for now in &last.files {
            match files.get_mut(&now.path) {
                Some(kept) => kept.moved = was.get(&now.path).is_none_or(|was| *was != now),
                None => late.push(now.path.clone()),
            }
        }
        // Both lists: what was left out at the beginning may be a file of the project by now.
        let mut left: Vec<_> = seen.left.iter().chain(&last.left).cloned().collect();
        left.extend(seen.unread.iter().chain(&last.unread).map(|path| Left {
            folder: place(root, path).is_dir(),
            path: path.clone(),
            why: Why::Unread,
        }));
        left.extend(late.into_iter().map(|path| Left { path, folder: false, why: Why::Late }));
        let has: HashSet<_> = files.keys().map(|path| folded(path)).collect();
        left.retain(|left| !has.contains(&folded(&left.path)));
        left.sort();
        left.dedup_by(|a, b| a.path == b.path);

        let mut files: Vec<_> = files.into_values().collect();
        files.sort_by(|a, b| a.path.cmp(&b.path));
        let git = last.git.or_else(|| seen.git.clone());
        let version = Version {
            form: 0,
            number: store.next()?,
            name: ask.name.trim().into(),
            kind: match (before, &ask.copy) {
                (Some(before), _) => before.kind.clone(),
                (None, Some(copy)) => Kind::ForCopy { name: copy.trim().into() },
                (None, None) => Kind::Asked,
            },
            branch: git.as_ref().and_then(|git| git.branch.clone()),
            commit: git.and_then(|git| git.commit),
            files,
            empty: last.empty,
            left,
        };
        packing.end(&version)?;
        let paths = |some: fn(&Kept) -> bool| -> Vec<String> {
            version.files.iter().filter(|file| some(file)).map(|file| file.path.clone()).collect()
        };
        Ok(Done {
            number: version.number,
            files: version.files.len(),
            added: packing.added,
            perhaps: paths(|file| kind(&file.path).is_some()),
            moved: paths(|file| file.moved),
            left: version.left,
        })
    }
}
