//! A conversation with Claude Code beside its terminal, as a Tauri plugin. The web side gives a
//! name and gets the conversation; which program that is, with which folder and account, is
//! decided by the function given to [`Setup::new`]. Who approves is chosen by the person, with a press,
//! and there are two answers: the person, or Claude Code by itself.

#![cfg(windows)]

mod around;
mod files;
mod inside;
mod kept;
mod talk;
mod trust;
mod view;

pub use around::{After, Guard, Holds, Load};
pub use desk_claude::{Of, Percent, Usage};
pub use desk_talk::kept::{Keep, LARGEST as LARGEST_KEPT};
pub use desk_talk::{
    Act, Ask, By, Change, Deed, Drag, Earlier, Found, Glance, Held, How, LastTurn, Line, Mark,
    Message, Named, NotGiven, NotTaken, Other, Outcome, Picture, Queued, Ran, Request, Rests,
    Search, Sent, Server, Spot, Stage, Turn, Waits, Wrote,
};
pub use inside::{Inside, Others, Several, servers_of};
pub use kept::{handed_from, is_kept, kept_who, remove_kept};
pub use talk::{First, Letter, Opening, Standing, Talks, Told, What};
pub use trust::Trusted;
pub use view::{Choice, Command, Entry, Limit, Model, Open, Own, Problem, Top, Update, Who};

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
type Opener = Box<dyn Fn(&str) -> Result<(), String> + Send + Sync>;
type Tell<R> = Box<dyn Fn(&AppHandle<R>, &Told) + Send>;
type Did<R> = Box<dyn Fn(&AppHandle<R>, &str, &str, &Deed) + Send>;
type Folders<R> = Box<dyn Fn(&AppHandle<R>, &str, &str) -> Option<Keep> + Send + Sync>;
type May<R> = Box<dyn Fn(&AppHandle<R>, &str, &str) -> bool + Send + Sync>;
type Pays = Box<dyn Fn(&str, &str) -> Result<(), String> + Send + Sync>;

struct Claudes {
    talks: Arc<Talks>,
    list: List,
    opener: Opener,
    /// The page of each window that wants to hear how its conversations stand.
    watchers: Mutex<HashMap<String, Channel<Vec<Standing>>>>,
    drops: Drops,
    /// The page of each window that takes what is dropped on it.
    takers: Mutex<HashMap<String, Channel<Drag>>>,
}

impl Claudes {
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

/// How the panel is joined to a window: what must be given is in [`Setup::new`], and each of
/// the others adds one thing that the host wants to do itself.
pub struct Setup<R: Runtime> {
    list: List,
    trusted: Trusted,
    opener: Opener,
    told: Option<Tell<R>>,
    did: Option<Did<R>>,
    folders: Option<Folders<R>>,
    uses: Option<Uses>,
    may: Option<May<R>>,
    pays: Option<Pays>,
    around: Option<Around>,
}

impl<R: Runtime> Setup<R> {
    /// `list` turns a name into what is started, or into nothing if the name is not on the list.
    /// For a program that is not on this computer it gives an empty path. `trusted` is the
    /// file that remembers in which folders the person let Claude Code be started. `opener` opens
    /// the address of a link; it gets only `http` and `https`, after the person said yes to that
    /// same address.
    pub fn new(
        list: impl Fn(&str) -> Option<What> + Send + Sync + 'static,
        trusted: PathBuf,
        opener: impl Fn(&str) -> Result<(), String> + Send + Sync + 'static,
    ) -> Self {
        let (list, opener) = (Arc::new(list), Box::new(opener));
        let trusted = Trusted::at(trusted);
        Self {
            list,
            trusted,
            opener,
            told: None,
            did: None,
            folders: None,
            uses: None,
            may: None,
            pays: None,
            around: None,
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

    /// Each conversation is kept on the disk, in the folder that `folders` gives for a window and
    /// a place, and is shown again after the closing: see [`Talks::keeping`].
    pub fn keeping(
        mut self,
        folders: impl Fn(&AppHandle<R>, &str, &str) -> Option<Keep> + Send + Sync + 'static,
    ) -> Self {
        self.folders = Some(Box::new(folders));
        self
    }

    /// `may` is asked before each start of Claude Code, with the window and the place, and says
    /// whether it may be started for the account of that conversation: see [`Talks::asking`].
    pub fn asking(
        mut self,
        may: impl Fn(&AppHandle<R>, &str, &str) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.may = Some(Box::new(may));
        self
    }

    /// `pays` is asked before each message, with the window and the place, and says why it may not be
    /// sent: see [`Talks::paying`].
    pub fn paying(
        mut self,
        pays: impl Fn(&str, &str) -> Result<(), String> + Send + Sync + 'static,
    ) -> Self {
        self.pays = Some(Box::new(pays));
        self
    }

    /// `around` is called just before each start of Claude Code, with the place, and may
    /// change the variables; what it gives is called just after the start, and that gives what is
    /// dropped when the program has ended: see [`Talks::around`].
    pub fn around(
        mut self,
        around: impl Fn(&str, &mut Vec<(OsString, OsString)>) -> After + Send + Sync + 'static,
    ) -> Self {
        self.around = Some(Arc::new(around));
        self
    }

    /// `uses` hears what each conversation has used, with its place: see [`Talks::counting`].
    pub fn counting(mut self, uses: impl Fn(&str, Says) + Send + Sync + 'static) -> Self {
        self.uses = Some(Arc::new(uses));
        self
    }

    pub fn build(self) -> TauriPlugin<R> {
        let Self { list, trusted, opener, told, did, folders, uses, may, pays, around } = self;
        Builder::new("desk-claude-talk")
            .invoke_handler(tauri::generate_handler![
                open,
                leave,
                start,
                trust,
                say,
                decide,
                reply,
                cannot,
                stop,
                end,
                close,
                standing,
                watch,
                open_link,
                typed,
                keep,
                forget,
                add,
                queue,
                unqueue,
                outcome,
                choose,
                approves,
                find_files,
                name_file,
                project_picture,
                watch_drops,
                take_dropped,
                hand_over,
                take_back
            ])
            .setup(move |app, _| {
                let handle = app.clone();
                let mut talks = Talks::new(trusted).telling(move |one| {
                    if let Some(told) = &told {
                        told(&handle, &one);
                    }
                    handle.state::<Claudes>().show(&one.window, None);
                });
                if let Some(did) = did {
                    let handle = app.clone();
                    talks =
                        talks.doing(move |window, place, deed| did(&handle, window, place, &deed));
                }
                if let Some(uses) = uses {
                    talks = talks.counting(move |place, says| uses(place, says));
                }
                if let Some(folders) = folders {
                    let handle = app.clone();
                    talks = talks.keeping(move |window, place| folders(&handle, window, place));
                }
                if let Some(may) = may {
                    let handle = app.clone();
                    talks = talks.asking(move |window, place| may(&handle, window, place));
                }
                if let Some(pays) = pays {
                    talks = talks.paying(pays);
                }
                if let Some(around) = around {
                    talks = talks.around(move |place, variables| around(place, variables));
                }
                let talks = Arc::new(talks);
                app.manage(Claudes {
                    talks,
                    list,
                    opener,
                    watchers: Mutex::default(),
                    drops: Drops::default(),
                    takers: Mutex::default(),
                });
                Ok(())
            })
            .on_event(|app, event| {
                let claudes = app.state::<Claudes>();
                match event {
                    RunEvent::WindowEvent { label, event: WindowEvent::Destroyed, .. } => {
                        claudes.talks.close_of(label);
                        claudes.drops.forget(label);
                    }
                    // A window with one page tells it as its own, one with several as theirs.
                    RunEvent::WindowEvent {
                        label, event: WindowEvent::DragDrop(event), ..
                    }
                    | RunEvent::WebviewEvent {
                        label, event: WebviewEvent::DragDrop(event), ..
                    } => claudes.dragged(label, event),
                    RunEvent::Exit => claudes.talks.close_all(),
                    _ => {}
                }
            })
            .build()
    }
}

/// What the conversation of this place asks the person now, in a short text, or nothing when
/// nothing waits: for a list of what waits. The one who hears `told` may ask from there.
pub fn asks<R: Runtime>(app: &AppHandle<R>, window: &str, place: &str) -> Option<String> {
    app.state::<Claudes>().talks.asks(window, place)
}

/// What waits there, whole, when it can be answered without opening the conversation, and the answer.
pub fn glance<R: Runtime>(app: &AppHandle<R>, window: &str, place: &str) -> Option<Glance> {
    app.state::<Claudes>().talks.glance(window, place)
}

/// It waits for Claude Code: not on the thread of the window. See [`Talks::decide_seen`].
pub fn decide_seen<R: Runtime>(
    app: &AppHandle<R>,
    window: &str,
    place: &str,
    seen: &Glance,
    allows: bool,
) -> Result<(), String> {
    app.state::<Claudes>().talks.decide_seen(window, place, seen, allows)
}

/// What Claude Code has said of the limits of the account in the conversation of this place. The one
/// who hears `told` may ask from there.
pub fn limits<R: Runtime>(app: &AppHandle<R>, window: &str, place: &str) -> Vec<Limit> {
    app.state::<Claudes>().talks.limits(window, place)
}

/// See [`Talks::ask_limits`] and [`Talks::usage`].
pub fn ask_limits<R: Runtime>(app: &AppHandle<R>, window: &str, place: &str, number: u64) -> bool {
    app.state::<Claudes>().talks.ask_limits(window, place, number)
}

pub fn usage<R: Runtime>(
    app: &AppHandle<R>,
    window: &str,
    place: &str,
) -> Option<(u64, Option<Usage>)> {
    app.state::<Claudes>().talks.usage(window, place)
}

/// As if this was dragged over the window or dropped on it: for a trial, which has no hand to
/// drop with. In a window of Tauri the plugin hears it by itself.
pub fn dragged<R: Runtime>(app: &AppHandle<R>, window: &str, event: &DragDropEvent) {
    app.state::<Claudes>().dragged(window, event);
}

/// The number of the conversation of this place that went to a terminal, and who approves in it, while
/// it is open here. After the closing: [`handed_from`].
pub fn handed<R: Runtime>(app: &AppHandle<R>, place: &str) -> Option<(String, Who)> {
    app.state::<Claudes>().talks.handed(place)
}

/// Who approves in this place: see [`Talks::approver`]. For what is only on the disk: [`kept_who`].
pub fn approver<R: Runtime>(app: &AppHandle<R>, place: &str) -> Option<Who> {
    app.state::<Claudes>().talks.approver(place)
}

/// Who approves in the next new conversation of this place: see [`Talks::will_approve`].
pub fn will_approve<R: Runtime>(app: &AppHandle<R>, place: &str, who: Option<Who>) {
    app.state::<Claudes>().talks.will_approve(place, who);
}

type Answer<T = ()> = Result<T, String>;

/// Away from the thread of the window: Windows or the disk may take their time.
async fn apart<R: Runtime, T: Send + 'static>(
    webview: &Webview<R>,
    what: impl FnOnce(&Talks, &str) -> Answer<T> + Send + 'static,
) -> Answer<T> {
    let talks = Arc::clone(&webview.state::<Claudes>().talks);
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
    let list = Arc::clone(&webview.state::<Claudes>().list);
    let send = move |update| panel.send(update).is_ok();
    apart(&webview, move |t, owner| t.open(owner, &place, how, move || list(&name), send)).await
}

#[tauri::command]
fn leave<R: Runtime>(webview: Webview<R>, claudes: State<'_, Claudes>, place: String, panel: u32) {
    claudes.talks.leave(webview.label(), &place, panel);
}

#[tauri::command]
async fn start<R: Runtime>(webview: Webview<R>, place: String, fresh: bool) -> Answer {
    apart(&webview, move |t, owner| t.start(owner, &place, fresh)).await
}

/// The press of the person under the question about the folder.
#[tauri::command]
async fn trust<R: Runtime>(webview: Webview<R>, place: String, yes: bool) -> Answer {
    apart(&webview, move |t, owner| t.trust(owner, &place, yes)).await
}

#[tauri::command]
async fn say<R: Runtime>(
    webview: Webview<R>,
    place: String,
    text: String,
    pictures: Option<Vec<Picture>>,
    files: Option<Vec<Named>>,
    above: Option<bool>,
    mark: Option<String>,
) -> Answer {
    let mark = Mark::given(mark)?;
    let letter = Letter {
        text,
        pictures: pictures.unwrap_or_default(),
        files: files.unwrap_or_default(),
        above: above.unwrap_or_default(),
        mark,
    };
    apart(&webview, move |t, owner| t.say_with(owner, &place, letter)).await
}

/// For the turn that goes on.
#[tauri::command]
async fn add<R: Runtime>(
    webview: Webview<R>,
    place: String,
    text: String,
    pictures: Option<Vec<Picture>>,
    files: Option<Vec<Named>>,
) -> Answer {
    let letter = Letter {
        text,
        pictures: pictures.unwrap_or_default(),
        files: files.unwrap_or_default(),
        above: false,
        mark: None,
    };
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

/// The model and the effort: see [`Talks::choose`].
#[tauri::command]
async fn choose<R: Runtime>(webview: Webview<R>, place: String, choice: Choice) -> Answer {
    apart(&webview, move |t, owner| t.choose(owner, &place, choice)).await
}

/// Who approves: see [`Talks::approves`].
#[tauri::command]
async fn approves<R: Runtime>(webview: Webview<R>, place: String, who: Who) -> Answer {
    apart(&webview, move |t, owner| t.approves(owner, &place, who)).await
}

#[tauri::command]
async fn find_files<R: Runtime>(
    webview: Webview<R>,
    place: String,
    letters: String,
) -> Answer<Search> {
    apart(&webview, move |t, owner| t.find_files(owner, &place, &letters)).await
}

/// A file that the window points at, for a message.
#[tauri::command]
async fn name_file<R: Runtime>(webview: Webview<R>, place: String, path: String) -> Answer<Found> {
    apart(&webview, move |t, owner| t.name_file(owner, &place, &path)).await
}

#[tauri::command]
async fn project_picture<R: Runtime>(
    webview: Webview<R>,
    place: String,
    path: String,
) -> Result<Response, NotGiven> {
    let talks = Arc::clone(&webview.state::<Claudes>().talks);
    let owner = webview.label().to_owned();
    async_runtime::spawn_blocking(move || talks.project_picture(&owner, &place, &path))
        .await
        .map_err(|e| NotGiven::Words(e.to_string()))?
        .map(Response::new)
}

/// From now on this page is told what is dragged over its window and dropped on it.
#[tauri::command]
fn watch_drops<R: Runtime>(webview: Webview<R>, claudes: State<'_, Claudes>, page: Channel<Drag>) {
    let mut takers = claudes.takers.lock().unwrap_or_else(PoisonError::into_inner);
    takers.insert(webview.label().into(), page);
}

/// The bytes of a picture that was dropped last on this window, once.
#[tauri::command]
async fn take_dropped<R: Runtime>(webview: Webview<R>, number: u32) -> Result<Response, NotTaken> {
    async_runtime::spawn_blocking(move || {
        webview.state::<Claudes>().drops.take(webview.label(), number)
    })
    .await
    .map_err(|_| NotTaken::Unread)?
    .map(Response::new)
}

/// For the window and not for the panel: see [`Talks::hand_over`]. `name` is as for `open`: the
/// conversation need not have been on the page.
#[tauri::command]
async fn hand_over<R: Runtime>(webview: Webview<R>, place: String, name: String) -> Answer<String> {
    let list = Arc::clone(&webview.state::<Claudes>().list);
    let hands = move |t: &Talks, owner: &str| {
        t.rest_at(owner, &place, move || list(&name))?;
        t.hand_over(owner, &place)
    };
    apart(&webview, hands).await
}

/// For the window and not for the panel: see [`Talks::take_back`].
#[tauri::command]
async fn take_back<R: Runtime>(webview: Webview<R>, place: String) -> Answer {
    apart(&webview, move |t, owner| t.take_back(owner, &place)).await
}

/// The press of the person on a card. `words` go only with a refusal. „Спри хода“ answers
/// nothing: it stops the turn, and Claude Code takes back what it asked.
#[tauri::command]
async fn decide<R: Runtime>(
    webview: Webview<R>,
    place: String,
    number: u32,
    decision: String,
    words: Option<String>,
) -> Answer {
    let words = words.unwrap_or_default();
    apart(&webview, move |t, owner| match decision.as_str() {
        "accept" => t.allow(owner, &place, number),
        "decline" => t.refuse(owner, &place, number, &words),
        "cancel" => t.stop(owner, &place),
        _ => Err(text("Няма такова решение.", "There is no such decision.").into()),
    })
    .await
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

#[tauri::command]
async fn cannot<R: Runtime>(webview: Webview<R>, place: String, number: u32) -> Answer {
    apart(&webview, move |t, owner| t.cannot(owner, &place, number)).await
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
async fn standing<R: Runtime>(webview: Webview<R>) -> Answer<Vec<Standing>> {
    apart(&webview, |t, owner| Ok(t.standing(owner))).await
}

/// From now on `page` gets what `standing` gives: at once, and after each change. One for a
/// window; a page that was loaded again takes the place of the one before it.
#[tauri::command]
async fn watch<R: Runtime>(webview: Webview<R>, page: Channel<Vec<Standing>>) -> Answer {
    async_runtime::spawn_blocking(move || {
        webview.state::<Claudes>().show(webview.label(), Some(page));
    })
    .await
    .map_err(|e| e.to_string())
}

/// Opens the address of a link that the person said yes to.
#[tauri::command]
async fn open_link<R: Runtime>(webview: Webview<R>, address: String) -> Answer {
    let address = web_address(&address)
        .ok_or(text("Това не е адрес на страница.", "This is not the address of a page."))?;
    async_runtime::spawn_blocking(move || {
        let opened = (webview.state::<Claudes>().opener)(&address);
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
            "calc.exe",
            "",
            " https://example.com/",
            "https://example.com",
            "https://example.com/a/../b",
            "https://EXAMPLE.com/",
            "https://пример.example/",
        ] {
            assert_eq!(web_address(bad), None, "{bad}");
        }
    }
}
