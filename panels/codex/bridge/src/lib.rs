//! A conversation with Codex outside a terminal, as a Tauri plugin. The web side gives a name
//! and gets the conversation; which program that is, with which folder and account, is
//! decided by the function given to [`init`]. Who approves is decided here: the person, until they choose
//! another for a conversation.

#![cfg(windows)]

mod around;
#[cfg(test)]
mod committed;
mod git;
mod inside;
mod kept;
#[cfg(test)]
mod running;
mod talk;
mod trust;
mod untried;
mod view;

pub use around::{After, Guard, Holds, Load};
pub use desk_codex::{Approvals, Decision, Me, Sandbox, Start};
pub use desk_talk::kept::{Keep, LARGEST as LARGEST_KEPT};
pub use desk_talk::search::{End as SaidEnd, Found as SaidPlace, Portion as SaidPart};
pub use desk_talk::{
    Act, Ask, By, Change, Deed, Drag, Earlier, Fallen, Fill, Found, Glance, Held, How, LastTurn,
    Line, Mark, Message, Named, NotGiven, NotTaken, Other, Outcome, Picture, Place, Queued, Ran,
    Request, Rests, Search, Sent, Server, Spot, Stage, Turn, Waits, Wrote,
};
pub use inside::{Inside, Several};
pub use kept::{is_kept, remove_kept};
pub use talk::{Heard, Opening, PastList, PastOne, Picked, SaidCopy, Standing, Talks, Told, What};
pub use view::{
    Approves, AsksTrust, Branch, Choice, Commit, Credits, Decided, Doing, Entry, Form, Gone, Got,
    Hold, Letter, Limit, Limits, Offer, Open, Own, Piece, Problem, Repository, Reviewable,
    Reviewed, Skill, Spending, Top, Update, Wanted, Who, Window,
};

use around::Around;
use desk_costs::{Says, Uses};
use desk_talk::drops::{self, Drops};
use desk_words::{say, text};
use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use tauri::ipc::{Channel, Response};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{
    AppHandle, DragDropEvent, Manager, RunEvent, Runtime, State, Url, Webview, WebviewEvent,
    WindowEvent, async_runtime,
};

type List = Arc<dyn Fn(&str) -> Option<What> + Send + Sync>;

struct Codexes {
    talks: Arc<Talks>,
    list: List,
    opener: Opener,
    /// The page of each window that wants to hear how its conversations stand.
    watchers: Mutex<HashMap<String, Channel<Vec<Standing>>>>,
    drops: Drops,
    /// The page of each window that takes what is dropped on it.
    takers: Mutex<HashMap<String, Channel<Drag>>>,
}

impl Codexes {
    /// Gives the page of this window all its conversations. The lock keeps an older picture
    /// from coming after a newer one.
    fn show(&self, window: &str, new: Option<Channel<Vec<Standing>>>) {
        let mut watchers = self.watchers.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(new) = new {
            watchers.insert(window.into(), new);
        }
        if let Some(page) = watchers.get(window)
            && page.send(self.talks.standing(window)).is_err()
        {
            watchers.remove(window);
        }
    }

    fn dragged(&self, window: &str, event: &DragDropEvent) {
        let spot = |at: &tauri::PhysicalPosition<f64>| [at.x, at.y];
        let heard = match event {
            DragDropEvent::Enter { position, .. } | DragDropEvent::Over { position } => {
                drops::Heard::Over { at: spot(position) }
            }
            DragDropEvent::Drop { position, paths } => {
                drops::Heard::Dropped { at: spot(position), paths }
            }
            DragDropEvent::Leave => drops::Heard::Gone,
            _ => return,
        };
        let mut takers = self.takers.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(page) = takers.get(window)
            && page.send(self.drops.hears(window, heard)).is_err()
        {
            takers.remove(window);
        }
    }
}

type Tell<R> = Box<dyn Fn(&AppHandle<R>, &Told) + Send>;
type Did<R> = Box<dyn Fn(&AppHandle<R>, &str, &str, &Deed) + Send>;
type May<R> = Box<dyn Fn(&AppHandle<R>, &str, &str, Heard) -> bool + Send + Sync>;
type Kept<R> = Box<dyn Fn(&AppHandle<R>, &str, &str) -> Choice + Send + Sync>;
type Chosen<R> = Box<dyn Fn(&AppHandle<R>, &str, &str, &Choice) + Send + Sync>;
type Folders<R> = Box<dyn Fn(&AppHandle<R>, &str, &str) -> Option<Keep> + Send + Sync>;
type Opener = Box<dyn Fn(&str) -> Result<(), String> + Send + Sync>;

/// How the panel is joined to a window: what must be given is in [`Setup::new`], and each of
/// the others adds one thing that the host wants to do itself.
pub struct Setup<R: Runtime> {
    me: Me,
    list: List,
    told: Option<Tell<R>>,
    did: Option<Did<R>>,
    may: Option<May<R>>,
    keeper: Option<(Kept<R>, Chosen<R>)>,
    folders: Option<Folders<R>>,
    uses: Option<Uses>,
    around: Option<Around>,
    answers: Option<PathBuf>,
    untried: Option<PathBuf>,
    opener: Opener,
}

impl<R: Runtime> Setup<R> {
    /// `me` is how the program presents itself to Codex. `list` turns a name into what is
    /// started, or into nothing if the name is not on the list. For a program that is not on this
    /// computer it gives an empty path: then what was kept is shown, and it is asked again later.
    /// See [`Talks::open_where`].
    pub fn new(me: Me, list: impl Fn(&str) -> Option<What> + Send + Sync + 'static) -> Self {
        let opener = |address: &str| desk_codex::open_address(address).map_err(|e| e.to_string());
        let (list, opener) = (Arc::new(list), Box::new(opener));
        Self {
            me,
            list,
            told: None,
            did: None,
            may: None,
            keeper: None,
            folders: None,
            uses: None,
            around: None,
            answers: None,
            untried: None,
            opener,
        }
    }

    /// `told` hears every change of how a conversation stands, one after another, on a thread
    /// that is not the one of the window.
    pub fn telling(mut self, told: impl Fn(&AppHandle<R>, &Told) + Send + 'static) -> Self {
        self.told = Some(Box::new(told));
        self
    }

    /// `did` hears of each file that a conversation wrote and of each command that ended in it, with
    /// the window and the place, on the same thread and in one order with `told`: see
    /// [`Talks::doing`].
    pub fn doing(
        mut self,
        did: impl Fn(&AppHandle<R>, &str, &str, &Deed) + Send + 'static,
    ) -> Self {
        self.did = Some(Box::new(did));
        self
    }

    /// `may` hears what Codex says of the login, for the window and the place that it is given,
    /// and says whether that conversation may go on: see [`Talks::asking`].
    pub fn asking(
        mut self,
        may: impl Fn(&AppHandle<R>, &str, &str, Heard) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.may = Some(Box::new(may));
        self
    }

    /// The host keeps the model and the effort that the person chose for a place, and gives
    /// them back when the place is opened again: see [`Talks::choosing`].
    pub fn choosing(
        mut self,
        kept: impl Fn(&AppHandle<R>, &str, &str) -> Choice + Send + Sync + 'static,
        chosen: impl Fn(&AppHandle<R>, &str, &str, &Choice) + Send + Sync + 'static,
    ) -> Self {
        self.keeper = Some((Box::new(kept), Box::new(chosen)));
        self
    }

    /// Each conversation is kept on the disk, in the folder that `folders` gives for a window and
    /// a place, and is shown again after the closing: see [`Talks::keeping`].
    pub fn keeping(
        mut self,
        folders: impl Fn(&AppHandle<R>, &str, &str) -> Option<Keep> + Send + Sync + 'static,
    ) -> Self {
        self.folders = Some(Box::new(folders));
        self
    }

    /// `opener` opens the address of a link in place of the browser of Windows. It gets only
    /// `http` and `https`, after the person said yes to that same address.
    pub fn opening(
        mut self,
        opener: impl Fn(&str) -> Result<(), String> + Send + Sync + 'static,
    ) -> Self {
        self.opener = Box::new(opener);
        self
    }

    /// `around` is called just before each start of a server for a conversation, with the place and
    /// its first arguments, and may change the variables; what it gives is called just after the start, and that gives what
    /// is dropped when the server has ended: see [`Talks::around`].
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

    /// The answers about what a project has set for Codex are kept in this file: see [`Talks::trusting`].
    pub fn trusting(mut self, file: PathBuf) -> Self {
        self.answers = Some(file);
        self
    }

    /// That the person has let in a Codex that was not tried is kept in this file: see [`Talks::letting_in`].
    pub fn letting_in(mut self, file: PathBuf) -> Self {
        self.untried = Some(file);
        self
    }

    /// `uses` hears what each conversation has used, with its place: see [`Talks::counting`].
    pub fn counting(mut self, uses: impl Fn(&str, Says) + Send + Sync + 'static) -> Self {
        self.uses = Some(Arc::new(uses));
        self
    }

    pub fn build(self) -> TauriPlugin<R> {
        let Self {
            me,
            list,
            told,
            did,
            may,
            keeper,
            folders,
            uses,
            around,
            answers,
            untried,
            opener,
        } = self;
        Builder::new("desk-conversation")
            .invoke_handler(tauri::generate_handler![
                open,
                leave,
                start,
                say,
                decide,
                reply,
                account_seen,
                approves,
                trust,
                let_in,
                stop,
                end,
                close,
                standing,
                watch,
                models,
                skills,
                choose,
                compact,
                open_link,
                add,
                queue,
                outcome,
                unqueue,
                find_files,
                reviewable,
                review,
                typed,
                keep,
                forget,
                watch_drops,
                take_dropped,
                past,
                open_past,
                past_over,
                find_said,
                more_said,
                said_over,
                read_said,
                name_file,
                project_picture
            ])
            .setup(move |app, _| {
                let handle = app.clone();
                let mut talks = Talks::telling(me, move |one| {
                    if let Some(told) = &told {
                        told(&handle, &one);
                    }
                    handle.state::<Codexes>().show(&one.window, None);
                });
                if let Some(did) = did {
                    let handle = app.clone();
                    talks =
                        talks.doing(move |window, place, deed| did(&handle, window, place, &deed));
                }
                if let Some(may) = may {
                    let handle = app.clone();
                    talks = talks
                        .asking(move |window, place, heard| may(&handle, window, place, heard));
                }
                if let Some((kept, chosen)) = keeper {
                    let (a, b) = (app.clone(), app.clone());
                    talks = talks.choosing(
                        move |window, place| kept(&a, window, place),
                        move |window, place, choice| chosen(&b, window, place, choice),
                    );
                }
                if let Some(uses) = uses {
                    talks = talks.counting(move |place, says| uses(place, says));
                }
                if let Some(folders) = folders {
                    let handle = app.clone();
                    talks = talks.keeping(move |window, place| folders(&handle, window, place));
                }
                if let Some(around) = around {
                    talks = talks
                        .around(move |place, given, variables| around(place, given, variables));
                }
                if let Some(file) = answers {
                    talks = talks.trusting(file);
                }
                if let Some(file) = untried {
                    talks = talks.letting_in(file);
                }
                app.manage(Codexes {
                    talks: Arc::new(talks),
                    list,
                    opener,
                    watchers: Mutex::default(),
                    drops: Drops::default(),
                    takers: Mutex::default(),
                });
                Ok(())
            })
            .on_event(|app, event| {
                let codexes = app.state::<Codexes>();
                match event {
                    RunEvent::WindowEvent { label, event: WindowEvent::Destroyed, .. } => {
                        codexes.talks.close_of(label);
                        codexes.drops.forget(label);
                    }
                    // A window with one page tells it as its own, one with several as theirs.
                    RunEvent::WindowEvent {
                        label, event: WindowEvent::DragDrop(event), ..
                    }
                    | RunEvent::WebviewEvent {
                        label, event: WebviewEvent::DragDrop(event), ..
                    } => codexes.dragged(label, event),
                    RunEvent::Exit => codexes.talks.close_all(),
                    _ => {}
                }
            })
            .build()
    }
}

/// [`Setup`] with nothing more than what must be given.
pub fn init<R: Runtime>(
    me: Me,
    list: impl Fn(&str) -> Option<What> + Send + Sync + 'static,
) -> TauriPlugin<R> {
    Setup::new(me, list).build()
}

/// [`Setup`] with [`Setup::telling`].
pub fn init_telling<R: Runtime>(
    me: Me,
    list: impl Fn(&str) -> Option<What> + Send + Sync + 'static,
    told: impl Fn(&AppHandle<R>, &Told) + Send + 'static,
) -> TauriPlugin<R> {
    Setup::new(me, list).telling(told).build()
}

/// [`Setup`] with [`Setup::telling`] and [`Setup::asking`].
pub fn init_asking<R: Runtime>(
    me: Me,
    list: impl Fn(&str) -> Option<What> + Send + Sync + 'static,
    told: impl Fn(&AppHandle<R>, &Told) + Send + 'static,
    may: impl Fn(&AppHandle<R>, &str, &str, Heard) -> bool + Send + Sync + 'static,
) -> TauriPlugin<R> {
    Setup::new(me, list).telling(told).asking(may).build()
}

/// What the conversation of this place asks the person now, in a short text, or nothing when
/// nothing waits: for a list of what waits. The one who hears `told` may ask from there.
pub fn asks<R: Runtime>(app: &AppHandle<R>, window: &str, place: &str) -> Option<String> {
    app.state::<Codexes>().talks.asks(window, place)
}

/// What waits there, whole, when it can be answered without opening the conversation, and the answer.
pub fn glance<R: Runtime>(app: &AppHandle<R>, window: &str, place: &str) -> Option<Glance> {
    app.state::<Codexes>().talks.glance(window, place)
}

/// It waits for Codex: not on the thread of the window. See [`Talks::decide_seen`].
pub fn decide_seen<R: Runtime>(
    app: &AppHandle<R>,
    window: &str,
    place: &str,
    seen: &Glance,
    allows: bool,
) -> Result<(), String> {
    app.state::<Codexes>().talks.decide_seen(window, place, seen, allows)
}

/// How much of its limits the account has used, as the conversation of this place knows it, or nothing
/// when it was not told or the account waits for the person. The one who hears `told` may ask from
/// there.
pub fn limits<R: Runtime>(app: &AppHandle<R>, window: &str, place: &str) -> Option<Limits> {
    app.state::<Codexes>().talks.limits(window, place)
}

/// As if this was dragged over the window or dropped on it: for a trial, which has no hand to
/// drop with. In a window of Tauri the plugin hears it by itself.
pub fn dragged<R: Runtime>(app: &AppHandle<R>, window: &str, event: &DragDropEvent) {
    app.state::<Codexes>().dragged(window, event);
}

type Answer<T = ()> = Result<T, String>;

/// Away from the thread of the window: a call to Codex waits for its answer.
async fn apart<R: Runtime, T: Send + 'static>(
    webview: &Webview<R>,
    what: impl FnOnce(&Talks, &str) -> Answer<T> + Send + 'static,
) -> Answer<T> {
    let talks = Arc::clone(&webview.state::<Codexes>().talks);
    let owner = webview.label().to_owned();
    async_runtime::spawn_blocking(move || what(&talks, &owner)).await.map_err(|e| e.to_string())?
}

/// `waits` and `keep` are those of [`Opening`]. What was kept is read from the disk.
#[tauri::command]
async fn open<R: Runtime>(
    webview: Webview<R>,
    place: String,
    name: String,
    panel: Channel<Update>,
    waits: Option<bool>,
    keep: Option<bool>,
) -> Answer<u32> {
    let usual = Opening::default();
    let how = Opening { waits: waits.unwrap_or(usual.waits), keep: keep.unwrap_or(usual.keep) };
    let from = webview.clone();
    apart(&webview, move |t, owner| {
        let list = Arc::clone(&from.state::<Codexes>().list);
        let send = move |update| panel.send(update).is_ok();
        t.open_where(owner, &place, how, move || list(&name), send)
    })
    .await
}

/// What is typed in the line and not sent. `moved`: the message that was taken off the queue is
/// where the person wants it.
#[tauri::command]
async fn typed<R: Runtime>(
    webview: Webview<R>,
    place: String,
    line: Line,
    moved: Option<bool>,
) -> Answer {
    apart(&webview, move |t, owner| match moved {
        Some(true) => t.moved(owner, &place, line),
        _ => t.typed(owner, &place, line),
    })
    .await
}

/// Keeps all conversations of this window now. Gives the places that could not be written.
#[tauri::command]
async fn keep<R: Runtime>(webview: Webview<R>) -> Answer<Vec<String>> {
    apart(&webview, |t, owner| Ok(t.keep(owner))).await
}

/// Removes what is kept of this place.
#[tauri::command]
async fn forget<R: Runtime>(webview: Webview<R>, place: String) -> Answer {
    apart(&webview, move |t, owner| t.forget(owner, &place)).await
}

#[tauri::command]
fn leave<R: Runtime>(webview: Webview<R>, codexes: State<'_, Codexes>, place: String, panel: u32) {
    codexes.talks.leave(webview.label(), &place, panel);
}

#[tauri::command]
async fn start<R: Runtime>(webview: Webview<R>, place: String, fresh: bool) -> Answer {
    apart(&webview, move |t, owner| t.start(owner, &place, fresh)).await
}

#[tauri::command]
#[expect(clippy::too_many_arguments)]
async fn say<R: Runtime>(
    webview: Webview<R>,
    place: String,
    text: String,
    pictures: Option<Vec<Picture>>,
    skills: Option<Vec<String>>,
    files: Option<Vec<Named>>,
    above: Option<bool>,
    under: Option<Approves>,
    mark: Option<String>,
) -> Answer {
    let mark = Mark::given(mark)?;
    let above = above.unwrap_or_default();
    let letter = Letter { above, under, mark, ..letter(text, pictures, skills, files) };
    apart(&webview, move |t, owner| t.say_with(owner, &place, letter)).await
}

fn letter(
    text: String,
    pictures: Option<Vec<Picture>>,
    skills: Option<Vec<String>>,
    files: Option<Vec<Named>>,
) -> Letter {
    Letter {
        text,
        pictures: pictures.unwrap_or_default(),
        skills: skills.unwrap_or_default(),
        files: files.unwrap_or_default(),
        ..Letter::default()
    }
}

/// For the turn that goes on.
#[tauri::command]
async fn add<R: Runtime>(
    webview: Webview<R>,
    place: String,
    text: String,
    pictures: Option<Vec<Picture>>,
    skills: Option<Vec<String>>,
    files: Option<Vec<Named>>,
) -> Answer {
    let letter = letter(text, pictures, skills, files);
    apart(&webview, move |t, owner| t.add(owner, &place, letter)).await
}

/// For the end of the turn that goes on.
#[tauri::command]
async fn queue<R: Runtime>(
    webview: Webview<R>,
    place: String,
    line: Line,
    pictures: Vec<Picture>,
    mark: Option<String>,
) -> Answer {
    let mark = Mark::given(mark)?;
    apart(&webview, move |t, owner| t.queue(owner, &place, Message { line, pictures, mark })).await
}

/// What became of the message that was sent with this name: see [`Talks::outcome`].
#[tauri::command]
async fn outcome<R: Runtime>(
    webview: Webview<R>,
    place: String,
    mark: String,
) -> Answer<Option<Outcome>> {
    apart(&webview, move |t, owner| t.outcome(owner, &place, &mark)).await
}

#[tauri::command]
async fn unqueue<R: Runtime>(webview: Webview<R>, place: String) -> Answer<Message> {
    apart(&webview, move |t, owner| t.unqueue(owner, &place)).await
}

#[tauri::command]
async fn find_files<R: Runtime>(
    webview: Webview<R>,
    place: String,
    letters: String,
) -> Answer<Search> {
    apart(&webview, move |t, owner| t.find_files(owner, &place, &letters)).await
}

#[tauri::command]
async fn models<R: Runtime>(webview: Webview<R>, place: String) -> Answer<Vec<Offer>> {
    apart(&webview, move |t, owner| t.models(owner, &place)).await
}

#[tauri::command]
async fn skills<R: Runtime>(webview: Webview<R>, place: String) -> Answer<Vec<Skill>> {
    apart(&webview, move |t, owner| t.skills(owner, &place)).await
}

#[tauri::command]
async fn choose<R: Runtime>(
    webview: Webview<R>,
    place: String,
    model: Option<String>,
    effort: Option<String>,
) -> Answer {
    let choice = Choice { model, effort };
    apart(&webview, move |t, owner| t.choose(owner, &place, choice)).await
}

#[tauri::command]
async fn compact<R: Runtime>(webview: Webview<R>, place: String) -> Answer {
    apart(&webview, move |t, owner| t.compact(owner, &place)).await
}

#[tauri::command]
async fn reviewable<R: Runtime>(webview: Webview<R>, place: String) -> Answer<Reviewable> {
    apart(&webview, move |t, owner| t.reviewable(owner, &place)).await
}

#[tauri::command]
async fn review<R: Runtime>(webview: Webview<R>, place: String, wanted: Wanted) -> Answer {
    apart(&webview, move |t, owner| t.review(owner, &place, wanted)).await
}

/// A part of the list of earlier conversations; `after` is the `next` of the part before.
#[tauri::command]
async fn past<R: Runtime>(
    webview: Webview<R>,
    place: String,
    after: Option<String>,
) -> Answer<PastList> {
    apart(&webview, move |t, owner| t.past(owner, &place, after.as_deref())).await
}

#[tauri::command]
async fn open_past<R: Runtime>(
    webview: Webview<R>,
    place: String,
    id: String,
    sure: bool,
) -> Answer<Picked> {
    apart(&webview, move |t, owner| t.open_past(owner, &place, &id, sure)).await
}

/// The list is closed.
#[tauri::command]
async fn past_over<R: Runtime>(webview: Webview<R>, place: String) -> Answer {
    apart(&webview, move |t, owner| {
        t.past_over(owner, &place);
        Ok(())
    })
    .await
}

/// Begins a search in what was said in the kept conversations, and gives its number. The one before
/// it is called off.
#[tauri::command]
async fn find_said<R: Runtime>(webview: Webview<R>, place: String, words: String) -> Answer<u32> {
    apart(&webview, move |t, owner| t.find_said(owner, &place, &words)).await
}

/// Waits for the next part of it. Nothing when it was called off.
#[tauri::command]
async fn more_said<R: Runtime>(
    webview: Webview<R>,
    place: String,
    number: u32,
) -> Answer<Option<SaidPart>> {
    apart(&webview, move |t, owner| t.more_said(owner, &place, number)).await
}

/// Calls it off.
#[tauri::command]
async fn said_over<R: Runtime>(webview: Webview<R>, place: String) -> Answer {
    apart(&webview, move |t, owner| {
        t.said_over(owner, &place);
        Ok(())
    })
    .await
}

/// The kept conversation of the place `of`, to be read. Nothing starts.
#[tauri::command]
async fn read_said<R: Runtime>(webview: Webview<R>, place: String, of: String) -> Answer<SaidCopy> {
    apart(&webview, move |t, owner| t.read_said(owner, &place, &of)).await
}

/// Opens the address of a link that the person said yes to.
#[tauri::command]
async fn open_link<R: Runtime>(webview: Webview<R>, address: String) -> Answer {
    let address = web_address(&address)
        .ok_or(text("Това не е адрес на страница.", "This is not the address of a page."))?;
    async_runtime::spawn_blocking(move || {
        let opened = (webview.state::<Codexes>().opener)(&address);
        opened.map_err(|why| {
            say!("Адресът не беше отворен: {why}", "The address was not opened: {why}")
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The same address, if it is one of the network and stands exactly as it is read: what the
/// person saw is what is opened.
fn web_address(given: &str) -> Option<String> {
    let read = Url::parse(given).ok()?;
    let web = matches!(read.scheme(), "http" | "https") && read.has_host();
    (web && read.as_str() == given).then(|| given.into())
}

#[tauri::command]
async fn decide<R: Runtime>(
    webview: Webview<R>,
    place: String,
    number: u32,
    decision: String,
) -> Answer {
    let decision = match decision.as_str() {
        "accept" => Decision::Accept,
        "decline" => Decision::Decline,
        "cancel" => Decision::Cancel,
        _ => return Err(text("Няма такова решение.", "There is no such decision.").into()),
    };
    apart(&webview, move |t, owner| t.decide(owner, &place, number, decision)).await
}

#[tauri::command]
async fn reply<R: Runtime>(
    webview: Webview<R>,
    place: String,
    number: u32,
    answers: BTreeMap<String, String>,
) -> Answer {
    apart(&webview, move |t, owner| t.reply(owner, &place, number, &answers)).await
}

/// `yes`: nothing takes an earlier answer back.
#[tauri::command]
async fn trust<R: Runtime>(webview: Webview<R>, place: String, yes: Option<bool>) -> Answer {
    apart(&webview, move |t, owner| t.trust(owner, &place, yes)).await
}

#[tauri::command]
async fn let_in<R: Runtime>(webview: Webview<R>, place: String) -> Answer {
    apart(&webview, move |t, owner| t.let_in(owner, &place)).await
}

#[tauri::command]
async fn account_seen<R: Runtime>(webview: Webview<R>, place: String) -> Answer {
    apart(&webview, move |t, owner| t.account_seen(owner, &place)).await
}

#[tauri::command]
async fn approves<R: Runtime>(
    webview: Webview<R>,
    place: String,
    to: Approves,
    sure: bool,
) -> Answer {
    apart(&webview, move |t, owner| t.approves(owner, &place, to, sure)).await
}

#[tauri::command]
async fn stop<R: Runtime>(webview: Webview<R>, place: String) -> Answer {
    apart(&webview, move |t, owner| t.stop(owner, &place)).await
}

#[tauri::command]
async fn end<R: Runtime>(webview: Webview<R>, place: String) -> Answer {
    apart(&webview, move |t, owner| t.end(owner, &place)).await
}

#[tauri::command]
async fn close<R: Runtime>(webview: Webview<R>, place: String) -> Answer {
    apart(&webview, move |t, owner| {
        t.close(owner, &place);
        Ok(())
    })
    .await
}

#[tauri::command]
async fn standing<R: Runtime>(webview: Webview<R>) -> Answer<Vec<Standing>> {
    apart(&webview, |t, owner| Ok(t.standing(owner))).await
}

/// From now on `page` gets what `standing` gives: at once, and after each change. One for a
/// window; a page that was loaded again takes the place of the one before it.
#[tauri::command]
async fn watch<R: Runtime>(webview: Webview<R>, page: Channel<Vec<Standing>>) -> Answer {
    async_runtime::spawn_blocking(move || {
        webview.state::<Codexes>().show(webview.label(), Some(page));
    })
    .await
    .map_err(|e| e.to_string())
}

/// From now on this page is told what is dragged over its window and dropped on it.
#[tauri::command]
fn watch_drops<R: Runtime>(webview: Webview<R>, codexes: State<'_, Codexes>, page: Channel<Drag>) {
    let mut takers = codexes.takers.lock().unwrap_or_else(PoisonError::into_inner);
    takers.insert(webview.label().into(), page);
}

/// The picture with this number of the last drop, as it is on the disk.
#[tauri::command]
async fn take_dropped<R: Runtime>(webview: Webview<R>, number: u32) -> Result<Response, NotTaken> {
    let take = move || webview.state::<Codexes>().drops.take(webview.label(), number);
    let bytes = async_runtime::spawn_blocking(take).await.map_err(|_| NotTaken::Unread)??;
    Ok(Response::new(bytes))
}

/// A file of the project that the window points at, as [`find_files`] gives one.
#[tauri::command]
async fn name_file<R: Runtime>(webview: Webview<R>, place: String, path: String) -> Answer<Found> {
    apart(&webview, move |t, owner| t.name_file(owner, &place, &path)).await
}

/// A picture of the project that the window points at, as it is on the disk.
#[tauri::command]
async fn project_picture<R: Runtime>(
    webview: Webview<R>,
    place: String,
    path: String,
) -> Result<Response, NotGiven> {
    let talks = Arc::clone(&webview.state::<Codexes>().talks);
    let owner = webview.label().to_owned();
    let read = move || talks.project_picture(&owner, &place, &path);
    let bytes = async_runtime::spawn_blocking(read)
        .await
        .map_err(|_| NotGiven::Taken(NotTaken::Unread))??;
    Ok(Response::new(bytes))
}

#[cfg(test)]
mod tests {
    use super::web_address;

    #[test]
    fn only_an_address_that_reads_as_it_was_shown_is_opened() {
        for good in ["https://example.com/", "http://example.com/a?b=%D1%8F#c"] {
            assert_eq!(web_address(good).as_deref(), Some(good));
        }
        for bad in [
            "file:///C:/Windows/System32/calc.exe",
            "javascript:alert(1)",
            "ms-settings:about",
            "C:\\Windows\\System32\\calc.exe",
            "calc.exe",
            "",
            // These are read as something else than they look like.
            " https://example.com/",
            "https://example.com",
            "https:example.com/",
            "https://example.com/a/../b",
            "https://EXAMPLE.com/",
            "https://exa\nmple.com/",
            "https://пример.example/",
            "https://example.com\\@evil.example/",
        ] {
            assert_eq!(web_address(bad), None, "{bad}");
        }
    }
}
