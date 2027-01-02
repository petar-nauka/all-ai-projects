//! The projects, the open tabs, the sizes of the panels and the form of the database, which
//! is kept in SQLite in the data folder of the program. The sessions are in `sessions.rs`. A project is a folder on disk: nothing here changes, reads or
//! lists what is in it.

use crate::error::DeskError;
use crate::paths;
use crate::profile::Profile;
use crate::programs::now_ms;
use crate::sessions::Sessions;
use crate::start::Way;
use rusqlite::{Connection, ErrorCode, OpenFlags, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const DATABASE_FILE: &str = "project-desk.sqlite";
pub const COPIES_FOLDER: &str = "database-copies";
/// A copy has this name until it is whole.
const HALF_COPY: &str = "being-made.tmp";
/// In a copy the next project and the next session get a much higher number. When the user goes back
/// to it, the drafts, texts and tasks of what was made after it are still on the disk under its
/// numbers, and nothing new may get one of them.
const NO_NUMBER_TWICE: &str = "INSERT INTO sqlite_sequence (name, seq)
        SELECT name, 0 FROM sqlite_master WHERE type = 'table' AND sql LIKE '%AUTOINCREMENT%'
            AND name NOT IN (SELECT name FROM sqlite_sequence);
    UPDATE sqlite_sequence SET seq = seq + 100000;";
const FURTHER: i64 = 100_000;

/// The numbered changes of the form. A database at form N has had the first N of them.
/// A change that has been given to the user is never edited: a new one is added after it.
const CHANGES: [&str; 19] = [
    "CREATE TABLE projects (
        id         INTEGER PRIMARY KEY AUTOINCREMENT,
        name       TEXT NOT NULL,
        group_name TEXT NOT NULL DEFAULT '',
        folder     TEXT NOT NULL UNIQUE,
        profile    TEXT NOT NULL
    ) STRICT;",
    "CREATE TABLE tabs (
        project_id INTEGER PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
        position   INTEGER NOT NULL
    ) STRICT;
    CREATE TABLE front (
        only_row   INTEGER PRIMARY KEY CHECK (only_row = 1),
        project_id INTEGER REFERENCES projects(id) ON DELETE SET NULL
    ) STRICT;
    CREATE TABLE panels (
        project_id INTEGER PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
        sizes      TEXT NOT NULL
    ) STRICT;",
    // `allowed` is a list of ids in JSON. A project gets it when it is added; those that
    // were there get the four accounts of that time. An account of a later time is never
    // allowed by itself.
    "CREATE TABLE sessions (
        id           INTEGER PRIMARY KEY AUTOINCREMENT,
        project_id   INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
        program      TEXT NOT NULL,
        profile      TEXT NOT NULL,
        folder       TEXT NOT NULL,
        name         TEXT NOT NULL,
        conversation TEXT,
        started_at   INTEGER,
        used_at      INTEGER NOT NULL,
        closed       INTEGER NOT NULL DEFAULT 0
    ) STRICT;
    CREATE INDEX sessions_of_project ON sessions(project_id);
    ALTER TABLE projects ADD COLUMN allowed TEXT NOT NULL DEFAULT '[]';
    ALTER TABLE projects ADD COLUMN lead INTEGER REFERENCES sessions(id) ON DELETE SET NULL;
    ALTER TABLE projects ADD COLUMN chosen INTEGER REFERENCES sessions(id) ON DELETE SET NULL;
    UPDATE projects SET allowed =
        '[\"claude-personal\",\"claude-work\",\"codex-personal\",\"codex-work\"]';",
    "CREATE TABLE started_accounts (
        profile  TEXT PRIMARY KEY,
        first_at INTEGER NOT NULL
    ) STRICT;",
    // `state` is an `OpenFiles` in JSON.
    "CREATE TABLE open_files (
        project_id INTEGER PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
        state      TEXT NOT NULL
    ) STRICT;",
    // The name of a `Way`.
    "ALTER TABLE sessions ADD COLUMN way TEXT NOT NULL DEFAULT 'terminal';",
    // `confirmed` and `first_account` are records of the library `desk-accounts`. They hold
    // an email. A session that was started before this form has no first account.
    "CREATE TABLE accounts (
        profile    TEXT PRIMARY KEY,
        confirmed  TEXT,
        last_check INTEGER
    ) STRICT;
    ALTER TABLE sessions ADD COLUMN first_account TEXT;",
    // What was started last in each project, by program. A plain terminal has no account.
    "CREATE TABLE used_programs (
        project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
        program    TEXT NOT NULL,
        profile    TEXT,
        used_at    INTEGER NOT NULL,
        PRIMARY KEY (project_id, program)
    ) STRICT;
    INSERT INTO used_programs (project_id, program, profile, used_at)
        SELECT project_id, program, profile, max(used_at) FROM sessions
        WHERE started_at IS NOT NULL GROUP BY project_id, program;",
    // What the user chose for the next turns of a conversation outside a terminal. Nothing in
    // them means what the program has by itself.
    "ALTER TABLE sessions ADD COLUMN model TEXT;
    ALTER TABLE sessions ADD COLUMN effort TEXT;",
    // `choice` is an `Appearance` in JSON.
    "CREATE TABLE appearance (
        only_row INTEGER PRIMARY KEY CHECK (only_row = 1),
        choice   TEXT NOT NULL
    ) STRICT;",
    // `state` is a `Left` in JSON. Without a row in `keeping` the texts are kept.
    "CREATE TABLE left_as (
        project_id INTEGER PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
        state      TEXT NOT NULL
    ) STRICT;
    CREATE TABLE keeping (
        only_row INTEGER PRIMARY KEY CHECK (only_row = 1),
        texts    INTEGER NOT NULL CHECK (texts IN (0, 1))
    ) STRICT;",
    // `favourite` is the place among the favourites, `last_front` is in milliseconds. Before this
    // form nobody wrote when a project was in front: the last use of a session in it is the
    // nearest that is known. `state` is an `Edge` in JSON.
    "ALTER TABLE projects ADD COLUMN favourite INTEGER;
    ALTER TABLE projects ADD COLUMN last_front INTEGER;
    UPDATE projects SET last_front =
        (SELECT max(used_at) FROM sessions WHERE project_id = projects.id);
    CREATE TABLE edge (
        only_row INTEGER PRIMARY KEY CHECK (only_row = 1),
        state    TEXT NOT NULL
    ) STRICT;",
    // The accounts, which until here were the same four in the program itself. `id` is also the
    // folder. `everywhere`: allowed in projects that are added later. `made_at` and `off_since`
    // are in milliseconds; the first four have no hour, and without `off_since` it is offered.
    "CREATE TABLE profiles (
        id         TEXT PRIMARY KEY,
        client     TEXT NOT NULL,
        name       TEXT NOT NULL,
        everywhere INTEGER NOT NULL CHECK (everywhere IN (0, 1)),
        made_at    INTEGER,
        off_since  INTEGER
    ) STRICT;
    INSERT INTO profiles (id, client, name, everywhere) VALUES
        ('claude-personal', 'claude-code', 'Личен', 1),
        ('claude-work', 'claude-code', 'Служебен', 1),
        ('codex-personal', 'codex', 'Личен', 1),
        ('codex-work', 'codex', 'Служебен', 1);",
    // An account that is not a login but a model of another maker, paid with a key. `secret` is
    // the number of the key in „Тайни“ and `secret_since` since when it had its value on the day
    // when it was chosen, in milliseconds; the key itself is nowhere here. `worked_with` is the
    // version of the program with which a session of it last worked.
    "CREATE TABLE other_models (
        profile      TEXT PRIMARY KEY REFERENCES profiles(id) ON DELETE CASCADE,
        service      TEXT NOT NULL,
        model        TEXT NOT NULL,
        secret       INTEGER NOT NULL,
        secret_since INTEGER NOT NULL,
        worked_with  TEXT
    ) STRICT;",
    // The accounts for which the user has said that they work with the login that is set in Windows.
    "CREATE TABLE windows_logins (
        profile TEXT PRIMARY KEY REFERENCES profiles(id) ON DELETE CASCADE
    ) STRICT;",
    // What the tasks for a helper cost in the last 24 hours, as in `helper-uses.jsonl`: see
    // helper_costs.rs. In billionths of a dollar, and `at` in milliseconds.
    "CREATE TABLE helper_costs (
        number INTEGER PRIMARY KEY,
        at     INTEGER NOT NULL,
        cost   INTEGER NOT NULL
    ) STRICT;
    CREATE TABLE helper_choices (
        one     INTEGER PRIMARY KEY CHECK (one = 1),
        choices TEXT NOT NULL
    ) STRICT;",
    // When the user was in the project last, in milliseconds. Before this form nobody wrote it.
    // `records` is for „Край на деня“: see records.rs. All hours are in milliseconds, and `files` is a
    // list of `RecordFile` in JSON.
    // `last_work` is a `Work` in JSON.
    "ALTER TABLE projects ADD COLUMN left_at INTEGER;
    ALTER TABLE projects ADD COLUMN last_work TEXT;
    CREATE TABLE records (
        session_id INTEGER PRIMARY KEY REFERENCES sessions(id) ON DELETE CASCADE,
        began_at   INTEGER,
        worked_at  INTEGER,
        asked_at   INTEGER,
        mark       TEXT,
        over_at    INTEGER,
        became     TEXT,
        found_at   INTEGER,
        files      TEXT NOT NULL DEFAULT '[]'
    ) STRICT;",
    // mcp_servers.rs. AUTOINCREMENT: no number is given twice.
    "CREATE TABLE mcp_servers (
        number INTEGER PRIMARY KEY AUTOINCREMENT,
        server TEXT NOT NULL,
        mark   BLOB NOT NULL
    ) STRICT;",
    // `copy` is the name of a folder in `copies` of the data folder, in which the session works in place
    // of the folder of its project. `copies` is a `CopyChoice` in JSON.
    "ALTER TABLE sessions ADD COLUMN copy TEXT;
    ALTER TABLE projects ADD COLUMN copies TEXT;",
];

const LONGEST_NAME: usize = 80;
/// Many more than fit in the row.
const MOST_PLAIN: usize = 200;
/// How wide the list of the projects at the left edge may be, in points.
const EDGE: RangeInclusive<u32> = 180..=420;
/// In bytes, for one project: many thousands of open folders.
const LONGEST_OPEN_FILES: usize = 1024 * 1024;

/// The three places of a project tab, from left to right: files, sessions, editor.
/// `widths` are shares of the room, not pixels, so they hold on another screen.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Panels {
    pub widths: [f64; 3],
    pub folded: [bool; 3],
}

impl Default for Panels {
    fn default() -> Self {
        Self {
            widths: [0.22, 0.43, 0.35],
            folded: [false; 3],
        }
    }
}

impl Panels {
    pub(crate) fn check(&self) -> Result<(), DeskError> {
        let good = self.widths.iter().all(|w| (0.01..=1.0).contains(w))
            && self.folded.iter().any(|folded| !folded);
        good.then_some(()).ok_or(DeskError::BadPanels)
    }
}

/// What was open in the files of a project. The paths are names inside its folder, as the
/// page gave them: whoever reads them on disk checks them again.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OpenFiles {
    pub folders: Vec<String>,
    pub files: Vec<String>,
    /// One of the files, or none.
    pub front: Option<String>,
}

impl OpenFiles {
    /// As the database keeps it.
    pub(crate) fn written(&self) -> Result<String, DeskError> {
        let front_is_open = self.front.as_ref().is_none_or(|f| self.files.contains(f));
        serde_json::to_string(self)
            .ok()
            .filter(|s| front_is_open && s.len() <= LONGEST_OPEN_FILES)
            .ok_or(DeskError::BadOpenFiles)
    }
}

/// A plain terminal that stood in the row of a project. What it showed is kept elsewhere.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlainTab {
    /// Which of the terminals of the project: a part of the name of its place.
    pub number: u32,
    pub name: String,
}

/// A tab in the row of a project: a session, or a plain terminal by its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Tab {
    Session(i64),
    Terminal(u32),
}

/// The two tabs that stood side by side. The one in front, with the keyboard, is one of them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Halves {
    pub left: Tab,
    pub right: Tab,
}

/// The part of the left half, in thousandths.
const EQUAL: u32 = 500;

fn equal() -> u32 {
    EQUAL
}

/// How a project stood on the page when it was seen last, beside its sessions and its files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Left {
    pub plain: Vec<PlainTab>,
    /// The plain terminal in front of the chosen session, if there was one.
    pub shown: Option<u32>,
    /// The tasks stood in the place of the editor.
    pub tasks: bool,
    /// What is changed in the project stood there. An older program did not write it.
    #[serde(default)]
    pub changes: bool,
    /// The shared tables stood there. Not of an older program either.
    #[serde(default)]
    pub table: bool,
    /// The board stood there. Nor of an older one.
    #[serde(default)]
    pub board: bool,
    /// Nor these two. The part stays also when there is one session again.
    #[serde(default)]
    pub halves: Option<Halves>,
    #[serde(default = "equal")]
    pub part: u32,
}

impl Default for Left {
    fn default() -> Self {
        Self {
            plain: Vec::new(),
            shown: None,
            tasks: false,
            changes: false,
            table: false,
            board: false,
            halves: None,
            part: EQUAL,
        }
    }
}

impl Left {
    pub(crate) fn check(&self) -> Result<(), DeskError> {
        let numbers: HashSet<_> = self.plain.iter().map(|t| t.number).collect();
        // A session that is gone by now is passed over by the page.
        let is_there = |tab: Tab| match tab {
            Tab::Session(_) => true,
            Tab::Terminal(number) => numbers.contains(&number),
        };
        let halves = self
            .halves
            .as_ref()
            .is_none_or(|h| h.left != h.right && is_there(h.left) && is_there(h.right));
        let good = self.plain.len() <= MOST_PLAIN
            && halves
            && (1..1000).contains(&self.part)
            && numbers.len() == self.plain.len()
            && self.plain.iter().all(|t| is_a_name(&t.name))
            && self.shown.is_none_or(|n| numbers.contains(&n));
        good.then_some(()).ok_or(DeskError::BadTabs)
    }
}

/// The left edge of the window, with the list of all projects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Edge {
    pub shown: bool,
    pub width: u32,
    /// Above the list stand the sessions that wait for the user.
    pub waiting: bool,
    /// Among them the part with those that work is open.
    pub works_open: bool,
    /// The names of the folded groups.
    pub folded: Vec<String>,
    /// Those that are folded in the row at the top, which is by itself. What was kept before there
    /// were groups in the row does not have it: they are all open then.
    #[serde(default)]
    pub row: Vec<String>,
    /// How a new session of each program begins, as he chose last. It is no part of the edge; it
    /// stands here so that the database needs no new form, and an earlier program passes over it.
    #[serde(default)]
    pub ways: BTreeMap<String, Way>,
}

impl Default for Edge {
    fn default() -> Self {
        Self {
            shown: true,
            width: 240,
            waiting: true,
            works_open: false,
            folded: vec![],
            row: vec![],
            ways: BTreeMap::new(),
        }
    }
}

impl Edge {
    fn check(&self) -> Result<(), DeskError> {
        let mut names = self.folded.iter().chain(&self.row);
        let good = EDGE.contains(&self.width) && names.all(|g| is_a_name(g));
        good.then_some(()).ok_or(DeskError::BadPanels)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Project {
    pub id: i64,
    pub name: String,
    /// Empty when the project is in no group.
    pub group: String,
    pub folder: String,
    /// The default account. While it is off the list, the one that stands in for it.
    pub profile: String,
    /// Those on the list. One that is off it stays allowed for when it comes back.
    pub allowed: Vec<String>,
    pub panels: Panels,
    pub left: Left,
    /// Its place among the favourites, if it is one.
    pub favourite: Option<i64>,
    /// When it came to the front last, in milliseconds.
    #[serde(rename = "lastFront")]
    pub last_front: Option<i64>,
    #[serde(flatten)]
    pub sessions: Sessions,
}

/// Everything the window needs to draw itself after a start.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Arrangement {
    pub projects: Vec<Project>,
    /// Ids of the open projects, in the order of the tabs.
    pub tabs: Vec<i64>,
    /// The project in front. None is the fixed first tab.
    pub front: Option<i64>,
    /// The accounts that were started from here at least once.
    pub started_accounts: Vec<String>,
    /// Whether the texts of the sessions stay after the closing.
    pub keep_texts: bool,
    pub edge: Edge,
}

/// The place where the user wrote to a session, or saved a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Work {
    Session(i64),
    /// Inside the folder of the project, with `/`.
    File(String),
}

/// For the separate copies of a project. They are off until he says so.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopyChoice {
    pub on: bool,
    /// Files with keys, and ignored ones, that he lets into the copies, by their paths in the project.
    pub with: Vec<String>,
}

#[derive(Debug)]
pub struct Projects {
    pub(crate) db: Connection,
    pub(crate) data_folder: PathBuf,
}

impl Projects {
    /// Opens the database in the data folder, makes it on the first start, and brings an
    /// earlier form to the present one after making a copy.
    ///
    /// A new one has the four accounts of form 13. The window opens it by [`Projects::open_or_begin`];
    /// this one is for what counts on the four, the trials and the tests.
    pub fn open(data_folder: &Path) -> Result<Self, DeskError> {
        Self::open_at(data_folder, &CHANGES)
    }

    /// The same, but a new database has one account for each program, with this name. In one that
    /// is there already nothing of the accounts changes.
    pub fn open_or_begin(data_folder: &Path, first: &str) -> Result<Self, DeskError> {
        Self::begin_at(data_folder, &CHANGES, Some(first))
    }

    fn open_at(data_folder: &Path, changes: &[&str]) -> Result<Self, DeskError> {
        Self::begin_at(data_folder, changes, None)
    }

    fn begin_at(
        data_folder: &Path,
        changes: &[&str],
        first: Option<&str>,
    ) -> Result<Self, DeskError> {
        let data_folder = paths::real(data_folder)?;
        let mut db = Connection::open(data_folder.join(DATABASE_FILE))?;
        // Long enough for a window that is just closing.
        db.busy_timeout(Duration::from_millis(1500))?;
        // One window at a time: two would overwrite the arrangement of each other. The
        // lock is taken by the first write and Windows drops it when the program ends.
        db.pragma_update(None, "locking_mode", "EXCLUSIVE")?;
        let mut form = form_of(&db)?;
        if form > changes.len() {
            return Err(DeskError::NewerDatabase);
        }
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "NORMAL")?;
        db.pragma_update(None, "foreign_keys", true)?;
        db.execute_batch("BEGIN IMMEDIATE; COMMIT;")?;

        if form > 0 && form < changes.len() {
            copy(&db, &data_folder, form).map_err(|why| match why {
                DeskError::BadCopy => why,
                _ => DeskError::NoCopy(why.to_string()),
            })?;
        }
        if let (0, Some(name)) = (form, first) {
            // All of it at once: one that ends in the middle is new the next time too.
            let all = db.transaction()?;
            for change in changes {
                all.execute_batch(change)?;
            }
            all.execute(
                "DELETE FROM profiles WHERE id IN ('claude-work', 'codex-work')",
                [],
            )?;
            all.execute("UPDATE profiles SET name = ?1", [name])?;
            all.pragma_update(None, "user_version", changes.len() as i64)?;
            all.commit()?;
            form = changes.len();
        }
        for (i, change) in changes.iter().enumerate().skip(form) {
            let step = db.transaction()?;
            step.execute_batch(change)?;
            step.pragma_update(None, "user_version", (i + 1) as i64)?;
            step.commit()?;
        }
        Ok(Self { db, data_folder })
    }

    pub fn arrangement(&self) -> Result<Arrangement, DeskError> {
        let mut projects: Vec<Project> = self
            .db
            .prepare(
                "SELECT id, name, group_name, folder, profile, sizes, allowed, state,
                        favourite, last_front
                 FROM projects LEFT JOIN panels ON panels.project_id = id
                 LEFT JOIN left_as ON left_as.project_id = id ORDER BY id",
            )?
            .query_map([], |row| {
                let sizes: Option<String> = row.get(5)?;
                let left: Option<String> = row.get(7)?;
                Ok(Project {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    group: row.get(2)?,
                    folder: row.get(3)?,
                    profile: row.get(4)?,
                    // Sizes that cannot be read are not worth a program that does not open.
                    panels: sizes
                        .and_then(|s| serde_json::from_str::<Panels>(&s).ok())
                        .filter(|p| p.check().is_ok())
                        .unwrap_or_default(),
                    left: left
                        .and_then(|s| serde_json::from_str::<Left>(&s).ok())
                        .filter(|l| l.check().is_ok())
                        .unwrap_or_default(),
                    allowed: read_allowed(&row.get::<_, String>(6)?),
                    favourite: row.get(8)?,
                    last_front: row.get(9)?,
                    sessions: Sessions {
                        sessions: vec![],
                        chosen: None,
                        used: vec![],
                    },
                })
            })?
            .collect::<Result<_, _>>()?;
        let known = self.profiles()?;
        for p in &mut projects {
            p.sessions = self.sessions(p.id)?;
            p.profile = default_now(&known, &p.profile, &p.allowed);
            p.allowed.retain(|id| offered(&known, id).is_some());
        }
        let tabs = self
            .db
            .prepare("SELECT project_id FROM tabs ORDER BY position")?
            .query_map([], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        let front = self
            .db
            .query_row("SELECT project_id FROM front", [], |row| row.get(0))
            .optional()?
            .flatten();
        Ok(Arrangement {
            projects,
            tabs,
            front,
            started_accounts: self.started_accounts()?,
            keep_texts: self.keeps_texts()?,
            edge: self.edge()?,
        })
    }

    /// Adds a folder that the user chose. Its name is the name of the folder.
    pub fn add(&self, folder: &Path) -> Result<i64, DeskError> {
        let folder = paths::project_folder(folder, &self.data_folder)?;
        let path = folder.to_str().ok_or(DeskError::UnreadableFolderName)?;
        // A whole drive has no name of its own.
        let name = folder.file_name().and_then(|n| n.to_str()).unwrap_or(path);
        let name: String = name.chars().take(LONGEST_NAME).collect();

        let already: Option<String> = self
            .db
            .query_row(
                "SELECT name FROM projects WHERE folder = ?1",
                [path],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(name) = already {
            return Err(DeskError::AlreadyAProject(name));
        }
        let known = self.profiles()?;
        let everywhere = self.everywhere()?;
        let first = first_login(&known, &everywhere)
            .or(known.first())
            .ok_or(DeskError::UnknownProfile)?;
        let allowed = write_allowed(&known, |id| everywhere.iter().any(|e| e == id));
        self.db.execute(
            "INSERT INTO projects (name, folder, profile, allowed) VALUES (?1, ?2, ?3, ?4)",
            params![name, path, first.id, allowed],
        )?;
        Ok(self.db.last_insert_rowid())
    }

    /// The accounts that are allowed in each project that is added.
    pub(crate) fn everywhere(&self) -> Result<Vec<String>, DeskError> {
        Ok(self
            .db
            .prepare("SELECT id FROM profiles WHERE everywhere = 1")?
            .query_map([], |row| row.get(0))?
            .collect::<Result<_, _>>()?)
    }

    /// `profile` is the default account and has to be among the allowed ones. They are given as
    /// the page shows them, without those off the list: what was allowed of these stays, and so
    /// does a default that is off the list, unless another is given than the one that stands in
    /// for it.
    pub fn change(
        &self,
        id: i64,
        name: &str,
        group: &str,
        profile: &str,
        allowed: &[String],
    ) -> Result<(), DeskError> {
        let (name, group) = (name.trim(), group.trim());
        if !is_a_name(name) || !(group.is_empty() || is_a_name(group)) {
            return Err(DeskError::BadProjectName);
        }
        let known = self.profiles()?;
        let (was, had): (String, String) = self
            .db
            .query_row(
                "SELECT profile, allowed FROM projects WHERE id = ?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or(DeskError::UnknownProject)?;
        let had = read_allowed(&had);
        let stays = |id: &str| offered(&known, id).is_none() && had.iter().any(|h| h == id);
        let stands_in = stays(&was) && default_now(&known, &was, &had) == profile;
        // Nothing that the project allows is on the list: only the rest of it is changed.
        let none = stands_in && profile == was && allowed.is_empty();
        let named = allowed.iter().map(String::as_str).chain([profile]);
        for id in named.filter(|_| !none) {
            let account = known.iter().find(|p| p.id == id);
            let account = account.ok_or(DeskError::UnknownProfile)?;
            if account.off_since.is_some() {
                return Err(DeskError::AccountOffTheList(account.label.clone()));
            }
        }
        if !none && !allowed.iter().any(|a| a == profile) {
            return Err(DeskError::DefaultNotAllowed);
        }
        let profile = if stands_in { &was } else { profile };
        found(self.db.execute(
            "UPDATE projects SET name = ?2, group_name = ?3, profile = ?4, allowed = ?5
             WHERE id = ?1",
            params![
                id,
                name,
                group,
                profile,
                write_allowed(&known, |id| stays(id) || allowed.iter().any(|a| a == id))
            ],
        )?)
    }

    /// Only the group, which may be a new one. An empty name takes the project out.
    pub fn set_group(&self, id: i64, group: &str) -> Result<(), DeskError> {
        let group = group.trim();
        if !(group.is_empty() || is_a_name(group)) {
            return Err(DeskError::BadProjectName);
        }
        found(self.db.execute(
            "UPDATE projects SET group_name = ?2 WHERE id = ?1",
            params![id, group],
        )?)
    }

    /// Gives all projects of a group its new name. Two groups never become one by it: afterwards
    /// nobody could part them again.
    pub fn rename_group(&mut self, from: &str, to: &str) -> Result<(), DeskError> {
        let to = to.trim();
        if from.is_empty() || !is_a_name(to) {
            return Err(DeskError::BadProjectName);
        }
        let mut edge = self.edge()?;
        let all = self.db.transaction()?;
        let taken = all
            .query_row(
                "SELECT 1 FROM projects WHERE group_name = ?1 AND ?1 <> ?2",
                [to, from],
                |_| Ok(()),
            )
            .optional()?;
        if taken.is_some() {
            return Err(DeskError::GroupTaken);
        }
        let moved = all.execute(
            "UPDATE projects SET group_name = ?2 WHERE group_name = ?1",
            [from, to],
        )?;
        if moved == 0 {
            return Err(DeskError::UnknownGroup);
        }
        for folded in edge
            .folded
            .iter_mut()
            .chain(&mut edge.row)
            .filter(|name| *name == from)
        {
            *folded = to.into();
        }
        write_edge(&all, &edge)?;
        Ok(all.commit()?)
    }

    /// All favourites at once, in their order.
    pub fn set_favourites(&mut self, ids: &[i64]) -> Result<(), DeskError> {
        let different: HashSet<_> = ids.iter().collect();
        if different.len() != ids.len() {
            return Err(DeskError::BadTabs);
        }
        let all = self.db.transaction()?;
        all.execute("UPDATE projects SET favourite = NULL", [])?;
        for (place, id) in ids.iter().enumerate() {
            found(all.execute(
                "UPDATE projects SET favourite = ?2 WHERE id = ?1",
                params![id, place as i64],
            )?)?;
        }
        Ok(all.commit()?)
    }

    pub fn edge(&self) -> Result<Edge, DeskError> {
        let state: Option<String> = self
            .db
            .query_row("SELECT state FROM edge", [], |row| row.get(0))
            .optional()?;
        // As with the sizes of the panels: what cannot be read is left out.
        Ok(state
            .and_then(|s| serde_json::from_str::<Edge>(&s).ok())
            .filter(|e| e.check().is_ok())
            .unwrap_or_default())
    }

    pub fn set_edge(&self, edge: &Edge) -> Result<(), DeskError> {
        edge.check()?;
        write_edge(&self.db, edge)
    }

    /// As it is kept, with those off the list.
    pub fn allowed(&self, id: i64) -> Result<Vec<String>, DeskError> {
        self.db
            .query_row("SELECT allowed FROM projects WHERE id = ?1", [id], |row| {
                Ok(read_allowed(&row.get::<_, String>(0)?))
            })
            .optional()?
            .ok_or(DeskError::UnknownProject)
    }

    /// Forgets the project, its tab, its sizes and its sessions. The folder on disk stays as it is.
    pub fn remove(&self, id: i64) -> Result<(), DeskError> {
        found(
            self.db
                .execute("DELETE FROM projects WHERE id = ?1", [id])?,
        )
    }

    /// The whole row of tabs at once: what is open, in what order, and what is in front.
    pub fn set_tabs(&mut self, tabs: &[i64], front: Option<i64>) -> Result<(), DeskError> {
        let different: HashSet<_> = tabs.iter().collect();
        if different.len() != tabs.len() || front.is_some_and(|f| !different.contains(&f)) {
            return Err(DeskError::BadTabs);
        }
        let all = self.db.transaction()?;
        all.execute("DELETE FROM tabs", [])?;
        for (position, id) in tabs.iter().enumerate() {
            must_exist(&all, *id)?;
            all.execute(
                "INSERT INTO tabs (project_id, position) VALUES (?1, ?2)",
                params![id, position as i64],
            )?;
        }
        all.execute(
            "INSERT OR REPLACE INTO front (only_row, project_id) VALUES (1, ?1)",
            [front],
        )?;
        all.execute(
            "UPDATE projects SET last_front = ?2 WHERE id = ?1",
            params![front, now_ms() as i64],
        )?;
        Ok(all.commit()?)
    }

    /// The user is in the project at this moment, in milliseconds. Tells when they were there before.
    pub fn here(&mut self, id: i64, now: i64) -> Result<Option<i64>, DeskError> {
        let both = self.db.transaction()?;
        let before = both
            .query_row("SELECT left_at FROM projects WHERE id = ?1", [id], |row| {
                row.get(0)
            })
            .optional()?
            .ok_or(DeskError::UnknownProject)?;
        both.execute("UPDATE projects SET left_at = ?2 WHERE id = ?1", [id, now])?;
        both.commit()?;
        Ok(before)
    }

    /// Where the user did something last in this project. Nothing also for what cannot be read.
    pub fn last_work(&self, id: i64) -> Result<Option<Work>, DeskError> {
        let read = "SELECT last_work FROM projects WHERE id = ?1";
        let kept: Option<String> = self
            .db
            .query_row(read, [id], |row| row.get(0))
            .optional()?
            .ok_or(DeskError::UnknownProject)?;
        Ok(kept.and_then(|kept| serde_json::from_str(&kept).ok()))
    }

    pub fn keep_last_work(&self, id: i64, work: &Work) -> Result<(), DeskError> {
        let work = serde_json::to_string(work).unwrap_or_default();
        let write = "UPDATE projects SET last_work = ?2 WHERE id = ?1";
        match self.db.execute(write, params![id, work])? {
            0 => Err(DeskError::UnknownProject),
            _ => Ok(()),
        }
    }

    pub fn set_panels(&mut self, id: i64, panels: &Panels) -> Result<(), DeskError> {
        panels.check()?;
        let sizes = serde_json::to_string(panels).map_err(|_| DeskError::BadPanels)?;
        let both = self.db.transaction()?;
        must_exist(&both, id)?;
        both.execute(
            "INSERT OR REPLACE INTO panels (project_id, sizes) VALUES (?1, ?2)",
            params![id, sizes],
        )?;
        Ok(both.commit()?)
    }

    pub fn set_left(&mut self, id: i64, left: &Left) -> Result<(), DeskError> {
        left.check()?;
        let state = serde_json::to_string(left).map_err(|_| DeskError::BadTabs)?;
        let both = self.db.transaction()?;
        must_exist(&both, id)?;
        both.execute(
            "INSERT OR REPLACE INTO left_as (project_id, state) VALUES (?1, ?2)",
            params![id, state],
        )?;
        Ok(both.commit()?)
    }

    /// Yes, until the user says no.
    pub fn keeps_texts(&self) -> Result<bool, DeskError> {
        let said = self
            .db
            .query_row("SELECT texts FROM keeping", [], |row| row.get(0))
            .optional()?;
        Ok(said.unwrap_or(true))
    }

    pub fn set_keeps_texts(&self, keeps: bool) -> Result<(), DeskError> {
        self.db.execute(
            "INSERT OR REPLACE INTO keeping (only_row, texts) VALUES (1, ?1)",
            [keeps],
        )?;
        Ok(())
    }

    /// Whether the sessions of this project may have copies of their own, and what goes into them.
    pub fn copies(&self, id: i64) -> Result<CopyChoice, DeskError> {
        let choice: Option<String> = self
            .db
            .query_row("SELECT copies FROM projects WHERE id = ?1", [id], |row| {
                row.get(0)
            })
            .optional()?
            .ok_or(DeskError::UnknownProject)?;
        // What cannot be read is off.
        Ok(choice
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default())
    }

    pub fn set_copies(&self, id: i64, choice: &CopyChoice) -> Result<(), DeskError> {
        let choice = serde_json::json!(choice).to_string();
        found(self.db.execute(
            "UPDATE projects SET copies = ?2 WHERE id = ?1",
            params![id, choice],
        )?)
    }

    pub fn folder(&self, id: i64) -> Result<PathBuf, DeskError> {
        self.db
            .query_row("SELECT folder FROM projects WHERE id = ?1", [id], |row| {
                Ok(PathBuf::from(row.get::<_, String>(0)?))
            })
            .optional()?
            .ok_or(DeskError::UnknownProject)
    }

    /// The real folder of a project whose tab is open. Of any other there is none.
    pub fn open_folder(&self, id: i64) -> Result<PathBuf, DeskError> {
        let open = self
            .db
            .query_row("SELECT 1 FROM tabs WHERE project_id = ?1", [id], |_| Ok(()))
            .optional()?;
        open.ok_or(DeskError::UnknownProject)?;
        paths::project_folder(&self.folder(id)?, &self.data_folder)
    }

    pub fn open_files(&self, id: i64) -> Result<OpenFiles, DeskError> {
        let state: Option<String> = self
            .db
            .query_row(
                "SELECT state FROM open_files WHERE project_id = ?1",
                [id],
                |row| row.get(0),
            )
            .optional()?;
        // As with the sizes of the panels: what cannot be read is left out.
        Ok(state
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default())
    }

    pub fn set_open_files(&mut self, id: i64, open: &OpenFiles) -> Result<(), DeskError> {
        let state = open.written()?;
        let both = self.db.transaction()?;
        must_exist(&both, id)?;
        both.execute(
            "INSERT OR REPLACE INTO open_files (project_id, state) VALUES (?1, ?2)",
            params![id, state],
        )?;
        Ok(both.commit()?)
    }

    pub fn folders(&self) -> Result<Vec<(i64, PathBuf)>, DeskError> {
        Ok(self
            .db
            .prepare("SELECT id, folder FROM projects")?
            .query_map([], |row| {
                Ok((row.get(0)?, PathBuf::from(row.get::<_, String>(1)?)))
            })?
            .collect::<Result<_, _>>()?)
    }
}

pub(crate) fn is_a_name(s: &str) -> bool {
    (1..=LONGEST_NAME).contains(&s.chars().count()) && !s.chars().any(char::is_control)
}

/// The login that a project begins with: one of these, else any. A model that is paid with a key is
/// chosen for each session and is never what a project begins with.
pub(crate) fn first_login<'a>(known: &'a [Profile], of: &[String]) -> Option<&'a Profile> {
    let mut logins = known.iter().filter(|p| p.other.is_none());
    let mut offered = logins.clone().filter(|p| p.off_since.is_none());
    let first = offered.clone().find(|p| of.contains(&p.id));
    first.or_else(|| offered.next()).or_else(|| logins.next())
}

fn offered<'a>(known: &'a [Profile], id: &str) -> Option<&'a Profile> {
    known.iter().find(|p| p.id == id && p.off_since.is_none())
}

/// The default account of a project. While it is off the list, the first one that the project
/// allows stands in for it, of the same program if there is one. Nothing is written for it. One
/// that is paid with a key never stands in for another.
fn default_now(known: &[Profile], own: &str, allowed: &[String]) -> String {
    let allows = |p: &&Profile| p.off_since.is_none() && allowed.contains(&p.id);
    let client = known.iter().find(|p| p.id == own).map(|p| p.client);
    let one = known.iter().find(|p| p.id == own && allows(p));
    let mut others = known.iter().filter(|p| p.other.is_none() && allows(p));
    let mut same = others.clone().filter(|p| Some(p.client) == client);
    one.or_else(|| same.next())
        .or_else(|| others.next())
        .map_or(own, |p| &p.id)
        .into()
}

/// A list that cannot be read allows nothing.
pub(crate) fn read_allowed(text: &str) -> Vec<String> {
    serde_json::from_str(text).unwrap_or_default()
}

/// The `known` accounts that `is_allowed` picks, in their own order.
pub(crate) fn write_allowed(known: &[Profile], is_allowed: impl Fn(&str) -> bool) -> String {
    let ids = known.iter().map(|p| p.id.as_str());
    serde_json::json!(ids.filter(|id| is_allowed(id)).collect::<Vec<_>>()).to_string()
}

fn form_of(db: &Connection) -> Result<usize, DeskError> {
    let form: i64 = db.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    usize::try_from(form).map_err(|_| DeskError::NewerDatabase)
}

/// A whole and separate copy, with what SQLite still keeps beside the main file. An
/// earlier copy is never replaced, and one that was not finished never has the name of a copy.
fn copy(db: &Connection, data_folder: &Path, form: usize) -> Result<(), DeskError> {
    let folder = data_folder.join(COPIES_FOLDER);
    fs::create_dir_all(&folder)?;
    let free = (1..)
        .map(|n| folder.join(format!("form-{form}-copy-{n}.sqlite")))
        .find(|p| !p.exists())
        .ok_or(DeskError::UnreadableFolderName)?;
    let half = folder.join(HALF_COPY);
    match fs::remove_file(&half) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
        _ => {}
    }
    let place = half.to_str().ok_or(DeskError::UnreadableFolderName)?;
    db.execute("VACUUM INTO ?1", [place])?;
    // The write also brings the whole file to the disk, which `VACUUM INTO` does not promise.
    let made = Connection::open(&half)?;
    made.execute_batch(&format!("BEGIN; {NO_NUMBER_TWICE} COMMIT;"))?;
    made.close().map_err(|(_, e)| e)?;
    good_to_return_to(db, &half, form)?;
    fs::rename(&half, &free)?;
    Ok(())
}

/// Reads the copy once more from the disk. A copy that is not whole, or in which something new would
/// get a number that this database gives too, is worse than none: then the form is not changed.
fn good_to_return_to(db: &Connection, copy: &Path, form: usize) -> Result<(), DeskError> {
    let made = Connection::open_with_flags(copy, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let sound: String = made.query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;
    let [now, later] = [numbers(db)?, numbers(&made)?];
    let further = now.len() == later.len()
        && std::iter::zip(&now, &later).all(|(a, b)| a.0 == b.0 && b.1 >= a.1 + FURTHER);
    if sound != "ok" || form_of(&made)? != form || !further {
        return Err(DeskError::BadCopy);
    }
    Ok(())
}

/// The last number that each table has given which never gives one twice.
fn numbers(db: &Connection) -> Result<Vec<(String, i64)>, DeskError> {
    Ok(db
        .prepare(
            "SELECT m.name, ifnull(s.seq, 0) FROM sqlite_master m
             LEFT JOIN sqlite_sequence s ON s.name = m.name
             WHERE m.type = 'table' AND m.sql LIKE '%AUTOINCREMENT%' ORDER BY m.name",
        )?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?)
}

/// The last copy that a newer program made before it changed the data, and that this one could
/// read: the newest of the latest form among them. For the screen that says why nothing opens.
pub fn copy_to_read(data_folder: &Path) -> Option<PathBuf> {
    let readable = |file: &Path| {
        let name = file.file_name()?.to_str()?;
        let (form, number) = name
            .strip_prefix("form-")?
            .strip_suffix(".sqlite")?
            .split_once("-copy-")?;
        let made: (usize, u32) = (form.parse().ok()?, number.parse().ok()?);
        (made.0 <= CHANGES.len()).then_some(made)
    };
    fs::read_dir(data_folder.join(COPIES_FOLDER))
        .ok()?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter_map(|file| Some((readable(&file)?, file)))
        .max()
        .map(|(_, file)| file)
}

fn write_edge(db: &Connection, edge: &Edge) -> Result<(), DeskError> {
    let state = serde_json::to_string(edge).map_err(|_| DeskError::BadPanels)?;
    db.execute(
        "INSERT OR REPLACE INTO edge (only_row, state) VALUES (1, ?1)",
        [state],
    )?;
    Ok(())
}

fn must_exist(db: &Transaction<'_>, id: i64) -> Result<(), DeskError> {
    db.query_row("SELECT 1 FROM projects WHERE id = ?1", [id], |_| Ok(()))
        .optional()?
        .ok_or(DeskError::UnknownProject)
}

fn found(rows: usize) -> Result<(), DeskError> {
    (rows == 1).then_some(()).ok_or(DeskError::UnknownProject)
}

impl From<rusqlite::Error> for DeskError {
    fn from(e: rusqlite::Error) -> Self {
        // The code only: the full text can hold a path or a name.
        match e.sqlite_error() {
            Some(f) if matches!(f.code, ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => {
                Self::AlreadyOpen
            }
            Some(f) => Self::Database(format!("{:?} ({})", f.code, f.extended_code)),
            None => Self::Database(
                desk_words::text("отговорът ѝ не се чете", "its answer cannot be read").into(),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::four_logins;
    use crate::sessions::ChosenModel;
    use crate::start::Way;

    /// A data folder and a place for the folders of projects, apart from each other.
    struct Place {
        all: tempfile::TempDir,
    }

    impl Place {
        fn new() -> Self {
            let all = tempfile::tempdir().unwrap();
            fs::create_dir(all.path().join("данни на програмата")).unwrap();
            fs::create_dir(all.path().join("Моите проекти")).unwrap();
            Self { all }
        }
        fn data(&self) -> PathBuf {
            self.all.path().join("данни на програмата")
        }
        fn folder(&self, name: &str) -> PathBuf {
            let folder = self.all.path().join("Моите проекти").join(name);
            fs::create_dir_all(&folder).unwrap();
            folder
        }
        fn open(&self) -> Projects {
            Projects::open(&self.data()).unwrap()
        }
    }

    fn all_four() -> Vec<String> {
        four_logins().into_iter().map(|p| p.id).collect()
    }

    fn names(p: &Projects) -> Vec<String> {
        let all = p.arrangement().unwrap().projects;
        all.into_iter().map(|p| p.name).collect()
    }

    #[test]
    fn a_folder_with_cyrillic_and_spaces_becomes_a_project_and_is_not_changed() {
        let place = Place::new();
        let folder = place.folder("Водород и климат 2026");
        fs::write(folder.join("бележки.md"), "текст").unwrap();
        let p = place.open();
        let id = p.add(&folder).unwrap();

        let a = p.arrangement().unwrap();
        assert_eq!(a.projects.len(), 1);
        assert_eq!(a.projects[0].name, "Водород и климат 2026");
        assert_eq!(a.projects[0].group, "");
        assert_eq!(a.projects[0].profile, "claude-personal");
        assert!(a.projects[0].folder.ends_with(r"\Водород и климат 2026"));
        assert!(!a.projects[0].folder.starts_with(r"\\?\"));

        p.remove(id).unwrap();
        assert!(names(&p).is_empty());
        let inside: Vec<_> = fs::read_dir(&folder).unwrap().collect();
        assert_eq!(inside.len(), 1);
        assert_eq!(
            fs::read_to_string(folder.join("бележки.md")).unwrap(),
            "текст"
        );
    }

    #[test]
    fn a_project_is_renamed_and_moved_to_another_group() {
        let place = Place::new();
        let p = place.open();
        let id = p.add(&place.folder("папка")).unwrap();
        p.change(
            id,
            "  Умна търсачка ",
            " Example Works ",
            "codex-work",
            &all_four(),
        )
        .unwrap();
        let project = p.arrangement().unwrap().projects.remove(0);
        assert_eq!(project.name, "Умна търсачка");
        assert_eq!(project.group, "Example Works");
        assert_eq!(project.profile, "codex-work");
        assert!(project.folder.ends_with("папка"), "the folder stays");

        let long = "я".repeat(LONGEST_NAME + 1);
        for (name, group) in [
            ("", ""),
            ("   ", ""),
            ("два\nреда", ""),
            (&long, ""),
            ("a", &long),
        ] {
            assert_eq!(
                p.change(id, name, group, "codex-work", &all_four()),
                Err(DeskError::BadProjectName)
            );
        }
        assert_eq!(
            p.change(id, "a", "", "x", &all_four()),
            Err(DeskError::UnknownProfile)
        );
        assert_eq!(
            p.change(id + 1, "a", "", "codex-work", &all_four()),
            Err(DeskError::UnknownProject)
        );
        assert_eq!(p.arrangement().unwrap().projects[0], project);
    }

    #[test]
    fn folders_that_may_not_be_projects_are_refused() {
        let place = Place::new();
        let p = place.open();
        let good = place.folder("проект");
        let file = good.join("файл.txt");
        fs::write(&file, "x").unwrap();
        let inside = place.data().join("profiles");
        fs::create_dir(&inside).unwrap();
        for (folder, problem) in [
            (good.join("няма такава"), DeskError::FolderMissing),
            (PathBuf::from("проект"), DeskError::FolderMissing),
            (file, DeskError::NotAFolder),
            (place.data(), DeskError::FolderOfTheProgram),
            (inside.clone(), DeskError::FolderOfTheProgram),
            (
                good.join(r"..\..\данни на програмата\profiles"),
                DeskError::FolderOfTheProgram,
            ),
        ] {
            assert_eq!(p.add(&folder), Err(problem), "{folder:?}");
        }
        assert!(names(&p).is_empty());

        // The same letters in front do not make a folder a part of the data folder.
        let beside = place.all.path().join("данни на програмата 2");
        fs::create_dir(&beside).unwrap();
        p.add(&beside).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn a_junction_counts_as_the_folder_it_leads_to() {
        let place = Place::new();
        let p = place.open();
        let link = |name: &str, to: &Path| {
            let link = place.all.path().join(name);
            let made = std::process::Command::new("cmd")
                .args(["/d", "/c", "mklink", "/J"])
                .arg(&link)
                .arg(to)
                .output()
                .unwrap();
            assert!(made.status.success(), "the junction was not made");
            link
        };
        assert_eq!(
            p.add(&link("към данните", &place.data())),
            Err(DeskError::FolderOfTheProgram)
        );
        let folder = place.folder("проект");
        p.add(&link("към проекта", &folder)).unwrap();
        assert_eq!(
            p.add(&folder),
            Err(DeskError::AlreadyAProject("проект".into()))
        );
    }

    /// „За всички проекти“ stands in the file of the secrets as a project with number 0 and a
    /// folder with a star in its name: no project may ever be that one.
    #[test]
    fn no_project_is_the_mark_for_all_of_them() {
        let place = Place::new();
        let p = place.open();
        assert!(p.add(Path::new("всички проекти *")).is_err());
        assert!(p.add(&place.all.path().join("всички проекти *")).is_err());
        assert!(p.add(&place.folder("Първи")).unwrap() > 0);
    }

    #[test]
    fn the_same_folder_is_added_once_in_any_case() {
        let place = Place::new();
        let p = place.open();
        let folder = place.folder("Моята Папка");
        p.add(&folder).unwrap();
        for again in [folder.clone(), folder.with_file_name("моята папка")] {
            assert_eq!(
                p.add(&again),
                Err(DeskError::AlreadyAProject("Моята Папка".into()))
            );
        }
    }

    #[test]
    fn fifty_projects_come_back_after_a_restart_as_they_were() {
        let place = Place::new();
        let before = {
            let mut p = place.open();
            let ids: Vec<i64> = (1..=50)
                .map(|n| p.add(&place.folder(&format!("Проект номер {n}"))).unwrap())
                .collect();
            for (i, id) in ids.iter().enumerate() {
                let group = format!("Група {}", i % 7);
                p.change(
                    *id,
                    &format!("Име {i}"),
                    &group,
                    "codex-personal",
                    &all_four(),
                )
                .unwrap();
            }
            // Open in the reverse order, without the last five.
            let tabs: Vec<i64> = ids[..45].iter().rev().copied().collect();
            p.set_tabs(&tabs, Some(ids[7])).unwrap();
            let panels = Panels {
                widths: [0.1, 0.6, 0.3],
                folded: [false, false, true],
            };
            p.set_panels(ids[7], &panels).unwrap();
            let a = p.arrangement().unwrap();
            assert_eq!(a.projects.len(), 50);
            assert_eq!(a.tabs, tabs);
            assert_eq!(a.front, Some(ids[7]));
            assert_eq!(a.projects[7].panels, panels);
            assert_eq!(a.projects[8].panels, Panels::default());
            a
        };
        assert_eq!(place.open().arrangement().unwrap(), before);
    }

    #[test]
    fn tabs_are_reordered_closed_and_forgotten_with_their_project() {
        let place = Place::new();
        let mut p = place.open();
        let [a, b, c] = ["а", "б", "в"].map(|n| p.add(&place.folder(n)).unwrap());
        p.set_tabs(&[a, b, c], Some(b)).unwrap();
        p.set_tabs(&[c, a, b], Some(b)).unwrap();
        assert_eq!(p.arrangement().unwrap().tabs, [c, a, b]);

        for (tabs, front, problem) in [
            (vec![a, a], None, DeskError::BadTabs),
            (vec![a], Some(b), DeskError::BadTabs),
            (vec![a, 999], None, DeskError::UnknownProject),
        ] {
            assert_eq!(p.set_tabs(&tabs, front), Err(problem));
        }
        assert_eq!(
            p.arrangement().unwrap().tabs,
            [c, a, b],
            "a refusal changes nothing"
        );

        p.remove(b).unwrap();
        let left = p.arrangement().unwrap();
        assert_eq!((left.tabs, left.front), (vec![c, a], None));

        p.set_tabs(&[], None).unwrap();
        assert_eq!(names(&p), ["а", "в"], "closing a tab keeps the project");
    }

    #[test]
    fn favourites_keep_their_order_and_the_front_its_hour() {
        let place = Place::new();
        let mut p = place.open();
        let [a, b, c] = ["а", "б", "в"].map(|n| p.add(&place.folder(n)).unwrap());
        let of = |p: &Projects| -> Vec<_> {
            let all = p.arrangement().unwrap().projects;
            all.iter().map(|p| p.favourite).collect()
        };
        assert_eq!(of(&p), [None; 3]);
        p.set_favourites(&[c, a]).unwrap();
        assert_eq!(of(&p), [Some(1), None, Some(0)]);
        assert_eq!(p.set_favourites(&[a, a]), Err(DeskError::BadTabs));
        assert_eq!(p.set_favourites(&[b, 99]), Err(DeskError::UnknownProject));
        assert_eq!(
            of(&p),
            [Some(1), None, Some(0)],
            "a refusal changes nothing"
        );

        let hours = |p: &Projects| -> Vec<_> {
            let all = p.arrangement().unwrap().projects;
            all.iter().map(|p| p.last_front).collect()
        };
        assert_eq!(hours(&p), [None; 3], "a tab alone is not the front");
        let before = now_ms() as i64;
        p.set_tabs(&[a, b], Some(b)).unwrap();
        let after = hours(&p);
        assert!(after[1].is_some_and(|at| at >= before));
        assert_eq!((after[0], after[2]), (None, None));
        // Without its tab it is still the one that was in front, and a favourite.
        p.set_tabs(&[], None).unwrap();
        drop(p);
        let p = place.open();
        assert_eq!(
            (hours(&p), of(&p)),
            (after, vec![Some(1), None, Some(0)]),
            "after a restart too"
        );
    }

    #[test]
    fn a_group_is_given_renamed_and_gone_with_its_last_project() {
        let place = Place::new();
        let mut p = place.open();
        let [a, b, c] = ["а", "б", "в"].map(|n| p.add(&place.folder(n)).unwrap());
        let groups = |p: &Projects| -> Vec<_> {
            let all = p.arrangement().unwrap().projects;
            all.into_iter().map(|p| p.group).collect()
        };
        p.set_group(a, " Клиенти ").unwrap();
        p.set_group(b, "Клиенти").unwrap();
        p.set_group(c, "Наука").unwrap();
        p.change(a, "друго име", "Клиенти", "codex-work", &all_four())
            .unwrap();
        p.set_edge(&Edge {
            folded: vec!["Наука".into(), "Клиенти".into()],
            row: vec!["Клиенти".into()],
            ..Edge::default()
        })
        .unwrap();

        p.rename_group("Клиенти", " Клиенти 2026 ").unwrap();
        assert_eq!(groups(&p), ["Клиенти 2026", "Клиенти 2026", "Наука"]);
        assert_eq!(p.edge().unwrap().folded, ["Наука", "Клиенти 2026"]);
        assert_eq!(p.edge().unwrap().row, ["Клиенти 2026"]);
        let long = "я".repeat(LONGEST_NAME + 1);
        for (from, to, problem) in [
            ("Наука", "Клиенти 2026", DeskError::GroupTaken),
            ("Наука", " ", DeskError::BadProjectName),
            ("Наука", &long, DeskError::BadProjectName),
            ("", "Наука 2", DeskError::BadProjectName),
            ("Клиенти", "Наука 2", DeskError::UnknownGroup),
        ] {
            assert_eq!(p.rename_group(from, to), Err(problem), "{from} -> {to}");
        }
        p.rename_group("Наука", "Наука").unwrap();
        assert_eq!(p.set_group(a, &long), Err(DeskError::BadProjectName));
        assert_eq!(p.set_group(99, "x"), Err(DeskError::UnknownProject));
        assert_eq!(groups(&p), ["Клиенти 2026", "Клиенти 2026", "Наука"]);

        p.set_group(c, "").unwrap();
        assert_eq!(groups(&p), ["Клиенти 2026", "Клиенти 2026", ""]);
        let first = &p.arrangement().unwrap().projects[0];
        assert_eq!(
            (first.name.as_str(), first.profile.as_str()),
            ("друго име", "codex-work"),
            "nothing else of a project changes with its group"
        );
    }

    #[test]
    fn the_left_edge_comes_back_as_it_was() {
        let place = Place::new();
        let p = place.open();
        let first = p.edge().unwrap();
        assert_eq!(
            (first.shown, first.waiting),
            (true, true),
            "until he hides it"
        );
        let edge = Edge {
            shown: false,
            width: 300,
            waiting: false,
            works_open: true,
            folded: vec!["Архив".into()],
            row: vec!["Клиенти".into()],
            ways: BTreeMap::from([("claude-code".into(), Way::Conversation)]),
        };
        p.set_edge(&edge).unwrap();
        for bad in [
            Edge {
                width: 179,
                ..edge.clone()
            },
            Edge {
                width: 421,
                ..edge.clone()
            },
            Edge {
                folded: vec!["".into()],
                ..edge.clone()
            },
            Edge {
                row: vec!["".into()],
                ..edge.clone()
            },
        ] {
            assert_eq!(p.set_edge(&bad), Err(DeskError::BadPanels));
        }
        drop(p);
        let p = place.open();
        assert_eq!(p.arrangement().unwrap().edge, edge);
        // As a program from before the groups in the row and the ways has written it.
        let before =
            r#"{"shown":false,"width":300,"waiting":false,"worksOpen":true,"folded":["Архив"]}"#;
        p.db.execute("UPDATE edge SET state = ?1", [before])
            .unwrap();
        assert_eq!(
            p.edge().unwrap(),
            Edge {
                row: vec![],
                ways: BTreeMap::new(),
                ..edge
            }
        );
        p.db.execute("UPDATE edge SET state = 'x'", []).unwrap();
        assert_eq!(p.edge().unwrap(), Edge::default());
    }

    #[test]
    fn before_form_12_the_last_use_of_a_session_says_when_a_project_was_in_front() {
        let place = Place::new();
        earlier(&place, 11, &place.folder("Стар проект"));
        let old = Projects::open_at(&place.data(), &CHANGES[..11]).unwrap();
        old.db
            .execute_batch(
                "INSERT INTO projects (name, folder, profile) VALUES ('Без сесии', 'C:\\y', 'codex-work');
                 INSERT INTO sessions (project_id, program, profile, folder, name, used_at)
                 VALUES (1, 'Codex', 'codex-work', 'C:\\x', 'По-нова', 7);",
            )
            .unwrap();
        drop(old);
        let a = place.open().arrangement().unwrap();
        let hours: Vec<_> = a.projects.iter().map(|p| p.last_front).collect();
        assert_eq!(hours, [Some(7), None]);
        assert!(a.projects.iter().all(|p| p.favourite.is_none()));
        assert_eq!(a.edge, Edge::default());
    }

    #[test]
    fn the_last_work_of_a_project_is_kept_in_its_own_words() {
        let place = tempfile::tempdir().unwrap();
        for folder in ["data", "п"] {
            std::fs::create_dir(place.path().join(folder)).unwrap();
        }
        let p = Projects::open(&place.path().join("data")).unwrap();
        let id = p.add(&place.path().join("п")).unwrap();
        assert_eq!(p.last_work(id).unwrap(), None);
        for work in [Work::Session(7), Work::File("а/NOW.md".into())] {
            p.keep_last_work(id, &work).unwrap();
            assert_eq!(p.last_work(id).unwrap(), Some(work));
        }
        assert_eq!(
            serde_json::to_string(&Work::Session(7)).unwrap(),
            r#"{"session":7}"#
        );
        p.db.execute("UPDATE projects SET last_work = 'x'", [])
            .unwrap();
        assert_eq!(p.last_work(id).unwrap(), None);
        assert!(p.keep_last_work(99, &Work::Session(7)).is_err());
    }

    #[test]
    fn a_project_knows_when_the_user_was_in_it_last() {
        let place = Place::new();
        let mut p = place.open();
        let [a, b] = ["а", "б"].map(|n| p.add(&place.folder(n)).unwrap());
        assert_eq!(p.here(a, 5), Ok(None), "never before");
        assert_eq!(p.here(a, 9), Ok(Some(5)));
        drop(p);
        let mut p = place.open();
        assert_eq!((p.here(a, 10), p.here(b, 11)), (Ok(Some(9)), Ok(None)));
        assert_eq!(p.here(77, 1), Err(DeskError::UnknownProject));
    }

    #[test]
    fn a_project_comes_back_as_it_was_left() {
        let place = Place::new();
        let mut p = place.open();
        let [a, b] = ["а", "б"].map(|n| p.add(&place.folder(n)).unwrap());
        assert_eq!(p.arrangement().unwrap().projects[0].left, Left::default());
        assert_eq!(p.keeps_texts(), Ok(true), "until the user says no");
        let tab = |number, name: &str| PlainTab {
            number,
            name: name.into(),
        };
        let left = Left {
            plain: vec![tab(1, "Терминал 1"), tab(3, "сървър")],
            shown: Some(3),
            tasks: false,
            changes: false,
            table: true,
            board: true,
            halves: Some(Halves {
                left: Tab::Session(7),
                right: Tab::Terminal(3),
            }),
            part: 640,
        };
        p.set_left(a, &left).unwrap();
        let same = Tab::Session(7);
        for (halves, part) in [
            (Some((same, same)), 500),
            (Some((same, Tab::Terminal(2))), 500),
            (Some((Tab::Terminal(2), same)), 500),
            (None, 0),
            (None, 1000),
        ] {
            let bad = Left {
                halves: halves.map(|(left, right)| Halves { left, right }),
                part,
                ..left.clone()
            };
            assert_eq!(p.set_left(a, &bad), Err(DeskError::BadTabs));
        }
        p.set_keeps_texts(false).unwrap();
        for (plain, shown) in [
            (vec![tab(1, "x"), tab(1, "y")], None),
            (vec![tab(1, "")], None),
            (vec![tab(1, "x")], Some(2)),
        ] {
            let bad = Left {
                plain,
                shown,
                ..Left::default()
            };
            assert_eq!(p.set_left(a, &bad), Err(DeskError::BadTabs));
        }
        assert_eq!(p.set_left(99, &left), Err(DeskError::UnknownProject));

        drop(p);
        let p = place.open();
        let now = p.arrangement().unwrap();
        assert_eq!(now.projects[0].left, left);
        assert_eq!(now.projects[1].left, Left::default(), "each has its own");
        assert!(!now.keep_texts);
        let older = r#"{"plain":[],"shown":null,"tasks":true}"#;
        p.db.execute("UPDATE left_as SET state = ?1", [older])
            .unwrap();
        let was = &p.arrangement().unwrap().projects[0].left;
        assert_eq!((was.tasks, was.changes, was.table), (true, false, false));
        assert!(!was.board);
        assert_eq!((&was.halves, was.part), (&None, 500), "nor did it know two");
        p.db.execute("UPDATE left_as SET state = 'x'", []).unwrap();
        let unread = p.arrangement().unwrap();
        assert_eq!(unread.projects[0].left, Left::default());
        p.remove(a).unwrap();
        p.remove(b).unwrap();
        let rows: i64 =
            p.db.query_row("SELECT count(*) FROM left_as", [], |r| r.get(0))
                .unwrap();
        assert_eq!(rows, 0);
    }

    #[test]
    fn sizes_that_would_hide_the_window_are_refused() {
        let place = Place::new();
        let mut p = place.open();
        let id = p.add(&place.folder("а")).unwrap();
        let good = Panels::default();
        for bad in [
            Panels {
                folded: [true; 3],
                ..good
            },
            Panels {
                widths: [0.0, 0.5, 0.5],
                ..good
            },
            Panels {
                widths: [f64::NAN, 0.5, 0.5],
                ..good
            },
            Panels {
                widths: [-1.0, 1.0, 1.0],
                ..good
            },
        ] {
            assert_eq!(p.set_panels(id, &bad), Err(DeskError::BadPanels));
        }
        assert_eq!(p.set_panels(99, &good), Err(DeskError::UnknownProject));
    }

    /// As the program of that form wrote it: one project, and its tab when there were tabs.
    fn earlier(place: &Place, form: usize, folder: &Path) {
        let old = Projects::open_at(&place.data(), &CHANGES[..form]).unwrap();
        old.db
            .execute(
                "INSERT INTO projects (name, group_name, folder, profile)
                 VALUES ('Стар проект', 'Архив', ?1, 'codex-work')",
                [folder.to_str().unwrap()],
            )
            .unwrap();
        if form > 2 {
            old.db
                .execute_batch(
                    "UPDATE projects SET allowed = '[\"codex-work\"]';
                     INSERT INTO sessions (project_id, program, profile, folder, name, used_at)
                     VALUES (1, 'Codex', 'codex-work', 'C:\\x', 'Стара сесия', 1);",
                )
                .unwrap();
        }
        if form > 1 {
            old.db
                .execute_batch("INSERT INTO tabs VALUES (1, 0); INSERT INTO front VALUES (1, 1);")
                .unwrap();
        }
    }

    #[test]
    fn the_folder_of_a_project_is_given_only_while_its_tab_is_open() {
        let place = Place::new();
        let mut p = place.open();
        let id = p.add(&place.folder("Проект")).unwrap();
        assert_eq!(p.open_folder(id), Err(DeskError::UnknownProject));
        p.set_tabs(&[id], None).unwrap();
        assert!(p.open_folder(id).unwrap().ends_with("Проект"));
        assert_eq!(p.open_folder(id + 1), Err(DeskError::UnknownProject));
        p.set_tabs(&[], None).unwrap();
        assert_eq!(p.open_folder(id), Err(DeskError::UnknownProject));

        p.set_tabs(&[id], None).unwrap();
        fs::remove_dir(place.folder("Проект")).unwrap();
        assert_eq!(p.open_folder(id), Err(DeskError::FolderMissing));
    }

    #[test]
    fn the_open_files_are_there_after_a_restart_each_with_its_project() {
        let place = Place::new();
        let mut p = place.open();
        let [a, b] = ["а", "б"].map(|n| p.add(&place.folder(n)).unwrap());
        assert_eq!(p.open_files(a).unwrap(), OpenFiles::default());
        let open = OpenFiles {
            folders: vec!["статии".into(), "статии/2026".into()],
            files: vec!["статии/2026/водород.md".into(), "бележки.md".into()],
            front: Some("бележки.md".into()),
        };
        p.set_open_files(a, &open).unwrap();
        drop(p);

        let mut p = place.open();
        assert_eq!(p.open_files(a).unwrap(), open);
        assert_eq!(p.open_files(b).unwrap(), OpenFiles::default());

        let strange = OpenFiles {
            front: Some("друг.md".into()),
            ..open.clone()
        };
        let long = OpenFiles {
            files: vec!["я".repeat(LONGEST_OPEN_FILES / 2)],
            ..OpenFiles::default()
        };
        for bad in [&strange, &long] {
            assert_eq!(p.set_open_files(a, bad), Err(DeskError::BadOpenFiles));
        }
        assert_eq!(p.set_open_files(9, &open), Err(DeskError::UnknownProject));
        assert_eq!(p.open_files(a).unwrap(), open, "a refusal changes nothing");

        p.db.execute("UPDATE open_files SET state = 'x'", [])
            .unwrap();
        assert_eq!(p.open_files(a).unwrap(), OpenFiles::default());
        p.remove(a).unwrap();
        let left: i64 =
            p.db.query_row("SELECT count(*) FROM open_files", [], |r| r.get(0))
                .unwrap();
        assert_eq!(left, 0, "they go with the project");
    }

    #[test]
    fn a_database_of_each_earlier_form_is_copied_and_then_brought_forward() {
        for form in 1..CHANGES.len() {
            let place = Place::new();
            earlier(&place, form, &place.folder("Стар проект"));
            let copies = place.data().join(COPIES_FOLDER);
            assert!(!copies.exists(), "a new database needs no copy");

            let p = place.open();
            assert_eq!(form_of(&p.db).unwrap(), CHANGES.len());
            assert_eq!(p.profiles().unwrap(), four_logins());
            let a = p.arrangement().unwrap();
            let project = &a.projects[0];
            assert_eq!(
                (project.name.as_str(), project.group.as_str()),
                ("Стар проект", "Архив")
            );
            assert_eq!(project.profile, "codex-work");
            let sessions = &project.sessions.sessions;
            let names: Vec<_> = sessions.iter().map(|s| s.name.as_str()).collect();
            assert!(project.sessions.used.is_empty(), "nothing was started");
            if form > 2 {
                assert_eq!(project.allowed, ["codex-work"]);
                assert_eq!(names, ["Стара сесия"]);
                assert_eq!(sessions[0].way, Way::Terminal);
                let model = p.model(sessions[0].id).unwrap();
                assert_eq!(model, ChosenModel::default(), "nobody chose one");
            } else {
                assert_eq!(project.allowed, all_four());
                assert!(names.is_empty());
            }
            let front = (form > 1).then_some(1);
            assert_eq!((a.tabs, a.front), (Vec::from_iter(front), front));

            let copy = copies.join(format!("form-{form}-copy-1.sqlite"));
            let copy = Connection::open(copy).unwrap();
            assert_eq!(form_of(&copy).unwrap(), form);
            let name: String = copy
                .query_row("SELECT name FROM projects", [], |r| r.get(0))
                .unwrap();
            assert_eq!(name, "Стар проект");

            // Nothing to change at the next start, so no second copy.
            drop(p);
            place.open();
            assert_eq!(fs::read_dir(&copies).unwrap().count(), 1);
        }
    }

    #[test]
    fn what_was_started_before_form_8_is_what_was_used_last() {
        let place = Place::new();
        earlier(&place, 7, &place.folder("Стар проект"));
        let old = Projects::open_at(&place.data(), &CHANGES[..7]).unwrap();
        old.db
            .execute_batch(
                "INSERT INTO sessions (project_id, program, profile, folder, name, used_at, started_at)
                 VALUES (1, 'Claude Code', 'claude-work', 'C:\\x', 'a', 7, 7),
                        (1, 'Codex', 'codex-work', 'C:\\x', 'b', 5, 5),
                        (1, 'Codex', 'codex-personal', 'C:\\x', 'c', 9, 6);",
            )
            .unwrap();
        drop(old);
        let used = place.open().sessions(1).unwrap().used;
        let used: Vec<_> = used
            .iter()
            .map(|u| (u.program.as_str(), u.profile.as_deref()))
            .collect();
        assert_eq!(
            used,
            [
                ("Codex", Some("codex-personal")),
                ("Claude Code", Some("claude-work"))
            ]
        );
    }

    #[test]
    fn a_list_of_accounts_that_cannot_be_read_allows_nothing() {
        let place = Place::new();
        let p = place.open();
        let id = p.add(&place.folder("а")).unwrap();
        assert_eq!(p.allowed(id).unwrap(), all_four());
        p.db.execute("UPDATE projects SET allowed = 'all'", [])
            .unwrap();
        assert!(p.allowed(id).unwrap().is_empty());
    }

    #[test]
    fn an_earlier_copy_is_not_replaced() {
        let place = Place::new();
        for _ in 0..2 {
            let _ = fs::remove_file(place.data().join(DATABASE_FILE));
            drop(Projects::open_at(&place.data(), &CHANGES[..1]).unwrap());
            drop(place.open());
        }
        let copies = fs::read_dir(place.data().join(COPIES_FOLDER)).unwrap();
        assert_eq!(copies.count(), 2);
    }

    #[test]
    fn a_failed_change_leaves_the_earlier_form() {
        let place = Place::new();
        drop(Projects::open_at(&place.data(), &CHANGES[..1]).unwrap());
        let broken = [
            CHANGES[0],
            "CREATE TABLE half (a INTEGER); SELECT nonsense;",
        ];
        let problem = Projects::open_at(&place.data(), &broken).unwrap_err();
        assert!(matches!(problem, DeskError::Database(_)));
        let db = Connection::open(place.data().join(DATABASE_FILE)).unwrap();
        assert_eq!(form_of(&db).unwrap(), 1);
        db.query_row("SELECT count(*) FROM half", [], |_| Ok(()))
            .expect_err("the half-made table must be gone");
    }

    fn many_rows(rows: u32) -> String {
        format!(
            "CREATE TABLE half (a INTEGER); INSERT INTO half WITH RECURSIVE n(a) AS
             (SELECT 1 UNION ALL SELECT a + 1 FROM n LIMIT {rows}) SELECT a FROM n;"
        )
    }

    /// SQLite says the same when the disk is full: here the file may not grow.
    #[test]
    fn a_change_for_which_there_is_no_room_leaves_the_earlier_form() {
        let place = Place::new();
        let last = CHANGES.len() - 1;
        earlier(&place, last, &place.folder("Стар проект"));
        let full = format!(
            "{} PRAGMA max_page_count = 1; {}",
            CHANGES[last],
            many_rows(100_000)
        );
        let changes = [&CHANGES[..last], &[full.as_str()]].concat();
        let problem = Projects::open_at(&place.data(), &changes).unwrap_err();
        assert!(matches!(problem, DeskError::Database(_)), "{problem:?}");
        let db = Connection::open(place.data().join(DATABASE_FILE)).unwrap();
        assert_eq!(form_of(&db).unwrap(), last);
        drop(db);
        assert_eq!(form_of(&place.open().db).unwrap(), CHANGES.len());
    }

    #[test]
    fn without_a_copy_the_form_is_not_changed() {
        let place = Place::new();
        let form = CHANGES.len() - 1;
        earlier(&place, form, &place.folder("Стар проект"));
        let half = place.data().join(COPIES_FOLDER).join(HALF_COPY);
        // Nothing can be written there.
        fs::create_dir_all(&half).unwrap();
        let problem = Projects::open(&place.data()).unwrap_err();
        assert!(matches!(problem, DeskError::NoCopy(_)), "{problem:?}");
        let db = Connection::open(place.data().join(DATABASE_FILE)).unwrap();
        assert_eq!(form_of(&db).unwrap(), form);
        drop(db);
        // What an unfinished copy has left does not stand in the way.
        fs::remove_dir(&half).unwrap();
        fs::write(&half, "half of a copy").unwrap();
        let p = place.open();
        assert_eq!(form_of(&p.db).unwrap(), CHANGES.len());
        assert!(!half.exists());
    }

    /// The number is the highest that SQLite has, so the counter of the copy cannot go on.
    #[test]
    fn a_copy_whose_numbers_cannot_go_on_does_not_let_the_form_change() {
        let place = Place::new();
        let form = CHANGES.len() - 1;
        earlier(&place, form, &place.folder("Стар проект"));
        let file = place.data().join(DATABASE_FILE);
        let highest = |seq: i64| {
            let db = Connection::open(&file).unwrap();
            db.execute(
                "UPDATE sqlite_sequence SET seq = ?1 WHERE name = 'sessions'",
                [seq],
            )
            .unwrap();
            form_of(&db).unwrap()
        };
        highest(i64::MAX);
        Projects::open(&place.data()).unwrap_err();
        let copies = place.data().join(COPIES_FOLDER);
        assert!(!copies.join(format!("form-{form}-copy-1.sqlite")).exists());
        assert_eq!(highest(1), form);
        assert_eq!(form_of(&place.open().db).unwrap(), CHANGES.len());
    }

    #[test]
    fn a_copy_is_read_before_it_is_trusted() {
        let place = Place::new();
        let form = CHANGES.len() - 1;
        earlier(&place, form, &place.folder("Стар проект"));
        let db = Connection::open(place.data().join(DATABASE_FILE)).unwrap();
        let made = |name: &str, change: &str| {
            let copy = place.data().join(name);
            db.execute("VACUUM INTO ?1", [copy.to_str().unwrap()])
                .unwrap();
            Connection::open(&copy)
                .unwrap()
                .execute_batch(change)
                .unwrap();
            copy
        };
        let good = made("good", NO_NUMBER_TWICE);
        assert_eq!(good_to_return_to(&db, &good, form), Ok(()));
        // Its counters stand where they stood; one of them does; it is of another form.
        for (n, change) in [
            String::new(),
            format!(
                "{NO_NUMBER_TWICE} UPDATE sqlite_sequence SET seq = 1 WHERE name = 'sessions';"
            ),
            format!("{NO_NUMBER_TWICE} PRAGMA user_version = {};", form - 1),
        ]
        .iter()
        .enumerate()
        {
            let copy = made(&format!("bad-{n}"), change);
            assert_eq!(
                good_to_return_to(&db, &copy, form),
                Err(DeskError::BadCopy),
                "{change}"
            );
        }
        // Only half of it reached the disk.
        let whole = fs::read(&good).unwrap();
        fs::write(&good, &whole[..whole.len() / 2]).unwrap();
        good_to_return_to(&db, &good, form).unwrap_err();
    }

    /// The program is ended by Windows while it changes the form: played by a second process, which
    /// is this same test.
    #[test]
    fn a_sudden_end_in_the_middle_of_a_change_leaves_the_earlier_form() {
        const DATA: &str = "DESK_CORE_ENDS_IN_THE_MIDDLE";
        let last = CHANGES.len() - 1;
        if let Some(data) = std::env::var_os(DATA) {
            // It has an end, for when nobody ends the process.
            let endless = format!("{} {}", CHANGES[last], many_rows(50_000_000));
            let changes = [&CHANGES[..last], &[endless.as_str()]].concat();
            let _ = Projects::open_at(Path::new(&data), &changes);
            return;
        }
        let place = Place::new();
        earlier(&place, last, &place.folder("Стар проект"));
        let name =
            "projects::tests::a_sudden_end_in_the_middle_of_a_change_leaves_the_earlier_form";
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([name, "--exact"])
            .env(DATA, place.data())
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let copies = place.data().join(COPIES_FOLDER);
        let copy = copies.join(format!("form-{last}-copy-1.sqlite"));
        let end = std::time::Instant::now() + Duration::from_secs(20);
        while !copy.exists() && std::time::Instant::now() < end {
            std::thread::sleep(Duration::from_millis(10));
        }
        std::thread::sleep(Duration::from_millis(300));
        assert!(child.try_wait().unwrap().is_none(), "it is in the middle");
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(copy.exists());

        let db = Connection::open(place.data().join(DATABASE_FILE)).unwrap();
        assert_eq!(form_of(&db).unwrap(), last);
        for gone in ["count(*) FROM half", "count(copies) FROM projects"] {
            db.query_row(&format!("SELECT {gone}"), [], |_| Ok(()))
                .expect_err("the half-made change must be gone");
        }
        drop(db);
        let p = place.open();
        assert_eq!(form_of(&p.db).unwrap(), CHANGES.len());
        assert_eq!(p.arrangement().unwrap().projects[0].name, "Стар проект");
    }

    #[test]
    fn an_earlier_form_keeps_its_four_accounts_when_the_window_opens_it() {
        for form in [1, 12, CHANGES.len()] {
            let place = Place::new();
            earlier(&place, form, &place.folder("Стар проект"));
            let p = Projects::open_or_begin(&place.data(), "Personal").unwrap();
            assert_eq!(p.profiles().unwrap(), four_logins(), "form {form}");
        }
    }

    /// By the steps of „Прочети ме“.
    #[test]
    fn after_a_return_to_the_copy_nothing_new_gets_a_number_that_was_used() {
        let place = Place::new();
        let last = CHANGES.len() - 1;
        earlier(&place, last, &place.folder("Стар проект"));
        let p = place.open();
        let later = p.add(&place.folder("По-късен")).unwrap();
        drop(p);
        let copy = format!("form-{last}-copy-1.sqlite");
        let copy = place.data().join(COPIES_FOLDER).join(copy);
        fs::copy(copy, place.data().join(DATABASE_FILE)).unwrap();

        let old = Projects::open_at(&place.data(), &CHANGES[..last]).unwrap();
        assert_eq!(form_of(&old.db).unwrap(), last);
        let count = |of: &str| -> i64 {
            let all = format!("SELECT count(*) FROM {of}");
            old.db.query_row(&all, [], |r| r.get(0)).unwrap()
        };
        assert_eq!((count("projects"), count("sessions")), (1, 1));
        old.db
            .execute_batch(
                "INSERT INTO projects (name, group_name, folder, profile)
                 VALUES ('Нов', '', 'C:\\x', 'codex-work');
                 INSERT INTO sessions (project_id, program, profile, folder, name, used_at)
                 VALUES (1, 'Codex', 'codex-work', 'C:\\x', 'Нова', 1);
                 INSERT INTO mcp_servers (server, mark) VALUES ('{}', x'00');",
            )
            .unwrap();
        // Whatever gives numbers: a table that is added later is asked here too.
        let numbered = numbers(&old.db).unwrap();
        assert_eq!(
            numbered.iter().map(|(of, _)| &**of).collect::<Vec<_>>(),
            ["mcp_servers", "projects", "sessions"]
        );
        for (of, _) in &numbered {
            let newest = format!("SELECT max(rowid) FROM {of}");
            let newest: i64 = old.db.query_row(&newest, [], |r| r.get(0)).unwrap();
            assert!(newest > 100_000 && newest > later, "{of}: {newest}");
        }
    }

    #[test]
    fn a_database_of_a_newer_program_is_refused_and_left_as_it_is() {
        let place = Place::new();
        drop(place.open());
        let file = place.data().join(DATABASE_FILE);
        let db = Connection::open(&file).unwrap();
        db.pragma_update(None, "user_version", 99).unwrap();
        drop(db);
        let before = fs::read(&file).unwrap();
        assert_eq!(
            Projects::open(&place.data()).unwrap_err(),
            DeskError::NewerDatabase
        );
        assert_eq!(fs::read(&file).unwrap(), before);
    }

    #[test]
    fn the_copy_that_is_shown_is_the_last_one_that_this_program_can_read() {
        let place = Place::new();
        assert_eq!(copy_to_read(&place.data()), None, "no copies at all");
        let folder = place.data().join(COPIES_FOLDER);
        fs::create_dir_all(&folder).unwrap();
        let (now, next) = (CHANGES.len(), CHANGES.len() + 1);
        for name in [
            "form-2-copy-7.sqlite".into(),
            format!("form-{now}-copy-9.sqlite"),
            format!("form-{now}-copy-10.sqlite"),
            format!("form-{next}-copy-1.sqlite"),
            "form-x-copy-1.sqlite".into(),
            "notes.txt".into(),
        ] {
            fs::write(folder.join::<String>(name), "").unwrap();
        }
        assert_eq!(
            copy_to_read(&place.data()),
            Some(folder.join(format!("form-{now}-copy-10.sqlite")))
        );
    }

    #[test]
    fn a_second_window_on_the_same_data_is_refused() {
        let place = Place::new();
        let first = place.open();
        assert_eq!(
            Projects::open(&place.data()).unwrap_err(),
            DeskError::AlreadyOpen
        );
        drop(first);
        place.open();
    }

    #[test]
    fn a_file_that_is_not_a_database_is_refused_and_kept() {
        let place = Place::new();
        let file = place.data().join(DATABASE_FILE);
        let text = "това не е база данни ".repeat(100);
        fs::write(&file, &text).unwrap();
        assert!(matches!(
            Projects::open(&place.data()).unwrap_err(),
            DeskError::Database(_)
        ));
        assert_eq!(fs::read_to_string(&file).unwrap(), text);
    }
}
