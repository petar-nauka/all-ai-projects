//! The tasks of a lead session, for a window: one [`TaskDesk`] holds the `Tasks` of
//! `desk-tasks`, hears from the host what the clients say, does what the user does in the page,
//! and tells both what became different. No text of a task is written into a log.

mod desk;
mod look;
mod proposal;
mod seen;
mod view;

pub use desk::{Project, Session, TaskDesk, Told};
pub use look::{Changed as ChangedFile, How, Stale, Written};
pub use proposal::{Proposal, ReadDraft, Said};
pub use seen::Did;
pub use view::{
    Answer, Apart, Decides, Detail, Follows, Group, LimitsView, Other, ProjectView, Row,
    SessionView, Writer,
};
pub use view::{Trouble, Update};

use desk_tasks::{Draft, Heard, Kept, Outcome, Proof, Run, Take, Unapproved, Unsaved};
use serde::Deserialize;
use tauri::ipc::Channel;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime, State, Webview};

pub fn init<R: Runtime>(desk: TaskDesk) -> TauriPlugin<R> {
    Builder::new("desk-tasks")
        .invoke_handler(tauri::generate_handler![
            watch,
            read,
            check,
            approve,
            task,
            take,
            give_back,
            result,
            prove,
            prove_by,
            prove_again,
            unfollow,
            look,
            saved,
            written,
            accept,
            stop,
            again,
            set_limits,
            unapproved,
            keep_unapproved,
            drop_unapproved,
            keep_unsaved,
            drop_unsaved,
            tell_lead
        ])
        .setup(move |app, _| {
            app.manage(desk);
            Ok(())
        })
        .build()
}

type Done<T> = Result<T, Trouble>;
type Desk<'a> = State<'a, TaskDesk>;

/// A draft as the user has changed it.
#[derive(Deserialize)]
struct Changed {
    name: String,
    goal: String,
    expected: String,
    files: Vec<String>,
    depends: Vec<String>,
    accept: Vec<String>,
}

impl From<Changed> for Draft {
    fn from(c: Changed) -> Self {
        Self {
            name: c.name,
            goal: c.goal,
            expected: c.expected,
            files: c.files,
            depends: c.depends,
            accept: c.accept,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Chosen {
    draft: Changed,
    session: i64,
    own_copy: bool,
}

// Each is on the disk before it answers, so none is on the thread of the window.

#[tauri::command(async)]
fn watch<R: Runtime>(webview: Webview<R>, desk: Desk<'_>, page: Channel<Update>) {
    desk.watch(webview.label(), move |update| page.send(update).is_ok());
}

#[tauri::command(async)]
fn read(desk: Desk<'_>, project: i64, text: &str) -> Done<Proposal> {
    Ok(desk.read(project, text)?)
}

#[tauri::command(async)]
fn check(desk: Desk<'_>, project: i64, drafts: Vec<Changed>) -> Done<Vec<Said>> {
    let drafts: Vec<_> = drafts.into_iter().map(Draft::from).collect();
    Ok(desk.check(project, &drafts)?)
}

#[tauri::command(async)]
fn approve(desk: Desk<'_>, key: &str, project: i64, orders: Vec<Chosen>) -> Done<Vec<i64>> {
    let orders = orders.into_iter().map(|o| (o.draft.into(), o.session, o.own_copy));
    desk.approve(key, project, orders.collect())
}

#[tauri::command(async)]
fn task(desk: Desk<'_>, number: i64) -> Done<Detail> {
    desk.task(number)
}

#[tauri::command(async)]
fn take(desk: Desk<'_>, number: i64) -> Done<Take> {
    Ok(desk.take(number)?)
}

#[tauri::command(async)]
fn give_back(desk: Desk<'_>, run: Run) -> Done<Heard> {
    Ok(desk.give_back(run)?)
}

#[tauri::command(async)]
fn result(desk: Desk<'_>, run: Run, outcome: Outcome) -> Done<Heard> {
    Ok(desk.result(run, &outcome)?)
}

#[tauri::command(async)]
fn prove(desk: Desk<'_>, number: i64, proof: Proof, seen: Vec<ChangedFile>) -> Done<()> {
    desk.prove(number, &proof, &seen)
}

/// `ran`: the id of a command that the session was seen to end.
#[tauri::command(async)]
fn prove_by(
    desk: Desk<'_>,
    number: i64,
    accept: usize,
    ran: i64,
    seen: Vec<ChangedFile>,
) -> Done<()> {
    desk.prove_by(number, accept, ran, &seen)
}

/// `seen`: the changed files that the page shows him.
#[tauri::command(async)]
fn prove_again(desk: Desk<'_>, number: i64, seen: Vec<ChangedFile>) -> Done<()> {
    desk.prove_again(number, &seen)
}

#[tauri::command(async)]
fn unfollow(desk: Desk<'_>, number: i64) -> Done<()> {
    Ok(desk.unfollow(number)?)
}

/// Whether the files of the tasks of a project were changed after they were checked.
#[tauri::command(async)]
fn look(desk: Desk<'_>, project: i64) -> Done<()> {
    Ok(desk.look(project)?)
}

/// The user has saved a file of the project in the editor. `path`: its name in the project.
#[tauri::command]
fn saved(desk: Desk<'_>, project: i64, path: String) {
    desk.saved(project, path);
}

#[tauri::command(async)]
fn written(desk: Desk<'_>, number: i64) -> Done<Written> {
    desk.written(number)
}

#[tauri::command(async)]
fn accept(desk: Desk<'_>, number: i64, seen: Vec<ChangedFile>) -> Done<Heard> {
    desk.accept(number, &seen)
}

#[tauri::command(async)]
fn stop(desk: Desk<'_>, number: i64) -> Done<Heard> {
    Ok(desk.stop(number)?)
}

#[tauri::command(async)]
fn again(desk: Desk<'_>, number: i64, session: i64, note: &str) -> Done<Heard> {
    desk.again(number, session, note)
}

#[tauri::command(async)]
fn set_limits(desk: Desk<'_>, total: usize, in_project: usize) -> Done<()> {
    Ok(desk.set_limits(total, in_project)?)
}

#[tauri::command(async)]
fn unapproved(desk: Desk<'_>, project: i64) -> Done<Option<Kept<Unapproved>>> {
    Ok(desk.unapproved(project)?)
}

#[tauri::command(async)]
fn keep_unapproved(desk: Desk<'_>, project: i64, what: Unapproved) -> Done<()> {
    Ok(desk.keep_unapproved(project, &what)?)
}

#[tauri::command(async)]
fn drop_unapproved(desk: Desk<'_>, project: i64) -> Done<()> {
    Ok(desk.drop_unapproved(project)?)
}

#[tauri::command(async)]
fn keep_unsaved(desk: Desk<'_>, run: Run, what: Unsaved) -> Done<Heard> {
    Ok(desk.keep_unsaved(run, &what)?)
}

#[tauri::command(async)]
fn drop_unsaved(desk: Desk<'_>, number: i64) -> Done<()> {
    Ok(desk.drop_unsaved(number)?)
}

#[tauri::command(async)]
fn tell_lead(desk: Desk<'_>, run: Run) -> Done<Heard> {
    Ok(desk.tell_lead(run)?)
}
