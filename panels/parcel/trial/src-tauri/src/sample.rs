//! Two made-up computers and a made-up project. Nothing here is real: the keys, the logins and the
//! names of the accounts are invented. The tests of the bridge use it too.

use crate::table::{Row, Table};
use desk_files::{Draft, DraftLimits, Drafts, LineEndings, Version};
use desk_parcel_bridge::form::{Account, Known, Left, PlainTab, Project, Session};
use std::fs;
use std::io::{Error, Result};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};

/// The code of the terminal itself: a kept text has the form that the program gives it.
#[path = "../../../../terminal/bridge/src/kept.rs"]
#[allow(dead_code)]
pub mod terminal;

pub const SHOP: &str = "Пробен магазин";
pub const PLAN: &str = "бележки/план.md";
pub const SHELF: &str = "Рафтове";
pub const SHELF_PLAN: &str = "план.md";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
pub const KEY: &str = "example-key-not-real";

pub fn account(program: &str, name: &str) -> Account {
    Account { program: program.into(), name: name.into(), other: None }
}

/// The second computer has no „Codex · Служебен“, but another account of Codex.
pub fn known(second: bool) -> Vec<Known> {
    let codex = if second { "Домашен" } else { "Служебен" };
    vec![
        Known { id: "claude-work".into(), account: account("Claude Code", "Служебен") },
        Known { id: "codex-one".into(), account: account("Codex", codex) },
    ]
}

pub fn write(path: &Path, bytes: impl AsRef<[u8]>) -> Result<()> {
    fs::create_dir_all(path.parent().unwrap_or(path))?;
    fs::write(path, bytes)
}

/// The text of a terminal of a session, as the program keeps it.
pub fn terminal(data: &Path, project: i64, session: i64, text: &str) -> Result<()> {
    keep(data, project, &format!("session-{session}"), text)
}

fn keep(data: &Path, project: i64, place: &str, text: &str) -> Result<()> {
    let folder = data.join(format!("kept/terminals/project-{project}"));
    let kept = terminal::Keeper::new(move |_| Some(folder.clone())).keep(place, text, false);
    kept.map(|_| ()).map_err(|e| Error::other(format!("{e:?}")))
}

fn session(id: i64, name: &str, account: Account) -> Session<i64> {
    Session {
        id,
        name: name.into(),
        account,
        way: "terminal".into(),
        closed: false,
        lead: false,
        chosen: false,
        model: None,
        effort: None,
        used: 1_798_000_000_000 + id * 60_000,
        started: Some(1_798_000_000_000),
        conversation: Some(format!("made-up-{id}")),
    }
}

/// The project in this folder and in the list of the computer. Gives its number.
pub fn shop(folder: &Path, data: &Path, table: &Table) -> Result<i64> {
    for (file, text) in [
        ("README.md", "# Пробен магазин\n\nКаталог с части.\n"),
        (PLAN, "# План за търсенето\n\n1. Номерата без тирета\n2. Подредба\n"),
        ("бележки/въпроси.md", "- Кои номера са непълни?\n"),
        ("бележки/стари цени.md", "# Стари цени\n"),
        ("код/търсене.js", "export const LIMIT = 20;\n"),
        ("код/цени.js", "export const VAT = 0.2;\n"),
        (".env", KEY),
        ("ключове/server.key", KEY),
        ("auth.json", "{ \"token\": \"example-login-not-real\" }"),
        ("node_modules/part/index.js", "module.exports = 1;\n"),
        ("node_modules/part/package.json", "{}\n"),
    ] {
        write(&folder.join(file), text)?;
    }
    write(&folder.join("снимки/каталог.bin"), vec![7; 300_000])?;

    let codex = account("Codex", "Служебен");
    let claude = account("Claude Code", "Служебен");
    let number = table.change(|rows| {
        let (number, first) = rows.next;
        let project = Project {
            name: SHOP.into(),
            group: "Проби".into(),
            folder: folder.file_name().unwrap_or_default().to_string_lossy().into(),
            account: claude.clone(),
            allowed: vec![claude.clone(), codex.clone()],
            panels: None,
            left: Some(Left {
                plain: vec![PlainTab { number: 1, name: "PowerShell 1".into() }],
                shown: None,
                tasks: false,
                changes: false,
                table: false,
                halves: None,
                part: 500,
            }),
            open: None,
            sessions: vec![
                session(first, "Преглед на кода", claude),
                session(first + 1, "Превод на каталога", codex),
            ],
        };
        rows.next = (number + 1, first + 2);
        rows.projects.push(Row { number, folder: folder.into(), rows: project });
        Ok((number, first))
    });
    let (number, first) = number.map_err(Error::other)?;
    terminal(data, number, first, "Прегледах търсенето. Готово е.\n")?;
    terminal(data, number, first + 1, "Преведох 24 реда.\n")?;
    keep(data, number, &format!("terminal-{number}-1"), "PS C:\\> dir\n")?;
    draft(data, number, "бележки/идеи.md", "още незаписано")?;
    Ok(number)
}

/// A project of each computer with the same name. Nothing else of the two is the same.
pub fn other(folder: &Path, data: &Path, table: &Table, computer: &str) -> Result<i64> {
    let first = computer == "ПЪРВИ";
    let files: &[_] = if first {
        &[
            ("книги.md", "# Книгите за читалнята\n"),
            (SHELF_PLAN, "# План за читалнята\n"),
            ("рафтове/1.md", "История\n"),
            ("рафтове/2.md", "Природа\n"),
        ]
    } else {
        &[
            ("витрина.md", "# Какво стои на витрината\n"),
            (SHELF_PLAN, "# План за витрината\n"),
            ("рафтове/1.md", "Чаши\n"),
        ]
    };
    for (file, text) in files {
        write(&folder.join(file), text)?;
    }
    let account = account("Claude Code", "Служебен");
    let name = if first {
        "Подредба на книгите"
    } else {
        "Цени на витрината"
    };
    let numbers = table.change(|rows| {
        let (number, id) = rows.next;
        let project = Project {
            name: SHELF.into(),
            group: "Проби".into(),
            folder: SHELF.into(),
            account: account.clone(),
            allowed: vec![account.clone()],
            panels: None,
            left: None,
            open: None,
            sessions: vec![session(id, name, account)],
        };
        rows.next = (number + 1, id + 1);
        rows.projects.push(Row { number, folder: folder.into(), rows: project });
        Ok((number, id))
    });
    let (number, id) = numbers.map_err(Error::other)?;
    terminal(data, number, id, "Готово е.\n")?;
    Ok(number)
}

/// A text that was typed and not saved.
pub fn draft(data: &Path, project: i64, file: &str, text: &str) -> Result<()> {
    let draft = Draft {
        file: file.into(),
        text: text.into(),
        bom: false,
        line_endings: LineEndings::Lf,
        version: Version { size: 0, modified: None, sha256: [0; 32] },
    };
    let limits = DraftLimits { text: 10_000, count: 100, bytes: 1_000_000 };
    let drafts = Drafts::open(&data.join(format!("drafts/project-{project}")), &[]);
    let written = drafts.and_then(|drafts| drafts.write(&draft, &limits));
    written.map(|_| ()).map_err(|e| Error::other(format!("{e:?}")))
}

/// Of one computer: its data and the place of its projects.
pub struct Computer {
    pub data: PathBuf,
    pub projects: PathBuf,
}

impl Computer {
    pub fn at(root: &Path) -> Result<Self> {
        let made = Self { data: root.join("данни"), projects: root.join("Проекти") };
        fs::create_dir_all(&made.data)?;
        fs::create_dir_all(&made.projects)?;
        Ok(made)
    }
}

/// What the trial window has more than the tests: a history of Git and enough bytes to see how far
/// a work is.
pub fn larger(folder: &Path, data: &Path) -> Result<()> {
    for number in 1..=60_u32 {
        // Each has other bytes, and none becomes smaller when it is packed.
        let mut seed = number.wrapping_mul(2_654_435_761) | 1;
        let bytes: Vec<u8> = (0..100_000)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                (seed >> 8) as u8
            })
            .collect();
        write(&folder.join(format!("снимки/част {number:02}.jpg")), bytes)?;
    }
    let settings = data.join("празни настройки");
    fs::write(&settings, "")?;
    let git = |what: &[&str]| {
        let done = std::process::Command::new("git")
            .arg("-C")
            .arg(folder)
            .args(what)
            .env("GIT_CONFIG_GLOBAL", &settings)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .creation_flags(CREATE_NO_WINDOW)
            .output()?;
        let said = String::from_utf8_lossy(&done.stderr).into_owned();
        if done.status.success() { Ok(()) } else { Err(Error::other(said)) }
    };
    git(&["init", "-q", "-b", "главен"])?;
    git(&["config", "user.name", "Проба"])?;
    git(&["config", "user.email", "proba@example.invalid"])?;
    git(&["config", "core.autocrlf", "false"])?;
    git(&["add", "README.md", "бележки", "код"])?;
    git(&["commit", "-q", "-m", "Начало"])
}

/// As if somebody worked on this computer.
pub fn worked(folder: &Path, table: &Table, project: i64, computer: &str) -> Result<()> {
    write(&folder.join(PLAN), format!("# План\n\nПроменен на {computer}.\n"))?;
    write(&folder.join(format!("бележки/ново от {computer}.md")), "ново\n")?;
    if computer == "ПЪРВИ" {
        write(&folder.join("код/търсене.js"), "export const LIMIT = 50;\n")?;
        let _ = fs::remove_file(folder.join("бележки/стари цени.md"));
        // The second time it has the new name already.
        let _ = table.session(project, "Преглед на кода", |s| {
            s.name = "Преглед на търсенето".into()
        });
    } else {
        write(&folder.join("код/цени.js"), "export const VAT = 0.09;\n")?;
        let _ = fs::remove_file(folder.join("бележки/въпроси.md"));
    }
    Ok(())
}
