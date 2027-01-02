//! Which folders the page may read and write through the files panel: those of the projects
//! whose tab is open, and where the texts that are not saved are kept. The page names a
//! project, never a folder.

use crate::{Answered, Desk, text};
use desk_core::error::DeskError;
use desk_core::projects::OpenFiles;
use desk_files_bridge::{Files, FilesExt, Outside, by_windows, in_browser};
use desk_words::say;
use serde::Serialize;
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use tauri::{AppHandle, Manager, State, Url};

/// By project, the number under which the panel knows its folder.
#[derive(Default)]
pub struct Folders(Mutex<HashMap<i64, u32>>);

impl Folders {
    fn all(&self) -> MutexGuard<'_, HashMap<i64, u32>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn give(&self, files: &Files, project: i64, folder: &Path, drafts: &Path) -> Answered<u32> {
        if let Some(root) = self.all().get(&project) {
            return Ok(*root);
        }
        // Without the lock: a disk that is away can take seconds to answer.
        let new = files
            .allow(folder)
            .map_err(|_| text(DeskError::FolderMissing))?;
        // Refused when the data of the program lies inside the project. The files open all the
        // same, and the editor says that there are no drafts.
        let _ = files.keep_drafts(new, drafts);
        let root = *self.all().entry(project).or_insert(new);
        if root != new {
            files.forget(new);
        }
        Ok(root)
    }

    fn forget(&self, files: &Files, which: impl Fn(i64) -> bool) {
        self.all().retain(|project, root| {
            let goes = which(*project);
            if goes {
                files.forget(*root);
            }
            !goes
        });
    }
}

/// Of the projects that were closed or removed.
pub fn forget(app: &AppHandle, which: impl Fn(i64) -> bool) {
    app.state::<Folders>().forget(&app.files(), which);
}

#[derive(Serialize)]
pub struct Opened {
    root: u32,
    open: OpenFiles,
}

#[tauri::command(async)]
pub fn open_files(
    app: AppHandle,
    desk: State<'_, Arc<Desk>>,
    folders: State<'_, Folders>,
    project: i64,
) -> Answered<Opened> {
    let place = desk.projects()?.open_folder(project).map_err(text)?;
    let drafts = desk.launcher.store.drafts(project);
    let root = folders.give(&app.files(), project, &place, &drafts)?;
    let still = desk.projects().and_then(|p| {
        p.open_folder(project)
            .and_then(|_| p.open_files(project))
            .map_err(text)
    });
    // Its tab was closed while the disk was asked.
    if still.is_err() {
        forget(&app, |p| p == project);
    }
    Ok(Opened { root, open: still? })
}

#[tauri::command(async)]
pub fn keep_open_files(desk: State<'_, Arc<Desk>>, project: i64, open: OpenFiles) -> Answered<()> {
    desk.projects()?
        .set_open_files(project, &open)
        .map_err(text)
}

/// How many texts of a project are kept as drafts. Its tab may be closed.
#[tauri::command(async)]
pub fn count_drafts(desk: State<'_, Arc<Desk>>, project: i64) -> usize {
    drafts_in(&desk.launcher.store.drafts(project))
}

pub fn drafts_in(folder: &Path) -> usize {
    let entries = folder.read_dir().into_iter().flatten().flatten();
    entries
        .filter(|e| e.path().extension().is_some_and(|x| x == "draft"))
        .count()
}

/// Of a project that was removed. Answers with what to tell the user when something is left.
pub fn remove_drafts(folder: &Path) -> Option<String> {
    desk_files_bridge::remove_drafts(folder).err().map(|_| {
        say!(
            "Проектът е махнат, но черновите му не се изтриха. Те са в „{}“.",
            "The project has been removed, but its drafts were not deleted. They are in “{}”.",
            folder.display()
        )
    })
}

/// An address that a program wrote in a terminal, after the user said yes to exactly it.
#[tauri::command(async)]
pub fn open_address(desk: State<'_, Arc<Desk>>, address: String) -> Answered<()> {
    let links = desk.trial.then(|| desk.launcher.store.root.join(LINKS));
    let address = web_address(&address).ok_or(desk_words::text(
        "Това не е адрес на страница.",
        "This is not the address of a page.",
    ))?;
    // Without the address: the words can be shown and kept elsewhere.
    open_link(address, links.as_deref()).map_err(|e| {
        say!(
            "Windows не отвори адреса: {e}",
            "Windows did not open the address: {e}"
        )
    })
}

/// Only http and https, and only when it stands exactly as it is read: what the user saw is
/// what is opened. Windows would also open a file or start a program from a text.
fn web_address(given: &str) -> Option<&str> {
    let read = Url::parse(given).ok()?;
    let web = matches!(read.scheme(), "http" | "https") && read.has_host();
    let nobody = read.username().is_empty() && read.password().is_none();
    (web && nobody && read.as_str() == given).then_some(given)
}

/// In the data of a trial: what would have been opened.
pub const LINKS: &str = "links.txt";

/// A link of the preview, of an answer or of a terminal. With `instead`, on the data of a trial, nothing is opened and the
/// address is written there.
pub fn open_link(address: &str, instead: Option<&Path>) -> io::Result<()> {
    match instead {
        Some(file) => {
            let mut file = OpenOptions::new().create(true).append(true).open(file)?;
            writeln!(file, "{address}")
        }
        None => in_browser(address),
    }
}

/// What the tree, the editor and the preview give to Windows. With `instead` nothing is opened.
pub fn open_outside(what: Outside<'_>, instead: Option<&Path>) -> io::Result<()> {
    match instead {
        Some(_) => open_link(&what.to_string(), instead),
        None => by_windows(what),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use desk_files_bridge::{Draft, Reading};

    #[test]
    fn a_folder_is_read_under_one_number_until_it_is_forgotten() {
        let place = tempfile::tempdir().unwrap();
        let [one, two] = ["Проект 1", "Проект 2"].map(|name| {
            let folder = place.path().join(name);
            std::fs::create_dir(&folder).unwrap();
            std::fs::write(folder.join("бележки.md"), name).unwrap();
            folder
        });
        let (folders, files) = (Folders::default(), Files::default());
        let drafts = place.path().join("чернови");
        let reads = |root| files.list(root, "", |_| ()).is_ok();

        let first = folders.give(&files, 1, &one, &drafts).unwrap();
        let second = folders.give(&files, 2, &two, &drafts).unwrap();
        assert_ne!(first, second);
        let same = folders.give(&files, 1, &one, &drafts).unwrap();
        assert_eq!(same, first, "once");
        assert!(reads(first) && reads(second));

        folders.forget(&files, |project| project == 1);
        assert!(!reads(first), "a closed project is not read any more");
        assert!(reads(second), "the other one is");

        let again = folders.give(&files, 1, &one, &drafts).unwrap();
        assert!(again != first && reads(again));
        let gone = place.path().join("няма");
        assert!(folders.give(&files, 3, &gone, &drafts).is_err());
    }

    #[test]
    fn a_draft_outlives_the_program_and_not_the_project() {
        let place = tempfile::tempdir().unwrap();
        let [project, other] = ["Проект", "Друг"].map(|name| {
            let folder = place.path().join(name);
            std::fs::create_dir(&folder).unwrap();
            std::fs::write(folder.join("бележки.md"), "на диска").unwrap();
            folder
        });
        let [drafts, of_other] =
            ["project-1", "project-2"].map(|n| place.path().join("данни").join(n));
        let write = |files: &Files, root: u32| {
            let Ok(Reading::Text {
                bom,
                endings,
                version,
                ..
            }) = files.read(root, "бележки.md")
            else {
                panic!("the file is a text")
            };
            files.write_draft(
                root,
                Draft {
                    path: "бележки.md".into(),
                    text: "Ѝ, „незаписан“ № 5".into(),
                    bom,
                    endings,
                    version,
                },
            )
        };

        let (folders, files) = (Folders::default(), Files::default());
        let root = folders.give(&files, 1, &project, &drafts).unwrap();
        write(&files, root).unwrap();
        let second = folders.give(&files, 2, &other, &of_other).unwrap();
        write(&files, second).unwrap();
        folders.forget(&files, |p| p == 1);
        assert_eq!(drafts_in(&drafts), 1, "a closed tab keeps it");

        // The next start of the program.
        let (folders, files) = (Folders::default(), Files::default());
        let root = folders.give(&files, 1, &project, &drafts).unwrap();
        let draft = files.read_draft(root, "бележки.md").unwrap();
        assert_eq!(draft.text, "Ѝ, „незаписан“ № 5");
        let on_disk = std::fs::read_to_string(project.join("бележки.md")).unwrap();
        assert_eq!(on_disk, "на диска");

        assert_eq!(remove_drafts(&drafts), None);
        assert!(!drafts.exists());
        assert_eq!(drafts_in(&drafts), 0);
        assert_eq!(drafts_in(&of_other), 1, "those of the other project stay");
    }

    #[test]
    fn drafts_inside_the_project_are_refused_and_its_files_open() {
        let place = tempfile::tempdir().unwrap();
        std::fs::write(place.path().join("а.md"), "а").unwrap();
        let files = Files::default();
        let inside = place.path().join("данни");
        let root = Folders::default()
            .give(&files, 1, place.path(), &inside)
            .unwrap();
        assert!(files.read(root, "а.md").is_ok());
        assert!(files.list_drafts(root).is_err());
        assert!(!inside.exists());
    }

    #[test]
    fn only_an_address_of_the_web_as_it_was_shown_goes_to_windows() {
        for good in [
            "https://example.com/",
            "http://example.com:8080/a?b=c&d=%D1%8F#e",
            "https://xn--e1afmkfd.example/",
            "http://127.0.0.1:3000/",
        ] {
            assert_eq!(web_address(good), Some(good));
        }
        for bad in [
            "",
            "example.com",
            "file:///C:/Windows/notepad.exe",
            r"C:\Windows\notepad.exe",
            r"\\example.com\share\a.exe",
            "javascript:alert(1)",
            "data:text/html,a",
            "vscode://file/a",
            "ftp://example.com/",
            "https:",
            // Read as something else than it says.
            "https:example.com",
            "https://example.com",
            "HTTPS://EXAMPLE.COM/",
            " https://example.com/",
            "https://example.com/\n",
            "https://example.com/a b",
            "https://example.com/я",
            "https://name@example.com/",
            "https://name:word@example.com/",
        ] {
            assert_eq!(web_address(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_link_of_a_trial_opens_nothing() {
        let place = tempfile::tempdir().unwrap();
        let file = place.path().join("links.txt");
        open_link("https://example.org/", Some(&file)).unwrap();
        open_link("https://example.com/", Some(&file)).unwrap();
        assert_eq!(
            std::fs::read_to_string(file).unwrap(),
            "https://example.org/\nhttps://example.com/\n"
        );
    }

    #[test]
    fn neither_does_a_file_or_a_folder_of_a_trial() {
        let place = tempfile::tempdir().unwrap();
        let file = place.path().join("links.txt");
        for what in [
            Outside::File(r"C:\Проба\цени.xlsx"),
            Outside::Shown(r"C:\Проба\цени.xlsx"),
            Outside::Folder(r"C:\Проба"),
        ] {
            open_outside(what, Some(&file)).unwrap();
        }
        assert_eq!(
            std::fs::read_to_string(file).unwrap(),
            "file C:\\Проба\\цени.xlsx\nshown C:\\Проба\\цени.xlsx\nfolder C:\\Проба\n"
        );
    }
}
