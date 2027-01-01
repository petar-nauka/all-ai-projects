//! What the program keeps of this, in one small file of its data folder: which new projects are still
//! asked about, and what the last press made in each. A file that does not open is never written over.

use crate::Fault;
use crate::write::Pressed;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

pub const FILE: &str = "project-harness.json";
/// The next file until it is whole.
const NEXT: &str = "project-harness.json.new";
/// A higher one is made by a later program, and this one does not touch it.
const FORM: u32 = 1;
/// After so many „Не сега“ it is silent.
const TIMES: u8 = 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Kept {
    form: u32,
    /// „Не предлагай за нови проекти“.
    #[serde(default)]
    silent: bool,
    /// How many times more a project is asked about.
    #[serde(default)]
    asked: BTreeMap<i64, u8>,
    #[serde(default)]
    made: BTreeMap<i64, Pressed>,
}

impl Default for Kept {
    fn default() -> Self {
        Self { form: FORM, silent: false, asked: BTreeMap::new(), made: BTreeMap::new() }
    }
}

/// One for the whole program.
pub struct Offers {
    folder: PathBuf,
    alone: Mutex<()>,
    /// „Не сега“ holds until the program starts again.
    later: Mutex<BTreeSet<i64>>,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn disk(e: &io::Error) -> Fault {
    Fault::Disk { said: e.to_string() }
}

impl Offers {
    pub fn new(folder: &Path) -> Self {
        Self { folder: folder.into(), alone: Mutex::new(()), later: Mutex::default() }
    }

    fn kept(&self) -> Result<Kept, Fault> {
        let bytes = match fs::read(self.folder.join(FILE)) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Kept::default()),
            Err(e) => return Err(disk(&e)),
        };
        let value: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(|_| Fault::Damaged)?;
        if value["form"].as_u64().is_some_and(|form| form > FORM.into()) {
            return Err(Fault::Newer);
        }
        serde_json::from_value(value).map_err(|_| Fault::Damaged)
    }

    /// In one step: after a sudden end the file is the old one or the new one.
    fn change(&self, change: impl FnOnce(&mut Kept)) -> Result<(), Fault> {
        let _alone = locked(&self.alone);
        let before = self.kept()?;
        let mut now = before.clone();
        change(&mut now);
        if now == before {
            return Ok(());
        }
        let next = self.folder.join(NEXT);
        let put = || {
            let mut out = File::create(&next)?;
            out.write_all(&serde_json::to_vec_pretty(&now)?)?;
            out.sync_all()?;
            drop(out);
            fs::rename(&next, self.folder.join(FILE))
        };
        put().map_err(|e: io::Error| {
            // Ours, and only half of a file.
            let _ = fs::remove_file(&next);
            disk(&e)
        })
    }

    /// One that the user has just added.
    pub fn added(&self, project: i64) -> Result<(), Fault> {
        self.change(|kept| {
            if !kept.silent {
                kept.asked.insert(project, TIMES);
            }
        })
    }

    /// The projects that are asked about now.
    pub fn asks(&self) -> Result<Vec<i64>, Fault> {
        let kept = self.kept()?;
        if kept.silent {
            return Ok(vec![]);
        }
        let later = locked(&self.later);
        Ok(kept.asked.into_keys().filter(|project| !later.contains(project)).collect())
    }

    /// „Не сега“. Pressed twice in one run it counts once.
    pub fn not_now(&self, project: i64) -> Result<(), Fault> {
        if !locked(&self.later).insert(project) {
            return Ok(());
        }
        self.change(|kept| match kept.asked.get_mut(&project) {
            Some(times) if *times > 1 => *times -= 1,
            _ => {
                kept.asked.remove(&project);
            }
        })
    }

    /// „Не питай за този проект“, and also when it is set up.
    pub fn never(&self, project: i64) -> Result<(), Fault> {
        self.change(|kept| {
            kept.asked.remove(&project);
        })
    }

    /// „Не предлагай за нови проекти“: also not for those that were still to be asked about.
    pub fn never_any(&self) -> Result<(), Fault> {
        self.change(|kept| {
            kept.silent = true;
            kept.asked.clear();
        })
    }

    /// Kept before the files are written, and once more after it, as it became. The one before it is
    /// not the last any more.
    pub fn pressed(&self, project: i64, pressed: &Pressed) -> Result<(), Fault> {
        self.change(|kept| {
            kept.made.insert(project, pressed.clone());
        })
    }

    pub fn made(&self, project: i64) -> Result<Option<Pressed>, Fault> {
        Ok(self.kept()?.made.remove(&project))
    }

    /// As it was before a press that did not succeed, or nothing after the way back.
    pub fn put_back(&self, project: i64, before: Option<Pressed>) -> Result<(), Fault> {
        self.change(|kept| {
            match before {
                Some(before) => kept.made.insert(project, before),
                None => kept.made.remove(&project),
            };
        })
    }

    /// It is taken off the list. Its number can be of another project later.
    pub fn without_project(&self, project: i64) -> Result<(), Fault> {
        locked(&self.later).remove(&project);
        self.change(|kept| {
            kept.asked.remove(&project);
            kept.made.remove(&project);
        })
    }
}
