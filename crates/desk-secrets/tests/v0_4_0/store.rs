//! The file of the secrets. Around all of it lies one seal, so that not even the names can be read
//! from the file; each value has a second one of its own, so that a list opens no value.
use crate::SecretError;
use crate::hidden::Hidden;
use crate::sealed::{seal, unseal};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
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
const VERSION: u32 = 1;
const PURPOSE: &str = "Project Desk, the file of the secrets";
/// How long another program may hold the file.
const PATIENCE: Duration = Duration::from_secs(5);

/// In signs.
pub const LONGEST_NAME: usize = 80;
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
    pub value: Option<Hidden>,
    pub projects: Option<For>,
    pub ask: Option<bool>,
}

#[derive(Serialize, Deserialize)]
struct Kept {
    next: i64,
    secrets: Vec<Secret>,
    /// What a later version of the program may add is not lost by this one.
    #[serde(flatten)]
    more: Map<String, Value>,
}

#[derive(Serialize, Deserialize)]
struct Secret {
    number: i64,
    name: String,
    /// Sealed, in hexadecimal digits.
    value: String,
    /// As [`For::written`] gives them.
    projects: Vec<Project>,
    ask: bool,
    changed: u64,
    value_since: u64,
    #[serde(flatten)]
    more: Map<String, Value>,
}

/// The secrets of one folder. It keeps nothing in memory: each call reads the file.
#[derive(Debug, Clone)]
pub struct Store {
    folder: PathBuf,
}

impl Store {
    /// Nothing is made or read before the first call.
    pub fn at(folder: &Path) -> Self {
        Self { folder: folder.to_owned() }
    }

    /// In the order in which they were added.
    pub fn list(&self) -> Result<Vec<Entry>, SecretError> {
        Ok(self.read()?.secrets.iter().map(entry).collect())
    }

    /// The one way for a value to come out.
    pub fn value(&self, number: i64) -> Result<Hidden, SecretError> {
        let kept = self.read()?;
        let secret = kept.secrets.iter().find(|s| s.number == number);
        let sealed = bytes(&secret.ok_or(SecretError::NoSecret)?.value);
        let clear = unseal(&sealed.ok_or(SecretError::Damaged)?, &purpose(number))?;
        Hidden::from_bytes(clear).ok_or(SecretError::Damaged)
    }

    /// Gives its number.
    pub fn add(
        &self,
        name: &str,
        value: &Hidden,
        projects: impl Into<For>,
        ask: bool,
    ) -> Result<i64, SecretError> {
        let (name, _) = (usable(name)?, keepable(value)?);
        let projects = projects.into().written();
        self.write(|kept| {
            free(kept, name, None)?;
            let (number, now) = (kept.next, now());
            kept.next += 1;
            kept.secrets.push(Secret {
                number,
                name: name.into(),
                value: digits(&seal(value.bytes(), &purpose(number))?),
                projects,
                ask,
                changed: now,
                value_since: now,
                more: Map::new(),
            });
            Ok(number)
        })
    }

    pub fn change(&self, number: i64, change: Change) -> Result<Entry, SecretError> {
        let name = change.name.as_deref().map(usable).transpose()?;
        change.value.as_ref().map(keepable).transpose()?;
        self.write(|kept| {
            if let Some(name) = name {
                free(kept, name, Some(number))?;
            }
            let secret = kept.secrets.iter_mut().find(|s| s.number == number);
            let secret = secret.ok_or(SecretError::NoSecret)?;
            secret.changed = now();
            if let Some(name) = name {
                secret.name = name.into();
            }
            if let Some(value) = &change.value {
                secret.value = digits(&seal(value.bytes(), &purpose(number))?);
                secret.value_since = secret.changed;
            }
            if let Some(projects) = change.projects {
                secret.projects = projects.written();
            }
            secret.ask = change.ask.unwrap_or(secret.ask);
            Ok(entry(secret))
        })
    }

    /// The file is written anew without it, so its value is not in the file any more.
    pub fn remove(&self, number: i64) -> Result<(), SecretError> {
        self.write(|kept| {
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
        for n in 1.. {
            let name = format!("secrets.not-opened-{n}.desk");
            let to = self.folder.join(&name);
            if fs::symlink_metadata(&to).is_err_and(|e| e.kind() == io::ErrorKind::NotFound) {
                patient(|| fs::rename(self.folder.join(FILE), &to))?;
                return Ok(name);
            }
        }
        unreachable!("there is always a next number")
    }

    /// Only a file that is not there is an empty list. One that is there and says nothing, or that
    /// Windows does not give, is a trouble, and then nothing is written over it.
    fn read(&self) -> Result<Kept, SecretError> {
        match patient(|| fs::read(self.folder.join(FILE))) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                Ok(Kept { next: 1, secrets: Vec::new(), more: Map::new() })
            }
            Err(e) => Err(e.into()),
            Ok(bytes) => open(&bytes),
        }
    }

    /// Reads, changes and puts the new file in the place of the old one, alone among all programs.
    fn write<T>(
        &self,
        change: impl FnOnce(&mut Kept) -> Result<T, SecretError>,
    ) -> Result<T, SecretError> {
        fs::create_dir_all(&self.folder)?;
        let _held = self.hold()?;
        let mut kept = self.read()?;
        let done = change(&mut kept)?;
        // The error of the library would tell what it stood at.
        let text = serde_json::to_vec(&kept).map_err(|_| SecretError::Damaged)?;
        let mut whole = format!("{MARK}{VERSION}\n").into_bytes();
        whole.extend(seal(&text, PURPOSE)?);

        let next = self.folder.join(NEXT);
        let put = put(&next, &whole, &self.folder.join(FILE));
        if put.is_err() {
            // Ours, and only half of a file.
            let _ = fs::remove_file(&next);
        }
        put?;
        Ok(done)
    }

    /// While this is held no other program writes here. It ends with the program too.
    fn hold(&self) -> Result<File, SecretError> {
        let lock = self.folder.join(LOCK);
        let mut alone = OpenOptions::new();
        alone.write(true).create(true).truncate(false).share_mode(0);
        Ok(patiently(PATIENCE, || alone.open(&lock))?)
    }
}

/// The old file goes only for one that is whole on the disk and seen to open.
fn put(next: &Path, whole: &[u8], file: &Path) -> Result<(), SecretError> {
    let mut out = File::create(next)?;
    out.write_all(whole)?;
    out.sync_all()?;
    drop(out);
    open(&patient(|| fs::read(next))?)?;
    Ok(patient(|| fs::rename(next, file))?)
}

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
    match first.and_then(|number| number.parse::<u32>().ok()) {
        Some(VERSION) => {}
        Some(newer) if newer > VERSION => return Err(SecretError::Newer),
        _ => return Err(SecretError::Damaged),
    }
    let text = unseal(&bytes[end + 1..], PURPOSE)?;
    serde_json::from_slice(&text).map_err(|_| SecretError::Damaged)
}

/// A value opens only under its own number.
fn purpose(number: i64) -> String {
    format!("Project Desk, the secret {number}")
}

fn entry(s: &Secret) -> Entry {
    Entry {
        number: s.number,
        name: s.name.clone(),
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

fn digits(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn bytes(digits: &str) -> Option<Vec<u8>> {
    let one = |digit: u8| char::from(digit).to_digit(16);
    let pairs = digits.as_bytes().chunks(2);
    pairs
        .map(|pair| match pair {
            [high, low] => Some((one(*high)? * 16 + one(*low)?) as u8),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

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
        fs::write(folder.path().join(FILE), whole(&changed, VERSION)).unwrap();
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
        fs::write(folder.path().join(FILE), whole(&later, VERSION)).unwrap();
        let ask = Change { ask: Some(true), ..Change::default() };
        store.change(one, ask).unwrap();
        let text = text(folder.path());
        assert!(text.contains(r#""asked":7"#) && text.contains(r#""variable":"SHOP_KEY""#));
    }

    #[test]
    fn the_file_of_a_newer_program_is_left_alone() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::at(folder.path());
        let newer = whole("{}", VERSION + 1);
        fs::write(folder.path().join(FILE), &newer).unwrap();
        assert!(matches!(store.list(), Err(SecretError::Newer)));
        let added = store.add("One", &hidden("example-one-not-real"), vec![], false);
        assert!(matches!(added, Err(SecretError::Newer)));
        assert!(matches!(store.put_aside(), Err(SecretError::Newer)));
        assert_eq!(fs::read(folder.path().join(FILE)).unwrap(), newer);
    }

    #[test]
    fn digits_there_and_back() {
        let all: Vec<u8> = (0..=255).collect();
        assert_eq!(bytes(&digits(&all)).unwrap(), all);
        for wrong in ["0", "zz", "+1", "0я"] {
            assert!(bytes(wrong).is_none(), "{wrong}");
        }
    }
}
