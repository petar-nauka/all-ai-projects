//! The part of the look that is outside the page: the bar with the title, which Windows draws,
//! and the ground that is seen before the page has drawn anything. The language is chosen
//! together with it: see `language.rs`.

use crate::{Answered, Desk, accounts, corner, language, limits, text};
use desk_core::appearance::{Appearance, Colours, Theme};
use std::sync::{Arc, Mutex, PoisonError};
use tauri::window::Color;
use tauri::{Manager, State, WebviewWindow, WindowEvent};

/// The files that the page has too. A colour is written nowhere else.
fn file_of(colours: Colours) -> &'static str {
    match colours {
        Colours::Modern => include_str!("../../../theme/colours-modern.css"),
        Colours::Of2026 => include_str!("../../../theme/colours-2026.css"),
        Colours::Islands => include_str!("../../../theme/looks/colours-islands.css"),
        Colours::ThinLine => include_str!("../../../theme/looks/colours-thin-line.css"),
        Colours::WarmPaper => include_str!("../../../theme/looks/colours-warm-paper.css"),
        Colours::Project => include_str!("../../../theme/looks/colours-project.css"),
        Colours::Glass => include_str!("../../../theme/looks/colours-glass.css"),
        Colours::Console => include_str!("../../../theme/looks/colours-console.css"),
        Colours::ColourIslands => include_str!("../../../theme/looks/colours-colour-islands.css"),
    }
}

/// The ground of the page: `--page: light-dark(#light, #dark)`.
fn ground(colours: Colours, dark: bool) -> Option<Color> {
    let (_, after) = file_of(colours).split_once("--page: light-dark(")?;
    let (pair, _) = after.split_once(')')?;
    let colour = pair.split(',').nth(usize::from(dark))?.trim();
    let part = |at: usize| u8::from_str_radix(colour.get(at..at + 2)?, 16).ok();
    Some(Color(part(1)?, part(3)?, part(5)?, 255))
}

/// None is as Windows is.
pub fn theme(appearance: Appearance) -> Option<tauri::Theme> {
    match appearance.theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    }
}

/// Runs before anything of the page: there the choice is known before the first drawing.
pub fn told(appearance: Appearance) -> String {
    format!("window.deskAppearance = {};", serde_json::json!(appearance))
}

/// As the window is now, also when it could not be kept.
#[derive(Default)]
pub struct Now(Mutex<Appearance>);

impl Now {
    pub fn new(appearance: Appearance) -> Self {
        Self(Mutex::new(appearance))
    }

    fn get(&self) -> Appearance {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Answers with how it was.
    fn set(&self, appearance: Appearance) -> Appearance {
        let mut now = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        std::mem::replace(&mut *now, appearance)
    }
}

fn paint(window: &WebviewWindow, appearance: Appearance, dark: bool) {
    // Without it the page still has its own ground, a moment later.
    let _ = window.set_background_color(ground(appearance.colours, dark));
}

/// The window is made out of sight and shown here, when its ground is the right one.
pub fn show_first(window: &WebviewWindow, desk: &Desk) -> tauri::Result<()> {
    paint(
        window,
        desk.look.get(),
        window.theme()? == tauri::Theme::Dark,
    );
    window.show()
}

/// Windows can change between light and dark while the program is open.
pub fn watch(window: &WebviewWindow, desk: Arc<Desk>) {
    let same = window.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::ThemeChanged(now) = event {
            paint(&same, desk.look.get(), *now == tauri::Theme::Dark);
        }
    });
}

/// What Rust has said and still stands somewhere is said again in the language of now. Whoever puts
/// more such texts into both languages adds them here.
fn say_anew(app: &tauri::AppHandle) {
    corner::say_anew(app);
    app.state::<Arc<Desk>>().picture.shown().say_anew();
    // The page asks again for what these two say.
    accounts::tell(app);
    limits::tell(app);
}

/// The page has changed already. A choice that cannot be kept is still in force until the end.
#[tauri::command(async)]
pub fn set_appearance(
    window: WebviewWindow,
    desk: State<'_, Arc<Desk>>,
    appearance: Appearance,
) -> Answered<()> {
    let before = desk.look.set(appearance);
    let mut in_the_file = Ok(());
    if before.language != appearance.language {
        desk_words::speak(appearance.language);
        // Also when the database is not open.
        in_the_file = language::keep(&desk.launcher.store.root, appearance.language);
        say_anew(window.app_handle());
    }
    let _ = window.set_theme(theme(appearance));
    if let Ok(now) = window.theme() {
        paint(&window, appearance, now == tauri::Theme::Dark);
    }
    desk.projects()?.set_appearance(appearance).map_err(text)?;
    in_the_file
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ground_is_read_from_the_file_of_the_look() {
        let all = Colours::ALL.map(|c| [false, true].map(|dark| ground(c, dark).unwrap()));
        for ([light, dark], look) in all.iter().zip(Colours::ALL) {
            assert!(light.0 > 200 && dark.0 < 60, "{look:?} {light:?} {dark:?}");
        }
        assert_ne!(all[0], all[1]);
    }
}
