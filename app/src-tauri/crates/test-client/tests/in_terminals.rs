//! Sessions started as the window starts them, in real consoles, with stand-ins in place of
//! Claude Code and Codex.

use desk_core::error::DeskError;
use desk_core::profile::{Profile, four_logins};
use desk_core::programs::find;
use desk_core::projects::Projects;
use desk_core::sessions::prepare;
use desk_core::start::Way;
use desk_core::store::{Store, read_marker};
use desk_pty::{Event, Session, Size};
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

struct Place {
    all: tempfile::TempDir,
    store: Store,
    projects: Projects,
}

type Running = (Session, Receiver<Event>, String);

impl Place {
    fn new() -> Self {
        let all = tempfile::tempdir().unwrap();
        let store = Store {
            root: all.path().join("данни"),
        };
        store.prepare(&four_logins()).unwrap();
        fs::create_dir(all.path().join("програми")).unwrap();
        for name in ["claude.exe", "codex.exe"] {
            let to = all.path().join("програми").join(name);
            fs::copy(env!("CARGO_BIN_EXE_desk-test-client"), to).unwrap();
        }
        let projects = Projects::open(&store.root).unwrap();
        Self {
            all,
            store,
            projects,
        }
    }

    fn path(&self) -> OsString {
        self.all.path().join("програми").into()
    }

    fn session(&mut self, folder: &str, profile: &Profile) -> i64 {
        let folder: PathBuf = self.all.path().join(folder);
        fs::create_dir(&folder).unwrap();
        let project = self.projects.add(&folder).unwrap();
        let installed = find(profile.client, &self.path()).unwrap();
        let made = self
            .projects
            .add_session(project, &profile.id, Way::Terminal, &installed);
        made.unwrap().chosen.unwrap()
    }

    fn start(&mut self, id: i64) -> Running {
        let what = self.projects.to_start(id).unwrap();
        let inherited = ["ANTHROPIC_API_KEY", "CLAUDECODE", "OPENAI_API_KEY"];
        let parent = std::env::vars_os().chain(inherited.map(|n| (n.into(), "made-up".into())));
        let s = prepare(&self.store, &what, &self.path(), parent).unwrap();
        self.projects
            .started(id, s.conversation.as_deref())
            .unwrap();
        let (session, events) = Session::start(&desk_pty::Start {
            program: s.program,
            arguments: s.arguments,
            folder: s.folder,
            variables: s.variables,
            size: Size {
                columns: 400,
                rows: 25,
            },
        })
        .unwrap();
        (session, events, String::new())
    }
}

/// Reads until the text is there, and gives everything that came so far.
fn until<'a>((_, events, seen): &'a mut Running, text: &str) -> &'a str {
    let end = Instant::now() + Duration::from_secs(20);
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
fn four_accounts_at_once_each_see_only_their_own() {
    let mut p = Place::new();
    let mut running = Vec::new();
    for (n, profile) in four_logins().into_iter().enumerate() {
        let id = p.session(&format!("Проект {n}"), &profile);
        running.push((profile, p.start(id)));
    }
    let markers: Vec<_> = four_logins()
        .iter()
        .map(|l| read_marker(&p.store.profiles().join(&l.id)).unwrap())
        .collect();
    for (n, (profile, one)) in running.iter_mut().enumerate() {
        until(one, "[ready]");
        one.0.write(format!("echo край {n}\r").as_bytes()).unwrap();
        let seen = until(one, &format!("<край {n}>")).to_owned();
        assert!(seen.contains(&format!("[Проект {n}]")), "{seen:?}");
        for (m, marker) in markers.iter().enumerate() {
            assert_eq!(seen.contains(marker), m == n, "{}", profile.id);
        }
        let claude = profile.id.starts_with("claude");
        let names = if claude {
            "[ANTHROPIC_CONFIG_DIR CLAUDE_CONFIG_DIR]"
        } else {
            "[CODEX_HOME]"
        };
        assert!(seen.contains(names), "{seen:?}");
        assert!(seen.contains(&format!("[updates off: {claude}]")));
        assert_eq!(seen.contains("approvals_reviewer=user"), !claude);
    }
    for (_, one) in &running {
        assert_eq!(one.0.state(), desk_pty::State::Alive, "all four at once");
    }
}

#[test]
fn a_session_started_again_after_a_restart_returns_with_the_same_account() {
    let mut p = Place::new();
    let [_, claude, codex, _] = four_logins().try_into().unwrap();
    let (a, b) = (p.session("Едно", &claude), p.session("Две", &codex));
    let mut first = p.start(a);
    let seen = until(&mut first, "[updates off").to_owned();
    let number = seen.split("[--session-id ").nth(1).unwrap()[..36].to_owned();
    until(&mut p.start(b), "[--no-daemon ");
    drop(first);

    let Place {
        all,
        store,
        projects,
    } = p;
    drop(projects);
    let projects = Projects::open(&store.root).unwrap();
    let mut p = Place {
        all,
        store,
        projects,
    };
    let seen = until(&mut p.start(a), "[updates off").to_owned();
    assert!(seen.contains(&format!("[--resume {number}]")), "{seen:?}");
    assert!(seen.contains("[claude-work-"), "{seen:?}");
    let seen = until(&mut p.start(b), "[updates off").to_owned();
    assert!(seen.contains("[resume --no-daemon "), "{seen:?}");
    assert!(seen.contains("[codex-personal-"), "{seen:?}");

    p.projects.forget_conversation(a).unwrap();
    let seen = until(&mut p.start(a), "[updates off").to_owned();
    assert!(seen.contains("[--session-id "), "{seen:?}");
    assert!(!seen.contains(&number), "a number is used once");
}

#[test]
fn an_account_or_a_program_that_is_gone_starts_nothing() {
    let mut p = Place::new();
    let claude = four_logins().remove(1);
    let id = p.session("Едно", &claude);
    let what = p.projects.to_start(id).unwrap();
    fs::remove_file(p.all.path().join(r"програми\claude.exe")).unwrap();
    let parent = std::env::vars_os();
    assert_eq!(
        prepare(&p.store, &what, &p.path(), parent).err(),
        Some(DeskError::NotInstalled("Claude Code"))
    );
    let only = ["codex-work".to_string()];
    p.projects
        .change(1, "Едно", "", "codex-work", &only)
        .unwrap();
    assert_eq!(p.projects.to_start(id), Err(DeskError::AccountNotAllowed));
}

/// What the trial of the window relies on: the stand-in tells a paste from what is typed.
#[test]
fn a_paste_waits_for_an_enter_of_its_own() {
    let mut p = Place::new();
    let claude = four_logins().remove(0);
    let record = p.store.profiles().join(&claude.id).join("received.txt");
    fs::write(&record, "").unwrap();
    let id = p.session("Едно", &claude);
    let mut one = p.start(id);
    until(&mut one, "\x1b[?2004h");
    let paste = "\x1b[200~Ред с ѝ и „кавички“\rвтори, № 5\x1b[201~";
    one.0.write(paste.as_bytes()).unwrap();
    let seen = until(&mut one, "Не е изпратено").to_owned();
    assert!(seen.contains("втори, № 5"), "{seen:?}");
    assert!(!seen.contains("[изпратено]"), "{seen:?}");
    one.0.write(b"\r").unwrap();
    until(&mut one, "[изпратено]");
    assert_eq!(fs::read_to_string(record).unwrap(), format!("{paste}\r"));
}
