//! The tasks of the lead sessions: what the window tells the one `TaskDesk`, and when. What
//! may start and what is remembered is decided in the library `desk-tasks`; who hears the page
//! is the matter of its bridge.
//!
//! A word of a client is about a task only when its turn began after the task was handed over.
//! No text goes to a session from here.

use crate::Desk;
use desk_claude_state as claude;
use desk_claude_talk::{Act, Deed, Ran, Wrote};
use desk_conversation as codex;
use desk_core::profile::Client;
use desk_core::projects::Arrangement;
use desk_overview as marks;
use desk_overview_bridge::{self as overview, Diagnostic};
use desk_tasks::{FailedCheck, Heard, State, Task};
use desk_tasks_bridge::{Answer, Did, Project, Session, TaskDesk, Told, Trouble};
use desk_words::{say, text};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The word for a program that is gone in the middle of a task.
const PROGRAM_ENDED: &str = "program_ended";
/// For Codex, which gives no kind for a turn that failed.
const TURN_FAILED: &str = "turn_failed";
const SERVER_ENDED: &str = "server_ended";

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

pub struct Work {
    /// When the tasks cannot be opened, the window still can, and says why.
    desk: Result<TaskDesk, Trouble>,
    said: Mutex<Said>,
    /// The projects as they were told last: telling them writes on the disk.
    projects: Mutex<Vec<Project>>,
    /// Those whose folder holds the data of the program. They can have no tasks.
    around: Mutex<Vec<i64>>,
    /// What was refused last when the projects were told.
    trouble: Mutex<Option<Trouble>>,
}

#[derive(Default)]
struct Said {
    /// The window has ended: a program that ends with it is no failure.
    over: bool,
    /// The sessions in the middle of a turn.
    turns: HashMap<i64, Turn>,
    /// The sessions whose Claude Code is of a version that does not tell when the user
    /// interrupts it: they seem to work until their next turn is over.
    silent: HashSet<i64>,
    /// The sessions whose conversation with Claude Code has its program.
    talks: HashSet<i64>,
}

#[derive(Clone, Copy)]
struct Turn {
    stage: Stage,
    /// It began after the session got its task.
    of_task: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    /// Codex has the text and has not said yet that it began.
    Sent,
    Works,
    Waits,
}

/// What a client has just said, as the tasks need it.
enum Word {
    Sent,
    Works,
    /// What it asks for.
    Asks(String),
    Over,
    Failed(String),
    /// Its program has ended by itself.
    Gone(&'static str),
    /// Its program was ended from here.
    Closed,
    /// Nothing goes on.
    Rests,
}

/// For the page: whether there are tasks, and for the diagnostic view how many.
#[derive(Serialize)]
pub struct Standing {
    trouble: Option<Trouble>,
    /// The projects that can have no tasks, because the data of the program is in them.
    around: Vec<i64>,
    counts: Vec<(State, usize)>,
}

fn runs(task: &Task) -> bool {
    task.handed || matches!(task.state, State::Working | State::Waiting)
}

impl Work {
    /// `root` is the folder of the data. Each change of a task goes to `shown`.
    pub fn open(root: &Path, shown: overview::Desk) -> Self {
        let desk = TaskDesk::open(root, move |told| match told {
            Told::Task(task) => shown.task(task),
            Told::Gone(number) => shown.forget_task(number),
        });
        Self {
            desk: desk.map_err(Trouble::from),
            said: Mutex::default(),
            projects: Mutex::default(),
            around: Mutex::default(),
            trouble: Mutex::default(),
        }
    }

    /// For the plugin that serves the page.
    pub fn desk(&self) -> Option<TaskDesk> {
        self.desk.as_ref().ok().cloned()
    }

    pub fn all(&self) -> Vec<Task> {
        self.desk.as_ref().map_or_else(|_| vec![], TaskDesk::tasks)
    }

    /// The projects and the sessions as they are now, at the start and after each change.
    pub fn renew(&self, now: &Arrangement, accounts: &BTreeMap<String, String>) {
        let Ok(desk) = &self.desk else { return };
        let sessions: Vec<_> = told(now, accounts);
        // Closed by the user in the middle of its task. An answer that is there stays.
        for task in desk.tasks().iter().filter(|task| runs(task)) {
            let open = sessions.iter().any(|s| s.number == task.worker.session);
            if !open && unanswered(desk, task) {
                let _ = desk.stop(task.number);
            }
        }
        let projects: Vec<_> = now.projects.iter().map(project).collect();
        let mut before = lock(&self.projects);
        if *before != projects {
            let refused = |one: &&Project| {
                matches!(
                    desk.set_projects([(*one).clone()]),
                    Err(desk_tasks::Error::InsideProject)
                )
            };
            // All in one call: a project that is not among them would be forgotten.
            let mut answer = desk.set_projects(projects.clone());
            let mut around = vec![];
            if let Err(desk_tasks::Error::InsideProject) = answer {
                around = projects.iter().filter(refused).map(|p| p.number).collect();
                let rest = projects.iter().filter(|p| !around.contains(&p.number));
                answer = desk.set_projects(rest.cloned().collect::<Vec<_>>());
            }
            *lock(&self.around) = around;
            *before = if answer.is_ok() { projects } else { vec![] };
            *lock(&self.trouble) = answer.err().map(Trouble::from);
        }
        drop(before);
        desk.set_sessions(sessions);
    }

    /// The user removes the project, and its tasks go with it. Refused, with a sentence, while
    /// one of them is in work.
    pub fn forget(&self, project: i64) -> Result<(), String> {
        let Ok(desk) = &self.desk else { return Ok(()) };
        match desk.forget_project(project) {
            // It was never told: it is around the data of the program.
            Ok(()) | Err(desk_tasks::Error::NoProject) => {
                lock(&self.projects).retain(|p| p.number != project);
                lock(&self.around).retain(|number| *number != project);
                Ok(())
            }
            Err(desk_tasks::Error::Not(_)) => Err(
                text("Проектът не е махнат: в него има задача, която е подадена, работи или те чака. \
                 Приключи я или я спри и опитай пак.", "The project was not removed: it has a task that is handed over, is working or needs you. \
                 Finish it or stop it and try again.")
                    .into(),
            ),
            Err(_) => Err(text("Проектът не е махнат: задачите му не можаха да се изтрият.", "The project was not removed: its tasks could not be deleted.").into()),
        }
    }

    /// Whether a text may go to the session now, or a sentence for the user.
    pub fn rests(&self, session: i64) -> Result<(), String> {
        let said = lock(&self.said);
        let words = match said.turns.get(&session).map(|turn| turn.stage) {
            None => return Ok(()),
            Some(Stage::Waits) => text(
                "Сесията чака отговор от теб. Отговори ѝ и опитай, когато приключи.",
                "The session is waiting for an answer from you. Answer it and try when it has finished.",
            ),
            Some(Stage::Works) if said.silent.contains(&session) => text(
                "Сесията работи сега. Изчакай да приключи и опитай пак. Ако си я спрял с Esc: този \
                 Claude Code не го казва, затова ѝ напиши нещо и изчакай отговора.",
                "The session is working now. Wait for it to finish and try again. If you stopped it with Esc: this \
                 Claude Code does not say so, so write something to it and wait for the answer.",
            ),
            Some(Stage::Sent | Stage::Works) => text(
                "Сесията работи сега. Изчакай да приключи и опитай пак.",
                "The session is working now. Wait for it to finish and try again.",
            ),
        };
        Err(words.into())
    }

    /// Whether a task is handed to the session or in work there.
    pub fn has_task(&self, session: i64) -> bool {
        let Ok(desk) = &self.desk else { return false };
        desk.tasks().iter().any(|task| has(session, task))
    }

    /// Before a start of its program: what it did before says nothing of the new one.
    /// `silent`: it will not tell when the user interrupts it.
    pub fn starts(&self, session: i64, silent: bool) {
        let mut said = lock(&self.said);
        said.turns.remove(&session);
        if silent {
            said.silent.insert(session);
        } else {
            said.silent.remove(&session);
        }
    }

    /// The window has interrupted it at the user's press. Not every version says so itself.
    fn stopped(&self, session: i64) {
        lock(&self.said).turns.remove(&session);
    }

    /// What Claude Code says, after the picture has heard it.
    pub fn claude(&self, session: i64, state: &claude::State) {
        use claude::State::*;
        self.hear(
            session,
            match state {
                NotKnown | Ready => Word::Rests,
                Works => Word::Works,
                Waits { what, .. } => Word::Asks(question(match what {
                    claude::For::Permission { tool } => {
                        marks::For::Permission { tool: tool.clone() }
                    }
                    claude::For::Answer => marks::For::Answer,
                    claude::For::Plan => marks::For::Plan,
                    claude::For::Server => marks::For::Server,
                    claude::For::Something => marks::For::Something,
                })),
                Over { .. } => Word::Over,
                Failed { why } => Word::Failed(why.clone()),
                Ended { .. } => Word::Gone(PROGRAM_ENDED),
            },
        );
    }

    /// How a conversation with Codex stands. `None` when its place was closed.
    pub fn codex(&self, session: i64, now: Option<&codex::Standing>) {
        let Some(now) = now else {
            return self.hear(session, Word::Closed);
        };
        match now.server {
            codex::Server::Starting => return self.hear(session, Word::Rests),
            codex::Server::Ended { asked: true, .. } => return self.hear(session, Word::Closed),
            codex::Server::Failed | codex::Server::Ended { .. } => {
                return self.hear(session, Word::Gone(SERVER_ENDED));
            }
            codex::Server::Alive => {}
        }
        if now.waiting > 0 {
            // The request may be the first that is heard of the turn.
            if now.turn.is_some() && self.rests(session).is_ok() {
                self.hear(session, Word::Works);
            }
            return self.hear(session, Word::Asks(question(marks::For::Codex)));
        }
        self.hear(
            session,
            match (now.turn, now.last) {
                (Some(codex::Turn::Asked), _) => Word::Sent,
                (Some(codex::Turn::Works | codex::Turn::Stops), _) => Word::Works,
                (None, Some(codex::LastTurn::Failed)) => Word::Failed(TURN_FAILED.into()),
                (None, Some(codex::LastTurn::Lost)) => Word::Failed(SERVER_ENDED.into()),
                (None, _) => Word::Over,
            },
        );
    }

    /// How a conversation with Claude Code stands, and the same in the words of its terminal.
    /// `None` when its place was closed.
    pub fn claude_talk(
        &self,
        session: i64,
        now: Option<&desk_claude_talk::Standing>,
        state: &claude::State,
    ) {
        use desk_claude_talk::{Server, Turn};
        let Some(now) = now else {
            lock(&self.said).talks.remove(&session);
            return self.hear(session, Word::Closed);
        };
        let ran = match now.server {
            Server::Starting => false,
            Server::Alive => !lock(&self.said).talks.insert(session),
            Server::Failed | Server::Ended { .. } => lock(&self.said).talks.remove(&session),
        };
        let word = match now.server {
            Server::Failed | Server::Ended { asked: false, .. } => Word::Gone(PROGRAM_ENDED),
            Server::Ended { .. } if ran => Word::Closed,
            // It has not started yet: after the question about the folder, and when the check of
            // the account has held it.
            Server::Ended { .. } if now.waiting == 0 => Word::Rests,
            Server::Alive if now.turn == Some(Turn::Asked) && now.waiting == 0 => Word::Sent,
            _ => {
                // The request may be the first that is heard of the turn.
                if now.waiting > 0 && now.turn.is_some() && self.rests(session).is_ok() {
                    self.hear(session, Word::Works);
                }
                return self.claude(session, state);
            }
        };
        self.hear(session, word);
    }

    /// Something that a conversation of the session did has ended. `exact`: its program says of each
    /// command where that one ran, and not where the session began.
    pub fn did(&self, session: i64, deed: Deed, exact: bool) {
        let did = seen(deed.act, exact, deed.helper, deed.at as i64);
        if let (Ok(desk), Some(did)) = (&self.desk, did) {
            desk.did(session, deed.turn as i64, did);
        }
    }

    /// The checks of the tasks of a project that failed and that nothing has mended since.
    pub fn failed_checks(&self, project: i64) -> Vec<FailedCheck> {
        let desk = self.desk.as_ref().ok();
        desk.and_then(|desk| desk.failed_checks(project, 0).ok())
            .unwrap_or_default()
    }

    /// The program in the terminal of the session is gone. For one that tells nothing itself.
    pub fn ended(&self, session: i64) {
        self.hear(session, Word::Gone(PROGRAM_ENDED));
    }

    fn hear(&self, session: i64, word: Word) {
        let mut said = lock(&self.said);
        if said.over {
            return;
        }
        let turn = said.turns.get(&session).copied();
        let mut now = |stage, of_task| {
            said.turns.insert(session, Turn { stage, of_task });
        };
        let Ok(desk) = &self.desk else { return };
        // What the tasks refuse stays as it was: there is nobody to tell it to.
        let works = || matches!(desk.works(session), Ok(Heard::Changed | Heard::Same));
        let of_task = turn.is_some_and(|turn| turn.of_task);
        match word {
            Word::Sent => {
                if turn.is_none() {
                    now(Stage::Sent, desk.tasks().iter().any(|t| has(session, t)));
                }
            }
            // The first word of a turn decides whose it is.
            Word::Works => now(Stage::Works, (turn.is_none() || of_task) && works()),
            Word::Asks(question) => {
                now(Stage::Waits, of_task);
                if of_task {
                    let _ = desk.asks(session, &question);
                }
            }
            Word::Over => {
                said.turns.remove(&session);
                if of_task {
                    // An interrupted question is no question any more.
                    works();
                    // Refused for a session that is not the lead one.
                    let aside = waits_for_others(desk, session)
                        && matches!(desk.steps_aside(session), Ok(Heard::Changed | Heard::Same));
                    if !aside {
                        // Neither client gives the window its text here: the user marks it.
                        let _ = desk.answered(session, Answer::default());
                    }
                }
            }
            Word::Failed(why) => {
                said.turns.remove(&session);
                if of_task {
                    let _ = desk.failed(session, &why);
                }
            }
            Word::Gone(why) => {
                said.turns.remove(&session);
                if self.is_cut_short(session) {
                    let _ = desk.failed(session, why);
                }
            }
            Word::Closed => {
                said.turns.remove(&session);
                for task in desk.tasks().iter().filter(|t| has(session, t)) {
                    if unanswered(desk, task) {
                        let _ = desk.stop(task.number);
                    }
                }
            }
            Word::Rests => {
                said.turns.remove(&session);
            }
        }
    }

    fn is_cut_short(&self, session: i64) -> bool {
        let Ok(desk) = &self.desk else { return false };
        let tasks = desk.tasks();
        tasks.iter().any(|t| has(session, t) && unanswered(desk, t))
    }

    /// For the diagnostic view, as the library of the marks counts them.
    pub fn numbers(&self, processes: usize) -> Diagnostic {
        let tasks = self.all();
        let count = |is: fn(&Task) -> bool| tasks.iter().filter(|t| is(t)).count();
        Diagnostic {
            processes,
            in_work: count(|t| t.state == State::Working && !t.aside),
            handed: count(|t| t.handed),
            in_queue: count(|t| t.state == State::Queued && !t.handed),
        }
    }

    /// After the picture, and before the programs end. Nothing is heard after it; what was
    /// stored is on the disk already.
    pub fn close(&self) {
        lock(&self.said).over = true;
    }

    fn standing(&self) -> Standing {
        let mut counts: Vec<(State, usize)> = vec![];
        for task in self.all() {
            match counts.iter_mut().find(|(state, _)| *state == task.state) {
                Some((_, count)) => *count += 1,
                None => counts.push((task.state, 1)),
            }
        }
        Standing {
            trouble: self
                .desk
                .as_ref()
                .err()
                .cloned()
                .or_else(|| lock(&self.trouble).clone()),
            around: lock(&self.around).clone(),
            counts,
        }
    }
}

/// A command that says nothing of itself, because it did not run, was cut, or goes on, can still have
/// changed the folder.
fn seen(act: Act, exact: bool, helper: bool, at: i64) -> Option<Did> {
    match act {
        Act::Ran {
            command,
            folder,
            began,
            end: end @ (Ran::Good | Ran::Failed),
            code,
        } => Some(Did::Ran {
            command,
            folder,
            exact,
            helper,
            good: end == Ran::Good,
            code,
            began: began as i64,
            at,
        }),
        Act::Ran { command, .. } => desk_tasks::moves(&command).then_some(Did::Moved),
        Act::Wrote { files } => {
            let names = |one: Wrote| [Some(one.path), one.to];
            let files = files.into_iter().flat_map(names).flatten().collect();
            Some(Did::Wrote { files, at })
        }
        Act::Moved => Some(Did::Moved),
    }
}

fn has(session: i64, task: &Task) -> bool {
    task.worker.session == session && runs(task)
}

/// Whether the end of its session cuts it short: it has not answered, and does not wait for
/// the results of others.
fn unanswered(desk: &TaskDesk, task: &Task) -> bool {
    !task.aside && desk.task(task.number).is_ok_and(|now| now.answer.is_none())
}

/// Whether the project has tasks to be done that do not themselves wait for that of the session.
fn waits_for_others(desk: &TaskDesk, session: i64) -> bool {
    let tasks = desk.tasks();
    let Some(own) = tasks.iter().find(|t| has(session, t)) else {
        return false;
    };
    let mut behind = vec![own.number];
    while let Some(more) = tasks
        .iter()
        .find(|t| !behind.contains(&t.number) && t.depends.iter().any(|on| behind.contains(on)))
    {
        behind.push(more.number);
    }
    let open = |t: &Task| {
        t.project == own.project
            && !behind.contains(&t.number)
            && matches!(
                t.state,
                State::Queued | State::Working | State::Waiting | State::Review
            )
    };
    tasks.iter().any(open)
}

/// The words of the mark, as a sentence that is true also in the list of the tasks. What
/// Codex asks to run is not among them: that text stays in memory.
fn question(what: marks::For) -> String {
    if what == marks::For::Answer {
        return text(
            "Сесията ти зададе въпрос. Отговори ѝ там.",
            "The session asked you a question. Answer it there.",
        )
        .into();
    }
    let words = marks::State::Waits { what, more: 0 }.words();
    match words.split_once(": ") {
        Some((_, what)) => say!(
            "Отговори в сесията: {what}",
            "Answer in the session: {what}"
        ),
        None => text("Отговори в сесията", "Answer in the session").into(),
    }
}

fn project(one: &desk_core::projects::Project) -> Project {
    Project {
        number: one.id,
        folder: one.folder.clone(),
        // Kept also while it is closed: it is still the one that the user named.
        lead: one.sessions.sessions.iter().find(|s| s.lead).map(|s| s.id),
    }
}

/// The sessions that are not closed.
fn told(now: &Arrangement, accounts: &BTreeMap<String, String>) -> Vec<Session> {
    let all = now.projects.iter().flat_map(|project| {
        let open = project.sessions.sessions.iter().filter(|s| !s.closed);
        // OpenCode takes no tasks yet.
        let open = open.filter(|s| s.program != Client::OpenCode.facts().name);
        // The files that a task names and checks are those of the project, and not of a copy.
        let open = open.filter(|s| s.copy.is_none());
        open.map(|s| Session {
            number: s.id,
            project: project.id,
            name: Some(s.name.clone()),
            program: s.program.clone(),
            account: s.profile.clone(),
            account_name: accounts.get(&s.profile).unwrap_or(&s.profile).clone(),
        })
    });
    all.collect()
}

type Held<'a> = tauri::State<'a, Arc<Desk>>;

#[tauri::command(async)]
pub fn tasks_standing(desk: Held<'_>) -> Standing {
    desk.tasks.standing()
}

/// How many tasks go with a project.
#[tauri::command(async)]
pub fn count_tasks(desk: Held<'_>, project: i64) -> usize {
    desk.tasks
        .all()
        .iter()
        .filter(|t| t.project == project)
        .count()
}

/// After an interruption of the session by the page.
#[tauri::command(async)]
pub fn session_stopped(desk: Held<'_>, id: i64) {
    desk.tasks.stopped(id);
}

/// Asked before a text of the tasks goes to a session.
#[tauri::command(async)]
pub fn session_rests(desk: Held<'_>, id: i64) -> Result<(), String> {
    if let Some(why) = crate::parcels::why_not(&desk, &format!("session-{id}")) {
        return Err(why.into());
    }
    desk.tasks.rests(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts;
    use crate::paper::Paper;
    use crate::picture::{Outlet, Picture};
    use claude::State as Doing;
    use desk_core::launch::Launcher;
    use desk_core::profile::{Client, four_logins};
    use desk_core::programs::find;
    use desk_core::projects::Projects;
    use desk_core::start::Way;
    use desk_core::store::Store;
    use desk_overview_bridge::{Update, Word as Telling};
    use desk_tasks::{Cause, Draft, Outcome, Proof, Take};
    use std::fs;
    use std::path::PathBuf;
    use std::time::Duration;

    struct Place {
        _all: tempfile::TempDir,
        root: PathBuf,
        project: i64,
        /// The first is the lead one.
        sessions: Vec<i64>,
    }

    /// One project with a lead session and two others. Nothing is started.
    fn place() -> Place {
        let all = tempfile::tempdir().unwrap();
        let [root, project] = ["data", "Магазин"].map(|n| all.path().join(n));
        for folder in [&root, &project] {
            fs::create_dir(folder).unwrap();
        }
        fs::write(root.join("claude.exe"), "never run").unwrap();
        Store { root: root.clone() }
            .prepare(&four_logins())
            .unwrap();
        let mut projects = Projects::open(&root).unwrap();
        let project = projects.add(&project).unwrap();
        let claude = find(Client::ClaudeCode, root.as_os_str()).unwrap();
        let sessions = [(); 3].map(|()| {
            let made = projects.add_session(project, "claude-work", Way::Terminal, &claude);
            made.unwrap().chosen.unwrap()
        });
        projects.set_lead(sessions[0], true).unwrap();
        Place {
            _all: all,
            root,
            project,
            sessions: sessions.into(),
        }
    }

    impl Place {
        /// In the order of `main`.
        fn open(&self) -> Desk {
            let projects = Projects::open(&self.root).unwrap();
            let known = projects.arrangement().unwrap();
            let outlet = Outlet::Paper(Paper::new(&self.root));
            let (picture, _) = Picture::new(outlet, &self.root, &self.root);
            let tasks = Work::open(&self.root, picture.shown());
            tasks.renew(&known, &BTreeMap::new());
            picture.begin(&self.root, Some(&known), BTreeMap::new(), &tasks.all());
            Desk {
                own_opencode: Default::default(),
                projects: Ok(Mutex::new(projects)),
                launcher: Launcher {
                    store: Store {
                        root: self.root.clone(),
                    },
                    programs: self.root.clone(),
                },
                trial: true,
                accounts: accounts::Accounts::default(),
                look: crate::look::Now::default(),
                keeps: crate::kept::Keeps::new(true),
                changes: crate::ChangesDesk::new(crate::Git::here()),
                limits: Default::default(),
                quiet: Default::default(),
                secret_uses: Default::default(),
                went: Default::default(),
                other_models: Default::default(),
                model_places: Default::default(),
                versions: Default::default(),
                picture,
                tasks,
                tables: crate::tables::Tables::open(&self.root),
                ideas: desk_ideas::Ideas::new(&self.root),
                boards: crate::board::Boards::new(&self.root),
                harness: desk_harness::Offers::new(&self.root),
                days: crate::day::Days::new(&self.root),
                project_versions: crate::versions::Work::new(&self.root, &self.root),
                loads: crate::load::Loads::default(),
            }
        }
    }

    impl Work {
        fn real(&self) -> &TaskDesk {
            self.desk.as_ref().ok().unwrap()
        }

        /// One task for a session, behind others.
        fn make(&self, p: &Place, name: &str, session: i64, behind: &[&str]) -> i64 {
            let names: Vec<_> = self.all().into_iter().map(|t| (t.name, t.number)).collect();
            let number = |name: &&str| names.iter().find(|(n, _)| n == name).unwrap().1;
            let draft = Draft {
                name: name.into(),
                goal: "Прочети".into(),
                expected: "Списък".into(),
                files: vec![],
                depends: behind.iter().map(|b| format!("#{}", number(b))).collect(),
                accept: vec!["Има списък".into()],
            };
            let made = self
                .real()
                .approve(name, p.project, vec![(draft, session, false)]);
            made.ok().unwrap()[0]
        }

        fn hand(&self, number: i64) {
            let took = self.real().take(number).unwrap();
            assert!(matches!(took, Take::Taken(_)), "{took:?}");
        }

        fn state(&self, number: i64) -> (State, bool) {
            let task = self.all().into_iter().find(|t| t.number == number).unwrap();
            (task.state, task.handed)
        }

        fn has_answered(&self, number: i64) -> bool {
            self.real().task(number).ok().unwrap().answer.is_some()
        }

        fn why(&self, number: i64) -> (Option<Cause>, Option<String>) {
            let task = self.all().into_iter().find(|t| t.number == number).unwrap();
            (task.cause, task.failure)
        }
    }

    fn over() -> Doing {
        Doing::Over {
            how: claude::End::Done,
            background: 0,
        }
    }

    fn wants(tool: &str) -> Doing {
        let tool = Some(tool.into());
        Doing::Waits {
            what: claude::For::Permission { tool },
            more: 0,
        }
    }

    fn conversation() -> codex::Standing {
        codex::Standing {
            place: "session-1".into(),
            waiting: 0,
            server: codex::Server::Alive,
            turn: None,
            conversation: None,
            last: None,
            approves: Default::default(),
        }
    }

    /// The picture as soon as it has this many rows, and what still comes after that. On a busy
    /// computer the change that is on its way takes its time: then what is there is the answer.
    fn whole(desk: &Desk, rows: usize) -> Update {
        let (to, from) = std::sync::mpsc::channel();
        let shown = desk.picture.shown();
        shown.watch("test", move |word| to.send(word).is_ok());
        // The first is what the pages have; the change that is on its way comes after it.
        let mut all: Option<Update> = None;
        let patience = |all: &Option<Update>| match all {
            Some(all) if all.rows.len() == rows => Duration::from_millis(400),
            _ => Duration::from_secs(20),
        };
        while let Ok(Telling::Picture(next)) = from.recv_timeout(patience(&all)) {
            let all = all.get_or_insert_default();
            if next.whole {
                *all = next;
            } else {
                all.rows
                    .retain(|r| next.rows.iter().all(|n| n.key != r.key));
                all.rows.extend(next.rows);
                if let Some(order) = next.order {
                    all.rows.retain(|r| order.contains(&r.key));
                }
            }
        }
        all.unwrap()
    }

    #[test]
    fn the_words_of_claude_code_move_the_task_of_its_session() {
        let p = place();
        let desk = p.open();
        let (work, session) = (&desk.tasks, p.sessions[1]);
        let task = work.make(&p, "Каталог", session, &[]);
        // Without a task in its hands the session tells the tasks nothing.
        for state in [Doing::Works, wants("Bash"), over()] {
            work.claude(session, &state);
        }
        assert_eq!(work.state(task), (State::Queued, false));

        work.hand(task);
        work.claude(session, &Doing::Ready);
        assert_eq!(
            work.state(task),
            (State::Queued, true),
            "the user has not sent it"
        );
        work.claude(session, &Doing::Works);
        assert_eq!(work.state(task), (State::Working, false));
        work.claude(session, &wants("Bash"));
        assert_eq!(work.state(task), (State::Waiting, false));
        let asked = work.real().task(task).ok().unwrap().task.question;
        assert_eq!(
            asked.as_deref(),
            Some("Отговори в сесията: разрешение за Bash")
        );
        work.claude(session, &Doing::Works);
        assert_eq!(work.state(task), (State::Working, false));
        assert!(!work.has_answered(task));
        work.claude(session, &over());
        assert_eq!(work.state(task), (State::Working, false));
        assert!(work.has_answered(task));
        // The user writes to it again.
        work.claude(session, &Doing::Works);
        assert!(!work.has_answered(task));
        work.claude(
            session,
            &Doing::Failed {
                why: "rate_limit".into(),
            },
        );
        assert_eq!(work.state(task).0, State::Failed);
        assert_eq!(work.why(task).1.as_deref(), Some("rate_limit"));
    }

    /// Esc at a request: the session does not wait any more, and neither does its task.
    #[test]
    fn a_question_that_was_interrupted_is_no_question() {
        let p = place();
        let desk = p.open();
        let task = desk.tasks.make(&p, "Каталог", p.sessions[1], &[]);
        desk.tasks.hand(task);
        let how = claude::End::Interrupted;
        for state in [
            Doing::Works,
            wants("Bash"),
            Doing::Over { how, background: 0 },
        ] {
            desk.tasks.claude(p.sessions[1], &state);
        }
        assert_eq!(desk.tasks.state(task), (State::Working, false));
        assert!(desk.tasks.has_answered(task));
    }

    #[test]
    fn a_session_in_a_turn_gets_no_text_and_that_turn_is_not_of_the_task() {
        let p = place();
        let desk = p.open();
        let (work, session) = (&desk.tasks, p.sessions[1]);
        let task = work.make(&p, "Каталог", session, &[]);
        assert!(work.rests(session).is_ok(), "nothing is known of it");
        work.claude(session, &Doing::Works);
        assert!(work.rests(session).unwrap_err().contains("работи"));
        work.claude(session, &wants("Bash"));
        assert!(work.rests(session).unwrap_err().contains("чака"));
        assert!(work.rests(p.sessions[2]).is_ok());

        // The page takes the task before it asks: what the session still says is of before.
        work.hand(task);
        for state in [Doing::Works, wants("Edit"), Doing::Works, over()] {
            work.claude(session, &state);
            assert_eq!(work.state(task), (State::Queued, true));
        }
        assert!(work.rests(session).is_ok());
        work.claude(session, &Doing::Works);
        assert_eq!(work.state(task), (State::Working, false));
        // A new start of the program begins from nothing.
        work.starts(session, false);
        assert!(work.rests(session).is_ok());
        assert_eq!(work.state(task), (State::Working, false));
        work.claude(session, &Doing::Works);
        assert!(!work.rests(session).unwrap_err().contains("Esc"));
        work.stopped(session);
        assert!(work.rests(session).is_ok(), "The user stopped it from here");
        // An older version keeps silent about Esc, so the sentence says it.
        work.starts(session, true);
        work.claude(session, &Doing::Works);
        assert!(work.rests(session).unwrap_err().contains("Esc"));
    }

    #[test]
    fn a_conversation_with_codex_moves_its_task_the_same_way() {
        let p = place();
        let desk = p.open();
        let (work, session) = (&desk.tasks, p.sessions[1]);
        let task = work.make(&p, "Каталог", session, &[]);
        let mut now = conversation();
        now.last = Some(codex::LastTurn::Done);
        work.hand(task);
        work.codex(session, Some(&now));
        assert_eq!(
            work.state(task),
            (State::Queued, true),
            "that was an earlier turn"
        );
        now.turn = Some(codex::Turn::Asked);
        work.codex(session, Some(&now));
        assert_eq!(work.state(task), (State::Queued, true));
        assert!(work.rests(session).is_err(), "Codex has the text already");
        now.turn = Some(codex::Turn::Works);
        work.codex(session, Some(&now));
        assert_eq!(work.state(task), (State::Working, false));
        now.waiting = 1;
        work.codex(session, Some(&now));
        assert_eq!(work.state(task), (State::Waiting, false));
        let asked = work.real().task(task).ok().unwrap().task.question;
        assert_eq!(
            asked.as_deref(),
            Some("Отговори в сесията: искане от Codex")
        );
        now.waiting = 0;
        work.codex(session, Some(&now));
        now.turn = None;
        work.codex(session, Some(&now));
        assert!(work.has_answered(task));

        // A request can be the first that is heard of a turn.
        let other = work.make(&p, "Проверка", p.sessions[2], &[]);
        work.hand(other);
        now = conversation();
        now.turn = Some(codex::Turn::Works);
        now.waiting = 2;
        work.codex(p.sessions[2], Some(&now));
        assert_eq!(work.state(other), (State::Waiting, false));
        now.server = codex::Server::Ended {
            asked: false,
            code: None,
            last_words: String::new(),
        };
        work.codex(p.sessions[2], Some(&now));
        assert_eq!(work.state(other).0, State::Failed);
        assert_eq!(work.why(other).1.as_deref(), Some("server_ended"));
    }

    /// The state is made from the standing in `talks_of_claude`.
    fn talk(server: desk_claude_talk::Server) -> desk_claude_talk::Standing {
        desk_claude_talk::Standing {
            place: "session-1".into(),
            waiting: 0,
            server,
            turn: None,
            conversation: None,
            last: None,
            who: desk_claude_talk::Who::Person,
            handed: false,
            background: 0,
        }
    }

    fn talk_ended(asked: bool) -> desk_claude_talk::Standing {
        talk(desk_claude_talk::Server::Ended {
            asked,
            code: None,
            last_words: String::new(),
        })
    }

    #[test]
    fn a_conversation_with_claude_code_moves_its_task_the_same_way() {
        use desk_claude_talk::{Server, Turn};
        let p = place();
        let desk = p.open();
        let (work, session) = (&desk.tasks, p.sessions[1]);
        let task = work.make(&p, "Каталог", session, &[]);
        work.hand(task);
        // The question about the folder, the yes, and the start: the text is still not sent.
        let folder = Doing::Waits {
            what: claude::For::Something,
            more: 0,
        };
        let mut now = talk_ended(true);
        now.waiting = 1;
        work.claude_talk(session, Some(&now), &folder);
        now.waiting = 0;
        work.claude_talk(session, Some(&now), &Doing::Ended { why: None });
        let starts = talk(Server::Starting);
        work.claude_talk(session, Some(&starts), &Doing::NotKnown);
        // The account was not the right one. The user tries again.
        work.claude_talk(session, Some(&now), &Doing::Ended { why: None });
        work.claude_talk(session, Some(&starts), &Doing::NotKnown);
        now = talk(Server::Alive);
        work.claude_talk(session, Some(&now), &Doing::Ready);
        assert_eq!(work.state(task), (State::Queued, true));
        assert_eq!(work.rests(session), Ok(()));

        now.turn = Some(Turn::Asked);
        work.claude_talk(session, Some(&now), &Doing::Ready);
        assert_eq!(work.state(task), (State::Queued, true));
        assert!(work.rests(session).is_err(), "Claude has the text already");
        // A request can be the first that is heard of a turn.
        now.turn = Some(Turn::Works);
        now.waiting = 1;
        work.claude_talk(session, Some(&now), &wants("Bash"));
        assert_eq!(work.state(task), (State::Waiting, false));
        let asked = work.real().task(task).ok().unwrap().task.question;
        assert_eq!(
            asked.as_deref(),
            Some("Отговори в сесията: разрешение за Bash")
        );
        now.waiting = 0;
        work.claude_talk(session, Some(&now), &Doing::Works);
        assert_eq!(work.state(task), (State::Working, false));
        now.turn = None;
        work.claude_talk(session, Some(&now), &over());
        assert!(work.has_answered(task));
    }

    #[test]
    fn a_conversation_with_claude_code_that_fell_fails_its_task_and_one_that_the_user_ends_does_not()
     {
        use desk_claude_talk::{Server, Turn};
        let ends = |now: Option<desk_claude_talk::Standing>, state: Doing| {
            let p = place();
            let desk = p.open();
            let (work, session) = (&desk.tasks, p.sessions[1]);
            let task = work.make(&p, "Каталог", session, &[]);
            work.hand(task);
            let mut works = talk(Server::Alive);
            works.turn = Some(Turn::Works);
            work.claude_talk(session, Some(&works), &Doing::Works);
            assert_eq!(work.state(task), (State::Working, false));
            work.claude_talk(session, now.as_ref(), &state);
            let (cause, why) = work.why(task);
            (work.state(task).0, cause, why)
        };
        let failed = |why: &str| Doing::Failed { why: why.into() };
        let ended = || Doing::Ended { why: None };
        let person = (State::Interrupted, Some(Cause::Person), None);
        assert_eq!(ends(Some(talk_ended(true)), ended()), person);
        assert_eq!(ends(None, ended()), person);
        let (state, _, why) = ends(Some(talk_ended(false)), failed("process_ended"));
        assert_eq!(
            (state, why.as_deref()),
            (State::Failed, Some("program_ended"))
        );
        // A turn that failed, while the program stays.
        let (state, _, why) = ends(Some(talk(Server::Alive)), failed("rate_limit"));
        assert_eq!((state, why.as_deref()), (State::Failed, Some("rate_limit")));
    }

    #[test]
    fn a_turn_of_codex_that_failed_is_a_failed_task_and_a_closed_place_is_not() {
        let p = place();
        let desk = p.open();
        let work = &desk.tasks;
        let [failed, closed] = [1, 2].map(|n| {
            let task = work.make(&p, &format!("Задача {n}"), p.sessions[n], &[]);
            work.hand(task);
            let mut now = conversation();
            now.turn = Some(codex::Turn::Works);
            work.codex(p.sessions[n], Some(&now));
            task
        });
        let mut now = conversation();
        now.last = Some(codex::LastTurn::Failed);
        work.codex(p.sessions[1], Some(&now));
        assert_eq!(work.state(failed).0, State::Failed);
        work.codex(p.sessions[2], None);
        assert_eq!(work.state(closed).0, State::Interrupted);
        assert_eq!(work.why(closed).0, Some(Cause::Person));
    }

    #[test]
    fn the_lead_session_steps_aside_only_for_work_that_does_not_wait_for_it() {
        let p = place();
        let desk = p.open();
        let work = &desk.tasks;
        let [lead, one, _] = p.sessions[..] else {
            panic!("three sessions")
        };
        let own = work.make(&p, "Разпределение", lead, &[]);
        let behind = work.make(&p, "След нея", one, &["Разпределение"]);
        let turn = |session| {
            work.claude(session, &Doing::Works);
            work.claude(session, &over());
        };
        work.hand(own);
        turn(lead);
        assert!(work.has_answered(own), "the other one waits for this one");
        let aside = |number| {
            let all = work.all();
            all.into_iter().find(|t| t.number == number).unwrap().aside
        };
        assert!(!aside(own));
        let free = work.make(&p, "Каталог", p.sessions[2], &[]);
        turn(lead);
        assert!(aside(own));
        assert_eq!(work.numbers(7).in_work, 0);
        work.hand(free);
        turn(p.sessions[2]);
        assert!(!aside(free), "only the lead one can");
        assert!(work.has_answered(free));
        // Its program may end now: it waits, and nothing is cut short.
        work.ended(lead);
        assert_eq!(work.state(own).0, State::Working);
        assert_eq!(work.state(behind), (State::Queued, false));
        work.claude(lead, &Doing::Works);
        assert!(!aside(own));
    }

    #[test]
    fn a_program_that_ends_before_the_answer_fails_its_task_and_after_it_does_not() {
        let p = place();
        let desk = p.open();
        let work = &desk.tasks;
        let [_, one, other] = p.sessions[..] else {
            panic!("three sessions")
        };
        let cut = work.make(&p, "Каталог", one, &[]);
        let kept = work.make(&p, "Проверка", other, &[]);
        work.hand(cut);
        work.hand(kept);
        work.claude(other, &Doing::Works);
        work.claude(other, &over());
        for session in [one, other] {
            work.claude(session, &Doing::Ended { why: None });
            work.ended(session);
        }
        assert_eq!(
            work.state(cut).0,
            State::Failed,
            "its text went with the program"
        );
        assert_eq!(work.state(kept).0, State::Working);
        assert!(work.has_answered(kept));
    }

    #[test]
    fn a_session_that_the_user_closes_stops_its_task_unless_it_has_answered() {
        let p = place();
        let desk = p.open();
        let work = &desk.tasks;
        let [_, one, other] = p.sessions[..] else {
            panic!("three sessions")
        };
        let cut = work.make(&p, "Каталог", one, &[]);
        let kept = work.make(&p, "Проверка", other, &[]);
        for (task, session) in [(cut, one), (kept, other)] {
            work.hand(task);
            work.claude(session, &Doing::Works);
        }
        work.claude(other, &over());
        for session in [one, other] {
            desk.change(|projects| projects.close_session(session))
                .unwrap();
        }
        assert_eq!(work.state(cut).0, State::Interrupted);
        assert_eq!(work.why(cut).0, Some(Cause::Person));
        assert_eq!(work.state(kept).0, State::Working);
        assert!(work.has_answered(kept));
    }

    #[test]
    fn the_tasks_know_the_lead_session_and_the_sessions_as_they_are_after_a_change() {
        let p = place();
        let desk = p.open();
        let lead = || {
            let (to, from) = std::sync::mpsc::channel();
            let real = desk.tasks.real();
            real.watch("test", move |now| to.send(now).is_ok());
            let now = from.recv_timeout(Duration::from_secs(5)).unwrap();
            let names = now.sessions.unwrap().into_iter().map(|s| s.name.unwrap());
            (now.projects.unwrap()[0].lead, names.collect::<Vec<_>>())
        };
        let (before, names) = lead();
        assert_eq!(before, Some(p.sessions[0]));
        assert_eq!(names.len(), 3);
        desk.change(|projects| projects.set_lead(p.sessions[1], true))
            .unwrap();
        desk.change(|projects| projects.rename_session(p.sessions[1], "Водеща"))
            .unwrap();
        desk.change(|projects| projects.close_session(p.sessions[2]))
            .unwrap();
        let (now, names) = lead();
        assert_eq!(now, Some(p.sessions[1]));
        assert_eq!(names.len(), 2);
        assert!(names.contains(&"Водеща".into()));
        desk.change(|projects| projects.set_lead(p.sessions[1], false))
            .unwrap();
        assert_eq!(lead().0, None);
    }

    #[test]
    fn a_project_goes_with_its_tasks_but_not_while_one_is_in_work() {
        let p = place();
        let desk = p.open();
        let work = &desk.tasks;
        let task = work.make(&p, "Каталог", p.sessions[1], &[]);
        work.hand(task);
        assert!(work.forget(p.project).unwrap_err().contains("не е махнат"));
        assert_eq!(work.all().len(), 1);
        work.claude(p.sessions[1], &Doing::Works);
        work.claude(p.sessions[1], &Doing::Failed { why: "x".into() });
        assert_eq!(whole(&desk, 1).rows.len(), 1);
        work.forget(p.project).unwrap();
        desk.change(|projects| projects.remove(p.project)).unwrap();
        assert!(work.all().is_empty());
        assert!(whole(&desk, 0).rows.is_empty());
        // Nothing of it comes back with the next start.
        drop(desk);
        assert!(p.open().tasks.all().is_empty());
    }

    /// The window goes first, then the programs in it. A new one hands nothing over.
    #[test]
    fn after_a_restart_what_was_in_work_says_so_and_nothing_goes_by_itself() {
        let p = place();
        let desk = p.open();
        let [handed, works, waits] = [0, 1, 2].map(|n| {
            let session = p.sessions[n];
            desk.tasks.make(&p, &format!("Задача {n}"), session, &[])
        });
        let next = desk.tasks.make(&p, "Следваща", p.sessions[1], &[]);
        // Two places in a project by default.
        desk.tasks.real().set_limits(9, 9).unwrap();
        for (task, session) in [(works, 1), (waits, 2)] {
            desk.tasks.hand(task);
            desk.tasks.claude(p.sessions[session], &Doing::Works);
        }
        desk.tasks.claude(p.sessions[2], &wants("Bash"));
        desk.tasks.hand(handed);
        desk.picture.close();
        desk.tasks.close();
        for session in &p.sessions {
            desk.tasks.claude(*session, &Doing::Ended { why: None });
            desk.tasks.ended(*session);
        }
        assert_eq!(desk.tasks.state(works).0, State::Working, "no failure");
        drop(desk);

        let desk = p.open();
        for task in [handed, works, waits] {
            assert_eq!(desk.tasks.state(task), (State::Interrupted, false));
            assert_eq!(desk.tasks.why(task).0, Some(Cause::Restart));
        }
        assert_eq!(desk.tasks.state(next), (State::Queued, false));
        let now = desk.tasks.numbers(0);
        assert_eq!((now.in_work, now.handed, now.in_queue), (0, 0, 1));
        // The picture begins with them.
        let rows = whole(&desk, 3).rows;
        let about = |task| rows.iter().filter(|r| r.place.task == Some(task)).count();
        assert_eq!([handed, works, waits, next].map(about), [1, 1, 1, 0]);
        // Nor does the one that waited: its session is another one now. Nobody waits for the user.
        assert!(rows.iter().all(|r| r.group != desk_overview::Group::Waits));
        desk.tasks.claude(p.sessions[2], &Doing::Works);
        assert_eq!(desk.tasks.state(waits).0, State::Interrupted);
    }

    #[test]
    fn a_result_is_in_the_overview_and_leads_to_its_task() {
        let p = place();
        let desk = p.open();
        let task = desk.tasks.make(&p, "Каталог", p.sessions[1], &[]);
        desk.tasks.hand(task);
        let run = desk_tasks::Run { task, attempt: 1 };
        let outcome = Outcome {
            text: "Готово е".into(),
            files: vec![],
            proofs: vec![Proof {
                accept: 0,
                text: "Прочетох го".into(),
            }],
        };
        assert_eq!(
            desk.tasks.real().result(run, &outcome).unwrap(),
            Heard::Changed
        );
        let rows = whole(&desk, 1).rows;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].place.task, Some(task));
        assert_eq!(rows[0].task_name.as_deref(), Some("Каталог"));
        let read = Proof {
            accept: 0,
            text: "Прочетох го".into(),
        };
        desk.tasks.real().prove(task, &read, &[]).unwrap();
        desk.tasks.real().accept(task, &[]).unwrap();
        assert!(whole(&desk, 0).rows.is_empty());
    }

    #[test]
    fn tasks_that_cannot_be_opened_leave_the_window_whole_and_their_file_as_it_was() {
        let p = place();
        fs::write(
            p.root.join(desk_tasks::DATABASE_FILE),
            "no database at all, only words",
        )
        .unwrap();
        let desk = p.open();
        let now = serde_json::to_value(desk.tasks.standing()).unwrap();
        assert!(now["trouble"]["kind"].is_string(), "{now}");
        assert!(desk.tasks.desk().is_none());
        desk.tasks.claude(p.sessions[1], &Doing::Works);
        desk.tasks.ended(p.sessions[1]);
        assert_eq!(desk.tasks.numbers(3).processes, 3);
        desk.change(|projects| projects.rename_session(p.sessions[1], "Друго"))
            .unwrap();
        desk.tasks.forget(p.project).unwrap();
        let left = fs::read_to_string(p.root.join(desk_tasks::DATABASE_FILE)).unwrap();
        assert_eq!(left, "no database at all, only words");
    }

    #[test]
    fn a_project_around_the_data_has_no_tasks_and_the_others_have() {
        let p = place();
        let desk = p.open();
        let now = desk.projects().unwrap().arrangement().unwrap();
        let mut around = now.clone();
        let mut other = now.projects[0].clone();
        other.id = 99;
        other.folder = p.root.parent().unwrap().display().to_string();
        around.projects.insert(0, other);
        desk.tasks.renew(&around, &BTreeMap::new());
        assert_eq!(desk.tasks.standing().around, [99]);
        assert!(desk.tasks.standing().trouble.is_none());
        desk.tasks.make(&p, "Каталог", p.sessions[1], &[]);
        assert_eq!(desk.tasks.all().len(), 1);
        desk.tasks.forget(99).unwrap();
        desk.tasks.renew(&now, &BTreeMap::new());
        assert!(desk.tasks.standing().around.is_empty());
        assert_eq!(desk.tasks.all().len(), 1);
    }

    #[test]
    fn only_a_command_that_ended_by_itself_is_told_to_the_tasks() {
        let ran = |end, code| Act::Ran {
            command: "npm test".into(),
            folder: "C:\\shop".into(),
            began: 5,
            end,
            code,
        };
        for end in [
            Ran::Refused,
            Ran::Interrupted,
            Ran::Background,
            Ran::Unknown,
        ] {
            assert_eq!(seen(ran(end, None), false, false, 9), None, "{end:?}");
            let mut cut = ran(end, None);
            if let Act::Ran { command, .. } = &mut cut {
                *command = "cd app && npm test".into();
            }
            assert_eq!(seen(cut, false, false, 9), Some(Did::Moved), "{end:?}");
        }
        let told = |good, code: Option<i64>| {
            Some(Did::Ran {
                command: "npm test".into(),
                folder: "C:\\shop".into(),
                exact: code.is_some(),
                helper: true,
                good,
                code,
                began: 5,
                at: 9,
            })
        };
        assert_eq!(seen(ran(Ran::Good, None), false, true, 9), told(true, None));
        assert_eq!(
            seen(ran(Ran::Failed, Some(2)), true, true, 9),
            told(false, Some(2))
        );
        assert_eq!(seen(Act::Moved, false, false, 9), Some(Did::Moved));
        let one = |path: &str, how, to: Option<&str>| Wrote {
            path: path.into(),
            how,
            to: to.map(Into::into),
        };
        use desk_claude_talk::How;
        let files = vec![
            one("a", How::Moved, Some("b")),
            one("c", How::Deleted, None),
        ];
        let files = seen(Act::Wrote { files }, false, false, 9);
        let names = ["a", "b", "c"].map(String::from).to_vec();
        assert_eq!(
            files,
            Some(Did::Wrote {
                files: names,
                at: 9
            })
        );
    }

    #[test]
    fn a_check_that_a_conversation_ran_is_heard_by_its_task() {
        let p = place();
        let desk = p.open();
        let draft = Draft {
            name: "Тестове".into(),
            goal: "Ц".into(),
            expected: "Р".into(),
            files: vec![],
            depends: vec![],
            accept: vec!["`npm test` минава".into()],
        };
        let orders = vec![(draft, p.sessions[1], false)];
        let made = desk.tasks.real().approve("k", p.project, orders);
        let number = made.ok().unwrap()[0];
        desk.tasks.hand(number);
        desk.tasks.claude(p.sessions[1], &Doing::Works);
        let now = desk_core::programs::now_ms();
        let folder = p.root.with_file_name("Магазин").display().to_string();
        let act = Act::Ran {
            command: "npm test".into(),
            folder,
            began: now,
            end: Ran::Failed,
            code: None,
        };
        let deed = Deed {
            turn: now,
            at: now,
            helper: false,
            act,
        };
        crate::talks_of_claude::did(&desk, &format!("session-{}", p.sessions[1]), &deed);
        crate::talks_of_claude::did(&desk, "login-1", &deed);
        for _ in 0..500 {
            if !desk.tasks.failed_checks(p.project).is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10)); // until: another thread writes it down
        }
        let failed = desk.tasks.failed_checks(p.project);
        assert_eq!(failed.len(), 1);
        assert_eq!((failed[0].task, failed[0].session), (number, p.sessions[1]));
    }
}
