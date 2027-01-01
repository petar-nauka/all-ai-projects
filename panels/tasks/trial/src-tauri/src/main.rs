//! A window for trying the tasks, apart from the program and its data. Its sessions are made
//! up; no client is started and nothing is sent.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use desk_tasks::{Draft, Heard};
use desk_tasks_bridge::{Answer, Did, Project, Session, TaskDesk, Trouble, init};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};

/// Another place for the data, for the tests.
const DATA_FOLDER_VARIABLE: &str = "DESK_TASKS_TRIAL_DIR";

const SHOP: i64 = 1;
const LARGE: i64 = 2;
const LEAD: i64 = 1;
/// The sessions of the large project: enough for every task of one approval.
const LARGE_SESSIONS: std::ops::Range<i64> = 101..151;

/// The lead session and the three workers of the example in the plan (lines 101 to 112).
fn sessions(large: bool) -> Vec<Session> {
    let session = |number, project, name: String, program: &str, account_name: &str| Session {
        number,
        project,
        name: Some(name),
        program: program.into(),
        account: format!("trial-{program}"),
        account_name: account_name.into(),
    };
    let claude =
        |number, name: &str| session(number, SHOP, name.into(), "Claude Code", "Claude, служебен");
    let codex = |number, name: &str| session(number, SHOP, name.into(), "Codex", "Codex, служебен");
    let mut all = vec![
        claude(LEAD, "Водеща"),
        claude(2, "Каталог"),
        codex(3, "Класиране"),
        codex(4, "Проверка"),
    ];
    if large {
        all.extend(
            LARGE_SESSIONS
                .map(|n| session(n, LARGE, format!("Сесия {n}"), "Codex", "Codex, личен")),
        );
    }
    all
}

/// The folders are only named; nothing opens them.
fn projects(root: &Path, large: bool) -> Vec<Project> {
    let folder = |name: &str| root.join(name).to_string_lossy().into_owned();
    let mut all = vec![Project { number: SHOP, folder: folder("shop"), lead: Some(LEAD) }];
    if large {
        all.push(Project { number: LARGE, folder: folder("large"), lead: None });
    }
    all
}

struct Root(PathBuf);

/// What a session answers in the example. The second one also changed a file that it should not.
fn answer(session: i64) -> Answer {
    let (text, files): (&str, &[&str]) = match session {
        2 => (
            "Прочетох експорта и подготвих 24 заявки.\n1. № 40-17 → продукт 1017\n2. XR-200 → продукт 2200\n3. „хладилник ѝ“ → продукт 3105\nОстаналите 21 са в същия вид.\n\nМежду другото, кешът на търсачката е включен.",
            &[],
        ),
        3 => (
            "Точният продуктов номер вече излиза пръв. Променено е само теглото на полето „номер“.",
            &["src/search/ranking.php", "src/cart/total.php"],
        ),
        4 => (
            "Сравних 24 заявки: 21 са на същото място, 3 са по-напред, няма нови пропуски.",
            &["tests/search/before-after.csv"],
        ),
        _ => (
            "Решение: промяната да остане. Нерешен въпрос: да се показват ли сходните продукти отделно?",
            &[],
        ),
    };
    Answer { text: text.into(), files: files.iter().map(|f| (*f).into()).collect() }
}

/// What the client of this session says. Gives a sentence for the person.
#[tauri::command(async)]
fn say(desk: State<'_, TaskDesk>, session: i64, what: &str) -> Result<&'static str, String> {
    let (heard, words) = match what {
        "works" => (desk.works(session), "Сесията започна да работи по задачата си."),
        "asks" => {
            let question =
                "Част от заявките връщат само сходен продукт. Да го показвам ли в отделна група?";
            (desk.asks(session, question), "Сесията те пита нещо.")
        }
        "answers" => {
            (desk.answered(session, answer(session)), "Сесията отговори. Избери какво да се върне.")
        }
        "fails" => {
            (desk.failed(session, "rate_limit"), "Сесията спря с грешка: лимитът е достигнат.")
        }
        _ => (desk.steps_aside(session), "Водещата изчаква резултатите на другите."),
    };
    match heard {
        Ok(Heard::Changed | Heard::Same) => Ok(words),
        Ok(Heard::Late) => {
            Ok("При задачите нищо не се промени: тази сесия няма задача в това състояние.")
        }
        Err(desk_tasks::Error::NotLead) => Err("Само водещата може да изчаква другите.".into()),
        Err(error) => Err(error.to_string()),
    }
}

/// What a session is seen to do, as the window hears it from a conversation. For the script; it
/// has no button. `ended`: „good“ or „failed“ for a command, else `what` is a file of the project.
/// `helper`: a helper of the session did it.
#[tauri::command(async)]
fn did(
    desk: State<'_, TaskDesk>,
    root: State<'_, Root>,
    session: i64,
    what: &str,
    ended: &str,
    helper: bool,
) {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64;
    let shop = root.0.join("shop");
    let did = if ended.is_empty() {
        Did::Wrote { files: vec![shop.join(what).to_string_lossy().into_owned()], at: now }
    } else {
        Did::Ran {
            command: what.into(),
            folder: shop.to_string_lossy().into_owned(),
            exact: false,
            helper,
            good: ended == "good",
            code: None,
            began: now,
            at: now,
        }
    };
    desk.did(session, now, did);
}

#[tauri::command]
fn text(which: &str) -> &'static str {
    match which {
        "example" => include_str!("../../example.txt"),
        _ => include_str!("../../faults.txt"),
    }
}

/// A thousand tasks in a project of their own, in twenty approvals.
#[tauri::command(async)]
fn many(desk: State<'_, TaskDesk>, root: State<'_, Root>) -> Result<(), Trouble> {
    desk.set_projects(projects(&root.0, true))?;
    desk.set_sessions(sessions(true));
    let there = desk.tasks().iter().filter(|t| t.project == LARGE).count();
    for part in there / 50..20 {
        let drafts = LARGE_SESSIONS.enumerate().map(|(n, session)| {
            let draft = Draft {
                name: format!("Задача {}", part * 50 + n + 1),
                goal: "Прегледай една страница и запиши какво липсва в нея.".into(),
                expected: "Кратък списък".into(),
                files: vec![format!("pages/{}.md", n % 40)],
                depends: vec![],
                accept: vec!["Списъкът е проверен".into()],
            };
            (draft, session, false)
        });
        desk.approve(&format!("many {part}"), LARGE, drafts.collect())?;
    }
    Ok(())
}

/// The user removes the large project. For the script; it has no button.
#[tauri::command(async)]
fn forget(desk: State<'_, TaskDesk>) -> Result<(), Trouble> {
    Ok(desk.forget_project(LARGE)?)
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
                None => app.path().local_data_dir()?.join("Project Desk Tasks Trial"),
            };
            let folder = root.join("tasks");
            std::fs::create_dir_all(&folder)?;
            // The real window gives each task on to the overview here.
            let desk = TaskDesk::open(&folder, |_| {})?;
            desk.set_projects(projects(&root, true))?;
            let large = desk.tasks().iter().any(|t| t.project == LARGE);
            desk.set_projects(projects(&root, large))?;
            desk.set_sessions(sessions(large));
            app.handle().plugin(init(desk))?;
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Проба на задачите")
                .inner_size(1180.0, 820.0)
                .min_inner_size(720.0, 520.0)
                .data_directory(root.join("webview"))
                // Otherwise WebView2 writes what is typed into a file of its own.
                .general_autofill_enabled(false)
                .browser_accelerator_keys(false)
                .build()?;
            app.manage(Root(root));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![say, did, text, many, forget, restart])
        .run(tauri::generate_context!())
        .expect("the trial window could not start");
}
