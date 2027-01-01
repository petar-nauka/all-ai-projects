//! A window for trying the list of projects, apart from the program and its data. Every project
//! in it is made up and lives in the page alone: nothing is read from the disk.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

/// Another place for what WebView2 keeps, for the tests.
const DATA_FOLDER_VARIABLE: &str = "DESK_PROJECTS_TRIAL_DIR";

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let given = std::env::var_os(DATA_FOLDER_VARIABLE).filter(|place| !place.is_empty());
            let root = match given {
                Some(place) => std::path::absolute(PathBuf::from(place))?,
                None => app.path().local_data_dir()?.join("Project Desk Projects Trial"),
            };
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Проба на списъка с проекти")
                .inner_size(1000.0, 760.0)
                .min_inner_size(720.0, 520.0)
                .data_directory(root.join("webview"))
                // Otherwise WebView2 writes what is typed into a file of its own.
                .general_autofill_enabled(false)
                .browser_accelerator_keys(false)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("the trial window could not start");
}
