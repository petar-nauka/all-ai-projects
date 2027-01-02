//! „Версии“ of a project: what is kept, and the return to it. How it is done is decided in the library
//! `desk-versions`; here is which folder, who may be at work in it meanwhile, and which list was read. The
//! page names a project and a version, never a folder.

use crate::parcels::Here;
use crate::terminals::{Wanted, wanted};
use crate::{Answered, Desk, files, text};
use desk_copies::Copies;
use desk_parcel::Parcels;
use desk_versions::{
    Ask, Difference, Done, Ended, Git, Left, Listed, Refused, Step, Unfinished, Versions, Waits,
    Went,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};
use tauri::State;
use tauri::ipc::Channel;

/// A longer text is not compared on the page, as in „Промени“.
pub(crate) const MOST: u64 = 2 << 20;
/// How often the page hears how far it is.
const OFTEN: Duration = Duration::from_millis(120);

pub struct Work {
    pub(crate) versions: Arc<Versions>,
    /// The separate copies: see `crate::copies`.
    pub(crate) copies: Copies,
    pub(crate) read_of_copies: crate::copies::Read,
    /// The list that the page has for a project, with its number: a press belongs to it.
    read: Mutex<BTreeMap<i64, Seen>>,
    /// The works that go on, by project.
    stops: Mutex<BTreeMap<i64, Arc<AtomicBool>>>,
    /// What the start of the program did with a return that had stopped, until he has seen it.
    settled: Mutex<BTreeMap<i64, Ended>>,
    last: Mutex<u64>,
}

struct Seen {
    number: u64,
    version: u64,
    list: Difference,
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Why it was not done. The words are those of the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum Trouble {
    /// Of the library.
    Refused { why: Refused },
    /// A sentence that is ready.
    Said { words: String },
    /// Another work with the versions of this project goes on.
    Busy,
    /// These sessions are not at rest, by their names. `stopped`: their last turn was stopped or failed,
    /// and a command of it may still go on.
    Works {
        sessions: Vec<String>,
        stopped: Vec<String>,
    },
    /// These files have a text that was not saved. Empty: whose it is could not be read.
    Unsaved { paths: Vec<String> },
    /// The list that was read is no more there: it is made again.
    NotRead,
    /// Another project of the program lies in this one or around it, and something works there.
    Near { project: String },
}

impl From<Refused> for Trouble {
    fn from(why: Refused) -> Self {
        Self::Refused { why }
    }
}

impl From<String> for Trouble {
    fn from(words: String) -> Self {
        Self::Said { words }
    }
}

pub(crate) type Told<T> = Result<T, Trouble>;

/// One work of a project at a time, as long as this lives.
pub(crate) struct Turn<'a> {
    work: &'a Work,
    project: i64,
    stop: Arc<AtomicBool>,
}

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        lock(&self.work.stops).remove(&self.project);
    }
}

impl Work {
    pub fn new(root: &Path, programs: &Path) -> Self {
        let versions = Arc::new(Versions::of(root, &[programs.into()], Git::here()));
        Self {
            copies: Copies::of(root, Arc::clone(&versions), Git::here()),
            read_of_copies: Default::default(),
            versions,
            read: Mutex::default(),
            stops: Mutex::default(),
            settled: Mutex::default(),
            last: Mutex::default(),
        }
    }

    pub(crate) fn turn(&self, project: i64) -> Told<Turn<'_>> {
        let mut stops = lock(&self.stops);
        if stops.contains_key(&project) {
            return Err(Trouble::Busy);
        }
        let stop = Arc::new(AtomicBool::new(false));
        stops.insert(project, Arc::clone(&stop));
        Ok(Turn {
            work: self,
            project,
            stop,
        })
    }

    /// Before a project is removed from the program: the plan of a return that stopped goes with it, and
    /// with the plan the way to the files that were put aside.
    pub fn lets_go(&self, project: i64) -> Answered<()> {
        if self.versions.waits(project) != Some(Waits::Half) {
            return Ok(());
        }
        Err(desk_words::text(
            "Едно връщане на файловете в този проект е прекъснато по средата. Отвори „Версии…“ на проекта, избери как да бъдат файловете и опитай пак.",
            "A return of the files in this project was cut short in the middle. Open “Versions…” of the project, choose how the files should be, and try again.",
        )
        .into())
    }

    /// With the project itself, when it is removed from the program. Its files stay.
    pub fn without_project(&self, project: i64) -> Result<(), Refused> {
        lock(&self.read).remove(&project);
        lock(&self.settled).remove(&project);
        self.versions.remove_all(project)
    }

    /// A list for the page. Each has a number of its own in the whole program.
    fn gives(&self, project: i64, version: u64, list: Difference) -> Compared {
        let number = {
            let mut last = lock(&self.last);
            *last += 1;
            *last
        };
        let given = Compared {
            number,
            list: list.clone(),
        };
        let read = Seen {
            number,
            version,
            list,
        };
        lock(&self.read).insert(project, read);
        given
    }
}

/// At the start of the program, before the page asks anything: what a sudden end has stopped is ended, or
/// stays as it is and the page says so. No session of such a project starts meanwhile.
pub fn settle(desk: &Arc<Desk>) {
    // A copy that was half made or half removed is no copy: it may take a while, and nobody waits for it.
    let of_copies = Arc::clone(desk);
    thread::spawn(move || of_copies.project_versions.copies.tidy());
    let folders = desk.projects().ok().and_then(|p| p.folders().ok());
    let stopped: Vec<_> = folders
        .into_iter()
        .flatten()
        .filter_map(|(project, folder)| {
            let waits = desk.project_versions.versions.waits(project)?;
            // Of one that is over only a hidden folder is cleared.
            let held = (waits == Waits::Half).then(|| desk.quiet.goes_back(project));
            Some((project, folder, held))
        })
        .collect();
    if stopped.is_empty() {
        return;
    }
    let desk = Arc::clone(desk);
    thread::spawn(move || {
        for (project, folder, held) in stopped {
            let work = &desk.project_versions;
            // The page was faster, and does the same.
            let Ok(_turn) = work.turn(project) else {
                continue;
            };
            // What it could not settle is asked again when the page opens.
            if let Ok(Some(done)) = work.versions.settle(project, &folder, &mut |_| true) {
                lock(&work.settled).insert(project, done);
            }
            drop(held);
        }
    });
}

fn folder(desk: &Desk, project: i64) -> Answered<PathBuf> {
    desk.projects()?.folder(project).map_err(text)
}

/// Whether one of the two lies in the other, or both are one.
fn is_near(one: &Path, other: &Path) -> bool {
    one.starts_with(other) || other.starts_with(one)
}

/// Whether a program of this session runs.
fn runs(desk: &Desk, places: &[String], session: i64) -> bool {
    let place = format!("session-{session}");
    desk.picture.runs(session)
        || places.iter().any(|name| match wanted(name) {
            Some(Wanted::Session(id) | Wanted::Login(id)) => id == session,
            _ => *name == place,
        })
}

/// Of these sessions the ones whose program runs, at rest too, by their names.
pub(crate) fn running(desk: &Desk, sessions: &[i64]) -> Told<Vec<String>> {
    let all = desk.projects()?.arrangement().map_err(text)?.projects;
    let places = desk.quiet.running();
    let all = all
        .into_iter()
        .flat_map(|project| project.sessions.sessions);
    Ok(all
        .filter(|one| sessions.contains(&one.id) && runs(desk, &places, one.id))
        .map(|one| one.name)
        .collect())
}

/// What stands in the way of a return, asked of everything that the program itself knows. A plain terminal
/// and a program outside it cannot be asked: the library holds the files against them.
/// A session in a separate copy does not touch the project, and is asked only when it is one of `also`.
pub(crate) fn at_rest(desk: &Desk, project: i64, folder: &Path, also: &[i64]) -> Told<()> {
    let all = desk.projects()?.arrangement().map_err(text)?.projects;
    let (mut works, mut stopped) = (BTreeSet::new(), BTreeSet::new());
    let real = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.into());
    let here = real(folder);
    let places = desk.quiet.running();
    for one in all {
        if one.id != project && !is_near(&here, &real(Path::new(&one.folder))) {
            continue;
        }
        for session in &one.sessions.sessions {
            if session.copy.is_some() && !also.contains(&session.id) {
                continue;
            }
            let runs = runs(desk, &places, session.id);
            let rests = desk.picture.shown().rests(session.id)
                && desk.tasks.rests(session.id).is_ok()
                && !desk.tasks.has_task(session.id);
            if !runs || rests {
                continue;
            }
            if one.id != project {
                return Err(Trouble::Near { project: one.name });
            }
            let broke = desk.picture.shown().broke_off(session.id)
                && desk.tasks.rests(session.id).is_ok()
                && !desk.tasks.has_task(session.id);
            let into = if broke { &mut stopped } else { &mut works };
            into.insert(session.name.clone());
        }
    }
    if works.is_empty() && stopped.is_empty() {
        return Ok(());
    }
    Err(Trouble::Works {
        sessions: works.into_iter().collect(),
        stopped: stopped.into_iter().collect(),
    })
}

/// The texts of a project that are not saved, also those of a closed tab.
pub(crate) fn saved(desk: &Desk, project: i64) -> Told<()> {
    let store = &desk.launcher.store;
    if files::drafts_in(&store.drafts(project)) == 0 {
        return Ok(());
    }
    // One that is damaged has no name here, and stands in the way too.
    let all = Parcels::new(&store.root, "", env!("CARGO_PKG_VERSION")).drafts_go(project);
    let paths = all.unwrap_or_default().into_iter().map(|one| one.path);
    Err(Trouble::Unsaved {
        paths: paths.collect(),
    })
}

/// The plain terminals of a project that are open, by their names: what runs in them is not known.
fn terminals(desk: &Arc<Desk>, project: i64) -> Vec<String> {
    let here = Here(Arc::clone(desk));
    let plain = desk.quiet.running().into_iter().filter(
        |place| matches!(wanted(place), Some(Wanted::Plain { project: of }) if of == project),
    );
    plain
        .filter_map(|place| here.name_in(project, &place))
        .collect()
}

/// A long work, on a thread of its own. The page that is gone hears nothing, and the work goes on.
pub(crate) async fn apart<T: Send + 'static>(
    desk: &State<'_, Arc<Desk>>,
    project: i64,
    far: Channel<Step>,
    work: impl FnOnce(&Arc<Desk>, &Path, &mut dyn FnMut(Step) -> bool) -> Told<T> + Send + 'static,
) -> Told<T> {
    let desk = Arc::clone(desk);
    let done = tauri::async_runtime::spawn_blocking(move || {
        let turn = desk.project_versions.turn(project)?;
        let folder = folder(&desk, project)?;
        let mut told: Option<(bool, Instant)> = None;
        let mut go = |step: Step| {
            let late = told.is_none_or(|(packs, at)| packs != step.packs || at.elapsed() >= OFTEN);
            if late {
                told = Some((step.packs, Instant::now()));
                let _ = far.send(step);
            }
            !turn.stop.load(Ordering::Relaxed)
        };
        work(&desk, &folder, &mut go)
    })
    .await;
    done.unwrap_or_else(|_| {
        let words = desk_words::text(
            "Нещо в програмата се счупи. Пусни я наново.",
            "Something in the app broke. Start it again.",
        );
        Err(words.to_string().into())
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shown {
    listed: Listed,
    /// A return that stopped and was not settled.
    stopped: Option<Unfinished>,
    /// What was done with one that had stopped.
    settled: Option<Ended>,
    /// Why one that stopped could not be settled now.
    trouble: Option<Trouble>,
    /// It is still in the middle: until he chooses nothing is kept and nothing goes back.
    half: bool,
    /// A work goes on that another look at the page has begun.
    busy: bool,
    /// These belong to a separate copy and go with it. One that is for a copy and stands not here was left by a
    /// sudden end, and he may remove it.
    of_copies: Vec<u64>,
}

/// A list with the number that a press has to bring back.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Compared {
    number: u64,
    #[serde(flatten)]
    list: Difference,
}

#[tauri::command(async)]
pub fn versions_of(desk: State<'_, Arc<Desk>>, project: i64) -> Told<Shown> {
    let folder = folder(&desk, project)?;
    let work = &desk.project_versions;
    let listed = work.versions.list(project)?;
    let (mut stopped, mut trouble, mut busy) = (None, None, false);
    match work.turn(project) {
        Err(_) => busy = true,
        Ok(_turn) if work.versions.waits(project) == Some(Waits::Rest) => {
            // No file of his moves by it. What does not go now is tried again.
            let _ = work.versions.settle(project, &folder, &mut |_| true);
        }
        Ok(_turn) if work.versions.waits(project).is_some() => {
            let held = desk.quiet.goes_back(project);
            let done = at_rest(&desk, project, &folder, &[])
                .and_then(|()| Ok(work.versions.settle(project, &folder, &mut |_| true)?));
            drop(held);
            match done {
                Ok(Some(done)) => _ = lock(&work.settled).insert(project, done),
                Ok(None) => {}
                Err(Trouble::Refused {
                    why: Refused::Unfinished { what },
                }) => stopped = Some(what),
                Err(why) => trouble = Some(why),
            }
        }
        Ok(_turn) => {}
    }
    let copies = work.copies.list(Some(project))?.copies;
    let of_copies = copies
        .into_iter()
        .flat_map(|one| one.hidden.into_iter().chain(one.rest));
    Ok(Shown {
        of_copies: of_copies.collect(),
        listed,
        stopped,
        trouble,
        half: !busy && work.versions.waits(project) == Some(Waits::Half),
        settled: lock(&work.settled).remove(&project),
        busy,
    })
}

#[derive(Serialize)]
pub struct Counted {
    count: usize,
    bytes: u64,
}

/// For the question before a project is removed: those that do not open go too.
#[tauri::command(async)]
pub fn count_versions(desk: State<'_, Arc<Desk>>, project: i64) -> Told<Counted> {
    let listed = desk.project_versions.versions.list(project)?;
    Ok(Counted {
        count: listed.versions.len() + listed.damaged.len(),
        bytes: listed.bytes,
    })
}

#[tauri::command]
pub async fn keep_version(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    name: String,
    without: Vec<String>,
    much: bool,
    far: Channel<Step>,
) -> Told<Done> {
    let ask = Ask {
        name,
        without,
        much,
        copy: None,
    };
    apart(&desk, project, far, move |desk, folder, go| {
        Ok(desk
            .project_versions
            .versions
            .keep(project, folder, &ask, go)?)
    })
    .await
}

/// What a version left out, for its row.
#[tauri::command(async)]
pub fn left_of_version(desk: State<'_, Arc<Desk>>, project: i64, version: u64) -> Told<Vec<Left>> {
    Ok(desk.project_versions.versions.left(project, version)?)
}

/// What a return would change, with the terminals in which something may run.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Before {
    compared: Compared,
    terminals: Vec<String>,
    /// The page says what has to be done first; the return asks it again.
    trouble: Option<Trouble>,
}

#[tauri::command]
pub async fn compare_version(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    version: u64,
    far: Channel<Step>,
) -> Told<Before> {
    apart(&desk, project, far, move |desk, folder, go| {
        let work = &desk.project_versions;
        let list = work.versions.compare(project, version, folder, go)?;
        Ok(Before {
            compared: work.gives(project, version, list),
            terminals: terminals(desk, project),
            trouble: ready(desk, project, folder).err(),
        })
    })
    .await
}

fn ready(desk: &Desk, project: i64, folder: &Path) -> Told<()> {
    at_rest(desk, project, folder, &[])?;
    saved(desk, project)
}

/// One side of a file on the page.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Side {
    Nothing,
    Text {
        text: String,
    },
    /// Not a text, or a long one.
    Other,
}

pub(crate) fn side(bytes: Option<Vec<u8>>) -> Side {
    let text = bytes.and_then(|bytes| String::from_utf8(bytes).ok());
    match text {
        Some(text) if !text.contains('\0') => Side::Text { text },
        _ => Side::Other,
    }
}

#[derive(Serialize)]
pub struct Sides {
    now: Side,
    then: Side,
}

/// One file of the list that the page has, now and in the version. Only what stands in that list is read.
#[tauri::command(async)]
pub fn file_of_version(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    number: u64,
    path: String,
) -> Told<Sides> {
    let folder = folder(&desk, project)?;
    let work = &desk.project_versions;
    let (version, one) = {
        let all = lock(&work.read);
        let read = all.get(&project).filter(|read| read.number == number);
        let read = read.ok_or(Trouble::NotRead)?;
        let lists = [&read.list.gone, &read.list.changed, &read.list.come];
        let one = lists.into_iter().flatten().find(|one| one.path == path);
        (read.version, one.cloned().ok_or(Trouble::NotRead)?)
    };
    let then = match &one.then {
        None => Side::Nothing,
        Some(_) => side(work.versions.file(project, version, &path, MOST)?),
    };
    let now = match &one.now {
        None => Side::Nothing,
        Some(_) => side(now_of(&folder, one.was.as_deref().unwrap_or(&path))),
    };
    Ok(Sides { now, then })
}

/// Nothing through a link, also not one that came after the list.
pub(crate) fn now_of(folder: &Path, path: &str) -> Option<Vec<u8>> {
    let mut at = folder.to_owned();
    for part in path.split('/') {
        at.push(part);
        if at.symlink_metadata().ok()?.is_symlink() {
            return None;
        }
    }
    let mut bytes = vec![];
    fs::File::open(at)
        .ok()?
        .take(MOST + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 <= MOST).then_some(bytes)
}

/// The press. `number` is that of the list which he has read.
#[tauri::command]
pub async fn go_back_to_version(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    version: u64,
    number: u64,
    far: Channel<Step>,
) -> Told<Returned> {
    apart(&desk, project, far, move |desk, folder, go| {
        let work = &desk.project_versions;
        let list = {
            let all = lock(&work.read);
            let read = all
                .get(&project)
                .filter(|read| read.number == number && read.version == version);
            read.ok_or(Trouble::NotRead)?.list.clone()
        };
        // From here nothing of the project starts, and only then it is asked what works.
        let _held = desk.quiet.goes_back(project);
        ready(desk, project, folder)?;
        // A file can be again as before it was taken from a copy, and then the copy offers it once more.
        work.copies.before_return(project)?;
        match work.versions.go_back(project, version, folder, &list, go) {
            Ok(went) => {
                lock(&work.read).remove(&project);
                Ok(Returned::Went { went })
            }
            Err(Refused::Other { now }) => Ok(Returned::Other {
                compared: work.gives(project, version, *now),
            }),
            Err(why) => Err(why.into()),
        }
    })
    .await
}

#[derive(Serialize)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Returned {
    Went {
        went: Went,
    },
    /// Nothing was done: the project changed since the list, and this is the new one.
    Other {
        compared: Compared,
    },
}

#[tauri::command(async)]
pub fn stop_version(desk: State<'_, Arc<Desk>>, project: i64) {
    if let Some(stop) = lock(&desk.project_versions.stops).get(&project) {
        stop.store(true, Ordering::Relaxed);
    }
}

/// Says how many bytes came free.
#[tauri::command(async)]
pub fn remove_version(desk: State<'_, Arc<Desk>>, project: i64, version: u64) -> Told<u64> {
    let work = &desk.project_versions;
    let _turn = work.turn(project)?;
    Ok(work.versions.remove(project, version)?)
}

/// The files stay as they are now, and the stopped return is no more in the way.
#[tauri::command(async)]
pub fn leave_version(desk: State<'_, Arc<Desk>>, project: i64) -> Told<()> {
    let folder = folder(&desk, project)?;
    let work = &desk.project_versions;
    let _turn = work.turn(project)?;
    Ok(work.versions.abandon(project, &folder)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_is_near_one_in_it_and_around_it_and_not_beside_it() {
        let one = Path::new(r"C:\проекти\сайт");
        for near in [
            r"C:\проекти\сайт",
            r"C:\проекти",
            r"C:\проекти\сайт\заден край",
        ] {
            assert!(is_near(one, Path::new(near)), "{near}");
        }
        assert!(!is_near(one, Path::new(r"C:\проекти\сайт 2")));
    }

    #[test]
    fn a_side_is_a_text_only_when_it_reads_as_one() {
        assert_eq!(
            side(Some("ѝ\n".into())),
            Side::Text {
                text: "ѝ\n".into()
            }
        );
        assert_eq!(side(Some(vec![0xff, 0xfe])), Side::Other);
        assert_eq!(side(Some(b"a\0b".to_vec())), Side::Other);
        assert_eq!(side(None), Side::Other);
    }

    #[test]
    fn a_list_belongs_to_its_number_and_a_project_has_one_work() {
        let place = tempfile::tempdir().unwrap();
        let work = Work::new(place.path(), place.path());
        let first = work.gives(7, 1, Difference::default()).number;
        let second = work.gives(7, 1, Difference::default()).number;
        assert!(second > first);
        assert_eq!(lock(&work.read)[&7].number, second);
        let turn = work.turn(7).unwrap();
        assert!(matches!(work.turn(7), Err(Trouble::Busy)));
        assert!(work.turn(8).is_ok());
        drop(turn);
        assert!(work.turn(7).is_ok());
    }

    #[test]
    fn nothing_is_read_through_a_link_and_nothing_long() {
        let place = tempfile::tempdir().unwrap();
        fs::create_dir(place.path().join("а")).unwrap();
        fs::write(place.path().join("а/б.txt"), "здравей").unwrap();
        assert_eq!(
            now_of(place.path(), "а/б.txt").unwrap(),
            "здравей".as_bytes()
        );
        assert!(now_of(place.path(), "а/няма.txt").is_none());
        let long = vec![b'a'; MOST as usize + 1];
        fs::write(place.path().join("дълъг.txt"), long).unwrap();
        assert!(now_of(place.path(), "дълъг.txt").is_none());
    }
}
