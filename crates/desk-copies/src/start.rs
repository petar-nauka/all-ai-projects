//! What the copy and the project have in common. A file that was taken is from then on the start for both, and
//! after a return of the project an earlier start can hold again. No disk is read here.

use crate::record::Record;
use desk_parcel::names::folded;
use desk_versions::{Is, State, Three, Why};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// A file with the name that it had. `None`: there was none.
pub type Then = Option<(String, Is)>;

/// While the project had the one, the other was the start. They differ for a file that both had changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Once {
    pub project: Then,
    pub start: Then,
}

pub type Earlier = BTreeMap<String, Vec<Once>>;

type Files = BTreeMap<String, (String, Is)>;

fn files(state: &State) -> Files {
    state.files.iter().map(|(path, is)| (folded(path), (path.clone(), is.clone()))).collect()
}

/// Only the last name counts: a folder written otherwise is the same one.
fn same(one: &Then, other: &Then) -> bool {
    let name = |path: &str| path.rsplit('/').next().unwrap_or_default().to_owned();
    match (one, other) {
        (None, None) => true,
        (Some(one), Some(other)) => one.1 == other.1 && name(&one.0) == name(&other.0),
        _ => false,
    }
}

/// Whether it was seen there and not compared. What did not open may open the next time.
fn left(state: &State, known: &str) -> Option<Why> {
    let within = |folder: &str| {
        known.strip_prefix(folder).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    };
    state.left.iter().find(|left| within(&folded(&left.path))).map(|left| left.why)
}

/// The start from then, when the project has again what it had. Where there were two, the one that tells him of a
/// change in both.
fn held(all: &[Once], now: &Then) -> Option<Then> {
    let fit = || all.iter().filter(|one| same(&one.project, now));
    let both = fit().find(|one| !same(&one.start, now));
    both.or_else(|| fit().next()).map(|one| one.start.clone())
}

impl Record {
    /// `had`: what the project had while `was` was the start.
    fn set(&mut self, known: &str, was: Then, is: Then, had: Then) {
        if let Some((path, _)) = &was {
            self.start.files.remove(path);
        }
        if let Some((path, is)) = is {
            self.start.files.insert(path, is);
        }
        let earlier = self.earlier.entry(known.to_owned()).or_default();
        for project in [had, was.clone()] {
            let once = Once { project, start: was.clone() };
            if !earlier.contains(&once) {
                earlier.push(once);
            }
        }
    }

    /// Where both have the same file, that file is a right start. After a return the start is again
    /// the one that held when the project was so. Says whether the start moved.
    pub fn follow(&mut self, copy: &State, project: &State) -> bool {
        let [then, mine, now] = [&self.start, copy, project].map(files);
        let mut paths: BTreeSet<_> =
            [&then, &mine, &now].into_iter().flat_map(Files::keys).collect();
        let earlier = self.earlier.clone();
        if self.returned {
            paths.extend(earlier.keys());
        }
        let (mut moved, mut unread) = (false, false);
        for path in paths {
            let whys = [left(copy, path), left(project, path)];
            if whys.iter().any(Option::is_some) {
                unread |= whys.contains(&Some(Why::Unread)) && earlier.contains_key(path);
                continue;
            }
            let [was, mine, now] = [&then, &mine, &now].map(|all| all.get(path).cloned());
            if same(&was, &now) {
                continue;
            }
            let next = if same(&mine, &now) {
                Some(now)
            } else {
                earlier.get(path).filter(|_| self.returned).and_then(|all| held(all, &now))
            };
            if let Some(next) = next.filter(|next| !same(next, &was)) {
                self.set(path, was.clone(), next, was);
                moved = true;
            }
        }
        self.returned &= unread;
        moved
    }

    /// These were taken, so the project has them as the copy has.
    pub fn taken(&mut self, list: &Three, paths: &[String], copy: &State) {
        let mut wait: Vec<_> = paths.iter().map(|path| folded(path)).collect();
        let lines = [&list.gone, &list.changed, &list.come, &list.both];
        let lines: BTreeMap<_, _> =
            lines.into_iter().flatten().map(|line| (folded(&line.path), line)).collect();
        let (then, mine) = (files(&self.start), files(copy));
        let mut done = BTreeSet::new();
        while let Some(path) = wait.pop() {
            let Some(line) = lines.get(&path) else { continue };
            if done.insert(path.clone()) {
                wait.extend(line.needs.iter().map(|one| folded(one)));
                let name = line.was.as_ref().unwrap_or(&line.path);
                let had = line.project.clone().map(|is| (name.clone(), is));
                self.set(&path, then.get(&path).cloned(), mine.get(&path).cloned(), had);
            }
        }
    }
}
