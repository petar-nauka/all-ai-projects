//! A window for trying the terminal panel, apart from the program and its data.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod programs;

use std::path::PathBuf;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

/// Another place for the data, for the tests.
const DATA_FOLDER_VARIABLE: &str = "DESK_TERMINAL_TRIAL_DIR";

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let root = match std::env::var_os(DATA_FOLDER_VARIABLE) {
                Some(place) if !place.is_empty() => std::path::absolute(PathBuf::from(place))?,
                _ => app.path().local_data_dir()?.join("Project Desk Terminal Trial"),
            };
            let work = root.join("work");
            std::fs::create_dir_all(&work)?;
            let program = std::env::current_exe()?;
            let beside = program.parent().ok_or("the program has no folder")?.to_path_buf();
            let list = move |name: &str| programs::find(name, &beside, &work);
            // One folder for the text of all terminals. The real window can give each project its own.
            let kept = root.join("kept");
            let pictures = root.join("pictures");
            app.handle().plugin(desk_terminal::init_with_pictures(
                list,
                move |_| Some(kept.clone()),
                move |_| Some(pictures.clone()),
            ))?;

            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Проба на терминала")
                .inner_size(1100.0, 700.0)
                .min_inner_size(480.0, 320.0)
                .data_directory(root.join("webview"))
                // Pasting with the right button reads the clipboard; without this the window
                // of WebView2 asks each time.
                .enable_clipboard_access()
                // F5 would load the page again and end what runs in the terminals.
                .browser_accelerator_keys(false)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("the trial window could not start");
}
