//! What the trial window plays: a disk with a fault, the dialogs of Windows for a script, and the
//! place for copied things.

use desk_parcel::{Disk, Room};
use desk_parcel_bridge::{Clipboard, Dialogs, Hidden, SecretError};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    /// The real one.
    #[default]
    Usual,
    Slow,
    Full,
    /// It takes no large file.
    Small,
    /// It is pulled out while it is written.
    Pulled,
    /// The program ends suddenly when the first file is to get its name.
    Ends,
}

/// A disk with this fault, for one work.
pub struct Faulty {
    pub kind: Kind,
    pub written: AtomicU64,
}

impl Disk for Faulty {
    fn room(&self, _: &Path) -> io::Result<Room> {
        let free = if self.kind == Kind::Full { 1_234_567 } else { u64::MAX };
        let most = (self.kind == Kind::Small).then_some(1_000_000);
        Ok(Room { free, most, volume: r"C:\".into() })
    }

    fn takes(&self, bytes: u64) -> io::Result<()> {
        let written = self.written.fetch_add(bytes, Ordering::Relaxed) + bytes;
        match self.kind {
            Kind::Slow => thread::sleep(Duration::from_micros(300 + bytes / 4)),
            Kind::Pulled if written > 400_000 => return Err(ErrorKind::NotFound.into()),
            _ => {}
        }
        Ok(())
    }

    fn moves(&self, to: &Path) -> io::Result<()> {
        if self.kind == Kind::Ends && to.ends_with(crate::sample::PLAN) {
            std::process::exit(9);
        }
        Ok(())
    }
}

/// What the dialogs answer to a script. Without an answer of its own each has a usual one.
#[derive(Default)]
pub struct Script {
    pub next: VecDeque<Option<PathBuf>>,
    pub asked: Vec<String>,
}

#[derive(Clone)]
pub struct Answers {
    pub script: Arc<Mutex<Script>>,
    /// The disk that he carries, and where the projects of the computer are now.
    pub stick: PathBuf,
    pub projects: Arc<dyn Fn() -> PathBuf + Send + Sync>,
}

impl Answers {
    pub fn script(&self) -> MutexGuard<'_, Script> {
        self.script.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn answer(&self, asked: String, usual: impl FnOnce() -> Option<PathBuf>) -> Option<PathBuf> {
        let mut script = self.script();
        script.asked.push(asked);
        script.next.pop_front().unwrap_or_else(usual)
    }
}

impl Dialogs for Answers {
    fn place(&self, name: &str) -> Option<PathBuf> {
        self.answer(format!("place {name}"), || Some(self.stick.join(name)))
    }

    fn file(&self) -> Option<PathBuf> {
        let newest = || {
            let files = fs::read_dir(&self.stick).ok()?.filter_map(|file| {
                let file = file.ok()?;
                Some((file.metadata().ok()?.modified().ok()?, file.path()))
            });
            files.max().map(|(_, path)| path)
        };
        self.answer("file".into(), newest)
    }

    fn folder(&self) -> Option<PathBuf> {
        let new = || {
            let folder = (self.projects)().join(crate::sample::SHOP);
            fs::create_dir_all(&folder).ok()?;
            Some(folder)
        };
        self.answer("folder".into(), new)
    }

    fn show(&self, path: &Path) -> io::Result<()> {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        self.script().asked.push(format!("show {name}"));
        Ok(())
    }
}

/// One of the two: a script gets the stand-in, a person the real dialogs.
pub enum Either<A, B> {
    Script(A),
    Person(B),
}

impl<A: Dialogs, B: Dialogs> Dialogs for Either<A, B> {
    fn place(&self, name: &str) -> Option<PathBuf> {
        match self {
            Self::Script(a) => a.place(name),
            Self::Person(b) => b.place(name),
        }
    }
    fn file(&self) -> Option<PathBuf> {
        match self {
            Self::Script(a) => a.file(),
            Self::Person(b) => b.file(),
        }
    }
    fn folder(&self) -> Option<PathBuf> {
        match self {
            Self::Script(a) => a.folder(),
            Self::Person(b) => b.folder(),
        }
    }
    fn show(&self, path: &Path) -> io::Result<()> {
        match self {
            Self::Script(a) => a.show(path),
            Self::Person(b) => b.show(path),
        }
    }
}

/// Copied things go here, and not to the place of Windows.
#[derive(Clone, Default)]
pub struct Copied(pub Arc<Mutex<Option<String>>>);

impl Copied {
    pub fn text(&self) -> MutexGuard<'_, Option<String>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Clipboard for Copied {
    fn put(&mut self, value: &Hidden) -> Result<(), SecretError> {
        *self.text() = Some(value.expose().into());
        Ok(())
    }

    fn clear(&mut self, value: &Hidden) -> Result<(), SecretError> {
        let mut text = self.text();
        if text.as_deref() == Some(value.expose()) {
            *text = None;
        }
        Ok(())
    }
}
