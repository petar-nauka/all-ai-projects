//! What he has chosen for the helpers, by project: which models a session may ask, with which key, up
//! to how much in a day. The window keeps it, in its database: in a file beside it a session could write
//! itself a „yes“ and a larger day with one line. The key itself is not in it, only its number in „Тайни“.

use crate::desk::{Note, lock, now_ms};
use desk_secret_use::helper::{self, DAY, End, MODELS, NotOpened, READ_ON, Second, Spent};
use desk_secret_use::{
    Choices, HelperGone, HelperNews, HelperQuestion, HelperSetup, HelperUse, HelperYes, NoHelp,
    Server,
};
use desk_secrets::{Project, Store};
use serde::{Deserialize, Serialize};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// A slip of the hand and no choice: a thousand dollars, in billionths of a dollar.
const LARGEST_DAY: u64 = 1_000 * 1_000_000_000;

/// For one project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Choice {
    /// None ticked: no helper there.
    pub models: Vec<String>,
    /// Its number in „Тайни“.
    pub key: Option<i64>,
    /// The first time in each session. If not, only the most for a day stops it.
    pub asks: bool,
    pub least_of_plan: Option<u8>,
}

impl Default for Choice {
    fn default() -> Self {
        Self { models: Vec::new(), key: None, asks: true, least_of_plan: None }
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct OfProject {
    /// The same project is the same number and the same folder, as in „Тайни“.
    project: Project,
    #[serde(flatten)]
    choice: Choice,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Kept {
    /// The most for 24 hours for all projects together, in billionths of a dollar. Without it nothing
    /// is sent, and it is never chosen for him.
    day: Option<u64>,
    projects: Vec<OfProject>,
}

/// Why it was not kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum NotKept {
    NoSuchModel,
    NoKey,
    BadDay,
    BadPlan,
    Disk,
}

/// Where the choices are kept, all of them as one text.
pub trait Keeps: Send + Sync {
    /// `None`: nothing was chosen yet.
    fn chosen(&self) -> io::Result<Option<String>>;
    /// In one step: after a sudden end the old text is there or the new one.
    fn choose(&self, text: &str) -> io::Result<()>;
}

/// Until the program ends, for a trial and a test.
#[derive(Default)]
pub struct InMemory(Mutex<Option<String>>);

impl Keeps for InMemory {
    fn chosen(&self) -> io::Result<Option<String>> {
        Ok(lock(&self.0).clone())
    }

    fn choose(&self, text: &str) -> io::Result<()> {
        *lock(&self.0) = Some(text.into());
        Ok(())
    }
}

/// The one that asks, and the page, have the same.
#[derive(Clone)]
pub struct Helpers {
    /// Here is the record of what was asked.
    folder: PathBuf,
    place: Arc<dyn Keeps>,
    /// Held while the choices are read and written anew.
    alone: Arc<Mutex<()>>,
}

impl Helpers {
    pub fn at(folder: &Path, place: Arc<dyn Keeps>) -> Self {
        Self { folder: folder.into(), place, alone: Arc::default() }
    }

    /// What the library needs. `server`: a made-up service, in a trial alone. `second`: where the costs
    /// of the day are kept beside their file.
    pub fn setup(&self, server: Option<Server>, second: Option<Box<dyn Second>>) -> HelperSetup {
        let own = self.clone();
        HelperSetup {
            server: server.unwrap_or(helper::OLLAMA),
            choices: Box::new(move |project| own.choices(project)),
            second,
            ..HelperSetup::none()
        }
    }

    /// What cannot be read allows nothing.
    pub(crate) fn choices(&self, project: &Project) -> Option<Choices> {
        let _alone = lock(&self.alone);
        let kept = self.read().ok()?;
        let own = kept.projects.into_iter().find(|one| one.project == *project)?.choice;
        (!own.models.is_empty()).then_some(Choices {
            models: own.models,
            key: own.key?,
            day: kept.day?,
            asks: own.asks,
            least_of_plan: own.least_of_plan,
        })
    }

    fn read(&self) -> io::Result<Kept> {
        let text = self.place.chosen()?;
        Ok(text.map(|text| serde_json::from_str(&text)).transpose()?.unwrap_or_default())
    }

    fn change(&self, change: impl FnOnce(&mut Kept)) -> Result<(), NotKept> {
        let _alone = lock(&self.alone);
        let mut kept = match self.read() {
            Ok(kept) => kept,
            // The program wrote no such text, and the page says that he chooses anew.
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof
                ) =>
            {
                Kept::default()
            }
            Err(_) => return Err(NotKept::Disk),
        };
        change(&mut kept);
        let text = serde_json::to_string(&kept).map_err(|_| NotKept::Disk)?;
        self.place.choose(&text).map_err(|_| NotKept::Disk)
    }

    pub fn keep(&self, store: &Store, project: Project, choice: Choice) -> Result<(), NotKept> {
        if choice.models.iter().any(|name| helper::model(name).is_none()) {
            return Err(NotKept::NoSuchModel);
        }
        if choice.least_of_plan.is_some_and(|least| !(1..=99).contains(&least)) {
            return Err(NotKept::BadPlan);
        }
        let is_there = |key| keys(store, &project).iter().any(|one| one.number == key);
        // Without a model it may stand without a key: nothing is asked then.
        let is_right = match choice.key {
            Some(key) => is_there(key),
            None => choice.models.is_empty(),
        };
        if !is_right {
            return Err(NotKept::NoKey);
        }
        self.change(|kept| {
            // One of an earlier project with this number goes too.
            kept.projects.retain(|one| one.project.number != project.number);
            if choice != Choice::default() {
                kept.projects.push(OfProject { project, choice });
            }
        })
    }

    /// `None`: nothing is sent for any project.
    pub fn keep_day(&self, day: Option<u64>) -> Result<(), NotKept> {
        if day.is_some_and(|day| !(1..=LARGEST_DAY).contains(&day)) {
            return Err(NotKept::BadDay);
        }
        self.change(|kept| kept.day = day)
    }

    /// What the page needs for this project, and the newest `count` of what was asked in all of them.
    /// `works`: what is with a model now. What only the library knows is put in by the desk.
    pub fn page(
        &self,
        store: &Store,
        project: &Project,
        works: &[HelperUse],
        count: usize,
    ) -> HelperPage {
        let (kept, damaged) = {
            let _alone = lock(&self.alone);
            self.read().map_or_else(|_| (Kept::default(), true), |kept| (kept, false))
        };
        let own = kept.projects.into_iter().find(|one| one.project == *project);
        let mut past: Vec<_> = helper::past(&self.folder)
            .unwrap_or_default()
            .into_iter()
            .map(|one| HelperPast {
                at: one.at,
                number: one.number,
                session: one.about.session_name,
                project: one.about.project_name,
                model: one.about.model,
                first_line: one.about.first_line,
                worst: one.worst,
                works: works.iter().any(|now| now.number == one.number),
                end: one.end,
            })
            .collect();
        past.sort_by_key(|one| std::cmp::Reverse((one.works, one.at, one.number)));
        let more = past.len() > count;
        past.truncate(count);
        HelperPage {
            models: MODELS
                .iter()
                .map(|m| Price { name: m.name, input: m.input, output: m.output })
                .collect(),
            read_on: READ_ON,
            keys: keys(store, project),
            choice: own.map(|one| one.choice).unwrap_or_default(),
            day: kept.day,
            damaged,
            spent: Day::NotRead,
            past,
            more,
            allowed: Vec::new(),
        }
    }

    /// What this session asked in the last 24 hours, and what it cost.
    pub fn of_session(&self, session: &str) -> Counted {
        let from = now_ms().saturating_sub(DAY);
        let past = helper::past(&self.folder).unwrap_or_default();
        let own: Vec<_> =
            past.iter().filter(|one| one.at >= from && one.about.session == session).collect();
        Counted { count: own.len(), cost: own.iter().map(|one| cost(one)).sum() }
    }
}

fn cost(one: &helper::Past) -> u64 {
    one.end.as_ref().map_or(one.worst, |end| end.cost)
}

/// Those that a session of this project may use. Their names are read while „Тайни“ is locked too.
fn keys(store: &Store, project: &Project) -> Vec<KeyName> {
    let all = store.list().unwrap_or_default();
    all.into_iter()
        .filter(|entry| entry.is_for(project))
        .map(|entry| KeyName { number: entry.number, name: entry.name, each_time: entry.ask })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyName {
    pub number: i64,
    pub name: String,
    /// He is asked for it each time, whatever is chosen here.
    pub each_time: bool,
}

/// In thousandths of a dollar for a million tokens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Price {
    pub name: &'static str,
    pub input: u32,
    pub output: u32,
}

/// What was spent in the last 24 hours, in billionths of a dollar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Day {
    /// `ahead`: some of it has an hour that has not come yet, and counts for longer.
    Read { sum: u64, ahead: bool },
    /// The record shows less than was spent. Nothing is sent until he says that it may go on.
    Lost { was: u64, shows: u64 },
    /// It cannot be read, and then nothing is sent.
    NotRead,
}

impl From<Result<Spent, NotOpened>> for Day {
    fn from(spent: Result<Spent, NotOpened>) -> Self {
        match spent {
            Ok(Spent { sum, ahead }) => Self::Read { sum, ahead },
            Err(NotOpened::Lost { was, shows }) => Self::Lost { was, shows },
            Err(_) => Self::NotRead,
        }
    }
}

/// All sums are in billionths of a dollar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HelperPage {
    pub models: Vec<Price>,
    pub read_on: &'static str,
    pub keys: Vec<KeyName>,
    pub choice: Choice,
    pub day: Option<u64>,
    /// The choices cannot be read. Nothing is sent until he chooses anew.
    pub damaged: bool,
    /// In the last 24 hours.
    pub spent: Day,
    pub past: Vec<HelperPast>,
    pub more: bool,
    /// The sessions that ask no more, by his „until the end“.
    pub allowed: Vec<Allowed>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Allowed {
    pub session: String,
    pub session_name: String,
    /// Each up to a length of the answer.
    pub models: Vec<HelperYes>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HelperPast {
    pub at: u64,
    pub number: u64,
    pub session: String,
    pub project: String,
    pub model: String,
    pub first_line: String,
    pub worst: u64,
    pub works: bool,
    /// Nothing while it works, and when the program was broken off in the middle.
    pub end: Option<End>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Counted {
    pub count: usize,
    pub cost: u64,
}

/// What he has to be told of a session, as a fact: the page has the words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HelperNote {
    pub session_name: String,
    pub what: HelperSays,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HelperSays {
    Refused(NoHelp),
    Gone(HelperGone),
    MayNotAsk,
}

/// So many that have ended are still told to the page, which shows each only for a moment.
const ENDED: usize = 6;

/// What the corner of the window shows of the helpers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HelpersNow {
    pub questions: Vec<HelperWaits>,
    /// Allowed, and two others are with a model.
    pub waiting: Vec<HelperUse>,
    pub running: Vec<HelperUse>,
    pub ended: Vec<HelperEnded>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HelperWaits {
    #[serde(flatten)]
    pub question: HelperQuestion,
    pub until: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HelperEnded {
    #[serde(flatten)]
    pub was: HelperUse,
    pub end: End,
    pub at: u64,
}

impl HelpersNow {
    /// `until`: when a question that comes now is refused. Gives what he has to be told in words.
    pub fn hear(&mut self, news: HelperNews, until: u64) -> Option<Note> {
        let says = |session, session_name, what| Note {
            session,
            words: String::new(),
            closed: matches!(what, HelperSays::MayNotAsk),
            read: false,
            gone: matches!(what, HelperSays::Gone(_)),
            server: false,
            names: false,
            helper: Some(HelperNote { session_name, what }),
        };
        match news {
            HelperNews::Question(question) => self.questions.push(HelperWaits { question, until }),
            HelperNews::QuestionGone { number, session, session_name, why } => {
                self.questions.retain(|waits| waits.question.number != number);
                return Some(says(session, session_name, HelperSays::Gone(why)));
            }
            HelperNews::Waits(waits) => self.waiting.push(waits),
            HelperNews::WaitsNoMore { number } => self.waiting.retain(|one| one.number != number),
            HelperNews::Started(started) => self.running.push(started),
            HelperNews::Ended { number, end, .. } => {
                let place = self.running.iter().position(|run| run.number == number)?;
                let was = self.running.remove(place);
                self.ended.push(HelperEnded { was, end, at: now_ms() });
                let many = self.ended.len().saturating_sub(ENDED);
                self.ended.drain(..many);
            }
            HelperNews::Refused { session, session_name, why } => {
                return Some(says(session, session_name, HelperSays::Refused(why)));
            }
            HelperNews::MayNotAsk { session, session_name } => {
                return Some(says(session, session_name, HelperSays::MayNotAsk));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use desk_secrets::{For, Hidden};
    use serde_json::json;

    fn project(number: i64) -> Project {
        Project { number, folder: format!(r"C:\Проекти\{number}") }
    }

    struct Here {
        folder: tempfile::TempDir,
        place: Arc<InMemory>,
        store: Store,
        helpers: Helpers,
        key: i64,
    }

    fn here() -> Here {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::at(folder.path());
        let own = For::Chosen(vec![project(1)]);
        let value = Hidden::new("example-key-not-real".into());
        let key = store.add("Ключ", &value, own, false).unwrap();
        let place = Arc::new(InMemory::default());
        let helpers = Helpers::at(folder.path(), place.clone());
        Here { folder, place, store, helpers, key }
    }

    impl Here {
        fn choice(&self) -> Choice {
            Choice {
                models: vec!["mimo-v2.6-flash".into()],
                key: Some(self.key),
                ..Choice::default()
            }
        }

        fn page(&self, number: i64) -> HelperPage {
            self.helpers.page(&self.store, &project(number), &[], 50)
        }
    }

    #[test]
    fn nothing_is_asked_until_all_three_are_chosen() {
        let here = here();
        let asks = || here.helpers.choices(&project(1));
        assert_eq!((here.page(1).choice, here.page(1).day), (Choice::default(), None));
        assert_eq!(asks(), None);
        here.helpers.keep(&here.store, project(1), here.choice()).unwrap();
        assert_eq!(asks(), None, "there is no most for a day");
        here.helpers.keep_day(Some(500_000_000)).unwrap();
        let now = asks().unwrap();
        assert_eq!((now.key, now.day, now.asks), (here.key, 500_000_000, true));
        // Not for another project, and not for another folder with the same number.
        assert_eq!(here.helpers.choices(&project(2)), None);
        let moved = Project { folder: "C:\\else".into(), ..project(1) };
        assert_eq!(here.helpers.choices(&moved), None);
        here.helpers.keep_day(None).unwrap();
        assert_eq!(asks(), None);
        here.helpers.keep_day(Some(1)).unwrap();
        here.helpers.keep(&here.store, project(1), Choice::default()).unwrap();
        assert_eq!((asks(), here.page(1).day), (None, Some(1)));
    }

    #[test]
    fn what_cannot_be_right_is_not_kept() {
        let here = here();
        let keep = |number, choice| here.helpers.keep(&here.store, project(number), choice);
        let own = here.choice();
        let models = vec!["a-model-without-a-price".into()];
        assert_eq!(keep(1, Choice { models, ..own.clone() }), Err(NotKept::NoSuchModel));
        assert_eq!(keep(1, Choice { key: None, ..own.clone() }), Err(NotKept::NoKey));
        // The key is not for this one.
        assert_eq!(keep(2, own.clone()), Err(NotKept::NoKey));
        for least in [0, 100] {
            let least_of_plan = Some(least);
            assert_eq!(keep(1, Choice { least_of_plan, ..own.clone() }), Err(NotKept::BadPlan));
        }
        for day in [0, LARGEST_DAY + 1] {
            assert_eq!(here.helpers.keep_day(Some(day)), Err(NotKept::BadDay));
        }
        assert_eq!(here.place.chosen().unwrap(), None);
    }

    #[test]
    fn what_cannot_be_read_allows_nothing_until_he_chooses_anew() {
        let here = here();
        for broken in ["", "{\"day\":1", "{\"day\":\"much\",\"projects\":[]}"] {
            here.helpers.keep(&here.store, project(1), here.choice()).unwrap();
            here.helpers.keep_day(Some(1)).unwrap();
            here.place.choose(broken).unwrap();
            assert_eq!(here.helpers.choices(&project(1)), None);
            assert!(here.page(1).damaged);
            here.helpers.keep_day(Some(7)).unwrap();
            let page = here.page(1);
            assert_eq!((page.damaged, page.day, page.choice), (false, Some(7), Choice::default()));
        }
        struct Closed;
        impl Keeps for Closed {
            fn chosen(&self) -> io::Result<Option<String>> {
                Err(io::Error::other("closed"))
            }
            fn choose(&self, _: &str) -> io::Result<()> {
                panic!("what was not read is not written over")
            }
        }
        let closed = Helpers::at(here.folder.path(), Arc::new(Closed));
        assert_eq!(closed.choices(&project(1)), None);
        assert_eq!(closed.keep_day(Some(1)), Err(NotKept::Disk));
    }

    #[test]
    fn a_file_that_a_session_writes_chooses_nothing() {
        let here = here();
        here.helpers.keep(&here.store, project(1), here.choice()).unwrap();
        here.helpers.keep_day(Some(5)).unwrap();
        let more = here.place.chosen().unwrap().unwrap().replace("\"asks\":true", "\"asks\":false");
        assert!(more.contains("\"asks\":false"));
        std::fs::write(here.folder.path().join("helpers.json"), more).unwrap();
        let now = here.helpers.choices(&project(1)).unwrap();
        assert_eq!((now.asks, now.day), (true, 5));
        let names = std::fs::read_dir(here.folder.path()).unwrap();
        let own = names.filter(|one| one.as_ref().unwrap().file_name() != "helpers.json").count();
        here.helpers.keep_day(Some(6)).unwrap();
        assert_eq!(std::fs::read_dir(here.folder.path()).unwrap().count(), own + 1);
    }

    #[test]
    fn the_value_of_the_key_is_not_in_the_choices_and_not_on_the_page() {
        let here = here();
        here.helpers.keep(&here.store, project(1), here.choice()).unwrap();
        let kept = here.place.chosen().unwrap().unwrap();
        let page = serde_json::to_string(&here.page(1)).unwrap();
        assert!(!format!("{kept}{page}").contains("example-key"));
        assert!(page.contains("Ключ"));
    }

    /// `src/helperBridge.ts` reads these names.
    #[test]
    fn the_page_gets_the_names_that_it_knows() {
        let here = here();
        let page = serde_json::to_value(here.page(1)).unwrap();
        let mut names: Vec<_> = page.as_object().unwrap().keys().cloned().collect();
        names.sort();
        assert_eq!(
            names.join(" "),
            "allowed choice damaged day keys models more past readOn spent"
        );
        assert_eq!(
            page["choice"],
            json!({"models": [], "key": null, "asks": true, "leastOfPlan": null})
        );
        assert_eq!(
            page["models"][0],
            json!({"name": "mimo-v2.6-flash", "input": 140, "output": 280})
        );
        assert_eq!(serde_json::to_value(NotKept::NoSuchModel).unwrap(), "noSuchModel");
        let why = HelperSays::Refused(NoHelp::TooMuch { left: 1, worst: 2, ahead: false });
        assert_eq!(
            serde_json::to_value(why).unwrap(),
            json!({"refused": {"too_much": {"left": 1, "worst": 2, "ahead": false}}})
        );
        assert_eq!(page["spent"], "notRead");
        let lost = Day::from(Err(NotOpened::Lost { was: 2, shows: 1 }));
        assert_eq!(serde_json::to_value(lost).unwrap(), json!({"lost": {"was": 2, "shows": 1}}));
        assert_eq!(serde_json::to_value(HelperSays::MayNotAsk).unwrap(), "may_not_ask");
    }
}
