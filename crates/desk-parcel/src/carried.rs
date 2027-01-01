//! What this computer remembers of the files that a project was made into or brought from: marks
//! that are the same on every computer, and how the project stood in each of the last files. By
//! them it is told what is newer here and what is newer there.

use crate::form::{About, Computer, Sums, Why};
use crate::kept::is_mark;
use crate::{Parcel, Parcels, disk};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::path::{Path, PathBuf};
use std::{fs, io};

const FOLDER: &str = "carried";
/// So many files are remembered by their numbers, and so many of them with all that was in them.
pub const NUMBERS: usize = 200;
const STATES: usize = 20;

/// Of one project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    pub mark: String,
    /// On this computer. A database that is begun anew counts from 1 again: a project with this
    /// number and another folder is another one.
    pub folder: String,
    /// The marks of its sessions, by their numbers here.
    pub sessions: BTreeMap<i64, String>,
    /// The numbers of the files, the oldest first.
    pub files: Vec<String>,
}

/// How a project stood in one file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    /// The sum of each file by its path. Nothing when the files were not in it.
    pub files: Option<BTreeMap<String, String>>,
    pub git: BTreeMap<String, String>,
    pub sessions: BTreeMap<String, String>,
    pub drafts: BTreeMap<String, String>,
    /// What was in the project and not in the file. It never counts as gone.
    pub left_out: Vec<String>,
}

impl State {
    pub fn of(about: &About, sums: &Sums) -> Self {
        let of = |area: &str| -> BTreeMap<String, String> {
            let own = |part: &crate::form::Part| {
                let path = part.name.strip_prefix(area)?;
                (!path.ends_with('/')).then(|| (path.to_string(), part.sum.clone()))
            };
            sums.parts.iter().filter_map(own).collect()
        };
        let left_out = about.left_out.iter().filter(|l| l.why != Why::GitProgram);
        Self {
            files: about.files.then(|| of("files/")),
            git: sums.git.clone(),
            sessions: sums.sessions.clone(),
            drafts: of("drafts/"),
            left_out: left_out.map(|l| l.path.clone()).collect(),
        }
    }
}

fn read<T: DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

fn write(path: &Path, what: &impl Serialize) -> io::Result<()> {
    disk::put(path, &serde_json::to_vec(what)?)
}

/// 32 signs that no other thing has. It tells things apart and is no secret.
pub fn new_mark() -> String {
    let random = || RandomState::new().build_hasher().finish();
    format!("{:016x}{:016x}", random(), random())
}

impl Parcels {
    pub(crate) fn carried_folder(&self) -> PathBuf {
        self.data.join(FOLDER)
    }

    fn carried(&self, project: i64) -> PathBuf {
        self.carried_folder().join(format!("project-{project}"))
    }

    /// This computer, with a mark that it gets once.
    pub(crate) fn this_computer(&self) -> io::Result<Computer> {
        let path = self.carried_folder().join("computer.json");
        let mark = match read::<String>(&path).filter(|mark| is_mark(mark)) {
            Some(mark) => mark,
            None => {
                let mark = new_mark();
                write(&path, &mark)?;
                mark
            }
        };
        Ok(Computer { mark, name: self.computer.clone() })
    }

    /// Whether this computer made the file: only there the programs know its conversations. Nothing
    /// is written.
    pub fn made_here(&self, parcel: &Parcel) -> bool {
        read::<String>(&self.carried_folder().join("computer.json"))
            .is_some_and(|mark| mark == parcel.about.computer.mark)
    }

    pub(crate) fn line(&self, project: i64, folder: &Path) -> Option<Line> {
        let line: Line = read(&self.carried(project).join("line.json"))?;
        let marks = line.sessions.values().chain(&line.files).chain([&line.mark]);
        let good = marks.into_iter().all(|mark| is_mark(mark));
        (good && line.folder == folder.to_string_lossy()).then_some(line)
    }

    /// The line of a project with a mark for each of these sessions.
    pub(crate) fn line_with(
        &self,
        project: i64,
        folder: &Path,
        sessions: &[i64],
    ) -> io::Result<Line> {
        let mut line = self.line(project, folder).unwrap_or_else(|| Line {
            mark: new_mark(),
            folder: folder.to_string_lossy().into(),
            sessions: BTreeMap::new(),
            files: vec![],
        });
        line.sessions.retain(|id, _| sessions.contains(id));
        for id in sessions {
            line.sessions.entry(*id).or_insert_with(new_mark);
        }
        self.keep_line(project, &line)?;
        Ok(line)
    }

    pub(crate) fn keep_line(&self, project: i64, line: &Line) -> io::Result<()> {
        write(&self.carried(project).join("line.json"), line)
    }

    /// Remembers a file that was made or taken. `before` are the numbers that it knows.
    pub(crate) fn remember(
        &self,
        project: i64,
        line: &mut Line,
        about: &About,
        state: &State,
    ) -> io::Result<()> {
        write(&self.state_file(project, &about.number), state)?;
        for number in about.before.iter().chain([&about.number]) {
            line.files.retain(|known| known != number);
            line.files.push(number.clone());
        }
        line.files.drain(..line.files.len().saturating_sub(NUMBERS));
        self.keep_line(project, line)?;
        for old in line.files.iter().rev().skip(STATES) {
            let _ = fs::remove_file(self.state_file(project, old));
        }
        Ok(())
    }

    fn state_file(&self, project: i64, number: &str) -> PathBuf {
        self.carried(project).join(format!("{number}.json"))
    }

    pub(crate) fn state(&self, project: i64, number: &str) -> Option<State> {
        read(&self.state_file(project, number))
    }
}
