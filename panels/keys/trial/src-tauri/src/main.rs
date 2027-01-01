//! A window for trying the page of the keys, apart from the program and its data. What is changed
//! in it is kept in the storage of its own page: no file of the program is read or written.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

/// Another place for what WebView2 keeps, for the tests.
const DATA_FOLDER_VARIABLE: &str = "DESK_KEYS_TRIAL_DIR";
/// Set by the script: the window opens beside the screens and asks for no keyboard, so that it
/// takes neither from whoever works on the computer meanwhile.
const ASIDE_VARIABLE: &str = "DESK_KEYS_TRIAL_ASIDE";

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let given = std::env::var_os(DATA_FOLDER_VARIABLE).filter(|place| !place.is_empty());
            let root = match given {
                Some(place) => std::path::absolute(PathBuf::from(place))?,
                None => app.path().local_data_dir()?.join("Project Desk Keys Trial"),
            };
            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Проба на клавишите")
                .inner_size(1000.0, 800.0)
                .min_inner_size(720.0, 520.0)
                .data_directory(root.join("webview"))
                // Otherwise WebView2 writes what is typed into a file of its own.
                .general_autofill_enabled(false)
                .browser_accelerator_keys(false);
            let aside = std::env::var_os(ASIDE_VARIABLE).is_some_and(|set| !set.is_empty());
            let window = if aside {
                // Not focusable: otherwise Windows gives it the keyboard when the window in front closes.
                window
                    .position(-20_000.0, -20_000.0)
                    .focused(false)
                    .focusable(false)
                    .skip_taskbar(true)
            } else {
                window
            };
            window.build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("the trial window could not start");
}
