//! The page of the keys and passwords, for a window: one [`SecretsDesk`] holds the file of
//! `desk-secrets` and the copy that clears itself. No text is written into a log.
//!
//! Only the window of Project Desk may have these commands. A session, a terminal and a page from
//! outside get none of them.

mod desk;
mod hello;
mod here;

pub use desk::{Draft, Known, Lock, Page, Passwords, Row, SecretsDesk, Tick, Trouble, Waits};
pub use desk_secrets::{
    Change, Clipboard, Cost, For, Hidden, STAYS, SecretError, Signer, State as LockState, Store,
    WindowsClipboard,
};
pub use hello::HelloHere;
pub use here::ClipboardHere;

use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, RunEvent, Runtime, State};

pub fn init<R: Runtime>(desk: SecretsDesk) -> TauriPlugin<R> {
    Builder::new("desk-secrets")
        .invoke_handler(tauri::generate_handler![
            list,
            keep,
            remove,
            show,
            copy,
            copied,
            clear,
            put_aside,
            unlock,
            unlock_by_hello,
            set_hello,
            lock_now,
            lock_anew,
            put_locked_aside
        ])
        .setup(move |app, _| {
            app.manage(desk);
            Ok(())
        })
        .on_event(|app, event| {
            // A program that ends drops nothing, and the value would stay in the clipboard.
            if let RunEvent::Exit = event {
                let _ = app.state::<SecretsDesk>().clear();
            }
        })
        .build()
}

type Done<T> = Result<T, Trouble>;
type Desk<'a> = State<'a, SecretsDesk>;

// Each waits for the disk or for the clipboard, so none is on the thread of the window.

#[tauri::command(async)]
fn list(desk: Desk<'_>) -> Done<Page> {
    desk.list()
}

/// Without a number it is a new one. Gives the number.
#[tauri::command(async)]
fn keep(desk: Desk<'_>, number: Option<i64>, draft: Draft) -> Done<i64> {
    desk.keep(number, draft)
}

#[tauri::command(async)]
fn remove(desk: Desk<'_>, number: i64) -> Done<()> {
    desk.remove(number)
}

/// For as long as a button is held; the page forgets it then.
#[tauri::command(async)]
fn show(desk: Desk<'_>, number: i64) -> Done<String> {
    desk.show(number)
}

/// The value goes to the clipboard from here and is never on the page.
#[tauri::command(async)]
fn copy(desk: Desk<'_>, number: i64) -> Done<()> {
    desk.copy(number)
}

#[tauri::command(async)]
fn copied(desk: Desk<'_>) -> Option<Waits> {
    desk.copied()
}

#[tauri::command(async)]
fn clear(desk: Desk<'_>) -> Done<()> {
    desk.clear()
}

/// It takes a while on purpose.
#[tauri::command(async)]
fn unlock(desk: Desk<'_>, password: String) -> Done<()> {
    desk.unlock(password)
}

/// Windows asks him, over the window.
#[tauri::command(async)]
fn unlock_by_hello(desk: Desk<'_>) -> Done<()> {
    desk.unlock_by_hello()
}

/// Without a password it is switched off.
#[tauri::command(async)]
fn set_hello(desk: Desk<'_>, password: Option<String>) -> Done<()> {
    desk.set_hello(password)
}

#[tauri::command]
fn lock_now(desk: Desk<'_>) {
    desk.lock_now();
}

#[tauri::command(async)]
fn lock_anew(desk: Desk<'_>, passwords: Passwords) -> Done<()> {
    desk.lock_anew(passwords)
}

#[tauri::command(async)]
fn put_locked_aside(desk: Desk<'_>) -> Done<String> {
    desk.put_locked_aside()
}

#[tauri::command(async)]
fn put_aside(desk: Desk<'_>) -> Done<String> {
    desk.put_aside()
}
