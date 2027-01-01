//! A window for trying the overview, apart from the program and its data. Its events are made
//! up; no client is started and nothing is sent.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod codex;
mod scene;

use desk_overview_bridge::{Desk, Memory, Notices, Pressed, Where, WindowsNotices, init};
use scene::{List, Scene};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};

/// Another place for the data, for the tests.
const DATA_FOLDER_VARIABLE: &str = "DESK_OVERVIEW_TRIAL_DIR";

fn lock<T>(what: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What Windows would have been given.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Written {
    session: i64,
    text: String,
    taken_back: bool,
}

/// Plays Windows: writes the notices down and shows them to the page.
#[derive(Clone, Default)]
struct Paper(Arc<Mutex<Sheet>>);

#[derive(Default)]
struct Sheet {
    all: Vec<Written>,
    page: Option<Channel<Vec<Written>>>,
}

impl Paper {
    fn write(&self, how: impl FnOnce(&mut Vec<Written>)) {
        let mut paper = lock(&self.0);
        how(&mut paper.all);
        paper.show();
    }
}

impl Sheet {
    /// Only the last ones: a thousand sessions give hundreds.
    const SHOWN: usize = 30;

    fn show(&self) {
        if let Some(page) = &self.page {
            let last = self.all.len().saturating_sub(Self::SHOWN);
            let _ = page.send(self.all[last..].to_vec());
        }
    }
}

impl Notices for Paper {
    fn show(&mut self, session: i64, text: &str, _: Pressed) -> Result<(), String> {
        self.write(|all| all.push(Written { session, text: text.into(), taken_back: false }));
        Ok(())
    }

    fn take_back(&mut self, session: i64) {
        self.write(|all| {
            all.iter_mut().filter(|one| one.session == session).for_each(|o| o.taken_back = true);
        });
    }

    fn clear(&mut self) {
        self.write(Vec::clear);
    }
}

/// Written down for the next start.
#[derive(Serialize, Deserialize)]
struct Kept {
    sessions: usize,
    memory: Memory,
}

fn read(file: &Path) -> Option<Kept> {
    serde_json::from_slice(&std::fs::read(file).ok()?).ok()
}

fn write(file: &Path, kept: &Kept) -> std::io::Result<()> {
    // Whole or not at all, also at a sudden end.
    let new = file.with_extension("new");
    std::fs::write(&new, serde_json::to_vec(kept)?)?;
    std::fs::rename(new, file)
}

struct Real(Mutex<WindowsNotices>);

/// Many events at once take a moment, so none of these is on the thread of the window.
#[tauri::command(async)]
fn event(scene: State<'_, Mutex<Scene>>, name: &str) -> Result<String, String> {
    lock(&scene).event(name)
}

#[tauri::command(async)]
fn names(scene: State<'_, Mutex<Scene>>) -> List {
    lock(&scene).list()
}

#[tauri::command(async)]
fn front(desk: State<'_, Desk>, session: Option<i64>) {
    desk.set_front(session);
}

#[tauri::command(async)]
fn paper(paper: State<'_, Paper>, page: Channel<Vec<Written>>) {
    let mut sheet = lock(&paper.0);
    sheet.page = Some(page);
    sheet.show();
}

/// As a press on a written notice.
#[tauri::command(async)]
fn press(desk: State<'_, Desk>, session: i64) {
    desk.press(session);
}

/// One real notice of Windows with a made-up name. A press on it leads to the first session.
#[tauri::command(async)]
fn real_notice(app: AppHandle, real: State<'_, Real>) -> Result<(), String> {
    let pressed = Arc::new(move |session| app.state::<Desk>().press(session));
    lock(&real.0).show(1, "Пробен магазин\nТекстове: Чака те", pressed)
}

#[tauri::command(async)]
fn real_notice_back(real: State<'_, Real>) {
    lock(&real.0).take_back(1);
}

/// How many of ours Windows says that it has.
#[tauri::command(async)]
fn real_notices(real: State<'_, Real>) -> Result<usize, String> {
    lock(&real.0).held()
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let given = std::env::var_os(DATA_FOLDER_VARIABLE).filter(|place| !place.is_empty());
            let root = match given {
                Some(place) => std::path::absolute(PathBuf::from(place))?,
                None => app.path().local_data_dir()?.join("Project Desk Overview Trial"),
            };
            std::fs::create_dir_all(&root)?;
            let file = root.join("kept.json");
            let kept = read(&file);
            let count = kept.as_ref().map_or(25, |kept| kept.sessions);
            let count = Arc::new(AtomicUsize::new(count));

            let paper = Paper::default();
            let sessions = Arc::clone(&count);
            let desk = Desk::new(paper.clone(), move |memory| {
                let sessions = sessions.load(Ordering::Relaxed);
                if let Err(error) = write(&file, &Kept { sessions, memory: memory.clone() }) {
                    eprintln!("the memory was not written: {error}");
                }
            });
            let mut scene = Scene::new(desk.clone(), count);
            scene.begin(kept.as_ref().map(|kept| &kept.memory));
            app.manage(Mutex::new(scene));
            app.manage(paper);
            app.manage(Real(Mutex::new(WindowsNotices::as_powershell())));
            app.handle().plugin(init(desk, |app: &AppHandle, _: Where| {
                if let Some(window) = app.get_webview_window("main") {
                    // Each may be refused by Windows; the page goes to the session anyway.
                    let _ = window.unminimize();
                    let _ = window.set_focus();
                }
            }))?;

            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Проба на „Общ преглед“")
                .inner_size(1100.0, 760.0)
                .min_inner_size(720.0, 520.0)
                .data_directory(root.join("webview"))
                .browser_accelerator_keys(false)
                .build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            event,
            names,
            front,
            paper,
            press,
            real_notice,
            real_notice_back,
            real_notices
        ])
        .build(tauri::generate_context!())
        .expect("the trial window could not start")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                // What the button has shown would lead nowhere after the end.
                lock(&app.state::<Real>().0).clear();
            }
        });
}
