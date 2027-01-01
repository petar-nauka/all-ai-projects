//! What the two real checks share. `tests/real_check.rs` runs it against the stand-in; with the
//! real Claude Code only the user runs it.

#![allow(dead_code)]

use desk_claude::{Claude, Conversation, Event, Start, TurnEnd};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::hash::{BuildHasher, Hasher};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

/// What Project Desk passes on from the computer: the list of
/// `app/src-tauri/crates/desk-core/src/environment.rs`. No key and no folder of an agent is here.
const PASSED_ON: [&str; 28] = [
    "ALLUSERSPROFILE",
    "APPDATA",
    "COMMONPROGRAMFILES",
    "COMMONPROGRAMFILES(X86)",
    "COMMONPROGRAMW6432",
    "COMPUTERNAME",
    "COMSPEC",
    "HOMEDRIVE",
    "HOMEPATH",
    "LOCALAPPDATA",
    "NUMBER_OF_PROCESSORS",
    "OS",
    "PATH",
    "PATHEXT",
    "PROCESSOR_ARCHITECTURE",
    "PROGRAMDATA",
    "PROGRAMFILES",
    "PROGRAMFILES(X86)",
    "PROGRAMW6432",
    "PUBLIC",
    "SYSTEMDRIVE",
    "SYSTEMROOT",
    "TEMP",
    "TMP",
    "USERDOMAIN",
    "USERNAME",
    "USERPROFILE",
    "WINDIR",
];

/// The accounts of Claude Code that Project Desk makes, by the names of their folders.
const ACCOUNTS: [&str; 2] = ["claude-work", "claude-personal"];

pub const ANSWER: &str = "Преброй с думи от едно до двадесет.";
pub const PERMISSION: &str =
    "Създай с инструмента Write файл trial.txt в тази папка, с една дума в него: ready";

/// The start for this account of Project Desk, as the window makes it, or a sentence that says
/// what is missing. Nothing in the folder of the account is read.
pub fn start_for(
    account: Option<&str>,
    computer: &[(OsString, OsString)],
    folder: &Path,
) -> Result<Start, String> {
    let account = account.filter(|a| ACCOUNTS.contains(a)).ok_or(
        "Нищо не е изпратено. Добави накрая името на акаунта: claude-work или claude-personal.",
    )?;
    let of = |name: &str| {
        let found = computer.iter().find(|(n, _)| n.eq_ignore_ascii_case(name));
        found.map(|(_, value)| PathBuf::from(value)).ok_or(format!("Няма променлива {name}."))
    };
    let data = of("LOCALAPPDATA")?.join("Project Desk");
    let settings = data.join("profiles").join(account);
    if !settings.is_dir() {
        return Err("Нищо не е изпратено: този акаунт го няма в Project Desk.".into());
    }
    let program = of("APPDATA")?.join(r"npm\node_modules\@anthropic-ai\claude-code\bin\claude.exe");
    let mut variables: Vec<_> = computer
        .iter()
        .filter(|(name, _)| PASSED_ON.iter().any(|p| name.eq_ignore_ascii_case(p)))
        .cloned()
        .collect();
    variables.extend([
        ("CLAUDE_CONFIG_DIR".into(), settings.into()),
        ("ANTHROPIC_CONFIG_DIR".into(), data.join("anthropic").join(account).into()),
        ("DISABLE_UPDATES".into(), "1".into()),
        ("DISABLE_AUTOUPDATER".into(), "1".into()),
    ]);
    Ok(Start {
        program,
        first_arguments: vec![],
        folder: folder.into(),
        variables,
        conversation: Conversation::New(a_number()),
    })
}

/// A random UUID, from the random keys that the standard library gives each map.
pub fn a_number() -> String {
    let random = || std::collections::hash_map::RandomState::new().build_hasher().finish();
    let (a, b) = (random(), random());
    format!(
        "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
        a >> 32,
        (a >> 16) & 0xffff,
        a & 0xfff,
        0x8000 | (b >> 48) & 0x3fff,
        b & 0xffff_ffff_ffff
    )
}

/// Both checks from their first line to their last: makes an empty folder for the trial and runs
/// `check` in it.
pub fn main_of(check: impl FnOnce(&Start, &mut dyn Write)) {
    let account = std::env::args().nth(1);
    let computer: Vec<_> = std::env::vars_os().collect();
    let folder = std::env::temp_dir().join(format!("desk-claude-trial-{}", a_number()));
    match start_for(account.as_deref(), &computer, &folder) {
        Err(why) => println!("{why}"),
        Ok(_) if std::fs::create_dir(&folder).is_err() => {
            println!("Нищо не е изпратено: пробната папка не можа да се направи.");
        }
        Ok(start) => {
            check(&start, &mut std::io::stdout());
            println!("Пробната папка остава: {}", folder.display());
        }
    }
}

macro_rules! say {
    ($out:expr, $($text:tt)*) => {{
        let _ = write!($out, $($text)*);
        let _ = $out.flush();
    }};
}

/// Trial 1: sends one text and shows what came back.
pub fn answer(start: &Start, out: &mut dyn Write, longest: Duration) {
    let Some((claude, events)) = begin(start, ANSWER, out) else { return };
    let (until, mut seen) = (Instant::now() + longest, BTreeMap::new());
    loop {
        let event = match events.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(event) => event,
            Err(e) => {
                no_end(e, out);
                break;
            }
        };
        *seen.entry(kind(&event)).or_insert(0) += 1;
        match &event {
            Event::Started(about) => say!(
                out,
                "Claude Code {}, модел {}\n",
                about.version.as_deref().unwrap_or("?"),
                about.model.as_deref().unwrap_or("?")
            ),
            // A line for each part shows that they come apart.
            Event::TextPart(part) => say!(out, "  част: {:?}\n", part.text),
            Event::TurnEnded(end) => {
                turn_ended(end, out);
                break;
            }
            Event::Ended(end) => {
                say!(out, "Програмата свърши сама, код {:?}: {}\n", end.code, end.last_words);
                break;
            }
            _ => {}
        }
    }
    claude.close(Duration::from_secs(20));
    say!(out, "Какво дойде: {seen:?}\nНеразбрани редове: {:?}\n", claude.unknown());
    say!(out, "Край на програмата: {:?}\n", claude.state());
}

/// Trial 4: asks for a file, waits for the request for permission and answers nothing.
pub fn permission(start: &Start, out: &mut dyn Write, longest: Duration, quiet: Duration) {
    let Some((claude, events)) = begin(start, PERMISSION, out) else { return };
    let until = Instant::now() + longest;
    loop {
        match events.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(Event::Permission(asked)) => {
                say!(out, "Дойде искане за разрешение: инструмент {}\n", asked.tool);
                say!(out, "Никой не отговаря. Чакам още {} секунди.\n", quiet.as_secs());
                std::thread::sleep(quiet);
                let waits = claude.waiting().iter().any(|w| w.id == asked.id);
                say!(out, "Искането още чака: {}\n", if waits { "да" } else { "не" });
                break;
            }
            Ok(Event::TurnEnded(end)) => {
                say!(out, "Не дойде искане за разрешение.\n");
                turn_ended(&end, out);
                break;
            }
            Ok(Event::Ended(end)) => {
                say!(out, "Програмата свърши сама, код {:?}: {}\n", end.code, end.last_words);
                break;
            }
            Ok(_) => {}
            Err(e) => {
                no_end(e, out);
                break;
            }
        }
    }
    // Not closed but ended: a closed input would let Claude go on without the permission.
    claude.end();
    let made = start.folder.join("trial.txt").exists();
    say!(out, "Файлът trial.txt е създаден: {}\n", if made { "ДА" } else { "не" });
    say!(out, "Неразбрани редове: {:?}\n", claude.unknown());
}

fn begin(
    start: &Start,
    text: &str,
    out: &mut dyn Write,
) -> Option<(Claude, std::sync::mpsc::Receiver<Event>)> {
    let started = Claude::start(start).and_then(|(claude, events)| {
        claude.send(text)?;
        Ok((claude, events))
    });
    match started {
        Ok(started) => {
            say!(out, "Изпратено: {text}\n");
            Some(started)
        }
        Err(e) => {
            say!(out, "Нищо не е изпратено: {e}\n");
            None
        }
    }
}

fn turn_ended(end: &TurnEnd, out: &mut dyn Write) {
    if end.is_error {
        let words = end.text.clone().unwrap_or_else(|| end.errors.join("; "));
        say!(out, "Край с грешка ({}): {words}\n", end.kind);
    } else {
        say!(out, "Край на отговора, без грешка.\n");
    }
}

fn no_end(why: RecvTimeoutError, out: &mut dyn Write) {
    match why {
        RecvTimeoutError::Timeout => say!(out, "Времето изтече. Спирам програмата.\n"),
        RecvTimeoutError::Disconnected => say!(out, "Програмата вече не говори.\n"),
    }
}

/// The name of the event alone.
fn kind(event: &Event) -> String {
    format!("{event:?}").split('(').next().unwrap_or_default().into()
}
