//! Writing the files, and taking them back.

use crate::look::{self, RUNS, There, base, stands, there};
use crate::made::{About, Level, Made, files};
use crate::{Fault, Why, git};
use desk_files::{Bin, FileError, LineEndings, NotGone, Root};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

/// What one press made. By it the way back knows what is whose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pressed {
    pub level: Level,
    pub files: Vec<Put>,
    /// Those that were not there, the outer before the inner.
    pub folders: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Put {
    pub path: String,
    /// SHA-256 of what was written.
    pub sum: String,
}

/// What became of the files of a press.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Back {
    /// In the bin.
    pub gone: usize,
    pub stayed: Vec<Stayed>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Stayed {
    pub path: String,
    pub why: Why,
}

fn sum(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The files that would be made now, and the folders for them.
fn wanted(root: &Root, level: Level, about: &About, runs: bool) -> Result<Vec<Made>, Fault> {
    let base = base(root)?;
    if !stands(&base)?.takes(level) {
        return Err(Fault::changed());
    }
    let mut wanted = vec![];
    for made in files(level, about) {
        let fault = |why| Fault::File { path: made.path.into(), why, left: vec![] };
        match there(&base, made.path).map_err(|e| fault(FileError::from(e).into()))? {
            There::Blocked { why } => return Err(fault(why)),
            There::New if runs || made.path != RUNS => wanted.push(made),
            There::New | There::Kept => {}
        }
    }
    Ok(wanted)
}

/// What `write` would make: to be kept before it, so that a sudden end leaves a way back.
pub fn plan(root: &Root, level: Level, about: &About, runs: bool) -> Result<Pressed, Fault> {
    let wanted = wanted(root, level, about, runs)?;
    let base = base(root)?;
    let mut folders = vec![];
    for made in &wanted {
        for folder in above(made.path) {
            if !folders.contains(&folder) && !base.join(&folder).is_dir() {
                folders.push(folder);
            }
        }
    }
    let files = wanted.iter().map(put).collect();
    Ok(Pressed { level, files, folders })
}

fn put(made: &Made) -> Put {
    Put { path: made.path.into(), sum: sum(made.text.as_bytes()) }
}

/// `a/b/c.md` gives `a`, `a/b`.
fn above(path: &str) -> impl Iterator<Item = String> {
    path.match_indices('/').map(|(at, _)| path[..at].to_string())
}

/// Makes the files of a level that are not there. When one does not succeed, those of this press are
/// taken back. `runs`: also the one by which Claude Code runs a command.
pub fn write(root: &Root, level: Level, about: &About, runs: bool) -> Result<Pressed, Fault> {
    let wanted = wanted(root, level, about, runs)?;
    write_with(root, level, &wanted, |made| {
        root.create_text(Path::new(made.path), &made.text, false, LineEndings::Lf).map(drop)
    })
}

fn write_with(
    root: &Root,
    level: Level,
    wanted: &[Made],
    mut create: impl FnMut(&Made) -> Result<(), FileError>,
) -> Result<Pressed, Fault> {
    let base = base(root)?;
    let mut pressed = Pressed { level, files: vec![], folders: vec![] };
    for made in wanted {
        let mut one = || -> Result<(), Fault> {
            let fault = |why| Fault::File { path: made.path.into(), why, left: vec![] };
            for folder in above(made.path) {
                match root.create_folder(Path::new(&folder)) {
                    Ok(()) => pressed.folders.push(folder),
                    // What it is, a folder or a link, is looked at below.
                    Err(FileError::AlreadyExists) => {}
                    Err(e) => return Err(fault(e.into())),
                }
            }
            if let There::Blocked { why } =
                there(&base, made.path).map_err(|e| fault(FileError::from(e).into()))?
            {
                return Err(fault(why));
            }
            match create(made) {
                Ok(()) => pressed.files.push(put(made)),
                // It came after the list. One with instructions would make the rest unread, and a
                // program there would be run by whoever follows them.
                Err(FileError::AlreadyExists)
                    if look::is_instruction(made.path) || made.path.starts_with("checks/") =>
                {
                    return Err(Fault::changed());
                }
                Err(FileError::AlreadyExists) => {}
                Err(e) => return Err(fault(e.into())),
            }
            Ok(())
        };
        if let Err(mut fault) = one() {
            let stayed = take_back(&base, &pressed);
            if let Fault::File { left, .. } | Fault::Changed { left } = &mut fault {
                *left = stayed;
            }
            return Err(fault);
        }
    }
    Ok(pressed)
}

/// Files that were made a moment ago and nobody has seen: they do not go to the bin. Answers with
/// those that stayed.
fn take_back(base: &Path, pressed: &Pressed) -> Vec<String> {
    let mut stayed = vec![];
    for Put { path, sum: written } in pressed.files.iter().rev() {
        let file = base.join(path);
        let same = fs::read(&file).is_ok_and(|bytes| sum(&bytes) == *written);
        if !same || fs::remove_file(&file).is_err() {
            stayed.push(path.clone());
        }
    }
    without_folders(base, &pressed.folders);
    stayed
}

/// Only those that are empty: Windows itself refuses the others.
fn without_folders(base: &Path, folders: &[String]) {
    for folder in folders.iter().rev() {
        let at = base.join(folder);
        // To remove a link would be to remove what somebody else has put there.
        if at.symlink_metadata().is_ok_and(|about| about.is_dir() && !about.is_symlink()) {
            let _ = fs::remove_dir(at);
        }
    }
}

/// Whether it is there and still as it was written. The error: it stays, and why.
fn is_ours(base: &Path, put: &Put) -> Result<bool, Why> {
    match there(base, &put.path).map_err(FileError::from)? {
        There::New => return Ok(false),
        There::Blocked { why } => return Err(why),
        There::Kept => {}
    }
    let file = base.join(&put.path);
    if !file.symlink_metadata().map_err(FileError::from)?.is_file() {
        return Err(Why::Changed);
    }
    let bytes = fs::read(file).map_err(FileError::from)?;
    if sum(&bytes) == put.sum { Ok(true) } else { Err(Why::Changed) }
}

/// The same for the way back: a `.gitignore` stays while it keeps something out of Git.
fn can_go(base: &Path, put: &Put) -> Result<bool, Why> {
    let ours = is_ours(base, put)?;
    if ours && put.path == ".gitignore" && git::guards(base) { Err(Why::Guards) } else { Ok(ours) }
}

/// What the way back would do now.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Still {
    pub goes: Vec<String>,
    pub stays: Vec<Stayed>,
}

pub fn still(root: &Root, pressed: &Pressed) -> Result<Still, Fault> {
    let base = base(root)?;
    let mut still = Still::default();
    for put in &pressed.files {
        match can_go(&base, put) {
            Ok(true) => still.goes.push(put.path.clone()),
            Ok(false) => {}
            Err(why) => still.stays.push(Stayed { path: put.path.clone(), why }),
        }
    }
    Ok(still)
}

/// Of a press that did not succeed: what of it is there all the same, so that it is not forgotten.
pub fn remains(root: &Root, pressed: Pressed) -> Result<Option<Pressed>, Fault> {
    let base = base(root)?;
    // One that cannot be read now may be ours.
    let stays = |put: &Put| !matches!(is_ours(&base, put), Ok(false) | Err(Why::Changed));
    let files: Vec<_> = pressed.files.into_iter().filter(stays).collect();
    Ok((!files.is_empty()).then_some(Pressed { files, ..pressed }))
}

/// Puts in the bin the files of a press that are still as they were written, and removes its
/// folders that are empty after that. One that is not there any more is not named.
pub fn back(root: &Root, pressed: &Pressed, bin: &dyn Bin) -> Result<Back, Fault> {
    let base = base(root)?;
    let mut back = Back::default();
    for put in pressed.files.iter().rev() {
        let path = Path::new(&put.path);
        let one = || -> Result<bool, Why> {
            if !can_go(&base, put)? {
                return Ok(false);
            }
            let goes = root.what_goes(path, &[]).map_err(why)?;
            root.to_bin(path, &goes, &[], bin).map_err(why)?;
            Ok(true)
        };
        match one() {
            Ok(went) => back.gone += usize::from(went),
            Err(why) => back.stayed.push(Stayed { path: put.path.clone(), why }),
        }
    }
    back.stayed.reverse();
    without_folders(&base, &pressed.folders);
    Ok(back)
}

fn why(e: NotGone) -> Why {
    match e {
        NotGone::Not(e) => e.into(),
        NotGone::Inside { why, .. } => (*why).into(),
        NotGone::Kept | NotGone::Changed(_) | NotGone::Partly(_) => Why::Changed,
        NotGone::NoBin => Why::NoBin,
        NotGone::TooLong => Why::TooLong,
        NotGone::Unsure => Why::Unsure,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    const ABOUT: About =
        About { project: "Магазин", owner: "Собственик", day: "2027-01-02" };

    /// Everything in a folder, with its text.
    fn all(folder: &Path) -> Vec<(String, String)> {
        let mut found = vec![];
        let mut folders = vec![folder.to_path_buf()];
        while let Some(at) = folders.pop() {
            for one in fs::read_dir(at).unwrap() {
                let path = one.unwrap().path();
                let name = path.strip_prefix(folder).unwrap().display().to_string();
                if path.is_dir() {
                    found.push((name, String::new()));
                    folders.push(path);
                } else {
                    found.push((name, fs::read_to_string(path).unwrap()));
                }
            }
        }
        found.sort();
        found
    }

    /// Simulated: the disk says that it is full at one file. It is asked at each of them.
    #[test]
    fn a_fault_at_any_file_leaves_what_was_there_and_nothing_else() {
        for at in 0..files(Level::Large, &ABOUT).len() {
            let dir = tempfile::tempdir().unwrap();
            fs::write(dir.path().join("README.md"), "мое").unwrap();
            fs::create_dir(dir.path().join("memory")).unwrap();
            let before = all(dir.path());
            let root = Root::open(dir.path()).unwrap();
            let wanted = wanted(&root, Level::Large, &ABOUT, true).unwrap();
            let mut count = 0;
            let got = write_with(&root, Level::Large, &wanted, |made| {
                count += 1;
                if count > at {
                    return Err(io::Error::from_raw_os_error(112).into());
                }
                root.create_text(Path::new(made.path), &made.text, false, LineEndings::Lf).map(drop)
            });
            let path = wanted[at].path.to_string();
            assert_eq!(got, Err(Fault::File { path, why: Why::Full, left: vec![] }));
            assert_eq!(all(dir.path()), before, "at {at}");
        }
    }

    /// Somebody changes one of the new files before the fault: it is his now.
    #[test]
    fn a_file_that_was_changed_meanwhile_is_not_taken_back_and_is_named() {
        let dir = tempfile::tempdir().unwrap();
        let root = Root::open(dir.path()).unwrap();
        let wanted = wanted(&root, Level::Small, &ABOUT, true).unwrap();
        let got = write_with(&root, Level::Small, &wanted, |made| {
            if made.path == "LOG.md" {
                fs::write(dir.path().join("NOW.md"), "чуждо").unwrap();
                return Err(FileError::AccessDenied);
            }
            root.create_text(Path::new(made.path), &made.text, false, LineEndings::Lf).map(drop)
        });
        let left = vec!["NOW.md".to_string()];
        assert_eq!(got, Err(Fault::File { path: "LOG.md".into(), why: Why::Denied, left }));
        assert_eq!(all(dir.path()), [("NOW.md".to_string(), "чуждо".to_string())]);
    }

    /// One appears after the look and before its turn.
    #[test]
    fn a_file_that_appears_in_the_last_moment_stays_as_it_is() {
        for (path, taken) in [
            ("harness.json", true),
            ("memory/decisions.md", true),
            ("CLAUDE.md", false),
            ("checks/check.py", false),
            ("checks/trend.py", false),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let root = Root::open(dir.path()).unwrap();
            let wanted = wanted(&root, Level::Small, &ABOUT, true).unwrap();
            let got = write_with(&root, Level::Small, &wanted, |made| {
                if made.path == path {
                    fs::write(dir.path().join(path), "чуждо").unwrap();
                }
                root.create_text(Path::new(made.path), &made.text, false, LineEndings::Lf).map(drop)
            });
            assert_eq!(fs::read_to_string(dir.path().join(path)).unwrap(), "чуждо");
            if taken {
                let pressed = got.unwrap();
                assert_eq!(pressed.files.len(), wanted.len() - 1);
                assert!(pressed.files.iter().all(|put| put.path != path));
            } else {
                assert_eq!(got, Err(Fault::changed()));
                // It, and the folder in which it lies.
                assert_eq!(all(dir.path()).len(), path.split('/').count());
            }
        }
    }

    /// Somebody writes into one of the new files, and then his own instructions come.
    #[test]
    fn what_stays_is_named_also_when_the_folder_has_changed() {
        let dir = tempfile::tempdir().unwrap();
        let root = Root::open(dir.path()).unwrap();
        let wanted = wanted(&root, Level::Small, &ABOUT, true).unwrap();
        let got = write_with(&root, Level::Small, &wanted, |made| {
            if made.path == "CLAUDE.md" {
                fs::write(dir.path().join("AGENTS.md"), "чуждо").unwrap();
                return Err(FileError::AlreadyExists);
            }
            root.create_text(Path::new(made.path), &made.text, false, LineEndings::Lf).map(drop)
        });
        assert_eq!(got, Err(Fault::Changed { left: vec!["AGENTS.md".into()] }));
    }

    /// `AGENTS.md` cannot be deleted while a program holds it.
    #[test]
    fn what_could_not_be_taken_back_is_still_known() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = tempfile::tempdir().unwrap();
        let root = Root::open(dir.path()).unwrap();
        let plan = plan(&root, Level::Small, &ABOUT, true).unwrap();
        let wanted = wanted(&root, Level::Small, &ABOUT, true).unwrap();
        let mut held = None;
        let got = write_with(&root, Level::Small, &wanted, |made| {
            if made.path == "NOW.md" {
                // It may be read by others, and not deleted.
                let file = dir.path().join("AGENTS.md");
                held = Some(fs::OpenOptions::new().read(true).share_mode(1).open(file).unwrap());
                return Err(FileError::DiskFull);
            }
            root.create_text(Path::new(made.path), &made.text, false, LineEndings::Lf).map(drop)
        });
        let left = vec!["AGENTS.md".to_string()];
        assert_eq!(got, Err(Fault::File { path: "NOW.md".into(), why: Why::Full, left }));
        let remains = remains(&root, plan.clone()).unwrap().unwrap();
        assert_eq!(remains.files, plan.files[..1]);
        drop(held);
        assert_eq!(still(&root, &remains).unwrap().goes, ["AGENTS.md"]);
        fs::write(dir.path().join("AGENTS.md"), "негово").unwrap();
        assert_eq!(super::remains(&root, plan).unwrap(), None, "his now");
    }
}
