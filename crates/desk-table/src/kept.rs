//! What the program keeps about the tables between two starts, in one file of its own data. It
//! holds numbers and one name, and no word of a table, of a session or of a question.
use crate::TableError;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const FILE: &str = "tables.json";

#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Kept {
    /// The name that the owner chose for the next tables, or the one in the tables from before
    /// it could be chosen. `None`: neither.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The projects in which one maker's model may read the text of another's.
    pub allowed: BTreeSet<i64>,
    pub projects: BTreeMap<i64, BTreeMap<String, Table>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct Table {
    /// The session of each seat, in the order of the file.
    pub sessions: Vec<Option<i64>>,
    /// The headings that the program wrote.
    pub headings: Vec<u64>,
    /// The file as the user last knew it. In a turn it ends with the heading of the turn.
    pub known: Vec<u64>,
    pub turn: Option<Turn>,
    /// The turns in which more than the part of the seat was changed.
    pub strayed: BTreeSet<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Turn {
    pub number: u32,
    pub seat: usize,
    /// Milliseconds since 1970.
    pub since: u64,
    /// Whether the text got into the session, as far as the program knows.
    pub handed: bool,
    /// Headings like those of the table that the seat wrote and that the user has seen.
    pub seen: Vec<u64>,
}

pub(crate) struct Store {
    folder: PathBuf,
    pub kept: Kept,
}

impl Store {
    pub fn open(folder: &Path) -> Result<Self, TableError> {
        fs::create_dir_all(folder).map_err(TableError::Kept)?;
        let file = folder.join(FILE);
        let kept = match fs::read(&file) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Kept::default(),
            Err(e) => return Err(TableError::Kept(e)),
            // What cannot be read is put aside and begun anew: nothing is allowed, and each
            // table is still whole in its own file.
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(kept) => kept,
                Err(_) => {
                    fs::rename(&file, folder.join("tables.damaged.json"))
                        .map_err(TableError::Kept)?;
                    Kept::default()
                }
            },
        };
        Ok(Self { folder: folder.to_owned(), kept })
    }

    /// In one step: after a crash the file is the old one or the new one.
    pub fn save(&self) -> Result<(), TableError> {
        let write = || {
            let temp = self.folder.join("tables.json.tmp");
            let mut out = File::create(&temp)?;
            out.write_all(&serde_json::to_vec(&self.kept)?)?;
            out.sync_all()?;
            drop(out);
            fs::rename(&temp, self.folder.join(FILE))
        };
        write().map_err(TableError::Kept)
    }

    pub fn table(&mut self, project: i64, file: &str) -> Option<&mut Table> {
        self.kept.projects.get_mut(&project)?.get_mut(file)
    }

    pub fn put(&mut self, project: i64, file: &str, table: Table) -> Result<(), TableError> {
        self.kept.projects.entry(project).or_default().insert(file.to_owned(), table);
        self.save()
    }
}
