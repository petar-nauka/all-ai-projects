//! The terminal of Project Desk, as a Tauri plugin. The web side gives the name of a
//! program and gets its screen; which program that is, with what arguments, in which
//! folder and with which variables, is decided by the function given to [`init`].

#![cfg(windows)]

mod around;
mod files;
mod kept;
mod layout;
mod pictures;
mod sessions;

pub use around::{After, Guard, Holds, Load};
pub use desk_pty::{ENDED_BY_DESK, PtyError, Size, Start};
pub use files::{Found, find_file};
pub use kept::{Keeper, Kept, KeptError, LARGEST, is_kept, remove_kept};
pub use pictures::{LARGEST_PICTURE, MOST_PICTURES, PictureError, Pictures, remove_pictures};
pub use sessions::{Message, Sessions, Standing};

use around::Around;
use desk_words::{say, text};
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::ipc::{Channel, InvokeBody, InvokeResponseBody, IpcResponse, Request};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::webview::PageLoadEvent;
use tauri::{Manager, RunEvent, Runtime, State, Webview, WindowEvent, async_runtime};

type Programs = Box<dyn Fn(&str) -> Option<Start> + Send + Sync>;

struct Terminals {
    sessions: Arc<Sessions>,
    programs: Programs,
    around: Around,
    keeper: Arc<Keeper>,
    pictures: Arc<Pictures>,
}

/// `programs` turns a name into what is started, or into nothing if the name is not on the
/// list. The size it gives is replaced by the size of the panel. No text is kept.
pub fn init<R: Runtime>(
    programs: impl Fn(&str) -> Option<Start> + Send + Sync + 'static,
) -> TauriPlugin<R> {
    init_keeping(programs, |_| None)
}

/// As [`init`], and the text that a terminal shows is kept. `folders` turns the name of a
/// place into the folder for its text, or into nothing if it is not to be kept. The text can
/// hold whatever a program printed, a password too, and lies there as plain text.
pub fn init_keeping<R: Runtime>(
    programs: impl Fn(&str) -> Option<Start> + Send + Sync + 'static,
    folders: impl Fn(&str) -> Option<PathBuf> + Send + Sync + 'static,
) -> TauriPlugin<R> {
    init_with_pictures(programs, folders, |_| None)
}

/// As [`init_keeping`], and a picture that is pasted into a terminal is kept as a file, for the
/// program there to read. `pictures` turns the name of a place into the folder for its pictures,
/// or into nothing if it has none. Which terminals take pictures is said by the page.
pub fn init_with_pictures<R: Runtime>(
    programs: impl Fn(&str) -> Option<Start> + Send + Sync + 'static,
    folders: impl Fn(&str) -> Option<PathBuf> + Send + Sync + 'static,
    pictures: impl Fn(&str) -> Option<PathBuf> + Send + Sync + 'static,
) -> TauriPlugin<R> {
    init_around(programs, folders, pictures, |_, _, _| Box::new(|_, _, _| Box::new(())))
}

/// As [`init_with_pictures`], and `around` is called just before each start, with the name of the
/// place and the arguments, and may change the variables. What it gives is called just after the start; that gives
/// what is dropped when the program has ended. Both on a thread that may wait.
pub fn init_around<R: Runtime>(
    programs: impl Fn(&str) -> Option<Start> + Send + Sync + 'static,
    folders: impl Fn(&str) -> Option<PathBuf> + Send + Sync + 'static,
    pictures: impl Fn(&str) -> Option<PathBuf> + Send + Sync + 'static,
    around: impl Fn(&str, &[OsString], &mut Vec<(OsString, OsString)>) -> After + Send + Sync + 'static,
) -> TauriPlugin<R> {
    Builder::new("desk-terminal")
        .invoke_handler(tauri::generate_handler![
            open,
            processed,
            write,
            resize,
            interrupt,
            end,
            state,
            close,
            keep,
            kept,
            forget,
            keep_picture,
            forget_pictures,
            find_in_folder
        ])
        .setup(|app, _| {
            app.manage(Terminals {
                sessions: Arc::default(),
                programs: Box::new(programs),
                around: Arc::new(around),
                keeper: Arc::new(Keeper::new(folders)),
                pictures: Arc::new(Pictures::new(pictures)),
            });
            Ok(())
        })
        .on_page_load(|webview, load| {
            // A page that is loaded again has forgotten its terminals.
            if load.event() == PageLoadEvent::Started {
                let terminals = webview.state::<Terminals>();
                terminals.sessions.close_of(webview.label());
            }
        })
        .on_event(|app, event| {
            let sessions = &app.state::<Terminals>().sessions;
            match event {
                RunEvent::WindowEvent { label, event: WindowEvent::Destroyed, .. } => {
                    sessions.close_of(label)
                }
                RunEvent::Exit => sessions.close_all(),
                _ => {}
            }
        })
        .build()
}

type Answer<T> = Result<T, String>;

/// What the window shows, in the language of the program.
fn said(error: PtyError) -> String {
    match error {
        PtyError::ProgramMissing(path) => {
            say!("Програмата я няма: {}", "The program is not there: {}", path.display())
        }
        PtyError::FolderMissing(path) => {
            say!("Папката я няма: {}", "The folder is not there: {}", path.display())
        }
        PtyError::Ended => text("Програмата е приключила.", "The program has ended.").into(),
        PtyError::BadSize => {
            text("Панелът е твърде малък или твърде голям.", "The panel is too small or too large.")
                .into()
        }
        other => say!(
            "Програмата не може да се пусне така. Подробности: {other}",
            "The program cannot be started like this. Details: {other}"
        ),
    }
}

/// Away from the thread of the window and from those that serve the other commands: a
/// write waits when the console is full.
async fn apart<R: Runtime, T: Send + 'static>(
    webview: &Webview<R>,
    what: impl FnOnce(&Sessions, &str) -> Result<T, PtyError> + Send + 'static,
) -> Answer<T> {
    let sessions = Arc::clone(&webview.state::<Terminals>().sessions);
    let owner = webview.label().to_owned();
    async_runtime::spawn_blocking(move || what(&sessions, &owner))
        .await
        .map_err(|e| e.to_string())?
        .map_err(said)
}

#[tauri::command]
async fn open<R: Runtime>(
    webview: Webview<R>,
    terminals: State<'_, Terminals>,
    name: String,
    columns: u16,
    rows: u16,
    output: Channel<InvokeResponseBody>,
) -> Answer<u32> {
    let mut what = (terminals.programs)(&name)
        .ok_or(text("Тази програма не е в списъка.", "This program is not in the list."))?;
    what.size = Size { columns, rows };
    layout::with_ctrl_keys(&mut what);
    let send = move |message| {
        let body = match message {
            Message::Output(bytes) => Ok(InvokeResponseBody::Raw(bytes)),
            Message::Ended(standing) => standing.body(),
        };
        body.and_then(|b| output.send(b)).is_ok()
    };
    let around = Arc::clone(&terminals.around);
    apart(&webview, move |s, owner| {
        s.open_around(owner, what, |given, variables| around(&name, given, variables), send)
    })
    .await
}

#[tauri::command]
async fn processed<R: Runtime>(webview: Webview<R>, id: u32) -> Answer<()> {
    apart(&webview, move |s, owner| s.processed(owner, id)).await
}

#[tauri::command]
async fn write<R: Runtime>(webview: Webview<R>, id: u32, text: String) -> Answer<()> {
    apart(&webview, move |s, owner| s.write(owner, id, &text)).await
}

#[tauri::command]
async fn resize<R: Runtime>(webview: Webview<R>, id: u32, columns: u16, rows: u16) -> Answer<()> {
    let size = Size { columns, rows };
    apart(&webview, move |s, owner| s.resize(owner, id, size)).await
}

#[tauri::command]
async fn interrupt<R: Runtime>(webview: Webview<R>, id: u32) -> Answer<()> {
    apart(&webview, move |s, owner| s.interrupt(owner, id)).await
}

#[tauri::command]
async fn end<R: Runtime>(webview: Webview<R>, id: u32) -> Answer<()> {
    apart(&webview, move |s, owner| s.end(owner, id)).await
}

#[tauri::command]
async fn state<R: Runtime>(webview: Webview<R>, id: u32) -> Answer<Standing> {
    apart(&webview, move |s, owner| s.state(owner, id)).await
}

#[tauri::command]
async fn close<R: Runtime>(webview: Webview<R>, id: u32) -> Answer<()> {
    apart(&webview, move |s, owner| {
        s.close(owner, id);
        Ok(())
    })
    .await
}

/// The first of these paths that is a file in the folder where this terminal was started. Asked
/// only for what is under the mouse. No path is said in an error.
#[tauri::command]
async fn find_in_folder<R: Runtime>(
    webview: Webview<R>,
    id: u32,
    paths: Vec<String>,
) -> Answer<Option<Found>> {
    apart(&webview, move |s, owner| Ok(find_file(&s.folder(owner, id)?, &paths))).await
}

/// What went wrong, and nothing of the text itself.
fn said_of_kept(error: KeptError) -> String {
    match error {
        KeptError::BadPlace => text(
            "Името на терминала не става за име на файл.",
            "The name of the terminal cannot be the name of a file.",
        )
        .into(),
        KeptError::TooLarge => text("Текстът е твърде голям.", "The text is too large.").into(),
        KeptError::NotText => text(
            "В текста има и друго освен букви и цветове.",
            "The text has something besides letters and colours.",
        )
        .into(),
        KeptError::Damaged => text(
            "Запазеният текст е повреден или в друг вид и не е показан.",
            "The kept text is damaged or in another form, and is not shown.",
        )
        .into(),
        KeptError::Disk(error) => say!("Подробности: {error}", "Details: {error}"),
    }
}

/// Away from the thread of the window: the disk can be slow.
async fn on_disk<T: Send + 'static>(
    terminals: State<'_, Terminals>,
    what: impl FnOnce(&Keeper) -> Result<T, KeptError> + Send + 'static,
) -> Answer<T> {
    let keeper = Arc::clone(&terminals.keeper);
    async_runtime::spawn_blocking(move || what(&keeper))
        .await
        .map_err(|e| e.to_string())?
        .map_err(said_of_kept)
}

#[tauri::command]
async fn keep(
    terminals: State<'_, Terminals>,
    place: String,
    text: String,
    cut: bool,
) -> Answer<bool> {
    on_disk(terminals, move |k| k.keep(&place, &text, cut)).await
}

#[tauri::command]
async fn kept(terminals: State<'_, Terminals>, place: String) -> Answer<Option<Kept>> {
    on_disk(terminals, move |k| k.kept(&place)).await
}

#[tauri::command]
async fn forget(terminals: State<'_, Terminals>, place: String) -> Answer<()> {
    on_disk(terminals, move |k| k.forget(&place)).await
}

/// What went wrong, and nothing of the picture itself.
fn said_of_picture(error: PictureError) -> String {
    let mb = |bytes: u64| bytes / 1024 / 1024;
    match error {
        PictureError::BadPlace => text(
            "Името на терминала не става за име на файл.",
            "The name of the terminal cannot be the name of a file.",
        )
        .into(),
        PictureError::NoFolder => text(
            "За този терминал няма папка за картини.",
            "This terminal has no folder for pictures.",
        )
        .into(),
        PictureError::NotPicture => text(
            "Това не е картина PNG, JPEG, GIF или WebP.",
            "This is not a PNG, JPEG, GIF or WebP picture.",
        )
        .into(),
        PictureError::TooLarge => {
            say!(
                "Картината е по-голяма от {} MB.",
                "The picture is larger than {} MB.",
                mb(LARGEST_PICTURE as u64)
            )
        }
        PictureError::Full => say!(
            "Запазените картини на този терминал не може да са повече от {} MB.",
            "The kept pictures of this terminal cannot take up more than {} MB.",
            mb(MOST_PICTURES)
        ),
        PictureError::Disk(error) => {
            say!(
                "Картината не можа да се запази. Подробности: {error}",
                "The picture could not be kept. Details: {error}"
            )
        }
    }
}

/// Away from the thread of the window: the disk can be slow.
async fn on_pictures<T: Send + 'static>(
    terminals: State<'_, Terminals>,
    what: impl FnOnce(&Pictures) -> Result<T, PictureError> + Send + 'static,
) -> Answer<T> {
    let pictures = Arc::clone(&terminals.pictures);
    async_runtime::spawn_blocking(move || what(&pictures))
        .await
        .map_err(|e| e.to_string())?
        .map_err(said_of_picture)
}

/// The body is the picture, byte by byte. The place stands in a header, written as in the query
/// of an address, because a header holds only Latin letters.
#[tauri::command]
async fn keep_picture(terminals: State<'_, Terminals>, request: Request<'_>) -> Answer<String> {
    let InvokeBody::Raw(picture) = request.body() else {
        return Err(said_of_picture(PictureError::NotPicture));
    };
    let place = request
        .headers()
        .get("place")
        .and_then(|place| tauri::Url::parse(&format!("a:?{}", place.to_str().ok()?)).ok())
        .and_then(|address| Some(address.query_pairs().next()?.0.into_owned()))
        .unwrap_or_default();
    let picture = picture.clone();
    on_pictures(terminals, move |p| {
        let path = p.keep(&place, &picture)?;
        path.into_os_string().into_string().map_err(|_| PictureError::NoFolder)
    })
    .await
}

#[tauri::command]
async fn forget_pictures(terminals: State<'_, Terminals>, place: String) -> Answer<()> {
    on_pictures(terminals, move |p| p.forget(&place)).await
}
