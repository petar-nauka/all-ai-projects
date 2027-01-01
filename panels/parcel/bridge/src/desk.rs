//! What the pages of the project file ask for, without a window. No path comes from a page: a place
//! is chosen in a dialog of Windows and is kept here.

use crate::{Clipboard, Hidden, STAYS};
use desk_parcel::form::{Account, Known, LeftOut, Project, Session};
use desk_parcel::{
    Brought, Choice, Count, Difference, Drafted, Found, Here, Homes, InCommon, Parcel, Parcels,
    Password, Refused, Resumed, Rows, Save, Since, Size, Step, Take, What, Write, file_name,
    locked_file_name,
};
use desk_secrets::Copier;
use desk_words::{name, say, text};
use serde::{Deserialize, Serialize};
use std::fmt::Display;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::{Duration, Instant};

/// So many of the largest folders have a tick of their own.
const HEAVY: usize = 5;
/// The page hears no more often how far a work is.
const PACE: Duration = Duration::from_millis(100);
/// As the program calls itself.
const CLAUDE: &str = "Claude Code";
/// No project has this number.
const NONE: i64 = 0;

/// What the program says when it refuses, in the words for the user.
pub type Answer<T> = Result<T, String>;

/// Dropped, it lets its project go.
pub type Held = Box<dyn Send>;

/// The program with its database: the window, or what plays it in a trial. Each call may come from
/// any thread.
pub trait Host: Send + Sync + 'static {
    fn projects(&self) -> Answer<Vec<Listed>>;
    fn rows(&self, project: i64) -> Answer<Project<i64>>;
    fn accounts(&self) -> Answer<Accounts>;
    /// Whether the texts of the sessions are kept on this computer.
    fn keeps_texts(&self) -> bool;
    /// Where the folders of the accounts of Claude Code are. Asked only after he set the tick for its
    /// records, or takes a file that has some.
    fn homes(&self) -> Answer<Homes>;
    /// The name of what runs in this project now.
    fn running(&self, project: i64) -> Option<String>;
    /// Something comes into this project: until this is dropped the program starts nothing in it.
    fn hold(&self, project: i64) -> Held;
    /// As [`Rows::find`].
    fn find(&self, folder: &Path) -> Answer<Option<(i64, Vec<i64>)>>;
    /// As [`Rows::write`]: all of it, or nothing.
    fn write(&self, what: &Write) -> Answer<(i64, Vec<i64>)>;
}

#[derive(Debug, Clone)]
pub struct Listed {
    pub number: i64,
    pub name: String,
    pub folder: PathBuf,
}

/// The accounts of the program, and all of their emails, which are taken out of every text.
#[derive(Debug, Clone)]
pub struct Accounts {
    /// Every one that is here, also off the list: a session from a file finds its own by the name.
    pub known: Vec<Known>,
    /// The ids of those that a session may get whose own account is not here.
    pub offered: Vec<String>,
    pub emails: Vec<String>,
}

/// The dialogs of Windows. Nothing: he closed it.
pub trait Dialogs: Send + Sync + 'static {
    /// Where a new file goes, with this name offered.
    fn place(&self, name: &str) -> Option<PathBuf>;
    fn file(&self) -> Option<PathBuf>;
    fn folder(&self) -> Option<PathBuf>;
    /// Opens the folder of this file and marks the file in it.
    fn show(&self, path: &Path) -> io::Result<()>;
}

struct Database<'a>(&'a dyn Host);

impl Accounts {
    /// Those that a session of this program may get.
    fn offered<'a>(&'a self, program: &'a str) -> impl Iterator<Item = &'a Known> {
        let is_offered =
            move |k: &&Known| k.account.program == program && self.offered.contains(&k.id);
        self.known.iter().filter(is_offered)
    }
}

impl Rows for Database<'_> {
    fn find(&mut self, folder: &Path) -> Answer<Option<(i64, Vec<i64>)>> {
        self.0.find(folder)
    }
    fn write(&mut self, what: &Write) -> Answer<(i64, Vec<i64>)> {
        self.0.write(what)
    }
}

/// Why something was not done. The page asks the kind only where it offers another way.
#[derive(Debug, Serialize)]
pub struct Trouble {
    pub kind: &'static str,
    pub words: String,
    /// The project whose folder it is, for the question whether it is the same.
    pub project: Option<Named>,
}

pub type Done<T> = Result<T, Trouble>;

fn no(kind: &'static str, words: impl Display) -> Trouble {
    Trouble { kind, words: words.to_string(), project: None }
}

/// The page asks for something that it has to ask for in another order.
fn nothing() -> Trouble {
    no(
        "nothing",
        text(
            "Започни отначало: затвори прозореца и го отвори пак.",
            "Begin again: close the window and open it once more.",
        ),
    )
}

impl From<Refused> for Trouble {
    fn from(why: Refused) -> Self {
        let kind = match &why {
            Refused::Locked => "locked",
            Refused::WrongPassword => "wrongPassword",
            Refused::ShortPassword | Refused::LongPassword | Refused::PasswordSigns => "password",
            Refused::NoFolder => "noFolder",
            Refused::NotRead(_) => "notRead",
            Refused::SessionWorks(_) => "sessionWorks",
            Refused::NotChosen(_) => "notChosen",
            Refused::NoAccount(_) => "noAccount",
            Refused::Unfinished => "unfinished",
            Refused::Stopped => "stopped",
            _ => "other",
        };
        no(kind, why)
    }
}

/// What the program refused, in its own words.
impl From<String> for Trouble {
    fn from(why: String) -> Self {
        no("other", why)
    }
}

impl From<io::Error> for Trouble {
    fn from(why: io::Error) -> Self {
        Refused::Disk(why).into()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Named {
    pub number: i64,
    pub name: String,
}

/// How far a work is, in bytes. `all: 0`: it is not known yet.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Far {
    pub done: u64,
    pub all: u64,
}

pub type Tell<'a> = &'a mut dyn FnMut(Far);

/// The two works that the pages do.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Work {
    Save,
    Bring,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Shown {
    Saved,
    Replaced,
    /// The replaced texts of the sessions.
    Texts,
    /// What was replaced some earlier time.
    Before,
}

// ---------------------------------------------------------------------------- saving

#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct Many {
    pub many: u64,
    pub len: u64,
}

impl Many {
    fn of<'a>(all: impl IntoIterator<Item = &'a Found>) -> Self {
        all.into_iter().fold(Self::default(), |sum, one| sum.and(one.many, one.len))
    }

    fn and(self, many: u64, len: u64) -> Self {
        Self { many: self.many + many, len: self.len + len }
    }
}

/// A file or a folder, by its path in the project.
#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub path: String,
    pub many: u64,
    pub len: u64,
}

impl From<&Found> for Item {
    fn from(found: &Found) -> Self {
        Self { path: found.path.clone(), many: found.many, len: found.len }
    }
}

fn items(all: &[Found]) -> Vec<Item> {
    all.iter().map(Item::from).collect()
}

/// What can go into the file, for the ticks.
#[derive(Debug, Serialize)]
pub struct Counted {
    pub name: String,
    /// Whether the folder of the project is there.
    pub folder: bool,
    pub files: Many,
    pub git: Many,
    /// What programs make again.
    pub again: Vec<Item>,
    pub keys: Vec<Item>,
    /// The largest at the top of the project.
    pub heavy: Vec<Item>,
    /// The texts, the pictures and the drafts of the sessions: they always go.
    pub kept: Many,
    /// Whether a session has a conversation of which Claude Code keeps a record. Its folders are not
    /// looked into for this, so how many there are and how large is not said yet: see [`Fits`].
    pub records: bool,
}

/// The file with his ticks.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Fits {
    /// How long it will be at most.
    pub most: u64,
    /// The records of Claude Code. Nothing without their tick.
    pub records: Option<Many>,
}

/// The ticks, as he set them.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Ticks {
    pub files: bool,
    pub git: bool,
    pub keys: Vec<String>,
    pub again: Vec<String>,
    /// The folders whose tick he took off.
    pub without: Vec<String>,
    /// The records of Claude Code.
    pub records: bool,
}

impl Ticks {
    fn choice(&self) -> Choice {
        Choice {
            git: self.git,
            keys: self.keys.clone(),
            again: self.again.clone(),
            without: self.without.clone(),
        }
    }
}

/// Whether Claude Code may have a record of its conversation.
fn has_record(session: &Session<i64>) -> bool {
    session.account.program == CLAUDE && session.conversation.is_some()
}

/// How it goes on after something that he was told of.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Way {
    /// Where he chose before, without a second question.
    pub same_place: bool,
    /// A file that does not open stays out.
    pub without_unread: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Kept {
    pub name: String,
    /// For his eyes only.
    pub folder: String,
    pub len: u64,
    pub left_out: Vec<LeftOut>,
    /// The sessions of Claude Code whose record was not found, when he wanted the records.
    pub no_record: Vec<String>,
}

struct Subject {
    number: i64,
    name: String,
    folder: PathBuf,
    rows: Project<i64>,
    count: Count,
    kept: Size,
    /// The records of Claude Code, once he set their tick.
    records: Option<Size>,
}

/// The project is being saved until this is dropped, also by a work that breaks.
struct Saves<'a>(&'a AtomicI64);

impl<'a> Saves<'a> {
    fn begin(now: &'a AtomicI64, project: i64) -> Self {
        now.store(project, Ordering::Relaxed);
        Self(now)
    }
}

impl Drop for Saves<'_> {
    fn drop(&mut self) {
        self.0.store(NONE, Ordering::Relaxed);
    }
}

#[derive(Default)]
struct Saving {
    project: Option<Subject>,
    to: Option<PathBuf>,
}

// ---------------------------------------------------------------------------- bringing in

#[derive(Debug, Serialize)]
pub struct Chosen {
    pub name: String,
}

/// What a file that is whole says of itself.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Checked {
    pub name: String,
    pub computer: String,
    /// In milliseconds since 1970.
    pub at: u64,
    pub sessions: usize,
    pub files: usize,
    /// The records of Claude Code.
    pub records: usize,
    pub len: u64,
    /// Whether it was made with the files of the project.
    pub has_files: bool,
    /// There are parts in it that this version does not know.
    pub newer: bool,
    pub made_here: bool,
    pub left_out: Vec<LeftOut>,
    /// It is this project of the list, by its mark.
    pub known: Option<Named>,
    /// Nobody knows, but this one has the same name.
    pub alike: Option<Named>,
}

/// Where it goes. From the page: a project of the list, or `null` for a folder that he chooses.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(untagged)]
pub enum Target {
    Project {
        number: i64,
        /// Its folder is gone, and is made again from the file.
        restore: bool,
    },
    Folder,
}

#[derive(Debug, Clone, Serialize)]
pub struct Line {
    /// `file`, `git`, `session` or `draft`.
    pub what: &'static str,
    pub name: String,
    pub since: Since,
    pub there: Option<u64>,
    pub here: Option<u64>,
    pub take: Option<Take>,
    pub ways: Vec<Take>,
}

impl From<&Difference> for Line {
    fn from(one: &Difference) -> Self {
        let what = match one.what {
            What::File(_) => "file",
            What::Git(_) => "git",
            What::Session(_) => "session",
            What::Draft(_) => "draft",
        };
        Self {
            what,
            name: one.name.clone(),
            since: one.since,
            there: one.there,
            here: one.here,
            take: one.take,
            ways: one.ways(),
        }
    }
}

/// An account that is not here, and those of the same program that are.
#[derive(Debug, Serialize)]
pub struct Asked {
    pub program: String,
    pub name: String,
    /// Nobody logs in there: a model of another maker answers, paid with a key.
    pub paid: bool,
    pub choices: Vec<Offered>,
}

#[derive(Debug, Serialize)]
pub struct Offered {
    pub id: String,
    pub name: String,
}

/// With which account the sessions of one that is not here go on. Nothing: they wait.
#[derive(Debug, Clone, Deserialize)]
pub struct Given {
    pub program: String,
    pub name: String,
    pub id: Option<String>,
}

/// What would come in, before anything is taken.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    /// Nothing for one that is new here.
    pub project: Option<Named>,
    /// For his eyes only.
    pub folder: String,
    pub files: usize,
    pub sessions: usize,
    /// Empty for a project that is new here: all of the file comes.
    pub differences: Vec<Line>,
    /// Of the project here and that of the file. Nothing for one that is new here.
    pub common: Option<InCommon>,
    /// They have nothing in common, or almost nothing: then nothing is proposed from the file.
    pub strangers: bool,
    pub accounts: Vec<Asked>,
    pub keeps_texts: bool,
}

struct Compared {
    /// For a project of the list. It stands here, so whatever ends the bringing lets it go.
    _held: Option<Held>,
    folder: PathBuf,
    project: Option<(i64, Project<i64>)>,
    all: Vec<Difference>,
}

#[derive(Default)]
struct Bringing {
    file: Option<PathBuf>,
    /// Of a locked file it has the key, so it is let go as soon as it can be.
    parcel: Option<Parcel>,
    compared: Option<Compared>,
}

/// How a bringing ended, now or at the start of the program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Told {
    Nothing,
    /// It was cut in its first half: the project is as it was.
    Undone {
        name: String,
    },
    Finished {
        project: i64,
        name: String,
        files: usize,
        sessions: usize,
        histories: usize,
        drafts: usize,
        /// What was gone there and is gone here too, as he chose.
        removed: usize,
        /// The name of the file with what was replaced.
        replaced: Option<String>,
        /// The same for the texts of the sessions.
        texts: Option<String>,
        stayed: Vec<String>,
        /// The records of Claude Code, and the names of the sessions whose record did not come.
        records: usize,
        without: Vec<String>,
    },
    /// It was cut, and the folder of the project is not here now.
    Away {
        name: String,
        folder: String,
    },
    Refused {
        words: String,
    },
}

// ---------------------------------------------------------------------------- the desk

/// What one of the two works holds. It is locked as long as the work goes on.
#[derive(Default)]
struct Place<T> {
    state: Mutex<T>,
    stop: AtomicBool,
}

impl<T: Default> Place<T> {
    fn state(&self) -> MutexGuard<'_, T> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs a work that can be stopped, and tells how far it is at a pace for a page.
    fn work<R>(&self, tell: Tell, work: impl FnOnce(desk_parcel::Go) -> R) -> R {
        let mut told: Option<Instant> = None;
        let mut go = |Step { done, all }| {
            let is_end = all > 0 && done == all;
            if is_end || told.is_none_or(|at| at.elapsed() >= PACE) {
                told = Some(Instant::now());
                tell(Far { done, all });
            }
            !self.stop.load(Ordering::Relaxed)
        };
        let done = work(&mut go);
        // At the end and not at the beginning: a stop that comes early is heard.
        self.stop.store(false, Ordering::Relaxed);
        done
    }

    /// The program ends: what goes on is to stop, and is waited for until then at most.
    fn leave(&self, until: Instant) {
        self.stop.store(true, Ordering::Relaxed);
        while matches!(self.state.try_lock(), Err(TryLockError::WouldBlock))
            && Instant::now() < until
        {
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn close(&self) {
        let free = self.state.try_lock();
        let mut state = match free {
            Ok(state) => state,
            Err(_) => {
                self.stop.store(true, Ordering::Relaxed);
                self.state()
            }
        };
        *state = T::default();
        self.stop.store(false, Ordering::Relaxed);
    }
}

/// One for the program: what the pages of the project file work with.
pub struct ParcelDesk {
    parcels: Box<dyn Fn() -> Parcels + Send + Sync>,
    host: Box<dyn Host>,
    dialogs: Box<dyn Dialogs>,
    copier: Copier,
    saving: Place<Saving>,
    /// The project that is being saved now.
    saves: AtomicI64,
    bringing: Place<Bringing>,
    /// What the last cut bringing came to, until he has seen it. Nothing: not asked yet.
    resumed: Mutex<Option<Told>>,
    saved: Mutex<Option<PathBuf>>,
    replaced: Mutex<Option<PathBuf>>,
    texts: Mutex<Option<PathBuf>>,
}

impl ParcelDesk {
    pub fn new(
        parcels: impl Fn() -> Parcels + Send + Sync + 'static,
        host: impl Host,
        dialogs: impl Dialogs,
        clipboard: impl Clipboard,
    ) -> Self {
        Self {
            parcels: Box::new(parcels),
            host: Box::new(host),
            dialogs: Box::new(dialogs),
            copier: Copier::new(clipboard, STAYS),
            saving: Place::default(),
            saves: AtomicI64::new(NONE),
            bringing: Place::default(),
            resumed: Mutex::default(),
            saved: Mutex::default(),
            replaced: Mutex::default(),
            texts: Mutex::default(),
        }
    }

    fn listed(&self, project: i64) -> Done<Listed> {
        let mut all = self.host.projects()?.into_iter();
        all.find(|one| one.number == project).ok_or_else(|| {
            no(
                "other",
                text(
                    "Този проект вече го няма в списъка.",
                    "This project is no longer in the list.",
                ),
            )
        })
    }

    // ------------------------------------------------------------------------ saving

    pub fn count(&self, project: i64, tell: Tell) -> Done<Counted> {
        let mut saving = self.saving.state();
        *saving = Saving::default();
        let Listed { number, name, folder } = self.listed(project)?;
        let parcels = (self.parcels)();
        let is_there = folder.is_dir();
        let count = match is_there {
            true => self.saving.work(tell, |go| parcels.count(&folder, go))?,
            false => Count::default(),
        };
        let rows = self.host.rows(project)?;
        let kept = parcels.kept(project, &rows)?;
        let counted = Counted {
            name: name.clone(),
            folder: is_there,
            files: Many::of(&count.files),
            git: Many::of(&count.git),
            again: items(&count.again),
            keys: items(&count.keys),
            heavy: items(&count.heavy(HEAVY)),
            kept: Many { many: kept.many as u64, len: kept.len },
            records: rows.sessions.iter().any(has_record),
        };
        let records = None;
        saving.project = Some(Subject { number, name, folder, rows, count, kept, records });
        Ok(counted)
    }

    /// How long the file with these ticks will be at most, as it was counted.
    pub fn sized(&self, ticks: &Ticks, locks: bool) -> Done<Fits> {
        let mut saving = self.saving.state();
        let project = saving.project.as_mut().ok_or_else(nothing)?;
        if ticks.records && project.records.is_none() {
            let (accounts, homes) = (self.host.accounts()?.known, self.host.homes()?);
            let parcels = (self.parcels)();
            let found = parcels.records(&project.folder, &project.rows, &accounts, &homes)?;
            project.records = Some(found);
        }
        let records = project.records.filter(|_| ticks.records);
        let kept = records.map_or(project.kept, |records| project.kept.and(records));
        let count = match ticks.files {
            true => project.count.clone().chosen(&ticks.choice()),
            false => Count::default(),
        };
        Ok(Fits {
            most: (self.parcels)().most(&count, kept, &project.rows, locks),
            records: records.map(|one| Many { many: one.many as u64, len: one.len }),
        })
    }

    /// One that nobody guesses. The page shows it, because he has to write it down.
    pub fn made_up(&self) -> Done<String> {
        Ok(Password::made_up()?.expose().to_string())
    }

    pub fn good(&self, password: String) -> Done<()> {
        Ok(Password::new(password).good()?)
    }

    /// For his own hand. It is cleared after a while, as the secrets are.
    pub fn copy(&self, password: String) -> Done<()> {
        let copied = self.copier.copy(0, Hidden::new(password));
        copied.map(|_| ()).map_err(|_| {
            no(
                "other",
                text(
                    "Windows отказа да копира. Опитай пак.",
                    "Windows refused to copy. Try again.",
                ),
            )
        })
    }

    pub fn forget_copied(&self) {
        let _ = self.copier.clear();
    }

    /// `when` is the hour in the name that is offered: `2026-12-30 02-10`. Nothing: he closed the
    /// dialog.
    pub fn save(
        &self,
        ticks: &Ticks,
        password: Option<String>,
        when: &str,
        way: Way,
        tell: Tell,
    ) -> Done<Option<Kept>> {
        let password = password.map(Password::new);
        password.as_ref().map_or(Ok(()), Password::good)?;
        let mut saving = self.saving.state();
        let Saving { project, to } = &mut *saving;
        let project = project.as_ref().ok_or_else(nothing)?;
        if !way.same_place || to.is_none() {
            let when: String =
                when.chars().filter(|c| c.is_ascii_digit() || " -".contains(*c)).take(20).collect();
            let name = match password {
                Some(_) => locked_file_name(&when),
                None => file_name(&project.name, &when),
            };
            let Some(place) = self.dialogs.place(&name) else { return Ok(None) };
            if lies_in(&place, &project.folder) {
                return Err(no(
                    "inside",
                    text(
                        "Това място е в самата папка на проекта. Избери друго: иначе всяко следващо копие ще съдържа и предишните.",
                        "This place is in the project folder itself. Choose another one: otherwise each new copy would also hold the earlier ones.",
                    ),
                ));
            }
            *to = Some(place);
        }
        let to = to.as_ref().ok_or_else(nothing)?;

        let rows = self.host.rows(project.number)?;
        let Accounts { known, emails, .. } = self.host.accounts()?;
        let choice = ticks.choice();
        let what = Save {
            project: project.number,
            folder: project.folder.clone(),
            rows: &rows,
            emails,
            accounts: known,
            files: ticks.files.then_some(&choice),
            records: if ticks.records { self.host.homes()? } else { vec![] },
            without_unread: way.without_unread,
            password: password.as_ref(),
        };
        let parcels = (self.parcels)();
        let saves = Saves::begin(&self.saves, project.number);
        let saved = self.saving.work(tell, |go| parcels.save(&what, to, go));
        drop(saves);
        let saved = saved?;
        let kept = Kept {
            name: last(&saved.path),
            folder: saved.path.parent().unwrap_or(&saved.path).display().to_string(),
            len: saved.len,
            left_out: saved.left_out,
            no_record: saved.no_record,
        };
        *lock(&self.saved) = Some(saved.path);
        Ok(Some(kept))
    }

    // ------------------------------------------------------------------------ bringing in

    pub fn choose(&self) -> Done<Option<Chosen>> {
        let mut bringing = self.bringing.state();
        let Some(file) = self.dialogs.file() else { return Ok(None) };
        let chosen = Chosen { name: last(&file) };
        *bringing = Bringing { file: Some(file), ..Bringing::default() };
        Ok(Some(chosen))
    }

    /// Reads all of the file. Nothing here changes.
    pub fn check(&self, password: Option<String>, tell: Tell) -> Done<Checked> {
        let mut bringing = self.bringing.state();
        let file = bringing.file.clone().ok_or_else(nothing)?;
        (bringing.parcel, bringing.compared) = (None, None);
        let password = password.map(Password::new);
        let parcels = (self.parcels)();
        let parcel = self.bringing.work(tell, |go| match &password {
            None => parcels.check(&file, go),
            Some(password) => parcels.check_with(&file, password, go),
        })?;
        let projects = self.host.projects()?;
        let named = |one: &Listed| Named { number: one.number, name: one.name.clone() };
        let places: Vec<_> = projects.iter().map(|p| (p.number, p.folder.clone())).collect();
        let known = parcels.find(&parcel, &places);
        let known = projects.iter().find(|one| Some(one.number) == known).map(named);
        let about = &parcel.about;
        let same = |one: &&Listed| one.name.to_lowercase() == about.project.name.to_lowercase();
        let checked = Checked {
            name: about.project.name.clone(),
            computer: about.computer.name.clone(),
            at: about.at,
            sessions: about.project.sessions.len(),
            files: parcel.files(),
            records: parcel.records(),
            len: parcel.len(),
            has_files: about.files,
            newer: !parcel.unknown.is_empty(),
            made_here: parcels.made_here(&parcel),
            left_out: about.left_out.clone(),
            alike: projects.iter().find(same).filter(|_| known.is_none()).map(named),
            known,
        };
        bringing.parcel = Some(parcel);
        Ok(checked)
    }

    /// What differs. Nothing here changes. Nothing: he closed the dialog.
    pub fn compare(&self, target: Target, tell: Tell) -> Done<Option<View>> {
        let mut bringing = self.bringing.state();
        bringing.compared = None;
        let parcel = bringing.parcel.as_ref().ok_or_else(nothing)?;
        let (folder, project, restore, held) = match target {
            Target::Folder => {
                let Some(folder) = self.dialogs.folder() else { return Ok(None) };
                self.may_take(&folder, parcel.about.files)?;
                (folder, None, false, None)
            }
            Target::Project { number, restore } => {
                let Listed { folder, name, .. } = self.listed(number)?;
                // First, so that nothing starts after the question whether something runs.
                let held = self.host.hold(number);
                self.is_free(number)?;
                if !folder.is_dir() && !(restore && parcel.about.files) {
                    let words = say!(
                        "Папката на „{name}“ я няма: {}",
                        "The folder of “{name}” is not there: {}",
                        folder.display()
                    );
                    return Err(no("noFolder", words));
                }
                let restore = !folder.is_dir();
                (folder, Some((number, self.host.rows(number)?, name)), restore, Some(held))
            }
        };
        let accounts = self.host.accounts()?;
        let asked = |account: Account| {
            let offered = |k: &Known| Offered { id: k.id.clone(), name: k.account.name.clone() };
            let choices = accounts.offered(&account.program).map(offered).collect();
            let paid = account.other.is_some();
            Asked { program: account.program, name: account.name, paid, choices }
        };
        let unknown = parcel.unknown_accounts(&accounts.known).into_iter().map(asked).collect();
        let keeps_texts = self.host.keeps_texts();
        let here = Here {
            folder: folder.clone(),
            project: project.as_ref().map(|(number, rows, _)| (*number, rows)),
            emails: accounts.emails,
            accounts: accounts.known,
            keeps_texts,
            records: self.homes_for(parcel)?,
            running: None,
        };
        let parcels = (self.parcels)();
        let mut all = self.bringing.work(tell, |go| parcels.compare(parcel, &here, go))?;
        if restore {
            // Nobody took them away one by one: the whole folder is gone.
            let gone = |d: &&mut Difference| d.here.is_none() && d.there.is_some();
            for one in all.iter_mut().filter(gone) {
                (one.since, one.take) = (Since::NewerThere, Some(Take::There));
            }
        }
        let common = match project {
            Some(_) => Some(parcels.common(parcel, &here, &all)?),
            None => None,
        };
        let strangers = common.is_some_and(|common| common.are_strangers());
        if strangers {
            // „The same one“ may have been a mistake: what is foreign comes only by his own press.
            all.iter_mut().filter(|d| d.there.is_some()).for_each(|d| d.take = None);
        }
        let view = View {
            project: project
                .as_ref()
                .map(|(number, _, name)| Named { number: *number, name: name.clone() }),
            folder: folder.display().to_string(),
            files: parcel.files(),
            sessions: parcel.about.project.sessions.len(),
            differences: match project {
                Some(_) => all.iter().map(Line::from).collect(),
                None => vec![],
            },
            accounts: unknown,
            common,
            strangers,
            keeps_texts,
        };
        let project = project.map(|(number, rows, _)| (number, rows));
        bringing.compared = Some(Compared { _held: held, folder, project, all });
        Ok(Some(view))
    }

    /// `takes`: what he chose for each difference, in their order; for a new project it is empty.
    pub fn bring(&self, takes: Vec<Option<Take>>, accounts: Vec<Given>, tell: Tell) -> Done<Told> {
        let mut bringing = self.bringing.state();
        // Out of the place that outlives a work which breaks: its project is let go then too.
        let mut compared = bringing.compared.take().ok_or_else(nothing)?;
        let parcel = bringing.parcel.as_ref().ok_or_else(nothing)?;
        match self.bring_compared(parcel, &mut compared, takes, accounts, tell) {
            Ok(brought) => {
                *bringing = Bringing::default();
                drop(compared);
                Ok(self.finished(brought))
            }
            Err(why) => {
                bringing.compared = Some(compared);
                Err(why)
            }
        }
    }

    fn bring_compared(
        &self,
        parcel: &Parcel,
        compared: &mut Compared,
        takes: Vec<Option<Take>>,
        accounts: Vec<Given>,
        tell: Tell,
    ) -> Done<Brought> {
        if compared.project.is_some() {
            if takes.len() != compared.all.len() {
                return Err(nothing());
            }
            compared.all.iter_mut().zip(takes).for_each(|(one, take)| one.take = take);
        }
        let all = self.host.accounts()?;
        let given = |one: Given| {
            let good = |id: &String| all.offered(&one.program).any(|k| k.id == *id);
            let is_good = one.id.as_ref().is_none_or(good);
            let account = Account { program: one.program, name: one.name, other: None };
            if is_good { Ok((account, one.id)) } else { Err(Refused::NoAccount(account)) }
        };
        let accounts = accounts.into_iter().map(given).collect::<Result<Vec<_>, _>>()?;
        if let Some((number, _)) = &compared.project {
            self.is_free(*number)?;
        }
        let here = Here {
            folder: compared.folder.clone(),
            project: compared.project.as_ref().map(|(number, rows)| (*number, rows)),
            emails: all.emails,
            accounts: all.known,
            keeps_texts: self.host.keeps_texts(),
            records: self.homes_for(parcel)?,
            running: None,
        };
        let parcels = (self.parcels)();
        let mut rows = Database(&*self.host);
        let brought = self
            .bringing
            .work(tell, |go| parcels.bring(parcel, &here, &compared.all, &accounts, &mut rows, go));
        Ok(brought?)
    }

    /// Only a file that has records of Claude Code asks for its folders.
    fn homes_for(&self, parcel: &Parcel) -> Done<Homes> {
        Ok(if parcel.records() > 0 { self.host.homes()? } else { vec![] })
    }

    /// Whether the project can change now: no session runs in it, and it is not being saved.
    fn is_free(&self, project: i64) -> Done<()> {
        if let Some(name) = self.host.running(project) {
            return Err(Refused::SessionWorks(name).into());
        }
        if self.saves.load(Ordering::Relaxed) == project {
            return Err(no(
                "saving",
                text(
                    "Този проект още се запазва. Изчакай го и опитай пак.",
                    "This project is still being saved. Wait for it and try again.",
                ),
            ));
        }
        Ok(())
    }

    /// Whether a new project may come into this folder.
    fn may_take(&self, folder: &Path, has_files: bool) -> Done<()> {
        if folder.canonicalize()?.parent().is_none() {
            return Err(no(
                "disk",
                text(
                    "Това е целият диск, а не папка в него. Избери папка, или направи нова в прозореца за избор.",
                    "This is the whole disk, not a folder on it. Choose a folder, or make a new one in the window that opens.",
                ),
            ));
        }
        let parcels = (self.parcels)();
        // Also a folder that holds it: with the project all of it would go into the next file.
        if is_in(folder, parcels.data()) || is_in(parcels.data(), folder) {
            return Err(no(
                "ownData",
                text(
                    concat!("Тук ", name!(), " пази своите данни. Избери друга папка."),
                    "The app keeps its own data here. Choose another folder.",
                ),
            ));
        }
        let own = |one: &Listed| one.folder == folder || same_place(&one.folder, folder);
        if let Some(one) = self.host.projects()?.into_iter().find(own) {
            let project = Some(Named { number: one.number, name: one.name.clone() });
            let words = say!(
                "Тази папка е на проекта „{}“, който е в списъка.",
                "This folder belongs to the project “{}”, which is in the list.",
                one.name
            );
            return Err(Trouble { kind: "taken", words, project });
        }
        if has_files && std::fs::read_dir(folder)?.next().is_some() {
            return Err(no(
                "notEmpty",
                text(
                    "Папката не е празна. Избери празна, или направи нова в прозореца за избор.",
                    "The folder is not empty. Choose an empty one, or make a new one in the window that opens.",
                ),
            ));
        }
        Ok(())
    }

    fn finished(&self, brought: Brought) -> Told {
        let Brought {
            project,
            files,
            sessions,
            histories,
            drafts,
            removed,
            replaced,
            texts,
            stayed,
            records,
            without,
        } = brought;
        let name = self.listed(project).map(|one| one.name).unwrap_or_default();
        let keep = |place: &Mutex<Option<PathBuf>>, path: Option<PathBuf>| {
            let told = path.as_deref().map(last);
            *lock(place) = path;
            told
        };
        let (replaced, texts) = (keep(&self.replaced, replaced), keep(&self.texts, texts));
        Told::Finished {
            project,
            name,
            files,
            sessions,
            histories,
            drafts,
            removed,
            replaced,
            texts,
            stayed,
            records,
            without,
        }
    }

    // ------------------------------------------------------------------------ after a sudden end

    /// **Before the projects are shown.** Finishes or undoes what was cut, the first time that it is
    /// asked; after that it says the same until [`ParcelDesk::heard`]. The page that asks is a new
    /// one: what an earlier one had begun is stopped first.
    pub fn resumed(&self) -> Told {
        self.close(Work::Save);
        self.close(Work::Bring);
        let mut resumed = lock(&self.resumed);
        resumed.get_or_insert_with(|| self.resume()).clone()
    }

    pub fn resume_again(&self) -> Told {
        let mut resumed = lock(&self.resumed);
        resumed.insert(self.resume()).clone()
    }

    /// He has read it.
    pub fn heard(&self) {
        *lock(&self.resumed) = Some(Told::Nothing);
    }

    /// Gives up a bringing whose folder he removed himself.
    pub fn forget(&self) -> Done<()> {
        (self.parcels)().forget()?;
        self.heard();
        Ok(())
    }

    fn resume(&self) -> Told {
        let parcels = (self.parcels)();
        match parcels.resume(&mut Database(&*self.host)) {
            Ok(Resumed::Nothing) => Told::Nothing,
            Ok(Resumed::Undone(name)) => Told::Undone { name },
            Ok(Resumed::Finished(brought)) => self.finished(brought),
            Err(Refused::NoFolder) => match parcels.waits() {
                Ok(Some((name, folder))) => {
                    Told::Away { name, folder: folder.display().to_string() }
                }
                _ => Told::Refused { words: Refused::NoFolder.to_string() },
            },
            Err(why) => Told::Refused { words: why.to_string() },
        }
    }

    // ------------------------------------------------------------------------ both

    /// The drafts of a project, and which of them go into its file.
    pub fn drafts_go(&self, project: i64) -> Done<Vec<Drafted>> {
        Ok((self.parcels)().drafts_go(project)?)
    }

    /// Whether something was replaced some earlier time and is still kept.
    pub fn replaced_before(&self) -> bool {
        (self.parcels)().replaced_before().is_some()
    }

    pub fn show(&self, what: Shown) -> Done<()> {
        let path = match what {
            Shown::Saved => lock(&self.saved).clone(),
            Shown::Replaced => lock(&self.replaced).clone(),
            Shown::Texts => lock(&self.texts).clone(),
            Shown::Before => (self.parcels)().replaced_before(),
        };
        let path = path.ok_or_else(nothing)?;
        if !path.exists() {
            return Err(no("other", text("Файлът вече не е там.", "The file is no longer there.")));
        }
        Ok(self.dialogs.show(&path)?)
    }

    pub fn stop(&self, work: Work) {
        match work {
            Work::Save => self.saving.stop.store(true, Ordering::Relaxed),
            Work::Bring => self.bringing.stop.store(true, Ordering::Relaxed),
        }
    }

    /// The program ends. A file that is not whole goes, if its disk answers in this time; what is
    /// left of a bringing is finished or undone at the next start. And the password does not stay in
    /// the clipboard.
    pub fn leave(&self, most: Duration) {
        self.forget_copied();
        let until = Instant::now() + most;
        self.saving.leave(until);
        self.bringing.leave(until);
    }

    /// The page is closed: a work that goes on is stopped, and nothing of it is kept here.
    pub fn close(&self, work: Work) {
        match work {
            Work::Save => self.saving.close(),
            Work::Bring => self.bringing.close(),
        }
    }
}

fn lock<T>(place: &Mutex<T>) -> MutexGuard<'_, T> {
    place.lock().unwrap_or_else(PoisonError::into_inner)
}

fn last(path: &Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()
}

fn same_place(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// Whether this new file would lie in the folder.
fn lies_in(file: &Path, folder: &Path) -> bool {
    file.parent().is_some_and(|place| is_in(place, folder))
}

/// Whether the first one is the second, or lies in it.
fn is_in(inner: &Path, outer: &Path) -> bool {
    matches!((inner.canonicalize(), outer.canonicalize()), (Ok(a), Ok(b)) if a.starts_with(&b))
}
