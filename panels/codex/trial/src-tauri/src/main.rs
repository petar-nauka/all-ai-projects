//! A window for trying the Codex panel, apart from the program and its data.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod past;
mod plays;
mod repository;
mod said;

use desk_conversation::{Choice, Keep, Me, Setup};
use plays::Plays;
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::AtomicU32;
use std::sync::{Arc, Mutex};
use tauri::{DragDropEvent, Manager, WebviewUrl, WebviewWindowBuilder};

/// Another place for the data, for the tests. With it the stand-in also writes down its lines.
const DATA_FOLDER_VARIABLE: &str = "DESK_CODEX_TRIAL_DIR";
/// For the tests: the window plays a host that asks about the account itself. It says no
/// while the file `hold` is in the data folder.
const HOST_VARIABLE: &str = "DESK_CODEX_TRIAL_HOST";
/// For the tests: a file for the addresses of links, in place of the browser.
const LINKS_VARIABLE: &str = "DESK_CODEX_TRIAL_LINKS";
/// For measuring: the folder of the project that every scene works in. Only its names are read.
const PROJECT_VARIABLE: &str = "DESK_CODEX_TRIAL_PROJECT";
/// For the tests: the folder of a scene of an earlier window. Every scene returns to its
/// conversation.
const EARLIER_VARIABLE: &str = "DESK_CODEX_TRIAL_EARLIER";
/// For the tests: the window begins with no tabs of the last time.
const FRESH_VARIABLE: &str = "DESK_CODEX_TRIAL_FRESH";
/// The window plays a computer without Codex. For the tests it is there again as soon as the file
/// `codex` is in the data folder.
const NO_CODEX_VARIABLE: &str = "DESK_CODEX_TRIAL_NO_CODEX";

/// For the tests: the page may say what is dragged over the window, since a script has no hand.
const DROPS_VARIABLE: &str = "DESK_CODEX_TRIAL_DROPS";

/// `is` is `over`, `gone` or `dropped`. In the real window only Windows says this.
#[tauri::command]
fn trial_drag(window: tauri::Window, is: &str, paths: Vec<PathBuf>, x: f64, y: f64) {
    if std::env::var_os(DROPS_VARIABLE).is_none() {
        return;
    }
    let position = tauri::PhysicalPosition::new(x, y);
    let event = match is {
        "dropped" => DragDropEvent::Drop { paths, position },
        "over" => DragDropEvent::Over { position },
        _ => DragDropEvent::Leave,
    };
    desk_conversation::dragged(window.app_handle(), window.label(), &event);
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![trial_drag])
        .setup(|app| {
            let given = std::env::var_os(DATA_FOLDER_VARIABLE).filter(|place| !place.is_empty());
            let root = match &given {
                Some(place) => std::path::absolute(PathBuf::from(place))?,
                None => app.path().local_data_dir()?.join("Project Desk Codex Trial"),
            };
            let earlier = Arc::new(Mutex::new(Choice::default()));
            let account = Arc::new(Mutex::new(plays::account(false)));
            let program = std::env::current_exe()?;
            let beside = program.parent().ok_or("the program has no folder")?;
            // The process number keeps two windows apart.
            let plays = Plays {
                stand_in: beside.join("desk-codex-stand-in.exe"),
                missing_until: std::env::var_os(NO_CODEX_VARIABLE)
                    .is_some_and(|v| !v.is_empty())
                    .then(|| root.join("codex")),
                root: root.join("plays").join(std::process::id().to_string()),
                record: given.is_some(),
                opened: AtomicU32::new(0),
                given: Mutex::default(),
                project: std::env::var_os(PROJECT_VARIABLE).map(PathBuf::from),
                earlier: std::env::var_os(EARLIER_VARIABLE).map(PathBuf::from),
                kept: Arc::clone(&earlier),
                account: Arc::clone(&account),
            };
            let me = Me {
                name: "project-desk".into(),
                title: "Project Desk".into(),
                version: env!("CARGO_PKG_VERSION").into(),
            };
            let list = move |name: &str| plays.find(name);
            // The choice lives as long as the window, as the real one could keep it longer.
            let chosen = Arc::new(Mutex::new(HashMap::<String, Choice>::new()));
            let kept = Arc::clone(&chosen);
            let mut setup = Setup::new(me, list).choosing(
                move |_, _, place| {
                    let chosen = kept.lock().unwrap().get(place).cloned();
                    chosen.unwrap_or_else(|| earlier.lock().unwrap().clone())
                },
                move |_, _, place, choice| {
                    chosen.lock().unwrap().insert(place.into(), choice.clone());
                },
            );
            let folder = root.join("kept");
            setup = setup.keeping(move |_, _, _| {
                let (account, account_name) = account.lock().unwrap().clone();
                Some(Keep { folder: folder.clone(), account, account_name })
            });
            if std::env::var_os(HOST_VARIABLE).is_some() {
                let hold = root.join("hold");
                setup = setup.asking(move |_, _, _, _| !hold.exists());
            }
            setup = setup.trusting(root.join("answers"));
            if let Some(file) = std::env::var_os(LINKS_VARIABLE) {
                setup = setup.opening(move |address| {
                    let file = OpenOptions::new().create(true).append(true).open(&file);
                    file.and_then(|mut f| writeln!(f, "{address}")).map_err(|e| e.to_string())
                });
            }
            app.handle().plugin(setup.build())?;

            let fresh = std::env::var_os(FRESH_VARIABLE).is_some_and(|v| !v.is_empty());
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .initialization_script(format!("window.trialIsFresh = {fresh}"))
                .title("Проба на разговор с Codex")
                .inner_size(1000.0, 760.0)
                .min_inner_size(480.0, 420.0)
                .data_directory(root.join("webview"))
                // Otherwise WebView2 keeps on the disk what is typed in a field, also a word that
                // is only looked for.
                .general_autofill_enabled(false)
                .browser_accelerator_keys(false)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("the trial window could not start");
}
