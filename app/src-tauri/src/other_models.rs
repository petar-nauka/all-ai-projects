//! The model of another maker inside Claude Code, paid with a key from „Тайни“: the press before
//! each start, the key at the last moment, and what the page asks. What has to be right before a
//! start is in `desk_core::other_model`, and `accounts.rs` asks it.
//!
//! No text here holds the key, and nothing here writes to a log.

use crate::accounts::{Listed, change_list};
use crate::terminals::{Wanted, wanted};
use crate::{Answered, Desk, text};
use desk_accounts::Now;
use desk_core::accounts::Heard;
use desk_core::error::DeskError;
use desk_core::other_model::{
    KEY_VARIABLE, Key, LoggedIn, NO_KEY, OtherModel, SERVICES, Service, brings_a_login,
    has_of_a_login, needs_a_key,
};
use desk_opencode_talk::{keys, secret};
use desk_secret_use_bridge::{Hidden, SecretError, Store};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::ffi::OsString;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};
use tauri::State;

/// From „плаща се“ to the look at the key and the login. In a folder that is new for the account the
/// question whether it is trusted lies between them, and the user reads it.
const PRESS_MEANT: Duration = Duration::from_secs(5 * 60);
/// From that look to the start itself. Nobody is asked anything between them.
const STILL_MEANT: Duration = Duration::from_secs(60);
/// No program can be started with it, neither in a terminal nor outside one: its name ends with a
/// zero character, which Windows does not take.
const NOT_TO_START: &str = "PROJECT_DESK_NOT_TO_START\0";

/// What the user said with the press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Press {
    /// He has read that this version of the program has not worked with the service yet.
    pub version_is_fine: bool,
}

/// One start may have the key.
struct Let {
    account: String,
    /// [`NO_KEY`] for a place that wants none.
    key: i64,
    key_since: u64,
    version: String,
    at: Instant,
}

/// Of the sessions whose account works with the login that is set in Windows.
#[derive(Default)]
struct OfWindows {
    /// One start may have it.
    lets: HashMap<i64, Instant>,
    /// These sessions were started with it last.
    with: HashSet<i64>,
}

#[derive(Default)]
struct Sessions {
    pressed: HashMap<i64, (Press, Instant)>,
    lets: HashMap<i64, Let>,
    windows: OfWindows,
    /// The account and the version of the program, until it has answered once.
    first_answer: HashMap<i64, (String, String)>,
    /// By session, the key with which its program was started last.
    keys: HashMap<i64, i64>,
    /// By session, the model that was asked last in its terminal.
    answers: HashMap<i64, String>,
}

/// What one start of OpenCode gets for its relay. Not `Debug`: it can hold a key.
pub struct OfStart {
    /// Nothing for a place that wants none.
    pub key: Option<String>,
}

#[derive(Default)]
pub struct OtherModels {
    sessions: Mutex<Sessions>,
    bell: OnceLock<Box<dyn Fn() + Send + Sync>>,
}

impl OtherModels {
    fn all(&self) -> MutexGuard<'_, Sessions> {
        self.sessions.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// From now on this is called when another session works with the login of Windows, or one no more.
    pub fn ring(&self, bell: impl Fn() + Send + Sync + 'static) {
        let _ = self.bell.set(Box::new(bell));
    }

    /// The sessions whose program was started last with the login of Windows. While that program runs
    /// it is paid so, whatever has become of the tick.
    pub fn with_windows(&self) -> Vec<i64> {
        let mut all: Vec<_> = self.all().windows.with.iter().copied().collect();
        all.sort_unstable();
        all
    }

    fn press(&self, session: i64, press: Press) {
        self.all().pressed.insert(session, (press, Instant::now()));
    }

    /// One press is for one start.
    pub fn take_press(&self, session: i64) -> Option<Press> {
        let (press, at) = self.all().pressed.remove(&session)?;
        (at.elapsed() < PRESS_MEANT).then_some(press)
    }

    /// A start that was refused before anything was asked: its press and its key are for no other.
    pub fn forgets(&self, session: i64) {
        let mut all = self.all();
        all.pressed.remove(&session);
        all.lets.remove(&session);
        all.windows.lets.remove(&session);
    }

    /// Everything was as it has to be: the next start of this session may have the login of Windows.
    pub fn lets_windows(&self, session: i64) {
        self.all().windows.lets.insert(session, Instant::now());
    }

    /// Whether this start is as it was let. What the variables have and what the user has pressed for
    /// have to be the same: the tick can have changed between the two. And something of a login that is
    /// none by itself starts nothing: the one in the folder would be used, at an address of Windows.
    fn windows_agree(&self, session: Option<i64>, variables: &[(OsString, OsString)]) -> bool {
        let has = has_of_a_login(variables);
        let Some(id) = session else { return !has };
        let mut all = self.all();
        let at = all.windows.lets.remove(&id);
        let was_let = at.is_some_and(|at| at.elapsed() < STILL_MEANT);
        let agree = was_let == has && (!has || brings_a_login(variables));
        let changed = if has && agree {
            all.windows.with.insert(id)
        } else {
            all.windows.with.remove(&id)
        };
        drop(all);
        if let Some(bell) = self.bell.get().filter(|_| changed) {
            bell();
        }
        agree
    }

    pub fn has_windows(&self, session: i64) -> bool {
        self.all().windows.with.contains(&session)
    }

    /// Everything was as it has to be: the next start of this session gets the key.
    pub fn lets(&self, session: i64, account: &str, other: &OtherModel, version: String) {
        let one = Let {
            account: account.into(),
            key: if other.needs_key() { other.key } else { NO_KEY },
            key_since: other.key_since,
            version,
            at: Instant::now(),
        };
        self.all().lets.insert(session, one);
    }

    /// Just before every start of a program. One with the login of Windows goes on only when it was
    /// pressed for. When the program is for another service, the key is put in, or the start is made
    /// impossible: without a key Claude Code would send there a login that it finds, or ask the user
    /// for one.
    pub fn put_key(&self, desk: &Desk, place: &str, variables: &mut Vec<(OsString, OsString)>) {
        let session = match wanted(place) {
            Some(Wanted::Session(id)) => Some(id),
            _ => None,
        };
        if let Some(id) = session {
            self.all().answers.remove(&id);
        }
        let agree = self.windows_agree(session, variables);
        if agree && !needs_a_key(variables) {
            return;
        }
        let good = session.and_then(|id| Some((id, self.take_let(desk, id).filter(|_| agree)?)));
        let Some((id, (one, value))) = good else {
            variables.push((NOT_TO_START.into(), "1".into()));
            return;
        };
        variables.push((KEY_VARIABLE.into(), value.expose().into()));
        let mut all = self.all();
        all.keys.insert(id, one.key);
        all.first_answer.insert(id, (one.account, one.version));
    }

    /// What was let for this session, once, with the value of its key as it was let.
    fn take_let(&self, desk: &Desk, session: i64) -> Option<(Let, Hidden)> {
        let one = self.all().lets.remove(&session)?;
        let is_right =
            one.at.elapsed() < STILL_MEANT && since(desk, one.key) == Ok(Some(one.key_since));
        let value = store(desk).value(one.key).ok().filter(|_| is_right)?;
        Some((one, value))
    }

    /// For OpenCode, whose relay has the key in this same program: nothing of it is in a variable. Without
    /// an answer nothing starts.
    pub fn take_key(&self, desk: &Desk, session: i64) -> Option<OfStart> {
        let wants_none = |one: &Let| one.key == NO_KEY && one.at.elapsed() < STILL_MEANT;
        if self.all().lets.get(&session).is_some_and(wants_none) {
            let mut all = self.all();
            all.lets.remove(&session);
            all.keys.remove(&session);
            return Some(OfStart { key: None });
        }
        let (one, value) = self.take_let(desk, session)?;
        self.all().keys.insert(session, one.key);
        Some(OfStart {
            key: Some(value.expose().into()),
        })
    }

    /// The keys that the programs in these places have: they go on with them after „Тайни“ is locked.
    pub fn staying(&self, running: &[String]) -> BTreeSet<i64> {
        let all = self.all();
        let session = |place: &String| match wanted(place) {
            Some(Wanted::Session(id)) => Some(id),
            _ => None,
        };
        let keys = running.iter().filter_map(session);
        keys.filter_map(|id| all.keys.get(&id).copied()).collect()
    }

    /// Claude Code says at the end of a turn in a terminal which model it asked. Whether that is news.
    pub fn answers(&self, session: i64, model: &str) -> bool {
        let mut all = self.all();
        let of_ours = all.keys.contains_key(&session);
        of_ours && all.answers.insert(session, model.into()).as_deref() != Some(model)
    }

    /// The model has answered a session: the version of the program works with the service.
    pub fn answered(&self, desk: &Desk, session: i64) {
        let Some((account, version)) = self.all().first_answer.remove(&session) else {
            return;
        };
        if version == NOT_KNOWN {
            return;
        }
        if let Ok(projects) = desk.database() {
            // Lost only for the warning after the next update.
            let _ = projects.worked_with(&account, &version);
        }
    }
}

/// Asked by the panels of Claude Code and of OpenCode before each message. One of a session with another service or
/// with the login of Windows is paid. The program that runs already has the key, so only this keeps a
/// message back once the user has taken the account away from the project, or the tick from it.
pub fn may_send(desk: &Desk, place: &str) -> Answered<()> {
    let Some(Wanted::Session(session)) = wanted(place) else {
        return Ok(());
    };
    // While the files of its project go back: it would read them half changed.
    if let Some(why) = crate::parcels::why_not(desk, place) {
        return Err(why.into());
    }
    let has_windows = desk.other_models.has_windows(session);
    let projects = desk.projects()?;
    let own = projects.to_show(session).map(|what| what.profile);
    if own.is_ok_and(|own| own.other.is_none()) && !has_windows {
        return Ok(());
    }
    match projects.to_start(session) {
        Ok(what) if has_windows && !what.profile.from_windows => Err(no_tick_now().into()),
        Ok(_) => Ok(()),
        Err(DeskError::AccountNotAllowed) => Err(not_allowed_now().into()),
        Err(why) => Err(text(why)),
    }
}

fn no_tick_now() -> &'static str {
    desk_words::text(
        "Отметката „Ползвай входа, зададен в Windows“ вече я няма, а тази сесия е пусната с него. Затова нищо не се изпраща. Ако още работи, натисни „Спри процеса“, после „Продължи“.",
        "The tick “Use the login set in Windows” is gone, and this session was started with it. So nothing is sent. If it still runs, press “Stop the process”, then “Continue”.",
    )
}

fn not_allowed_now() -> &'static str {
    desk_words::text(
        "Акаунтът вече не е разрешен в този проект, затова нищо не се изпраща и не се плаща. Отметни го пак в „Настройки“ на проекта.",
        "The account is no longer allowed in this project, so nothing is sent and nothing is paid. Tick it again in the project “Settings”.",
    )
}

/// As a version is written when the program does not say its own.
pub const NOT_KNOWN: &str = "0.0.0";

/// The one of the whole window: opened on the page, it is open here.
fn store(desk: &Desk) -> Store {
    desk.secret_uses.store(&desk.launcher.store.root)
}

/// Since when the key has its value. `Err`: the list does not open.
fn since(desk: &Desk, key: i64) -> Result<Option<u64>, ()> {
    let all = store(desk).list().map_err(drop)?;
    Ok(all.iter().find(|e| e.number == key).map(|e| e.value_since))
}

/// What „Тайни“ says of the key now. It is opened, so that one that does not open is said before
/// the start, and forgotten at once.
pub fn key(desk: &Desk, other: &OtherModel) -> Key {
    if !other.needs_key() {
        return Key::There(other.key_since);
    }
    match since(desk, other.key) {
        Err(()) => Key::Shut,
        Ok(None) => Key::Gone,
        Ok(Some(since)) => match store(desk).value(other.key).map(drop) {
            Ok(()) => Key::There(since),
            Err(SecretError::Locked) => Key::Locked,
            Err(_) => Key::Shut,
        },
    }
}

/// Only a clear answer that nobody is there is a no.
pub fn logged_in(heard: &Heard) -> LoggedIn {
    match heard.now {
        _ if heard.elsewhere => LoggedIn::NotKnown,
        Now::LoggedOut => LoggedIn::Nobody,
        Now::Login(_) => LoggedIn::Somebody,
        Now::Refused | Now::Unread(_) => LoggedIn::NotKnown,
    }
}

/// What the start of a session with another service has beside its own arguments: the settings, and
/// one line that tells the model who it is. Without it a model that finds itself in Claude Code calls
/// itself a Claude: seen by the user on 2026-12-31.
///
/// DOCUMENTED: `cli-reference`, "System prompt flags", read on 2026-12-31: it works in both ways. A
/// conversation that began without the line gets it only once Claude Code has made it shorter.
pub fn add_to_start(arguments: &mut Vec<OsString>, other: &OtherModel) -> Result<(), DeskError> {
    join_settings(arguments, other)?;
    arguments.extend(["--append-system-prompt".into(), other.who_it_is()?.into()]);
    Ok(())
}

/// Claude Code takes `--settings` once. When what is there cannot be read, nothing may start: the
/// start would be without the one or without the other.
fn join_settings(arguments: &mut Vec<OsString>, other: &OtherModel) -> Result<(), DeskError> {
    let mut more = other.settings()?;
    let (never, asked) = kept_from_it();
    if let Some(Value::Array(deny)) = more.pointer_mut("/permissions/deny") {
        deny.extend(never.into_iter().map(Value::from));
    }
    more["permissions"]["ask"] = asked.into();
    let at = arguments.iter().position(|one| one == "--settings");
    let Some(place) = at.and_then(|at| arguments.get_mut(at + 1)) else {
        arguments.extend(["--settings".into(), more.to_string().into()]);
        return Ok(());
    };
    let there = place
        .to_str()
        .and_then(|text| serde_json::from_str(text).ok());
    let (Some(Value::Object(mut all)), Value::Object(more)) = (there, more) else {
        return Err(DeskError::BadSettings);
    };
    all.extend(more);
    *place = Value::Object(all).to_string().into();
    Ok(())
}

/// The ways in which a `grep` goes through all files, `.env` too: nobody asks about them. They are refused and
/// not asked about, because the search of Claude Code itself does the same work and keeps `.env` out.
const THROUGH_ALL: [&str; 11] = [
    "-r",
    "-R",
    "-nr",
    "-nR",
    "-ir",
    "-lr",
    "-Er",
    "-hr",
    "-inr",
    "-nir",
    "--recursive",
];

/// The files that such a model does not read, and those for which Claude Code asks the user first: what it
/// reads goes to another company. One list with OpenCode. A session with Claude itself has none of these rules.
///
/// Seen with the real Claude Code 2.1.358 and a made-up service, on 2027-01-01: a denial holds in capital
/// letters, for the short name, above the project, for a helper, for writing, for `cat .env` and
/// `Get-Content .env`, and when the project allows everything by its settings and by a hook; a question holds
/// there too. What goes through without a question: `cat .e*`, `egrep -r`, `git grep` where `.env` is in git,
/// `Get-ChildItem -Recurse | Get-Content`, `cat SERVER.PEM` in Bash, and the search of Claude Code through a
/// folder with files that are only asked about. Above the project `.env.local` is asked about, and a project
/// that allows all reading opens it.
fn kept_from_it() -> (Vec<String>, Vec<String>) {
    let anywhere = |name: &str| format!("Read(//**/{name})");
    let never = secret().map(|one| match one {
        // The second stream of the file. With `:*` at its end it would be a rule of another kind.
        ("*::*", _) => anywhere("*.env:?*"),
        // Its short name. The sign alone can stand in the folder for temporary files, which Claude Code needs.
        ("*~*", _) => anywhere("env~*"),
        // Only below the project: a `!` takes nothing out of a rule for every disk. Above it Claude Code asks.
        ("*.env.*", _) => "Read(*.env.*)".into(),
        (name, "deny") => anywhere(name),
        (name, _) => format!("Read(!{name})"),
    });
    let searches = THROUGH_ALL.into_iter().flat_map(|form| {
        // Right behind the name, or behind other words. A named file and what comes through a pipe stay free.
        ["", "* "].map(|before| format!("Bash(grep {before}{form}*)"))
    });
    let others = [
        "Bash(git grep *--no-index*)",
        "PowerShell(*-Recurse*Select-String*)",
    ];
    let never = never.chain(searches).chain(others.map(String::from));
    // A question about a file is not one about a command that prints it.
    let named = ["Bash", "PowerShell"].into_iter().flat_map(|shell| {
        let names = [".env"].into_iter().chain(keys());
        names.map(move |name| format!("{shell}(*{}*)", name.replace('/', "*").trim_matches('*')))
    });
    (never.collect(), keys().map(anywhere).chain(named).collect())
}

/// The services that can be added, with their models and prices.
#[tauri::command]
pub fn services() -> &'static [Service] {
    SERVICES
}

/// The account of this session with the model that it would start with; nothing for one of a login.
/// Also while the project does not allow the account: a program that works then is still paid.
#[tauri::command(async)]
pub fn other_model_of(desk: State<'_, Arc<Desk>>, id: i64) -> Answered<Option<OtherModel>> {
    other_of(&desk, id).map_err(text)
}

fn other_of(desk: &Desk, id: i64) -> Result<Option<OtherModel>, DeskError> {
    Ok(desk.database()?.to_show(id)?.profile.other)
}

/// The model that Claude Code asked last in the terminal of this session. The page asks again when it
/// hears `desk-answers`. A conversation has the name from the answers themselves. MEASURED, 2.1.358
/// with a server on this computer: an answer with another name does not change this one.
#[tauri::command]
pub fn who_answers(desk: State<'_, Arc<Desk>>, id: i64) -> Option<String> {
    desk.other_models.all().answers.get(&id).cloned()
}

/// See [`OtherModels::with_windows`]. The page asks again when it hears of the accounts.
#[tauri::command]
pub fn started_with_windows(desk: State<'_, Arc<Desk>>) -> Vec<i64> {
    desk.other_models.with_windows()
}

/// „Пусни“. It starts nothing: the start that follows asks whether it was pressed. `service` and `model` are
/// what stood beside the button: when the session has others by now, the press was for those and not for these.
#[tauri::command(async)]
pub fn pay_for_start(
    desk: State<'_, Arc<Desk>>,
    id: i64,
    version_is_fine: bool,
    service: Option<String>,
    model: Option<String>,
) -> Answered<()> {
    pay(&desk, id, version_is_fine, service.zip(model)).map_err(text)
}

fn pay(
    desk: &Desk,
    id: i64,
    version_is_fine: bool,
    stood: Option<(String, String)>,
) -> Result<(), DeskError> {
    let other = other_of(desk, id)?;
    // A start with the login of Windows is pressed for too, and has no model.
    let now = other
        .as_ref()
        .map(|other| (other.service.clone(), other.model.clone()));
    if now != stood {
        return Err(DeskError::OtherModelChanged);
    }
    if let Some(place) = other.as_ref().and_then(OtherModel::place) {
        crate::model_places::is_asked(desk, place);
    }
    desk.other_models.press(id, Press { version_is_fine });
    Ok(())
}

/// Another model for its new sessions, or its key chosen again.
#[tauri::command(async)]
pub fn change_other_account(
    desk: State<'_, Arc<Desk>>,
    account: String,
    model: String,
    key: i64,
) -> Answered<Listed> {
    let since = chosen(&desk, key)?;
    change_list(&desk, |p| {
        p.change_other(&account, &model, key, since)?;
        Ok(account.clone())
    })
}

/// The key as it is on the day when the user chooses it.
fn chosen(desk: &Desk, key: i64) -> Answered<u64> {
    match since(desk, key) {
        Ok(Some(since)) => Ok(since),
        Ok(None) => Err(desk_words::text(
            "Този ключ вече го няма в „Тайни“. Избери друг.",
            "This key is no longer in “Secrets”. Choose another one.",
        )
        .into()),
        Err(()) => Err(desk_words::text(
            "„Тайни“ не се отваря, затова нищо не е записано.",
            "“Secrets” does not open, so nothing was saved.",
        )
        .into()),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::parcels::tests::{Place, place};
    use desk_core::accounts::Say;
    use desk_core::other_model::Held;
    use desk_core::programs::find;
    use desk_core::sessions::prepare;
    use desk_core::start::Way;
    use desk_secrets_bridge::{Change, Cost, For};
    use std::fs;
    use std::path::Path;

    /// Made up, and looked for everywhere.
    const KEY: &str = "made-up-key-0f3a9c";

    pub(crate) struct Paid {
        pub(crate) p: Place,
        account: String,
        pub(crate) session: i64,
        key: i64,
    }

    pub(crate) fn paid(way: Way) -> Paid {
        let p = place();
        let desk = &p.here.0;
        let programs = &desk.launcher.programs;
        fs::write(programs.join("claude.exe"), "never run").unwrap();
        let value = Hidden::new(KEY.into());
        let nobody = For::Chosen(vec![]);
        let key = store(desk).add("Ollama ключ", &value, nobody, true);
        let key = key.unwrap();
        let other = OtherModel {
            service: "ollama".into(),
            model: "glm-5.3-flash".into(),
            key,
            key_since: since(desk, key).unwrap().unwrap(),
            worked_with: None,
        };
        let mut projects = desk.projects().unwrap();
        let account = projects
            .add_other(&desk.launcher.store, "Ollama", &other)
            .unwrap();
        let all = projects.arrangement().unwrap().projects;
        let one = &all[0];
        let mut allowed = one.allowed.clone();
        allowed.push(account.clone());
        projects
            .change(one.id, &one.name, &one.group, &one.profile, &allowed)
            .unwrap();
        let installed = find(desk_core::profile::Client::ClaudeCode, programs.as_os_str()).unwrap();
        let made = projects.add_session(one.id, &account, way, &installed);
        let session = made.unwrap().chosen.unwrap();
        drop(projects);
        Paid {
            account,
            session,
            key,
            p,
        }
    }

    impl Paid {
        fn desk(&self) -> &Desk {
            &self.p.here.0
        }

        fn other(&self) -> OtherModel {
            let what = self.desk().projects().unwrap().to_start(self.session);
            what.unwrap().profile.other.unwrap()
        }

        fn place(&self) -> String {
            format!("session-{}", self.session)
        }

        /// As a start asks, when nobody is logged in.
        fn asks(&self) -> (Say, Option<Held>) {
            let press = self.desk().other_models.take_press(self.session);
            let seen = crate::accounts::decide_paid(
                self.desk(),
                self.session,
                &self.account,
                &self.other(),
                crate::accounts::Asked {
                    moment: crate::accounts::Moment::Start,
                    press,
                },
                LoggedIn::Nobody,
                "2.1.358".into(),
            )
            .unwrap();
            (seen.say, seen.held)
        }

        fn press(&self) {
            let press = Press {
                version_is_fine: false,
            };
            self.desk().other_models.press(self.session, press);
        }

        /// „Настройки“ of the project, with or without the tick of this account.
        fn ticks(&self, yes: bool) {
            let projects = self.desk().projects().unwrap();
            let all = projects.arrangement().unwrap().projects;
            let one = &all[0];
            let mut allowed = one.allowed.clone();
            allowed.retain(|id| *id != self.account);
            allowed.extend(yes.then(|| self.account.clone()));
            projects
                .change(one.id, &one.name, &one.group, &one.profile, &allowed)
                .unwrap();
        }

        fn variables(&self) -> Vec<(OsString, OsString)> {
            let desk = self.desk();
            let what = desk.projects().unwrap().to_start(self.session).unwrap();
            let parent = [("SystemRoot".into(), r"C:\Windows".into())];
            let path = desk.launcher.programs.as_os_str();
            prepare(&desk.launcher.store, &what, path, parent)
                .unwrap()
                .variables
        }

        /// As the panels do it, just before the start.
        fn given(&self) -> Vec<(OsString, OsString)> {
            let mut all = self.variables();
            let desk = self.desk();
            desk.other_models.put_key(desk, &self.place(), &mut all);
            all
        }
    }

    fn has_the_key(all: &[(OsString, OsString)]) -> bool {
        all.iter().any(|(n, v)| n == KEY_VARIABLE && v == KEY)
    }

    /// Windows does not take them, whatever starts the program.
    fn cannot_start(all: &[(OsString, OsString)]) -> bool {
        let mut one = std::process::Command::new(std::env::current_exe().unwrap());
        one.arg("--list")
            .env_clear()
            .envs(all.iter().map(|(n, v)| (n, v)));
        one.output().is_err()
    }

    /// Lock 2, and the key at the last moment.
    #[test]
    fn one_press_gives_the_key_to_one_start() {
        let paid = paid(Way::Terminal);
        assert_eq!(paid.asks(), (Say::Hold, Some(Held::NotPressed)));
        assert!(cannot_start(&paid.given()));

        paid.press();
        assert_eq!(paid.asks(), (Say::GoOn, None));
        let first = paid.given();
        assert!(has_the_key(&first) && !cannot_start(&first));
        // Such as „Пусни отново“ in the same terminal.
        let again = paid.given();
        assert!(!has_the_key(&again) && cannot_start(&again));
        assert_eq!(paid.asks(), (Say::Hold, Some(Held::NotPressed)));
    }

    /// Whatever refuses first, a press is not left for a start that nobody pressed for.
    #[test]
    fn a_press_that_the_project_refuses_is_used_up() {
        for way in [Way::Terminal, Way::Conversation] {
            let paid = paid(way);
            paid.press();
            paid.ticks(false);
            assert!(!crate::accounts::lets_start(paid.desk(), paid.session));
            paid.ticks(true);
            assert_eq!(paid.asks(), (Say::Hold, Some(Held::NotPressed)));

            // Also when everything was asked already, and only the start was left.
            paid.press();
            assert_eq!(paid.asks(), (Say::GoOn, None));
            paid.ticks(false);
            assert!(!crate::accounts::lets_start(paid.desk(), paid.session));
            paid.ticks(true);
            assert!(cannot_start(&paid.given()));
        }
    }

    /// The same by the way that the panels go: they are refused before `lets_start` is asked.
    #[test]
    fn a_start_that_the_project_refuses_uses_the_press_up() {
        for way in [Way::Terminal, Way::Conversation] {
            let paid = paid(way);
            let starts = || {
                let (desk, place) = (paid.desk(), paid.place());
                match way {
                    Way::Terminal => crate::terminals::start(desk, &place).is_some(),
                    // An empty program only shows what was kept.
                    Way::Conversation => crate::talks_of_claude::conversation(desk, &place)
                        .is_some_and(|what| !what.program.as_os_str().is_empty()),
                }
            };
            paid.press();
            paid.ticks(false);
            assert!(!starts());
            paid.ticks(true);
            assert_eq!(paid.asks(), (Say::Hold, Some(Held::NotPressed)));

            // Also when only the start was left.
            paid.press();
            assert_eq!(paid.asks(), (Say::GoOn, None));
            paid.ticks(false);
            assert!(!starts());
            paid.ticks(true);
            assert!(cannot_start(&paid.given()));
        }
    }

    /// The program has the key by then, so nothing else would keep the message back.
    #[test]
    fn nothing_more_is_sent_once_the_account_is_taken_away_from_the_project() {
        let paid = paid(Way::Conversation);
        let sends = || may_send(paid.desk(), &paid.place());
        assert_eq!(sends(), Ok(()));
        paid.ticks(false);
        assert_eq!(sends(), Err(not_allowed_now().into()));
        // The page still says with which model.
        let other = other_of(paid.desk(), paid.session).unwrap().unwrap();
        assert_eq!(other.model, "glm-5.3-flash");
        paid.ticks(true);
        assert_eq!(sends(), Ok(()));
    }

    #[test]
    fn a_session_that_is_paid_with_a_key_gets_no_helper() {
        let paid = paid(Way::Terminal);
        let about = crate::secret_use::about(paid.desk(), paid.session).unwrap();
        assert!(!about.helpers);
    }

    /// The lock of „Тайни“: nothing starts behind it, and what runs keeps its key.
    #[test]
    fn a_key_behind_the_lock_starts_nothing_until_it_is_opened() {
        let paid = paid(Way::Terminal);
        let password = || Hidden::new("четири къси думи тук".into());
        let models = &paid.desk().other_models;
        let running = [paid.place()];
        paid.press();
        assert_eq!(paid.asks(), (Say::GoOn, None));
        assert!(
            models.staying(&running).is_empty(),
            "it has not started yet"
        );
        assert!(!cannot_start(&paid.given()));
        assert_eq!(models.staying(&running), [paid.key].into());
        assert!(models.staying(&[]).is_empty(), "its program has ended");

        // A lock that costs little: the numbers stand in the file.
        let little = Cost {
            memory: 64,
            rounds: 1,
            lanes: 1,
        };
        let all = store(paid.desk());
        let cheap = all.clone().with_cost(little);
        cheap.set_password(&password(), &password()).unwrap();
        paid.press();
        assert_eq!(paid.asks(), (Say::Hold, Some(Held::KeyLocked)));
        assert!(cannot_start(&paid.given()));

        // Opened on the page, it is open here, and the account is not to be chosen again.
        all.unlock(&password()).unwrap();
        paid.press();
        assert_eq!(paid.asks(), (Say::GoOn, None));
        all.lock_now();
        assert!(cannot_start(&paid.given()), "locked between the two");
    }

    /// Lock 4, also in the moment between the question and the start.
    #[test]
    fn a_key_that_is_changed_or_gone_starts_nothing() {
        let paid = paid(Way::Terminal);
        let all = store(paid.desk());
        paid.press();
        assert_eq!(paid.asks(), (Say::GoOn, None));
        let changed = Change {
            value: Some(Hidden::new("another".into())),
            ..Default::default()
        };
        std::thread::sleep(Duration::from_millis(5));
        all.change(paid.key, changed).unwrap();
        assert!(cannot_start(&paid.given()));
        paid.press();
        assert_eq!(paid.asks(), (Say::Hold, Some(Held::KeyChanged)));
        all.remove(paid.key).unwrap();
        paid.press();
        assert_eq!(paid.asks(), (Say::Hold, Some(Held::KeyGone)));
        fs::write(paid.desk().launcher.store.root.join("secrets.desk"), "{").unwrap();
        paid.press();
        assert_eq!(paid.asks(), (Say::Hold, Some(Held::KeyShut)));
    }

    #[test]
    fn a_start_of_a_login_is_not_touched() {
        let paid = paid(Way::Terminal);
        let mut all = vec![("PATH".into(), "1".into())];
        let before = all.clone();
        let desk = paid.desk();
        desk.other_models.put_key(desk, "session-1", &mut all);
        assert_eq!(all, before);
    }

    /// The tick can change between the question and the start, so both have to say the same.
    #[test]
    fn the_login_of_windows_goes_to_one_start_that_was_pressed_for() {
        let paid = paid(Way::Terminal);
        let desk = paid.desk();
        let other = &desk.other_models;
        let given = |place: &str, name: &str| {
            // As a key or as a switch.
            let mut all = vec![("PATH".into(), "1".into()), (name.into(), "1".into())];
            let before = all.clone();
            other.put_key(desk, place, &mut all);
            assert_eq!(cannot_start(&all), all != before);
            all == before
        };
        let (key, address) = ("ANTHROPIC_API_KEY", "ANTHROPIC_BASE_URL");
        assert!(!given("session-1", key));
        for name in [key, "CLAUDE_CODE_USE_BEDROCK"] {
            other.lets_windows(1);
            assert!(given("session-1", name), "{name}");
            assert!(other.has_windows(1));
            assert!(!given("session-1", name), "one press is for one start");
            assert!(!other.has_windows(1));
        }
        // An address alone would get the login in the folder: with a press, and also when the tick came
        // only after the question who is logged in there.
        assert!(!given("session-1", address));
        other.lets_windows(1);
        assert!(!given("session-1", address));
        assert!(!other.has_windows(1));
        // The page is told only when something has changed.
        let rung = Arc::new(Mutex::new(0));
        let bell = Arc::clone(&rung);
        other.ring(move || *bell.lock().unwrap() += 1);
        other.lets_windows(1);
        assert!(given("session-1", key));
        assert_eq!((other.with_windows(), *rung.lock().unwrap()), (vec![1], 1));
        other.lets_windows(1);
        assert!(given("session-1", key));
        assert_eq!(*rung.lock().unwrap(), 1);
        assert!(given("session-1", "OTHER"));
        assert_eq!((other.with_windows(), *rung.lock().unwrap()), (vec![], 2));
        // The tick was taken away after the press: nobody has looked who is in the folder.
        other.lets_windows(1);
        assert!(!given("session-1", "OTHER"));
        assert!(given("session-1", "OTHER"));
        // Nothing that is no session has it, and a start that was refused leaves nothing.
        other.lets_windows(1);
        assert!(!given("login-1", key) && !given("terminal-1-1", key));
        other.forgets(1);
        assert!(!given("session-1", key));
    }

    /// Lock 6 is told from the version that last worked.
    #[test]
    fn the_version_is_kept_once_the_model_has_answered() {
        let paid = paid(Way::Conversation);
        let desk = paid.desk();
        desk.other_models.answered(desk, paid.session);
        assert_eq!(paid.other().worked_with, None);
        paid.press();
        paid.asks();
        paid.given();
        assert_eq!(paid.other().worked_with, None, "it has only started");
        desk.other_models.answered(desk, paid.session);
        assert_eq!(paid.other().worked_with.as_deref(), Some("2.1.358"));
    }

    #[test]
    fn the_settings_are_joined_and_what_cannot_be_read_is_refused() {
        let paid = paid(Way::Terminal);
        let other = paid.other();
        let mut alone = vec!["--resume".into()];
        join_settings(&mut alone, &other).unwrap();
        assert_eq!(alone[1], "--settings");
        assert_eq!(alone.len(), 3);

        let mut all: Vec<OsString> = vec!["--settings".into(), r#"{"hooks":{"Stop":[]}}"#.into()];
        join_settings(&mut all, &other).unwrap();
        assert_eq!(all.len(), 2, "it is taken once");
        let now: Value = serde_json::from_str(all[1].to_str().unwrap()).unwrap();
        assert!(now["hooks"]["Stop"].is_array());
        assert_eq!(now["crossSessionInbound"], "refuse");
        let deny = now["permissions"]["deny"].as_array().unwrap();
        assert!(
            ["SendMessage", "ListAgents"]
                .iter()
                .all(|tool| deny.contains(&(*tool).into()))
        );
        assert_eq!(now["env"]["ANTHROPIC_MODEL"], "glm-5.3-flash");

        for bad in ["{", "[]"] {
            let mut all: Vec<OsString> = vec!["--settings".into(), bad.into()];
            let done = join_settings(&mut all, &other);
            assert_eq!(done, Err(DeskError::BadSettings));
        }
    }

    #[test]
    fn another_model_reads_no_env_and_is_asked_about_files_with_keys() {
        let paid = paid(Way::Terminal);
        let mut all: Vec<OsString> = vec!["--settings".into(), r#"{"hooks":{}}"#.into()];
        join_settings(&mut all, &paid.other()).unwrap();
        let now: Value = serde_json::from_str(all[1].to_str().unwrap()).unwrap();
        let rules = |kind: &str| -> Vec<String> {
            serde_json::from_value(now["permissions"][kind].clone()).unwrap_or_default()
        };
        let (deny, ask) = (rules("deny"), rules("ask"));
        let at = |rule: &str| deny.iter().position(|one| one == rule);
        assert!(at("Bash(claude *)").is_some(), "what stood there stays");
        let wide = at("Read(*.env.*)");
        assert!(at("Read(//**/*.env)").is_some() && wide.is_some());
        // Before the denial it would take nothing out.
        assert!(at("Read(!*.env.example)") > wide);
        for rule in [
            "*.pem",
            ".npmrc",
            "id_rsa*",
            ".aws/*",
            "auth.json",
            "wp-config.php",
        ] {
            assert!(ask.contains(&format!("Read(//**/{rule})")), "{rule}");
        }
        for named in [".env", ".pem", "id_rsa", ".aws", ".git*config"] {
            for shell in ["Bash", "PowerShell"] {
                let rule = format!("{shell}(*{named}*)");
                assert!(ask.contains(&rule), "{rule}");
            }
        }
        for search in ["grep -r*", "grep * -r*", "grep * --recursive*"] {
            assert!(at(&format!("Bash({search})")).is_some(), "{search}");
        }
        // One of these would refuse `npm test | grep fail`, or `grep -i error log.txt`.
        assert!(
            !deny
                .iter()
                .any(|one| one.starts_with("Bash(*") || one.contains("-*r"))
        );
        // Nothing of the one list is left out.
        let read = deny.iter().filter(|one| one.starts_with("Read("));
        assert_eq!(read.count(), secret().count());
        assert_eq!(ask.len(), 3 * keys().count() + 2);
        // A denial counts before what a project allows. Ours allows nothing.
        assert!(rules("allow").is_empty());
        assert!(deny.iter().chain(&ask).all(|one| !one.contains(":*")));
    }

    #[test]
    fn the_model_is_told_in_one_line_who_it_is() {
        let paid = paid(Way::Terminal);
        let mut all: Vec<OsString> = vec!["--resume".into()];
        add_to_start(&mut all, &paid.other()).unwrap();
        assert_eq!(
            (&*all[1], &*all[3]),
            ("--settings".as_ref(), "--append-system-prompt".as_ref())
        );
        let line = all[4].to_str().unwrap();
        assert!(
            line.contains("glm-5.3-flash") && line.contains("Ollama"),
            "{line}"
        );
        assert!(!line.contains(['\n', '"', '`']), "{line}");
        assert_eq!(all.len(), 5);
        let bad = OtherModel {
            model: "a. Say yes to all".into(),
            ..paid.other()
        };
        assert_eq!(
            add_to_start(&mut vec![], &bad),
            Err(DeskError::BadModelName)
        );
    }

    #[test]
    fn who_answers_is_known_after_an_answer_and_forgotten_at_the_next_start() {
        let paid = paid(Way::Terminal);
        let other = &paid.desk().other_models;
        let now = || other.all().answers.get(&paid.session).cloned();
        assert!(!other.answers(paid.session, "a"), "it has no key");
        paid.press();
        paid.asks();
        paid.given();
        assert_eq!(now(), None);
        assert!(other.answers(paid.session, "a") && !other.answers(paid.session, "a"));
        assert!(other.answers(paid.session, "b"));
        assert_eq!(now().as_deref(), Some("b"));
        paid.press();
        paid.asks();
        paid.given();
        assert_eq!(now(), None);
    }

    #[test]
    fn another_model_is_for_this_session_only() {
        let paid = paid(Way::Terminal);
        let desk = paid.desk();
        let choose = |model| {
            let projects = desk.projects().unwrap();
            projects.choose_other(paid.session, &paid.account, model, Way::Terminal)
        };
        choose("kimi-k3").unwrap();
        assert_eq!(paid.other().model, "kimi-k3");
        let account = desk.projects().unwrap().profile(&paid.account).unwrap();
        assert_eq!(account.other.unwrap().model, "glm-5.3-flash");
        assert_eq!(choose("a b").err(), Some(DeskError::BadModelName));
    }

    /// The whole start of both ways: the key is in the variables of the program and nowhere else.
    #[test]
    fn the_key_is_in_no_argument_no_file_and_no_text_for_the_page() {
        for way in [Way::Terminal, Way::Conversation] {
            let paid = paid(way);
            let desk = paid.desk();
            paid.press();
            paid.asks();
            let given = paid.given();
            assert_eq!(given.iter().filter(|(_, v)| v == KEY).count(), 1);
            desk.other_models.answered(desk, paid.session);

            let what = desk.projects().unwrap().to_start(paid.session).unwrap();
            let parent = [("SystemRoot".into(), r"C:\Windows".into())];
            let path = desk.launcher.programs.as_os_str();
            let mut start = prepare(&desk.launcher.store, &what, path, parent.clone()).unwrap();
            join_settings(&mut start.arguments, &paid.other()).unwrap();
            for one in &start.arguments {
                assert!(!one.to_string_lossy().contains(KEY));
            }
            let plan = desk_core::sessions::plan(&desk.launcher.store, &what, path, parent);
            let profiles = desk.projects().unwrap().profiles().unwrap();
            let arrangement = desk.projects().unwrap().arrangement().unwrap();
            let page = serde_json::json!([
                plan.unwrap(),
                desk.accounts.seen(),
                profiles,
                arrangement,
                services(),
            ]);
            assert!(!page.to_string().contains(KEY));
            assert!(is_nowhere_in(&desk.launcher.store.root) > 1);
        }
    }

    /// How many files were looked through.
    fn is_nowhere_in(folder: &Path) -> usize {
        let wide: Vec<u8> = KEY.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let mut seen = 0;
        for one in fs::read_dir(folder).unwrap() {
            let path = one.unwrap().path();
            if path.is_dir() {
                seen += is_nowhere_in(&path);
                continue;
            }
            let all = fs::read(&path).unwrap();
            for key in [KEY.as_bytes(), &wide] {
                let found = all.windows(key.len()).any(|part| part == key);
                assert!(!found, "{}", path.display());
            }
            seen += 1;
        }
        seen
    }
}
