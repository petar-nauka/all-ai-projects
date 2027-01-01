//! A window for trying the list of changes, apart from the program and its data. What it shows
//! by itself is made up. The folder that the user chooses is only read.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod sample;

use desk_changes_bridge::{ChangesDesk, Git, init};
use sample::Case;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use tauri::{Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

/// Another data folder, for the tests.
const DATA_FOLDER_VARIABLE: &str = "DESK_CHANGES_TRIAL_DIR";

struct Trial {
    desk: ChangesDesk,
    data: PathBuf,
    last: AtomicI64,
}

#[derive(Serialize)]
struct Opened {
    project: i64,
    folder: String,
}

impl Trial {
    /// Every folder that is opened is a new project for the panel, and the only one.
    fn open(&self, folder: &Path, git: Git) -> Opened {
        let project = self.last.fetch_add(1, Ordering::Relaxed) + 1;
        self.desk.set_git(git);
        self.desk.set_projects([(project, folder.to_owned())]);
        Opened { project, folder: folder.display().to_string() }
    }
}

/// The page asks for a dialog and never names a folder itself.
#[tauri::command]
async fn choose_folder(
    window: WebviewWindow,
    trial: State<'_, Trial>,
) -> Result<Option<Opened>, String> {
    let chosen = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new().set_title("Избери папка").set_parent(&window).pick_folder()
    })
    .await
    .map_err(|_| "Прозорецът за избор на папка не се отвори.".to_string())?;
    // Here the settings of Git of this computer are the ones that count, as in the program.
    Ok(chosen.map(|folder| trial.open(&folder, Git::here())))
}

#[tauri::command(async)]
fn made_up(trial: State<'_, Trial>, case: Case) -> Result<Opened, String> {
    let git = sample::git(&trial.data).map_err(|e| format!("Няма място за пробата: {e}"))?;
    let folder = sample::make(&trial.data, case, &git)
        .map_err(|e| format!("Пробната папка не се направи: {e}"))?;
    Ok(trial.open(&folder, if case == Case::NoGit { sample::without_git(git) } else { git }))
}

fn main() {
    let desk = ChangesDesk::new(Git::here());
    tauri::Builder::default()
        .plugin(init(desk.clone()))
        .setup(|app| {
            let data = match std::env::var_os(DATA_FOLDER_VARIABLE) {
                Some(place) if !place.is_empty() => std::path::absolute(PathBuf::from(place))?,
                _ => app.path().local_data_dir()?.join("Project Desk Changes Trial"),
            };
            std::fs::create_dir_all(&data)?;
            app.manage(Trial { desk, data: data.clone(), last: AtomicI64::new(0) });
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Промените в проекта: проба")
                .inner_size(1240.0, 780.0)
                .min_inner_size(560.0, 420.0)
                .browser_accelerator_keys(false)
                .data_directory(data.join("webview"))
                .build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![choose_folder, made_up])
        .run(tauri::generate_context!())
        .expect("the trial window could not start");
}
