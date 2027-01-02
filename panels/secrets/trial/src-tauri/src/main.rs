//! A window for trying the page of the keys and passwords, apart from the program and its data.
//! Its secrets and its projects are made up. „Копирай“ puts into a stand-in, which the window
//! shows; only `--real-clipboard`, for the user's own hand, gives it the place of Windows.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use desk_secrets_bridge::{
    Clipboard, Draft, Hidden, Known, SecretError, SecretsDesk, Store, WindowsClipboard, init,
};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use tauri::{Manager, State, WebviewUrl, WebviewWindowBuilder};

/// Another place for the data, for the tests.
const DATA_FOLDER_VARIABLE: &str = "DESK_SECRETS_TRIAL_DIR";
const REAL: &str = "--real-clipboard";

const PROJECTS: [(i64, &str, &str); 4] = [
    (1, "Магазин", r"C:\Пробни проекти\Магазин"),
    (2, "Сайт на списанието", r"C:\Пробни проекти\Сайт на списанието"),
    (3, "Лаборатория", r"C:\Пробни проекти\Лаборатория"),
    (4, "Книга с много дълго име за проба на реда", r"C:\Пробни проекти\Книга"),
];

/// What the window begins with, when it has no file yet.
const MADE_UP: [(&str, &str, &[i64], bool); 3] = [
    ("Ключ за магазина", "example-shop-key-not-real", &[1], false),
    ("Парола за сайта", "примерна парола, не е истинска", &[1, 2], true),
    (
        "Ключ от няколко реда",
        "-----BEGIN EXAMPLE-----\nnot-a-real-key-line-1\nnot-a-real-key-line-2\n-----END EXAMPLE-----",
        &[],
        false,
    ),
];

#[derive(Default)]
struct Place {
    text: Option<String>,
    busy: bool,
    /// Says `holds` or `empty`, and never what: for the script, when the window is gone.
    told: PathBuf,
}

impl Place {
    fn set(&mut self, text: Option<String>) {
        let _ = std::fs::write(&self.told, if text.is_some() { "holds" } else { "empty" });
        self.text = text;
    }
}

#[derive(Clone, Default)]
struct StandIn(Arc<Mutex<Place>>);

impl StandIn {
    fn place(&self) -> MutexGuard<'_, Place> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn free(&self) -> Result<MutexGuard<'_, Place>, SecretError> {
        let place = self.place();
        if place.busy { Err(SecretError::Busy) } else { Ok(place) }
    }
}

impl Clipboard for StandIn {
    fn put(&mut self, value: &Hidden) -> Result<(), SecretError> {
        self.free()?.set(Some(value.expose().into()));
        Ok(())
    }

    fn clear(&mut self, value: &Hidden) -> Result<(), SecretError> {
        let mut place = self.free()?;
        if place.text.as_deref() == Some(value.expose()) {
            place.set(None);
        }
        Ok(())
    }
}

#[derive(Serialize)]
struct Shown {
    real: bool,
    text: Option<String>,
    busy: bool,
}

struct Trial {
    place: StandIn,
    real: bool,
}

#[tauri::command]
fn stand_in(trial: State<'_, Trial>) -> Shown {
    let place = trial.place.place();
    Shown { real: trial.real, text: place.text.clone(), busy: place.busy }
}

/// As if something else was copied, or another program held the place.
#[tauri::command]
fn set_stand_in(trial: State<'_, Trial>, text: Option<String>, busy: Option<bool>) {
    let mut place = trial.place.place();
    if text.is_some() {
        place.set(text);
    }
    place.busy = busy.unwrap_or(place.busy);
}

fn projects() -> Vec<Known> {
    let known = |(number, name, folder): (i64, &str, &str)| Known {
        number,
        name: name.into(),
        folder: folder.into(),
    };
    PROJECTS.map(known).into()
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let given = std::env::var_os(DATA_FOLDER_VARIABLE).filter(|place| !place.is_empty());
            let root = match given {
                Some(place) => std::path::absolute(PathBuf::from(place))?,
                None => app.path().local_data_dir()?.join("Project Desk Secrets Trial"),
            };
            let real = std::env::args().any(|word| word == REAL);
            std::fs::create_dir_all(&root)?;
            let place = StandIn::default();
            place.place().told = root.join("clipboard.txt");
            let data = root.join("data");
            let desk = if real {
                SecretsDesk::new(Store::at(&data), WindowsClipboard, projects)
            } else {
                SecretsDesk::new(Store::at(&data), place.clone(), projects)
            };
            if !data.exists() {
                for (name, value, whose, ask) in MADE_UP {
                    let projects = projects().into_iter().filter(|p| whose.contains(&p.number));
                    let projects = projects
                        .map(|p| desk_secrets_bridge::Tick { number: p.number, folder: p.folder });
                    let draft = Draft {
                        name: name.into(),
                        address: String::new(),
                        note: String::new(),
                        value: Some(value.into()),
                        all: false,
                        projects: projects.collect(),
                        ask,
                    };
                    desk.keep(None, draft).map_err(|e| e.kind)?;
                }
            }
            app.manage(Trial { place, real });
            app.handle().plugin(init(desk))?;
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Проба на тайните")
                .inner_size(1000.0, 800.0)
                .min_inner_size(640.0, 520.0)
                .data_directory(root.join("webview"))
                // Otherwise WebView2 writes what is typed into a file of its own.
                .general_autofill_enabled(false)
                .browser_accelerator_keys(false)
                .build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![stand_in, set_stand_in])
        .run(tauri::generate_context!())
        .expect("the trial window could not start");
}
