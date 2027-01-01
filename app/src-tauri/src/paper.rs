//! Plays the notices of Windows for the trials: nothing is shown, and what Windows would have
//! been given is written into `notices.txt` in the data of the trial. A file `press-<number of
//! the session>` beside it is a press on the notice of that session.

use desk_overview_bridge::{Notices, Pressed};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

const OFTEN: Duration = Duration::from_millis(100);

type Shown = Arc<Mutex<BTreeMap<i64, Pressed>>>;

pub struct Paper {
    folder: PathBuf,
    shown: Shown,
}

impl Paper {
    pub fn new(folder: &Path) -> Self {
        Self {
            folder: folder.into(),
            shown: Shown::default(),
        }
    }

    fn write(&self, line: &str) -> Result<(), String> {
        let file = self.folder.join("notices.txt");
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .open(file)
            .map_err(|e| e.to_string())?;
        writeln!(file, "{line}").map_err(|e| e.to_string())
    }
}

/// Looks for a press only while something could be pressed.
fn wait_for_presses(folder: &Path, shown: &Shown) {
    loop {
        std::thread::sleep(OFTEN);
        let mut all = shown.lock().unwrap_or_else(PoisonError::into_inner);
        let is_pressed = |session: &i64| {
            let file = folder.join(format!("press-{session}"));
            fs::remove_file(file).is_ok()
        };
        let pressed = all.keys().copied().find(is_pressed);
        let pressed = pressed.and_then(|session| Some((session, all.remove(&session)?)));
        if all.is_empty() && pressed.is_none() {
            // Emptied under the lock, so the next one that is shown begins to wait again.
            return;
        }
        drop(all);
        if let Some((session, pressed)) = pressed {
            pressed(session);
        }
    }
}

impl Notices for Paper {
    fn show(&mut self, session: i64, text: &str, pressed: Pressed) -> Result<(), String> {
        let mut all = self.shown.lock().unwrap_or_else(PoisonError::into_inner);
        let nobody_waits = all.is_empty();
        all.insert(session, pressed);
        drop(all);
        if nobody_waits {
            let (folder, shown) = (self.folder.clone(), Arc::clone(&self.shown));
            std::thread::spawn(move || wait_for_presses(&folder, &shown));
        }
        // One line for each thing that Windows would have been told.
        self.write(&format!("show {session} {}", text.replace('\n', " / ")))
    }

    fn take_back(&mut self, session: i64) {
        let mut all = self.shown.lock().unwrap_or_else(PoisonError::into_inner);
        all.remove(&session);
        drop(all);
        let _ = self.write(&format!("back {session}"));
    }

    fn clear(&mut self) {
        let mut all = self.shown.lock().unwrap_or_else(PoisonError::into_inner);
        all.clear();
        drop(all);
        let _ = self.write("clear");
    }
}
