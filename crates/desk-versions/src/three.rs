//! What a copy of the project changed since its start, beside what the project changed meanwhile. It reads no disk
//! and writes nothing: it is asked of three states that were read before.

use crate::compare::Is;
use crate::look::Left;
use desk_parcel::names::folded;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

/// A folder as it was read. **A file of the start that is there belongs in `files`, or in `left` when it is not
/// compared,** also when Git no longer lists it: what is in neither counts as gone.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub files: BTreeMap<String, Is>,
    /// Folders with nothing in them.
    pub empty: Vec<String>,
    /// It is there and is not compared: a folder with all that is in it. One that did not open belongs here too,
    /// with `Why::Unread`.
    pub left: Vec<Left>,
}

/// A file with the name that it has.
#[derive(Clone, Copy)]
struct Held<'a> {
    path: &'a str,
    is: &'a Is,
}

/// One path in the three. `None`: no file stands there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub path: String,
    /// The name in the project, when only the size of its letters is another.
    pub was: Option<String>,
    pub start: Option<Is>,
    pub copy: Option<Is>,
    pub project: Option<Is>,
    /// Files of the project that have to go with it: they stand where this one, or a folder above it, has to be.
    pub needs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Way {
    /// What is never touched in the project.
    Left { left: Left },
    /// A file of the project that stays.
    File { path: String },
    /// An empty folder of the project in the place of a file.
    Folder { path: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Blocked {
    pub path: String,
    pub way: Way,
}

/// Two that are equal are the same list: the press belongs to the one that was read.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Three {
    /// Only the copy changed these three. What the taking does in the project: they go, change, or come.
    pub gone: Vec<Line>,
    pub changed: Vec<Line>,
    pub come: Vec<Line>,
    /// Both changed it, each in another way. Never taken by itself.
    pub both: Vec<Line>,
    /// The copy changed it, and in the project something stands in the way that is not touched.
    pub blocked: Vec<Blocked>,
    /// The copy has them and the start did not say so, or they were files then. Not offered.
    pub named: Vec<Left>,
}

enum At<'a> {
    File(Held<'a>),
    Left(&'a Left),
    Nothing,
}

struct Known<'a> {
    files: BTreeMap<String, Held<'a>>,
    left: BTreeMap<String, &'a Left>,
    empty: BTreeMap<String, &'a String>,
}

/// All that lies in `folder`, not itself.
fn below<'m, T>(
    all: &'m BTreeMap<String, T>,
    folder: &str,
) -> impl Iterator<Item = (&'m String, &'m T)> + use<'m, T> {
    let begin = format!("{folder}/");
    all.range(begin.clone()..).take_while(move |(path, _)| path.starts_with(&begin))
}

/// The folders on the way to `path`, the highest first.
fn above(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/').map(|(end, _)| &path[..end])
}

impl<'a> Known<'a> {
    fn of(state: &'a State) -> Self {
        Self {
            files: state.files.iter().map(|(path, is)| (folded(path), Held { path, is })).collect(),
            left: state.left.iter().map(|one| (folded(&one.path), one)).collect(),
            empty: state.empty.iter().map(|one| (folded(one), one)).collect(),
        }
    }

    /// `path` is folded.
    fn at(&self, path: &str) -> At<'a> {
        if let Some(file) = self.files.get(path) {
            return At::File(*file);
        }
        let left = above(path).chain([path]).find_map(|one| self.left.get(one).copied());
        left.map_or(At::Nothing, At::Left)
    }

    /// What stands where a file `path` or a folder on the way to it has to be.
    fn in_the_way(&self, path: &str) -> Vec<Way> {
        let file = |one: &Held| Way::File { path: one.path.into() };
        let on_the_way = above(path).filter_map(|one| self.files.get(one)).map(file);
        let files = below(&self.files, path).map(|(_, one)| file(one));
        let left = below(&self.left, path).map(|(_, one)| Way::Left { left: (*one).clone() });
        let itself = self.empty.get_key_value(path);
        let empty = below(&self.empty, path).chain(itself);
        let empty = empty.map(|(_, one)| Way::Folder { path: (*one).clone() });
        on_the_way.chain(files).chain(left).chain(empty).collect()
    }
}

fn name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or_default()
}

/// The same bytes under the same name, or no file in both.
fn same(one: Option<Held>, other: Option<Held>) -> bool {
    match (one, other) {
        (None, None) => true,
        (Some(one), Some(other)) => one.is == other.is && name(one.path) == name(other.path),
        _ => false,
    }
}

/// `start` is what both began from. What only the project changed is in no list: it stays.
pub fn three(start: &State, copy: &State, project: &State) -> Three {
    let [then, mine, now] = [start, copy, project].map(Known::of);
    let mut all = Three::default();
    let paths =
        then.files.keys().chain(mine.files.keys().filter(|path| !then.files.contains_key(*path)));
    for path in paths {
        let was = then.files.get(path).copied();
        let has = match mine.at(path) {
            At::File(file) => Some(file),
            At::Nothing => None,
            // It is there, and we cannot say what it is: no "gone" and no "changed".
            At::Left(left) => {
                all.named.push(left.clone());
                continue;
            }
        };
        if same(was, has) {
            continue;
        }
        let shown = has.or(was).map(|one| one.path.to_owned()).unwrap_or_default();
        let is = match now.at(path) {
            At::File(file) => Some(file),
            At::Nothing => None,
            At::Left(left) => {
                all.blocked.push(Blocked { path: shown, way: Way::Left { left: left.clone() } });
                continue;
            }
        };
        if same(is, has) {
            continue;
        }
        let what = |one: Option<Held>| one.map(|one| one.is.clone());
        let other = is.filter(|is| has.is_some_and(|has| name(is.path) != name(has.path)));
        let line = Line {
            path: shown,
            was: other.map(|one| one.path.into()),
            start: what(was),
            copy: what(has),
            project: what(is),
            needs: vec![],
        };
        match (is, has) {
            _ if !same(is, was) => all.both.push(line),
            (Some(_), None) => all.gone.push(line),
            (Some(_), Some(_)) => all.changed.push(line),
            _ => all.come.push(line),
        }
    }

    // A file comes only where nothing stands, or where all that stands goes with it.
    let goes: HashSet<String> = all.gone.iter().map(|line| folded(&line.path)).collect();
    let mut blocked = vec![];
    for lines in [&mut all.come, &mut all.both] {
        lines.retain_mut(|line| {
            if line.copy.is_none() || line.project.is_some() {
                return true;
            }
            for way in now.in_the_way(&folded(&line.path)) {
                match way {
                    Way::File { path } if goes.contains(&folded(&path)) => line.needs.push(path),
                    way => {
                        blocked.push(Blocked { path: line.path.clone(), way });
                        return false;
                    }
                }
            }
            true
        });
    }
    all.blocked.extend(blocked);

    let new = mine.left.iter().filter(|(path, _)| {
        !above(path).chain([path.as_str()]).any(|one| then.left.contains_key(one))
    });
    all.named.extend(new.map(|(_, left)| (*left).clone()));
    all.named.sort();
    all.named.dedup();
    for lines in [&mut all.gone, &mut all.changed, &mut all.come, &mut all.both] {
        lines.sort_by(|a, b| a.path.cmp(&b.path));
    }
    all.blocked.sort_by(|a, b| (&a.path, &a.way).cmp(&(&b.path, &b.way)));
    all
}
