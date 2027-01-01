//! The bridge between the files core and a Tauri window. See the README of the panel.
//!
//! The real window adds `.plugin(desk_files_bridge::init())`, the permission
//! `desk-files:default`, and allows folders with `app.files().allow(&folder)`.

mod address;
mod bin;
mod files;
mod outside;
mod shapes;

pub use address::{in_browser, open_address};
pub use bin::WindowsBin;
pub use desk_files::{Bin, FileError, NotTaken};
pub use files::{
    DRAFT_LIMITS, EDIT_LIMIT, Files, LINES_OF_A_FILE, LOOK_EVERY, PICTURE_LIMIT, PORTION,
    VIEW_LIMIT, remove_drafts,
};
pub use outside::{Known, Outside, by_windows, known};
pub use shapes::*;

use std::io;
use std::sync::Arc;
use tauri::ipc::{Channel, Response};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime, State};

type Shared = Arc<Files>;
/// What opens an address of the web, a page or a file of the project, or a folder.
type Opener = Arc<dyn Fn(Outside<'_>) -> io::Result<()> + Send + Sync>;
/// Where deleted things go.
type ToBin = Arc<dyn Bin + Send + Sync>;

pub trait FilesExt<R: Runtime> {
    /// The allowed folders of this program.
    fn files(&self) -> Arc<Files>;
}

impl<R: Runtime, T: Manager<R>> FilesExt<R> for T {
    fn files(&self) -> Arc<Files> {
        self.state::<Shared>().inner().clone()
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    init_with(by_windows)
}

/// With something else in place of Windows, for a test that opens nothing: no browser, no program and
/// no Explorer. What it gets was already found to be allowed.
pub fn init_with<R: Runtime>(
    open: impl Fn(Outside<'_>) -> io::Result<()> + Send + Sync + 'static,
) -> TauriPlugin<R> {
    init_with_bin(open, WindowsBin)
}

/// With another bin too, for a test: nothing of it may land in the Recycle Bin of the user.
pub fn init_with_bin<R: Runtime>(
    open: impl Fn(Outside<'_>) -> io::Result<()> + Send + Sync + 'static,
    bin: impl Bin + Send + Sync + 'static,
) -> TauriPlugin<R> {
    Builder::new("desk-files")
        .invoke_handler(tauri::generate_handler![
            list,
            read,
            view,
            picture,
            save,
            create_text,
            create_file,
            create_folder,
            rename,
            what_goes,
            to_bin,
            search,
            cancel_search,
            search_inside,
            cancel_search_inside,
            watch,
            open_link,
            about,
            open_page,
            how_opens,
            open_file,
            show_in_folder,
            open_folder,
            whole_path,
            list_drafts,
            read_draft,
            write_draft,
            remove_draft
        ])
        .setup(|app, _| {
            app.manage(Shared::default());
            app.manage::<Opener>(Arc::new(open));
            app.manage::<ToBin>(Arc::new(bin));
            Ok(())
        })
        .build()
}

/// The core waits for the disk, so every call runs on a thread that is made for waiting.
async fn away<T: Send + 'static>(
    files: State<'_, Shared>,
    work: impl FnOnce(&Files) -> Answer<T> + Send + 'static,
) -> Answer<T> {
    let files = files.inner().clone();
    tauri::async_runtime::spawn_blocking(move || work(&files))
        .await
        .unwrap_or_else(|_| Err(Problem::new("broken")))
}

#[tauri::command]
async fn list(
    files: State<'_, Shared>,
    root: u32,
    path: String,
    rows: Channel<Vec<Row>>,
) -> Answer<Listed> {
    // A portion that cannot be sent has no window to go to any more.
    away(files, move |f| f.list(root, &path, |part| drop(rows.send(part)))).await
}

#[tauri::command]
async fn read(files: State<'_, Shared>, root: u32, path: String) -> Answer<Reading> {
    away(files, move |f| f.read(root, &path)).await
}

#[tauri::command]
async fn view(
    files: State<'_, Shared>,
    root: u32,
    path: String,
    encoding: Shown,
) -> Answer<Viewing> {
    away(files, move |f| f.view(root, &path, encoding)).await
}

/// As bytes, not as a list of numbers in JSON.
#[tauri::command]
async fn picture(files: State<'_, Shared>, root: u32, path: String) -> Answer<Response> {
    away(files, move |f| f.picture(root, &path)).await.map(Response::new)
}

#[tauri::command]
async fn about(files: State<'_, Shared>, root: u32, path: String) -> Answer<AboutFile> {
    away(files, move |f| f.about(root, &path)).await
}

#[tauri::command]
async fn open_page(
    files: State<'_, Shared>,
    opener: State<'_, Opener>,
    root: u32,
    path: String,
) -> Answer<()> {
    let opener = opener.inner().clone();
    away(files, move |f| f.open_page(root, &path, &|page| opener(Outside::Page(page)))).await
}

#[tauri::command]
async fn how_opens(files: State<'_, Shared>, root: u32, path: String) -> Answer<Opens> {
    away(files, move |f| f.how_opens(root, &path, &known)).await
}

#[tauri::command]
async fn open_file(
    files: State<'_, Shared>,
    opener: State<'_, Opener>,
    root: u32,
    path: String,
) -> Answer<()> {
    let opener = opener.inner().clone();
    away(files, move |f| f.open_file(root, &path, &known, &*opener)).await
}

#[tauri::command]
async fn show_in_folder(
    files: State<'_, Shared>,
    opener: State<'_, Opener>,
    root: u32,
    path: String,
) -> Answer<()> {
    let opener = opener.inner().clone();
    away(files, move |f| f.show_in_folder(root, &path, &*opener)).await
}

#[tauri::command]
async fn open_folder(
    files: State<'_, Shared>,
    opener: State<'_, Opener>,
    root: u32,
    path: String,
) -> Answer<()> {
    let opener = opener.inner().clone();
    away(files, move |f| f.open_folder(root, &path, &*opener)).await
}

#[tauri::command]
async fn whole_path(files: State<'_, Shared>, root: u32, path: String) -> Answer<String> {
    away(files, move |f| f.whole_path(root, &path)).await
}

#[tauri::command]
async fn save(
    files: State<'_, Shared>,
    root: u32,
    path: String,
    version: Mark,
    text: String,
) -> Answer<Mark> {
    away(files, move |f| f.save(root, &path, version, &text)).await
}

#[tauri::command]
async fn create_text(
    files: State<'_, Shared>,
    root: u32,
    path: String,
    text: String,
    bom: bool,
    endings: Endings,
) -> Answer<Mark> {
    away(files, move |f| f.create_text(root, &path, &text, bom, endings)).await
}

#[tauri::command]
async fn create_file(files: State<'_, Shared>, root: u32, path: String) -> Answer<()> {
    away(files, move |f| f.create_file(root, &path)).await
}

#[tauri::command]
async fn create_folder(files: State<'_, Shared>, root: u32, path: String) -> Answer<()> {
    away(files, move |f| f.create_folder(root, &path)).await
}

#[tauri::command]
async fn rename(files: State<'_, Shared>, root: u32, from: String, to: String) -> Answer<()> {
    away(files, move |f| f.rename(root, &from, &to)).await
}

#[tauri::command]
async fn what_goes(files: State<'_, Shared>, root: u32, path: String) -> Result<Going, Stopped> {
    away(files, move |f| Ok(f.what_goes(root, &path))).await?
}

#[tauri::command]
async fn to_bin(
    files: State<'_, Shared>,
    bin: State<'_, ToBin>,
    root: u32,
    path: String,
    asked: Going,
) -> Result<(), Stopped> {
    let bin = bin.inner().clone();
    away(files, move |f| Ok(f.to_bin(root, &path, asked, &*bin))).await?
}

#[tauri::command]
async fn search(
    files: State<'_, Shared>,
    root: u32,
    words: String,
    id: u64,
    hits: Channel<Vec<Hit>>,
) -> Answer<Ended> {
    away(files, move |f| f.search(root, &words, id, |part| drop(hits.send(part)))).await
}

#[tauri::command]
fn cancel_search(files: State<'_, Shared>, id: u64) {
    files.cancel_search(id);
}

#[tauri::command]
async fn search_inside(
    files: State<'_, Shared>,
    root: u32,
    text: String,
    id: u64,
    found: Channel<Vec<Inside>>,
) -> Answer<EndedInside> {
    away(files, move |f| f.search_inside(root, &text, id, |part| drop(found.send(part)))).await
}

#[tauri::command]
fn cancel_search_inside(files: State<'_, Shared>, id: u64) {
    files.cancel_search_inside(id);
}

#[tauri::command]
async fn watch(
    files: State<'_, Shared>,
    root: u32,
    who: Who,
    turn: u64,
    items: Vec<Seen>,
    changes: Channel<Vec<Changed>>,
) -> Answer<()> {
    away(files, move |f| f.watch(root, who, turn, items, move |part| changes.send(part).is_ok()))
        .await
}

#[tauri::command]
async fn list_drafts(files: State<'_, Shared>, root: u32) -> Answer<DraftList> {
    away(files, move |f| f.list_drafts(root)).await
}

#[tauri::command]
async fn read_draft(files: State<'_, Shared>, root: u32, path: String) -> Answer<Draft> {
    away(files, move |f| f.read_draft(root, &path)).await
}

#[tauri::command]
async fn write_draft(files: State<'_, Shared>, root: u32, draft: Draft) -> Answer<()> {
    away(files, move |f| f.write_draft(root, draft)).await
}

#[tauri::command]
async fn remove_draft(files: State<'_, Shared>, root: u32, path: String) -> Answer<()> {
    away(files, move |f| f.remove_draft(root, &path)).await
}

#[tauri::command]
async fn open_link(
    files: State<'_, Shared>,
    opener: State<'_, Opener>,
    address: String,
) -> Answer<()> {
    let opener = opener.inner().clone();
    away(files, move |_| open_address(&address, &|web| opener(Outside::Address(web)))).await
}
