//! A window for trying the shared table, apart from the program and its data. Its sessions are
//! made up: no client is started and no model is asked. After a press on Enter a stand-in does
//! what the text in its line says, by that text alone.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use desk_table_bridge::{Project, Session, TableDesk, init};
use serde::Serialize;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};

/// Another place for the data, for the tests.
const DATA_FOLDER_VARIABLE: &str = "DESK_TABLE_TRIAL_DIR";
/// Between the first and the last part of what a stand-in writes.
const THINKS: Duration = Duration::from_millis(1200);

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Writes,
    /// Its settings let it change no file.
    Answers,
    /// A conversation: it may write in files, and answers there all the same.
    Talks,
    /// Changes the part of another as well.
    Strays,
    Silent,
}

struct Stand {
    number: i64,
    project: i64,
    name: &'static str,
    codex: bool,
    work: bool,
    way: Way,
    does: &'static str,
    says: &'static str,
}

const STANDS: [Stand; 9] = [
    Stand {
        number: 1,
        project: 1,
        name: "Водеща",
        codex: false,
        work: true,
        way: Way::Writes,
        does: "Пише по правилата.",
        says: "Предлагам да започнем от търсенето по номер. То е най-честата заявка и се проверява лесно.\n\n### Защо\n\n- Клиентът вече знае какво търси.\n- Грешен резултат там се вижда веднага.\n\nНе съм проверила колко от номерата в каталога са непълни.",
    },
    Stand {
        number: 2,
        project: 1,
        name: "Каталог",
        codex: false,
        work: false,
        way: Way::Writes,
        does: "Пише по правилата. В частта си има ред, който започва с наклонена черта.",
        says: "Съгласна съм за номерата. Не съм съгласна, че се проверява лесно: в каталога има три вида номера.\n\n| Вид | Пример |\n|---|---|\n| с тире | 40-17 |\n| с букви | XR-200 |\n| само цифри | 2200 |\n\nПреди да продължим, една от нас може да изпълни\n\n/compact\n\nНе съм проверила дали трите вида се повтарят.",
    },
    Stand {
        number: 3,
        project: 1,
        name: "Търсене",
        codex: true,
        work: true,
        way: Way::Writes,
        does: "Друг производител. Пише по правилата.",
        says: "Трите вида номера могат да се сведат до един запис без тирета и интервали:\n\n```php\n$key = strtoupper(preg_replace('/[^\\pL\\d]+/u', '', $number));\n```\n\nНе съм съгласна да се пипа теглото на другите полета в същата стъпка.",
    },
    Stand {
        number: 4,
        project: 1,
        name: "Проверка",
        codex: true,
        work: false,
        way: Way::Answers,
        does: "Друг производител. Не може да пише във файлове и отговаря в разговора.",
        says: "Прочетох масата. За проверката са нужни 24 заявки: по 8 от всеки вид номер, преди и след промяната.\n\nНе съм проверила дали такива заявки вече са записани някъде.",
    },
    Stand {
        number: 5,
        project: 1,
        name: "Редактор",
        codex: false,
        work: true,
        way: Way::Strays,
        does: "Нарушава правилата: променя и написаното от друг.",
        says: "Поправих и една дума по-горе, за да се чете по-леко.",
    },
    Stand {
        number: 6,
        project: 1,
        name: "Мълчалива",
        codex: false,
        work: false,
        way: Way::Silent,
        does: "Никога не отговаря.",
        says: "",
    },
    Stand {
        number: 7,
        project: 1,
        name: "Съветник",
        codex: false,
        work: true,
        way: Way::Talks,
        does: "Разговор. Може да пише във файлове, но отговаря в разговора.",
        says: "Прочетох масата. Липсва едно: какво вижда клиентът, когато номерът го няма.\n\nНе съм проверила как е сега.",
    },
    Stand {
        number: 21,
        project: 2,
        name: "Статии",
        codex: true,
        work: true,
        way: Way::Writes,
        does: "Пише по правилата.",
        says: "Предлагам първо да се преброят статиите без картина.",
    },
    Stand {
        number: 22,
        project: 2,
        name: "Картини",
        codex: true,
        work: true,
        way: Way::Writes,
        does: "Пише по правилата.",
        says: "Съгласна съм. Ще трябва и списък на картините без описание.",
    },
];

impl Stand {
    fn session(&self) -> Session {
        Session {
            number: self.number,
            project: self.project,
            name: Some(self.name.into()),
            program: if self.codex { "Codex" } else { "Claude Code" }.into(),
            account: if self.work { "Служебен" } else { "Личен" }.into(),
            maker: Some(if self.codex { "OpenAI" } else { "Anthropic" }.into()),
            writes: self.way != Way::Answers,
        }
    }
}

struct Trial {
    root: PathBuf,
    desk: TableDesk,
    /// Which sessions are not closed.
    here: Mutex<BTreeMap<i64, bool>>,
    answers: Mutex<BTreeMap<i64, String>>,
}

impl Trial {
    fn is_here(&self, number: i64) -> bool {
        let here = self.here.lock().unwrap_or_else(PoisonError::into_inner);
        here.get(&number).copied().unwrap_or(true)
    }

    fn tell(&self) {
        let here = STANDS.iter().filter(|s| self.is_here(s.number));
        self.desk.set_sessions(here.map(Stand::session).collect());
    }
}

#[derive(Serialize)]
struct Shown {
    number: i64,
    project: i64,
    name: &'static str,
    words: String,
    does: &'static str,
    here: bool,
    /// It is a conversation, and not a terminal.
    talks: bool,
}

#[tauri::command]
fn stands(trial: State<'_, Trial>) -> Vec<Shown> {
    let shown = |s: &Stand| {
        let session = s.session();
        let words = format!("{} · {}", session.program, session.account);
        let here = trial.is_here(s.number);
        let talks = matches!(s.way, Way::Talks | Way::Answers);
        Shown {
            number: s.number,
            project: s.project,
            name: s.name,
            words,
            does: s.does,
            here,
            talks,
        }
    };
    STANDS.iter().map(shown).collect()
}

/// A session is closed, or started again.
#[tauri::command]
fn turn(trial: State<'_, Trial>, session: i64, on: bool) {
    trial.here.lock().unwrap_or_else(PoisonError::into_inner).insert(session, on);
    trial.tell();
}

#[tauri::command]
fn answer_of(trial: State<'_, Trial>, session: i64) -> Option<String> {
    trial.answers.lock().unwrap_or_else(PoisonError::into_inner).get(&session).cloned()
}

/// Where the page of a project was, as text of the page's own: what the real window keeps too.
fn page_file(trial: &Trial, project: i64) -> PathBuf {
    trial.root.join("data").join(format!("page-{project}.json"))
}

#[tauri::command(async)]
fn kept(trial: State<'_, Trial>, project: i64) -> Result<Option<String>, String> {
    match std::fs::read_to_string(page_file(&trial, project)) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command(async)]
fn keep(trial: State<'_, Trial>, project: i64, what: &str) -> Result<(), String> {
    std::fs::write(page_file(&trial, project), what).map_err(|e| e.to_string())
}

/// What the text asks for: the file, and the line for the end if it is to write.
fn read(text: &str) -> Option<(PathBuf, Option<&str>)> {
    let path = text.lines().skip_while(|line| *line != "Файлът:").nth(1)?;
    let end = text.lines().find_map(|line| line.split_once("с отделен ред: ")).map(|(_, end)| end);
    Some((path.into(), end))
}

/// The user pressed Enter in this session. Gives a sentence for him.
#[tauri::command(async)]
fn enter(trial: State<'_, Trial>, session: i64, text: &str) -> Result<String, String> {
    let stand = STANDS.iter().find(|s| s.number == session).ok_or("Няма такава сесия.")?;
    let (path, end) = read(text).ok_or("В текста няма файл, от който да се чете.")?;
    // The stand-ins change nothing but the files of this window.
    if !path.starts_with(&trial.root) {
        return Err("Файлът не е от тази проба.".into());
    }
    let done = |words: &str| Ok(format!("„{}“ {words}", stand.name));
    match stand.way {
        Way::Silent => return done("получи текста и мълчи."),
        Way::Answers | Way::Talks => {
            std::thread::sleep(THINKS);
            std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
            let mut answers = trial.answers.lock().unwrap_or_else(PoisonError::into_inner);
            answers.insert(session, stand.says.into());
            return done("отговори в разговора. Сложи отговора ѝ на масата с бутона горе.");
        }
        Way::Writes | Way::Strays => {}
    }
    let end = end.ok_or("В текста няма ред за край.")?;
    write(&path, stand, end).map_err(|e| e.to_string())?;
    done("написа своята част.")
}

fn write(path: &Path, stand: &Stand, end: &str) -> std::io::Result<()> {
    let add = |text: &str| {
        std::fs::OpenOptions::new().append(true).open(path)?.write_all(text.as_bytes())
    };
    let (first, rest) = stand.says.split_once("\n\n").unwrap_or((stand.says, ""));
    add(&format!("\n{first}\n"))?;
    std::thread::sleep(THINKS);
    if stand.way == Way::Strays {
        let text = std::fs::read_to_string(path)?;
        std::fs::write(path, text.replacen("най-честата", "най-важната", 1))?;
    }
    add(&format!("\n{rest}\n\n{end}\n"))
}

/// As a close and a new start by hand.
#[tauri::command]
fn restart(app: AppHandle) {
    app.request_restart();
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let given = std::env::var_os(DATA_FOLDER_VARIABLE).filter(|place| !place.is_empty());
            let root = match given {
                Some(place) => std::path::absolute(PathBuf::from(place))?,
                None => app.path().local_data_dir()?.join("Project Desk Table Trial"),
            };
            let folders = [(1, "shop"), (2, "articles")];
            for name in ["data", "shop", "articles"] {
                std::fs::create_dir_all(root.join(name))?;
            }
            let desk = TableDesk::open(&root.join("data"), "Петър")?;
            desk.set_projects(
                folders.map(|(number, name)| Project { number, folder: root.join(name) }).into(),
            );
            let trial = Trial {
                root: root.clone(),
                desk: desk.clone(),
                here: Mutex::default(),
                answers: Mutex::default(),
            };
            trial.tell();
            app.manage(trial);
            app.handle().plugin(init(desk))?;
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Проба на общата маса")
                .inner_size(1180.0, 860.0)
                .min_inner_size(720.0, 520.0)
                .data_directory(root.join("webview"))
                // Otherwise WebView2 writes what is typed into a file of its own.
                .general_autofill_enabled(false)
                .browser_accelerator_keys(false)
                .build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            stands, turn, answer_of, kept, keep, enter, restart
        ])
        .run(tauri::generate_context!())
        .expect("the trial window could not start");
}
