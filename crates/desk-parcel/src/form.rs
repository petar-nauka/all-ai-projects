//! What is in the file, as a fixed list. A field that is not here goes nowhere.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

/// A higher one is made by a later program, and this one does not read it.
pub const FORM: u32 = 1;
/// Begins the words at the end of the file. After it: the form, and the sum of `sums.json`.
pub const MARK: &str = "Project Desk parcel ";
pub const README: &str = "ПРОЧЕТИ.txt";
pub const ABOUT: &str = "parcel.json";
pub const SUMS: &str = "sums.json";
/// Kept for the tasks, which this version neither writes nor takes.
pub const TASKS: &str = "tasks.json";

/// A program and the name that the user gave to his account of it. Never its email.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    /// As the program calls itself: `Claude Code` or `Codex`.
    pub program: String,
    pub name: String,
    /// Nothing for one in which a person logs in. The first files did not have it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other: Option<Other>,
}

/// The model of another maker that answers there, paid with a key. Of the key itself nothing, not
/// even its name or its number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Other {
    pub service: String,
    pub model: String,
}

impl Account {
    /// The program and the name are the account; `other` is only said of it.
    fn who(&self) -> (&str, &str) {
        (&self.program, &self.name)
    }
}

impl PartialEq for Account {
    fn eq(&self, other: &Self) -> bool {
        self.who() == other.who()
    }
}

impl Eq for Account {}

impl Hash for Account {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.who().hash(state);
    }
}

impl PartialOrd for Account {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Account {
    fn cmp(&self, other: &Self) -> Ordering {
        self.who().cmp(&other.who())
    }
}

/// An account of this computer, and what the kept conversations call it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Known {
    pub id: String,
    pub account: Account,
}

impl Known {
    /// Whether an account of a file is this one. The numbers are not the same on two computers, so
    /// the program and the name say it; upper and lower case are one name, as in Project Desk.
    pub fn is(&self, account: &Account) -> bool {
        self.account.program == account.program
            && self.account.name.trim().to_lowercase() == account.name.trim().to_lowercase()
    }
}

/// A project without its folder on this computer. `K` tells its sessions apart: the number in
/// the database here, and in the file a mark that no other session has.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project<K> {
    pub name: String,
    pub group: String,
    /// The name of the folder, without the way to it.
    pub folder: String,
    pub account: Account,
    pub allowed: Vec<Account>,
    pub panels: Option<Panels>,
    pub left: Option<Left<K>>,
    pub open: Option<OpenFiles>,
    pub sessions: Vec<Session<K>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Session<K> {
    pub id: K,
    pub name: String,
    pub account: Account,
    /// `terminal` or `conversation`.
    pub way: String,
    pub closed: bool,
    pub lead: bool,
    pub chosen: bool,
    pub model: Option<String>,
    pub effort: Option<String>,
    /// In milliseconds since 1970, as `started`.
    pub used: i64,
    pub started: Option<i64>,
    /// The number that the program gave to its conversation. It leads to something only on the
    /// computer on which the file was made.
    pub conversation: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Panels {
    pub widths: [f64; 3],
    pub folded: [bool; 3],
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenFiles {
    pub folders: Vec<String>,
    pub files: Vec<String>,
    pub front: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Left<K> {
    pub plain: Vec<PlainTab>,
    pub shown: Option<u32>,
    pub tasks: bool,
    pub changes: bool,
    /// The first files did not have it.
    #[serde(default)]
    pub table: bool,
    /// The two tabs side by side, left and right.
    pub halves: Option<(Tab<K>, Tab<K>)>,
    pub part: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlainTab {
    pub number: u32,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Tab<K> {
    Session(K),
    Terminal(u32),
}

impl<K> Project<K> {
    /// The same project with its sessions called otherwise. Nothing when one of them has no name
    /// there. A tab of a session that is gone is left out.
    pub fn renamed<L>(&self, to: impl Fn(&K) -> Option<L>) -> Option<Project<L>> {
        let tab = |tab: &Tab<K>| match tab {
            Tab::Session(id) => to(id).map(Tab::Session),
            Tab::Terminal(number) => Some(Tab::Terminal(*number)),
        };
        let left = self.left.as_ref().map(|left| Left {
            plain: left.plain.clone(),
            shown: left.shown,
            tasks: left.tasks,
            changes: left.changes,
            table: left.table,
            halves: left.halves.as_ref().and_then(|(a, b)| Some((tab(a)?, tab(b)?))),
            part: left.part,
        });
        let sessions = self.sessions.iter().map(|s| Some(s.renamed(to(&s.id)?)));
        Some(Project {
            name: self.name.clone(),
            group: self.group.clone(),
            folder: self.folder.clone(),
            account: self.account.clone(),
            allowed: self.allowed.clone(),
            panels: self.panels,
            left,
            open: self.open.clone(),
            sessions: sessions.collect::<Option<_>>()?,
        })
    }
}

impl<K> Session<K> {
    pub fn renamed<L>(&self, id: L) -> Session<L> {
        Session {
            id,
            name: self.name.clone(),
            account: self.account.clone(),
            way: self.way.clone(),
            closed: self.closed,
            lead: self.lead,
            chosen: self.chosen,
            model: self.model.clone(),
            effort: self.effort.clone(),
            used: self.used,
            started: self.started,
            conversation: self.conversation.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Computer {
    pub mark: String,
    /// As Windows calls it.
    pub name: String,
}

/// `parcel.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct About {
    pub form: u32,
    /// The version of Project Desk.
    pub program: String,
    /// When it was made, in milliseconds since 1970.
    pub at: u64,
    pub computer: Computer,
    /// Of this file, and of those that this project was made into or brought from before it.
    pub number: String,
    pub before: Vec<String>,
    /// The same on every computer that has the project.
    pub mark: String,
    pub files: bool,
    pub git: bool,
    pub left_out: Vec<LeftOut>,
    pub project: Project<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct LeftOut {
    /// In the project, with `/` between the names.
    pub path: String,
    pub why: Why,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Why {
    /// Programs make it again.
    MadeAgain,
    /// It looks like a key, and he did not set its tick.
    Key,
    /// It is a login.
    Login,
    /// He took its tick off.
    NotChosen,
    Link,
    /// Its name cannot be written on every computer.
    Name,
    Unread,
    /// Git would start it by itself: a hook, or a setting.
    GitProgram,
    /// A part of a repository that belongs to one folder only, such as a second working copy.
    GitPart,
    /// The whole history, because it needs another folder or is in the middle of a merge.
    GitNotWhole,
    /// A kept text that is damaged.
    Damaged,
}

/// `sums.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sums {
    /// Every other part of the file, in their order.
    pub parts: Vec<Part>,
    /// By the path of each repository, how its history stands.
    pub git: BTreeMap<String, String>,
    /// By the mark of each session, how it and its text stand.
    pub sessions: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub name: String,
    pub len: u64,
    /// When it was changed last, in milliseconds since 1970.
    pub time: u64,
    pub sum: String,
}
