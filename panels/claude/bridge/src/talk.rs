//! The conversations that are open, each with a Claude Code of its own. They live here and not in
//! the page: a panel that leaves the page and comes back finds everything as it was, and a
//! request waits also while no panel is there. Nothing here knows about Tauri, and nothing here
//! decides for the person: [`Talk::settle`] is the one place from which an answer to a request
//! goes out, and only what the person pressed comes to it.

use crate::around::{After, Around};
use crate::files as named;
use crate::inside::Inside;
use crate::kept::{FORM, Head, Kept, KeptError, With, body};
use crate::trust::Trusted;
use crate::view::{
    Choice, Did, EFFORTS, Entry, LIMIT, Open, Own, Problem, QUESTION, SERVER_ENDED, Top, Update,
    Who, answered, beside, cause, cause_with, command, commands, did, models, moves, questions,
    refuses_model, request, takes, wrote,
};
use desk_claude::{
    About, Answer, Block, Claude, Conversation, Decision, Denied, ENDED_BY_DESK, Error, Event,
    Limit, Message, Mode, Notice, Permission, RequestId, Speaker, Start, Tokens, TurnEnd, Usage,
    background_of, commands_of, mode_of,
};
use desk_costs::{Otherwise, Says, Sum, Total, Uses};
use desk_talk::kept::{Files, Keep, Record};
use desk_talk::{
    Act, By, Deed, Earlier, Found, Glance, Held, LastTurn, Line, Mark, Message as Later, Named,
    News, NotGiven, Other, Outcome, Picture, Queue, Ran, Rests, Search, Sent, Server, Sheet, Spot,
    Teller, Turn, Waits, above, drops, files, now as clock,
};
use desk_words::{say, text};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::hash::{BuildHasher, RandomState};
use std::os::windows::io::BorrowedHandle;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

/// The shortest time between two pieces for the panel: at most 40 a second.
const PAUSE: Duration = Duration::from_millis(25);
/// How long Claude Code may take to end by itself when it is asked to.
const POLITE: Duration = Duration::from_secs(5);
/// How long Claude Code may take to confirm who approves, until the panel says why nothing is sent. It
/// is still waited for after that: a start can be slow.
const CONFIRMED: Duration = Duration::from_secs(8);
/// How long a conversation that is handed over may take to end, with everything it started.
const GONE_BY: Duration = Duration::from_secs(20);
/// With a model of another service. DOCUMENTED: `env-vars`, read on 2026-12-30: while the commands do
/// not get the key, Claude Code itself goes back to the mode that asks.
fn only_person() -> &'static str {
    text(
        "„Claude сам“ го няма с модел на друга услуга: тук винаги разрешаваш ти.",
        "“Claude on its own” is not available with a model from another service: here you are always the one who allows.",
    )
}
/// The mode that only plans, by the name that Claude Code gives it. DOCUMENTED: `permission-modes`, read
/// on 2026-12-30.
const PLANS: &str = "plan";
/// In one message. With more than 20 in a conversation the page allows only smaller ones:
/// `errors`, "Image was too large".
const PICTURES: usize = 20;
const FILES: usize = 20;

/// What a name from the list stands for. Who approves is not here: only the person chooses that, with
/// [`Talks::approves`].
#[derive(Clone)]
pub struct What {
    /// The full path of the program. An empty one: it is not on this computer.
    pub program: PathBuf,
    /// What comes before the arguments of Claude Code. Usually nothing.
    pub first_arguments: Vec<OsString>,
    /// The folder of the project, in which Claude Code works.
    pub project: PathBuf,
    /// All the variables that it sees, with the one of the account.
    pub variables: Vec<(OsString, OsString)>,
    /// The number of the conversation, when the host has one: of a session that was in a terminal, or
    /// whose text is not kept. It wins over the one that is kept here: in a terminal another
    /// conversation can have begun.
    pub conversation: Option<String>,
    /// The name of the service whose model answers in place of Claude; `None` for a login. With one
    /// the person approves always, and no model of Claude is offered.
    pub service: Option<String>,
}

/// How a conversation stands, for a mark on a tab that is not in front.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Standing {
    pub place: String,
    /// How many requests and questions wait for the person, the one about the folder among them.
    pub waiting: usize,
    pub server: Server,
    pub turn: Option<Turn>,
    /// Once something was written in it: the number by which Claude Code finds it again.
    pub conversation: Option<String>,
    /// How the last turn ended, since the program was started. `None` while one goes on.
    pub last: Option<LastTurn>,
    /// It is in a terminal: see [`Talks::hand_over`].
    pub handed: bool,
    /// How much of what Claude started works in the background, also between the turns: an end of
    /// the program cuts it.
    pub background: usize,
    /// Who approves what Claude wants to do now.
    pub who: Who,
}

/// What the person writes to Claude.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Letter {
    pub text: String,
    pub pictures: Vec<Picture>,
    pub files: Vec<Named>,
    /// The person gives Claude also the text of another computer that stands above: see
    /// [`desk_talk::above`].
    pub above: bool,
    /// Its name for [`Talks::outcome`]. Claude does not get it.
    pub mark: Option<Mark>,
}

impl From<&str> for Letter {
    fn from(text: &str) -> Self {
        Self { text: text.into(), ..Self::default() }
    }
}

/// A [`Letter`] that was looked at and can go.
struct Ready {
    /// With the paths of the files in it.
    told: String,
    pictures: Vec<desk_claude::Picture>,
    entry: Entry,
}

/// It is for Claude Code itself, by its first letter.
fn is_command(text: &str) -> bool {
    text.trim_start().starts_with('/')
}

/// What a command of the person asks of Claude Code in this turn.
enum Wish {
    Model(String),
    Effort(String),
}

impl Wish {
    /// DOCUMENTED: `commands` and `headless`, read on 2026-12-29: `/model` and `/effort` take the name
    /// in this mode, and it holds for this conversation only.
    fn of(text: &str) -> Option<Self> {
        let name = |command: &str| {
            let name = text.trim().strip_prefix(command)?.trim();
            (!name.is_empty()).then(|| name.to_owned())
        };
        name("/model ").map(Self::Model).or_else(|| name("/effort ").map(Self::Effort))
    }
}

/// That a conversation stands in another way than was told before, or that Claude Code has said
/// something new of the limits, or may be asked about them now: see [`Talks::limits`] and
/// [`Talks::ask_limits`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Told {
    /// The window that opened it, and the name of its place there.
    pub window: String,
    pub place: String,
    /// `None`: its place was closed.
    pub now: Option<Standing>,
    /// Why the last turn failed, until the next one begins: a name that Claude Code gives and
    /// that is known here, `server_ended` when the program ended in the middle of it, or
    /// `unknown`. Never a word of the conversation.
    pub why: Option<&'static str>,
    /// What the first that waits for the person is.
    pub first: Option<First>,
}

/// The kinds of what waits for the person, for the words of a mark. What is asked is in
/// [`Talks::asks`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum First {
    /// Whether Claude Code may be started in the folder.
    Folder,
    /// To use a tool, by its name.
    Permission { tool: String },
    /// A question of Claude.
    Question,
    /// Of a kind that has no answer here.
    Strange,
}

/// How a place is opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Opening {
    /// Nothing starts by itself, also when nothing was kept.
    pub waits: bool,
    /// Whether it is kept on the disk, where [`Talks::keeping`] says.
    pub keep: bool,
}

impl Default for Opening {
    fn default() -> Self {
        Self { waits: false, keep: true }
    }
}

type Folders = Arc<dyn Fn(&str, &str) -> Option<Keep> + Send + Sync>;
type May = Arc<dyn Fn(&str, &str) -> bool + Send + Sync>;
type Pays = Arc<dyn Fn(&str, &str) -> Result<(), String> + Send + Sync>;
type Panel = Box<dyn Fn(Update) -> bool + Send>;
type Find = Box<dyn Fn() -> Option<What> + Send + Sync>;

/// By what an entry is found again: a text by its number here, a tool by the name that Claude
/// Code gave its use.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Key {
    Text(u64),
    Tool(String),
}

/// What waits for the person.
#[derive(Clone)]
enum Of {
    Permission {
        tool: String,
        tool_use: Option<String>,
    },
    /// With what Claude Code gave, which goes back with the answers.
    Question {
        input: Value,
    },
    /// Of a kind that has no answer here.
    Cannot,
}

#[derive(Clone)]
struct Asked {
    id: RequestId,
    of: Of,
}

/// A use of a tool that has no result yet.
struct Use {
    tool: String,
    input: Value,
    /// It stands in the conversation. A question stands there as a question.
    shown: bool,
    refused: bool,
    /// Claude Code did not let it be done, and asked nobody. In the conversation it stands as failed.
    blocked: bool,
    /// When it was first seen, in milliseconds since 1970, and whether a helper does it.
    began: u64,
    helper: bool,
}

impl Use {
    /// How it ended. `is_error` and `more` are of its result: `more` is what Claude Code says of it beside
    /// the text for Claude, and `alone` that it can be of no other result in the same line. DOCUMENTED:
    /// `agent-sdk/typescript`, "Bash" of the output types and "SDKUserMessage", read on 2026-12-31. The
    /// real program was not seen to send it: UNVERIFIED.
    fn ended(&self, is_error: bool, stopped: bool, more: &Value, alone: bool) -> Ran {
        let says =
            |name: &str| more.get(name).is_some_and(|value| !value.is_null() && *value != false);
        if self.refused || self.blocked {
            Ran::Refused
        } else if stopped && is_error {
            Ran::Interrupted
        } else if !is_error && self.input["run_in_background"] == true {
            Ran::Background
        } else if more.is_object() && !alone {
            // Of which of them it says something, or nothing, is not told.
            Ran::Unknown
        } else if says("interrupted") {
            Ran::Interrupted
        } else if says("backgroundTaskId") {
            Ran::Background
        } else if is_error {
            Ran::Failed
        } else {
            Ran::Good
        }
    }
}

/// What was told last: how it stands, why the last turn failed, and of the first that waits what it
/// is and what it asks. Then what the host asks for when it hears that something has changed: the
/// limits, the answer about them, and whether it may ask for one.
type Last = (
    Standing,
    Option<&'static str>,
    Option<First>,
    Option<String>,
    Vec<crate::view::Limit>,
    Option<Answered>,
    bool,
);
/// The answer to a question of the host about the limits, with its number.
type Answered = (u64, Option<Usage>);

#[derive(Default)]
struct Inner {
    top: Top,
    sheet: Sheet<Own, Key, Asked>,
    top_changed: bool,
    panel: Option<(u32, Panel)>,
    /// Counts the beginnings and the ends of turns, and what was kept last by them.
    steps: u64,
    moment: (u32, usize, u64),
    to_keep: bool,

    claude: Option<Arc<Claude>>,
    /// Counts the starts, so that a late word from an earlier program is not heard.
    run: u64,
    /// Nothing was started yet in this place.
    idle: bool,
    /// The end was asked for by the person.
    ending: bool,
    /// Something was sent in this conversation.
    written: bool,
    /// The message of the person that Claude Code has not reacted to yet.
    sent: Option<usize>,
    /// The texts that came in parts and not yet whole, and the one that grows.
    texts: Vec<(u64, String)>,
    grows: Option<u64>,
    last_text: u64,
    /// Something was said in this turn, so its end need not say it.
    said: bool,
    /// The name of the error that a message of this turn had.
    cause: Option<&'static str>,
    uses: HashMap<String, Use>,
    /// The stop was asked for by the person, and Claude Code took it.
    stop: bool,
    stopped: bool,
    /// When the turn began, and the same by the clock of the computer.
    begun: Option<Instant>,
    began: u64,
    /// The message that began the turn, when it was given a name.
    marked: Option<usize>,
    /// What was added in the middle of the turn: its number and its entry.
    middles: Vec<(String, usize)>,
    wish: Option<Wish>,
    /// Counts the times that Claude Code was asked who approves.
    asks_who: u64,
    /// It left „Claude сам“ in the turn that changes the model. That turn is let end first.
    left: Option<String>,
    /// It has named its mode since the start or the last change, or that it has not is said already.
    named: bool,
    /// The person chose to approve while another conversation is on the disk than the one here.
    person_there: bool,
    /// The commands that need a terminal, by the words of Claude Code.
    terminal: Vec<String>,
    /// It has answered the first request of this program.
    greeted: bool,
    /// The last answer about the limits, also of an earlier program here.
    usage: Option<Answered>,

    /// This program was started to go on with a conversation.
    resumed: bool,
    /// And Claude Code has not given it back yet.
    returns: bool,
    /// The line that says that it did, if there is one, and what stood above the conversation until
    /// then.
    returned: Option<(Option<usize>, Option<Earlier>)>,
    /// What was asked for before the question about the folder.
    fresh: bool,
    /// Something was written into a conversation from before the closing.
    touched: bool,

    queue: Queue,
    /// Taken from the queue at the end of a turn, and not sent yet. While Claude Code is asked who
    /// approves it waits here: see [`Inner::leaves`].
    due: Option<Later>,
    /// And it has waited there.
    parked: bool,
    /// Claude Code is being started again for who approves: nothing is sent to the one that ends.
    again: bool,
    /// The number of the last question who approves that nobody waits for yet.
    unwatched: Option<u64>,
    /// Why the conversation and the message on the queue are not on the disk.
    not_kept: [Option<String>; 2],

    teller: Option<(String, String, Sender<News<Told>>)>,
    told: Option<Last>,
    /// Who hears what is used, with its place.
    counts: Option<(String, Uses)>,
    /// The conversation began in this start of the program.
    new: bool,
}

impl Inner {
    fn top(&mut self) -> &mut Top {
        self.top_changed = true;
        &mut self.top
    }

    fn waiting(&self) -> usize {
        self.sheet.waiting() + usize::from(self.top.asks_trust.is_some())
    }

    fn handed(&self) -> bool {
        self.top.conversation.as_ref().is_some_and(|open| open.handed)
    }

    /// Claude Code has greeted, and nothing goes on or is about to. Only then is it asked for something
    /// that no person said: nothing states that it may be asked in the middle of a turn.
    fn quiet(&self) -> bool {
        self.greeted
            && self.top.server == Server::Alive
            && !self.ending
            && !self.turn_on()
            && self.waiting() == 0
            && self.top.asked_who.is_none()
            && !self.top.after_turn
            && self.due.is_none()
            && !self.queue.shown().is_some_and(|one| one.goes)
    }

    /// Nothing was started, and nobody is asked about it.
    fn rests(&self) -> bool {
        self.idle && self.top.asks_trust.is_none() && !self.handed()
    }

    fn standing(&self, place: &str) -> Standing {
        let open = self.top.conversation.as_ref().filter(|_| self.written);
        let mut server = self.top.server.clone();
        // They can hold a path. The panel shows them, and a host could write this down.
        if let Server::Ended { last_words, .. } = &mut server {
            last_words.clear();
        }
        Standing {
            place: place.into(),
            waiting: self.waiting(),
            server,
            turn: self.top.turn,
            conversation: open.map(|c| c.id.clone()),
            last: self.top.last,
            handed: self.handed(),
            background: self.top.background,
            // While Claude Code is asked for another one, nobody can say that it is the person.
            who: if self.top.asked_who.is_some() { Who::Claude } else { self.top.who },
        }
    }

    /// What the first that waits is about, in one line.
    fn asks(&self) -> Option<String> {
        if self.top.asks_trust.is_some() {
            return Some(
                text(
                    "Да се пусне ли Claude Code в папката на проекта?",
                    "Should Claude Code be started in the project folder?",
                )
                .into(),
            );
        }
        let (_, _, entry) = self.sheet.asked().next()?;
        entry.asks().or_else(|| match entry {
            Entry::Request(request) => Some(request.what.clone()),
            _ => Some(
                text(
                    "Въпрос, на който този прозорец не може да отговори",
                    "A question that this window cannot answer",
                )
                .into(),
            ),
        })
    }

    /// The first that waits, whole, for an answer without opening the conversation. Nothing when that
    /// one has to be answered here.
    fn glance(&self, project: &Path) -> Option<Glance> {
        if self.top.asks_trust.is_some() || self.stop || self.claude.is_none() {
            return None;
        }
        self.sheet.glance(|_, request| beside(request, project))
    }

    /// What the first that waits is.
    fn first(&self) -> Option<First> {
        if self.top.asks_trust.is_some() {
            return Some(First::Folder);
        }
        let (_, asked, _) = self.sheet.asked().next()?;
        Some(match &asked.of {
            Of::Permission { tool, .. } => First::Permission { tool: tool.clone() },
            Of::Question { .. } => First::Question,
            Of::Cannot => First::Strange,
        })
    }

    fn tell(&mut self) {
        // What was told once is taken back when it rests again.
        if self.teller.is_none() || (self.rests() && self.told.is_none()) {
            return;
        }
        let Some((window, place, to)) = &self.teller else { return };
        let limits = self.top.limits.clone();
        let (usage, quiet) = (self.usage.clone(), self.quiet());
        let now =
            (self.standing(place), self.top.why, self.first(), self.asks(), limits, usage, quiet);
        if self.told.as_ref() != Some(&now) {
            // An error only means that nobody listens any more.
            let (window, place) = (window.clone(), place.clone());
            let (standing, why, first) = (Some(now.0.clone()), now.1, now.2.clone());
            let _ = to.send(News::Stands(Told { window, place, now: standing, why, first }));
            self.told = Some(now);
        }
    }

    /// Gives the panel what has changed since the last time, and tells how it stands.
    fn flush(&mut self) {
        let waiting = self.waiting();
        if self.top.waiting != waiting {
            self.top().waiting = waiting;
        }
        let queued = self.queue.seen();
        if self.top.queued != queued {
            self.top().queued = queued;
        }
        self.tell();
        let now = (self.sheet.requests(), self.sheet.waiting(), self.steps);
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

    fn by(&self) -> Option<By> {
        let model = self.top.conversation.as_ref()?.model.clone()?;
        Some(By { model, effort: None })
    }

    fn turn_on(&self) -> bool {
        self.top.turn.is_some()
    }

    /// Claude Code reacts to the message, or begins something by itself.
    fn begins(&mut self) {
        if let Some(at) = self.sent.take() {
            self.sheet.change(at, |entry| entry.sent(Sent::Yes));
        }
        match self.top.turn {
            None => self.turn(Turn::Works),
            Some(Turn::Asked) => self.top().turn = Some(Turn::Works),
            Some(_) => {}
        }
    }

    /// A new turn.
    fn turn(&mut self, how: Turn) {
        self.steps += 1;
        (self.stop, self.stopped, self.said, self.cause) = (false, false, false, None);
        (self.begun, self.began, self.marked) = (Some(Instant::now()), clock(), None);
        let top = self.top();
        (top.turn, top.last, top.why) = (Some(how), None, None);
    }

    /// The turn is over in this way, and this is why.
    fn ends(&mut self, how: LastTurn, why: Option<&'static str>) {
        self.steps += 1;
        self.sent = None;
        self.wish = None;
        (self.stop, self.stopped) = (false, false);
        // One that was not read in this turn begins the next one: the page says so.
        let read = if how == LastTurn::Lost { Sent::Unsure } else { Sent::Yes };
        self.middles_are(&read);
        // What came in parts and never whole is all that there is of it.
        self.grows = None;
        for (key, text) in std::mem::take(&mut self.texts) {
            let by = self.by();
            self.sheet.item(Key::Text(key), Entry::Answer { text, finished: true, by });
        }
        let ran = if how == LastTurn::Interrupted { Ran::Interrupted } else { Ran::Unknown };
        let mut uses: Vec<_> = std::mem::take(&mut self.uses).into_iter().collect();
        uses.sort_by_key(|(_, one)| one.began);
        for (id, one) in uses {
            self.did(&one, ran, &Value::Null);
            if one.shown {
                self.show(id, &one, Did::Unknown);
            }
        }
        if why == Some(LIMIT)
            && let Some(at) = self.marked
        {
            self.sheet.change(at, Entry::at_limit);
        }
        let top = self.top();
        (top.turn, top.last, top.why) = (None, Some(how), why);
        // The only place where a message on the queue is let go: at every end of a turn. The queue
        // itself says no to all but a good one.
        if let Some(message) = self.queue.over(how, self.sheet.waiting() > 0) {
            self.due = Some(message);
        }
        // Here and not only when all that came is read: the next turn can have begun by then.
        self.takes_over();
    }

    /// The person chose to approve in the turn that is over now: Claude Code is asked for it. `true`:
    /// something works in the background, so it has to be started again instead.
    fn takes_over(&mut self) -> bool {
        let now = self.top.after_turn
            && self.top.server == Server::Alive
            && !self.ending
            && !self.turn_on()
            && self.waiting() == 0
            && self.top.asked_who.is_none()
            && self.top.problem.is_none();
        if !now {
            return false;
        }
        if self.top.background > 0 {
            return true;
        }
        // An error, or no program: it has ended, and with that the person approves.
        let asked = self.claude.as_ref().map(|claude| claude.set_mode(Who::Person.mode()));
        if let Some(Ok(_)) = asked {
            self.top().after_turn = false;
            self.unwatched = Some(self.asks_who(Who::Person));
        }
        false
    }

    /// What becomes of the message that the end of its turn has let go: it is sent, it waits until
    /// it is certain who approves, or it is on the queue again and waits for a press.
    fn leaves(&mut self) -> Option<Later> {
        self.due.as_ref()?;
        let top = &self.top;
        let changes = top.asked_who.is_some() || top.after_turn || self.again;
        let stands = !top.late && top.problem.is_none() && top.asks_trust.is_none();
        if changes && stands && top.server != Server::Failed {
            self.parked = true;
            return None;
        }
        let goes = stands && top.server == Server::Alive;
        // One that did not wait here is refused with its own words, where it is sent.
        if (std::mem::take(&mut self.parked) && !goes) || self.top.late {
            self.due = None;
            self.queue.back(not_certain().into());
        }
        self.due.take()
    }

    fn middles_are(&mut self, how: &Sent) {
        for (_, at) in std::mem::take(&mut self.middles) {
            self.sheet.change(at, |entry| entry.sent(how.clone()));
        }
    }

    /// Claude Code gave the conversation back.
    fn comes_back(&mut self) {
        if !std::mem::take(&mut self.returns) {
            return;
        }
        let earlier = self.top().earlier.take();
        let all = self.sheet.entries();
        let begins = |e: &&Entry| matches!(e, Entry::Person { middle: false, sent: Sent::Yes, .. });
        // What stands above such a line can be of another conversation.
        let apart = |e: &Entry| matches!(e, Entry::Own(Own::Unseen { .. }) | Entry::Brought { .. });
        let unseen = all.iter().rposition(apart);
        let turns = all[unseen.map_or(0, |at| at + 1)..].iter().filter(begins).count();
        let nothing = all.is_empty();
        if earlier.as_ref().is_some_and(|earlier| earlier.brought) {
            self.goes_on_below(true);
        }
        let line = match unseen {
            // It says it already.
            Some(_) if turns == 0 => None,
            None if nothing => Some(Entry::Own(Own::Unseen { other: false })),
            _ => Some(Entry::Returned { turns }),
        };
        let at = line.map(|line| self.sheet.push(line));
        self.returned = Some((at, earlier));
        // It is kept as it stands now.
        self.steps += 1;
    }

    /// The text that came from another computer stays above, and Claude Code goes on below it: with
    /// its own conversation, or with a new one.
    fn goes_on_below(&mut self, knows: bool) {
        let all = self.sheet.entries();
        if let Some(at) = above::line(all) {
            // With its own record it remembers all of it, as long as it has the conversation.
            let whole = knows && matches!(all[at], Entry::Brought { whole: true, .. });
            let line = Entry::Brought { knows, turns: 0, given: false, whole };
            self.sheet.change(at, |entry| *entry = line);
        }
    }

    /// What goes on here is the conversation with the number of the host. `true`: it is another one
    /// than that which stands here, and a line says so. For another one the person approves: nothing
    /// else was chosen for it.
    fn is_that_of(&mut self, what: &What) -> bool {
        let Some(id) = what.conversation.clone() else { return false };
        let here = self.top.conversation.as_ref().filter(|_| self.written);
        if here.is_some_and(|open| open.id == id) {
            return false;
        }
        let other = here.is_some();
        if other {
            self.sheet.push(Entry::Own(Own::Unseen { other }));
        }
        let folder = what.project.display().to_string();
        let top = self.top();
        (top.conversation, top.who) = (Some(Open { id, folder, ..Open::default() }), Who::Person);
        self.written = true;
        other
    }

    /// Claude Code does not have the conversation any more. Nothing was received, and this is no
    /// sudden end.
    fn is_gone(&mut self) {
        let why = || Sent::Refused { why: no_longer().into(), late: true };
        if let Some(at) = self.sent.take() {
            self.sheet.change(at, |entry| entry.sent(why()));
        }
        self.middles_are(&why());
        if let Some((at, earlier)) = self.returned.take() {
            if let Some(at) = at {
                let why = no_longer().into();
                self.sheet.change(at, |entry| *entry = Entry::Trouble { why, goes_on: false });
            }
            self.top().earlier = earlier;
        }
        self.queue.hold(Held::Failed);
        self.wish = None;
        let top = self.top();
        (top.turn, top.last, top.why) = (None, None, None);
        top.problem = Some(Problem::Gone);
    }

    fn notice(&mut self, notice: Notice) {
        if let Some(limit) = Limit::read(&notice) {
            // The newest of each kind.
            let limits = &mut self.top().limits;
            limits.retain(|one| one.kind != limit.kind);
            limits.push(limit.into());
        } else if let Some(all) = commands_of(&notice) {
            self.top().commands = commands(all, &self.terminal.clone());
        } else if let Some(mode) = mode_of(&notice) {
            self.works_in(mode);
        } else if let Some(count) = background_of(&notice) {
            self.top().background = count;
        } else if let Some(Denied { tool, tool_use, by, why }) = Denied::read(&notice) {
            if let Some(one) = tool_use.and_then(|id| self.uses.get_mut(&id)) {
                one.blocked = true;
            }
            let check = by.as_deref() == Some("classifier");
            self.sheet.push(Entry::Own(Own::Blocked { tool, check, why }));
        } else {
            *self.top().notices.entry(notice.kind).or_default() += 1;
        }
    }

    /// Claude Code says in which mode it works. In one that the person did not choose it goes on with
    /// nothing: [`listen`] ends it. The one that only plans is shown and let be: it does less than
    /// either, and the mode after it is named again.
    fn works_in(&mut self, mode: String) {
        self.named = true;
        let of_it = |who: &Who| who.mode().is(&mode);
        // While it changes, the word can be of either.
        let other = !of_it(&self.top.who)
            && !self.top.asked_who.as_ref().is_some_and(of_it)
            // The person has chosen it, and only its turn has not ended.
            && !(self.top.after_turn && of_it(&Who::Person));
        if other && mode != PLANS {
            // It asks the person about everything there, so what the person asked for can end.
            if Mode::Asks.is(&mode) && matches!(self.wish, Some(Wish::Model(_))) {
                self.left = Some(mode);
                return;
            }
            self.top().problem = Some(Problem::Mode { mode: mode.clone() });
        }
        if let Some(open) = &mut self.top().conversation {
            open.mode = Some(mode);
        }
    }

    /// Claude Code was asked who approves: nothing is sent until it answers.
    fn asks_who(&mut self, who: Who) -> u64 {
        self.asks_who += 1;
        let top = self.top();
        (top.asked_who, top.late) = (Some(who), false);
        self.asks_who
    }

    /// It answered that.
    fn answered_who(&mut self, answer: Answer) {
        let asked = self.top().asked_who.take();
        self.top().late = false;
        let named = answer.mode().map(str::to_owned);
        match (answer.0, asked) {
            (Ok(_), Some(who)) => {
                self.top().who = who;
                // It holds for this conversation also after the closing.
                (self.touched, self.to_keep) = (true, true);
                self.named = false;
                if let Some(mode) = named {
                    self.works_in(mode);
                }
            }
            (Err(words), Some(Who::Claude)) if self.top.who == Who::Person => {
                self.sheet.push(Entry::Own(Own::StillAsks { words }));
            }
            (Err(words), Some(Who::Claude)) => {
                self.top().problem = Some(Problem::NotByItself { words });
            }
            // It would go on by itself.
            (Err(_), Some(Who::Person)) => {
                let mode = self.top.conversation.as_ref().and_then(|open| open.mode.clone());
                let top = self.top();
                top.who = Who::Person;
                top.problem = Some(Problem::Mode { mode: mode.unwrap_or_default() });
            }
            (_, None) => {}
        }
    }

    /// What became of a model or an effort that was asked for, by the words of Claude Code.
    fn answered_wish(&mut self, wish: Wish, words: &str) {
        match wish {
            Wish::Model(name) if refuses_model(words) => {
                let of_it = |e: &Entry| matches!(e, Entry::Answer { text, .. } if text == words);
                let at = self.sheet.entries().iter().rposition(of_it);
                let refused = Entry::Own(Own::Refused { name, words: words.into() });
                match at {
                    Some(at) => self.sheet.change(at, |entry| *entry = refused),
                    None => _ = self.sheet.push(refused),
                }
            }
            _ if !takes(words) => {}
            Wish::Model(name) => {
                let top = self.top();
                (top.choice.model, top.asked_model) = (Some(name.clone()), Some(name));
            }
            Wish::Effort(name) => self.top().choice.effort = Some(name),
        }
    }

    /// The model that answers, by the words of Claude Code.
    fn model_is(&mut self, model: &str) {
        let known = self.top.conversation.as_ref().and_then(|open| open.model.as_deref());
        if known != Some(model)
            && let Some(open) = &mut self.top().conversation
        {
            open.model = Some(model.into());
        }
        if self.top.asked_model.is_some() {
            self.top().asked_model = None;
        }
    }

    fn show(&mut self, id: String, one: &Use, how: Did) {
        let folder = self.top.conversation.as_ref().map_or("", |c| &*c.folder);
        let entry = did(&one.tool, &one.input, how, folder);
        self.sheet.item(Key::Tool(id), entry);
    }

    /// Tells the host what this use of a tool did, now that it has ended. `more`: see [`Use::ended`].
    fn did(&self, one: &Use, end: Ran, more: &Value) {
        let Some((window, place, to)) = &self.teller else { return };
        let folder = self.top.conversation.as_ref().map_or("", |c| &*c.folder);
        let act = if let Some(command) = command(&one.tool, &one.input) {
            Act::Ran { command, folder: folder.into(), began: one.began, end, code: None }
        } else if let Some(file) = wrote(&one.tool, &one.input, more).filter(|_| end == Ran::Good) {
            Act::Wrote { files: vec![file] }
        } else if moves(&one.tool) {
            Act::Moved
        } else {
            return;
        };
        let deed = Deed { turn: self.began, at: clock(), helper: one.helper, act };
        let _ = to.send(News::Did { window: window.clone(), place: place.clone(), deed });
    }

    fn part(&mut self, more: &str) {
        self.begins();
        self.said = true;
        let key = match self.grows {
            Some(key) => key,
            None => {
                self.last_text += 1;
                self.grows = Some(self.last_text);
                self.texts.push((self.last_text, String::new()));
                self.last_text
            }
        };
        if let Some((_, text)) = self.texts.iter_mut().find(|(one, _)| *one == key) {
            text.push_str(more);
        }
        let by = self.by();
        self.sheet.text(Key::Text(key), more, by.as_ref());
    }

    /// A whole text: the one that came in parts, or another.
    fn text(&mut self, text: String) {
        self.said = true;
        let parts = self.texts.iter().position(|(_, parts)| text.starts_with(&**parts));
        let key = match parts.map(|at| self.texts.remove(at).0) {
            Some(key) => key,
            None => {
                self.last_text += 1;
                self.last_text
            }
        };
        if self.grows == Some(key) {
            self.grows = None;
        }
        let by = self.by();
        self.sheet.item(Key::Text(key), Entry::Answer { text, finished: true, by });
    }

    /// A line, or a part of one, that is not understood. Several one after another are one entry.
    fn strange(&mut self, name: Option<&str>) {
        let add = |names: &mut BTreeMap<String, u64>, broken: &mut u64| match name {
            Some(name) => *names.entry(name.into()).or_default() += 1,
            None => *broken += 1,
        };
        *self.top().unknown.entry(name.unwrap_or("not JSON").into()).or_default() += 1;
        let last = self.sheet.entries().len().wrapping_sub(1);
        if let Some(Entry::Own(Own::Strange { .. })) = self.sheet.entries().last() {
            self.sheet.change(last, |entry| {
                if let Entry::Own(Own::Strange { names, broken }) = entry {
                    add(names, broken);
                }
            });
        } else {
            let (mut names, mut broken) = (BTreeMap::new(), 0);
            add(&mut names, &mut broken);
            self.sheet.push(Entry::Own(Own::Strange { names, broken }));
        }
    }

    fn take(&mut self, event: Event) {
        match event {
            Event::Greeting(answer @ Answer(Ok(_))) => {
                self.greeted = true;
                // The account is in the same answer, with its email: it is not looked at.
                if let Some(about) = About::read(&answer) {
                    let terminal = self.terminal.clone();
                    let top = self.top();
                    top.commands = commands(about.commands, &terminal);
                    top.models = models(about.models);
                }
                self.comes_back();
            }
            Event::Greeting(Answer(Err(why))) => {
                self.sheet.trouble(
                    say!(
                        "Claude Code отказа първата заявка. {why}",
                        "Claude Code refused the first request. {why}"
                    ),
                    false,
                );
            }
            Event::Started(started) => {
                self.comes_back();
                self.terminal = started.only_in_a_terminal();
                let terminal = self.terminal.clone();
                for one in &mut self.top().commands {
                    one.terminal |= terminal.contains(&one.name);
                }
                if self.top.turn == Some(Turn::Asked) {
                    self.begins();
                }
                let mut other = false;
                if let Some(open) = &mut self.top().conversation {
                    if let Some(id) = started.conversation {
                        other = open.id != id;
                        open.id = id;
                    }
                    open.version = started.version;
                }
                // Nobody knows whether another one in the same start counts from nothing.
                self.new &= !other;
                if let Some(mode) = started.permission_mode {
                    self.works_in(mode);
                }
                if let Some(model) = &started.model {
                    self.model_is(model);
                }
            }
            Event::TextPart(part) => self.part(&part.text),
            Event::StreamPart(_) => {
                // Every step but a text ends the text before it.
                self.grows = None;
                if self.turn_on() {
                    self.begins();
                }
            }
            Event::Message(message) => self.message(message),
            Event::Permission(asked) => self.asked(asked),
            Event::Withdrawn(id) => {
                let of_it = |(_, asked, _): &(u32, &Asked, &Entry)| asked.id == id;
                let number = self.sheet.asked().find(of_it).map(|(number, ..)| number);
                if let Some(number) = number {
                    let how = if self.stop { Waits::Cancelled } else { Waits::Gone };
                    self.sheet.settled(number, how);
                }
            }
            Event::StopAnswered(Answer(Ok(answer))) => {
                self.stopped = self.stop;
                // What was added and not read yet, by the numbers that it was sent with.
                let cancelled = answer["cancelled"].as_array().into_iter().flatten();
                for number in cancelled.filter_map(Value::as_str) {
                    if let Some(at) = self.middles.iter().position(|(one, _)| one == number) {
                        let (_, at) = self.middles.remove(at);
                        self.sheet.change(at, |entry| {
                            if let Entry::Person { text, .. } = entry {
                                *entry = Entry::Own(Own::NotRead { text: std::mem::take(text) });
                            }
                        });
                    }
                }
            }
            Event::StopAnswered(Answer(Err(why))) => {
                if self.stop && self.turn_on() {
                    self.stop = false;
                    self.top().turn = Some(Turn::Works);
                }
                self.sheet.trouble(
                    say!(
                        "Claude Code не прие спирането. {why}",
                        "Claude Code did not accept the stop. {why}"
                    ),
                    false,
                );
            }
            Event::ModeAnswered(answer) => self.answered_who(answer),
            Event::UsageAnswered(number, answer) => {
                self.usage = Some((number, answer.map(crate::view::usage)));
            }
            Event::Retry(retry) => {
                self.begins();
                let why = retry.error.as_deref().and_then(|name| match &self.top.service {
                    Some(service) => cause_with(service, name, ""),
                    None => cause(name).1.map(Into::into),
                });
                let why = say!(
                    "Заявката към модела не успя. {}",
                    "The request to the model failed. {}",
                    why.unwrap_or_default()
                );
                self.sheet.trouble(why.trim_end().into(), true);
            }
            Event::TurnEnded(end) => self.turn_ended(end),
            Event::Notice(notice) => self.notice(notice),
            Event::Unknown(unknown) => match unknown.request {
                None => self.strange(Some(&unknown.kind)),
                Some(id) => {
                    self.begins();
                    *self.top().unknown.entry(unknown.kind.clone()).or_default() += 1;
                    let raw = unknown.line["request"].clone();
                    let entry = |number| Entry::Cannot {
                        number,
                        method: unknown.kind,
                        raw,
                        state: Waits::Waiting,
                    };
                    self.sheet.wait(Asked { id, of: Of::Cannot }, entry);
                }
            },
            Event::Broken(_) => self.strange(None),
            Event::Ended(end) => {
                self.claude = None;
                self.sheet.none_waits();
                if std::mem::take(&mut self.top().after_turn) {
                    self.top().who = Who::Person;
                }
                self.returns = false;
                self.left = None;
                if self.top.background > 0 {
                    self.top().background = 0;
                }
                if let Some(who) = self.top.asked_who {
                    let top = self.top();
                    (top.asked_who, top.late) = (None, false);
                    // Whether it was changed is not known. The next start says it, and of the two it
                    // is the one that asks.
                    if who == Who::Person {
                        top.who = who;
                    }
                }
                let gone = self.resumed && end.lost_the_conversation();
                if gone {
                    self.is_gone();
                } else if self.turn_on() {
                    if let Some(at) = self.sent.take() {
                        self.sheet.change(at, |entry| entry.sent(Sent::Unsure));
                    }
                    self.ends(LastTurn::Lost, Some(SERVER_ENDED));
                    self.sheet.lost();
                }
                // Of a helper that went on after the turn.
                for (_, one) in std::mem::take(&mut self.uses) {
                    self.did(&one, Ran::Unknown, &Value::Null);
                }
                // Another program can give the same names.
                self.sheet.forget_keys();
                let asked = gone || self.ending || end.code == Some(ENDED_BY_DESK);
                let last_words = if gone { String::new() } else { end.last_words };
                self.top().server = Server::Ended { code: end.code, asked, last_words };
            }
        }
    }

    fn message(&mut self, message: Message) {
        let claude = message.from == Speaker::Claude;
        let helper = message.helper_of.is_some();
        if claude && (self.turn_on() || !helper) {
            self.begins();
        }
        if let Some(name) = &message.error {
            self.cause = Some(cause(name).0);
        } else if claude
            && !helper
            && !matches!(self.wish, Some(Wish::Model(_)))
            && let Some(model) = message.line["message"]["model"].as_str()
            // A name in brackets of its own is no model: Claude Code said that by itself.
            && is_name(model)
        {
            self.model_is(model);
            if self.top.answers.as_deref() != Some(model) {
                self.top().answers = Some(model.into());
            }
        }
        let results = message.blocks.iter().filter(|b| matches!(b, Block::ToolResult { .. }));
        let alone = results.count() == 1;
        for block in message.blocks {
            match block {
                Block::Text(text) if text.trim().is_empty() => {}
                Block::Text(_) if !claude => self.strange(Some("user/text")),
                Block::Text(text) if message.error.is_some() => {
                    self.said = true;
                    self.sheet.trouble(text, false);
                }
                Block::Text(text) if helper => {
                    self.sheet.push(Entry::Own(Own::Helper { text }));
                }
                Block::Text(text) => self.text(text),
                // What Claude thinks is not shown.
                Block::Thinking(_) => {}
                Block::ToolUse { id, name, input } => {
                    self.said = true;
                    // A question is shown when it is asked.
                    let shown = name != QUESTION;
                    let one = Use {
                        tool: name,
                        input,
                        shown,
                        refused: false,
                        blocked: false,
                        began: clock(),
                        helper,
                    };
                    if shown {
                        self.show(id.clone(), &one, Did::Began);
                    }
                    self.uses.insert(id, one);
                }
                Block::ToolResult { id, is_error, .. } => match self.uses.remove(&id) {
                    Some(one) if one.shown => {
                        let how = match is_error {
                            false => Did::Good,
                            true if one.refused => Did::Refused,
                            true => Did::Failed,
                        };
                        let more = &message.line["tool_use_result"];
                        let end = one.ended(is_error, self.stop, more, alone);
                        self.did(&one, end, if alone { more } else { &Value::Null });
                        self.show(id, &one, how);
                    }
                    Some(_) => {}
                    None => self.strange(Some("user/tool_result")),
                },
                Block::Other(_) => self.strange(Some("message/other")),
            }
        }
    }

    /// Claude Code stands still until the person decides. Nothing is answered here.
    fn asked(&mut self, asked: Permission) {
        self.begins();
        self.grows = None;
        let id = asked.id.clone();
        let parts = (asked.tool == QUESTION).then(|| questions(&asked.input)).flatten();
        if let Some(parts) = parts {
            let of = Of::Question { input: asked.input };
            self.sheet.wait(Asked { id, of }, |number| Entry::Question {
                number,
                blocking: true,
                parts,
                state: Waits::Waiting,
            });
        } else {
            let (tool, tool_use) = (asked.tool.clone(), asked.tool_use.clone());
            let of = Of::Permission { tool, tool_use };
            self.sheet.wait(Asked { id, of }, |number| request(number, &asked));
        }
    }

    /// The program says it of the whole conversation, so nothing is added up here.
    fn used(&mut self, end: &TurnEnd) {
        let (Some((place, uses)), Some(open)) = (&self.counts, &self.top.conversation) else {
            return;
        };
        if end.all.is_empty() {
            return;
        }
        // Another service need not say how much it read from its memory.
        let of_service = self.top.service.is_some();
        let sum = |t: Tokens| {
            let new = t.input.saturating_add(t.written);
            let answered = Some(t.output);
            if of_service {
                Sum { whole: Some(new.saturating_add(t.read)), answered, ..Sum::default() }
            } else {
                Sum { sent: Some(new), answered, cached: Some(t.read), ..Sum::default() }
            }
        };
        let now = end.tokens.map(|t| (open.model.clone().unwrap_or_default(), sum(t)));
        let all = end.all.iter().map(|(model, t)| Total {
            counter: model.clone(),
            model: model.clone(),
            sum: sum(*t),
        });
        let says = Says {
            conversation: open.id.clone(),
            new: self.new,
            before: false,
            all: all.collect(),
            otherwise: Otherwise::Now(now.into_iter().collect()),
        };
        uses(place, says);
    }

    fn turn_ended(&mut self, end: TurnEnd) {
        self.begins();
        self.used(&end);
        // A turn that was over before the stop came to it has ended by itself.
        let by_person = self.stop && (end.is_error || self.stopped);
        if by_person {
            self.ends(LastTurn::Interrupted, None);
            self.sheet.interrupted(String::new());
        } else if end.is_error {
            let (kind, words) = cause(&end.kind);
            // The end can be called a success and hold an error: its name is in the message before.
            let told = self.cause.unwrap_or(kind);
            let said = end.text.filter(|text| !text.trim().is_empty());
            let said = said.or_else(|| (!end.errors.is_empty()).then(|| end.errors.join(" · ")));
            let service = self.top.service.clone();
            // All that a service can be the cause of is told in words too.
            let of_service = service.and_then(|service| {
                cause_with(&service, told, said.as_deref().unwrap_or_default())
            });
            let said = said.or_else(|| of_service.clone().or_else(|| words.map(Into::into)));
            let mut said = said.unwrap_or_else(|| {
                desk_words::text("Claude Code не каза защо.", "Claude Code did not say why.").into()
            });
            // Its own words are in English, and these two the person can do something about.
            let first = of_service.or_else(|| {
                let two = matches!(told, "rate_limit" | "model_not_found");
                cause(told).1.filter(|_| two).map(Into::into)
            });
            if let Some(words) = first.filter(|words| !said.starts_with(words)) {
                said = format!("{words} {said}");
            }
            if told == "model_not_found" {
                let top = self.top();
                (top.choice.model, top.asked_model) = (None, None);
            }
            self.ends(LastTurn::Failed, Some(told));
            self.sheet.failed(said);
        } else {
            // Such as the answer to a command: it comes only here.
            let only = end.text.clone().filter(|text| !self.said && !text.trim().is_empty());
            if let Some(text) = only {
                self.text(text);
            }
            if let Some(wish) = self.wish.take() {
                self.answered_wish(wish, end.text.as_deref().unwrap_or_default());
            }
            let ms = self.begun.map_or(0, |begun| begun.elapsed().as_millis() as u64);
            self.ends(LastTurn::Done, None);
            self.sheet.worked(&self.steps.to_string(), ms);
        }
        if let Some(mode) = self.left.take() {
            self.works_in(mode);
        }
        // Each turn begins with its name.
        if !std::mem::replace(&mut self.named, true) {
            self.sheet.push(Entry::Own(Own::Unnamed { who: self.top.who }));
        }
    }

    /// The person chose it. It holds for the conversation that stands here, also after the closing.
    fn chosen(&mut self, who: Who) {
        (self.touched, self.to_keep) = (true, true);
        // A new one in which nothing was said is not on the disk: the one before it is.
        self.person_there = who == Who::Person && !self.written;
    }

    /// The one that is written down: while it changes, of the two the one that asks.
    fn who_kept(&self) -> Who {
        let person = self.top.after_turn || self.top.asked_who == Some(Who::Person);
        if person { Who::Person } else { self.top.who }
    }

    /// What is written of it now. Nothing for what is from before the closing: that is on the
    /// disk with its own time.
    fn to_write(&self, keep: &Keep) -> Option<String> {
        let open = self.top.conversation.as_ref().filter(|_| self.written)?;
        let from_before = self.top.earlier.is_some() && !self.touched;
        if from_before || self.sheet.entries().is_empty() {
            return None;
        }
        let head = Head {
            account: keep.account.clone(),
            account_name: keep.account_name.clone(),
            who: None,
            open: With::of(open.clone(), self.top.choice.effort.clone(), self.who_kept()),
            fill: None,
            going: self.turn_on(),
            cut: false,
        };
        Some(body(head, self.sheet.entries()))
    }
}

struct Talk {
    inner: Mutex<Inner>,
    /// What the host gave last. It is asked again while the program is missing, and when the
    /// conversation comes back from a terminal.
    what: Mutex<Arc<What>>,
    find: Find,
    /// The question of [`Talks::asking`] for this place.
    may: Option<Box<dyn Fn() -> bool + Send + Sync>>,
    /// That of [`Talks::paying`].
    pays: Option<Box<dyn Fn() -> Result<(), String> + Send + Sync>>,
    /// What [`Talks::around`] was given, with the name of this place.
    around: Option<(String, Around)>,
    trusted: Arc<Trusted>,
    /// Nothing when this place is not kept.
    record: Option<Record>,
    this: Weak<Talk>,
}

/// A start of which everything is decided but what the host says.
struct Going {
    run: u64,
    what: Arc<What>,
    open: Open,
    goes_on: bool,
    /// What is shown came from another computer, and stays above a new conversation.
    stays: bool,
    choice: Choice,
    who: Who,
    /// How it stood, if the host says no.
    before: (bool, Server, Option<Rests>),
}

/// A poisoned lock only means that another thread panicked; what it holds is sound.
fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

fn missing() -> &'static str {
    text(
        "Claude Code не е намерен на този компютър. Нищо не е пуснато.",
        "Claude Code was not found on this computer. Nothing was started.",
    )
}
fn gone() -> &'static str {
    text("Claude Code вече не чака това.", "Claude Code is no longer waiting for this.")
}
fn stops() -> &'static str {
    text(
        "Ходът се спира, затова нищо не е отговорено.",
        "The turn is being stopped, so nothing was answered.",
    )
}
/// What Claude reads when the person refuses and writes nothing.
fn no_words() -> &'static str {
    text("Човекът отказа, без да каже защо.", "The person denied it and did not say why.")
}
fn handed() -> &'static str {
    text(
        "Този разговор е в терминал. Докато не бъде върнат оттам, тук нищо не се пуска и нищо не се изпраща.",
        "This conversation is in a terminal. Until it comes back from there, nothing is started and nothing is sent here.",
    )
}
fn no_longer() -> &'static str {
    text(
        "Claude Code вече няма този разговор. Нищо от него не е изпратено отново.",
        "Claude Code no longer has this conversation. Nothing of it was sent again.",
    )
}
/// Of a message on the queue that waited until it is certain who approves.
fn not_certain() -> &'static str {
    text(
        "Claude Code не е потвърдил, че разрешаваш ти.",
        "Claude Code has not confirmed that you give permission.",
    )
}
fn no_answer() -> &'static str {
    text(
        "Този прозорец няма отговор на такъв въпрос.",
        "This window has no answer to such a question.",
    )
}

impl Talk {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        lock(&self.inner)
    }

    fn what(&self) -> Arc<What> {
        Arc::clone(&lock(&self.what))
    }

    /// Whether the program is there now. The host is asked for each start once more: the model, the
    /// login and the network can have been changed since the place was opened. One with a login that
    /// may not start now stays as it was, and `may` says why.
    /// Not to be called while the conversation is locked.
    fn look(&self) -> bool {
        let known = self.what();
        let mut there = is_there(&known);
        if let Some(now) = (self.find)()
            && (!there || known.service.is_some() || is_there(&now))
        {
            there = is_there(&now);
            *lock(&self.what) = Arc::new(now);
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
        self.tell(inner);
        Some(answer)
    }

    /// Gives on what has changed, and keeps it when something came that is kept at once.
    fn tell(&self, mut inner: MutexGuard<'_, Inner>) {
        let (behind, run) = (inner.takes_over(), inner.run);
        if let Some(number) = inner.unwatched.take() {
            self.waits_for_who(run, number);
        }
        let leaves = inner.leaves();
        inner.flush();
        // Whoever changes something here may be the thread that listens to Claude Code.
        if let Some(message) = leaves
            && let Some(talk) = self.this.upgrade()
        {
            let asked = inner.asks_who;
            std::thread::spawn(move || talk.goes(run, asked, message));
        }
        if behind && let Some(talk) = self.this.upgrade() {
            std::thread::spawn(move || talk.takes_over_again(run));
        }
        if std::mem::take(&mut inner.to_keep)
            && self.record.is_some()
            && let Some(talk) = self.this.upgrade()
        {
            // Away from the thread that listens: the disk may take its time.
            std::thread::spawn(move || talk.keep(false));
        }
    }

    /// Writes the conversation as it is shown, if that is not on the disk already. `over`: for
    /// the last time. `false`: it could not be written.
    fn keep(&self, over: bool) -> bool {
        let Some(record) = &self.record else { return true };
        // First: after the last time nothing is written any more.
        let queue = self.keep_queue().is_ok();
        let now = |keep: &Keep| {
            let inner = self.lock();
            let person = inner.person_there;
            let body = inner.to_write(keep);
            drop(inner);
            body.or_else(|| person.then(|| by_the_person(record)).flatten())
        };
        let Some(written) = record.write(over, now) else { return queue };
        let why = written.err().map(|e| {
            say!("Разговорът не е запазен. {e}", "The conversation has not been saved. {e}")
        });
        self.not_kept(0, why) && queue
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
        if let Some(number) = number {
            self.lock().queue.written(number);
        }
        self.not_kept(1, why.clone());
        why.map_or(Ok(()), Err)
    }

    fn not_kept(&self, which: usize, why: Option<String>) -> bool {
        let good = why.is_none();
        let mut inner = self.lock();
        inner.not_kept[which] = why;
        let all: Vec<_> = inner.not_kept.iter().flatten().map(|s| &**s).collect();
        let all = (!all.is_empty()).then(|| all.join(" "));
        if inner.top.unkept != all {
            inner.top().unkept = all;
        }
        inner.flush();
        good
    }

    /// Takes a message for the end of the turn that goes on. With an error it is still the one of
    /// the page.
    fn queue(&self, message: Later) -> Result<(), String> {
        check(&message.pictures)?;
        let mut inner = self.lock();
        match inner.top.turn {
            None => {
                return Err(text(
                    "Ходът вече свърши. Изпрати съобщението.",
                    "The turn is already over. Send the message.",
                )
                .into());
            }
            Some(Turn::Stops) => {
                return Err(text(
                    "Ходът се спира и след него нищо не тръгва само.",
                    "The turn is being stopped, and nothing is sent by itself after it.",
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
    /// disk before it goes: after a sudden end nobody takes it for one that was not sent. `asked`:
    /// how many times Claude Code was asked who approves until then.
    fn goes(&self, run: u64, asked: u64, message: Later) {
        let Later { line, pictures, mark } = message.clone();
        let named = |spot: Spot| Named { at: spot.at, name: spot.name, path: spot.path };
        let files = line.files.into_iter().map(named).collect();
        let letter = Letter { text: line.text, pictures, files, above: false, mark };
        let sent = self.keep_queue().and_then(|()| self.say_in(Some(run), letter));
        if sent.is_ok() {
            // Claude Code can end before it reads it: then only the conversation has its words.
            self.keep(false);
        }
        let mut inner = self.lock();
        match sent {
            Ok(()) => inner.queue.sent(),
            // The person chose who approves in this very moment. First that, and then the message.
            Err(_) if inner.run == run && (inner.asks_who != asked || inner.again) => {
                inner.due = Some(message);
            }
            Err(why) => inner.queue.back(why),
        }
        self.tell(inner);
        let _ = self.keep_queue();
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

    /// Shows what was kept with the line that was typed, and starts nothing.
    fn rest(&self) {
        let what = self.what();
        let mut inner = self.lock();
        inner.idle = true;
        inner.top.server = Server::Ended { code: None, asked: true, last_words: String::new() };
        inner.top.rests = Some(Rests::New);
        if let Some(record) = &self.record {
            Self::read(record, &mut inner);
        }
        // While it is in a terminal the number can still change: see `take_back`.
        if !inner.handed() {
            inner.is_that_of(&what);
            if inner.written {
                // „Продължи“.
                inner.top.rests = Some(Rests::Returns);
            }
        }
    }

    fn read(record: &Record, inner: &mut Inner) {
        // From now on the record has it for every panel.
        if let Err(error) = record.read_line() {
            inner.top.unread =
                Some(unread(text("Недописаният ред", "The unfinished line"), &error));
        }
        match record.read_queue() {
            Ok(queued) => inner.queue.restore(queued),
            Err(error) => {
                inner.top.unread = Some(unread(
                    text("Съобщението на опашката", "The message in the queue"),
                    &error,
                ))
            }
        }
        let kept: Result<Option<Kept>, _> = record.read();
        match kept {
            Ok(Some(kept)) => {
                let (now, brought) = (&record.keep, kept.is_brought());
                let other = (!brought && now.account != kept.head.account)
                    .then(|| Other { was: kept.head.account_name, now: now.account_name.clone() });
                let (at, cut) = (kept.at, kept.head.cut);
                inner.top.earlier = Some(Earlier { at, cut, other, listed: false, brought });
                inner.top.choice.effort = kept.head.open.effort();
                // The number of another computer is not asked for: the host knows one that is good
                // here, or there is none.
                if !brought {
                    // Who approves is chosen on this computer.
                    inner.top.who = kept.head.open.who();
                    inner.top.rests = None;
                    inner.top.conversation = Some(kept.head.open.open);
                    inner.written = true;
                }
                inner.sheet.restore(kept.entries);
            }
            Ok(None) => {}
            Err(error) => {
                inner.top.unread =
                    Some(unread(text("Запазеният разговор", "The kept conversation"), &error))
            }
        }
    }

    /// Goes on with the conversation that stands here, or begins a new one: when something was
    /// said in none, or with `fresh`. The question about the folder comes first in both, and then
    /// that to the host.
    ///
    /// Only a press comes here, or the first opening of a place in which nothing was kept.
    fn start(self: &Arc<Self>, fresh: bool) -> Result<(), String> {
        if let Some(going) = self.begin(fresh)? {
            self.go(going);
        }
        Ok(())
    }

    /// Decides everything about a start that is decided here. Nothing when the person is asked about
    /// the folder.
    fn begin(&self, fresh: bool) -> Result<Option<Going>, String> {
        if self.lock().handed() {
            return Err(handed().into());
        }
        if !self.look() {
            return Err(missing().into());
        }
        let mut inner = self.lock();
        // It can have been handed over meanwhile.
        if inner.handed() {
            return Err(handed().into());
        }
        if inner.top.problem == Some(Problem::Gone) && !fresh {
            return Err(format!(
                "{} {}",
                no_longer(),
                text("Може да се започне нов.", "A new one can be started.")
            ));
        }
        if !matches!(inner.top.server, Server::Failed | Server::Ended { .. }) {
            return Err(
                text("Claude Code вече е пуснат.", "Claude Code is already running.").into()
            );
        }
        let what = self.what();
        if !what.project.is_dir() {
            return Err(text(
                "Папката на проекта я няма. Нищо не е пуснато.",
                "The project folder is not there. Nothing was started.",
            )
            .into());
        }
        if !self.trusted.has(&what.project) {
            let folder = what.project.display().to_string();
            inner.fresh = fresh;
            let top = inner.top();
            (top.asks_trust, top.rests) = (Some(folder), None);
            top.folder_has = Some(Inside::of(&what.project));
            self.tell(inner);
            return Ok(None);
        }
        let before = (inner.idle, inner.top.server.clone(), inner.top.rests);
        let is_gone = inner.top.problem == Some(Problem::Gone);
        inner.run += 1;
        let run = inner.run;
        (inner.idle, inner.ending) = (false, false);
        // What is read stays until the program is there.
        let top = inner.top();
        (top.server, top.problem, top.rests) = (Server::Starting, None, None);
        let open = inner.top.conversation.as_ref().filter(|_| inner.written && !fresh).cloned();
        if what.service.is_some() {
            // Whatever was kept: in „Claude сам“ a model decides what may run.
            let top = inner.top();
            (top.who, top.choice) = (Who::Person, Choice::default());
        }
        let (choice, who) = (inner.top.choice.clone(), inner.top.who);
        // Also when Claude Code had ended before anything was said: then nothing says any more that it
        // is from before, and the only copy is the one that the first message writes over. And when
        // Claude Code does not have the conversation: then the text can still be given to it.
        let has_line = above::line(inner.sheet.entries()).is_some();
        let stays = has_line && (!fresh || is_gone);
        self.tell(inner);
        let goes_on = open.is_some();
        let folder = what.project.display().to_string();
        let open = match open {
            // The model is the one of before until Claude Code says it again.
            Some(open) => Open { folder, version: None, mode: None, ..open },
            None => Open { id: new_number(), folder, ..Open::default() },
        };
        Ok(Some(Going { run, what, open, goes_on, stays, choice, who, before }))
    }

    /// Asks the host, which may take seconds, and starts Claude Code after its "yes".
    ///
    /// **The only place in the panel from which Claude Code is started.**
    fn go(self: &Arc<Self>, going: Going) {
        let Going { run, what, open, goes_on, stays, choice, who, before } = going;
        if self.may.as_ref().is_some_and(|may| !may()) {
            self.change(run, |inner| {
                inner.idle = before.0;
                let top = inner.top();
                (top.server, top.rests) = (before.1, before.2);
                top.problem = Some(Problem::Account);
            });
            return;
        }
        if self.lock().run != run {
            // Closed while the host was asked.
            return;
        }
        let number = open.id.clone();
        let mut start = Start {
            program: what.program.clone(),
            first_arguments: what.first_arguments.clone(),
            folder: what.project.clone(),
            variables: what.variables.clone(),
            conversation: if goes_on {
                Conversation::GoOn(number)
            } else {
                Conversation::New(number)
            },
        };
        let chosen = desk_claude::Choice {
            model: choice.model.clone(),
            effort: choice.effort.clone(),
            mode: who.mode(),
        };
        let around = self.around.as_ref();
        let after = around.map(|(place, around)| around(place, &mut start.variables));
        let (claude, events) = match Claude::start_with(&start, &chosen) {
            Ok((claude, events)) => (Arc::new(claude), events),
            Err(error) => {
                self.change(run, |inner| {
                    inner.top().server = Server::Failed;
                    inner.top().problem = Some(Problem::Start { why: said(error) });
                });
                return;
            }
        };
        let guard = after.map(|after| {
            let (program, same) = (Arc::downgrade(&claude), Arc::downgrade(&claude));
            let holds = move |process: BorrowedHandle<'_>| {
                program.upgrade().is_some_and(|claude| claude.holds(process))
            };
            after(claude.id(), Box::new(holds), Box::new(move || same.upgrade()?.load()))
        });
        // Where it cannot work by itself Claude Code begins in the mode that asks, and says so only
        // with the first turn. So it is asked before anything is sent. An error: it has ended already,
        // and that comes as an event.
        let asks = who == Who::Claude && claude.set_mode(who.mode()).is_ok();
        let known = self.change(run, |inner| {
            inner.claude = Some(Arc::clone(&claude));
            inner.again = false;
            (inner.left, inner.named, inner.greeted) = (None, false, false);
            (inner.resumed, inner.returns, inner.returned) = (goes_on, goes_on, None);
            inner.new = !goes_on;
            inner.terminal.clear();
            if !goes_on {
                inner.written = false;
                if stays {
                    inner.goes_on_below(false);
                } else {
                    inner.sheet.clear();
                }
                inner.queue.hold(Held::Left);
            }
            let above = above::offered(inner.sheet.entries(), is_command);
            *inner.top() = Top {
                server: Server::Alive,
                above,
                unkept: inner.top.unkept.take(),
                conversation: Some(open),
                // Until Claude Code gives the conversation back.
                earlier: inner.top.earlier.take().filter(|_| goes_on),
                service: inner.top.service.take(),
                asked_model: choice.model.clone(),
                choice,
                who,
                limits: std::mem::take(&mut inner.top.limits),
                ..Top::default()
            };
            asks.then(|| inner.asks_who(who))
        });
        let Some(asked) = known else {
            // Closed while it was starting.
            return claude.end();
        };
        if let Some(number) = asked {
            self.waits_for_who(run, number);
        }
        let talk = Arc::downgrade(self);
        std::thread::spawn(move || {
            listen(&talk, run, &events);
            // The program has ended, or it was closed and ends.
            drop(guard);
        });
    }

    /// The person decided about the folder that is asked about.
    fn trust(self: &Arc<Self>, yes: bool) -> Result<(), String> {
        let mut inner = self.lock();
        let Some(asked) = inner.top.asks_trust.take() else {
            return Err(text(
                "За тази папка вече е решено.",
                "This folder has already been decided on.",
            )
            .into());
        };
        let (fresh, written) = (inner.fresh, inner.written);
        let top = inner.top();
        top.rests = Some(if written { Rests::Returns } else { Rests::New });
        top.folder_has = None;
        let what = self.what();
        if what.project.display().to_string() != asked {
            self.tell(inner);
            return Err(text(
                "Папката на проекта вече е друга. Нищо не е пуснато.",
                "The project folder is now another one. Nothing was started.",
            )
            .into());
        }
        if yes && let Err(error) = self.trusted.add(&what.project) {
            self.tell(inner);
            let code = error
                .raw_os_error()
                .map_or(String::new(), |code| say!(" (код {code})", " (code {code})"));
            return Err(say!(
                "Отговорът ти не можа да бъде запомнен{code}, затова нищо не е пуснато.",
                "Your answer could not be remembered{code}, so nothing was started."
            ));
        }
        self.tell(inner);
        if yes { self.start(fresh) } else { Ok(()) }
    }

    /// Looks at everything in a letter before anything of it is sent, and asks the host whether
    /// it may be sent. It reads the disk, so not while the conversation is locked.
    fn ready(&self, letter: Letter, middle: bool) -> Result<Ready, String> {
        if let Some(pays) = &self.pays {
            pays()?;
        }
        let Letter { text, pictures, files, mark, .. } = letter;
        if files.len() > FILES {
            return Err(say!(
                "Файловете в едно съобщение са най-много {FILES}.",
                "One message can have at most {FILES} files."
            ));
        }
        let given = check(&pictures)?;
        let whole = files::whole(&self.what().project, &files)?;
        let told = named::with_paths(&text, &files).ok_or(desk_words::text(
            "Имената на файловете не съвпадат с текста. Избери ги отново.",
            "The names of the files do not match the text. Choose them again.",
        ))?;
        let entry = Entry::Person {
            text,
            sent: Sent::Sending,
            pictures: pictures.into_iter().map(|one| one.name).collect(),
            skills: vec![],
            files: whole,
            middle,
            mark,
        };
        Ok(Ready { told, pictures: given, entry })
    }

    /// The running program, if the conversation is here and not in a terminal.
    fn here(inner: &Inner) -> Result<Arc<Claude>, String> {
        if inner.handed() {
            return Err(handed().into());
        }
        let claude = inner.claude.clone().filter(|_| inner.top.server == Server::Alive);
        claude.ok_or_else(|| text("Claude Code не е пуснат.", "Claude Code is not running.").into())
    }

    /// Adds a message to the turn that goes on. DOCUMENTED: `agent-sdk/typescript`,
    /// "SDKUserMessage", `priority`, read on 2026-12-29: Claude reads it as soon as the tool that
    /// runs has finished, or else it begins the next turn.
    fn add(&self, letter: Letter) -> Result<(), String> {
        if !letter.pictures.is_empty() {
            // Before 2.1.299 such a picture is not made smaller, and repeats an error in a long
            // conversation: `errors`, "Image was too large".
            return Err(text(
                "Докато Claude работи, картина не се добавя. Прати съобщението на опашката.",
                "A picture cannot be added while Claude is working. Put the message in the queue.",
            )
            .into());
        }
        if is_command(&letter.text) {
            return Err(text(
                "Команда с „/“ се изпраща след края на хода или от опашката.",
                "A command with “/” is sent after the end of the turn or from the queue.",
            )
            .into());
        }
        let Ready { told, entry, .. } = self.ready(letter, true)?;
        let mut inner = self.lock();
        let claude = Self::here(&inner)?;
        match inner.top.turn {
            Some(Turn::Works) => {}
            None => {
                return Err(text(
                    "Ходът вече свърши. Изпрати съобщението.",
                    "The turn is already over. Send the message.",
                )
                .into());
            }
            Some(Turn::Asked) => {
                return Err(text(
                    "Ходът още не е започнал. Опитай след миг.",
                    "The turn has not begun yet. Try again in a moment.",
                )
                .into());
            }
            Some(Turn::Stops) => {
                return Err(text(
                    "Ходът се спира и нищо не се добавя към него.",
                    "The turn is being stopped, and nothing can be added to it.",
                )
                .into());
            }
        }
        let number = new_number();
        claude.send_parts(&told, &[], Some(&number)).map_err(said)?;
        let at = inner.sheet.push(entry);
        inner.middles.push((number, at));
        self.tell(inner);
        Ok(())
    }

    /// `of`: only while this start of the program is the one that is here.
    fn say_in(&self, of: Option<u64>, letter: Letter) -> Result<(), String> {
        let (gives, command) = (letter.above, is_command(&letter.text));
        if gives && command {
            return Err(text(
                "С команда текстът отгоре не може да отиде.",
                "The text above cannot go with a command.",
            )
            .into());
        }
        let Ready { mut told, pictures, entry } = self.ready(letter, false)?;
        let mut inner = self.lock();
        if of.is_some_and(|of| of != inner.run) {
            return Err(text(
                "Междувременно разговорът тук се промени.",
                "Meanwhile the conversation here changed.",
            )
            .into());
        }
        let claude = Self::here(&inner)?;
        if inner.turn_on() {
            return Err(text(
                "Claude Code още работи. Изпрати го след края на хода.",
                "Claude Code is still working. Send it after the end of the turn.",
            )
            .into());
        }
        if inner.top.asked_who.is_some() || inner.again {
            return Err(
                text("Claude Code още не е потвърдил кой разрешава. Изпрати го след малко.", "Claude Code has not confirmed yet who gives permission. Send it in a little while.").into()
            );
        }
        if inner.top.after_turn {
            // Something of the last turn still waits for an answer.
            return Err(text(
                "Първо отговори на това, което чака: след него започваш да разрешаваш ти.",
                "First answer what is waiting: from then on you give permission.",
            )
            .into());
        }
        if inner.top.problem.is_some() {
            return Err(text(
                "Сега нищо не може да се изпрати: виж какво пише горе.",
                "Nothing can be sent now: see what is written above.",
            )
            .into());
        }
        let wish = Wish::of(&told);
        let above = inner.top.above.filter(|_| gives).and(above::line(inner.sheet.entries()));
        if gives {
            let whole = above.and_then(|_| above::with(&told, inner.sheet.entries()));
            told = whole.ok_or(text(
                "Текстът отгоре вече не може да се даде. Изпрати съобщението без него.",
                "The text above can no longer be given. Send the message without it.",
            ))?;
        }
        // Nothing is in the conversation of what the library did not take.
        claude.send_parts(&told, &pictures, None).map_err(said)?;
        if let Some(at) = above {
            inner.sheet.change(at, above::is_given);
        }
        if !command {
            inner.top().above = None;
        }
        let at = inner.sheet.push(entry);
        inner.turn(Turn::Asked);
        inner.marked = Some(at);
        inner.wish = wish;
        (inner.sent, inner.written) = (Some(at), true);
        self.tell(inner);
        Ok(())
    }

    /// The model and the effort: for the next start, or in a conversation as the message that the
    /// page gives for it.
    fn choose(&self, choice: Choice) -> Result<(), String> {
        if self.what().service.is_some() {
            return Err(desk_words::text(
                "Моделът на тази сесия се избира при акаунта ѝ, а не тук.",
                "The model of this session is chosen at its account, not here.",
            )
            .into());
        }
        if choice.model.as_deref().is_some_and(|name| !is_name(name)) {
            return Err(desk_words::text(
                "Името на модела е без интервали и не започва с тире.",
                "The name of a model has no spaces and does not begin with a dash.",
            )
            .into());
        }
        if choice.effort.as_deref().is_some_and(|name| !EFFORTS.contains(&name)) {
            return Err(desk_words::text("Няма такова усилие.", "There is no such effort.").into());
        }
        let mut inner = self.lock();
        match inner.top.server {
            Server::Starting => {
                Err(desk_words::text("Claude Code още се пуска.", "Claude Code is still starting.")
                    .into())
            }
            Server::Alive => {
                drop(inner);
                let text = match (choice.model, choice.effort) {
                    (Some(model), None) => format!("/model {model}"),
                    (None, Some(effort)) => format!("/effort {effort}"),
                    _ => {
                        return Err(desk_words::text(
                            "В разговора се сменя едно по едно.",
                            "In the conversation they are changed one at a time.",
                        )
                        .into());
                    }
                };
                self.say_in(None, (&*text).into())
            }
            Server::Failed | Server::Ended { .. } => {
                inner.top().choice = choice;
                // It holds for the conversation that stands here, also after the closing.
                (inner.touched, inner.to_keep) = (true, true);
                self.tell(inner);
                Ok(())
            }
        }
    }

    /// Who approves from now on: for the next start, or at once in a conversation, but never in the
    /// middle of a turn. There the person is kept until it ends: see [`Talk::after_turn`]. When Claude Code took another mode, or does not confirm this one, it is
    /// started again in the same conversation. So it is also from „Claude сам“ to the person while
    /// something of it works in the background: whether that hears of the change nobody says.
    ///
    /// **The only place in the panel from which it changes to „Claude сам“**, and only a press comes here.
    fn approves(self: &Arc<Self>, who: Who) -> Result<(), String> {
        if who == Who::Claude && self.what().service.is_some() {
            return Err(only_person().into());
        }
        let mut inner = self.lock();
        if inner.handed() {
            return Err(handed().into());
        }
        let other =
            matches!(inner.top.problem, Some(Problem::Mode { .. } | Problem::NotByItself { .. }));
        let top = &inner.top;
        let still = top.server == Server::Alive
            && !inner.turn_on()
            && inner.waiting() == 0
            && top.asked_who.is_none();
        let behind = still && top.background > 0 && (top.who, who) == (Who::Claude, Who::Person);
        if other || top.late || behind {
            return self.begins_again(inner, who);
        }
        match inner.top.server {
            Server::Starting => {
                Err(text("Claude Code още се пуска.", "Claude Code is still starting.").into())
            }
            Server::Alive => {
                if inner.top.asked_who.is_some() {
                    return Err(text(
                        "Claude Code още не е потвърдил предишния избор.",
                        "Claude Code has not confirmed the previous choice yet.",
                    )
                    .into());
                }
                if inner.turn_on() || inner.waiting() > 0 {
                    return self.after_turn(inner, who);
                }
                if inner.top.who == who {
                    return Ok(());
                }
                let claude = Self::here(&inner)?;
                claude.set_mode(who.mode()).map_err(said)?;
                let (run, number) = (inner.run, inner.asks_who(who));
                if who == Who::Person {
                    // Before Claude Code answers: whatever comes, it is not forgotten.
                    inner.chosen(who);
                }
                self.tell_chosen(inner, who);
                self.waits_for_who(run, number);
                Ok(())
            }
            Server::Failed | Server::Ended { .. } => {
                inner.top().who = who;
                inner.chosen(who);
                self.tell_chosen(inner, who);
                Ok(())
            }
        }
    }

    /// In the middle of a turn. The person is kept for its end, and on the disk at once; the other
    /// one only takes that back. Kept for later „Claude сам“ would begin when nobody looks.
    fn after_turn(&self, mut inner: MutexGuard<'_, Inner>, who: Who) -> Result<(), String> {
        if inner.top.who == Who::Person && who == Who::Claude {
            return Err(text(
                "Това се сменя след края на хода.",
                "This can be changed after the end of the turn.",
            )
            .into());
        }
        let keeps = who == Who::Person && inner.top.who == Who::Claude;
        if inner.top.after_turn != keeps {
            inner.top().after_turn = keeps;
            inner.chosen(who);
            self.tell_chosen(inner, who);
        }
        Ok(())
    }

    /// Ends Claude Code and starts it in the same conversation, with this one who approves.
    fn begins_again(
        self: &Arc<Self>,
        inner: MutexGuard<'_, Inner>,
        who: Who,
    ) -> Result<(), String> {
        let done = self.ends_and_starts(inner, who);
        let mut inner = self.lock();
        if done.is_err() || inner.top.server != Server::Starting {
            inner.again = false;
        }
        self.tell(inner);
        done
    }

    fn ends_and_starts(
        self: &Arc<Self>,
        mut inner: MutexGuard<'_, Inner>,
        who: Who,
    ) -> Result<(), String> {
        let cut = inner.top.background > 0;
        let top = inner.top();
        (top.who, top.asked_who, top.late, top.after_turn) = (who, None, false, false);
        inner.chosen(who);
        inner.ending = true;
        inner.again = true;
        let claude = inner.claude.clone();
        self.tell_chosen(inner, who);
        if let Some(claude) = claude {
            claude.end();
            let end = Instant::now() + GONE_BY;
            while self.lock().claude.is_some() {
                if Instant::now() > end {
                    return Err(text(
                        "Claude Code не спря, затова нищо не е пуснато отново.",
                        "Claude Code did not stop, so nothing was started again.",
                    )
                    .into());
                }
                std::thread::sleep(PAUSE);
            }
        }
        if cut {
            let mut inner = self.lock();
            inner.sheet.push(Entry::Own(Own::Cut));
            self.tell(inner);
        }
        self.start(false)
    }

    /// The person chose in the turn that is over, and something works in the background: as with a
    /// press between two turns.
    fn takes_over_again(self: &Arc<Self>, run: u64) {
        let mut inner = self.lock();
        // Another turn can have begun, and then its end comes here again.
        if inner.run != run || !inner.takes_over() {
            return self.tell(inner);
        }
        if let Err(why) = self.begins_again(inner, Who::Person) {
            // Nobody waits for this answer, so it stands where the other faults of a start do.
            let mut inner = self.lock();
            if inner.top.problem.is_none() {
                inner.top().problem = Some(Problem::Start { why });
            }
            self.tell(inner);
        }
    }

    /// That the person approves is on the disk before anything else happens.
    fn tell_chosen(&self, inner: MutexGuard<'_, Inner>, who: Who) {
        self.tell(inner);
        if who == Who::Person {
            self.keep(false);
        }
    }

    /// Says after some seconds that Claude Code has not answered yet.
    fn waits_for_who(&self, run: u64, number: u64) {
        let talk = Weak::clone(&self.this);
        std::thread::spawn(move || {
            std::thread::sleep(CONFIRMED);
            let Some(talk) = talk.upgrade() else { return };
            talk.change(run, |inner| {
                if inner.asks_who == number && inner.top.asked_who.is_some() {
                    inner.top().late = true;
                }
            });
        });
    }

    /// See [`Talks::ask_limits`].
    fn asks_limits(&self, number: u64) -> bool {
        let inner = self.lock();
        // The model of another service has no such limits, and its key is no login of an account.
        let may = inner.quiet() && inner.top.service.is_none();
        let claude = inner.claude.as_ref().filter(|_| may);
        claude.is_some_and(|claude| claude.ask_usage(number).is_ok())
    }

    /// Ends the program and marks the conversation as being in a terminal. The number is given
    /// only when nothing of it runs here any more and the mark is on the disk.
    fn hand_over(&self) -> Result<String, String> {
        let mut inner = self.lock();
        if inner.handed() {
            return Err(text(
                "Този разговор вече е в терминал.",
                "This conversation is already in a terminal.",
            )
            .into());
        }
        if !inner.written {
            return Err(text(
                "В този разговор още нищо не е казано: няма какво да се предаде.",
                "Nothing has been said in this conversation yet: there is nothing to hand over.",
            )
            .into());
        }
        if inner.top.problem == Some(Problem::Gone) {
            return Err(no_longer().into());
        }
        if inner.top.server == Server::Starting || inner.turn_on() || inner.waiting() > 0 {
            return Err(text(
                "Claude Code още работи. Изчакай края на хода или го спри.",
                "Claude Code is still working. Wait for the end of the turn or stop it.",
            )
            .into());
        }
        let Some(open) = &mut inner.top().conversation else { return Err(gone().into()) };
        // From here on nothing is started and nothing is sent.
        open.handed = true;
        let (number, claude) = (open.id.clone(), inner.claude.clone());
        inner.ending = true;
        self.tell(inner);
        if let Some(claude) = claude {
            claude.close(POLITE);
            let end = Instant::now() + GONE_BY;
            while self.lock().claude.is_some() {
                if Instant::now() > end {
                    let mut inner = self.lock();
                    if let Some(open) = &mut inner.top().conversation {
                        open.handed = false;
                    }
                    self.tell(inner);
                    return Err(text(
                        "Claude Code не спря, затова разговорът остава тук.",
                        "Claude Code did not stop, so the conversation stays here.",
                    )
                    .into());
                }
                std::thread::sleep(PAUSE);
            }
        }
        let mut inner = self.lock();
        inner.top().rests = None;
        inner.sheet.push(Entry::Own(Own::Handed { back: false }));
        self.crossed(inner);
        Ok(number)
    }

    /// The conversation is here again. Nothing starts by that. In the terminal another one can have
    /// begun, and only the host knows its number.
    fn take_back(&self) -> Result<(), String> {
        let not_there =
            text("Този разговор не е в терминал.", "This conversation is not in a terminal.");
        if !self.lock().handed() {
            return Err(not_there.into());
        }
        // Not while the conversation is locked: the host may take its time.
        if let Some(now) = (self.find)() {
            *lock(&self.what) = Arc::new(now);
        }
        let what = self.what();
        let mut inner = self.lock();
        if !inner.handed() {
            return Err(not_there.into());
        }
        if let Some(open) = &mut inner.top().conversation {
            open.handed = false;
        }
        if inner.top.earlier.is_some() {
            inner.top().rests = Some(Rests::Returns);
        }
        if !inner.is_that_of(&what) {
            inner.sheet.push(Entry::Own(Own::Handed { back: true }));
        }
        self.crossed(inner);
        Ok(())
    }

    /// The conversation went to a terminal or came back from it: that is on the disk at once.
    fn crossed(&self, mut inner: MutexGuard<'_, Inner>) {
        inner.touched = true;
        inner.flush();
        inner.to_keep = false;
        drop(inner);
        self.keep(false);
    }

    /// Asks Claude Code to stop the turn. Nothing that waits is answered: Claude Code takes it
    /// back itself.
    fn stop(&self) -> Result<(), String> {
        let mut inner = self.lock();
        if !inner.turn_on() || inner.stop {
            return Ok(());
        }
        let Some(claude) = inner.claude.clone() else { return Ok(()) };
        // With what was added and not read yet: a stop begins no turn.
        claude.stop_all().map_err(said)?;
        inner.stop = true;
        // At once: the turn can still end well by itself.
        inner.queue.hold(Held::Stopped);
        inner.top().turn = Some(Turn::Stops);
        self.tell(inner);
        Ok(())
    }

    /// „Разреши“ and „Откажи“ of the person.
    fn decide(&self, number: u32, allows: bool, words: &str) -> Result<(), String> {
        let words = words.trim();
        self.settle(number, |asked| {
            let refused = if words.is_empty() { no_words() } else { words };
            match (&asked.of, allows) {
                (Of::Permission { .. }, true) => Ok((Waits::Accepted, Decision::Allow)),
                (Of::Permission { .. } | Of::Question { .. }, false) => {
                    Ok((Waits::Declined, Decision::Refuse(refused.into())))
                }
                (Of::Question { .. }, true) => Err(text(
                    "На въпрос се отговаря, не се разрешава.",
                    "A question is answered, not allowed.",
                )),
                (Of::Cannot, _) => Err(no_answer()),
            }
        })?;
        if !allows && !words.is_empty() {
            let mut inner = self.lock();
            inner.sheet.push(Entry::Own(Own::Words { words: words.into() }));
            self.tell(inner);
        }
        Ok(())
    }

    /// The same for what the person read outside the conversation: only when exactly that still waits.
    fn decide_seen(&self, seen: &Glance, allows: bool) -> Result<(), String> {
        let project = self.what().project.clone();
        let inner = self.lock();
        let now = inner.glance(&project).filter(|now| seen.is_still(now, allows));
        let now = now.filter(|now| !allows || now.may()).ok_or(desk_talk::other_by_now())?;
        let decided = match allows {
            true => (Waits::Accepted, Decision::Allow),
            false => (Waits::Declined, Decision::Refuse(no_words().into())),
        };
        self.settle_in(inner, now.number, |_| Ok(decided))
    }

    /// The answers of the person to a question of Claude, by the numbers of its parts.
    fn reply(&self, number: u32, answers: &BTreeMap<String, String>) -> Result<(), String> {
        self.settle(number, |asked| {
            let Of::Question { input } = &asked.of else {
                return Err(text("Това не е въпрос.", "This is not a question."));
            };
            let input = answered(input, answers).ok_or(text(
                "Липсва отговор на някой от въпросите.",
                "One of the questions has no answer.",
            ))?;
            Ok((Waits::Answered, Decision::AllowWith(input)))
        })?;
        Ok(())
    }

    /// Gives Claude Code what the person decided, once. **The only place in the panel from which
    /// a request for permission is answered**, and only [`Talk::decide`], [`Talk::decide_seen`] and
    /// [`Talk::reply`] come here.
    fn settle(
        &self,
        number: u32,
        how: impl FnOnce(&Asked) -> Result<(Waits, Decision), &'static str>,
    ) -> Result<(), String> {
        self.settle_in(self.lock(), number, how)
    }

    /// In the lock in which the request was looked at.
    fn settle_in(
        &self,
        mut inner: MutexGuard<'_, Inner>,
        number: u32,
        how: impl FnOnce(&Asked) -> Result<(Waits, Decision), &'static str>,
    ) -> Result<(), String> {
        let asked = inner.sheet.of(number).cloned().ok_or(gone())?;
        let claude = inner.claude.clone().ok_or(gone())?;
        if inner.stop {
            return Err(stops().into());
        }
        let (state, decision) = how(&asked)?;
        claude.answer(&asked.id, &decision).map_err(said)?;
        if let Of::Permission { tool_use: Some(id), .. } = &asked.of
            && state == Waits::Declined
            && let Some(one) = inner.uses.get_mut(id)
        {
            one.refused = true;
        }
        if let Decision::AllowWith(input) = &decision {
            // What is shown is what was sent.
            let given = input["answers"].clone();
            inner.sheet.change_asked(number, |entry| {
                let Entry::Question { parts, .. } = entry else { return };
                for part in parts {
                    part.answer = Some(words_of(&given[&part.text]));
                }
            });
        }
        inner.sheet.settled(number, state);
        self.tell(inner);
        Ok(())
    }

    /// The person lets Claude Code know that a request of an unknown kind has no answer here.
    fn cannot(&self, number: u32) -> Result<(), String> {
        let mut inner = self.lock();
        let asked = inner.sheet.of(number).cloned().ok_or(gone())?;
        let claude = inner.claude.clone().ok_or(gone())?;
        if !matches!(asked.of, Of::Cannot) {
            return Err(text("Това има отговор тук.", "This can be answered here.").into());
        }
        if inner.stop {
            return Err(stops().into());
        }
        claude.cannot_answer(&asked.id, no_answer()).map_err(said)?;
        inner.sheet.settled(number, Waits::Declined);
        self.tell(inner);
        Ok(())
    }

    /// Asks the program to end, and ends it if it does not.
    fn end(&self) {
        let mut inner = self.lock();
        inner.ending = true;
        let claude = inner.claude.clone();
        drop(inner);
        if let Some(claude) = claude {
            claude.close(POLITE);
        }
    }

    /// For good: nothing of it is heard any more.
    fn close(&self) {
        let mut inner = self.lock();
        inner.run += 1;
        inner.panel = None;
        if let Some(claude) = inner.claude.take() {
            claude.end();
        }
    }

    /// Nothing is told after this. `closed` tells that its place was closed.
    fn silence(&self, closed: bool) {
        let mut inner = self.lock();
        let told = inner.told.is_some();
        if let Some((window, place, to)) = inner.teller.take()
            && closed
            && told
        {
            let told = Told { window, place, now: None, why: None, first: None };
            let _ = to.send(News::Stands(told));
        }
    }
}

/// Takes what comes until the program has ended or the place was closed.
fn listen(talk: &Weak<Talk>, run: u64, events: &Receiver<Event>) {
    while let Ok(first) = events.recv() {
        let Some(talk) = talk.upgrade() else { return };
        let here = talk.change(run, |inner| {
            for event in std::iter::once(first).chain(events.try_iter()) {
                inner.take(event);
            }
            // It works in another way than the person chose: it goes on with nothing.
            let bad = matches!(
                inner.top.problem,
                Some(Problem::Mode { .. } | Problem::NotByItself { .. })
            );
            inner.claude.clone().filter(|_| bad)
        });
        let Some(bad) = here else { return };
        if let Some(claude) = bad {
            claude.end();
        }
        drop(talk);
        std::thread::sleep(PAUSE);
    }
}

/// An answer as it was sent, for the line that stays.
fn words_of(answer: &Value) -> String {
    let texts =
        answer.as_array().map(|all| all.iter().filter_map(Value::as_str).collect::<Vec<_>>());
    texts.map_or_else(|| answer.as_str().unwrap_or_default().into(), |all| all.join(", "))
}

/// A new number for a conversation, in the form of a random UUID. The standard library mixes
/// numbers of Windows into each state of its hashes; two that are the same are not to be expected.
fn new_number() -> String {
    let (a, b) = (RandomState::new().hash_one(1), RandomState::new().hash_one(2));
    let (a, b) = (a & !0xf000 | 0x4000, b & !(0b11 << 62) | 0b10 << 62);
    let (c, d, e, f) = (a >> 32, a >> 16 & 0xffff, a & 0xffff, b >> 48);
    format!("{c:08x}-{d:04x}-{e:04x}-{f:04x}-{:012x}", b & 0xffff_ffff_ffff)
}

/// The pictures of a message as the library takes them. An error names the picture and holds
/// nothing of it.
fn check(pictures: &[Picture]) -> Result<Vec<desk_claude::Picture>, String> {
    if pictures.len() > PICTURES {
        return Err(say!(
            "Картините в едно съобщение са най-много {PICTURES}.",
            "One message can have at most {PICTURES} pictures."
        ));
    }
    let of = |one: &Picture| {
        let no = |why: &str| {
            Err(say!(
                "Картината „{}“ не може да се изпрати. {why}",
                "The picture “{}” cannot be sent. {why}",
                one.name
            ))
        };
        let parts = one.url.strip_prefix("data:").and_then(|url| url.split_once(";base64,"));
        let Some((kind, data)) = parts.filter(|_| one.is_good()) else {
            return no(text(
                "Приемат се PNG, JPEG, GIF и WebP, до 8 MB всяка.",
                "PNG, JPEG, GIF and WebP are accepted, up to 8 MB each.",
            ));
        };
        desk_claude::Picture::new(kind, data).or_else(|error| no(&said(error)))
    };
    pictures.iter().map(of).collect()
}

/// A name of a model that can be no option and no second word.
fn is_name(name: &str) -> bool {
    let sign = |c: char| c.is_ascii_alphanumeric() || "-_.:/@[]".contains(c);
    (1..=200).contains(&name.len())
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name.chars().all(sign)
}

/// What is on the disk, with the person as the one who approves. Nothing when it is so already.
fn by_the_person(record: &Record) -> Option<String> {
    let Kept { mut head, entries, .. } = record.read().ok()??;
    if head.open.who() == Who::Person {
        return None;
    }
    head.open = With::of(head.open.open.clone(), head.open.effort(), Who::Person);
    head.going = false;
    Some(body(head, &entries))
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

/// By the rule of the library. A host that finds no program gives an empty path.
fn is_there(what: &What) -> bool {
    what.program.is_file()
}

/// An error of the library in words for the person. None of them holds a path or a text.
fn said(error: Error) -> String {
    match error {
        Error::ProgramNotAFullPath => {
            text("Пътят до Claude Code не е пълен.", "The path to Claude Code is not a full one.")
                .into()
        }
        Error::ProgramMissing => missing().into(),
        Error::NotAnExe => {
            text("Claude Code трябва да е програма .exe.", "Claude Code has to be an .exe program.")
                .into()
        }
        Error::FolderNotAFullPath => text(
            "Пътят до папката на проекта не е пълен.",
            "The path to the project folder is not a full one.",
        )
        .into(),
        Error::FolderMissing => {
            text("Папката на проекта я няма.", "The project folder is not there.").into()
        }
        Error::NotANumber => text(
            "Номерът на разговора има друга форма.",
            "The conversation number has another form.",
        )
        .into(),
        Error::NotAName => text(
            "Името на модела или на усилието има друга форма.",
            "The name of the model or of the effort has another form.",
        )
        .into(),
        Error::PictureKind => text(
            "Това не е PNG, JPEG, GIF или WebP, както пише за нея.",
            "It is not the PNG, JPEG, GIF or WebP that it says it is.",
        )
        .into(),
        Error::PictureBroken => text(
            "Файлът не е цял или размерът ѝ не се чете.",
            "The file is not whole, or the size of the picture cannot be read.",
        )
        .into(),
        Error::PictureTooLong => text(
            "Страната ѝ е над 8000 точки. Намали я и опитай пак.",
            "One side of it is over 8000 pixels. Make it smaller and try again.",
        )
        .into(),
        Error::TooLarge => text(
            "Съобщението с картините е над 32 MB. Махни някоя от тях.",
            "The message with the pictures is over 32 MB. Remove one of them.",
        )
        .into(),
        Error::Windows(Some(code)) => say!(
            "Windows отказа да пусне Claude Code, код {code}.",
            "Windows refused to start Claude Code, code {code}."
        ),
        Error::Windows(None) => {
            text("Windows отказа да пусне Claude Code.", "Windows refused to start Claude Code.")
                .into()
        }
        Error::NoWords => text("Няма написан текст.", "No text has been written.").into(),
        Error::NotAnInput => text(
            "Отговорът няма нужната форма и не е изпратен.",
            "The answer does not have the needed form and was not sent.",
        )
        .into(),
        Error::NotWaiting => gone().into(),
        Error::Ended => {
            text("Claude Code вече е спрял.", "Claude Code has already stopped.").into()
        }
    }
}

type Seat = (String, String);

pub struct Talks {
    open: Mutex<HashMap<Seat, Arc<Talk>>>,
    trusted: Arc<Trusted>,
    teller: Teller<Told>,
    folders: Option<Folders>,
    may: Option<May>,
    pays: Option<Pays>,
    around: Option<Around>,
    uses: Option<Uses>,
    /// Who approves in the next new conversation of a place that is not open: see [`Talks::will_approve`].
    next: Mutex<HashMap<String, Who>>,
    /// How many panels came until now. Each has a number of its own in all places: one from before
    /// the closing of its place leaves when another is already there.
    panels: AtomicU32,
}

impl Talks {
    /// `trusted` holds the folders in which the person let Claude Code be started.
    pub fn new(trusted: Trusted) -> Self {
        let trusted = Arc::new(trusted);
        Self {
            open: Mutex::default(),
            trusted,
            teller: Teller::default(),
            folders: None,
            may: None,
            pays: None,
            around: None,
            uses: None,
            next: Mutex::default(),
            panels: AtomicU32::new(0),
        }
    }

    /// `take` gets every change of how a conversation stands, in the order in which they came and
    /// on a thread of its own, so it may ask here again. A place that is closed is told too;
    /// the end of a window or of the program is not.
    pub fn telling(mut self, take: impl Fn(Told) + Send + 'static) -> Self {
        self.teller.telling(take);
        self
    }

    /// `take` gets the window, the place, and each file that a session wrote or command that ended
    /// there, on the thread of [`Talks::telling`] and in one order with what is told there: all that a
    /// turn did comes before the word that it is over. A command that still ran at the end of its turn
    /// is told then. What stands in a conversation that is opened again is not told.
    pub fn doing(mut self, take: impl Fn(&str, &str, Deed) + Send + 'static) -> Self {
        self.teller.doing(take);
        self
    }

    /// From now on each conversation is kept on the disk as it is shown: when a turn begins and
    /// ends, when a request begins to wait and when it no longer does, when the place, the
    /// window or the program is closed, and at [`Talks::keep`]. `folders` says where, for a
    /// window and a place, or nothing when it is not to be kept.
    pub fn keeping(
        mut self,
        folders: impl Fn(&str, &str) -> Option<Keep> + Send + Sync + 'static,
    ) -> Self {
        self.folders = Some(Arc::new(folders));
        self
    }

    /// From now on `may` is asked before each start of Claude Code, with the window and the place:
    /// whether the account of this conversation is the right one. It is asked after the question
    /// about the folder, right before the start, so what it says is of this moment. Until it says yes
    /// nothing is started, and after a no [`Problem::Account`] stands there. It is called on a thread
    /// that may wait. It must not ask here about its own place.
    pub fn asking(mut self, may: impl Fn(&str, &str) -> bool + Send + Sync + 'static) -> Self {
        self.may = Some(Arc::new(may));
        self
    }

    /// From now on `pays` is asked before each message, with the window and the place: whether one
    /// more may be sent. The host knows which of them are paid. The words of a no are for the person; the message stays where it was typed, or on the
    /// queue. What has begun goes on. It is called on a thread that may wait, and must not ask here
    /// about its own place.
    pub fn paying(
        mut self,
        pays: impl Fn(&str, &str) -> Result<(), String> + Send + Sync + 'static,
    ) -> Self {
        self.pays = Some(Arc::new(pays));
        self
    }

    /// From now on `around` is called just before each start of Claude Code, with the place, and may
    /// change the variables. What it gives is called just after the start, and gives what is dropped
    /// when that program has ended, in whatever way; one that ends slowly can be dropped after the
    /// next start of the same place. Both are called on a thread that may wait, and must not ask
    /// here about their own place.
    pub fn around(
        mut self,
        around: impl Fn(&str, &mut Vec<(OsString, OsString)>) -> After + Send + Sync + 'static,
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

    /// The conversation of this place, for a panel that is on the page. If there is none yet, what
    /// was kept is shown, and only when nothing was kept and `how` lets it, `what` is started,
    /// after the question about its folder. `panel` gets everything first and then what changes, and
    /// says whether anybody still listens. Returns the number for [`Talks::leave`].
    ///
    /// A `what` whose program is not a file starts nothing: [`Top::missing`] says it, and `what`
    /// is asked again when the panel comes back and at each [`Talks::start`]. It may not ask here
    /// about its own place.
    pub fn open(
        &self,
        owner: &str,
        place: &str,
        how: Opening,
        what: impl Fn() -> Option<What> + Send + Sync + 'static,
        panel: impl Fn(Update) -> bool + Send + 'static,
    ) -> Result<u32, String> {
        let (talk, going) = self.at(owner, place, how, what)?;
        // Every time: the panel before this one can have left before it was told, and a page that is
        // loaded again knows nothing. Whoever writes it is waited for, so not under the other lock.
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
        drop(inner);
        if let Some(going) = going {
            // The host may take its time: meanwhile this place and the others can be used.
            std::thread::spawn(move || talk.go(going));
        }
        Ok(number)
    }

    /// For [`Talks::hand_over`] of a conversation that may not have been on the page yet: it is there
    /// then, at rest. A panel that shows it goes on showing it, and nothing starts.
    pub fn rest_at(
        &self,
        owner: &str,
        place: &str,
        what: impl Fn() -> Option<What> + Send + Sync + 'static,
    ) -> Result<(), String> {
        let how = Opening { waits: true, ..Opening::default() };
        self.at(owner, place, how, what).map(drop)
    }

    /// The conversation of this place, opened if it was not, and what starts it then.
    fn at(
        &self,
        owner: &str,
        place: &str,
        how: Opening,
        what: impl Fn() -> Option<What> + Send + Sync + 'static,
    ) -> Result<(Arc<Talk>, Option<Going>), String> {
        let mut open = lock(&self.open);
        let key = (owner.to_owned(), place.to_owned());
        let mut going = None;
        let talk = match open.get(&key) {
            Some(talk) => {
                let talk = Arc::clone(talk);
                if talk.lock().top.missing {
                    talk.look();
                }
                talk
            }
            None => {
                let now = what().ok_or(text("Това не е в списъка.", "This is not in the list."))?;
                let there = is_there(&now);
                let teller = self.teller.to().map(|to| (owner.into(), place.into(), to));
                let counts = self.uses.clone().map(|uses| (place.into(), uses));
                let mut inner = Inner { teller, counts, ..Inner::default() };
                inner.top.missing = !there;
                inner.top.service.clone_from(&now.service);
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
                let may = self.may.clone().map(|may| -> Box<dyn Fn() -> bool + Send + Sync> {
                    let (window, place) = key.clone();
                    Box::new(move || may(&window, &place))
                });
                let pays = self.pays.clone().map(|pays| -> Box<dyn Fn() -> _ + Send + Sync> {
                    let (window, place) = key.clone();
                    Box::new(move || pays(&window, &place))
                });
                let around = self.around.clone().map(|around| (place.into(), around));
                let talk = Arc::new_cyclic(|this| Talk {
                    inner: Mutex::new(inner),
                    what: Mutex::new(Arc::new(now)),
                    find: Box::new(what),
                    may,
                    pays,
                    around,
                    trusted: Arc::clone(&self.trusted),
                    record,
                    this: this.clone(),
                });
                talk.rest();
                let next = lock(&self.next).remove(place);
                let nothing = {
                    let mut inner = talk.lock();
                    let empty = inner.top.earlier.is_none() && inner.top.unread.is_none();
                    let nothing = inner.top.rests == Some(Rests::New) && empty;
                    // With another service the person approves, whatever was chosen before it.
                    let may = nothing && inner.top.service.is_none();
                    if let Some(who) = next.filter(|_| may) {
                        inner.top.who = who;
                    }
                    nothing
                };
                if !how.waits && there && nothing {
                    going = talk.begin(true)?;
                }
                open.insert(key, Arc::clone(&talk));
                talk
            }
        };
        Ok((talk, going))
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

    /// Goes on with the conversation of this place, after the question about the folder. When nothing
    /// was said in one, or with `fresh`, a new one begins. While it is in a terminal nothing does.
    pub fn start(&self, owner: &str, place: &str, fresh: bool) -> Result<(), String> {
        self.get(owner, place)?.start(fresh)
    }

    /// The answer of the person to [`Top::asks_trust`]. A "yes" is remembered for the folder, and
    /// Claude Code is started.
    pub fn trust(&self, owner: &str, place: &str, yes: bool) -> Result<(), String> {
        self.get(owner, place)?.trust(yes)
    }

    pub fn say(&self, owner: &str, place: &str, text: &str) -> Result<(), String> {
        self.say_with(owner, place, text.into())
    }

    /// Nothing goes when one of the pictures or of the files cannot.
    pub fn say_with(&self, owner: &str, place: &str, letter: Letter) -> Result<(), String> {
        self.get(owner, place)?.say_in(None, letter)
    }

    /// Adds a message to the turn that goes on.
    pub fn add(&self, owner: &str, place: &str, letter: Letter) -> Result<(), String> {
        self.get(owner, place)?.add(letter)
    }

    /// Keeps a message for the end of the turn that goes on. It goes by itself only when that
    /// turn ends well and nothing in it waits for the person; [`Top::queued`] says why it stays.
    pub fn queue(&self, owner: &str, place: &str, message: Later) -> Result<(), String> {
        self.get(owner, place)?.queue(message)
    }

    /// Takes it off again and gives it back. When it stands somewhere else, [`Talks::moved`] says so.
    pub fn unqueue(&self, owner: &str, place: &str) -> Result<Later, String> {
        self.get(owner, place)?.unqueue()
    }

    /// What became of the message that was sent with this name ([`Letter::mark`], or that of a message for
    /// the queue): how its own turn ended, its last answer and the files that it wrote. Nothing when it is
    /// not in the conversation, such as after a new one was begun. A place that is not open is read
    /// from the disk. The answer goes to whoever asked and nowhere else.
    pub fn outcome(&self, owner: &str, place: &str, mark: &str) -> Result<Option<Outcome>, String> {
        if let Ok(talk) = self.get(owner, place) {
            let inner = talk.lock();
            let here = desk_talk::outcome(inner.sheet.entries(), inner.turn_on(), mark);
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

    /// Files of the project by some letters of their path.
    pub fn find_files(&self, owner: &str, place: &str, letters: &str) -> Result<Search, String> {
        let what = self.get(owner, place)?.what();
        Ok(named::find(&what.project, letters))
    }

    /// The number of the conversation of this place that went to a terminal, and who approves in it.
    pub fn handed(&self, place: &str) -> Option<(String, Who)> {
        let open = lock(&self.open);
        let talk = open.iter().find(|((_, one), _)| one == place).map(|(_, talk)| Arc::clone(talk));
        drop(open);
        let talk = talk?;
        let inner = talk.lock();
        let open = inner.top.conversation.as_ref().filter(|open| open.handed)?;
        Some((open.id.clone(), inner.top.who))
    }

    /// Who approves in this place: in the conversation that is open, else in the next new one, when that
    /// is known. While it changes, of the two the one that asks.
    pub fn approver(&self, place: &str) -> Option<Who> {
        let open = lock(&self.open);
        let talk = open.iter().find(|((_, one), _)| one == place).map(|(_, talk)| Arc::clone(talk));
        drop(open);
        match talk {
            Some(talk) => Some(talk.lock().who_kept()),
            None => lock(&self.next).get(place).copied(),
        }
    }

    /// Who approves in the conversation that begins when this place is opened again and nothing is kept
    /// of it. So a new conversation keeps the choice also when the host closes and forgets the one
    /// before it. Only for this run of the program: after it the person approves.
    pub fn will_approve(&self, place: &str, who: Option<Who>) {
        let mut next = lock(&self.next);
        match who {
            Some(who) => next.insert(place.into(), who),
            None => next.remove(place),
        };
    }

    /// The file that the window points at, by its whole path or its path in the project.
    pub fn name_file(&self, owner: &str, place: &str, path: &str) -> Result<Found, String> {
        let what = self.get(owner, place)?.what();
        Ok(files::pointed(&what.project, path)?.0)
    }

    /// The bytes of a picture of the project.
    pub fn project_picture(
        &self,
        owner: &str,
        place: &str,
        path: &str,
    ) -> Result<Vec<u8>, NotGiven> {
        let what = self.get(owner, place).map_err(NotGiven::Words)?.what();
        let (_, real) =
            files::pointed(&what.project, path).map_err(|why| NotGiven::Words(why.into()))?;
        drops::picture(&real).map_err(NotGiven::Taken)
    }

    /// Before a start: with what it will be made, both parts anew. In a conversation: one of the
    /// two, which goes as a message of the person.
    pub fn choose(&self, owner: &str, place: &str, choice: Choice) -> Result<(), String> {
        self.get(owner, place)?.choose(choice)
    }

    /// Who approves what Claude Code wants to do in this conversation. It is never changed in the
    /// middle of a turn. Not for a host: only the person decides it, with a press.
    pub fn approves(&self, owner: &str, place: &str, who: Who) -> Result<(), String> {
        self.get(owner, place)?.approves(who)
    }

    /// For the host, when it opens a terminal for this conversation: ends the program, marks the
    /// conversation as being in a terminal, and gives the number for `claude --resume`. Until
    /// [`Talks::take_back`] nothing is started here for it, also after the window was closed.
    pub fn hand_over(&self, owner: &str, place: &str) -> Result<String, String> {
        self.get(owner, place)?.hand_over()
    }

    /// For the host alone, when that terminal has ended.
    pub fn take_back(&self, owner: &str, place: &str) -> Result<(), String> {
        self.get(owner, place)?.take_back()
    }

    /// The person allows exactly what was asked, once.
    pub fn allow(&self, owner: &str, place: &str, number: u32) -> Result<(), String> {
        self.get(owner, place)?.decide(number, true, "")
    }

    /// The person refuses a request or a question. Claude reads the words, if there are any.
    pub fn refuse(&self, owner: &str, place: &str, number: u32, words: &str) -> Result<(), String> {
        self.get(owner, place)?.decide(number, false, words)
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

    /// The person lets Claude Code know that its request of an unknown kind has no answer here.
    pub fn cannot(&self, owner: &str, place: &str, number: u32) -> Result<(), String> {
        self.get(owner, place)?.cannot(number)
    }

    /// Asks Claude Code to stop the turn. What waits is not answered by this.
    pub fn stop(&self, owner: &str, place: &str) -> Result<(), String> {
        self.get(owner, place)?.stop()
    }

    /// Ends the program with everything it started. The conversation stays to be read.
    pub fn end(&self, owner: &str, place: &str) -> Result<(), String> {
        self.get(owner, place)?.end();
        Ok(())
    }

    /// Ends the program and forgets the conversation here. Claude Code keeps its own copy.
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

    /// Those in which nothing was started yet are not among them, unless the person is asked
    /// about the folder.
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

    /// What the first that waits for the person is about, in a short text, or nothing when none
    /// waits. It can hold a word of the conversation: for the window and not for a log.
    pub fn asks(&self, owner: &str, place: &str) -> Option<String> {
        let talk = self.get(owner, place).ok()?;
        talk.lock().asks()
    }

    /// The same whole, when it can be answered without opening the conversation: see [`Glance`].
    pub fn glance(&self, owner: &str, place: &str) -> Option<Glance> {
        let talk = self.get(owner, place).ok()?;
        let project = talk.what().project.clone();
        let inner = talk.lock();
        inner.glance(&project)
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

    /// What Claude Code has said of the limits of the account in this conversation, each kind once.
    pub fn limits(&self, owner: &str, place: &str) -> Vec<crate::view::Limit> {
        let talk = self.get(owner, place);
        talk.map(|talk| talk.lock().top.limits.clone()).unwrap_or_default()
    }

    /// Asks Claude Code in this conversation how much of the limits of its account is used. No message goes
    /// to the model, and nothing of it is shown in the conversation. `false`: it was not asked, because
    /// nothing runs here, or something goes on. The answer comes with `number` in [`Talks::usage`], and
    /// may never come: how long to wait is for the host to say, and how often to ask.
    pub fn ask_limits(&self, owner: &str, place: &str, number: u64) -> bool {
        self.get(owner, place).is_ok_and(|talk| talk.asks_limits(number))
    }

    /// The last answer to [`Talks::ask_limits`], with the number of the question. Nothing in the place of
    /// the numbers: Claude Code refused, or its answer has a form that is not known.
    pub fn usage(&self, owner: &str, place: &str) -> Option<(u64, Option<Usage>)> {
        self.get(owner, place).ok()?.lock().usage.clone()
    }

    fn close_where(&self, told: bool, which: impl Fn(&Seat) -> bool) {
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
        // After all the programs: the disk may take its time.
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
    fn a_new_number_has_the_form_of_a_random_uuid() {
        let all: std::collections::BTreeSet<_> = (0..1000).map(|_| new_number()).collect();
        assert_eq!(all.len(), 1000);
        for one in all {
            let parts: Vec<_> = one.split('-').map(str::len).collect();
            assert_eq!(parts, [8, 4, 4, 4, 12], "{one}");
            assert!(one.as_bytes()[14] == b'4' && b"89ab".contains(&one.as_bytes()[19]), "{one}");
        }
    }
}
