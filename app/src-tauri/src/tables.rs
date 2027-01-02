//! The shared tables: what the window tells the one `TableDesk`, and when, and where it keeps
//! what the user has typed at a table and not put on it yet. What a table is and who may get a turn
//! is decided in the library `desk-table`. No text goes to a session from here.

use crate::{Answered, Desk, text};
use desk_core::profile::{Client, Profile, Provider};
use desk_core::projects::Arrangement;
use desk_core::start::Way;
use desk_table_bridge::{Project, Session, TableDesk, Trouble};
use desk_words::say;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// In the data folder of the program.
const FOLDER: &str = "tables";
/// The ends of the file for a project: as it is, while it is written, and when it was no use.
const ENDS: [&str; 3] = ["json", "new", "damaged"];

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Here {
    desk: TableDesk,
    /// The projects and the sessions as they are now.
    now: Mutex<(Vec<Project>, Vec<Session>)>,
    /// The projects as they were told last: telling them opens the folder of each.
    told: Mutex<Vec<Project>>,
}

impl Here {
    /// The disk of a project can keep this waiting. One at a time, and each takes what is newest.
    fn tell(&self, again: bool) {
        let mut told = lock(&self.told);
        let (projects, sessions) = lock(&self.now).clone();
        if again || *told != projects {
            self.desk.set_projects(projects.clone());
            *told = projects;
        }
        self.desk.set_sessions(sessions);
    }

    fn knows(&self, project: i64) -> bool {
        let seen = self.desk.with(|tables| tables.list(project).map(drop));
        !matches!(seen, Err(Trouble { kind, .. }) if kind == "noProject")
    }
}

/// Where he was in a project, and what he has typed there and not put on a table.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Page {
    file: Option<String>,
    /// The question that several were asked, when one is open.
    #[serde(default)]
    asked: Option<u64>,
    making: bool,
    /// A new question is for independent opinions.
    #[serde(default)]
    alone: bool,
    /// The models that are to be asked.
    #[serde(default)]
    models: Vec<String>,
    chosen: Vec<i64>,
    question: String,
    line: String,
}

impl Page {
    /// Without a word of his.
    fn place_alone(self) -> Self {
        Self {
            file: self.file,
            asked: self.asked,
            ..Self::default()
        }
    }
}

pub struct Tables {
    /// When the tables cannot be opened, the window still can, and says why.
    here: Result<Arc<Here>, String>,
    folder: PathBuf,
    /// Wakes the thread that tells.
    changed: Sender<()>,
    /// Held from the question whether texts are kept until the file is written, and while the
    /// files are removed.
    pages: Mutex<()>,
}

impl Tables {
    /// `root` is the folder of the data.
    pub fn open(root: &Path) -> Self {
        let folder = root.join(FOLDER);
        let (changed, heard) = channel();
        // Until he writes a name in the form of a new table, and only where no table has one.
        let first = desk_words::text("Потребителят", "The user");
        let here = match TableDesk::open(&folder, first) {
            Ok(desk) => Ok(Arc::new(Here {
                desk,
                now: Mutex::default(),
                told: Mutex::default(),
            })),
            Err(e) => Err(say!(
                "Масите не можаха да се отворят. Другото работи. Данните им са в „{}“ ({e}).",
                "The tables could not be opened. Everything else works. Their data is in “{}” ({e}).",
                folder.display()
            )),
        };
        if let Ok(here) = &here {
            let here = Arc::clone(here);
            // Whoever changes a project holds the database, and may not wait for the disk of
            // another project.
            std::thread::spawn(move || {
                while heard.recv().is_ok() {
                    while heard.try_recv().is_ok() {}
                    here.tell(false);
                }
            });
        }
        Self {
            here,
            folder,
            changed,
            pages: Mutex::default(),
        }
    }

    /// For the plugin that serves the page.
    pub fn desk(&self) -> Option<TableDesk> {
        self.here.as_ref().ok().map(|here| here.desk.clone())
    }

    /// The projects and the sessions as they are now, at the start and after each change. Waits
    /// for no disk.
    pub fn renew(&self, now: &Arrangement, profiles: &[Profile]) {
        let Ok(here) = &self.here else { return };
        let projects = now.projects.iter().map(|one| Project {
            number: one.id,
            folder: one.folder.clone().into(),
        });
        *lock(&here.now) = (projects.collect(), told(now, profiles));
        // It is gone only together with this.
        let _ = self.changed.send(());
    }

    /// Before the page of a project is shown. Its folder may have come back since it was told.
    fn ready(&self, project: i64) -> Answered<()> {
        let here = self.here.as_ref().map_err(Clone::clone)?;
        if !here.knows(project) {
            here.tell(true);
            if !here.knows(project) {
                return Err(desk_words::text(
                    "Папката на проекта не може да се отвори, а масите му са в нея.",
                    "The project folder cannot be opened, and its tables are in it.",
                )
                .into());
            }
        }
        Ok(())
    }

    fn file(&self, project: i64, end: &str) -> PathBuf {
        self.folder.join(format!("page-{project}.{end}"))
    }

    fn page(&self, project: i64) -> Answered<Option<Page>> {
        let _one = lock(&self.pages);
        let file = self.file(project, ENDS[0]);
        let bytes = match fs::read(&file) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            read => read.map_err(|e| e.to_string())?,
        };
        serde_json::from_slice(&bytes).map(Some).map_err(|_| {
            // Else it would stand in the way of all that he types from now on.
            let aside = self.file(project, ENDS[2]);
            match fs::rename(&file, &aside) {
                Ok(()) => say!(
                    "Файлът е повреден и стои в „{}“.",
                    "The file is damaged and is in “{}”.",
                    aside.display()
                ),
                Err(e) => say!(
                    "Файлът „{}“ е повреден ({e}).",
                    "The file “{}” is damaged ({e}).",
                    file.display()
                ),
            }
        })
    }

    /// In one step: after a crash the file is the old one or the new one.
    fn write(&self, project: i64, page: &Page) -> io::Result<()> {
        let new = self.file(project, ENDS[1]);
        let mut out = File::create(&new)?;
        out.write_all(&serde_json::to_vec(page)?)?;
        out.sync_all()?;
        drop(out);
        fs::rename(&new, self.file(project, ENDS[0]))
    }

    fn drop_file(&self, project: i64, end: &str) -> io::Result<()> {
        match fs::remove_file(self.file(project, end)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    /// Whether the independent opinions are written on the disk, by his choice for all texts. „No“ takes from it
    /// what is there; in memory they stay until the program ends. Answers with the folder when something is left.
    pub fn keep_opinions(&self, keep: bool) -> Result<(), PathBuf> {
        let Ok(here) = &self.here else { return Ok(()) };
        here.desk
            .with(|tables| tables.keep_opinions(keep))
            .map_err(|_| self.folder.clone())
    }

    /// He no longer wants texts to be kept: which table was open stays, what he typed goes.
    /// Answers with the folder when something is left.
    pub fn forget_texts(&self) -> Result<(), PathBuf> {
        let _one = lock(&self.pages);
        let work = || {
            for entry in fs::read_dir(&self.folder)? {
                let name = entry?.file_name().into_string().unwrap_or_default();
                let parts = name.strip_prefix("page-").and_then(|n| n.split_once('.'));
                let Some((Ok(project), end)) = parts.map(|(n, end)| (n.parse(), end)) else {
                    continue;
                };
                let read = fs::read(self.folder.join(&name)).ok();
                let page = read.and_then(|bytes| serde_json::from_slice::<Page>(&bytes).ok());
                match page {
                    Some(page) if end == ENDS[0] => self.write(project, &page.place_alone())?,
                    _ => self.drop_file(project, end)?,
                }
            }
            Ok(())
        };
        match work() {
            Err(e) if io::Error::kind(&e) != io::ErrorKind::NotFound => Err(self.folder.clone()),
            _ => Ok(()),
        }
    }

    /// The project was removed from the program. The files of its tables are in its own folder,
    /// and stay there. Answers with the folder when something of ours is left.
    pub fn forget(&self, project: i64) -> Result<(), PathBuf> {
        let _one = lock(&self.pages);
        let files = ENDS.map(|end| self.drop_file(project, end));
        let known = self.here.as_ref().map(|h| h.desk.forget_project(project));
        let gone = files.iter().all(Result::is_ok) && !matches!(known, Ok(Err(_)));
        gone.then_some(()).ok_or_else(|| self.folder.clone())
    }
}

/// Whose model answers in a session of this account. Never guessed from the program: Claude Code
/// can work with the model of another. Who is not known counts as another maker.
fn maker(profile: &Profile) -> Option<String> {
    // One that does not hold together is not believed.
    profile.check().ok()?;
    Some(match &profile.provider {
        Provider::Anthropic => "Anthropic".into(),
        Provider::OpenAi => "OpenAI".into(),
        Provider::Other(name) => name.clone(),
    })
}

/// The sessions that are not closed.
fn told(now: &Arrangement, profiles: &[Profile]) -> Vec<Session> {
    let all = now.projects.iter().flat_map(|project| {
        let open = project.sessions.sessions.iter().filter(|s| !s.closed);
        // The file of a table lies in the project: one that works in a copy has another.
        let open = open.filter(|s| s.copy.is_none());
        let known = open.map(|s| (s, profiles.iter().find(|p| p.id == s.profile)));
        // OpenCode takes no part yet: nothing of a table is given to it.
        let known = known.filter(|(_, p)| p.is_none_or(|p| p.client != Client::OpenCode));
        known.map(|(s, profile)| {
            Session {
                number: s.id,
                project: project.id,
                name: Some(s.name.clone()),
                program: s.program.clone(),
                // It is written into the file of the table: never an email.
                account: profile.map_or(&s.profile, |p| &p.name).clone(),
                maker: profile.and_then(maker),
                // Nothing is set in Codex about what it may write, and it asks before each change.
                // As a conversation it answers there, and he puts the answer on the table.
                writes: !(s.way == Way::Conversation
                    && profile.is_some_and(|p| p.client == Client::Codex)),
            }
        })
    });
    all.collect()
}

fn keep(desk: &Desk, project: i64, page: Page) -> Answered<()> {
    let _one = lock(&desk.tables.pages);
    // A late one of a project that was removed is not written.
    desk.projects()?.folder(project).map_err(text)?;
    let page = if desk.keeps.now() {
        page
    } else {
        page.place_alone()
    };
    desk.tables.write(project, &page).map_err(|e| e.to_string())
}

type Held<'a> = tauri::State<'a, Arc<Desk>>;

/// Why the project can have no page with tables, if it cannot.
#[tauri::command(async)]
pub fn tables_ready(desk: Held<'_>, project: i64) -> Answered<()> {
    desk.tables.ready(project)
}

#[tauri::command(async)]
pub fn table_page(desk: Held<'_>, project: i64) -> Answered<Option<Page>> {
    desk.tables.page(project)
}

#[tauri::command(async)]
pub fn keep_table_page(desk: Held<'_>, project: i64, page: Page) -> Answered<()> {
    keep(&desk, project, page)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use desk_core::profile::{SignIn, four_logins};
    use desk_core::programs::find;
    use desk_core::projects::Projects;

    struct Place {
        _all: tempfile::TempDir,
        root: PathBuf,
        folder: PathBuf,
        programs: PathBuf,
        projects: Projects,
        project: i64,
    }

    fn place() -> Place {
        let all = tempfile::tempdir().unwrap();
        let [root, programs, folder] = ["данни", "programs", "Магазин"].map(|n| all.path().join(n));
        for new in [&root, &programs, &folder] {
            fs::create_dir(new).unwrap();
        }
        for name in ["claude.exe", "codex.exe"] {
            fs::write(programs.join(name), "never run").unwrap();
        }
        let projects = Projects::open(&root).unwrap();
        let project = projects.add(&folder).unwrap();
        Place {
            _all: all,
            root,
            folder,
            programs,
            projects,
            project,
        }
    }

    impl Place {
        fn add(&mut self, profile: &str, way: Way) -> i64 {
            let client = four_logins()
                .into_iter()
                .find(|p| p.id == profile)
                .unwrap()
                .client;
            let installed = find(client, self.programs.as_os_str()).unwrap();
            let all = self
                .projects
                .add_session(self.project, profile, way, &installed);
            all.unwrap().chosen.unwrap()
        }

        fn told(&self, profiles: &[Profile]) -> Vec<Session> {
            told(&self.projects.arrangement().unwrap(), profiles)
        }

        /// As after a change, and when the thread has done its work.
        fn renew(&self, tables: &Tables) {
            tables.renew(&self.projects.arrangement().unwrap(), &four_logins());
            tables.here.as_ref().ok().unwrap().tell(false);
        }
    }

    pub(crate) fn typed() -> Page {
        Page {
            file: Some("2026-12-30-0410.md".into()),
            asked: Some(7),
            making: true,
            alone: true,
            models: vec!["mimo-v2.6-flash".into()],
            chosen: vec![3, 1],
            question: "тайна".into(),
            line: "тайна".into(),
        }
    }

    pub(crate) fn kept(desk: &Desk, project: i64) -> Answered<Option<Page>> {
        desk.tables.page(project)
    }

    pub(crate) fn keeps(desk: &Desk, project: i64, page: Page) -> Answered<()> {
        keep(desk, project, page)
    }

    pub(crate) fn alone() -> Page {
        typed().place_alone()
    }

    #[test]
    fn a_seat_has_the_account_by_its_name_and_the_maker_that_the_window_knows() {
        let mut p = place();
        let mut ids = vec![];
        for (profile, way) in [
            ("claude-work", Way::Terminal),
            ("claude-personal", Way::Conversation),
            ("codex-personal", Way::Terminal),
            ("codex-work", Way::Conversation),
        ] {
            ids.push(p.add(profile, way));
        }
        let seen: Vec<_> = p.told(&four_logins()).into_iter().collect();
        let of = |s: &Session| {
            (
                s.number,
                s.program.clone(),
                s.account.clone(),
                s.maker.clone().unwrap(),
                s.writes,
            )
        };
        let row = |id, program: &str, account: &str, maker: &str, writes| {
            (id, program.into(), account.into(), maker.into(), writes)
        };
        assert_eq!(
            seen.iter().map(of).collect::<Vec<_>>(),
            [
                row(ids[0], "Claude Code", "Служебен", "Anthropic", true),
                row(ids[1], "Claude Code", "Личен", "Anthropic", true),
                row(ids[2], "Codex", "Личен", "OpenAI", true),
                row(ids[3], "Codex", "Служебен", "OpenAI", false),
            ]
        );
    }

    #[test]
    fn a_maker_is_not_guessed_from_the_program() {
        let mut p = place();
        p.add("claude-work", Way::Terminal);
        let mut profiles = four_logins();
        let work = profiles.iter().position(|p| p.id == "claude-work").unwrap();
        profiles[work].provider = Provider::Other("Somebody".into());
        assert_eq!(p.told(&profiles)[0].maker, None);
        profiles[work].provider = Provider::Anthropic;
        profiles[work].sign_in = SignIn::Key;
        assert_eq!(p.told(&profiles)[0].maker, None, "Claude Code elsewhere");
        assert_eq!(p.told(&[])[0].maker, None, "an account that nobody knows");
    }

    #[test]
    fn the_table_hears_of_a_new_session_of_another_way_and_of_a_closed_one() {
        let mut p = place();
        let tables = Tables::open(&p.root);
        let one = p.add("codex-work", Way::Conversation);
        p.renew(&tables);
        let desk = tables.desk().unwrap();
        let project = p.project;
        let seen = || {
            let all = desk.with(|t| {
                let all = t.sessions(project).into_iter();
                Ok(all.map(|s| (s.number, s.writes)).collect::<Vec<_>>())
            });
            all.unwrap()
        };
        assert_eq!(seen(), [(one, false)]);
        p.projects.set_way(one, Way::Terminal).unwrap();
        p.renew(&tables);
        assert_eq!(seen(), [(one, true)]);
        p.projects.close_session(one).unwrap();
        p.renew(&tables);
        assert_eq!(seen(), []);
    }

    #[test]
    fn a_folder_that_was_away_is_there_when_the_page_is_opened_again() {
        let p = place();
        let away = p.folder.with_file_name("далече");
        fs::rename(&p.folder, &away).unwrap();
        let tables = Tables::open(&p.root);
        p.renew(&tables);
        assert!(tables.ready(p.project).unwrap_err().contains("Папката"));
        fs::rename(&away, &p.folder).unwrap();
        assert_eq!(tables.ready(p.project), Ok(()));
    }

    #[test]
    fn tables_that_do_not_open_say_why_and_stop_nothing_else() {
        let p = place();
        fs::write(p.root.join(FOLDER), "a file where the folder must be").unwrap();
        let tables = Tables::open(&p.root);
        assert!(tables.desk().is_none());
        tables.renew(&p.projects.arrangement().unwrap(), &four_logins());
        assert!(tables.ready(p.project).unwrap_err().contains("Масите"));
        assert!(tables.forget(p.project).is_ok(), "there is nothing of it");
        assert!(tables.forget_texts().is_err(), "it cannot be looked at");
    }

    #[test]
    fn a_page_that_cannot_be_read_is_put_aside_once() {
        let p = place();
        let tables = Tables::open(&p.root);
        assert_eq!(tables.page(p.project), Ok(None));
        fs::write(tables.file(p.project, "json"), "{\"file\":").unwrap();
        assert!(tables.page(p.project).unwrap_err().contains("повреден"));
        assert_eq!(tables.page(p.project), Ok(None));
        assert!(tables.file(p.project, "damaged").exists());
        tables.forget_texts().unwrap();
        assert!(
            !tables.file(p.project, "damaged").exists(),
            "it may hold his words"
        );
    }
}
