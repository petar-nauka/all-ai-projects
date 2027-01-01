//! The ideas of the user. How they are kept and what is written in a file of a project is decided
//! in the library `desk-ideas`; here is where that file is. The page names a project, and a file
//! only by its name inside it. No text goes to a session from here.

use crate::Desk;
use desk_ideas::{Draft, Fault, InFile, Item, Kept, Projects, Put, Root, Why};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{State, WebviewWindow};

type Done<T> = Result<T, Fault>;

struct Here<'a> {
    desk: &'a Desk,
    /// The page has the file open with a text that is not saved. The draft of it comes later.
    unsaved: bool,
}

impl Here<'_> {
    fn folder(&self, project: i64) -> Result<PathBuf, Why> {
        let projects = self.desk.projects().map_err(|_| Why::Other)?;
        projects.folder(project).map_err(|_| Why::Gone)
    }
}

impl Projects for Here<'_> {
    /// The lock of the database is let go first: the disk of a project can be away.
    fn root(&self, project: i64) -> Result<Root, Why> {
        Ok(Root::open(&self.folder(project)?)?)
    }

    fn is_unsaved(&self, project: i64, file: &str) -> bool {
        self.unsaved || desk_ideas::has_draft(&self.desk.launcher.store.drafts(project), file)
    }
}

#[tauri::command(async)]
pub fn kept_ideas(desk: State<'_, Arc<Desk>>) -> Done<Kept> {
    desk.ideas.kept()
}

/// Answers with its number.
#[tauri::command(async)]
pub fn add_idea(
    desk: State<'_, Arc<Desk>>,
    project: Option<i64>,
    at: String,
    text: String,
    typed: bool,
) -> Done<u64> {
    desk.ideas.add(project, &at, &text, typed)
}

/// One of them, or all of the project, when it has a file.
#[tauri::command(async)]
pub fn ideas_to_file(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    only: Option<u64>,
    unsaved: bool,
) -> Done<Put> {
    let here = Here {
        desk: &desk,
        unsaved,
    };
    desk.ideas.to_file(&here, project, only)
}

#[tauri::command(async)]
pub fn keep_idea_draft(desk: State<'_, Arc<Desk>>, draft: Draft) -> Done<()> {
    desk.ideas.keep_draft(draft)
}

#[tauri::command(async)]
pub fn ideas_in_file(desk: State<'_, Arc<Desk>>, project: i64) -> Done<Option<InFile>> {
    let here = Here {
        desk: &desk,
        unsaved: false,
    };
    desk.ideas.in_file(&here, project)
}

/// The dialog of Windows, in the folder of the project. Answers with the name of the file inside
/// it, and with nothing when he chose none. The words of the dialog are those of the page.
#[tauri::command]
pub async fn choose_ideas_file(
    window: WebviewWindow,
    desk: State<'_, Arc<Desk>>,
    project: i64,
    title: String,
) -> Done<Option<String>> {
    let here = Here {
        desk: &desk,
        unsaved: false,
    };
    let folder = here.folder(project)?;
    let from = folder.clone();
    let chosen = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new()
            .set_title(title)
            .set_parent(&window)
            .set_directory(from)
            .add_filter("Markdown", &["md"])
            .pick_file()
    })
    .await
    .map_err(|_| Why::Other)?;
    let Some(file) = chosen else { return Ok(None) };
    let inside = desk_ideas::inside(&folder, &file).ok_or(Why::BadName)?;
    desk_ideas::is_markdown(inside.as_ref())?;
    Ok(Some(inside))
}

#[tauri::command(async)]
pub fn keep_ideas_in(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    file: String,
    fresh: bool,
    unsaved: bool,
) -> Done<Put> {
    let here = Here {
        desk: &desk,
        unsaved,
    };
    desk.ideas.keep_in(&here, project, &file, fresh)
}

#[tauri::command(async)]
pub fn keep_ideas_here(desk: State<'_, Arc<Desk>>, project: i64) -> Done<()> {
    desk.ideas.keep_here(project)
}

#[tauri::command(async)]
pub fn rewrite_idea(desk: State<'_, Arc<Desk>>, number: u64, text: String) -> Done<()> {
    desk.ideas.rewrite(number, &text)
}

#[tauri::command(async)]
pub fn give_idea_to(desk: State<'_, Arc<Desk>>, number: u64, project: Option<i64>) -> Done<()> {
    desk.ideas.give_to(number, project)
}

#[tauri::command(async)]
pub fn remove_idea(desk: State<'_, Arc<Desk>>, number: u64) -> Done<()> {
    desk.ideas.remove(number)
}

#[tauri::command(async)]
pub fn remove_idea_from_file(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    item: Item,
    unsaved: bool,
) -> Done<()> {
    let here = Here {
        desk: &desk,
        unsaved,
    };
    desk.ideas.remove_from_file(&here, project, &item)
}

#[tauri::command(async)]
pub fn put_ideas_aside(desk: State<'_, Arc<Desk>>) -> Done<()> {
    desk.ideas.put_aside()
}

/// Of a project that was removed. What cannot be written now is no reason to keep the project: its
/// ideas stay under its number and are shown for no project.
pub fn without_project(desk: &Desk, project: i64) {
    let _ = desk.ideas.without_project(project);
}
