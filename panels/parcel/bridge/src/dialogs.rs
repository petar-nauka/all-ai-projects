//! The dialogs of Windows, over the window of the program.

use crate::Dialogs;
use desk_words::{name, text};
use std::io;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, Runtime};

pub struct WindowsDialogs<R: Runtime> {
    app: AppHandle<R>,
    /// The name of the window that waits for the answer.
    window: &'static str,
}

impl<R: Runtime> WindowsDialogs<R> {
    pub fn over(app: AppHandle<R>, window: &'static str) -> Self {
        Self { app, window }
    }

    fn dialog(&self, title: &str) -> rfd::FileDialog {
        let dialog = rfd::FileDialog::new().set_title(title);
        match self.app.get_webview_window(self.window) {
            Some(window) => dialog.set_parent(&window),
            None => dialog,
        }
    }
}

fn files() -> &'static str {
    desk_words::text(concat!("Проект на ", name!()), concat!("Project from “", name!(), "”"))
}

impl<R: Runtime> Dialogs for WindowsDialogs<R> {
    fn place(&self, name: &str) -> Option<PathBuf> {
        let dialog = self.dialog(text("Къде да се запази проектът", "Where to save the project"));
        dialog.add_filter(files(), &["zip"]).set_file_name(name).save_file()
    }

    fn file(&self) -> Option<PathBuf> {
        self.dialog(text("Избери запазен проект", "Choose a saved project"))
            .add_filter(files(), &["zip"])
            .pick_file()
    }

    fn folder(&self) -> Option<PathBuf> {
        self.dialog(text(
            "Избери празна папка за проекта",
            "Choose an empty folder for the project",
        ))
        .pick_folder()
    }

    fn show(&self, path: &Path) -> io::Result<()> {
        desk_files::show_in_explorer(path)
    }
}
