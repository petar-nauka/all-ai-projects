//! „Табло“: in which projects it is on, what the `tablo.json` there says, and whether a session of the program
//! wrote that text. The form and the reading are in the library `desk-board`. Nothing goes to a session from
//! here, and what stands in the file is never a permission.

use crate::{Answered, Desk, keys::free_for_damaged, secret_use, text};
use desk_board::{FILE, Fault, Found, NoCopy};
use desk_conversation::{Act, Deed};
use desk_files::Root;
use desk_words::say;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use tauri::State;

/// In the data folder of the program.
const KEPT: &str = "boards";
/// The ends of its name: as it is, and while it is written.
const ENDS: [&str; 2] = ["json", "json.new"];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    /// The projects with a board beside their sessions.
    on: BTreeSet<i64>,
    /// For a project: the mark of the last text that a conversation of it was seen to write.
    wrote: BTreeMap<i64, String>,
}

pub struct Boards {
    root: PathBuf,
    kept: Mutex<Kept>,
}

impl Boards {
    pub fn new(root: &Path) -> Self {
        let file = root.join(KEPT).with_extension(ENDS[0]);
        let kept = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|_| {
                // It stays beside the new one. Without it every board is off, and no text is known.
                let _ = fs::rename(&file, free_for_damaged(root, KEPT));
                Kept::default()
            }),
            Err(_) => Kept::default(),
        };
        Self {
            root: root.into(),
            kept: Mutex::new(kept),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn is_on(&self, project: i64) -> bool {
        self.lock().on.contains(&project)
    }

    /// On the disk first: in one step, so that after a sudden end the file is the old one or the new one.
    fn change(&self, how: impl FnOnce(&mut Kept)) -> Answered<()> {
        let mut kept = self.lock();
        let mut next = kept.clone();
        how(&mut next);
        if *kept == next {
            return Ok(());
        }
        let [file, new] = ENDS.map(|end| self.root.join(KEPT).with_extension(end));
        let put = || {
            let mut out = File::create(&new)?;
            out.write_all(&serde_json::to_vec(&next)?)?;
            out.sync_all()?;
            drop(out);
            fs::rename(&new, &file)
        };
        put().map_err(|e| {
            let _ = fs::remove_file(&new);
            say!(
                "Windows не записа файла „{KEPT}.json“: {e}.",
                "Windows did not save the file “{KEPT}.json”: {e}."
            )
        })?;
        *kept = next;
        Ok(())
    }

    pub fn forget(&self, project: i64) {
        let _ = self.change(|kept| {
            kept.on.remove(&project);
            kept.wrote.remove(&project);
        });
    }

    /// A conversation of this project wrote the board: what stands in it now is its text.
    fn wrote(&self, project: i64, folder: &Path) {
        let mark = Root::open(folder)
            .ok()
            .and_then(|root| desk_board::mark(&root));
        if let Some(mark) = mark {
            let _ = self.change(|kept| drop(kept.wrote.insert(project, mark)));
        }
    }

    fn has_seen(&self, project: i64, mark: &str) -> bool {
        self.lock()
            .wrote
            .get(&project)
            .is_some_and(|one| one == mark)
    }
}

/// What a conversation did, for the one file that matters here.
pub fn did(desk: &Desk, session: i64, deed: &Deed) {
    let Act::Wrote { files } = &deed.act else {
        return;
    };
    let may_be = |path: &str| path.to_lowercase().ends_with(FILE);
    let named = || {
        files
            .iter()
            .flat_map(|one| [Some(&one.path), one.to.as_ref()].into_iter().flatten())
    };
    if !named().any(|path| may_be(path)) {
        return;
    }
    let Some((project, folder)) = secret_use::about(desk, session).map(|about| about.place())
    else {
        return;
    };
    // Where it is off nothing is read. What was written before is then not known, and waits for „Изпрати“.
    if desk.boards.is_on(project) && named().any(|path| is_board(path, &folder)) {
        desk.boards.wrote(project, &folder);
    }
}

/// Whether it is the board in the folder of the project, and not one deeper in it.
fn is_board(path: &str, folder: &Path) -> bool {
    let plain = |path: &Path| path.to_string_lossy().replace('/', "\\").to_lowercase();
    let path = path
        .strip_prefix("./")
        .or(path.strip_prefix(".\\"))
        .unwrap_or(path);
    // A whole path stays as it is.
    plain(&folder.join(path)) == plain(&folder.join(FILE))
}

#[derive(Serialize)]
pub struct Told {
    found: Option<Found>,
    /// Why there is none to be seen. Neither: the project has no board yet.
    fault: Option<Fault>,
    /// A conversation of this project wrote this very text. Without it nobody here knows who did.
    ours: bool,
}

/// The projects where it is on.
#[tauri::command(async)]
pub fn boards(desk: State<'_, Arc<Desk>>) -> Vec<i64> {
    desk.boards.lock().on.iter().copied().collect()
}

#[tauri::command(async)]
pub fn turn_board(desk: State<'_, Arc<Desk>>, project: i64, on: bool) -> Answered<()> {
    desk.projects()?.folder(project).map_err(text)?;
    desk.boards.change(|kept| {
        if on {
            kept.on.insert(project);
        } else {
            kept.on.remove(&project);
        }
    })
}

fn root(desk: &Desk, project: i64) -> Result<Root, Fault> {
    let folder = desk
        .projects()
        .ok()
        .and_then(|all| all.folder(project).ok());
    // The lock of the database is let go by now: the disk of a project can be away.
    Root::open(&folder.ok_or(Fault::Gone)?).map_err(|_| Fault::Gone)
}

/// `far`: the files on other computers that he has said may be read, as the board names them. Nothing is read
/// where the board is off.
#[tauri::command(async)]
pub fn board(desk: State<'_, Arc<Desk>>, project: i64, far: Vec<String>) -> Option<Told> {
    desk.boards
        .is_on(project)
        .then(|| tell(&desk, project, &far))
}

fn tell(desk: &Desk, project: i64, far: &[String]) -> Told {
    let (found, fault) = match root(desk, project).and_then(|root| desk_board::read(&root, far)) {
        Ok(found) => (found, None),
        Err(fault) => (None, Some(fault)),
    };
    let ours = found
        .as_ref()
        .is_some_and(|found| desk.boards.has_seen(project, &found.mark));
    Told { found, fault, ours }
}

/// His press on a file that the board names. One of the project is answered with its name there, for the editor.
/// One from outside is only shown in Explorer: nothing that a board names is ever started.
#[tauri::command(async)]
pub fn open_from_board(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    path: String,
) -> Result<Option<String>, NoCopy> {
    let root = root(&desk, project).map_err(|_| NoCopy::Gone)?;
    let there = desk_board::there(&root, &path, true)?;
    if let Some(inside) = there.inside(&root).filter(|_| there.path.is_file()) {
        return Ok(Some(inside));
    }
    desk_files::show_in_explorer(&there.path).map_err(|_| NoCopy::Other)?;
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parcels::tests::place;

    fn write(folder: &Path, text: &str) {
        fs::write(folder.join(FILE), text).unwrap();
    }

    #[test]
    fn what_is_on_stays_and_a_damaged_file_is_put_aside() {
        let all = tempfile::tempdir().unwrap();
        let boards = Boards::new(all.path());
        assert!(!boards.is_on(1));
        boards.change(|kept| kept.on.extend([1, 2])).unwrap();
        boards.forget(2);
        let again = Boards::new(all.path());
        assert!(again.is_on(1) && !again.is_on(2));
        fs::write(all.path().join("boards.json"), "{").unwrap();
        assert!(!Boards::new(all.path()).is_on(1));
        assert_eq!(
            fs::read_to_string(all.path().join("boards.damaged-1.json")).unwrap(),
            "{"
        );
    }

    #[test]
    fn only_the_file_of_the_project_itself_is_its_board() {
        let folder = Path::new(r"C:\Моят проект");
        for path in [
            "tablo.json",
            "./tablo.json",
            "TABLO.json",
            r"C:\моят проект\tablo.json",
            "C:/Моят проект/tablo.json",
        ] {
            assert!(is_board(path, folder), "{path}");
        }
        for path in [
            "вътре/tablo.json",
            r"C:\друг\tablo.json",
            "моеtablo.json",
            "../tablo.json",
        ] {
            assert!(!is_board(path, folder), "{path}");
        }
    }

    /// The hour is no part of the text. Every other change by somebody else is.
    #[test]
    fn a_text_is_known_only_while_it_is_the_one_that_a_session_wrote() {
        let p = place();
        let desk = &p.here.0;
        let (project, folder) = desk.projects().unwrap().folders().unwrap().remove(0);
        desk.boards
            .change(|kept| kept.on.extend([project]))
            .unwrap();
        let ours = || tell(desk, project, &[]).ours;
        write(&folder, r#"{"headline":"а","updated":"сега"}"#);
        assert!(!ours(), "nobody knows who wrote it");
        desk.boards.wrote(project, &folder);
        assert!(ours());
        write(&folder, r#"{"headline":"а","updated":"2026-12-28 10:00"}"#);
        assert!(ours());
        write(&folder, r#"{"headline":"б","updated":"сега"}"#);
        assert!(!ours());
    }
}
