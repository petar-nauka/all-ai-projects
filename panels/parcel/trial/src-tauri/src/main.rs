//! A window for trying the pages of the project file, apart from the program and its data. The
//! library, the files and Git are real; the projects are made up. Two made-up computers are in one
//! window, each with a data folder of its own, and a folder plays the disk that is carried between
//! them.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod play;
mod sample;
mod table;

use desk_parcel::Parcels;
use desk_parcel_bridge::form::Project;
use desk_parcel_bridge::{
    Accounts, Answer, Held, Homes, Host, Listed, ParcelDesk, WindowsDialogs, Write, init,
};
use play::{Answers, Copied, Either, Faulty, Kind, Script};
use sample::Computer;
use serde::Serialize;
use std::fs::{self, File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use table::Table;
use tauri::{Manager, State, WebviewUrl, WebviewWindowBuilder};

/// Another place for the data, for the tests. The dialogs of Windows are then played too, because
/// nobody would answer them.
const DATA_FOLDER_VARIABLE: &str = "DESK_PARCEL_TRIAL_DIR";
const NAMES: [&str; 2] = ["ПЪРВИ", "ВТОРИ"];

struct Trial {
    root: PathBuf,
    computers: [(Computer, Table); 2],
    /// Which of the two is shown now.
    now: AtomicUsize,
    disk: Mutex<Kind>,
    held: Mutex<Option<File>>,
    copied: Copied,
    answers: Answers,
}

fn lock<T>(place: &Mutex<T>) -> MutexGuard<'_, T> {
    place.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Trial {
    fn here(&self) -> (&Computer, &Table) {
        let (computer, table) = &self.computers[self.now.load(Ordering::Relaxed)];
        (computer, table)
    }

    fn name(&self) -> &'static str {
        NAMES[self.now.load(Ordering::Relaxed)]
    }

    fn parcels(&self) -> Parcels {
        let usual = Parcels::new(&self.here().0.data, self.name(), "0.9.0");
        match *lock(&self.disk) {
            Kind::Usual => usual,
            kind => usual.on(Box::new(Faulty { kind, written: Default::default() })),
        }
    }

    /// The made-up project on the computer that is shown.
    fn shop(&self) -> Answer<Listed> {
        let mut all = self.here().1.projects()?.into_iter();
        all.find(|one| one.name == sample::SHOP).ok_or_else(|| "Тук още няма проект.".into())
    }
}

/// The database of the computer that is shown.
struct Shown(Arc<Trial>);

impl Host for Shown {
    fn projects(&self) -> Answer<Vec<Listed>> {
        self.0.here().1.projects()
    }
    fn rows(&self, project: i64) -> Answer<Project<i64>> {
        self.0.here().1.rows(project)
    }
    fn accounts(&self) -> Answer<Accounts> {
        self.0.here().1.accounts()
    }
    fn keeps_texts(&self) -> bool {
        self.0.here().1.keeps_texts()
    }
    fn homes(&self) -> Answer<Homes> {
        self.0.here().1.homes()
    }
    fn running(&self, project: i64) -> Option<String> {
        self.0.here().1.running(project)
    }
    fn hold(&self, project: i64) -> Held {
        self.0.here().1.hold(project)
    }
    fn find(&self, folder: &Path) -> Answer<Option<(i64, Vec<i64>)>> {
        self.0.here().1.find(folder)
    }
    fn write(&self, what: &Write) -> Answer<(i64, Vec<i64>)> {
        self.0.here().1.write(what)
    }
}

#[derive(Serialize)]
struct Seen {
    computer: usize,
    root: String,
    projects: Vec<SeenProject>,
    disk: Kind,
    held: bool,
    running: bool,
    keeps: bool,
    copied: Option<String>,
    /// What the dialogs were asked by a script, the last ones.
    asked: Vec<String>,
}

#[derive(Serialize)]
struct SeenProject {
    number: i64,
    name: String,
    folder: String,
    sessions: Vec<(String, String)>,
}

#[tauri::command(async)]
fn seen(trial: State<'_, Arc<Trial>>) -> Answer<Seen> {
    let (_, table) = trial.here();
    let state = table.state();
    let project = |row: &table::Row| SeenProject {
        number: row.number,
        name: row.rows.name.clone(),
        folder: row.folder.display().to_string(),
        sessions: row
            .rows
            .sessions
            .iter()
            .map(|s| (s.name.clone(), format!("{} · {}", s.account.program, s.account.name)))
            .collect(),
    };
    Ok(Seen {
        computer: trial.now.load(Ordering::Relaxed),
        root: trial.root.display().to_string(),
        projects: state.rows.projects.iter().map(project).collect(),
        disk: *lock(&trial.disk),
        held: lock(&trial.held).is_some(),
        running: state.running.is_some(),
        keeps: state.keeps_texts,
        copied: trial.copied.text().clone(),
        asked: trial.answers.script().asked.clone(),
    })
}

/// The other computer is in front.
#[tauri::command(async)]
fn computer(trial: State<'_, Arc<Trial>>, desk: State<'_, ParcelDesk>, which: usize) -> Answer<()> {
    trial.now.store(which.min(1), Ordering::Relaxed);
    fs::write(trial.root.join("computer.txt"), which.to_string()).map_err(|e| e.to_string())?;
    desk.resume_again();
    Ok(())
}

#[tauri::command(async)]
fn disk(trial: State<'_, Arc<Trial>>, kind: Kind) {
    *lock(&trial.disk) = kind;
}

/// A file of the project is held by another program.
#[tauri::command(async)]
fn hold(trial: State<'_, Arc<Trial>>, on: bool) -> Answer<()> {
    let open = || {
        let file = trial.shop()?.folder.join(sample::PLAN);
        let open = OpenOptions::new().read(true).share_mode(0).open(file);
        open.map_err(|e| e.to_string())
    };
    let held = if on { Some(open()?) } else { None };
    *lock(&trial.held) = held;
    Ok(())
}

#[tauri::command(async)]
fn run(trial: State<'_, Arc<Trial>>, on: bool) -> Answer<()> {
    let shop = trial.shop()?;
    let rows = trial.here().1.rows(shop.number)?;
    let first = rows.sessions.first().map(|s| (shop.number, s.name.clone()));
    trial.here().1.state().running = first.filter(|_| on);
    Ok(())
}

#[tauri::command(async)]
fn keep_texts(trial: State<'_, Arc<Trial>>, on: bool) {
    trial.here().1.state().keeps_texts = on;
}

/// Changes some files and a session, as if somebody worked here.
#[tauri::command(async)]
fn work(trial: State<'_, Arc<Trial>>) -> Answer<()> {
    let shop = trial.shop()?;
    let table = trial.here().1;
    sample::worked(&shop.folder, table, shop.number, trial.name()).map_err(|e| e.to_string())
}

/// This computer gets a project with the name that one of the other computer has. Nothing else of
/// the two is the same.
#[tauri::command(async)]
fn same_name(trial: State<'_, Arc<Trial>>) -> Answer<i64> {
    let (at, table) = trial.here();
    let folder = at.projects.join(sample::SHELF);
    sample::other(&folder, &at.data, table, trial.name()).map_err(|e| e.to_string())
}

/// What the next dialogs answer to a script: a path in the folder of the trial, or nothing.
#[tauri::command(async)]
fn answer(trial: State<'_, Arc<Trial>>, path: Option<String>) {
    trial.answers.script().next.push_back(path.map(|path| trial.root.join(path)));
}

/// As anything else that the window asks of the program meanwhile.
#[tauri::command(async)]
fn other() -> bool {
    true
}

fn make(root: PathBuf) -> std::io::Result<Trial> {
    let one = |which: usize, next| {
        let computer = Computer::at(&root.join(NAMES[which]))?;
        let table = Table::open(&computer.data, sample::known(which == 1), next)?;
        std::io::Result::Ok((computer, table))
    };
    let computers = [one(0, (1, 11))?, one(1, (5, 40))?];
    let (first, table) = &computers[0];
    if !first.data.join("table.json").exists() {
        let folder = first.projects.join(sample::SHOP);
        sample::shop(&folder, &first.data, table)?;
        sample::larger(&folder, &first.data)?;
    }
    let stick = root.join("флашка");
    fs::create_dir_all(&stick)?;
    let now = fs::read_to_string(root.join("computer.txt")).is_ok_and(|which| which == "1");
    let places = computers.each_ref().map(|(computer, _)| computer.projects.clone());
    let told = root.join("computer.txt");
    let projects = move || {
        let second = fs::read_to_string(&told).is_ok_and(|which| which == "1");
        places[usize::from(second)].clone()
    };
    Ok(Trial {
        root,
        computers,
        now: AtomicUsize::new(now.into()),
        disk: Mutex::default(),
        held: Mutex::default(),
        copied: Copied::default(),
        answers: Answers {
            script: Arc::new(Mutex::new(Script::default())),
            stick,
            projects: Arc::new(projects),
        },
    })
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let given = std::env::var_os(DATA_FOLDER_VARIABLE).filter(|place| !place.is_empty());
            let is_script = given.is_some();
            let root = match given {
                Some(place) => std::path::absolute(PathBuf::from(place))?,
                None => app.path().local_data_dir()?.join("Project Desk Parcel Trial"),
            };
            fs::create_dir_all(&root)?;
            let trial = Arc::new(make(root.clone())?);
            let dialogs = match is_script {
                true => Either::Script(trial.answers.clone()),
                false => Either::Person(WindowsDialogs::over(app.handle().clone(), "main")),
            };
            let own = Arc::clone(&trial);
            let parcels = move || own.parcels();
            let host = Shown(Arc::clone(&trial));
            let desk = ParcelDesk::new(parcels, host, dialogs, trial.copied.clone());
            app.manage(trial);
            app.handle().plugin(init(desk))?;
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Проба на файла на проекта")
                .inner_size(1000.0, 800.0)
                .min_inner_size(640.0, 520.0)
                .data_directory(root.join("webview"))
                // Otherwise WebView2 writes what is typed into a file of its own.
                .general_autofill_enabled(false)
                .browser_accelerator_keys(false)
                .build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            seen, computer, disk, hold, run, keep_texts, work, same_name, answer, other
        ])
        .run(tauri::generate_context!())
        .expect("the trial window could not start");
}
