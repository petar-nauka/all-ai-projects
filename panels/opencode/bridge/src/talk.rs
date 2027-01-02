//! The conversations that are open, each with an OpenCode of its own. They live here and not in the
//! page: a panel that leaves the page and comes back finds everything as it was, and a request waits
//! also while no panel is there. Nothing starts by itself here: every start is a press of the person,
//! since what is said after it is paid. Nothing here knows about Tauri.

use crate::allowed::Allowed;
use crate::files as looks;
use crate::kept::{FORM, Head, Kept, KeptError, body};
use crate::view::{
    About, Entry, Letter, Open, Own, Paid, Problem, Spent, Top, Update, Word, beside, for_person,
    is_script, line, merge, of_helper, request, status, step,
};
use desk_costs::{Otherwise, Says, Sum, Total, Uses};
use desk_opencode::{
    Before, CHECKED_VERSION, Count, Error, Event, Model, Open as How, OpenCode, Patience, Service,
    Start, Tool, TurnEnd, Works,
};
use desk_talk::drops::picture;
use desk_talk::kept::{Files, Keep, Record};
use desk_talk::{
    By, Earlier, Found, Glance, LastTurn, Line, NotGiven, Other, Outcome, Rests, Search, Sent,
    Server, Sheet, Turn, Waits, files,
};
use desk_words::{say, text};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::ops::Deref;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::thread;
use std::time::{Duration, Instant};

/// The shortest time between two pieces for the panel: at most 40 a second.
const PAUSE: Duration = Duration::from_millis(25);
/// How long the relay may take to say what a question that was broken off can have cost.
const LAST_COUNT: Duration = Duration::from_secs(1);
/// With one message.
const FILES: usize = 20;

/// Asked at each start, which goes on only with a key. The key is not held here.
pub type Key = Arc<dyn Fn() -> Option<Let> + Send + Sync>;

/// What one start gets.
pub struct Let {
    /// Nothing for a model that wants none. An empty one is not a key, and nothing starts with it.
    pub key: Option<String>,
    /// Dropped when this OpenCode is over: by it the host knows that something of it can still run.
    pub until_over: Box<dyn Send + Sync>,
}

/// Asked before each message, since each is paid. Says why it may not go.
pub type MaySend = Arc<dyn Fn() -> Result<(), String> + Send + Sync>;

/// What a name from the list stands for. That the person approves is not here: it is so, always.
#[derive(Clone)]
pub struct What {
    /// `opencode.exe` itself. An empty path when it is not on this computer.
    pub program: PathBuf,
    pub project: PathBuf,
    /// A folder in our own data, the same for all conversations with OpenCode.
    pub data: PathBuf,
    /// All that OpenCode and its commands see. Without a key and a login.
    pub variables: Vec<(OsString, OsString)>,
    pub to: Service,
    /// The model works on this computer, and costs nothing.
    pub here: bool,
    pub model: Model,
    /// The MCP servers that OpenCode may use: see `desk_opencode::Start`.
    pub servers: serde_json::Map<String, serde_json::Value>,
    /// The day of the price, as it is shown. Empty when the place itself says the price of now.
    pub priced: String,
    pub key: Key,
    /// Called around each start of OpenCode: see `desk_opencode::Before`.
    pub before: Option<Before>,
    /// `desk-opencode-search.exe`. Without it OpenCode does not search in the text of files.
    pub search: Option<PathBuf>,
    pub may_send: MaySend,
    pub answer: Patience,
    /// For a start. On a busy computer it takes 20 seconds: see `desk-opencode`.
    pub patience: Duration,
    /// The number of an earlier conversation to return to.
    pub conversation: Option<String>,
}

/// How a conversation stands, for a mark on a tab that is not in front.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Standing {
    pub place: String,
    /// How many requests wait for the person.
    pub waiting: usize,
    pub server: Server,
    pub turn: Option<Turn>,
    /// Something works after the turn, and can cost: a helper, or a command that stayed.
    pub after_turn: bool,
    /// Once something was said in it: the number for a return.
    pub conversation: Option<String>,
    pub last: Option<LastTurn>,
    pub spent: Spent,
}

/// That a conversation stands in another way than was told before, or asks something else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Told {
    /// The window that opened it, and the name of its place there.
    pub window: String,
    pub place: String,
    /// `None`: its place was closed.
    pub now: Option<Standing>,
    /// Why the last turn failed: `authentication_failed`, `billing_error`, `rate_limit` and
    /// `model_not_found`, as the service said it to the relay; `too_long` for an answer that reached
    /// its most; `server_ended` when OpenCode ended in the middle of it.
    pub why: Option<Word>,
}

/// How a place is opened. Nothing starts by itself in any of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Opening {
    /// Whether it is kept on the disk, where [`Talks::keeping`] says.
    pub keep: bool,
}

impl Default for Opening {
    fn default() -> Self {
        Self { keep: true }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Accept,
    /// And the same until the end of the session, when it is offered: see [`Allowed::of`].
    AcceptSession,
    Decline,
    /// No, and all of it ends.
    Cancel,
}

type Folders = Arc<dyn Fn(&str, &str) -> Option<Keep> + Send + Sync>;
type Find = Box<dyn Fn() -> Option<What> + Send + Sync>;
type Panel = Box<dyn Fn(Update) -> bool + Send>;
type First = (u32, Option<String>);
type AllTold = (Standing, Option<Word>, Option<First>);
/// When something happened that is kept at once: how much stands there, how many wait, the turn, the
/// last one, whether OpenCode has the conversation, and what it has cost or can still cost.
type Moment = (usize, usize, bool, Option<LastTurn>, bool, u64);

/// By which the parts of one thing find each other.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Item {
    /// OpenCode does not say where one text ends: a new one begins after everything else.
    Text(u32),
    Tool(String),
    Helper(String),
}

struct Asked {
    /// The number of the library.
    id: u64,
    tool: String,
    in_script: bool,
    session: Option<Allowed>,
    /// OpenCode said more of it than the library reads.
    unknown: bool,
}

/// First OpenCode ends, and then the host hears of it.
struct Runs {
    opencode: OpenCode,
    _until_over: Box<dyn Send + Sync>,
}

impl Deref for Runs {
    type Target = OpenCode;

    fn deref(&self) -> &OpenCode {
        &self.opencode
    }
}

#[derive(Default)]
struct Inner {
    project: PathBuf,
    top: Top,
    sheet: Sheet<Own, Item, Asked>,
    top_changed: bool,
    panel: Option<(u32, Panel)>,
    moment: Moment,
    to_keep: bool,
    cut: bool,

    opencode: Option<Arc<Runs>>,
    /// Counts the starts, so that a late word from an earlier one is not heard.
    run: u64,
    ending: bool,
    /// Something was said in this conversation, so OpenCode keeps it.
    written: bool,
    /// What the conversation had cost before this start.
    before: Spent,
    /// Questions on their way, and the most that they can cost.
    on_way: (u32, u64),
    /// Nobody waits for them any more, and each is counted as not known.
    over: bool,
    /// The text that comes now, and its number.
    said: String,
    piece: u32,
    tools: HashMap<String, Tool>,
    helpers: HashMap<String, Own>,
    /// The tools to which the person said no, and the requests that are being answered now.
    declined: HashSet<String>,
    answering: HashSet<u64>,
    /// The person said no in this turn, and OpenCode ends it by that.
    refused: bool,
    stopping: bool,
    turns: u32,
    began: Option<Instant>,
    /// How many questions the service had refused when the turn began, and what it said last.
    refusals: (u32, u32, Option<u32>),
    teller: Option<(String, String, Sender<Told>)>,
    told: Option<AllTold>,
    /// Who hears what is used, with its place, and what was told last.
    uses: Option<(String, Uses)>,
    used: Option<Spent>,
    /// Whether the conversation began in this start of OpenCode. `None`: nothing was started here.
    new: Option<bool>,
    /// By the price with which it was started. Without one the money is not known.
    priced: bool,
}

/// A poisoned lock only means that another thread panicked; what it holds is sound.
fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Inner {
    fn top(&mut self) -> &mut Top {
        self.top_changed = true;
        &mut self.top
    }

    /// The first that waits, whole, for an answer without opening the conversation. Nothing while an
    /// answer to it is on its way.
    fn glance(&self) -> Option<Glance> {
        let (number, asked, _) = self.sheet.asked().next()?;
        if self.opencode.is_none() || self.answering.contains(&asked.id) {
            return None;
        }
        let about = self.top.about.get(&number);
        self.sheet.glance(|asked, request| beside(request, about, asked.unknown))
    }

    fn standing(&self, place: &str) -> Standing {
        let open = self.top.conversation.as_ref();
        Standing {
            place: place.into(),
            waiting: self.sheet.waiting(),
            server: self.top.server.clone(),
            turn: self.top.turn,
            after_turn: self.top.turn.is_none() && self.works(),
            conversation: open.filter(|_| self.written).map(|open| open.id.clone()),
            last: self.top.last,
            spent: open.map(|open| open.spent).unwrap_or_default(),
        }
    }

    fn works(&self) -> bool {
        let works = self.top.works;
        works.asks + works.commands + works.helpers > 0
    }

    fn tell(&mut self) {
        // Of what was only opened to be read nothing is told.
        let Some((window, place, to)) = self.teller.as_ref().filter(|_| self.top.rests.is_none())
        else {
            return;
        };
        let now = (self.standing(place), self.top.why, self.sheet.first());
        if self.told.as_ref() != Some(&now) {
            let told = Told {
                window: window.clone(),
                place: place.clone(),
                now: Some(now.0.clone()),
                why: now.1,
            };
            // An error only means that nobody listens any more.
            let _ = to.send(told);
            self.told = Some(now);
        }
    }

    /// What the conversation has cost from its beginning. Between two turns, or `now`.
    fn tell_used(&mut self, now: bool) {
        let (Some((place, uses)), Some(open), Some(new)) =
            (&self.uses, &self.top.conversation, self.new)
        else {
            return;
        };
        let rests = self.top.rests.is_some() || self.opencode.is_none() && !now;
        let goes_on = self.top.turn.is_some() || self.on_way.0 > 0;
        let nothing = new && open.spent == Spent::default();
        if rests || (goes_on && !now) || nothing || self.used == Some(open.spent) {
            return;
        }
        // The first word after a return is of what was there before.
        let before = self.used.is_none() && !new;
        self.used = Some(open.spent);
        let Spent { cost, into, out, unknown, unknown_at_most } = open.spent;
        let sum = Sum {
            whole: Some(into),
            answered: Some(out),
            cost: self.priced.then_some(cost),
            unknown: Some(unknown.into()),
            most: self.priced.then_some(unknown_at_most),
            ..Sum::default()
        };
        // One counter for all models that the conversation has had.
        let all = vec![Total { counter: String::new(), model: open.model.clone(), sum }];
        let conversation = open.id.clone();
        uses(place, Says { conversation, new, before, all, otherwise: Otherwise::Undated });
    }

    /// Nothing is heard of OpenCode any more. What a question still on its way has cost nobody will
    /// know, and it is told so.
    fn last_count(&mut self) {
        self.over = true;
        let (asks, most) = std::mem::take(&mut self.on_way);
        if asks > 0
            && let Some(open) = &mut self.top().conversation
        {
            open.spent.unknown = open.spent.unknown.saturating_add(asks);
            open.spent.unknown_at_most = open.spent.unknown_at_most.saturating_add(most);
        }
        self.tell_used(true);
    }

    /// Gives the panel what has changed since the last time, and tells how it stands.
    fn flush(&mut self) {
        self.tell();
        self.tell_used(false);
        let spent = self.top.conversation.as_ref().map(|open| open.spent).unwrap_or_default();
        let now = (
            self.sheet.entries().len(),
            self.sheet.waiting(),
            self.top.turn.is_some(),
            self.top.last,
            self.written,
            spent.cost + spent.unknown_at_most + self.on_way.1,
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
            top: top.then(|| self.top.clone()),
            added: changed.added,
            entries: changed.entries,
        };
        if update != Update::default() && !panel(update) {
            self.panel = None;
        }
    }

    fn by(&self) -> By {
        By { model: self.top.paid.model.clone(), effort: None }
    }

    /// What comes next is no part of the text before it.
    fn text_over(&mut self) {
        if self.said.is_empty() {
            return;
        }
        let entry = Entry::Answer {
            text: for_person(&std::mem::take(&mut self.said)),
            finished: true,
            by: Some(self.by()),
        };
        self.sheet.item(Item::Text(self.piece), entry);
        self.piece += 1;
    }

    fn thinks(&mut self, now: bool) {
        if self.top.thinks != now {
            self.top().thinks = now;
        }
    }

    fn begins(&mut self) {
        if self.top.turn == Some(Turn::Asked) {
            self.top().turn = Some(Turn::Works);
        }
    }

    fn count(&mut self, count: &Count) {
        self.refusals.1 = count.refused;
        self.refusals.2 = count.last_refusal;
        if !self.over {
            self.on_way = (count.running, count.running_at_most);
        }
        let Some(had) = self.top.conversation.as_ref().map(|open| open.spent) else { return };
        let spent = self.before.and(count).or_more(had);
        if had != spent
            && let Some(open) = &mut self.top().conversation
        {
            open.spent = spent;
        }
    }

    fn settled(&mut self, number: u32, how: Waits) {
        self.sheet.settled(number, how);
        self.top().about.remove(&number);
    }

    fn helper(&mut self, id: String, title: String, how: impl FnOnce(&mut Own)) {
        // Only its beginning parts two texts: it works beside the main one, which can be speaking.
        if !self.helpers.contains_key(&id) {
            self.text_over();
        }
        let empty = || Own::Helper {
            id: id.clone(),
            title: String::new(),
            state: "works".into(),
            why: String::new(),
            steps: vec![],
            text: String::new(),
        };
        let one = self.helpers.entry(id.clone()).or_insert_with(empty);
        if let Own::Helper { title: old, .. } = one
            && !title.is_empty()
        {
            *old = title;
        }
        how(one);
        let entry = Entry::Own(one.clone());
        self.sheet.item(Item::Helper(id), entry);
    }

    fn tool(&mut self, new: Tool) {
        let id = new.id.clone();
        let tool = self.tools.entry(id.clone()).or_default();
        let known = tool.input.is_some();
        merge(tool, new);
        let tool = tool.clone();
        let declined = self.declined.contains(&id);
        let Some((helper, title)) = tool.helper.clone() else {
            let Some(entry) = step(&tool, declined, &self.project) else { return };
            if !known {
                self.text_over();
            }
            return self.sheet.item(Item::Tool(id), entry);
        };
        // One line for each, when it is known what it is.
        if !known && let Some(line) = line(&tool) {
            self.helper(helper, title, |one| {
                if let Own::Helper { steps, .. } = one {
                    steps.push(line);
                }
            });
        }
    }

    fn take(&mut self, event: Event) {
        match event {
            Event::Text { text, helper: Some((id, title)) } => {
                self.helper(id, title, |one| {
                    if let Own::Helper { text: said, .. } = one {
                        said.push_str(&text);
                    }
                });
            }
            Event::Text { text, helper: None } => {
                self.begins();
                self.thinks(false);
                self.said.push_str(&text);
                let by = self.by();
                self.sheet.text(Item::Text(self.piece), &text, Some(&by));
            }
            Event::Thought(_) => {
                self.begins();
                self.thinks(true);
            }
            Event::Asked(text) => {
                self.text_over();
                self.sheet.push(Entry::Person {
                    text,
                    sent: Sent::Yes,
                    pictures: vec![],
                    skills: vec![],
                    files: vec![],
                    middle: false,
                    mark: None,
                });
            }
            Event::Tool(tool) => {
                self.begins();
                self.thinks(false);
                self.tool(tool);
            }
            Event::Permission(asked) => {
                self.begins();
                self.thinks(false);
                self.text_over();
                // The question can know less of the tool than what was told before it, and it can know more.
                let mut tool = self.tools.get(&asked.tool.id).cloned().unwrap_or_default();
                let unknown = !asked.unknown.is_empty();
                merge(&mut tool, asked.tool);
                let (_, About { session, .. }) = request(0, &tool, &self.project);
                // The same as what the person allowed until the end of the session: no card.
                if session.as_ref().is_some_and(|one| self.top.allowed.contains(one))
                    && let Some(opencode) = &self.opencode
                    && opencode.answer(asked.id, true).is_ok()
                {
                    return self.tool(tool);
                }
                let in_script = is_script(&tool);
                let of = Asked { id: asked.id, tool: tool.id.clone(), in_script, session, unknown };
                let (project, mut about) = (self.project.clone(), About::default());
                let number = self.sheet.wait(of, |number| {
                    let (entry, more) = request(number, &tool, &project);
                    about = more;
                    entry
                });
                self.top().about.insert(number, about);
            }
            Event::PermissionGone(id) => {
                let gone = |(_, asked, _): &(u32, &Asked, &Entry)| asked.id == id;
                let number = self.sheet.asked().find(gone).map(|(number, ..)| number);
                // One that is answered now is told by the one who answers.
                if let Some(number) = number.filter(|_| !self.answering.contains(&id)) {
                    self.settled(number, Waits::Gone);
                }
            }
            Event::Helper { id, title, state } => {
                let (now, said) = of_helper(state);
                self.helper(id, title, |one| {
                    if let Own::Helper { state, why, .. } = one {
                        (*state, *why) = (now.into(), said);
                    }
                });
            }
            Event::TurnEnded(end) => self.turn_ended(end),
            Event::Works(works) => self.works_now(works),
            Event::Count(count) => self.count(&count),
            Event::Ended { last_words } => {
                self.all_over();
                // What waits is let go before: nothing answers any more.
                self.sheet.none_waits();
                self.last_count();
                self.opencode = None;
                let top = self.top();
                top.about.clear();
                top.allowed.clear();
                top.server = Server::Ended { code: None, asked: false, last_words };
            }
            // The library has ended all of it already, and told of the turn.
            Event::Managed(place) => self.held_back(Problem::Managed { place: place.into() }),
            Event::Strayed => self.held_back(Problem::Strayed),
            Event::Held(why) => {
                self.sheet.push(Entry::Own(why.into()));
            }
            Event::NoSearch => self.top().no_search = true,
            Event::Other(name) => {
                *self.top().unknown.entry(name).or_default() += 1;
            }
        }
    }

    /// Ended by the library because a lock would not have held, or did not.
    fn held_back(&mut self, why: Problem) {
        self.all_over();
        self.sheet.none_waits();
        self.last_count();
        self.opencode = None;
        let top = self.top();
        top.about.clear();
        top.allowed.clear();
        (top.sleeps, top.wakes) = (false, false);
        top.server = Server::Ended { code: None, asked: false, last_words: String::new() };
        top.problem = Some(why);
    }

    fn works_now(&mut self, works: Works) {
        let doing = works.into();
        if self.top.works != doing {
            self.top().works = doing;
        }
        if works.is_idle() && self.top.turn.is_none() {
            self.text_over();
            self.thinks(false);
        }
    }

    fn begin(&mut self) {
        self.turns += 1;
        self.began = Some(Instant::now());
        (self.refused, self.stopping) = (false, false);
        self.refusals.0 = self.refusals.1;
        self.text_over();
        let top = self.top();
        (top.turn, top.last, top.why) = (Some(Turn::Asked), None, None);
    }

    /// What the service said to the relay in this turn, if it refused something.
    fn refusal(&self) -> Option<Word> {
        let (before, now, last) = self.refusals;
        match last.filter(|_| now > before)? {
            401 | 403 => Some("authentication_failed"),
            402 => Some("billing_error"),
            404 => Some("model_not_found"),
            429 => Some("rate_limit"),
            _ => None,
        }
    }

    fn turn_ended(&mut self, end: TurnEnd) {
        self.text_over();
        self.thinks(false);
        let began = self.began.take();
        let (last, why) = match end {
            // With a stop the question to the model breaks off, and OpenCode can call that a failure.
            TurnEnd::Failed(_) if self.stopping => {
                self.sheet.interrupted(String::new());
                (LastTurn::Interrupted, None)
            }
            TurnEnd::Done => {
                if let Some(began) = began {
                    let took = u64::try_from(began.elapsed().as_millis()).unwrap_or(u64::MAX);
                    self.sheet.worked(&self.turns.to_string(), took);
                }
                (LastTurn::Done, None)
            }
            TurnEnd::Stopped => {
                let why = if self.refused && !self.stopping {
                    text(
                        "OpenCode спира хода след „Откажи“.",
                        "OpenCode ends the turn after “Deny”.",
                    )
                } else {
                    ""
                };
                self.sheet.interrupted(why.into());
                (LastTurn::Interrupted, None)
            }
            TurnEnd::TooLong => {
                self.sheet.failed(
                    text(
                        "Отговорът стигна най-дългото, което му е позволено.",
                        "The answer reached the greatest length that it may have.",
                    )
                    .into(),
                );
                (LastTurn::Failed, Some("too_long"))
            }
            // The program has ended, and says that next.
            TurnEnd::Failed(why) if why.is_empty() => {
                self.sheet.lost();
                (LastTurn::Lost, Some("server_ended"))
            }
            TurnEnd::Failed(why) => {
                self.sheet.failed(why);
                (LastTurn::Failed, self.refusal())
            }
        };
        let top = self.top();
        (top.turn, top.last, top.why) = (None, Some(last), why);
    }

    /// All that worked has ended with the program.
    fn all_over(&mut self) {
        self.text_over();
        self.thinks(false);
        let unknown = "endUnknown";
        let going: Vec<_> = self
            .tools
            .values_mut()
            .filter(|tool| tool.input.is_some() && status(tool, false) == "inProgress")
            .map(|tool| {
                tool.status = Some(unknown.into());
                tool.clone()
            })
            .collect();
        for tool in going.iter().filter(|tool| tool.helper.is_none()) {
            if let Some(entry) = step(tool, self.declined.contains(&tool.id), &self.project) {
                self.sheet.item(Item::Tool(tool.id.clone()), entry);
            }
        }
        let works = |own: &&Own| matches!(own, Own::Helper { state, .. } if state == "works");
        let ids: Vec<_> =
            self.helpers.iter().filter(|(_, own)| works(own)).map(|(id, _)| id.clone()).collect();
        for id in ids {
            self.helper(id, String::new(), |one| {
                if let Own::Helper { state, .. } = one {
                    *state = "stopped".into();
                }
            });
        }
        self.top().works = Default::default();
    }

    /// What is written of it now. Nothing for what OpenCode does not have, and for what is from before
    /// the closing: that is on the disk with its own time.
    fn to_write(&self, keep: &Keep) -> Option<String> {
        let open = self.top.conversation.as_ref().filter(|_| self.written)?;
        if self.top.earlier.is_some() || self.sheet.entries().is_empty() {
            return None;
        }
        // Should all of it end now, nobody would ever know what these have cost.
        let mut open = open.clone();
        open.spent.unknown = open.spent.unknown.saturating_add(self.on_way.0);
        open.spent.unknown_at_most = open.spent.unknown_at_most.saturating_add(self.on_way.1);
        let head = Head {
            account: keep.account.clone(),
            account_name: keep.account_name.clone(),
            who: None,
            open,
            fill: None,
            going: self.top.turn.is_some(),
            cut: self.cut,
        };
        Some(body(head, self.sheet.entries()))
    }
}

struct Talk {
    inner: Mutex<Inner>,
    /// What the host gave last. It is asked again at each start, and while the program is missing.
    what: Mutex<Arc<What>>,
    find: Find,
    /// Nothing when this place is not kept.
    record: Option<Record>,
    this: Weak<Talk>,
}

impl Talk {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        lock(&self.inner)
    }

    fn what(&self) -> Arc<What> {
        Arc::clone(&lock(&self.what))
    }

    /// Whether the program is there now. Not to be called while the conversation is locked.
    fn look(&self) -> bool {
        if !self.what().program.is_file() {
            self.ask_again();
        }
        self.is_there()
    }

    /// The model, the key and the program can be others by now.
    fn ask_again(&self) {
        if let Some(now) = (self.find)() {
            *lock(&self.what) = Arc::new(now);
        }
    }

    fn is_there(&self) -> bool {
        let there = self.what().program.is_file();
        let mut inner = self.lock();
        if inner.top.missing == there {
            inner.top().missing = !there;
            inner.flush();
        }
        there
    }

    /// Changes something for the start with this number, and tells the panel. Nothing when another
    /// start, or the end of the talk, came meanwhile.
    fn change<T>(&self, run: u64, how: impl FnOnce(&mut Inner) -> T) -> Option<T> {
        let mut inner = self.lock();
        if inner.run != run {
            return None;
        }
        let answer = how(&mut inner);
        inner.flush();
        if std::mem::take(&mut inner.to_keep)
            && self.record.is_some()
            && let Some(talk) = self.this.upgrade()
        {
            // Away from the thread that listens: the disk may take its time.
            thread::spawn(move || talk.keep(false));
        }
        Some(answer)
    }

    /// Writes the conversation as it is shown, if that is not on the disk already. `over`: for the
    /// last time. `false`: it could not be written.
    fn keep(&self, over: bool) -> bool {
        let Some(record) = &self.record else { return true };
        let Some(written) = record.write(over, |keep| self.lock().to_write(keep)) else {
            return true;
        };
        let why = written.err().map(|e| {
            say!("Разговорът не е запазен. {e}", "The conversation has not been saved. {e}")
        });
        let good = why.is_none();
        let mut inner = self.lock();
        if inner.top.unkept != why {
            inner.top().unkept = why;
            inner.flush();
        }
        good
    }

    fn typed(&self, line: Line) -> Result<(), String> {
        let Some(record) = &self.record else { return Ok(()) };
        record.write_line(line).map_err(|e| {
            say!(
                "Написаното в полето не е запазено. {e}",
                "What is written in the field has not been saved. {e}"
            )
        })
    }

    /// Shows what was kept. It is always so at first.
    fn rest(&self) {
        let what = self.what();
        let given = what.conversation.as_ref();
        let mut unread = None;
        if let Some(Err(error)) = self.record.as_ref().map(Record::read_line) {
            unread = Some(not_read(text("Недописаният ред", "The unfinished line"), &error));
        }
        let kept: Result<Option<Kept>, _> =
            self.record.as_ref().map_or(Ok(None), |record| record.read());
        let mut inner = self.lock();
        match kept {
            // The host can know of a later conversation than the one that was kept.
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
                    inner.before = kept.head.open.spent;
                    inner.top.conversation = Some(kept.head.open);
                    inner.written = true;
                }
                inner.sheet.restore(kept.entries);
                inner.cut = cut;
            }
            Ok(_) => {}
            Err(error) => {
                unread =
                    Some(not_read(text("Запазеният разговор", "The kept conversation"), &error));
            }
        }
        inner.top.unread = unread;
        let returns = inner.top.conversation.is_some() || given.is_some();
        inner.top.rests = Some(if returns { Rests::Returns } else { Rests::New });
        inner.top.server = Server::Ended { code: None, asked: true, last_words: String::new() };
    }

    /// Starts OpenCode, on a thread of its own. `fresh` leaves the earlier conversation. Nothing is
    /// asked of the model before the first message.
    fn start(self: &Arc<Self>, fresh: bool) -> Result<(), String> {
        let runs = |inner: &Inner| {
            inner.run > 0 && !matches!(inner.top.server, Server::Failed | Server::Ended { .. })
        };
        if !runs(&self.lock()) {
            self.ask_again();
        }
        let (there, what) = (self.is_there(), self.what());
        let mut inner = self.lock();
        if runs(&inner) {
            return Err(text("OpenCode вече е пуснат.", "OpenCode is already running.").into());
        }
        if !there {
            return Err(text(
                "OpenCode не е намерен на този компютър. Нищо не е пуснато.",
                "OpenCode was not found on this computer. Nothing was started.",
            )
            .into());
        }
        let open = inner.top.conversation.take().filter(|_| !fresh && inner.written);
        let earlier = match &open {
            _ if fresh => None,
            Some(open) => Some(open.id.clone()),
            None => what.conversation.clone(),
        };
        inner.run += 1;
        (inner.ending, inner.stopping) = (false, false);
        inner.opencode = None;
        inner.before = open.as_ref().map(|open| open.spent).unwrap_or_default();
        inner.refusals = (0, 0, None);
        (inner.on_way, inner.over) = ((0, 0), false);
        inner.text_over();
        inner.piece += 1;
        inner.sheet.forget_keys();
        inner.tools.clear();
        inner.helpers.clear();
        inner.declined.clear();
        if fresh {
            inner.cut = false;
            inner.sheet.clear();
            // The panel is told apart, below.
            inner.sheet.take();
            inner.written = false;
        }
        let kept = inner.top.earlier.take();
        *inner.top() = Top {
            conversation: open,
            // It stays to be read until OpenCode has given the conversation back.
            earlier: kept.filter(|_| !fresh),
            paid: paid(&what),
            ..Top::default()
        };
        if let (true, Some((_, panel))) = (fresh, &inner.panel) {
            panel(Update { whole: true, ..Update::default() });
        }
        inner.flush();
        let (run, talk) = (inner.run, Arc::clone(self));
        drop(inner);
        thread::spawn(move || talk.run(run, earlier));
        Ok(())
    }

    fn run(self: Arc<Self>, run: u64, earlier: Option<String>) {
        let what = self.what();
        let fails = |problem| {
            self.change(run, |inner| {
                let top = inner.top();
                (top.server, top.problem) = (Server::Failed, Some(problem));
            });
        };
        let is_good = |given: &Let| given.key.as_ref().is_none_or(|key| !key.trim().is_empty());
        let given = (what.key)().filter(is_good);
        let Some(Let { key, until_over }) = given else { return fails(Problem::Key) };
        let how = earlier.clone().map_or(How::New, How::Again);
        let (opencode, events) = match OpenCode::open(begins(&what, key), &how) {
            Ok((opencode, events)) => {
                (Arc::new(Runs { opencode, _until_over: until_over }), events)
            }
            Err(error) => return fails(problem(error, earlier.is_some())),
        };
        // What was said earlier, all before this moment.
        let again: Vec<_> = events.try_iter().collect();
        let known = self.change(run, |inner| {
            inner.opencode = Some(Arc::clone(&opencode));
            // The same conversation as before: what it cost until now stays with it.
            let before = inner.top.conversation.take();
            let open = Open {
                id: opencode.conversation(),
                model: what.model.id.clone(),
                spent: inner.before,
                partly: before.map_or(earlier.is_some(), |before| before.partly),
            };
            (inner.used, inner.new) = (None, Some(earlier.is_none()));
            inner.priced = what.model.price.is_some();
            let top = inner.top();
            (top.server, top.conversation, top.earlier) = (Server::Alive, Some(open), None);
            top.no_search = again.contains(&Event::NoSearch);
            if earlier.is_some() {
                inner.given_back(again);
            }
        });
        if known.is_none() {
            // Closed while it was starting: dropped here, and with it all that it started.
            return;
        }
        drop(opencode);
        self.listen(run, &events);
    }

    fn listen(&self, run: u64, events: &Receiver<Event>) {
        while let Ok(first) = events.recv() {
            let all = std::iter::once(first).chain(events.try_iter());
            if self.change(run, |inner| all.for_each(|event| inner.take(event))).is_none() {
                return;
            }
            thread::sleep(PAUSE);
        }
    }

    fn say(&self, letter: Letter) -> Result<(), String> {
        let Letter { text: line, files, pictures, mark } = letter;
        if !pictures.is_empty() {
            return Err(text(
                "Тук OpenCode още не приема картини.",
                "OpenCode does not take pictures here yet.",
            )
            .into());
        }
        if line.trim().is_empty() {
            return Err(text("Няма какво да се изпрати.", "There is nothing to send.").into());
        }
        if files.len() > FILES {
            return Err(say!(
                "Файловете в едно съобщение са най-много {FILES}.",
                "One message can have at most {FILES} files."
            ));
        }
        let whole = files::whole(&self.what().project, &files)?;
        let told = files::with_paths(&line, &files, &whole).ok_or(text(
            "Имената на файловете не съвпадат с текста. Избери ги отново.",
            "The names of the files do not match the text. Choose them again.",
        ))?;
        (self.what().may_send)()?;
        let mut inner = self.lock();
        let run = inner.run;
        let opencode = inner.opencode.clone().filter(|_| !inner.ending).ok_or(text(
            "OpenCode не работи тук сега. Първо го пусни.",
            "OpenCode is not running here now. Start it first.",
        ))?;
        if inner.top.turn.is_some() {
            return Err(text(
                "Ходът още върви. Изпрати, когато свърши.",
                "The turn is still going on. Send it when it is over.",
            )
            .into());
        }
        let at = inner.sheet.push(Entry::Person {
            text: line,
            sent: Sent::Sending,
            pictures: vec![],
            skills: vec![],
            files: whole,
            middle: false,
            mark,
        });
        // A stop still goes on: what worked until now ends with it, and what begins here does not.
        let stops = inner.stopping && !inner.top.sleeps;
        if stops {
            inner.all_over();
            inner.top().sleeps = true;
        }
        inner.begin();
        inner.top.wakes = inner.top.sleeps;
        // From here on the page can stop it.
        let moment = opencode.moment();
        inner.flush();
        drop(inner);
        self.keep(false);

        // After a stop it starts OpenCode first, and that takes its time.
        let sent = opencode.send_said_at(moment, &told);
        let answer = self.change(run, |inner| {
            inner.top().wakes = false;
            let why = match sent {
                Ok(()) => {
                    inner.top().sleeps = false;
                    inner.written = true;
                    inner.sheet.change(at, |entry| entry.sent(Sent::Yes));
                    return Ok(());
                }
                Err(Error::Ended) if inner.stopping || stops => {
                    text("Спряно е, преди да тръгне.", "It was stopped before it was sent.").into()
                }
                Err(error) => {
                    if let Error::Managed(place) = error {
                        inner.held_back(Problem::Managed { place: place.into() });
                    }
                    said(&error)
                }
            };
            let refused = Sent::Refused { why: why.clone(), late: false };
            inner.sheet.change(at, |entry| entry.sent(refused));
            // The library says the end of a turn that had begun. This one had not.
            if inner.top.turn.is_some() {
                inner.began = None;
                let last = if inner.stopping { LastTurn::Interrupted } else { LastTurn::Failed };
                let top = inner.top();
                (top.turn, top.last) = (None, Some(last));
            }
            // With this the words go back into the line.
            Err(why)
        });
        answer.unwrap_or(Ok(()))
    }

    /// Ends all that works now, also what went on after the turn. The next message starts OpenCode
    /// again.
    fn stop(&self) {
        let mut inner = self.lock();
        let run = inner.run;
        let Some(opencode) = inner.opencode.clone() else { return };
        let turn = inner.top.turn.is_some();
        // The page can know a little less of what works than there is, so the library is asked.
        if !turn && !inner.works() && opencode.works().is_idle() {
            return;
        }
        inner.stopping = true;
        let turns = inner.turns;
        if turn {
            inner.top().turn = Some(Turn::Stops);
        }
        inner.flush();
        drop(inner);
        opencode.stop();
        self.change(run, |inner| {
            // Another message came meanwhile, and has said all this.
            if inner.turns != turns {
                return;
            }
            inner.all_over();
            if !turn {
                inner.sheet.push(Entry::Own(Own::StoppedRest));
            }
            inner.top().sleeps = true;
        });
    }

    /// For what the person read outside the conversation: only when exactly that still waits.
    fn decide_seen(&self, seen: &Glance, allows: bool) -> Result<(), String> {
        let inner = self.lock();
        let now = inner.glance().filter(|now| seen.is_still(now, allows));
        let now = now.filter(|now| !allows || now.may()).ok_or(desk_talk::other_by_now())?;
        let decision = if allows { Decision::Accept } else { Decision::Decline };
        self.decide_in(inner, now.number, decision)
    }

    fn decide(&self, number: u32, decision: Decision) -> Result<(), String> {
        self.decide_in(self.lock(), number, decision)
    }

    /// The request is marked as answered in the lock in which it was looked at, and OpenCode hears of it
    /// after that.
    fn decide_in(
        &self,
        mut inner: MutexGuard<'_, Inner>,
        number: u32,
        decision: Decision,
    ) -> Result<(), String> {
        let gone = text("OpenCode вече не чака това.", "OpenCode is no longer waiting for this.");
        let run = inner.run;
        let asked = inner.sheet.of(number).ok_or(gone)?;
        let (id, tool, in_script) = (asked.id, asked.tool.clone(), asked.in_script);
        let session = asked.session.clone().filter(|_| decision == Decision::AcceptSession);
        if decision == Decision::AcceptSession && session.is_none() {
            return Err(text(
                "Това не може да се разреши до края на сесията.",
                "This cannot be allowed until the end of the session.",
            )
            .into());
        }
        let opencode = inner.opencode.clone().ok_or(gone)?;
        if !inner.answering.insert(id) {
            return Err(gone.into());
        }
        let yes = matches!(decision, Decision::Accept | Decision::AcceptSession);
        if !yes {
            // Before it hears of it: its end can come at once. In a script only the step was refused.
            if !in_script {
                inner.declined.insert(tool);
                inner.refused = true;
            }
        }
        drop(inner);
        let answer = opencode.answer(id, yes);
        let how = match (&answer, decision) {
            (Err(_), _) => Waits::Gone,
            (_, Decision::Accept | Decision::AcceptSession) => Waits::Accepted,
            (_, Decision::Decline) => Waits::Declined,
            (_, Decision::Cancel) => Waits::Cancelled,
        };
        let yes_heard = answer.is_ok();
        self.change(run, |inner| {
            inner.answering.remove(&id);
            inner.settled(number, how);
            if let Some(one) = session.filter(|_| yes_heard) {
                let allowed = &mut inner.top().allowed;
                allowed.retain(|other| !other.is_again(&one));
                allowed.push(one);
            }
        });
        if decision == Decision::Cancel {
            self.stop();
        }
        answer.map_err(|_| gone.into())
    }

    /// From now on it asks for this again.
    fn take_back(&self, one: &Allowed) {
        let mut inner = self.lock();
        inner.top().allowed.retain(|other| other != one);
        inner.flush();
    }

    /// Ends OpenCode. The conversation stays to be read, and can go on later.
    fn end(&self) {
        let mut inner = self.lock();
        let run = inner.run;
        (inner.ending, inner.stopping) = (true, true);
        let Some(opencode) = inner.opencode.take() else {
            if inner.top.server == Server::Starting {
                // What still starts finds that it is not wanted, and ends.
                inner.run += 1;
                inner.top().server =
                    Server::Ended { code: None, asked: true, last_words: String::new() };
                inner.flush();
            }
            return;
        };
        inner.flush();
        drop(inner);
        let count = farewell(&opencode);
        self.change(run, |inner| {
            inner.count(&count);
            if inner.top.turn.is_some() {
                inner.turn_ended(TurnEnd::Stopped);
            }
            inner.all_over();
            inner.last_count();
            inner.sheet.none_waits();
            let top = inner.top();
            top.about.clear();
            top.allowed.clear();
            (top.sleeps, top.wakes) = (false, false);
            top.server = Server::Ended { code: None, asked: true, last_words: String::new() };
            // What it still says belongs to nobody.
            inner.run += 1;
        });
    }

    /// For good: nothing of it is heard any more.
    fn close(&self) {
        let mut inner = self.lock();
        inner.panel = None;
        let opencode = inner.opencode.take();
        inner.run += 1;
        drop(inner);
        let count = opencode.map(|opencode| farewell(&opencode));
        let mut inner = self.lock();
        if let Some(count) = count {
            inner.count(&count);
        }
        // Also when it had ended by itself: a count can have come after that.
        inner.last_count();
    }

    /// Nothing is told after this. `closed` tells that its place was closed.
    fn silence(&self, closed: bool) {
        let mut inner = self.lock();
        let told = inner.told.is_some();
        if let Some((window, place, to)) = inner.teller.take()
            && closed
            && told
        {
            let _ = to.send(Told { window, place, now: None, why: None });
        }
    }

    fn picture(&self, path: &str) -> Result<Vec<u8>, NotGiven> {
        let (_, real) = files::pointed(&self.what().project, path)
            .map_err(|why| NotGiven::Words(why.into()))?;
        // The place that was looked at is read, and not the link that led there.
        picture(&real).map_err(NotGiven::Taken)
    }
}

impl Inner {
    /// OpenCode has given back what was said. What stands here from before is better: it has the
    /// permissions, the times and the changes. Without it this is shown.
    fn given_back(&mut self, events: Vec<Event>) {
        let turns = events.iter().filter(|event| matches!(event, Event::Asked(_))).count();
        if self.sheet.entries().is_empty() {
            let said = |event: &Event| {
                matches!(
                    event,
                    Event::Asked(_) | Event::Text { .. } | Event::Tool(_) | Event::Helper { .. }
                )
            };
            events.into_iter().filter(said).for_each(|event| self.take(event));
            self.text_over();
        }
        self.written = true;
        self.sheet.push(Entry::Returned { turns });
    }
}

/// Stops it and waits a moment for the count of what was broken off, which only the relay knows.
fn farewell(opencode: &OpenCode) -> Count {
    opencode.stop();
    let begun = Instant::now();
    loop {
        let count = opencode.count();
        if count.running == 0 || begun.elapsed() > LAST_COUNT {
            return count;
        }
        thread::sleep(Duration::from_millis(10));
    }
}

fn paid(what: &What) -> Paid {
    Paid {
        model: what.model.id.clone(),
        service: what.to.name.clone(),
        here: what.here,
        price: what.model.price.map(|price| [price.input, price.output]),
        priced: what.priced.clone(),
    }
}

fn begins(what: &What, key: Option<String>) -> Start {
    Start {
        program: what.program.clone(),
        project: what.project.clone(),
        data: what.data.clone(),
        variables: what.variables.clone(),
        model: what.model.clone(),
        to: what.to.clone(),
        key,
        servers: what.servers.clone(),
        answer: what.answer,
        patience: what.patience,
        before: what.before.clone(),
        search: what.search.clone(),
    }
}

/// Something of an earlier time that cannot be shown. Of what is in it nothing is said.
fn not_read(what: &str, error: &KeptError) -> String {
    let aside = match error {
        KeptError::Damaged => text(
            " Преместен е настрани и няма да се показва.",
            " It has been moved aside and will not be shown.",
        ),
        _ => "",
    };
    say!("{what} не може да бъде прочетен. {error}{aside}", "{what} cannot be read. {error}{aside}")
}

fn said(error: &Error) -> String {
    match error {
        Error::NotThere(path) => {
            say!("Няма такова място: {}", "There is no such place: {}", path.display())
        }
        Error::Managed(place) => say!(
            "На този компютър има настройки на организация за OpenCode ({place}).",
            "There are settings of an organisation for OpenCode on this computer ({place})."
        ),
        Error::Version(found) => say!(
            "Това е друга версия на OpenCode: {}.",
            "This is another version of OpenCode: {}.",
            found.as_deref().unwrap_or("?")
        ),
        Error::Changed => text(
            "Изтегленият OpenCode е променен, затова нищо не е пуснато. Премахни го в „Други модели“ и го изтегли отново.",
            "The downloaded OpenCode was changed, so nothing was started. Remove it in “Other models” and download it again.",
        )
        .into(),
        Error::NoAnswer(_) => {
            text("OpenCode не отговори навреме.", "OpenCode did not answer in time.").into()
        }
        Error::Refused { message, .. } => {
            say!("OpenCode отказа: {message}", "OpenCode refused: {message}")
        }
        Error::Form(_) => text(
            "OpenCode отговори по начин, който програмата не разбира.",
            "OpenCode answered in a way that the app does not understand.",
        )
        .into(),
        Error::TurnGoesOn => text("Ходът още върви.", "The turn is still going on.").into(),
        Error::NotWaiting => {
            text("OpenCode вече не чака това.", "OpenCode is no longer waiting for this.").into()
        }
        Error::Mercurial(folder) => say!(
            "Тази папка е на Mercurial ({folder}). OpenCode пуска програма „hg“ от проекта, без да пита, затова тук не се отваря.",
            "This folder belongs to Mercurial ({folder}). OpenCode runs a program “hg” from the project without asking, so it is not opened here.",
            folder = folder.display().to_string().trim_start_matches(r"\\?\")
        ),
        Error::Ended => text("OpenCode спря.", "OpenCode has stopped.").into(),
        Error::Windows(why) => say!("Windows отказа: {why}", "Windows refused: {why}"),
    }
}

fn problem(error: Error, returns: bool) -> Problem {
    match error {
        Error::Version(found) => Problem::Version { found, checked: CHECKED_VERSION },
        Error::Managed(place) => Problem::Managed { place: place.into() },
        // Its own word about this conversation. What went wrong before that is no reason to leave it.
        Error::Refused { call: "session/load", message } if returns => {
            Problem::Return { why: message }
        }
        error => Problem::Other { why: said(&error) },
    }
}

type Place = (String, String);

pub struct Talks {
    open: Mutex<HashMap<Place, Arc<Talk>>>,
    teller: Option<Sender<Told>>,
    folders: Option<Folders>,
    uses: Option<Uses>,
    panels: AtomicU32,
}

impl Default for Talks {
    fn default() -> Self {
        Self::new()
    }
}

impl Talks {
    pub fn new() -> Self {
        Self {
            open: Mutex::default(),
            teller: None,
            folders: None,
            uses: None,
            panels: AtomicU32::new(0),
        }
    }

    /// As [`Talks::new`], and `take` gets every change of how a conversation stands, in the order in
    /// which they came and on a thread of its own, so it may ask here again. A place that is closed is
    /// told too; the end of a window or of the program is not.
    pub fn telling(take: impl Fn(Told) + Send + 'static) -> Self {
        let (teller, told) = channel();
        thread::spawn(move || told.into_iter().for_each(take));
        let mut talks = Self::new();
        talks.teller = Some(teller);
        talks
    }

    /// From now on each conversation is kept in the folder that `folders` gives for a window and a
    /// place, or not when it gives nothing. It may not ask here about its own place.
    pub fn keeping(
        mut self,
        folders: impl Fn(&str, &str) -> Option<Keep> + Send + Sync + 'static,
    ) -> Self {
        self.folders = Some(Arc::new(folders));
        self
    }

    /// From now on `uses` hears what each conversation has used, with its place: when a turn has ended
    /// and when it is closed, also after its panel is gone. It is called while the conversation is held,
    /// so it may only hand the word on.
    pub fn counting(mut self, uses: impl Fn(&str, Says) + Send + Sync + 'static) -> Self {
        self.uses = Some(Arc::new(uses));
        self
    }

    /// The conversation of this place, for a panel that is on the page. `panel` gets everything first
    /// and then what changes, and says whether anybody still listens. Nothing is started. A `what`
    /// whose program is not there is asked again when the panel comes back and at each start.
    /// Returns the number for [`Talks::leave`].
    pub fn open(
        &self,
        owner: &str,
        place: &str,
        how: Opening,
        what: impl Fn() -> Option<What> + Send + Sync + 'static,
        panel: impl Fn(Update) -> bool + Send + 'static,
    ) -> Result<u32, String> {
        let mut open = lock(&self.open);
        let key = (owner.to_owned(), place.to_owned());
        let talk = match open.get(&key) {
            Some(talk) => {
                if talk.lock().top.missing {
                    talk.look();
                }
                Arc::clone(talk)
            }
            None => {
                let first =
                    what().ok_or(text("Това не е в списъка.", "This is not in the list."))?;
                let there = first.program.is_file();
                let teller = self.teller.clone().map(|to| (owner.into(), place.into(), to));
                let mut top = Top { missing: !there, paid: paid(&first), ..Top::default() };
                let record = match self.keep_of(owner, place).filter(|_| how.keep) {
                    Some(keep) => match Record::of(keep, place, FORM) {
                        Ok(record) => Some(record),
                        Err(error) => {
                            top.unkept = Some(say!(
                                "Разговорът не се пази. {error}",
                                "The conversation is not being kept. {error}"
                            ));
                            None
                        }
                    },
                    None => None,
                };
                let project = first.project.clone();
                let uses = self.uses.clone().map(|uses| (place.into(), uses));
                let inner = Inner { teller, top, project, uses, ..Inner::default() };
                let talk = Arc::new_cyclic(|this| Talk {
                    inner: Mutex::new(inner),
                    what: Mutex::new(Arc::new(first)),
                    find: Box::new(what),
                    record,
                    this: this.clone(),
                });
                talk.rest();
                open.insert(key, Arc::clone(&talk));
                talk
            }
        };
        drop(open);
        // Every time: a page that is loaded again knows nothing. Not under the other lock: whoever
        // writes it is waited for.
        let typed = talk.record.as_ref().and_then(Record::line);
        let mut inner = talk.lock();
        inner.flush();
        panel(Update {
            whole: true,
            top: Some(inner.top.clone()),
            entries: inner.sheet.whole(),
            added: vec![],
            typed,
        });
        let number = self.panels.fetch_add(1, Ordering::Relaxed) + 1;
        inner.panel = Some((number, Box::new(panel)));
        Ok(number)
    }

    fn keep_of(&self, owner: &str, place: &str) -> Option<Keep> {
        self.folders.as_ref().and_then(|folders| folders(owner, place))
    }

    /// Keeps every conversation of this window as it is now. Returns the places that could not be
    /// written.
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

    /// Keeps what is typed in this place and not sent.
    pub fn typed(&self, owner: &str, place: &str, line: Line) -> Result<(), String> {
        self.get(owner, place)?.typed(line)
    }

    /// Removes what is kept of this place. One that is still open is written again when something
    /// changes in it: close it first.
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

    /// Starts OpenCode, and returns to the conversation if something was said in it. `fresh` begins a
    /// new one instead. Nothing is asked of the model yet.
    pub fn start(&self, owner: &str, place: &str, fresh: bool) -> Result<(), String> {
        self.get(owner, place)?.start(fresh)
    }

    /// Returns when OpenCode has taken it. After a stop it is started again first: up to 20 seconds.
    /// With an error the words are still those of the page.
    pub fn say(&self, owner: &str, place: &str, letter: Letter) -> Result<(), String> {
        self.get(owner, place)?.say(letter)
    }

    /// What became of the message that was sent with this name ([`Letter::mark`]): how its own turn
    /// ended, its last answer and the files that it wrote. Nothing when it is not in the conversation.
    /// A place that is not open is read from the disk.
    pub fn outcome(&self, owner: &str, place: &str, mark: &str) -> Result<Option<Outcome>, String> {
        if let Ok(talk) = self.get(owner, place) {
            let inner = talk.lock();
            let going = inner.top.turn.is_some();
            return Ok(desk_talk::outcome(inner.sheet.entries(), going, mark));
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

    pub fn decide(
        &self,
        owner: &str,
        place: &str,
        number: u32,
        decision: Decision,
    ) -> Result<(), String> {
        self.get(owner, place)?.decide(number, decision)
    }

    /// Takes back what was allowed until the end of the session.
    pub fn take_back(&self, owner: &str, place: &str, one: &Allowed) -> Result<(), String> {
        self.get(owner, place)?.take_back(one);
        Ok(())
    }

    /// Ends all that works now: the turn, the helpers and the commands.
    pub fn stop(&self, owner: &str, place: &str) -> Result<(), String> {
        self.get(owner, place)?.stop();
        Ok(())
    }

    pub fn end(&self, owner: &str, place: &str) -> Result<(), String> {
        self.get(owner, place)?.end();
        Ok(())
    }

    pub fn find_files(&self, owner: &str, place: &str, letters: &str) -> Result<Search, String> {
        Ok(looks::find(&self.get(owner, place)?.what().project, letters))
    }

    pub fn name_file(&self, owner: &str, place: &str, path: &str) -> Result<Found, String> {
        let project = self.get(owner, place)?.what().project.clone();
        files::pointed(&project, path).map(|(found, _)| found).map_err(Into::into)
    }

    pub fn project_picture(
        &self,
        owner: &str,
        place: &str,
        path: &str,
    ) -> Result<Vec<u8>, NotGiven> {
        self.get(owner, place).map_err(NotGiven::Words)?.picture(path)
    }

    /// Ends OpenCode, with everything that it started, and keeps the conversation for the last time.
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
            inner.top.rests.is_none().then(|| inner.standing(place))
        };
        let mut all: Vec<_> = mine.filter_map(|((_, place), talk)| of(talk, place)).collect();
        all.sort_by(|a, b| a.place.cmp(&b.place));
        all
    }

    /// What the first request that waits is about, in a short text, or nothing when none waits.
    pub fn asks(&self, owner: &str, place: &str) -> Option<String> {
        self.get(owner, place).ok()?.lock().sheet.first()?.1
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

    fn close_where(&self, told: bool, which: impl Fn(&Place) -> bool) {
        let mut open = lock(&self.open);
        let gone: Vec<_> = open.extract_if(|key, _| which(key)).collect();
        // While the list is locked, so that a new one in this place is told after it.
        for (_, talk) in &gone {
            talk.silence(told);
        }
        drop(open);
        // Side by side: each takes a moment to end.
        thread::scope(|all| {
            for (_, talk) in &gone {
                all.spawn(|| talk.close());
            }
        });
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

    #[test]
    fn a_count_that_comes_after_the_end_counts_nothing_twice() {
        let used = Arc::new(Mutex::new(vec![]));
        let to = Arc::clone(&used);
        let uses: Uses = Arc::new(move |_: &str, says: Says| lock(&to).push(says));
        let mut inner = Inner {
            uses: Some(("a".into(), uses)),
            new: Some(true),
            priced: true,
            ..Inner::default()
        };
        let (id, model) = ("one".into(), "made-up".into());
        let spent = Spent::default();
        inner.top.conversation = Some(Open { id, model, spent, partly: false });
        let running = |running: u32| Count {
            running,
            running_at_most: u64::from(running) * 10,
            ..Count::default()
        };
        inner.count(&running(2));
        inner.last_count();
        // One of them was let go meanwhile, and nobody hears of the other.
        inner.count(&Count { unknown: 1, unknown_at_most: 10, ..running(1) });
        inner.last_count();
        let sums: Vec<_> = lock(&used).iter().map(|says| says.all[0].sum).collect();
        assert_eq!(sums.len(), 1, "{sums:?}");
        assert_eq!((sums[0].unknown, sums[0].most), (Some(2), Some(20)));
    }
}
