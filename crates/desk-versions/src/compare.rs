//! What a return to a version would change. It only reads.

use crate::look::{Left, Why, is_key, is_repository, open, place, within};
use crate::store::{Kept, sum_of};
use crate::win::Quiet;
use crate::{Go, Refused, Step, Versions};
use desk_changes::{Standing, Stop};
use desk_parcel::names::folded;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::io::ErrorKind;
use std::path::Path;

/// What a file holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Is {
    pub len: u64,
    pub sum: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    pub path: String,
    /// The name that it has now, when only the size of its letters is another.
    pub was: Option<String>,
    pub now: Option<Is>,
    pub then: Option<Is>,
}

/// Two that are equal are the same list: the press belongs to the one that was read.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Difference {
    /// They are there now and were not then.
    pub gone: Vec<Change>,
    pub changed: Vec<Change>,
    /// They were there then and are not now.
    pub come: Vec<Change>,
    pub same: usize,
    /// The version has them or names them, and they stay as they are now.
    pub stays: Vec<Left>,
    /// They prevent the return: something stands there that is not touched.
    pub blocked: Vec<Left>,
    /// Of the version.
    pub branch: Option<String>,
    pub commit: Option<String>,
    /// Of now. `None`: Git does not keep the project.
    pub git: Option<Standing>,
}

/// What stands in the place of a file now.
pub enum Stands {
    Nothing,
    File,
    Folder,
    /// A file where a folder has to be. Its path.
    Above(String),
    Link,
    /// Inside a repository of its own, which was not there then.
    Repository,
    Closed,
}

pub fn stands(root: &Path, path: &str) -> Stands {
    for (end, _) in path.match_indices('/').chain([(path.len(), "")]) {
        let last = end == path.len();
        match place(root, &path[..end]).symlink_metadata() {
            Err(e) if e.kind() == ErrorKind::NotFound => return Stands::Nothing,
            Err(_) => return Stands::Closed,
            Ok(about) if about.is_symlink() => return Stands::Link,
            Ok(about) if last && about.is_dir() => return Stands::Folder,
            Ok(_) if last => return Stands::File,
            Ok(about) if !about.is_dir() => return Stands::Above(path[..end].into()),
            Ok(_) if is_repository(&place(root, &path[..end])) => return Stands::Repository,
            Ok(_) => {}
        }
    }
    Stands::Nothing
}

impl Versions {
    /// What is different in the project from a version.
    pub fn compare(
        &self,
        project: i64,
        number: u64,
        folder: &Path,
        go: Go,
    ) -> Result<Difference, Refused> {
        let _quiet = Quiet::now();
        let root = self.root(folder)?;
        let version = self.store(project).read_whole(number)?;
        let mut step = Step { packs: false, done: 0, all: 0 };
        let seen = self.seen(&root, &Stop::default(), &mut || go(step))?;
        let mut all = Difference {
            branch: version.branch,
            commit: version.commit,
            git: seen.git,
            ..Difference::default()
        };
        // What is not read now could be in the way of anything in it.
        let closed = seen.unread.iter().map(|path| Left {
            path: path.clone(),
            folder: true,
            why: Why::Unread,
        });
        all.blocked.extend(closed);

        let now: HashMap<_, _> = seen.files.iter().map(|file| (folded(&file.path), file)).collect();
        let left: Vec<_> = seen.left.iter().map(|left| (folded(&left.path), left)).collect();
        let then: HashSet<_> = version.files.iter().map(|file| folded(&file.path)).collect();
        let named: HashMap<_, _> =
            version.left.iter().map(|left| (folded(&left.path), left)).collect();
        // One file and all folders above it.
        let covers = |known: &str| {
            let above = known.match_indices('/').map(|(end, _)| &known[..end]).chain([known]);
            above.into_iter().find_map(|path| named.get(path).copied())
        };

        let sizes = version.files.iter().filter_map(|file| now.get(&folded(&file.path)));
        let gone = now.iter().filter(|(known, _)| !then.contains(*known)).map(|(_, file)| file);
        step.all = sizes.chain(gone).map(|file| file.len).sum();
        let mut sum = |path: &str| -> Result<Option<Is>, Refused> {
            let mut stopped = false;
            let read = open(&root, path).and_then(|file| {
                sum_of(file, &mut |piece| {
                    step.done += piece.len() as u64;
                    stopped = !go(step);
                    if stopped { Err(ErrorKind::Other.into()) } else { Ok(()) }
                })
            });
            match read {
                _ if stopped => Err(Refused::Stopped),
                Ok((len, sum)) => Ok(Some(Is { len, sum })),
                Err(_) => Ok(None),
            }
        };

        let mut stays = BTreeSet::new();
        for Kept { path, len, sum: was, .. } in version.files {
            let known = folded(&path);
            let block = |why| Left { path: path.clone(), folder: false, why };
            if is_key(&path) {
                stays.insert(block(Why::Key));
                continue;
            }
            let then = Some(Is { len, sum: was });
            // A file of the project now, or one that Git was told since not to see: both are changed.
            let name = now.get(&known).map(|file| file.path.as_str());
            let ours = |(left, other): &&(String, &Left)| {
                other.why == Why::Program && within(&known, left)
            };
            if let Some((_, other)) = left.iter().find(ours) {
                all.blocked.push((*other).clone());
                continue;
            }
            let stand = if name.is_some() { Stands::File } else { stands(&root, &path) };
            match stand {
                Stands::File => {
                    let name = name.unwrap_or(&path);
                    let last = |path: &str| path.rsplit('/').next().unwrap_or_default().to_owned();
                    let case = last(name) != last(&path);
                    match sum(name)? {
                        None => all.blocked.push(block(Why::Unread)),
                        now if now == then && !case => all.same += 1,
                        now => {
                            let was = case.then(|| name.to_owned());
                            all.changed.push(Change { path, was, now, then });
                        }
                    }
                }
                Stands::Nothing => all.come.push(Change { path, was: None, now: None, then }),
                Stands::Repository => all.blocked.push(block(Why::Repository)),
                Stands::Link => all.blocked.push(block(Why::Link)),
                Stands::Closed => all.blocked.push(block(Why::Unread)),
                // The files in the way go, when they are files of the project and nothing else is there.
                Stands::Folder => {
                    match left.iter().find(|(left, _)| within(left, &known) || within(&known, left))
                    {
                        Some((_, other)) => all.blocked.push((*other).clone()),
                        None => all.come.push(Change { path, was: None, now: None, then }),
                    }
                }
                Stands::Above(file) => match left.iter().find(|(left, _)| *left == folded(&file)) {
                    Some((_, other)) => all.blocked.push((*other).clone()),
                    None => all.come.push(Change { path, was: None, now: None, then }),
                },
            }
        }
        for file in &seen.files {
            let known = folded(&file.path);
            if then.contains(&known) {
                continue;
            }
            if let Some(left) = covers(&known) {
                stays.insert(left.clone());
                continue;
            }
            match sum(&file.path)? {
                now @ Some(_) => {
                    let path = file.path.clone();
                    all.gone.push(Change { path, was: None, now, then: None });
                }
                None => all.blocked.push(Left {
                    path: file.path.clone(),
                    folder: false,
                    why: Why::Unread,
                }),
            }
        }
        all.stays = stays.into_iter().collect();
        all.blocked.sort();
        all.blocked.dedup();
        Ok(all)
    }
}
