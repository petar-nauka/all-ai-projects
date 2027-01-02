//! The question for a secret, for a window: one [`UseDesk`] holds the library `desk-secret-use` and
//! tells the page what waits, what runs and what was refused. No text is written into a log.
//!
//! Only the window of Project Desk may have these commands. A session, a terminal and a page from
//! outside get none of them: who has them can say "yes" in the place of the user.

mod desk;
mod helpers;
mod past;
mod servers;

pub use desk::{Asks, By, Ended, Heard, Kept, NotOpened, Note, Now, Said, UseDesk, Waits};
pub use desk_secret_use::helper::{Cost, Second};
pub use desk_secret_use::{BeforeStart, KeySaid, Starting};
pub use desk_secret_use::{
    ForClaude, ForCodex, McpLook, McpSeen, McpTrouble, RunningServer, StartMark,
};
pub use desk_secret_use::{Gives, told};
pub use desk_secret_use::{Group, PATIENCE, Server, Session, Setup, VARIABLE, Word};
pub use desk_secret_use::{Look, NoHelp, OwnAnswer, OwnTask};
pub use desk_secrets::{Hidden, Project, SecretError, Store};
pub use helpers::{Choice, Counted, HelperPage, Helpers, InMemory, Keeps, NotKept};
pub use past::{End, Past};
pub use servers::{
    AtStart, KeepsServers, KeptServer, KnownProject, ServerDraft, ServerTrouble, Servers,
    ServersInMemory, ServersPage,
};

use std::io;
use std::sync::Arc;
use tauri::ipc::Channel;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, RunEvent, Runtime, State};

/// The window keeps the same desk: it tells it which session begins and which has ended.
pub fn init<R: Runtime>(desk: Arc<UseDesk>) -> TauriPlugin<R> {
    Builder::new("desk-secret-use")
        .invoke_handler(tauri::generate_handler![
            watch,
            answer,
            stop,
            take_back,
            let_ask_again,
            dismiss,
            uses,
            helpers,
            keep_helpers,
            keep_helper_day,
            helpers_go_on,
            take_helper_back,
            helped,
            look_at_task,
            ask_helper,
            stop_own_task,
            servers,
            server_short,
            look_at_server,
            keep_server,
            remove_server,
            running_servers
        ])
        .setup(move |app, _| {
            app.manage(desk);
            Ok(())
        })
        .on_event(|app, event| {
            // A program that ends drops nothing, and it would not be written down how a use ended.
            if let RunEvent::Exit = event {
                app.state::<Arc<UseDesk>>().close();
            }
        })
        .build()
}

type Desk<'a> = State<'a, Arc<UseDesk>>;

/// The page hears what is now, and again after each change. The last page that asks is the one.
#[tauri::command]
fn watch(desk: Desk<'_>, page: Channel<Now>) {
    desk.watch(move |now| page.send(now).is_ok());
}

/// It may read the disk, and a password takes a while on purpose: not on the thread of the window.
#[tauri::command(async)]
fn answer(
    desk: Desk<'_>,
    number: u64,
    said: Said,
    password: Option<String>,
    hello: bool,
) -> Result<Heard, NotOpened> {
    let typed = password.map(|password| By::Password(Hidden::new(password)));
    desk.answer(number, said, typed.or(hello.then_some(By::Hello)))
}

#[tauri::command]
fn stop(desk: Desk<'_>, number: u64) -> bool {
    desk.stop(number)
}

#[tauri::command]
fn take_back(desk: Desk<'_>, session: String, secrets: Vec<i64>) -> bool {
    desk.take_back(&session, &secrets)
}

#[tauri::command]
fn let_ask_again(desk: Desk<'_>, session: String) {
    desk.let_ask_again(&session);
}

#[tauri::command]
fn dismiss(desk: Desk<'_>, session: String) {
    desk.dismiss(&session);
}

/// It reads the disk, so not on the thread of the window.
#[tauri::command(async)]
fn uses(desk: Desk<'_>, count: usize) -> Result<Kept, String> {
    desk.uses(count).map_err(|e: io::Error| e.to_string())
}

/// It reads the disk. `project` as „Тайни“ knows it: its number and its folder.
#[tauri::command(async)]
fn helpers(desk: Desk<'_>, project: Project, count: usize) -> HelperPage {
    desk.helper_page(&project, count)
}

/// Which models the sessions of this project may ask, and with which key.
#[tauri::command(async)]
fn keep_helpers(desk: Desk<'_>, project: Project, choice: Choice) -> Result<(), NotKept> {
    desk.keep_helpers(project, choice)
}

/// The most for 24 hours for all projects, in billionths of a dollar.
#[tauri::command(async)]
fn keep_helper_day(desk: Desk<'_>, day: Option<u64>) -> Result<(), NotKept> {
    desk.keep_helper_day(day)
}

/// It writes to the disk. False when it could not.
#[tauri::command(async)]
fn helpers_go_on(desk: Desk<'_>) -> bool {
    desk.helpers_go_on()
}

#[tauri::command]
fn take_helper_back(desk: Desk<'_>, session: String) -> bool {
    desk.take_helper_back(&session)
}

#[tauri::command(async)]
fn helped(desk: Desk<'_>, session: String) -> Counted {
    desk.helped(&session)
}

/// How long a task of his own is and the most that it costs. It reads the disk and sends nothing.
#[tauri::command(async)]
fn look_at_task(desk: Desk<'_>, task: OwnTask) -> Result<Look, NoHelp> {
    desk.look_at_task(&task)
}

/// He has pressed: this one task goes out. The answer can take minutes, so it is waited for aside.
#[tauri::command]
async fn ask_helper(desk: Desk<'_>, task: OwnTask) -> Result<OwnAnswer, NoHelp> {
    let own = desk.own_task(task)?;
    let answer = tauri::async_runtime::spawn_blocking(move || own.answer());
    answer.await.unwrap_or(Err(NoHelp::Over))
}

/// False when none of his own is on its way.
#[tauri::command]
fn stop_own_task(desk: Desk<'_>, name: Option<String>) -> bool {
    desk.stop_own_task(name.as_deref())
}

/// The MCP servers that he has added. It reads the disk: whether each is still what he has seen.
#[tauri::command(async)]
fn servers(desk: Desk<'_>) -> Result<ServersPage, ServerTrouble> {
    desk.servers_page()
}

/// A short name for a new one, for the clients.
#[tauri::command(async)]
fn server_short(desk: Desk<'_>, name: String) -> String {
    desk.server_short(&name)
}

/// What it would run, for him to read. Nothing is started and nothing is kept.
#[tauri::command(async)]
fn look_at_server(
    desk: Desk<'_>,
    number: Option<i64>,
    draft: ServerDraft,
) -> Result<McpLook, ServerTrouble> {
    desk.look_at_server(number, draft)
}

/// His "yes": from now on each new session that it is for gets it. `print` is of what he was shown, and `sure` his
/// second "yes", to a key in the folder of the project. One that runs as it was before is ended.
#[tauri::command(async)]
fn keep_server(
    desk: Desk<'_>,
    number: Option<i64>,
    draft: ServerDraft,
    print: String,
    sure: bool,
) -> Result<i64, ServerTrouble> {
    desk.keep_server(number, draft, &print, sure)
}

#[tauri::command(async)]
fn remove_server(desk: Desk<'_>, number: i64) -> Result<(), ServerTrouble> {
    desk.remove_server(number)
}

/// Those that run now, for „Спри“: `stop` with its number.
#[tauri::command]
fn running_servers(desk: Desk<'_>) -> Vec<RunningServer> {
    desk.running_servers()
}
