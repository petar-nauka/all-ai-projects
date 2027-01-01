//! The made-up projects, sessions and events. Every event goes the way of a real one: as the
//! word of `desk-claude-state`, of the Codex panel, of `desk-accounts` or of `desk-tasks`.

use crate::codex;
use desk_accounts as accounts;
use desk_claude_state as claude;
use desk_conversation as panel;
use desk_overview_bridge::{Desk, Diagnostic, Memory, Names, Session};
use desk_tasks as tasks;
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const PROJECTS: [&str; 10] = [
    "Пробен магазин",
    "Училищен сайт",
    "Архив със снимки",
    "Списание",
    "Каталог на книги",
    "Градина",
    "Рецепти",
    "Курс по рисуване",
    "Календар на клуба",
    "Семейно дърво",
];
/// How many sessions the scene with ten projects has.
const TEN: usize = 30;
const SESSIONS: [&str; 5] = ["Търсене", "Плащания", "Текстове", "Преглед", "Поправки"];
const LONG: &str =
    "Проект с много дълго име, което никога няма да се побере на един ред в малък прозорец";
/// The task of the example in the plan.
const TASK: i64 = 1;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Does {
    /// Saved, with no program.
    Rests,
    Works,
    Waits,
    Failed,
    Over,
}

#[derive(Serialize)]
pub struct List {
    projects: Vec<(i64, String)>,
    sessions: Vec<(i64, i64, Option<String>)>,
}

pub struct Scene {
    desk: Desk,
    count: Arc<AtomicUsize>,
    does: BTreeMap<i64, Does>,
    /// The sessions that wait, the oldest first.
    waits: Vec<i64>,
    long: bool,
    /// The task of the example waits with its question.
    asked: bool,
}

impl Scene {
    /// `count` is also read by the one who writes the memory down.
    pub fn new(desk: Desk, count: Arc<AtomicUsize>) -> Self {
        Self { desk, count, does: BTreeMap::new(), waits: vec![], long: false, asked: false }
    }

    pub fn begin(&mut self, memory: Option<&Memory>) {
        self.does = self.sessions().iter().map(|s| (s.number, Does::Rests)).collect();
        self.desk.begin(self.names(), self.sessions(), memory, []);
        // At the first start of all. Later the memory speaks of the same sessions.
        if memory.is_none() {
            self.nobody_started();
        }
        self.count_processes();
    }

    /// For the tabs and the list of the trial window: the projects, and the sessions with
    /// their project.
    pub fn list(&self) -> List {
        let sessions = self.sessions().into_iter().map(|s| (s.number, s.project, s.name));
        List { projects: self.names().projects.into_iter().collect(), sessions: sessions.collect() }
    }

    /// Makes one of the events of the strip. Gives a sentence for the person.
    pub fn event(&mut self, name: &str) -> Result<String, String> {
        let done = match name {
            "plan" => {
                self.reset(25);
                for session in [1, 2, 6, 11, 3] {
                    self.works(session);
                }
                self.task(3, tasks::State::Working);
                self.claude(3, waits(claude::For::Answer));
                self.task(3, tasks::State::Waiting);
                "Пет проекта с по пет сесии: четири работят, една чака отговор.".into()
            }
            "begin" => {
                let session = self.first(Does::Rests).or(self.first(Does::Over));
                let session = session.ok_or("Всички сесии вече са заети.")?;
                self.works(session);
                self.about(session, "започна да работи")
            }
            "ask" => {
                let session = self.first(Does::Works).ok_or(NOBODY)?;
                self.asks(session);
                self.about(session, "иска разрешение")
            }
            "answer" => {
                let session = *self.waits.first().ok_or("Сега никой не чака.")?;
                if session == 3 && self.asked {
                    self.task(3, tasks::State::Working);
                }
                self.desk.account(session, &answer("ana@example.com"));
                self.works(session);
                self.about(session, "получи отговор и продължи")
            }
            "fail" => {
                let session = self.first(Does::Works).ok_or(NOBODY)?;
                self.does(session, Does::Failed);
                if is_codex(session) {
                    self.codex(session, None, 0, Some(panel::LastTurn::Failed));
                } else {
                    self.claude(session, claude::State::Failed { why: "rate_limit".into() });
                }
                self.about(session, "спря с грешка")
            }
            "end" => {
                let session = self.first(Does::Works).ok_or(NOBODY)?;
                self.does(session, Does::Over);
                if is_codex(session) {
                    self.codex(session, None, 0, Some(panel::LastTurn::Done));
                } else {
                    let how = claude::End::Done;
                    self.claude(session, claude::State::Over { how, background: 0 });
                }
                self.about(session, "приключи")
            }
            "stop" => {
                let session = self.first(Does::Works).ok_or(NOBODY)?;
                self.does(session, Does::Over);
                if is_codex(session) {
                    self.codex(session, None, 0, Some(panel::LastTurn::Interrupted));
                } else {
                    let how = claude::End::Interrupted;
                    self.claude(session, claude::State::Over { how, background: 0 });
                }
                self.about(session, "беше спряна от теб")
            }
            "close" => {
                let session =
                    self.first(Does::Over).ok_or("Още никоя сесия не е приключила ход.")?;
                self.does(session, Does::Rests);
                self.claude(session, claude::State::Ended { why: None });
                self.about(session, "остана без програма")
            }
            "account" => {
                let session = self.first(Does::Works).or(self.first(Does::Rests));
                let session = session.ok_or("Всички сесии вече чакат или са приключили.")?;
                self.does(session, Does::Waits);
                self.desk.account(session, &answer("ina@example.com"));
                self.about(session, "е задържана от проверката на акаунта")
            }
            "codex" => {
                let one = self.does.iter().find(|(n, d)| is_codex(**n) && **d != Does::Waits);
                let session = *one.ok_or("Всички разговори с Codex вече чакат.")?.0;
                self.does(session, Does::Waits);
                self.codex(session, Some(panel::Turn::Works), 2, None);
                self.about(session, "има две искания от Codex")
            }
            "ten" => {
                self.reset(TEN);
                "Десет проекта с по три сесии. Нищо не работи и нищо не чака.".into()
            }
            "four" => {
                if self.does.len() != TEN {
                    self.reset(TEN);
                }
                for session in [1, 5, 8, 12] {
                    self.asks(session);
                }
                for session in [2, 14, 21] {
                    self.works(session);
                }
                "Десет проекта: четири сесии чакат, три работят.".into()
            }
            "many" => {
                self.reset(1000);
                for session in 1..=1000 {
                    match session % 10 {
                        1..=4 => self.works(session),
                        5 | 6 => self.asks(session),
                        _ => {}
                    }
                }
                "Хиляда сесии в двайсет проекта: 400 работят, 200 чакат.".into()
            }
            "long" => {
                self.long = !self.long;
                self.desk.set_names(self.names());
                self.desk.set_sessions(self.sessions());
                "Имената на първия проект и на първата му сесия са сменени.".into()
            }
            _ => return Err("Няма такова събитие.".into()),
        };
        self.count_processes();
        Ok(done)
    }

    fn nobody_started(&self) {
        self.desk.set_never_started(self.sessions().iter().map(|s| s.number));
    }

    fn reset(&mut self, count: usize) {
        self.desk.set_sessions([]);
        self.desk.forget_task(TASK);
        self.count.store(count, Ordering::Relaxed);
        self.waits.clear();
        self.asked = false;
        self.does = self.sessions().iter().map(|s| (s.number, Does::Rests)).collect();
        self.desk.set_names(self.names());
        self.desk.set_sessions(self.sessions());
        self.nobody_started();
    }

    fn sessions(&self) -> Vec<Session> {
        let count = self.count.load(Ordering::Relaxed);
        (0..count)
            .map(|n| {
                let number = i64::try_from(n).expect("a small number") + 1;
                let account = if is_codex(number) { "codex-work" } else { ACCOUNTS[n / 5 % 2] };
                let name = match number {
                    1 if self.long => Some(LONG.replace("Проект", "Сесия")),
                    // A name that is missing, to see how that is shown.
                    13 => None,
                    n if n <= 25 => Some(SESSIONS[(n as usize - 1) % 5].to_owned()),
                    n => Some(format!("Сесия {n}")),
                };
                Session { number, project: self.project(number), account: account.into(), name }
            })
            .collect()
    }

    fn project(&self, session: i64) -> i64 {
        let each = match self.count.load(Ordering::Relaxed) {
            ..=25 => 5,
            TEN => 3,
            _ => 50,
        };
        (session - 1) / each + 1
    }

    fn names(&self) -> Names {
        let projects = match self.count.load(Ordering::Relaxed) {
            ..=25 => 5,
            TEN => 10,
            _ => 20,
        };
        let project = |n: i64| match PROJECTS.get(n as usize - 1) {
            Some(_) if n == 1 && self.long => LONG.into(),
            Some(name) => (*name).into(),
            None => format!("Проект {n}"),
        };
        let accounts = [
            ("claude-work", "Claude, служебен"),
            ("claude-own", "Claude, личен"),
            ("codex-work", "Codex, служебен"),
        ];
        Names {
            projects: (1..=projects).map(|n| (n, project(n))).collect(),
            accounts: accounts.map(|(id, name)| (id.into(), name.into())).into(),
        }
    }

    fn about(&self, session: i64, what: &str) -> String {
        let all = self.sessions();
        let name = all.into_iter().find(|s| s.number == session).and_then(|s| s.name);
        let names = self.names();
        let project = &names.projects[&self.project(session)];
        format!("{project} · {}: {what}.", name.as_deref().unwrap_or("сесия без име"))
    }

    fn first(&self, does: Does) -> Option<i64> {
        self.does.iter().find(|(_, d)| **d == does).map(|(session, _)| *session)
    }

    fn does(&mut self, session: i64, does: Does) {
        self.does.insert(session, does);
        self.waits.retain(|waits| *waits != session);
        if does == Does::Waits {
            self.waits.push(session);
        }
    }

    fn works(&mut self, session: i64) {
        self.does(session, Does::Works);
        if is_codex(session) {
            self.codex(session, Some(panel::Turn::Works), 0, None);
        } else {
            self.claude(session, claude::State::Works);
        }
    }

    fn asks(&mut self, session: i64) {
        self.does(session, Does::Waits);
        if is_codex(session) {
            self.codex(session, Some(panel::Turn::Works), 1, None);
        } else {
            self.claude(session, waits(claude::For::Permission { tool: Some("Bash".into()) }));
        }
        self.desk.set_question(session, Some("Да изпълня ли „npm test“ в папката?".into()));
    }

    fn claude(&mut self, session: i64, state: claude::State) {
        if let claude::State::Waits { .. } = state {
            self.does(session, Does::Waits);
        }
        let since = SystemTime::now();
        let standing = claude::Standing {
            state,
            since,
            heard: Some(since),
            conversation: None,
            folder: None,
            model: None,
        };
        self.desk.claude(session, &standing);
    }

    fn codex(
        &self,
        session: i64,
        turn: Option<panel::Turn>,
        waiting: usize,
        last: Option<panel::LastTurn>,
    ) {
        let now = panel::Standing {
            place: format!("session-{session}"),
            waiting,
            server: panel::Server::Alive,
            turn,
            conversation: None,
            last,
            approves: Default::default(),
        };
        self.desk.codex(session, &codex::conversation(&now));
    }

    /// The task „Класиране“ of a session, as `desk-tasks` would give it.
    fn task(&mut self, session: i64, state: tasks::State) {
        let asks = state == tasks::State::Waiting;
        self.asked = asks;
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        self.desk.task(&tasks::Task {
            number: TASK,
            project: self.project(session),
            name: "Класиране".into(),
            goal: String::new(),
            expected: String::new(),
            files: vec![],
            accept: vec![],
            depends: vec![],
            given_by: tasks::By::Person,
            worker: tasks::Worker { session, account: ACCOUNTS[0].into() },
            own_copy: false,
            state,
            handed: false,
            aside: false,
            attempt: 1,
            question: asks.then(|| "Да включим ли съвместими продукти?".into()),
            cause: None,
            failure: None,
            note: None,
            outcome: None,
            checked_by: None,
            began: None,
            checks: vec![],
            unfollowed: false,
            changed_at: i64::try_from(now.as_millis()).unwrap_or_default(),
        });
    }

    /// Living programs are counted apart from work: one that waits lives too.
    fn count_processes(&self) {
        let count = |does| self.does.values().filter(|d| **d == does).count();
        let works = count(Does::Works);
        self.desk.set_diagnostic(Some(Diagnostic {
            in_work: works,
            handed: 0,
            processes: works + count(Does::Waits) + count(Does::Over) + count(Does::Failed),
            in_queue: 2,
        }));
    }
}

const ACCOUNTS: [&str; 2] = ["claude-work", "claude-own"];
const NOBODY: &str = "Сега никоя сесия не работи. Първо натисни „Сесия започва работа“.";

fn is_codex(session: i64) -> bool {
    session % 5 == 0
}

fn waits(what: claude::For) -> claude::State {
    claude::State::Waits { what, more: 0 }
}

/// The check of the account when this one is logged in and Ana was confirmed.
fn answer(email: &str) -> accounts::Answer {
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
