//! What is set in Windows for a network with a proxy or with certificates of its own, and whether it
//! goes along to what is started from here. The names are in `desk_core::environment`; the values are
//! never shown, because one can hold a password.

use desk_core::environment::{is_of_the_network, network};
use desk_core::projects::DATABASE_FILE;
use serde::Serialize;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::State;

use crate::Desk;

const FILE: &str = "network.txt";
/// The next file until it is whole.
const NEXT: &str = "network.txt.new";

/// One for the program: everything that is started asks it. Until the choice is known they stay.
static GOES: AtomicBool = AtomicBool::new(false);

/// What a start may take from this program.
pub fn parent() -> Vec<(OsString, OsString)> {
    of(std::env::vars_os(), GOES.load(Ordering::Acquire))
}

fn of(
    all: impl IntoIterator<Item = (OsString, OsString)>,
    goes: bool,
) -> Vec<(OsString, OsString)> {
    let stays = |name: &OsString| !goes && name.to_str().is_some_and(is_of_the_network);
    all.into_iter().filter(|(name, _)| !stays(name)).collect()
}

/// Asked before the database is made: whoever has data has worked without them, and nothing
/// changes there by itself.
pub fn before_the_data(root: &Path) {
    GOES.store(first(root), Ordering::Release);
}

fn first(root: &Path) -> bool {
    match fs::read_to_string(root.join(FILE))
        .as_deref()
        .map(str::trim)
    {
        Ok(kept) => kept == "yes",
        Err(_) if root.join(DATABASE_FILE).exists() => false,
        // At the next start there is data: without the file it would be taken for older data.
        Err(_) => keep(root, true).is_ok(),
    }
}

/// In one step: after a sudden end the file is the old one or the new one.
fn keep(root: &Path, goes: bool) -> io::Result<()> {
    let next = root.join(NEXT);
    let put = || {
        let mut out = File::create(&next)?;
        out.write_all(if goes { b"yes" } else { b"no" })?;
        out.sync_all()?;
        drop(out);
        fs::rename(&next, root.join(FILE))
    };
    put().inspect_err(|_| {
        // Ours, and only half of a file.
        let _ = fs::remove_file(&next);
    })
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Stands {
    goes: bool,
    /// Those that are set, as they were when this program was started.
    names: Vec<String>,
}

fn stands() -> Stands {
    let mut names: Vec<String> = network(std::env::vars_os())
        .filter_map(|(name, _)| name.into_string().ok())
        .collect();
    names.sort();
    Stands {
        goes: GOES.load(Ordering::Acquire),
        names,
    }
}

#[tauri::command(async)]
pub fn network_stands() -> Stands {
    stands()
}

/// From the next start on. What runs keeps what it was given.
#[tauri::command(async)]
pub fn network_choose(desk: State<'_, Arc<Desk>>, goes: bool) -> Result<Stands, String> {
    keep(&desk.launcher.store.root, goes).map_err(|e| e.to_string())?;
    GOES.store(goes, Ordering::Release);
    Ok(stands())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(goes: bool) -> Vec<String> {
        let all = ["Path", "HTTPS_PROXY", "NO_PROXY", "ANTHROPIC_API_KEY"];
        of(all.map(|n| (n.into(), "made-up".into())), goes)
            .into_iter()
            .map(|(n, _)| n.into_string().unwrap())
            .collect()
    }

    #[test]
    fn without_the_choice_only_those_of_the_network_are_taken_out() {
        assert_eq!(names(false), ["Path", "ANTHROPIC_API_KEY"]);
        assert_eq!(names(true).len(), 4);
    }

    #[test]
    fn on_for_new_data_and_off_where_there_was_data() {
        let place = tempfile::tempdir().unwrap();
        let root = place.path();
        assert!(first(root));
        // The next start finds the data that this one has made.
        fs::write(root.join(DATABASE_FILE), "").unwrap();
        assert!(first(root));
        keep(root, false).unwrap();
        assert!(!first(root));
        assert!(!root.join(NEXT).exists());

        let older = tempfile::tempdir().unwrap();
        fs::write(older.path().join(DATABASE_FILE), "").unwrap();
        assert!(!first(older.path()));
        assert!(!older.path().join(FILE).exists(), "nobody has chosen");
        fs::write(older.path().join(FILE), "something else").unwrap();
        assert!(!first(older.path()));
    }

    #[test]
    fn a_choice_that_cannot_be_kept_is_no_choice() {
        let place = tempfile::tempdir().unwrap();
        fs::create_dir(place.path().join(FILE)).unwrap();
        assert!(keep(place.path(), true).is_err());
        assert!(!place.path().join(NEXT).exists());
    }
}
