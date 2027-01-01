//! The keys that the user has changed, in one small file of the data folder. What a key is and
//! which commands there are is the matter of the page (`panels/keys`): here a name has a key, or
//! none. A file that does not open is never written over; the user puts it aside himself.

use crate::{Answered, Desk};
use desk_words::say;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use tauri::State;

const FILE: &str = "keys.json";
/// The next file until it is whole.
const NEXT: &str = "keys.json.new";

/// Only what differs from the first keys.
type Changes = BTreeMap<String, Option<String>>;

/// Held while the file is written or moved: the page may ask again before the disk has answered.
static ALONE: Mutex<()> = Mutex::new(());

/// Runs before anything of the page: the first hint that is drawn has the right key.
pub fn told(root: &Path) -> String {
    #[derive(Serialize)]
    struct Told {
        changes: Changes,
        broken: Option<String>,
    }
    let (changes, broken) = match read(root) {
        Ok(changes) => (changes, None),
        Err(why) => (Changes::new(), Some(why)),
    };
    format!(
        "window.deskKeys = {};",
        serde_json::json!(Told { changes, broken })
    )
}

/// What was kept, or why it does not open, a sentence for the user.
fn read(root: &Path) -> Result<Changes, String> {
    match fs::read(root.join(FILE)) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Changes::new()),
        Err(e) => Err(say!(
            "Windows не дава файла „{FILE}“: {e}.",
            "Windows does not give the file “{FILE}”: {e}."
        )),
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| {
            say!(
                "Файлът „{FILE}“ е повреден.",
                "The file “{FILE}” is damaged."
            )
        }),
    }
}

/// In one step: after a sudden end the file is the old one or the new one.
fn write(root: &Path, changes: &Changes) -> Answered<()> {
    let _alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
    // What does not open stays as it is.
    read(root)?;
    let next = root.join(NEXT);
    let put = || {
        let mut out = File::create(&next)?;
        out.write_all(&serde_json::to_vec_pretty(changes)?)?;
        out.sync_all()?;
        drop(out);
        fs::rename(&next, root.join(FILE))
    };
    put().map_err(|e: io::Error| {
        // Ours, and only half of a file.
        let _ = fs::remove_file(&next);
        say!(
            "Windows не записа файла „{FILE}“: {e}.",
            "Windows did not save the file “{FILE}”: {e}."
        )
    })
}

/// A name that nothing has yet, for a file of ours that does not open.
pub(crate) fn free_for_damaged(root: &Path, of: &str) -> PathBuf {
    (1..)
        .map(|n| root.join(format!("{of}.damaged-{n}.json")))
        .find(|to| fs::symlink_metadata(to).is_err_and(|e| e.kind() == io::ErrorKind::NotFound))
        .expect("there is always a next number")
}

/// Gives a file that does not open another name, beside the old one. Answers with what is in
/// force after it: a file that opens by now is not touched.
fn put_aside(root: &Path) -> Answered<Changes> {
    let _alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Ok(changes) = read(root) {
        return Ok(changes);
    }
    fs::rename(root.join(FILE), free_for_damaged(root, "keys"))
        .map_err(|e| say!("Windows отказа: {e}.", "Windows refused: {e}."))?;
    Ok(Changes::new())
}

#[tauri::command(async)]
pub fn keep_keys(desk: State<'_, Arc<Desk>>, changes: Changes) -> Answered<()> {
    write(&desk.launcher.store.root, &changes)
}

#[tauri::command(async)]
pub fn put_keys_aside(desk: State<'_, Arc<Desk>>) -> Answered<Changes> {
    put_aside(&desk.launcher.store.root)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn changes() -> Changes {
        let new = ("sessions.new".into(), Some("Ctrl+Shift+KeyG".into()));
        [new, ("window.quick".into(), None)].into()
    }

    fn names(root: &Path) -> Vec<String> {
        let all = fs::read_dir(root).unwrap().flatten();
        let mut names: Vec<_> = all.map(|e| e.file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }

    #[test]
    fn before_the_first_change_there_is_nothing_and_no_file_is_made() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(read(root.path()), Ok(Changes::new()));
        assert_eq!(
            told(root.path()),
            r#"window.deskKeys = {"broken":null,"changes":{}};"#
        );
        assert!(names(root.path()).is_empty());
    }

    #[test]
    fn what_was_kept_is_there_at_the_next_start() {
        let root = tempfile::tempdir().unwrap();
        write(root.path(), &changes()).unwrap();
        assert_eq!(read(root.path()), Ok(changes()));
        assert!(told(root.path()).contains(r#""window.quick":null"#));
        write(root.path(), &Changes::new()).unwrap();
        assert_eq!(read(root.path()), Ok(Changes::new()));
        assert_eq!(names(root.path()), [FILE], "and nothing half is beside it");
    }

    #[test]
    fn a_damaged_file_is_told_and_never_written_over() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join(FILE);
        for damaged in [
            "",
            "{\"sessions.new\":\"Ctrl+Sh",
            "[1, 2]",
            "{\"sessions.new\":7}",
            "\0\0\0",
        ] {
            fs::write(&file, damaged).unwrap();
            assert_eq!(
                read(root.path()),
                Err("Файлът „keys.json“ е повреден.".into())
            );
            assert!(told(root.path()).contains("е повреден"), "{damaged}");
            assert!(write(root.path(), &changes()).is_err());
            assert_eq!(fs::read_to_string(&file).unwrap(), damaged);
        }
        assert_eq!(names(root.path()), [FILE]);
    }

    #[test]
    fn a_file_that_windows_does_not_give_is_told_with_its_words() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join(FILE)).unwrap();
        let why = read(root.path()).unwrap_err();
        assert!(
            why.starts_with("Windows не дава файла „keys.json“: "),
            "{why}"
        );
        assert!(why.ends_with('.'), "{why}");
        assert!(write(root.path(), &changes()).is_err());
        assert!(root.path().join(FILE).is_dir());
    }

    #[test]
    fn put_aside_it_stays_whole_under_a_name_that_is_free() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join(FILE);
        for (n, damaged) in ["първият", "вторият"].into_iter().enumerate() {
            fs::write(&file, damaged).unwrap();
            assert_eq!(put_aside(root.path()), Ok(Changes::new()));
            let aside = root.path().join(format!("keys.damaged-{}.json", n + 1));
            assert_eq!(fs::read_to_string(aside).unwrap(), damaged);
            assert!(!file.exists());
        }
        write(root.path(), &changes()).unwrap();
        assert_eq!(read(root.path()), Ok(changes()));
    }

    #[test]
    fn a_file_that_opens_is_not_put_aside() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(put_aside(root.path()), Ok(Changes::new()));
        write(root.path(), &changes()).unwrap();
        assert_eq!(put_aside(root.path()), Ok(changes()));
        assert_eq!(names(root.path()), [FILE]);
    }
}
