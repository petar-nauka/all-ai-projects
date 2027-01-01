//! The window away from the screen and the taskbar, with an icon beside the clock instead.
//! The page and its terminals go on.

use crate::Desk;
use crate::closing::{self, Closing};
use desk_words::{NAME, say, text};
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WebviewWindow};

const ICON: &str = "corner";
const SHOW: &str = "show";
const CLOSE: &str = "close";

fn tooltip(live: u32) -> String {
    match live {
        0 => say!(
            "{NAME}: няма пуснати програми",
            "{NAME}: no programs are running"
        ),
        1 => say!(
            "{NAME}: пусната е 1 програма",
            "{NAME}: 1 program is running"
        ),
        n => say!(
            "{NAME}: пуснати са {n} програми",
            "{NAME}: {n} programs are running"
        ),
    }
}

fn window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window("main")
}

fn menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let item = |id, words| MenuItem::with_id(app, id, words, true, None::<&str>);
    let show = item(SHOW, text("Покажи", "Show"))?;
    let close = item(
        CLOSE,
        text("Спри всичко и затвори", "Stop everything and close"),
    )?;
    Menu::with_items(app, &[&show, &close])
}

/// The icon that is there already, in the language of now.
pub fn say_anew(app: &AppHandle) {
    if let Some(icon) = app.tray_by_id(ICON) {
        if let Ok(menu) = menu(app) {
            let _ = icon.set_menu(Some(menu));
        }
        let _ = icon.set_tooltip(Some(tooltip(app.state::<Closing>().live())));
    }
}

/// Made at the first hiding and kept out of sight while the window is on the screen.
fn icon(app: &AppHandle) -> tauri::Result<TrayIcon> {
    if let Some(icon) = app.tray_by_id(ICON) {
        return Ok(icon);
    }
    let mut icon = TrayIconBuilder::with_id(ICON)
        .menu(&menu(app)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let Some(window) = window(app) else { return };
            match event.id().as_ref() {
                SHOW => show(&window),
                CLOSE => closing::from_the_corner(&window),
                _ => {}
            }
        })
        .on_tray_icon_event(|icon, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
                && let Some(window) = window(icon.app_handle())
            {
                show(&window);
            }
        });
    if let Some(picture) = app.default_window_icon() {
        icon = icon.icon(picture.clone());
    }
    icon.build(app)
}

/// The icon first: a window that hides without one could not be found again.
#[tauri::command]
pub fn hide_window(window: WebviewWindow) -> Result<(), String> {
    let app = window.app_handle();
    let hidden = || {
        let icon = icon(app)?;
        icon.set_tooltip(Some(tooltip(app.state::<Closing>().live())))?;
        icon.set_visible(true)?;
        window.hide()
    };
    let done = hidden();
    window.state::<Arc<Desk>>().picture.look_again();
    done.map_err(|e| {
        say!(
            "Прозорецът не можа да се скрие и остава. Подробности: {e}",
            "The window could not be hidden, so it stays. Details: {e}"
        )
    })
}

/// Brings the window to the front, from the corner or from the taskbar.
pub fn show(window: &WebviewWindow) {
    let _ = window.show();
    let _ = window.unminimize();
    // Windows may refuse the focus to a program that the user has not just used. This puts
    // the window above the others in any case, and does not keep it there.
    let _ = window.set_always_on_top(true);
    let _ = window.set_always_on_top(false);
    let _ = window.set_focus();
    if let Some(icon) = window.app_handle().tray_by_id(ICON) {
        let _ = icon.set_visible(false);
    }
}

/// The number of programs changed, perhaps while nobody sees the window.
pub fn tell(app: &AppHandle, live: u32) {
    if let Some(icon) = app.tray_by_id(ICON) {
        let _ = icon.set_tooltip(Some(tooltip(live)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use desk_words::{Language, in_language, name};

    #[test]
    fn the_icon_says_how_many_run_in_the_language_of_now() {
        let said = |language| in_language(language, || [0, 1, 5].map(tooltip));
        assert_eq!(
            said(Language::Bulgarian),
            [
                concat!(name!(), ": няма пуснати програми"),
                concat!(name!(), ": пусната е 1 програма"),
                concat!(name!(), ": пуснати са 5 програми")
            ]
        );
        assert_eq!(
            said(Language::English),
            [
                concat!(name!(), ": no programs are running"),
                concat!(name!(), ": 1 program is running"),
                concat!(name!(), ": 5 programs are running")
            ]
        );
    }
}
