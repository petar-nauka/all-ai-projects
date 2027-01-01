//! The pages „Запази проекта“, „Вземи проект“ and „Провери копието“, for a window: one
//! [`ParcelDesk`] holds what they work with. No text and no path is written into a log.
//!
//! Only the window of Project Desk may have these commands. A session, a terminal and a page from
//! outside get none of them.

mod desk;
mod dialogs;

pub use desk::{
    Accounts, Answer, Asked, Checked, Chosen, Counted, Dialogs, Done, Far, Fits, Given, Held, Host,
    Item, Kept, Line, Listed, Many, Named, Offered, ParcelDesk, Shown, Target, Ticks, Told,
    Trouble, View, Way, Work,
};
use desk_parcel::Drafted;
pub use desk_parcel::{Change, Homes, Take, Write, form};
pub use desk_secrets::{Clipboard, Hidden, STAYS, SecretError, WindowsClipboard};
use desk_words::text;
pub use dialogs::WindowsDialogs;

use std::time::Duration;
use tauri::ipc::Channel;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{AppHandle, Manager, RunEvent, Runtime, State};

/// How long the end of the program waits for a file that is being written.
const LAST: Duration = Duration::from_secs(2);

pub fn init<R: Runtime>(desk: ParcelDesk) -> TauriPlugin<R> {
    Builder::new("desk-parcel")
        .invoke_handler(tauri::generate_handler![
            resumed,
            resume_again,
            heard,
            forget,
            count,
            sized,
            made_up,
            good,
            copy,
            save,
            choose,
            check,
            compare,
            bring,
            show,
            replaced_before,
            drafts_go,
            stop,
            close,
        ])
        .setup(move |app, _| {
            app.manage(desk);
            Ok(())
        })
        .on_event(|app, event| {
            // A program that ends drops nothing: the password would stay in the clipboard, and half a
            // file on the disk.
            if let RunEvent::Exit = event {
                app.state::<ParcelDesk>().leave(LAST);
            }
        })
        .build()
}

type Desk<'a> = State<'a, ParcelDesk>;

/// A long work, or one that waits for a dialog, has a thread of its own: the other commands of the
/// window do not wait for it.
async fn apart<R: Runtime, T: Send + 'static>(
    app: AppHandle<R>,
    far: Channel<Far>,
    work: impl FnOnce(&ParcelDesk, desk::Tell) -> Done<T> + Send + 'static,
) -> Done<T> {
    let work = move || {
        // A page that is gone hears nothing, and the work goes on.
        let mut tell = |step| drop(far.send(step));
        work(&app.state::<ParcelDesk>(), &mut tell)
    };
    let done = tauri::async_runtime::spawn_blocking(work).await;
    done.unwrap_or_else(|_| {
        Err(text(
            "Нещо в програмата се счупи. Пусни я наново.",
            "Something in the program broke. Start it again.",
        )
        .to_string()
        .into())
    })
}

/// Waits for the end of what was cut, so the window asks this before it shows the projects.
#[tauri::command]
async fn resumed<R: Runtime>(app: AppHandle<R>, far: Channel<Far>) -> Done<Told> {
    apart(app, far, |desk, _| Ok(desk.resumed())).await
}

#[tauri::command]
async fn resume_again<R: Runtime>(app: AppHandle<R>, far: Channel<Far>) -> Done<Told> {
    apart(app, far, |desk, _| Ok(desk.resume_again())).await
}

#[tauri::command(async)]
fn heard(desk: Desk<'_>) {
    desk.heard();
}

#[tauri::command(async)]
fn forget(desk: Desk<'_>) -> Done<()> {
    desk.forget()
}

#[tauri::command]
async fn count<R: Runtime>(app: AppHandle<R>, project: i64, far: Channel<Far>) -> Done<Counted> {
    apart(app, far, move |desk, tell| desk.count(project, tell)).await
}

#[tauri::command(async)]
fn sized(desk: Desk<'_>, ticks: Ticks, locks: bool) -> Done<Fits> {
    desk.sized(&ticks, locks)
}

#[tauri::command(async)]
fn made_up(desk: Desk<'_>) -> Done<String> {
    desk.made_up()
}

#[tauri::command(async)]
fn good(desk: Desk<'_>, password: String) -> Done<()> {
    desk.good(password)
}

#[tauri::command(async)]
fn copy(desk: Desk<'_>, password: String) -> Done<()> {
    desk.copy(password)
}

/// Opens the dialog for the place first. Nothing: he closed it.
#[tauri::command]
async fn save<R: Runtime>(
    app: AppHandle<R>,
    ticks: Ticks,
    password: Option<String>,
    when: String,
    way: Way,
    far: Channel<Far>,
) -> Done<Option<Kept>> {
    apart(app, far, move |desk, tell| desk.save(&ticks, password, &when, way, tell)).await
}

#[tauri::command]
async fn choose<R: Runtime>(app: AppHandle<R>, far: Channel<Far>) -> Done<Option<Chosen>> {
    apart(app, far, |desk, _| desk.choose()).await
}

#[tauri::command]
async fn check<R: Runtime>(
    app: AppHandle<R>,
    password: Option<String>,
    far: Channel<Far>,
) -> Done<Checked> {
    apart(app, far, move |desk, tell| desk.check(password, tell)).await
}

/// `target`: a project of the list, or `null` for a folder that he chooses in a dialog.
#[tauri::command]
async fn compare<R: Runtime>(
    app: AppHandle<R>,
    target: Target,
    far: Channel<Far>,
) -> Done<Option<View>> {
    apart(app, far, move |desk, tell| desk.compare(target, tell)).await
}

#[tauri::command]
async fn bring<R: Runtime>(
    app: AppHandle<R>,
    takes: Vec<Option<Take>>,
    accounts: Vec<Given>,
    far: Channel<Far>,
) -> Done<Told> {
    apart(app, far, move |desk, tell| desk.bring(takes, accounts, tell)).await
}

#[tauri::command(async)]
fn show(desk: Desk<'_>, what: Shown) -> Done<()> {
    desk.show(what)
}

/// Whether [`Shown::Before`] has something to show.
#[tauri::command(async)]
fn replaced_before(desk: Desk<'_>) -> bool {
    desk.replaced_before()
}

/// Which drafts of the project go into its file, for the word before the saving.
#[tauri::command(async)]
fn drafts_go(desk: Desk<'_>, project: i64) -> Done<Vec<Drafted>> {
    desk.drafts_go(project)
}

#[tauri::command(async)]
fn stop(desk: Desk<'_>, work: Work) {
    desk.stop(work);
}

/// Waits until a work that goes on has stopped.
#[tauri::command]
async fn close<R: Runtime>(app: AppHandle<R>, work: Work, far: Channel<Far>) -> Done<()> {
    apart(app, far, move |desk, _| {
        desk.close(work);
        Ok(())
    })
    .await
}
