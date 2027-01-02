//! A conversation with Claude Code outside a terminal: what it is opened with, and how it stands
//! in the words of the marks and of the tasks. The page names a session; the program, the folder,
//! the variables and the account come from here. That of Codex is in `talks.rs`.

use crate::talks::{only_shown, to_open};
use crate::terminals::{Wanted, came, nothing_scheduled, wanted};
use crate::{Desk, accounts, answer, board, limits, other_models};
use desk_claude_state::{End, For, State};
use desk_claude_talk::{Deed, First, LastTurn, Server, Told, Turn, What};
use desk_core::other_model::service;
use desk_core::profile::Client;
use desk_core::sessions::{ToStart, prepare};
use desk_core::start::{Conversation, Way, before_its_own};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use tauri::AppHandle;

/// In the data: in which folders the user let Claude Code start outside a terminal.
pub const FOLDERS: &str = "claude-folders";
/// The only program that a conversation may start when the window has data of its own.
const STAND_IN: &str = "desk-claude-stand-in.exe";

/// Nothing for a name that is no session, for a session in a terminal or of another program, and
/// for one that may not start; the page has the reason from `plan_session`.
pub fn conversation(desk: &Desk, name: &str) -> Option<What> {
    opened(desk, name, &crate::path(), crate::network::parent())
}

fn opened(
    desk: &Desk,
    name: &str,
    path: &OsStr,
    parent: impl IntoIterator<Item = (OsString, OsString)>,
) -> Option<What> {
    let Wanted::Session(id) = wanted(name)? else {
        return None;
    };
    let (what, may) = to_open(desk, id)?;
    if what.way != Way::Conversation || what.profile.client != Client::ClaudeCode {
        return None;
    }
    let of_service = service_of(&what);
    let is_first = came(desk, &what.conversation) == Some(false);
    let start = match may.and_then(|()| prepare(&desk.launcher.store, &what, path, parent)) {
        Ok(start) => start,
        Err(why) => {
            // The panel leaves here, before it asks whether it may start: a press is not left for later.
            desk.other_models.forgets(id);
            // An empty path starts nothing: the panel shows what was kept, and asks here again.
            return only_shown(&what, &why).then(|| What {
                program: PathBuf::new(),
                first_arguments: vec![],
                project: what.folder,
                variables: vec![],
                service: of_service,
                conversation: match what.conversation {
                    Conversation::Return(id) => Some(id),
                    _ => None,
                },
            });
        }
    };
    let (program, mut first_arguments) = if desk.trial {
        (stand_in(&start.program), vec![])
    } else {
        (start.program, before_its_own(&start.arguments).to_vec())
    };
    if let Some(other) = &what.profile.other {
        other_models::add_to_start(&mut first_arguments, other).ok()?;
    }
    let uses = &desk.secret_uses;
    uses.tell(desk, id, Client::ClaudeCode, &mut first_arguments);
    first_arguments.extend(uses.servers(desk, id).arguments());
    let mut variables = start.variables;
    variables.extend(nothing_scheduled(is_first));
    Some(What {
        program,
        first_arguments,
        project: start.folder,
        variables,
        service: of_service,
        conversation: start.conversation,
    })
}

fn service_of(what: &ToStart) -> Option<String> {
    let other = what.profile.other.as_ref()?;
    Some(
        service(&other.service)
            .map_or("", |service| service.name)
            .into(),
    )
}

/// In place of what was found, whatever that is. Without it nothing, as when Claude Code is not
/// on this computer.
fn stand_in(found: &Path) -> PathBuf {
    let one = found.with_file_name(STAND_IN);
    if one.is_file() { one } else { PathBuf::new() }
}

/// Every change of a conversation: for its account, its mark and its task.
pub fn heard_of(app: &AppHandle, desk: &Desk, told: &Told) {
    let Some(Wanted::Session(session)) = wanted(&told.place) else {
        return;
    };
    if accounts::heard_of_claude(desk, told) {
        accounts::tell(app);
    }
    let state = state(told);
    let asks = told
        .first
        .as_ref()
        .and_then(|_| desk_claude_talk::asks(app, &told.window, &told.place));
    desk.picture.claude_talk(session, state.clone(), asks);
    let glance = told
        .first
        .as_ref()
        .and_then(|_| desk_claude_talk::glance(app, &told.window, &told.place));
    answer::show(desk, &told.place, "Claude Code", glance.as_ref());
    desk.tasks.claude_talk(session, told.now.as_ref(), &state);
    if desk.tasks.rests(session).is_err() {
        desk.loads.works(&told.place);
    }
    if matches!(&state, State::Over { how: End::Done, .. }) {
        desk.other_models.answered(desk, session);
    }
    // What a login of Windows tells of its limits is not of the one in the folder.
    let account = limits::account_at(desk, &told.place);
    if let Some(account) = account.filter(|_| !desk.other_models.has_windows(session)) {
        let runs = told
            .now
            .as_ref()
            .is_some_and(|now| now.server == Server::Alive);
        desk.limits.claude_runs(session, &account, runs);
        if told.now.is_some() {
            let limits = desk_claude_talk::limits(app, &told.window, &told.place);
            desk.limits.claude_talk(session, &account, limits);
            let answer = desk_claude_talk::usage(app, &told.window, &told.place);
            desk.limits.claude_answered(&account, answer);
        }
        if runs {
            limits::ask_claude(app, desk, session, &account, false);
        }
    }
}

/// A file that a conversation wrote, or a command that ended in it: its task may need to know.
pub fn did(desk: &Desk, place: &str, deed: &Deed) {
    if let Some(Wanted::Session(session)) = wanted(place) {
        board::did(desk, session, deed);
        desk.tasks.did(session, deed.clone(), false);
    }
}

/// The one mark of the session, in the words that Claude Code in a terminal has.
fn state(told: &Told) -> State {
    let Some(now) = &told.now else {
        return State::Ended { why: None };
    };
    if let Some(first) = &told.first {
        return State::Waits {
            what: match first {
                First::Permission { tool } if tool == "ExitPlanMode" => For::Plan,
                First::Permission { tool } => For::Permission {
                    tool: Some(tool.clone()),
                },
                First::Question => For::Answer,
                First::Folder | First::Strange => For::Something,
            },
            more: now.waiting.saturating_sub(1),
        };
    }
    let failed = |why: &str| State::Failed { why: why.into() };
    match now.server {
        Server::Starting => return State::NotKnown,
        Server::Failed => return failed(told.why.unwrap_or("unknown")),
        Server::Ended { asked: true, .. } => return State::Ended { why: None },
        Server::Ended { .. } => return failed(FELL),
        Server::Alive => {}
    }
    let over = |how| State::Over { how, background: 0 };
    match (now.turn, now.last) {
        (Some(Turn::Works | Turn::Stops), _) => State::Works,
        (Some(Turn::Asked), _) | (None, None) => State::Ready,
        (None, Some(LastTurn::Done)) => over(End::Done),
        (None, Some(LastTurn::Interrupted)) => over(End::Interrupted),
        (None, Some(LastTurn::Failed)) => failed(told.why.unwrap_or("unknown")),
        (None, Some(LastTurn::Lost)) => failed(FELL),
    }
}

/// The marks know it by the words "Claude Code спря неочаквано".
const FELL: &str = "process_ended";

#[cfg(test)]
mod tests {
    use super::*;
    use desk_claude_talk::Standing;
    use desk_core::launch::Launcher;
    use desk_core::profile::four_logins;
    use desk_core::programs::find;
    use desk_core::projects::Projects;
    use desk_core::start::Way;
    use desk_core::store::Store;
    use std::fs;
    use std::sync::Mutex;

    const ID: &str = "0199f3a2-7c11-7d02-9b1e-5a3c2f7e8d10";

    struct Place {
        _all: tempfile::TempDir,
        desk: Desk,
        programs: PathBuf,
        project: PathBuf,
        /// A conversation and a terminal of Claude Code, and a conversation of Codex.
        sessions: [i64; 3],
    }

    /// The programs are files that nobody runs.
    fn place(trial: bool) -> Place {
        let all = tempfile::tempdir().unwrap();
        let [root, programs, project] =
            ["данни", "програми", "Моят проект"].map(|n| all.path().join(n));
        for folder in [&root, &programs, &project] {
            fs::create_dir(folder).unwrap();
        }
        for name in ["claude.exe", "codex.exe"] {
            fs::write(programs.join(name), "never run").unwrap();
        }
        let store = Store { root: root.clone() };
        store.prepare(&four_logins()).unwrap();
        let mut projects = Projects::open(&root).unwrap();
        let id = projects.add(&project).unwrap();
        let sessions = [
            ("claude-work", Way::Conversation),
            ("claude-work", Way::Terminal),
            ("codex-work", Way::Conversation),
        ]
        .map(|(account, way)| {
            let client = projects.profile(account).unwrap().client;
            let program = find(client, programs.as_os_str()).unwrap();
            let all = projects.add_session(id, account, way, &program);
            all.unwrap().chosen.unwrap()
        });
        let picture = crate::picture::Picture::for_tests(&root);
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
                store,
                programs: programs.clone(),
            },
            trial,
            accounts: Default::default(),
            look: Default::default(),
            keeps: crate::kept::Keeps::new(true),
            changes: crate::ChangesDesk::new(crate::Git::here()),
            limits: Default::default(),
            quiet: Default::default(),
            secret_uses: Default::default(),
            loads: Default::default(),
            went: Default::default(),
            other_models: Default::default(),
            model_places: Default::default(),
            versions: Default::default(),
        };
        Place {
            _all: all,
            desk,
            programs,
            project,
            sessions,
        }
    }

    impl Place {
        fn opened(&self, name: &str) -> Option<What> {
            let parent = [
                ("SystemRoot", r"C:\Windows"),
                ("ANTHROPIC_API_KEY", "made-up"),
                ("CLAUDE_CONFIG_DIR", "of another"),
                ("CLAUDE_CODE_CHILD_SESSION", "1"),
            ]
            .map(|(name, value)| (name.into(), value.into()));
            opened(&self.desk, name, self.programs.as_os_str(), parent)
        }

        fn talk(&self) -> Option<What> {
            self.opened(&format!("session-{}", self.sessions[0]))
        }
    }

    fn same(one: &Path, other: &Path) -> bool {
        one.canonicalize().unwrap() == other.canonicalize().unwrap()
    }

    #[test]
    fn only_a_session_of_claude_that_is_a_conversation_has_something_to_open() {
        let p = place(false);
        assert!(p.talk().is_some());
        let [_, terminal, codex] = p.sessions;
        for name in [
            format!("session-{terminal}"),
            format!("session-{codex}"),
            "session-99".into(),
            format!("login-{}", p.sessions[0]),
            "terminal-1-1".into(),
            "claude-work".into(),
            r"C:\Windows\System32\cmd.exe".into(),
        ] {
            assert!(p.opened(&name).is_none(), "{name}");
        }
        // And the panel of Codex gets none of Claude.
        let own = format!("session-{}", p.sessions[0]);
        assert!(crate::talks::conversation(&p.desk, &own).is_none());
        let mut projects = p.desk.projects().unwrap();
        projects.close_session(p.sessions[0]).unwrap();
        drop(projects);
        assert!(p.talk().is_none(), "a closed one may not start");
    }

    #[test]
    fn it_has_the_folder_and_the_account_of_its_session_and_nothing_inherited() {
        let p = place(false);
        let what = p.talk().unwrap();
        assert!(same(&what.program, &p.programs.join("claude.exe")));
        assert!(what.first_arguments.is_empty());
        assert!(same(&what.project, &p.project));
        let names: Vec<_> = what
            .variables
            .iter()
            .map(|(n, _)| n.to_str().unwrap())
            .collect();
        let own = ["CLAUDE_CONFIG_DIR", "ANTHROPIC_CONFIG_DIR"];
        let guards = ["DISABLE_UPDATES", "DISABLE_AUTOUPDATER"];
        assert_eq!(names, [&["SystemRoot"][..], &own, &guards].concat());
        for (name, value) in &what.variables[1..3] {
            assert!(Path::new(value).ends_with("claude-work"), "{name:?}");
        }
        assert_eq!(what.conversation, None);
        let mut projects = p.desk.projects().unwrap();
        projects.keep_conversation(p.sessions[0], ID).unwrap();
        drop(projects);
        assert_eq!(p.talk().unwrap().conversation.as_deref(), Some(ID));
    }

    /// The one that a trial must never start is there, and PATH leads to it.
    #[test]
    fn with_data_of_its_own_the_window_can_start_only_the_stand_in() {
        let p = place(true);
        let what = p.talk().unwrap();
        assert_eq!(what.program, Path::new(""), "not there, so nothing");
        fs::write(p.programs.join(STAND_IN), "never run").unwrap();
        let what = p.talk().unwrap();
        assert!(same(&what.program, &p.programs.join(STAND_IN)));
        // Neither when Node would run a script.
        fs::remove_file(p.programs.join("claude.exe")).unwrap();
        fs::write(p.programs.join("node.exe"), "never run").unwrap();
        fs::write(p.programs.join("cli.js"), "never run").unwrap();
        let command = "@\"%~dp0\\node.exe\" \"%~dp0\\cli.js\" %*";
        fs::write(p.programs.join("claude.cmd"), command).unwrap();
        let what = p.talk().unwrap();
        assert!(same(&what.program, &p.programs.join(STAND_IN)));
        assert!(what.first_arguments.is_empty());
        let p = place(false);
        fs::write(p.programs.join(STAND_IN), "never run").unwrap();
        assert!(same(
            &p.talk().unwrap().program,
            &p.programs.join("claude.exe")
        ));
    }

    #[test]
    fn without_the_program_an_earlier_one_can_still_be_read() {
        let p = place(false);
        fs::remove_file(p.programs.join("claude.exe")).unwrap();
        assert!(p.talk().is_none(), "a new one has nothing to show");
        let mut projects = p.desk.projects().unwrap();
        projects.keep_conversation(p.sessions[0], ID).unwrap();
        drop(projects);
        let what = p.talk().unwrap();
        assert_eq!(what.program, Path::new(""));
        assert!(same(&what.project, &p.project));
        assert_eq!(what.conversation.as_deref(), Some(ID));
    }

    /// Also one from another computer, which has no number here.
    #[test]
    fn while_its_account_is_off_the_list_it_can_be_read_and_not_started() {
        let p = place(false);
        p.desk.projects().unwrap().take_off("claude-work").unwrap();
        let what = p.talk().unwrap();
        assert_eq!((what.program, what.conversation), (PathBuf::new(), None));
        let [_, terminal, _] = p.sessions;
        assert!(p.opened(&format!("session-{terminal}")).is_none());
        p.desk.projects().unwrap().put_back("claude-work").unwrap();
        assert!(same(
            &p.talk().unwrap().program,
            &p.programs.join("claude.exe")
        ));
    }

    #[test]
    fn a_turn_that_failed_or_was_lost_is_never_done() {
        let ended = |asked| Server::Ended {
            code: Some(0),
            asked,
            last_words: String::new(),
        };
        let told = |server: &Server, turn, last, why, first: Option<First>| Told {
            window: "main".into(),
            place: "session-1".into(),
            now: Some(Standing {
                place: "session-1".into(),
                waiting: if first.is_some() { 2 } else { 0 },
                server: server.clone(),
                turn,
                conversation: None,
                last,
                handed: false,
                background: 0,
                who: desk_claude_talk::Who::Person,
            }),
            why,
            first,
        };
        let done = |how| State::Over { how, background: 0 };
        let failed = |why: &str| State::Failed { why: why.into() };
        let waits = |what| State::Waits { what, more: 1 };
        let permission = |tool: &str| First::Permission { tool: tool.into() };
        let alive = &Server::Alive;
        let (works, stops) = (Some(Turn::Works), Some(Turn::Stops));
        for (one, expected) in [
            (
                told(&Server::Starting, None, None, None, None),
                State::NotKnown,
            ),
            (told(alive, None, None, None, None), State::Ready),
            (
                told(alive, Some(Turn::Asked), None, None, None),
                State::Ready,
            ),
            (told(alive, works, None, None, None), State::Works),
            (told(alive, stops, None, None, None), State::Works),
            (
                told(alive, None, Some(LastTurn::Done), None, None),
                done(End::Done),
            ),
            (
                told(alive, None, Some(LastTurn::Interrupted), None, None),
                done(End::Interrupted),
            ),
            (
                told(
                    alive,
                    None,
                    Some(LastTurn::Failed),
                    Some("rate_limit"),
                    None,
                ),
                failed("rate_limit"),
            ),
            (
                told(alive, None, Some(LastTurn::Failed), None, None),
                failed("unknown"),
            ),
            (
                told(
                    alive,
                    None,
                    Some(LastTurn::Lost),
                    Some("server_ended"),
                    None,
                ),
                failed("process_ended"),
            ),
            // The program is gone, whatever the turn before it was.
            (
                told(
                    &ended(false),
                    None,
                    Some(LastTurn::Lost),
                    Some("server_ended"),
                    None,
                ),
                failed("process_ended"),
            ),
            (
                told(&ended(false), None, Some(LastTurn::Done), None, None),
                failed("process_ended"),
            ),
            (
                told(&Server::Failed, None, None, None, None),
                failed("unknown"),
            ),
            (
                told(&ended(true), None, Some(LastTurn::Done), None, None),
                State::Ended { why: None },
            ),
            // What waits goes before everything else, also when no program runs yet.
            (
                told(&ended(true), None, None, None, Some(First::Folder)),
                waits(For::Something),
            ),
            (
                told(alive, works, None, None, Some(permission("Bash"))),
                waits(For::Permission {
                    tool: Some("Bash".into()),
                }),
            ),
            (
                told(alive, works, None, None, Some(permission("ExitPlanMode"))),
                waits(For::Plan),
            ),
            (
                told(alive, works, None, None, Some(First::Question)),
                waits(For::Answer),
            ),
            (
                told(alive, works, None, None, Some(First::Strange)),
                waits(For::Something),
            ),
        ] {
            assert_eq!(state(&one), expected, "{one:?}");
        }
        let closed = Told {
            now: None,
            ..told(alive, None, None, None, None)
        };
        assert_eq!(state(&closed), State::Ended { why: None });
    }
}
