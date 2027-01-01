//! What is newer in the file, what is newer here, and what differs in both. It is told by the last
//! file that both computers know: what is as it was then did not change.

use crate::carried::State;
use crate::form::{Account, Known, Project};
use crate::kept::{Kept, Thing};
use crate::look::{Found, walk, within};
use crate::out::{draft_of, session_sum, there};
use crate::records::{self, Homes};
use crate::{Count, Go, Parcel, Parcels, Refused, Step, check, git, hex, names, texts};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};

/// The project as it is on this computer.
pub struct Here<'a> {
    /// May be missing or empty when the project is new here.
    pub folder: PathBuf,
    /// Nothing when it is not in the list of the projects.
    pub project: Option<(i64, &'a Project<i64>)>,
    /// Of all confirmed accounts, as in [`crate::Save`].
    pub emails: Vec<String>,
    pub accounts: Vec<Known>,
    /// Whether the texts of the sessions are kept on this computer.
    pub keeps_texts: bool,
    /// The folders of the accounts of Claude Code, for its records in the file. Empty: none is taken.
    pub records: Homes,
    /// The name of a session of it that runs now.
    pub running: Option<String>,
}

impl Here<'_> {
    /// The number here of an account of a file.
    pub(crate) fn known(&self, account: &Account) -> Option<&str> {
        self.accounts.iter().find(|k| k.is(account)).map(|k| &*k.id)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum What {
    /// By its path in the project.
    File(String),
    /// A whole history of Git, by the path of its folder.
    Git(String),
    /// By its mark. One that is only here may have none yet.
    Session(String),
    /// By the name under which the drafts keep it.
    Draft(String),
}

/// What happened since the last file that both computers know.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Since {
    NewerThere,
    NewerHere,
    /// Changed in both, or there is no file that both know.
    Both,
    GoneThere,
    GoneHere,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Take {
    Here,
    /// Of something that is gone there: it goes here too.
    There,
    Both,
}

#[derive(Debug, Clone)]
pub struct Difference {
    pub what: What,
    /// As the user knows it: a path, or the name of a session.
    pub name: String,
    pub since: Since,
    /// When it was changed last, in milliseconds since 1970. Nothing where it is not.
    pub there: Option<u64>,
    pub here: Option<u64>,
    /// What he chose. Nothing: he has to.
    pub take: Option<Take>,
    /// The sum of what he saw here, and that of the last common file.
    pub(crate) seen: Option<String>,
    pub(crate) was: Option<String>,
}

/// The sum of a history that is here and cannot be compared or replaced.
const NOT_WHOLE: &str = "";

impl Difference {
    /// What he may choose.
    pub fn ways(&self) -> Vec<Take> {
        let (there, here) = (self.there.is_some(), self.here.is_some());
        match self.what {
            What::Git(_) if self.seen.as_deref() == Some(NOT_WHOLE) => vec![Take::Here],
            // A session here is never removed by a file.
            What::Session(_) if !there => vec![Take::Here],
            What::File(_) | What::Session(_) if there && here => {
                vec![Take::Here, Take::There, Take::Both]
            }
            _ => vec![Take::Here, Take::There],
        }
    }
}

impl Parcel {
    /// The accounts of its sessions that are not here: he has to say with which of his they go on,
    /// or that they wait.
    pub fn unknown_accounts(&self, known: &[Known]) -> Vec<Account> {
        let project = &self.about.project;
        let all = project.sessions.iter().map(|s| &s.account).chain([&project.account]);
        let mut all: Vec<_> = all.filter(|a| !is_known(known, a)).cloned().collect();
        all.sort();
        all.dedup();
        all
    }
}

fn is_known(known: &[Known], account: &Account) -> bool {
    known.iter().any(|k| k.is(account))
}

/// Something in one of the two places.
#[derive(Debug, Clone, Default)]
struct One {
    name: String,
    time: u64,
    sum: String,
}

/// The states of the files that both know, the newest first, with their paths as Windows compares
/// them.
struct Common(Vec<State>);

impl Common {
    /// What the last file that knows of it says: the sum, or that it was not there. Nothing when
    /// no file knows.
    fn was<'a>(
        &'a self,
        of: impl Fn(&'a State) -> Option<&'a BTreeMap<String, String>>,
        name: &str,
    ) -> Option<Option<&'a str>> {
        let folded = names::folded(name);
        let knows = |state: &&State| !state.left_out.iter().any(|left| within(name, left));
        let state = self.0.iter().filter(knows).find_map(of)?;
        Some(state.get(&folded).map(String::as_str))
    }
}

fn folded(state: State) -> State {
    let one = |all: BTreeMap<String, String>| {
        all.into_iter().map(|(name, sum)| (names::folded(&name), sum)).collect()
    };
    State {
        files: state.files.map(one),
        git: one(state.git),
        sessions: one(state.sessions),
        drafts: one(state.drafts),
        left_out: state.left_out,
    }
}

fn since(was: Option<Option<&str>>, there: Option<&str>, here: Option<&str>) -> Since {
    match (there, here, was) {
        (None, Some(here), Some(Some(was))) if was == here => Since::GoneThere,
        (Some(there), None, Some(Some(was))) if was == there => Since::GoneHere,
        (None, ..) => Since::NewerHere,
        (_, None, _) => Since::NewerThere,
        (_, Some(here), Some(Some(was))) if was == here => Since::NewerThere,
        (Some(there), _, Some(Some(was))) if was == there => Since::NewerHere,
        _ => Since::Both,
    }
}

/// Nothing when the two are the same.
fn difference(
    what: What,
    was: Option<Option<&str>>,
    there: Option<One>,
    here: Option<One>,
) -> Option<Difference> {
    let sum = |one: &Option<One>| one.as_ref().map(|one| one.sum.clone());
    let (of_there, of_here) = (sum(&there), sum(&here));
    if of_there == of_here {
        return None;
    }
    let since = since(was, of_there.as_deref(), of_here.as_deref());
    let take = match since {
        Since::NewerThere => Some(Take::There),
        Since::Both => None,
        Since::NewerHere | Since::GoneThere | Since::GoneHere => Some(Take::Here),
    };
    let time = |one: &Option<One>| one.as_ref().map(|one| one.time);
    let (there_at, here_at) = (time(&there), time(&here));
    let name = there.or(here).unwrap_or_default().name;
    let was = was.flatten().map(String::from);
    let mut new =
        Difference { what, name, since, there: there_at, here: here_at, take, seen: of_here, was };
    if new.ways() == [Take::Here] {
        new.take = Some(Take::Here);
    }
    Some(new)
}

/// The place of a path in a folder. Nothing when a link on the way leads elsewhere, when a file
/// stands where a folder should, or when Windows reads one of the names as another.
pub fn inside(root: &Path, path: &str) -> Option<PathBuf> {
    inside_too(root, path, &mut HashSet::new())
}

/// The same for many paths one after the other: `good` keeps the folders that were looked at.
pub fn inside_too(root: &Path, path: &str, good: &mut HashSet<String>) -> Option<PathBuf> {
    for (at, _) in path.match_indices('/') {
        let folder = &path[..at];
        if good.contains(folder) {
            continue;
        }
        let place = root.join(folder);
        match fs::symlink_metadata(&place) {
            Ok(about) if about.is_dir() => {
                let real = place.canonicalize().ok()?.file_name()?.to_string_lossy().into_owned();
                let name = folder.rsplit('/').next().unwrap_or(folder);
                if names::folded(&real) != names::folded(name) {
                    return None;
                }
                good.insert(folder.into());
            }
            Err(e) if e.kind() == ErrorKind::NotFound => return Some(root.join(path)),
            _ => return None,
        }
    }
    let place = root.join(path);
    let link = fs::symlink_metadata(&place).is_ok_and(|about| about.is_symlink());
    (!link).then_some(place)
}

/// The sum of a file, or nothing when it is not there. `tell` gets how much was read.
pub fn sum_of(path: &Path, tell: &mut dyn FnMut(u64) -> bool) -> io::Result<Option<String>> {
    let mut file = match File::open(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        file => file?,
    };
    let (mut sum, mut piece) = (Sha256::new(), vec![0; 256 * 1024]);
    loop {
        let n = file.read(&mut piece)?;
        if !tell(n as u64) {
            return Err(ErrorKind::Interrupted.into());
        }
        if n == 0 {
            return Ok(Some(hex(&sum.finalize())));
        }
        sum.update(&piece[..n]);
    }
}

/// How a session stands here.
pub fn session_here(
    kept: &Kept,
    session: &crate::form::Session<i64>,
    emails: &[String],
) -> io::Result<String> {
    let mut all = BTreeMap::new();
    for (path, text) in kept.texts(session.id) {
        let bytes = there(&path)?.map(|(_, bytes)| bytes).unwrap_or_default();
        if let Some(stands) = texts::stands(&bytes, emails) {
            all.insert(text, hex(&Sha256::digest(stands)));
        }
    }
    Ok(session_sum(session, &all))
}

impl Parcels {
    /// What differs between the file and this computer, with what is proposed for each. Nothing is
    /// written.
    pub fn compare(
        &self,
        parcel: &Parcel,
        here: &Here,
        go: Go,
    ) -> Result<Vec<Difference>, Refused> {
        let project = here.project.map(|(id, _)| id);
        let about = &parcel.about;
        let known = about.before.iter().chain([&about.number]).rev();
        let states = known.filter_map(|number| self.state(project?, number)).map(folded);
        let common = Common(states.collect());
        let mut all = vec![];
        if about.files {
            self.compare_files(parcel, here, &common, &mut all, go)?;
        }
        self.compare_histories(parcel, here, &common, &mut all)?;
        self.compare_sessions(parcel, here, &common, &mut all)?;
        self.compare_drafts(parcel, here, &common, &mut all)?;
        Ok(all)
    }

    fn compare_files(
        &self,
        parcel: &Parcel,
        here: &Here,
        common: &Common,
        all: &mut Vec<Difference>,
        go: Go,
    ) -> Result<(), Refused> {
        let root = here.folder.canonicalize().ok().filter(|root| root.is_dir());
        let count = match &root {
            Some(root) => walk(root, &[], &mut |_| go(Step { done: 0, all: 0 }))?,
            None => Count::default(),
        };
        let own = |f: Found| (names::folded(&f.path), f);
        let mut files: BTreeMap<_, _> = count.files.into_iter().map(own).collect();
        let mut theirs = BTreeMap::new();
        for part in &parcel.sums.parts {
            let Some(check::Area::File(path)) = check::area(&part.name) else { continue };
            let one = One { name: path.into(), time: part.time, sum: part.sum.clone() };
            let folded = names::folded(path);
            // A key, or something in a folder that programs make again: here it may be too.
            if !files.contains_key(&folded)
                && let Some(place) = root.as_ref().and_then(|root| inside(root, path))
                && let Ok(about) = fs::metadata(&place)
                && about.is_file()
            {
                files.insert(folded.clone(), Found::file(path.into(), &about));
            }
            theirs.insert(folded, one);
        }
        let left_out = &parcel.about.left_out;
        files.retain(|name, file| {
            theirs.contains_key(name) || !left_out.iter().any(|l| within(&file.path, &l.path))
        });

        let of_all = files.values().map(|f| f.len).sum();
        let (mut done, mut ours) = (0, HashMap::new());
        for (name, file) in files {
            let mut tell = |n| {
                done += n;
                go(Step { done, all: of_all })
            };
            let place = root.as_ref().map(|root| root.join(&file.path)).unwrap_or_default();
            let sum = sum_of(&place, &mut tell).map_err(|e| match e.kind() {
                ErrorKind::Interrupted => Refused::Stopped,
                _ => Refused::NotRead(vec![file.path.clone()]),
            })?;
            if let Some(sum) = sum {
                ours.insert(name, One { name: file.path, time: file.time, sum });
            }
        }
        let mut names: Vec<_> = theirs.keys().chain(ours.keys()).cloned().collect();
        names.sort();
        names.dedup();
        let mut new: Vec<_> = names
            .into_iter()
            .filter_map(|name| {
                let (there, here) = (theirs.remove(&name), ours.remove(&name));
                // Under the name that it has here.
                let path = here.as_ref().or(there.as_ref())?.name.clone();
                let was = common.was(|state| state.files.as_ref(), &path);
                difference(What::File(path), was, there, here)
            })
            .collect();
        new.sort_by(|a, b| a.name.cmp(&b.name));
        all.extend(new);
        Ok(())
    }

    fn compare_histories(
        &self,
        parcel: &Parcel,
        here: &Here,
        common: &Common,
        all: &mut Vec<Difference>,
    ) -> Result<(), Refused> {
        let root = here.folder.canonicalize().ok();
        for (path, stands) in &parcel.sums.git {
            let one = |sum: String, time| One { name: path.clone(), time, sum };
            let time = |begins: &str| {
                let parts = parcel.sums.parts.iter().filter(|p| p.name.starts_with(begins));
                parts.map(|p| p.time).max().unwrap_or_default()
            };
            let ours = match root.as_ref().map(|root| inside(root, path)) {
                Some(Some(folder)) if folder.is_dir() => Some(match git::look(&folder)? {
                    Some(repo) => {
                        let time = repo.files.iter().map(|f| f.time).max().unwrap_or_default();
                        one(git::stands(&folder)?, time)
                    }
                    None => one(NOT_WHOLE.into(), 0),
                }),
                Some(Some(place)) if !place.exists() => None,
                Some(_) => Some(one(NOT_WHOLE.into(), 0)),
                None => None,
            };
            let was = common.was(|state| state.files.as_ref().map(|_| &state.git), path);
            let theirs = one(stands.clone(), time(&format!("git/{path}/")));
            all.extend(difference(What::Git(path.clone()), was, Some(theirs), ours));
        }
        Ok(())
    }

    fn compare_sessions(
        &self,
        parcel: &Parcel,
        here: &Here,
        common: &Common,
        all: &mut Vec<Difference>,
    ) -> Result<(), Refused> {
        // Where no texts are kept, only the rows are compared.
        let seen = |sum: &str| match sum.split_once(' ') {
            Some((row, _)) if !here.keeps_texts => row.to_string(),
            _ => sum.to_string(),
        };
        let mut ours = BTreeMap::new();
        if let Some((id, project)) = here.project {
            let marks = self.line(id, &here.folder).map(|line| line.sessions).unwrap_or_default();
            let kept = Kept::of(&self.data, id);
            for (at, session) in project.sessions.iter().enumerate() {
                let sum = seen(&session_here(&kept, session, &here.emails)?);
                let one = One { name: session.name.clone(), time: session.used as u64, sum };
                // One that never went out has no mark, and is only here.
                let mark = marks.get(&session.id).cloned();
                ours.insert(mark.ok_or(at), one);
            }
        }
        let mut new = vec![];
        for session in &parcel.about.project.sessions {
            let sum = parcel.sums.sessions.get(&session.id).map(|sum| seen(sum));
            let one = |sum| One { name: session.name.clone(), time: session.used as u64, sum };
            let was = common.was(|state| Some(&state.sessions), &session.id);
            let was = was.map(|was| was.map(seen));
            let was = was.as_ref().map(|was| was.as_deref());
            let ours = ours.remove(&Ok(session.id.clone()));
            let what = What::Session(session.id.clone());
            let same = sum.clone().map(one).zip(ours.clone());
            let new_one = difference(what.clone(), was, sum.map(one), ours);
            new.extend(new_one.or_else(|| {
                // Its text is the same, but the conversation itself can go on only with the record.
                let (there, own) = same.filter(|_| self.may_go_on(parcel, here, &session.id))?;
                Some(Difference {
                    what,
                    name: there.name,
                    since: Since::NewerThere,
                    there: Some(there.time),
                    here: Some(own.time),
                    take: Some(Take::There),
                    seen: Some(own.sum.clone()),
                    was: Some(own.sum),
                })
            }));
        }
        for (mark, one) in ours {
            let mark = mark.unwrap_or_default();
            new.extend(difference(What::Session(mark), None, None, Some(one)));
        }
        new.sort_by(|a, b| a.name.cmp(&b.name));
        all.extend(new);
        Ok(())
    }

    /// Whether the file has the record of a session that is here and has no conversation.
    fn may_go_on(&self, parcel: &Parcel, here: &Here, mark: &str) -> bool {
        let part = Thing::Record(mark).part();
        let theirs = parcel.about.project.sessions.iter().find(|s| s.id == mark);
        let id = self.session_of(here, mark);
        let own = here.project.and_then(|(_, p)| p.sessions.iter().find(|s| Some(s.id) == id));
        own.is_some_and(|own| {
            own.conversation.is_none()
                && records::home_of(&here.records, &here.accounts, own).is_some()
        }) && theirs.and_then(records::number_of).is_some()
            && parcel.sums.parts.iter().any(|p| p.name == part)
    }

    fn compare_drafts(
        &self,
        parcel: &Parcel,
        here: &Here,
        common: &Common,
        all: &mut Vec<Difference>,
    ) -> Result<(), Refused> {
        let mut theirs = BTreeMap::new();
        for (part, bytes) in drafts_in(parcel)? {
            let of = draft_of(&bytes).ok_or_else(|| Refused::Damaged(part.name.clone()))?;
            let one = One { name: of.into(), time: part.time, sum: part.sum.clone() };
            theirs.insert(part.name["drafts/".len()..].to_string(), one);
        }
        let mut ours = BTreeMap::new();
        if let Some((id, _)) = here.project {
            for (path, name) in Kept::of(&self.data, id).drafts()? {
                let Some((time, bytes)) = there(&path)? else { continue };
                let of = draft_of(&bytes).unwrap_or(&name).to_string();
                // That of a key does not go out by itself, so it is not missing there.
                if theirs.contains_key(&name) || !(names::key(&of) || names::login(&of)) {
                    ours.insert(name, One { name: of, time, sum: hex(&Sha256::digest(&bytes)) });
                }
            }
        }
        let mut names: Vec<_> = theirs.keys().chain(ours.keys()).cloned().collect();
        names.sort();
        names.dedup();
        let mut new = vec![];
        for name in names {
            let was = common.was(|state| Some(&state.drafts), &name);
            let (there, here) = (theirs.remove(&name), ours.remove(&name));
            new.extend(difference(What::Draft(name.clone()), was, there, here));
        }
        new.sort_by(|a, b| a.name.cmp(&b.name));
        all.extend(new);
        Ok(())
    }
}

/// The drafts of a file, read into memory: they are small.
fn drafts_in(parcel: &Parcel) -> Result<Vec<(crate::form::Part, Vec<u8>)>, Refused> {
    let is_draft = |name: &str| matches!(crate::kept::thing(name), Some(Thing::Draft(_)));
    if !parcel.sums.parts.iter().any(|p| is_draft(&p.name)) {
        return Ok(vec![]);
    }
    let (mut from, _, sums) = check::open(parcel)?;
    let mut all = vec![];
    for part in sums.parts.into_iter().filter(|p| is_draft(&p.name)) {
        let (bytes, sum) = check::small(&mut from, &part.name)?;
        if sum != part.sum {
            return Err(Refused::Damaged(part.name));
        }
        all.push((part, bytes));
    }
    Ok(all)
}
