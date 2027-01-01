use crate::root::parts;
use crate::save::{Temp, of_a_save};
use crate::{FileError, LineEndings, Root, Version};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The drafts of one project: texts that were not saved, in a folder outside every project.
/// One for each file, not a history.
#[derive(Debug, Clone)]
pub struct Drafts {
    folder: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    /// The path in the project, with `/` between the names.
    pub file: String,
    pub text: String,
    /// What the file was like when the text was taken from it.
    pub bom: bool,
    pub line_endings: LineEndings,
    pub version: Version,
}

#[derive(Debug, Clone, Copy)]
pub struct DraftLimits {
    /// The bytes of one text.
    pub text: u64,
    /// How many drafts, and how many bytes on disk, in this folder.
    pub count: usize,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drafted {
    pub file: String,
    pub written: SystemTime,
}

#[derive(Debug, Default)]
pub struct DraftList {
    pub drafts: Vec<Drafted>,
    /// Found damaged now. They were set aside, so the next list does not count them.
    pub damaged: usize,
    /// Left where they are: Windows did not let them be read.
    pub unreadable: usize,
}

const FIRST_LINE: &str = "desk-draft 1";
const ENDINGS: [(LineEndings, &str); 5] = [
    (LineEndings::None, "none"),
    (LineEndings::Lf, "lf"),
    (LineEndings::CrLf, "crlf"),
    (LineEndings::Cr, "cr"),
    (LineEndings::Mixed, "mixed"),
];

impl Drafts {
    /// Makes the folder if it is not there. One that lies inside any of these roots is refused.
    pub fn open(folder: &Path, projects: &[&Root]) -> Result<Self, FileError> {
        let full = std::path::absolute(folder)?;
        // What is there already is followed through links; the rest is not made yet.
        let real = full.ancestors().find_map(|f| f.canonicalize().ok());
        if real.is_some_and(|real| projects.iter().any(|root| root.holds(&real))) {
            return Err(FileError::InsideRoot);
        }
        fs::create_dir_all(&full)?;
        Ok(Self { folder: full.canonicalize()? })
    }

    /// Puts a draft in the place of the earlier one of the same file, in one step. Over a limit
    /// nothing is written and the earlier one stays.
    pub fn write(&self, draft: &Draft, limits: &DraftLimits) -> Result<(), FileError> {
        let target = self.place(&draft.file)?;
        if draft.text.len() as u64 > limits.text {
            return Err(FileError::TooLarge);
        }
        let bytes = compose(draft);
        let (mut count, mut size) = (1, bytes.len() as u64);
        for entry in fs::read_dir(&self.folder)? {
            let entry = entry?;
            if ours(&entry.path()) && entry.path() != target {
                count += 1;
                size += entry.metadata().map_or(0, |m| m.len());
            }
        }
        if count > limits.count || size > limits.bytes {
            return Err(FileError::TooMany);
        }
        let (mut temp, mut out) = Temp::create(&self.folder)?;
        out.write_all(&bytes)?;
        out.sync_all()?;
        drop(out);
        fs::rename(&temp.path, target)?;
        temp.keep = true; // it has its real name now
        Ok(())
    }

    pub fn read(&self, file: &str) -> Result<Draft, FileError> {
        let bytes = fs::read(self.place(file)?)?;
        parse(&bytes).filter(|d| d.file == file).ok_or(FileError::Damaged)
    }

    /// All drafts that are whole, by the path of their file. Also sweeps up what a program that
    /// was ended in the middle of a write left behind.
    pub fn list(&self) -> Result<DraftList, FileError> {
        let mut all = DraftList::default();
        for entry in fs::read_dir(&self.folder)? {
            let path = entry?.path();
            let name = path.file_name().unwrap_or_default();
            if path.extension().is_some_and(|e| e == "tmp") {
                if name.to_string_lossy().starts_with(".desk-") && !of_a_save(name) {
                    let _ = fs::remove_file(&path);
                }
                continue;
            }
            if path.extension().is_none_or(|e| e != "draft") {
                continue;
            }
            let read = fs::read(&path).and_then(|b| Ok((b, path.metadata()?.modified()?)));
            let Ok((bytes, written)) = read else {
                all.unreadable += 1;
                continue;
            };
            let whole = parse(&bytes).filter(|d| self.place(&d.file).is_ok_and(|p| p == path));
            match whole {
                Some(draft) => all.drafts.push(Drafted { file: draft.file, written }),
                None => {
                    fs::rename(&path, path.with_extension("damaged"))?;
                    all.damaged += 1;
                }
            }
        }
        all.drafts.sort_by(|a, b| a.file.cmp(&b.file));
        Ok(all)
    }

    /// It is no error when there is none.
    pub fn remove(&self, file: &str) -> Result<(), FileError> {
        gone(fs::remove_file(self.place(file)?))
    }

    /// For a project that is removed. What is not a draft stays, and the folder with it.
    pub fn remove_all(folder: &Path) -> Result<(), FileError> {
        let entries = match fs::read_dir(folder) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            entries => entries?,
        };
        for entry in entries {
            let path = entry?.path();
            if ours(&path) {
                gone(fs::remove_file(path))?;
            }
        }
        if fs::read_dir(folder)?.next().is_none() {
            gone(fs::remove_dir(folder))?;
        }
        Ok(())
    }

    fn place(&self, file: &str) -> Result<PathBuf, FileError> {
        if parts(Path::new(file))?.is_empty() || file.contains(['\n', '\r']) {
            return Err(FileError::BadName);
        }
        Ok(self.folder.join(format!("{}.draft", &hex(&Sha256::digest(file))[..32])))
    }
}

/// A draft, one that is damaged, or a half of one.
fn ours(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    [".draft", ".damaged"].iter().any(|end| name.ends_with(end))
        || (name.starts_with(".desk-") && name.ends_with(".tmp"))
}

fn gone(result: io::Result<()>) -> Result<(), FileError> {
    match result {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        result => Ok(result?),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Four lines and then the text as it is: the mark, the fingerprint of all that follows it, the
/// path, and the version of the file.
fn compose(draft: &Draft) -> Vec<u8> {
    let Version { size, modified, sha256 } = &draft.version;
    let nanos =
        modified.and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
    let ends = ENDINGS.iter().find(|(e, _)| *e == draft.line_endings).map_or("lf", |(_, n)| n);
    let rest = format!(
        "{}\n{size} {nanos} {} {} {ends}\n{}",
        draft.file,
        hex(sha256),
        draft.bom,
        draft.text
    );
    format!("{FIRST_LINE}\n{}\n{rest}", hex(&Sha256::digest(&rest))).into_bytes()
}

/// `None` when anything at all is not as it was written.
fn parse(bytes: &[u8]) -> Option<Draft> {
    let (first, bytes) = std::str::from_utf8(bytes).ok()?.split_once('\n')?;
    let (print, rest) = bytes.split_once('\n')?;
    if first != FIRST_LINE || hex(&Sha256::digest(rest)) != print {
        return None;
    }
    let (file, rest) = rest.split_once('\n')?;
    let (facts, text) = rest.split_once('\n')?;
    let [size, nanos, sha, bom, ends] = facts.split(' ').collect::<Vec<_>>().try_into().ok()?;
    let mut sha256 = [0; 32];
    for (i, byte) in sha256.iter_mut().enumerate() {
        *byte = u8::from_str_radix(sha.get(2 * i..2 * i + 2)?, 16).ok()?;
    }
    let modified = match nanos.parse().ok()? {
        0 => None,
        nanos => Some(UNIX_EPOCH + Duration::from_nanos(nanos)),
    };
    Some(Draft {
        file: file.into(),
        text: text.into(),
        bom: bom.parse().ok()?,
        line_endings: ENDINGS.iter().find(|(_, n)| *n == ends)?.0,
        version: Version { size: size.parse().ok()?, modified, sha256 },
    })
}
