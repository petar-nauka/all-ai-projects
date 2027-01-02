//! What a terminal of the window may run: the program of one session, or a plain PowerShell
//! in the folder of one project, and nothing else. A session that is a conversation outside a
//! terminal is in `talks.rs`. Which account may work is asked in `accounts.rs`.

use crate::{Desk, accounts, kept, other_models, parcels, path};
use desk_claude_state::INTERRUPT_SINCE;
use desk_claude_talk::Who;
use desk_core::error::DeskError;
use desk_core::profile::Client;
use desk_core::programs::find;
use desk_core::sessions::{ToStart, prepare};
use desk_core::start::{self, Conversation, Way};
use desk_terminal::{Size, Start};
use std::collections::HashMap;
use std::ffi::OsString;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tauri::AppHandle;

/// What the page can name.
#[derive(Debug, PartialEq, Eq)]
pub enum Wanted {
    /// `session-` and the number of a session.
    Session(i64),
    /// `terminal-`, the number of a project, and which of its terminals.
    Plain { project: i64 },
    /// `login-` and the number of a session: its client, opened for a login.
    Login(i64),
}

pub fn wanted(name: &str) -> Option<Wanted> {
    if let Some(id) = name.strip_prefix("session-") {
        return Some(Wanted::Session(id.parse().ok()?));
    }
    if let Some(id) = name.strip_prefix("login-") {
        return Some(Wanted::Login(id.parse().ok()?));
    }
    let (project, which) = name.strip_prefix("terminal-")?.split_once('-')?;
    which.parse::<u32>().ok()?;
    Some(Wanted::Plain {
        project: project.parse().ok()?,
    })
}

/// Asked at every start, also when the user starts again in the same terminal. Nothing
/// when the session may not start; the page has the reason from `plan_session`, or from
/// `seen_accounts` when the account is the reason. Asking for the account takes time.
pub fn start(desk: &Desk, name: &str) -> Option<Start> {
    if parcels::comes_into(desk, name) {
        return None;
    }
    let start = match wanted(name)? {
        Wanted::Session(id) => session(desk, id)?,
        Wanted::Plain { project } => {
            let start = plain(desk, project).ok()?;
            // Without it the next new session is only offered another program.
            let _ = desk.projects().map(|p| p.started_plain(project));
            start
        }
        Wanted::Login(id) => accounts::to_visit(desk, id)?,
    };
    Some(Start {
        program: start.program,
        arguments: start.arguments,
        folder: start.folder,
        variables: start.variables,
        // The panel gives the real one.
        size: Size {
            columns: 80,
            rows: 25,
        },
    })
}

/// A PowerShell with no account, in the folder of a project.
pub fn plain(desk: &Desk, project: i64) -> Result<start::Start, String> {
    if let Some(why) = desk.quiet.why_not(project) {
        return Err(why.words().into());
    }
    let folder = desk.projects()?.folder(project).map_err(crate::text)?;
    let root = &desk.launcher.store.root;
    let history = desk.trial.then(|| root.join("history.txt"));
    start::plain(root, &folder, crate::network::parent(), history.as_deref())
        .map_err(|e: DeskError| e.to_string())
}

fn session(desk: &Desk, id: i64) -> Option<start::Start> {
    let what = desk.projects().ok()?.to_start(id);
    let Ok(what) = what else {
        // Refused before `lets_start` is asked: a press is not left for later.
        desk.other_models.forgets(id);
        return None;
    };
    if what.way != Way::Terminal || !accounts::lets_start(desk, id) {
        return None;
    }
    let mut start = prepare(
        &desk.launcher.store,
        &what,
        &path(),
        crate::network::parent(),
    )
    .ok()?;
    if let Some(who) = who_approves(desk, &what, id) {
        start.arguments.extend(in_mode(who).map(Into::into));
        desk.went.started(id, start.conversation.as_deref());
    } else if what.profile.other.is_some() {
        // Not kept for a later start with a login either.
        desk.went.goes(id, None);
    }
    if what.profile.client == Client::ClaudeCode
        && what.conversation == Conversation::New
        && let Some(number) = &start.conversation
    {
        // When this is not kept, it is asked about as one that came.
        let _ = desk_parcel::began_here(&desk.launcher.store.root, number);
    }
    // Written before the start and not after it: a conversation whose number is lost cannot
    // be found again, while a number without a conversation only needs a new one.
    desk.projects()
        .ok()?
        .started(id, start.conversation.as_deref())
        .ok()?;
    match what.profile.client {
        Client::ClaudeCode => {
            let is_first = came(desk, &what.conversation) == Some(false);
            start.variables.extend(nothing_scheduled(is_first));
            let version = version(desk);
            desk.tasks.starts(id, version < INTERRUPT_SINCE);
            to_be_heard(desk, id, &what.profile.id, &mut start, version);
            if let Some(other) = &what.profile.other {
                other_models::add_to_start(&mut start.arguments, other).ok()?;
            }
            let uses = &desk.secret_uses;
            uses.tell(desk, id, Client::ClaudeCode, &mut start.arguments);
            let servers = uses.servers(desk, id).arguments();
            start.arguments.extend(servers);
        }
        // It has no terminal here: `prepare` has refused it.
        Client::OpenCode => return None,
        // In a terminal it tells nothing.
        Client::Codex => {
            desk.tasks.starts(id, false);
            desk.picture.nothing_known(id);
            let uses = &desk.secret_uses;
            uses.tell(desk, id, Client::Codex, &mut start.arguments);
            // None of his MCP servers goes here: see `gets` in `secret_use`.
        }
    }
    Some(start)
}

/// Whether the record of this conversation came with a file of a project, and then whether it was heard
/// in a terminal here already. Without a number Claude Code shows its list, and any may stand in it.
pub fn came(desk: &Desk, what: &Conversation) -> Option<bool> {
    let data = &desk.launcher.store.root;
    match what {
        Conversation::New => None,
        Conversation::Return(number) => desk_parcel::came(data, number),
        Conversation::Choose => desk_parcel::any_came(data),
    }
}

/// With a record comes what was scheduled there. Until it is heard in a terminal here nothing of that
/// works by itself. DOCUMENTED: `scheduled-tasks`, read on 2026-12-31: with this variable "any
/// already-scheduled tasks stop firing". A goal has no such switch.
pub fn nothing_scheduled(is_first: bool) -> Option<(OsString, OsString)> {
    is_first.then(|| ("CLAUDE_CODE_DISABLE_CRON".into(), "1".into()))
}

/// The number of a conversation that goes to a terminal, or nothing when it begins there; and who
/// approves in it.
type Goes = (Option<String>, Who);

/// What came from the panel of Claude Code, by its session. Only for this run of the program: after it
/// the disk knows of what was said, see [`who_approves`].
#[derive(Default)]
pub struct Went(Mutex<HashMap<i64, Goes>>);

impl Went {
    fn all(&self) -> MutexGuard<'_, HashMap<i64, Goes>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The session changes its way, or begins anew in a terminal. Nothing when no choice goes with it.
    pub fn goes(&self, id: i64, goes: Option<Goes>) {
        match goes {
            Some(goes) => self.all().insert(id, goes),
            None => self.all().remove(&id),
        };
    }

    /// Who approves in a conversation that did not begin in its terminal: it comes back to the panel.
    pub fn unsaid(&self, id: i64) -> Option<Who> {
        self.all()
            .get(&id)
            .filter(|(number, _)| number.is_none())
            .map(|(_, who)| *who)
    }

    /// „Claude сам“ is given once. In a terminal the person can leave it, and Claude Code itself knows
    /// that at the next start. The other goes on with the conversation that began.
    fn started(&self, id: i64, number: Option<&str>) {
        let mut all = self.all();
        match all.get_mut(&id) {
            Some((goes, Who::Person)) => *goes = number.map(Into::into),
            _ => drop(all.remove(&id)),
        }
    }
}

/// Who approves in a terminal that goes on with a conversation of the panel, or nothing when Claude
/// Code decides it. Without a word of ours it goes on in the mode in which it was last, and a terminal
/// can begin in `auto` by itself. DOCUMENTED: `sessions` and `permission-modes`, read on 2026-12-30.
///
/// Of the two answers the one that asks holds always, also after the closing, when the disk has it.
/// The other holds only right after the panel. A session that began in a terminal has no word of ours,
/// but for one whose record came with a file: there somebody else may have chosen the mode, and the
/// person is asked. So he is when the list of Claude Code may offer such a one. DOCUMENTED:
/// `sessions`, read on 2026-12-31: `--permission-mode` overrides the mode of the record.
pub fn who_approves(desk: &Desk, what: &ToStart, id: i64) -> Option<Who> {
    if what.way != Way::Terminal || what.profile.client != Client::ClaudeCode {
        return None;
    }
    if what.profile.other.is_some() {
        // Its start says already that the person approves, and it is said once.
        return None;
    }
    let number = match &what.conversation {
        Conversation::New => None,
        Conversation::Return(number) => Some(&**number),
        Conversation::Choose => return came(desk, &what.conversation).map(|_| Who::Person),
    };
    let now = desk.went.all().get(&id).cloned();
    one_of(number, now, || {
        let place = format!("session-{id}");
        let (number, who) =
            desk_claude_talk::handed_from(&kept::talk(desk, &place)?.folder, &place)?;
        Some((Some(number), who))
    })
    .or_else(|| came(desk, &what.conversation).map(|_| Who::Person))
}

/// `now` is of this run of the program, and `disk` of an earlier one.
fn one_of(
    number: Option<&str>,
    now: Option<Goes>,
    disk: impl FnOnce() -> Option<Goes>,
) -> Option<Who> {
    let of_it = |(one, _): &Goes| one.as_deref() == number;
    let earlier = || disk().filter(of_it).filter(|(_, who)| *who == Who::Person);
    now.filter(of_it).or_else(earlier).map(|(_, who)| who)
}

/// A session of Claude Code begins anew, from outside its conversation: „Нов разговор“ keeps who
/// approves. `what` is how it stood before.
pub fn begins_anew(app: &AppHandle, desk: &Desk, what: &ToStart, id: i64) {
    if what.profile.client != Client::ClaudeCode {
        return;
    }
    let place = format!("session-{id}");
    match what.way {
        Way::Terminal => {
            let who = who_approves(desk, what, id);
            desk.went.goes(id, who.map(|who| (None, who)));
        }
        Way::Conversation => {
            let on_disk = || desk_claude_talk::kept_who(&kept::talk(desk, &place)?.folder, &place);
            let who = desk_claude_talk::approver(app, &place).or_else(on_disk);
            desk_claude_talk::will_approve(app, &place, who);
        }
    }
}

/// The session changes its way, and who approves goes with it, also when nothing was said yet. Asked
/// while the conversation still stands in its panel.
pub fn changes_way(app: &AppHandle, desk: &Desk, id: i64, way: Way) {
    let place = format!("session-{id}");
    if way == Way::Conversation {
        desk_claude_talk::will_approve(app, &place, desk.went.unsaid(id));
        return desk.went.goes(id, None);
    }
    let goes = match desk_claude_talk::handed(app, &place) {
        Some((number, who)) => Some((Some(number), who)),
        None => desk_claude_talk::approver(app, &place).map(|who| (None, who)),
    };
    desk.went.goes(id, goes);
    desk_claude_talk::will_approve(app, &place, None);
}

pub fn in_mode(who: Who) -> [String; 2] {
    ["--permission-mode", who.name()].map(Into::into)
}

fn version(desk: &Desk) -> (u32, u32, u32) {
    match find(Client::ClaudeCode, &path()) {
        Ok(installed) if desk.picture.deaf().is_none() => desk.picture.version(desk, &installed),
        _ => (0, 0, 0),
    }
}

/// Adds the settings by which Claude Code tells its events. They are the only ones that a
/// start gives it, since it takes them once; that it does not update itself is said with
/// variables.
///
/// With them goes our status line, when the user has let it for this account.
fn to_be_heard(
    desk: &Desk,
    id: i64,
    account: &str,
    start: &mut start::Start,
    version: (u32, u32, u32),
) {
    let limits = desk.limits.starts(id, account, &mut start.variables);
    let number = start.conversation.as_deref();
    let settings = desk.picture.expect_with(id, number, version, limits);
    start.arguments.extend(settings);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::limits::Limits;
    use crate::picture::{HELPER, Picture};
    use desk_core::launch::Launcher;
    use desk_core::profile::four_logins;
    use desk_core::projects::Projects;
    use desk_core::store::Store;
    use std::fs;
    use std::path::Path;
    use std::sync::{Arc, Mutex};

    /// Claude Code takes `--settings` once, and the guards against its own update are
    /// variables, so the two cannot push each other out.
    #[test]
    fn a_start_of_claude_code_is_heard_and_still_does_not_update_itself() {
        let all = tempfile::tempdir().unwrap();
        let [root, programs, project] = ["data", "programs", "project"].map(|n| all.path().join(n));
        for folder in [&root, &programs, &project] {
            fs::create_dir(folder).unwrap();
        }
        fs::write(programs.join("claude.exe"), "never run").unwrap();
        let store = Store { root: root.clone() };
        store.prepare(&four_logins()).unwrap();
        for (with_helper, with_limits) in [(false, false), (true, false), (true, true)] {
            if with_helper {
                // Only that it is there is looked at.
                fs::write(root.join(HELPER), "never run").unwrap();
            }
            // Our status line, once the user has let it.
            let tools = root.join("tools");
            let limits = Limits::open(&root, Some(tools.clone()));
            if with_limits {
                limits.let_line("claude-work", true).unwrap();
            }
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
                projects: Projects::open(&root).map(Mutex::new),
                launcher: Launcher {
                    store: store.clone(),
                    programs: programs.clone(),
                },
                trial: true,
                accounts: Default::default(),
                look: Default::default(),
                keeps: crate::kept::Keeps::new(true),
                changes: crate::ChangesDesk::new(crate::Git::here()),
                limits: Arc::new(limits),
                quiet: Default::default(),
                secret_uses: Default::default(),
                loads: Default::default(),
                went: Default::default(),
                other_models: Default::default(),
                model_places: Default::default(),
                versions: Default::default(),
                picture,
            };
            for conversation in [
                Conversation::New,
                Conversation::Return("0199f3a2-7c11-7d02-9b1e-5a3c2f7e8d10".into()),
                Conversation::Choose,
            ] {
                let mut profiles = four_logins().into_iter();
                let what = ToStart {
                    profile: profiles.find(|p| p.client == Client::ClaudeCode).unwrap(),
                    folder: project.clone(),
                    way: Way::Terminal,
                    conversation,
                };
                let parent = [("SystemRoot".into(), r"C:\Windows".into())];
                let mut start = prepare(&store, &what, programs.as_os_str(), parent).unwrap();
                let before = start.arguments.clone();
                to_be_heard(&desk, 1, "claude-work", &mut start, (2, 1, 280));
                let guards = start.variables.iter().filter(|(name, value)| {
                    (name == "DISABLE_UPDATES" || name == "DISABLE_AUTOUPDATER") && value == "1"
                });
                assert_eq!(guards.count(), 2);
                let added = start.arguments.split_off(before.len());
                assert_eq!(start.arguments, before, "what was there stays as it is");
                assert!(!before.contains(&"--settings".into()));
                if !with_helper {
                    assert!(added.is_empty());
                    continue;
                }
                let [option, settings] = &added[..] else {
                    panic!("one option with its value")
                };
                assert_eq!(option, "--settings");
                let settings: serde_json::Value =
                    serde_json::from_str(settings.to_str().unwrap()).unwrap();
                let more = settings.as_object().unwrap().len() - 1;
                assert_eq!(
                    more,
                    usize::from(with_limits),
                    "only the events and the limits"
                );
                assert_eq!(settings["hooks"].as_object().unwrap().len(), 13);
                let on_path = |(name, value): &(OsString, OsString)| {
                    name.eq_ignore_ascii_case("PATH") && Path::new(value) == tools
                };
                assert_eq!(start.variables.iter().any(on_path), with_limits);
            }
        }
    }

    #[test]
    fn a_terminal_gets_the_choice_of_the_panel_and_the_one_that_asks_stays() {
        let of = |number: &str, who| Some((Some(number.to_owned()), who));
        for (now, disk, is) in [
            (None, None, None),
            (of("1", Who::Person), None, Some(Who::Person)),
            (
                of("1", Who::Claude),
                of("1", Who::Claude),
                Some(Who::Claude),
            ),
            // The person can have left it in the terminal.
            (None, of("1", Who::Claude), None),
            (None, of("1", Who::Person), Some(Who::Person)),
            // The terminal goes on with another conversation.
            (of("2", Who::Claude), of("2", Who::Person), None),
        ] {
            assert_eq!(one_of(Some("1"), now.clone(), || disk), is, "{now:?}");
        }
        for who in [Who::Person, Who::Claude] {
            // Nothing was said in the panel: the choice goes to the one that begins in the terminal, and
            // to no other.
            assert_eq!(one_of(None, Some((None, who)), || None), Some(who));
            assert_eq!(one_of(Some("1"), Some((None, who)), || None), None);
            assert_eq!(one_of(None, of("1", who), || of("1", who)), None);
        }
        assert_eq!(in_mode(Who::Person), ["--permission-mode", "manual"]);
        assert_eq!(in_mode(Who::Claude), ["--permission-mode", "auto"]);

        let went = Went::default();
        went.goes(1, of("1", Who::Claude));
        went.goes(2, of("2", Who::Person));
        went.started(1, Some("1"));
        went.started(2, Some("2"));
        let left: Vec<_> = went.all().keys().copied().collect();
        assert_eq!(left, [2], "„Claude сам“ is given once");
        went.goes(2, None);
        assert!(went.all().is_empty());

        went.goes(3, Some((None, Who::Person)));
        assert_eq!(went.unsaid(3), Some(Who::Person));
        went.started(3, Some("3"));
        assert_eq!(went.unsaid(3), None);
        let now = went.all().get(&3).cloned();
        assert_eq!(one_of(Some("3"), now, || None), Some(Who::Person));
    }

    #[test]
    fn only_a_session_and_a_terminal_of_a_project_have_names() {
        assert_eq!(wanted("session-17"), Some(Wanted::Session(17)));
        assert_eq!(wanted("terminal-3-2"), Some(Wanted::Plain { project: 3 }));
        assert_eq!(wanted("login-17"), Some(Wanted::Login(17)));
        for other in [
            "",
            "login-",
            "login-1-1",
            "17",
            "session-",
            "session-x",
            "session-1 2",
            "terminal-3",
            "terminal--2",
            r"terminal-3-C:\",
            "powershell",
            r"C:\Windows\System32\cmd.exe",
        ] {
            assert_eq!(wanted(other), None, "{other}");
        }
    }
}
