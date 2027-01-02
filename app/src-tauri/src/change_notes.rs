//! The notes on lines in „Промени“, in one small file of the data folder. What a note is, is the matter of the
//! page (`panels/changes`): here is a list, whole or not at all. A file that does not open is never written
//! over; the user puts it aside himself. Nothing of it goes into a project.

use crate::{Answered, Desk, keys::free_for_damaged};
use desk_words::say;
use serde::Serialize;
use serde_json::Value;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use tauri::State;

const FILE: &str = "change-notes.json";
/// The next file until it is whole.
const NEXT: &str = "change-notes.json.new";
const LARGEST: usize = 32 * 1024 * 1024;

type List = Vec<Value>;

/// Held while the file is written or moved.
static ALONE: Mutex<()> = Mutex::new(());

/// Whether the page can read all of it: one that it does not know would be lost at the next writing.
fn fits(list: &List) -> bool {
    list.iter().all(|one| {
        one["number"].is_i64()
            && one["project"].is_i64()
            && one["from"].is_i64()
            && one["path"].is_string()
            && one["text"].is_string()
            && matches!(one["side"].as_str(), Some("old" | "new"))
            && one["lines"]
                .as_array()
                .is_some_and(|all| !all.is_empty() && all.iter().all(Value::is_string))
    })
}

fn read(root: &Path) -> Answered<List> {
    match fs::read(root.join(FILE)) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(List::new()),
        Err(e) => Err(say!(
            "Windows не дава файла „{FILE}“: {e}.",
            "Windows does not give the file “{FILE}”: {e}."
        )),
        Ok(bytes) => serde_json::from_slice(&bytes)
            .ok()
            .filter(fits)
            .ok_or_else(|| {
                say!(
                    "Файлът „{FILE}“ е повреден.",
                    "The file “{FILE}” is damaged."
                )
            }),
    }
}

/// In one step: after a sudden end the file is the old one or the new one.
fn write(root: &Path, list: &List) -> Answered<()> {
    let _alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
    // What does not open stays as it is.
    read(root)?;
    let not = |e: io::Error| {
        say!(
            "Windows не записа файла „{FILE}“: {e}.",
            "Windows did not save the file “{FILE}”: {e}."
        )
    };
    let bytes = serde_json::to_vec_pretty(list).map_err(|e| not(e.into()))?;
    if bytes.len() > LARGEST {
        return Err(say!(
            "Бележките са станали твърде много. Махни изпратените.",
            "There are too many notes. Remove the sent ones."
        ));
    }
    let next = root.join(NEXT);
    let put = || {
        let mut out = File::create(&next)?;
        out.write_all(&bytes)?;
        out.sync_all()?;
        drop(out);
        fs::rename(&next, root.join(FILE))
    };
    put().map_err(|e| {
        // Ours, and only half of a file.
        let _ = fs::remove_file(&next);
        not(e)
    })
}

/// Gives a file that does not open another name, beside the old one. One that opens by now is not touched.
fn put_aside(root: &Path) -> Answered<List> {
    let _alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Ok(list) = read(root) {
        return Ok(list);
    }
    fs::rename(root.join(FILE), free_for_damaged(root, "change-notes"))
        .map_err(|e| say!("Windows отказа: {e}.", "Windows refused: {e}."))?;
    Ok(List::new())
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Kept {
    list: List,
    /// Why it does not open, a sentence for the user.
    broken: Option<String>,
}

fn kept(root: &Path) -> Kept {
    match read(root) {
        Ok(list) => Kept { list, broken: None },
        Err(why) => Kept {
            list: List::new(),
            broken: Some(why),
        },
    }
}

#[tauri::command(async)]
pub fn change_notes(desk: State<'_, Arc<Desk>>) -> Kept {
    kept(&desk.launcher.store.root)
}

#[tauri::command(async)]
pub fn keep_change_notes(desk: State<'_, Arc<Desk>>, list: List) -> Answered<()> {
    write(&desk.launcher.store.root, &list)
}

#[tauri::command(async)]
pub fn put_change_notes_aside(desk: State<'_, Arc<Desk>>) -> Answered<Kept> {
    put_aside(&desk.launcher.store.root).map(|list| Kept { list, broken: None })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn note(number: i64) -> Value {
        json!({
            "number": number, "project": 7, "path": "src/количка.ts", "side": "new", "from": 11,
            "lines": ["const title = \"Cart\"", ""], "removed": false, "text": "на български", "sent": null,
        })
    }

    fn names(root: &Path) -> Vec<String> {
        let all = fs::read_dir(root).unwrap().flatten();
        let mut names: Vec<_> = all.map(|e| e.file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }

    #[test]
    fn before_the_first_note_no_file_is_made() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(
            kept(root.path()),
            Kept {
                list: vec![],
                broken: None
            }
        );
        assert!(names(root.path()).is_empty());
    }

    #[test]
    fn a_note_is_there_at_the_next_start_until_it_is_removed() {
        let root = tempfile::tempdir().unwrap();
        let two = vec![note(1), note(2)];
        write(root.path(), &two).unwrap();
        assert_eq!(read(root.path()), Ok(two));
        write(root.path(), &vec![note(2)]).unwrap();
        assert_eq!(read(root.path()), Ok(vec![note(2)]));
        assert_eq!(names(root.path()), [FILE], "and nothing half is beside it");
    }

    #[test]
    fn a_damaged_file_is_told_never_written_over_and_put_aside_whole() {
        let mut other = note(1);
        other["side"] = json!("left");
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join(FILE);
        let damaged = [
            "",
            "[{",
            "{}",
            "[1]",
            r#"[{"number":1}]"#,
            &json!([other]).to_string(),
        ];
        for (n, damaged) in damaged.into_iter().enumerate() {
            fs::write(&file, damaged).unwrap();
            assert!(
                kept(root.path()).broken.unwrap().contains("е повреден"),
                "{damaged}"
            );
            assert!(write(root.path(), &vec![note(3)]).is_err());
            assert_eq!(fs::read_to_string(&file).unwrap(), damaged);
            assert_eq!(put_aside(root.path()), Ok(vec![]));
            let aside = root
                .path()
                .join(format!("change-notes.damaged-{}.json", n + 1));
            assert_eq!(fs::read_to_string(aside).unwrap(), damaged);
        }
        write(root.path(), &vec![note(3)]).unwrap();
        assert_eq!(
            put_aside(root.path()),
            Ok(vec![note(3)]),
            "one that opens is not touched"
        );
        assert!(file.exists());
    }

    #[test]
    fn when_the_disk_refuses_the_old_notes_stay() {
        let root = tempfile::tempdir().unwrap();
        write(root.path(), &vec![note(1)]).unwrap();
        fs::create_dir(root.path().join(NEXT)).unwrap();
        assert!(write(root.path(), &vec![]).is_err());
        assert_eq!(read(root.path()), Ok(vec![note(1)]));
    }
}
