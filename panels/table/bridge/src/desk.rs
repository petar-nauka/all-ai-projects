//! The one `Tables` of the program, for the page and for the host. It looks at the table that a
//! page has open and tells the page when its file is another. Nothing here knows of Tauri.

use desk_table::{Now, Project, Row, Session, TableError, Tables, View};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

/// How often the file of an open table is asked for its time and size. As the panel of the files.
pub const LOOK_EVERY: Duration = Duration::from_millis(500);
/// A file can change without another time or size. So it is read once in a while all the same.
const READ_EVERY: Duration = Duration::from_secs(10);

/// Why something was not done. What a command refuses, it refuses with this.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Trouble {
    pub kind: &'static str,
    /// The line that the table keeps for itself, or what Windows said. For the user, not for a log.
    pub more: String,
}

impl From<TableError> for Trouble {
    fn from(e: TableError) -> Self {
        let kind = match &e {
            TableError::NoProject => "noProject",
            TableError::NoSession => "noSession",
            TableError::NoTable => "noTable",
            TableError::NotATable => "notATable",
            TableError::NotUtf8 => "notUtf8",
            TableError::TooLarge => "tooLarge",
            TableError::NoQuestion => "noQuestion",
            TableError::NoName => "noName",
            TableError::Empty => "empty",
            TableError::FewSeats => "fewSeats",
            TableError::ManySeats => "manySeats",
            TableError::Makers => "makers",
            TableError::OtherKind => "otherKind",
            TableError::Closed => "closed",
            TableError::UnderWay => "underWay",
            TableError::NoTurn => "noTurn",
            TableError::NoOpinions => "noOpinions",
            TableError::Awaited => "awaited",
            TableError::SeatEnded => "seatEnded",
            TableError::Unseen => "unseen",
            TableError::Changed => "changed",
            TableError::NothingThere => "nothingThere",
            TableError::Written => "written",
            TableError::Reserved(_) => "reserved",
            TableError::File(_) => "file",
            TableError::Kept(_) => "kept",
        };
        let more = match e {
            TableError::Reserved(line) => line,
            e @ (TableError::File(_) | TableError::Kept(_)) => e.to_string(),
            _ => String::new(),
        };
        Self { kind, more }
    }
}

type Done<T> = Result<T, Trouble>;

/// A project as the page shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProjectView {
    pub sessions: Vec<Session>,
    pub tables: Vec<Row>,
    /// One maker's model may read the text of another's.
    pub allowed: bool,
    /// How the next table will name its owner.
    pub owner: String,
    /// From so many signs on a table is long.
    pub long: usize,
}

/// What the page is told: of its project, and of the table that it has open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Told {
    Project(ProjectView),
    Table(Box<View>),
    Trouble(Trouble),
}

type Send = Box<dyn Fn(Told) -> bool + std::marker::Send>;
type Stamp = Option<(std::time::SystemTime, u64)>;

struct Page {
    project: i64,
    /// Without one the page shows the list.
    file: Option<String>,
    send: Send,
    stamp: Stamp,
    read: Instant,
    about: Option<Told>,
    table: Option<Told>,
}

#[derive(Default)]
struct Pages {
    all: BTreeMap<String, Page>,
    /// Something was done, so all is read again without waiting for a change on the disk.
    again: bool,
}

struct Shared {
    tables: Mutex<Tables>,
    pages: Mutex<Pages>,
    /// Told when `again` is set. With no table open nothing is looked at before that.
    asked: Condvar,
}

/// The same tables for all its copies. Each call is on the disk before it returns, so not on the
/// thread of the window.
#[derive(Clone)]
pub struct TableDesk(Arc<Shared>);

/// A poisoned lock only means that another thread panicked; what it holds is sound.
fn lock<T: ?Sized>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

/// For the host.
impl TableDesk {
    /// `folder` is one of the program and not inside a project. `first`: the name under which the
    /// lines of the owner stand in a table, until he chooses one on the page.
    pub fn open(folder: &Path, first: &str) -> Result<Self, TableError> {
        let shared = Arc::new(Shared {
            tables: Mutex::new(Tables::open(folder, first)?),
            pages: Mutex::default(),
            asked: Condvar::new(),
        });
        let weak = Arc::downgrade(&shared);
        std::thread::spawn(move || keep_looking(&weak));
        Ok(Self(shared))
    }

    /// All projects, at the start and when one is added, moved or removed.
    pub fn set_projects(&self, all: Vec<Project>) {
        lock(&self.0.tables).set_projects(all);
        self.0.again();
    }

    /// All sessions that are not closed, at the start and when one of them changes.
    pub fn set_sessions(&self, all: Vec<Session>) {
        lock(&self.0.tables).set_sessions(all);
        self.0.again();
    }

    /// The user removed the project from the program. The files of its tables stay.
    pub fn forget_project(&self, project: i64) -> Result<(), TableError> {
        lock(&self.0.tables).forget_project(project)
    }
}

/// For the page.
impl TableDesk {
    /// From now on this page hears of this project, and of this one table of it.
    pub fn watch(&self, page: &str, project: i64, file: Option<&str>, send: Send) {
        let file = file.map(Into::into);
        let read = Instant::now();
        let new = Page { project, file, send, stamp: None, read, about: None, table: None };
        lock(&self.0.pages).all.insert(page.into(), new);
        self.0.show(true);
        // The thread may sleep long: from now on there may be a file to look at.
        self.0.again();
    }

    pub fn unwatch(&self, page: &str) {
        lock(&self.0.pages).all.remove(page);
    }

    /// What the user does with a table. After it each page is told what became different, before
    /// the call returns.
    pub fn with<T>(&self, work: impl FnOnce(&mut Tables) -> Result<T, TableError>) -> Done<T> {
        let done = work(&mut lock(&self.0.tables));
        self.0.show(true);
        Ok(done?)
    }

    pub fn begin(&self, project: i64, question: &str, sessions: &[i64]) -> Done<String> {
        self.with(|tables| tables.begin(project, question, sessions, Now::here()))
    }
}

fn about(tables: &mut Tables, project: i64) -> Result<ProjectView, TableError> {
    Ok(ProjectView {
        tables: tables.list(project)?,
        sessions: tables.sessions(project).into_iter().cloned().collect(),
        allowed: tables.allowed(project),
        owner: tables.owner().into(),
        long: desk_table::LONG,
    })
}

impl Page {
    /// Tells what is not as it was told last. `false`: the page is gone.
    fn tell(&mut self, tables: &mut Tables, all: bool) -> bool {
        let mut table = None;
        if let Some(file) = &self.file {
            let stamp = tables.stamp(self.project, file);
            if all || stamp != self.stamp || self.read.elapsed() >= READ_EVERY {
                (self.stamp, self.read) = (stamp, Instant::now());
                table = match tables.look(self.project, file) {
                    Ok(view) => Some(Told::Table(Box::new(view))),
                    // It is being written this moment. The next look will read it.
                    Err(TableError::Changed) => {
                        self.stamp = None;
                        None
                    }
                    Err(e) => Some(Told::Trouble(e.into())),
                }
                .filter(|now| self.table.as_ref() != Some(now));
            }
        }
        // The list says of each table whether a turn is awaited: it follows the open one.
        if all || table.is_some() {
            let now =
                about(tables, self.project).map_or_else(|e| Told::Trouble(e.into()), Told::Project);
            if self.about.as_ref() != Some(&now) {
                self.about = Some(now.clone());
                if !(self.send)(now) {
                    return false;
                }
            }
        }
        let Some(now) = table else { return true };
        self.table = Some(now.clone());
        (self.send)(now)
    }
}

impl Shared {
    /// The thread below does it, so the caller waits for no disk.
    fn again(&self) {
        lock(&self.pages).again = true;
        self.asked.notify_all();
    }

    fn show(&self, all: bool) {
        let mut pages = lock(&self.pages);
        pages.all.retain(|_, page| page.tell(&mut lock(&self.tables), all));
    }
}

fn keep_looking(shared: &Weak<Shared>) {
    loop {
        let Some(shared) = shared.upgrade() else { return };
        let pages = lock(&shared.pages);
        let open = pages.all.values().any(|page| page.file.is_some());
        // The hour is only to see now and then whether the program has gone.
        let wait = if open { LOOK_EVERY } else { Duration::from_secs(3600) };
        let (mut pages, _) = shared
            .asked
            .wait_timeout_while(pages, wait, |pages| !pages.again)
            .unwrap_or_else(PoisonError::into_inner);
        let all = std::mem::take(&mut pages.again);
        drop(pages);
        shared.show(all);
    }
}
