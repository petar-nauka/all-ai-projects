//! What plays the database of the program: its projects and sessions in one file, `table.json`. The
//! tests of the bridge use it too.

use desk_parcel_bridge::form::{Account, Known, Project, Session};
use desk_parcel_bridge::{Accounts, Answer, Change, Held, Homes, Host, Listed, Write};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub number: i64,
    pub folder: PathBuf,
    pub rows: Project<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rows {
    pub projects: Vec<Row>,
    /// The next numbers of a project and of a session.
    pub next: (i64, i64),
}

pub struct State {
    pub rows: Rows,
    pub known: Vec<Known>,
    /// The ids of those that he took off the list.
    pub off: Vec<String>,
    pub keeps_texts: bool,
    /// The project in which a session runs, and its name.
    pub running: Option<(i64, String)>,
    /// The projects in which nothing starts now.
    pub held: Vec<i64>,
    /// How often it was asked where the folders of the accounts are.
    pub asked_homes: usize,
}

/// Until it is dropped, its project is held.
struct Holds(Arc<Mutex<State>>, i64);

impl Drop for Holds {
    fn drop(&mut self) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let at = state.held.iter().position(|p| *p == self.1);
        state.held.extract_if(at.map_or(0..0, |at| at..at + 1), |_| true).for_each(drop);
    }
}

#[derive(Clone)]
pub struct Table {
    file: PathBuf,
    state: Arc<Mutex<State>>,
}

impl Table {
    /// Reads the file, or begins with these numbers.
    pub fn open(data: &Path, known: Vec<Known>, next: (i64, i64)) -> std::io::Result<Self> {
        fs::create_dir_all(data)?;
        let file = data.join("table.json");
        let rows = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(_) => Rows { projects: vec![], next },
        };
        let state = State {
            rows,
            known,
            off: vec![],
            keeps_texts: true,
            running: None,
            held: vec![],
            asked_homes: 0,
        };
        Ok(Self { file, state: Arc::new(Mutex::new(state)) })
    }

    pub fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// All of the change, or nothing: the file gets its name when it is whole.
    pub fn change<T>(&self, change: impl FnOnce(&mut Rows) -> Answer<T>) -> Answer<T> {
        let mut state = self.state();
        let mut rows = state.rows.clone();
        let answer = change(&mut rows)?;
        let new = self.file.with_extension("new");
        let bytes = serde_json::to_vec_pretty(&rows).map_err(|e| e.to_string())?;
        fs::write(&new, bytes).map_err(|e| e.to_string())?;
        fs::rename(&new, &self.file).map_err(|e| e.to_string())?;
        state.rows = rows;
        Ok(answer)
    }

    pub fn session(
        &self,
        project: i64,
        name: &str,
        change: impl FnOnce(&mut Session<i64>),
    ) -> Answer<()> {
        self.change(|rows| {
            let project = rows.projects.iter_mut().find(|p| p.number == project);
            let mut sessions = project.ok_or("няма проект")?.rows.sessions.iter_mut();
            change(sessions.find(|s| s.name == name).ok_or("няма сесия")?);
            Ok(())
        })
    }
}

impl Host for Table {
    fn projects(&self) -> Answer<Vec<Listed>> {
        let listed = |row: &Row| Listed {
            number: row.number,
            name: row.rows.name.clone(),
            folder: row.folder.clone(),
        };
        Ok(self.state().rows.projects.iter().map(listed).collect())
    }

    fn rows(&self, project: i64) -> Answer<Project<i64>> {
        let state = self.state();
        let row = state.rows.projects.iter().find(|row| row.number == project);
        row.map(|row| row.rows.clone()).ok_or_else(|| "Проекта вече го няма в списъка.".into())
    }

    fn accounts(&self) -> Answer<Accounts> {
        let emails = vec!["maria.izmislen@example.invalid".into()];
        let State { known, off, .. } = &*self.state();
        let offered = known.iter().map(|k| k.id.clone()).filter(|id| !off.contains(id)).collect();
        Ok(Accounts { known: known.clone(), offered, emails })
    }

    fn keeps_texts(&self) -> bool {
        self.state().keeps_texts
    }

    fn homes(&self) -> Answer<Homes> {
        let data = self.file.parent().ok_or("няма данни")?;
        let mut state = self.state();
        state.asked_homes += 1;
        let claude = state.known.iter().filter(|k| k.account.program == "Claude Code");
        Ok(claude.map(|k| (k.id.clone(), data.join("profiles").join(&k.id))).collect())
    }

    fn running(&self, project: i64) -> Option<String> {
        self.state().running.clone().filter(|(in_, _)| *in_ == project).map(|(_, name)| name)
    }

    fn hold(&self, project: i64) -> Held {
        self.state().held.push(project);
        Box::new(Holds(Arc::clone(&self.state), project))
    }

    fn find(&self, folder: &Path) -> Answer<Option<(i64, Vec<i64>)>> {
        let state = self.state();
        let found = state.rows.projects.iter().find(|row| row.folder == folder);
        Ok(found.map(|row| (row.number, row.rows.sessions.iter().map(|s| s.id).collect())))
    }

    fn write(&self, what: &Write) -> Answer<(i64, Vec<i64>)> {
        let known = self.state().known.clone();
        // One that waits for an account says so in its name.
        let here = |a: &Account| {
            let id =
                what.accounts.iter().find(|(there, _)| there == a).and_then(|(_, id)| id.clone());
            let known = known.iter().find(|k| Some(&k.id) == id.as_ref());
            known.map_or_else(
                || Account { name: format!("{} (чака)", a.name), ..a.clone() },
                |known| known.account.clone(),
            )
        };
        self.change(|rows| {
            let first = rows.next.1;
            let own = |session: &Session<usize>| {
                let mut session = session.renamed(first + session.id as i64);
                session.account = here(&session.account);
                session
            };
            let (project, added) = match &what.project {
                Change::New(new) => {
                    let number = rows.next.0;
                    rows.next.0 += 1;
                    let mut project = new
                        .renamed(|place| Some(first + *place as i64))
                        .ok_or("сесия без номер")?;
                    project.account = here(&project.account);
                    project.allowed = project.allowed.iter().map(here).collect();
                    project.sessions = new.sessions.iter().map(own).collect();
                    let folder = what.folder.clone();
                    rows.projects.push(Row { number, folder, rows: project });
                    (number, new.sessions.len())
                }
                Change::Old { project, changed, added } => {
                    let row = rows.projects.iter_mut().find(|row| row.number == *project);
                    let sessions = &mut row.ok_or("няма такъв проект")?.rows.sessions;
                    for new in changed {
                        let old = sessions.iter_mut().find(|s| s.id == new.id);
                        *old.ok_or("няма такава сесия")? = new.clone();
                    }
                    sessions.extend(added.iter().map(own));
                    (*project, added.len())
                }
            };
            rows.next.1 += added as i64;
            Ok((project, (first..rows.next.1).collect()))
        })
    }
}
