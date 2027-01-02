//! The sessions of a project: what is remembered about each one, and what would be
//! started for it. The conversation itself is kept by Claude Code or Codex: nothing here
//! reads or changes it.

use crate::environment;
use crate::error::DeskError;
use crate::other_model::{OtherModel, name_alone, of_a_file};
use crate::paths::COPIES;
use crate::profile::Profile;
use crate::programs::{Installed, find, now_ms};
use crate::projects::{Projects, is_a_name};
use crate::start::{Conversation, Start, Way, describe, number};
use crate::store::Store;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// Whether there is a conversation to return to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kept {
    /// The session was never started.
    None,
    Known,
    /// It was started, and only the program knows the number of its conversation.
    InTheProgram,
}

/// What is kept about a session. Whether its program runs now is not here: only the
/// terminal knows that, and no program outlives the window that started it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Session {
    pub id: i64,
    pub name: String,
    pub program: String,
    pub profile: String,
    pub way: Way,
    pub conversation: Kept,
    pub lead: bool,
    pub closed: bool,
    /// When it was made, chosen or started last, in milliseconds.
    pub used: i64,
    /// The folder of its separate copy, by its name in `copies`. `None`: it works in the project.
    pub copy: Option<String>,
}

/// The sessions of one project, in the order they were made and with the lead one first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Sessions {
    pub sessions: Vec<Session>,
    /// The one that the panel shows. Never a closed one.
    pub chosen: Option<i64>,
    /// What was started in the project, once for each program, the last one first.
    pub used: Vec<Used>,
}

/// A program and the account with which it was started last. A plain terminal has none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Used {
    pub program: String,
    pub profile: Option<String>,
}

/// The model of a conversation and how long it thinks, as the user chose them for this session.
/// Nothing chosen is what the program has by itself.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChosenModel {
    pub model: Option<String>,
    pub effort: Option<String>,
}

/// The name of the plain terminal among the programs.
pub const PLAIN: &str = "PowerShell";

/// What a start needs, read from the database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToStart {
    pub profile: Profile,
    pub folder: PathBuf,
    pub way: Way,
    pub conversation: Conversation,
}

impl ToStart {
    /// Whether it came in the file of a project and he has not chosen its model yet.
    fn is_of_a_file(&self) -> bool {
        let other = self.profile.other.as_ref();
        other.is_some_and(OtherModel::is_of_a_file)
    }
}

impl Projects {
    pub fn sessions(&self, project: i64) -> Result<Sessions, DeskError> {
        let (lead, chosen): (Option<i64>, Option<i64>) = self
            .db
            .query_row(
                "SELECT lead, chosen FROM projects WHERE id = ?1",
                [project],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or(DeskError::UnknownProject)?;
        let mut sessions: Vec<Session> = self
            .db
            .prepare(
                "SELECT id, name, program, profile, conversation IS NOT NULL,
                        started_at IS NOT NULL, closed, used_at, way, copy
                 FROM sessions WHERE project_id = ?1 ORDER BY id",
            )?
            .query_map([project], |row| {
                let id = row.get(0)?;
                let way = Way::read(&row.get::<_, String>(8)?);
                let (known, started) = (row.get(4)?, row.get(5)?);
                Ok(Session {
                    id,
                    name: row.get(1)?,
                    program: row.get(2)?,
                    profile: row.get(3)?,
                    way,
                    conversation: match (known, started) {
                        (true, _) => Kept::Known,
                        (false, true) if way == Way::Terminal => Kept::InTheProgram,
                        _ => Kept::None,
                    },
                    lead: lead == Some(id),
                    closed: row.get(6)?,
                    used: row.get(7)?,
                    copy: row.get(9)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        sessions.sort_by_key(|s| !s.lead);
        let used = self
            .db
            .prepare(
                "SELECT program, profile FROM used_programs WHERE project_id = ?1
                 ORDER BY used_at DESC, rowid DESC",
            )?
            .query_map([project], |row| {
                Ok(Used {
                    program: row.get(0)?,
                    profile: row.get(1)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(Sessions {
            sessions,
            chosen,
            used,
        })
    }

    /// Makes a session and chooses it. That the program is there is shown by `installed`,
    /// which only [`find`] gives.
    pub fn add_session(
        &mut self,
        project: i64,
        profile: &str,
        way: Way,
        installed: &Installed,
    ) -> Result<Sessions, DeskError> {
        let profile = self.profile(profile)?;
        if installed.client != profile.client {
            return Err(DeskError::ProgramOfAnotherProfile);
        }
        self.must_allow(project, &profile.id)?;
        let names: Vec<String> = self
            .sessions(project)?
            .sessions
            .into_iter()
            .map(|s| s.name)
            .collect();
        let name = (names.len() + 1..)
            .map(|n| desk_words::say!("Сесия {n}", "Session {n}"))
            .find(|n| !names.contains(n))
            .unwrap_or_default();

        let both = self.db.transaction()?;
        both.execute(
            "INSERT INTO sessions (project_id, program, profile, folder, name, used_at, way)
             SELECT id, ?2, ?3, folder, ?4, ?5, ?6 FROM projects WHERE id = ?1",
            params![
                project,
                profile.client.facts().name,
                profile.id,
                name,
                now_ms() as i64,
                way.name()
            ],
        )?;
        both.execute(
            "UPDATE projects SET chosen = ?2 WHERE id = ?1",
            params![project, both.last_insert_rowid()],
        )?;
        both.commit()?;
        self.sessions(project)
    }

    /// Another account, and with it perhaps another program, for a session that was never
    /// started. One that was started stays with what it began with.
    pub fn change_account(
        &mut self,
        id: i64,
        profile: &str,
        way: Way,
        installed: &Installed,
    ) -> Result<Sessions, DeskError> {
        let profile = self.profile(profile)?;
        if installed.client != profile.client {
            return Err(DeskError::ProgramOfAnotherProfile);
        }
        let project = self.project_of(id)?;
        self.must_allow(project, &profile.id)?;
        if profile.other.is_some() {
            // Only together with its model: `choose_other`.
            return Err(DeskError::OtherModelNotChosen);
        }
        let changed = self.db.execute(
            // Each account has its own list of models.
            "UPDATE sessions SET program = ?2, profile = ?3, way = ?4, first_account = NULL,
                    model = NULL, effort = NULL
             WHERE id = ?1 AND started_at IS NULL AND conversation IS NULL AND NOT closed",
            params![id, profile.client.facts().name, profile.id, way.name()],
        )?;
        if changed == 0 {
            return Err(DeskError::AlreadyStarted);
        }
        self.sessions(project)
    }

    /// Before its first start: from here on it works in this separate copy, and never leaves it. `folder` is
    /// the name of its folder in `copies`.
    pub fn give_copy(&self, id: i64, folder: &str) -> Result<Sessions, DeskError> {
        self.may_get_copy(id)?;
        let changed = self.db.execute(
            "UPDATE sessions SET copy = ?2
             WHERE id = ?1 AND started_at IS NULL AND conversation IS NULL AND copy IS NULL",
            params![id, folder],
        )?;
        if changed == 0 {
            return Err(DeskError::AlreadyStarted);
        }
        self.sessions(self.project_of(id)?)
    }

    /// The same question before the copy is made. Gives the project and the name of the session.
    pub fn may_get_copy(&self, id: i64) -> Result<(i64, String), DeskError> {
        let project = self.project_of(id)?;
        let all = self.sessions(project)?.sessions;
        let one = all.into_iter().find(|s| s.id == id);
        let one = one.ok_or(DeskError::UnknownSession)?;
        if one.closed {
            return Err(DeskError::ClosedSession);
        }
        if one.lead {
            return Err(DeskError::NotInACopy);
        }
        if one.conversation != Kept::None || one.copy.is_some() {
            return Err(DeskError::AlreadyStarted);
        }
        Ok((project, one.name))
    }

    /// Which model of another maker answers in this session, and by which account: his choice from the
    /// list. What was said with one account is not with another, so a conversation that has begun
    /// stays with its own.
    pub fn choose_other(
        &self,
        id: i64,
        profile: &str,
        model: &str,
        way: Way,
    ) -> Result<Sessions, DeskError> {
        let (project, was) = self.stands(id)?;
        self.must_allow(project, profile)?;
        let profile = self.profile(profile)?;
        let other = profile.other.ok_or(DeskError::OtherModelNotChosen)?;
        let other = OtherModel {
            model: model.into(),
            ..other
        };
        other.check()?;
        if was.profile.id == profile.id {
            self.db.execute(
                "UPDATE sessions SET model = ?2, effort = NULL WHERE id = ?1",
                params![id, other.model],
            )?;
            return self.sessions(project);
        }
        // The one from a file waits for this choice: its text stays here to be read, and the program
        // begins anew.
        if was.conversation != Conversation::New && !was.is_of_a_file() {
            return Err(DeskError::AlreadyStarted);
        }
        self.db.execute(
            "UPDATE sessions SET program = ?2, profile = ?3, way = ?4, model = ?5, effort = NULL,
                    first_account = NULL, conversation = NULL, started_at = NULL
             WHERE id = ?1",
            params![
                id,
                profile.client.facts().name,
                profile.id,
                way.name(),
                other.model
            ],
        )?;
        self.sessions(project)
    }

    /// The accounts with a key and the models that answered in sessions, the last one first, and those of this
    /// project before all others. Not what only a file of a project named.
    pub fn models_used(&self, project: i64) -> Result<Vec<(String, String)>, DeskError> {
        Ok(self
            .db
            .prepare(
                "SELECT s.profile, coalesce(s.model, o.model) AS used
                 FROM sessions s JOIN other_models o ON o.profile = s.profile
                 WHERE s.started_at IS NOT NULL AND used NOT LIKE ?2 || '%'
                 ORDER BY s.project_id = ?1 DESC, s.used_at DESC, s.id DESC LIMIT 50",
            )?
            .query_map(params![project, of_a_file(None)], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })?
            .collect::<Result<_, _>>()?)
    }

    /// The same session in the other way. The number of its conversation, if there is one,
    /// holds in both.
    pub fn set_way(&self, id: i64, way: Way) -> Result<Sessions, DeskError> {
        let project = self.project_of(id)?;
        self.db.execute(
            "UPDATE sessions SET way = ?2 WHERE id = ?1",
            params![id, way.name()],
        )?;
        self.sessions(project)
    }

    pub fn rename_session(&self, id: i64, name: &str) -> Result<Sessions, DeskError> {
        let name = name.trim();
        if !is_a_name(name) {
            return Err(DeskError::BadSessionName);
        }
        let project = self.project_of(id)?;
        self.db.execute(
            "UPDATE sessions SET name = ?2 WHERE id = ?1",
            params![id, name],
        )?;
        self.sessions(project)
    }

    /// A project has one place for its lead session, so a new one takes it from the other.
    pub fn set_lead(&self, id: i64, lead: bool) -> Result<Sessions, DeskError> {
        let project = self.project_of(id)?;
        if lead && self.copy_of(id)?.is_some() {
            return Err(DeskError::NotInACopy);
        }
        if lead {
            self.db
                .execute("UPDATE projects SET lead = ?2 WHERE id = ?1", [project, id])?;
        } else {
            self.db.execute(
                "UPDATE projects SET lead = NULL WHERE id = ?1 AND lead = ?2",
                [project, id],
            )?;
        }
        self.sessions(project)
    }

    pub fn choose_session(&mut self, id: i64) -> Result<Sessions, DeskError> {
        let project = self.project_of(id)?;
        let both = self.db.transaction()?;
        let open = both.execute(
            "UPDATE sessions SET used_at = ?2 WHERE id = ?1 AND NOT closed",
            params![id, now_ms() as i64],
        )?;
        if open == 0 {
            return Err(DeskError::ClosedSession);
        }
        both.execute(
            "UPDATE projects SET chosen = ?2 WHERE id = ?1",
            [project, id],
        )?;
        both.commit()?;
        self.sessions(project)
    }

    /// Takes the session out of the list. It keeps everything, the lead mark too.
    pub fn close_session(&mut self, id: i64) -> Result<Sessions, DeskError> {
        let project = self.project_of(id)?;
        let both = self.db.transaction()?;
        both.execute("UPDATE sessions SET closed = 1 WHERE id = ?1", [id])?;
        both.execute("UPDATE projects SET chosen = NULL WHERE chosen = ?1", [id])?;
        both.commit()?;
        self.sessions(project)
    }

    /// Puts a closed session back in the list and chooses it.
    pub fn reopen_session(&mut self, id: i64) -> Result<Sessions, DeskError> {
        self.project_of(id)?;
        self.db
            .execute("UPDATE sessions SET closed = 0 WHERE id = ?1", [id])?;
        self.choose_session(id)
    }

    /// Forgets the session. Its conversation stays where the program keeps it.
    pub fn remove_session(&self, id: i64) -> Result<Sessions, DeskError> {
        let project = self.project_of(id)?;
        self.db
            .execute("DELETE FROM sessions WHERE id = ?1", [id])?;
        self.sessions(project)
    }

    /// What to start for a session. Asked before each start, because the project may have
    /// stopped allowing the account after the session was made.
    pub fn to_start(&self, id: i64) -> Result<ToStart, DeskError> {
        let (project, what) = self.stands(id)?;
        if what.is_of_a_file() {
            return Err(DeskError::OtherModelOfFile);
        }
        self.must_allow(project, &what.profile.id)?;
        Ok(what)
    }

    /// The same also while its account may not work, for its text to be read. Nothing is started
    /// with this.
    pub fn to_show(&self, id: i64) -> Result<ToStart, DeskError> {
        Ok(self.stands(id)?.1)
    }

    fn stands(&self, id: i64) -> Result<(i64, ToStart), DeskError> {
        type Row = (
            i64,
            String,
            String,
            Option<String>,
            bool,
            bool,
            String,
            Option<String>,
        );
        let (project, profile, folder, conversation, started, closed, way, copy): Row = self
            .db
            .query_row(
                "SELECT project_id, profile, folder, conversation, started_at IS NOT NULL,
                        closed, way, copy
                 FROM sessions WHERE id = ?1",
                [id],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                    ))
                },
            )
            .optional()?
            .ok_or(DeskError::UnknownSession)?;
        if closed {
            return Err(DeskError::ClosedSession);
        }
        let way = Way::read(&way);
        let mut profile = self.profile(&profile)?;
        if let Some(other) = &mut profile.other
            && let Some(model) = self.model(id)?.model
        {
            other.model = model;
        }
        let what = ToStart {
            profile,
            // Never that of the project for a session of a copy, also when the copy is gone.
            folder: copy.map_or_else(
                || folder.into(),
                |copy| self.data_folder.join(COPIES).join(copy),
            ),
            way,
            conversation: match conversation {
                Some(id) => Conversation::Return(id),
                None if started && way == Way::Terminal => Conversation::Choose,
                None => Conversation::New,
            },
        };
        Ok((project, what))
    }

    /// Remembers a start: the number of the conversation when it is known, and that the
    /// account was used. The window has no command for it.
    pub fn started(&mut self, id: i64, conversation: Option<&str>) -> Result<(), DeskError> {
        let conversation = conversation.map(number).transpose()?;
        let both = self.db.transaction()?;
        first_start(&both, id)?;
        let rows = both.execute(
            "UPDATE sessions SET started_at = ?2, used_at = ?2,
                    conversation = coalesce(?3, conversation) WHERE id = ?1",
            params![id, now_ms() as i64, conversation],
        )?;
        if rows == 0 {
            return Err(DeskError::UnknownSession);
        }
        used(&both, id)?;
        Ok(both.commit()?)
    }

    /// Remembers that a conversation outside a terminal was opened. Its number comes with its
    /// first turn, and its account was started and is in use from now.
    pub fn opened(&self, id: i64) -> Result<(), DeskError> {
        first_start(&self.db, id)?;
        used(&self.db, id)
    }

    /// Remembers the start of a plain terminal in a project.
    pub fn started_plain(&self, project: i64) -> Result<(), DeskError> {
        self.db.execute(
            "INSERT OR REPLACE INTO used_programs (project_id, program, used_at)
             SELECT id, ?2, ?3 FROM projects WHERE id = ?1",
            params![project, PLAIN, now_ms() as i64],
        )?;
        Ok(())
    }

    /// The number that Codex gave to a conversation outside a terminal. In a terminal the
    /// number comes only from the start itself.
    pub fn keep_conversation(&mut self, id: i64, number: &str) -> Result<Sessions, DeskError> {
        let (project, way): (i64, String) = self
            .db
            .query_row(
                "SELECT project_id, way FROM sessions WHERE id = ?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or(DeskError::UnknownSession)?;
        if Way::read(&way) != Way::Conversation {
            return Err(DeskError::BadConversation);
        }
        self.started(id, Some(number))?;
        self.sessions(project)
    }

    /// The model that the user chose for this session.
    pub fn model(&self, id: i64) -> Result<ChosenModel, DeskError> {
        self.db
            .query_row(
                "SELECT model, effort FROM sessions WHERE id = ?1",
                [id],
                |row| {
                    Ok(ChosenModel {
                        model: row.get(0)?,
                        effort: row.get(1)?,
                    })
                },
            )
            .optional()?
            .ok_or(DeskError::UnknownSession)
    }

    pub fn keep_model(&self, id: i64, chosen: &ChosenModel) -> Result<(), DeskError> {
        // By `choose_other` alone: a panel that says which model it has is not his choice.
        let was = self.model(id)?.model;
        if was.is_some_and(|was| was != name_alone(&was)) {
            return Err(DeskError::OtherModelOfFile);
        }
        let rows = self.db.execute(
            "UPDATE sessions SET model = ?2, effort = ?3 WHERE id = ?1",
            params![id, chosen.model, chosen.effort],
        )?;
        (rows > 0).then_some(()).ok_or(DeskError::UnknownSession)
    }

    /// The next start begins a new conversation, with the account of that start. The earlier
    /// one stays where the program keeps it, and this session no longer leads to it.
    pub fn forget_conversation(&self, id: i64) -> Result<Sessions, DeskError> {
        let project = self.project_of(id)?;
        self.db.execute(
            "UPDATE sessions SET conversation = NULL, started_at = NULL, first_account = NULL
             WHERE id = ?1",
            [id],
        )?;
        self.sessions(project)
    }

    /// The number that Claude Code says its conversation has now: after `/clear` it is another
    /// one, and when the user chose from the list of the program it was not known before.
    /// Answers with the project when it is news.
    pub fn conversation_is(&self, id: i64, conversation: &str) -> Result<Option<i64>, DeskError> {
        let news = self.db.execute(
            "UPDATE sessions SET conversation = ?2
             WHERE id = ?1 AND way = ?3 AND conversation IS NOT ?2",
            params![id, number(conversation)?, Way::Terminal.name()],
        )?;
        (news > 0).then(|| self.project_of(id)).transpose()
    }

    /// The accounts that were started from here at least once.
    pub fn started_accounts(&self) -> Result<Vec<String>, DeskError> {
        Ok(self
            .db
            .prepare("SELECT profile FROM started_accounts ORDER BY profile")?
            .query_map([], |row| row.get(0))?
            .collect::<Result<_, _>>()?)
    }

    /// How it is shown, also while its account may not be started: then its text is still read.
    pub fn way_of(&self, session: i64) -> Result<Way, DeskError> {
        self.db
            .query_row("SELECT way FROM sessions WHERE id = ?1", [session], |r| {
                r.get::<_, String>(0)
            })
            .optional()?
            .map(|way| Way::read(&way))
            .ok_or(DeskError::UnknownSession)
    }

    pub fn project_of(&self, session: i64) -> Result<i64, DeskError> {
        self.db
            .query_row(
                "SELECT project_id FROM sessions WHERE id = ?1",
                [session],
                |row| row.get(0),
            )
            .optional()?
            .ok_or(DeskError::UnknownSession)
    }

    /// The name of the folder of its separate copy.
    pub fn copy_of(&self, session: i64) -> Result<Option<String>, DeskError> {
        self.db
            .query_row("SELECT copy FROM sessions WHERE id = ?1", [session], |r| {
                r.get(0)
            })
            .optional()?
            .ok_or(DeskError::UnknownSession)
    }

    fn must_allow(&self, project: i64, profile: &str) -> Result<(), DeskError> {
        let account = self.profile(profile)?;
        if account.off_since.is_some() {
            return Err(DeskError::AccountOffTheList(account.label));
        }
        let allowed = self.allowed(project)?;
        (allowed.iter().any(|a| a == profile))
            .then_some(())
            .ok_or(DeskError::AccountNotAllowed)
    }
}

/// What would be started, in words for the window. Of the variables it holds the names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub program: String,
    pub arguments: Vec<String>,
    pub folder: String,
    pub account: String,
    /// The variables that are set here and not inherited.
    pub own_variables: Vec<String>,
    pub other_variables: Vec<String>,
    /// The names of the MCP servers of the user that go with it, and of those that are for it and do not go
    /// before he looks at them. The window fills them in.
    pub servers: Vec<String>,
    pub servers_stay: Vec<String>,
    /// Those that Codex gets only in „Разговор“, when it starts in a terminal.
    pub servers_only_in_talk: Vec<String>,
    /// Of a session in a separate copy: those that do not go, since they would work in the project itself.
    pub servers_in_project: Vec<String>,
    /// Those of `.mcp.json`, which Claude Code may start by itself, and whether such a file cannot be read.
    pub servers_of_files: Vec<String>,
    /// So many more of them.
    pub servers_of_files_more: usize,
    pub servers_unread: bool,
}

/// Stands in the plan for a number that is made anew at each start.
fn new_number() -> &'static str {
    desk_words::text("‹нов номер›", "‹new number›")
}

/// Everything for the start itself. `path` is the variable PATH and `parent` all variables
/// of this process. Does not use the database: looking for a program can take time.
pub fn prepare(
    store: &Store,
    what: &ToStart,
    path: &OsStr,
    parent: impl IntoIterator<Item = (OsString, OsString)>,
) -> Result<Start, DeskError> {
    describe(
        store,
        &what.profile,
        &find(what.profile.client, path)?,
        &what.folder,
        what.way,
        &what.conversation,
        parent,
    )
}

/// The same start as [`prepare`] gives, to be shown.
pub fn plan(
    store: &Store,
    what: &ToStart,
    path: &OsStr,
    parent: impl IntoIterator<Item = (OsString, OsString)>,
) -> Result<Plan, DeskError> {
    let start = prepare(store, what, path, parent)?;
    let text = |p: &Path| p.display().to_string();
    let made_now = start
        .conversation
        .filter(|_| what.conversation == Conversation::New);
    let arguments = start.arguments.iter().map(|a| a.to_string_lossy());
    let names = start.variables.iter().map(|v| v.0.to_string_lossy());
    let (mut other_variables, own_variables): (Vec<String>, Vec<String>) = names
        .map(String::from)
        .partition(|name| environment::is_passed_on(name) || environment::is_of_the_network(name));
    other_variables.sort_by_key(|n| n.to_uppercase());
    Ok(Plan {
        program: text(&start.program),
        arguments: arguments
            .map(|a| match &made_now {
                Some(id) if *id == a => new_number().into(),
                _ => a.into(),
            })
            .collect(),
        folder: text(&start.folder),
        account: what.profile.label.clone(),
        own_variables,
        other_variables,
        servers: vec![],
        servers_stay: vec![],
        servers_only_in_talk: vec![],
        servers_in_project: vec![],
        servers_of_files: vec![],
        servers_of_files_more: 0,
        servers_unread: false,
    })
}

/// The account of a session was started from here, now or before.
fn first_start(db: &Connection, session: i64) -> Result<(), DeskError> {
    db.execute(
        "INSERT OR IGNORE INTO started_accounts (profile, first_at)
         SELECT profile, ?2 FROM sessions WHERE id = ?1",
        params![session, now_ms() as i64],
    )?;
    Ok(())
}

/// The program of this session is the one used last in its project, with its account.
fn used(db: &Connection, session: i64) -> Result<(), DeskError> {
    db.execute(
        "INSERT OR REPLACE INTO used_programs (project_id, program, profile, used_at)
         SELECT project_id, program, profile, ?2 FROM sessions WHERE id = ?1",
        params![session, now_ms() as i64],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::{Client, four_logins};
    use std::fs;

    const ID: &str = "0199f3a2-7c11-7d02-9b1e-5a3c2f7e8d10";

    /// A data folder, two projects and a folder with stand-ins for both programs.
    struct Place {
        all: tempfile::TempDir,
        projects: Projects,
        a: i64,
        b: i64,
    }

    impl Place {
        fn new() -> Self {
            let all = tempfile::tempdir().unwrap();
            for name in ["данни", "Проект А", "Проект Б", "програми"] {
                fs::create_dir(all.path().join(name)).unwrap();
            }
            for name in ["claude.exe", "codex.exe"] {
                fs::write(all.path().join("програми").join(name), "never run").unwrap();
            }
            let store = Store {
                root: all.path().join("данни"),
            };
            store.prepare(&four_logins()).unwrap();
            let projects = Projects::open(&store.root).unwrap();
            let [a, b] =
                ["Проект А", "Проект Б"].map(|n| projects.add(&all.path().join(n)).unwrap());
            Self {
                all,
                projects,
                a,
                b,
            }
        }
        fn store(&self) -> Store {
            Store {
                root: self.all.path().join("данни"),
            }
        }
        fn path(&self) -> OsString {
            self.all.path().join("програми").into()
        }
        fn installed(&self, client: Client) -> Installed {
            find(client, &self.path()).unwrap()
        }
        /// The id of a new session.
        fn make(&mut self, project: i64, profile: &str) -> i64 {
            self.make_as(project, profile, Way::Terminal).unwrap()
        }
        fn make_as(&mut self, project: i64, profile: &str, way: Way) -> Result<i64, DeskError> {
            let installed = self.installed(self.projects.profile(profile).unwrap().client);
            let made = self
                .projects
                .add_session(project, profile, way, &installed)?;
            Ok(made.chosen.unwrap())
        }
        fn allow(&self, project: i64, profile: &str, allowed: &[&str]) -> Result<(), DeskError> {
            let allowed: Vec<_> = allowed.iter().map(|a| a.to_string()).collect();
            self.projects.change(project, "Име", "", profile, &allowed)
        }
        fn again(self) -> Self {
            let Self {
                all,
                projects,
                a,
                b,
            } = self;
            drop(projects);
            let projects = Projects::open(&all.path().join("данни")).unwrap();
            Self {
                all,
                projects,
                a,
                b,
            }
        }
        fn plan(&self, session: i64) -> Result<Plan, DeskError> {
            let secret = [("OPENAI_API_KEY", "made-up"), ("Path", r"C:\made-up")];
            plan(
                &self.store(),
                &self.projects.to_start(session)?,
                &self.path(),
                secret.map(|(n, v)| (n.into(), v.into())),
            )
        }
    }

    fn ids(s: &Sessions, closed: bool) -> Vec<i64> {
        let some = s.sessions.iter().filter(|s| s.closed == closed);
        some.map(|s| s.id).collect()
    }

    #[test]
    fn a_new_session_remembers_its_program_account_and_folder_and_is_chosen() {
        let mut p = Place::new();
        let before = now_ms() as i64;
        let id = p.make(p.a, "codex-work");
        let all = p.projects.sessions(p.a).unwrap();
        assert_eq!(all.chosen, Some(id));
        let s = &all.sessions[0];
        assert_eq!(
            (s.name.as_str(), s.program.as_str(), s.profile.as_str()),
            ("Сесия 1", "Codex", "codex-work")
        );
        assert_eq!(s.conversation, Kept::None);
        assert!(!s.lead && !s.closed && s.used >= before);
        let what = p.projects.to_start(id).unwrap();
        assert!(what.folder.ends_with("Проект А"));
        assert_eq!(what.conversation, Conversation::New);
        assert!(p.projects.sessions(p.b).unwrap().sessions.is_empty());
    }

    #[test]
    fn a_new_session_is_named_in_the_language_of_now_and_an_old_one_keeps_its_name() {
        let mut p = Place::new();
        p.make(p.a, "codex-work");
        desk_words::in_language(desk_words::Language::English, || p.make(p.a, "codex-work"));
        let all = p.projects.sessions(p.a).unwrap().sessions;
        let names: Vec<_> = all.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Сесия 1", "Session 2"]);
    }

    #[test]
    fn a_new_name_is_not_one_that_is_there() {
        let mut p = Place::new();
        let one = p.make(p.a, "codex-work");
        p.make(p.a, "codex-work");
        p.make(p.a, "codex-work");
        p.projects.remove_session(one).unwrap();
        p.make(p.a, "codex-work");
        let all = p.projects.sessions(p.a).unwrap().sessions;
        let names: Vec<_> = all.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Сесия 2", "Сесия 3", "Сесия 4"]);
    }

    #[test]
    fn the_program_and_the_account_change_only_before_the_first_start() {
        let mut p = Place::new();
        let [claude, codex] = [Client::ClaudeCode, Client::Codex].map(|c| p.installed(c));
        let id = p.make(p.a, "claude-personal");
        p.projects.set_lead(id, true).unwrap();
        let talk = Way::Conversation;
        let all = p.projects.change_account(id, "codex-work", talk, &codex);
        let one = all.unwrap().sessions.remove(0);
        assert_eq!(
            (one.id, one.name.as_str(), one.lead, one.program.as_str()),
            (id, "Сесия 1", true, "Codex"),
            "it is the same session"
        );
        assert_eq!((one.profile.as_str(), one.way), ("codex-work", talk));
        let before = p.projects.sessions(p.a).unwrap();
        p.allow(p.a, "codex-work", &["codex-work", "claude-work"])
            .unwrap();
        for (profile, way, program, problem) in [
            (
                "claude-personal",
                Way::Terminal,
                &claude,
                DeskError::AccountNotAllowed,
            ),
            (
                "claude-work",
                Way::Terminal,
                &codex,
                DeskError::ProgramOfAnotherProfile,
            ),
            ("nobody", talk, &codex, DeskError::UnknownProfile),
        ] {
            let answer = p.projects.change_account(id, profile, way, program);
            assert_eq!(answer, Err(problem), "{profile}");
        }
        assert_eq!(p.projects.sessions(p.a).unwrap(), before);
        p.projects.started(id, None).unwrap();
        for _ in 0..2 {
            let answer = p
                .projects
                .change_account(id, "claude-work", Way::Terminal, &claude);
            assert_eq!(answer, Err(DeskError::AlreadyStarted));
            p.projects.started(id, Some(ID)).unwrap();
        }
        // A new conversation is a new beginning.
        p.projects.forget_conversation(id).unwrap();
        let answer = p
            .projects
            .change_account(id, "claude-work", Way::Terminal, &claude);
        assert_eq!(answer.unwrap().sessions[0].profile, "claude-work");
    }

    #[test]
    fn what_was_started_last_in_a_project_is_remembered_by_program() {
        let mut p = Place::new();
        let used = |p: &Place, project| -> Vec<(String, Option<String>)> {
            let all = p.projects.sessions(project).unwrap().used;
            all.into_iter().map(|u| (u.program, u.profile)).collect()
        };
        let one = |program: &str, profile: &str| (program.to_string(), Some(profile.to_string()));
        let [first, second] = ["claude-work", "claude-personal"].map(|a| p.make(p.a, a));
        let codex = p.make(p.a, "codex-work");
        assert!(used(&p, p.a).is_empty(), "a session that is only made");
        for id in [first, codex, second] {
            // A conversation is only opened.
            if id == codex {
                p.projects.opened(id).unwrap();
            } else {
                p.projects.started(id, None).unwrap();
            }
            // The times are in milliseconds.
            std::thread::sleep(std::time::Duration::from_millis(3));
        }
        let now = [
            one("Claude Code", "claude-personal"),
            one("Codex", "codex-work"),
        ];
        assert_eq!(used(&p, p.a), now);
        p.projects.started_plain(p.a).unwrap();
        p.projects.started_plain(99).unwrap();
        assert_eq!(used(&p, p.a)[0], (PLAIN.to_string(), None));
        assert!(used(&p, p.b).is_empty(), "each project has its own");
        // It outlives its session and a restart.
        p.projects.remove_session(second).unwrap();
        let p = p.again();
        assert_eq!(used(&p, p.a)[1..], now);
    }

    #[test]
    fn the_model_stays_with_its_session_and_goes_with_its_account() {
        let mut p = Place::new();
        let [a, b] = [(); 2].map(|()| {
            p.make_as(p.a, "codex-work", Way::Conversation)
                .expect("a conversation")
        });
        let chosen = ChosenModel {
            model: Some("made-up-max".into()),
            effort: Some("high".into()),
        };
        p.projects.keep_model(a, &chosen).unwrap();
        let mut p = p.again();
        assert_eq!(p.projects.model(a).unwrap(), chosen);
        assert_eq!(p.projects.model(b).unwrap(), ChosenModel::default());
        let later = p.make_as(p.a, "codex-work", Way::Conversation).unwrap();
        assert_eq!(p.projects.model(later).unwrap(), ChosenModel::default());

        // What belongs to the conversation goes, the choice for the session stays.
        p.projects.keep_conversation(a, ID).unwrap();
        p.projects.forget_conversation(a).unwrap();
        assert_eq!(p.projects.model(a).unwrap(), chosen);
        let codex = p.installed(Client::Codex);
        p.projects
            .change_account(a, "codex-personal", Way::Conversation, &codex)
            .unwrap();
        assert_eq!(p.projects.model(a).unwrap(), ChosenModel::default());

        p.projects.keep_model(b, &chosen).unwrap();
        p.projects.keep_model(b, &ChosenModel::default()).unwrap();
        assert_eq!(p.projects.model(b).unwrap(), ChosenModel::default());
        assert_eq!(p.projects.model(99), Err(DeskError::UnknownSession));
        assert_eq!(
            p.projects.keep_model(99, &chosen),
            Err(DeskError::UnknownSession)
        );
    }

    /// A session with a separate copy, whose folder is there.
    fn in_a_copy(p: &mut Place, folder: &str) -> i64 {
        let id = p.make(p.a, "claude-work");
        fs::create_dir_all(p.store().root.join(COPIES).join(folder)).unwrap();
        p.projects.give_copy(id, folder).unwrap();
        id
    }

    #[test]
    fn a_session_of_a_copy_starts_in_it_and_never_in_the_project() {
        let mut p = Place::new();
        let id = in_a_copy(&mut p, "abc-site");
        let copy = p.store().root.join(COPIES).join("abc-site");
        let what = p.projects.to_start(id).unwrap();
        assert_eq!(what.folder, copy);
        assert_eq!(p.projects.copy_of(id).unwrap().as_deref(), Some("abc-site"));

        fs::remove_dir(&copy).unwrap();
        let what = p.projects.to_start(id).unwrap();
        assert_eq!(what.folder, copy, "also when it is gone");
        let why = plan(&p.store(), &what, &p.path(), vec![]).unwrap_err();
        assert_eq!(why, DeskError::CopyGone);

        let plain = p.make(p.a, "claude-work");
        assert_eq!(p.projects.copy_of(plain), Ok(None));
        let what = p.projects.to_start(plain).unwrap();
        assert_eq!(what.folder, p.projects.folder(p.a).unwrap());
    }

    #[test]
    fn a_session_of_a_copy_does_not_lead() {
        let mut p = Place::new();
        let id = in_a_copy(&mut p, "abc-site");
        assert_eq!(p.projects.set_lead(id, true), Err(DeskError::NotInACopy));
        let plain = p.make(p.a, "claude-work");
        assert!(p.projects.set_lead(plain, true).is_ok());
    }

    #[test]
    fn a_copy_is_given_once_and_only_before_the_first_start() {
        let mut p = Place::new();
        let id = in_a_copy(&mut p, "abc-site");
        let again = p.projects.give_copy(id, "abd-site");
        assert_eq!(again, Err(DeskError::AlreadyStarted));
        let begun = p.make(p.a, "claude-work");
        p.projects.started(begun, None).unwrap();
        let lead = p.make(p.a, "claude-work");
        p.projects.set_lead(lead, true).unwrap();
        for (one, why) in [
            (begun, DeskError::AlreadyStarted),
            (lead, DeskError::NotInACopy),
            (99, DeskError::UnknownSession),
        ] {
            assert_eq!(p.projects.may_get_copy(one), Err(why.clone()));
            assert_eq!(p.projects.give_copy(one, "abe-site"), Err(why));
        }
        assert_eq!(p.projects.copy_of(begun), Ok(None));
    }

    #[test]
    fn copies_are_off_until_he_switches_them_on_for_one_project() {
        use crate::projects::CopyChoice;
        let p = Place::new();
        assert_eq!(p.projects.copies(p.a), Ok(CopyChoice::default()));
        let choice = CopyChoice {
            on: true,
            with: vec![".env".into()],
        };
        p.projects.set_copies(p.a, &choice).unwrap();
        assert_eq!(p.projects.copies(p.a), Ok(choice.clone()));
        assert!(!p.projects.copies(p.b).unwrap().on);
        let gone = p.projects.set_copies(99, &choice);
        assert_eq!(gone, Err(DeskError::UnknownProject));
    }

    #[test]
    fn a_session_is_renamed() {
        let mut p = Place::new();
        let id = p.make(p.a, "claude-work");
        let all = p.projects.rename_session(id, "  Преглед на кода ").unwrap();
        assert_eq!(all.sessions[0].name, "Преглед на кода");
        for bad in ["", "  ", "два\nреда", &"я".repeat(81)] {
            assert_eq!(
                p.projects.rename_session(id, bad),
                Err(DeskError::BadSessionName)
            );
        }
        assert_eq!(p.projects.sessions(p.a).unwrap(), all);
    }

    #[test]
    fn a_closed_session_leaves_the_list_and_comes_back_as_it_was() {
        let mut p = Place::new();
        let [one, two] = ["claude-work", "codex-work"].map(|a| p.make(p.a, a));
        p.projects.set_lead(two, true).unwrap();
        p.projects.started(two, Some(ID)).unwrap();

        let all = p.projects.close_session(two).unwrap();
        assert_eq!((ids(&all, false), ids(&all, true)), (vec![one], vec![two]));
        assert_eq!(all.chosen, None);
        assert_eq!(
            p.projects.choose_session(two),
            Err(DeskError::ClosedSession)
        );
        assert_eq!(p.projects.to_start(two), Err(DeskError::ClosedSession));

        let all = p.projects.reopen_session(two).unwrap();
        assert_eq!(all.chosen, Some(two));
        let back = &all.sessions[0];
        assert!(back.id == two && back.lead && !back.closed);
        assert_eq!(back.conversation, Kept::Known);
    }

    #[test]
    fn closing_another_session_keeps_the_chosen_one() {
        let mut p = Place::new();
        let [one, two] = ["claude-work", "codex-work"].map(|a| p.make(p.a, a));
        assert_eq!(p.projects.close_session(one).unwrap().chosen, Some(two));
    }

    #[test]
    fn a_removed_session_is_gone_with_its_marks_and_the_rest_stays() {
        let mut p = Place::new();
        let [one, two] = ["claude-work", "codex-work"].map(|a| p.make(p.a, a));
        p.projects.set_lead(two, true).unwrap();
        let all = p.projects.remove_session(two).unwrap();
        assert_eq!((ids(&all, false), all.chosen), (vec![one], None));
        assert!(!all.sessions[0].lead);
        let lead: Option<i64> = p
            .projects
            .db
            .query_row("SELECT lead FROM projects WHERE id = ?1", [p.a], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(lead, None);
        let gone = Err(DeskError::UnknownSession);
        assert_eq!(p.projects.choose_session(two), gone);
        assert_eq!(p.projects.close_session(two), gone);
        assert_eq!(p.projects.reopen_session(two), gone);
        assert_eq!(p.projects.remove_session(two), gone);
        assert_eq!(p.projects.set_lead(two, true), gone);
        assert_eq!(p.projects.rename_session(two, "x"), gone);
        assert_eq!(
            p.projects.started(two, None),
            Err(DeskError::UnknownSession)
        );
        assert_eq!(p.projects.to_start(two), Err(DeskError::UnknownSession));
    }

    #[test]
    fn a_project_has_at_most_one_lead_session_and_it_stands_first() {
        let mut p = Place::new();
        let [one, two, three] =
            ["claude-work", "codex-work", "codex-personal"].map(|a| p.make(p.a, a));
        let other = p.make(p.b, "codex-work");
        p.projects.set_lead(other, true).unwrap();
        let leads = |s: &Sessions| -> Vec<i64> {
            let some = s.sessions.iter().filter(|s| s.lead);
            some.map(|s| s.id).collect()
        };
        for id in [two, three] {
            let all = p.projects.set_lead(id, true).unwrap();
            assert_eq!(leads(&all), [id]);
        }
        let all = p.projects.sessions(p.a).unwrap();
        assert_eq!(ids(&all, false), [three, one, two]);
        // Taking the mark from one that does not have it changes nothing.
        assert_eq!(leads(&p.projects.set_lead(one, false).unwrap()), [three]);
        assert!(leads(&p.projects.set_lead(three, false).unwrap()).is_empty());
        assert_eq!(leads(&p.projects.sessions(p.b).unwrap()), [other]);
    }

    #[test]
    fn an_account_that_the_project_does_not_allow_is_refused() {
        let mut p = Place::new();
        let early = p.make(p.a, "claude-personal");
        p.allow(p.a, "claude-work", &["claude-work"]).unwrap();
        let claude = p.installed(Client::ClaudeCode);
        let codex = p.installed(Client::Codex);
        let before = p.projects.sessions(p.a).unwrap();
        for (profile, program, problem) in [
            ("claude-personal", &claude, DeskError::AccountNotAllowed),
            ("codex-work", &codex, DeskError::AccountNotAllowed),
            ("claude-work", &codex, DeskError::ProgramOfAnotherProfile),
            ("nobody", &codex, DeskError::UnknownProfile),
        ] {
            let made = p.projects.add_session(p.a, profile, Way::Terminal, program);
            assert_eq!(made, Err(problem), "{profile}");
        }
        assert_eq!(p.projects.sessions(p.a).unwrap(), before);
        // One made earlier stays in the list and is not started.
        assert_eq!(p.plan(early), Err(DeskError::AccountNotAllowed));
        assert!(p.projects.to_show(early).is_ok(), "but it can be read");
        // The other project still allows it.
        p.make(p.b, "claude-personal");
        assert_eq!(
            p.projects
                .add_session(99, "claude-work", Way::Terminal, &claude),
            Err(DeskError::UnknownProject)
        );
    }

    #[test]
    fn a_session_waits_while_its_account_is_off_the_list() {
        let mut p = Place::new();
        let id = p.make(p.a, "codex-work");
        p.projects.started(id, Some(ID)).unwrap();
        let other = p.make(p.a, "claude-work");
        let before = p.projects.sessions(p.a).unwrap();
        let stood = p.projects.to_start(id).unwrap();
        p.projects.take_off("codex-work").unwrap();

        let shown = p.projects.to_show(id).unwrap();
        assert_eq!(
            (shown.conversation, shown.folder),
            (stood.conversation, stood.folder)
        );
        let off = DeskError::AccountOffTheList("Codex · Служебен".into());
        assert_eq!(p.plan(id), Err(off.clone()));
        assert_eq!(
            p.make_as(p.a, "codex-work", Way::Terminal),
            Err(off.clone())
        );
        let codex = p.installed(Client::Codex);
        assert_eq!(
            p.projects
                .change_account(other, "codex-work", Way::Terminal, &codex),
            Err(off)
        );
        assert_eq!(p.projects.sessions(p.a).unwrap(), before, "nothing is lost");
        assert!(p.plan(other).is_ok(), "the others work");

        p.projects.put_back("codex-work").unwrap();
        assert!(p.plan(id).is_ok());
    }

    #[test]
    fn the_list_of_accounts_keeps_at_least_the_default_one() {
        let p = Place::new();
        for (default, allowed, problem) in [
            ("claude-work", vec![], DeskError::DefaultNotAllowed),
            (
                "claude-work",
                vec!["codex-work"],
                DeskError::DefaultNotAllowed,
            ),
            (
                "claude-work",
                vec!["claude-work", "x"],
                DeskError::UnknownProfile,
            ),
        ] {
            assert_eq!(p.allow(p.a, default, &allowed), Err(problem));
        }
        assert_eq!(p.projects.allowed(p.a).unwrap().len(), 4);
        // In the order of the accounts and once each.
        let many = ["codex-work", "claude-work", "codex-work"];
        p.allow(p.a, "codex-work", &many).unwrap();
        assert_eq!(
            p.projects.allowed(p.a).unwrap(),
            ["claude-work", "codex-work"]
        );
    }

    #[test]
    fn everything_comes_back_after_a_restart() {
        let mut p = Place::new();
        for project in [p.a, p.b] {
            for n in 0..7 {
                p.make(project, &four_logins()[n % 4].id);
            }
        }
        let first = p.projects.sessions(p.a).unwrap().sessions[0].id;
        p.projects.set_lead(first + 3, true).unwrap();
        p.projects.close_session(first + 5).unwrap();
        p.projects.started(first + 1, Some(ID)).unwrap();
        p.projects.started(first + 2, None).unwrap();
        p.projects.choose_session(first + 1).unwrap();
        p.allow(p.b, "codex-work", &["codex-work"]).unwrap();
        let before = p.projects.arrangement().unwrap();

        let p = p.again();
        assert_eq!(p.projects.arrangement().unwrap(), before);
        assert_eq!(before.projects[0].sessions.chosen, Some(first + 1));
        assert_eq!(before.projects[1].allowed, ["codex-work"]);
        assert_eq!(before.projects[1].sessions.sessions.len(), 7);
    }

    #[test]
    fn the_sessions_of_a_removed_project_go_with_it() {
        let mut p = Place::new();
        let id = p.make(p.a, "codex-work");
        p.projects.set_lead(id, true).unwrap();
        let other = p.make(p.b, "codex-work");
        p.projects.remove(p.a).unwrap();
        assert_eq!(p.projects.to_start(id), Err(DeskError::UnknownSession));
        assert_eq!(p.projects.sessions(p.a), Err(DeskError::UnknownProject));
        assert_eq!(p.projects.sessions(p.b).unwrap().chosen, Some(other));
    }

    #[test]
    fn a_later_start_returns_to_the_conversation_or_to_the_list_of_the_program() {
        let mut p = Place::new();
        let id = p.make(p.a, "codex-work");
        let state = |p: &Place| {
            let s = p.projects.sessions(p.a).unwrap().sessions.remove(0);
            s.conversation
        };
        p.projects.started(id, None).unwrap();
        assert_eq!(state(&p), Kept::InTheProgram);
        let what = p.projects.to_start(id).unwrap().conversation;
        assert_eq!(what, Conversation::Choose);

        p.projects.started(id, Some(ID)).unwrap();
        // A later start that does not know the number does not lose it.
        p.projects.started(id, None).unwrap();
        assert_eq!(state(&p), Kept::Known);
        let what = p.projects.to_start(id).unwrap().conversation;
        assert_eq!(what, Conversation::Return(ID.into()));
        assert_eq!(
            p.projects.started(id, Some("--last")),
            Err(DeskError::BadConversation)
        );
        assert_eq!(what, p.projects.to_start(id).unwrap().conversation);

        p.projects.forget_conversation(id).unwrap();
        assert_eq!(state(&p), Kept::None);
        let what = p.projects.to_start(id).unwrap().conversation;
        assert_eq!(what, Conversation::New);
    }

    #[test]
    fn the_last_number_that_claude_code_says_is_the_one_to_return_to() {
        const OTHER: &str = "0199f3a2-7c11-7d02-9b1e-5a3c2f7e8d11";
        let mut p = Place::new();
        let id = p.make(p.a, "claude-work");
        p.projects.started(id, Some(ID)).unwrap();
        assert_eq!(p.projects.conversation_is(id, ID), Ok(None), "no news");
        assert_eq!(p.projects.conversation_is(id, OTHER), Ok(Some(p.a)));
        let what = p.projects.to_start(id).unwrap().conversation;
        assert_eq!(what, Conversation::Return(OTHER.into()));
        assert_eq!(
            p.projects.conversation_is(id, "--last"),
            Err(DeskError::BadConversation)
        );
        assert_eq!(p.projects.conversation_is(99, ID), Ok(None));
        // What Codex says outside a terminal goes another way.
        let talk = p.make_as(p.a, "codex-work", Way::Conversation).unwrap();
        assert_eq!(p.projects.conversation_is(talk, ID), Ok(None));
    }

    #[test]
    fn a_conversation_is_returned_to_by_its_number_also_after_a_restart() {
        let mut p = Place::new();
        let id = p.make_as(p.a, "codex-work", Way::Conversation).unwrap();
        let s = |p: &Place| p.projects.sessions(p.a).unwrap().sessions.remove(0);
        assert_eq!(
            (s(&p).way, s(&p).conversation),
            (Way::Conversation, Kept::None)
        );
        assert_eq!(
            p.projects.to_start(id).unwrap().conversation,
            Conversation::New
        );
        assert!(p.projects.started_accounts().unwrap().is_empty());

        let all = p.projects.keep_conversation(id, ID).unwrap();
        assert_eq!(all.sessions[0].conversation, Kept::Known);
        assert_eq!(p.projects.started_accounts().unwrap(), ["codex-work"]);
        for bad in ["conversation-1", "--last", ""] {
            let answer = p.projects.keep_conversation(id, bad);
            assert_eq!(answer, Err(DeskError::BadConversation));
        }
        let p = p.again();
        let what = p.projects.to_start(id).unwrap();
        assert_eq!(what.way, Way::Conversation);
        assert_eq!(what.conversation, Conversation::Return(ID.into()));
        let plan = p.plan(id).unwrap();
        assert!(plan.program.ends_with(r"програми\codex.exe"));
        assert_eq!(plan.arguments, ["app-server"]);
        assert_eq!(plan.own_variables, ["CODEX_HOME"]);
    }

    #[test]
    fn the_number_of_a_session_in_a_terminal_is_not_taken_from_the_page() {
        let mut p = Place::new();
        for account in ["codex-work", "claude-work"] {
            let id = p.make(p.a, account);
            let before = p.projects.sessions(p.a).unwrap();
            let answer = p.projects.keep_conversation(id, ID);
            assert_eq!(answer, Err(DeskError::BadConversation));
            assert_eq!(p.projects.sessions(p.a).unwrap(), before);
        }
    }

    #[test]
    fn a_session_of_codex_changes_its_way_and_keeps_its_conversation() {
        let mut p = Place::new();
        let id = p.make(p.a, "codex-work");
        let what = |p: &Place| p.projects.to_start(id).unwrap().conversation;
        // Started in a terminal: only Codex knows the number, so outside it begins anew.
        p.projects.started(id, None).unwrap();
        let all = p.projects.set_way(id, Way::Conversation).unwrap();
        assert_eq!(all.sessions[0].conversation, Kept::None);
        assert_eq!(what(&p), Conversation::New);
        let all = p.projects.set_way(id, Way::Terminal).unwrap();
        assert_eq!(all.sessions[0].conversation, Kept::InTheProgram);
        assert_eq!(what(&p), Conversation::Choose);

        p.projects.set_way(id, Way::Conversation).unwrap();
        p.projects.keep_conversation(id, ID).unwrap();
        p.projects.set_way(id, Way::Terminal).unwrap();
        assert_eq!(what(&p), Conversation::Return(ID.into()));
        assert!(p.plan(id).unwrap().arguments.contains(&"resume".to_owned()));
    }

    #[test]
    fn claude_goes_from_a_terminal_to_a_conversation_and_back_with_one_number() {
        let mut p = Place::new();
        let id = p.make(p.a, "claude-work");
        assert_eq!(p.projects.to_start(id).unwrap().way, Way::Terminal);
        p.projects.started(id, Some(ID)).unwrap();
        p.projects.set_way(id, Way::Conversation).unwrap();
        let what = p.projects.to_start(id).unwrap();
        let back = Conversation::Return(ID.into());
        assert_eq!((what.way, &what.conversation), (Way::Conversation, &back));
        assert!(
            p.plan(id)
                .unwrap()
                .arguments
                .ends_with(&["--resume".into(), ID.into()])
        );
        // Another one began in the conversation.
        const NEXT: &str = "0199f3a2-7c11-7d02-9b1e-5a3c2f7e8d11";
        p.projects.keep_conversation(id, NEXT).unwrap();
        p.projects.set_way(id, Way::Terminal).unwrap();
        assert_eq!(p.plan(id).unwrap().arguments, ["--resume", NEXT]);
        // And one that is made as a conversation has no number until something is said in it.
        let new = p.make_as(p.a, "claude-work", Way::Conversation).unwrap();
        assert_eq!(
            p.projects.to_start(new).unwrap().conversation,
            Conversation::New
        );
    }

    #[test]
    fn an_account_counts_as_started_when_a_conversation_was_opened_without_a_message() {
        let mut p = Place::new();
        let id = p.make_as(p.a, "codex-work", Way::Conversation).unwrap();
        p.projects.opened(id).unwrap();
        let p = p.again();
        assert_eq!(p.projects.started_accounts().unwrap(), ["codex-work"]);
        // It has no conversation to go back to.
        assert_eq!(
            p.projects.to_start(id).unwrap().conversation,
            Conversation::New
        );
    }

    #[test]
    fn an_account_counts_as_started_from_its_first_start_on() {
        let mut p = Place::new();
        let [one, two] = ["codex-work", "codex-personal"].map(|a| p.make(p.a, a));
        assert!(p.projects.started_accounts().unwrap().is_empty());
        p.projects.started(one, None).unwrap();
        p.projects.started(one, None).unwrap();
        assert_eq!(p.projects.started_accounts().unwrap(), ["codex-work"]);
        // Also without its session.
        p.projects.remove_session(one).unwrap();
        let mut p = p.again();
        p.projects.started(two, None).unwrap();
        let both = ["codex-personal", "codex-work"];
        assert_eq!(p.projects.started_accounts().unwrap(), both);
        assert_eq!(p.projects.arrangement().unwrap().started_accounts, both);
    }

    #[test]
    fn the_plan_says_what_would_be_started_and_no_value_of_a_variable() {
        let mut p = Place::new();
        let id = p.make(p.a, "claude-work");
        let new = p.plan(id).unwrap();
        assert!(new.program.ends_with(r"програми\claude.exe"));
        assert_eq!(new.arguments, ["--session-id", new_number()]);
        assert!(new.folder.ends_with("Проект А"));
        assert_eq!(new.account, "Claude · Служебен");
        assert_eq!(
            new.own_variables,
            [
                "CLAUDE_CONFIG_DIR",
                "ANTHROPIC_CONFIG_DIR",
                "DISABLE_UPDATES",
                "DISABLE_AUTOUPDATER"
            ]
        );
        assert_eq!(new.other_variables, ["Path"]);
        assert!(!format!("{new:?}").contains("made-up"));

        p.projects.started(id, Some(ID)).unwrap();
        assert_eq!(p.plan(id).unwrap().arguments, ["--resume", ID]);

        let codex = p.make(p.a, "codex-personal");
        assert_eq!(p.plan(codex).unwrap().arguments[0], "--no-daemon");
    }

    #[test]
    fn the_plan_of_a_program_or_a_folder_that_is_gone_says_so() {
        let mut p = Place::new();
        let id = p.make(p.a, "claude-work");
        let program = p.all.path().join(r"програми\claude.exe");
        fs::rename(&program, program.with_extension("old")).unwrap();
        assert_eq!(p.plan(id), Err(DeskError::NotInstalled("Claude Code")));
        fs::rename(program.with_extension("old"), &program).unwrap();
        fs::remove_dir(p.all.path().join("Проект А")).unwrap();
        assert_eq!(p.plan(id), Err(DeskError::FolderMissing));
    }
}
