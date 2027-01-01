//! The page „Тайни“: its file stands in the data folder, its projects are those of the window.
//! What it may do is in `panels/secrets/bridge`; no value passes through here.

use crate::{Desk, leaving};
use desk_secrets_bridge::{ClipboardHere, Known, SecretsDesk};
use std::path::Path;
use std::sync::Arc;
use tauri::{AppHandle, Manager};

/// In the data of a trial: whether something is copied, and never what. The window that a person
/// sees has the clipboard of Windows and no such file.
const COPIED: &str = "copied.txt";

/// One for the whole program. Made on the thread of the window: its desktop says which clipboard
/// it may have.
pub fn desk(root: &Path, desk: Arc<Desk>) -> SecretsDesk {
    let uses = desk.secret_uses.desk();
    let (paid, runs) = (Arc::clone(&desk), Arc::clone(&desk));
    let store = desk.secret_uses.store(root);
    SecretsDesk::new(store, ClipboardHere::new(root.join(COPIED)), move || {
        projects(&desk)
    })
    .telling(move || {
        if let Some(uses) = &uses {
            uses.store_changed();
        }
    })
    // When the database does not open, no session starts either.
    .paying(move |key| {
        let all = paid.database().and_then(|p| p.work_with_key(key));
        all.unwrap_or_default()
    })
    .hearing(leaving::hears)
    .staying(move || {
        let mut all = runs.other_models.staying(&runs.quiet.running());
        if let Some(uses) = runs.secret_uses.desk() {
            all.extend(uses.staying());
        }
        all
    })
}

/// „Тайни“ is locked when Windows is, and when the computer goes to sleep.
/// The page looks again when its window is in front. Only after the plugin of the page is there.
pub fn lock_with_windows(app: AppHandle) {
    leaving::hear(move || app.state::<SecretsDesk>().lock_now());
}

/// As they are now, at each look. When the database does not open there are none, and the page is
/// not offered.
fn projects(desk: &Desk) -> Vec<Known> {
    let Ok(now) = desk.database().and_then(|p| p.arrangement()) else {
        return Vec::new();
    };
    let all = now.projects.into_iter();
    all.map(|p| Known {
        number: p.id,
        name: p.name,
        folder: p.folder,
    })
    .collect()
}
