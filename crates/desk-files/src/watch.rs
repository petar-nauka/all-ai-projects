use crate::{FileError, Root};
use std::fs::Metadata;
use std::path::PathBuf;
use std::time::SystemTime;

/// How a file or folder looked from outside at one moment. A folder looks different when
/// something in it is made, removed or renamed; not when a file in it gets another text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    pub modified: Option<SystemTime>,
    /// 0 for a folder.
    pub size: u64,
}

impl Stamp {
    pub(crate) fn of(about: &Metadata) -> Self {
        let size = if about.is_dir() { 0 } else { about.len() };
        Self { modified: about.modified().ok(), size }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Watched {
    pub path: PathBuf,
    /// What the caller has already seen. Without it the first look reports what is there.
    pub seen: Option<Stamp>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub path: PathBuf,
    /// How it looks now. `None`: it is gone.
    pub now: Option<Stamp>,
}

/// Files and folders that are looked at again and again, each time `look` is called.
///
/// Nothing is held open between two looks. The other way, `ReadDirectoryChangesW`, keeps a
/// handle to every folder, and while a folder is open Windows lets no program rename the
/// folder above it.
#[derive(Debug)]
pub struct Watch {
    root: Root,
    items: Vec<Item>,
}

#[derive(Debug)]
struct Item {
    path: PathBuf,
    seen: Option<Stamp>,
    /// The real path, found once: finding it costs more than looking.
    real: Option<PathBuf>,
    missed: u8,
}

impl Root {
    /// Starts from what the caller has seen, so nothing that happened since then is lost.
    pub fn watch(&self, what: Vec<Watched>) -> Result<Watch, FileError> {
        let mut items = Vec::with_capacity(what.len());
        for Watched { path, seen } in what {
            let real = match self.existing(&path) {
                Ok(real) => Some(real),
                Err(e @ (FileError::OutsideRoot | FileError::BadName)) => return Err(e),
                Err(_) => None,
            };
            items.push(Item { path, seen, real, missed: 0 });
        }
        Ok(Watch { root: self.clone(), items })
    }
}

impl Watch {
    /// What looks different than at the last look. Something is told as gone when it was
    /// missing twice in a row: many programs save by removing the old file first. What Windows
    /// does not let us see is left for the next look.
    pub fn look(&mut self) -> Vec<Change> {
        let mut changes = vec![];
        for item in &mut self.items {
            match item.look(&self.root) {
                Ok(stamp) => {
                    item.missed = 0;
                    if item.seen != Some(stamp) {
                        item.seen = Some(stamp);
                        changes.push(Change { path: item.path.clone(), now: Some(stamp) });
                    }
                }
                Err(FileError::NotFound | FileError::FolderGone | FileError::OutsideRoot) => {
                    item.missed = (item.missed + 1).min(3);
                    if item.missed == 2 {
                        item.seen = None;
                        changes.push(Change { path: item.path.clone(), now: None });
                    }
                }
                Err(_) => {}
            }
        }
        changes
    }
}

impl Item {
    fn look(&mut self, root: &Root) -> Result<Stamp, FileError> {
        if let Some(about) = self.real.as_ref().and_then(|real| real.metadata().ok()) {
            return Ok(Stamp::of(&about));
        }
        self.real = None;
        let real = root.existing(&self.path)?;
        let stamp = Stamp::of(&real.metadata()?);
        self.real = Some(real);
        Ok(stamp)
    }
}
