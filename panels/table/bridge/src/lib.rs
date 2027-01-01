//! The shared tables of a project, for a window: one [`TableDesk`] holds the `Tables` of
//! `desk-table`, does what the user does in the page, and tells the page when the file of its open
//! table changed. It starts no session and sends nothing. No text is written into a log.

mod desk;

pub use desk::{LOOK_EVERY, ProjectView, TableDesk, Told, Trouble};
pub use desk_table::{Project, Session};

use desk_table::{Handing, Now, OpinionsRow, OpinionsView, Prepared, TableError, Tables, Who, Why};
use tauri::ipc::Channel;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime, State, Webview};

pub fn init<R: Runtime>(desk: TableDesk) -> TauriPlugin<R> {
    Builder::new("desk-table")
        .invoke_handler(tauri::generate_handler![
            watch,
            begin,
            allow,
            assign,
            prepare,
            give,
            handed,
            seen,
            take,
            stop,
            answer,
            line,
            close,
            rename,
            opinions,
            opinions_text,
            names_in_question,
            begin_opinions,
            look_at_opinions,
            ask_for_opinion,
            opinion_given,
            opinion_answered,
            opinion_ended,
            comparison_text,
            ask_to_compare,
            comparison_given,
            compared,
            comparison_ended,
            show_names,
            choose_opinion,
            write_opinions,
            forget_opinions
        ])
        .setup(move |app, _| {
            app.manage(desk);
            Ok(())
        })
        .build()
}

type Done<T> = Result<T, Trouble>;
type Desk<'a> = State<'a, TableDesk>;

// Each is on the disk before it answers, so none is on the thread of the window.

/// Without a file the page has only the list; without a project the panel is not on it.
#[tauri::command(async)]
fn watch<R: Runtime>(
    webview: Webview<R>,
    desk: Desk<'_>,
    project: Option<i64>,
    file: Option<&str>,
    page: Channel<Told>,
) {
    match project {
        Some(project) => {
            desk.watch(webview.label(), project, file, Box::new(move |t| page.send(t).is_ok()));
        }
        None => desk.unwatch(webview.label()),
    }
}

#[tauri::command(async)]
fn begin(desk: Desk<'_>, project: i64, question: &str, sessions: Vec<i64>) -> Done<String> {
    desk.begin(project, question, &sessions)
}

#[tauri::command(async)]
fn allow(desk: Desk<'_>, project: i64, yes: bool) -> Done<()> {
    desk.with(|t| t.allow(project, yes))
}

/// How the next tables name their owner.
#[tauri::command(async)]
fn rename(desk: Desk<'_>, name: &str) -> Done<()> {
    desk.with(|t| t.rename(name))
}

#[tauri::command(async)]
fn assign(desk: Desk<'_>, project: i64, file: &str, seat: usize, session: i64) -> Done<()> {
    desk.with(|t| t.assign(project, file, seat, session))
}

#[tauri::command(async)]
fn prepare(
    desk: Desk<'_>,
    project: i64,
    file: &str,
    seat: usize,
    note: &str,
    news: bool,
) -> Done<Prepared> {
    desk.with(|t| t.prepare(project, file, seat, note, news))
}

#[tauri::command(async)]
fn give(desk: Desk<'_>, project: i64, file: &str, seat: usize, version: &str) -> Done<Handing> {
    desk.with(|t| t.give(project, file, seat, version))
}

#[tauri::command(async)]
fn handed(desk: Desk<'_>, project: i64, file: &str, number: u32) -> Done<()> {
    desk.with(|t| t.handed(project, file, number))
}

#[tauri::command(async)]
fn seen(desk: Desk<'_>, project: i64, file: &str, version: &str) -> Done<()> {
    desk.with(|t| t.seen(project, file, version))
}

#[tauri::command(async)]
fn take(desk: Desk<'_>, project: i64, file: &str, version: &str) -> Done<()> {
    desk.with(|t| t.take(project, file, version))
}

#[tauri::command(async)]
fn stop(desk: Desk<'_>, project: i64, file: &str) -> Done<()> {
    desk.with(|t| t.stop(project, file, Now::here()))
}

#[tauri::command(async)]
fn answer(desk: Desk<'_>, project: i64, file: &str, text: &str) -> Done<()> {
    desk.with(|t| t.answer(project, file, text))
}

#[tauri::command(async)]
fn line(desk: Desk<'_>, project: i64, file: &str, text: &str) -> Done<()> {
    desk.with(|t| t.line(project, file, text, Now::here()))
}

#[tauri::command(async)]
fn close(desk: Desk<'_>, project: i64, file: &str, summary: &str) -> Done<()> {
    desk.with(|t| t.close(project, file, summary, Now::here()))
}

// ------------------------------------------------------------ independent opinions

/// What was done, and how the question stands after it. No word of an answer is in it before the last has ended.
fn then(
    desk: &Desk<'_>,
    id: u64,
    work: impl FnOnce(&mut Tables) -> Result<(), TableError>,
) -> Done<OpinionsView> {
    desk.with(|t| work(t).and_then(|()| t.look_at_opinions(id)))
}

/// Those of a project, and how many on the disk could not be opened.
#[tauri::command(async)]
fn opinions(desk: Desk<'_>, project: i64) -> Done<(Vec<OpinionsRow>, usize)> {
    desk.with(|t| Ok((t.list_opinions(project), t.unread_opinions())))
}

#[tauri::command(async)]
fn opinions_text(question: &str) -> Done<String> {
    Ok(Tables::opinions_text(question)?)
}

#[tauri::command(async)]
fn names_in_question(
    desk: Desk<'_>,
    project: i64,
    question: &str,
    whom: Vec<Who>,
) -> Done<Vec<String>> {
    desk.with(|t| t.names_in_question(project, question, &whom))
}

#[tauri::command(async)]
fn begin_opinions(
    desk: Desk<'_>,
    project: i64,
    question: &str,
    whom: Vec<Who>,
) -> Done<OpinionsView> {
    desk.with(|t| {
        let id = t.begin_opinions(project, question, &whom)?;
        t.look_at_opinions(id)
    })
}

#[tauri::command(async)]
fn look_at_opinions(desk: Desk<'_>, id: u64) -> Done<OpinionsView> {
    then(&desk, id, |_| Ok(()))
}

/// The text to be sent now, once. After an error nothing may be sent.
#[tauri::command(async)]
fn ask_for_opinion(desk: Desk<'_>, id: u64, seat: usize) -> Done<String> {
    desk.with(|t| t.ask_for_opinion(id, seat))
}

#[tauri::command(async)]
fn opinion_given(desk: Desk<'_>, id: u64, seat: usize, turn: Option<String>) -> Done<OpinionsView> {
    then(&desk, id, |t| t.opinion_given(id, seat, turn))
}

#[tauri::command(async)]
fn opinion_answered(
    desk: Desk<'_>,
    id: u64,
    seat: usize,
    text: &str,
    cut: bool,
) -> Done<OpinionsView> {
    then(&desk, id, |t| t.opinion_answered(id, seat, text, cut))
}

#[tauri::command(async)]
fn opinion_ended(desk: Desk<'_>, id: u64, seat: usize, why: Why) -> Done<OpinionsView> {
    then(&desk, id, |t| t.opinion_ended(id, seat, why))
}

#[tauri::command(async)]
fn comparison_text(desk: Desk<'_>, id: u64, by: Who) -> Done<String> {
    desk.with(|t| t.comparison_text(id, &by))
}

/// The same text, to be sent now, once.
#[tauri::command(async)]
fn ask_to_compare(desk: Desk<'_>, id: u64, by: Who, mark: &str) -> Done<String> {
    desk.with(|t| t.ask_to_compare(id, &by, mark))
}

#[tauri::command(async)]
fn comparison_given(
    desk: Desk<'_>,
    id: u64,
    mark: &str,
    turn: Option<String>,
) -> Done<OpinionsView> {
    then(&desk, id, |t| t.comparison_given(id, mark, turn))
}

#[tauri::command(async)]
fn compared(desk: Desk<'_>, id: u64, mark: &str, text: &str, cut: bool) -> Done<OpinionsView> {
    then(&desk, id, |t| t.compared(id, mark, text, cut))
}

#[tauri::command(async)]
fn comparison_ended(desk: Desk<'_>, id: u64, mark: &str, why: Why) -> Done<OpinionsView> {
    then(&desk, id, |t| t.comparison_ended(id, mark, why))
}

#[tauri::command(async)]
fn show_names(desk: Desk<'_>, id: u64) -> Done<OpinionsView> {
    then(&desk, id, |t| t.show_names(id))
}

#[tauri::command(async)]
fn choose_opinion(desk: Desk<'_>, id: u64, letter: Option<usize>) -> Done<OpinionsView> {
    then(&desk, id, |t| t.choose_opinion(id, letter))
}

/// A new file in the project, by his press only.
#[tauri::command(async)]
fn write_opinions(desk: Desk<'_>, id: u64) -> Done<OpinionsView> {
    then(&desk, id, |t| t.write_opinions(id, Now::here()).map(drop))
}

#[tauri::command(async)]
fn forget_opinions(desk: Desk<'_>, id: u64) -> Done<()> {
    desk.with(|t| t.forget_opinions(id))
}
