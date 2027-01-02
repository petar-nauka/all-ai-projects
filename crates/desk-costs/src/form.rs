//! What stands in the file.

use crate::Sum;
use desk_day::{Date, Time};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The form that this version writes. A file with a higher one is of a later version and is left alone.
pub(crate) const FORM: u32 = 1;

/// The names are short, as each row has them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct File {
    pub form: u32,
    pub since: Since,
    /// The last day whose hours are written whole.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counted: Option<Date>,
    /// The user does not want tokens and money to be counted.
    #[serde(default, skip_serializing_if = "is_false")]
    pub off: bool,
    #[serde(default)]
    pub days: BTreeMap<Date, Day>,
    /// What had been spent before anything was written here. It has no day.
    #[serde(default)]
    pub undated: Vec<Undated>,
    /// By session, by the number of the conversation and by counter: the total up to which it was counted.
    #[serde(default)]
    pub last: BTreeMap<i64, BTreeMap<String, BTreeMap<String, Sum>>>,
    /// The tasks of helpers that were counted, as long as their own file has them.
    #[serde(default)]
    pub helpers: BTreeSet<u64>,
}

fn is_false(what: &bool) -> bool {
    !what
}

/// From which day each part is whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Since {
    /// Nothing until there is a day with a record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hours: Option<Date>,
    pub tokens: Date,
}

/// All times are in milliseconds.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Day {
    /// The time in which at least one session of the project worked.
    pub projects: BTreeMap<i64, Time>,
    /// The same for each account in a project.
    pub accounts: BTreeMap<i64, BTreeMap<String, Time>>,
    pub sessions: Vec<Worked>,
    pub spent: Vec<Spent>,
}

/// What a session did on one day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Worked {
    pub s: i64,
    pub p: i64,
    /// The account and the program. Nothing for a session that was gone before this was written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub a: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub g: Option<String>,
    pub works: Time,
    pub waits: Time,
    pub turns: usize,
    /// It told what it does. Without it its time of work is not known.
    pub heard: bool,
}

/// What a session spent on one day with one model. What had no price stands in a row of its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spent {
    pub s: i64,
    pub p: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub a: Option<String>,
    pub g: String,
    /// The platform in our own word. It stays when the account is removed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<String>,
    pub m: String,
    /// There was more: until now it is not known.
    #[serde(default, skip_serializing_if = "is_false")]
    pub least: bool,
    #[serde(flatten)]
    pub sum: Sum,
}

pub type Undated = Spent;

impl Spent {
    pub(crate) fn is_one_with(&self, other: &Self) -> bool {
        let key = |one: &Self| (one.s, one.p, one.sum.cost.is_some());
        key(self) == key(other)
            && self.a == other.a
            && self.g == other.g
            && self.on == other.on
            && self.m == other.m
    }
}

impl File {
    pub(crate) fn new(today: Date) -> Self {
        Self {
            form: FORM,
            since: Since { hours: None, tokens: today },
            counted: None,
            off: false,
            days: BTreeMap::new(),
            undated: vec![],
            last: BTreeMap::new(),
            helpers: BTreeSet::new(),
        }
    }
}
