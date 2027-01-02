//! A conversation with OpenCode and a paid model, as a Tauri plugin. The web side gives a name and gets
//! the conversation; which program that is, with which folder, model and key, is decided by the function
//! given to [`Setup::new`]. The person approves, always, and nothing starts by itself.

#![cfg(windows)]

mod allowed;
mod diff;
// The same search as for Claude Code, from one file. How a file is named in a message is another way.
#[cfg_attr(not(test), expect(dead_code, reason = "only `find` is of use here"))]
#[path = "../../../claude/bridge/src/files.rs"]
mod files;
mod kept;
mod talk;
mod view;

pub use allowed::Allowed;
pub use desk_opencode::{
    Address, After, AsksItself, Before, Begins, CHECKED_VERSION, Goal, Holds, Load, Model,
    Patience, Price, Server as To, Service, keys, own, own_variables, secret,
};
pub use desk_talk::kept::{Keep, LARGEST as LARGEST_KEPT};
pub use desk_talk::{
    By, Change, Drag, Earlier, Fallen, Found, Glance, LastTurn, Line, Mark, Named, NotGiven,
    NotTaken, Other, Outcome, Picture, Request, Rests, Search, Sent, Server, Spot, Turn, Waits,
};
pub use kept::{is_kept, remove_kept};
pub use talk::{Decision, Key, Let, MaySend, Opening, Standing, Talks, Told, What};
pub use view::{About, Doing, Entry, Letter, Open, Own, Paid, Problem, Spent, Top, Update};

use desk_costs::{Says, Uses};
use desk_talk::drops::{self, Drops};
use desk_words::{say as words, text};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use tauri::ipc::{Channel, Response};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{
    AppHandle, DragDropEvent, Manager, RunEvent, Runtime, State, Url, Webview, WebviewEvent,
    WindowEvent, async_runtime,
};

type List = Arc<dyn Fn(&str) -> Option<What> + Send + Sync>;
type Tell<R> = Box<dyn Fn(&AppHandle<R>, &Told) + Send>;
type Folders<R> = Box<dyn Fn(&AppHandle<R>, &str, &str) -> Option<Keep> + Send + Sync>;
type Opener = Box<dyn Fn(&str) -> Result<(), String> + Send + Sync>;

struct Codes {
    talks: Arc<Talks>,
    list: List,
    opener: Opener,
    /// The page of each window that wants to hear how its conversations stand.
    watchers: Mutex<HashMap<String, Channel<Vec<Standing>>>>,
    drops: Drops,
    /// The page of each window that takes what is dropped on it.
    takers: Mutex<HashMap<String, Channel<Drag>>>,
}

impl Codes {
    /// Gives the page of this window all its conversations. The lock keeps an older picture from
    /// coming after a newer one.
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

/// How the panel is joined to a window: what must be given is in [`Setup::new`], and each of the others
/// adds one thing that the host wants to do itself.
pub struct Setup<R: Runtime> {
    list: List,
    opener: Opener,
    told: Option<Tell<R>>,
    folders: Option<Folders<R>>,
    uses: Option<Uses>,
}

impl<R: Runtime> Setup<R> {
    /// `list` turns a name into what is started, or into nothing if the name is not on the list. For a
    /// program that is not on this computer it gives an empty path: then what was kept is shown, and it
    /// is asked again later. `opener` opens the address of a link. It gets only `http` and `https`,
    /// after the person said yes to that same address.
    pub fn new(
        list: impl Fn(&str) -> Option<What> + Send + Sync + 'static,
        opener: impl Fn(&str) -> Result<(), String> + Send + Sync + 'static,
    ) -> Self {
        Self {
            list: Arc::new(list),
            opener: Box::new(opener),
            told: None,
            folders: None,
            uses: None,
        }
    }

    /// `told` hears every change of how a conversation stands, one after another, on a thread that is
    /// not the one of the window.
    pub fn telling(mut self, told: impl Fn(&AppHandle<R>, &Told) + Send + 'static) -> Self {
        self.told = Some(Box::new(told));
        self
    }

    /// Each conversation is kept on the disk, in the folder that `folders` gives for a window and a
    /// place, and is shown again after the closing: see [`Talks::keeping`].
    pub fn keeping(
        mut self,
        folders: impl Fn(&AppHandle<R>, &str, &str) -> Option<Keep> + Send + Sync + 'static,
    ) -> Self {
        self.folders = Some(Box::new(folders));
        self
    }

    /// `uses` hears what each conversation has used, with its place: see [`Talks::counting`].
    pub fn counting(mut self, uses: impl Fn(&str, Says) + Send + Sync + 'static) -> Self {
        self.uses = Some(Arc::new(uses));
        self
    }

    pub fn build(self) -> TauriPlugin<R> {
        let Self { list, opener, told, folders, uses } = self;
        Builder::new("desk-opencode-talk")
            .invoke_handler(tauri::generate_handler![
                open,
                leave,
                start,
                say,
                outcome,
                decide,
                take_back,
                stop,
                end,
                close,
                standing,
                watch,
                open_link,
                find_files,
                name_file,
                project_picture,
                typed,
                keep,
                forget,
                watch_drops,
                take_dropped
            ])
            .setup(move |app, _| {
                let handle = app.clone();
                let mut talks = Talks::telling(move |one| {
                    if let Some(told) = &told {
                        told(&handle, &one);
                    }
                    handle.state::<Codes>().show(&one.window, None);
                });
                if let Some(uses) = uses {
                    talks = talks.counting(move |place, says| uses(place, says));
                }
                if let Some(folders) = folders {
                    let handle = app.clone();
                    talks = talks.keeping(move |window, place| folders(&handle, window, place));
                }
                app.manage(Codes {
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
                let codes = app.state::<Codes>();
                match event {
                    RunEvent::WindowEvent { label, event: WindowEvent::Destroyed, .. } => {
                        codes.talks.close_of(label);
                        codes.drops.forget(label);
                    }
                    // A window with one page tells it as its own, one with several as theirs.
                    RunEvent::WindowEvent {
                        label, event: WindowEvent::DragDrop(event), ..
                    }
                    | RunEvent::WebviewEvent {
                        label, event: WebviewEvent::DragDrop(event), ..
                    } => codes.dragged(label, event),
                    RunEvent::Exit => codes.talks.close_all(),
                    _ => {}
                }
            })
            .build()
    }
}

/// What the conversation of this place asks the person now, in a short text, or nothing when nothing
/// waits: for a list of what waits. The one who hears `told` may ask from there.
pub fn asks<R: Runtime>(app: &AppHandle<R>, window: &str, place: &str) -> Option<String> {
    app.state::<Codes>().talks.asks(window, place)
}

/// What waits there, whole, when it can be answered without opening the conversation, and the answer.
pub fn glance<R: Runtime>(app: &AppHandle<R>, window: &str, place: &str) -> Option<Glance> {
    app.state::<Codes>().talks.glance(window, place)
}

/// It waits for OpenCode: not on the thread of the window. See [`Talks::decide_seen`].
pub fn decide_seen<R: Runtime>(
    app: &AppHandle<R>,
    window: &str,
    place: &str,
    seen: &Glance,
    allows: bool,
) -> Result<(), String> {
    app.state::<Codes>().talks.decide_seen(window, place, seen, allows)
}

type Answer<T = ()> = Result<T, String>;

/// Away from the thread of the window: a call can wait for OpenCode to start.
async fn apart<R: Runtime, T: Send + 'static>(
    webview: &Webview<R>,
    what: impl FnOnce(&Talks, &str) -> Answer<T> + Send + 'static,
) -> Answer<T> {
    let talks = Arc::clone(&webview.state::<Codes>().talks);
    let owner = webview.label().to_owned();
    async_runtime::spawn_blocking(move || what(&talks, &owner)).await.map_err(|e| e.to_string())?
}

/// `keep` is that of [`Opening`]. What was kept is read from the disk, and nothing starts.
#[tauri::command]
async fn open<R: Runtime>(
    webview: Webview<R>,
    place: String,
    name: String,
    panel: Channel<Update>,
    keep: Option<bool>,
) -> Answer<u32> {
    let how = Opening { keep: keep.unwrap_or(Opening::default().keep) };
    let list = Arc::clone(&webview.state::<Codes>().list);
    apart(&webview, move |t, owner| {
        let send = move |update| panel.send(update).is_ok();
        t.open(owner, &place, how, move || list(&name), send)
    })
    .await
}

#[tauri::command]
fn leave<R: Runtime>(webview: Webview<R>, codes: State<'_, Codes>, place: String, panel: u32) {
    codes.talks.leave(webview.label(), &place, panel);
}

#[tauri::command]
async fn start<R: Runtime>(webview: Webview<R>, place: String, fresh: bool) -> Answer {
    apart(&webview, move |t, owner| t.start(owner, &place, fresh)).await
}

#[tauri::command]
async fn say<R: Runtime>(
    webview: Webview<R>,
    place: String,
    text: String,
    pictures: Option<Vec<Picture>>,
    files: Option<Vec<Named>>,
    mark: Option<String>,
) -> Answer {
    let (pictures, files) = (pictures.unwrap_or_default(), files.unwrap_or_default());
    let mark = mark.as_deref().and_then(Mark::new);
    let letter = Letter { text, files, pictures, mark };
    apart(&webview, move |t, owner| t.say(owner, &place, letter)).await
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
async fn decide<R: Runtime>(
    webview: Webview<R>,
    place: String,
    number: u32,
    decision: String,
) -> Answer {
    let decision = match decision.as_str() {
        "accept" => Decision::Accept,
        "acceptSession" => Decision::AcceptSession,
        "decline" => Decision::Decline,
        "cancel" => Decision::Cancel,
        _ => return Err(text("Няма такова решение.", "There is no such decision.").into()),
    };
    apart(&webview, move |t, owner| t.decide(owner, &place, number, decision)).await
}

#[tauri::command]
async fn take_back<R: Runtime>(webview: Webview<R>, place: String, one: Allowed) -> Answer {
    apart(&webview, move |t, owner| t.take_back(owner, &place, &one)).await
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

/// From now on `page` gets what `standing` gives: at once, and after each change. One for a window; a
/// page that was loaded again takes the place of the one before it.
#[tauri::command]
async fn watch<R: Runtime>(webview: Webview<R>, page: Channel<Vec<Standing>>) -> Answer {
    async_runtime::spawn_blocking(move || {
        webview.state::<Codes>().show(webview.label(), Some(page));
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
        let opened = (webview.state::<Codes>().opener)(&address);
        opened.map_err(|why| {
            words!("Адресът не беше отворен: {why}", "The address was not opened: {why}")
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The same address, if it is one of the network and stands exactly as it is read: what the person saw
/// is what is opened.
fn web_address(given: &str) -> Option<String> {
    let read = Url::parse(given).ok()?;
    let web = matches!(read.scheme(), "http" | "https") && read.has_host();
    (web && read.as_str() == given).then(|| given.into())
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
    let talks = Arc::clone(&webview.state::<Codes>().talks);
    let owner = webview.label().to_owned();
    let read = move || talks.project_picture(&owner, &place, &path);
    let bytes = async_runtime::spawn_blocking(read)
        .await
        .map_err(|_| NotGiven::Taken(NotTaken::Unread))??;
    Ok(Response::new(bytes))
}

/// What is typed in the line and not sent.
#[tauri::command]
async fn typed<R: Runtime>(webview: Webview<R>, place: String, line: Line) -> Answer {
    apart(&webview, move |t, owner| t.typed(owner, &place, line)).await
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

/// From now on this page is told what is dragged over its window and dropped on it.
#[tauri::command]
fn watch_drops<R: Runtime>(webview: Webview<R>, codes: State<'_, Codes>, page: Channel<Drag>) {
    let mut takers = codes.takers.lock().unwrap_or_else(PoisonError::into_inner);
    takers.insert(webview.label().into(), page);
}

/// The picture with this number of the last drop, as it is on the disk.
#[tauri::command]
async fn take_dropped<R: Runtime>(webview: Webview<R>, number: u32) -> Result<Response, NotTaken> {
    let take = move || webview.state::<Codes>().drops.take(webview.label(), number);
    let bytes = async_runtime::spawn_blocking(take).await.map_err(|_| NotTaken::Unread)??;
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
            "calc.exe",
            "",
            " https://example.com/",
            "https://example.com",
            "https://example.com/a/../b",
            "https://example.com\\@evil.example/",
        ] {
            assert_eq!(web_address(bad), None, "{bad}");
        }
    }
}
