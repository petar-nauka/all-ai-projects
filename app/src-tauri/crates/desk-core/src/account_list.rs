//! The accounts of Project Desk: which there are, what each is called and which are offered.
//! They are rows of the database. Its form 13 put four there; since 0.5.0 a new database begins with
//! one of each program, see [`Projects::open_or_begin`]. The id of an account is the name of its
//! folder and never changes. An account is taken off the list and never removed: its folder holds a
//! login and conversations, and nothing here touches them.

use crate::error::DeskError;
use crate::other_model::OtherModel;
use crate::profile::{Client, Payment, Profile};
use crate::programs::now_ms;
use crate::projects::{Projects, read_allowed, write_allowed};
use crate::store::Store;
use rusqlite::{Connection, OptionalExtension, Row, params};

/// In letters. A card and a button of the window have room for it.
const LONGEST: usize = 40;

/// What [`read`] reads.
const READ: &str = "SELECT p.id, p.client, p.name, p.off_since,
            o.service, o.model, o.secret, o.secret_since, o.worked_with,
            p.id IN (SELECT profile FROM windows_logins)
     FROM profiles p LEFT JOIN other_models o ON o.profile = p.id";

/// Nothing for an account of a program that this build does not know: it could not start it.
fn read(row: &Row<'_>) -> rusqlite::Result<Option<Profile>> {
    let (id, client, name): (String, String, String) = (row.get(0)?, row.get(1)?, row.get(2)?);
    let (off_since, from_windows) = (row.get(3)?, row.get(9)?);
    let service: Option<String> = row.get(4)?;
    let other = match service {
        None => None,
        Some(service) => Some(OtherModel {
            service,
            model: row.get(5)?,
            key: row.get(6)?,
            key_since: row.get::<_, i64>(7)?.cast_unsigned(),
            worked_with: row.get(8)?,
        }),
    };
    Ok(Client::read(&client).map(|client| {
        let mut login = Profile {
            off_since,
            from_windows,
            ..Profile::login(&id, &name, client)
        };
        if from_windows {
            login.payment = Payment::PerUse;
        }
        match other {
            Some(other) => login.with_model(other),
            None => login,
        }
    }))
}

/// The row of a new account that says which model it is.
pub(crate) fn write_other(db: &Connection, id: &str, other: &OtherModel) -> Result<(), DeskError> {
    db.execute(
        "INSERT INTO other_models (profile, service, model, secret, secret_since)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            id,
            other.service,
            other.model,
            other.key,
            other.key_since.cast_signed()
        ],
    )?;
    Ok(())
}

impl Projects {
    /// All of them, also those off the list: a session keeps the name of its account. First those
    /// of Claude Code, and of each program in the order in which they were added.
    pub fn profiles(&self) -> Result<Vec<Profile>, DeskError> {
        let all: Vec<Option<Profile>> = self
            .db
            .prepare(&format!(
                "{READ} ORDER BY p.client, p.made_at IS NOT NULL, p.made_at, p.id"
            ))?
            .query_map([], read)?
            .collect::<Result<_, _>>()?;
        Ok(all.into_iter().flatten().collect())
    }

    pub fn profile(&self, id: &str) -> Result<Profile, DeskError> {
        self.db
            .query_row(&format!("{READ} WHERE p.id = ?1"), [id], read)
            .optional()?
            .flatten()
            .ok_or(DeskError::UnknownProfile)
    }

    /// One more account, with a folder of its own. `everywhere`: allowed in every project of now
    /// and of later. Otherwise in none, until the user allows it there. Nobody is logged in by it.
    pub fn add_profile(
        &self,
        store: &Store,
        client: Client,
        name: &str,
        everywhere: bool,
    ) -> Result<String, DeskError> {
        if client == Client::OpenCode {
            // Only with a model and a key: `add_other`.
            return Err(DeskError::OtherModelNotChosen);
        }
        let name = self.free_name(client, name, None)?;
        let id = store.make_account(client, &self.account_ids()?)?;
        let all = self.db.unchecked_transaction()?;
        all.execute(
            "INSERT INTO profiles (id, client, name, everywhere, made_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, client.key(), name, everywhere, now_ms() as i64],
        )?;
        if everywhere {
            self.allow_everywhere(&id)?;
        }
        all.commit()?;
        Ok(id)
    }

    /// A model of another maker, inside the program of its service, with a folder of its own in
    /// which nobody logs in. It is allowed in no project: the user ticks it in each.
    pub fn add_other(
        &self,
        store: &Store,
        name: &str,
        other: &OtherModel,
    ) -> Result<String, DeskError> {
        let client = other.check()?.client;
        let name = self.free_name(client, name, None)?;
        let id = store.make_account(client, &self.account_ids()?)?;
        let all = self.db.unchecked_transaction()?;
        all.execute(
            "INSERT INTO profiles (id, client, name, everywhere, made_at)
             VALUES (?1, ?2, ?3, 0, ?4)",
            params![id, client.key(), name, now_ms() as i64],
        )?;
        write_other(&all, &id, other)?;
        all.commit()?;
        Ok(id)
    }

    /// Another model for its new sessions, or the key chosen again after it was changed. The
    /// service stays: what was said there is there.
    pub fn change_other(
        &self,
        id: &str,
        model: &str,
        key: i64,
        key_since: u64,
    ) -> Result<(), DeskError> {
        let other = self.profile(id)?.other.ok_or(DeskError::UnknownProfile)?;
        let now = OtherModel {
            model: model.into(),
            key,
            key_since,
            ..other
        };
        now.check()?;
        self.db.execute(
            "UPDATE other_models SET model = ?2, secret = ?3, secret_since = ?4
             WHERE profile = ?1",
            params![id, now.model, now.key, now.key_since.cast_signed()],
        )?;
        Ok(())
    }

    /// Whether the account works with the login that is set in Windows. What runs keeps what it has.
    pub fn use_windows_login(&self, id: &str, yes: bool) -> Result<(), DeskError> {
        let own = self.profile(id)?;
        if own.client != Client::ClaudeCode || own.other.is_some() {
            return Err(DeskError::UnknownProfile);
        }
        self.db.execute(
            if yes {
                "INSERT OR IGNORE INTO windows_logins (profile) VALUES (?1)"
            } else {
                "DELETE FROM windows_logins WHERE profile = ?1"
            },
            [id],
        )?;
        Ok(())
    }

    /// A session of it has answered with this version of its program.
    pub fn worked_with(&self, id: &str, version: &str) -> Result<(), DeskError> {
        self.db.execute(
            "UPDATE other_models SET worked_with = ?2 WHERE profile = ?1",
            [id, version],
        )?;
        Ok(())
    }

    /// The accounts, also those off the list, that work with this key of „Тайни“.
    pub fn work_with_key(&self, key: i64) -> Result<Vec<String>, DeskError> {
        let all = self.profiles()?.into_iter();
        let with = all.filter(|p| p.other.as_ref().is_some_and(|other| other.key == key));
        Ok(with.map(|p| p.label).collect())
    }

    /// Of all, also of a program that this build does not know.
    pub(crate) fn account_ids(&self) -> Result<Vec<String>, DeskError> {
        Ok(self
            .db
            .prepare("SELECT id FROM profiles")?
            .query_map([], |row| row.get(0))?
            .collect::<Result<_, _>>()?)
    }

    fn allow_everywhere(&self, id: &str) -> Result<(), DeskError> {
        let known = self.profiles()?;
        let lists: Vec<(i64, String)> = self
            .db
            .prepare("SELECT id, allowed FROM projects")?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<_, _>>()?;
        for (project, list) in lists {
            let had = read_allowed(&list);
            let now = write_allowed(&known, |one| one == id || had.iter().any(|h| h == one));
            self.db.execute(
                "UPDATE projects SET allowed = ?2 WHERE id = ?1",
                params![project, now],
            )?;
        }
        Ok(())
    }

    /// Only the name: the folder and who is confirmed stay.
    pub fn rename_profile(&self, id: &str, name: &str) -> Result<(), DeskError> {
        let name = self.free_name(self.profile(id)?.client, name, Some(id))?;
        self.db
            .execute("UPDATE profiles SET name = ?2 WHERE id = ?1", [id, &name])?;
        Ok(())
    }

    /// It is offered nowhere and its sessions wait. Nothing else is written, so it comes back as
    /// it was. Whether something of it works now is known to the window, which asks first.
    pub fn take_off(&self, id: &str) -> Result<(), DeskError> {
        self.set_off(id, Some(now_ms() as i64))
    }

    pub fn put_back(&self, id: &str) -> Result<(), DeskError> {
        self.set_off(id, None)
    }

    fn set_off(&self, id: &str, since: Option<i64>) -> Result<(), DeskError> {
        let rows = self.db.execute(
            "UPDATE profiles SET off_since = ?2 WHERE id = ?1",
            params![id, since],
        )?;
        (rows == 1).then_some(()).ok_or(DeskError::UnknownProfile)
    }

    /// The name as it is kept, when no other account of the program has it. Upper and lower case
    /// are the same name to who reads it.
    pub(crate) fn free_name(
        &self,
        client: Client,
        name: &str,
        own: Option<&str>,
    ) -> Result<String, DeskError> {
        let name = name.trim();
        if !(1..=LONGEST).contains(&name.chars().count()) || name.chars().any(char::is_control) {
            return Err(DeskError::BadAccountName);
        }
        let program = client.facts().name;
        let same = self.profiles()?.into_iter().find(|p| {
            p.client == client
                && Some(p.id.as_str()) != own
                && p.name.to_lowercase() == name.to_lowercase()
        });
        match same {
            None => Ok(name.into()),
            Some(Profile {
                name,
                off_since: Some(_),
                ..
            }) => Err(DeskError::AccountNameOffTheList { program, name }),
            Some(Profile { name, .. }) => Err(DeskError::AccountNameTaken { program, name }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_login_of_windows_is_of_one_account_of_claude_and_of_nobody_at_first() {
        let place = tempfile::tempdir().unwrap();
        let p = Projects::open(place.path()).unwrap();
        let with = || {
            let all = p.profiles().unwrap().into_iter();
            all.filter(|one| one.from_windows)
                .map(|one| one.id)
                .collect::<Vec<_>>()
        };
        assert!(with().is_empty());
        p.use_windows_login("claude-work", true).unwrap();
        p.use_windows_login("claude-work", true).unwrap();
        assert_eq!(with(), ["claude-work"]);
        for other in ["codex-work", "claude-9"] {
            let no = p.use_windows_login(other, true);
            assert_eq!(no, Err(DeskError::UnknownProfile));
        }
        p.use_windows_login("claude-work", false).unwrap();
        assert!(with().is_empty());
    }

    /// Who reads only how it is paid has to read it here too.
    #[test]
    fn an_account_with_the_login_of_windows_is_paid_by_use() {
        let place = tempfile::tempdir().unwrap();
        let p = Projects::open(place.path()).unwrap();
        let payment = || p.profile("claude-work").unwrap().payment;
        assert_eq!(payment(), Payment::Subscription);
        p.use_windows_login("claude-work", true).unwrap();
        assert_eq!(payment(), Payment::PerUse);
        p.use_windows_login("claude-work", false).unwrap();
        assert_eq!(payment(), Payment::Subscription);
    }
    #[test]
    fn opencode_is_added_only_with_a_model_and_a_key() {
        let all = tempfile::tempdir().unwrap();
        let store = Store {
            root: all.path().into(),
        };
        let p = Projects::open(all.path()).unwrap();
        let bare = p.add_profile(&store, Client::OpenCode, "Проба", true);
        assert_eq!(bare, Err(DeskError::OtherModelNotChosen));
        let mut other = OtherModel {
            service: "opencode-ollama".into(),
            model: "glm-5.3-flash".into(),
            key: 4,
            key_since: 1,
            worked_with: None,
        };
        let id = p.add_other(&store, "Проба", &other).unwrap();
        let one = p.profile(&id).unwrap();
        assert_eq!((one.client, one.check()), (Client::OpenCode, Ok(())));
        assert_eq!(one.payment, Payment::Prepaid);
        assert!(id.starts_with("opencode-"), "{id}");
        let dear = p.change_other(&id, "no-such-model", 4, 1);
        assert_eq!(dear, Err(DeskError::ModelWithoutPrice));
        other.model = "no-such-model".into();
        let dear = p.add_other(&store, "Друга", &other);
        assert_eq!(dear, Err(DeskError::ModelWithoutPrice));
    }
    use crate::profile::four_logins;
    use crate::store::read_marker;
    use std::collections::HashSet;
    use std::fs;

    #[test]
    fn the_first_four_are_there_with_the_ids_and_names_that_they_had() {
        let place = tempfile::tempdir().unwrap();
        let p = Projects::open(place.path()).unwrap();
        assert_eq!(p.profiles().unwrap(), four_logins());
        for one in four_logins() {
            assert_eq!(p.profile(&one.id), Ok(one));
        }
        assert_eq!(p.profile("claude-3"), Err(DeskError::UnknownProfile));
    }

    #[test]
    fn a_new_database_begins_with_one_of_each_program_and_one_that_is_there_keeps_its_four() {
        let names = |p: &Projects| {
            let all = p.profiles().unwrap().into_iter();
            all.map(|one| format!("{} {}", one.id, one.name))
                .collect::<Vec<_>>()
        };
        let [new, projects] = [(); 2].map(|()| tempfile::tempdir().unwrap());
        let p = Projects::open_or_begin(new.path(), "Personal").unwrap();
        assert_eq!(
            names(&p),
            ["claude-personal Personal", "codex-personal Personal"]
        );
        p.add(projects.path()).unwrap();
        let project = p.arrangement().unwrap().projects.remove(0);
        assert_eq!(project.profile, "claude-personal");
        assert_eq!(project.allowed, ["claude-personal", "codex-personal"]);
        // What the user has changed is not begun again, in another language either.
        p.rename_profile("codex-personal", "Мой").unwrap();
        drop(p);
        let p = Projects::open_or_begin(new.path(), "Личен").unwrap();
        assert_eq!(
            names(&p),
            ["claude-personal Personal", "codex-personal Мой"]
        );

        let there = tempfile::tempdir().unwrap();
        drop(Projects::open(there.path()).unwrap());
        let p = Projects::open_or_begin(there.path(), "Personal").unwrap();
        assert_eq!(p.profiles().unwrap(), four_logins());
    }

    #[test]
    fn those_of_one_program_stand_together_in_the_order_of_adding() {
        let place = tempfile::tempdir().unwrap();
        let p = Projects::open(place.path()).unwrap();
        // `sha` first and `b` after it: not by name and not by id.
        p.db.execute_batch(
            "INSERT INTO profiles (id, client, name, everywhere, made_at) VALUES
                 ('codex-3', 'codex', 'в', 1, 1), ('claude-9', 'claude-code', 'б', 1, 2),
                 ('claude-3', 'claude-code', 'а', 1, 3), ('strange-1', 'another', 'г', 1, 4);",
        )
        .unwrap();
        let all = p.profiles().unwrap();
        let ids: Vec<_> = all.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "claude-personal",
                "claude-work",
                "claude-9",
                "claude-3",
                "codex-personal",
                "codex-work",
                "codex-3"
            ],
            "and one of a program that this build does not know is not offered"
        );
        assert_eq!(all[2].label, "Claude · б");
        assert_eq!(all[2].settings_folder, "claude-9");
    }

    /// A data folder, two projects in it, and the folders of the accounts.
    struct Place {
        all: tempfile::TempDir,
        store: Store,
        p: Projects,
        a: i64,
    }

    impl Place {
        fn new() -> Self {
            let all = tempfile::tempdir().unwrap();
            let store = Store {
                root: all.path().join("данни"),
            };
            fs::create_dir_all(&store.root).unwrap();
            store.prepare(&four_logins()).unwrap();
            let p = Projects::open(&store.root).unwrap();
            let mut place = Self {
                all,
                store,
                p,
                a: 0,
            };
            place.a = place.project("Сайт");
            place
        }
        fn project(&self, name: &str) -> i64 {
            let folder = self.all.path().join(name);
            fs::create_dir(&folder).unwrap();
            self.p.add(&folder).unwrap()
        }
        fn add(&self, client: Client, name: &str, everywhere: bool) -> Result<String, DeskError> {
            self.p.add_profile(&self.store, client, name, everywhere)
        }
        fn shown(&self, project: i64) -> (String, Vec<String>) {
            let all = self.p.arrangement().unwrap().projects;
            let one = all.into_iter().find(|p| p.id == project).unwrap();
            (one.profile, one.allowed)
        }
    }

    /// The four and these, in the order in which accounts stand.
    fn with(more: &[&str]) -> Vec<String> {
        let four = four_logins().into_iter().map(|p| p.id);
        let mut all: Vec<_> = four.chain(more.iter().map(|m| m.to_string())).collect();
        all.sort_by_key(|id| id.starts_with("codex"));
        all
    }

    #[test]
    fn a_new_account_gets_a_number_and_a_folder_of_its_own() {
        let place = Place::new();
        let id = place
            .add(Client::ClaudeCode, "  Фондация · Б ", true)
            .unwrap();
        assert_eq!(id, "claude-3");
        let one = place.p.profile(&id).unwrap();
        assert_eq!(
            (one.name.as_str(), one.label.as_str(), one.off_since),
            ("Фондация · Б", "Claude · Фондация · Б", None)
        );
        assert_eq!(one.settings_folder, id);
        assert!(place.store.anthropic().join(&id).is_dir());
        let markers: HashSet<_> = [&four_logins()[0].id, &id]
            .map(|f| read_marker(&place.store.profiles().join(f)).unwrap())
            .into();
        assert_eq!(markers.len(), 2);

        assert_eq!(
            place.add(Client::Codex, "Фондация · Б", true).unwrap(),
            "codex-3"
        );
        assert!(!place.store.anthropic().join("codex-3").exists());
        assert_eq!(
            place.add(Client::Codex, "Преводи", true).unwrap(),
            "codex-4"
        );
        let ids: Vec<_> = place
            .p
            .profiles()
            .unwrap()
            .into_iter()
            .map(|p| p.id)
            .collect();
        assert_eq!(
            ids,
            [
                "claude-personal",
                "claude-work",
                "claude-3",
                "codex-personal",
                "codex-work",
                "codex-3",
                "codex-4"
            ]
        );
        // All of it is there after a restart.
        let before = place.p.profiles().unwrap();
        drop(place.p);
        assert_eq!(
            Projects::open(&place.store.root)
                .unwrap()
                .profiles()
                .unwrap(),
            before
        );
    }

    /// After a return to an earlier copy of the data the table does not know of a folder, and
    /// that folder can hold a login.
    #[test]
    fn a_folder_that_is_on_the_disk_already_is_given_to_nobody() {
        let place = Place::new();
        fs::create_dir(place.store.profiles().join("claude-3")).unwrap();
        fs::create_dir(place.store.anthropic().join("claude-4")).unwrap();
        assert_eq!(
            place.add(Client::ClaudeCode, "Нов", true).unwrap(),
            "claude-5"
        );
        let old = place.store.profiles().join("claude-3");
        assert_eq!(fs::read_dir(old).unwrap().count(), 0, "it is as it was");
        // And one that the table knows, but whose folder is gone, keeps its number.
        fs::remove_dir_all(place.store.profiles().join("claude-5")).unwrap();
        fs::remove_dir_all(place.store.anthropic().join("claude-5")).unwrap();
        assert_eq!(
            place.add(Client::ClaudeCode, "Още", true).unwrap(),
            "claude-6"
        );
    }

    #[test]
    fn two_accounts_of_one_program_do_not_have_the_same_name() {
        let place = Place::new();
        let taken = |name: &str| DeskError::AccountNameTaken {
            program: "Codex",
            name: name.into(),
        };
        assert_eq!(
            place.add(Client::Codex, " личен ", true),
            Err(taken("Личен"))
        );
        let id = place.add(Client::Codex, "Стар", true).unwrap();
        assert_eq!(
            place.p.rename_profile(&id, "СЛУЖЕБЕН"),
            Err(taken("Служебен"))
        );
        // Its own name in other letters is a new name for it.
        place.p.rename_profile(&id, "СТАР").unwrap();
        place.p.take_off(&id).unwrap();
        assert_eq!(
            place.add(Client::Codex, "Стар", true),
            Err(DeskError::AccountNameOffTheList {
                program: "Codex",
                name: "СТАР".into()
            })
        );
        // The other program has names of its own.
        place.add(Client::ClaudeCode, "Стар", true).unwrap();
        // What was refused made no folder.
        assert!(!place.store.profiles().join("codex-4").exists());
    }

    #[test]
    fn a_name_has_from_1_to_40_letters_on_one_line() {
        let place = Place::new();
        let long = "я".repeat(41);
        for name in ["", "   ", "два\nреда", &long] {
            assert_eq!(
                place.add(Client::Codex, name, true),
                Err(DeskError::BadAccountName),
                "{name:?}"
            );
            assert_eq!(
                place.p.rename_profile("codex-work", name),
                Err(DeskError::BadAccountName)
            );
        }
        place.add(Client::Codex, &long[2..], true).unwrap();
        assert_eq!(place.p.profile("codex-work").unwrap().name, "Служебен");
    }

    #[test]
    fn one_for_every_project_is_allowed_in_those_of_now_and_of_later() {
        let place = Place::new();
        let everywhere = place.add(Client::Codex, "Навсякъде", true).unwrap();
        let nowhere = place.add(Client::Codex, "Никъде", false).unwrap();
        let later = place.project("Нов");
        for project in [place.a, later] {
            assert_eq!(place.shown(project).1, with(&[&everywhere]));
        }
        // It is allowed where the user ticks it.
        let more = with(&[&everywhere, &nowhere]);
        place
            .p
            .change(place.a, "Сайт", "", "claude-personal", &more)
            .unwrap();
        assert_eq!(place.shown(place.a).1, more);
        assert_eq!(place.shown(later).1, with(&[&everywhere]));
    }

    fn ollama() -> OtherModel {
        OtherModel {
            service: "ollama".into(),
            model: "glm-5.3-flash".into(),
            key: 7,
            key_since: 1_798_600_000_000,
            worked_with: None,
        }
    }

    /// Lock 1 of a model that is paid with a key.
    #[test]
    fn a_model_of_another_maker_is_allowed_in_no_project_of_now_or_of_later() {
        let place = Place::new();
        let id = place
            .p
            .add_other(&place.store, "Ollama", &ollama())
            .unwrap();
        assert_eq!(id, "claude-3");
        let later = place.project("Нов");
        for project in [place.a, later] {
            assert_eq!(place.shown(project).1, with(&[]));
        }
        // An account that is added after it, for every project, does not bring it along.
        let more = place.add(Client::ClaudeCode, "Нов", true).unwrap();
        assert_eq!(place.shown(later).1, with(&[&more]));

        let one = place.p.profile(&id).unwrap();
        assert_eq!(one.label, "Ollama");
        assert_eq!(one.other, Some(ollama()));
        assert_eq!(one.check(), Ok(()));
        assert!(place.store.profiles().join(&id).is_dir());
        assert!(place.p.profiles().unwrap().contains(&one));
        // The logins are as they were.
        assert_eq!(place.p.profile("claude-work").unwrap().other, None);
    }

    #[test]
    fn a_model_that_is_paid_never_stands_in_for_the_default_account() {
        let place = Place::new();
        let paid = place
            .p
            .add_other(&place.store, "Ollama", &ollama())
            .unwrap();
        let own = ["claude-work".to_string(), paid];
        place
            .p
            .change(place.a, "Сайт", "", "claude-work", &own)
            .unwrap();
        place.p.take_off("claude-work").unwrap();
        assert_eq!(place.shown(place.a).0, "claude-work");
    }

    #[test]
    fn its_key_and_its_model_are_chosen_again_and_the_version_is_kept() {
        let place = Place::new();
        let id = place.p.add_other(&place.store, "Проба", &ollama()).unwrap();
        assert_eq!(place.p.profile(&id).unwrap().label, "Ollama · Проба");
        place.p.worked_with(&id, "2.1.358").unwrap();
        place.p.change_other(&id, "glm-5.4", 8, 5).unwrap();
        let now = OtherModel {
            model: "glm-5.4".into(),
            key: 8,
            key_since: 5,
            worked_with: Some("2.1.358".into()),
            ..ollama()
        };
        assert_eq!(place.p.profile(&id).unwrap().other, Some(now));
        assert_eq!(place.p.work_with_key(8).unwrap(), ["Ollama · Проба"]);
        assert!(place.p.work_with_key(7).unwrap().is_empty());

        let bad = place.p.change_other(&id, "a b", 8, 5);
        assert_eq!(bad, Err(DeskError::BadModelName));
        let login = place.p.change_other("claude-work", "glm-5.4", 8, 5);
        assert_eq!(login, Err(DeskError::UnknownProfile));
    }

    #[test]
    fn a_service_that_is_not_known_makes_no_account_and_no_folder() {
        let place = Place::new();
        let strange = OtherModel {
            service: "somebody".into(),
            ..ollama()
        };
        let none = place.p.add_other(&place.store, "Друг", &strange);
        assert_eq!(none, Err(DeskError::UnknownService));
        assert!(!place.store.profiles().join("claude-3").exists());
        assert_eq!(place.p.profiles().unwrap(), four_logins());
    }

    #[test]
    fn a_new_name_leaves_the_folder_and_who_is_confirmed() {
        let place = Place::new();
        place
            .p
            .db
            .execute(
                "INSERT INTO accounts (profile, last_check) VALUES ('claude-work', 7)",
                [],
            )
            .unwrap();
        let before = place.p.profile("claude-work").unwrap();
        place.p.rename_profile("claude-work", "Фирмата").unwrap();
        let now = place.p.profile("claude-work").unwrap();
        assert_eq!(now.label, "Claude · Фирмата");
        assert_eq!(
            Profile {
                name: before.name.clone(),
                label: before.label.clone(),
                ..now
            },
            before
        );
        assert_eq!(place.p.accounts().unwrap()[1].last_check, Some(7));
        for wrong in [
            place.p.rename_profile("claude-9", "Име"),
            place.p.take_off("claude-9"),
            place.p.put_back("claude-9"),
        ] {
            assert_eq!(wrong, Err(DeskError::UnknownProfile));
        }
    }

    #[test]
    fn one_off_the_list_is_offered_in_no_project_and_comes_back_as_it_was() {
        let place = Place::new();
        let id = place.add(Client::ClaudeCode, "Фондация", true).unwrap();
        let without: Vec<_> = with(&["claude-3"])
            .into_iter()
            .filter(|p| p != "claude-work")
            .collect();
        let wide = with(&[&id]);
        place
            .p
            .change(place.a, "Сайт", "", "claude-work", &wide)
            .unwrap();
        let before = place.p.arrangement().unwrap();

        place.p.take_off("claude-work").unwrap();
        assert!(place.p.profile("claude-work").unwrap().off_since.is_some());
        // The default of the project is off the list: the next of the same program is, for now.
        assert_eq!(
            place.shown(place.a),
            ("claude-personal".into(), without.clone())
        );
        // The settings are saved as the page shows them: what is off the list is not lost.
        place
            .p
            .change(place.a, "Сайт 2", "", "claude-personal", &without)
            .unwrap();
        // A project from this time has it too, when it is back.
        let later = place.project("Нов");
        assert_eq!(place.shown(later), ("claude-personal".into(), without));

        place.p.put_back("claude-work").unwrap();
        let mut now = place.p.arrangement().unwrap();
        assert_eq!(
            now.projects.pop().unwrap().allowed,
            before.projects[0].allowed
        );
        now.projects[0].name = "Сайт".into();
        assert_eq!(now, before);
    }

    #[test]
    fn the_default_of_a_project_changes_only_when_another_is_saved() {
        let place = Place::new();
        place
            .p
            .change(place.a, "Сайт", "", "codex-work", &with(&[]))
            .unwrap();
        place.p.take_off("codex-work").unwrap();
        assert_eq!(place.shown(place.a).0, "codex-personal");
        let three: Vec<_> = with(&[]).into_iter().take(3).collect();
        // Another one, not the one that was shown in its place.
        place
            .p
            .change(place.a, "Сайт", "", "claude-work", &three)
            .unwrap();
        place.p.put_back("codex-work").unwrap();
        assert_eq!(place.shown(place.a), ("claude-work".into(), with(&[])));
        // With none of its program left, one of the other stands in for it.
        let two = ["claude-work".to_string(), "codex-work".into()];
        place
            .p
            .change(place.a, "Сайт", "", "codex-work", &two)
            .unwrap();
        place.p.take_off("codex-work").unwrap();
        assert_eq!(
            place.shown(place.a),
            ("claude-work".into(), vec!["claude-work".into()])
        );
    }

    #[test]
    fn one_off_the_list_is_not_added_to_a_project() {
        let place = Place::new();
        let id = place.add(Client::Codex, "Стар", false).unwrap();
        place.p.take_off(&id).unwrap();
        let off = || Err(DeskError::AccountOffTheList("Codex · Стар".into()));
        let more = with(&[&id]);
        let change = |default: &str, allowed: &[String]| {
            place.p.change(place.a, "Сайт", "", default, allowed)
        };
        assert_eq!(change("claude-personal", &more), off());
        assert_eq!(change(&id, &more), off());
    }

    /// With nothing of the list allowed the project stays as it is, and can be set again.
    #[test]
    fn a_project_whose_accounts_are_all_off_the_list_shows_none() {
        let place = Place::new();
        let only = ["codex-work".to_string()];
        place
            .p
            .change(place.a, "Сайт", "", "codex-work", &only)
            .unwrap();
        place.p.take_off("codex-work").unwrap();
        assert_eq!(place.shown(place.a), ("codex-work".into(), vec![]));
        let other = ["claude-work".to_string()];
        place
            .p
            .change(place.a, "Сайт", "", "claude-work", &other)
            .unwrap();
        assert_eq!(place.shown(place.a), ("claude-work".into(), other.into()));
        // And with nobody on the list a folder can still be added.
        for one in place.p.profiles().unwrap() {
            place.p.take_off(&one.id).unwrap();
        }
        let later = place.project("Нов");
        assert!(place.shown(later).1.is_empty());
    }

    #[test]
    fn a_project_with_no_account_on_the_list_can_still_get_another_name() {
        let place = Place::new();
        let four = with(&[]);
        for id in &four {
            place.p.take_off(id).unwrap();
        }
        let (profile, allowed) = place.shown(place.a);
        assert_eq!(allowed, Vec::<String>::new());
        place
            .p
            .change(place.a, "Друго", "", &profile, &allowed)
            .unwrap();
        for id in &four {
            place.p.put_back(id).unwrap();
        }
        assert_eq!(place.shown(place.a), (profile, four));
        // With an account that is on the list, or as another default, it is refused as before.
        place.p.take_off("codex-work").unwrap();
        let none = place.p.change(place.a, "Друго", "", "codex-work", &[]);
        assert!(matches!(none, Err(DeskError::AccountOffTheList(_))));
        let none = place.p.change(place.a, "Друго", "", "claude-personal", &[]);
        assert_eq!(none, Err(DeskError::DefaultNotAllowed));
    }

    #[test]
    fn what_the_user_reads_when_it_is_refused() {
        let account = || "Codex · Стар".to_string();
        for (problem, words) in [
            (
                DeskError::AccountNameTaken {
                    program: "Codex",
                    name: "Личен".into(),
                },
                "Вече има акаунт на Codex с име „Личен“. Избери друго.",
            ),
            (
                DeskError::AccountOffTheList(account()),
                "Акаунтът „Codex · Стар“ е махнат от списъка. Върни го от „Акаунти“, за да продължиш.",
            ),
            (
                DeskError::AccountWorks {
                    account: account(),
                    session: "Преглед".into(),
                    project: "Сайт".into(),
                },
                "„Codex · Стар“ работи в сесията „Преглед“ на проекта „Сайт“. Спри я и опитай пак.",
            ),
        ] {
            assert_eq!(problem.to_string(), words);
        }
    }
}
