//! The accounts of Project Desk: which there are, what each is called and which are offered.
//! They are rows of the database. Its form 13 put four there; since 0.5.0 a new database begins with
//! one of each program, see [`Projects::open_or_begin`]. The id of an account is the name of its
//! folder and never changes. An account is taken off the list and never removed: its folder holds a
//! login and conversations, and nothing here touches them.

use crate::error::DeskError;
use crate::other_model::{NO_KEY, OtherModel, of_a_file};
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
    /// which nobody logs in. It is on in every project of now and of later: the user gave its key for
    /// that. What he takes away from a project afterwards stays away, for only this turns it on.
    pub fn add_other(
        &self,
        store: &Store,
        name: &str,
        other: &OtherModel,
    ) -> Result<String, DeskError> {
        let all = self.db.unchecked_transaction()?;
        let id = self.add_row(store, name, other)?;
        self.allow_everywhere(&id)?;
        all.commit()?;
        Ok(id)
    }

    /// In a transaction of who calls it. In every project of later; of those of now nothing is said.
    fn add_row(&self, store: &Store, name: &str, other: &OtherModel) -> Result<String, DeskError> {
        let client = other.check()?.client;
        let name = self.free_name(client, name, None)?;
        let id = store.make_account(client, &self.account_ids()?)?;
        self.db.execute(
            "INSERT INTO profiles (id, client, name, everywhere, made_at)
             VALUES (?1, ?2, ?3, 1, ?4)",
            params![id, client.key(), name, now_ms() as i64],
        )?;
        write_other(&self.db, &id, other)?;
        Ok(id)
    }

    /// The accounts of a place in „Други модели“, also those off the list; first the one that the place works
    /// with, which is in OpenCode. One that only a file of a project brought is not of a place here: it has
    /// no key, and nobody chose its model.
    pub fn of_place(&self, place: &str) -> Result<Vec<Profile>, DeskError> {
        let of = |p: &Profile| {
            p.other.as_ref().is_some_and(|other| {
                other.place() == Some(place)
                    && !other.is_of_a_file()
                    && (other.key != NO_KEY || !other.needs_key())
            })
        };
        let mut all: Vec<_> = self.profiles()?.into_iter().filter(of).collect();
        all.sort_by_key(|p| (p.client != Client::OpenCode, p.off_since.is_some()));
        Ok(all)
    }

    /// „Свържи“: the place works with this key from now on, in every project. Its account is the same
    /// that it was, also after it was taken away from all: what was said there is said with it, and a project
    /// from which he took it away stays without it. Answers with the account.
    pub fn connect_place(
        &self,
        store: &Store,
        name: &str,
        other: &OtherModel,
    ) -> Result<String, DeskError> {
        other.check()?;
        let place = other.place().ok_or(DeskError::UnknownService)?;
        let mut there = self.of_place(place)?;
        if let Some(first) = there.first().filter(|p| p.client != Client::OpenCode) {
            self.add_beside(store, name, other, first)?;
            there = self.of_place(place)?;
        }
        let Some(own) = there.first() else {
            let name = self.next_name(Client::OpenCode, name)?;
            return self.add_other(store, &name, other);
        };
        let was = own.other.as_ref().ok_or(DeskError::UnknownProfile)?;
        if was.address() != other.address() {
            // Its key would go to another.
            return Err(DeskError::UnknownService);
        }
        store.prepare(std::slice::from_ref(own))?;
        let all = self.db.unchecked_transaction()?;
        // One in Claude Code that had the same key is the same card, and goes with it.
        let with = there.iter().filter(|p| {
            let same_key = p.other.as_ref().is_some_and(|o| o.key == was.key);
            p.id == own.id || same_key && p.off_since == own.off_since
        });
        for one in with {
            all.execute(
                "UPDATE other_models SET secret = ?2, secret_since = ?3 WHERE profile = ?1",
                params![one.id, other.key, other.key_since.cast_signed()],
            )?;
            self.put_back(&one.id)?;
        }
        all.commit()?;
        Ok(own.id.clone())
    }

    /// The account of a place that is connected, or that wants no key, in the program of `other`. Where the
    /// place is in another program alone, one is made beside it: with its key, and in those projects that
    /// have it.
    pub fn account_of_place(
        &self,
        store: &Store,
        name: &str,
        other: &OtherModel,
    ) -> Result<Profile, DeskError> {
        let place = other.place().ok_or(DeskError::UnknownService)?;
        let client = other.check()?.client;
        let there = self.of_place(place)?;
        if let Some(own) = there.iter().find(|p| p.client == client) {
            return match own.off_since {
                None => Ok(own.clone()),
                Some(_) => Err(DeskError::AccountOffTheList(own.label.clone())),
            };
        }
        let id = match there.iter().find(|p| p.off_since.is_none()) {
            Some(beside) => self.add_beside(store, name, other, beside)?,
            None if other.needs_key() => return Err(DeskError::UnknownProfile),
            None => {
                let name = self.next_name(client, name)?;
                self.add_other(store, &name, other)?
            }
        };
        self.profile(&id)
    }

    /// An account in the program of `other` with the key of this one, and as it is: off the list or on it, and
    /// in the same projects.
    fn add_beside(
        &self,
        store: &Store,
        name: &str,
        other: &OtherModel,
        beside: &Profile,
    ) -> Result<String, DeskError> {
        let its = beside.other.as_ref().ok_or(DeskError::UnknownProfile)?;
        let name = self.next_name(other.check()?.client, name)?;
        let new = OtherModel {
            key: its.key,
            key_since: its.key_since,
            ..other.clone()
        };
        let all = self.db.unchecked_transaction()?;
        let without = self.without(&beside.id)?;
        let id = self.add_row(store, &name, &new)?;
        for (project, had) in self.allowed_lists()? {
            if !without.contains(&project) {
                self.allow_in(project, &had, &id)?;
            }
        }
        self.set_off(&id, beside.off_since)?;
        all.commit()?;
        Ok(id)
    }

    /// „Махни от всички“: all accounts of the place go off the list together, and come back together.
    pub fn remove_place(&self, place: &str) -> Result<(), DeskError> {
        let now = now_ms() as i64;
        let all = self.db.unchecked_transaction()?;
        let there = self.of_place(place)?;
        if there.is_empty() {
            return Err(DeskError::UnknownProfile);
        }
        for one in there.iter().filter(|p| p.off_since.is_none()) {
            self.set_off(&one.id, Some(now))?;
        }
        Ok(all.commit()?)
    }

    /// A name that nobody has, for an account that the program makes by itself.
    fn next_name(&self, client: Client, name: &str) -> Result<String, DeskError> {
        let name = name.trim();
        for number in 1..100 {
            let more = if number == 1 {
                String::new()
            } else {
                format!(" {number}")
            };
            let room = LONGEST - more.chars().count();
            let one: String = name.chars().take(room).chain(more.chars()).collect();
            match self.free_name(client, &one, None) {
                Err(
                    DeskError::AccountNameTaken { .. } | DeskError::AccountNameOffTheList { .. },
                ) => {}
                done => return done,
            }
        }
        Err(DeskError::BadAccountName)
    }

    /// Once for each account with a key that was added when it had to be ticked in each project: on in
    /// all of them. Answers with those that it turned on, for one line on the page. An account that
    /// waits for a key from another computer is not one of them.
    pub fn turn_on_everywhere(&self) -> Result<Vec<String>, DeskError> {
        let all = self.db.unchecked_transaction()?;
        let ids: Vec<String> = all
            .prepare(
                "SELECT p.id FROM profiles p JOIN other_models o ON o.profile = p.id
                 WHERE p.everywhere = 0 AND o.secret <> ?1 ORDER BY p.id",
            )?
            .query_map([NO_KEY], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        for id in &ids {
            // Where the tick was missing, a session may have come from a file with the model that the
            // file named. Only the tick held it, so now it waits for his choice.
            for project in self.without(id)? {
                all.execute(
                    "UPDATE sessions SET model = ?3 || coalesce(model,
                            (SELECT model FROM other_models WHERE profile = ?1))
                     WHERE profile = ?1 AND project_id = ?2
                       AND coalesce(model, '') NOT LIKE ?3 || '%'",
                    params![id, project, of_a_file(None)],
                )?;
            }
            all.execute("UPDATE profiles SET everywhere = 1 WHERE id = ?1", [id])?;
            self.allow_everywhere(id)?;
        }
        all.commit()?;
        Ok(ids)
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

    /// The projects that do not allow the account.
    fn without(&self, id: &str) -> Result<Vec<i64>, DeskError> {
        let all = self.allowed_lists()?.into_iter();
        let without = all.filter(|(_, list)| !read_allowed(list).iter().any(|a| a == id));
        Ok(without.map(|(project, _)| project).collect())
    }

    fn allow_everywhere(&self, id: &str) -> Result<(), DeskError> {
        for (project, had) in self.allowed_lists()? {
            self.allow_in(project, &had, id)?;
        }
        Ok(())
    }

    /// Of each project, as it is kept.
    fn allowed_lists(&self) -> Result<Vec<(i64, String)>, DeskError> {
        Ok(self
            .db
            .prepare("SELECT id, allowed FROM projects")?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<_, _>>()?)
    }

    /// Beside those that the project had.
    fn allow_in(&self, project: i64, had: &str, id: &str) -> Result<(), DeskError> {
        let had = read_allowed(had);
        let is_in = |one: &str| one == id || had.iter().any(|h| h == one);
        self.db.execute(
            "UPDATE projects SET allowed = ?2 WHERE id = ?1",
            params![project, write_allowed(&self.profiles()?, is_in)],
        )?;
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
        let other = OtherModel {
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
        // One that is in no list here: the place says which there are.
        assert_eq!(p.change_other(&id, "some-new:9b", 4, 1), Ok(()));
        let no_name = p.change_other(&id, "some new", 4, 1);
        assert_eq!(no_name, Err(DeskError::BadModelName));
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

    fn of_openrouter(key: i64) -> OtherModel {
        OtherModel {
            key,
            key_since: 100 + key.cast_unsigned(),
            ..OtherModel::at("openrouter", None, "some/model").unwrap()
        }
    }

    fn is_in(place: &Place, project: i64, id: &str) -> bool {
        place.shown(project).1.iter().any(|one| one == id)
    }

    #[test]
    fn a_connected_place_is_in_every_project_and_comes_back_as_it_was() {
        let place = Place::new();
        let p = &place.p;
        let connect = |key| {
            let made = p.connect_place(&place.store, "OpenRouter", &of_openrouter(key));
            made.unwrap()
        };
        let id = connect(4);
        let later = place.project("Втори");
        assert!(is_in(&place, place.a, &id) && is_in(&place, later, &id));

        // Taken away from one project, it stays away with a new key too.
        let without: Vec<_> = with(&[]);
        p.change(place.a, "Сайт", "", "claude-work", &without)
            .unwrap();
        assert!(!is_in(&place, place.a, &id));
        assert_eq!(connect(5), id);
        assert!(!is_in(&place, place.a, &id) && is_in(&place, later, &id));
        let now = || p.profile(&id).unwrap();
        let key = now().other.unwrap();
        assert_eq!(
            (key.key, key.key_since, key.model.as_str()),
            (5, 105, "some/model")
        );

        // From all, and back: one account, and nobody else was touched.
        p.remove_place("openrouter").unwrap();
        assert!(now().off_since.is_some());
        let off = p.account_of_place(&place.store, "OpenRouter", &of_openrouter(0));
        assert!(matches!(off, Err(DeskError::AccountOffTheList(_))));
        assert_eq!(connect(6), id);
        assert!(now().off_since.is_none() && !is_in(&place, place.a, &id));
        assert_eq!(p.profiles().unwrap().len(), 5);
        assert_eq!(p.remove_place("together"), Err(DeskError::UnknownProfile));
    }

    #[test]
    fn two_accounts_with_one_key_are_one_card_and_another_key_is_apart() {
        let place = Place::new();
        let p = &place.p;
        let claude = p.add_other(&place.store, "Ollama", &ollama()).unwrap();
        let without: Vec<_> = with(&[]);
        let later = place.project("Втори");
        p.change(place.a, "Сайт", "", "claude-work", &without)
            .unwrap();

        // The one in OpenCode is made by itself, with the key and the projects of the other.
        let cloud = |key| OtherModel {
            key,
            key_since: 9,
            ..OtherModel::at("ollama-cloud", None, "glm-5.3").unwrap()
        };
        let own = p
            .account_of_place(&place.store, "Ollama", &cloud(0))
            .unwrap();
        assert_eq!(
            (own.client, own.label.as_str()),
            (Client::OpenCode, "OpenCode · Ollama")
        );
        let key = own.other.unwrap();
        assert_eq!((key.key, key.key_since), (7, ollama().key_since));
        assert!(!is_in(&place, place.a, &own.id) && is_in(&place, later, &own.id));
        let again = p
            .account_of_place(&place.store, "Ollama", &cloud(0))
            .unwrap();
        assert_eq!(again.id, own.id);

        // A new key goes to both, and they leave and come back together.
        let key_of = |id: &str| p.profile(id).unwrap().other.unwrap().key;
        p.connect_place(&place.store, "Ollama", &cloud(8)).unwrap();
        assert_eq!((key_of(&own.id), key_of(&claude)), (8, 8));
        p.remove_place("ollama-cloud").unwrap();
        let off = |id: &str| p.profile(id).unwrap().off_since;
        assert!(off(&claude).is_some() && off(&claude) == off(&own.id));
        p.connect_place(&place.store, "Ollama", &cloud(8)).unwrap();
        assert_eq!((off(&claude), off(&own.id)), (None, None));

        // With a key of its own the one in Claude Code is nobody's business here.
        p.change_other(&claude, "glm-5.4", 7, 1).unwrap();
        p.connect_place(&place.store, "Ollama", &cloud(10)).unwrap();
        assert_eq!((key_of(&own.id), key_of(&claude)), (10, 7));
    }

    #[test]
    fn the_same_model_in_claude_code_gets_its_account_by_itself_where_that_can_be() {
        let place = Place::new();
        let p = &place.p;
        let cloud = OtherModel {
            key: 8,
            key_since: 9,
            ..OtherModel::at("ollama-cloud", None, "glm-5.3").unwrap()
        };
        let open = p.connect_place(&place.store, "Ollama", &cloud).unwrap();
        let wanted = OtherModel {
            key: 0,
            ..cloud.in_claude().unwrap()
        };
        let own = p.account_of_place(&place.store, "Ollama", &wanted).unwrap();
        assert_eq!(own.client, Client::ClaudeCode);
        assert_ne!(own.id, open);
        assert!(is_in(&place, place.a, &own.id));
        assert_eq!(own.other.unwrap().key, 8);
        // Claude Code is asked only with what Ollama has in the cloud.
        assert!(of_openrouter(4).in_claude().is_none());
        let here = OtherModel::at("ollama-here", None, "llama3.2").unwrap();
        assert!(here.in_claude().is_none());
    }

    #[test]
    fn an_account_of_a_written_address_never_gets_another_one() {
        let place = Place::new();
        let p = &place.p;
        let at = |address, key| OtherModel {
            key,
            ..OtherModel::at("other-3", Some(address), "m").unwrap()
        };
        let (a, b) = ("https://a.example/v1", "https://b.example/v1");
        let connect = |address, key| p.connect_place(&place.store, "Моят", &at(address, key));
        let id = connect(a, 4).unwrap();
        let one = p.profile(&id).unwrap();
        assert_eq!(one.provider, crate::profile::Provider::Other("Моят".into()));
        assert_eq!(one.check(), Ok(()));
        assert_eq!(connect(b, 5), Err(DeskError::UnknownService));
        assert_eq!(connect(a, 6), Ok(id.clone()));
        let other = p.profile(&id).unwrap().other.unwrap();
        assert_eq!((other.address(), other.key), (Some(a), 6));
    }

    #[test]
    fn this_computer_wants_no_key_and_one_from_a_file_is_not_of_a_place() {
        let place = Place::new();
        let p = &place.p;
        let here = OtherModel::at("ollama-here", None, "llama3.2").unwrap();
        let one = p
            .account_of_place(&place.store, "Ollama тук", &here)
            .unwrap();
        assert!(is_in(&place, place.a, &one.id) && one.check().is_ok());
        // For a place with a key nothing is made without one.
        let none = p.account_of_place(&place.store, "OpenRouter", &of_openrouter(0));
        assert_eq!(none, Err(DeskError::UnknownProfile));

        let of_file = OtherModel {
            model: of_a_file(Some("some/model")),
            ..of_openrouter(0)
        };
        p.db.execute(
            "INSERT INTO profiles (id, client, name, everywhere, made_at)
             VALUES ('opencode-9', 'opencode', 'Чужд', 0, 1)",
            [],
        )
        .unwrap();
        write_other(&p.db, "opencode-9", &of_file).unwrap();
        assert_eq!(p.of_place("openrouter"), Ok(vec![]));
        let own = p.connect_place(&place.store, "OpenRouter", &of_openrouter(4));
        assert_ne!(own.unwrap(), "opencode-9");
    }

    /// By the owner's word, 1 January 2027: what he has connected works in every project, now and later.
    #[test]
    fn a_model_of_another_maker_is_on_in_every_project_and_begins_none() {
        let place = Place::new();
        let id = place
            .p
            .add_other(&place.store, "Ollama", &ollama())
            .unwrap();
        assert_eq!(id, "claude-3");
        let later = place.project("Нов");
        for project in [place.a, later] {
            assert_eq!(place.shown(project).1, with(&[&id]));
            assert_ne!(place.shown(project).0, id);
        }
        // Taken away from one project it stays away, whatever is added and however often it is asked.
        let none = with(&[]);
        place
            .p
            .change(place.a, "Сайт", "", "claude-work", &none)
            .unwrap();
        let more = place.add(Client::ClaudeCode, "Нов", true).unwrap();
        place.p.change_other(&id, "glm-5.4", 8, 5).unwrap();
        place
            .p
            .change_other(&id, &ollama().model, 7, ollama().key_since)
            .unwrap();
        assert!(place.p.turn_on_everywhere().unwrap().is_empty());
        assert_eq!(place.shown(place.a).1, with(&[&more]));
        assert_eq!(place.shown(later).1, with(&[&id, &more]));

        let one = place.p.profile(&id).unwrap();
        assert_eq!(one.label, "Ollama");
        assert_eq!(one.other, Some(ollama()));
        assert_eq!(one.check(), Ok(()));
        assert!(place.store.profiles().join(&id).is_dir());
        assert!(place.p.profiles().unwrap().contains(&one));
        // The logins are as they were.
        assert_eq!(place.p.profile("claude-work").unwrap().other, None);
    }

    /// Of an account that he added when each project had to be ticked. Once: see T6 and T7 of
    /// `work/2027-01-01-easy-models/ways-out.md`.
    #[test]
    fn his_account_of_before_is_turned_on_once() {
        let place = Place::new();
        let id = place
            .p
            .add_other(&place.store, "Ollama", &ollama())
            .unwrap();
        let none = with(&[]);
        for project in [place.a, place.project("Втори")] {
            place
                .p
                .change(project, "Един", "", "claude-work", &none)
                .unwrap();
        }
        place
            .p
            .db
            .execute("UPDATE profiles SET everywhere = 0 WHERE id = ?1", [&id])
            .unwrap();
        assert_eq!(place.p.turn_on_everywhere().unwrap(), [&*id]);
        assert_eq!(place.shown(place.a).1, with(&[&id]));
        assert_eq!(place.shown(place.project("Нов")).1, with(&[&id]));
        place
            .p
            .change(place.a, "Един", "", "claude-work", &none)
            .unwrap();
        assert!(place.p.turn_on_everywhere().unwrap().is_empty());
        assert_eq!(place.shown(place.a).1, none);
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
