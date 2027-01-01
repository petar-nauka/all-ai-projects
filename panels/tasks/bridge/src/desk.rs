//! The one `Tasks` of the program, for the page and for the host. Every change goes through
//! here, so that the host and the page hear of it. Nothing here knows of Tauri.

use crate::look::{self, Changed, MOST_FILES, Stale, Written};
use crate::proposal::{self, Proposal, Said};
use crate::seen::{self, Deed, Did, Held};
use crate::view::{
    Answer, Apart, Decides, Detail, Follows, Group, LimitsView, Other, ProjectView, Row,
    SessionView, Trouble, Update,
};
use desk_tasks::{
    By, Checked, Content, Draft, Error, FailedCheck, Heard, Kept, Limits, Order, Outcome, Proof,
    Result, Run, State, Take, Task, Tasks, Unapproved, Unsaved, Worker,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The shortest time between two pieces for the page. The first after a quiet time goes at
/// once, those that follow are joined.
const PAUSE: Duration = Duration::from_millis(25);
/// How long the files of an accepted task are looked at by themselves. Later only when the user
/// opens it: the files of a project change every day.
const LOOKED_AT: Duration = Duration::from_hours(7 * 24);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub number: i64,
    /// Its full real path.
    pub folder: String,
    pub lead: Option<i64>,
}

/// A session that is not closed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub number: i64,
    pub project: i64,
    pub name: Option<String>,
    /// As the user knows it, such as „Claude Code“.
    pub program: String,
    /// The id of its account in Project Desk, such as `claude-work`. Never an email.
    pub account: String,
    pub account_name: String,
}

/// What the host hears, in the order in which it happened.
pub enum Told<'a> {
    Task(&'a Task),
    /// It was removed with its project.
    Gone(i64),
}

pub(crate) struct Known {
    pub(crate) projects: BTreeMap<i64, Project>,
    pub(crate) sessions: BTreeMap<i64, Session>,
    /// As the database has them, with how many times each has changed.
    pub(crate) tasks: BTreeMap<i64, (Task, u64)>,
    /// What a session answered, for this attempt at its task.
    answers: BTreeMap<Attempt, Answer>,
    /// The tasks whose files were changed after their checks, as of the last look.
    stale: BTreeMap<i64, Stale>,
    /// The last commands of each attempt that is not over, the last one first.
    pub(crate) held: BTreeMap<Attempt, VecDeque<Held>>,
    /// The number that the last of them got.
    pub(crate) last_held: i64,
    /// The sessions whose commands may run in another folder than the one they began in. Until the
    /// program ends: that a conversation began anew is not said here.
    pub(crate) moved: BTreeSet<i64>,
    /// When the program began.
    since: i64,
}

/// The task and its attempt.
type Attempt = (i64, i64);

impl Known {
    /// The task that the session has now. It has one at most.
    pub(crate) fn run_of(&self, session: i64) -> Option<Run> {
        let has = |t: &&Task| t.worker.session == session && is_running(t);
        self.tasks.values().map(|(task, _)| task).find(has).map(run)
    }
}

fn run(task: &Task) -> Run {
    Run { task: task.number, attempt: task.attempt }
}

pub(crate) fn is_running(task: &Task) -> bool {
    task.handed || matches!(task.state, State::Working | State::Waiting)
}

fn follows(task: &Task) -> Follows {
    let files = task.outcome.as_ref().map_or(0, |o| o.files.len());
    match files {
        _ if task.own_copy => Follows::OwnCopy,
        0 => Follows::NoFiles,
        _ if files > MOST_FILES => Follows::TooMany,
        _ if task.unfollowed => Follows::Off,
        _ => Follows::Yes,
    }
}

/// Since 1970, as the hours of a task are.
pub(crate) fn now() -> Duration {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default()
}

pub(crate) fn is_looked_at(task: &Task, now: Duration) -> bool {
    let long_ago = now.saturating_sub(LOOKED_AT).as_millis() as i64;
    task.state == State::Review || (task.state == State::Done && task.changed_at > long_ago)
}

fn apart(checked: &[Checked]) -> Vec<Apart> {
    let files = checked.iter().flat_map(|one| &one.files);
    let files: BTreeSet<_> = files
        .filter(|file| file.is == Content::Unfollowed || look::is_unread(&file.is))
        .map(|file| (file.path.clone(), look::is_unread(&file.is)))
        .collect();
    files.into_iter().map(|(path, by_size)| Apart { path, by_size }).collect()
}

/// For each command that is a check, the files of the check itself that the session wrote.
fn decides(task: &Task, writes: &[desk_tasks::Write]) -> Vec<Decides> {
    let of = |check: &desk_tasks::Check| {
        let ran = check.ran.as_ref().filter(|ran| ran.good)?;
        let own = writes.iter().filter(|one| one.own);
        let files = own.filter(|one| look::is_of_a_check(&one.path, &ran.command));
        let files: Vec<_> = files.map(|one| one.path.clone()).collect();
        (!files.is_empty()).then_some(Decides { check: check.id, files })
    };
    task.checks.iter().filter_map(of).collect()
}

fn later(task: &Task, writes: &[desk_tasks::Write]) -> Vec<String> {
    let Some(outcome) = task.outcome.as_ref().filter(|_| task.state == State::Review) else {
        return vec![];
    };
    let named: BTreeSet<_> = outcome.files.iter().map(|file| file.to_lowercase()).collect();
    let of_it = writes.iter().filter(|one| one.own && one.at > task.changed_at);
    let left = of_it.filter(|one| !named.contains(&one.path.to_lowercase()));
    left.map(|one| one.path.clone()).collect()
}

/// What a page has.
#[derive(Clone, Default, PartialEq)]
struct Picture {
    rows: BTreeMap<i64, Row>,
    order: Vec<i64>,
    projects: Vec<ProjectView>,
    sessions: Vec<SessionView>,
    limits: Option<LimitsView>,
    trouble: Option<Trouble>,
}

struct Page {
    send: Box<dyn Fn(Update) -> bool + Send>,
    has: Option<Picture>,
}

pub(crate) struct Shared {
    pub(crate) tasks: Tasks,
    pub(crate) known: Mutex<Known>,
    pages: Mutex<BTreeMap<String, Page>>,
    show: Sender<()>,
    /// What sessions did, for [`seen::keep_seeing`].
    deeds: Sender<Deed>,
    told: Box<dyn Fn(Told<'_>) + Send + Sync>,
}

/// The same tasks for all its copies. Each call that changes something is on the disk before
/// it returns: some thousandths of a second, so not on the thread of the window.
#[derive(Clone)]
pub struct TaskDesk(pub(crate) Arc<Shared>);

/// A poisoned lock only means that another thread panicked; what it holds is sound.
pub(crate) fn lock<T: ?Sized>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

/// For the host.
impl TaskDesk {
    /// `folder` is one of the program and not inside a project. `told` hears each change of a
    /// task; it is called while the tasks are held, so it only passes the word on and calls
    /// nothing here.
    pub fn open(folder: &Path, told: impl Fn(Told<'_>) + Send + Sync + 'static) -> Result<Self> {
        let (show, wanted) = channel();
        let (deeds, done) = channel();
        let known = Known {
            projects: BTreeMap::new(),
            sessions: BTreeMap::new(),
            tasks: BTreeMap::new(),
            answers: BTreeMap::new(),
            stale: BTreeMap::new(),
            held: BTreeMap::new(),
            last_held: 0,
            moved: BTreeSet::new(),
            since: now().as_millis() as i64,
        };
        let shared = Arc::new(Shared {
            tasks: Tasks::open(folder)?,
            known: Mutex::new(known),
            pages: Mutex::default(),
            show,
            deeds,
            told: Box::new(told),
        });
        let weak = Arc::downgrade(&shared);
        std::thread::spawn(move || keep_showing(&weak, &wanted));
        let weak = Arc::downgrade(&shared);
        std::thread::spawn(move || seen::keep_seeing(&weak, &done));
        Ok(Self(shared))
    }

    /// All projects, at the start and when one is added, moved, or gets another lead session.
    /// One that is not among them is no more shown; its tasks stay in the database.
    pub fn set_projects(&self, all: impl IntoIterator<Item = Project>) -> Result<()> {
        let mut known = lock(&self.0.known);
        let mut now = BTreeMap::new();
        for project in all {
            let number = project.number;
            self.0.tasks.set_project(number, &project.folder, project.lead)?;
            now.insert(number, project);
            if !known.projects.contains_key(&number) {
                let found = self.0.tasks.tasks(number)?.into_iter();
                known.tasks.extend(found.map(|task| (task.number, (task, 0))));
            }
        }
        known.projects = now;
        let Known { projects, tasks, stale, .. } = &mut *known;
        tasks.retain(|_, (task, _)| projects.contains_key(&task.project));
        stale.retain(|number, _| tasks.contains_key(number));
        self.0.touch();
        Ok(())
    }

    /// All sessions that are not closed, at the start and after each change among them.
    pub fn set_sessions(&self, all: impl IntoIterator<Item = Session>) {
        lock(&self.0.known).sessions = all.into_iter().map(|s| (s.number, s)).collect();
        self.0.touch();
    }

    /// Every task of the projects, for the overview at the start.
    pub fn tasks(&self) -> Vec<Task> {
        lock(&self.0.known).tasks.values().map(|(task, _)| task.clone()).collect()
    }

    /// The user has removed the project from the program. Not while a task of it is in work.
    pub fn forget_project(&self, project: i64) -> Result<()> {
        let mut known = lock(&self.0.known);
        self.0.tasks.forget_project(project)?;
        known.projects.remove(&project);
        let of_it = |(task, _): &(Task, u64)| task.project == project;
        let gone: Vec<_> = known.tasks.iter().filter(|(_, t)| of_it(t)).map(|(n, _)| *n).collect();
        for number in gone {
            known.tasks.remove(&number);
            known.stale.remove(&number);
            known.held.retain(|(of, _), _| *of != number);
            (self.0.told)(Told::Gone(number));
        }
        self.0.touch();
        Ok(())
    }

    /// The client says that the session works. Not said for what it did before it got the
    /// task: see the README. A session without a task gives `Late`, here and below.
    pub fn works(&self, session: i64) -> Result<Heard> {
        self.report(session, |known, tasks, run| {
            known.answers.remove(&(run.task, run.attempt));
            tasks.works(run)
        })
    }

    /// Something that a session did has ended. `turn`: when its turn began, in milliseconds since
    /// 1970; what belongs to a turn from before the task is not of it. Returns at once: the
    /// files are looked at on another thread.
    pub fn did(&self, session: i64, turn: i64, did: Did) {
        // Its thread ends only together with this.
        let _ = self.0.deeds.send(Deed::Of { session, turn, did });
    }

    /// The checks that were seen to fail after that hour, and that nothing later has mended.
    pub fn failed_checks(&self, project: i64, since: i64) -> Result<Vec<FailedCheck>> {
        self.0.tasks.failed_checks(project, since)
    }

    /// The session waits for the user.
    pub fn asks(&self, session: i64, question: &str) -> Result<Heard> {
        self.report(session, |_, tasks, run| tasks.asks(run, question))
    }

    /// The turn of the lead session is over and it waits for the results of others.
    pub fn steps_aside(&self, session: i64) -> Result<Heard> {
        self.report(session, |_, tasks, run| tasks.steps_aside(run))
    }

    /// `why` is a word of the client for the failure, such as `rate_limit`.
    pub fn failed(&self, session: i64, why: &str) -> Result<Heard> {
        self.report(session, |_, tasks, run| tasks.failed(run, why))
    }

    /// The turn of the session is over and it was not a question. The task stays in work
    /// until the user chooses what goes back; what the host knows of the answer is offered to him.
    pub fn answered(&self, session: i64, answer: Answer) -> Result<Heard> {
        self.report(session, |known, _, run| {
            if known.tasks[&run.task].0.state != State::Working {
                return Ok(Heard::Late);
            }
            let before = known.answers.insert((run.task, run.attempt), answer.clone());
            Ok(if before == Some(answer) { Heard::Same } else { Heard::Changed })
        })
    }

    fn report(
        &self,
        session: i64,
        act: impl FnOnce(&mut Known, &Tasks, Run) -> Result<Heard>,
    ) -> Result<Heard> {
        let mut known = lock(&self.0.known);
        let Some(run) = known.run_of(session) else { return Ok(Heard::Late) };
        let heard = act(&mut known, &self.0.tasks, run)?;
        if heard == Heard::Changed {
            self.0.look_again(&mut known, run.task)?;
        }
        Ok(heard)
    }
}

/// For the page.
impl TaskDesk {
    /// `send` gets everything now, and later what became different. It answers whether the
    /// page is still there. A page with the same name takes the place of the one before it.
    pub fn watch(&self, name: &str, send: impl Fn(Update) -> bool + Send + 'static) {
        let page = Page { send: Box::new(send), has: None };
        lock(&self.0.pages).insert(name.into(), page);
        self.0.touch();
    }

    pub fn read(&self, project: i64, text: &str) -> Result<Proposal> {
        proposal::propose(&self.0.tasks, project, text)
    }

    pub fn check(&self, project: i64, drafts: &[Draft]) -> Result<Vec<Said>> {
        let problems = self.0.tasks.check(project, drafts)?;
        Ok(problems.into_iter().map(Said::from).collect())
    }

    /// The user has approved these, each with its session and with whether that works on a copy
    /// of its own. All or none, and once for a key.
    pub fn approve(
        &self,
        key: &str,
        project: i64,
        drafts: Vec<(Draft, i64, bool)>,
    ) -> std::result::Result<Vec<i64>, Trouble> {
        let mut known = lock(&self.0.known);
        let orders = drafts.into_iter().map(|(draft, session, own_copy)| {
            let worker = known.worker(project, session)?;
            Ok(Order { draft, worker, own_copy })
        });
        let orders = orders.collect::<std::result::Result<Vec<_>, Trouble>>()?;
        let lead = known.projects.get(&project).and_then(|p| p.lead);
        let by = lead.map_or(By::Person, By::Session);
        let approved = self.0.tasks.approve(key, project, by, &orders)?;
        for number in &approved.tasks {
            self.0.look_again(&mut known, *number)?;
        }
        Ok(approved.tasks)
    }

    pub fn task(&self, number: i64) -> std::result::Result<Detail, Trouble> {
        self.remember_files(number)?;
        let checked = self.look_at(number)?;
        let writes = self.0.tasks.writes(number)?;
        let place = self.0.followed(number, |follows| follows == Follows::Yes)?;
        let no_folder = place.is_some_and(|(folder, _)| !Path::new(&folder).is_dir());
        let known = lock(&self.0.known);
        let (task, _) = known.tasks.get(&number).ok_or(Trouble::NoTask)?;
        let held = known.held.get(&(number, task.attempt));
        let stale = known.stale.get(&number).cloned().unwrap_or_default();
        let depends = task.depends.iter().filter_map(|on| known.tasks.get(on));
        let other =
            |(t, _): &(Task, u64)| Other { number: t.number, name: t.name.clone(), state: t.state };
        Ok(Detail {
            gaps: task.gaps(),
            outside: task.outside().into_iter().map(str::to_owned).collect(),
            depends: depends.map(other).collect(),
            answer: known.answers.get(&(number, task.attempt)).cloned(),
            unsaved: self.0.tasks.unsaved(number)?,
            told_lead: self.0.tasks.told_lead(number)?,
            writers: seen::writers(&stale, &writes),
            stale,
            runs: held.into_iter().flatten().map(|one| one.ran.clone()).collect(),
            forgot: task.began.is_some_and(|began| began < known.since),
            decides: decides(task, &writes),
            later: later(task, &writes),
            wrote: writes.into_iter().filter(|one| one.own).map(|one| one.path).collect(),
            follows: if no_folder { Follows::NoFolder } else { follows(task) },
            apart: apart(&checked),
            task: task.clone(),
        })
    }

    /// Only `Taken` lets the text go to the session, and it is said once.
    pub fn take(&self, number: i64) -> Result<Take> {
        self.change(number, |tasks| tasks.take(number))
    }

    /// The text did not reach the session.
    pub fn give_back(&self, run: Run) -> Result<Heard> {
        self.change(run.task, |tasks| tasks.give_back(run))
    }

    pub fn result(&self, run: Run, outcome: &Outcome) -> Result<Heard> {
        let heard = self.change(run.task, |tasks| tasks.result(run, outcome))?;
        if heard != Heard::Late {
            let files = self.states(run.task)?;
            self.change(run.task, |tasks| {
                tasks.keep_last(run.task, &files)?;
                tasks.complete_seen(run.task, &files)
            })?;
        }
        self.look_at(run.task)?;
        Ok(heard)
    }

    /// The user has checked a condition himself. `seen`: the changed files that the page showed
    /// him. If they are others by now, nothing is written, here and in the next three.
    pub fn prove(
        &self,
        number: i64,
        proof: &Proof,
        seen: &[Changed],
    ) -> std::result::Result<(), Trouble> {
        // Before the look: a file that is changed between the two is told of again.
        let files = self.states(number)?;
        self.still(number, seen)?;
        self.change(number, |tasks| tasks.prove(number, proof, &files))?;
        self.look_at(number)?;
        Ok(())
    }

    /// The user says that this command, one of those that are held, is the check of a condition.
    pub fn prove_by(
        &self,
        number: i64,
        accept: usize,
        ran: i64,
        seen: &[Changed],
    ) -> std::result::Result<(), Trouble> {
        let files = self.states(number)?;
        self.still(number, seen)?;
        let (ran, then) = {
            let known = lock(&self.0.known);
            let (task, _) = known.tasks.get(&number).ok_or(Trouble::NoTask)?;
            let held = known.held.get(&(number, task.attempt)).ok_or(Trouble::NoCommand)?;
            let one = held.iter().find(|one| one.ran.id == ran).ok_or(Trouble::NoCommand)?;
            if held.iter().any(|other| other.ran.is_worse_than(&one.ran)) {
                return Err(Trouble::EndedBadly);
            }
            (one.ran.clone(), one.files.clone())
        };
        self.change(number, |tasks| tasks.prove_by(number, accept, &ran, &then, &files))?;
        self.look_at(number)?;
        Ok(())
    }

    /// The user has looked at the changed files, and what he checked still holds.
    pub fn prove_again(&self, number: i64, seen: &[Changed]) -> std::result::Result<(), Trouble> {
        let files = self.states(number)?;
        let stale = self.still(number, seen)?;
        self.change(number, |tasks| tasks.prove_again(number, &stale.checks, &files))?;
        self.look_at(number)?;
        Ok(())
    }

    /// The user does not want to hear of the files of this task until he checks it again.
    pub fn unfollow(&self, number: i64) -> Result<()> {
        self.change(number, |tasks| tasks.unfollow(number))?;
        self.look_at(number).map(|_| ())
    }

    /// Also when files were changed after his checks, if he has seen which.
    pub fn accept(&self, number: i64, seen: &[Changed]) -> std::result::Result<Heard, Trouble> {
        self.still(number, seen)?;
        Ok(self.change(number, |tasks| tasks.accept(number, By::Person))?)
    }

    /// Looks at the files of the results that wait for him, and of those that he has accepted
    /// not long ago. Asked for while the tasks are on the page, when something may have changed.
    pub fn look(&self, project: i64) -> Result<()> {
        let now = now();
        let numbers: Vec<_> = {
            let known = lock(&self.0.known);
            let of_it = known.tasks.values().map(|(task, _)| task);
            let of_it = of_it.filter(|t| t.project == project && is_looked_at(t, now));
            of_it.map(|t| t.number).collect()
        };
        numbers.into_iter().try_for_each(|number| self.look_at(number).map(|_| ()))
    }

    /// The user has saved a file in the editor. `path`: its name in the project.
    pub fn saved(&self, project: i64, path: String) {
        let _ = self.0.deeds.send(Deed::Saved { project, path, at: now().as_millis() as i64 });
    }

    /// Offered for the list of the changed files: a session can write in a way that nobody sees.
    pub fn written(&self, number: i64) -> std::result::Result<Written, Trouble> {
        let (folder, allowed, since) = {
            let known = lock(&self.0.known);
            let (task, _) = known.tasks.get(&number).ok_or(Trouble::NoTask)?;
            let since = task.began.filter(|_| !task.own_copy);
            let (Some(project), Some(since)) = (known.projects.get(&task.project), since) else {
                return Ok(Written::default());
            };
            (project.folder.clone(), task.files.clone(), since)
        };
        Ok(look::written(Path::new(&folder), &allowed, since))
    }

    /// The files of a task as they are now, for a check that is made now.
    fn states(&self, number: i64) -> Result<Vec<desk_tasks::FileState>> {
        let followed = self.0.followed(number, |f| matches!(f, Follows::Yes | Follows::Off))?;
        Ok(followed.map_or(vec![], |(folder, files)| look::states(Path::new(&folder), &files)))
    }

    /// A result from before the program kept its files: the user has them before him from now on.
    fn remember_files(&self, number: i64) -> Result<()> {
        let review = {
            let known = lock(&self.0.known);
            known.tasks.get(&number).is_some_and(|(task, _)| task.state == State::Review)
        };
        if review && self.0.tasks.last_files(number)?.is_empty() {
            let files = self.states(number)?;
            if !files.is_empty() {
                self.0.tasks.keep_last(number, &files)?;
            }
        }
        Ok(())
    }

    /// What is changed after the checks, if it is what the user has seen.
    fn still(&self, number: i64, seen: &[Changed]) -> std::result::Result<Stale, Trouble> {
        self.look_at(number)?;
        let known = lock(&self.0.known);
        let stale = known.stale.get(&number).cloned().unwrap_or_default();
        if stale.shown().eq(seen) { Ok(stale) } else { Err(Trouble::ChangedAgain) }
    }

    /// Compares the files of a task with how they were at its last checks, and tells the pages
    /// when something is different. Gives those checks.
    pub(crate) fn look_at(&self, number: i64) -> Result<Vec<Checked>> {
        let checked = self.0.tasks.checked(number)?;
        let followed = self.0.followed(number, |follows| follows == Follows::Yes)?;
        let last = self.0.tasks.last_files(number)?;
        let stale = followed.map_or_else(Stale::default, |(folder, files)| {
            let mut stale = look::stale(Path::new(&folder), &files, &checked);
            stale.since = look::since(Path::new(&folder), &files, last, &stale);
            stale
        });
        let mut known = lock(&self.0.known);
        let before = if stale == Stale::default() {
            known.stale.remove(&number)
        } else {
            known.stale.insert(number, stale.clone())
        };
        if before.unwrap_or_default() != stale {
            self.0.touch();
        }
        Ok(checked)
    }

    /// The host has stopped the work itself before this.
    pub fn stop(&self, number: i64) -> Result<Heard> {
        self.change(number, |tasks| tasks.stop(number))
    }

    /// By the same session, or by another one of the project.
    pub fn again(
        &self,
        number: i64,
        session: i64,
        note: &str,
    ) -> std::result::Result<Heard, Trouble> {
        let worker = {
            let known = lock(&self.0.known);
            let (task, _) = known.tasks.get(&number).ok_or(Trouble::NoTask)?;
            known.worker(task.project, session)?
        };
        Ok(self.change(number, |tasks| tasks.again(number, Some(&worker), note))?)
    }

    /// The proposal that the user left without approving it, as it stood on the page.
    pub fn unapproved(&self, project: i64) -> Result<Option<Kept<Unapproved>>> {
        self.0.tasks.unapproved(project)
    }

    /// Said while he types, so the pages are not told of it. Neither of the next three.
    pub fn keep_unapproved(&self, project: i64, what: &Unapproved) -> Result<()> {
        self.0.tasks.keep_unapproved(project, what)
    }

    pub fn drop_unapproved(&self, project: i64) -> Result<()> {
        self.0.tasks.drop_unapproved(project)
    }

    pub fn keep_unsaved(&self, run: Run, what: &Unsaved) -> Result<Heard> {
        self.0.tasks.keep_unsaved(run, what)
    }

    pub fn drop_unsaved(&self, number: i64) -> Result<()> {
        self.0.tasks.drop_unsaved(number)
    }

    /// The text with the result is in the lead session.
    pub fn tell_lead(&self, run: Run) -> Result<Heard> {
        self.change(run.task, |tasks| tasks.tell_lead(run))
    }

    pub fn set_limits(&self, total: usize, in_project: usize) -> Result<()> {
        let _known = lock(&self.0.known);
        let limits = Limits { total, in_project, ..self.0.tasks.limits()? };
        self.0.tasks.set_limits(limits)?;
        self.0.touch();
        Ok(())
    }

    pub(crate) fn change<T>(
        &self,
        number: i64,
        act: impl FnOnce(&Tasks) -> Result<T>,
    ) -> Result<T> {
        let mut known = lock(&self.0.known);
        let done = act(&self.0.tasks)?;
        self.0.look_again(&mut known, number)?;
        Ok(done)
    }
}

impl Known {
    fn worker(&self, project: i64, session: i64) -> std::result::Result<Worker, Trouble> {
        let one = self.sessions.get(&session).filter(|s| s.project == project);
        let one = one.ok_or(Trouble::NoSession)?;
        Ok(Worker { session, account: one.account.clone() })
    }

    fn row(&self, task: &Task, revision: u64, group: Group, now: Duration) -> Row {
        let stale = self.stale.get(&task.number).filter(|_| is_looked_at(task, now));
        let answered =
            task.state == State::Working && self.answers.contains_key(&(task.number, task.attempt));
        Row {
            number: task.number,
            project: task.project,
            name: task.name.clone(),
            session: task.worker.session,
            group,
            state: task.state,
            aside: task.aside,
            answered,
            cause: task.cause,
            failure: task.failure.clone(),
            question: task.question.clone(),
            why: vec![],
            stale: stale.map_or(vec![], |stale| stale.files.clone()),
            since: stale.map_or(vec![], |stale| stale.since.clone()),
            changed_at: task.changed_at,
            revision,
        }
    }
}

impl Shared {
    fn touch(&self) {
        // Its thread ends only together with this.
        let _ = self.show.send(());
    }

    /// The folder of a task and its files, when it is followed in such a way.
    fn followed(
        &self,
        number: i64,
        so: impl Fn(Follows) -> bool,
    ) -> Result<Option<(String, Vec<String>)>> {
        let known = lock(&self.known);
        let (task, _) = known.tasks.get(&number).ok_or(Error::NoTask)?;
        let Some(project) = known.projects.get(&task.project) else { return Ok(None) };
        let files = task.outcome.as_ref().filter(|_| so(follows(task))).map(|o| o.files.clone());
        Ok(files.map(|files| (project.folder.clone(), files)))
    }

    /// Reads a task again after a change, and says it when it is another one than before.
    fn look_again(&self, known: &mut Known, number: i64) -> Result<()> {
        let task = self.tasks.task(number)?;
        let before = known.tasks.get(&number);
        let revision = before.map_or(0, |(_, revision)| revision + 1);
        if before.is_none_or(|(before, _)| *before != task) {
            (self.told)(Told::Task(&task));
        }
        known.answers.retain(|(of, attempt), _| {
            *of != number || (*attempt == task.attempt && is_running(&task))
        });
        known.held.retain(|(of, attempt), _| {
            let open = is_running(&task) || task.state == State::Review;
            *of != number || (*attempt == task.attempt && open)
        });
        known.tasks.insert(number, (task, revision));
        self.touch();
        Ok(())
    }

    fn picture(&self) -> Picture {
        let now = now();
        let known = lock(&self.known);
        let sessions = known.sessions.values().map(|s| SessionView {
            number: s.number,
            project: s.project,
            name: s.name.clone(),
            program: s.program.clone(),
            account_name: s.account_name.clone(),
        });
        let mut picture = Picture { sessions: sessions.collect(), ..Picture::default() };
        let (queue, limits) = match self.tasks.queue().and_then(|q| Ok((q, self.tasks.limits()?))) {
            Ok(both) => both,
            Err(error) => {
                picture.trouble = Some(error.into());
                return picture;
            }
        };

        let mut groups: Vec<(Group, i64)> = vec![];
        groups.extend(queue.waits_for_person.iter().map(|n| (Group::Waits, *n)));
        groups.extend(queue.may_start.iter().map(|n| (Group::MayStart, *n)));
        let in_work = |handed: bool| if handed { Group::Handed } else { Group::Works };
        groups.extend(queue.in_work.iter().map(|w| (in_work(w.handed), w.task)));
        groups.extend(queue.waiting.iter().map(|(n, _)| (Group::Queued, *n)));
        // The oldest first, as in the overview; of what is done the last one.
        let mut rest: Vec<_> = known.tasks.values().map(|(task, _)| task).collect();
        rest.sort_by_key(|task| (task.changed_at, task.number));
        let with = |states: &[State]| {
            let found = rest.iter().filter(|t| states.contains(&t.state)).map(|t| t.number);
            found.collect::<Vec<_>>()
        };
        let failed = with(&[State::Failed, State::Interrupted]);
        groups.extend(failed.into_iter().map(|n| (Group::Failed, n)));
        groups.extend(with(&[State::Review]).into_iter().map(|n| (Group::Review, n)));
        groups.extend(with(&[State::Done]).into_iter().rev().map(|n| (Group::Done, n)));
        groups.sort_by_key(|(group, _)| *group);

        for (group, number) in groups {
            // A task of a project that the host does not name.
            let Some((task, revision)) = known.tasks.get(&number) else { continue };
            picture.order.push(number);
            picture.rows.insert(number, known.row(task, *revision, group, now));
        }
        for (number, why) in queue.waiting {
            if let Some(row) = picture.rows.get_mut(&number) {
                row.why = why;
            }
        }
        let mut taken = BTreeMap::new();
        for one in queue.in_work.iter().filter(|w| !w.aside) {
            *taken.entry(one.project).or_default() += 1;
        }
        if limits.waiting_counts {
            for (task, _) in queue.waits_for_person.iter().filter_map(|n| known.tasks.get(n)) {
                *taken.entry(task.project).or_default() += 1;
            }
        }
        picture.limits = Some(LimitsView::new(limits, taken.values().sum()));
        let projects = known.projects.values().map(|&Project { number, lead, .. }| ProjectView {
            number,
            lead,
            taken: taken.get(&number).copied().unwrap_or(0),
        });
        picture.projects = projects.collect();
        picture
    }
}

impl Page {
    /// Whether the page is still there.
    fn tell(&mut self, now: &Picture) -> bool {
        let nothing = Picture::default();
        let whole = self.has.is_none();
        let has = self.has.as_ref().unwrap_or(&nothing);
        if !whole && has == now {
            return true;
        }
        let rows = now.rows.iter().filter(|(n, row)| has.rows.get(n) != Some(row));
        let gone = has.rows.keys().filter(|n| !now.rows.contains_key(n));
        let there = (self.send)(Update {
            whole,
            rows: rows.map(|(_, row)| row.clone()).collect(),
            gone: gone.copied().collect(),
            order: (whole || has.order != now.order).then(|| now.order.clone()),
            projects: (whole || has.projects != now.projects).then(|| now.projects.clone()),
            sessions: (whole || has.sessions != now.sessions).then(|| now.sessions.clone()),
            limits: now.limits.filter(|_| whole || has.limits != now.limits),
            trouble: now.trouble.clone(),
        });
        self.has = Some(now.clone());
        there
    }
}

/// Ends when the last `TaskDesk` is gone.
fn keep_showing(shared: &Weak<Shared>, wanted: &Receiver<()>) {
    while wanted.recv().is_ok() {
        while wanted.try_recv().is_ok() {}
        let Some(shared) = shared.upgrade() else { return };
        let now = shared.picture();
        lock(&shared.pages).retain(|_, page| page.tell(&now));
        drop(shared);
        std::thread::sleep(PAUSE);
    }
}
