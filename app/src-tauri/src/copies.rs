//! Separate copies of a project, each for one session. How one is made, compared and removed is decided in the
//! library `desk-copies`; here is which session works in it, who may be at work meanwhile, and which list was
//! read. The page names a project, a session or a copy by its number, never a folder.

use crate::versions::{self, MOST, Side, Told, Trouble, now_of, side};
use crate::{Answered, Desk, text};
use desk_copies::{Ask, Copy, Gathered, Made, Removed, Untaken, points};
use desk_core::error::DeskError;
use desk_core::projects::CopyChoice;
use desk_core::sessions::Sessions;
use desk_versions::{Is, Left, Refused, Size, Step, Three, Versions, Went, Why};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use tauri::State;
use tauri::ipc::Channel;

/// From here on a path in the copy may not open in Git, and no program starts in a folder.
const LONG: usize = 259;

/// The lists that the page has, by copy: a press belongs to the one that was read.
#[derive(Default)]
pub struct Read {
    last: Mutex<u64>,
    lists: Mutex<BTreeMap<u64, (u64, Three)>>,
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Read {
    fn gives(&self, copy: u64, list: Three, asked: Vec<Gathered>) -> Compared {
        let number = {
            let mut last = lock(&self.last);
            *last += 1;
            *last
        };
        lock(&self.lists).insert(copy, (number, list.clone()));
        Compared {
            number,
            list,
            asked,
        }
    }

    fn of(&self, copy: u64, number: u64) -> Told<Three> {
        let all = lock(&self.lists);
        let read = all.get(&copy).filter(|(is, _)| *is == number);
        Ok(read.ok_or(Trouble::NotRead)?.1.clone())
    }
}

/// What he chose for the copies of a project, and what he may choose.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Chosen {
    on: bool,
    with: Vec<String>,
    /// Files that do not come by themselves and may come by a tick.
    offered: Vec<Left>,
    /// What one would be now.
    size: Option<Size>,
    /// The instructions of the project that name its own folder by the full path.
    points: Vec<String>,
    /// Some paths would be longer than Git and other programs open.
    long: bool,
    trouble: Option<Trouble>,
}

/// By the name of its folder, which the session keeps.
fn number_of(name: &str) -> Option<u64> {
    u64::from_str_radix(name.split('-').next()?, 36).ok()
}

fn choice(desk: &Desk, project: i64) -> Answered<(CopyChoice, PathBuf)> {
    let projects = desk.projects()?;
    Ok((
        projects.copies(project).map_err(text)?,
        projects.folder(project).map_err(text)?,
    ))
}

/// `whole`: also while they are off, for the page where he switches them on. A session that is shown asks without
/// it: whoever has never switched them on pays for no walk through the project and no question to Git.
#[tauri::command(async)]
pub fn copies_choice(desk: State<'_, Arc<Desk>>, project: i64, whole: bool) -> Told<Chosen> {
    let (choice, folder) = choice(&desk, project)?;
    let root = &desk.launcher.store.root;
    let versions = &desk.project_versions.versions;
    Ok(chosen(choice, &folder, root, versions, whole))
}

fn chosen(
    choice: CopyChoice,
    folder: &Path,
    root: &Path,
    versions: &Versions,
    whole: bool,
) -> Chosen {
    if !choice.on && !whole {
        return Chosen {
            on: false,
            with: choice.with,
            offered: vec![],
            size: None,
            points: vec![],
            long: false,
            trouble: None,
        };
    }
    let (size, trouble) = match versions.size(folder) {
        Ok(size) => (Some(size), None),
        Err(why) => (None, Some(why.into())),
    };
    let may = |left: &&Left| {
        !left.folder
            && matches!(left.why, Why::Key | Why::Ignored)
            && desk_keys_in_files::kind(&left.path) != Some(desk_keys_in_files::Kind::Login)
    };
    let left = size.iter().flat_map(|size| &size.left);
    // `copies\`, the number, `-` and at most 12 signs of the name.
    let here = root.join("copies\\123456-123456789012\\");
    let here = here.as_os_str().to_string_lossy().encode_utf16().count();
    Chosen {
        offered: left.filter(may).cloned().collect(),
        long: size.as_ref().is_some_and(|size| here + size.longest > LONG),
        size,
        points: points(folder),
        on: choice.on,
        with: choice.with,
        trouble,
    }
}

#[tauri::command(async)]
pub fn choose_copies(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    on: bool,
    with: Vec<String>,
) -> Answered<()> {
    let choice = CopyChoice { on, with };
    desk.projects()?.set_copies(project, &choice).map_err(text)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Added {
    sessions: Sessions,
    made: Made,
}

/// Before the first start of a session. Its copy first: when that does not come, nothing of the session changes
/// and the page does not start it.
#[tauri::command]
pub async fn give_copy(
    desk: State<'_, Arc<Desk>>,
    session: i64,
    much: bool,
    far: Channel<Step>,
) -> Told<Added> {
    let (project, _) = desk.projects()?.may_get_copy(session).map_err(text)?;
    versions::apart(&desk, project, far, move |desk, folder, go| {
        let (choice, name) = {
            let projects = desk.projects()?;
            let (_, name) = projects.may_get_copy(session).map_err(text)?;
            (projects.copies(project).map_err(text)?, name)
        };
        if !choice.on {
            return Err(Trouble::NotRead);
        }
        let ask = Ask {
            name,
            with: choice.with,
            much,
        };
        let copies = &desk.project_versions.copies;
        let made = copies.make(project, folder, &ask, go)?;
        let of = made.copy.folder.as_ref().and_then(|f| f.file_name());
        let of = of.unwrap_or_default().to_string_lossy().into_owned();
        // While it was made, he may have started the session or removed it.
        let given = desk.change(|projects| {
            projects.may_get_copy(session)?;
            if desk.quiet.running().contains(&format!("session-{session}")) {
                return Err(DeskError::AlreadyStarted);
            }
            projects.give_copy(session, &of)
        });
        match given {
            Ok(sessions) => Ok(Added { sessions, made }),
            Err(why) => {
                // Nobody has worked in it.
                let number = made.copy.number;
                if let Ok(nothing) = copies.untaken(number, folder, &mut |_| true) {
                    let _ = copies.remove(number, folder, &nothing, go);
                }
                Err(why.into())
            }
        }
    })
    .await
}

/// A copy with the session that works in it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfSession {
    #[serde(flatten)]
    copy: Copy,
    /// `None`: the session was removed.
    session: Option<i64>,
    /// As it is called now.
    session_name: Option<String>,
}

#[derive(Serialize)]
pub struct AllCopies {
    copies: Vec<OfSession>,
    damaged: Vec<String>,
}

#[tauri::command(async)]
pub fn copies_of(desk: State<'_, Arc<Desk>>, project: i64) -> Told<AllCopies> {
    let all = desk.project_versions.copies.list(Some(project))?;
    let sessions = desk.projects()?.sessions(project).map_err(text)?.sessions;
    let copies = all.copies.into_iter().map(|copy| {
        let own = sessions
            .iter()
            .find(|s| s.copy.as_deref().and_then(number_of) == Some(copy.number));
        OfSession {
            copy,
            session: own.map(|s| s.id),
            session_name: own.map(|s| s.name.clone()),
        }
    });
    Ok(AllCopies {
        copies: copies.collect(),
        damaged: all.damaged,
    })
}

/// Walks through all of it, packages too, so the page asks for each apart.
#[tauri::command(async)]
pub fn size_of_copy(desk: State<'_, Arc<Desk>>, copy: u64) -> Told<u64> {
    Ok(desk.project_versions.copies.size(copy)?)
}

/// A list with the number that a press has to bring back.
#[derive(Serialize)]
pub struct Compared {
    number: u64,
    #[serde(flatten)]
    list: Three,
    /// Those that the session was to bring together.
    asked: Vec<Gathered>,
}

fn gives(desk: &Desk, copy: u64, list: Three) -> Told<Compared> {
    let work = &desk.project_versions;
    let asked = work.copies.gathered(copy, &list)?;
    Ok(work.read_of_copies.gives(copy, list, asked))
}

#[derive(Serialize)]
pub struct Before {
    compared: Compared,
    /// What has to be done first; the taking asks it again.
    trouble: Option<Trouble>,
}

/// A copy of this project, and not of another one.
fn one(desk: &Desk, project: i64, copy: u64) -> Told<Copy> {
    let all = desk.project_versions.copies.list(Some(project))?.copies;
    let one = all.into_iter().find(|one| one.number == copy);
    Ok(one.ok_or(Refused::NoFolder)?)
}

/// The sessions that work in this copy.
fn of_copy(desk: &Desk, project: i64, copy: u64) -> Told<Vec<i64>> {
    let all = desk.projects()?.sessions(project).map_err(text)?.sessions;
    let own = all
        .into_iter()
        .filter(|s| s.copy.as_deref().and_then(number_of) == Some(copy));
    Ok(own.map(|s| s.id).collect())
}

fn ready(desk: &Desk, project: i64, folder: &Path, copy: u64) -> Told<()> {
    versions::at_rest(desk, project, folder, &of_copy(desk, project, copy)?)?;
    versions::saved(desk, project)
}

#[tauri::command]
pub async fn compare_copy(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    copy: u64,
    far: Channel<Step>,
) -> Told<Before> {
    versions::apart(&desk, project, far, move |desk, folder, go| {
        one(desk, project, copy)?;
        let work = &desk.project_versions;
        let list = work.copies.compare(copy, folder, go)?;
        Ok(Before {
            compared: gives(desk, copy, list)?,
            trouble: ready(desk, project, folder, copy).err(),
        })
    })
    .await
}

#[derive(Serialize)]
pub struct Sides {
    project: Side,
    copy: Side,
}

/// One file of the list that the page has, in the project and in the copy. Only what stands in that list is
/// read.
#[tauri::command(async)]
pub fn file_of_copy(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    copy: u64,
    number: u64,
    path: String,
) -> Told<Sides> {
    let (_, folder) = choice(&desk, project)?;
    let (work, of) = (&desk.project_versions, one(&desk, project, copy)?);
    let list = work.read_of_copies.of(copy, number)?;
    let lists = [&list.gone, &list.changed, &list.come, &list.both];
    let line = lists.into_iter().flatten().find(|line| line.path == path);
    let line = line.ok_or(Trouble::NotRead)?;
    let shown = |is: &Option<Is>, read: &dyn Fn() -> Told<Option<Vec<u8>>>| match is {
        None => Ok(Side::Nothing),
        Some(_) => Ok::<_, Trouble>(side(read()?)),
    };
    let in_copy = || match (&of.folder, of.rest) {
        (Some(folder), _) => Ok(now_of(folder, &path)),
        (None, Some(rest)) => Ok(work.versions.file(project, rest, &path, MOST)?),
        (None, None) => Ok(None),
    };
    let now = line.was.as_deref().unwrap_or(&path);
    Ok(Sides {
        project: shown(&line.project, &|| Ok(now_of(&folder, now)))?,
        copy: shown(&line.copy, &in_copy)?,
    })
}

#[derive(Serialize)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Taken {
    Went {
        went: Went,
    },
    /// Nothing was done: something changed since the list, and this is the new one.
    Other {
        compared: Compared,
    },
}

/// The press. `number` is that of the list which he has read, and `paths` what he ticked in it.
#[tauri::command]
pub async fn take_from_copy(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    copy: u64,
    number: u64,
    paths: Vec<String>,
    far: Channel<Step>,
) -> Told<Taken> {
    versions::apart(&desk, project, far, move |desk, folder, go| {
        one(desk, project, copy)?;
        let work = &desk.project_versions;
        let list = work.read_of_copies.of(copy, number)?;
        // From here nothing of the project starts, and only then it is asked what works.
        let _held = desk.quiet.goes_back(project);
        ready(desk, project, folder, copy)?;
        match work.copies.take(copy, folder, &list, &paths, go) {
            Ok(went) => {
                lock(&work.read_of_copies.lists).remove(&copy);
                Ok(Taken::Went { went })
            }
            Err(Refused::OtherThree { now }) => Ok(Taken::Other {
                compared: gives(desk, copy, *now)?,
            }),
            Err(why) => Err(why.into()),
        }
    })
    .await
}

#[derive(Serialize)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Laid {
    Laid {
        asked: Gathered,
    },
    /// Nothing was done: something changed since the list, and this is the new one.
    Other {
        compared: Compared,
    },
}

/// Lays the file of the project beside that of the copy. The sentence for the session is put in its field by the
/// page, and he sends it. The session may work meanwhile: none of its files is written.
#[tauri::command]
pub async fn gather_in_copy(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    copy: u64,
    number: u64,
    path: String,
    far: Channel<Step>,
) -> Told<Laid> {
    versions::apart(&desk, project, far, move |desk, folder, go| {
        one(desk, project, copy)?;
        let work = &desk.project_versions;
        let list = work.read_of_copies.of(copy, number)?;
        match work.copies.gather(copy, folder, &list, &path, go) {
            Ok(asked) => Ok(Laid::Laid { asked }),
            Err(Refused::OtherThree { now }) => Ok(Laid::Other {
                compared: gives(desk, copy, *now)?,
            }),
            Err(why) => Err(why.into()),
        }
    })
    .await
}

/// Before a project is removed from the program: only what refuses. Its copies go last, when it is gone.
pub fn lets_go(desk: &Desk, project: i64) -> Answered<()> {
    let all = desk.projects()?.sessions(project).map_err(text)?.sessions;
    let own: Vec<_> = all
        .iter()
        .filter(|s| s.copy.is_some())
        .map(|s| s.id)
        .collect();
    let running = versions::running(desk, &own).map_err(|_| busy())?;
    running.is_empty().then_some(()).ok_or_else(busy)
}

fn busy() -> String {
    desk_words::text(
        "В отделно копие на този проект още работи сесия. Затвори я и опитай пак.",
        "A session still works in a separate copy of this project. Close it and try again.",
    )
    .into()
}

/// Also at rest: its program stands in the folder.
fn open(names: &[String]) -> String {
    let (before, after) = (
        desk_words::text(
            "Сесията на това копие е отворена: ",
            "The session of this copy is open: ",
        ),
        desk_words::text(". Затвори я и опитай пак.", ". Close it and try again."),
    );
    format!("{before}{}{after}", names.join(", "))
}

/// For the question before a copy is removed.
#[tauri::command]
pub async fn untaken_of_copy(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    copy: u64,
    far: Channel<Step>,
) -> Told<Untaken> {
    versions::apart(&desk, project, far, move |desk, folder, go| {
        one(desk, project, copy)?;
        Ok(desk.project_versions.copies.untaken(copy, folder, go)?)
    })
    .await
}

/// `read`: what the question said. The session stays, and its conversation can be read.
#[tauri::command]
pub async fn remove_copy(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    copy: u64,
    read: Untaken,
    far: Channel<Step>,
) -> Told<Removed> {
    versions::apart(&desk, project, far, move |desk, folder, go| {
        one(desk, project, copy)?;
        // Nothing starts in it while it goes.
        let _held = desk.quiet.goes_back(project);
        let running = versions::running(desk, &of_copy(desk, project, copy)?)?;
        if !running.is_empty() {
            return Err(open(&running).into());
        }
        let copies = &desk.project_versions.copies;
        Ok(copies.remove(copy, folder, &read, go)?)
    })
    .await
}

/// What was left of a removed copy goes too.
#[tauri::command(async)]
pub fn forget_copy(desk: State<'_, Arc<Desk>>, project: i64, copy: u64) -> Told<()> {
    one(&desk, project, copy)?;
    let _turn = desk.project_versions.turn(project)?;
    Ok(desk.project_versions.copies.forget(copy)?)
}

/// What a session of a copy is told at its start, in one line beside its keys. In the language of the other
/// lines there, which are for a model.
pub fn said(desk: &Desk, session: i64) -> Option<&'static str> {
    let of = desk.projects().ok()?.copy_of(session).ok()?;
    of.map(|_| {
        "You work in a separate copy of the project; the user takes your changes in later. Write only in this \
         folder, also where instructions name the original one. Packages and .env may be missing. Use a free port."
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_is_known_by_the_name_of_its_folder() {
        assert_eq!(number_of("10-site"), Some(36));
        assert_eq!(number_of("z"), Some(35));
        assert_eq!(number_of("-site"), None);
        assert_eq!(number_of("сайт-1"), None);
    }

    /// The folder is not there, so whoever looks at it has trouble.
    #[test]
    fn while_they_are_off_a_session_that_is_shown_looks_at_no_folder() {
        let root = std::env::temp_dir().join("no-such-folder-of-copies");
        let versions = Versions::of(&root, &[], desk_versions::Git::here());
        let asks = |on, whole| {
            let choice = CopyChoice { on, with: vec![] };
            chosen(choice, &root, &root, &versions, whole)
                .trouble
                .is_some()
        };
        assert!(!asks(false, false));
        assert!(asks(false, true) && asks(true, false));
    }

    #[test]
    fn a_press_belongs_to_the_last_list_of_its_copy() {
        let read = Read::default();
        let first = read.gives(1, Three::default(), vec![]).number;
        let other = read.gives(2, Three::default(), vec![]).number;
        let second = read.gives(1, Three::default(), vec![]).number;
        assert!(read.of(1, second).is_ok() && read.of(2, other).is_ok());
        for (copy, number) in [(1, first), (1, other), (2, second), (3, first)] {
            assert!(matches!(read.of(copy, number), Err(Trouble::NotRead)));
        }
    }
}
