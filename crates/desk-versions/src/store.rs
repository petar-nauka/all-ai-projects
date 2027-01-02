//! How versions lie on the disk: `project-<n>/<number>.json`, and the contents of their files, each once,
//! in `project-<n>/contents/`.

use crate::back::stopped;
use crate::look::{Left, is_history};
use crate::{Refused, Versions};
use desk_parcel::disk;
use desk_parcel::names::{folded, plain};
use flate2::read::ZlibDecoder;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// The highest that this program knows. An older one reads only the first: there are no copies in it.
const FORM: u32 = 2;
const PIECE: usize = 256 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Kind {
    /// He asked for it.
    Asked,
    /// What was there before a return to that version.
    Before { version: u64, name: String },
    /// The start of a separate copy of the project.
    ForCopy { name: String },
    /// Only files that were chosen from such a copy. Nobody can return to it.
    FromCopy { name: String },
    /// What was there before the files of that version were taken from a copy.
    BeforeTaking { version: u64, name: String },
}

impl Kind {
    fn form(&self) -> u32 {
        match self {
            Self::Asked | Self::Before { .. } => 1,
            Self::ForCopy { .. } | Self::FromCopy { .. } | Self::BeforeTaking { .. } => 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    pub path: String,
    pub len: u64,
    pub sum: String,
    /// Somebody wrote in it while the version was made.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub moved: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Version {
    pub form: u32,
    /// When it was made, in milliseconds since 1970: never used again after a removal.
    pub number: u64,
    pub name: String,
    pub kind: Kind,
    /// Of Git, when it keeps the project.
    pub branch: Option<String>,
    pub commit: Option<String>,
    pub files: Vec<Kept>,
    pub empty: Vec<String>,
    pub left: Vec<Left>,
}

/// A version in the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct About {
    /// Also its hour, in milliseconds since 1970.
    pub number: u64,
    pub name: String,
    pub kind: Kind,
    pub branch: Option<String>,
    pub commit: Option<String>,
    pub files: usize,
    /// What its files take in the project.
    pub bytes: u64,
    /// What its removal alone would free.
    pub frees: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Listed {
    /// The newest first.
    pub versions: Vec<About>,
    /// Those that do not open. While there is one, no contents are removed: it may need them.
    pub damaged: Vec<u64>,
    /// What all of them take on the disk.
    pub bytes: u64,
}

pub fn hex(sum: &[u8]) -> String {
    sum.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// One line of JSON, and under it the sum of that line.
pub fn sealed(what: &impl Serialize) -> io::Result<String> {
    let json = serde_json::to_string(what)?;
    Ok(format!("{json}\n{}\n", hex(&Sha256::digest(&json))))
}

/// `form` is the highest that this program knows.
pub fn unsealed<T: DeserializeOwned>(text: &str, form: u32) -> Result<T, Refused> {
    #[derive(Deserialize)]
    struct Form {
        form: u32,
    }
    let (json, sum) = text.trim_end().rsplit_once('\n').ok_or(Refused::Damaged)?;
    if hex(&Sha256::digest(json)) != sum {
        return Err(Refused::Damaged);
    }
    let is: Form = serde_json::from_str(json).map_err(|_| Refused::Damaged)?;
    if is.form > form {
        return Err(Refused::Newer);
    }
    serde_json::from_str(json).map_err(|_| Refused::Damaged)
}

/// A path from our own files, before it becomes one in a project.
pub fn good(path: &str) -> bool {
    plain(path) && !path.split('/').any(is_history)
}

/// A sum from our own files, before it becomes a name in the contents.
pub fn is_sum(sum: &str) -> bool {
    sum.len() == 64 && sum.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Reads to the end. `more` is told of each piece.
pub fn sum_of(
    mut from: impl Read,
    more: &mut dyn FnMut(&[u8]) -> io::Result<()>,
) -> io::Result<(u64, String)> {
    let (mut sum, mut len, mut piece) = (Sha256::new(), 0, vec![0; PIECE]);
    loop {
        let n = match from.read(&mut piece) {
            Ok(0) => return Ok((len, hex(&sum.finalize()))),
            Ok(n) => n,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        sum.update(&piece[..n]);
        len += n as u64;
        more(&piece[..n])?;
    }
}

/// The folder of the versions of one project.
pub struct Store(pub PathBuf);

impl Store {
    pub fn content(&self, sum: &str) -> PathBuf {
        self.0.join("contents").join(&sum[..2]).join(sum)
    }

    fn file(&self, number: u64) -> PathBuf {
        self.0.join(format!("{number}.json"))
    }

    /// The numbers of all, the newest first.
    pub fn numbers(&self) -> io::Result<Vec<u64>> {
        let entries = match fs::read_dir(&self.0) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]),
            entries => entries?,
        };
        let mut all: Vec<u64> = vec![];
        for entry in entries {
            let name = entry?.file_name();
            let number: Option<u64> =
                name.to_str().and_then(|name| name.strip_suffix(".json")?.parse().ok());
            all.extend(number);
        }
        all.sort_by(|a, b| b.cmp(a));
        Ok(all)
    }

    /// Checked whole: a path from here becomes a file in a project.
    pub fn read(&self, number: u64) -> Result<Version, Refused> {
        let text = match fs::read_to_string(self.file(number)) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Err(Refused::NoVersion),
            Err(e) if e.kind() == ErrorKind::InvalidData => return Err(Refused::Damaged),
            text => text?,
        };
        let version: Version = unsealed(&text, FORM)?;
        let mut seen = HashSet::new();
        let whole = version.number == number
            && version.files.iter().all(|file| {
                is_sum(&file.sum) && good(&file.path) && seen.insert(folded(&file.path))
            })
            && version.empty.iter().all(|path| good(path));
        if whole { Ok(version) } else { Err(Refused::Damaged) }
    }

    /// The same, for a work that puts all of it in a folder.
    pub fn read_whole(&self, number: u64) -> Result<Version, Refused> {
        match self.read(number)? {
            Version { kind: Kind::FromCopy { name }, .. } => Err(Refused::FromCopy { name }),
            version => Ok(version),
        }
    }

    /// For a new one: the hour, but always higher than all that are there.
    pub fn next(&self) -> io::Result<u64> {
        let newest = self.numbers()?.first().map_or(0, |newest| newest + 1);
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
        Ok(newest.max(now as u64))
    }

    /// Its contents are there already. It is the last thing that is written.
    pub fn write(&self, version: &Version) -> io::Result<()> {
        let text = sealed(&Version { form: version.kind.form(), ..version.clone() })?;
        disk::put(&self.file(version.number), text.as_bytes())
    }

    /// Writes the contents with this sum into `to`, and says so when they are not as they were.
    pub fn unpack(&self, kept: &Kept, to: &mut dyn Write) -> Result<(), Refused> {
        check(&self.content(&kept.sum), &kept.sum, kept.len, to)
    }

    /// All contents that are there, by their sums, with what each takes.
    pub fn contents(&self) -> io::Result<HashMap<String, u64>> {
        let mut all = HashMap::new();
        let folders = match fs::read_dir(self.0.join("contents")) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(all),
            folders => folders?,
        };
        for folder in folders {
            for entry in fs::read_dir(folder?.path())? {
                let entry = entry?;
                if let Ok(name) = entry.file_name().into_string() {
                    all.insert(name, entry.metadata()?.len());
                }
            }
        }
        Ok(all)
    }

    /// One that was made for a return that did not happen.
    pub fn forget(&self, number: u64) {
        if fs::remove_file(self.file(number)).is_ok() {
            let _ = self.sweep();
        }
    }

    /// Removes the contents that no version needs, and says how much that freed. With a version that
    /// does not open it removes nothing.
    fn sweep(&self) -> Result<u64, Refused> {
        let mut needed = HashSet::new();
        for number in self.numbers()? {
            let Ok(version) = self.read(number) else { return Ok(0) };
            needed.extend(version.files.into_iter().map(|file| file.sum));
        }
        let mut freed = 0;
        for (sum, len) in self.contents()?.into_iter().filter(|(sum, _)| !needed.contains(sum)) {
            if sum.len() == 64 && fs::remove_file(self.content(&sum)).is_ok() {
                freed += len;
            }
        }
        Ok(freed)
    }
}

/// Reads packed contents from the disk itself and compares them with what they have to be.
pub fn check(path: &Path, sum: &str, len: u64, to: &mut dyn Write) -> Result<(), Refused> {
    let from = match disk::read(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Err(Refused::Damaged),
        from => from?,
    };
    let mut full = None;
    let mut give = |piece: &[u8]| {
        to.write_all(piece).inspect_err(|e| full = Some(e.raw_os_error().unwrap_or_default()))
    };
    // One byte more than it has to be is enough to know.
    match (sum_of(ZlibDecoder::new(from).take(len + 1), &mut give), full) {
        (_, Some(code)) => Err(Refused::Disk { code }),
        (Ok(now), _) if (now.0, now.1.as_str()) == (len, sum) => Ok(()),
        _ => Err(Refused::Damaged),
    }
}

impl Versions {
    pub(crate) fn store(&self, project: i64) -> Store {
        // The form that allows long paths, once the folder is there.
        let folder = self.of_project(project);
        Store(folder.canonicalize().unwrap_or(folder))
    }

    /// The versions of a project.
    pub fn list(&self, project: i64) -> Result<Listed, Refused> {
        let store = self.store(project);
        let contents = store.contents()?;
        let mut listed = Listed { bytes: contents.values().sum(), ..Listed::default() };
        let (mut all, mut users) = (vec![], HashMap::<String, u32>::new());
        for number in store.numbers()? {
            match store.read(number) {
                Ok(version) => {
                    let sums: HashSet<_> = version.files.iter().map(|f| f.sum.clone()).collect();
                    for sum in &sums {
                        *users.entry(sum.clone()).or_default() += 1;
                    }
                    all.push((version, sums));
                }
                // Removed since the numbers were read.
                Err(Refused::NoVersion) => {}
                Err(_) => listed.damaged.push(number),
            }
        }
        for (version, sums) in all {
            let only = sums.iter().filter(|sum| users[*sum] == 1);
            let frees = only.filter_map(|sum| contents.get(sum)).sum();
            listed.versions.push(About {
                number: version.number,
                name: version.name,
                kind: version.kind,
                branch: version.branch,
                commit: version.commit,
                files: version.files.len(),
                bytes: version.files.iter().map(|file| file.len).sum(),
                frees: if listed.damaged.is_empty() { frees } else { 0 },
            });
        }
        Ok(listed)
    }

    /// Everything that a version left out, as it was written down.
    pub fn left(&self, project: i64, number: u64) -> Result<Vec<Left>, Refused> {
        Ok(self.store(project).read(number)?.left)
    }

    /// The bytes of one file of a version, for a comparison on the page. `None`: it has no such file, or
    /// it is longer than `most`.
    pub fn file(
        &self,
        project: i64,
        number: u64,
        path: &str,
        most: u64,
    ) -> Result<Option<Vec<u8>>, Refused> {
        let store = self.store(project);
        let version = store.read(number)?;
        let Some(kept) = version.files.iter().find(|file| file.path == path && file.len <= most)
        else {
            return Ok(None);
        };
        let mut bytes = Vec::with_capacity(kept.len as usize);
        store.unpack(kept, &mut bytes)?;
        Ok(Some(bytes))
    }

    /// Removes one version, also one that does not open, and the contents that no other needs. Says how
    /// many bytes came free.
    pub fn remove(&self, project: i64, number: u64) -> Result<u64, Refused> {
        let _alone = self.alone();
        let store = self.store(project);
        // A return that stopped in the middle needs both of its versions, and what it put aside is
        // cleared only by the contents of the one before it.
        if let Some(plan) = stopped(&store)?.filter(|one| one.needs(number)) {
            return Err(plan.into());
        }
        match fs::remove_file(store.file(number)) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Err(Refused::NoVersion),
            done => done?,
        }
        store.sweep()
    }

    /// With the project itself, when it is removed from the program. Not while a return of it is half done:
    /// the plan alone knows which files wait in the hidden folder.
    pub fn remove_all(&self, project: i64) -> Result<(), Refused> {
        let _alone = self.alone();
        if let Some(plan) = stopped(&self.store(project))?.filter(|plan| !plan.is_over()) {
            return Err(plan.into());
        }
        match fs::remove_dir_all(self.of_project(project)) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }
}
