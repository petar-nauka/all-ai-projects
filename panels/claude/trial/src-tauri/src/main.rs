//! A window for trying the panel of Claude Code, apart from the program and its data. Claude Code
//! is played in it by a stand-in: see `plays.rs`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod plays;

use desk_claude_talk::{Keep, Setup};
use plays::Plays;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{DragDropEvent, Listener, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};

/// Another place for the data, for the tests.
const DATA_FOLDER_VARIABLE: &str = "DESK_CLAUDE_TRIAL_DIR";
/// For the tests: the window begins with no tabs of the last time.
const FRESH_VARIABLE: &str = "DESK_CLAUDE_TRIAL_FRESH";
/// For the tests: the page may say what is dragged over the window, since a script has no hand. In
/// the real window only Windows says this.
const DROPS_VARIABLE: &str = "DESK_CLAUDE_TRIAL_DROPS";

/// `is` is `over`, `gone` or `dropped`.
fn drag(said: &str) -> Option<DragDropEvent> {
    let said: serde_json::Value = serde_json::from_str(said).ok()?;
    let position = PhysicalPosition::new(said["x"].as_f64()?, said["y"].as_f64()?);
    let paths = said["paths"].as_array()?.iter().filter_map(|p| p.as_str().map(PathBuf::from));
    Some(match said["is"].as_str()? {
        "dropped" => DragDropEvent::Drop { paths: paths.collect(), position },
        "over" => DragDropEvent::Over { position },
        _ => DragDropEvent::Leave,
    })
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let given = std::env::var_os(DATA_FOLDER_VARIABLE).filter(|place| !place.is_empty());
            let root = match given {
                Some(place) => std::path::absolute(PathBuf::from(place))?,
                None => app.path().local_data_dir()?.join("Project Desk Claude Trial"),
            };
            let program = std::env::current_exe()?;
            let beside = program.parent().ok_or("the program has no folder")?;
            let plays = Plays { beside: beside.into(), root: root.clone() };
            let folder = root.join("kept");
            // Whether the account is the right one: the box of the page plays the real window here.
            let confirmed = Arc::new(AtomicBool::new(true));
            let asked = Arc::clone(&confirmed);
            app.listen_any("trial-account", move |said| {
                confirmed.store(said.payload() == "true", Ordering::SeqCst);
            });
            let setup = Setup::new(
                move |name| plays.find(name),
                root.join("trusted"),
                |_| Err("в пробния прозорец страници не се отварят.".into()),
            )
            .asking(move |_, _, _| asked.load(Ordering::SeqCst))
            .keeping(move |_, _, _| {
                Some(Keep {
                    folder: folder.clone(),
                    account: "trial".into(),
                    account_name: "Измислен акаунт".into(),
                })
            });
            app.handle().plugin(setup.build())?;
            if std::env::var_os(DROPS_VARIABLE).is_some_and(|v| !v.is_empty()) {
                let handle = app.handle().clone();
                app.listen_any("trial-drag", move |said| {
                    if let Some(event) = drag(said.payload()) {
                        desk_claude_talk::dragged(&handle, "main", &event);
                    }
                });
            }

            let fresh = std::env::var_os(FRESH_VARIABLE).is_some_and(|v| !v.is_empty());
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .initialization_script(format!("window.trialIsFresh = {fresh}"))
                .title("Проба на разговор с Claude Code")
                .inner_size(1000.0, 760.0)
                .min_inner_size(480.0, 420.0)
                .data_directory(root.join("webview"))
                .browser_accelerator_keys(false)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("the trial window could not start");
}
