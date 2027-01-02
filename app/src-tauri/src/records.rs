//! „Край на деня“: whether each session has written down where it is. What is kept is in
//! `desk_core::records`; here is which files count. That a record is good nobody here can know.

use crate::{Desk, day::Turn, text};
use desk_core::error::DeskError;
use desk_core::paths::real;
use desk_core::programs::now_ms;
use desk_core::records::{Became, Record, RecordFile};
use desk_core::start::Way;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager, State};

/// A record is a text. Anything else that a session writes in the same turn is not named.
const TEXTS: [&str; 2] = ["md", "txt"];
/// So many files are named, the ones that were written last.
const MOST: usize = 3;

/// The page asks for `records` when it hears this.
fn tell(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.eval("window.dispatchEvent(new Event('desk-records'))");
    }
}

/// Writes down when the turns begin and end, on the thread that tells them.
pub fn follow(app: &AppHandle, desk: &Arc<Desk>) {
    let app = app.clone();
    let to: Weak<Desk> = Arc::downgrade(desk);
    let write = move |Turn { session, ended }| {
        let Some(desk) = to.upgrade() else { return };
        // Without the database the window says so itself.
        if let Ok(projects) = desk.projects() {
            let _ = projects.record_turn(session, now_ms() as i64, ended);
        }
        tell(&app);
    };
    desk.days.on_turns(write);
}

#[tauri::command(async)]
pub fn records(desk: State<'_, Arc<Desk>>) -> Result<Vec<Record>, String> {
    desk.projects()?.records().map_err(text)
}

/// The message went to this session at that hour, which is before anything of its turn. `mark` is
/// its name in a conversation.
#[tauri::command(async)]
pub fn record_asked(
    app: AppHandle,
    desk: State<'_, Arc<Desk>>,
    session: i64,
    at: i64,
    mark: Option<String>,
) -> Result<(), String> {
    let at = at.min(now_ms() as i64);
    desk.projects()?
        .record_asked(session, at, mark.as_deref())
        .map_err(text)?;
    tell(&app);
    Ok(())
}

/// Its turn is over. `wrote`: the files of a conversation, as it names them; those of a terminal
/// are known here.
#[tauri::command(async)]
pub fn record_over(
    app: AppHandle,
    desk: State<'_, Arc<Desk>>,
    session: i64,
    became: Became,
    wrote: Option<Vec<PathBuf>>,
) -> Result<(), String> {
    over(&desk, session, became, wrote)?;
    tell(&app);
    Ok(())
}

fn over(
    desk: &Desk,
    session: i64,
    became: Became,
    wrote: Option<Vec<PathBuf>>,
) -> Result<(), String> {
    let (asked, project, own, way, in_copy) = {
        let projects = desk.projects()?;
        let known = projects.records().map_err(text)?;
        let asked = known
            .iter()
            .find(|one| one.session == session)
            .and_then(|one| one.asked);
        let folder = |of: Result<PathBuf, DeskError>| of.map_err(text);
        let project = projects.project_of(session).map_err(text)?;
        (
            // Nobody asked: there is nothing to look for.
            asked.ok_or_else(|| text(DeskError::UnknownSession))?,
            folder(projects.folder(project))?,
            projects.to_show(session).map_err(text)?.folder,
            projects.way_of(session).map_err(text)?,
            projects.copy_of(session).map_err(text)?.is_some(),
        )
    };
    let since = UNIX_EPOCH + Duration::from_millis(asked.max(0) as u64);
    let wrote = match way {
        Way::Terminal => desk.picture.wrote(session, since),
        Way::Conversation => wrote.unwrap_or_default(),
    };
    // Only a turn that ended well can have done what it was asked.
    let files = match became {
        // A file of a separate copy would be opened in the project, where it is another one or none.
        Became::Done if !in_copy => seen(&wrote, since, &project, &own),
        _ => vec![],
    };
    let projects = desk.projects()?;
    projects
        .record_over(session, now_ms() as i64, became, &files)
        .map_err(text)
}

/// Of these the texts that are on the disk, were written after the asking and lie in the folder of
/// the project or of the session. The one that was written last is first.
fn seen(wrote: &[PathBuf], since: SystemTime, project: &Path, own: &Path) -> Vec<RecordFile> {
    let [project, own] = [project, own].map(|folder| real(folder).ok());
    let mut all: Vec<(SystemTime, RecordFile)> = vec![];
    for path in wrote {
        let text = path
            .extension()
            .is_some_and(|end| TEXTS.iter().any(|one| end.eq_ignore_ascii_case(one)));
        // A name without its folder is from that of the session.
        let whole = own
            .as_ref()
            .map_or_else(|| path.clone(), |own| own.join(path));
        let Some(file) = real(&whole).ok().filter(|_| text) else {
            continue;
        };
        let about = file.metadata().ok().filter(|about| about.is_file());
        let Some(at) = about
            .and_then(|about| about.modified().ok())
            .filter(|at| *at >= since)
        else {
            continue;
        };
        let inside = project
            .as_ref()
            .and_then(|project| file.strip_prefix(project).ok());
        let one = match inside {
            Some(name) => RecordFile {
                path: name.to_string_lossy().replace('\\', "/"),
                inside: true,
            },
            None if own.as_ref().is_some_and(|own| file.starts_with(own)) => RecordFile {
                path: file.to_string_lossy().into_owned(),
                inside: false,
            },
            None => continue,
        };
        if !all.iter().any(|(_, known)| *known == one) {
            all.push((at, one));
        }
    }
    all.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    all.into_iter().take(MOST).map(|(_, one)| one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn a_record_is_a_text_of_this_folder_written_after_the_asking() {
        let root = tempfile::tempdir().unwrap();
        let [project, copy] = ["проект", "копие"].map(|name| root.path().join(name));
        fs::create_dir_all(project.join("work")).unwrap();
        fs::create_dir(&copy).unwrap();
        let since = SystemTime::now();
        let write = |file: PathBuf, seconds: i64| {
            fs::write(&file, "x").unwrap();
            let by = Duration::from_secs(seconds.unsigned_abs());
            let at = if seconds < 0 { since - by } else { since + by };
            fs::File::options()
                .write(true)
                .open(&file)
                .unwrap()
                .set_modified(at)
                .unwrap();
            file
        };
        let wrote = [
            write(project.join("NOW.md"), 5),
            write(project.join("work").join("ЗАДАЧА.TXT"), 9),
            write(project.join("стар.md"), -5),
            write(project.join("code.rs"), 9),
            write(root.path().join("отвън.md"), 9),
            write(copy.join("own.md"), 7),
            project.join("няма.md"),
            // The same one, as it is named from the folder of the session.
            PathBuf::from("own.md"),
        ];
        let named = |files: Vec<RecordFile>| -> Vec<(String, bool)> {
            files
                .into_iter()
                .map(|one| (one.path, one.inside))
                .collect()
        };
        let own = real(&copy)
            .unwrap()
            .join("own.md")
            .to_string_lossy()
            .into_owned();
        assert_eq!(
            named(seen(&wrote, since, &project, &copy)),
            [
                ("work/ЗАДАЧА.TXT".into(), true),
                (own, false),
                ("NOW.md".into(), true)
            ]
        );
        // Without a folder of its own the copy is not of this session.
        assert_eq!(seen(&wrote, since, &project, &project).len(), 2);
    }
}
