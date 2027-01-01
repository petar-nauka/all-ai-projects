//! What crosses to the web side. `src/bridge.ts` holds the same shapes.
use desk_files::{FileError, Goes, Kind, LineEndings, NotGone, Stamp, Version};
use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub type Answer<T> = Result<T, Problem>;

/// Why something was not done. The web side has the words for each code.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Problem {
    pub code: &'static str,
    /// Only for `other`: what Windows said.
    pub detail: Option<String>,
    /// Only for `conflict`: the version on disk now.
    pub on_disk: Option<Mark>,
}

impl Problem {
    pub fn new(code: &'static str) -> Self {
        Self { code, detail: None, on_disk: None }
    }
}

impl From<FileError> for Problem {
    fn from(e: FileError) -> Self {
        let code = match &e {
            FileError::OutsideRoot => "outsideRoot",
            FileError::BadName => "badName",
            FileError::NotFound => "notFound",
            FileError::FolderGone => "folderGone",
            FileError::NotAFolder => "notAFolder",
            FileError::NotAFile => "notAFile",
            FileError::AlreadyExists => "alreadyExists",
            FileError::ReadOnly => "readOnly",
            FileError::Locked => "locked",
            FileError::AccessDenied => "accessDenied",
            FileError::DiskFull => "diskFull",
            FileError::NotUtf8 => "notUtf8",
            FileError::NotAPicture => "notAPicture",
            FileError::TooLarge => "tooLarge",
            FileError::TooMany => "tooMany",
            FileError::Damaged => "damaged",
            FileError::InsideRoot => "insideRoot",
            FileError::Conflict { .. } => "conflict",
            FileError::Other(_) => "other",
        };
        let mut problem = Self::new(code);
        match e {
            FileError::Conflict { on_disk, .. } => problem.on_disk = Some((&on_disk).into()),
            FileError::Other(e) => problem.detail = Some(e.to_string()),
            _ => {}
        }
        problem
    }
}

/// How a file looks from outside, for `watch`, and whether it can be shown as a picture.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AboutFile {
    pub stamp: String,
    pub size: u64,
    pub picture: bool,
}

/// What becomes of a file that is given to its program. The web side reads the names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Opens {
    /// Windows has a program for it.
    Opens,
    /// It would run, install or set something, or could. It is not opened from here.
    Runs,
    NoProgram,
    /// A link that leads to a folder.
    Folder,
}

/// The version of a file, as the web side keeps it between a read and a save.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    pub size: u64,
    /// Milliseconds since 1970, to show.
    pub modified: Option<u64>,
    /// 64 hexadecimal digits.
    pub sha256: String,
    /// For `watch`.
    pub stamp: String,
}

impl From<&Version> for Mark {
    fn from(v: &Version) -> Self {
        let sha256 = v.sha256.iter().map(|b| format!("{b:02x}")).collect();
        Self { size: v.size, modified: millis(v.modified), sha256, stamp: stamp_text(v.stamp()) }
    }
}

impl TryFrom<Mark> for Version {
    type Error = Problem;

    fn try_from(mark: Mark) -> Answer<Self> {
        let bad = || Problem::new("badVersion");
        let digits = mark.sha256.as_bytes();
        if digits.len() != 64 {
            return Err(bad());
        }
        let mut sha256 = [0; 32];
        for (byte, pair) in sha256.iter_mut().zip(digits.chunks(2)) {
            let pair = std::str::from_utf8(pair).map_err(|_| bad())?;
            *byte = u8::from_str_radix(pair, 16).map_err(|_| bad())?;
        }
        let modified = mark.modified.map(|ms| UNIX_EPOCH + Duration::from_millis(ms));
        Ok(Self { size: mark.size, modified, sha256 })
    }
}

/// A text that was not saved, for the file at `path`. `version` is that of the file when the
/// text was taken from it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Draft {
    pub path: String,
    pub text: String,
    pub bom: bool,
    pub endings: Endings,
    pub version: Mark,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Drafted {
    pub path: String,
    /// Milliseconds since 1970.
    pub written: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DraftList {
    pub drafts: Vec<Drafted>,
    /// Told once: they are set aside.
    pub damaged: usize,
    pub unreadable: usize,
}

/// How a file or folder looked, as text that the web side only keeps and compares. The time is
/// whole here: a number of JavaScript cannot hold it.
pub fn stamp_text(stamp: Stamp) -> String {
    let nanos = stamp.modified.and_then(|t| Some(t.duration_since(UNIX_EPOCH).ok()?.as_nanos()));
    format!("{}:{}", nanos.unwrap_or(0), stamp.size)
}

/// `None` for the empty text and for anything that is no stamp.
pub fn stamp_from(text: &str) -> Option<Stamp> {
    let (nanos, size) = text.split_once(':')?;
    let modified = match nanos.parse().ok()? {
        0 => None,
        nanos => Some(UNIX_EPOCH + Duration::from_nanos(nanos)),
    };
    Some(Stamp { modified, size: size.parse().ok()? })
}

pub fn millis(time: Option<SystemTime>) -> Option<u64> {
    Some(time?.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64)
}

/// What goes to the Recycle Bin: the numbers of the question, given back with the press. A folder
/// does not count itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Going {
    pub kind: What,
    pub files: usize,
    pub folders: usize,
    pub links: usize,
}

impl From<Goes> for Going {
    fn from(goes: Goes) -> Self {
        let Goes { kind, files, folders, links } = goes;
        Self { kind: kind.into(), files, folders, links }
    }
}

impl From<Going> for Goes {
    fn from(going: Going) -> Self {
        let Going { kind, files, folders, links } = going;
        let kind = match kind {
            What::Folder => Kind::Folder,
            What::File => Kind::File,
            What::Link => Kind::Link,
        };
        Self { kind, files, folders, links }
    }
}

/// Why something did not go to the Recycle Bin. `src/going.ts` has the words.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Stopped {
    pub code: &'static str,
    /// As in `Problem`.
    pub detail: Option<String>,
    /// What stands in the way inside the folder. The code says why.
    pub path: Option<String>,
    /// With `changed` what would go now, with `partly` what is left.
    pub goes: Option<Going>,
}

impl From<Problem> for Stopped {
    fn from(e: Problem) -> Self {
        Self { code: e.code, detail: e.detail, path: None, goes: None }
    }
}

impl From<NotGone> for Stopped {
    fn from(e: NotGone) -> Self {
        let (code, goes) = match e {
            NotGone::Not(e) => return Problem::from(e).into(),
            NotGone::Inside { path, why } => {
                let path = Some(path.to_string_lossy().replace('\\', "/"));
                return Self { path, ..Problem::from(*why).into() };
            }
            NotGone::Kept => ("kept", None),
            NotGone::Changed(now) => ("changed", Some(now.into())),
            NotGone::NoBin => ("noBin", None),
            NotGone::TooLong => ("pathTooLong", None),
            NotGone::Partly(left) => ("partly", Some(left.into())),
            NotGone::Unsure => ("unsure", None),
        };
        Self { code, detail: None, path: None, goes }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum What {
    Folder,
    File,
    Link,
}

impl From<Kind> for What {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Folder => Self::Folder,
            Kind::File => Self::File,
            Kind::Link => Self::Link,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    pub name: String,
    pub kind: What,
    pub size: u64,
    pub modified: Option<u64>,
    /// The name holds characters that are not valid text. It is shown and cannot be opened.
    pub broken: bool,
}

/// The answer to a list, after its rows.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Listed {
    /// How many rows were given.
    pub count: usize,
    pub stamp: String,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "as", rename_all = "camelCase")]
pub enum Reading {
    Text {
        text: String,
        bom: bool,
        endings: Endings,
        version: Mark,
    },
    /// Not for editing.
    NotUtf8,
    TooLarge {
        size: u64,
        limit: u64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Endings {
    None,
    Lf,
    CrLf,
    Cr,
    Mixed,
}

impl From<LineEndings> for Endings {
    fn from(endings: LineEndings) -> Self {
        match endings {
            LineEndings::None => Self::None,
            LineEndings::Lf => Self::Lf,
            LineEndings::CrLf => Self::CrLf,
            LineEndings::Cr => Self::Cr,
            LineEndings::Mixed => Self::Mixed,
        }
    }
}

impl From<Endings> for LineEndings {
    fn from(endings: Endings) -> Self {
        match endings {
            Endings::None => Self::None,
            Endings::Lf => Self::Lf,
            Endings::CrLf => Self::CrLf,
            Endings::Cr => Self::Cr,
            Endings::Mixed => Self::Mixed,
        }
    }
}

/// The encoding in which a file is shown for viewing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Shown {
    #[serde(rename = "utf-8")]
    Utf8,
    #[serde(rename = "windows-1251")]
    Windows1251,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Viewing {
    pub text: String,
    pub size: u64,
    pub truncated: bool,
    pub stamp: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hit {
    /// Inside the root, with `/` between the names.
    pub path: String,
    pub kind: What,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Ended {
    pub cancelled: bool,
    /// How many hits were given.
    pub found: usize,
    pub unreadable: usize,
}

/// Folders and files are watched apart: they are shown by two parts of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Who {
    Folders,
    Files,
}

/// Something to watch, and how it looked when it was read. Without a stamp the first look
/// tells what is there.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Seen {
    pub path: String,
    pub stamp: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Changed {
    pub path: String,
    /// The same text as a new reading gives. Empty: it is gone.
    pub stamp: String,
}

/// What was found in one file.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Inside {
    pub path: String,
    pub lines: Vec<InLine>,
    /// The file has more such lines.
    pub more: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InLine {
    /// From 1.
    pub number: usize,
    /// In units of UTF-16, as the web side counts.
    pub column: usize,
    pub before: String,
    pub hit: String,
    pub after: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EndedInside {
    pub cancelled: bool,
    /// How many files with their lines were given.
    pub given: usize,
    /// How many lines are in them.
    pub found: usize,
    /// How many files were looked into.
    pub files: usize,
    pub too_large: usize,
    pub not_text: usize,
    pub unreadable: usize,
}
