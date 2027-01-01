//! Six accounts of each program: the first four and eight that the user has added, all at work
//! at the same moment, with the test client in place of Claude Code and Codex.

use desk_core::launch::{Launcher, Outcome, all_together, ran_together};
use desk_core::profile::{Client, Profile, four_logins};
use desk_core::programs::find;
use desk_core::projects::Projects;
use desk_core::sessions::prepare;
use desk_core::start::Way;
use desk_core::store::{Store, TEST_FOLDERS, read_marker};
use desk_pty::{Event, Session, Size, State};
use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::Path;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

const CLIENT: &str = env!("CARGO_BIN_EXE_desk-test-client");

struct Place {
    all: tempfile::TempDir,
    store: Store,
    projects: Projects,
}

/// The eight are added as the window adds them, in turn, one program after the other.
fn twelve() -> (Place, Vec<Profile>) {
    let all = tempfile::tempdir().unwrap();
    let store = Store {
        root: all.path().join("данни"),
    };
    store.prepare(&four_logins()).unwrap();
    let projects = Projects::open(&store.root).unwrap();
    for n in 1..=4 {
        for client in [Client::Codex, Client::ClaudeCode] {
            let name = format!("Фирма {n}");
            projects.add_profile(&store, client, &name, true).unwrap();
        }
    }
    let profiles = projects.profiles().unwrap();
    assert_eq!(profiles.len(), 12);
    let place = Place {
        all,
        store,
        projects,
    };
    (place, profiles)
}

fn different<T: std::hash::Hash + Eq>(all: impl Iterator<Item = T>) -> usize {
    all.collect::<HashSet<_>>().len()
}

#[test]
fn the_diagnostic_view_starts_all_that_are_on_the_list() {
    let (p, profiles) = twelve();
    let launcher = Launcher {
        store: p.store.clone(),
        programs: Path::new(CLIENT).parent().unwrap().into(),
    };
    let pairs = all_together(profiles);
    // Four folders for twelve: they go round.
    assert_eq!(pairs[5].1, TEST_FOLDERS[1]);
    let outcomes: Vec<Outcome> = launcher
        .run_together(&pairs)
        .into_iter()
        .map(|r| r.unwrap())
        .collect();
    assert_eq!(outcomes.len(), 12);
    for (one, (profile, _)) in outcomes.iter().zip(&pairs) {
        assert_eq!(one.profile_id, profile.id);
        assert!(one.ok, "{one:#?}");
    }
    let seen = |one: &Outcome, what: &str| {
        let check = one.checks.iter().find(|c| c.what == what);
        check.unwrap().seen.clone()
    };
    for what in ["profile-folder", "profile-marker"] {
        assert_eq!(different(outcomes.iter().map(|o| seen(o, what))), 12);
    }
    assert!(ran_together(&outcomes), "not all at the same moment");

    p.projects.take_off("codex-4").unwrap();
    let pairs = all_together(p.projects.profiles().unwrap());
    assert_eq!(pairs.len(), 11);
    assert!(pairs.iter().all(|(one, _)| one.id != "codex-4"));
}

fn held(limit: Duration, late: Duration, number: usize) -> Vec<Outcome> {
    let (p, profiles) = twelve();
    let launcher = Launcher {
        store: p.store.clone(),
        programs: Path::new(CLIENT).parent().unwrap().into(),
    };
    let pairs = &all_together(profiles)[..number];
    let hold = |n| {
        if n == number - 1 {
            std::thread::sleep(late);
        }
    };
    let all = launcher.run_held(pairs, limit, hold);
    let all: Vec<_> = all.into_iter().map(|r| r.unwrap()).collect();
    assert!(all.iter().all(|one| one.ok), "{all:#?}");
    all
}

/// On a busy computer the last one comes up long after the first. That says nothing of the
/// accounts.
#[test]
fn one_that_comes_up_late_is_waited_for() {
    let all = held(Duration::from_secs(30), Duration::from_millis(1500), 12);
    assert!(ran_together(&all), "{all:#?}");
}

/// Here the first has ended before the second was up, and it is said.
#[test]
fn one_that_comes_up_after_the_limit_did_not_work_together_with_the_other() {
    let all = held(Duration::from_millis(100), Duration::from_secs(4), 2);
    assert!(!ran_together(&all), "{all:#?}");
}

type Running = (Session, Receiver<Event>, String);

fn until<'a>((_, events, seen): &'a mut Running, text: &str) -> &'a str {
    let end = Instant::now() + Duration::from_secs(60);
    while !seen.contains(text) {
        let left = end.saturating_duration_since(Instant::now());
        match events.recv_timeout(left) {
            Ok(Event::Output(bytes)) => seen.push_str(&String::from_utf8_lossy(&bytes)),
            other => panic!("{text:?} did not come, but {other:?}, after {seen:?}"),
        }
    }
    seen
}

#[test]
fn twelve_sessions_of_one_project_each_see_the_folder_and_the_variables_of_their_account() {
    let (mut p, profiles) = twelve();
    let [programs, folder] = ["програми", "Проект"].map(|n| p.all.path().join(n));
    for one in [&programs, &folder] {
        fs::create_dir(one).unwrap();
    }
    for name in ["claude.exe", "codex.exe"] {
        fs::copy(CLIENT, programs.join(name)).unwrap();
    }
    let path: OsString = programs.into();
    let project = p.projects.add(&folder).unwrap();

    let mut running: Vec<Running> = Vec::new();
    let mut folders = HashSet::new();
    for profile in &profiles {
        let installed = find(profile.client, &path).unwrap();
        let made = p
            .projects
            .add_session(project, &profile.id, Way::Terminal, &installed);
        let id = made.unwrap().chosen.unwrap();
        let what = p.projects.to_start(id).unwrap();
        // As if Project Desk itself was started from a session of somebody else.
        let inherited = [
            "ANTHROPIC_API_KEY",
            "ANTHROPIC_CONFIG_DIR",
            "CLAUDE_CONFIG_DIR",
            "CODEX_HOME",
            "OPENAI_API_KEY",
        ];
        let parent = std::env::vars_os().chain(inherited.map(|n| (n.into(), "made-up".into())));
        let start = prepare(&p.store, &what, &path, parent).unwrap();
        let value = |name: &str| {
            let mut all = start.variables.iter();
            all.find(|(n, _)| n == OsStr::new(name)).map(|(_, v)| v)
        };
        let own = |of: std::path::PathBuf| Some(of.join(&profile.id).canonicalize().unwrap());
        let is = |name| value(name).map(|v| Path::new(v).canonicalize().unwrap());
        match profile.client {
            Client::ClaudeCode => {
                assert_eq!(is("CLAUDE_CONFIG_DIR"), own(p.store.profiles()));
                assert_eq!(is("ANTHROPIC_CONFIG_DIR"), own(p.store.anthropic()));
                assert_eq!(value("CODEX_HOME"), None);
            }
            Client::Codex => {
                assert_eq!(is("CODEX_HOME"), own(p.store.profiles()));
                assert_eq!(value("CLAUDE_CONFIG_DIR"), None);
                assert_eq!(value("ANTHROPIC_CONFIG_DIR"), None);
            }
            // It has no terminal here.
            Client::OpenCode => unreachable!(),
        }
        folders.insert(is(profile.client.folder_variable()));
        let (session, events) = Session::start(&desk_pty::Start {
            program: start.program,
            arguments: start.arguments,
            folder: start.folder,
            variables: start.variables,
            size: Size {
                columns: 400,
                rows: 25,
            },
        })
        .unwrap();
        running.push((session, events, String::new()));
    }
    assert_eq!(folders.len(), 12);

    let markers: Vec<_> = profiles
        .iter()
        .map(|l| read_marker(&p.store.profiles().join(&l.id)).unwrap())
        .collect();
    for (n, (profile, one)) in profiles.iter().zip(&mut running).enumerate() {
        until(one, "[ready]");
        one.0.write(format!("echo край {n}\r").as_bytes()).unwrap();
        let seen = until(one, &format!("<край {n}>")).to_owned();
        for (m, marker) in markers.iter().enumerate() {
            assert_eq!(seen.contains(marker), m == n, "{}", profile.id);
        }
        let names = match profile.client {
            Client::ClaudeCode => "[ANTHROPIC_CONFIG_DIR CLAUDE_CONFIG_DIR]",
            Client::Codex => "[CODEX_HOME]",
            // It has no terminal here.
            Client::OpenCode => unreachable!(),
        };
        assert!(seen.contains(names), "{seen:?}");
    }
    for (n, one) in running.iter().enumerate() {
        assert_eq!(one.0.state(), State::Alive, "all twelve at once: {n}");
    }
}
