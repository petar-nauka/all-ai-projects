//! What the user sees first, for a window: one [`Desk`] holds the picture of `desk-overview`,
//! hears the sources from Rust, tells the page what became different, gives one notice of
//! Windows for one event, and hands over what a restart must remember.

#![cfg(windows)]

mod desk;
mod notices;
mod short;
mod view;

pub use desk::{Desk, Memory, Names, Session, Stands};
pub use desk_overview::{
    Conversation, Diagnostic, End, For, Kind, LastTurn, Look, Server, State as Said, Time, Turn,
    diagnostic,
};
pub use notices::{Notices, Pressed, WindowsNotices};
pub use view::{GroupView, MarkView, ProjectView, Row, Switch, Update, Where, Word};

use tauri::ipc::Channel;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{AppHandle, Manager, RunEvent, Runtime, State, Webview};

/// `pressed` hears that a notice of Windows was pressed, and brings the window in front. The
/// page is told by itself where to go.
pub fn init<R: Runtime>(
    desk: Desk,
    pressed: impl Fn(&AppHandle<R>, Where) + Send + Sync + 'static,
) -> TauriPlugin<R> {
    Builder::new("desk-overview")
        .invoke_handler(tauri::generate_handler![watch, set_notices])
        .setup(move |app, _| {
            let handle = app.clone();
            desk.on_press(move |place| pressed(&handle, place));
            app.manage(desk);
            Ok(())
        })
        .on_event(|app, event| {
            if let RunEvent::Exit = event {
                app.state::<Desk>().close();
            }
        })
        .build()
}

/// `page` gets the whole picture now, and later what became different. One for a window: a
/// page that was loaded again takes the place of the one before it.
#[tauri::command]
async fn watch<R: Runtime>(
    webview: Webview<R>,
    desk: State<'_, Desk>,
    page: Channel<Word>,
) -> Result<(), String> {
    desk.watch(webview.label(), move |word| page.send(word).is_ok());
    Ok(())
}

#[tauri::command]
fn set_notices(desk: State<'_, Desk>, on: bool) {
    desk.set_notices(on);
}
