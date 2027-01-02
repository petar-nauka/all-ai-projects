//! What the page may know and do. Nothing here knows of Tauri.

use desk_secrets::{
    Change, Clipboard, Copier, Entry, For, Hidden, LONGEST_NAME, LONGEST_NOTE, Project,
    SHORTEST_PASSWORD, STAYS, SecretError, State, Store,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Why something was not done. What a command refuses, it refuses with this.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Trouble {
    pub kind: &'static str,
    /// What Windows said, how many seconds to wait, or the number of the secret. Without a name and
    /// without a value.
    pub more: String,
}

impl Trouble {
    fn of(kind: &'static str) -> Self {
        Self { kind, more: String::new() }
    }
}

impl From<SecretError> for Trouble {
    fn from(e: SecretError) -> Self {
        let kind = match &e {
            SecretError::NoName => "noName",
            SecretError::LongName => "longName",
            SecretError::BadNote => "badNote",
            SecretError::LongNote => "longNote",
            SecretError::ValueInNote => "valueInNote",
            SecretError::NameTaken => "nameTaken",
            SecretError::NoValue => "noValue",
            SecretError::LongValue => "longValue",
            SecretError::BadValue => "badValue",
            SecretError::NoSecret => "noSecret",
            SecretError::NotOpened => "notOpened",
            SecretError::Damaged => "damaged",
            SecretError::Newer => "newer",
            SecretError::Opens => "opens",
            SecretError::Locked => "locked",
            SecretError::WrongPassword => "wrongPassword",
            SecretError::Wait(_) => "wait",
            SecretError::ShortPassword => "shortPassword",
            SecretError::PasswordsDiffer => "passwordsDiffer",
            SecretError::HasLock => "hasLock",
            SecretError::NoLock => "noLock",
            SecretError::HelloUnfit => "helloUnfit",
            SecretError::HelloCancelled => "helloCancelled",
            SecretError::HelloRefused(_) => "helloRefused",
            SecretError::Altered(_) => "altered",
            SecretError::Busy => "busy",
            SecretError::Disk(_) => "disk",
            SecretError::Windows(_) => "windows",
        };
        let more = match e {
            SecretError::Disk(e) => e.to_string(),
            SecretError::HelloRefused(0) => String::new(),
            SecretError::Windows(code) | SecretError::HelloRefused(code) => format!("{code:#010x}"),
            // In whole seconds, and never fewer than are left.
            SecretError::Wait(left) => left.as_millis().div_ceil(1000).to_string(),
            SecretError::Altered(number) => number.to_string(),
            _ => String::new(),
        };
        Self { kind, more }
    }
}

type Done<T> = Result<T, Trouble>;

/// A project as the window knows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Known {
    pub number: i64,
    pub name: String,
    pub folder: String,
}

/// A project that a secret is for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tick {
    pub number: i64,
    pub folder: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub number: i64,
    pub name: String,
    /// What the sessions are told of it. No secrets.
    pub address: String,
    pub note: String,
    /// For every project, those that come later too. Then there are no ticks.
    pub all: bool,
    pub projects: Vec<Tick>,
    pub ask: bool,
    pub changed: u64,
    pub value_since: u64,
    /// The accounts that are paid with it, by their names in the window: without it they stop.
    pub accounts: Vec<String>,
}

/// All that the page is told without a press on a button. There is no value in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    pub secrets: Vec<Row>,
    pub projects: Vec<Known>,
    pub longest_name: usize,
    pub longest_note: usize,
    pub lock: Lock,
    /// False: it stays open when Windows is locked or the computer sleeps, and he is told so.
    pub with_windows: bool,
    /// Windows Hello opens it beside the password.
    pub hello: bool,
    pub shortest_password: usize,
}

/// Whether the values can be read now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "state")]
pub enum Lock {
    Off,
    /// `stays`: so many keys are used by sessions after the lock too.
    Locked {
        stays: usize,
    },
    Open {
        stays: usize,
    },
}

/// For another lock. Without `new` it is switched off, and without `old` there was none.
#[derive(Deserialize)]
pub struct Passwords {
    pub old: Option<String>,
    pub new: Option<String>,
    pub again: Option<String>,
    /// In place of `old`: he has forgotten it, and Windows Hello opens the lock.
    #[serde(default)]
    pub hello: bool,
}

/// What stands in the form. Without a value the old one stays.
#[derive(Deserialize)]
pub struct Draft {
    pub name: String,
    pub address: String,
    pub note: String,
    pub value: Option<String>,
    /// Said by itself: no list of ticks can mean it.
    pub all: bool,
    pub projects: Vec<Tick>,
    pub ask: bool,
}

/// A copy that waits for its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Waits {
    pub number: i64,
    /// In milliseconds.
    pub left: u64,
    pub late: bool,
}

type Projects = Box<dyn Fn() -> Vec<Known> + Send + Sync>;
type Changed = Box<dyn Fn() + Send + Sync>;
type Staying = Box<dyn Fn() -> BTreeSet<i64> + Send + Sync>;
type Accounts = Box<dyn Fn(i64) -> Vec<String> + Send + Sync>;

/// One for the whole program.
pub struct SecretsDesk {
    store: Store,
    copier: Copier,
    projects: Projects,
    changed: Option<Changed>,
    accounts: Option<Accounts>,
    staying: Option<Staying>,
    hearing: Option<fn() -> bool>,
}

impl SecretsDesk {
    /// `store` stands in the data folder of the program, where its database is. It is a clone of the one
    /// that the sessions have: one lock is for all. `projects` is asked at each look, so a new project
    /// needs no word to this.
    pub fn new(
        store: Store,
        clipboard: impl Clipboard,
        projects: impl Fn() -> Vec<Known> + Send + Sync + 'static,
    ) -> Self {
        let copier = Copier::new(clipboard, STAYS);
        Self {
            store,
            copier,
            projects: Box::new(projects),
            changed: None,
            accounts: None,
            staying: None,
            hearing: None,
        }
    }

    /// `changed` is called after a secret was changed or removed, before the page hears that it is
    /// done: what the sessions were allowed may have to end.
    pub fn telling(self, changed: impl Fn() + Send + Sync + 'static) -> Self {
        Self { changed: Some(Box::new(changed)), ..self }
    }

    /// `accounts` gives the accounts that are paid with the secret of this number.
    pub fn paying(self, accounts: impl Fn(i64) -> Vec<String> + Send + Sync + 'static) -> Self {
        Self { accounts: Some(Box::new(accounts)), ..self }
    }

    /// `staying` gives the secrets that sessions go on using after the lock.
    pub fn staying(self, staying: impl Fn() -> BTreeSet<i64> + Send + Sync + 'static) -> Self {
        Self { staying: Some(Box::new(staying)), ..self }
    }

    /// `hearing` says whether the window hears that Windows is locked and that the computer sleeps.
    pub fn hearing(self, hearing: fn() -> bool) -> Self {
        Self { hearing: Some(hearing), ..self }
    }

    fn tell(&self) {
        if let Some(changed) = &self.changed {
            changed();
        }
    }

    pub fn list(&self) -> Done<Page> {
        let of = |number| self.accounts.as_ref().map(|of| of(number)).unwrap_or_default();
        let all = self.store.list()?.into_iter();
        let secrets = all.map(|e| Row { accounts: of(e.number), ..row(e) }).collect();
        Ok(Page {
            secrets,
            projects: (self.projects)(),
            longest_name: LONGEST_NAME,
            longest_note: LONGEST_NOTE,
            lock: self.lock()?,
            with_windows: self.hearing.is_none_or(|hears| hears()),
            hello: self.store.has_hello()?,
            shortest_password: SHORTEST_PASSWORD,
        })
    }

    fn lock(&self) -> Done<Lock> {
        let stays = || self.staying.as_ref().map(|all| all().len()).unwrap_or_default();
        Ok(match self.store.state()? {
            State::Off => Lock::Off,
            State::Locked => Lock::Locked { stays: stays() },
            State::Open => Lock::Open { stays: stays() },
        })
    }

    pub fn unlock(&self, password: String) -> Done<()> {
        Ok(self.store.unlock(&Hidden::new(password))?)
    }

    /// It waits for him.
    pub fn unlock_by_hello(&self) -> Done<()> {
        Ok(self.store.unlock_by_hello()?)
    }

    /// With a password it is switched on, and without one it goes.
    pub fn set_hello(&self, password: Option<String>) -> Done<()> {
        match password.map(Hidden::new) {
            Some(password) => self.store.set_hello(&password)?,
            None => self.store.remove_hello()?,
        }
        Ok(())
    }

    /// „Заключи сега“. Also for the window, when Windows is locked or the computer goes to sleep: it is
    /// back at once. A copy that waits for its end does not outlive it.
    pub fn lock_now(&self) {
        self.store.lock_now();
        self.copier.end_now();
    }

    /// Switches the lock on or off, or puts another password. After the first and the last they are
    /// locked. Any trouble leaves all as it was.
    pub fn lock_anew(&self, passwords: Passwords) -> Done<()> {
        // First, so that each is wiped whatever happens below.
        let Passwords { old, new, again, hello } = passwords;
        let [old, new, again] = [old, new, again].map(|one| one.map(Hidden::new));
        let again = again.unwrap_or_else(|| Hidden::new(String::new()));
        match (old, new) {
            (_, Some(new)) if hello => self.store.change_password_by_hello(&new, &again)?,
            (None, Some(new)) => self.store.set_password(&new, &again)?,
            (Some(old), Some(new)) => self.store.change_password(&old, &new, &again)?,
            (Some(old), None) => self.store.remove_password(&old)?,
            (None, None) => return Err(SecretError::WrongPassword.into()),
        }
        Ok(())
    }

    /// Gives the new name of the file whose password is forgotten.
    pub fn put_locked_aside(&self) -> Done<String> {
        let name = self.store.put_locked_aside()?;
        // What it allowed to a session goes with it.
        self.tell();
        Ok(name)
    }

    pub fn keep(&self, number: Option<i64>, draft: Draft) -> Done<i64> {
        // First, so that whatever is refused below it is wiped.
        let value = draft.value.map(Hidden::new);
        let projects =
            if draft.all { For::All } else { For::Chosen(self.allowed(number, draft.projects)?) };
        match number {
            None => {
                let value = value.ok_or(SecretError::NoValue)?;
                let Draft { name, address, note, ask, .. } = draft;
                Ok(self.store.add_told(&name, (&address, &note), &value, projects, ask)?)
            }
            Some(number) => {
                let (name, ask) = (Some(draft.name), Some(draft.ask));
                let (address, note) = (Some(draft.address), Some(draft.note));
                let projects = Some(projects);
                let change = Change { name, address, note, value, projects, ask };
                self.store.change(number, change)?;
                self.tell();
                Ok(number)
            }
        }
    }

    pub fn remove(&self, number: i64) -> Done<()> {
        self.store.remove(number)?;
        self.tell();
        Ok(())
    }

    pub fn show(&self, number: i64) -> Done<String> {
        Ok(self.store.value(number)?.expose().to_owned())
    }

    pub fn copy(&self, number: i64) -> Done<()> {
        let value = self.store.value(number)?;
        self.copier.copy(number, value).map(drop).map_err(of_the_clipboard)
    }

    pub fn copied(&self) -> Option<Waits> {
        let holds = self.copier.holds()?;
        let left = holds.left.as_millis() as u64;
        Some(Waits { number: holds.number, left, late: holds.late })
    }

    pub fn clear(&self) -> Done<()> {
        self.copier.clear().map_err(of_the_clipboard)
    }

    /// Gives the new name of the old file.
    pub fn put_aside(&self) -> Done<String> {
        Ok(self.store.put_aside()?)
    }

    /// Only projects of the window, and those that the secret is for already: one that is gone
    /// stays until its tick is taken off.
    fn allowed(&self, number: Option<i64>, ticks: Vec<Tick>) -> Done<Vec<Project>> {
        let known = (self.projects)();
        let secrets = if number.is_some() { self.store.list()? } else { Vec::new() };
        let had = secrets.iter().find(|s| Some(s.number) == number);
        let had = had.and_then(|s| match &s.projects {
            For::Chosen(some) => Some(some),
            For::All => None,
        });
        let mut all = Vec::<Project>::new();
        for Tick { number, folder } in ticks {
            let project = Project { number, folder };
            let here = known.iter().any(|k| k.number == number && k.folder == project.folder);
            if !here && !had.is_some_and(|had| had.contains(&project)) {
                return Err(Trouble::of("noProject"));
            }
            if !all.contains(&project) {
                all.push(project);
            }
        }
        Ok(all)
    }
}

/// It is not the file that is busy or refused then.
fn of_the_clipboard(e: SecretError) -> Trouble {
    match e {
        SecretError::Busy => Trouble::of("clipboardBusy"),
        e => Trouble { kind: "clipboard", ..e.into() },
    }
}

fn row(e: Entry) -> Row {
    let tick = |p: Project| Tick { number: p.number, folder: p.folder };
    let (all, projects) = match e.projects {
        For::All => (true, Vec::new()),
        For::Chosen(some) => (false, some),
    };
    Row {
        number: e.number,
        name: e.name,
        address: e.address,
        note: e.note,
        all,
        projects: projects.into_iter().map(tick).collect(),
        ask: e.ask,
        changed: e.changed,
        value_since: e.value_since,
        accounts: Vec::new(),
    }
}
