//! Where the panels keep what a session showed, so that it is there after the closing, and the
//! pictures that were pasted into a terminal. All of it lies in the data folder of the program,
//! one folder for each project, and never in the folder of a project. What is in the files is
//! the matter of the panels: nothing here reads it, and no text here holds any of it.

use crate::terminals::{Wanted, wanted};
use crate::{Answered, Desk, text};
use desk_conversation::Keep;
use desk_core::error::DeskError;
use desk_core::profile::Client;
use desk_core::projects::Left;
use desk_core::start::Way;
use desk_core::store::Store;
use desk_words::say;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::State;

/// Whether the user wants the texts to be kept, as the database says it. Asked at each writing.
pub struct Keeps(AtomicBool);

impl Keeps {
    pub fn new(keeps: bool) -> Self {
        Self(AtomicBool::new(keeps))
    }

    pub(crate) fn now(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

/// The project of a place that is a session or a plain terminal, while it is there.
fn project_of(desk: &Desk, place: &str) -> Option<i64> {
    let projects = desk.projects().ok()?;
    match wanted(place)? {
        Wanted::Session(id) => projects.project_of(id).ok(),
        Wanted::Plain { project } => projects.folder(project).ok().map(|_| project),
        // What a client shows at a login is nobody's session.
        Wanted::Login(_) => None,
    }
}

/// The folder for the text of a terminal; nothing when it is not kept.
pub fn terminal(desk: &Desk, place: &str) -> Option<PathBuf> {
    if !desk.keeps.now() {
        return None;
    }
    Some(desk.launcher.store.terminal_texts(project_of(desk, place)?))
}

/// The folder for a conversation, and the account of its session. The files of Claude Code and
/// those of Codex lie in it beside each other: each panel knows its own by their names.
pub fn talk(desk: &Desk, place: &str) -> Option<Keep> {
    let Wanted::Session(id) = wanted(place)? else {
        return None;
    };
    if !desk.keeps.now() {
        return None;
    }
    let project = project_of(desk, place)?;
    let account = desk.projects().ok()?.profile_of(id).ok()?;
    let known = desk.profile(&account);
    let account_name = known.map_or_else(|_| account.clone(), |p| p.label);
    Some(Keep {
        folder: desk.launcher.store.talk_texts(project),
        account,
        account_name,
    })
}

/// The folder for the pictures of a session. The program in it needs them while it works, so
/// they do not depend on whether texts are kept.
pub fn pictures(desk: &Desk, place: &str) -> Option<PathBuf> {
    let Wanted::Session(_) = wanted(place)? else {
        return None;
    };
    Some(desk.launcher.store.pictures(project_of(desk, place)?))
}

/// Whether a text stands in the place of a session of which the database has no conversation: it came
/// from another computer, or the program ended suddenly before the number was written down.
#[tauri::command(async)]
pub fn has_text(desk: State<'_, Arc<Desk>>, id: i64) -> Answered<bool> {
    stands(&desk, id)
}

fn stands(desk: &Desk, id: i64) -> Answered<bool> {
    let place = format!("session-{id}");
    let way = desk.projects()?.way_of(id).map_err(text)?;
    if way == Way::Terminal {
        let folder = terminal(desk, &place);
        return Ok(folder.is_some_and(|folder| desk_terminal::is_kept(&folder, &place)));
    }
    let account = desk.projects()?.profile_of(id).map_err(text)?;
    let is_kept = match desk.profile(&account).map_err(text)?.client {
        Client::ClaudeCode => desk_claude_talk::is_kept,
        Client::Codex => desk_conversation::is_kept,
        Client::OpenCode => desk_opencode_talk::is_kept,
    };
    Ok(talk(desk, &place).is_some_and(|keep| is_kept(&keep.folder, &place)))
}

type Remove = fn(&Path) -> io::Result<()>;

/// All that was kept, in every project. The first folder that is left is named.
fn remove_all(store: &Store) -> Result<(), PathBuf> {
    let all_of_them: [(PathBuf, Remove); 4] = [
        (store.all_terminal_texts(), desk_terminal::remove_kept),
        (store.all_talk_texts(), desk_conversation::remove_kept),
        (store.all_talk_texts(), desk_claude_talk::remove_kept),
        (store.all_talk_texts(), desk_opencode_talk::remove_kept),
    ];
    for (all, remove) in all_of_them {
        let folders = match all.read_dir() {
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(_) => return Err(all),
            Ok(folders) => folders.flatten(),
        };
        for folder in folders.map(|e| e.path()).filter(|p| p.is_dir()) {
            remove(&folder).map_err(|_| folder)?;
        }
    }
    Ok(())
}

/// What the page has closed before: a text that is still written would come after this.
#[tauri::command(async)]
pub fn set_keep_texts(desk: State<'_, Arc<Desk>>, keep: bool) -> Answered<()> {
    switch(&desk, keep)
}

fn switch(desk: &Desk, keep: bool) -> Answered<()> {
    desk.projects()?.set_keeps_texts(keep).map_err(text)?;
    desk.keeps.0.store(keep, Ordering::Release);
    let of_opinions = desk.tables.keep_opinions(keep);
    if keep {
        return of_opinions.map_err(|folder| {
            say!(
                "Текстовете пак се пазят, но независимите мнения от досега не можаха да се запишат в „{}“.",
                "Texts are kept again, but the independent opinions from before could not be written to “{}”.",
                folder.display()
            )
        });
    }
    let store = &desk.launcher.store;
    // One that is left is no reason to leave the others: all are done before the answer.
    let sessions = remove_all(store);
    let replaced = desk_parcel::remove_replaced_texts(&store.root)
        .map_err(|_| store.root.join("replaced").join("texts"));
    let of_tables = desk.tables.forget_texts();
    sessions.and(replaced).and(of_tables).and(of_opinions).map_err(|left| {
        say!(
            "Нови текстове вече не се пазят, но старите не се изтриха всичките. Те са в „{}“.", "New texts are no longer kept, but not all of the old ones were deleted. They are in “{}”.",
            left.display()
        )
    })
}

/// The texts and the pictures of a project that was removed, after its terminals and its
/// conversations were closed. Answers with what to tell the user when something is left.
#[tauri::command(async)]
pub fn forget_kept(desk: State<'_, Arc<Desk>>, project: i64) -> Answered<Option<String>> {
    forget(&desk, project)
}

fn forget(desk: &Desk, project: i64) -> Answered<Option<String>> {
    if desk.projects()?.folder(project) != Err(DeskError::UnknownProject) {
        return Err(desk_words::text(
            "Проектът още е тук, затова текстовете му остават.",
            "The project is still here, so its texts stay.",
        )
        .into());
    }
    let store = &desk.launcher.store;
    let all: [(PathBuf, Remove); 5] = [
        (store.terminal_texts(project), desk_terminal::remove_kept),
        (store.talk_texts(project), desk_conversation::remove_kept),
        (store.talk_texts(project), desk_claude_talk::remove_kept),
        (store.talk_texts(project), desk_opencode_talk::remove_kept),
        (store.pictures(project), desk_terminal::remove_pictures),
    ];
    let left = all
        .into_iter()
        .find(|(folder, remove)| remove(folder).is_err());
    let of_tables = desk.tables.forget(project).err();
    Ok(left.map(|(folder, _)| folder).or(of_tables).map(|folder| {
        say!(
            "Проектът е махнат, но запазеното за него не се изтри всичкото. То е в „{}“.",
            "The project was removed, but not everything kept for it was deleted. It is in “{}”.",
            folder.display()
        )
    }))
}

/// How the project stands on the page, for the next start.
#[tauri::command(async)]
pub fn keep_left(desk: State<'_, Arc<Desk>>, id: i64, left: Left) -> Answered<()> {
    desk.projects()?.set_left(id, &left).map_err(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picture::Picture;
    use crate::tables::tests as table;
    use desk_core::launch::Launcher;
    use desk_core::programs::find;
    use desk_core::projects::Projects;
    use std::fs;
    use std::sync::Mutex;

    struct Place {
        _all: tempfile::TempDir,
        desk: Desk,
        folders: [PathBuf; 2],
        projects: [i64; 2],
        /// A conversation of the first project, and a terminal of the second.
        sessions: [i64; 2],
    }

    fn place() -> Place {
        let all = tempfile::tempdir().unwrap();
        let [root, programs, one, two] =
            ["данни", "programs", "Едно", "Две"].map(|n| all.path().join(n));
        for folder in [&root, &programs, &one, &two] {
            fs::create_dir(folder).unwrap();
        }
        fs::write(programs.join("codex.exe"), "never run").unwrap();
        let mut projects = Projects::open(&root).unwrap();
        let ids = [&one, &two].map(|folder| projects.add(folder).unwrap());
        let codex = find(Client::Codex, programs.as_os_str()).unwrap();
        let mut add = |project, way| {
            let all = projects.add_session(project, "codex-work", way, &codex);
            all.unwrap().chosen.unwrap()
        };
        let sessions = [add(ids[0], Way::Conversation), add(ids[1], Way::Terminal)];
        let picture = Picture::for_tests(&root);
        let desk = Desk {
            own_opencode: Default::default(),
            tasks: crate::tasks::Work::open(&root, picture.shown()),
            tables: crate::tables::Tables::open(&root),
            ideas: desk_ideas::Ideas::new(&root),
            boards: crate::board::Boards::new(&root),
            harness: desk_harness::Offers::new(&root),
            days: crate::day::Days::new(&root),
            project_versions: crate::versions::Work::new(&root, &root),
            picture,
            projects: Ok(Mutex::new(projects)),
            launcher: Launcher {
                store: Store { root },
                programs,
            },
            trial: true,
            accounts: Default::default(),
            look: Default::default(),
            keeps: Keeps::new(true),
            changes: crate::ChangesDesk::new(crate::Git::here()),
            limits: Default::default(),
            quiet: Default::default(),
            loads: Default::default(),
            secret_uses: Default::default(),
            went: Default::default(),
            other_models: Default::default(),
            model_places: Default::default(),
            versions: Default::default(),
        };
        Place {
            _all: all,
            desk,
            folders: [one, two],
            projects: ids,
            sessions,
        }
    }

    /// What the panels leave in the folder that they are given.
    fn write(folder: &Path, name: &str) -> PathBuf {
        fs::create_dir_all(folder).unwrap();
        let file = folder.join(name);
        fs::write(&file, "тайна").unwrap();
        file
    }

    #[test]
    fn each_project_has_a_folder_of_its_own_in_the_data_and_nothing_lands_in_a_project() {
        let p = place();
        let [talk_of_one, terminal_of_two] = p.sessions.map(|id| format!("session-{id}"));
        let plain = format!("terminal-{}-1", p.projects[0]);
        let texts = [&talk_of_one, &terminal_of_two, &plain].map(|name| terminal(&p.desk, name));
        let [a, b, c] = texts.map(Option::unwrap);
        assert_eq!(a, c, "both of the first project");
        assert_ne!(a, b);
        let conversation = talk(&p.desk, &talk_of_one).unwrap();
        assert_eq!(conversation.account, "codex-work");
        let pasted = pictures(&p.desk, &terminal_of_two).unwrap();
        for folder in [&a, &b, &conversation.folder, &pasted] {
            assert!(folder.starts_with(&p.desk.launcher.store.root));
            assert!(!p.folders.iter().any(|project| folder.starts_with(project)));
        }
        assert_eq!(
            pictures(&p.desk, &plain),
            None,
            "a plain terminal takes none"
        );
        assert_eq!(talk(&p.desk, &plain), None);
        let login = format!("login-{}", p.sessions[1]);
        for strange in ["session-99", "terminal-99-1", &login, "codex", r"..\.."] {
            assert_eq!(terminal(&p.desk, strange), None, "{strange}");
            assert_eq!(talk(&p.desk, strange), None, "{strange}");
            assert_eq!(pictures(&p.desk, strange), None, "{strange}");
        }
    }

    /// Each way and each program has files of its own.
    #[test]
    fn a_session_has_a_text_when_its_own_panel_has_left_one() {
        let p = place();
        let [talk_of_one, terminal_of_two] = p.sessions.map(|id| format!("session-{id}"));
        let has = || p.sessions.map(|id| stands(&p.desk, id).unwrap());
        assert_eq!(has(), [false; 2]);
        let talks = talk(&p.desk, &talk_of_one).unwrap().folder;
        for strange in [
            format!("claude-{talk_of_one}.kept"),
            format!("codex-{talk_of_one}.line"),
            format!("codex-{talk_of_one}0.kept"),
        ] {
            write(&talks, &strange);
        }
        let texts = terminal(&p.desk, &terminal_of_two).unwrap();
        write(&texts, "terminal-session-99.kept");
        assert_eq!(has(), [false; 2]);
        write(&talks, &format!("codex-{talk_of_one}.kept"));
        assert_eq!(has(), [true, false]);
        write(&texts, &format!("terminal-{terminal_of_two}.kept"));
        assert_eq!(has(), [true; 2]);
        assert!(stands(&p.desk, 99).is_err());
        // One that came from another computer may wait for its account: its text is read meanwhile.
        p.desk.projects().unwrap().take_off("codex-work").unwrap();
        assert_eq!(has(), [true; 2]);
        switch(&p.desk, false).unwrap();
        assert_eq!(has(), [false; 2]);
    }

    #[test]
    fn switched_off_nothing_more_is_kept_and_what_was_kept_is_gone() {
        let p = place();
        let [talk_of_one, terminal_of_two] = p.sessions.map(|id| format!("session-{id}"));
        let replaced = p.desk.launcher.store.root.join("replaced");
        let texts = [
            write(
                &terminal(&p.desk, &terminal_of_two).unwrap(),
                "terminal-a.kept",
            ),
            write(
                &terminal(&p.desk, &talk_of_one).unwrap(),
                "terminal-b.damaged",
            ),
            write(&talk(&p.desk, &talk_of_one).unwrap().folder, "codex-a.kept"),
            write(&talk(&p.desk, &talk_of_one).unwrap().folder, "codex-a.line"),
            write(
                &talk(&p.desk, &talk_of_one).unwrap().folder,
                "claude-a.kept",
            ),
            write(
                &talk(&p.desk, &talk_of_one).unwrap().folder,
                "claude-a.line",
            ),
            write(
                &p.desk.launcher.store.root.join("tables").join("opinions"),
                "1767180000000.sealed",
            ),
            // What a file from another computer has replaced.
            write(&replaced.join("texts"), "Едно 2026-12-30 10-20 сесии.zip"),
        ];
        let of_the_project = write(&replaced, "Едно 2026-12-30 10-20.zip");
        let pasted = pictures(&p.desk, &terminal_of_two).unwrap();
        let picture = write(&pasted, "picture-a.1.png");
        table::keeps(&p.desk, p.projects[0], table::typed()).unwrap();
        assert_eq!(
            table::kept(&p.desk, p.projects[0]),
            Ok(Some(table::typed()))
        );

        switch(&p.desk, false).unwrap();
        // Which table was open is no text of his.
        assert_eq!(
            table::kept(&p.desk, p.projects[0]),
            Ok(Some(table::alone()))
        );
        table::keeps(&p.desk, p.projects[1], table::typed()).unwrap();
        assert_eq!(
            table::kept(&p.desk, p.projects[1]),
            Ok(Some(table::alone()))
        );
        assert!(!texts.iter().any(|file| file.exists()));
        assert!(of_the_project.exists(), "it holds no text of a session");
        assert!(
            picture.exists(),
            "the program in the session may still need it"
        );
        assert_eq!(terminal(&p.desk, &terminal_of_two), None);
        assert_eq!(talk(&p.desk, &talk_of_one), None);
        assert_eq!(pictures(&p.desk, &terminal_of_two), Some(pasted));
        assert_eq!(p.desk.projects().unwrap().keeps_texts(), Ok(false));

        switch(&p.desk, true).unwrap();
        assert!(terminal(&p.desk, &terminal_of_two).is_some());
        assert_eq!(p.desk.projects().unwrap().keeps_texts(), Ok(true));
    }

    #[test]
    fn a_removed_project_takes_its_own_texts_and_pictures_and_no_others() {
        let p = place();
        let [talk_of_one, terminal_of_two] = p.sessions.map(|id| format!("session-{id}"));
        let gone = [
            write(&terminal(&p.desk, &talk_of_one).unwrap(), "terminal-a.kept"),
            write(&talk(&p.desk, &talk_of_one).unwrap().folder, "codex-a.kept"),
            write(
                &talk(&p.desk, &talk_of_one).unwrap().folder,
                "claude-a.kept",
            ),
            write(&pictures(&p.desk, &talk_of_one).unwrap(), "picture-a.1.png"),
        ];
        let stays = write(
            &terminal(&p.desk, &terminal_of_two).unwrap(),
            "terminal-b.kept",
        );

        for project in p.projects {
            table::keeps(&p.desk, project, table::typed()).unwrap();
        }
        assert!(forget(&p.desk, p.projects[0]).is_err(), "it is still there");
        assert!(gone.iter().all(|file| file.exists()));
        p.desk.projects().unwrap().remove(p.projects[0]).unwrap();
        assert_eq!(
            terminal(&p.desk, &talk_of_one),
            None,
            "a late one is not written"
        );
        assert_eq!(forget(&p.desk, p.projects[0]), Ok(None));
        assert!(!gone.iter().any(|file| file.parent().unwrap().exists()));
        assert!(stays.exists());
        assert!(table::keeps(&p.desk, p.projects[0], table::typed()).is_err());
        assert_eq!(table::kept(&p.desk, p.projects[0]), Ok(None));
        assert_eq!(
            table::kept(&p.desk, p.projects[1]),
            Ok(Some(table::typed()))
        );
        assert_eq!(
            forget(&p.desk, p.projects[0]),
            Ok(None),
            "nothing is left to remove"
        );
    }
}
