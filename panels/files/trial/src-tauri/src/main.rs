#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bin;
mod sample;

use desk_files_bridge::{FilesExt, Outside, by_windows};
use serde::Serialize;
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

/// Another data folder, for the tests.
const DATA_FOLDER_VARIABLE: &str = "DESK_FILES_TRIAL_DATA_DIR";
/// The answer in place of the folder dialog, for the tests.
const CHOSEN_VARIABLE: &str = "DESK_FILES_TRIAL_CHOSEN";

/// A file that gets the addresses in place of the browser, for the tests.
const LINKS_VARIABLE: &str = "DESK_FILES_TRIAL_LINKS";

struct Data(PathBuf);

#[derive(Serialize)]
struct Opened {
    root: u32,
    folder: String,
}

/// A folder for each project, by a number made from its path. It must stay the same from one
/// start to the next, which the hashes of the standard library do not promise.
fn place_of_drafts(data: &Path, folder: &Path) -> PathBuf {
    let whole = folder.canonicalize().unwrap_or(folder.into());
    let name = whole.to_string_lossy().to_lowercase();
    let number = name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |sum, byte| {
        (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    data.join("чернови").join(format!("{number:016x}"))
}

fn open(app: &AppHandle, folder: &Path, instead: Option<u32>) -> Result<Opened, String> {
    let files = app.files();
    let root = files.allow(folder).map_err(|e| format!("Папката не се отвори: {e}"))?;
    if let Some(old) = instead {
        files.forget(old);
    }
    // When it fails the page has no drafts and says so.
    if let Err(e) = files.keep_drafts(root, &place_of_drafts(&app.state::<Data>().0, folder)) {
        eprintln!("no drafts: {e}");
    }
    Ok(Opened { root, folder: folder.display().to_string() })
}

/// The page asks for a dialog and never names a folder itself.
#[tauri::command]
async fn choose_folder(
    app: AppHandle,
    window: WebviewWindow,
    instead: Option<u32>,
) -> Result<Option<Opened>, String> {
    let chosen = match std::env::var_os(CHOSEN_VARIABLE) {
        Some(folder) => Some(PathBuf::from(folder)),
        None => tauri::async_runtime::spawn_blocking(move || {
            rfd::FileDialog::new().set_title("Избери папка").set_parent(&window).pick_folder()
        })
        .await
        .map_err(|_| "Прозорецът за избор на папка не се отвори.".to_string())?,
    };
    chosen.map(|folder| open(&app, &folder, instead)).transpose()
}

#[tauri::command(async)]
fn sample_folder(
    app: AppHandle,
    data: State<'_, Data>,
    instead: Option<u32>,
) -> Result<Opened, String> {
    let folder = data.0.join("Пробна папка");
    sample::make(&folder).map_err(|e| format!("Пробната папка не се направи: {e}"))?;
    open(&app, &folder, instead)
}

fn open_outside(what: Outside<'_>) -> io::Result<()> {
    match std::env::var_os(LINKS_VARIABLE) {
        Some(file) => {
            writeln!(OpenOptions::new().create(true).append(true).open(file)?, "{what}")
        }
        None => by_windows(what),
    }
}

/// The window shows its own page and nothing else, whatever is clicked in it.
fn own_page(url: &tauri::Url) -> bool {
    url.host_str() == Some("tauri.localhost") || (cfg!(dev) && url.host_str() == Some("localhost"))
}

fn main() {
    let script = std::env::var_os(DATA_FOLDER_VARIABLE).is_some();
    tauri::Builder::default()
        .plugin(desk_files_bridge::init_with_bin(open_outside, bin::place(script)))
        .setup(|app| {
            let data = match std::env::var_os(DATA_FOLDER_VARIABLE) {
                Some(place) if !place.is_empty() => std::path::absolute(PathBuf::from(place))?,
                _ => app.path().local_data_dir()?.join("Project Desk Files Trial"),
            };
            std::fs::create_dir_all(&data)?;
            app.manage(Data(data.clone()));
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Файлове и редактор: проба")
                .inner_size(1180.0, 760.0)
                .min_inner_size(640.0, 420.0)
                // F5 and Ctrl+R would load the page again and lose text that is not saved.
                .browser_accelerator_keys(false)
                .on_navigation(own_page)
                .data_directory(data.join("webview"))
                .build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![choose_folder, sample_folder])
        .run(tauri::generate_context!())
        .expect("the trial window could not start");
}
