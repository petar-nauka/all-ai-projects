//! The window does not close over programs that run in it, over a conversation in which
//! something is not finished, or over text that is not saved, without a question. The page asks it; here is only whether it has to be asked.

use crate::{Desk, corner};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, State, WebviewWindow, WindowEvent};

/// A page that has said nothing for this long does not hear.
const PATIENCE: Duration = Duration::from_secs(3);
/// For the page to keep the texts of the sessions. It gives up by itself a little earlier.
const LAST_WORDS: Duration = Duration::from_secs(6);

/// What becomes of a wish to close.
#[derive(Debug, PartialEq, Eq)]
enum Way {
    /// Something would be cut short: the page has to ask.
    Ask,
    /// Nothing would. The page keeps the texts and closes.
    Leave,
    /// The page does not hear.
    Now,
}

#[derive(Default)]
pub struct Closing {
    /// How many programs run, as the page last said.
    live: AtomicU32,
    /// How many things a closing would cut short, as the page last said: a terminal in which
    /// something runs, a conversation in which a turn works, a request waits or something goes on
    /// in the background, a file that is not saved. A conversation at rest runs a program and loses nothing.
    reasons: AtomicU32,
    /// When the page was told that the user wants to close, until it says that it heard.
    unheard: Mutex<Option<Instant>>,
    /// The page was told to keep the texts and to close.
    leaves: AtomicBool,
}

impl Closing {
    pub fn live(&self) -> u32 {
        self.live.load(Ordering::Acquire)
    }

    fn way(&self, now: Instant) -> Way {
        if self.reasons.load(Ordering::Acquire) == 0 {
            return Way::Leave;
        }
        let mut unheard = self.unheard.lock().unwrap_or_else(PoisonError::into_inner);
        // Without this a page that hangs would make a window that cannot be closed.
        let deaf = unheard.is_some_and(|since| now.duration_since(since) >= PATIENCE);
        unheard.get_or_insert(now);
        if deaf { Way::Now } else { Way::Ask }
    }

    fn heard(&self) {
        *self.unheard.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

pub fn watch(window: &WebviewWindow) {
    let page = window.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            match page.state::<Closing>().way(Instant::now()) {
                Way::Now => last_words(&page),
                Way::Leave => {
                    api.prevent_close();
                    leave(&page);
                }
                Way::Ask => {
                    api.prevent_close();
                    ask(&page);
                }
            }
        }
    });
}

/// Before the window goes and its programs with it: what the sessions do now is written down,
/// and none of them that ends from here on is an error.
fn last_words(window: &WebviewWindow) {
    let desk = window.state::<Arc<Desk>>();
    desk.picture.close();
    desk.days.close();
    desk.days.work().count();
    desk.tasks.close();
    desk.secret_uses.close();
}

/// The page asks, so it has to be seen.
fn ask(window: &WebviewWindow) {
    corner::show(window);
    let _ = window.eval("window.dispatchEvent(new Event('desk-closing'))");
}

/// The page keeps what the sessions show, and calls `close_now`. One that does not is not
/// waited for.
fn leave(window: &WebviewWindow) {
    if window
        .state::<Closing>()
        .leaves
        .swap(true, Ordering::AcqRel)
    {
        return;
    }
    let _ = window.eval("window.dispatchEvent(new Event('desk-leaving'))");
    let window = window.clone();
    std::thread::spawn(move || {
        std::thread::sleep(LAST_WORDS);
        let _ = go(&window);
    });
}

fn go(window: &WebviewWindow) -> tauri::Result<()> {
    last_words(window);
    window.destroy()
}

/// The same as the cross, for a window that nobody sees.
pub fn from_the_corner(window: &WebviewWindow) {
    match window.state::<Closing>().way(Instant::now()) {
        Way::Now => drop(go(window)),
        Way::Leave => leave(window),
        Way::Ask => ask(window),
    }
}

#[tauri::command]
pub fn say_live(app: AppHandle, closing: State<'_, Closing>, live: u32, reasons: u32) {
    closing.live.store(live, Ordering::Release);
    closing.reasons.store(reasons, Ordering::Release);
    corner::tell(&app, live);
}

#[tauri::command]
pub fn closing_heard(closing: State<'_, Closing>) {
    closing.heard();
}

/// After the user agreed. The terminals end their programs when the window is gone.
#[tauri::command]
pub fn close_now(window: WebviewWindow) -> Result<(), String> {
    go(&window).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_with_unfinished_work_closes_only_when_its_page_is_deaf() {
        let c = Closing::default();
        let start = Instant::now();
        assert_eq!(c.way(start), Way::Leave, "nothing runs");
        c.reasons.store(2, Ordering::Release);
        assert_eq!(c.way(start), Way::Ask);
        assert_eq!(c.way(start + PATIENCE / 2), Way::Ask, "a second press");
        c.heard();
        assert_eq!(c.way(start + PATIENCE * 2), Way::Ask, "it heard, and asks");
        assert_eq!(c.way(start + PATIENCE * 3), Way::Now, "it did not hear");
        c.reasons.store(0, Ordering::Release);
        assert_eq!(c.way(start), Way::Leave);
    }

    #[test]
    fn a_program_that_loses_nothing_is_no_reason_and_a_text_is_one() {
        let c = Closing::default();
        c.live.store(1, Ordering::Release);
        assert_eq!(c.way(Instant::now()), Way::Leave, "a conversation at rest");
        c.live.store(0, Ordering::Release);
        c.reasons.store(1, Ordering::Release);
        assert_eq!(c.way(Instant::now()), Way::Ask);
        assert_eq!(c.live(), 0, "it is not counted among the programs");
    }
}
