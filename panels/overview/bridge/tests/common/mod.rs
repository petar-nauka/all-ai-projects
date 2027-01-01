//! Made-up sources, a Windows that writes down what it is told, and a page made only from
//! what the bridge has sent.
#![allow(dead_code)]

use desk_accounts as accounts;
use desk_claude_state as claude;
use desk_overview_bridge::*;
use desk_tasks as tasks;
use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

pub use claude::State as Claude;
pub use tasks::State as Task;

pub const PATIENCE: Duration = Duration::from_secs(10);

/// A value that threads change and a test waits for.
#[derive(Default)]
pub struct Seen<T>(Mutex<T>, Condvar);

impl<T> Seen<T> {
    pub fn change(&self, how: impl FnOnce(&mut T)) {
        how(&mut self.0.lock().unwrap());
        self.1.notify_all();
    }

    pub fn see<R>(&self, how: impl FnOnce(&T) -> R) -> R {
        how(&self.0.lock().unwrap())
    }

    #[track_caller]
    pub fn until<R>(&self, what: &str, mut seen: impl FnMut(&T) -> Option<R>) -> R {
        let mut value = self.0.lock().unwrap();
        let end = Instant::now() + PATIENCE;
        loop {
            if let Some(found) = seen(&value) {
                return found;
            }
            let left = end.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "never: {what}");
            value = self.1.wait_timeout(value, left).unwrap().0;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Told {
    Show(i64, String),
    Back(i64),
    Clear,
}

/// Plays Windows.
#[derive(Clone, Default)]
pub struct Paper {
    pub told: Arc<Seen<Vec<Told>>>,
    pub refuses: bool,
}

impl Notices for Paper {
    fn show(&mut self, session: i64, text: &str, pressed: Pressed) -> Result<(), String> {
        self.told.change(|all| all.push(Told::Show(session, text.into())));
        if text.contains("натисни") {
            pressed(session);
        }
        if self.refuses { Err("Windows не прие".into()) } else { Ok(()) }
    }

    fn take_back(&mut self, session: i64) {
        self.told.change(|all| all.push(Told::Back(session)));
    }

    fn clear(&mut self) {
        self.told.change(|all| all.push(Told::Clear));
    }
}

/// What a page has, made only from what came.
#[derive(Default)]
pub struct Page {
    pub groups: Vec<GroupView>,
    pub marks: BTreeMap<i64, MarkView>,
    pub projects: BTreeMap<i64, ProjectView>,
    pub rows: BTreeMap<String, Row>,
    pub order: Vec<String>,
    pub notices: Option<Switch>,
    pub diagnostic: String,
    pub went: Vec<Where>,
    pub pieces: Vec<Update>,
}

impl Page {
    fn take(&mut self, word: Word) {
        let update = match word {
            Word::Go(place) => return self.went.push(place),
            Word::Picture(update) => update,
        };
        self.pieces.push(update.clone());
        if update.whole {
            let went = std::mem::take(&mut self.went);
            let pieces = std::mem::take(&mut self.pieces);
            *self = Page { groups: update.groups, went, pieces, ..Page::default() };
        }
        self.marks.retain(|session, _| !update.marks_gone.contains(session));
        self.marks.extend(update.marks.into_iter().map(|mark| (mark.session, mark)));
        self.projects.retain(|project, _| !update.projects_gone.contains(project));
        self.projects.extend(update.projects.into_iter().map(|one| (one.project, one)));
        self.rows.extend(update.rows.into_iter().map(|row| (row.key.clone(), row)));
        if let Some(order) = update.order {
            self.rows.retain(|key, _| order.contains(key));
            self.order = order;
        }
        self.notices = update.notices.or(self.notices.take());
        self.diagnostic = update.diagnostic.unwrap_or(std::mem::take(&mut self.diagnostic));
    }

    pub fn words(&self, session: i64) -> &str {
        &self.marks[&session].words
    }

    pub fn numbers(&self, project: i64) -> (usize, usize) {
        let one = &self.projects[&project];
        (one.works, one.waits)
    }

    /// The keys of one part of the overview.
    pub fn part(&self, words: &str) -> Vec<&str> {
        let id = self.groups.iter().find(|group| group.words == words).unwrap().id;
        let here = self.order.iter().filter(|key| self.rows[*key].group == id);
        here.map(String::as_str).collect()
    }
}

pub struct Room {
    pub desk: Desk,
    pub paper: Paper,
    pub page: Arc<Seen<Page>>,
    pub memories: Arc<Seen<Vec<Memory>>>,
}

impl Room {
    /// Five projects with five sessions each, as in line 137 of the plan.
    pub fn new() -> Self {
        Self::with(25, None, Paper::default())
    }

    pub fn with(count: i64, memory: Option<&Memory>, paper: Paper) -> Self {
        let memories = Arc::<Seen<Vec<Memory>>>::default();
        let to = Arc::clone(&memories);
        let desk = Desk::new(paper.clone(), move |memory| to.change(|m| m.push(memory.clone())));
        desk.begin(names(), sessions(count), memory, []);
        let page = watch(&desk, "main");
        page.until("the marks", |p| (p.marks.len() == count as usize).then_some(()));
        Self { desk, paper, page, memories }
    }

    pub fn claude(&self, session: i64, state: Claude) {
        self.desk.claude(session, &standing(state));
    }

    /// When everything said so far has arrived: a sign is sent after it and waited for.
    pub fn settled(&self) {
        let sign = Diagnostic { in_queue: rand(), ..Diagnostic::default() };
        self.desk.set_diagnostic(Some(sign));
        let words = sign.words();
        self.page.until("the sign", |p| (p.diagnostic == words).then_some(()));
    }

    /// What Windows was told so far, once it is `count` things or more. The start is left out.
    /// One too many may still be on its way: [`Self::ended`] sees it.
    #[track_caller]
    pub fn told(&self, count: usize) -> Vec<Told> {
        self.settled();
        let what = format!("{count} things told to Windows");
        self.paper.told.until(&what, |all| (all.len() > count).then(|| all[1..].to_vec()))
    }

    /// Everything that Windows was told, between the clearing at the start and that at the end.
    #[track_caller]
    pub fn ended(self) -> Vec<Told> {
        ended(self.desk, &self.paper)
    }

    pub fn words(&self, session: i64) -> String {
        self.settled();
        self.page.see(|p| p.words(session).to_owned())
    }
}

/// Closes the desk and lets go of it. What Windows must do goes in order through one thread,
/// which ends only after the last of it: nothing can be told after this, so one thing too many
/// is always seen, however slow the computer is.
#[track_caller]
pub fn ended(desk: Desk, paper: &Paper) -> Vec<Told> {
    desk.close();
    let clears = |all: &Vec<Told>| all.iter().filter(|one| **one == Told::Clear).count();
    paper.told.until("the clearing at the end", |all| (clears(all) > 1).then_some(()));
    drop(desk);
    gone(&paper.told);
    let mut all = paper.told.see(Vec::clone);
    assert!(all.first() == Some(&Told::Clear) && all.last() == Some(&Told::Clear), "{all:?}");
    all.pop();
    all.remove(0);
    all
}

/// Waits until the threads of the desk hold this no more: only the test has it.
#[track_caller]
pub fn gone<T>(held: &Arc<T>) {
    let end = Instant::now() + PATIENCE;
    while Arc::strong_count(held) > 1 {
        assert!(Instant::now() < end, "something still holds the desk");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn rand() -> usize {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

pub fn watch(desk: &Desk, window: &str) -> Arc<Seen<Page>> {
    let page = Arc::<Seen<Page>>::default();
    let to = Arc::clone(&page);
    desk.watch(window, move |word| {
        to.change(|p| p.take(word));
        true
    });
    page
}

pub fn names() -> Names {
    Names {
        projects: (1..=5).map(|n| (n, format!("Проект {n}"))).collect(),
        accounts: [("claude-work".into(), "Claude, служебен".into())].into(),
    }
}

pub fn sessions(count: i64) -> Vec<Session> {
    let one = |number| Session {
        number,
        project: (number - 1) / 5 % 20 + 1,
        account: "claude-work".into(),
        name: Some(format!("Сесия {number}")),
    };
    (1..=count).map(one).collect()
}

pub fn standing(state: Claude) -> claude::Standing {
    let since = UNIX_EPOCH + Duration::from_secs(1_798_329_600);
    claude::Standing {
        state,
        since,
        heard: Some(since),
        conversation: None,
        folder: None,
        model: None,
    }
}

pub fn waits(what: claude::For) -> Claude {
    Claude::Waits { what, more: 0 }
}

pub fn permission() -> Claude {
    waits(claude::For::Permission { tool: Some("Bash".into()) })
}

pub fn done() -> Claude {
    Claude::Over { how: claude::End::Done, background: 0 }
}

pub fn failed() -> Claude {
    Claude::Failed { why: "rate_limit".into() }
}

pub fn codex(turn: Option<Turn>, waiting: usize, last: Option<LastTurn>) -> Conversation {
    Conversation { server: Server::Alive, turn, waiting, last, why: None }
}

pub fn account(email: &str) -> accounts::Answer {
    let login = |email: &str| {
        accounts::read_claude(&format!(
            r#"{{"loggedIn":true,"authMethod":"claude.ai","apiProvider":"firstParty","email":"{email}","orgId":"o-1","orgName":"Example","subscriptionType":"team"}}"#
        ))
    };
    let confirmed = accounts::Confirmed::new(&login("ana@example.com"), 0);
    accounts::check(&accounts::Question {
        client: accounts::Client::ClaudeCode,
        confirmed: confirmed.as_ref(),
        now: &login(email),
        variables: &[] as &[&str],
        session: accounts::Session::New,
    })
}

pub fn task(number: i64, session: i64, state: Task, at: i64) -> tasks::Task {
    tasks::Task {
        number,
        project: (session - 1) / 5 + 1,
        name: "Класиране".into(),
        goal: "Промени класирането".into(),
        expected: "Разлики".into(),
        files: vec![],
        accept: vec![],
        depends: vec![],
        given_by: tasks::By::Person,
        worker: tasks::Worker { session, account: "claude-work".into() },
        own_copy: false,
        state,
        handed: false,
        aside: false,
        attempt: 1,
        question: Some("Да включим ли съвместими продукти?".into()),
        cause: None,
        failure: None,
        note: None,
        outcome: None,
        checked_by: None,
        began: None,
        checks: vec![],
        unfollowed: false,
        changed_at: at,
    }
}
