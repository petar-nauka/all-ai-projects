//! A project for its one file, and one that comes from such a file. The file is the work of the
//! library `desk-parcel`; here are only the rows of the database. What stands in a file comes from
//! outside: it passes the same checks as what the user types.

use crate::account_list::write_other;
use crate::error::DeskError;
use crate::other_model::{NO_KEY, OtherModel, name_alone, of_a_file, without_address};
use crate::paths;
use crate::profile::{Client, Profile};
use crate::programs::now_ms;
use crate::projects::{
    Halves, Left, OpenFiles, Panels, PlainTab, Projects, Tab, first_login, is_a_name, read_allowed,
};
use crate::start::{Way, number};
use crate::store::Store;
use desk_parcel::form::{self, Account, Known};
use desk_parcel::{Change, Write};
use rusqlite::{OptionalExtension, Row, Transaction, params};
use serde::de::DeserializeOwned;
use std::path::Path;

/// In bytes, as the panel of Claude Code has it.
const LONGEST_MODEL: usize = 200;

impl Projects {
    /// All accounts, also those off the list, as the file calls them.
    pub fn parcel_accounts(&self) -> Result<Vec<Known>, DeskError> {
        let known = |p: Profile| Known {
            account: Account {
                program: p.client.facts().name.into(),
                name: p.name,
                other: p.other.map(|other| form::Other {
                    service: without_address(&other.service).into(),
                    model: name_alone(&other.model).into(),
                }),
            },
            id: p.id,
        };
        Ok(self.profiles()?.into_iter().map(known).collect())
    }

    /// What the file gets from the database. Never who is confirmed, and of the folder only its
    /// name.
    pub fn parcel_rows(&self, project: i64) -> Result<form::Project<i64>, DeskError> {
        let known = self.parcel_accounts()?;
        let account = |id: &str| {
            let one = known.iter().find(|k| k.id == id);
            one.map(|k| k.account.clone())
        };
        type Own = (String, String, String, String, String);
        let ((name, group, folder, profile, allowed), lead, chosen): (Own, _, _) = self
            .db
            .query_row(
                "SELECT name, group_name, folder, profile, allowed, lead, chosen
                 FROM projects WHERE id = ?1",
                [project],
                |r| {
                    let own = (r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?);
                    Ok((own, r.get(5)?, r.get(6)?))
                },
            )
            .optional()?
            .ok_or(DeskError::UnknownProject)?;
        // A session in a separate copy does not travel: its folder is on this computer alone.
        let (lead, chosen): (Option<i64>, Option<i64>) = (lead, chosen);
        let read = |r: &Row<'_>| {
            let id = r.get(0)?;
            let Some(account) = account(&r.get::<_, String>(2)?) else {
                return Ok(None);
            };
            Ok(Some(form::Session {
                id,
                name: r.get(1)?,
                account,
                way: r.get(3)?,
                closed: r.get(4)?,
                lead: lead == Some(id),
                chosen: chosen == Some(id),
                model: r.get(5)?,
                effort: r.get(6)?,
                used: r.get(7)?,
                started: r.get(8)?,
                conversation: r.get(9)?,
            }))
        };
        let mut sessions: Option<Vec<_>> = self
            .db
            .prepare(
                "SELECT id, name, profile, way, closed, model, effort, used_at, started_at,
                        conversation
                 FROM sessions WHERE project_id = ?1 AND copy IS NULL ORDER BY id",
            )?
            .query_map([project], read)?
            .collect::<Result<_, _>>()?;
        for session in sessions.iter_mut().flatten() {
            let paid = session.account.other.is_some();
            if let Some(model) = session.model.as_mut().filter(|_| paid) {
                *model = name_alone(model).into();
            }
            session.model = session.model.take().filter(|m| !m.is_empty());
        }
        let panels = self.state("SELECT sizes FROM panels WHERE project_id = ?1", project)?;
        let left = self.state("SELECT state FROM left_as WHERE project_id = ?1", project)?;
        let open = self.state(
            "SELECT state FROM open_files WHERE project_id = ?1",
            project,
        )?;
        // A whole drive has no name of its own.
        let own_name = Path::new(&folder).file_name().and_then(|n| n.to_str());
        Ok(form::Project {
            folder: own_name.unwrap_or(&name).into(),
            name,
            group,
            account: account(&profile).ok_or(DeskError::UnknownProfile)?,
            allowed: read_allowed(&allowed)
                .iter()
                .filter_map(|id| account(id))
                .collect(),
            panels: panels
                .filter(|p: &Panels| p.check().is_ok())
                .map(|p| form::Panels {
                    widths: p.widths,
                    folded: p.folded,
                }),
            left: left.filter(|l: &Left| l.check().is_ok()).map(for_the_file),
            open: open
                .filter(|o: &OpenFiles| o.written().is_ok())
                .map(|o| form::OpenFiles {
                    folders: o.folders,
                    files: o.files,
                    front: o.front,
                }),
            sessions: sessions.ok_or(DeskError::UnknownProfile)?,
        })
    }

    /// Nothing when there is no row, and when what stands in it cannot be read.
    fn state<T: DeserializeOwned>(&self, ask: &str, id: i64) -> Result<Option<T>, DeskError> {
        let text: Option<String> = self.db.query_row(ask, [id], |r| r.get(0)).optional()?;
        Ok(text.and_then(|text| serde_json::from_str(&text).ok()))
    }

    /// The project with this folder, and the numbers of its sessions.
    pub fn parcel_find(&self, folder: &Path) -> Result<Option<(i64, Vec<i64>)>, DeskError> {
        // The disk can be away: then as it is written.
        let folder = paths::real(folder).unwrap_or_else(|_| folder.into());
        let wanted = folder.to_string_lossy().to_lowercase();
        let same = |own: &Path| own.to_string_lossy().to_lowercase() == wanted;
        let Some((project, _)) = self.folders()?.into_iter().find(|(_, own)| same(own)) else {
            return Ok(None);
        };
        let sessions = self
            .db
            .prepare("SELECT id FROM sessions WHERE project_id = ?1 AND copy IS NULL ORDER BY id")?
            .query_map([project], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(Some((project, sessions)))
    }

    /// Writes all of it, or nothing. Gives the number of the project, and those of the added
    /// sessions in their order. An account that is not here and for which the user chose no other
    /// is made, off the list: its sessions wait until he puts it back and logs in.
    pub fn parcel_write(
        &mut self,
        store: &Store,
        what: &Write,
    ) -> Result<(i64, Vec<i64>), DeskError> {
        // Whatever can be refused comes before the first thing that is made.
        let folder = paths::project_folder(&what.folder, &self.data_folder)?;
        let folder = folder.to_str().ok_or(DeskError::UnreadableFolderName)?;
        let here = self.parcel_find(folder.as_ref())?.map(|(id, _)| id);
        let (new, changed, added): (_, &[_], _) = match &what.project {
            Change::New(project) => {
                if let Some(id) = here {
                    let ask = "SELECT name FROM projects WHERE id = ?1";
                    let name = self.db.query_row(ask, [id], |r| r.get(0))?;
                    return Err(DeskError::AlreadyAProject(name));
                }
                (Some(checked(project)?), &[], &project.sessions)
            }
            Change::Old {
                project,
                changed,
                added,
            } => {
                if here != Some(*project) {
                    return Err(DeskError::UnknownProject);
                }
                (None, changed, added)
            }
        };
        changed.iter().try_for_each(good)?;
        added.iter().try_for_each(good)?;
        let known = self.profiles()?;
        let everywhere = self.everywhere()?;
        let own = new.map(|p| &p.account);
        // A file never makes a model that is paid with a key the one that a project begins with.
        let own = own.filter(|own| !is_paid(&known, what, own));
        let accounts = Accounts::of(self, what, own, added)?;
        let made = accounts.make(self, store)?;

        let all = self.db.transaction()?;
        for one in &made {
            all.execute(
                "INSERT INTO profiles (id, client, name, everywhere, made_at, off_since)
                 VALUES (?1, ?2, ?3, 0, ?4, ?4)",
                params![one.id, one.client.key(), one.name, now_ms() as i64],
            )?;
            if let Some(other) = &one.other {
                write_other(&all, &one.id, other)?;
            }
        }
        let id = |account: &Account| accounts.id(account, &made);
        let paid = |id: &str| {
            known.iter().any(|p| p.id == id && p.other.is_some())
                || made.iter().any(|m| m.id == id && m.other.is_some())
        };
        let project = match &what.project {
            Change::New(project) => {
                let allowed = project.allowed.iter().chain(own);
                let mut allowed: Vec<String> = allowed
                    .filter_map(|a| id(a).ok().map(String::from))
                    .collect();
                let begins = match own {
                    Some(own) => id(own)?.to_string(),
                    None => {
                        let of = [&*allowed, &*everywhere].concat();
                        let login = first_login(&known, &of).ok_or(DeskError::UnknownProfile)?;
                        login.id.clone()
                    }
                };
                allowed.push(begins.clone());
                // What has a key of here is on in every project, and so in this one.
                let is_on = |id: &str| everywhere.iter().any(|e| e == id) && paid(id);
                let list = accounts.in_order(&made, |id| {
                    is_on(id) || (allowed.iter().any(|a| a == id) && !paid(id))
                });
                all.execute(
                    "INSERT INTO projects (name, group_name, folder, profile, allowed)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![
                        project.name.trim(),
                        project.group.trim(),
                        folder,
                        begins,
                        list
                    ],
                )?;
                all.last_insert_rowid()
            }
            Change::Old { project, .. } => {
                let ask = "SELECT allowed FROM projects WHERE id = ?1";
                let had = read_allowed(&all.query_row(ask, [project], |r| r.get::<_, String>(0))?);
                let is_allowed = |id: &str| {
                    had.iter().any(|h| h == id)
                        || made.iter().any(|m| m.id == id && m.other.is_none())
                };
                if !made.is_empty() {
                    all.execute(
                        "UPDATE projects SET allowed = ?2 WHERE id = ?1",
                        params![project, accounts.in_order(&made, is_allowed)],
                    )?;
                }
                *project
            }
        };
        for session in changed {
            change(&all, project, session)?;
        }
        let mut numbers = vec![];
        for session in added {
            let account = id(&session.account)?;
            let mut session = session.clone();
            if paid(account) {
                session.model = Some(of_a_file(session.model.as_deref()));
            } else if session.account.other.is_some() {
                // He goes on with a login of his: it does not know that model.
                (session.model, session.effort) = (None, None);
            }
            numbers.push(add(&all, project, folder, account, &session)?);
        }
        if let Change::New(new) = &what.project {
            let number = |place: &usize| numbers.get(*place).copied();
            let new = new.renamed(number).ok_or(DeskError::UnknownSession)?;
            fill(&all, project, new)?;
        }
        all.execute(
            "UPDATE projects SET chosen = NULL
             WHERE id = ?1 AND chosen IN (SELECT id FROM sessions WHERE closed)",
            [project],
        )?;
        all.commit()?;
        Ok((project, numbers))
    }
}

fn for_the_file(left: Left) -> form::Left<i64> {
    let tab = |tab| match tab {
        Tab::Session(id) => form::Tab::Session(id),
        Tab::Terminal(number) => form::Tab::Terminal(number),
    };
    let plain = left.plain.into_iter().map(|t| form::PlainTab {
        number: t.number,
        name: t.name,
    });
    form::Left {
        plain: plain.collect(),
        shown: left.shown,
        tasks: left.tasks,
        changes: left.changes,
        table: left.table,
        halves: left.halves.map(|h| (tab(h.left), tab(h.right))),
        part: left.part,
    }
}

fn from_the_file(left: form::Left<i64>) -> Left {
    let tab = |tab| match tab {
        form::Tab::Session(id) => Tab::Session(id),
        form::Tab::Terminal(number) => Tab::Terminal(number),
    };
    let plain = left.plain.into_iter().map(|t| PlainTab {
        number: t.number,
        name: t.name,
    });
    Left {
        plain: plain.collect(),
        shown: left.shown,
        tasks: left.tasks,
        changes: left.changes,
        table: left.table,
        // Whether the board is on is said on each computer anew, so it does not stand there.
        board: false,
        halves: left.halves.map(|(left, right)| Halves {
            left: tab(left),
            right: tab(right),
        }),
        part: left.part,
    }
}

/// Whether an account of a file is a model of another maker, by what the file says or by the account
/// that has its name here.
fn is_paid(known: &[Profile], what: &Write, account: &Account) -> bool {
    let with_key = |id: &str| known.iter().any(|p| p.id == id && p.other.is_some());
    let chosen = what.accounts.iter().filter(|(a, _)| a == account);
    let mut chosen = chosen.filter_map(|(_, id)| id.as_deref());
    let same_name = |p: &Profile| {
        p.other.is_some()
            && p.client.facts().name == account.program
            && p.name.to_lowercase() == account.name.trim().to_lowercase()
    };
    account.other.is_some() || chosen.any(with_key) || known.iter().any(same_name)
}

/// How the project stood, as the database keeps it. Each is checked as when the page gives it.
struct Stood {
    panels: Option<String>,
    left: Option<String>,
    open: Option<String>,
}

impl Stood {
    fn of(project: form::Project<i64>) -> Result<Self, DeskError> {
        let panels = project.panels.map(|p| {
            let panels = Panels {
                widths: p.widths,
                folded: p.folded,
            };
            panels.check()?;
            serde_json::to_string(&panels).map_err(|_| DeskError::BadPanels)
        });
        let left = project.left.map(|left| {
            let left = from_the_file(left);
            left.check()?;
            serde_json::to_string(&left).map_err(|_| DeskError::BadTabs)
        });
        let open = project.open.map(|o| {
            let open = OpenFiles {
                folders: o.folders,
                files: o.files,
                front: o.front,
            };
            open.written()
        });
        Ok(Self {
            panels: panels.transpose()?,
            left: left.transpose()?,
            open: open.transpose()?,
        })
    }
}

fn checked(project: &form::Project<usize>) -> Result<&form::Project<usize>, DeskError> {
    let (name, group) = (project.name.trim(), project.group.trim());
    if !is_a_name(name) || !(group.is_empty() || is_a_name(group)) {
        return Err(DeskError::BadProjectName);
    }
    // They have no numbers yet: their places hold as well here.
    let place = |place: &usize| {
        let place = Some(*place).filter(|p| *p < project.sessions.len());
        place.and_then(|p| i64::try_from(p).ok())
    };
    Stood::of(project.renamed(place).ok_or(DeskError::UnknownSession)?)?;
    Ok(project)
}

fn good<K>(session: &form::Session<K>) -> Result<(), DeskError> {
    if !is_a_name(session.name.trim()) {
        return Err(DeskError::BadSessionName);
    }
    session.conversation.as_deref().map(number).transpose()?;
    // They become arguments of a program.
    let odd = |c: char| c.is_whitespace() || c.is_control();
    let is_bad = |name: &String| {
        name.is_empty() || name.len() > LONGEST_MODEL || name.starts_with('-') || name.contains(odd)
    };
    if session.model.iter().chain(&session.effort).any(is_bad) {
        return Err(DeskError::BadParcel(desk_words::text("модел", "model")));
    }
    Ok(())
}

/// Each account that is named, and its number here.
struct Accounts {
    known: Vec<Known>,
    chosen: Vec<(Account, String)>,
    /// Not here, and something waits for it.
    wait: Vec<(Client, String, Account, Option<OtherModel>)>,
}

/// An account that was made for what waits.
struct Made {
    id: String,
    client: Client,
    name: String,
    other: Option<OtherModel>,
}

impl Accounts {
    fn of(
        projects: &Projects,
        what: &Write,
        own: Option<&Account>,
        added: &[form::Session<usize>],
    ) -> Result<Self, DeskError> {
        let mut all = Self {
            known: projects.parcel_accounts()?,
            chosen: vec![],
            wait: vec![],
        };
        for (account, id) in &what.accounts {
            if let Some(id) = id {
                if projects.profile(id)?.client != client(account)? {
                    return Err(DeskError::ProgramOfAnotherProfile);
                }
                all.chosen.push((account.clone(), id.clone()));
            }
        }
        for account in own.into_iter().chain(added.iter().map(|s| &s.account)) {
            if !what.accounts.iter().any(|(named, _)| named == account) {
                return Err(DeskError::UnknownProfile);
            }
            if all.id(account, &[]).is_ok() || all.waits(account).is_some() {
                continue;
            }
            let client = client(account)?;
            let name = projects.free_name(client, &account.name, None)?;
            let other = account
                .other
                .as_ref()
                .map(|other| without_key(client, other));
            all.wait
                .push((client, name, account.clone(), other.transpose()?));
        }
        Ok(all)
    }

    fn waits(&self, account: &Account) -> Option<usize> {
        let same = |(client, name, ..): &(Client, String, Account, Option<OtherModel>)| {
            client.facts().name == account.program
                && name.to_lowercase() == account.name.trim().to_lowercase()
        };
        self.wait.iter().position(same)
    }

    /// Their folders. The rows come with the others.
    fn make(&self, projects: &Projects, store: &Store) -> Result<Vec<Made>, DeskError> {
        // What was made a moment ago has its folder, and so its number is not given again.
        let taken = projects.account_ids()?;
        let make = |(client, name, _, other): &(Client, String, Account, Option<OtherModel>)| {
            let id = store.make_account(*client, &taken)?;
            Ok(Made {
                id,
                client: *client,
                name: name.clone(),
                other: other.clone(),
            })
        };
        self.wait.iter().map(make).collect()
    }

    fn id<'a>(&'a self, account: &Account, made: &'a [Made]) -> Result<&'a str, DeskError> {
        let chosen = self.chosen.iter().find(|(a, _)| a == account);
        let known = || self.known.iter().find(|k| k.is(account)).map(|k| &k.id);
        let made = || Some(&made.get(self.waits(account)?)?.id);
        let id = chosen.map(|(_, id)| id).or_else(known).or_else(made);
        id.map(String::as_str).ok_or(DeskError::UnknownProfile)
    }

    /// A list of ids as the database keeps it: in the order of the accounts.
    fn in_order(&self, made: &[Made], is_in: impl Fn(&str) -> bool) -> String {
        let all = self.known.iter().map(|k| &k.id);
        let all = all.chain(made.iter().map(|m| &m.id));
        serde_json::json!(all.filter(|id| is_in(id)).collect::<Vec<_>>()).to_string()
    }
}

/// It is the same service and the same model here, and waits for a key of this computer: so nobody
/// is asked to log in where nobody was logged in.
fn without_key(client: Client, other: &form::Other) -> Result<OtherModel, DeskError> {
    let mut other = OtherModel {
        // A file cannot say where the key that he gives later goes.
        service: without_address(&other.service).into(),
        model: other.model.clone(),
        key: NO_KEY,
        key_since: 0,
        worked_with: None,
    };
    let of = other.check()?.client;
    other.model = of_a_file(Some(&other.model));
    (of == client)
        .then_some(other)
        .ok_or(DeskError::BadParcel(desk_words::text("услуга", "service")))
}

fn client(account: &Account) -> Result<Client, DeskError> {
    Client::ALL
        .into_iter()
        .find(|client| client.facts().name == account.program)
        .ok_or(DeskError::BadParcel(desk_words::text(
            "програма",
            "program",
        )))
}

fn add(
    all: &Transaction<'_>,
    project: i64,
    folder: &str,
    account: &str,
    session: &form::Session<usize>,
) -> Result<i64, DeskError> {
    all.execute(
        "INSERT INTO sessions (project_id, program, profile, folder, name, way, closed, model,
                               effort, used_at, started_at, conversation)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            project,
            session.account.program,
            account,
            folder,
            session.name.trim(),
            Way::read(&session.way).name(),
            session.closed,
            session.model,
            session.effort,
            session.used,
            session.started,
            session.conversation,
        ],
    )?;
    Ok(all.last_insert_rowid())
}

/// Its account, its way, its place among the others and whether it leads stay as they are here. So does
/// the model of one that is paid with a key: what it costs is not for a file to say.
fn change(
    all: &Transaction<'_>,
    project: i64,
    session: &form::Session<i64>,
) -> Result<(), DeskError> {
    let rows = all.execute(
        // Who was logged in at the beginning is known of the conversation of before.
        "UPDATE sessions SET name = ?3, closed = ?4, used_at = ?7,
                model = CASE WHEN profile IN (SELECT profile FROM other_models)
                        THEN model ELSE ?5 END,
                effort = CASE WHEN profile IN (SELECT profile FROM other_models)
                        THEN effort ELSE ?6 END,
                started_at = ?8, conversation = ?9, way = ?10,
                first_account = CASE WHEN conversation IS ?9 THEN first_account END
         WHERE id = ?1 AND project_id = ?2",
        params![
            session.id,
            project,
            session.name.trim(),
            session.closed,
            session.model,
            session.effort,
            session.used,
            session.started,
            session.conversation,
            session.way,
        ],
    )?;
    (rows == 1).then_some(()).ok_or(DeskError::UnknownSession)
}

/// What a new project has besides its sessions, when they have their numbers.
fn fill(all: &Transaction<'_>, id: i64, project: form::Project<i64>) -> Result<(), DeskError> {
    let number = |s: Option<&form::Session<i64>>| s.map(|s| s.id);
    let lead = number(project.sessions.iter().find(|s| s.lead));
    let chosen = number(project.sessions.iter().find(|s| s.chosen));
    all.execute(
        "UPDATE projects SET lead = ?2, chosen = ?3 WHERE id = ?1",
        params![id, lead, chosen],
    )?;
    let stood = Stood::of(project)?;
    for (into, state) in [
        (
            "INSERT INTO panels (project_id, sizes) VALUES (?1, ?2)",
            stood.panels,
        ),
        (
            "INSERT INTO left_as (project_id, state) VALUES (?1, ?2)",
            stood.left,
        ),
        (
            "INSERT INTO open_files (project_id, state) VALUES (?1, ?2)",
            stood.open,
        ),
    ] {
        if let Some(state) = state {
            all.execute(into, params![id, state])?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::DeskError::*;
    use crate::profile::four_logins;
    use crate::programs::Installed;
    use crate::sessions::ChosenModel;
    use desk_parcel::{Choice, Here, Parcels, Rows, Save, Step};
    use std::fs;
    use std::path::PathBuf;

    const NUMBER: &str = "0199f3a2-7c11-7d02-9b1e-5a3c2f7e8d10";
    const EMAIL: &str = "maria.izmislen@example.invalid";

    /// One computer: its data folder, its database and a place for projects.
    struct One {
        all: tempfile::TempDir,
        store: Store,
        p: Projects,
    }

    impl One {
        fn new() -> Self {
            let all = tempfile::tempdir().unwrap();
            let store = Store {
                root: all.path().join("данни"),
            };
            fs::create_dir_all(&store.root).unwrap();
            store.prepare(&four_logins()).unwrap();
            let p = Projects::open(&store.root).unwrap();
            Self { all, store, p }
        }

        /// The one that has a project with something in every field that goes into the file.
        fn full() -> (Self, i64) {
            let mut one = Self::new();
            let id = one.p.add(&one.folder("магазин")).unwrap();
            let more = one
                .p
                .add_profile(&one.store, Client::Codex, "Преводи", false);
            let more = more.unwrap();
            let allowed = ["claude-work", "codex-work", &more].map(String::from);
            one.p
                .change(id, "Магазин за части", "Проби", "claude-work", &allowed)
                .unwrap();
            let first = one.session(id, "claude-work", "Преглед", Way::Terminal);
            let second = one.session(id, &more, "Превод", Way::Conversation);
            let third = one.session(id, "codex-work", "Стара", Way::Terminal);
            one.p.started(first, Some(NUMBER)).unwrap();
            one.p.set_lead(first, true).unwrap();
            let model = ChosenModel {
                model: Some("stand-in-1".into()),
                effort: Some("high".into()),
            };
            one.p.keep_model(second, &model).unwrap();
            one.p.close_session(third).unwrap();
            one.p.choose_session(second).unwrap();
            let panels = Panels {
                widths: [0.2, 0.5, 0.3],
                folded: [false, false, true],
            };
            one.p.set_panels(id, &panels).unwrap();
            let left = Left {
                plain: vec![PlainTab {
                    number: 2,
                    name: "сървър".into(),
                }],
                shown: Some(2),
                table: true,
                halves: Some(Halves {
                    left: Tab::Session(second),
                    right: Tab::Terminal(2),
                }),
                part: 640,
                ..Left::default()
            };
            one.p.set_left(id, &left).unwrap();
            let open = OpenFiles {
                folders: vec!["бележки".into()],
                files: vec!["бележки/план.md".into()],
                front: Some("бележки/план.md".into()),
            };
            one.p.set_open_files(id, &open).unwrap();
            let who = format!("{{\"email\":\"{EMAIL}\"}}");
            one.p
                .db
                .execute(
                    "INSERT INTO accounts (profile, confirmed) VALUES ('claude-work', ?1)",
                    [&who],
                )
                .unwrap();
            one.p
                .db
                .execute("UPDATE sessions SET first_account = ?1", [&who])
                .unwrap();
            (one, id)
        }

        fn folder(&self, name: &str) -> PathBuf {
            let folder = self.all.path().join("Проекти").join(name);
            fs::create_dir_all(&folder).unwrap();
            folder
        }

        fn session(&mut self, project: i64, profile: &str, name: &str, way: Way) -> i64 {
            let installed = Installed {
                client: self.p.profile(profile).unwrap().client,
                program: "never-run.exe".into(),
                first_arguments: vec![],
            };
            let made = self.p.add_session(project, profile, way, &installed);
            let id = made.unwrap().chosen.unwrap();
            self.p.rename_session(id, name).unwrap();
            id
        }

        /// As the library gives them to a computer where this project is new: each account that
        /// is here by its name, and the others with nothing.
        fn new_one(&self, folder: PathBuf, rows: &form::Project<i64>) -> Write {
            let place = |id: &i64| rows.sessions.iter().position(|s| s.id == *id);
            let mut project = rows.renamed(place).unwrap();
            for session in &mut project.sessions {
                (session.conversation, session.started) = (None, None);
            }
            let known = self.p.parcel_accounts().unwrap();
            let mut accounts: Vec<_> = rows.allowed.clone();
            accounts.extend(rows.sessions.iter().map(|s| s.account.clone()));
            accounts.push(rows.account.clone());
            accounts.sort();
            accounts.dedup();
            let here = |a: Account| {
                let id = known.iter().find(|k| k.is(&a)).map(|k| k.id.clone());
                (a, id)
            };
            Write {
                folder,
                accounts: accounts.into_iter().map(here).collect(),
                project: Change::New(project),
            }
        }

        fn write(&mut self, what: &Write) -> Result<(i64, Vec<i64>), DeskError> {
            self.p.parcel_write(&self.store, what)
        }

        /// Every row of every table, and the folders of the accounts.
        fn all(&self) -> Vec<String> {
            let names: Vec<String> = self
                .p
                .db
                .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
                .unwrap()
                .query_map([], |row| row.get(0))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            let mut all = vec![];
            for name in names {
                let mut rows = self.p.db.prepare(&format!("SELECT * FROM {name}")).unwrap();
                let many = rows.column_count();
                let text = |row: &rusqlite::Row<'_>| {
                    let cells = (0..many).map(|i| format!("{:?}", row.get_ref(i).unwrap()));
                    Ok(format!("{name}: {}", cells.collect::<Vec<_>>().join(" ")))
                };
                all.extend(rows.query_map([], text).unwrap().map(Result::unwrap));
            }
            let folders = fs::read_dir(self.store.profiles()).unwrap();
            let mut folders: Vec<_> = folders
                .map(|f| f.unwrap().file_name().into_string().unwrap())
                .collect();
            folders.sort();
            all.extend(folders);
            all
        }
    }

    fn account(program: &str, name: &str) -> Account {
        Account {
            program: program.into(),
            name: name.into(),
            other: None,
        }
    }

    fn sessions(what: &mut Write) -> &mut Vec<form::Session<usize>> {
        match &mut what.project {
            Change::New(project) => &mut project.sessions,
            Change::Old { added, .. } => added,
        }
    }

    fn project(what: &mut Write) -> &mut form::Project<usize> {
        let Change::New(project) = &mut what.project else {
            panic!("it is not a new one")
        };
        project
    }

    #[test]
    fn the_file_gets_these_rows_and_no_more() {
        let (one, id) = One::full();
        let rows = one.p.parcel_rows(id).unwrap();
        let (claude, codex) = (
            account("Claude Code", "Служебен"),
            account("Codex", "Служебен"),
        );
        let translations = account("Codex", "Преводи");
        assert_eq!(
            (&*rows.name, &*rows.group, &*rows.folder),
            ("Магазин за части", "Проби", "магазин")
        );
        assert_eq!(rows.account, claude);
        assert_eq!(
            rows.allowed,
            [claude.clone(), codex.clone(), translations.clone()]
        );
        assert_eq!(rows.panels.unwrap().widths, [0.2, 0.5, 0.3]);
        assert_eq!(rows.panels.unwrap().folded, [false, false, true]);
        let ids: Vec<_> = rows.sessions.iter().map(|s| s.id).collect();
        let left = rows.left.as_ref().unwrap();
        assert_eq!((left.plain[0].number, &*left.plain[0].name), (2, "сървър"));
        assert_eq!(
            (left.shown, left.tasks, left.changes, left.table, left.part),
            (Some(2), false, false, true, 640)
        );
        assert_eq!(
            left.halves,
            Some((form::Tab::Session(ids[1]), form::Tab::Terminal(2)))
        );
        let open = rows.open.as_ref().unwrap();
        assert_eq!(open.folders, ["бележки"]);
        assert_eq!(open.files, ["бележки/план.md"]);
        assert_eq!(open.front.as_deref(), Some("бележки/план.md"));

        let told: Vec<_> = rows
            .sessions
            .iter()
            .map(|s| (&*s.name, &s.account, &*s.way, s.closed, s.lead, s.chosen))
            .collect();
        assert_eq!(
            told,
            [
                ("Преглед", &claude, "terminal", false, true, false),
                ("Превод", &translations, "conversation", false, false, true),
                ("Стара", &codex, "terminal", true, false, false),
            ]
        );
        assert_eq!(rows.sessions[0].conversation.as_deref(), Some(NUMBER));
        assert!(rows.sessions[0].started.is_some() && rows.sessions[1].started.is_none());
        assert_eq!(rows.sessions[1].model.as_deref(), Some("stand-in-1"));
        assert_eq!(rows.sessions[1].effort.as_deref(), Some("high"));

        let text = format!("{rows:?}");
        let way = one.all.path().file_name().unwrap().to_str().unwrap();
        for private in [EMAIL, way, "claude-work", "codex-3"] {
            assert!(!text.contains(private), "{private} in {text}");
        }
        assert_eq!(one.p.parcel_rows(99), Err(UnknownProject));
    }

    #[test]
    fn a_session_of_a_separate_copy_does_not_travel() {
        let (mut one, id) = One::full();
        let before = one.p.parcel_rows(id).unwrap().sessions.len();
        let copied = one.session(id, "claude-work", "В копие", Way::Conversation);
        one.p.give_copy(copied, "abc-site").unwrap();
        let rows = one.p.parcel_rows(id).unwrap();
        assert_eq!(rows.sessions.len(), before);
        assert!(rows.sessions.iter().all(|s| s.id != copied));
        let folder = one.p.folder(id).unwrap();
        let found = one.p.parcel_find(&folder).unwrap().unwrap().1;
        assert!(!found.contains(&copied) && found.len() == before);
    }

    /// Such a project was never opened, or an older program wrote what cannot be read now.
    #[test]
    fn what_a_project_does_not_have_is_not_made_up() {
        let one = One::new();
        let id = one.p.add(&one.folder("празен")).unwrap();
        let rows = one.p.parcel_rows(id).unwrap();
        assert!(rows.panels.is_none() && rows.left.is_none() && rows.open.is_none());
        // The second of each can be read, and would be refused on the other computer.
        for (table, bad) in [
            (
                "panels",
                r#"{"widths":[9.0,9.0,9.0],"folded":[false,false,false]}"#,
            ),
            ("left_as", r#"{"plain":[],"shown":4,"tasks":false}"#),
            ("open_files", r#"{"folders":[],"files":[],"front":"а"}"#),
        ] {
            for state in ["x", bad] {
                let into = format!("INSERT OR REPLACE INTO {table} VALUES (?1, ?2)");
                one.p.db.execute(&into, params![id, state]).unwrap();
                assert_eq!(one.p.parcel_rows(id).unwrap(), rows, "{table}: {state}");
            }
        }
    }

    #[test]
    fn a_new_project_comes_whole_and_with_other_numbers() {
        let (first, id) = One::full();
        let there = first.p.parcel_rows(id).unwrap();
        let mut second = One::new();
        second.p.add(&second.folder("друг")).unwrap();
        second
            .p
            .add_profile(&second.store, Client::Codex, "Преводи", false)
            .unwrap();
        let what = second.new_one(second.folder("магазин"), &there);
        let (project, added) = second.write(&what).unwrap();
        assert_eq!((project, added.len()), (2, 3));

        let here = second.p.parcel_rows(project).unwrap();
        let ids: Vec<_> = here.sessions.iter().map(|s| s.id).collect();
        assert_eq!(ids, added);
        let number = |old: &i64| {
            let place = there.sessions.iter().position(|s| s.id == *old);
            place.map(|place| added[place])
        };
        let mut wanted = there.renamed(number).unwrap();
        for session in &mut wanted.sessions {
            (session.conversation, session.started) = (None, None);
        }
        assert_eq!(here, wanted);

        // The window can draw it, and a session begins a conversation in the folder of here.
        let shown = second.p.arrangement().unwrap().projects;
        assert_eq!(shown[1].profile, "claude-work");
        assert_eq!(shown[1].sessions.chosen, Some(added[1]));
        let start = second.p.to_start(added[0]).unwrap();
        assert!(start.folder.ends_with("магазин"));
        assert!(
            start
                .folder
                .starts_with(paths::real(second.all.path()).unwrap())
        );
        assert_eq!(start.conversation, crate::start::Conversation::New);
        assert_eq!(second.p.parcel_find(&what.folder), Ok(Some((2, added))));
    }

    #[test]
    fn a_session_whose_account_is_not_here_waits_for_it() {
        let (first, id) = One::full();
        let there = first.p.parcel_rows(id).unwrap();
        let mut second = One::new();
        let what = second.new_one(second.folder("магазин"), &there);
        let (project, added) = second.write(&what).unwrap();
        assert_eq!(
            second.p.parcel_rows(project).unwrap().allowed,
            there.allowed
        );
        let id = second.p.profile_of(added[1]).unwrap();
        let made = second.p.profile(&id).unwrap();
        assert_eq!((&*made.name, made.client), ("Преводи", Client::Codex));
        assert!(made.off_since.is_some());
        assert!(second.store.profiles().join(&id).is_dir());
        assert_eq!(
            second.p.to_start(added[1]),
            Err(AccountOffTheList("Codex · Преводи".into()))
        );
        second.p.put_back(&id).unwrap();
        assert!(second.p.to_start(added[1]).is_ok());
        // It is allowed in no other project.
        let other = second.p.add(&second.folder("друг")).unwrap();
        assert!(!second.p.allowed(other).unwrap().contains(&id));
    }

    fn ollama(model: &str) -> OtherModel {
        OtherModel {
            service: "ollama".into(),
            model: model.into(),
            key: 1,
            key_since: 1,
            worked_with: None,
        }
    }

    /// A computer with an account „Ollama“ that is on everywhere, and what comes to it: a project
    /// whose first session and whose default account have this name and the dearest model.
    fn with_his_ollama(name: &str, says_it_is_other: bool) -> (One, String, Write) {
        let (first, id) = One::full();
        let there = first.p.parcel_rows(id).unwrap();
        let second = One::new();
        let own = ollama("glm-5.3-flash");
        let paid = second.p.add_other(&second.store, "Ollama", &own).unwrap();
        let mut what = second.new_one(second.folder("магазин"), &there);
        let name = Account {
            other: says_it_is_other.then(|| form::Other {
                service: "ollama".into(),
                model: "glm-5.4".into(),
            }),
            ..account("Claude Code", name)
        };
        sessions(&mut what)[0].account = name.clone();
        sessions(&mut what)[0].model = Some("glm-5.4".into());
        project(&mut what).account = name.clone();
        project(&mut what).allowed.push(name.clone());
        let known = second.p.parcel_accounts().unwrap();
        let here = known.iter().find(|k| k.is(&name)).map(|k| k.id.clone());
        what.accounts.push((name, here));
        (second, paid, what)
    }

    /// Since a place with a key is on in every project, nothing else would stop it: a press on „Пусни“
    /// would send the conversation of the file to the model that the file names, and he would pay.
    #[test]
    fn a_session_from_a_file_has_no_model_until_he_chooses_one() {
        // All names are tried also when one fails: then it is seen for which the hole is open.
        let mut wrong = vec![];
        for (name, says) in [
            ("Ollama", true),
            ("Ollama", false),
            ("oLLAMA", true),
            (" ollama ", true),
            (" ollama ", false),
        ] {
            let (mut second, paid, what) = with_his_ollama(name, says);
            let (project, added) = second.write(&what).unwrap();
            let mut must = |is: bool, what: &str| {
                if !is {
                    wrong.push(format!("{name:?} {says}: {what}"));
                }
            };
            // It is on here as everywhere, so only the session itself can wait.
            let allowed = second.p.allowed(project).unwrap();
            must(allowed.contains(&paid), "the account is on");
            let start = second.p.to_start(added[0]);
            must(start == Err(OtherModelOfFile), "it does not start");
            must(second.p.to_show(added[0]).is_ok(), "it is shown");
            let rows = second.p.parcel_rows(project).unwrap();
            must(rows.account.other.is_none(), "the account has no model");
            let model = rows.sessions[0].model.as_deref();
            must(model == Some("glm-5.4"), "what the file said is kept");

            let chosen = second
                .p
                .choose_other(added[0], &paid, "glm-5.3-flash", Way::Terminal);
            must(chosen.is_ok(), "he can choose");
            let start = second.p.to_start(added[0]).ok();
            let model = start.and_then(|start| Some(start.profile.other?.model));
            must(
                model.as_deref() == Some("glm-5.3-flash"),
                "his choice starts",
            );
        }
        assert_eq!(wrong, Vec::<String>::new());
    }

    #[test]
    fn a_file_gives_no_model_to_a_project_that_is_here() {
        let (mut second, paid, what) = with_his_ollama("Ollama", true);
        let (id, added) = second.write(&what).unwrap();
        let own = added[0];
        second
            .p
            .choose_other(own, &paid, "glm-5.3-flash", Way::Terminal)
            .unwrap();
        let mut changed = second.p.parcel_rows(id).unwrap().sessions[0].clone();
        changed.model = Some("glm-5.4".into());
        let mut more = changed.renamed(0);
        more.name = "Още една".into();
        let what = Write {
            folder: second.folder("магазин"),
            accounts: vec![(changed.account.clone(), Some(paid.clone()))],
            project: Change::Old {
                project: id,
                changed: vec![changed],
                added: vec![more],
            },
        };
        let (_, added) = second.write(&what).unwrap();
        let start = second.p.to_start(own).unwrap();
        assert_eq!(start.profile.id, paid);
        assert_eq!(start.profile.other.unwrap().model, "glm-5.3-flash");
        assert_eq!(second.p.to_start(added[0]), Err(OtherModelOfFile));
    }

    /// What came by 0.6.1 was held only by the tick that the update sets.
    #[test]
    fn nor_does_one_that_came_before_the_update() {
        let (mut second, paid, what) = with_his_ollama("Ollama", true);
        let (project, added) = second.write(&what).unwrap();
        let db = &second.p.db;
        // One that has a model of its own in the file, and one that goes with its account.
        for model in [Some("glm-5.4"), None] {
            let ask = "UPDATE sessions SET model = ?2 WHERE id = ?1";
            db.execute(ask, params![added[0], model]).unwrap();
            db.execute("UPDATE profiles SET everywhere = 0 WHERE id = ?1", [&paid])
                .unwrap();
            db.execute("UPDATE projects SET allowed = '[]'", [])
                .unwrap();
            assert_eq!(second.p.to_start(added[0]), Err(AccountNotAllowed));
            assert_eq!(second.p.turn_on_everywhere().unwrap(), [&*paid]);
            assert!(second.p.allowed(project).unwrap().contains(&paid));
            assert_eq!(second.p.to_start(added[0]), Err(OtherModelOfFile));
        }
    }

    /// The mark goes away by the list alone.
    #[test]
    fn neither_a_panel_nor_another_account_chooses_the_model_for_him() {
        let (mut second, paid, mut what) = with_his_ollama("Ollama", false);
        sessions(&mut what)[0].model = None;
        let (_, added) = second.write(&what).unwrap();
        let own = added[0];
        for model in [None, Some("glm-5.3-flash".into())] {
            let chosen = ChosenModel {
                model,
                effort: None,
            };
            assert_eq!(second.p.keep_model(own, &chosen), Err(OtherModelOfFile));
        }
        let installed = Installed {
            client: Client::ClaudeCode,
            program: "never-run.exe".into(),
            first_arguments: vec![],
        };
        let again = second
            .p
            .change_account(own, &paid, Way::Terminal, &installed);
        assert_eq!(again.err(), Some(OtherModelNotChosen));
        assert_eq!(second.p.to_start(own), Err(OtherModelOfFile));
    }

    /// Nor with what the file says of an account that is not here, once it has a key.
    #[test]
    fn nor_does_an_account_that_came_with_the_file_bring_its_model() {
        let (first, id) = One::full();
        let there = first.p.parcel_rows(id).unwrap();
        let mut second = One::new();
        let (_, _, from) = with_his_ollama("Ollama", true);
        let mut what = second.new_one(second.folder("магазин"), &there);
        what.accounts
            .push((from.accounts.last().unwrap().0.clone(), None));
        what.project = from.project;
        let (project, added) = second.write(&what).unwrap();
        let made = second.p.profile_of(added[0]).unwrap();
        second.p.put_back(&made).unwrap();
        second.p.change_other(&made, "glm-5.4", 1, 1).unwrap();
        assert_eq!(second.p.turn_on_everywhere().unwrap(), [&*made]);
        assert!(second.p.allowed(project).unwrap().contains(&made));
        assert_eq!(second.p.to_start(added[0]), Err(OtherModelOfFile));
    }

    /// Else somebody logs in to Anthropic in it, by the words of the page.
    #[test]
    fn an_account_that_is_paid_with_a_key_comes_as_one_and_without_the_key() {
        let first = One::full().0;
        let other = crate::other_model::OtherModel {
            service: "ollama".into(),
            model: "glm-5.4".into(),
            key: 7,
            key_since: 5,
            worked_with: Some("2.1.358".into()),
        };
        let paid = first.p.add_other(&first.store, "Ollama", &other).unwrap();
        let known = first.p.parcel_accounts().unwrap();
        let known = known.into_iter().find(|k| k.id == paid).unwrap().account;
        let written = serde_json::to_string(&known).unwrap();
        let wanted = r#"{"program":"Claude Code","name":"Ollama","other":{"service":"ollama","model":"glm-5.4"}}"#;
        assert_eq!(written, wanted);

        let (rows, id) = One::full();
        let there = rows.p.parcel_rows(id).unwrap();
        let mut second = One::new();
        let mut what = second.new_one(second.folder("магазин"), &there);
        sessions(&mut what)[0].account = known.clone();
        project(&mut what).allowed.push(known.clone());
        // As the page answers: only by the name.
        what.accounts.push((account("Claude Code", "Ollama"), None));
        let (project, added) = second.write(&what).unwrap();
        let made = second.p.profile_of(added[0]).unwrap();
        let one = second.p.profile(&made).unwrap();
        assert!(one.off_since.is_some());
        let own = one.other.unwrap();
        // The model of the file is not one that stands chosen here.
        assert_eq!((&*own.service, &*own.model), ("ollama", "?glm-5.4"));
        let again = second.p.parcel_accounts().unwrap();
        let again = again.into_iter().find(|k| k.id == made).unwrap();
        assert_eq!(again.account.other, known.other);
        assert_eq!((own.key, own.key_since, own.worked_with), (NO_KEY, 0, None));
        assert!(!second.p.allowed(project).unwrap().contains(&made));
        // Back on the list it still waits for his choice.
        second.p.put_back(&made).unwrap();
        assert_eq!(second.p.to_start(added[0]), Err(OtherModelOfFile));

        let strange = form::Other {
            service: "another".into(),
            model: "glm-5.4".into(),
        };
        let mut what = second.new_one(second.folder("друг"), &there);
        let name = Account {
            other: Some(strange),
            ..account("Claude Code", "Друга услуга")
        };
        sessions(&mut what)[0].account = name.clone();
        what.accounts.push((name, None));
        assert_eq!(second.write(&what).err(), Some(DeskError::UnknownService));
    }

    /// The own account of the project too, and one that is written in two ways is one.
    #[test]
    fn as_many_accounts_are_made_as_are_missing() {
        let (first, id) = One::full();
        let there = first.p.parcel_rows(id).unwrap();
        let mut second = One::new();
        let mut what = second.new_one(second.folder("магазин"), &there);
        let names = [
            account("Codex", "ПРЕВОДИ"),
            account("Codex", "Гост"),
            account("Claude Code", "Гост"),
        ];
        sessions(&mut what)[2].account = names[0].clone();
        sessions(&mut what)[0].account = names[1].clone();
        project(&mut what).account = names[2].clone();
        project(&mut what).allowed.clear();
        what.accounts
            .extend(names.iter().map(|name| (name.clone(), None)));
        let (id, added) = second.write(&what).unwrap();
        let own = |n: usize| second.p.profile_of(added[n]).unwrap();
        assert_eq!([own(0), own(1), own(2)], ["codex-3", "codex-4", "codex-4"]);
        let rows = second.p.parcel_rows(id).unwrap();
        assert_eq!(rows.account, names[2]);
        // The own one is allowed, although the file does not say it.
        let all = second.p.profiles().unwrap();
        let made: Vec<_> = all.iter().filter(|p| p.off_since.is_some()).collect();
        let ids: Vec<_> = made.iter().map(|p| &*p.id).collect();
        assert_eq!(ids, ["claude-3", "codex-3", "codex-4"]);
        let allowed = second.p.allowed(id).unwrap();
        assert!(allowed.contains(&"claude-3".into()), "{allowed:?}");
    }

    /// An account that the project only allows, and that no session needs, is nobody's to make.
    #[test]
    fn no_account_is_made_that_nobody_needs() {
        let (first, id) = One::full();
        let there = first.p.parcel_rows(id).unwrap();
        let mut second = One::new();
        let mut what = second.new_one(second.folder("магазин"), &there);
        sessions(&mut what).remove(1);
        sessions(&mut what)[1].id = 1;
        project(&mut what).left = None;
        let (project, _) = second.write(&what).unwrap();
        assert_eq!(second.p.profiles().unwrap().len(), 4);
        let allowed = second.p.allowed(project).unwrap();
        assert_eq!(allowed, ["claude-work", "codex-work"]);
    }

    #[test]
    fn he_can_say_with_which_account_it_goes_on() {
        let (first, id) = One::full();
        let there = first.p.parcel_rows(id).unwrap();
        let mut second = One::new();
        let mut what = second.new_one(second.folder("магазин"), &there);
        let translations = account("Codex", "Преводи");
        let own = |(a, id): &mut (Account, Option<String>)| {
            if *a == translations {
                *id = Some("codex-personal".into());
            }
        };
        what.accounts.iter_mut().for_each(own);
        let (project, added) = second.write(&what).unwrap();
        assert_eq!(second.p.profile_of(added[1]).unwrap(), "codex-personal");
        assert_eq!(
            second.p.allowed(project).unwrap(),
            ["claude-work", "codex-personal", "codex-work"]
        );
        assert_eq!(second.p.profiles().unwrap().len(), 4);

        let before = second.all();
        for (wrong, why) in [
            ("claude-personal", ProgramOfAnotherProfile),
            ("няма", UnknownProfile),
        ] {
            let mut what = second.new_one(second.folder("втори"), &there);
            let wrongly = |(a, id): &mut (Account, Option<String>)| {
                if *a == translations {
                    *id = Some(wrong.into());
                }
            };
            what.accounts.iter_mut().for_each(wrongly);
            assert_eq!(second.write(&what), Err(why));
        }
        assert_eq!(second.all(), before);
    }

    #[test]
    fn what_comes_from_a_file_passes_the_checks_of_what_is_typed() {
        let (first, id) = One::full();
        let there = first.p.parcel_rows(id).unwrap();
        let mut second = One::new();
        let good = second.new_one(second.folder("магазин"), &there);
        let before = second.all();
        let long = "я".repeat(81);
        type Bad<'a> = (&'a str, DeskError, &'a dyn Fn(&mut Write));
        let cases: [Bad; 18] = [
            ("no name", BadProjectName, &|w| project(w).name = " ".into()),
            ("a long name", BadProjectName, &|w| {
                project(w).name = long.clone()
            }),
            ("two lines", BadProjectName, &|w| {
                project(w).name = "а\nб".into()
            }),
            ("a group", BadProjectName, &|w| {
                project(w).group = long.clone()
            }),
            ("a session", BadSessionName, &|w| {
                sessions(w)[2].name = "а\u{1b}[2J".into()
            }),
            ("a conversation", BadConversation, &|w| {
                sessions(w)[0].conversation = Some("--help".into())
            }),
            ("a model", BadParcel("модел"), &|w| {
                sessions(w)[1].model = Some("--dangerous".into())
            }),
            ("no model", BadParcel("модел"), &|w| {
                sessions(w)[1].model = Some("".into())
            }),
            ("a long model", BadParcel("модел"), &|w| {
                sessions(w)[1].model = Some("m".repeat(201))
            }),
            ("its effort", BadParcel("модел"), &|w| {
                sessions(w)[1].effort = Some("high low".into())
            }),
            ("a program", BadParcel("програма"), &|w| {
                let other = account("Друга", "Личен");
                sessions(w)[1].account = other.clone();
                w.accounts.push((other, None));
            }),
            ("an account", BadAccountName, &|w| {
                let other = account("Codex", &long);
                sessions(w)[1].account = other.clone();
                w.accounts.push((other, None));
            }),
            ("one nobody named", UnknownProfile, &|w| {
                sessions(w)[1].account = account("Codex", "Друг")
            }),
            ("panels", BadPanels, &|w| {
                project(w).panels = Some(form::Panels {
                    widths: [9.0; 3],
                    folded: [false; 3],
                })
            }),
            ("the part", BadTabs, &|w| {
                project(w).left.as_mut().unwrap().part = 5000
            }),
            ("a terminal", BadTabs, &|w| {
                project(w).left.as_mut().unwrap().shown = Some(9)
            }),
            ("a half", BadTabs, &|w| {
                let halves = (form::Tab::Terminal(2), form::Tab::Terminal(2));
                project(w).left.as_mut().unwrap().halves = Some(halves)
            }),
            ("open files", BadOpenFiles, &|w| {
                project(w).open.as_mut().unwrap().front = Some("друг.md".into())
            }),
        ];
        for (name, why, spoil) in cases {
            let mut bad = good.clone();
            spoil(&mut bad);
            assert_eq!(second.write(&bad), Err(why), "{name}");
            assert_eq!(second.all(), before, "{name}");
        }
        second.write(&good).unwrap();
    }

    /// Two leads, or a closed one in front, are not worth a refusal.
    #[test]
    fn one_session_leads_and_a_closed_one_is_not_in_front() {
        let (first, id) = One::full();
        let there = first.p.parcel_rows(id).unwrap();
        let mut second = One::new();
        let mut what = second.new_one(second.folder("магазин"), &there);
        for session in sessions(&mut what) {
            session.lead = true;
            session.chosen = session.closed;
            session.name = format!("  {} ", session.name);
        }
        let (project, added) = second.write(&what).unwrap();
        let now = second.p.sessions(project).unwrap();
        assert_eq!(now.chosen, None);
        let leads: Vec<_> = now.sessions.iter().filter(|s| s.lead).collect();
        assert_eq!((leads.len(), leads[0].id), (1, added[0]));
        assert_eq!(leads[0].name, "Преглед", "as one that is typed");
    }

    #[test]
    fn a_folder_that_cannot_be_a_project_is_refused() {
        let (first, id) = One::full();
        let there = first.p.parcel_rows(id).unwrap();
        let mut second = One::new();
        second.p.add(&second.folder("друг")).unwrap();
        let before = second.all();
        for (folder, why) in [
            (second.store.root.join("profiles"), FolderOfTheProgram),
            (second.all.path().join("няма"), FolderMissing),
            (second.folder("друг"), AlreadyAProject("друг".into())),
        ] {
            let what = second.new_one(folder, &there);
            assert_eq!(second.write(&what), Err(why));
        }
        // An account that waits would have got a folder.
        assert_eq!(second.all(), before);
    }

    /// The last row that is written is refused, and so all before it.
    #[test]
    fn it_is_all_or_nothing() {
        let (first, id) = One::full();
        let there = first.p.parcel_rows(id).unwrap();
        let mut second = One::new();
        let what = second.new_one(second.folder("магазин"), &there);
        let rows = |one: &One| {
            let mut all = one.all();
            // The folder of an account that waits is made before its row, and is empty.
            all.retain(|line| line != "codex-3" && !line.starts_with("sqlite_sequence"));
            all
        };
        let before = rows(&second);
        for table in [
            "profiles",
            "projects",
            "sessions",
            "panels",
            "left_as",
            "open_files",
        ] {
            let stop = format!(
                "CREATE TRIGGER stop BEFORE INSERT ON {table} BEGIN SELECT RAISE(ABORT, 'x'); END;"
            );
            second.p.db.execute_batch(&stop).unwrap();
            assert!(matches!(second.write(&what), Err(Database(_))), "{table}");
            second.p.db.execute_batch("DROP TRIGGER stop;").unwrap();
            let mut now = rows(&second);
            now.retain(|line| !line.starts_with("codex-"));
            let mut was = before.clone();
            was.retain(|line| !line.starts_with("codex-"));
            assert_eq!(now, was, "{table}");
        }
        second.write(&what).unwrap();
    }

    #[test]
    fn a_project_that_is_here_gets_changed_and_new_sessions() {
        let (mut one, id) = One::full();
        let other = one.p.add(&one.folder("друг")).unwrap();
        let foreign = one.session(other, "claude-work", "Чужда", Way::Terminal);
        let rows = one.p.parcel_rows(id).unwrap();
        let mut changed = rows.sessions[1].clone();
        (changed.name, changed.closed) = ("Превод 2".into(), true);
        (changed.model, changed.effort) = (None, Some("low".into()));
        changed.used += 5;
        let mut added = rows.sessions[0].renamed(0);
        (added.name, added.lead) = ("Нова".into(), false);
        (added.conversation, added.started) = (None, None);
        added.account = account("Codex", "Гост");
        let accounts = vec![
            (changed.account.clone(), Some("codex-3".into())),
            (added.account.clone(), None),
        ];
        let change = |changed: Vec<_>, added: Vec<_>| Write {
            folder: one.all.path().join("Проекти/магазин"),
            accounts: accounts.clone(),
            project: Change::Old {
                project: id,
                changed,
                added,
            },
        };
        let what = change(vec![changed.clone()], vec![added.clone()]);
        let mut theirs = changed.clone();
        theirs.id = foreign;
        let wrong = change(vec![changed.clone(), theirs], vec![added.clone()]);
        let mut elsewhere = what.clone();
        elsewhere.folder = one.folder("друг");
        let mut odd = changed.clone();
        odd.name = "а\u{1b}[2J".into();
        let odd = change(vec![odd], vec![]);

        assert_eq!(one.write(&wrong), Err(UnknownSession));
        assert_eq!(one.write(&elsewhere), Err(UnknownProject));
        assert_eq!(one.write(&odd), Err(BadSessionName));
        assert_eq!(one.p.parcel_rows(id).unwrap(), rows, "nothing is written");

        let (project, numbers) = one.write(&what).unwrap();
        assert_eq!((project, numbers.len()), (id, 1));
        let now = one.p.parcel_rows(id).unwrap();
        assert_eq!(now.sessions[0], rows.sessions[0]);
        changed.chosen = false;
        assert_eq!(now.sessions[1], changed);
        assert_eq!(now.sessions[2], rows.sessions[2]);
        assert_eq!(now.sessions[3], added.renamed(numbers[0]));
        assert_eq!(one.p.sessions(id).unwrap().chosen, None, "it is closed now");
        // The new account waits, and this project allows it when it comes back.
        let guest = one.p.profile_of(numbers[0]).unwrap();
        assert!(one.p.allowed(id).unwrap().contains(&guest));
        one.p.put_back(&guest).unwrap();
        assert!(one.p.to_start(numbers[0]).is_ok());
        assert_eq!(one.p.parcel_rows(other).unwrap().sessions.len(), 1);
        assert_eq!(
            (&now.name, &now.left, &now.open),
            (&rows.name, &rows.left, &rows.open)
        );
    }

    /// What a project allows is his to say, and not of a file.
    #[test]
    fn a_file_allows_no_account_of_here_in_a_project_of_here() {
        let (mut one, id) = One::full();
        let before = one.p.allowed(id).unwrap();
        let mut session = one.p.parcel_rows(id).unwrap().sessions[0].renamed(0);
        session.account = account("Claude Code", "Личен");
        let what = Write {
            folder: one.folder("магазин"),
            accounts: vec![(session.account.clone(), Some("claude-personal".into()))],
            project: Change::Old {
                project: id,
                changed: vec![],
                added: vec![session],
            },
        };
        let (_, numbers) = one.write(&what).unwrap();
        assert_eq!(one.p.to_start(numbers[0]), Err(AccountNotAllowed));
        assert_eq!(one.p.allowed(id).unwrap(), before);
    }

    /// Who was logged in at the beginning is said of one conversation and not of another.
    #[test]
    fn another_conversation_did_not_begin_with_the_same_login() {
        let (mut one, id) = One::full();
        let rows = one.p.parcel_rows(id).unwrap();
        let first = |one: &One| -> Option<String> {
            let ask = "SELECT first_account FROM sessions WHERE id = ?1";
            one.p
                .db
                .query_row(ask, [rows.sessions[0].id], |r| r.get(0))
                .unwrap()
        };
        let mut session = rows.sessions[0].clone();
        for (number, stays) in [
            (NUMBER, true),
            ("0199f3a2-7c11-7d02-9b1e-5a3c2f7e8d11", false),
        ] {
            session.conversation = Some(number.into());
            let what = Write {
                folder: one.folder("магазин"),
                accounts: vec![(session.account.clone(), Some("claude-work".into()))],
                project: Change::Old {
                    project: id,
                    changed: vec![session.clone()],
                    added: vec![],
                },
            };
            one.write(&what).unwrap();
            assert_eq!(first(&one).is_some(), stays);
            assert_eq!(one.p.parcel_rows(id).unwrap().sessions[0], session);
        }
    }

    #[test]
    fn a_project_is_found_however_its_folder_is_written() {
        let (one, id) = One::full();
        let ids: Vec<_> = one
            .p
            .parcel_rows(id)
            .unwrap()
            .sessions
            .iter()
            .map(|s| s.id)
            .collect();
        let found = Ok(Some((id, ids)));
        let folder = one.all.path().join("Проекти").join("магазин");
        assert_eq!(one.p.parcel_find(&folder), found);
        assert_eq!(one.p.parcel_find(&folder.with_file_name("МАГАЗИН")), found);
        assert_eq!(one.p.parcel_find(&folder.canonicalize().unwrap()), found);
        assert_eq!(one.p.parcel_find(&one.folder("друг")), Ok(None));
        let real = one.p.folder(id).unwrap();
        fs::remove_dir_all(&folder).unwrap();
        assert_eq!(one.p.parcel_find(&real), found, "its folder is gone");
        assert_eq!(one.p.parcel_find(&folder.with_file_name("няма")), Ok(None));
    }

    /// The database for the library, as the window gives it.
    struct Own<'a>(&'a mut One);

    impl Rows for Own<'_> {
        fn find(&mut self, folder: &Path) -> Result<Option<(i64, Vec<i64>)>, String> {
            self.0.p.parcel_find(folder).map_err(|e| e.to_string())
        }
        fn write(&mut self, what: &Write) -> Result<(i64, Vec<i64>), String> {
            self.0.write(what).map_err(|e| e.to_string())
        }
    }

    fn go(_: Step) -> bool {
        true
    }

    /// Saves this project of the first computer and takes it on the second one, by the library.
    fn carry(
        (from, id): (&One, i64),
        to: &mut One,
        folder: &Path,
        here: Option<i64>,
        names: [&str; 2],
    ) -> desk_parcel::Brought {
        let file = from.all.path().join("Магазин.zip");
        let rows = from.p.parcel_rows(id).unwrap();
        let choice = Choice::default();
        let what = Save {
            project: id,
            folder: from.p.folder(id).unwrap(),
            rows: &rows,
            emails: vec![EMAIL.into()],
            accounts: from.p.parcel_accounts().unwrap(),
            files: Some(&choice),
            records: vec![],
            without_unread: false,
            password: None,
        };
        let out = Parcels::new(&from.store.root, names[0], "0.2.0");
        let file = out.save(&what, &file, &mut go).unwrap().path;

        let parcels = Parcels::new(&to.store.root, names[1], "0.2.0");
        let parcel = parcels.check(&file, &mut go).unwrap();
        let known = to.p.parcel_accounts().unwrap();
        let waits = parcel.unknown_accounts(&known).into_iter();
        let waits: Vec<_> = waits.map(|account| (account, None)).collect();
        let rows = here.map(|id| (id, to.p.parcel_rows(id).unwrap()));
        let here = Here {
            folder: folder.into(),
            project: rows.as_ref().map(|(id, rows)| (*id, rows)),
            emails: vec![],
            accounts: known,
            keeps_texts: true,
            records: vec![],
            running: None,
        };
        let all = parcels.compare(&parcel, &here, &mut go).unwrap();
        parcels
            .bring(&parcel, &here, &all, &waits, &mut Own(to), &mut go)
            .unwrap()
    }

    #[test]
    fn a_project_goes_to_another_computer_and_comes_back() {
        let (mut first, id) = One::full();
        fs::write(first.folder("магазин").join("план.md"), "1").unwrap();
        let mut second = One::new();
        let folder = second.folder("взет");
        let brought = carry((&first, id), &mut second, &folder, None, ["ПЪРВИ", "ВТОРИ"]);
        assert_eq!((brought.files, brought.sessions), (1, 3));
        let there = brought.project;
        let rows = second.p.parcel_rows(there).unwrap();
        assert_eq!((&*rows.name, &*rows.folder), ("Магазин за части", "взет"));
        assert!(rows.sessions.iter().all(|s| s.conversation.is_none()));

        // There one is renamed, and a new one is made.
        second
            .p
            .rename_session(rows.sessions[0].id, "Преглед, част 2")
            .unwrap();
        second.session(there, "claude-work", "Оттам", Way::Terminal);
        let own = first.p.folder(id).unwrap();
        let brought = carry(
            (&second, there),
            &mut first,
            &own,
            Some(id),
            ["ВТОРИ", "ПЪРВИ"],
        );
        assert_eq!((brought.project, brought.sessions), (id, 2));
        let rows = first.p.parcel_rows(id).unwrap();
        let names: Vec<_> = rows.sessions.iter().map(|s| &*s.name).collect();
        assert_eq!(names, ["Преглед, част 2", "Превод", "Стара", "Оттам"]);
        assert_eq!(rows.sessions[0].conversation.as_deref(), Some(NUMBER));
        assert_eq!(
            first.p.profiles().unwrap().len(),
            5,
            "each account is known here"
        );
    }
}
