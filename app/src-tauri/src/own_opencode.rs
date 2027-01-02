//! OpenCode that the program fetches for itself, only when the user presses „Изтегли“: the version that was
//! tried, out of the registry of npm, into the data. The user's own OpenCode is neither changed nor
//! replaced. Which file it is and how it is compared is in `desk-opencode`, `own.rs`.

use crate::{Answered, Desk, talks_of_opencode::DATA};
use desk_core::profile::Client;
use desk_opencode_talk::To;
use desk_opencode_talk::own::{self, NotFetched, TRIED};
use serde::Serialize;
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use tauri::State;

/// On data of its own, as in every trial, only a server on this computer is asked: this is its port.
const PORT_VARIABLE: &str = "PROJECT_DESK_NPM_PORT";

#[derive(Default)]
pub struct OwnOpenCode(Mutex<Now>);

#[derive(Default)]
struct Now {
    goes: Option<Arc<Goes>>,
    failed: Option<&'static str>,
}

#[derive(Default)]
struct Goes {
    got: AtomicU64,
    stop: AtomicBool,
}

impl OwnOpenCode {
    fn now(&self) -> MutexGuard<'_, Now> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// For the page. All sizes are in bytes.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stands {
    version: &'static str,
    here: bool,
    /// The folder in which it lies, or would.
    place: String,
    packed: u64,
    unpacked: u64,
    /// So much of it has come, while it comes.
    got: Option<u64>,
    /// Why the last time did not end well.
    failed: Option<&'static str>,
}

fn code(why: NotFetched) -> Option<&'static str> {
    Some(match why {
        NotFetched::Stopped => return None,
        NotFetched::NotReached => "notReached",
        NotFetched::AnotherFile => "anotherFile",
        NotFetched::InUse => "inUse",
        NotFetched::Disk => "disk",
    })
}

fn data(desk: &Desk) -> PathBuf {
    desk.launcher.store.root.join(DATA)
}

fn server(trial: bool, port: Option<&OsStr>) -> Option<To> {
    if !trial {
        return Some(own::registry());
    }
    let port = port?.to_str()?.parse().ok().filter(|port| *port != 0)?;
    Some(To::Here(port))
}

/// Where a program is looked for: our own OpenCode comes before the one of the user.
pub fn path(desk: &Desk, client: Client) -> OsString {
    let path = crate::path();
    if client != Client::OpenCode || !own::is_there(&data(desk)) {
        return path;
    }
    let mut all = own::folder(&data(desk)).into_os_string();
    all.push(";");
    all.push(path);
    all
}

fn stands(desk: &Desk) -> Stands {
    let now = desk.own_opencode.now();
    if now.goes.is_none() {
        own::clear(&data(desk));
    }
    Stands {
        version: TRIED.version,
        here: own::is_there(&data(desk)),
        place: own::folder(&data(desk)).display().to_string(),
        packed: TRIED.packed,
        unpacked: TRIED.length,
        got: now.goes.as_ref().map(|goes| goes.got.load(Relaxed)),
        failed: now.failed,
    }
}

/// Asks nobody.
#[tauri::command(async)]
pub fn own_opencode(desk: State<'_, Arc<Desk>>) -> Stands {
    stands(&desk)
}

/// At the press of „Изтегли“ alone. Answers at once; the page asks how far it is.
#[tauri::command(async)]
pub fn fetch_own_opencode(desk: State<'_, Arc<Desk>>) -> Answered<Stands> {
    let port = std::env::var_os(PORT_VARIABLE);
    begin(&desk, server(desk.trial, port.as_deref()));
    Ok(stands(&desk))
}

fn begin(desk: &Arc<Desk>, server: Option<To>) {
    let goes = Arc::new(Goes::default());
    {
        let mut now = desk.own_opencode.now();
        if now.goes.is_some() {
            return;
        }
        let Some(_) = server else {
            now.failed = code(NotFetched::NotReached);
            return;
        };
        *now = Now {
            goes: Some(goes.clone()),
            failed: None,
        };
    }
    let desk = Arc::clone(desk);
    std::thread::spawn(move || {
        let stop = || goes.stop.load(Relaxed);
        let told = |got| goes.got.store(got, Relaxed);
        let done = server.map_or(Err(NotFetched::NotReached), |server| {
            own::fetch(server, &data(&desk), &stop, &told)
        });
        *desk.own_opencode.now() = Now {
            goes: None,
            failed: done.err().and_then(code),
        };
    });
}

#[tauri::command(async)]
pub fn stop_own_opencode(desk: State<'_, Arc<Desk>>) -> Stands {
    if let Some(goes) = &desk.own_opencode.now().goes {
        goes.stop.store(true, Relaxed);
    }
    stands(&desk)
}

#[tauri::command(async)]
pub fn remove_own_opencode(desk: State<'_, Arc<Desk>>) -> Stands {
    {
        let mut now = desk.own_opencode.now();
        if now.goes.is_none() {
            now.failed = own::remove(&data(&desk)).err().and_then(code);
        }
    }
    stands(&desk)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trial_never_reaches_the_registry_and_a_variable_leads_nobody_elsewhere() {
        let port = |text: &'static str| Some(OsStr::new(text));
        for given in [None, port("0"), port("x"), port("")] {
            assert!(server(true, given).is_none(), "{given:?}");
        }
        assert_eq!(server(true, port("4321")), Some(To::Here(4321)));
        assert_eq!(server(false, port("4321")), Some(own::registry()));
    }
}
