//! A file is read whole and compared with its sums. Nothing of the data folder is touched.

use crate::cipher::{Key, Password};
use crate::form::*;
use crate::kept::{Thing, is_mark, thing};
use crate::lock::{self, Locked};
use crate::zip::{self, Broken, Entry, Failed, Reader};
use crate::{Go, Parcels, Refused, STAGE, Step, disk, git, hex, names};
use desk_words::text;
use std::collections::HashSet;
use std::io::{self, ErrorKind, Read, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// The largest list of parts that is read into memory: for more than a million files.
const LARGEST_LIST: u64 = 512 * 1024 * 1024;

/// A file that was read whole and is as it was written.
#[derive(Debug)]
pub struct Parcel {
    pub path: PathBuf,
    pub about: About,
    pub sums: Sums,
    /// The parts that this version does not know. They are not taken.
    pub unknown: Vec<String>,
    /// Of a locked file: made of its password, which is not kept.
    pub(crate) key: Option<Key>,
}

impl Parcel {
    /// How many files of the project are in it.
    pub fn files(&self) -> usize {
        let is_file = |p: &&Part| p.name.starts_with("files/") && !p.name.ends_with('/');
        self.sums.parts.iter().filter(is_file).count()
    }

    /// How many records of Claude Code are in it.
    pub fn records(&self) -> usize {
        let is_record = |p: &&Part| matches!(thing(&p.name), Some(Thing::Record(_)));
        self.sums.parts.iter().filter(is_record).count()
    }

    /// How long all of it is when it is unpacked.
    pub fn len(&self) -> u64 {
        self.sums.parts.iter().map(|p| p.len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.sums.parts.is_empty()
    }
}

/// What a part is, by its name alone.
#[derive(Debug, PartialEq, Eq)]
pub enum Area<'a> {
    /// Of the file itself.
    Own,
    File(&'a str),
    Folder(&'a str),
    /// The folder of a repository, and the path in it.
    Git(&'a str, &'a str),
    Kept,
    Unknown,
}

/// Nothing for a name that would lead out of its place, or that Windows reads otherwise.
pub fn area(name: &str) -> Option<Area<'_>> {
    let path = name.strip_suffix('/').unwrap_or(name);
    if !names::plain(path) {
        return None;
    }
    let (first, rest) = path.split_once('/').unwrap_or((path, ""));
    match first {
        "files" if git::split(rest).is_some() || rest.is_empty() => None,
        // There the new files wait while they come in.
        "files" if names::folded(rest).starts_with(&names::folded(STAGE)) => None,
        "files" if name.ends_with('/') => Some(Area::Folder(rest)),
        "files" => Some(Area::File(rest)),
        "git" => {
            let (repo, path) = git::split(rest)?;
            (repo.ends_with(git::FOLDER) && git::travels(path)).then_some(Area::Git(repo, path))
        }
        "kept" | "pictures" | "drafts" => thing(name).map(|_| Area::Kept),
        // Another thing with such a name would be of a later version.
        "records" => Some(thing(name).map_or(Area::Unknown, |_| Area::Kept)),
        README | ABOUT | SUMS => Some(Area::Own),
        _ => Some(Area::Unknown),
    }
}

type Bytes = Box<dyn disk::ReadSeek>;
pub type From = Reader<Bytes>;

/// The file, and the words at its end.
fn begin(file: &Path) -> Result<(Bytes, String), Refused> {
    let mut from = disk::read(file).map_err(|e| match e.kind() {
        ErrorKind::NotFound => Refused::NoFile,
        _ => Refused::Disk(e),
    })?;
    match zip::comment(&mut from) {
        Ok(words) => Ok((from, words)),
        Err(Broken::NoEnd) if begins_as_ours(&mut from)? => Err(Refused::Cut),
        Err(Broken::NoEnd | Broken::Damaged) => Err(Refused::Foreign),
        Err(Broken::Disk(e)) => Err(Refused::Disk(e)),
    }
}

/// Whether a file that was checked is still the same. Of a locked one every byte is read, before
/// anything in it is believed.
pub fn still(parcel: &Parcel, go: Go) -> Result<(), Refused> {
    if let Some(key) = &parcel.key {
        let (from, words) = begin(&parcel.path)?;
        let mut locked = Locked::look(from, &words)?;
        locked.fits(key)?;
        locked.whole(key, go)?;
    }
    open(parcel).map(|_| ())
}

/// Opens a file that was checked, once more. What is read of it is compared with the sums that
/// the check gave.
pub fn open(parcel: &Parcel) -> Result<(From, About, Sums), Refused> {
    let (mut from, mut words) = begin(&parcel.path)?;
    if let Some(key) = &parcel.key {
        (from, words) = inner(Locked::look(from, &words)?, key)?;
    }
    let (from, about, sums) = opened(from, &words)?;
    match about == parcel.about && sums == parcel.sums {
        true => Ok((from, about, sums)),
        false => Err(Refused::Damaged(SUMS.into())),
    }
}

/// The usual file in a locked one, and the words at its end.
fn inner(locked: Locked, key: &Key) -> Result<(Bytes, String), Refused> {
    let mut from = locked.inner(key)?;
    match zip::comment(&mut from) {
        Ok(words) => Ok((from, words)),
        Err(Broken::Disk(e)) => Err(Refused::Disk(e)),
        Err(_) => Err(Refused::Damaged(lock::INNER.into())),
    }
}

/// Reads what the file says of itself. The other parts are not read yet.
fn opened(from: Bytes, words: &str) -> Result<(From, About, Sums), Refused> {
    let sum = sum_in(words)?;
    let mut from = Reader::open(from).map_err(|e| match e {
        Broken::Disk(e) => Refused::Disk(e),
        _ => Refused::Damaged(text("списъкът на частите", "the list of the parts").into()),
    })?;
    let bad = |name: &str| Refused::Damaged(name.into());
    let (bytes, of) = small(&mut from, SUMS)?;
    let sums: Sums = serde_json::from_slice(&bytes).map_err(|_| bad(SUMS))?;
    let same = |(entry, part): (&Entry, &Part)| entry.name == part.name && entry.len == part.len;
    let others = from.parts.iter().filter(|p| p.name != SUMS);
    if of != sum || from.parts.len() != sums.parts.len() + 1 || !others.zip(&sums.parts).all(same) {
        return Err(bad(SUMS));
    }
    let (bytes, of) = small(&mut from, ABOUT)?;
    let about: About = serde_json::from_slice(&bytes).map_err(|_| bad(ABOUT))?;
    let told = sums.parts.iter().find(|p| p.name == ABOUT).map(|p| p.sum.as_str());
    if told != Some(&of) || !holds(&about) {
        return Err(bad(ABOUT));
    }
    Ok((from, about, sums))
}

/// The sum of the list, from the words at the end of the file.
fn sum_in(words: &str) -> Result<String, Refused> {
    let (form, sum) =
        words.strip_prefix(MARK).and_then(|rest| rest.split_once(' ')).ok_or(Refused::Foreign)?;
    match form.parse::<u32>() {
        Ok(FORM) => Ok(sum.into()),
        Ok(form) if form > FORM => Err(Refused::Newer),
        _ => Err(Refused::Foreign),
    }
}

fn begins_as_ours(from: &mut impl disk::ReadSeek) -> Result<bool, Refused> {
    const NAME_AT: usize = 30;
    let mut bytes = vec![];
    from.seek(SeekFrom::Start(0))?;
    from.take((NAME_AT + README.len()) as u64).read_to_end(&mut bytes)?;
    let name = bytes.get(NAME_AT..).unwrap_or_default();
    let ours = [README, lock::WORDS].iter().any(|own| name.starts_with(own.as_bytes()));
    Ok(bytes.starts_with(b"PK\x03\x04") && ours)
}

/// A part that is read into memory, and its sum.
pub fn small(from: &mut From, name: &str) -> Result<(Vec<u8>, String), Refused> {
    let part = from.parts.iter().find(|p| p.name == name).cloned();
    let part = part.filter(|p| p.len <= LARGEST_LIST);
    let part = part.ok_or_else(|| Refused::Damaged(name.into()))?;
    let mut bytes = vec![];
    let sum = from.part(&part, &mut bytes, &mut |_| true).map_err(|e| damaged(e, name))?;
    Ok((bytes, hex(&sum)))
}

/// Everything in it that becomes the name of a file here is made as this library makes it.
fn holds(about: &About) -> bool {
    let sessions = &about.project.sessions;
    let marks = [&about.number, &about.mark, &about.computer.mark];
    let mut marks = marks.into_iter().chain(&about.before).chain(sessions.iter().map(|s| &s.id));
    let different: HashSet<_> = sessions.iter().map(|s| &s.id).collect();
    about.form == FORM && marks.all(|mark| is_mark(mark)) && different.len() == sessions.len()
}

/// What a part says when it does not come out as it went in.
pub fn damaged(e: Failed, name: &str) -> Refused {
    match e {
        Failed::Stopped => Refused::Stopped,
        Failed::Source(e) | Failed::Target(e) => Refused::Disk(e),
        Failed::Changed | Failed::Torn => {
            // As he knows it: without the folder that only the file has.
            let known = name.strip_prefix("files/").or_else(|| name.strip_prefix("git/"));
            Refused::Damaged(known.unwrap_or(name).into())
        }
    }
}

/// Refuses names that lead away, and two names that Windows takes for one.
fn check_names(parts: &[Part]) -> Result<Vec<String>, Refused> {
    let (mut unknown, mut files, mut folders) = (vec![], HashSet::new(), HashSet::new());
    for part in parts {
        let away = || Refused::Outside(part.name.clone());
        if area(&part.name).ok_or_else(away)? == Area::Unknown {
            unknown.push(part.name.clone());
        }
        let name = names::folded(part.name.trim_end_matches('/'));
        for (at, _) in name.match_indices('/') {
            folders.insert(name[..at].to_string());
        }
        let is_new = match part.name.ends_with('/') {
            true => folders.insert(name),
            false => files.insert(name),
        };
        if !is_new && !part.name.ends_with('/') {
            return Err(away());
        }
    }
    match files.intersection(&folders).next() {
        Some(both) => Err(Refused::Outside(both.clone())),
        None => Ok(unknown),
    }
}

impl Parcels {
    /// Reads every part back and compares it with its sum. [`Refused::Locked`]: it needs a
    /// password, and [`Parcels::check_with`].
    pub fn check(&self, file: &Path, go: Go) -> Result<Parcel, Refused> {
        self.checked(file, None, go)
    }

    /// The same for a file that is locked. One that is not needs no password, and takes any.
    pub fn check_with(&self, file: &Path, password: &Password, go: Go) -> Result<Parcel, Refused> {
        self.checked(file, Some(password), go)
    }

    pub(crate) fn checked(
        &self,
        file: &Path,
        password: Option<&Password>,
        go: Go,
    ) -> Result<Parcel, Refused> {
        let (mut from, mut words) = begin(file)?;
        let mut key = None;
        if lock::is_locked(&words) {
            let mut locked = Locked::look(from, &words)?;
            let own = locked.key(password.ok_or(Refused::Locked)?)?;
            // The first half is the sum of what is locked.
            let mut tell = |step: Step| go(Step { done: step.done, all: step.all * 2 });
            locked.whole(&own, &mut tell)?;
            (from, words) = inner(locked, &own)?;
            key = Some(own);
        }
        let (mut from, about, sums) = opened(from, &words)?;
        let unknown = check_names(&sums.parts)?;
        let all: u64 = sums.parts.iter().map(|p| p.len).sum();
        let before = if key.is_some() { all } else { 0 };
        let mut done = 0;
        let entries = from.parts.clone();
        for (entry, part) in entries.iter().zip(&sums.parts) {
            let mut tell = |n| {
                done += n;
                go(Step { done: before + done, all: before + all })
            };
            let sum = from.part(entry, &mut Nowhere, &mut tell);
            if hex(&sum.map_err(|e| damaged(e, &part.name))?) != part.sum {
                return Err(damaged(Failed::Changed, &part.name));
            }
        }
        Ok(Parcel { path: file.into(), about, sums, unknown, key })
    }
}

/// Whether a file that was just written gives back these parts.
pub fn same(file: &Path, parts: &[Part]) -> Result<(), Refused> {
    let from = disk::read(file)?;
    let mut from = Reader::open(from).map_err(|_| Refused::Damaged(SUMS.into()))?;
    let entries = from.parts.clone();
    let mut sums = entries.iter().map(|e| from.part(e, &mut Nowhere, &mut |_| true));
    let good = |part: &Part| matches!(sums.next(), Some(Ok(sum)) if hex(&sum) == part.sum);
    match entries.len() == parts.len() && parts.iter().all(good) {
        true => Ok(()),
        false => Err(Refused::Damaged(SUMS.into())),
    }
}

struct Nowhere;

impl Write for Nowhere {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
