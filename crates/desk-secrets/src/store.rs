//! The file of the secrets. Around all of it lies one seal, so that not even the names can be read
//! from the file; each value has a second one of its own, so that a list opens no value. With a lock
//! that second one is made with a key that only his password gives.
use crate::SecretError;
use crate::aead;
use crate::digits::{bytes, digits};
use crate::hello::{HelloLock, Signer};
use crate::hidden::Hidden;
use crate::opened::Opened;
use crate::password::{Cost, PasswordLock, chosen, typed};
use crate::sealed::{seal, unseal};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION};

const FILE: &str = "secrets.desk";
/// The next file until it is whole.
const NEXT: &str = "secrets.desk.new";
/// Held open by the one who writes. It is empty.
const LOCK: &str = "secrets.lock";
/// The file begins with this and a number, in clear.
const MARK: &str = "project-desk-secrets ";
/// Without a lock: as 0.3.0 and 0.4.0 write and read it.
const PLAIN: u32 = 1;
/// With one. Those two say that a newer program wrote it, and leave it alone.
const LOCKED: u32 = 2;
const PURPOSE: &str = "Project Desk, the file of the secrets";
/// How long another program may hold the file.
const PATIENCE: Duration = Duration::from_secs(5);

/// In signs.
pub const LONGEST_NAME: usize = 80;
/// In signs, as the name. Of the address and of the note, each.
pub const LONGEST_NOTE: usize = 200;
/// A shorter value may stand in a note by chance.
const SHORTEST_SEEN: usize = 8;
/// In bytes. A file with a key fits.
pub const LONGEST_VALUE: usize = 64 * 1024;

/// A project by its number and its folder: both must be the same. The numbers belong to a database
/// that can be begun anew, and then number 1 is another project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub number: i64,
    pub folder: String,
}

/// "For all" as it stands in the file: one entry in the list of the projects that can be none. The
/// numbers of the database begin with 1, and Windows allows no such folder. So 0.3.0, which knows
/// only projects, gives the key to nobody, and he can take the tick off there; a field of its own
/// would outlast the projects that he chooses there, and open the key to all again.
const ALL: (i64, &str) = (0, "всички проекти *");

fn is_all(project: &Project) -> bool {
    (project.number, project.folder.as_str()) == ALL
}

/// For which projects a secret is: whose sessions may ask for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum For {
    /// Only these. With an empty list nobody asks.
    Chosen(Vec<Project>),
    /// Every project, those that come later too.
    All,
}

impl From<Vec<Project>> for For {
    fn from(projects: Vec<Project>) -> Self {
        Self::Chosen(projects)
    }
}

impl For {
    /// Only alone it means all. Beside it an older program has put projects that he chose there, and
    /// then the key is for those.
    fn read(kept: &[Project]) -> Self {
        match kept {
            [one] if is_all(one) => Self::All,
            some => Self::Chosen(some.iter().filter(|p| !is_all(p)).cloned().collect()),
        }
    }

    /// Whoever names that entry as a project does not get all by it.
    fn written(self) -> Vec<Project> {
        match self {
            Self::All => vec![Project { number: ALL.0, folder: ALL.1.into() }],
            Self::Chosen(some) => some.into_iter().filter(|p| !is_all(p)).collect(),
        }
    }
}

/// What a list tells of a secret. The value is not here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Its own for ever: a number is not given again after a removal.
    pub number: i64,
    pub name: String,
    /// Of the server that takes it, and what it is for, in his words: each session of its projects is
    /// told both. They are no secret, and the lock does not prove them: 0.6.1 keeps them, but would lose
    /// the value if that hung on them. Nothing holds the value to this address.
    pub address: String,
    pub note: String,
    pub projects: For,
    /// The user wants to be asked at each use, and not once in a session.
    pub ask: bool,
    /// The last change of anything, in milliseconds since 1970.
    pub changed: u64,
    /// Since when it has this value.
    pub value_since: u64,
}

impl Entry {
    pub fn is_for(&self, project: &Project) -> bool {
        match &self.projects {
            For::All => true,
            For::Chosen(some) => some.contains(project),
        }
    }
}

/// What is to be another. What is `None` stays.
#[derive(Debug, Default)]
pub struct Change {
    pub name: Option<String>,
    pub address: Option<String>,
    pub note: Option<String>,
    pub value: Option<Hidden>,
    pub projects: Option<For>,
    pub ask: Option<bool>,
}

/// Whether the values can be read now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// There is no lock.
    Off,
    Locked,
    /// Until somebody locks, or the program ends.
    Open,
}

#[derive(Clone, Serialize, Deserialize)]
struct Kept {
    next: i64,
    secrets: Vec<Secret>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lock: Option<PasswordLock>,
    /// What a later version of the program may add is not lost by this one.
    #[serde(flatten)]
    more: Map<String, Value>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Secret {
    number: i64,
    name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    address: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    note: String,
    /// Sealed, or with a lock closed under the key of the file, in hexadecimal digits.
    value: String,
    /// As [`For::written`] gives them.
    projects: Vec<Project>,
    ask: bool,
    changed: u64,
    value_since: u64,
    #[serde(flatten)]
    more: Map<String, Value>,
}

/// The secrets of one folder. Each call reads the file. Only the key of an open lock is kept in
/// memory, and all clones of a store have one together: a program makes one and clones it.
#[derive(Debug, Clone)]
pub struct Store {
    folder: PathBuf,
    cost: Cost,
    opened: Arc<Opened>,
    signer: Option<Arc<dyn Signer>>,
}

impl Store {
    /// Nothing is made or read before the first call.
    pub fn at(folder: &Path) -> Self {
        Self { folder: folder.to_owned(), cost: Cost::USUAL, opened: Arc::default(), signer: None }
    }

    /// For the next password that is set here. The tests take a small one.
    pub fn with_cost(self, cost: Cost) -> Self {
        Self { cost, ..self }
    }

    /// Who asks him for Windows Hello. Without one the password is the only way.
    pub fn with_hello(self, signer: Arc<dyn Signer>) -> Self {
        Self { signer: Some(signer), ..self }
    }

    /// In the order in which they were added. A lock does not hide it: then what stands here is not
    /// proved before the value is asked for.
    pub fn list(&self) -> Result<Vec<Entry>, SecretError> {
        Ok(self.read()?.secrets.iter().map(entry).collect())
    }

    /// The one way for a value to come out.
    pub fn value(&self, number: i64) -> Result<Hidden, SecretError> {
        let kept = self.read()?;
        let key = self.key(&kept)?;
        let secret = kept.secrets.iter().find(|s| s.number == number);
        shown(secret.ok_or(SecretError::NoSecret)?, key.as_ref())
    }

    /// Gives its number.
    pub fn add(
        &self,
        name: &str,
        value: &Hidden,
        projects: impl Into<For>,
        ask: bool,
    ) -> Result<i64, SecretError> {
        self.add_told(name, ("", ""), value, projects, ask)
    }

    /// The same, with the address and the note that sessions are told.
    pub fn add_told(
        &self,
        name: &str,
        (address, note): (&str, &str),
        value: &Hidden,
        projects: impl Into<For>,
        ask: bool,
    ) -> Result<i64, SecretError> {
        let (name, _) = (usable(name)?, keepable(value)?);
        let (address, note) = (sayable(address)?, sayable(note)?);
        [name, address, note].iter().try_for_each(|text| holds_no(text, value))?;
        let projects = projects.into().written();
        self.write(|kept, key| {
            free(kept, name, None)?;
            let (number, now) = (kept.next, now());
            kept.next += 1;
            let mut secret = Secret {
                number,
                name: name.into(),
                address: address.into(),
                note: note.into(),
                value: String::new(),
                projects,
                ask,
                changed: now,
                value_since: now,
                more: Map::new(),
            };
            secret.value = hid(&secret, key, value)?;
            kept.secrets.push(secret);
            Ok(number)
        })
    }

    pub fn change(&self, number: i64, change: Change) -> Result<Entry, SecretError> {
        let name = change.name.as_deref().map(usable).transpose()?;
        let address = change.address.as_deref().map(sayable).transpose()?;
        let note = change.note.as_deref().map(sayable).transpose()?;
        change.value.as_ref().map(keepable).transpose()?;
        let anew = change.value.is_some() && change.projects.is_some() && change.ask.is_some();
        self.write(|kept, key| {
            if let Some(name) = name {
                free(kept, name, Some(number))?;
            }
            let secret = kept.secrets.iter_mut().find(|s| s.number == number);
            let secret = secret.ok_or(SecretError::NoSecret)?;
            // What stays must be what he has set, or a change of the one would make the other good
            // that somebody else has put there. Only what is given whole takes its place unseen.
            let before = match key {
                Some(_) if !(anew && name.is_some()) => Some(shown(secret, key)?),
                _ => None,
            };
            // A value that does not open now is no reason to keep a note from him.
            let now_kept = match &change.value {
                None if name.is_some() || note.is_some() || address.is_some() => {
                    shown(secret, key).ok()
                }
                _ => None,
            };
            if let Some(value) = change.value.as_ref().or(now_kept.as_ref()) {
                holds_no(name.unwrap_or(&secret.name), value)?;
                holds_no(address.unwrap_or(&secret.address), value)?;
                holds_no(note.unwrap_or(&secret.note), value)?;
            }
            secret.changed = now();
            if let Some(address) = address {
                secret.address = address.into();
            }
            if let Some(note) = note {
                secret.note = note.into();
            }
            if let Some(name) = name {
                secret.name = name.into();
            }
            if let Some(projects) = change.projects {
                secret.projects = projects.written();
            }
            secret.ask = change.ask.unwrap_or(secret.ask);
            // Last: with a lock the value is bound to all of the above.
            if let Some(value) = change.value.as_ref().or(before.as_ref()) {
                secret.value = hid(secret, key, value)?;
            }
            if change.value.is_some() {
                secret.value_since = secret.changed;
            }
            Ok(entry(secret))
        })
    }

    /// The file is written anew without it, so its value is not in the file any more.
    pub fn remove(&self, number: i64) -> Result<(), SecretError> {
        self.write(|kept, _| {
            let before = kept.secrets.len();
            kept.secrets.retain(|s| s.number != number);
            if kept.secrets.len() == before { Err(SecretError::NoSecret) } else { Ok(()) }
        })
    }

    /// Gives a file that does not open another name, beside the old one, so that a new one can be
    /// begun. A file that opens, and one of a newer version, is not touched. Gives the new name.
    pub fn put_aside(&self) -> Result<String, SecretError> {
        let _held = self.hold()?;
        match self.read() {
            Err(SecretError::Damaged | SecretError::NotOpened) => {}
            Err(other) => return Err(other),
            Ok(_) => return Err(SecretError::Opens),
        }
        self.renamed("not-opened")
    }

    /// The same for a file whose password is forgotten: its keys are lost, unless he remembers it.
    pub fn put_locked_aside(&self) -> Result<String, SecretError> {
        let _held = self.hold()?;
        if self.read()?.lock.is_none() {
            return Err(SecretError::NoLock);
        }
        let name = self.renamed("locked")?;
        self.lock_now();
        Ok(name)
    }

    fn renamed(&self, why: &str) -> Result<String, SecretError> {
        for n in 1.. {
            let name = format!("secrets.{why}-{n}.desk");
            let to = self.folder.join(&name);
            if fs::symlink_metadata(&to).is_err_and(|e| e.kind() == io::ErrorKind::NotFound) {
                patient(|| fs::rename(self.folder.join(FILE), &to))?;
                return Ok(name);
            }
        }
        unreachable!("there is always a next number")
    }

    pub fn state(&self) -> Result<State, SecretError> {
        let Some(lock) = self.read()?.lock else { return Ok(State::Off) };
        Ok(if self.opened.is_open(&lock.key) { State::Open } else { State::Locked })
    }

    /// Whether the key of an open lock is in memory. It reads no file, so it does not wait for anybody.
    pub fn holds_key(&self) -> bool {
        self.opened.holds_key()
    }

    /// Opens the lock for this store and its clones, until [`Store::lock_now`]. It takes a while on
    /// purpose.
    pub fn unlock(&self, password: &Hidden) -> Result<(), SecretError> {
        let turn = self.opened.turn();
        let lock = self.read()?.lock.ok_or(SecretError::NoLock)?;
        let key = self.tried(&lock, password)?;
        let open = self.opened.open(turn, &lock.key, &key)?;
        if open { Ok(()) } else { Err(SecretError::Locked) }
    }

    /// Whether Windows Hello opens it too.
    pub fn has_hello(&self) -> Result<bool, SecretError> {
        Ok(self.read()?.lock.is_some_and(|lock| lock.hello.is_some()))
    }

    /// As [`Store::unlock`]. It waits for him, however long he takes.
    pub fn unlock_by_hello(&self) -> Result<(), SecretError> {
        let turn = self.opened.turn();
        let lock = self.read()?.lock.ok_or(SecretError::NoLock)?;
        let key = self.by_hello(&lock)?;
        let open = self.opened.open(turn, &lock.key, &key)?;
        if open { Ok(()) } else { Err(SecretError::Locked) }
    }

    /// Lets Windows Hello open it beside the password, which it asks for: an open lock is not enough.
    /// It is proved before it stands in the file.
    pub fn set_hello(&self, password: &Hidden) -> Result<(), SecretError> {
        let signer = self.signer.as_deref().ok_or(SecretError::HelloUnfit)?;
        let lock = self.read()?.lock.ok_or(SecretError::NoLock)?;
        // The file is not held while he is asked.
        let hello = HelloLock::new(signer, &self.tried(&lock, password)?)?;
        let name = hello.name.clone();
        let before =
            self.put_hello(&lock.key, Some(hello)).inspect_err(|_| signer.forget(&name))?;
        if let Some(before) = before {
            signer.forget(&before.name);
        }
        Ok(())
    }

    /// Needs no password: it opens nothing.
    pub fn remove_hello(&self) -> Result<(), SecretError> {
        let lock = self.read()?.lock.ok_or(SecretError::NoLock)?;
        self.forget(self.put_hello(&lock.key, None)?);
        Ok(())
    }

    /// Gives what stood there before. `of`: the lock that the caller has seen.
    fn put_hello(&self, of: &str, to: Option<HelloLock>) -> Result<Option<HelloLock>, SecretError> {
        let _held = self.hold()?;
        let mut kept = self.read()?;
        let lock = kept.lock.as_mut().filter(|lock| lock.key == of).ok_or(SecretError::Busy)?;
        let before = std::mem::replace(&mut lock.hello, to);
        self.save(&kept, |_| Ok(()))?;
        Ok(before)
    }

    fn by_hello(&self, lock: &PasswordLock) -> Result<Hidden, SecretError> {
        let hello = lock.hello.as_ref().ok_or(SecretError::HelloUnfit)?;
        hello.open(self.signer.as_deref().ok_or(SecretError::HelloUnfit)?)
    }

    fn forget(&self, hello: Option<HelloLock>) {
        if let (Some(signer), Some(hello)) = (&self.signer, hello) {
            signer.forget(&hello.name);
        }
    }

    /// Lets the key go. Without a lock it does nothing.
    pub fn lock_now(&self) {
        self.opened.shut();
    }

    /// Switches the lock on. It is locked after that. Any trouble leaves the file as it was.
    pub fn set_password(&self, new: &Hidden, again: &Hidden) -> Result<(), SecretError> {
        self.lock_anew(None, Some((new, again)))
    }

    /// Another password, and another key under it: an old copy of the file with the old password says
    /// nothing of what comes later. It is locked after that.
    pub fn change_password(
        &self,
        old: &Hidden,
        new: &Hidden,
        again: &Hidden,
    ) -> Result<(), SecretError> {
        self.lock_anew(Some(Old::Password(old)), Some((new, again)))
    }

    /// The same for a password that he has forgotten, while Windows Hello still opens it. It has to be
    /// switched on again after that, as after each new password.
    pub fn change_password_by_hello(
        &self,
        new: &Hidden,
        again: &Hidden,
    ) -> Result<(), SecretError> {
        // Before he is asked for anything.
        chosen(new, again)?;
        let lock = self.read()?.lock.ok_or(SecretError::NoLock)?;
        let key = self.by_hello(&lock)?;
        self.lock_anew(Some(Old::Key(&lock.key, key)), Some((new, again)))
    }

    /// Switches the lock off. The file is then again one that 0.3.0 and 0.4.0 open.
    pub fn remove_password(&self, password: &Hidden) -> Result<(), SecretError> {
        self.lock_anew(Some(Old::Password(password)), None)
    }

    /// The one way between two locks. The old file is the copy until the new one is read from the disk,
    /// opened as if anew, and compared value by value. No copy stays behind: it would hold every key
    /// without the new lock.
    fn lock_anew(
        &self,
        old: Option<Old<'_>>,
        new: Option<(&Hidden, &Hidden)>,
    ) -> Result<(), SecretError> {
        // The slow part of it is done before the file is held.
        let new = new
            .map(|(one, two)| {
                let (one, two) = chosen(one, two)?;
                PasswordLock::new(&one, self.cost).map(|(lock, key)| (lock, key, two))
            })
            .transpose()?;
        fs::create_dir_all(&self.folder)?;
        let _held = self.hold()?;
        let mut before = self.read()?;
        let old = match (&before.lock, old) {
            (None, None) => None,
            (Some(lock), Some(Old::Password(password))) => Some(self.tried(lock, password)?),
            (Some(lock), Some(Old::Key(of, key))) if lock.key == of => Some(key),
            (Some(_), Some(Old::Key(..))) => return Err(SecretError::Busy),
            (Some(_), None) => return Err(SecretError::HasLock),
            (None, Some(_)) => return Err(SecretError::NoLock),
        };
        // One that does not open stops all of it: it may open again another day.
        let value = |secret: &Secret| {
            shown(secret, old.as_ref()).map_err(|e| match e {
                SecretError::Damaged => SecretError::Altered(secret.number),
                other => other,
            })
        };
        let mut after = before.clone();
        after.lock = new.as_ref().map(|(lock, ..)| lock.clone());
        for secret in &mut after.secrets {
            let clear = value(&*secret)?;
            secret.value = hid(secret, new.as_ref().map(|(_, key, _)| key), &clear)?;
        }
        self.save(&after, |seen| {
            let key = match (&seen.lock, &new) {
                (None, None) => None,
                // By the password that was typed the second time, and what stands on the disk.
                (Some(lock), Some((.., again))) => Some(lock.open(again)?),
                _ => return Err(SecretError::Damaged),
            };
            let mut same = seen.next == before.next && seen.secrets.len() == before.secrets.len();
            for (now, was) in seen.secrets.iter().zip(&before.secrets) {
                same &= entry(now) == entry(was)
                    && shown(now, key.as_ref())?.bytes() == value(was)?.bytes();
            }
            if same { Ok(()) } else { Err(SecretError::Damaged) }
        })?;
        self.lock_now();
        self.forget(before.lock.take().and_then(|lock| lock.hello));
        Ok(())
    }

    /// Removes what a write that was cut has left. For the start of the program: when a lock was
    /// just being switched off, it holds the keys without one. It stays when the file itself is not
    /// there or does not open: then it may be all that is left.
    pub fn tidy(&self) -> Result<(), SecretError> {
        let there = |name: &str| fs::symlink_metadata(self.folder.join(name)).is_ok();
        if !there(NEXT) {
            return Ok(());
        }
        let _held = self.hold()?;
        if !there(FILE) || !there(NEXT) || self.read().is_err() {
            return Ok(());
        }
        Ok(patient(|| fs::remove_file(self.folder.join(NEXT)))?)
    }

    fn tried(&self, lock: &PasswordLock, password: &Hidden) -> Result<Hidden, SecretError> {
        let password = typed(password)?;
        self.opened.attempt(|| lock.open(&password))
    }

    /// `None` when there is no lock.
    fn key(&self, kept: &Kept) -> Result<Option<Hidden>, SecretError> {
        kept.lock.as_ref().map(|lock| self.opened.key(&lock.key)).transpose()
    }

    /// Only a file that is not there is an empty list. One that is there and says nothing, or that
    /// Windows does not give, is a trouble, and then nothing is written over it.
    fn read(&self) -> Result<Kept, SecretError> {
        match patient(|| fs::read(self.folder.join(FILE))) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                Ok(Kept { next: 1, secrets: Vec::new(), lock: None, more: Map::new() })
            }
            Err(e) => Err(e.into()),
            Ok(bytes) => open(&bytes),
        }
    }

    /// Reads, changes and puts the new file in the place of the old one, alone among all programs.
    fn write<T>(
        &self,
        change: impl FnOnce(&mut Kept, Option<&Hidden>) -> Result<T, SecretError>,
    ) -> Result<T, SecretError> {
        fs::create_dir_all(&self.folder)?;
        let _held = self.hold()?;
        let mut kept = self.read()?;
        let key = self.key(&kept)?;
        let done = change(&mut kept, key.as_ref())?;
        self.save(&kept, |_| Ok(()))?;
        Ok(done)
    }

    /// Only for who holds the file. `proved` sees the new one as the disk gives it back.
    fn save(
        &self,
        kept: &Kept,
        proved: impl FnOnce(&Kept) -> Result<(), SecretError>,
    ) -> Result<(), SecretError> {
        // The error of the library would tell what it stood at.
        let text = serde_json::to_vec(kept).map_err(|_| SecretError::Damaged)?;
        let mut whole = format!("{MARK}{}\n", version(kept)).into_bytes();
        whole.extend(seal(&text, PURPOSE)?);

        let next = self.folder.join(NEXT);
        let put = put(&next, &whole, &self.folder.join(FILE), proved);
        if put.is_err() {
            // Ours, and only half of a file.
            let _ = fs::remove_file(&next);
        }
        put
    }

    /// While this is held no other program writes here. It ends with the program too.
    fn hold(&self) -> Result<File, SecretError> {
        let lock = self.folder.join(LOCK);
        let mut alone = OpenOptions::new();
        alone.write(true).create(true).truncate(false).share_mode(0);
        Ok(patiently(PATIENCE, || alone.open(&lock))?)
    }
}

/// What opens the lock that goes.
enum Old<'a> {
    Password(&'a Hidden),
    /// Out of the lock with this closed key.
    Key(&'a str, Hidden),
}

/// The old file goes only for one that is whole on the disk and seen to open.
fn put(
    next: &Path,
    whole: &[u8],
    file: &Path,
    proved: impl FnOnce(&Kept) -> Result<(), SecretError>,
) -> Result<(), SecretError> {
    let mut out = File::create(next)?;
    may_end("the new one is empty");
    out.write_all(whole)?;
    out.sync_all()?;
    drop(out);
    may_end("the new one is written");
    proved(&open(&patient(|| fs::read(next))?)?)?;
    may_end("the new one is proved");
    patient(|| fs::rename(next, file))?;
    may_end("the new one is in its place");
    Ok(())
}

/// Here a test ends the work, as if the program was killed.
#[cfg(not(test))]
fn may_end(_: &str) {}
#[cfg(test)]
use tests::may_end;

/// The antivirus of Windows, for one, holds a new file for a moment.
fn patient<T>(what: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    patiently(Duration::from_secs(1), what)
}

fn patiently<T>(long: Duration, mut what: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let end = Instant::now() + long;
    loop {
        match what() {
            Err(e) if in_use(&e) && Instant::now() < end => sleep(Duration::from_millis(20)),
            done => return done,
        }
    }
}

fn in_use(e: &io::Error) -> bool {
    e.raw_os_error()
        .is_some_and(|code| [ERROR_SHARING_VIOLATION, ERROR_ACCESS_DENIED].contains(&(code as u32)))
}

fn open(bytes: &[u8]) -> Result<Kept, SecretError> {
    let end = bytes.iter().take(40).position(|b| *b == b'\n').ok_or(SecretError::Damaged)?;
    let first = std::str::from_utf8(&bytes[..end]).ok().and_then(|line| line.strip_prefix(MARK));
    let number = first.and_then(|number| number.parse::<u32>().ok());
    match number {
        Some(PLAIN | LOCKED) => {}
        Some(newer) if newer > LOCKED => return Err(SecretError::Newer),
        _ => return Err(SecretError::Damaged),
    }
    let text = unseal(&bytes[end + 1..], PURPOSE)?;
    let kept: Kept = serde_json::from_slice(&text).map_err(|_| SecretError::Damaged)?;
    if number == Some(version(&kept)) { Ok(kept) } else { Err(SecretError::Damaged) }
}

fn version(kept: &Kept) -> u32 {
    if kept.lock.is_some() { LOCKED } else { PLAIN }
}

/// The value as it is to stand in the file. With a lock this is the last step of a change.
fn hid(secret: &Secret, key: Option<&Hidden>, value: &Hidden) -> Result<String, SecretError> {
    Ok(digits(&match key {
        None => seal(value.bytes(), &purpose(secret.number))?,
        Some(key) => aead::close(key, value.bytes(), &bound(secret)?)?,
    }))
}

fn shown(secret: &Secret, key: Option<&Hidden>) -> Result<Hidden, SecretError> {
    let closed = bytes(&secret.value);
    let Some(key) = key else {
        let clear = unseal(&closed.ok_or(SecretError::Damaged)?, &purpose(secret.number))?;
        return Hidden::from_bytes(clear).ok_or(SecretError::Damaged);
    };
    let altered = || SecretError::Altered(secret.number);
    let clear = aead::open(key, &closed.ok_or_else(altered)?, &bound(secret)?)?;
    clear.and_then(Hidden::if_text).ok_or_else(altered)
}

/// With a lock a value opens only beside the name, the projects and the mark that he gave to it. A
/// program that runs as him can write another project into the file, but the value does not come then.
fn bound(secret: &Secret) -> Result<Vec<u8>, SecretError> {
    let Secret { number, name, projects, ask, .. } = secret;
    serde_json::to_vec(&("Project Desk, a secret with a lock", number, name, projects, ask))
        .map_err(|_| SecretError::Damaged)
}

/// Without a lock a value opens only under its own number.
fn purpose(number: i64) -> String {
    format!("Project Desk, the secret {number}")
}

fn entry(s: &Secret) -> Entry {
    Entry {
        number: s.number,
        name: s.name.clone(),
        address: s.address.clone(),
        note: s.note.clone(),
        projects: For::read(&s.projects),
        ask: s.ask,
        changed: s.changed,
        value_since: s.value_since,
    }
}

fn usable(name: &str) -> Result<&str, SecretError> {
    let name = name.trim();
    if name.is_empty() || name.contains(char::is_control) {
        Err(SecretError::NoName)
    } else if name.chars().count() > LONGEST_NAME {
        Err(SecretError::LongName)
    } else {
        Ok(name)
    }
}

fn sayable(note: &str) -> Result<&str, SecretError> {
    let note = note.trim();
    if note.contains(char::is_control) {
        Err(SecretError::BadNote)
    } else if note.chars().count() > LONGEST_NOTE {
        Err(SecretError::LongNote)
    } else {
        Ok(note)
    }
}

/// He may paste the key into the wrong field, and the name, the address and the note go to the service of each
/// model. A field of one line may have lost the line ends of a longer key, and in an address it can stand as `%2B`.
fn holds_no(text: &str, value: &Hidden) -> Result<(), SecretError> {
    let undone = percent_undone(text);
    let holds = |line: &str| {
        text.contains(line) || undone.windows(line.len()).any(|part| part == line.as_bytes())
    };
    let mut lines = value.expose().lines().map(str::trim);
    if lines.any(|line| line.len() >= SHORTEST_SEEN && holds(line)) {
        Err(SecretError::ValueInNote)
    } else {
        Ok(())
    }
}

fn percent_undone(text: &str) -> Vec<u8> {
    let (mut rest, mut whole) = (text.as_bytes(), Vec::new());
    while let [first, after @ ..] = rest {
        let digits = after.first_chunk::<2>().filter(|two| two.iter().all(u8::is_ascii_hexdigit));
        let byte = digits.and_then(|two| u8::from_str_radix(str::from_utf8(two).ok()?, 16).ok());
        let byte = byte.filter(|_| *first == b'%');
        whole.push(byte.unwrap_or(*first));
        rest = if byte.is_some() { &after[2..] } else { after };
    }
    whole
}

fn keepable(value: &Hidden) -> Result<(), SecretError> {
    match value.bytes() {
        [] => Err(SecretError::NoValue),
        long if long.len() > LONGEST_VALUE => Err(SecretError::LongValue),
        zero if zero.contains(&0) => Err(SecretError::BadValue),
        _ => Ok(()),
    }
}

fn free(kept: &Kept, name: &str, but: Option<i64>) -> Result<(), SecretError> {
    let name = name.to_lowercase();
    let taken = |s: &Secret| Some(s.number) != but && s.name.to_lowercase() == name;
    if kept.secrets.iter().any(taken) { Err(SecretError::NameTaken) } else { Ok(()) }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    const PASSWORD: &str = "four short words here";
    const NEXT_PASSWORD: &str = "five other short words there";
    const LITTLE: Cost = Cost { memory: 64, rounds: 1, lanes: 1 };

    thread_local! {
        static ENDS: Cell<Option<&'static str>> = const { Cell::new(None) };
    }

    /// Nothing after it runs but what lets go: the file of a new write stays, as after a kill.
    pub(super) fn may_end(place: &str) {
        if ENDS.get() == Some(place) {
            ENDS.set(None);
            panic!("ended by the test: {place}");
        }
    }

    fn whole(text: &str, version: u32) -> Vec<u8> {
        let mut whole = format!("{MARK}{version}\n").into_bytes();
        whole.extend(seal(text.as_bytes(), PURPOSE).unwrap());
        whole
    }

    fn text(folder: &Path) -> String {
        let bytes = fs::read(folder.join(FILE)).unwrap();
        let end = bytes.iter().position(|b| *b == b'\n').unwrap();
        String::from_utf8(unseal(&bytes[end + 1..], PURPOSE).unwrap()).unwrap()
    }

    fn hidden(text: &str) -> Hidden {
        Hidden::new(text.into())
    }

    fn opened(folder: &Path, password: Option<&str>) -> Store {
        let store = Store::at(folder).with_cost(LITTLE);
        if let Some(password) = password {
            store.unlock(&hidden(password)).unwrap();
        }
        store
    }

    /// On, another password and off, each cut at each step: the keys are all there, by the old way
    /// or by the new one, and after the start of the program nothing else is.
    #[test]
    fn a_lock_that_is_cut_in_the_middle_loses_no_key() {
        type Work = fn(&Store) -> Result<(), SecretError>;
        let works: [(Option<&str>, Option<&str>, Work); 3] = [
            (None, Some(PASSWORD), |s| s.set_password(&hidden(PASSWORD), &hidden(PASSWORD))),
            (Some(PASSWORD), Some(NEXT_PASSWORD), |s| {
                let next = || hidden(NEXT_PASSWORD);
                s.change_password(&hidden(PASSWORD), &next(), &next())
            }),
            (Some(PASSWORD), None, |s| s.remove_password(&hidden(PASSWORD))),
        ];
        let places = [
            ("the new one is empty", false),
            ("the new one is written", false),
            ("the new one is proved", false),
            ("the new one is in its place", true),
        ];
        for (n, (before, after, work)) in works.into_iter().enumerate() {
            for (place, is_new) in places {
                let folder = tempfile::tempdir().unwrap();
                let store = opened(folder.path(), None);
                let value = |n: usize| format!("example-{n}-not-real");
                for n in 0..3 {
                    store.add(&format!("Key {n}"), &hidden(&value(n)), For::All, n == 1).unwrap();
                }
                if before.is_some() {
                    store.set_password(&hidden(PASSWORD), &hidden(PASSWORD)).unwrap();
                }
                let (list, old) =
                    (store.list().unwrap(), fs::read(folder.path().join(FILE)).unwrap());

                ENDS.set(Some(place));
                let ended = catch_unwind(AssertUnwindSafe(|| work(&store)));
                assert!(ended.is_err() && ENDS.get().is_none(), "{n}, {place}: it was not cut");
                let same = fs::read(folder.path().join(FILE)).unwrap() == old;
                assert_eq!(same, !is_new, "{n}, {place}");

                let later = opened(folder.path(), None);
                later.tidy().unwrap();
                assert!(!folder.path().join(NEXT).exists(), "{n}, {place}");
                let later = opened(folder.path(), if is_new { after } else { before });
                assert_eq!(later.list().unwrap(), list, "{n}, {place}");
                for (n, entry) in list.iter().enumerate() {
                    assert_eq!(later.value(entry.number).unwrap().expose(), value(n));
                }
                if !is_new {
                    work(&later).unwrap();
                    let later = opened(folder.path(), after);
                    assert_eq!(later.value(1).unwrap().expose(), value(0));
                }
            }
        }
    }

    /// Writes into the file as a program that runs as him can, without the password.
    fn altered(folder: &Path, change: impl FnOnce(&mut Kept)) {
        let mut kept: Kept = serde_json::from_str(&text(folder)).unwrap();
        change(&mut kept);
        let text = serde_json::to_string(&kept).unwrap();
        fs::write(folder.join(FILE), whole(&text, version(&kept))).unwrap();
    }

    #[test]
    fn with_a_lock_a_key_does_not_come_for_what_another_program_wrote() {
        let folder = tempfile::tempdir().unwrap();
        let store = opened(folder.path(), None);
        let one = store.add("One", &hidden("example-one-not-real"), vec![], true).unwrap();
        let two = store.add("Two", &hidden("example-two-not-real"), vec![], true).unwrap();
        store.set_password(&hidden(PASSWORD), &hidden(PASSWORD)).unwrap();
        store.unlock(&hidden(PASSWORD)).unwrap();
        let good = fs::read(folder.path().join(FILE)).unwrap();
        let is_altered = |what: &str| {
            assert!(matches!(store.value(one), Err(SecretError::Altered(n)) if n == one), "{what}");
            // A change of one thing does not make the others good.
            for change in [
                Change { name: Some("Other".into()), ..Change::default() },
                Change { value: Some(hidden("example-new-not-real")), ..Change::default() },
            ] {
                let changed = store.change(one, change);
                assert!(matches!(changed, Err(SecretError::Altered(_))), "{what}");
            }
            let off = store.remove_password(&hidden(PASSWORD));
            assert!(matches!(off, Err(SecretError::Altered(n)) if n == one), "{what}");
        };
        let project = Project { number: 1, folder: r"C:\Example".into() };
        type Does = Box<dyn Fn(&mut Kept)>;
        let changes: [(&str, Does); 5] = [
            ("name", Box::new(|kept| kept.secrets[0].name = "Three".into())),
            ("projects", Box::new(move |kept| kept.secrets[0].projects = vec![project.clone()])),
            ("ask", Box::new(|kept| kept.secrets[0].ask = false)),
            (
                "value of another",
                Box::new(|kept| {
                    kept.secrets[0].value = kept.secrets[1].value.clone();
                }),
            ),
            ("no value", Box::new(|kept| kept.secrets[0].value = "zz".into())),
        ];
        for (what, change) in changes {
            fs::write(folder.path().join(FILE), &good).unwrap();
            altered(folder.path(), change);
            is_altered(what);
            assert_eq!(store.value(two).unwrap().expose(), "example-two-not-real", "{what}");
        }
        // All of it given anew by him makes it good.
        let anew = Change {
            name: Some("One".into()),
            value: Some(hidden("example-new-not-real")),
            projects: Some(For::All),
            ask: Some(true),
            ..Change::default()
        };
        store.change(one, anew).unwrap();
        assert_eq!(store.value(one).unwrap().expose(), "example-new-not-real");
        // An altered one can be removed, and then the lock comes off.
        altered(folder.path(), |kept| kept.secrets[0].ask = false);
        store.remove(one).unwrap();
        store.remove_password(&hidden(PASSWORD)).unwrap();
        assert_eq!(store.value(two).unwrap().expose(), "example-two-not-real");
    }

    /// The lock taken out of the file by another program gives nothing away.
    #[test]
    fn a_file_whose_number_and_lock_do_not_agree_is_damaged() {
        let folder = tempfile::tempdir().unwrap();
        let store = opened(folder.path(), None);
        let one = store.add("One", &hidden("example-one-not-real"), vec![], false).unwrap();
        let file = folder.path().join(FILE);
        fs::write(&file, whole(&text(folder.path()), LOCKED)).unwrap();
        assert!(matches!(store.list(), Err(SecretError::Damaged)));
        fs::write(&file, whole(&text(folder.path()), PLAIN)).unwrap();
        store.set_password(&hidden(PASSWORD), &hidden(PASSWORD)).unwrap();
        let locked = text(folder.path());
        assert!(!locked.contains(&digits(b"example-one-not-real")) && !locked.contains(PASSWORD));
        fs::write(&file, whole(&locked, PLAIN)).unwrap();
        assert!(matches!(store.list(), Err(SecretError::Damaged)));
        fs::write(&file, whole(&locked, LOCKED)).unwrap();
        altered(folder.path(), |kept| kept.lock = None);
        assert_eq!(store.state().unwrap(), State::Off);
        assert!(matches!(store.value(one), Err(SecretError::Damaged)));
    }

    #[test]
    fn what_a_later_program_added_to_a_lock_stays() {
        let folder = tempfile::tempdir().unwrap();
        let store = opened(folder.path(), None);
        store.set_password(&hidden(PASSWORD), &hidden(PASSWORD)).unwrap();
        let later = text(folder.path()).replacen(r#""lock":{"#, r#""lock":{"later":7,"#, 1);
        fs::write(folder.path().join(FILE), whole(&later, LOCKED)).unwrap();
        store.unlock(&hidden(PASSWORD)).unwrap();
        store.add("One", &hidden("example-one-not-real"), vec![], false).unwrap();
        assert!(text(folder.path()).contains(r#""later":7"#));
    }

    #[test]
    fn even_the_opened_file_shows_no_value() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::at(folder.path());
        store.add("Shop", &hidden("example-one-not-real"), vec![], false).unwrap();
        let text = text(folder.path());
        assert!(text.contains("Shop"));
        assert!(!text.contains("example-one-not-real"));
        assert!(!text.contains(&digits(b"example-one-not-real")));
    }

    #[test]
    fn a_value_does_not_open_under_another_number() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::at(folder.path());
        let one = store.add("One", &hidden("example-one-not-real"), vec![], false).unwrap();
        let two = store.add("Two", &hidden("example-two-not-real"), vec![], false).unwrap();
        let mut kept: Kept = serde_json::from_str(&text(folder.path())).unwrap();
        let first = std::mem::take(&mut kept.secrets[0].value);
        kept.secrets[0].value = std::mem::replace(&mut kept.secrets[1].value, first);
        let changed = serde_json::to_string(&kept).unwrap();
        fs::write(folder.path().join(FILE), whole(&changed, PLAIN)).unwrap();
        for number in [one, two] {
            assert!(matches!(store.value(number), Err(SecretError::Damaged)));
        }
    }

    #[test]
    fn what_a_later_program_added_stays() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::at(folder.path());
        let one = store.add("One", &hidden("example-one-not-real"), vec![], false).unwrap();
        let mut kept: Kept = serde_json::from_str(&text(folder.path())).unwrap();
        kept.more.insert("asked".into(), 7.into());
        kept.secrets[0].more.insert("variable".into(), "SHOP_KEY".into());
        let later = serde_json::to_string(&kept).unwrap();
        fs::write(folder.path().join(FILE), whole(&later, PLAIN)).unwrap();
        let ask = Change { ask: Some(true), ..Change::default() };
        store.change(one, ask).unwrap();
        let text = text(folder.path());
        assert!(text.contains(r#""asked":7"#) && text.contains(r#""variable":"SHOP_KEY""#));
    }

    #[test]
    fn the_file_of_a_newer_program_is_left_alone() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::at(folder.path());
        let newer = whole("{}", LOCKED + 1);
        fs::write(folder.path().join(FILE), &newer).unwrap();
        assert!(matches!(store.list(), Err(SecretError::Newer)));
        let added = store.add("One", &hidden("example-one-not-real"), vec![], false);
        assert!(matches!(added, Err(SecretError::Newer)));
        assert!(matches!(store.put_aside(), Err(SecretError::Newer)));
        assert_eq!(fs::read(folder.path().join(FILE)).unwrap(), newer);
    }
}
