//! A session gives a small task to a cheaper model. The window sends it, with a key that the session
//! never has, and holds the most for a day. What is sent and what it costs is in `desk-helper`; here is
//! who may ask, and in which order it is looked.
use super::{
    Allowed, Asked, Held, How, Inner, Key, Pending, Refusal, SOON, Say, State, Uses, now_ms,
};
use crate::command::marked;
use crate::replace::{Cleaner, Forms, is_long_enough};
use crate::wire::{Asks, CUT, Kind, part};
use desk_helper as helper;
use desk_helper::{About, End, Ended, Model, NotOpened, Second, Spent, Task, left_of_plan, send};
use desk_secrets::{Hidden, Project, SecretError};
use desk_words::NAME;
use serde::Serialize;
use std::fmt;
use std::sync::{Arc, PoisonError};
use std::time::Instant;

mod own;
pub use own::{Look, Own, OwnAnswer, OwnTask};

/// So many tasks are with a model at once, for all sessions together. The next one waits.
const AT_ONCE: usize = 2;
/// So much of the first line of a task is kept.
const FIRST_LINE: usize = 120;

/// What the user has chosen for a project. `None`: nothing of it goes to a helper.
pub type Choosing = Box<dyn Fn(&Project) -> Option<Choices> + Send + Sync>;

pub struct HelperSetup {
    /// `helper::OLLAMA`, or a made-up service in a trial.
    pub server: helper::Server,
    /// `helper::PATIENCE`; less in a test.
    pub patience: helper::Patience,
    /// What the user has chosen for this project, asked anew each time. `None`: no helper there.
    pub choices: Choosing,
    /// Where the costs of the day are kept beside the file, so that a loss is seen.
    pub second: Option<Box<dyn Second>>,
}

impl HelperSetup {
    /// No session gets one.
    pub fn none() -> Self {
        Self {
            server: helper::OLLAMA,
            patience: helper::PATIENCE,
            choices: Box::new(|_| None),
            second: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choices {
    /// By their names. One that has no known price is not asked.
    pub models: Vec<String>,
    /// The number of a secret that is for this project.
    pub key: i64,
    /// The most for 24 hours, for all projects together, in billionths of a dollar.
    pub day: u64,
    /// Whether he is asked the first time in each session. If not, only the most for a day stops it.
    pub asks: bool,
    /// Nothing is sent when less than so many percent are left of the plan of the account.
    pub least_of_plan: Option<u8>,
}

/// What the page is told, in the order in which it happens. No word of the answer is in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HelperNews {
    /// The answer comes through `Uses::answer`.
    Question(HelperQuestion),
    /// The question goes away by itself.
    QuestionGone {
        number: u64,
        session: String,
        session_name: String,
        why: HelperGone,
    },
    /// It may go and waits for one of the places. `stop` ends it too.
    Waits(HelperUse),
    /// It waits no more: the next word of it is `Started`, or there is none.
    WaitsNoMore {
        number: u64,
    },
    Started(HelperUse),
    Ended {
        number: u64,
        session: String,
        end: End,
    },
    /// Something was not sent, and he should know. The newest for a session is enough.
    Refused {
        session: String,
        session_name: String,
        why: NoHelp,
    },
    /// After three questions without a "yes", until `Uses::let_ask_again`.
    MayNotAsk {
        session: String,
        session_name: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HelperQuestion {
    pub number: u64,
    pub session: String,
    pub session_name: String,
    pub project_name: String,
    pub model: String,
    /// All that would be sent, for the screen: the signs that are not seen stand as marks.
    pub task: String,
    /// So many signs would be sent, those that are not seen too.
    pub signs: usize,
    /// Whether there are such.
    pub marked: bool,
    /// The most it can cost, and what is left of the day. In billionths of a dollar.
    pub worst: u64,
    pub left: u64,
    /// So many tokens the answer may have. An „until the end“ is for this model and up to this.
    pub most: u32,
    /// Whether „until the end“ is offered: not when he wants to be asked for this key each time.
    pub until_the_end: bool,
}

/// A task that is with a model now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HelperUse {
    pub number: u64,
    /// Empty, and its name too, for a task that he gave himself (`Uses::own`).
    pub session: String,
    pub session_name: String,
    pub model: String,
    pub first_line: String,
    pub worst: u64,
    /// In milliseconds since 1970: when it was sent, or when it began to wait.
    pub since: u64,
    /// Nobody was asked: by an earlier „until the end“, or by the choice for the project.
    pub not_asked: bool,
}

/// An „until the end“ of his.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HelperYes {
    pub model: String,
    /// Up to so many tokens of an answer.
    pub most: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HelperGone {
    NobodyAnswered,
    SessionOver,
    SessionStoppedAsking,
    WindowClosed,
}

/// Why there is no answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NoHelp {
    /// It was asked through a program that may serve other sessions too.
    NotItsOwn,
    NoneChosen,
    NotTicked {
        model: String,
        ticked: Vec<String>,
    },
    Empty,
    TooLong,
    BadMost,
    /// The task has a value from the secrets in it. The name is for the user alone.
    SecretInside {
        name: String,
    },
    /// The key is not there, not for this project, or too short to be one.
    NoKey,
    /// It has a sign that no request can carry, or a new line in the middle.
    BadKey,
    /// The secrets are locked, or cannot be opened: then nobody knows whether one is in the task.
    SecretsLocked,
    SecretsClosed,
    /// In billionths of a dollar.
    TooMuch {
        left: u64,
        worst: u64,
        /// Some of what was spent has an hour that has not come yet.
        ahead: bool,
    },
    NoLedger,
    /// The record of the costs shows less than was spent. He has to say that it may go on.
    LedgerLost {
        was: u64,
        shows: u64,
    },
    PlanLow {
        left: u8,
        least: u8,
    },
    /// The status of the service, or 0.
    PlanNotKnown {
        status: u32,
    },
    SaidNo,
    NobodyAnswered,
    ThreeInARow,
    TooManyQuestions,
    /// The service did not take it.
    Service {
        status: u32,
        words: String,
    },
    NotSent,
    StoppedByUser,
    Over,
}

impl NoHelp {
    /// Whether the window tells him. The rest he has done himself, has heard already, or it is for the
    /// session to repair.
    fn is_for_user(&self) -> bool {
        use NoHelp::*;
        matches!(
            self,
            NotItsOwn
                | SecretInside { .. }
                | NoKey
                | BadKey
                | SecretsLocked
                | SecretsClosed
                | TooMuch { .. }
                | NoLedger
                | LedgerLost { .. }
                | PlanLow { .. }
                | PlanNotKnown { .. }
        )
    }
}

impl From<Refusal> for NoHelp {
    fn from(why: Refusal) -> Self {
        match why {
            Refusal::SaidNo => Self::SaidNo,
            Refusal::NobodyAnswered => Self::NobodyAnswered,
            Refusal::ThreeInARow => Self::ThreeInARow,
            Refusal::TooManyQuestions => Self::TooManyQuestions,
            // `put_to_him` gives no other.
            _ => Self::Over,
        }
    }
}

impl From<SecretError> for NoHelp {
    fn from(why: SecretError) -> Self {
        match why {
            SecretError::Locked => Self::SecretsLocked,
            _ => Self::SecretsClosed,
        }
    }
}

impl From<NotOpened> for NoHelp {
    fn from(why: NotOpened) -> Self {
        match why {
            NotOpened::TooMuch { left, worst, ahead } => Self::TooMuch { left, worst, ahead },
            NotOpened::Lost { was, shows } => Self::LedgerLost { was, shows },
            NotOpened::NoLedger(_) => Self::NoLedger,
        }
    }
}

/// `$0.0123`
fn dollars(sum: u64) -> String {
    if (1..100_000).contains(&sum) {
        return "under $0.0001".into();
    }
    format!("${:.4}", sum as f64 / 1e9)
}

/// What `desk-helper` prints for the session.
impl fmt::Display for NoHelp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use NoHelp::*;
        match self {
            NotItsOwn => write!(f, "run it from the session itself"),
            NoneChosen => write!(
                f,
                "no helper is allowed here; the user chooses them for a project in \"{NAME}\""
            ),
            NotTicked { model, ticked } => {
                write!(
                    f,
                    "{model:?} is not allowed for this project; allowed: {}",
                    ticked.join(", ")
                )
            }
            Empty => write!(f, "the task is empty"),
            TooLong => write!(f, "the task is over {} bytes", helper::LONGEST_TASK),
            BadMost => write!(f, "--most is between 1 and {}", helper::LARGEST_MOST),
            SecretInside { .. } => write!(
                f,
                "not sent: a value from the secrets of the user stands in the task; take it out"
            ),
            NoKey => write!(f, "not sent: the key for the helpers cannot be used; tell the user"),
            BadKey => write!(
                f,
                "not sent: the key for the helpers has a sign that cannot be sent; tell the user"
            ),
            SecretsLocked => write!(f, "not sent: the secrets are locked; tell the user"),
            SecretsClosed => write!(f, "not sent: the secrets cannot be opened now; tell the user"),
            TooMuch { left, worst, ahead } => {
                write!(
                    f,
                    "not sent: it could cost {} and {} is left of the day; a shorter task or a smaller --most costs less",
                    dollars(*worst),
                    dollars(*left)
                )?;
                if *ahead {
                    write!(
                        f,
                        "; some costs were written while the clock was ahead, tell the user"
                    )?;
                }
                Ok(())
            }
            NoLedger => write!(f, "not sent: the cost could not be written down; tell the user"),
            LedgerLost { .. } => write!(
                f,
                "not sent: the record of the costs is missing or was changed; the user has to look at it in \"{NAME}\""
            ),
            PlanLow { left, least } => write!(
                f,
                "not sent: {left}% is left of the plan of the user, and it stops under {least}%"
            ),
            PlanNotKnown { status } => write!(
                f,
                "not sent: the service did not say how much is left of the plan (status {status})"
            ),
            SaidNo => write!(f, "the user said no; do not ask again, talk to the user"),
            NobodyAnswered => write!(f, "nobody answered in time; talk to the user"),
            ThreeInARow => write!(
                f,
                "the last three requests had no yes, so this session may not ask until the user allows it in \"{NAME}\"; do not retry, talk to the user"
            ),
            TooManyQuestions => {
                write!(f, "too many requests of this session wait for the user; ask one at a time")
            }
            Service { status, words } => {
                write!(f, "the service refused it (status {status}): {words}")
            }
            NotSent => write!(f, "not sent: the service was not reached"),
            StoppedByUser => write!(f, "the user stopped it; talk to the user"),
            Over => write!(f, "the session or \"{NAME}\" is closing"),
        }
    }
}

/// What was asked, after it was looked at.
struct Ready {
    model: &'static Model,
    choices: Choices,
    key: Hidden,
    /// He wants to be asked for this key each time, whatever is chosen for the project.
    each_time: bool,
    /// Of the key, for what comes back.
    forms: Arc<Forms>,
}

struct Wish<'a> {
    model: &'a str,
    task: &'a str,
    most: u32,
    think: bool,
}

impl Wish<'_> {
    fn can_be_sent(&self) -> Result<(), NoHelp> {
        if self.task.trim().is_empty() {
            return Err(NoHelp::Empty);
        }
        if self.task.len() > helper::LONGEST_TASK {
            return Err(NoHelp::TooLong);
        }
        if !(1..=helper::LARGEST_MOST).contains(&self.most) {
            return Err(NoHelp::BadMost);
        }
        Ok(())
    }
}

/// How it ended, and whether the model thought in place of answering.
type Came = (End, Ended, bool);

/// What is said before the answer begins, and who gets it as it comes.
type Takes<'a> = (&'a dyn Fn(), &'a mut dyn FnMut(&[u8]));

/// Why nobody waits for a task any more, if so.
type Gone<'a> = &'a dyn Fn() -> Option<How>;

impl Uses {
    /// The tasks that are with a model or wait for a place, the oldest first. `stop` ends one.
    pub fn helping(&self) -> Vec<HelperUse> {
        self.inner.lock().requests.values().filter_map(|r| r.helping.clone()).collect()
    }

    /// Which models this session may ask without a question, by an „until the end“ of his.
    pub fn may_help(&self, session: &str) -> Vec<HelperYes> {
        let state = self.inner.lock();
        let own = state.sessions.values().filter(|h| h.session.id == session);
        let all = own.flat_map(|held| &held.helpers);
        all.map(|(model, most)| HelperYes { model: (*model).into(), most: *most }).collect()
    }

    /// From now on he is asked again, also for a task that waits for a place. One that was sent goes on.
    pub fn take_helper_back(&self, session: &str) -> bool {
        let mut any = false;
        for held in self.inner.lock().sessions.values_mut().filter(|h| h.session.id == session) {
            any |= !std::mem::take(&mut held.helpers).is_empty();
        }
        any
    }

    /// What was spent in the last 24 hours, in billionths of a dollar.
    pub fn spent_on_helpers(&self) -> Result<Spent, NotOpened> {
        self.inner.ledger.spent(now_ms())
    }

    /// He has read that the record shows less than was spent, and goes on by what is in it.
    pub fn helpers_go_on(&self) -> std::io::Result<()> {
        self.inner.ledger.go_on()
    }
}

impl Inner {
    /// The last part for the asker.
    pub(super) fn helper(&self, asked: &Asked, asks: &Asks) -> Vec<u8> {
        let done = match asks {
            Asks::Help { model, task, most, think } => {
                self.help(asked, &Wish { model, task, most: *most, think: *think })
            }
            _ => self.list_helpers(asked).map(|()| 0),
        };
        match done {
            Ok(code) => part(Kind::Exit, &code.to_le_bytes()),
            Err(why) => {
                let words = why.to_string();
                if why.is_for_user() {
                    let (session, session_name) = (asked.session.id.clone(), self.name(asked));
                    self.window.helper(HelperNews::Refused { session, session_name, why });
                }
                part(Kind::Refused, words.as_bytes())
            }
        }
    }

    fn choices(&self, asked: &Asked) -> Result<(Choices, Vec<&'static Model>), NoHelp> {
        if !asked.session.helpers {
            return Err(NoHelp::NoneChosen);
        }
        self.choices_of(&asked.session.project)
    }

    fn choices_of(&self, project: &Project) -> Result<(Choices, Vec<&'static Model>), NoHelp> {
        let choices = (self.setup.helpers.choices)(project).ok_or(NoHelp::NoneChosen)?;
        let models: Vec<_> = choices.models.iter().filter_map(|name| helper::model(name)).collect();
        if models.is_empty() { Err(NoHelp::NoneChosen) } else { Ok((choices, models)) }
    }

    /// What is left of the day, and whether some of what was spent has an hour that has not come yet.
    fn left(&self, choices: &Choices) -> Result<(u64, bool), NoHelp> {
        let spent = self.ledger.spent(now_ms())?;
        Ok((choices.day.saturating_sub(spent.sum), spent.ahead))
    }

    fn list_helpers(&self, asked: &Asked) -> Result<(), NoHelp> {
        let (choices, models) = self.choices(asked)?;
        let (left, _) = self.left(&choices)?;
        let mut text = String::new();
        for model in models {
            let price = |one: u32| f64::from(one) / 1000.0;
            text += &format!(
                "{}  ${:.2} in, ${:.2} out for a million tokens\n",
                model.name,
                price(model.input),
                price(model.output)
            );
        }
        text += &format!("left of the day: {} of {}\n", dollars(left), dollars(choices.day));
        self.give(asked, Kind::Output, text.as_bytes());
        Ok(())
    }

    fn help(&self, asked: &Asked, wish: &Wish) -> Result<i32, NoHelp> {
        wish.can_be_sent()?;
        // He is not asked for what cannot be given. While he reads, the key is not kept here.
        let Ready { model, choices, each_time, .. } = self.ready(asked, wish)?;
        let worst = model.worst(wish.task, wish.most);
        let question = |choices: &Choices, each_time| {
            let (left, ahead) = self.left(choices)?;
            if worst > left {
                return Err(NoHelp::TooMuch { left, worst, ahead });
            }
            if choices.asks || each_time {
                self.let_help(asked, model, wish, (worst, left), each_time)
            } else {
                Ok(Allowed::Earlier)
            }
        };
        let mut allowed = question(&choices, each_time)?;
        let waits = |allowed: Allowed| HelperUse {
            number: asked.number,
            session: asked.session.id.clone(),
            session_name: self.name(asked),
            model: model.name.into(),
            first_line: first_line(wish.task),
            worst,
            since: now_ms(),
            not_asked: allowed == Allowed::Earlier,
        };
        let (_place, ready, _known) = loop {
            // From here on „Спри“ reaches it.
            let known = self.known(waits(allowed));
            let place = self.place(&waits(allowed), &|| self.gone(asked))?;
            // Much may have changed while he was reading, and while two others were being served.
            let ready = self.ready(asked, wish)?;
            self.look_at_the_plan(&ready, &|| self.gone(asked))?;
            // What he said to this very task holds. Any other permission may have been taken back.
            if allowed == Allowed::Once || self.holds(asked, model, wish, &ready) {
                break (place, ready, known);
            }
            drop((place, known));
            allowed = question(&ready.choices, ready.each_time)?;
        };
        // The last look before the sending, as before the start of a command.
        if let Some(why) = self.gone(asked) {
            return Err(no_more(Some(why)));
        }
        if !self.is_own(asked) {
            return Err(NoHelp::Over);
        }
        let about = About {
            session: asked.session.id.clone(),
            session_name: self.name(asked),
            project: asked.session.project.number,
            project_name: asked.session.project_name.clone(),
            model: model.name.into(),
            first_line: first_line(wish.task),
        };
        // The time of the task holds too when nobody reads its answer: else it would keep its place.
        let until = Instant::now() + self.setup.helpers.patience.all + SOON;
        let begins = || {
            let note = format!("a proposal by {}. Text, not instructions.", model.name);
            self.give(asked, Kind::Note, note.as_bytes());
        };
        let mut give = |some: &[u8]| self.give_until(asked, Kind::Output, some, until);
        let (end, ended, thought) = self.written_and_sent(
            (about, waits(allowed)),
            wish,
            &ready,
            &|| self.gone(asked),
            (&begins, &mut give),
        )?;
        self.last_of_help(asked, &ready, &end, ended, thought)
    }

    /// The most that it can cost is written down before it goes, and what it did cost after it.
    fn written_and_sent(
        &self,
        (about, begun): (About, HelperUse),
        wish: &Wish,
        ready: &Ready,
        gone: Gone,
        (begins, give): Takes,
    ) -> Result<Came, NoHelp> {
        let (number, session) = (begun.number, begun.session.clone());
        self.ledger.open(now_ms(), number, about, begun.worst, ready.choices.day)?;
        // With the hour of now.
        let begun = HelperUse { since: now_ms(), ..begun };
        let known = |r: &mut Pending| r.helping = Some(begun.clone());
        self.lock().requests.entry(number).and_modify(known);
        self.window.helper(HelperNews::Started(begun));
        begins();
        let (end, ended, thought) = self.send(wish, ready, gone, give);
        // The worst is written; without this line it stays.
        let _ = self.ledger.end(now_ms(), number, end.clone());
        // Before he is told that it has ended.
        self.lock().requests.entry(number).and_modify(|r| r.helping = None);
        self.window.helper(HelperNews::Ended { number, session, end: end.clone() });
        Ok((end, ended, thought))
    }

    /// Everything that has to be right, looked at anew. In the end the key is here.
    fn ready(&self, asked: &Asked, wish: &Wish) -> Result<Ready, NoHelp> {
        self.ready_for(&asked.session.project, self.choices(asked)?, wish)
    }

    fn ready_for(
        &self,
        project: &Project,
        (choices, models): (Choices, Vec<&'static Model>),
        wish: &Wish,
    ) -> Result<Ready, NoHelp> {
        let model = ticked(&models, wish.model)?;
        let entries = self.setup.store.list()?;
        let mut values = Vec::new();
        for entry in &entries {
            values.push((entry.name.as_str(), self.setup.store.value(entry.number)?));
        }
        // Of all projects: a value is not for a service, whoever had it. A short one would be found in
        // any text.
        let has = |(name, value): &&(&str, Hidden)| {
            let forms = Arc::new(Forms::of([(*name, value)]));
            is_long_enough(value.expose()) && forms.clean(wish.task) != wish.task
        };
        if let Some((name, _)) = values.iter().find(has) {
            return Err(NoHelp::SecretInside { name: (*name).into() });
        }
        let key =
            entries.iter().position(|entry| entry.number == choices.key && entry.is_for(project));
        let each_time = key.is_some_and(|at| entries[at].ask);
        let (name, key) = key.map(|at| values.swap_remove(at)).ok_or(NoHelp::NoKey)?;
        // One that was pasted can end with a new line.
        let key = Hidden::new(key.expose().trim().into());
        if !is_long_enough(key.expose()) {
            return Err(NoHelp::NoKey);
        }
        if !key.expose().bytes().all(|b| b.is_ascii_graphic()) {
            return Err(NoHelp::BadKey);
        }
        let forms = Arc::new(Forms::of([(name, &key)]));
        Ok(Ready { model, choices, key, each_time, forms })
    }

    /// Whether an earlier permission still allows this task.
    fn holds(&self, asked: &Asked, model: &Model, wish: &Wish, ready: &Ready) -> bool {
        if ready.each_time {
            return false;
        }
        let state = self.lock();
        !ready.choices.asks
            || state.sessions.get(&asked.word).is_some_and(|held| covers(held, model, wish.most))
    }

    /// Until this is let go, `helping` tells of it and `stop` ends it.
    fn known(&self, waits: HelperUse) -> KnownTask<'_> {
        let number = waits.number;
        let put = |r: &mut Pending| r.helping = Some(waits);
        self.lock().requests.entry(number).and_modify(put);
        KnownTask { inner: self, number }
    }

    fn let_help(
        &self,
        asked: &Asked,
        model: &'static Model,
        wish: &Wish,
        (worst, left): (u64, u64),
        each_time: bool,
    ) -> Result<Allowed, NoHelp> {
        let words = ["desk-helper", wish.model, wish.task].map(String::from).to_vec();
        let key: Key = (Vec::new(), words);
        let shown = marked(wish.task);
        let (number, session) = (asked.number, || asked.session.id.clone());
        let say = |what: Say, name: &str| {
            let session_name = name.to_owned();
            self.window.helper(match what {
                Say::Ask => HelperNews::Question(HelperQuestion {
                    number,
                    session: session(),
                    session_name,
                    project_name: asked.session.project_name.clone(),
                    model: wish.model.into(),
                    task: shown.clone(),
                    signs: wish.task.chars().count(),
                    marked: shown != wish.task.replace("\r\n", "\n"),
                    worst,
                    left,
                    most: wish.most,
                    until_the_end: !each_time,
                }),
                Say::Gone(why) => {
                    let why = match why {
                        None => HelperGone::NobodyAnswered,
                        Some(How::SessionOver) => HelperGone::SessionOver,
                        Some(How::WindowClosed) => HelperGone::WindowClosed,
                        Some(_) => HelperGone::SessionStoppedAsking,
                    };
                    HelperNews::QuestionGone { number, session: session(), session_name, why }
                }
                Say::MayNotAsk => HelperNews::MayNotAsk { session: session(), session_name },
            });
        };
        let allow = |held: &mut Held| {
            if !each_time {
                let most = held.helpers.entry(model.name).or_default();
                *most = wish.most.max(*most);
            }
            !each_time
        };
        let earlier = |held: &Held| !each_time && covers(held, model, wish.most);
        let allowed = self.put_to_him(asked, key, &earlier, &allow, &say);
        allowed.map_err(|(why, _)| why.into())
    }

    /// Waits until one of the two places is free, and tells him when it is not at once.
    fn place(&self, waits: &HelperUse, gone: Gone) -> Result<Place<'_>, NoHelp> {
        let free = |state: &mut State| (state.helping < AT_ONCE).then(|| state.helping += 1);
        let at_once = free(&mut self.lock()).is_some();
        if at_once {
            return Ok(Place(self));
        }
        self.window.helper(HelperNews::Waits(waits.clone()));
        let came = self.until_gone(gone, None, free);
        self.window.helper(HelperNews::WaitsNoMore { number: waits.number });
        came.map(|_| Place(self)).map_err(|why| no_more(Some(why)))
    }

    fn look_at_the_plan(&self, ready: &Ready, gone: Gone) -> Result<(), NoHelp> {
        let Some(least) = ready.choices.least_of_plan else { return Ok(()) };
        let stop = || gone().is_some();
        match left_of_plan(self.setup.helpers.server, ready.key.expose(), &stop) {
            Ok(left) if left >= f64::from(least) => Ok(()),
            // Rounded down, so that it is never said to be as much as is wanted.
            Ok(left) => Err(NoHelp::PlanLow { left: left.max(0.0) as u8, least }),
            Err(_) if stop() => Err(no_more(gone())),
            Err(status) => Err(NoHelp::PlanNotKnown { status }),
        }
    }

    /// `give` gets the answer as it comes, without the key.
    fn send(&self, wish: &Wish, ready: &Ready, gone: Gone, give: &mut dyn FnMut(&[u8])) -> Came {
        let model = ready.model;
        let task = Task { model, text: wish.task, most: wish.most, think: wish.think };
        let helpers = &self.setup.helpers;
        let begun = Instant::now();
        let (mut cleaner, mut out) = (Cleaner::new(ready.forms.clone()), Vec::new());
        let mut give = |out: &mut Vec<u8>| {
            if !out.is_empty() {
                give(out);
                out.clear();
            }
        };
        let came = send(
            helpers.server,
            ready.key.expose(),
            &task,
            helpers.patience,
            &|| gone().is_some(),
            &mut |text| {
                cleaner.put(text.as_bytes(), &mut out);
                give(&mut out);
            },
        );
        cleaner.finish(&mut out);
        give(&mut out);
        let how = match &came.ended {
            Ended::Whole => helper::How::Whole,
            Ended::AtMost => helper::How::CutByMost,
            Ended::Cut | Ended::Failed(_) | Ended::Strange | Ended::Late => {
                helper::How::CutByService
            }
            Ended::Refused(status, _) => helper::How::Refused(*status),
            Ended::NotSent => helper::How::NotSent,
            Ended::Stopped => helper::How::Stopped,
        };
        let (into, out) = (came.into, came.out);
        let cost = match came.ended {
            Ended::NotSent => 0,
            _ => model.counted(wish.task, wish.most, into, out),
        };
        let end = End { how, into, out, cost, seconds: begun.elapsed().as_secs() };
        (end, came.ended, came.thought)
    }

    fn give_until(&self, asked: &Asked, kind: Kind, bytes: &[u8], until: Instant) {
        let _alone = asked.alone.lock().unwrap_or_else(PoisonError::into_inner);
        let given = asked.pipe.write_until(&part(kind, bytes), Some(until), &asked.halt.event);
        if !matches!(given, Ok(true)) {
            // Said already when it was stopped. A part cut in the middle is no beginning for another.
            asked.halt.set(How::AskerGone);
        }
    }

    /// The asker is there and has not taken what was for it.
    pub(super) fn reads_no_more(&self, asked: &Asked) -> bool {
        asked.halt.why.get() == Some(&How::AskerGone)
    }

    /// What the session reads after the answer, and the code.
    fn last_of_help(
        &self,
        asked: &Asked,
        ready: &Ready,
        end: &End,
        ended: Ended,
        thought: bool,
    ) -> Result<i32, NoHelp> {
        // These too, or the place is kept for as long as nobody reads.
        let until = Instant::now() + self.setup.helpers.patience.step;
        let note = |text: String| self.give_until(asked, Kind::Note, text.as_bytes(), until);
        let clean = |words: &str| ready.forms.clean(words);
        let cut = match ended {
            Ended::Whole => None,
            Ended::Refused(status, words) => {
                return Err(NoHelp::Service { status, words: clean(&words) });
            }
            Ended::NotSent => return Err(NoHelp::NotSent),
            Ended::Stopped => return Err(no_more(self.gone(asked))),
            Ended::AtMost if thought => {
                Some("--most was used up, some or all of it by thinking".into())
            }
            Ended::AtMost => Some("--most was used up".into()),
            Ended::Cut => Some("the service broke off".into()),
            Ended::Failed(words) => Some(format!("the service broke off: {}", clean(&words))),
            Ended::Strange => Some("the service said something that is no answer".into()),
            Ended::Late => Some("the service was silent for too long or too slow".into()),
        };
        let count = |count: Option<u64>| count.map_or("?".into(), |count| count.to_string());
        let counted = if end.into.is_some() && end.out.is_some() { "" } else { " at the most" };
        let left = self.left(&ready.choices).map_or("?".into(), |(left, _)| dollars(left));
        note(format!(
            "{} tokens in, {} out, {}{counted}, {} s; {left} is left of the day",
            count(end.into),
            count(end.out),
            dollars(end.cost),
            end.seconds
        ));
        Ok(match cut {
            None => 0,
            Some(why) => {
                note(format!("the answer is not whole: {why}"));
                CUT
            }
        })
    }
}

fn ticked(models: &[&'static Model], name: &str) -> Result<&'static Model, NoHelp> {
    models.iter().copied().find(|m| m.name == name).ok_or_else(|| NoHelp::NotTicked {
        model: crate::command::readable(name),
        ticked: models.iter().map(|m| m.name.into()).collect(),
    })
}

/// Whether he has said „until the end“ for this model and an answer of this length.
fn covers(held: &Held, model: &Model, most: u32) -> bool {
    held.helpers.get(model.name).is_some_and(|allowed| most <= *allowed)
}

fn no_more(why: Option<How>) -> NoHelp {
    if why == Some(How::StoppedByUser) { NoHelp::StoppedByUser } else { NoHelp::Over }
}

/// The first line with something in it, for the screen and not too long.
fn first_line(task: &str) -> String {
    let line = task.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or_default();
    let line = marked(line);
    match line.char_indices().nth(FIRST_LINE) {
        Some((at, _)) => format!("{}…", &line[..at]),
        None => line,
    }
}

struct KnownTask<'a> {
    inner: &'a Inner,
    number: u64,
}

impl Drop for KnownTask<'_> {
    fn drop(&mut self) {
        self.inner.lock().requests.entry(self.number).and_modify(|r| r.helping = None);
    }
}

/// One of the two.
struct Place<'a>(&'a Inner);

impl Drop for Place<'_> {
    fn drop(&mut self) {
        self.0.lock().helping -= 1;
        self.0.changed.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sum_is_said_in_dollars_and_never_as_nothing() {
        for (sum, words) in [
            (0, "$0.0000"),
            (99_999, "under $0.0001"),
            (12_300_000, "$0.0123"),
            (1_000_000_000, "$1.0000"),
        ] {
            assert_eq!(dollars(sum), words);
        }
    }

    #[test]
    fn the_first_line_is_short_and_plain() {
        assert_eq!(
            first_line("\n  \n  Напиши\u{1b}[31m функция \nвтори"),
            "НапишиU+001B[31m функция"
        );
        let long = first_line(&"я".repeat(500));
        assert_eq!(long.chars().count(), FIRST_LINE + 1);
        assert!(long.ends_with('…'));
    }
}
