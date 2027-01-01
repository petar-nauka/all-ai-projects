//! A window for trying the question for a secret, apart from the program and its data. The library
//! and `desk-secret` are the real ones; the two sessions are played by a stand-in, and the secrets
//! are made up. „Копирай“ puts into a stand-in for the clipboard.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[path = "../../../../../crates/desk-secret-use/tests/common/job.rs"]
mod job;
mod played;

use desk_secret_use_bridge::{
    Helpers, InMemory, PATIENCE, Servers, ServersInMemory, Setup, UseDesk, init,
};
use desk_secrets::Store;
use played::{Got, Played, Programs, What};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tauri::{Manager, State, WebviewUrl, WebviewWindowBuilder};

/// Another place for the data, for the tests.
const DATA_FOLDER_VARIABLE: &str = "DESK_SECRET_USE_TRIAL_DIR";
/// How many milliseconds a question waits, for the tests.
const PATIENCE_VARIABLE: &str = "DESK_SECRET_USE_TRIAL_PATIENCE";

/// What plays the clipboard.
#[derive(Default)]
struct Copied {
    text: Option<String>,
    busy: bool,
}

#[derive(Serialize)]
struct Seen {
    got: Vec<Got>,
    runs: [bool; 2],
    copied: Option<String>,
    busy: bool,
}

type Place<'a> = State<'a, Mutex<Copied>>;
type Answer = Result<(), String>;

#[tauri::command]
fn seen(played: State<'_, Played>, copied: Place<'_>) -> Seen {
    let copied = copied.lock().unwrap_or_else(PoisonError::into_inner);
    Seen { got: played.got(), runs: played.runs(), copied: copied.text.clone(), busy: copied.busy }
}

#[tauri::command(async)]
fn session_asks(played: State<'_, Played>, which: usize, what: What) -> Answer {
    played.ask(which.min(1), what).map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn session_gives_up(played: State<'_, Played>, which: usize) -> Answer {
    played.give_up(which.min(1)).map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn session_writes(played: State<'_, Played>, which: usize) -> Answer {
    played.change(which.min(1)).map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn session_runs(played: State<'_, Played>, which: usize, on: bool) -> Answer {
    played.turn(which.min(1), on).map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn session_starts_again(played: State<'_, Played>, which: usize) -> Answer {
    played.again(which.min(1)).map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn session_is_called(played: State<'_, Played>, which: usize, name: String) {
    played.rename(which.min(1), &name);
}

#[tauri::command]
fn copy(copied: Place<'_>, text: String) -> Answer {
    let mut copied = copied.lock().unwrap_or_else(PoisonError::into_inner);
    if copied.busy {
        return Err("друга програма държи копираното".into());
    }
    copied.text = Some(text);
    Ok(())
}

#[tauri::command]
fn hold(copied: Place<'_>, on: bool) {
    copied.lock().unwrap_or_else(PoisonError::into_inner).busy = on;
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let given = std::env::var_os(DATA_FOLDER_VARIABLE).filter(|place| !place.is_empty());
            let root = match given {
                Some(place) => std::path::absolute(PathBuf::from(place))?,
                None => app.path().local_data_dir()?.join("Project Desk Secret Use Trial"),
            };
            let patience = std::env::var(PATIENCE_VARIABLE).ok().and_then(|ms| ms.parse().ok());
            let programs = Programs::find()?;
            let data = root.join("data");
            let store = Store::at(&data);
            played::make(&root, &store, &programs)?;
            let helpers = Helpers::at(&data, Arc::new(InMemory::default()));
            let (own, place, known) = (root.clone(), root.clone(), played::projects(&root));
            let servers = Servers::at(
                Arc::new(ServersInMemory::default()),
                move || played::variables(&place),
                move || known.clone(),
            );
            let setup = Setup {
                store,
                folder: data,
                variables: Box::new(move || played::variables(&own)),
                patience: patience.map_or(PATIENCE, Duration::from_millis),
                // Chosen for no project here: `npm run trial:helpers` in `app` plays them.
                helpers: helpers.setup(None, None),
                servers: servers.setup(),
                client: PathBuf::new(),
            };
            let desk = Arc::new(UseDesk::start(setup, helpers)?.with_servers(servers));
            app.manage(Played::new(root.clone(), programs, desk.clone())?);
            app.manage(Mutex::<Copied>::default());
            app.handle().plugin(init(desk))?;
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Проба на въпроса за тайна")
                .inner_size(1000.0, 800.0)
                .min_inner_size(560.0, 480.0)
                .data_directory(root.join("webview"))
                // Otherwise WebView2 writes what is typed into a file of its own.
                .general_autofill_enabled(false)
                .browser_accelerator_keys(false)
                .build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            seen,
            session_asks,
            session_gives_up,
            session_writes,
            session_runs,
            session_starts_again,
            session_is_called,
            copy,
            hold
        ])
        .run(tauri::generate_context!())
        .expect("the trial window could not start");
}
