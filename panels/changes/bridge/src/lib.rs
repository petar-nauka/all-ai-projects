//! What differs in a project from its last commit, for a window: one [`ChangesDesk`] knows the
//! folders of the projects, asks `desk-changes` when the page asks, and never by itself. It
//! changes no file and writes nothing into a log.

mod desk;

pub use desk::ChangesDesk;
pub use desk_changes::{
    Changes, Ends, File, Git, Kind, OfDay, Same, Side, Stop, Taken, Texts, Unseen,
};

use desk_words::text;
use tauri::async_runtime::spawn_blocking;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime, State, Webview};

pub fn init<R: Runtime>(desk: ChangesDesk) -> TauriPlugin<R> {
    Builder::new("desk-changes")
        .invoke_handler(tauri::generate_handler![look, texts, stop, leave])
        .setup(move |app, _| {
            app.manage(desk);
            Ok(())
        })
        .build()
}

type Desk<'a> = State<'a, ChangesDesk>;

/// Git can take seconds, so it is not asked on a thread that others wait for.
async fn aside<T: Send + 'static>(
    ask: impl FnOnce() -> Result<T, Unseen> + Send + 'static,
) -> Result<T, Unseen> {
    spawn_blocking(ask).await.unwrap_or_else(|_| {
        Err(desk::refused(text(
            "Въпросът към Git прекъсна.",
            "The question to Git was interrupted.",
        )))
    })
}

#[tauri::command]
async fn look<R: Runtime>(
    webview: Webview<R>,
    desk: Desk<'_>,
    project: i64,
) -> Result<Changes, Unseen> {
    let (desk, page) = (desk.inner().clone(), webview.label().to_owned());
    aside(move || desk.look(&page, project)).await
}

#[tauri::command]
async fn texts<R: Runtime>(
    webview: Webview<R>,
    desk: Desk<'_>,
    project: i64,
    path: String,
) -> Result<Texts, Unseen> {
    let (desk, page) = (desk.inner().clone(), webview.label().to_owned());
    aside(move || desk.texts(&page, project, &path)).await
}

/// Gives up the question about the list.
#[tauri::command]
fn stop<R: Runtime>(webview: Webview<R>, desk: Desk<'_>) {
    desk.stop(webview.label());
}

/// The panel is no longer on the page.
#[tauri::command]
fn leave<R: Runtime>(webview: Webview<R>, desk: Desk<'_>) {
    desk.leave(webview.label());
}
