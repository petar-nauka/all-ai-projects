//! A project in one file, for a backup and for another computer: the database, the dialogs and the
//! clipboard that its pages work with. What they may do is in `panels/parcel/bridge`, and how the
//! file is made in `crates/desk-parcel`.

use crate::terminals::{Wanted, wanted};
use crate::{Answered, Desk, text};
use desk_core::paths::folder_in;
use desk_core::profile::{Client, Profile};
use desk_parcel::Parcels;
use desk_parcel_bridge::form::Project;
use desk_parcel_bridge::{
    Accounts, Dialogs, Held, Homes, Host, Listed, ParcelDesk, WindowsDialogs, Write,
};
use desk_secrets_bridge::ClipboardHere;
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::AppHandle;

/// In the data of a trial, what the dialogs of Windows answer, a path on each line and the next
/// one first; an empty line closes the dialog. Without this file the dialogs are the real ones.
const DIALOGS: &str = "dialogs.txt";
/// In the data of a trial, as that of the page „Тайни“: whether something is copied, never what.
const COPIED: &str = "copied-password.txt";

/// Made on the thread of the window: its desktop says which clipboard it may have.
pub fn desk(app: &AppHandle, root: &Path, desk: Arc<Desk>) -> ParcelDesk {
    let dialogs = Asked {
        played: desk.trial.then(|| root.join(DIALOGS)),
        real: WindowsDialogs::over(app.clone(), "main"),
    };
    let data = root.to_owned();
    let computer = std::env::var("COMPUTERNAME").unwrap_or_default();
    ParcelDesk::new(
        move || Parcels::new(&data, &computer, env!("CARGO_PKG_VERSION")),
        Here(desk),
        dialogs,
        ClipboardHere::new(root.join(COPIED)),
    )
}

/// Whether a file comes now into the project of this place, or its files go back: then nothing starts in it.
pub fn comes_into(desk: &Desk, place: &str) -> bool {
    why_not(desk, place).is_some()
}

/// The words of it for the page.
pub fn why_not(desk: &Desk, place: &str) -> Option<&'static str> {
    let project = match wanted(place) {
        Some(Wanted::Plain { project }) => Some(project),
        Some(Wanted::Session(id) | Wanted::Login(id)) => {
            desk.database().ok().and_then(|p| p.project_of(id).ok())
        }
        None => None,
    };
    desk.quiet.why_not(project?).map(|why| why.words())
}

pub(crate) struct Here(pub(crate) Arc<Desk>);

impl Host for Here {
    fn projects(&self) -> Answered<Vec<Listed>> {
        let all = self.0.projects()?.arrangement().map_err(text)?.projects;
        let listed = |p: desk_core::projects::Project| Listed {
            number: p.id,
            name: p.name,
            folder: p.folder.into(),
        };
        Ok(all.into_iter().map(listed).collect())
    }

    fn rows(&self, project: i64) -> Answered<Project<i64>> {
        self.0.projects()?.parcel_rows(project).map_err(text)
    }

    fn accounts(&self) -> Answered<Accounts> {
        let projects = self.0.projects()?;
        let confirmed = projects.accounts().map_err(text)?;
        let confirmed = confirmed
            .into_iter()
            .filter_map(|a| Some((a.profile, a.confirmed?)));
        let (confirmed, emails): (BTreeSet<_>, Vec<_>) = confirmed
            .map(|(profile, face)| (profile, face.email))
            .unzip();
        let on_the_list = projects.profiles().map_err(text)?.into_iter();
        let on_the_list = on_the_list.filter(|p| p.off_since.is_none()).map(|p| p.id);
        Ok(Accounts {
            known: projects.parcel_accounts().map_err(text)?,
            offered: on_the_list.filter(|id| confirmed.contains(id)).collect(),
            emails: emails.into_iter().flatten().collect(),
        })
    }

    fn keeps_texts(&self) -> bool {
        self.0.keeps.now()
    }

    fn homes(&self) -> Answered<Homes> {
        let profiles = self.0.projects()?.profiles().map_err(text)?.into_iter();
        let folders = self.0.launcher.store.profiles();
        // Only where they are: nothing in them is read here.
        let home = |p: Profile| Some((p.id, folder_in(&folders, &p.settings_folder).ok()?));
        let claude = profiles.filter(|p| p.client == Client::ClaudeCode);
        Ok(claude.filter_map(home).collect())
    }

    fn running(&self, project: i64) -> Option<String> {
        let places = self.0.quiet.running();
        places.iter().find_map(|place| self.name_in(project, place))
    }

    fn hold(&self, project: i64) -> Held {
        Box::new(self.0.quiet.comes_into(project))
    }

    fn find(&self, folder: &Path) -> Answered<Option<(i64, Vec<i64>)>> {
        self.0.projects()?.parcel_find(folder).map_err(text)
    }

    fn write(&self, what: &Write) -> Answered<(i64, Vec<i64>)> {
        let store = &self.0.launcher.store;
        self.0.change(|projects| projects.parcel_write(store, what))
    }
}

impl Here {
    /// What the user calls this place, when it is of this project.
    pub(crate) fn name_in(&self, project: i64, place: &str) -> Option<String> {
        let all = self.0.database().ok()?.arrangement().ok()?.projects;
        let one = all.into_iter().find(|p| p.id == project)?;
        match wanted(place)? {
            Wanted::Session(id) | Wanted::Login(id) => {
                let mut sessions = one.sessions.sessions.into_iter();
                sessions.find(|s| s.id == id).map(|s| s.name)
            }
            Wanted::Plain { project: of } if of == project => {
                let number = place.rsplit('-').next()?.parse::<u32>().ok()?;
                let named = one.left.plain.into_iter().find(|t| t.number == number);
                Some(named.map_or_else(
                    || desk_words::text("Терминал", "Terminal").into(),
                    |t| t.name,
                ))
            }
            Wanted::Plain { .. } => None,
        }
    }
}

struct Asked {
    played: Option<PathBuf>,
    real: WindowsDialogs<tauri::Wry>,
}

impl Asked {
    /// What the script of a trial answers. Nothing: there is no script, and the user is asked.
    fn answer(&self) -> Option<Option<PathBuf>> {
        next_answer(self.played.as_deref()?)
    }
}

/// Takes the first line out of the file.
fn next_answer(file: &Path) -> Option<Option<PathBuf>> {
    let all = fs::read_to_string(file).ok()?;
    let (first, rest) = all.split_once('\n').unwrap_or((&all, ""));
    fs::write(file, rest).ok()?;
    let first = first.trim_end_matches('\r');
    Some((!first.is_empty()).then(|| first.into()))
}

impl Dialogs for Asked {
    fn place(&self, name: &str) -> Option<PathBuf> {
        // The script says the folder; the name is the one that was offered.
        match self.answer() {
            Some(folder) => folder.map(|folder| folder.join(name)),
            None => self.real.place(name),
        }
    }

    fn file(&self) -> Option<PathBuf> {
        self.answer().unwrap_or_else(|| self.real.file())
    }

    fn folder(&self) -> Option<PathBuf> {
        self.answer().unwrap_or_else(|| self.real.folder())
    }

    fn show(&self, path: &Path) -> io::Result<()> {
        match &self.played {
            Some(played) if played.exists() => {
                let links = played.with_file_name(crate::files::LINKS);
                crate::files::open_link(&path.display().to_string(), Some(&links))
            }
            _ => self.real.show(path),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::terminals::{came, who_approves};
    use desk_changes_bridge::Unseen;
    use desk_claude_talk::Who;
    use desk_core::accounts::Heard;
    use desk_core::error::DeskError;
    use desk_core::launch::Launcher;
    use desk_core::profile::four_logins;
    use desk_core::programs::find;
    use desk_core::projects::{Left, PlainTab, Projects};
    use desk_core::sessions::ToStart;
    use desk_core::start::{Conversation, Way};
    use desk_core::store::Store;
    use desk_parcel_bridge::form::Account;
    use desk_parcel_bridge::{Change, Told};
    use std::sync::Mutex;

    const ANA: &str = r#"{"account":{"type":"chatgpt","email":"ana@example.com","planType":"business"},"requiresOpenaiAuth":true}"#;
    const BORIS: &str = r#"{"account":{"type":"chatgpt","email":"boris@example.com","planType":"business"},"requiresOpenaiAuth":true}"#;

    pub struct Place {
        pub all: tempfile::TempDir,
        pub here: Here,
        pub project: i64,
        /// One of Codex.
        pub session: i64,
    }

    fn desk_with(all: &Path, projects: Result<Projects, DeskError>) -> Desk {
        let root = all.join("data");
        let picture = crate::picture::Picture::for_tests(&root);
        Desk {
            own_opencode: Default::default(),
            tasks: crate::tasks::Work::open(&root, picture.shown()),
            tables: crate::tables::Tables::open(&root),
            ideas: desk_ideas::Ideas::new(&root),
            boards: crate::board::Boards::new(&root),
            harness: desk_harness::Offers::new(&root),
            days: crate::day::Days::new(&root),
            project_versions: crate::versions::Work::new(&root, &root),
            picture,
            projects: projects.map(Mutex::new),
            launcher: Launcher {
                store: Store { root },
                programs: all.join("programs"),
            },
            trial: true,
            accounts: Default::default(),
            look: Default::default(),
            keeps: crate::kept::Keeps::new(true),
            changes: crate::ChangesDesk::new(crate::Git::here()),
            limits: Default::default(),
            quiet: Default::default(),
            loads: Default::default(),
            secret_uses: Default::default(),
            went: Default::default(),
            other_models: Default::default(),
            model_places: Default::default(),
            versions: Default::default(),
        }
    }

    /// The program is a file that nobody runs.
    pub fn place() -> Place {
        let all = tempfile::tempdir().unwrap();
        for name in ["data", "programs", "магазин", "нов"] {
            fs::create_dir(all.path().join(name)).unwrap();
        }
        let programs = all.path().join("programs");
        fs::write(programs.join("codex.exe"), "never run").unwrap();
        let root = all.path().join("data");
        Store { root: root.clone() }
            .prepare(&four_logins())
            .unwrap();
        let mut projects = Projects::open(&root).unwrap();
        let project = projects.add(&all.path().join("магазин")).unwrap();
        let codex = find(Client::Codex, programs.as_os_str()).unwrap();
        let made = projects.add_session(project, "codex-work", Way::Terminal, &codex);
        let session = made.unwrap().chosen.unwrap();
        projects.rename_session(session, "Преглед").unwrap();
        let here = Here(Arc::new(desk_with(all.path(), Ok(projects))));
        Place {
            all,
            here,
            project,
            session,
        }
    }

    #[test]
    fn a_session_may_get_a_confirmed_account_of_the_list_and_every_email_is_known() {
        let p = place();
        {
            let projects = p.here.0.projects().unwrap();
            let ana = Heard::codex(ANA).now;
            projects.confirm("codex-work", &ana, 1).unwrap();
            let boris = Heard::codex(BORIS).now;
            projects.confirm("codex-personal", &boris, 2).unwrap();
            projects.take_off("codex-personal").unwrap();
        }
        let accounts = p.here.accounts().unwrap();
        assert_eq!(accounts.known.len(), 4, "also the one off the list");
        assert_eq!(accounts.offered, ["codex-work"]);
        let mut emails = accounts.emails;
        emails.sort();
        assert_eq!(emails, ["ana@example.com", "boris@example.com"]);
    }

    #[test]
    fn what_runs_in_a_project_is_called_as_the_user_calls_it() {
        let p = place();
        let left = Left {
            plain: vec![PlainTab {
                number: 2,
                name: "сървър".into(),
            }],
            ..Left::default()
        };
        p.here
            .0
            .projects()
            .unwrap()
            .set_left(p.project, &left)
            .unwrap();
        let quiet = &p.here.0.quiet;
        assert_eq!(p.here.running(p.project), None);
        for (place, name) in [
            (format!("session-{}", p.session), Some("Преглед")),
            (format!("login-{}", p.session), Some("Преглед")),
            (format!("terminal-{}-2", p.project), Some("сървър")),
            (format!("terminal-{}-3", p.project), Some("Терминал")),
            (format!("terminal-{}-2", p.project + 1), None),
            ("session-99".into(), None),
        ] {
            let _runs = quiet.runs(&place);
            assert_eq!(p.here.running(p.project).as_deref(), name, "{place}");
            assert_eq!(p.here.running(p.project + 7), None, "{place}");
        }
        assert_eq!(p.here.running(p.project), None, "all have ended");
        // Something of another project was started first.
        let _runs =
            ["session-99", &format!("session-{}", p.session)].map(|place| quiet.runs(place));
        assert_eq!(p.here.running(p.project).as_deref(), Some("Преглед"));
    }

    /// Whoever made the file may have let Claude Code approve by itself, and set something for later.
    #[test]
    fn a_conversation_whose_record_came_asks_the_person_in_a_terminal() {
        const NUMBER: &str = "0f8b3c1a-1d2e-4a5b-8c7d-9e0f1a2b3c4d";
        let p = place();
        let desk = &p.here.0;
        let mut what = ToStart {
            profile: four_logins()
                .into_iter()
                .find(|p| p.client == Client::ClaudeCode)
                .unwrap(),
            folder: p.all.path().join("магазин"),
            way: Way::Terminal,
            conversation: Conversation::Return(NUMBER.into()),
        };
        let mut stand = |conversation: Conversation| {
            what.conversation = conversation;
            (
                who_approves(desk, &what, p.session),
                came(desk, &what.conversation),
            )
        };
        let it = Conversation::Return(NUMBER.into());
        assert_eq!(stand(it.clone()), (None, None), "one of this computer");
        let list = desk.launcher.store.root.join("carried/came.json");
        fs::create_dir_all(list.parent().unwrap()).unwrap();
        fs::write(
            &list,
            format!(r#"{{"lost":false,"all":{{"{NUMBER}":"new"}}}}"#),
        )
        .unwrap();
        assert_eq!(stand(it.clone()), (Some(Who::Person), Some(false)));
        // After it was heard here only what was scheduled may work again.
        desk_parcel::came_and_started(&desk.launcher.store.root, NUMBER).unwrap();
        assert_eq!(stand(it.clone()), (Some(Who::Person), Some(true)));
        // What he chose himself in „Разговор“ holds.
        desk.went
            .goes(p.session, Some((Some(NUMBER.into()), Who::Claude)));
        assert_eq!(stand(it.clone()), (Some(Who::Claude), Some(true)));
        desk.went.goes(p.session, None);
        // Another one, and one that begins, are his own. The list of Claude Code may offer any.
        let other = "11111111-2222-4333-8444-555555555555";
        assert_eq!(stand(Conversation::Return(other.into())), (None, None));
        assert_eq!(stand(Conversation::New), (None, None));
        assert_eq!(stand(Conversation::Choose), (Some(Who::Person), Some(true)));
        // A list that is damaged is no reason to let it.
        fs::write(&list, "{").unwrap();
        for one in [it, Conversation::Choose] {
            assert_eq!(stand(one), (Some(Who::Person), Some(false)));
        }
        assert_eq!(stand(Conversation::New), (None, None));
    }

    #[test]
    fn nothing_starts_in_a_project_that_a_file_comes_into() {
        let p = place();
        let desk = &p.here.0;
        let places = [
            format!("session-{}", p.session),
            format!("login-{}", p.session),
            format!("terminal-{}-1", p.project),
        ];
        let comes = || places.each_ref().map(|place| comes_into(desk, place));
        assert_eq!(comes(), [false; 3]);
        assert!(crate::terminals::plain(desk, p.project).is_ok());
        let held = p.here.hold(p.project);
        assert_eq!(comes(), [true; 3]);
        assert!(!comes_into(desk, "session-99"));
        assert!(!comes_into(desk, &format!("terminal-{}-1", p.project + 1)));
        assert_eq!(
            crate::terminals::plain(desk, p.project).err().as_deref(),
            Some(crate::quiet::comes())
        );
        assert!(crate::terminals::start(desk, &places[2]).is_none());
        drop(held);
        assert_eq!(comes(), [false; 3]);
        assert!(crate::terminals::start(desk, &places[2]).is_some());
    }

    #[test]
    fn a_project_that_comes_in_is_in_the_list_with_its_folder() {
        let p = place();
        let folder = p.all.path().join("нов");
        let account = Account {
            program: "Codex".into(),
            name: "Работен".into(),
            other: None,
        };
        let mut new = p.here.rows(p.project).unwrap();
        let known = p.here.accounts().unwrap().known;
        let work = known.iter().find(|k| k.id == "codex-work").unwrap();
        assert_ne!(
            work.account, account,
            "the name of the file, and not of here"
        );
        (new.name, new.account) = ("Нов".into(), account.clone());
        (new.allowed, new.sessions, new.left) = (vec![account.clone()], vec![], None);
        let numbered = Project {
            name: new.name,
            group: new.group,
            folder: new.folder,
            account: new.account,
            allowed: new.allowed,
            panels: new.panels,
            left: None,
            open: None,
            sessions: vec![],
        };
        assert_eq!(p.here.find(&folder), Ok(None));
        let written = p.here.write(&Write {
            folder: folder.clone(),
            accounts: vec![(account, Some("codex-work".into()))],
            project: Change::New(numbered),
        });
        let (number, _) = written.unwrap();
        assert_eq!(p.here.find(&folder), Ok(Some((number, vec![]))));
        let listed = p.here.projects().unwrap();
        let names: Vec<_> = listed
            .iter()
            .map(|l| (l.name.as_str(), &l.folder))
            .collect();
        assert!(names.contains(&("Нов", &folder)), "{names:?}");
        // And the rest of the window hears of it.
        let seen = p.here.0.changes.look("a page", number);
        let unknown = matches!(&seen, Err(Unseen::Refused { why }) if why.contains("не е отворен"));
        assert!(!unknown, "{seen:?}");
    }

    struct NoDialogs;
    impl Dialogs for NoDialogs {
        fn place(&self, _: &str) -> Option<PathBuf> {
            None
        }
        fn file(&self) -> Option<PathBuf> {
            None
        }
        fn folder(&self) -> Option<PathBuf> {
            None
        }
        fn show(&self, _: &Path) -> io::Result<()> {
            Ok(())
        }
    }

    /// The page of the start asks before anything is shown, and has to let the window say why.
    #[test]
    fn without_a_database_the_start_goes_on_and_a_saving_says_why_not() {
        let all = tempfile::tempdir().unwrap();
        let root = all.path().join("data");
        fs::create_dir(&root).unwrap();
        let why = DeskError::NewerDatabase;
        let desk = Arc::new(desk_with(all.path(), Err(why.clone())));
        let data = root.clone();
        let parcels = ParcelDesk::new(
            move || Parcels::new(&data, "ПЪРВИ", "0.0.0"),
            Here(desk),
            NoDialogs,
            ClipboardHere::new(root.join(COPIED)),
        );
        assert_eq!(parcels.resumed(), Told::Nothing);
        let refused = parcels.count(1, &mut |_| ()).unwrap_err();
        assert_eq!(refused.words, why.to_string());
    }

    #[test]
    fn a_script_answers_the_dialogs_in_their_order() {
        let all = tempfile::tempdir().unwrap();
        let file = all.path().join(DIALOGS);
        assert_eq!(next_answer(&file), None, "no script");
        fs::write(&file, "C:\\флашка\r\n\nC:\\друга").unwrap();
        assert_eq!(next_answer(&file), Some(Some(r"C:\флашка".into())));
        assert_eq!(next_answer(&file), Some(None), "he closes it");
        assert_eq!(next_answer(&file), Some(Some(r"C:\друга".into())));
        assert_eq!(next_answer(&file), Some(None), "a script that has ended");
    }
}
