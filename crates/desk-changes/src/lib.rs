//! Which files of a project differ from its last commit, and the two texts of one. It only
//! reads. See README.md.
#![cfg(windows)]

mod git;
mod place;
mod state;
mod text;
mod win;

pub use git::Git;
pub use text::TEXT_LIMIT;

use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// How many files are listed. The rest are only counted.
pub const LIST_LIMIT: usize = 500;

/// Gives a question up from another thread.
#[derive(Debug, Clone, Default)]
pub struct Stop(Arc<AtomicBool>);

impl Stop {
    pub fn now(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn asked(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// Why there is nothing to show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum Unseen {
    /// No `git.exe` in the folders of `PATH`.
    NoGit,
    NoRepository,
    /// The reason is in Bulgarian. For a fault that is not known here it ends with the words
    /// of Git, which can hold a path: they are for the panel and for nothing else.
    Refused {
        why: String,
    },
    /// The question was given up.
    Stopped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Changes {
    /// `None`: no branch is open.
    pub branch: Option<String>,
    /// The short number of the last commit. `None`: there is none yet.
    pub commit: Option<String>,
    /// The project is a folder of a larger repository. Only its own files are listed.
    pub above: bool,
    /// At most `LIST_LIMIT`: conflicts, then what Git follows, then what is only new.
    pub files: Vec<File>,
    /// Of all, the unlisted too. A kind without files is not in it.
    pub counts: BTreeMap<Kind, usize>,
    /// How many are not listed.
    pub more: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct File {
    /// From the folder of the project, with `/`.
    pub path: String,
    /// The old name of a renamed one, from the folder of the project.
    pub was: Option<String>,
    pub kind: Kind,
    pub taken: Taken,
    /// `.env` and the like, by the name or by the old name. Its text is never read.
    pub secret: bool,
    /// Another repository inside this one.
    pub folder: bool,
    /// Git is set to pass it through a program before it compares. The program was not
    /// started, so the file can be listed without a real change.
    pub filtered: bool,
}

/// What of a project Git keeps or would keep, for who copies it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    /// Those that it follows, also when they are gone from the disk, and the new ones. A repository inside
    /// the project ends with `/`, or has the name of its folder.
    pub files: Vec<String>,
    /// What it is told not to see. A folder with nothing else in it stands once and ends with `/`.
    pub ignored: Vec<String>,
}

/// Where a repository stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Standing {
    pub branch: Option<String>,
    /// The whole number of the last commit.
    pub commit: Option<String>,
    /// What was begun and not ended.
    pub middle: Option<Middle>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Middle {
    Merge,
    Rebase,
    Pick,
    Revert,
    Bisect,
    /// Another Git writes now, or one that fell has left its `index.lock`.
    Locked,
}

/// What a day left in a project. Who did it is not known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfDay {
    /// Of the files that differ from the last commit, those written on that day by the clock of
    /// the disk. A deleted one has no hour any more and is not among them.
    pub files: usize,
    /// The list was longer than [`LIST_LIMIT`]: there can be more of them.
    pub more: bool,
    /// Of this branch, by the hour of the commit, whoever made it.
    pub commits: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Conflict,
    Changed,
    Renamed,
    /// Already given to Git, and not in the last commit.
    Added,
    Deleted,
    /// Git does not follow it yet.
    New,
}

/// How much of the change is already taken for the next commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Taken {
    No,
    Part,
    Whole,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Texts {
    /// In the last commit.
    pub old: Side,
    /// On the disk now.
    pub new: Side,
    /// Said when no line differs. `None` too when one of the two is no text.
    pub same: Option<Same>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Side {
    /// There is no such file here.
    None,
    /// As it is, with its own ends of lines. Only the mark at the start is taken off.
    Text {
        text: String,
        bom: bool,
        ends: Ends,
    },
    NotText,
    /// Neither UTF-8 nor something with the signs of a file that is no text.
    Encoding,
    TooLarge {
        size: u64,
    },
    /// A link of the file system. Git compares where it leads, not what is there.
    Link,
    /// The commit names it, but this copy of the repository was made without it. It is not
    /// fetched.
    Missing,
    /// Another repository, or a folder.
    Folder,
    /// It leads out of the project and is not read.
    Outside,
    /// `.env` and the like. Not read.
    Secret,
    /// It is there, and Windows does not let it be read.
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Ends {
    /// One line without an end.
    None,
    Lf,
    CrLf,
    Cr,
    Mixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Same {
    /// The contents too: only the name or a right differs.
    Whole,
    /// Only the mark at the start of the file differs.
    Bom,
    /// Only the ends of the lines differ.
    Ends,
}
