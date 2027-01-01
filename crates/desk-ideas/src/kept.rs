//! What the program keeps itself, in one small file of its data folder: the ideas that are in no
//! file of a project, which file each project has for them, and what is typed and not kept yet. A
//! file that does not open is never written over; the user puts it aside himself.

use crate::file::{self, InFile, Why};
use crate::item::{self, Item, LONGEST};
use desk_files::Root;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

pub const FILE: &str = "ideas.json";
/// The next file until it is whole.
const NEXT: &str = "ideas.json.new";
/// A higher one is made by a later program, and this one does not touch it.
const FORM: u32 = 1;
/// Of those kept here. Each writing writes them all.
const MOST: usize = 2_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Idea {
    pub number: u64,
    /// Nothing: for none.
    pub project: Option<i64>,
    #[serde(flatten)]
    pub item: Item,
    /// Why it did not go into the file of its project.
    #[serde(default)]
    pub why: Option<Why>,
}

/// What is typed in the field and is no idea yet.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draft {
    pub project: Option<i64>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    form: u32,
    next: u64,
    pub ideas: Vec<Idea>,
    /// By project, from its folder, with `/`.
    pub files: BTreeMap<i64, String>,
    pub draft: Draft,
}

impl Default for Kept {
    fn default() -> Self {
        Self { form: FORM, next: 1, ideas: vec![], files: BTreeMap::new(), draft: Draft::default() }
    }
}

/// What was not done. The words are for the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Fault {
    Empty,
    TooLong,
    TooMany,
    /// Not an hour as the page writes it.
    BadHour,
    /// The idea is not there any more, or not as it was.
    Changed,
    /// The file of the program does not open.
    Damaged,
    /// It was written by a later version.
    Newer,
    /// Windows did not write or read it, with its words.
    Disk {
        said: String,
    },
    File {
        why: Why,
    },
}

impl From<Why> for Fault {
    fn from(why: Why) -> Self {
        Self::File { why }
    }
}

/// What became of the ideas that were to go into the file of a project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Put {
    /// The file of the project, when it is there.
    pub file: Option<String>,
    /// Why it stays in the program, although the project has a file.
    pub why: Option<Why>,
}

/// What the program knows of its projects.
pub trait Projects {
    fn root(&self, project: i64) -> Result<Root, Why>;
    /// Whether the editor holds a text for this file that is not saved.
    fn is_unsaved(&self, project: i64, file: &str) -> bool;
}

/// One for the whole program.
pub struct Ideas {
    folder: PathBuf,
    /// Held while the file of the program is written, and never while the disk of a project is
    /// asked: that one can be away.
    alone: Mutex<()>,
}

impl Ideas {
    pub fn new(folder: &Path) -> Self {
        Self { folder: folder.into(), alone: Mutex::new(()) }
    }

    fn alone(&self) -> MutexGuard<'_, ()> {
        self.alone.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn kept(&self) -> Result<Kept, Fault> {
        let bytes = match fs::read(self.folder.join(FILE)) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Kept::default()),
            Err(e) => return Err(disk(&e)),
        };
        let value: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(|_| Fault::Damaged)?;
        if value["form"].as_u64().is_some_and(|form| form > FORM.into()) {
            return Err(Fault::Newer);
        }
        serde_json::from_value(value).map_err(|_| Fault::Damaged)
    }

    /// In one step: after a sudden end the file is the old one or the new one.
    fn change<T>(&self, change: impl FnOnce(&mut Kept) -> Result<T, Fault>) -> Result<T, Fault> {
        let _alone = self.alone();
        let before = self.kept()?;
        let mut now = before.clone();
        let answer = change(&mut now)?;
        if now != before {
            let next = self.folder.join(NEXT);
            let put = || {
                let mut out = File::create(&next)?;
                out.write_all(&serde_json::to_vec_pretty(&now)?)?;
                out.sync_all()?;
                drop(out);
                fs::rename(&next, self.folder.join(FILE))
            };
            put().map_err(|e: io::Error| {
                // Ours, and only half of a file.
                let _ = fs::remove_file(&next);
                disk(&e)
            })?;
        }
        Ok(answer)
    }

    /// Kept here, whatever the disk of the project does; `to_file` with its number comes after it.
    /// `typed`: it comes from the field, which is empty after it.
    pub fn add(
        &self,
        project: Option<i64>,
        at: &str,
        text: &str,
        typed: bool,
    ) -> Result<u64, Fault> {
        let text = good(text)?;
        if !item::is_hour(at) {
            return Err(Fault::BadHour);
        }
        self.change(|kept| {
            if kept.ideas.len() >= MOST {
                return Err(Fault::TooMany);
            }
            let number = kept.next;
            kept.next += 1;
            let item = Item { at: at.into(), text };
            kept.ideas.push(Idea { number, project, item, why: None });
            if typed {
                kept.draft = Draft::default();
            }
            Ok(number)
        })
    }

    /// One of the ideas of this project, or all, into its file, when it has one. They leave the
    /// program only when they were read there; a sudden end before that leaves them in both, and
    /// the next time they are known and not written again.
    pub fn to_file(
        &self,
        projects: &impl Projects,
        project: i64,
        only: Option<u64>,
    ) -> Result<Put, Fault> {
        let kept = self.kept()?;
        let Some(file) = kept.files.get(&project).cloned() else { return Ok(Put::default()) };
        let goes =
            |idea: &Idea| idea.project == Some(project) && only.is_none_or(|n| n == idea.number);
        let ideas: Vec<_> = kept.ideas.into_iter().filter(goes).collect();
        let items: Vec<_> = ideas.iter().map(|idea| idea.item.clone()).collect();
        let done = if ideas.is_empty() {
            Ok(())
        } else if projects.is_unsaved(project, &file) {
            Err(Why::Unsaved)
        } else {
            projects.root(project).and_then(|root| file::add(&root, Path::new(&file), &items))
        };
        self.change(|kept| {
            // One that was changed here in the meantime is another than the one that went.
            match done {
                Ok(()) => kept.ideas.retain(|now| {
                    !ideas.iter().any(|gone| gone.number == now.number && gone.item == now.item)
                }),
                Err(why) => {
                    let stayed = kept
                        .ideas
                        .iter_mut()
                        .filter(|now| ideas.iter().any(|one| one.number == now.number));
                    stayed.for_each(|now| now.why = Some(why));
                }
            }
            Ok(())
        })?;
        Ok(Put { file: Some(file), why: done.err() })
    }

    pub fn keep_draft(&self, draft: Draft) -> Result<(), Fault> {
        if draft.text.chars().count() > LONGEST {
            return Err(Fault::TooLong);
        }
        self.change(|kept| {
            kept.draft = draft;
            Ok(())
        })
    }

    /// What stands in the file of a project. Nothing when it has none.
    pub fn in_file(&self, projects: &impl Projects, project: i64) -> Result<Option<InFile>, Fault> {
        let Some(file) = self.kept()?.files.remove(&project) else { return Ok(None) };
        Ok(Some(file::list(&projects.root(project)?, Path::new(&file))?))
    }

    /// From now on the ideas of this project go into this file, and those that are here with them.
    /// `new`: it is made, and one that is there is not touched.
    pub fn keep_in(
        &self,
        projects: &impl Projects,
        project: i64,
        file: &str,
        new: bool,
    ) -> Result<Put, Fault> {
        let (root, path) = (projects.root(project)?, Path::new(file));
        if new {
            file::make(&root, path)?;
        } else {
            file::list(&root, path)?;
        }
        self.change(|kept| {
            kept.files.insert(project, file.into());
            Ok(())
        })?;
        self.to_file(projects, project, None)
    }

    /// The file stays as it is. New ideas stay here.
    pub fn keep_here(&self, project: i64) -> Result<(), Fault> {
        self.change(|kept| {
            kept.files.remove(&project);
            let own = kept.ideas.iter_mut().filter(|idea| idea.project == Some(project));
            own.for_each(|idea| idea.why = None);
            Ok(())
        })
    }

    /// Of one that is kept here.
    pub fn rewrite(&self, number: u64, text: &str) -> Result<(), Fault> {
        let text = good(text)?;
        self.change(|kept| {
            of(kept, number)?.item.text = text;
            Ok(())
        })
    }

    /// One that is kept here goes to another project, or to none. `to_file` comes after it.
    pub fn give_to(&self, number: u64, project: Option<i64>) -> Result<(), Fault> {
        self.change(|kept| {
            let idea = of(kept, number)?;
            (idea.project, idea.why) = (project, None);
            Ok(())
        })
    }

    /// Of a project that is taken off the list: its ideas are here for none, and its file stays.
    pub fn without_project(&self, project: i64) -> Result<(), Fault> {
        self.change(|kept| {
            kept.files.remove(&project);
            for idea in kept.ideas.iter_mut().filter(|idea| idea.project == Some(project)) {
                (idea.project, idea.why) = (None, None);
            }
            if kept.draft.project == Some(project) {
                kept.draft.project = None;
            }
            Ok(())
        })
    }

    /// One that is kept here.
    pub fn remove(&self, number: u64) -> Result<(), Fault> {
        self.change(|kept| {
            of(kept, number)?;
            kept.ideas.retain(|idea| idea.number != number);
            Ok(())
        })
    }

    /// One of the file, only if it stands there as the page has it.
    pub fn remove_from_file(
        &self,
        projects: &impl Projects,
        project: i64,
        item: &Item,
    ) -> Result<(), Fault> {
        let file = self.kept()?.files.remove(&project).ok_or(Fault::Changed)?;
        if projects.is_unsaved(project, &file) {
            return Err(Why::Unsaved.into());
        }
        let gone = file::take_out(&projects.root(project)?, Path::new(&file), item)?;
        gone.then_some(()).ok_or(Fault::Changed)
    }

    /// Gives a file that does not open another name, beside the old one. One that opens by now is
    /// not touched, and neither is one of a later version.
    pub fn put_aside(&self) -> Result<(), Fault> {
        let _alone = self.alone();
        match self.kept() {
            Err(Fault::Damaged) => {}
            other => return other.map(drop),
        }
        let is_free = |to: &PathBuf| {
            fs::symlink_metadata(to).is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
        };
        let mut names = (1..).map(|n| self.folder.join(format!("ideas.damaged-{n}.json")));
        let free = names.find(is_free).expect("there is always a next number");
        fs::rename(self.folder.join(FILE), free).map_err(|e| disk(&e))
    }
}

fn of(kept: &mut Kept, number: u64) -> Result<&mut Idea, Fault> {
    kept.ideas.iter_mut().find(|idea| idea.number == number).ok_or(Fault::Changed)
}

fn good(text: &str) -> Result<String, Fault> {
    let text = item::clean(text);
    match text.chars().count() {
        0 => Err(Fault::Empty),
        n if n > LONGEST => Err(Fault::TooLong),
        _ => Ok(text),
    }
}

fn disk(e: &io::Error) -> Fault {
    Fault::Disk { said: e.to_string() }
}
