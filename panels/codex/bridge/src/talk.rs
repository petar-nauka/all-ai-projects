//! The conversations that are open, each with a server of its own. They live here and not in
//! the page: a panel that leaves the page and comes back finds everything as it was, and a
//! request waits also while no panel is there. Nothing here knows about Tauri.

mod past;
mod said;

pub use past::{PastList, PastOne, Picked};
pub use said::SaidCopy;

use crate::around::{After, Around};
use crate::git;
use crate::inside::Seen;
use crate::kept::{FORM, Head, Kept, KeptError, body};
use crate::trust::Answers;
use crate::untried::Untried;
use crate::view::{
    Approves, AsksTrust, Choice, Doing, Entry, Form, Gone, Hold, Letter, Limit, Limits, OTHER,
    Offer, Open, Own, Problem, Repository, Reviewable, Reviewed, Skill, Top, Update, Wanted, Who,
    Word, ask, beside, decided, entry, findings, is_open, ran, request, reviewer, sandbox, words,
    wrote,
};
use desk_codex::{
    Account, Approvals, CHECKED_VERSIONS, Cause, Codex, Conversation, Decision, Error, Event, Me,
    Message, RequestId, Review, Reviewer, Rules, Sandbox, Start, Target, Tokens, TurnEnd, Unknown,
    is_newer,
};
use desk_costs::{Otherwise, Says, Sum, Total, Uses};
use desk_talk::drops::picture;
use desk_talk::kept::{Files, Keep, Record};
use desk_talk::{
    Act, By, Change, Deed, Earlier, Fill, Found, Glance, Held, LastTurn, Line, Mark,
    Message as Later, Named, News, NotGiven, Other, Outcome, Picture, Queue, Ran, Rests, Search,
    Sent, Server, Sheet, Teller, Turn, Waits, above, files, now as clock,
};
use desk_words::{say, text};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::OsString;
use std::os::windows::io::BorrowedHandle;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant, SystemTime};

/// The shortest time between two pieces for the panel: at most 40 a second.
const PAUSE: Duration = Duration::from_millis(25);
/// By this name Codex says that the rules of a conversation have changed.
const RULES: &str = "thread/settings/updated";
/// How long a server may take to end by itself when it is asked to.
const POLITE: Duration = Duration::from_secs(5);
/// The same, for each of its two steps, when the person takes back that everything is allowed.
const AT_ONCE: Duration = Duration::from_secs(1);
/// With one message.
const PICTURES: usize = 5;
const FILES: usize = 20;
/// As many as Codex gives at once to the letters of a name. It may have found more.
const FOUND: usize = 50;
/// For a message to a turn that cannot take it any more.
fn over_words() -> &'static str {
    text(
        "Ходът вече свърши и съобщението не беше добавено. Текстът е в полето: „Изпрати“ започва с него нов ход.",
        "The turn is already over and the message was not added. The text is in the field: “Send” begins a new turn with it.",
    )
}

/// What a name from the list stands for. Who approves is not here: it is the person, until they
/// choose another with [`Talks::approves`].
#[derive(Clone)]
pub struct What {
    /// The program, its first arguments, the folder and the variables of the account, as the
    /// rules for starting describe them.
    pub start: Start,
    /// The folder of the project, in which Codex works.
    pub project: PathBuf,
    /// `None` leaves it to the settings of the account. The same for the next two. When the sandbox is
    /// left out and Codex then answers that there is none, it is started again to only read.
    pub approvals: Option<Approvals>,
    pub sandbox: Option<Sandbox>,
    pub model: Option<String>,
    /// The number of an earlier conversation to return to.
    pub conversation: Option<String>,
}

/// How a conversation stands, for a mark on a tab that is not in front.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Standing {
    pub place: String,
    /// How many requests and questions wait for the person.
    pub waiting: usize,
    pub server: Server,
    pub turn: Option<Turn>,
    /// Once something was written in it: the number for a return.
    pub conversation: Option<String>,
    /// How the last turn ended, since this server was started. `None` while the first one or
    /// the next one goes on.
    pub last: Option<LastTurn>,
    #[serde(skip_serializing_if = "Approves::is_person")]
    pub approves: Approves,
}

/// That a conversation stands in another way than was told before, or that the first request
/// that waits is another one or is about something else: see [`Talks::asks`]. Also that Codex has
/// said something new of the limits: see [`Talks::limits`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Told {
    /// The window that opened it, and the name of its place there.
    pub window: String,
    pub place: String,
    /// `None`: its place was closed.
    pub now: Option<Standing>,
    /// Why the last turn failed, until the next one begins: `rate_limit`, `authentication_failed`,
    /// `server_error`, `invalid_request` and `model_not_found`, as Claude Code calls the same;
    /// `server_ended` when the server ended in the middle of it; `no_connection` when the service
    /// was not reached or went away, `too_long` for a conversation that the model cannot hold,
    /// `no_answer` when Codex did not say that it took the message. Nothing when the last turn did
    /// not fail, and when Codex does not say what kind of failure it is.
    pub why: Option<&'static str>,
}

/// What the host hears about the login of a conversation, before it says whether the
/// conversation may go on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heard<'a> {
    /// The answer of Codex to `account/read`, as it came: JSON text with an email in it.
    Account(&'a str),
    /// Codex did not say who is logged in.
    NoAnswer,
    /// A turn has failed because Codex no longer takes the login.
    LoginRefused,
}

type May = Arc<dyn Fn(&str, &str, Heard) -> bool + Send + Sync>;

/// The function of the host, with the window and the place that it is asked about.
struct Judge {
    window: String,
    place: String,
    may: May,
}

impl Judge {
    /// Not to be called while the conversation is locked: the host may take its time.
    fn lets(&self, heard: Heard) -> bool {
        (self.may)(&self.window, &self.place, heard)
    }
}

type KeptChoice = Arc<dyn Fn(&str, &str) -> Choice + Send + Sync>;
type Chosen = Arc<dyn Fn(&str, &str, &Choice) + Send + Sync>;

/// The two functions of the host that keep what the person chose.
#[derive(Clone)]
struct Keeper {
    kept: KeptChoice,
    chosen: Chosen,
}

type Tell = Box<dyn Fn(&Choice) + Send + Sync>;
type Folders = Arc<dyn Fn(&str, &str) -> Option<Keep> + Send + Sync>;

/// How a place is opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Opening {
    /// Nothing starts by itself: what was kept is shown, and the server waits for
    /// [`Talks::start`].
    pub waits: bool,
    /// Whether it is kept on the disk, where [`Talks::keeping`] says.
    pub keep: bool,
}

impl Default for Opening {
    /// It starts at once, and it is kept.
    fn default() -> Self {
        Self { waits: false, keep: true }
    }
}

/// When something happened that is kept at once: how many things were asked and how many wait,
/// the turn that goes on, the last one, and whether Codex has the conversation.
type Moment = (u32, usize, Option<String>, Option<String>, bool);
type Panel = Box<dyn Fn(Update) -> bool + Send>;

struct Asked {
    id: RequestId,
    /// The item of Codex that it is about.
    item: Option<(String, String)>,
}

/// The first request or question that waits: its number, and what it is about.
type First = (u32, Option<String>);
/// All that the host is told of one conversation.
type AllTold = (Standing, Option<Word>, Option<First>, Option<Limits>);

/// How far a review has come.
#[derive(Default)]
struct Course {
    /// Codex names the start of a review by the number of the reviewer inside, and all the rest
    /// by the number of the review.
    inside: Option<String>,
    /// Whether one of its commands went well.
    read: bool,
    /// The text that it ended with. It comes once more, as an answer.
    said: Option<String>,
    /// What it ended with stands in the conversation.
    shown: bool,
}

/// A start that waits for the answer about what the project has set: [`Talk::run`] goes on with it.
struct Asking {
    run: u64,
    earlier: Option<String>,
    how: How,
    number: String,
}

/// What an earlier try of the same start has shown.
#[derive(Clone, Copy, Default)]
struct How {
    /// A sandbox is named also when nobody names one.
    reads: bool,
    /// The account says that the project is not trusted, so without a "yes" neither do we.
    distrusts: bool,
}

#[derive(Default)]
struct Inner {
    /// The folder of the project.
    project: PathBuf,
    top: Top,
    /// What stands in the conversation, by the turn and the number of each item of Codex.
    sheet: Sheet<Own, (String, String), Asked>,
    top_changed: bool,
    /// The MCP servers that the host gave to the start that runs, by their names in it.
    own_servers: Vec<String>,
    panel: Option<(u32, Panel)>,
    /// The last [`Moment`], and whether a new one came that was not kept.
    moment: Moment,
    to_keep: bool,
    /// What Codex gave back had a beginning that is not here.
    cut: bool,
    /// Why the conversation and the message on the queue are not on the disk.
    unkept: [Option<String>; 2],
    queue: Queue,
    /// Taken from the queue at the end of a turn, and not sent yet.
    due: Option<Later>,

    codex: Option<Arc<Codex>>,
    /// Counts the starts, so that a late word from an earlier server is not heard.
    run: u64,
    asking: Option<Asking>,
    /// The end was asked for by the person.
    ending: bool,
    /// The account that the person has seen. The answers are counted, because a question
    /// about it may be overtaken by a later one.
    seen: Option<Who>,
    asked_account: u64,
    /// Since when nobody has said whose login it is, over all questions without an answer.
    unnamed: Option<Instant>,
    /// Counts the readings of the limits: only the last one is news.
    asked_limits: u64,
    /// A host decides about the account, and it did not let this start open a conversation.
    hosted: bool,
    not_let: bool,
    /// The start that goes on is for a new conversation, also when it is made again.
    fresh: bool,
    turn: Option<String>,
    last_turn: Option<String>,
    last: Option<LastTurn>,
    /// Why it failed: see [`Told::why`].
    why: Option<Word>,
    /// The last turn of this server that Codex has ended. What ends it once more is no news.
    ended: Option<String>,
    stop: bool,
    /// What the second agent of Codex is deciding on, by the number of each decision.
    deciding: HashSet<String>,
    /// What the person chose, until this conversation or its server is another one. What holds is in
    /// [`Top::approves`].
    chosen: Approves,
    /// [`Top::after_turn`] does not wait for the end of the turn.
    at_once: bool,
    /// It came with another login, so no press takes it back.
    for_account: bool,
    /// A turn by rules that nobody chose is being stopped, and the server ends if that fails.
    ends_soon: bool,
    /// The rules of the last time that the person approved. Only these are written on the disk.
    usual: Option<(serde_json::Value, Option<Word>, serde_json::Value)>,
    /// Something was written in this conversation, so Codex keeps it.
    written: bool,
    /// What the turn that goes on, or the last one, was given to, and where it begins in the
    /// conversation.
    by: Option<By>,
    from: usize,
    /// When the turn that goes on began.
    began: Option<Instant>,
    /// The lists that Codex gave to this start of the server.
    models: Option<Vec<Offer>>,
    skills: Option<Vec<Skill>>,
    /// The choice was made before this start or for another login, so it may not be offered now.
    kept: bool,
    /// When the turn began and when each of its commands that has not ended was first seen, in
    /// milliseconds since 1970: for what the host is told of them.
    since: u64,
    runs: HashMap<(String, String), Began>,
    /// The message that began the turn that goes on, by its place in the conversation.
    asked: Option<usize>,
    /// The changes of files, for the request that belongs to them.
    changes: HashMap<(String, String), Vec<Change>>,
    /// What Git said last of the project.
    repository: Option<Repository>,
    /// The review that goes on.
    review: Course,
    /// The turn whose interruption was asked for.
    interrupted: Option<String>,
    /// Who is told how it stands, with its window and place, and what was told last.
    teller: Option<(String, String, Sender<News<Told>>)>,
    told: Option<AllTold>,
    /// Who hears what is used, with its place.
    uses: Option<(String, Uses)>,
    used: Used,
}

/// What Codex has said of the tokens of this conversation since the server began.
#[derive(Default)]
struct Used {
    /// The conversation began in this start of the server.
    new: bool,
    total: Option<Tokens>,
    /// The questions of turns that this server had. It matters only when nobody knows what of the
    /// total was counted before.
    here: Tokens,
    /// `total` is not told yet.
    waits: bool,
}

impl Used {
    fn hears(&mut self, total: Option<Tokens>, last: Option<Tokens>, in_turn: bool) {
        // Codex can say the same once more.
        if total.is_none() || total == self.total {
            return;
        }
        (self.total, self.waits) = (total, true);
        if let Some(last) = last.filter(|_| in_turn) {
            self.here.input = self.here.input.saturating_add(last.input);
            self.here.cached = self.here.cached.saturating_add(last.cached);
            self.here.output = self.here.output.saturating_add(last.output);
        }
    }
}

fn sum(t: Tokens) -> Sum {
    let sent = Some(t.input.saturating_sub(t.cached));
    Sum { sent, answered: Some(t.output), cached: Some(t.cached), ..Sum::default() }
}

impl Inner {
    fn top(&mut self) -> &mut Top {
        self.top_changed = true;
        &mut self.top
    }

    fn standing(&self, place: &str) -> Standing {
        let open = self.top.conversation.as_ref().filter(|_| self.written);
        Standing {
            place: place.into(),
            waiting: self.top.waiting,
            server: self.top.server.clone(),
            turn: self.top.turn,
            conversation: open.map(|c| c.id.clone()),
            last: self.last,
            approves: self.top.approves,
        }
    }

    /// Nothing was started yet. Then nothing of it is told to the host either.
    fn rests(&self) -> bool {
        self.top.rests.is_some()
    }

    fn tell(&mut self) {
        let Some((window, place, to)) = self.teller.as_ref().filter(|_| !self.rests()) else {
            return;
        };
        let limits = self.top.limits.clone();
        let now = Some((self.standing(place), self.why, self.sheet.first(), limits));
        if self.told != now {
            // An error only means that nobody listens any more.
            let standing = now.as_ref().map(|(standing, ..)| standing.clone());
            let (window, place) = (window.clone(), place.clone());
            let _ = to.send(News::Stands(Told { window, place, now: standing, why: self.why }));
            self.told = now;
        }
    }

    /// The top as the panel gets it.
    fn shown(&self) -> Top {
        use Hold::{AccountChanged, AccountChecked, AccountUnknown};
        let held = matches!(self.top.hold, Some(AccountChecked | AccountChanged | AccountUnknown));
        Top {
            waits_for_account: self.hosted && (held || self.not_let),
            last: self.last,
            why: self.why,
            queued: self.queue.seen(),
            ..self.top.clone()
        }
    }

    /// Another login than the one that the person or the host has seen here.
    fn is_another(&self, who: &Who) -> bool {
        self.seen.as_ref().is_some_and(|seen| seen != who)
    }

    /// The start gave no conversation, and nothing of what waited for it goes.
    fn not_opened(&mut self, problem: Problem) {
        self.nothing_goes();
        self.top().problem = Some(problem);
    }

    fn nothing_goes(&mut self) {
        self.person_approves();
        if self.due.take().is_some() {
            let why = text("Разговорът не беше отворен.", "The conversation was not opened.");
            self.queue.back(why.into());
        }
    }

    /// The login is not the one that the person or the host has confirmed.
    fn account_is_held(&self) -> bool {
        !matches!(self.top.hold, None | Some(Hold::Reviewer))
    }

    /// What was read is of an account that is not confirmed now.
    fn forget_limits(&mut self) {
        self.asked_limits += 1;
        if self.top.limits.is_some() {
            self.top().limits = None;
        }
    }

    /// After a turn, and when nothing more will come.
    fn tell_used(&mut self) {
        let (Some((place, uses)), Some(total), Some(open)) =
            (&self.uses, self.used.total, &self.top.conversation)
        else {
            return;
        };
        if !std::mem::take(&mut self.used.waits) {
            return;
        }
        let model = open.model.clone();
        let here = std::mem::take(&mut self.used.here);
        let now = (here != Tokens::default()).then(|| (model.clone(), sum(here)));
        // One counter for all models of the conversation.
        let all = vec![Total { counter: String::new(), model, sum: sum(total) }];
        let says = Says {
            conversation: open.id.clone(),
            new: self.used.new,
            before: false,
            all,
            otherwise: Otherwise::Now(now.into_iter().collect()),
        };
        uses(place, says);
    }

    /// Gives the panel what has changed since the last time, and tells how it stands.
    fn flush(&mut self) {
        self.tell();
        if self.turn.is_none() {
            self.tell_used();
        }
        let now = (
            self.sheet.requests(),
            self.sheet.waiting(),
            self.turn.clone(),
            self.last_turn.clone(),
            self.written,
        );
        if self.moment != now {
            self.moment = now;
            self.to_keep = true;
        }
        let changed = self.sheet.take();
        let top = std::mem::take(&mut self.top_changed);
        let Some((_, panel)) = &self.panel else { return };
        let update = Update {
            whole: changed.whole,
            typed: None,
            top: top.then(|| self.shown()),
            added: changed.added,
            entries: changed.entries,
        };
        if update != Update::default() && !panel(update) {
            self.panel = None;
        }
    }

    fn is_ours(&self, conversation: &str) -> bool {
        self.top.conversation.as_ref().is_some_and(|c| c.id == conversation)
    }

    /// The rules that Codex says of this conversation hold now. What it narrows is narrowed in the
    /// choice too, so that only a press widens it again. A mixture stands only under „всичко“.
    fn holds_now(&mut self) {
        let now = self.top.conversation.as_ref().and_then(Approves::of).unwrap_or(self.chosen);
        self.chosen = self.chosen.min(now);
        self.top.approves = now;
    }

    /// Everything is allowed, or more than was chosen: what goes on so is not waited for.
    fn is_loose(&self) -> bool {
        self.top.approves == Approves::All || self.not_ours()
    }

    /// It holds rules that allow more than the person chose.
    fn not_ours(&self) -> bool {
        self.top.conversation.as_ref().is_some_and(|open| self.chosen.is_passed_by(open))
    }

    /// From here on nothing is left of a choice of who approves.
    fn person_approves(&mut self) {
        (self.chosen, self.at_once, self.for_account) = (Approves::Person, false, false);
        let top = self.top();
        (top.approves, top.asked_approves, top.after_turn) = (Approves::Person, None, false);
    }

    /// The person approves again as soon as [`Talk::change`] can start Codex anew: after the turn
    /// when the reviewer of Codex decides in it, and at once when nobody does.
    fn back_to_person(&mut self) {
        if self.chosen != Approves::Person && self.top.asked_approves.is_none() {
            self.at_once = self.chosen == Approves::All;
            self.top().after_turn = true;
        }
    }

    /// The same because the login is another one: no press takes it back.
    fn leaves_the_choice(&mut self) {
        self.back_to_person();
        self.for_account = self.top.after_turn;
    }

    /// As it is written on the disk: who approved is not among it.
    fn for_disk(&self, open: &Open) -> Open {
        let mut open = open.clone();
        if Approves::of(&open) != Some(Approves::Person) {
            open.reviewer = reviewer(Reviewer::Person);
            let usual = self.usual.clone();
            (open.approvals, open.sandbox_asked, open.sandbox) = usual.unwrap_or_else(|| {
                ("on-request".into(), None, serde_json::json!({ "type": "readOnly" }))
            });
        }
        open
    }

    /// A turn of this conversation has failed because of the login.
    fn is_refused(&self, event: &Event) -> bool {
        match event {
            Event::TurnEnded { conversation, turn, end: TurnEnd::Failed { .. } } => {
                self.is_ours(conversation)
                    && self.codex.as_ref().is_some_and(|codex| codex.login_refused(turn))
            }
            _ => false,
        }
    }

    /// What the next turn is given to, and what of it Codex must be told.
    fn next(&self, open: &Open) -> (By, Choice) {
        let choice = &self.top.choice;
        let Some(model) = choice.model.clone() else {
            let by = By { model: open.model.clone(), effort: open.effort.clone() };
            return (by, Choice::default());
        };
        let same = model == open.model && (choice.effort.is_none() || choice.effort == open.effort);
        let told = if same { Choice::default() } else { choice.clone() };
        (By { model, effort: choice.effort.clone() }, told)
    }

    /// Compares a choice of an earlier time with this list. Codex would take a model that it no
    /// longer has, and every turn would fail. What is gone, and what the next turn is told then.
    fn gone(&self, open: &Open, all: &[Offer]) -> Option<(Gone, Choice)> {
        let Choice { model: Some(model), effort } = &self.top.choice else { return None };
        let offer = |name: &str| all.iter().find(|m| m.model == name);
        let has =
            |offer: &Offer, effort: &str| offer.efforts.iter().any(|(name, _)| name == effort);
        let same = offer(model);
        if all.is_empty() || same.is_some_and(|o| effort.as_ref().is_none_or(|e| has(o, e))) {
            return None;
        }
        // The conversation itself can stand on what is gone: then Codex is told its default.
        let stands = |o: &&Offer| open.effort.as_ref().is_none_or(|e| has(o, e));
        let (now, told) = match offer(&open.model).filter(stands) {
            Some(_) => {
                (By { model: open.model.clone(), effort: open.effort.clone() }, Choice::default())
            }
            None => {
                let other = same.or_else(|| all.iter().find(|m| m.is_default)).unwrap_or(&all[0]);
                let step = (!other.efforts.is_empty()).then(|| other.default_effort.clone());
                let told = Choice { model: Some(other.model.clone()), effort: step.clone() };
                (By { model: other.model.clone(), effort: step }, told)
            }
        };
        let effort = effort.clone().filter(|_| same.is_some());
        Some((Gone { model: model.clone(), effort, now }, told))
    }

    /// Codex named another model or effort for the turn that goes on.
    fn stamp(&mut self, new: By) {
        self.sheet.stamp(self.from, &new);
        self.by = Some(new);
    }

    /// Why nothing can be sent now.
    fn cannot(&self) -> Option<&'static str> {
        let none_open = text("Няма отворен разговор.", "There is no open conversation.");
        if self.top.asked_approves.is_some() {
            return Some(changing());
        }
        let open = self.top.conversation.is_some() && self.top.state.is_some();
        if !open || self.codex.is_none() || self.top.problem.is_some() {
            return Some(none_open);
        }
        if self.top.hold.is_some() || self.not_ours() {
            return Some(text(
                "Ходът е задържан: виж какво пише горе.",
                "The turn is on hold: see what is written above.",
            ));
        }
        self.top.turn.map(|_| {
            text(
                "Codex още не е свършил с предишното.",
                "Codex has not finished with the previous one yet.",
            )
        })
    }

    /// The server, the conversation and the turn that a message can be added to.
    fn going(&self) -> Result<(Arc<Codex>, String, String), &'static str> {
        let none_open = text("Няма отворен разговор.", "There is no open conversation.");
        let open = self.top.conversation.as_ref().ok_or(none_open)?;
        let codex = self.codex.clone().filter(|_| self.top.problem.is_none()).ok_or(none_open)?;
        if self.top.hold.is_some() || self.not_ours() {
            return Err(text(
                "Съобщението не беше добавено: виж какво пише горе.",
                "The message was not added: see what is written above.",
            ));
        }
        match (self.top.turn, &self.turn) {
            (None, _) => Err(over_words()),
            _ if self.top.compacts => Err(compacts()),
            _ if self.top.reviews.is_some() => Err(reviews()),
            // The turn that goes on is still not by the rules of the person.
            _ if self.top.after_turn => Err(text(
                "Ти разрешаваш след края на този ход. Нека съобщението изчака дотогава.",
                "You give permission after this turn. Let the message wait until then.",
            )),
            (Some(Turn::Stops), _) => Err(text(
                "Ходът се прекъсва и вече не приема съобщения.",
                "The turn is being interrupted and no longer accepts messages.",
            )),
            (Some(Turn::Works), Some(turn)) => Ok((codex, open.id.clone(), turn.clone())),
            _ => Err(text(
                "Codex още не е започнал този ход. Опитай пак след миг.",
                "Codex has not begun this turn yet. Try again in a moment.",
            )),
        }
    }

    /// A turn is asked for from here.
    fn begin(&mut self, by: By) {
        self.by = Some(by);
        self.from = self.sheet.entries().len();
        self.began = Some(Instant::now());
        self.since = clock();
        self.asked = None;
        self.last_turn = None;
        (self.last, self.why) = (None, None);
        self.stop = false;
        self.review = Course::default();
        self.top().turn = Some(Turn::Asked);
    }

    /// `why`: see [`Told::why`].
    fn end_of_turn(&mut self, turn: Option<String>, how: LastTurn, why: Option<Word>) {
        let of_the_person = !self.top.compacts && self.top.reviews.is_none();
        if let (Some(began), Some(turn)) = (self.began.take(), &turn)
            && how == LastTurn::Done
            && of_the_person
        {
            let took = u64::try_from(began.elapsed().as_millis()).unwrap_or(u64::MAX);
            self.sheet.worked(turn, took);
        }
        let end = if how == LastTurn::Interrupted { Ran::Interrupted } else { Ran::Unknown };
        let mut runs: Vec<_> = std::mem::take(&mut self.runs).into_values().collect();
        runs.sort_by_key(|one| one.at);
        runs.into_iter().for_each(|one| self.did(one.act(end, None)));
        if let Some(at) = self.asked.take().filter(|_| why == Some(LIMIT)) {
            self.sheet.change(at, Entry::at_limit);
        }
        self.turn = None;
        self.last_turn = turn;
        (self.last, self.why) = (Some(how), why);
        self.stop = false;
        self.top().turn = None;
        self.top.compacts = false;
        self.top.reviews = None;
        self.deciding.clear();
        self.top.decides = false;
        // Nobody can answer these here, and with the turn goes what "Спри хода" could still end.
        // One that names another conversation of the server is left.
        let over = |entry: &Entry| match entry {
            Entry::Cannot { raw, .. } => raw["threadId"].as_str().is_none_or(|c| self.is_ours(c)),
            _ => false,
        };
        let asked = self.sheet.asked().filter(|(_, _, entry)| over(entry));
        for number in asked.map(|(number, ..)| number).collect::<Vec<_>>() {
            self.settled(number, Waits::Gone);
        }
        // The only place where a message on the queue is let go: at every end of a turn, whoever
        // told it. The queue itself says no to all but a good one.
        if let Some(message) = self.queue.over(how, self.sheet.waiting() > 0) {
            self.due = Some(message);
        }
    }

    /// The message on the queue does not go by itself any more.
    fn hold(&mut self, why: Held) {
        self.queue.hold(why);
        self.top_changed = true;
    }

    /// Why one of the two is not on the disk. Gives whether it is.
    fn kept(&mut self, which: usize, why: Option<String>) -> bool {
        let good = why.is_none();
        self.unkept[which] = why;
        let why = self.unkept.iter().flatten().next().cloned();
        if self.top.unkept != why {
            self.top().unkept = why;
            self.flush();
        }
        good
    }

    /// A call that begins a turn got no answer that can be used.
    fn unanswered(&mut self, error: &Error) {
        match error {
            Error::Ended => self.end_of_turn(None, LastTurn::Lost, Some(SERVER_ENDED)),
            _ => self.end_of_turn(None, LastTurn::Failed, Some("no_answer")),
        }
    }

    /// The first that waits, whole, for an answer without opening the conversation. Nothing when that
    /// one has to be answered here.
    fn glance(&self) -> Option<Glance> {
        if self.top.asks_trust.is_some() || self.codex.is_none() {
            return None;
        }
        self.sheet.glance(|_, request| beside(request))
    }

    /// A request begins to wait, with its place in the conversation.
    fn wait(
        &mut self,
        id: RequestId,
        item: Option<(String, String)>,
        of: impl FnOnce(u32) -> Entry,
    ) {
        self.sheet.wait(Asked { id, item }, of);
        self.top().waiting = self.sheet.waiting();
    }

    fn settled(&mut self, number: u32, how: Waits) {
        self.sheet.settled(number, how);
        self.top().waiting = self.sheet.waiting();
    }

    fn take(&mut self, event: Event) {
        match event {
            Event::Conversation { conversation, state } => {
                if self.is_ours(&conversation) {
                    self.top().state = Some(state.into());
                }
            }
            Event::Rules { conversation, reviewer: who, approvals, sandbox } => {
                if self.is_ours(&conversation) {
                    let now = self.codex.as_ref().and_then(|c| c.settings(&conversation));
                    if let Some(open) = &mut self.top().conversation {
                        // Codex says all three. One that is missing or new is not known, and
                        // what is not known counts as wider.
                        open.reviewer = who.map_or(OTHER, reviewer);
                        open.approvals = approvals;
                        open.sandbox =
                            if sandbox.is_object() { sandbox } else { serde_json::json!({}) };
                        if let Some(now) = &now {
                            open.model.clone_from(&now.model);
                            open.effort.clone_from(&now.effort);
                        }
                    }
                    if let (Some(now), Some(_)) = (now, self.top.turn) {
                        self.stamp(By { model: now.model, effort: now.effort });
                    }
                    if self.not_ours() {
                        // A login that nobody has confirmed holds it still.
                        if !self.account_is_held() {
                            self.top.hold = Some(Hold::Reviewer);
                        }
                        if self.top.turn.is_some() {
                            // The one who listens stops it.
                            self.stop = true;
                            self.top.turn = Some(Turn::Stops);
                            self.hold(Held::Stopped);
                        }
                    } else {
                        self.holds_now();
                        self.top.hold.take_if(|hold| *hold == Hold::Reviewer);
                    }
                }
            }
            Event::TurnStarted { conversation, turn } => {
                if self.is_ours(&conversation) {
                    if self.top.reviews.is_some() {
                        self.review.inside = Some(turn);
                    } else {
                        self.turn = Some(turn);
                    }
                    (self.last, self.why) = (None, None);
                    if self.began.is_none() {
                        (self.began, self.since) = (Some(Instant::now()), clock());
                    }
                    let stage = if self.stop { Turn::Stops } else { Turn::Works };
                    self.top().turn = Some(stage);
                }
            }
            Event::TurnEnded { conversation, turn, end } => {
                if self.is_ours(&conversation) && self.ended.as_ref() != Some(&turn) {
                    self.ended = Some(turn.clone());
                    let reviews = self.top.reviews.is_some();
                    let (how, why) = match end {
                        TurnEnd::Completed => {
                            if reviews && !self.review.shown {
                                self.sheet.push(silent());
                            }
                            (LastTurn::Done, None)
                        }
                        TurnEnd::Interrupted => {
                            let why =
                                if reviews && !self.review.shown { not_reviewed() } else { "" };
                            self.sheet.interrupted(why.into());
                            (LastTurn::Interrupted, None)
                        }
                        TurnEnd::Failed { why, cause } => {
                            self.sheet.failed(why);
                            (LastTurn::Failed, name_of(cause))
                        }
                    };
                    let known = self.turn.as_ref();
                    if known.is_none_or(|t| *t == turn || Some(t) == self.review.inside.as_ref()) {
                        self.end_of_turn(Some(turn), how, why);
                    }
                }
            }
            Event::Text { conversation, turn, item, text } => {
                if self.is_ours(&conversation) {
                    self.text((turn, item), &text);
                }
            }
            Event::Item { conversation, turn, finished, item } => {
                if self.is_ours(&conversation) {
                    self.item(turn, finished, &item);
                }
            }
            Event::Approval(approval) => {
                let elsewhere = !self.is_ours(&approval.conversation);
                let item = (approval.turn.clone(), approval.item.clone());
                let changes = self.changes.get(&item).cloned().unwrap_or_default();
                let named = !item.1.is_empty();
                let own = self.own_servers.clone();
                self.wait(approval.id.clone(), named.then_some(item), |number| {
                    let mut request = request(number, &approval, elsewhere, &own);
                    if request.what == "files" {
                        request.changes = changes;
                    }
                    Entry::Request(request)
                });
            }
            Event::Question(question) => {
                let parts = question.parts.into_iter().map(ask).collect();
                self.wait(question.id, None, |number| Entry::Question {
                    number,
                    blocking: question.blocking,
                    parts,
                    state: Waits::Waiting,
                });
            }
            Event::RequestGone(id) => {
                let number = self.sheet.asked().find(|(_, a, _)| a.id == id).map(|(n, ..)| n);
                if let Some(number) = number {
                    self.settled(number, Waits::Gone);
                }
            }
            Event::SelfReview { conversation, finished, review, .. } => {
                if self.is_ours(&conversation) {
                    self.decides(finished, &review);
                }
                // Where the person decides, it is told as soon as it begins. Where Codex does, a line
                // is for what was decided: what is asked for stands there already.
                if finished == (self.chosen != Approves::Person) {
                    let decided = decided(&review).filter(|_| finished);
                    self.sheet.push(Entry::Own(Own::SelfReview { decided }));
                }
            }
            Event::Trouble { message, goes_on, .. } => self.sheet.trouble(message, goes_on),
            Event::Fill { conversation, used, whole, total, last, .. } => {
                if self.is_ours(&conversation) {
                    self.top().fill = Some(Fill { used, whole });
                    self.used.hears(total, last, self.turn.is_some());
                }
            }
            Event::Rerouted { conversation, model, .. } => {
                if self.is_ours(&conversation)
                    && let Some(by) = self.by.clone()
                {
                    self.stamp(By { model, ..by });
                }
            }
            Event::Limits(new) => {
                if self.top.state.is_some() && !self.account_is_held() {
                    let new = Limit::of(new, now());
                    self.top().limits.get_or_insert_default().take(new);
                }
            }
            // Handled by the talk, which can ask Codex.
            Event::AccountChanged => {}
            Event::Unknown(Unknown { method, message, request }) => {
                *self.top().unknown.entry(method.clone()).or_default() += 1;
                // It says that some rules have changed, and not in a way that can be read: they can be ours.
                if method == RULES
                    && let Some(open) = &self.top.conversation
                {
                    let conversation = open.id.clone();
                    let (approvals, sandbox) = Default::default();
                    self.take(Event::Rules { conversation, reviewer: None, approvals, sandbox });
                }
                if let Some(id) = request {
                    let raw = message["params"].clone();
                    self.wait(id, None, |number| Entry::Cannot {
                        number,
                        method,
                        raw,
                        state: Waits::Waiting,
                    });
                }
            }
            Event::Ended(end) => {
                self.sheet.none_waits();
                self.top().waiting = 0;
                if self.top.turn.is_some() {
                    self.sheet.lost();
                    self.end_of_turn(None, LastTurn::Lost, Some(SERVER_ENDED));
                }
                self.codex = None;
                self.forget_limits();
                self.person_approves();
                let asked = self.ending;
                let top = self.top();
                top.state = None;
                top.hold = None;
                top.server = Server::Ended { code: end.code, asked, last_words: end.last_words };
            }
        }
    }

    fn text(&mut self, item: (String, String), more: &str) {
        self.sheet.text(item, more, self.by.as_ref());
    }

    fn item(&mut self, turn: String, finished: bool, item: &serde_json::Value) {
        if self.top.reviews.is_some() && self.of_review(finished, item) {
            return;
        }
        let Some(mut new) = entry(item) else { return };
        let key = (turn, item["id"].as_str().unwrap_or_default().to_owned());
        self.deed(&key, finished, item, &new);
        if let Entry::Files { changes, .. } = &new {
            self.changes.insert(key.clone(), changes.clone());
            // The request can come before what it is about.
            let asked = self.sheet.asked().filter(|(_, a, _)| a.item.as_ref() == Some(&key));
            for number in asked.map(|(number, ..)| number).collect::<Vec<_>>() {
                self.sheet.change_asked(number, |entry| {
                    if let Entry::Request(request) = entry {
                        request.changes.clone_from(changes);
                    }
                });
            }
        }
        if let Entry::Answer { finished: f, by, .. } = &mut new {
            *f = finished;
            by.clone_from(&self.by);
        }
        self.sheet.item(key, new);
    }

    /// Tells the host of a command that has ended and of files that are written.
    fn deed(
        &mut self,
        key: &(String, String),
        finished: bool,
        item: &serde_json::Value,
        entry: &Entry,
    ) {
        match entry {
            Entry::Command { command, folder, .. } => {
                let first =
                    || Began { command: command.clone(), folder: folder.clone(), at: clock() };
                if finished {
                    let one = self.runs.remove(key).unwrap_or_else(first);
                    let (end, code) = ran(item, self.stop);
                    self.did(one.act(end, code));
                } else {
                    self.runs.entry(key.clone()).or_insert_with(first);
                }
            }
            Entry::Files { status, .. } if finished && status == "completed" => {
                self.did(Act::Wrote { files: wrote(item) });
            }
            _ => {}
        }
    }

    fn did(&self, act: Act) {
        let Some((window, place, to)) = &self.teller else { return };
        let deed = Deed { turn: self.since, at: clock(), helper: false, act };
        let _ = to.send(News::Did { window: window.clone(), place: place.clone(), deed });
    }

    /// Of several requests at once, until the last is decided.
    fn decides(&mut self, finished: bool, review: &serde_json::Value) {
        let number = review["reviewId"].as_str().unwrap_or_default();
        if finished {
            self.deciding.remove(number);
        } else if self.turn.is_some() {
            self.deciding.insert(number.into());
        }
        let decides = !self.deciding.is_empty();
        if self.top.decides != decides {
            self.top().decides = decides;
        }
    }

    /// Whether this item of a review has no place of its own in the conversation.
    fn of_review(&mut self, finished: bool, item: &serde_json::Value) -> bool {
        let text = |name: &str| item[name].as_str().unwrap_or_default().to_owned();
        match item["type"].as_str() {
            // What is reviewed stands there since the press.
            Some("enteredReviewMode") => true,
            Some("exitedReviewMode") => {
                if finished {
                    let said = text("review");
                    let found =
                        findings(&self.project, Review::read(&said), Some(self.review.read));
                    self.review.said = Some(said);
                    if let Some(found) = found {
                        self.sheet.push(found);
                        self.review.shown = true;
                    }
                }
                true
            }
            // Of what the reviewer inside writes, only the beginning is told.
            Some("agentMessage") => !finished || self.review.is_again(&text("text")),
            Some("commandExecution") => {
                self.review.read |= finished && item["exitCode"].as_i64() == Some(0);
                false
            }
            _ => false,
        }
    }

    /// What was kept is shown until Codex gives the conversation itself.
    fn returned(&mut self, turns: &[serde_json::Value]) {
        // Codex never had what came from another computer, and what it had before that stands there.
        let entries = self.sheet.entries();
        let above = Self::line(entries).map_or_else(Vec::new, |at| entries[..=at].to_vec());
        let had = match above.last() {
            Some(Entry::Brought { turns, .. }) => *turns,
            _ => 0,
        };
        let turns = turns.get(had..).unwrap_or_default();
        if turns.is_empty() {
            return;
        }
        // How long a turn took is known here, and Codex may not say it. Its number tells which it
        // is; one that stands there twice tells nothing.
        let mut times = HashMap::new();
        for entry in self.sheet.entries() {
            if let Entry::Worked { turn, ms } = entry {
                times.entry(turn.clone()).and_modify(|ms| *ms = None).or_insert(Some(*ms));
            }
        }
        let twice = |id: &str| turns.iter().filter(|t| t["id"] == id).count() > 1;
        times.retain(|turn, _| !twice(turn));
        let names = names_of(&self.sheet.entries()[above.len()..]);
        self.sheet.clear();
        self.cut &= !above.is_empty();
        above.into_iter().for_each(|entry| {
            self.sheet.push(entry);
        });
        let from = self.sheet.entries().len();
        self.earlier(turns, &times);
        self.name(from, names);
    }

    /// Codex does not have the names by which [`Talks::outcome`] finds a message. Each goes back to its own:
    /// by the number of the turn, or by its words when they stand there as often as before. One whose
    /// message is not found for certain is left out, and then nobody knows what became of it.
    fn name(&mut self, from: usize, names: Vec<Begun>) {
        let now = names_of(&self.sheet.entries()[from..]);
        let same = |all: &[Begun], text: &str| -> Vec<usize> {
            all.iter().enumerate().filter(|(_, one)| one.text == text).map(|(at, _)| at).collect()
        };
        for (which, one) in names.iter().enumerate().filter(|(_, one)| one.mark.is_some()) {
            let mut of_turn =
                now.iter().filter(|other| one.turn.is_some() && other.turn == one.turn);
            let by_turn = of_turn.next().filter(|_| of_turn.next().is_none());
            let by_words = || {
                let (before, after) = (same(&names, &one.text), same(&now, &one.text));
                let nth = before.iter().position(|at| *at == which)?;
                let found = (before.len() == after.len()).then(|| &now[after[nth]])?;
                (one.turn.is_none() || found.turn.is_none()).then_some(found)
            };
            if let Some(found) = by_turn.or_else(by_words) {
                self.sheet.change(from + found.at, |entry| {
                    if let Entry::Person { mark, .. } = entry {
                        mark.clone_from(&one.mark);
                    }
                });
            }
        }
    }

    /// The text that came from another computer stays above, and Codex goes on below it: with its own
    /// conversation of so many turns, or with a new one.
    fn goes_on_below(&mut self, knows: bool, turns: usize) {
        let line = Self::line(self.sheet.entries());
        if let Some(at) = line {
            self.sheet.change(at, |entry| {
                *entry = Entry::Brought { knows, turns, given: false, whole: false }
            });
        }
    }

    /// Where the text ends that came from another computer.
    fn line(entries: &[Entry]) -> Option<usize> {
        above::line(entries)
    }

    /// What is written of it now. Nothing for what Codex does not have,
    /// and for what is from before the closing: that is on the disk with its own time.
    fn to_write(&self, keep: &Keep) -> Option<String> {
        let open = self.top.conversation.as_ref().filter(|_| self.written)?;
        if self.top.earlier.is_some() || self.sheet.entries().is_empty() {
            return None;
        }
        let head = Head {
            account: keep.account.clone(),
            account_name: keep.account_name.clone(),
            who: self.top.account.clone().or_else(|| self.seen.clone()),
            open: self.for_disk(open),
            fill: self.top.fill,
            going: self.top.turn.is_some(),
            cut: self.cut,
        };
        Some(body(head, self.sheet.entries()))
    }

    /// The earlier turns, as Codex keeps them, for a conversation that is not known here. `times`
    /// is what was measured of them, by their numbers.
    fn earlier(&mut self, turns: &[serde_json::Value], times: &HashMap<String, Option<u64>>) {
        for turn in turns {
            let mut first = true;
            let items = turn["items"].as_array();
            let hint = items.into_iter().flatten().find(|i| i["type"] == "enteredReviewMode");
            let hint = hint.map(|item| item["review"].as_str().unwrap_or_default());
            let mut review = Course::default();
            for item in items.into_iter().flatten() {
                if let Some(hint) = hint {
                    let text = |name: &str| item[name].as_str().unwrap_or_default().to_owned();
                    match item["type"].as_str() {
                        // Codex puts what it reviews also as words of the person.
                        Some("userMessage") if is_of_codex(item, hint) => continue,
                        Some("enteredReviewMode") => {
                            let of = Target::read(&text("review")).into();
                            self.sheet.push(Entry::Own(Own::Review { of, sent: Sent::Yes }));
                            continue;
                        }
                        Some("exitedReviewMode") => {
                            let said = text("review");
                            // The commands of a review are not kept.
                            let found = findings(&self.project, Review::read(&said), None);
                            review.said = Some(said);
                            if let Some(found) = found {
                                self.sheet.push(found);
                                review.shown = true;
                            }
                            continue;
                        }
                        Some("agentMessage") if review.is_again(&text("text")) => continue,
                        _ => {}
                    }
                }
                if let Some(mut person) = words(item) {
                    // A turn begins with one message; each other was added to it.
                    if let Entry::Person { middle, .. } = &mut person {
                        *middle = !std::mem::take(&mut first);
                    }
                    self.sheet.push(person);
                } else if let Some(entry) = entry(item) {
                    self.sheet.push(entry);
                }
            }
            let mut why = turn["error"]["message"].as_str().unwrap_or_default().to_owned();
            let silence = hint.is_some() && !review.shown;
            match turn["status"].as_str() {
                Some("completed") if silence => {
                    self.sheet.push(silent());
                }
                Some("interrupted") => {
                    if silence && why.is_empty() {
                        why = not_reviewed().into();
                    }
                    self.sheet.interrupted(why);
                }
                Some("failed") => {
                    self.sheet.push(Entry::TurnEnded { how: "failed", why });
                }
                Some("completed") if hint.is_none() => {
                    let id = turn["id"].as_str().unwrap_or_default();
                    let kept = times.get(id).copied().flatten();
                    if let Some(ms) = kept.or_else(|| turn["durationMs"].as_u64()) {
                        self.sheet.worked(id, ms);
                    }
                }
                _ => {}
            }
        }
    }
}

impl Course {
    /// The text that a review ended with, once more as an answer; or what Codex writes there when
    /// it has none.
    fn is_again(&self, text: &str) -> bool {
        const NONE: &str = "Review was interrupted. Please re-run /review";
        self.said.as_ref().is_some_and(|said| said.trim() == text.trim() || text.starts_with(NONE))
    }
}

/// A command that has not ended.
struct Began {
    command: String,
    folder: String,
    at: u64,
}

impl Began {
    fn act(self, end: Ran, code: Option<i64>) -> Act {
        let Self { command, folder, at } = self;
        Act::Ran { command, folder, began: at, end, code }
    }
}

/// A message that began a turn.
struct Begun {
    /// Its place among the entries that were looked at.
    at: usize,
    text: String,
    mark: Option<Mark>,
    /// The number of its turn, when that ended well.
    turn: Option<String>,
}

/// Those that Codex got.
fn names_of(entries: &[Entry]) -> Vec<Begun> {
    let mut all = Vec::<Begun>::new();
    for (at, entry) in entries.iter().enumerate() {
        match entry {
            Entry::Person { middle: false, sent: Sent::Refused { .. }, .. } => {}
            Entry::Person { middle: false, text, mark, .. } => {
                all.push(Begun { at, text: text.clone(), mark: mark.clone(), turn: None });
            }
            Entry::Worked { turn, .. } => {
                if let Some(last) = all.last_mut() {
                    last.turn.get_or_insert_with(|| turn.clone());
                }
            }
            _ => {}
        }
    }
    all
}

fn silent() -> Entry {
    Entry::Own(Own::Findings { form: Form::Silent, words: String::new(), parts: vec![] })
}

/// Words that Codex itself put in the place of the person's, for a review.
fn is_of_codex(item: &serde_json::Value, hint: &str) -> bool {
    let texts = item["content"].as_array().into_iter().flatten().filter_map(|c| c["text"].as_str());
    let text = texts.collect::<Vec<_>>().join("\n");
    text.trim() == hint.trim() || text.contains("User initiated a review task")
}

type Find = Box<dyn Fn() -> Option<What> + Send + Sync>;

struct Talk {
    inner: Mutex<Inner>,
    /// What the host gave last. It is asked again before each start.
    what: Mutex<Arc<What>>,
    find: Find,
    me: Me,
    judge: Option<Judge>,
    answers: Arc<Answers>,
    untried: Arc<Untried>,
    /// What [`Talks::around`] was given, with the name of this place.
    around: Option<(String, Around)>,
    /// Told what the person chose, for this place.
    chosen: Option<Tell>,
    /// Nothing when this place is not kept.
    record: Option<Record>,
    /// The server that only reads the list of earlier conversations. Who starts one holds the
    /// second, and those that are ending by themselves are in the third.
    reader: Mutex<past::Reader>,
    starts_reader: Mutex<()>,
    leaving: Mutex<past::Leaving>,
    /// The search in what was said, while the list is open.
    looks: Mutex<said::Looks>,
    this: Weak<Talk>,
}

/// A poisoned lock only means that another thread panicked; what it holds is sound.
fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Talk {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        lock(&self.inner)
    }

    fn what(&self) -> Arc<What> {
        Arc::clone(&lock(&self.what))
    }

    /// Whether the program is there now. The host is asked for each start once more: a program that was
    /// gone can be back, the MCP servers can have been changed, and their names are for one start alone.
    /// What would start nothing does not take the place of what can, but that one goes without its servers:
    /// their names are known by now.
    /// Not to be called while the conversation is locked.
    fn look(&self) -> bool {
        let mut there = is_there(&self.what());
        match (self.find)() {
            Some(now) if !there || is_there(&now) => {
                there = is_there(&now);
                *lock(&self.what) = Arc::new(now);
            }
            _ => {
                let mut what = lock(&self.what);
                if !own_servers(&what.start.first_arguments).is_empty() {
                    let what = Arc::make_mut(&mut what);
                    without_servers(&mut what.start.first_arguments);
                }
            }
        }
        let mut inner = self.lock();
        if inner.top.missing == there {
            inner.top().missing = !there;
            inner.flush();
        }
        there
    }

    /// Changes something for the start with this number, and tells the panel. Nothing when
    /// another start, or the end of the talk, came meanwhile.
    fn change<T>(&self, run: u64, how: impl FnOnce(&mut Inner) -> T) -> Option<T> {
        let mut inner = self.lock();
        if inner.run != run {
            return None;
        }
        let answer = how(&mut inner);
        // The person approves again before anything else is sent.
        let back = inner.top.after_turn && (inner.at_once || inner.top.turn.is_none());
        if back {
            inner.top().after_turn = false;
            inner.top.asked_approves = Some(Approves::Person);
        }
        inner.flush();
        if back && let Some(talk) = self.this.upgrade() {
            std::thread::spawn(move || talk.again(run, Approves::Person));
        }
        if inner.top.asked_approves.is_none()
            && let Some(message) = inner.due.take()
            && let Some(talk) = self.this.upgrade()
        {
            // Whoever changes something here may be the thread that listens to Codex.
            std::thread::spawn(move || talk.goes(run, message));
        }
        if std::mem::take(&mut inner.to_keep)
            && self.record.is_some()
            && let Some(talk) = self.this.upgrade()
        {
            // Away from the thread that listens: the disk may take its time.
            std::thread::spawn(move || talk.keep(false));
        }
        Some(answer)
    }

    /// Writes the conversation as it is shown, if that is not on the disk already. `over`: for
    /// the last time. `false`: it could not be written.
    fn keep(&self, over: bool) -> bool {
        let Some(record) = &self.record else { return true };
        // First: after the last time nothing is written any more.
        let queue = self.keep_queue().is_ok();
        let Some(written) = record.write(over, |keep| self.lock().to_write(keep)) else {
            return queue;
        };
        let why = written.err().map(|e| {
            say!("Разговорът не е запазен. {e}", "The conversation has not been saved. {e}")
        });
        self.lock().kept(0, why) && queue
    }

    /// Writes the message on the queue as it is now, or that there is none, and then tells the
    /// panel of a new one: what is seen on the queue is not lost by a sudden end. When the disk
    /// refuses, it is on the queue all the same, and that is said above the conversation.
    fn keep_queue(&self) -> Result<(), String> {
        let mut number = None;
        let mut now = || {
            let inner = self.lock();
            number = Some(inner.queue.number());
            inner.queue.shown()
        };
        let written = match &self.record {
            Some(record) => record.write_queue(now),
            None => {
                now();
                Ok(())
            }
        };
        let why = written.err().map(|e| {
            say!(
                "Съобщението на опашката не е запазено. {e}",
                "The message in the queue has not been saved. {e}"
            )
        });
        let mut inner = self.lock();
        if number.is_some_and(|number| inner.queue.written(number)) {
            inner.top_changed = true;
        }
        inner.kept(1, why.clone());
        inner.flush();
        drop(inner);
        why.map_or(Ok(()), Err)
    }

    /// Takes a message for the end of the turn that goes on. With an error it is still the one of
    /// the page.
    fn queue(&self, message: Later) -> Result<(), String> {
        check(&message.pictures)?;
        let mut inner = self.lock();
        match inner.top.turn {
            None => return Err(over_words().into()),
            Some(Turn::Stops) => {
                return Err(text(
                    "Ходът се прекъсва и след него нищо не тръгва само.",
                    "The turn is being interrupted, and nothing is sent by itself after it.",
                )
                .into());
            }
            Some(Turn::Asked | Turn::Works) => inner.queue.put(message)?,
        }
        drop(inner);
        let _ = self.keep_queue();
        Ok(())
    }

    /// The person takes it off the queue. From here on only the page has it, so it stays on the
    /// disk, as one that is on its way, until [`Talk::moved`].
    fn unqueue(&self) -> Result<Later, String> {
        let message = self.lock().queue.give()?;
        let _ = self.keep_queue();
        let mut inner = self.lock();
        inner.top_changed = true;
        inner.flush();
        drop(inner);
        Ok(message)
    }

    /// What was taken off the queue stands now where the person wants it: in this line, in the
    /// conversation, or nowhere. It leaves the disk after both are there.
    fn moved(&self, line: Line) -> Result<(), String> {
        self.typed(line)?;
        if self.lock().queue.is_given() && self.keep(false) {
            self.lock().queue.left();
            let _ = self.keep_queue();
        }
        Ok(())
    }

    /// Sends the message that the end of its turn has let go, once. That it is on its way is on the
    /// disk before it goes: after a sudden end nobody takes it for one that was not sent.
    fn goes(&self, run: u64, message: Later) {
        let Later { line, pictures, mark } = message;
        let named = |spot: desk_talk::Spot| Named { at: spot.at, name: spot.name, path: spot.path };
        let files = line.files.into_iter().map(named).collect();
        let letter = Letter {
            text: line.text,
            pictures,
            skills: line.skills,
            files,
            mark,
            ..Letter::default()
        };
        let sent = self.keep_queue().and_then(|()| self.say_in(Some(run), letter));
        if sent.is_ok() {
            // Codex can have refused it, or not answered: then only the conversation has its words.
            self.keep(false);
        }
        let mut inner = self.lock();
        match sent {
            Ok(()) => inner.queue.sent(),
            Err(why) => inner.queue.back(why),
        }
        inner.top_changed = true;
        inner.flush();
        drop(inner);
        let _ = self.keep_queue();
    }

    /// The message that waited before the closing is there again, and does not go by itself.
    fn queue_of_before(&self) {
        let Some(record) = &self.record else { return };
        match record.read_queue() {
            Ok(queued) => self.lock().queue.restore(queued),
            Err(error) => {
                self.lock().top.unread = Some(unread(
                    text("Съобщението на опашката", "The message in the queue"),
                    &error,
                ));
            }
        }
    }

    /// Keeps what is typed and not sent.
    fn typed(&self, line: Line) -> Result<(), String> {
        let Some(record) = &self.record else { return Ok(()) };
        record.write_line(line).map_err(|e| {
            say!(
                "Написаното в полето не е запазено. {e}",
                "What is written in the field has not been saved. {e}"
            )
        })
    }

    /// What was typed before the closing is given back, whatever is opened: from now on the record
    /// has it for every panel.
    fn line_of_before(&self) {
        let Some(record) = &self.record else { return };
        if let Err(error) = record.read_line() {
            self.lock().top.unread =
                Some(unread(text("Недописаният ред", "The unfinished line"), &error));
        }
    }

    /// What is kept came from another computer. A start would take its place on the disk, so it is
    /// shown first.
    fn is_brought(&self) -> bool {
        let kept: Option<Kept> = self.record.as_ref().and_then(|record| record.read().ok()?);
        kept.is_some_and(|kept| kept.is_brought())
    }

    /// Shows what was kept, and starts nothing.
    fn rest(&self, inner: &mut Inner) {
        let what = self.what();
        let given = what.conversation.as_ref();
        let kept: Result<Option<Kept>, _> =
            self.record.as_ref().map_or(Ok(None), |record| record.read());
        match kept {
            // The host can know of a later conversation than the one that was kept. A text of another
            // computer is shown in any case, and its number is not asked for: the host knows one
            // that is good here, or there is none.
            Ok(Some(kept))
                if kept.is_brought() || given.is_none_or(|id| *id == kept.head.open.id) =>
            {
                let brought = kept.is_brought();
                let now = self.record.as_ref().map(|record| &record.keep);
                let other = now.filter(|now| !brought && now.account != kept.head.account);
                let other = other.map(|now| Other {
                    was: kept.head.account_name,
                    now: now.account_name.clone(),
                });
                let (at, cut) = (kept.at, kept.head.cut);
                inner.top.earlier = Some(Earlier { at, cut, other, listed: false, brought });
                if !brought {
                    inner.top.conversation = Some(kept.head.open);
                    inner.top.fill = kept.head.fill;
                    inner.written = true;
                }
                // Another login than this one is noticed at the start.
                inner.seen.clone_from(&kept.head.who);
                inner.top.account = kept.head.who;
                inner.sheet.restore(kept.entries);
                inner.cut = kept.head.cut;
            }
            Ok(_) => {}
            Err(error) => {
                inner.top.unread =
                    Some(unread(text("Запазеният разговор", "The kept conversation"), &error))
            }
        }
        let returns = inner.top.conversation.is_some() || given.is_some();
        inner.top.rests = Some(if returns { Rests::Returns } else { Rests::New });
        inner.top.server = Server::Ended { code: None, asked: true, last_words: String::new() };
    }

    /// Starts a server, on a thread of its own. `fresh` leaves the earlier conversation.
    fn start(self: &Arc<Self>, fresh: bool) -> Result<(), String> {
        // Before anything changes: what is read stays.
        let (there, what) = (self.look(), self.what());
        let mut inner = self.lock();
        // One that got no conversation is ending by itself, and nothing waits for it.
        let useless = inner.ending && inner.top.problem.is_some();
        let over = matches!(inner.top.server, Server::Failed | Server::Ended { .. });
        if inner.run > 0 && !over && !useless {
            return Err(text("Codex вече е пуснат.", "Codex is already running.").into());
        }
        if !there {
            return Err(format!(
                "{} {}",
                missing(),
                text("Нищо не е пуснато.", "Nothing was started.")
            ));
        }
        inner.person_approves();
        inner.fresh = fresh;
        self.begin(inner, &what, fresh);
        Ok(())
    }

    /// Ends the server with all that it started, and starts another for the same conversation, in
    /// which this one approves: what it answers is what holds. The only way in which that changes.
    /// With an error the server is ended and none is started.
    fn again(self: &Arc<Self>, run: u64, to: Approves) -> Result<(), String> {
        let mut inner = self.lock();
        if inner.run != run {
            return Err(meanwhile().into());
        }
        // Let go by the end of the turn, for the conversation as it will be.
        let (was, due) = (inner.top.approves, inner.due.take());
        let problem = inner.top.problem.is_some();
        let longest = if inner.is_loose() { AT_ONCE } else { POLITE };
        let (left, run) = inner.leave();
        if let Some((codex, turn)) = left {
            self.leaves(codex, turn, longest);
        }
        let top = inner.top();
        // Until Codex has answered, the page shows what held before.
        (top.approves, top.asked_approves) = (if problem { to.min(was) } else { was }, Some(to));
        // Nothing else is started meanwhile, and the page does not show a turn that is over.
        top.server = Server::Starting;
        inner.flush();
        drop(inner);

        // Only now: the host may have to look for the program, and what went on does not wait for it.
        let (there, what) = (self.look(), self.what());
        let mut inner = self.lock();
        let here = inner.run == run;
        if !here || !there {
            let why = if here { missing() } else { meanwhile() };
            if here {
                inner.person_approves();
                inner.top().server =
                    Server::Ended { code: None, asked: true, last_words: String::new() };
            }
            if due.is_some() {
                inner.queue.back(why.into());
                inner.top_changed = true;
            }
            inner.flush();
            return Err(why.into());
        }
        inner.due = due;
        inner.chosen = to;
        self.begin(inner, &what, false);
        Ok(())
    }

    /// The person chooses who approves. `sure`: they have pressed once more for [`Approves::All`].
    fn approves(self: &Arc<Self>, to: Approves, sure: bool) -> Result<(), String> {
        if to == Approves::All && !sure {
            return Err(text(
                "За „никой, всичко е позволено“ се натиска още веднъж.",
                "“nobody, everything is allowed” needs a second press.",
            )
            .into());
        }
        let mut inner = self.lock();
        if inner.top.asked_approves.is_some() {
            return Err(changing().into());
        }
        let not_taken = matches!(inner.top.problem, Some(Problem::NotTaken { .. }));
        let too_wide = inner.top.hold == Some(Hold::Reviewer) || inner.not_ours();
        if !not_taken {
            if to == inner.chosen && to == inner.top.approves && !too_wide {
                // Also what takes back a „ти“ that waits for the end of the turn.
                if inner.top.after_turn && to != Approves::Person {
                    if inner.for_account {
                        return Err(text(
                            "Акаунтът вече е друг. След този ход разрешаваш ти.",
                            "The account has changed. After this turn, you give permission.",
                        )
                        .into());
                    }
                    inner.top().after_turn = false;
                    inner.flush();
                }
                return Ok(());
            }
            let turn = inner.top.turn.is_some();
            if to != Approves::Person {
                if turn {
                    return Err(text(
                        "Докато Codex работи, може да се избере само „ти“.",
                        "While Codex is working, only “you” can be chosen.",
                    )
                    .into());
                }
                if let Some(why) = inner.cannot() {
                    return Err(why.into());
                }
            } else if inner.codex.is_none() || inner.top.problem.is_some() {
                return Err(text("Няма отворен разговор.", "There is no open conversation.").into());
            } else if turn && !too_wide && inner.chosen == Approves::Codex {
                inner.back_to_person();
                inner.flush();
                return Ok(());
            }
        }
        let run = inner.run;
        drop(inner);
        self.again(run, to)
    }

    /// Starts a server on a thread of its own, for the conversation that is here or a new one.
    fn begin(self: &Arc<Self>, mut inner: MutexGuard<'_, Inner>, what: &What, fresh: bool) {
        let earlier = match &inner.top.conversation {
            _ if inner.fresh => None,
            Some(open) if inner.written => Some(open.id.clone()),
            Some(_) => None,
            None => what.conversation.clone(),
        };
        inner.run += 1;
        inner.asking = None;
        inner.codex = None;
        inner.ending = false;
        inner.interrupted = None;
        inner.ends_soon = false;
        inner.unnamed = None;
        inner.not_let = false;
        // How it ended is no news of the new server.
        (inner.last, inner.why) = (None, None);
        // Another server can give the same numbers.
        inner.ended = None;
        inner.sheet.forget_keys();
        inner.changes.clear();
        inner.by = None;
        inner.models = None;
        inner.skills = None;
        inner.kept = true;
        if fresh {
            inner.cut = false;
            inner.sheet.clear();
            // The panel is told apart, below.
            inner.sheet.take();
            inner.written = false;
            inner.hold(Held::Left);
        }
        *inner.top() = Top {
            conversation: inner.top.conversation.take(),
            choice: std::mem::take(&mut inner.top.choice),
            // It stays to be read until Codex has given the conversation back.
            earlier: inner.top.earlier.take().filter(|_| !fresh),
            approves: inner.top.approves,
            asked_approves: inner.top.asked_approves,
            ..Top::default()
        };
        if let (true, Some((_, panel))) = (fresh, &inner.panel) {
            panel(Update { whole: true, ..Update::default() });
        }
        inner.flush();
        let (run, talk) = (inner.run, Arc::clone(self));
        // Codex can bring back the sandbox that the conversation had, and so also that it had none.
        let reads = inner.top.conversation.as_ref().is_some_and(|open| is_open(&open.sandbox));
        drop(inner);
        self.past_over();
        let _ = self.keep_queue();
        let how = How { reads, ..How::default() };
        std::thread::spawn(move || talk.run(run, earlier, how));
    }

    fn run(self: Arc<Self>, run: u64, earlier: Option<String>, how: How) {
        self.wait_for_those_that_leave();
        let Some((seen, word)) = self.word(run, earlier.as_deref(), how) else { return };
        let mut start = self.what().start.clone();
        self.change(run, |inner| inner.own_servers = own_servers(&start.first_arguments));
        // After what the host gave: it can have words of its own there.
        start.first_arguments.extend(word.into_iter().map(OsString::from));
        let around = self.around.as_ref();
        let after = around
            .map(|(place, around)| around(place, &start.first_arguments, &mut start.variables));
        let (let_in, number) = self.is_let_in(&start);
        let (codex, events) = match Codex::start_as(&start, &self.me, let_in) {
            Ok((codex, events)) => (Arc::new(codex), events),
            Err(error) => {
                let problem = self.why_not(&start, number, error);
                self.change(run, |inner| {
                    inner.top().server = Server::Failed;
                    inner.not_opened(problem);
                });
                return;
            }
        };
        // Dropped where this function is left: it listens until the server has ended.
        let guard = after.map(|after| {
            let (server, same) = (Arc::downgrade(&codex), Arc::downgrade(&codex));
            let holds = move |process: BorrowedHandle<'_>| {
                server.upgrade().is_some_and(|codex| codex.holds(process))
            };
            after(codex.process_id(), Box::new(holds), Box::new(move || same.upgrade()?.load()))
        });
        let (a, b, c) = codex.version();
        let known = self.change(run, |inner| {
            inner.codex = Some(Arc::clone(&codex));
            inner.top().server = Server::Alive;
            inner.top().version = Some(format!("{a}.{b}.{c}"));
            inner.top().untried = !codex.is_tried();
        });
        if known.is_none() {
            // Closed while it was starting.
            return codex.end();
        }
        match self.open(run, &codex, earlier.as_deref(), how, &seen) {
            Err(NotOpened::Otherwise(how)) => {
                // What is open keeps its rules: only another server can hold it with others.
                self.change(run, |inner| {
                    inner.codex = None;
                    inner.top().server = Server::Starting;
                });
                codex.close(POLITE);
                drop((codex, events, guard));
                // Another server is another start.
                self.look();
                return self.run(run, earlier, how);
            }
            Err(NotOpened::For(problem)) => {
                self.change(run, |inner| {
                    inner.not_opened(problem);
                    inner.ending = true;
                });
                // Without a conversation there is nothing for it to do.
                codex.close(POLITE);
            }
            Ok(()) => {
                self.change(run, |inner| self.read_limits(run, inner));
            }
        }
        drop(codex);
        self.listen(run, &events);
    }

    /// Whether the person has let in this file of Codex, and its number.
    fn is_let_in(&self, start: &Start) -> (bool, Option<String>) {
        let number = Untried::number(&start.program);
        let let_in = number.as_ref().is_some_and(|n| self.untried.is_let_in(&start.program, n));
        (let_in, number)
    }

    /// Why this Codex did not start. A newer one than those that were tried is asked for its description first,
    /// and then the person can let it in.
    fn why_not(&self, start: &Start, number: Option<String>, error: Error) -> Problem {
        let Error::Version(Some(found)) = &error else { return problem(error) };
        let Some(number) = number.filter(|_| is_newer(found)) else { return problem(error) };
        if self.untried.is_known(start, &number) {
            return Problem::Untried { found: found.clone(), number };
        }
        Problem::Version { found: Some(found.clone()), checked: checked(), differs: true }
    }

    /// The person lets in the Codex that they were asked about, and the start goes on.
    fn let_in(self: &Arc<Self>) -> Result<(), String> {
        let inner = self.lock();
        let Some(Problem::Untried { number, .. }) = &inner.top.problem else {
            return Err(text("Вече е решено.", "This has already been decided.").into());
        };
        let (number, fresh) = (number.clone(), inner.fresh);
        drop(inner);
        let kept = self.untried.let_in(&self.what().start.program, &number);
        kept.map_err(|e| not_remembered(&e))?;
        self.start(fresh)
    }

    /// What Codex is told of the project at this start. Nothing when it is not started now: the person is
    /// asked first, and [`Talk::trust`] goes on. Codex itself asks in a terminal only. In a conversation it
    /// trusts by itself each project in which it may write.
    fn word(&self, run: u64, earlier: Option<&str>, how: How) -> Option<(Seen, [String; 2])> {
        let (folder, home) = (self.what().project.clone(), self.home());
        let seen = Seen::of(&folder, home.as_deref().map(Path::new));
        // Also where nothing is set: without a word Codex writes into the account that it trusts the project,
        // and then a terminal does not ask about what comes later.
        let Some(number) = &seen.number else {
            let word = seen.word(!how.distrusts);
            return Some((seen, word));
        };
        let (answer, again) = self.answers.of(&folder, number);
        // A "yes" can only be for what was read.
        if let Some(yes) = answer.filter(|yes| !yes || seen.inside.unread.all == 0) {
            self.change(run, |inner| inner.top().uses_project = Some(yes))?;
            let word = seen.word(yes);
            return Some((seen, word));
        }
        self.change(run, |inner| {
            let (earlier, number) = (earlier.map(str::to_owned), number.clone());
            inner.asking = Some(Asking { run, earlier, how, number });
            let top = inner.top();
            let folder = folder.display().to_string();
            top.asks_trust = Some(AsksTrust { folder, inside: seen.inside, again });
            top.waiting = 1;
        });
        None
    }

    /// The person has answered about what the project has set, and the start goes on. `None` takes the
    /// answer back: Codex is started again, and asks.
    fn trust(self: &Arc<Self>, yes: Option<bool>) -> Result<(), String> {
        let mut inner = self.lock();
        let (folder, run) = (self.what().project.clone(), inner.run);
        let Some(yes) = yes else {
            if inner.asking.is_none() && inner.top.asked_approves.is_some() {
                return Err(changing().into());
            }
            // One that is still starting has the earlier answer. It is ended, and the next one asks.
            let opening = inner.codex.is_some() && inner.top.state.is_none();
            let starting = inner.asking.is_none()
                && inner.top.problem.is_none()
                && (opening || inner.top.server == Server::Starting);
            if !starting
                && inner.codex.is_some()
                && let Some(why) = inner.cannot()
            {
                return Err(why.into());
            }
            self.answers.set(&folder, None).map_err(|e| not_remembered(&e))?;
            let (goes, to) = (starting || inner.codex.is_some(), inner.chosen);
            inner.top().uses_project = None;
            inner.flush();
            drop(inner);
            return if goes { self.again(run, to) } else { Ok(()) };
        };
        let Some(asking) = inner.asking.take_if(|one| one.run == run) else {
            let done = text("Вече е решено.", "This has already been decided.");
            return Err(done.into());
        };
        let unread = inner.top.asks_trust.as_ref().is_some_and(|one| one.inside.unread.all > 0);
        let kept = if yes && unread {
            let why = "Не всичко там може да се прочете или да се покаже цяло, затова може да се избере само „Не“.";
            let in_english =
                "Not everything there can be read or shown in full, so only “No” can be chosen.";
            Err(text(why, in_english).into())
        } else {
            let answer = Some((&*asking.number, yes));
            self.answers.set(&folder, answer).map_err(|e| not_remembered(&e))
        };
        if kept.is_err() {
            inner.asking = Some(asking);
            return kept;
        }
        inner.top().asks_trust = None;
        inner.top().waiting = 0;
        inner.flush();
        drop(inner);
        let talk = Arc::clone(self);
        // What stands there is read once more: it can have changed while the question was on the page. The
        // host is asked again too: he can have changed his MCP servers meanwhile.
        std::thread::spawn(move || {
            talk.look();
            talk.run(run, asking.earlier, asking.how);
        });
        Ok(())
    }

    /// The account first, and only then the conversation.
    fn open(
        &self,
        run: u64,
        codex: &Codex,
        earlier: Option<&str>,
        how: How,
        seen: &Seen,
    ) -> Result<(), NotOpened> {
        let account = codex.account_with_answer();
        let lets = self.judge.as_ref().map(|judge| {
            judge.lets(account.as_ref().map_or(Heard::NoAnswer, |(_, a)| Heard::Account(a)))
        });
        if lets == Some(false) {
            self.change(run, |inner| inner.not_let = true);
        }
        let (account, _) = account.map_err(problem)?;
        let nobody = account == Account::None { needed: true };
        self.change(run, |inner| {
            let who = Who::from(account);
            if inner.is_another(&who) {
                // The choice was for the one before.
                inner.chosen = Approves::Person;
                inner.top.asked_approves = inner.top.asked_approves.map(|_| Approves::Person);
            }
            if lets == Some(true) {
                // The host knows better than the panel whether it is the right one.
                inner.seen = Some(who.clone());
            }
            // After a new start it can be another one than before.
            if *inner.seen.get_or_insert_with(|| who.clone()) != who {
                inner.top().hold = Some(Hold::AccountChanged);
            }
            inner.top().account = Some(who);
        });
        if nobody {
            return Err(Problem::Login.into());
        }
        if lets == Some(false) {
            return Err(Problem::Other { why: not_let().into() }.into());
        }
        let what = self.what();
        let now = self.change(run, |inner| (inner.chosen, inner.top.uses_project == Some(false)));
        let Some((to, left_out)) = now else {
            return Err(Problem::Other { why: meanwhile().into() }.into());
        };
        // SEEN with 0.180.0: each word of trust, also "untrusted", lets Codex write in the project where nobody
        // names a sandbox. The word must not give more than there was, so then it only reads.
        // The word of the account itself did that before, and still does.
        let named = codex.named(&what.project).unwrap_or_default();
        let known = seen.known(&named.projects);
        if seen.number.is_none() && known == Some(false) && !how.distrusts {
            return Err(NotOpened::Otherwise(How { distrusts: true, ..how }));
        }
        let nobody = to != Approves::All && !named.sandbox && known.is_none();
        let reads = how.reads || left_out || nobody;
        let sandbox = what.sandbox.or(reads.then_some(Sandbox::ReadOnly));
        let (reviewer, approvals, sandbox) = match to {
            Approves::Person => (Reviewer::Person, what.approvals, sandbox),
            Approves::Codex => (Reviewer::Codex, Some(Approvals::OnRequest), sandbox),
            Approves::All => (Reviewer::Person, Some(Approvals::Never), Some(Sandbox::FullAccess)),
        };
        let (folder, model) = (what.project.clone(), what.model.clone());
        let rules = Rules { folder, reviewer, approvals, sandbox, model };
        let not = |why, got| Problem::NotTaken { wanted: to, why, got };
        let open = match earlier {
            Some(id) => codex.resume(id, &rules),
            None => codex.new_conversation(&rules),
        };
        let open = open.map_err(|error| match error {
            Error::Refused { message: why, .. } if to != Approves::Person => not(Some(why), None),
            Error::OtherReviewer { .. } if to != Approves::Person => not(None, None),
            Error::Refused { message: why, .. } if earlier.is_some() => Problem::Return { why },
            other => problem(other),
        })?;
        let (history, open) = (open.history.clone(), opened(open, sandbox));
        // A sandbox that nobody asked to take away: of the conversation before, or of the account.
        if to != Approves::All && sandbox.is_none() && is_open(&open.sandbox) {
            return Err(NotOpened::Otherwise(How { reads: true, ..how }));
        }
        let holds = Approves::of(&open);
        if to.is_passed_by(&open) || (to == Approves::All && holds != Some(to)) {
            return Err(not(None, Some((&open).into())).into());
        }
        self.change(run, |inner| {
            let changed = inner.top.asked_approves.take().is_some();
            inner.fresh = false;
            // An answer that is narrower than what was asked for is what was chosen from here on.
            inner.chosen = holds.unwrap_or(to);
            inner.top().approves = inner.chosen;
            if holds == Some(Approves::Person) {
                let usual = (open.approvals.clone(), open.sandbox_asked, open.sandbox.clone());
                inner.usual = Some(usual);
            }
            inner.written |= earlier.is_some();
            if inner.top.earlier.take_if(|before| before.brought).is_some() {
                inner.goes_on_below(earlier.is_some(), history.len());
            } else if earlier.is_some() {
                if let Some(before) = inner.top.earlier.take() {
                    // On the disk still stands the one that was here before it.
                    inner.to_keep |= before.listed;
                    inner.returned(&history);
                    inner.sheet.push(Entry::Returned { turns: history.len() });
                } else if inner.sheet.entries().is_empty() {
                    inner.earlier(&history, &HashMap::new());
                } else if !changed {
                    inner.sheet.push(Entry::Returned { turns: history.len() });
                }
            }
            // Codex has no commands that begin a message.
            let above = above::offered(inner.sheet.entries(), |_| false);
            inner.used = Used { new: earlier.is_none(), ..Used::default() };
            let top = inner.top();
            (top.conversation, top.state) = (Some(open), Some(Doing::Idle));
            top.above = above;
        });
        Ok(())
    }

    /// Until the server has ended. The first event after a quiet time goes to the panel at
    /// once, those that follow are joined.
    fn listen(self: &Arc<Self>, run: u64, events: &Receiver<Event>) {
        while let Ok(first) = events.recv() {
            let here = self.change(run, |inner| {
                let (mut account, mut refused, mut over) = (false, false, false);
                for event in std::iter::once(first).chain(events.try_iter()) {
                    account |= event == Event::AccountChanged;
                    over |= matches!(&event, Event::TurnEnded { conversation, .. }
                        if inner.is_ours(conversation));
                    refused |= inner.is_refused(&event);
                    inner.take(event);
                }
                if refused && self.judge.is_some() {
                    self.login_refused(run, inner, account);
                } else if account {
                    // From this moment on, not only after the answer.
                    inner.top().hold = Some(Hold::AccountChecked);
                    // Another account can have other ones.
                    inner.models = None;
                    inner.skills = None;
                    inner.kept = true;
                    self.ask_account(run, inner);
                } else if over {
                    self.read_limits(run, inner);
                }
                if inner.top.turn.is_some() && inner.not_ours() && !inner.ends_soon {
                    inner.ends_soon = true;
                    let talk = Arc::clone(self);
                    std::thread::spawn(move || talk.ends_what_nobody_chose(run));
                }
                // "Stop" was pressed before Codex gave the turn its number.
                let turn = inner.turn.clone().filter(|_| inner.stop)?;
                let open = inner.top.conversation.as_ref()?;
                Some((inner.codex.clone()?, open.id.clone(), turn))
            });
            let Some(stop) = here else { return };
            if let Some((codex, conversation, turn)) = stop {
                let talk = Arc::clone(self);
                std::thread::spawn(move || talk.interrupt(run, &codex, &conversation, &turn));
            }
            std::thread::sleep(PAUSE);
        }
    }

    /// A turn that Codex itself has given wider rules has so long to stop. After that the server ends
    /// with all that it started, whatever it has answered.
    fn ends_what_nobody_chose(&self, run: u64) {
        std::thread::sleep(AT_ONCE);
        let codex = self.change(run, |inner| {
            inner.ends_soon = false;
            let codex = inner.codex.clone();
            let codex = codex.filter(|_| inner.top.turn.is_some() && inner.not_ours())?;
            let why = text(
                "Codex не спря хода, в който вече е позволено повече, отколкото е избрано тук. \
                 Затова Codex беше спрян, заедно с всичко, което е пуснал.",
                "Codex did not stop the turn that now allows more than what is chosen here. \
                 So Codex was stopped, together with everything it had started.",
            );
            inner.sheet.push(Entry::Trouble { why: why.into(), goes_on: false });
            // It did not end by itself.
            inner.ending = true;
            Some(codex)
        });
        if let Some(Some(codex)) = codex {
            codex.end();
        }
    }

    /// Nothing more is sent with a login that Codex no longer takes, unless the host says so.
    /// `account`: with it came that the login is another one. While nobody has named the new one, that
    /// is asked again before anything goes.
    fn login_refused(self: &Arc<Self>, run: u64, inner: &mut Inner, account: bool) {
        inner.top().hold = Some(Hold::AccountUnknown);
        inner.forget_limits();
        inner.asked_account += 1;
        let (asked, talk) = (inner.asked_account, Arc::clone(self));
        std::thread::spawn(move || {
            let lets = talk.judge.as_ref().is_some_and(|judge| judge.lets(Heard::LoginRefused));
            talk.change(run, |inner| {
                if !lets || inner.asked_account != asked || inner.codex.is_none() {
                    return;
                }
                if account || inner.unnamed.is_some() {
                    inner.top().hold = Some(Hold::AccountChecked);
                    talk.ask_account(run, inner);
                } else {
                    inner.top().hold = inner.not_ours().then_some(Hold::Reviewer);
                    talk.read_limits(run, inner);
                }
            });
        });
    }

    /// Asks Codex how much of its limits the account has used, on a thread of its own. Codex
    /// asks no model for it. Not for a login that is not confirmed.
    fn read_limits(self: &Arc<Self>, run: u64, inner: &mut Inner) {
        let Some(codex) = inner.codex.clone() else { return };
        if inner.account_is_held() || inner.top.state.is_none() {
            return;
        }
        inner.asked_limits += 1;
        let (asked, talk) = (inner.asked_limits, Arc::clone(self));
        std::thread::spawn(move || {
            let answer = codex.limits();
            let at = now();
            talk.change(run, |inner| {
                // The login can have changed since, or the server can have ended.
                if inner.asked_limits != asked || inner.codex.is_none() {
                    return;
                }
                let new = match answer {
                    Ok(all) => {
                        Limits::of(all.into_iter().map(|limit| Limit::of(limit, at)).collect())
                    }
                    // Codex reads them only for a login with a subscription.
                    Err(Error::Refused { code: -32600, message, .. })
                        if message.contains("authentication required") =>
                    {
                        Limits { none: true, ..Limits::default() }
                    }
                    Err(error) => {
                        let old = inner.top.limits.take().unwrap_or_default();
                        Limits { why: Some(said(&error)), ..old }
                    }
                };
                inner.top().limits = Some(new);
            });
        });
    }

    /// Asks who is logged in now, away from the thread that listens.
    fn ask_account(self: &Arc<Self>, run: u64, inner: &mut Inner) {
        inner.forget_limits();
        let Some(codex) = inner.codex.clone() else { return };
        inner.asked_account += 1;
        let (asked, talk) = (inner.asked_account, Arc::clone(self));
        // What a server that has ended, or an older question, has to say is no news.
        let latest = move |inner: &Inner| inner.asked_account == asked && inner.codex.is_some();
        inner.unnamed.get_or_insert_with(Instant::now);
        if inner.chosen == Approves::All {
            // Nobody holds what goes on, so the answer is not waited for as long as another. A new
            // notice begins a new question and no new time.
            let talk = Arc::clone(self);
            std::thread::spawn(move || {
                std::thread::sleep(POLITE);
                talk.change(run, |inner| {
                    if inner.unnamed.is_some_and(|since| since.elapsed() >= POLITE) {
                        inner.leaves_the_choice();
                    }
                });
            });
        }
        std::thread::spawn(move || {
            let account = codex.account_with_answer();
            if !talk.change(run, |inner| latest(inner)).unwrap_or(false) {
                return;
            }
            let lets = talk.judge.as_ref().map(|judge| {
                judge.lets(account.as_ref().map_or(Heard::NoAnswer, |(_, a)| Heard::Account(a)))
            });
            talk.change(run, |inner| {
                if !latest(inner) {
                    return;
                }
                inner.unnamed = None;
                let who = account.ok().map(|(account, _)| Who::from(account));
                // Under „всичко“ an account that nobody can name is another one.
                let unknown = inner.chosen == Approves::All;
                if who.as_ref().map_or(unknown, |who| inner.is_another(who)) {
                    inner.leaves_the_choice();
                }
                if lets == Some(true) && who.is_some() {
                    inner.seen.clone_from(&who);
                }
                let hold = match &who {
                    None => Some(Hold::AccountUnknown),
                    who if *who != inner.seen || lets == Some(false) => Some(Hold::AccountChanged),
                    _ if inner.not_ours() => Some(Hold::Reviewer),
                    _ => None,
                };
                inner.top().account = who;
                inner.top().hold = hold;
                talk.read_limits(run, inner);
            });
        });
    }

    fn account_seen(self: &Arc<Self>) {
        let mut inner = self.lock();
        match (inner.top.hold, &inner.top.account) {
            // With a judge the button only asks again: the person decides where the host says.
            (Some(Hold::AccountChanged), Some(who))
                if *who != Who::Nobody && self.judge.is_none() =>
            {
                inner.seen = Some(who.clone());
                inner.top().hold = inner.not_ours().then_some(Hold::Reviewer);
                let run = inner.run;
                self.read_limits(run, &mut inner);
            }
            (Some(Hold::AccountUnknown), _) | (Some(Hold::AccountChanged), _) => {
                let run = inner.run;
                inner.top().hold = Some(Hold::AccountChecked);
                self.ask_account(run, &mut inner);
            }
            _ => {}
        }
        inner.flush();
    }

    /// The server and the conversation, when something can be sent now.
    fn free(inner: &Inner) -> Result<(Arc<Codex>, Open), String> {
        if let Some(why) = inner.cannot() {
            return Err(why.into());
        }
        let open = (inner.codex.clone()).zip(inner.top.conversation.clone());
        open.ok_or_else(|| text("Няма отворен разговор.", "There is no open conversation.").into())
    }

    /// The same for a review and a summary: Codex takes no rules with them, so they go only by those
    /// of the person.
    fn free_for_person(inner: &Inner) -> Result<(Arc<Codex>, Open), String> {
        if inner.top.approves != Approves::Person || inner.top.after_turn {
            return Err(text(
                "Това става само когато разрешаваш ти.",
                "This is possible only when you give permission.",
            )
            .into());
        }
        Self::free(inner)
    }

    /// What Codex gets of this letter, and what stands in the conversation for it. `whole`
    /// holds the paths of its files, `by` is the model that will read it.
    fn pack(
        inner: &Inner,
        letter: Letter,
        whole: Vec<String>,
        by: &By,
        middle: bool,
    ) -> Result<(Message, Entry), String> {
        let Letter { text, pictures, skills: named, files, mark, .. } = letter;
        if text.trim().is_empty() && pictures.is_empty() {
            return Err(
                desk_words::text("Няма какво да се изпрати.", "There is nothing to send.").into()
            );
        }
        check(&pictures)?;
        let offer = inner.models.iter().flatten().find(|m| m.model == by.model);
        if !pictures.is_empty() && offer.is_some_and(|m| !m.pictures) {
            return Err(say!(
                "Моделът {} не приема картини.",
                "The model {} does not accept pictures.",
                by.model
            ));
        }
        let skill = |name: &String| {
            let known = inner.skills.iter().flatten().find(|s| s.name == *name);
            known.map(|s| (s.name.clone(), s.path.clone()))
        };
        let Some(skills) = named.iter().map(skill).collect::<Option<Vec<_>>>() else {
            return Err(desk_words::text(
                "Това умение не е в списъка на Codex.",
                "This skill is not in Codex’s list.",
            )
            .into());
        };
        let told = files::with_paths(&text, &files, &whole).ok_or(desk_words::text(
            "Имената на файловете не съвпадат с текста. Избери ги отново.",
            "The names of the files do not match the text. Choose them again.",
        ))?;
        let (names, urls) = pictures.into_iter().map(|p| (p.name, p.url)).unzip();
        let message = Message { text: told, pictures: urls, skills, ..Message::default() };
        let entry = Entry::Person {
            text,
            sent: Sent::Sending,
            pictures: names,
            skills: named,
            files: whole,
            middle,
            mark,
        };
        Ok((message, entry))
    }

    /// The whole paths of the files of a letter. It looks at the disk, so not while the
    /// conversation is locked.
    fn whole(&self, letter: &Letter) -> Result<Vec<String>, String> {
        if letter.files.len() > FILES {
            return Err(say!(
                "Файловете в едно съобщение са най-много {FILES}.",
                "One message can have at most {FILES} files."
            ));
        }
        files::whole(&self.what().project, &letter.files)
    }

    /// Adds a message to the turn that goes on. With an error nothing was added, and its text
    /// is still the one of the page.
    fn add(&self, letter: Letter) -> Result<(), String> {
        let whole = self.whole(&letter)?;
        let mut inner = self.lock();
        let run = inner.run;
        let (codex, conversation, turn) = inner.going()?;
        let by = inner.by.clone().unwrap_or(By { model: String::new(), effort: None });
        let (message, entry) = Self::pack(&inner, letter, whole, &by, true)?;
        let at = inner.sheet.push(entry);
        inner.flush();
        drop(inner);
        let answer = codex.steer(&conversation, &turn, &message);
        let (how, answer) = match answer {
            Ok(()) => (Sent::Yes, Ok(())),
            Err(Error::Refused { message, .. }) => {
                let why = not_added(&message);
                (Sent::Refused { why: why.clone(), late: false }, Err(why))
            }
            // It may have been added all the same.
            Err(_) => (Sent::Unsure, Ok(())),
        };
        self.change(run, |inner| {
            inner.sheet.change(at, |entry| entry.sent(how));
        });
        answer
    }

    fn say(&self, letter: Letter) -> Result<(), String> {
        self.say_in(None, letter)
    }

    /// `of`: only while this start of the server is the one that is here.
    fn say_in(&self, of: Option<u64>, letter: Letter) -> Result<(), String> {
        let whole = self.whole(&letter)?;
        let gives = letter.above;
        let mut inner = self.lock();
        let run = inner.run;
        if of.is_some_and(|of| of != run) {
            return Err(meanwhile().into());
        }
        let (codex, open) = Self::free(&inner)?;
        if letter.under.is_some_and(|under| under != inner.top.approves) {
            return Err(text(
                "Междувременно се смени кой разрешава. Съобщението не е изпратено.",
                "Who gives permission has changed in the meantime. The message was not sent.",
            )
            .into());
        }
        let (by, choice) = inner.next(&open);
        let (mut message, entry) = Self::pack(&inner, letter, whole, &by, false)?;
        (message.model, message.effort) = (choice.model, choice.effort);
        let above = inner.top.above.filter(|_| gives).and(Inner::line(inner.sheet.entries()));
        if gives {
            let whole = above.and_then(|_| above::with(&message.text, inner.sheet.entries()));
            message.text = whole.ok_or(text(
                "Текстът отгоре вече не може да се даде. Изпрати съобщението без него.",
                "The text above can no longer be given. Send the message without it.",
            ))?;
        }
        let at = inner.sheet.push(entry);
        inner.begin(by);
        inner.asked = Some(at);
        inner.top().gone = None;
        let kept = inner.kept && inner.top.choice.model.is_some();
        inner.flush();
        drop(inner);

        if kept && !self.look_at_kept(run, &open, &mut message, at) {
            return Ok(());
        }
        let overrides = message.model.is_some();
        let conversation = open.id;
        let answer = codex.start_turn_with(&conversation, &message);
        if overrides && matches!(answer, Err(Error::Refused { .. })) {
            // What Codex did not take would stop every turn after this one too. It goes on
            // with the model that it has.
            self.set(run, Choice::default());
        }
        let stop = self.change(run, |inner| {
            let how = match answer {
                Ok(turn) => {
                    inner.written = true;
                    // A short turn can be over before its number comes.
                    if inner.last_turn.as_ref() != Some(&turn) {
                        inner.turn = Some(turn);
                    }
                    Sent::Yes
                }
                Err(Error::Refused { message: why, .. }) => {
                    inner.end_of_turn(None, LastTurn::Failed, Some(REFUSED));
                    Sent::Refused { why, late: false }
                }
                Err(error) => {
                    // If it began all the same, its events say so.
                    inner.written = true;
                    if inner.turn.is_none() && inner.top.turn.is_some() {
                        inner.unanswered(&error);
                    }
                    Sent::Unsure
                }
            };
            if !matches!(how, Sent::Refused { .. }) {
                inner.top().above = None;
                if let Some(line) = above {
                    inner.sheet.change(line, above::is_given);
                }
            }
            inner.sheet.change(at, |entry| entry.sent(how));
            inner.turn.clone().filter(|_| inner.stop)
        });
        // "Stop" was pressed before the turn had a number.
        if let Some(Some(turn)) = stop {
            self.interrupt(run, &codex, &conversation, &turn);
        }
        Ok(())
    }

    /// Before the first turn with a choice of an earlier time: is it still offered? If Codex
    /// gives no list, the turn goes on with it. `false`: the turn may not go on.
    fn look_at_kept(&self, run: u64, open: &Open, message: &mut Message, at: usize) -> bool {
        let all = self.models();
        let gone = self.change(run, |inner| {
            // The list can take a while, and the login can have changed meanwhile.
            if inner.top.hold.is_some() {
                inner.end_of_turn(None, LastTurn::Failed, None);
                let why = text(
                    "ходът е задържан, виж какво пише горе",
                    "the turn is on hold, see what is written above",
                )
                .into();
                inner.sheet.change(at, |entry| entry.sent(Sent::Refused { why, late: false }));
                return Err(());
            }
            inner.kept = false;
            let Ok(all) = &all else { return Ok(None) };
            let found = inner.gone(open, all);
            if let Some((gone, _)) = &found {
                inner.by = Some(gone.now.clone());
                inner.top().gone = Some(gone.clone());
            }
            Ok(found)
        });
        match gone {
            Some(Ok(Some((_, told)))) => {
                (message.model, message.effort) = (told.model, told.effort);
                self.set(run, Choice::default());
                true
            }
            Some(Err(())) => false,
            // A start that is over says so when the turn is sent.
            Some(Ok(None)) | None => true,
        }
    }

    /// Keeps the choice and tells the host.
    fn set(&self, run: u64, choice: Choice) {
        let new = self.change(run, |inner| {
            let new = inner.top.choice != choice;
            if new {
                inner.top().choice = choice.clone();
            }
            new
        });
        if let (Some(true), Some(chosen)) = (new, &self.chosen) {
            chosen(&choice);
        }
    }

    /// Only what stands in the list of Codex. Both `None`: with what Codex has.
    fn choose(&self, choice: Choice) -> Result<(), String> {
        let inner = self.lock();
        let run = inner.run;
        if let Some(model) = &choice.model {
            let offer = inner.models.iter().flatten().find(|m| m.model == *model);
            let offer = offer.ok_or(text(
                "Този модел не е в списъка на Codex.",
                "This model is not in Codex’s list.",
            ))?;
            let known = match &choice.effort {
                Some(effort) => offer.efforts.iter().any(|(name, _)| name == effort),
                None => offer.efforts.is_empty(),
            };
            if !known {
                return Err(text(
                    "Този модел няма такова усилие.",
                    "This model has no such effort.",
                )
                .into());
            }
        } else if choice.effort.is_some() {
            return Err(text("Усилието върви с модел.", "An effort goes with a model.").into());
        }
        drop(inner);
        self.change(run, |inner| {
            inner.kept = false;
            if inner.top.gone.is_some() {
                inner.top().gone = None;
            }
        });
        self.set(run, choice);
        Ok(())
    }

    /// A list from Codex, while the conversation may go on: the list is asked with the
    /// account, and one that is not confirmed is not used.
    fn list<T: Clone>(
        &self,
        ask: impl FnOnce(&Codex) -> Result<Vec<T>, Error>,
        place: impl Fn(&mut Inner) -> &mut Option<Vec<T>>,
    ) -> Result<Vec<T>, String> {
        let mut inner = self.lock();
        let run = inner.run;
        if inner.top.hold.is_some() || inner.top.problem.is_some() || inner.top.state.is_none() {
            return Err(cannot_ask().into());
        }
        if let Some(known) = place(&mut inner) {
            return Ok(known.clone());
        }
        let codex = inner.codex.clone().ok_or(text("Codex е спрял.", "Codex has stopped."))?;
        drop(inner);
        let list = ask(&codex).map_err(|e| said(&e))?;
        self.change(run, |inner| *place(inner) = Some(list.clone()));
        Ok(list)
    }

    fn models(&self) -> Result<Vec<Offer>, String> {
        let ask = |codex: &Codex| Ok(codex.models()?.into_iter().map(Offer::from).collect());
        self.list(ask, |inner| &mut inner.models)
    }

    /// Those that are switched off are left out.
    fn skills(&self) -> Result<Vec<Skill>, String> {
        let ask = |codex: &Codex| {
            let all = codex.skills(&self.what().project)?;
            Ok(all.into_iter().filter(|s| s.enabled).map(Skill::from).collect())
        };
        self.list(ask, |inner| &mut inner.skills)
    }

    /// Files of the project by letters of their path. Codex looks for them on the disk, and
    /// what may not be named is left out here.
    fn find_files(&self, letters: &str) -> Result<Search, String> {
        let codex = {
            let inner = self.lock();
            if inner.top.hold.is_some() || inner.top.problem.is_some() || inner.top.state.is_none()
            {
                return Err(cannot_ask().into());
            }
            inner.codex.clone().ok_or(text("Codex е спрял.", "Codex has stopped."))?
        };
        // Codex compares the letters with the path as Windows writes it.
        let letters = letters.replace('/', "\\");
        let all = codex.find_files(&self.what().project, &letters).map_err(|e| said(&e))?;
        let found = all.iter().filter(|found| !found.is_folder).map(|found| &*found.path);
        Ok(files::offered(&self.what().project, found, all.len() >= FOUND))
    }

    /// A picture that the window points at, as it is on the disk.
    fn picture(&self, path: &str) -> Result<Vec<u8>, NotGiven> {
        let (_, real) = files::pointed(&self.what().project, path)
            .map_err(|why| NotGiven::Words(why.into()))?;
        // The place that was looked at is read, and not the link that led there.
        picture(&real).map_err(NotGiven::Taken)
    }

    /// What can be reviewed now. It asks Git, which only reads, and Codex about its sandbox; no
    /// model is asked.
    fn reviewable(&self) -> Result<Reviewable, String> {
        let (run, codex, open) = {
            let inner = self.lock();
            let (codex, open) = Self::free_for_person(&inner)?;
            (inner.run, codex, open)
        };
        let repository = git::ask(&self.what().project, &self.what().start.variables);
        let limited =
            !matches!(open.sandbox["type"].as_str(), Some("dangerFullAccess" | "externalSandbox"));
        let reads = match (&repository, limited) {
            (Repository::Here { .. }, true) => codex.has_sandbox().ok(),
            (_, limited) => (!limited).then_some(true),
        };
        self.change(run, |inner| inner.repository = Some(repository.clone()));
        Ok(Reviewable { repository, reads })
    }

    /// Asks Codex to review changes. It is a turn, and asks the model.
    fn review(&self, wanted: Wanted) -> Result<(), String> {
        let mut inner = self.lock();
        let run = inner.run;
        let (codex, open) = Self::free_for_person(&inner)?;
        let target = chosen(inner.repository.as_ref(), wanted)?;
        let of = Reviewed::from(target.clone());
        let at = inner.sheet.push(Entry::Own(Own::Review { of: of.clone(), sent: Sent::Sending }));
        inner.begin(By { model: open.model.clone(), effort: open.effort.clone() });
        inner.top.reviews = Some(of);
        // The next one is chosen from what Git says then.
        inner.repository = None;
        inner.flush();
        drop(inner);
        let answer = codex.review(&open.id, &target);
        let stop = self.change(run, |inner| {
            let how = match answer {
                Ok(turn) => {
                    inner.written = true;
                    // A short review can be over before its number comes.
                    if inner.last_turn.as_ref() != Some(&turn) {
                        inner.turn = Some(turn);
                    }
                    Sent::Yes
                }
                Err(Error::Refused { message: why, .. }) => {
                    inner.end_of_turn(None, LastTurn::Failed, Some(REFUSED));
                    Sent::Refused { why, late: false }
                }
                Err(error) => {
                    inner.written = true;
                    // If it began all the same, it is stopped by the number that its events gave.
                    inner.turn = inner.turn.take().or(inner.review.inside.clone());
                    if inner.turn.is_none() && inner.top.turn.is_some() {
                        inner.unanswered(&error);
                    }
                    Sent::Unsure
                }
            };
            inner.sheet.change(at, |entry| {
                if let Entry::Own(Own::Review { sent, .. }) = entry {
                    *sent = how;
                }
            });
            inner.turn.clone().filter(|_| inner.stop)
        });
        // "Stop" was pressed before the review had a number.
        if let Some(Some(turn)) = stop {
            self.interrupt(run, &codex, &open.id, &turn);
        }
        Ok(())
    }

    /// Asks Codex to go on from a summary of the conversation. It is a turn, and asks the model.
    fn compact(&self) -> Result<(), String> {
        let mut inner = self.lock();
        let run = inner.run;
        let (codex, open) = Self::free_for_person(&inner)?;
        if !inner.written {
            return Err(text(
                "В този разговор още няма нищо за съкращаване.",
                "There is nothing to shorten in this conversation yet.",
            )
            .into());
        }
        let by = By { model: open.model.clone(), effort: open.effort.clone() };
        inner.begin(by);
        inner.top.compacts = true;
        inner.flush();
        drop(inner);
        let Err(error) = codex.compact(&open.id) else { return Ok(()) };
        self.change(run, |inner| {
            // Without an answer it may have begun all the same, and then its events say so.
            if inner.turn.is_none() && inner.top.turn.is_some() {
                inner.unanswered(&error);
            }
        });
        Err(said(&error))
    }

    fn stop(&self) {
        let mut inner = self.lock();
        if inner.top.turn.is_none() {
            return;
        }
        inner.stop = true;
        inner.top().turn = Some(Turn::Stops);
        // From the press on: the turn can still end well before Codex hears of it.
        inner.hold(Held::Stopped);
        inner.flush();
        let (run, turn) = (inner.run, inner.turn.clone());
        let conversation = inner.top.conversation.as_ref().map(|c| c.id.clone());
        let codex = inner.codex.clone();
        drop(inner);
        if let (Some(codex), Some(conversation), Some(turn)) = (codex, conversation, turn) {
            self.interrupt(run, &codex, &conversation, &turn);
        }
        let _ = self.keep_queue();
    }

    fn interrupt(&self, run: u64, codex: &Codex, conversation: &str, turn: &str) {
        // Both "Stop" and the answer to the start of the turn can come here for the same turn.
        let first = self
            .change(run, |inner| inner.interrupted.replace(turn.into()).as_deref() != Some(turn));
        if first != Some(true) {
            return;
        }
        let Err(error) = codex.interrupt(conversation, turn) else { return };
        self.change(run, |inner| {
            inner.interrupted = None;
            // One that nobody allowed does not go on: the server ends, see `listen`.
            if inner.turn.as_deref() == Some(turn) && error != Error::Ended && !inner.not_ours() {
                inner.stop = false;
                inner.top().turn = Some(Turn::Works);
                inner.sheet.push(Entry::Trouble { why: said(&error), goes_on: true });
            }
        });
    }

    /// For what the person read outside the conversation: only when exactly that still waits.
    fn decide_seen(&self, seen: &Glance, allows: bool) -> Result<(), String> {
        let inner = self.lock();
        let now = inner.glance().filter(|now| seen.is_still(now, allows));
        let now = now.filter(|now| !allows || now.may()).ok_or(desk_talk::other_by_now())?;
        let (how, decision) = match allows {
            true => (Waits::Accepted, Decision::Accept),
            false => (Waits::Declined, Decision::Decline),
        };
        self.settle_in(inner, now.number, how, |codex, id| codex.answer(id, decision), |_| {})
    }

    fn decide(&self, number: u32, decision: Decision) -> Result<(), String> {
        let how = match decision {
            Decision::Accept => Waits::Accepted,
            Decision::Decline => Waits::Declined,
            Decision::Cancel => Waits::Cancelled,
        };
        self.settle(number, how, |codex, id| codex.answer(id, decision), |_| {})
    }

    fn reply(&self, number: u32, answers: &BTreeMap<String, String>) -> Result<(), String> {
        let given = answers.iter().map(|(id, a)| (id.clone(), vec![a.clone()])).collect();
        self.settle(
            number,
            Waits::Answered,
            |codex, id| codex.reply(id, &given),
            |entry| {
                if let Entry::Question { parts, .. } = entry {
                    for part in parts.iter_mut().filter(|p| !p.secret) {
                        part.answer = answers.get(&part.id).cloned();
                    }
                }
            },
        )
    }

    /// Gives Codex what the person decided. The library takes an answer only once.
    fn settle(
        &self,
        number: u32,
        how: Waits,
        give: impl FnOnce(&Codex, &RequestId) -> Result<(), Error>,
        mark: impl FnOnce(&mut Entry),
    ) -> Result<(), String> {
        self.settle_in(self.lock(), number, how, give, mark)
    }

    /// What is answered is taken in the lock in which the request was looked at. The request keeps its
    /// number in Codex, and what it asks for does not change there.
    fn settle_in(
        &self,
        inner: MutexGuard<'_, Inner>,
        number: u32,
        how: Waits,
        give: impl FnOnce(&Codex, &RequestId) -> Result<(), Error>,
        mark: impl FnOnce(&mut Entry),
    ) -> Result<(), String> {
        let gone = text("Codex вече не чака това.", "Codex is no longer waiting for this.");
        let run = inner.run;
        let id = inner.sheet.of(number).map(|asked| asked.id.clone()).ok_or(gone)?;
        let codex = inner.codex.clone().ok_or(gone)?;
        drop(inner);
        let answer = give(&codex, &id);
        if answer == Err(Error::NotWaiting) {
            return Err(gone.into());
        }
        // It waits as before.
        if answer == Err(Error::CannotAccept) {
            let no_yes = text(
                "На този въпрос оттук не може да се отговори с „да“.",
                "This question cannot be answered with a “yes” from here.",
            );
            return Err(no_yes.into());
        }
        self.change(run, |inner| {
            inner.sheet.change_asked(number, mark);
            // With an error the answer did not reach a server that has ended.
            inner.settled(number, if answer == Err(Error::Ended) { Waits::Gone } else { how });
        });
        answer.map_err(|e| said(&e))
    }

    /// Asks the server to end, and ends it if it does not.
    fn end(&self) {
        let mut inner = self.lock();
        inner.ending = true;
        if inner.asking.take().is_some() {
            // Nothing was started, and now nothing will be.
            inner.nothing_goes();
            let top = inner.top();
            (top.asks_trust, top.waiting) = (None, 0);
            top.server = Server::Ended { code: None, asked: true, last_words: String::new() };
            inner.flush();
        }
        let codex = inner.codex.clone();
        drop(inner);
        if let Some(codex) = codex {
            codex.close(POLITE);
        }
    }

    /// For good: nothing of it is heard any more.
    fn close(&self) {
        let mut inner = self.lock();
        inner.run += 1;
        inner.panel = None;
        inner.tell_used();
        if let Some(codex) = inner.codex.take() {
            codex.end();
        }
        drop(inner);
        self.end_the_others();
    }

    /// Nothing is told after this. `closed` tells that its place was closed.
    fn silence(&self, closed: bool) {
        let mut inner = self.lock();
        // One from the list rests too, but of the one before it the host has heard.
        let told = !inner.rests() || inner.told.is_some();
        if let Some((window, place, to)) = inner.teller.take()
            && closed
            && told
        {
            let _ = to.send(News::Stands(Told { window, place, now: None, why: None }));
        }
    }
}

/// Why there is no conversation after a start.
enum NotOpened {
    For(Problem),
    /// Only another server can hold it as it has to be: this one holds it without a sandbox and nobody asked
    /// for that, or it was told to trust a project that the account does not.
    Otherwise(How),
}

impl From<Problem> for NotOpened {
    fn from(problem: Problem) -> Self {
        Self::For(problem)
    }
}

/// `asked`: the sandbox that was named.
fn opened(open: Conversation, asked: Option<Sandbox>) -> Open {
    Open {
        id: open.id,
        folder: open.folder.to_string_lossy().into_owned(),
        model: open.model,
        effort: open.effort,
        reviewer: reviewer(open.reviewer),
        approvals: open.approvals,
        sandbox_asked: asked.map(sandbox),
        sandbox: open.sandbox,
    }
}

fn changing() -> &'static str {
    text(
        "Сменя се кой разрешава. Изчакай малко.",
        "Who gives permission is being changed. Wait a moment.",
    )
}

fn not_remembered(error: &std::io::Error) -> String {
    let code =
        error.raw_os_error().map_or(String::new(), |code| say!(" (код {code})", " (code {code})"));
    say!(
        "Отговорът ти не можа да бъде запомнен{code}, затова нищо не е променено.",
        "Your answer could not be remembered{code}, so nothing was changed."
    )
}

fn meanwhile() -> &'static str {
    text("Междувременно разговорът тук се промени.", "Meanwhile the conversation here changed.")
}

/// For a test: what would be kept of this, before Codex took the first message and after it.
#[cfg(test)]
pub(crate) fn written_of(open: Open, entries: Vec<Entry>) -> [Option<String>; 2] {
    let keep = Keep { folder: PathBuf::new(), account: String::new(), account_name: String::new() };
    let top = Top { conversation: Some(open), ..Top::default() };
    let mut inner = Inner { top, ..Inner::default() };
    inner.sheet.restore(entries);
    let before = inner.to_write(&keep);
    inner.written = true;
    [before, inner.to_write(&keep)]
}

fn check(pictures: &[Picture]) -> Result<(), String> {
    if pictures.len() > PICTURES || pictures.iter().any(|p| !p.is_good()) {
        return Err(say!(
            "Картините са най-много {PICTURES}, до 8 MB всяка: PNG, JPEG, GIF или WebP.",
            "At most {PICTURES} pictures, up to 8 MB each: PNG, JPEG, GIF or WebP."
        ));
    }
    Ok(())
}

/// Something of an earlier time that cannot be shown. Of what is in it nothing is said.
fn unread(what: &str, error: &KeptError) -> String {
    let aside = match error {
        KeptError::Damaged => text(
            " Преместен е настрани и няма да се показва.",
            " It has been moved aside and will not be shown.",
        ),
        _ => "",
    };
    say!("{what} не може да бъде прочетен. {error}{aside}", "{what} cannot be read. {error}{aside}")
}

const SERVER_ENDED: Word = "server_ended";
const REFUSED: Word = "invalid_request";
const LIMIT: Word = "rate_limit";

/// The name of a cause for the host and for the page: see [`Told::why`].
fn name_of(cause: Cause) -> Option<Word> {
    Some(match cause {
        Cause::Limit => LIMIT,
        Cause::Login => "authentication_failed",
        Cause::Connection => "no_connection",
        Cause::Service => "server_error",
        Cause::Refused => REFUSED,
        Cause::Model => "model_not_found",
        Cause::Full => "too_long",
        Cause::Other => return None,
    })
}

/// What the panel shows when the host did not let the conversation be opened.
fn not_let() -> &'static str {
    text(
        "Разговорът не беше отворен: акаунтът на Codex не е потвърден за тази сесия.",
        "The conversation was not opened: the Codex account is not confirmed for this session.",
    )
}

fn missing() -> &'static str {
    text("Codex не е намерен на този компютър.", "Codex was not found on this computer.")
}

/// By the rule of the library. A host that finds no program gives an empty path.
fn is_there(what: &What) -> bool {
    what.start.program.is_file()
}

const OF_A_SERVER: &str = "mcp_servers.";

/// Takes out each setting of an MCP server, with the `-c` before it.
fn without_servers(arguments: &mut Vec<OsString>) {
    let mut left: Vec<OsString> = vec![];
    for one in arguments.drain(..) {
        if one.to_str().is_none_or(|one| !one.starts_with(OF_A_SERVER)) {
            left.push(one);
        } else if left.last().is_some_and(|before| before == "-c") {
            left.pop();
        }
    }
    *arguments = left;
}

/// The names of the MCP servers that the host gives to this start.
fn own_servers(arguments: &[OsString]) -> Vec<String> {
    let name = |one: &OsString| {
        let rest = one.to_str()?.strip_prefix(OF_A_SERVER)?;
        Some(rest.split_once('.')?.0.to_owned())
    };
    let mut all: Vec<_> = arguments.iter().filter_map(name).collect();
    all.dedup();
    all
}

fn cannot_ask() -> &'static str {
    text(
        "Сега Codex не може да бъде попитан: виж какво пише горе.",
        "Codex cannot be asked now: see what is written above.",
    )
}
fn compacts() -> &'static str {
    text(
        "Codex съкращава разговора и сега не приема съобщения.",
        "Codex is shortening the conversation and does not accept messages now.",
    )
}

fn reviews() -> &'static str {
    text(
        "Codex преглежда промените и сега не приема съобщения.",
        "Codex is reviewing the changes and does not accept messages now.",
    )
}
fn not_reviewed() -> &'static str {
    text(
        "Прегледът не е довършен и от него няма забележки.",
        "The review was not finished, and there are no remarks from it.",
    )
}

/// What Codex is asked for, only out of what Git named last. The page gives a name back and
/// nothing of its own.
fn chosen(repository: Option<&Repository>, wanted: Wanted) -> Result<Target, String> {
    let gone = text(
        "Това вече не е в списъка на Git. Отвори избора отново.",
        "This is no longer in Git’s list. Open the choice again.",
    );
    let Some(Repository::Here { changed, new, commits, branches, .. }) = repository else {
        return Err(gone.into());
    };
    let target = match wanted {
        Wanted::Changes => (changed + new > 0).then_some(Target::Uncommitted),
        Wanted::Commit { sha } => commits
            .iter()
            .find(|c| c.sha == sha)
            .map(|c| Target::Commit { sha: c.sha.clone(), title: Some(c.title.clone()) }),
        Wanted::Branch { name } => branches
            .iter()
            .find(|b| b.name == name && (b.own != Some(0) || *changed > 0))
            .map(|b| Target::Branch(b.name.clone())),
    };
    target.ok_or_else(|| gone.into())
}

/// Why Codex did not add a message to the turn, by its words in 0.180.0. Others are shown as
/// they are.
fn not_added(message: &str) -> String {
    let has = |words: &str| message.contains(words);
    if has("no active turn") || has("expected active turn") {
        return over_words().into();
    }
    if has("cannot steer a compact") {
        return compacts().into();
    }
    if has("cannot steer a review") {
        return reviews().into();
    }
    say!(
        "Codex не прие съобщението за този ход: {message}. Текстът е в полето.",
        "Codex did not accept the message for this turn: {message}. The text is in the field."
    )
}

/// In seconds since 1970.
fn now() -> i64 {
    let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    since.map_or(0, |t| t.as_secs().cast_signed())
}

/// What the window shows is in its language. The words of Codex stay as they are.
fn said(error: &Error) -> String {
    match error {
        Error::ProgramMissing(_) => missing().into(),
        Error::FolderMissing(path) => {
            say!("Папката я няма: {}", "The folder is not there: {}", path.display())
        }
        Error::DidNotStart(end) if end.last_words.is_empty() => {
            text("Codex приключи още при пускането.", "Codex ended while it was starting.").into()
        }
        Error::DidNotStart(end) => {
            say!(
                "Codex приключи още при пускането. Последните му думи: {}",
                "Codex ended while it was starting. Its last words: {}",
                end.last_words
            )
        }
        Error::NoAnswer(_) => {
            text("Codex не отговори навреме.", "Codex did not answer in time.").into()
        }
        Error::Refused { message, .. } => {
            say!("Codex отказа: {message}", "Codex refused: {message}")
        }
        Error::Ended => text("Codex е спрял.", "Codex has stopped.").into(),
        other => say!(
            "Codex не може да се ползва така. Подробности: {other}",
            "Codex cannot be used like this. Details: {other}"
        ),
    }
}

/// The versions of Codex that the library was tried with.
fn checked() -> Vec<String> {
    CHECKED_VERSIONS.map(|(a, b)| format!("{a}.{b}")).into()
}

fn problem(error: Error) -> Problem {
    match error {
        Error::Version(found) => Problem::Version { found, checked: checked(), differs: false },
        Error::OtherReviewer { .. } => Problem::Reviewer,
        other => Problem::Other { why: said(&other) },
    }
}

/// The window that opened it, and the name of its place there.
type Key = (String, String);

pub struct Talks {
    open: Mutex<HashMap<Key, Arc<Talk>>>,
    me: Me,
    teller: Teller<Told>,
    may: Option<May>,
    keeper: Option<Keeper>,
    folders: Option<Folders>,
    around: Option<Around>,
    uses: Option<Uses>,
    answers: Arc<Answers>,
    untried: Arc<Untried>,
    /// How many panels came until now. Each has a number of its own in all places: one from before
    /// the closing of its place leaves when another is already there.
    panels: AtomicU32,
}

impl Talks {
    pub fn new(me: Me) -> Self {
        Self {
            open: Mutex::default(),
            me,
            teller: Teller::default(),
            may: None,
            keeper: None,
            folders: None,
            around: None,
            uses: None,
            answers: Arc::default(),
            untried: Arc::default(),
            panels: AtomicU32::new(0),
        }
    }

    /// As [`Talks::new`], and `take` gets every change of how a conversation stands, in the
    /// order in which they came and on a thread of its own, so it may ask here again. A place
    /// that is closed is told too; the end of a window or of the program is not.
    pub fn telling(me: Me, take: impl Fn(Told) + Send + 'static) -> Self {
        let mut talks = Self::new(me);
        talks.teller.telling(take);
        talks
    }

    /// `take` gets the window, the place, and each file that a session wrote or command that ended
    /// there, on the thread of [`Talks::telling`] and in one order with what is told there: all that a
    /// turn did comes before the word that it is over. A command that still ran at the end of its turn
    /// is told then. What stands in a conversation that is opened again is not told, nor what the
    /// helpers of Codex do in conversations of their own.
    pub fn doing(mut self, take: impl Fn(&str, &str, Deed) + Send + 'static) -> Self {
        self.teller.doing(take);
        self
    }

    /// From now on `may` hears, for the window and the place that it is given, what Codex says
    /// of the login: before a conversation is opened, also at each new start, after a change
    /// of the account, when the person presses „Видях, продължи с него“, and when a turn has
    /// failed because of the login. Until it says yes no conversation is opened and no turn is
    /// sent. It is called on a thread that may wait. It must not ask here about its own place.
    pub fn asking(
        mut self,
        may: impl Fn(&str, &str, Heard) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.may = Some(Arc::new(may));
        self
    }

    /// From now on the host keeps what the person chooses. `kept` gives it back when a place is
    /// opened, by its window and its name; `chosen` hears each new choice. A choice that Codex
    /// does not take is dropped, and that is told too. What `kept` gives is not looked at
    /// until the next turn is sent. Neither may ask here about its own place.
    pub fn choosing(
        mut self,
        kept: impl Fn(&str, &str) -> Choice + Send + Sync + 'static,
        chosen: impl Fn(&str, &str, &Choice) + Send + Sync + 'static,
    ) -> Self {
        self.keeper = Some(Keeper { kept: Arc::new(kept), chosen: Arc::new(chosen) });
        self
    }

    /// From now on each conversation is kept on the disk as it is shown: when a turn begins and
    /// ends, when a request begins to wait and when it no longer does, when the place, the
    /// window or the program is closed, and at [`Talks::keep`]. `folders` says where, for a
    /// window and a place, or nothing when it is not to be kept. It is asked after the function
    /// that says what is opened, and may not ask here about its own place.
    pub fn keeping(
        mut self,
        folders: impl Fn(&str, &str) -> Option<Keep> + Send + Sync + 'static,
    ) -> Self {
        self.folders = Some(Arc::new(folders));
        self
    }

    /// From now on `around` is called just before each start of a server for a conversation, with
    /// the place and the first arguments of this very start, and may change the variables. What it
    /// gives is called just after the start, and gives what is dropped when that server has ended, in whatever way; one that ends slowly can
    /// be dropped after the next start of the same place. Not for the server that only reads the
    /// list of earlier conversations. Both are called on a thread that may wait, and must not ask
    /// here about their own place.
    pub fn around(
        mut self,
        around: impl Fn(&str, &[OsString], &mut Vec<(OsString, OsString)>) -> After
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.around = Some(Arc::new(around));
        self
    }

    /// From now on `uses` hears what each conversation has used, with its place: when a turn has ended
    /// and when it is closed, also after its panel is gone. It is called while the conversation is held,
    /// so it may only hand the word on.
    pub fn counting(mut self, uses: impl Fn(&str, Says) + Send + Sync + 'static) -> Self {
        self.uses = Some(Arc::new(uses));
        self
    }

    /// From now on the answers of the person about what a project has set for Codex are kept in this file.
    /// Without it they are asked for once in each start of the program.
    pub fn trusting(mut self, file: PathBuf) -> Self {
        self.answers = Arc::new(Answers::at(file));
        self
    }

    /// From now on it is kept in this file that the person has let in a Codex that was not tried. Beside it
    /// Codex writes its description, in a folder that is gone afterwards: not below the folder for temporary
    /// files. Without it they are asked once in each start of the program.
    pub fn letting_in(mut self, file: PathBuf) -> Self {
        self.untried = Arc::new(Untried::at(file));
        self
    }

    /// The conversation of this place, for a panel that is on the page. If there is none yet,
    /// `what` is started. `panel` gets everything first and then what changes, and says
    /// whether anybody still listens. Returns the number for [`Talks::leave`].
    pub fn open(
        &self,
        owner: &str,
        place: &str,
        what: impl FnOnce() -> Option<What>,
        panel: impl Fn(Update) -> bool + Send + 'static,
    ) -> Result<u32, String> {
        self.open_as(owner, place, Opening::default(), what, panel)
    }

    /// As [`Talks::open`]. `how` is looked at only when there is no conversation here yet.
    pub fn open_as(
        &self,
        owner: &str,
        place: &str,
        how: Opening,
        what: impl FnOnce() -> Option<What>,
        panel: impl Fn(Update) -> bool + Send + 'static,
    ) -> Result<u32, String> {
        let find = || {
            let what = what()?;
            let same = what.clone();
            Some((what, Box::new(move || Some(same.clone())) as Find))
        };
        self.seat(owner, place, how, find, panel)
    }

    /// As [`Talks::open_as`], for a program that can be missing. A `what` whose program is not a
    /// file, or is an empty path, starts nothing: what was kept is shown, [`Top::missing`] says
    /// it, and `what` is asked again when the panel comes back to the page and at each
    /// [`Talks::start`], until the program is there. It may not ask here about its own place.
    pub fn open_where(
        &self,
        owner: &str,
        place: &str,
        how: Opening,
        what: impl Fn() -> Option<What> + Send + Sync + 'static,
        panel: impl Fn(Update) -> bool + Send + 'static,
    ) -> Result<u32, String> {
        self.seat(owner, place, how, || Some((what()?, Box::new(what) as Find)), panel)
    }

    fn seat(
        &self,
        owner: &str,
        place: &str,
        how: Opening,
        find: impl FnOnce() -> Option<(What, Find)>,
        panel: impl Fn(Update) -> bool + Send + 'static,
    ) -> Result<u32, String> {
        let mut open = lock(&self.open);
        let key = (owner.to_owned(), place.to_owned());
        let talk = match open.get(&key) {
            Some(talk) => {
                // The page that looked at the list can be gone without a word.
                talk.past_over();
                if talk.lock().top.missing {
                    talk.look();
                }
                Arc::clone(talk)
            }
            None => {
                let (what, find) =
                    find().ok_or(text("Това не е в списъка.", "This is not in the list."))?;
                let there = is_there(&what);
                let teller = self.teller.to().map(|to| (owner.into(), place.into(), to));
                let choice = self.keeper.as_ref().map(|k| (k.kept)(owner, place));
                let choice = choice.unwrap_or_default();
                let top = Top { choice, missing: !there, ..Top::default() };
                let hosted = self.may.is_some();
                let project = what.project.clone();
                let uses = self.uses.clone().map(|uses| (place.into(), uses));
                let mut inner = Inner { teller, hosted, top, project, uses, ..Inner::default() };
                let record = match self.keep_of(owner, place).filter(|_| how.keep) {
                    Some(keep) => match Record::of(keep, place, FORM) {
                        Ok(record) => Some(record),
                        Err(error) => {
                            inner.top.unkept = Some(say!(
                                "Разговорът не се пази. {error}",
                                "The conversation is not being kept. {error}"
                            ));
                            None
                        }
                    },
                    None => None,
                };
                let chosen = self.keeper.clone().map(|keeper| {
                    let (owner, place) = key.clone();
                    let tell = move |choice: &Choice| (keeper.chosen)(&owner, &place, choice);
                    Box::new(tell) as Tell
                });
                let judge = self.may.clone().map(|may| Judge {
                    window: owner.into(),
                    place: place.into(),
                    may,
                });
                let around = self.around.clone().map(|around| (place.into(), around));
                let me = self.me.clone();
                let talk = Arc::new_cyclic(|this| Talk {
                    inner: Mutex::new(inner),
                    what: Mutex::new(Arc::new(what)),
                    find,
                    me,
                    judge,
                    answers: Arc::clone(&self.answers),
                    untried: Arc::clone(&self.untried),
                    around,
                    chosen,
                    record,
                    reader: Mutex::default(),
                    starts_reader: Mutex::default(),
                    leaving: Mutex::default(),
                    looks: Mutex::default(),
                    this: this.clone(),
                });
                talk.line_of_before();
                talk.queue_of_before();
                if how.waits || !there || talk.is_brought() {
                    talk.rest(&mut talk.lock());
                } else {
                    talk.start(false)?;
                }
                open.insert(key, Arc::clone(&talk));
                talk
            }
        };
        drop(open);
        // Every time: the panel before this one can have left before it was told, and a page that is
        // loaded again knows nothing. Whoever writes it is waited for, so not under the other lock.
        let typed = talk.record.as_ref().and_then(Record::line);
        let mut inner = talk.lock();
        inner.flush();
        panel(Update {
            whole: true,
            top: Some(inner.shown()),
            entries: inner.sheet.whole(),
            added: vec![],
            typed,
        });
        let number = self.panels.fetch_add(1, Ordering::Relaxed) + 1;
        inner.panel = Some((number, Box::new(panel)));
        Ok(number)
    }

    /// What became of the message that was sent with this name ([`Letter::mark`], or that of a message for
    /// the queue): how its own turn ended, its last answer and the files that it wrote. One that is off
    /// the queue and waits for Codex to be opened again still waits. Nothing when it is not in the
    /// conversation. A place that is not open is read from the disk. The answer goes to whoever asked
    /// and nowhere else.
    pub fn outcome(&self, owner: &str, place: &str, mark: &str) -> Result<Option<Outcome>, String> {
        if let Ok(talk) = self.get(owner, place) {
            let inner = talk.lock();
            let going = inner.top.turn.is_some();
            let here = desk_talk::outcome(inner.sheet.entries(), going, mark);
            return Ok(here.or_else(|| inner.queue.outcome(mark)));
        }
        let Some(keep) = self.keep_of(owner, place) else { return Ok(None) };
        let read = Files::of(&keep.folder, place, FORM).and_then(|files| files.look());
        let kept: Option<Kept> = read.map_err(|e| {
            say!(
                "Запазеният разговор не може да бъде прочетен. {e}",
                "The kept conversation cannot be read. {e}"
            )
        })?;
        Ok(kept.and_then(|kept| desk_talk::outcome(&kept.entries, false, mark)))
    }

    fn keep_of(&self, owner: &str, place: &str) -> Option<Keep> {
        self.folders.as_ref().and_then(|folders| folders(owner, place))
    }

    /// Keeps every conversation of this window as it is now. Returns the places that could not
    /// be written.
    pub fn keep(&self, owner: &str) -> Vec<String> {
        let open = lock(&self.open);
        let mine = open.iter().filter(|((o, _), _)| o == owner);
        let mine: Vec<_> = mine.map(|((_, p), talk)| (p.clone(), Arc::clone(talk))).collect();
        drop(open);
        let mut lost: Vec<_> =
            mine.into_iter().filter(|(_, talk)| !talk.keep(false)).map(|(p, _)| p).collect();
        lost.sort();
        lost
    }

    /// Keeps what is typed in this place and not sent; every panel is given it with its first
    /// [`Update`], also after the closing. An empty one is forgotten.
    pub fn typed(&self, owner: &str, place: &str, line: Line) -> Result<(), String> {
        self.get(owner, place)?.typed(line)
    }

    /// As [`Talks::typed`], after what was taken with [`Talks::unqueue`] went into this line, was
    /// sent, or was left. Until then the disk has that message, so that a sudden end does not lose
    /// it: at the next opening it is on the queue again, and [`Top::queued`] says that it may have
    /// been sent.
    pub fn moved(&self, owner: &str, place: &str, line: Line) -> Result<(), String> {
        self.get(owner, place)?.moved(line)
    }

    /// Removes what is kept of this place. One that is still open is written again when
    /// something changes in it: close it first.
    pub fn forget(&self, owner: &str, place: &str) -> Result<(), String> {
        let gone = |e: KeptError| {
            say!(
                "Запазеният разговор не е премахнат. {e}",
                "The kept conversation has not been removed. {e}"
            )
        };
        let talk = self.get(owner, place).ok();
        if let Some(record) = talk.as_ref().and_then(|talk| talk.record.as_ref()) {
            return record.remove().map_err(gone);
        }
        let Some(keep) = self.keep_of(owner, place) else { return Ok(()) };
        Files::of(&keep.folder, place, FORM).map_err(|e| e.to_string())?.remove().map_err(gone)
    }

    /// The panel leaves the page. The conversation goes on.
    pub fn leave(&self, owner: &str, place: &str, panel: u32) {
        if let Ok(talk) = self.get(owner, place) {
            let mut inner = talk.lock();
            if inner.panel.as_ref().is_some_and(|(number, _)| *number == panel) {
                inner.panel = None;
            }
        }
    }

    /// Starts a server again after its end, and returns to the conversation if something was
    /// written in it. `fresh` begins a new one instead.
    pub fn start(&self, owner: &str, place: &str, fresh: bool) -> Result<(), String> {
        self.get(owner, place)?.start(fresh)
    }

    /// Returns when Codex has taken it. What became of it is in the conversation.
    pub fn say(&self, owner: &str, place: &str, text: &str) -> Result<(), String> {
        self.say_with(owner, place, Letter { text: text.into(), ..Letter::default() })
    }

    /// As [`Talks::say`], with pictures and with skills from the list of [`Talks::skills`].
    pub fn say_with(&self, owner: &str, place: &str, letter: Letter) -> Result<(), String> {
        self.get(owner, place)?.say(letter)
    }

    /// Adds a message to the turn that goes on. An error says in words for the person why it
    /// was not added; when no answer came, the conversation says that nobody knows.
    pub fn add(&self, owner: &str, place: &str, letter: Letter) -> Result<(), String> {
        self.get(owner, place)?.add(letter)
    }

    /// Keeps a message for the end of the turn that goes on: one at a time. It goes by itself when
    /// that turn ends well and nothing waits for the person, and never otherwise: then
    /// [`Top::queued`] says why it stays, until [`Talks::unqueue`]. It is kept with the
    /// conversation, and does not go by itself after the closing. An error says why it was not
    /// taken.
    pub fn queue(&self, owner: &str, place: &str, message: Later) -> Result<(), String> {
        self.get(owner, place)?.queue(message)
    }

    /// Takes that message off and gives it back. After the closing its pictures are not in it. When
    /// it stands somewhere else, [`Talks::moved`] says so.
    pub fn unqueue(&self, owner: &str, place: &str) -> Result<Later, String> {
        self.get(owner, place)?.unqueue()
    }

    /// Files of the project whose path has these letters, for the names in a [`Letter`].
    pub fn find_files(&self, owner: &str, place: &str, letters: &str) -> Result<Search, String> {
        self.get(owner, place)?.find_files(letters)
    }

    /// A file that the window points at, by its path in the folder of the project or by its whole
    /// one, for the names in a [`Letter`]. What [`Talks::find_files`] leaves out is refused in
    /// words; what Git ignores is not looked at. Codex is not asked.
    pub fn name_file(&self, owner: &str, place: &str, path: &str) -> Result<Found, String> {
        let talk = self.get(owner, place)?;
        let (found, _) = files::pointed(&talk.what().project, path)?;
        Ok(found)
    }

    /// The same for a picture that goes into a [`Letter`]: its bytes, as they are on the disk.
    pub fn project_picture(
        &self,
        owner: &str,
        place: &str,
        path: &str,
    ) -> Result<Vec<u8>, NotGiven> {
        self.get(owner, place).map_err(NotGiven::Words)?.picture(path)
    }

    /// The models that Codex offers for the account of this conversation. It is asked once for
    /// each start of its server.
    pub fn models(&self, owner: &str, place: &str) -> Result<Vec<Offer>, String> {
        self.get(owner, place)?.models()
    }

    /// The skills that Codex has for the folder of the project, asked once as the models are.
    pub fn skills(&self, owner: &str, place: &str) -> Result<Vec<Skill>, String> {
        self.get(owner, place)?.skills()
    }

    /// The model and the effort for the next turns, from the list of [`Talks::models`].
    pub fn choose(&self, owner: &str, place: &str, choice: Choice) -> Result<(), String> {
        self.get(owner, place)?.choose(choice)
    }

    /// Makes the conversation shorter for the model: Codex writes a summary and goes on from it.
    /// This is a turn of its own.
    pub fn compact(&self, owner: &str, place: &str) -> Result<(), String> {
        self.get(owner, place)?.compact()
    }

    /// What of the project can be reviewed now, by Git, and whether Codex can read it. Git only
    /// reads for it, and no model is asked. Not while a turn goes on.
    pub fn reviewable(&self, owner: &str, place: &str) -> Result<Reviewable, String> {
        self.get(owner, place)?.reviewable()
    }

    /// Asks Codex to review something that [`Talks::reviewable`] named last. This is a turn of its
    /// own, which counts as any other. An error says why nothing was begun.
    pub fn review(&self, owner: &str, place: &str, wanted: Wanted) -> Result<(), String> {
        self.get(owner, place)?.review(wanted)
    }

    pub fn decide(
        &self,
        owner: &str,
        place: &str,
        number: u32,
        decision: Decision,
    ) -> Result<(), String> {
        self.get(owner, place)?.decide(number, decision)
    }

    pub fn reply(
        &self,
        owner: &str,
        place: &str,
        number: u32,
        answers: &BTreeMap<String, String>,
    ) -> Result<(), String> {
        self.get(owner, place)?.reply(number, answers)
    }

    /// Who approves what Codex wants to do, from here on in this conversation: Codex is started again
    /// with the new rules and returns to it, and until it has answered nothing is sent. `sure`: the
    /// person has pressed a second time, without which [`Approves::All`] is refused.
    /// [`Approves::Person`] also while a turn goes on: it stops one in which everything is allowed, and
    /// waits for the end of one in which Codex decides. Nothing of it is kept.
    pub fn approves(
        &self,
        owner: &str,
        place: &str,
        to: Approves,
        sure: bool,
    ) -> Result<(), String> {
        self.get(owner, place)?.approves(to, sure)
    }

    /// The answer of the person to [`Top::asks_trust`]: with "yes" Codex uses what the project has set for
    /// it, with "no" it is started without it. `None` takes an earlier answer back, which is refused while a
    /// turn goes on: Codex is started again, and asks.
    pub fn trust(&self, owner: &str, place: &str, yes: Option<bool>) -> Result<(), String> {
        self.get(owner, place)?.trust(yes)
    }

    /// The person lets in the newer Codex of [`Problem::Untried`]: for every conversation, until the file of the
    /// program is another one.
    pub fn let_in(&self, owner: &str, place: &str) -> Result<(), String> {
        self.get(owner, place)?.let_in()
    }

    /// The person has seen who is logged in now, and work can go on.
    pub fn account_seen(&self, owner: &str, place: &str) -> Result<(), String> {
        self.get(owner, place)?.account_seen();
        Ok(())
    }

    /// Asks Codex to interrupt the turn.
    pub fn stop(&self, owner: &str, place: &str) -> Result<(), String> {
        self.get(owner, place)?.stop();
        Ok(())
    }

    /// Ends the server with everything it started. The conversation stays to be read.
    pub fn end(&self, owner: &str, place: &str) -> Result<(), String> {
        self.get(owner, place)?.end();
        Ok(())
    }

    /// Ends the server and forgets the conversation here. Codex keeps its own copy.
    pub fn close(&self, owner: &str, place: &str) {
        self.close_where(true, |(o, p)| o == owner && p == place);
    }

    /// For a window that is gone.
    pub fn close_of(&self, owner: &str) {
        self.close_where(false, |(o, _)| o == owner);
    }

    pub fn close_all(&self) {
        self.close_where(false, |_| true);
    }

    /// Those in which nothing was started yet are not among them.
    pub fn standing(&self, owner: &str) -> Vec<Standing> {
        let open = lock(&self.open);
        let mine = open.iter().filter(|((o, _), _)| o == owner);
        let of = |talk: &Arc<Talk>, place: &str| {
            let inner = talk.lock();
            (!inner.rests()).then(|| inner.standing(place))
        };
        let mut all: Vec<_> = mine.filter_map(|((_, place), talk)| of(talk, place)).collect();
        all.sort_by(|a, b| a.place.cmp(&b.place));
        all
    }

    /// What the first request or question that waits is about, in a short text, or nothing
    /// when none waits. A change of it is told to the one of [`Talks::telling`].
    pub fn asks(&self, owner: &str, place: &str) -> Option<String> {
        let talk = self.get(owner, place).ok()?;
        let inner = talk.lock();
        if inner.top.asks_trust.is_some() {
            let what = text("настройките на проекта за Codex", "the project's settings for Codex");
            return Some(what.into());
        }
        inner.sheet.first()?.1
    }

    /// The same whole, when it can be answered without opening the conversation: see [`Glance`].
    pub fn glance(&self, owner: &str, place: &str) -> Option<Glance> {
        self.get(owner, place).ok()?.lock().glance()
    }

    /// The person answered what [`Talks::glance`] gave. Nothing is answered when something else waits by
    /// now. A "yes" is for this once.
    pub fn decide_seen(
        &self,
        owner: &str,
        place: &str,
        seen: &Glance,
        allows: bool,
    ) -> Result<(), String> {
        self.get(owner, place)?.decide_seen(seen, allows)
    }

    /// How much of its limits the account has used, as this conversation knows it.
    pub fn limits(&self, owner: &str, place: &str) -> Option<Limits> {
        self.get(owner, place).ok()?.lock().top.limits.clone()
    }

    fn close_where(&self, told: bool, which: impl Fn(&Key) -> bool) {
        let mut open = lock(&self.open);
        let gone: Vec<_> = open.extract_if(|key, _| which(key)).collect();
        // While the list is locked, so that a new one in this place is told after it.
        for (_, talk) in &gone {
            talk.silence(told);
        }
        drop(open);
        for (_, talk) in &gone {
            talk.close();
        }
        // After all the servers: the disk may take its time.
        for (_, talk) in &gone {
            talk.keep(true);
        }
    }

    fn get(&self, owner: &str, place: &str) -> Result<Arc<Talk>, String> {
        let open = lock(&self.open);
        let found = open.get(&(owner.to_owned(), place.to_owned()));
        found.cloned().ok_or_else(|| {
            text("Този разговор вече е затворен.", "This conversation is already closed.").into()
        })
    }
}

impl Drop for Talks {
    fn drop(&mut self) {
        self.close_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rules(approvals: &str, sandbox: &str) -> Event {
        Event::Rules {
            conversation: "c".into(),
            reviewer: Some(Reviewer::Person),
            approvals: approvals.into(),
            sandbox: json!({ "type": sandbox }),
        }
    }

    #[test]
    fn a_notice_of_the_rules_does_not_lift_the_hold_of_the_account() {
        for hold in [Hold::AccountChecked, Hold::AccountChanged, Hold::AccountUnknown] {
            let open = Conversation {
                id: "c".into(),
                folder: PathBuf::new(),
                model: String::new(),
                effort: None,
                reviewer: Reviewer::Person,
                approvals: "on-request".into(),
                sandbox: json!({ "type": "readOnly" }),
                history: vec![],
            };
            let top =
                Top { conversation: Some(opened(open, None)), hold: Some(hold), ..Top::default() };
            let mut inner = Inner { top, ..Inner::default() };
            inner.take(rules("never", "dangerFullAccess"));
            assert!(inner.not_ours());
            assert_eq!(inner.top.hold, Some(hold));
            inner.take(rules("on-request", "readOnly"));
            assert!(!inner.not_ours());
            // Rules that have changed and cannot be read count as wider.
            inner.take(Event::Unknown(Unknown {
                request: None,
                method: RULES.into(),
                message: json!({ "method": RULES, "params": {} }),
            }));
            assert!(inner.not_ours());
            inner.take(rules("on-request", "readOnly"));
            assert_eq!(inner.top.hold, Some(hold));
        }
    }

    #[test]
    fn it_is_told_until_the_last_request_is_decided() {
        let review = |finished: bool, number: &str| Event::SelfReview {
            conversation: "c".into(),
            turn: "t".into(),
            finished,
            review: json!({ "reviewId": number, "review": { "status": "approved" } }),
        };
        let open = Conversation {
            id: "c".into(),
            folder: PathBuf::new(),
            model: String::new(),
            effort: None,
            reviewer: Reviewer::Codex,
            approvals: "on-request".into(),
            sandbox: json!({ "type": "readOnly" }),
            history: vec![],
        };
        let top = Top { conversation: Some(opened(open, None)), ..Top::default() };
        let mut inner =
            Inner { top, turn: Some("t".into()), chosen: Approves::Codex, ..Inner::default() };
        for (event, decides) in [
            (review(false, "1"), true),
            (review(false, "2"), true),
            (review(true, "1"), true),
            (review(true, "2"), false),
            (review(false, "3"), true),
        ] {
            inner.take(event);
            assert_eq!(inner.top.decides, decides);
        }
        // With a turn that was stopped no decision comes any more.
        inner.end_of_turn(None, LastTurn::Interrupted, None);
        assert!(!inner.top.decides);
        inner.take(review(false, "4"));
        assert!(!inner.top.decides, "after the turn");
    }
}
