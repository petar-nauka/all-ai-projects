//! The check of the account before a session works. Before a program starts, its client is
//! asked who is logged in; a conversation with Codex is asked by the server that it opens.
//! What the answer means is decided in `desk_core::accounts`. Here is when it is asked, and
//! the last answer of each session, which stays for whoever needs to know how it stands.
//!
//! Nothing here writes to a log, and no error text holds an answer: it has an email in it.

use crate::other_models::{OfStart, Press};
use crate::terminals::{Wanted, wanted};
use crate::{Answered, Desk, limits, other_models, parcels, path, picture, talks, text};
use desk_accounts::{Finding, Now};
use desk_core::accounts::{Account, Heard, PATIENCE, Say, Seen, ask_claude};
use desk_core::environment::login;
use desk_core::error::DeskError;
use desk_core::other_model::{
    Before, Held, LoggedIn, OtherModel, brings_a_login, goes_to_an_address, without_a_login,
    without_ours,
};
use desk_core::paths::folder_in;
use desk_core::profile::{Client, Profile};
use desk_core::programs::{Installed, find, now_ms};
use desk_core::projects::{Arrangement, Projects};
use desk_core::sessions::{Sessions, ToStart, prepare};
use desk_core::start::{Conversation, Start, Visit, Way, visit};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, State};

/// Between the check that the page asked for and the start that follows it.
const STILL_FRESH: Duration = Duration::from_secs(30);
/// For the short server that is only asked who is logged in.
const POLITE: Duration = Duration::from_secs(5);

/// Why the client is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Moment {
    /// The program starts if the answer is good.
    Start,
    /// The user wants to know. Starts nothing.
    Look,
    /// The client was open so that the user could log in: the login may be another one now,
    /// also for the other sessions of this account.
    Visit,
    /// The session works and something about its login has changed.
    Middle,
}

struct Kept {
    seen: Seen,
    now: Now,
    /// The user said that it is the right one, for this session and for exactly this answer.
    /// `true` until a start has used it: the next start asks again.
    word: Option<(Now, bool)>,
    /// A check has let the program start, a moment ago.
    cleared: Option<Instant>,
    /// Its conversation outside a terminal is open.
    talks: bool,
}

#[derive(Default)]
pub struct Accounts {
    kept: Mutex<HashMap<i64, Kept>>,
    claude: Mutex<OfClaude>,
    /// The sessions whose client is open for a login. The page says when it is closed.
    visits: Mutex<HashSet<i64>>,
}

/// Of the conversations with Claude Code. Their program does not say who is logged in: it is
/// asked apart, before each start.
#[derive(Default)]
struct OfClaude {
    /// The client is being asked, and the place is still open.
    asking: HashSet<i64>,
    /// The login was refused in the last turn, and that was already decided about.
    refused: HashSet<i64>,
}

impl Accounts {
    fn lock(&self) -> MutexGuard<'_, HashMap<i64, Kept>> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn of_claude(&self) -> MutexGuard<'_, OfClaude> {
        self.claude.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The last answer about each session since the window was opened.
    pub fn seen(&self) -> Vec<(i64, Seen)> {
        let all = self.lock();
        let mut all: Vec<_> = all.iter().map(|(id, k)| (*id, k.seen.clone())).collect();
        all.sort_by_key(|(id, _)| *id);
        all
    }

    /// Whether the client may be opened outside the session, and for what: to look, when the
    /// user is asked about somebody who is logged in, and otherwise to log in. Not when a
    /// variable pays, or when it uses the folder of somebody else: a login changes nothing then.
    fn lets_visit(&self, session: i64) -> Option<Visit> {
        let all = self.lock();
        let seen = &all.get(&session)?.seen;
        match seen.say {
            _ if ["payer", "other-folder", "other-model"].contains(&seen.code) => None,
            Say::GoOn => None,
            Say::Ask => Some(Visit::Look),
            Say::Hold => Some(Visit::Login),
        }
    }

    fn visited(&self, session: i64, open: bool) {
        let mut visits = self.visits.lock().unwrap_or_else(PoisonError::into_inner);
        if open {
            visits.insert(session);
        } else {
            visits.remove(&session);
        }
    }

    fn is_visited(&self, session: i64) -> bool {
        let visits = self.visits.lock().unwrap_or_else(PoisonError::into_inner);
        visits.contains(&session)
    }

    pub(crate) fn talks(&self, session: i64) -> bool {
        self.lock().get(&session).is_some_and(|k| k.talks)
    }

    /// A conversation with Claude Code wants to start.
    fn asked(&self, session: i64) {
        self.of_claude().asking.insert(session);
    }

    /// The answer has come. Whether it starts: not when its place was closed meanwhile.
    fn agreed(&self, session: i64, goes: bool) -> bool {
        // Held until it is written, so that a close comes before or after and not between.
        let mut claude = self.of_claude();
        let goes = claude.asking.remove(&session) && goes;
        if let Some(kept) = self.lock().get_mut(&session) {
            kept.talks = goes;
            // It was for this conversation, and not for a terminal.
            kept.cleared = None;
        }
        goes
    }

    /// Whether this is the first word of it in this turn.
    fn first_refusal(&self, session: i64, refused: bool) -> bool {
        let mut claude = self.of_claude();
        if refused {
            claude.refused.insert(session)
        } else {
            claude.refused.remove(&session);
            false
        }
    }

    /// Once: the start that comes after it has to be checked again.
    fn take_cleared(&self, session: i64) -> bool {
        let cleared = self.lock().get_mut(&session).and_then(|k| k.cleared.take());
        cleared.is_some_and(|since| since.elapsed() < STILL_FRESH)
    }

    /// The server of its conversation has ended, or its place was closed.
    fn talk_ended(&self, session: i64) {
        if let Some(kept) = self.lock().get_mut(&session) {
            kept.talks = false;
        }
    }
}

/// Decides about a session with what was heard, and keeps the answer.
fn decide(
    desk: &Desk,
    session: i64,
    heard: &Heard,
    names: &[String],
    moment: Moment,
) -> Result<Seen, DeskError> {
    let projects = desk.database()?;
    if moment == Moment::Start {
        // The client took its time to answer: the account may be off the list by now.
        projects.to_start(session)?;
    }
    let earlier = desk.accounts.lock().get(&session).map(|k| k.seen.at);
    // Two answers are told apart by their time.
    let at = (now_ms() as i64).max(earlier.map_or(0, |at| at + 1));
    let mut seen = projects.weigh(session, heard, names, at)?;

    let mut all = desk.accounts.lock();
    let (mut word, talks) = all
        .remove(&session)
        .map_or((None, false), |k| (k.word, k.talks));
    seen.open = talks;
    if seen.say == Say::Ask
        && let Some((said, fresh)) = &mut word
        && *said == heard.now
        && (*fresh || moment == Moment::Middle)
    {
        *fresh &= moment != Moment::Start;
        seen.say = Say::GoOn;
        seen.answered = Some(true);
    } else if moment == Moment::Start {
        word = None;
    }
    let goes = moment == Moment::Start && seen.say == Say::GoOn;
    all.insert(
        session,
        Kept {
            seen: seen.clone(),
            now: heard.now.clone(),
            word,
            cleared: goes.then(Instant::now),
            talks,
        },
    );
    drop(all);
    desk.picture.account(session, &seen.told());
    let account = projects.profile_of(session)?;
    let good = seen.say == Say::GoOn;
    desk.limits.login(&account, &heard.now, good);
    if goes {
        projects.began_with(session, &heard.now, at)?;
    }
    Ok(seen)
}

/// What the program of this session would be started with.
fn start_of(desk: &Desk, what: &ToStart) -> Result<Start, DeskError> {
    prepare(
        &desk.launcher.store,
        what,
        &crate::own_opencode::path(desk, what.profile.client),
        crate::network::parent(),
    )
}

fn names(start: &Start) -> Vec<String> {
    let names = start.variables.iter();
    names.map(|(n, _)| n.to_string_lossy().into()).collect()
}

/// Asks the client, which can take seconds, and decides. The database is not held meanwhile.
fn check(desk: &Desk, session: i64, moment: Moment) -> Result<Seen, DeskError> {
    // Used up, whatever comes of it, also when the project does not allow the account. Who only
    // looks is told what else stands in the way.
    let press = match moment {
        Moment::Start => desk.other_models.take_press(session),
        _ => None,
    };
    let what = desk.database()?.to_start(session)?;
    let start = start_of(desk, &what)?;
    if let Some(other) = &what.profile.other {
        return check_paid(desk, session, &what, other, start, Asked { moment, press });
    }
    if what.profile.from_windows {
        let beside = login_beside_address(desk, &what, &start)?;
        return check_windows(desk, session, &start, beside, Asked { moment, press });
    }
    let store = &desk.launcher.store;
    let mut asked = None;
    let heard = match what.profile.client {
        Client::ClaudeCode => {
            let folder = folder_in(&store.profiles(), &what.profile.settings_folder)?;
            ask_claude(&find(Client::ClaudeCode, &path())?, &start, &folder)
        }
        Client::Codex => {
            let (heard, server) = ask_codex(desk, &what);
            asked = server;
            heard
        }
        // Only with a paid model, which went another way above.
        Client::OpenCode => return Err(DeskError::ProgramOfAnotherProfile),
    };
    let names = names(&start);
    if moment == Moment::Visit {
        let others: Vec<i64> = desk.accounts.lock().keys().copied().collect();
        for other in others.into_iter().filter(|other| *other != session) {
            // One that was removed meanwhile is no longer a session.
            let same = desk.database()?.profile_of(other);
            if same.is_ok_and(|profile| profile == what.profile.id) {
                decide(desk, other, &heard, &names, Moment::Middle)?;
            }
        }
    }
    let seen = decide(desk, session, &heard, &names, moment);
    if let Some(codex) = asked {
        let goes = seen.as_ref().is_ok_and(|seen| seen.say == Say::GoOn);
        read_limits(desk, codex, what.profile.id, heard.now, goes);
    }
    seen
}

/// When it is asked, and the press for a start that is paid.
pub(crate) struct Asked {
    pub moment: Moment,
    pub press: Option<Press>,
}

/// Of a session with a model of another maker. In its folder nobody may be logged in, and that is
/// asked without the address and the switches of the start.
fn check_paid(
    desk: &Desk,
    session: i64,
    what: &ToStart,
    other: &OtherModel,
    mut start: Start,
    asked: Asked,
) -> Result<Seen, DeskError> {
    let account = &what.profile.id;
    if what.profile.client == Client::OpenCode {
        // It has no login that could be taken in place of the key, and it starts in no other version.
        let version = desk_opencode_talk::CHECKED_VERSION.into();
        return decide_paid(
            desk,
            session,
            account,
            other,
            asked,
            LoggedIn::Nobody,
            version,
        );
    }
    let folder = folder_in(
        &desk.launcher.store.profiles(),
        &what.profile.settings_folder,
    )?;
    let installed = find(what.profile.client, &path())?;
    without_ours(&mut start.variables);
    let logged_in = other_models::logged_in(&ask_claude(&installed, &start, &folder));
    let (a, b, c) = desk.picture.version(desk, &installed);
    let version = format!("{a}.{b}.{c}");
    decide_paid(desk, session, account, other, asked, logged_in, version)
}

pub(crate) fn decide_paid(
    desk: &Desk,
    session: i64,
    account: &str,
    other: &OtherModel,
    asked: Asked,
    logged_in: LoggedIn,
    version: String,
) -> Result<Seen, DeskError> {
    let Asked { moment, press } = asked;
    let starts = moment == Moment::Start;
    // Asked again: the program took its time to answer.
    let allowed_in_project = desk.database()?.to_start(session).is_ok();
    let before = Before {
        allowed_in_project,
        key: other_models::key(desk, other),
        logged_in,
        version,
        new_version_is_fine: press.is_some_and(|p| p.version_is_fine),
        pressed: press.is_some() || !starts,
    };
    let held = other.lets_start(&before).err();
    let (seen, goes) = settle(desk, session, starts, held);
    if goes {
        desk.other_models
            .lets(session, account, other, before.version);
    }
    Ok(seen)
}

/// With an address in Windows nobody may be logged in in the folder, as with a model of another maker.
/// Claude Code itself asks whether to use a key that it finds, and after a no, or with a key that it has
/// kept in its folder, it would send that login to the address.
fn login_beside_address(
    desk: &Desk,
    what: &ToStart,
    start: &Start,
) -> Result<Option<Held>, DeskError> {
    if !brings_a_login(&start.variables) || !goes_to_an_address(&start.variables) {
        return Ok(None);
    }
    let folder = folder_in(
        &desk.launcher.store.profiles(),
        &what.profile.settings_folder,
    )?;
    let mut start = start.clone();
    without_a_login(&mut start.variables);
    let heard = ask_claude(&find(what.profile.client, &path())?, &start, &folder);
    Ok(match other_models::logged_in(&heard) {
        LoggedIn::Nobody => None,
        LoggedIn::Somebody => Some(Held::LoginBesideAddress),
        LoggedIn::NotKnown => Some(Held::LoginNotKnown),
    })
}

/// Of a session with the login that is set in Windows. Nobody is asked who that is: Claude Code would
/// tell of the folder or of the key, and which of them pays is said on the page. So each start waits
/// for a press, and without such a login nothing starts: the one in the folder is not taken in its
/// place in silence.
fn check_windows(
    desk: &Desk,
    session: i64,
    start: &Start,
    beside: Option<Held>,
    asked: Asked,
) -> Result<Seen, DeskError> {
    let Asked { moment, press } = asked;
    let starts = moment == Moment::Start;
    let held = if desk.database()?.to_start(session).is_err() {
        Some(Held::NotAllowedHere)
    } else if !brings_a_login(&start.variables) {
        Some(Held::NothingInWindows)
    } else if beside.is_some() {
        beside
    } else if starts && press.is_none() {
        Some(Held::NotPressed)
    } else {
        None
    };
    let (seen, goes) = settle(desk, session, starts, held);
    if goes {
        desk.other_models.lets_windows(session);
    }
    Ok(seen)
}

/// Keeps the answer about a session that is paid, and says whether it starts now.
fn settle(desk: &Desk, session: i64, starts: bool, held: Option<Held>) -> (Seen, bool) {
    let mut all = desk.accounts.lock();
    let earlier = all.remove(&session);
    let at = (now_ms() as i64).max(earlier.as_ref().map_or(0, |k| k.seen.at + 1));
    let mut seen = Seen::of_a_key(at, held);
    seen.open = earlier.is_some_and(|k| k.talks);
    let goes = starts && seen.say == Say::GoOn;
    let kept = Kept {
        seen: seen.clone(),
        now: Now::LoggedOut,
        word: None,
        cleared: goes.then(Instant::now),
        talks: seen.open,
    };
    all.insert(session, kept);
    drop(all);
    desk.picture.account(session, &seen.told());
    (seen, goes)
}

/// By the way, the limits of an account that may work, with the server that has just said who is
/// logged in. Nobody waits for it.
fn read_limits(desk: &Desk, codex: desk_codex::Codex, account: String, who: Now, goes: bool) {
    let limits = Arc::clone(&desk.limits);
    std::thread::spawn(move || {
        if goes {
            limits.codex_read(&account, &who, codex.limits());
        }
        codex.close(POLITE);
    });
}

/// A server of its own, for this question and for the limits after it. No conversation is opened
/// with it.
fn ask_codex(desk: &Desk, what: &ToStart) -> (Heard, Option<desk_codex::Codex>) {
    let what = ToStart {
        way: Way::Conversation,
        conversation: Conversation::New,
        ..what.clone()
    };
    match start_of(desk, &what) {
        Ok(start) => ask_codex_with(start),
        Err(_) => (Heard::nothing(), None),
    }
}

fn ask_codex_with(start: Start) -> (Heard, Option<desk_codex::Codex>) {
    let start = desk_codex::Start {
        program: start.program,
        first_arguments: vec![],
        folder: start.folder,
        variables: start.variables,
        patience: PATIENCE,
    };
    let Ok((codex, _events)) = desk_codex::Codex::start(&start, &talks::me()) else {
        return (Heard::nothing(), None);
    };
    let answer = codex.account_with_answer();
    let heard = answer.map_or_else(|_| Heard::nothing(), |(_, answer)| Heard::codex(&answer));
    (heard, Some(codex))
}

/// The limits of an account of Codex, at a press and with no session: a short server is asked who is
/// logged in and then for them. A number is taken only of a login that the user has let.
pub fn read_codex(desk: &Desk, profile: &Profile) -> Result<limits::Press, DeskError> {
    let installed = find(profile.client, &path())?;
    let store = &desk.launcher.store;
    // Only for its folder and its variables: nothing is opened for a login.
    let start = visit(
        Visit::Login,
        store,
        profile,
        &installed,
        std::env::vars_os(),
    )?;
    let names = names(&start);
    let (heard, server) = ask_codex_with(start);
    let Some(codex) = server else {
        return Ok(limits::Press::NoAnswer);
    };
    if heard == Heard::nothing() {
        codex.close(POLITE);
        return Ok(limits::Press::NoAnswer);
    }
    let good = desk
        .database()?
        .is_the_confirmed(&profile.id, &heard, &names)?
        || desk.limits.is_let(&profile.id, &heard.now);
    desk.limits.login(&profile.id, &heard.now, good);
    if good {
        let answer = codex.limits();
        desk.limits.codex_read(&profile.id, &heard.now, answer);
    }
    codex.close(POLITE);
    Ok(if good {
        limits::Press::Asked
    } else {
        limits::Press::Another
    })
}

/// Asked at each start of a terminal, also at "Пусни отново". The page has asked a moment
/// before when the start came from its own button.
pub fn lets_start(desk: &Desk, session: i64) -> bool {
    // A check of a moment ago says who is logged in, and not that the session may still start.
    let may = desk.database().and_then(|p| p.to_start(session)).is_ok();
    if !may {
        desk.other_models.forgets(session);
        desk.accounts.take_cleared(session);
        return false;
    }
    desk.accounts.take_cleared(session)
        || check(desk, session, Moment::Start).is_ok_and(|seen| {
            desk.accounts.take_cleared(session);
            seen.say == Say::GoOn
        })
}

/// Asked by the bridge of the Codex panel: before a conversation is opened, after each
/// change of the login, and when a turn has failed because of it.
pub fn lets_talk(desk: &Desk, place: &str, heard: desk_conversation::Heard) -> bool {
    let Some(Wanted::Session(session)) = wanted(place) else {
        return false;
    };
    let heard = match heard {
        desk_conversation::Heard::Account(answer) => Heard::codex(answer),
        desk_conversation::Heard::NoAnswer => Heard::nothing(),
        desk_conversation::Heard::LoginRefused => Now::Refused.into(),
    };
    let names = desk
        .database()
        .and_then(|projects| projects.to_start(session))
        .and_then(|what| start_of(desk, &what))
        .map(|start| names(&start));
    let Ok(names) = names else { return false };
    let open = desk.accounts.lock().get(&session).is_some_and(|k| k.talks);
    let moment = if open { Moment::Middle } else { Moment::Start };
    if moment == Moment::Start && parcels::comes_into(desk, place) {
        return false;
    }
    let goes = decide(desk, session, &heard, &names, moment).is_ok_and(|s| s.say == Say::GoOn);
    if goes && let Some(kept) = desk.accounts.lock().get_mut(&session) {
        kept.talks = true;
        // It was for this conversation, and not for a terminal.
        kept.cleared = None;
    }
    if goes
        && moment == Moment::Start
        && let Ok(projects) = desk.database()
    {
        // Lost only for the account that a new tab offers first.
        let _ = projects.opened(session);
    }
    goes
}

/// The next server of this conversation is a new start.
pub fn heard_of(desk: &Desk, told: &desk_conversation::Told) {
    use desk_conversation::Server;
    let runs =
        |now: &desk_conversation::Standing| matches!(now.server, Server::Starting | Server::Alive);
    if !told.now.as_ref().is_some_and(runs)
        && let Some(Wanted::Session(session)) = wanted(&told.place)
    {
        desk.accounts.talk_ended(session);
    }
}

/// Asked by the panel of Claude Code before each start, after the question about the folder.
/// The same check as before a terminal.
pub fn lets_claude_talk(desk: &Desk, place: &str) -> bool {
    let Some(Wanted::Session(session)) = wanted(place) else {
        return false;
    };
    if parcels::comes_into(desk, place) {
        desk.other_models.forgets(session);
        return false;
    }
    desk.accounts.asked(session);
    let goes = lets_start(desk, session);
    let goes = desk.accounts.agreed(session, goes);
    if goes && let Ok(projects) = desk.database() {
        // Lost only for the account that a new tab offers first.
        let _ = projects.opened(session);
    }
    goes
}

/// Asked before each start of OpenCode, on a thread of its own: the same check as before Claude Code,
/// and with a yes what its relay gets.
pub fn lets_opencode_talk(desk: &Desk, place: &str) -> Option<OfStart> {
    let Some(Wanted::Session(session)) = wanted(place) else {
        return None;
    };
    if !lets_claude_talk(desk, place) {
        return None;
    }
    let key = desk.other_models.take_key(desk, session);
    if key.is_none() {
        desk.accounts.talk_ended(session);
    }
    key
}

/// Whether the account of a conversation with OpenCode is at work.
pub fn heard_of_opencode(desk: &Desk, told: &desk_opencode_talk::Told) {
    use desk_opencode_talk::Server;
    let Some(Wanted::Session(session)) = wanted(&told.place) else {
        return;
    };
    match told.now.as_ref().map(|now| &now.server) {
        Some(Server::Starting | Server::Alive) => {}
        Some(Server::Failed | Server::Ended { .. }) => desk.accounts.talk_ended(session),
        None => {
            // A start that is still asked about is for nobody now.
            desk.accounts.of_claude().asking.remove(&session);
            desk.accounts.talk_ended(session);
        }
    }
}

/// Whether its account is at work, and whether its login was refused. Answers whether something
/// was decided that the page has to hear.
pub fn heard_of_claude(desk: &Desk, told: &desk_claude_talk::Told) -> bool {
    use desk_claude_talk::Server;
    let Some(Wanted::Session(session)) = wanted(&told.place) else {
        return false;
    };
    let accounts = &desk.accounts;
    match told.now.as_ref().map(|now| &now.server) {
        Some(Server::Starting) => {}
        Some(Server::Alive) => {
            if let Some(kept) = accounts.lock().get_mut(&session) {
                kept.talks = true;
            }
        }
        Some(Server::Failed | Server::Ended { .. }) => accounts.talk_ended(session),
        None => {
            let mut claude = accounts.of_claude();
            claude.asking.remove(&session);
            accounts.talk_ended(session);
        }
    }
    if !accounts.first_refusal(session, told.why == Some("authentication_failed")) {
        return false;
    }
    let names = desk
        .database()
        .and_then(|projects| projects.to_start(session))
        .and_then(|what| start_of(desk, &what))
        .map(|start| names(&start));
    // A key that the service refused is said in the conversation; there is no login to be checked.
    let of_a_key = |k: &Kept| k.seen.code == "other-model";
    if accounts.lock().get(&session).is_some_and(of_a_key) {
        return false;
    }
    names.is_ok_and(|names| {
        decide(desk, session, &Now::Refused.into(), &names, Moment::Middle).is_ok()
    })
}

/// The client, for the user to log in or to look at its official screen. It works in an empty
/// folder of Project Desk and not in the project.
pub fn to_visit(desk: &Desk, session: i64) -> Option<Start> {
    let why = desk.accounts.lets_visit(session)?;
    let what = desk.database().ok()?.to_start(session).ok()?;
    if what.profile.other.is_some() {
        // A login there would shut the account for good.
        return None;
    }
    let installed = find(what.profile.client, &path()).ok()?;
    let store = &desk.launcher.store;
    let start = visit(
        why,
        store,
        &what.profile,
        &installed,
        crate::network::parent(),
    )
    .ok()?;
    desk.accounts.visited(session, true);
    Some(start)
}

/// The accounts and the projects as they are after a change of the list.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Listed {
    /// The one that was changed, or that is new.
    pub(crate) account: String,
    profiles: Vec<Profile>,
    arrangement: Arrangement,
}

pub(crate) fn change_list(
    desk: &Desk,
    work: impl FnOnce(&Projects) -> Result<String, DeskError>,
) -> Answered<Listed> {
    desk.change(|projects| {
        Ok(Listed {
            account: work(projects)?,
            profiles: projects.profiles()?,
            arrangement: projects.arrangement()?,
        })
    })
}

fn add(desk: &Desk, client: Client, name: &str, everywhere: bool) -> Answered<Listed> {
    let store = &desk.launcher.store;
    change_list(desk, |p| p.add_profile(store, client, name, everywhere))
}

fn rename(desk: &Desk, account: &str, name: &str) -> Answered<Listed> {
    change_list(desk, |projects| {
        projects.rename_profile(account, name)?;
        Ok(account.into())
    })
}

fn take_off(desk: &Desk, account: &str) -> Answered<Listed> {
    let done = change_list(desk, |projects| {
        rests(desk, projects, account)?;
        projects.take_off(account)?;
        Ok(account.into())
    })?;
    desk.limits.forget(account);
    Ok(done)
}

fn from_windows(desk: &Desk, account: &str, yes: bool) -> Answered<Listed> {
    let done = change_list(desk, |projects| {
        projects.use_windows_login(account, yes)?;
        Ok(account.into())
    })?;
    let all = done.arrangement.projects.iter();
    let own = all.flat_map(|project| &project.sessions.sessions);
    for session in own.filter(|s| s.profile == account && !desk.accounts.talks(s.id)) {
        forget_seen(desk, session.id);
    }
    Ok(done)
}

fn put_back(desk: &Desk, account: &str) -> Answered<Listed> {
    change_list(desk, |projects| {
        // Its folder may have gone meanwhile.
        desk.launcher.store.prepare(&[projects.profile(account)?])?;
        projects.put_back(account)?;
        Ok(account.into())
    })
}

/// Refuses while a session of this account runs, in a terminal or as a conversation, and while
/// its client is open for a login.
pub(crate) fn rests(desk: &Desk, projects: &Projects, account: &str) -> Result<(), DeskError> {
    let label = projects.profile(account)?.label;
    for project in projects.arrangement()?.projects {
        let own = project.sessions.sessions.into_iter();
        for session in own.filter(|s| s.profile == account) {
            if desk.picture.runs(session.id) || desk.accounts.talks(session.id) {
                return Err(DeskError::AccountWorks {
                    account: label,
                    session: session.name,
                    project: project.name,
                });
            }
            if desk.accounts.is_visited(session.id) {
                return Err(DeskError::AccountLogsIn(label));
            }
        }
    }
    Ok(())
}

/// Another account for a session that was never started.
pub fn change(
    desk: &Desk,
    session: i64,
    profile: &str,
    way: Way,
    installed: &Installed,
) -> Answered<Sessions> {
    if desk.accounts.talks(session) {
        return Err(text(DeskError::AlreadyStarted));
    }
    let done = desk.change(|projects| projects.change_account(session, profile, way, installed))?;
    forget_seen(desk, session);
    Ok(done)
}

/// What was heard was about the earlier account, or about the earlier login of it.
pub(crate) fn forget_seen(desk: &Desk, session: i64) {
    desk.accounts.lock().remove(&session);
    desk.picture.account(
        session,
        &desk_accounts::Answer {
            finding: Finding::Same {
                plan_changed: false,
            },
            payers: vec![],
            new_session: false,
            unknown: vec![],
        },
    );
}

/// The page asks for `seen_accounts` when it hears this.
pub fn tell(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.eval("window.dispatchEvent(new Event('desk-account'))");
    }
}

#[tauri::command]
pub async fn check_account(desk: State<'_, Arc<Desk>>, id: i64, moment: Moment) -> Answered<Seen> {
    let desk = Arc::clone(&desk);
    if moment == Moment::Start {
        picture::ask_version_early(&desk);
    }
    tauri::async_runtime::spawn_blocking(move || check(&desk, id, moment).map_err(text))
        .await
        .map_err(|_| {
            desk_words::text(
                "Проверката на акаунта прекъсна. Опитай пак.",
                "The check of the account was interrupted. Try again.",
            )
            .to_string()
        })?
}

/// "Да, това е" or "Не е", about the check that was made `at` this time and no other. The
/// start that follows asks the client again.
#[tauri::command(async)]
pub fn confirm_account(desk: State<'_, Arc<Desk>>, id: i64, at: i64, yes: bool) -> Answered<Seen> {
    answer(&desk, id, at, yes).map_err(text)
}

fn answer(desk: &Desk, session: i64, at: i64, yes: bool) -> Result<Seen, DeskError> {
    let mut all = desk.accounts.lock();
    let kept = all
        .get_mut(&session)
        .filter(|k| k.seen.at == at && k.seen.say == Say::Ask)
        .ok_or(DeskError::NotAskedNow)?;
    if !yes {
        kept.word = None;
        kept.seen.say = Say::Hold;
        kept.seen.answered = Some(false);
        desk.picture.account(session, &kept.seen.told());
        return Ok(kept.seen.clone());
    }
    let now = kept.now.clone();
    drop(all);
    let projects = desk.database()?;
    projects.confirm(&projects.profile_of(session)?, &now, at)?;
    drop(projects);
    let mut all = desk.accounts.lock();
    let kept = all.get_mut(&session).ok_or(DeskError::NotAskedNow)?;
    kept.word = Some((now, true));
    kept.seen.say = Say::GoOn;
    kept.seen.answered = Some(true);
    desk.picture.account(session, &kept.seen.told());
    Ok(kept.seen.clone())
}

#[tauri::command(async)]
pub fn seen_accounts(desk: State<'_, Arc<Desk>>) -> Vec<(i64, Seen)> {
    desk.accounts.seen()
}

/// The page has closed the client that was open for a login.
#[tauri::command(async)]
pub fn visit_ended(desk: State<'_, Arc<Desk>>, id: i64) {
    desk.accounts.visited(id, false);
}

#[tauri::command(async)]
pub fn add_account(
    desk: State<'_, Arc<Desk>>,
    client: Client,
    name: String,
    everywhere: bool,
) -> Answered<Listed> {
    add(&desk, client, &name, everywhere)
}

#[tauri::command(async)]
pub fn rename_account(
    desk: State<'_, Arc<Desk>>,
    account: String,
    name: String,
) -> Answered<Listed> {
    rename(&desk, &account, &name)
}

/// It is not offered any more. Nothing on the disk is touched.
#[tauri::command(async)]
pub fn take_off_account(desk: State<'_, Arc<Desk>>, account: String) -> Answered<Listed> {
    take_off(&desk, &account)
}

/// What Windows has for Claude Code. By name only: a value is a key.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InWindows {
    names: Vec<String>,
    /// Something among them is a login by itself.
    is_login: bool,
}

#[tauri::command(async)]
pub fn windows_login_names() -> InWindows {
    let all: Vec<_> = login(std::env::vars_os()).collect();
    let is_login = brings_a_login(&all);
    let names = all.into_iter().map(|(name, _)| name.into_string());
    let mut names: Vec<_> = names.filter_map(Result::ok).collect();
    names.sort();
    InWindows { names, is_login }
}

#[tauri::command(async)]
pub fn use_windows_login(
    app: AppHandle,
    desk: State<'_, Arc<Desk>>,
    account: String,
    yes: bool,
) -> Answered<Listed> {
    let done = from_windows(&desk, &account, yes)?;
    tell(&app);
    Ok(done)
}

#[tauri::command(async)]
pub fn put_back_account(desk: State<'_, Arc<Desk>>, account: String) -> Answered<Listed> {
    put_back(&desk, &account)
}

#[tauri::command(async)]
pub fn accounts(desk: State<'_, Arc<Desk>>) -> Answered<Vec<Account>> {
    desk.projects()?.accounts().map_err(text)
}

/// For a change of the account that the user wants: the next start asks for a "yes" again.
#[tauri::command(async)]
pub fn forget_account(desk: State<'_, Arc<Desk>>, profile: String) -> Answered<Vec<Account>> {
    let projects = desk.projects()?;
    projects.forget_account(&profile).map_err(text)?;
    projects.accounts().map_err(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use desk_claude_talk::Server as ClaudeServer;
    use desk_core::launch::Launcher;
    use desk_core::profile::four_logins;
    use desk_core::projects::Projects;
    use desk_core::store::Store;
    use std::fs;

    const ANA: &str = r#"{"account":{"type":"chatgpt","email":"ana@example.com","planType":"business","workspaceName":"Example Lab"},"requiresOpenaiAuth":true,"userId":"user-ana"}"#;
    /// Codex does not show the workspace.
    const PART: &str = r#"{"account":{"type":"chatgpt","email":"ana@example.com","planType":"business"},"requiresOpenaiAuth":true}"#;
    const BORIS: &str = r#"{"account":{"type":"chatgpt","email":"boris@example.com","planType":"business","workspaceName":"Example Lab"},"requiresOpenaiAuth":true}"#;

    struct Place {
        _all: tempfile::TempDir,
        desk: Desk,
        /// Of Codex.
        sessions: [i64; 2],
        claude: i64,
    }

    /// The programs are files that nobody runs.
    fn place() -> Place {
        let all = tempfile::tempdir().unwrap();
        let [root, programs, project] = ["data", "programs", "project"].map(|n| all.path().join(n));
        for folder in [&root, &programs, &project] {
            fs::create_dir(folder).unwrap();
        }
        for name in ["codex.exe", "claude.exe"] {
            fs::write(programs.join(name), "never run").unwrap();
        }
        let store = Store { root: root.clone() };
        store.prepare(&four_logins()).unwrap();
        let mut projects = Projects::open(&root).unwrap();
        let id = projects.add(&project).unwrap();
        let mut add = |client, account| {
            let program = find(client, programs.as_os_str()).unwrap();
            let all = projects.add_session(id, account, Way::Conversation, &program);
            all.unwrap().chosen.unwrap()
        };
        let sessions = [(); 2].map(|()| add(Client::Codex, "codex-work"));
        let claude = add(Client::ClaudeCode, "claude-work");
        let picture = picture::Picture::for_tests(&root);
        let desk = Desk {
            own_opencode: Default::default(),
            tasks: crate::tasks::Work::open(&root, picture.shown()),
            tables: crate::tables::Tables::open(&root),
            ideas: desk_ideas::Ideas::new(&root),
            boards: crate::board::Boards::new(&root),
            harness: desk_harness::Offers::new(&root),
            days: crate::day::Days::new(&root),
            project_versions: crate::versions::Work::new(&root, &root),
            picture,
            projects: Ok(Mutex::new(projects)),
            launcher: Launcher { store, programs },
            trial: true,
            accounts: Accounts::default(),
            look: crate::look::Now::default(),
            keeps: crate::kept::Keeps::new(true),
            changes: crate::ChangesDesk::new(crate::Git::here()),
            limits: Default::default(),
            quiet: Default::default(),
            loads: Default::default(),
            secret_uses: Default::default(),
            went: Default::default(),
            other_models: Default::default(),
            model_places: Default::default(),
            versions: Default::default(),
        };
        Place {
            _all: all,
            desk,
            sessions,
            claude,
        }
    }

    impl Place {
        /// A conversation with Claude Code was let to start. What asks the program itself is not
        /// called here: it would look for it in the PATH of this process, where the real one is.
        fn claude_starts(&self) {
            let accounts = &self.desk.accounts;
            accounts.asked(self.claude);
            let names = ["CLAUDE_CONFIG_DIR".to_string()];
            let heard = Heard::from(Now::Unread(desk_accounts::Gap::ClientError));
            decide(&self.desk, self.claude, &heard, &names, Moment::Start).unwrap();
            assert!(accounts.agreed(self.claude, true));
        }

        /// What the panel of Claude Code tells of its place. Answers what the page has to hear.
        fn claude_is(&self, server: Option<ClaudeServer>, why: Option<&'static str>) -> bool {
            let place = format!("session-{}", self.claude);
            let now = server.map(|server| desk_claude_talk::Standing {
                place: place.clone(),
                waiting: 0,
                server,
                turn: None,
                conversation: None,
                last: None,
                handed: false,
                background: 0,
                who: desk_claude_talk::Who::Person,
            });
            let window = "main".to_string();
            let first = None;
            let told = desk_claude_talk::Told {
                window,
                place,
                now,
                why,
                first,
            };
            heard_of_claude(&self.desk, &told)
        }

        fn hears(&self, session: i64, answer: &str, moment: Moment) -> Seen {
            let names = ["CODEX_HOME".to_string()];
            decide(&self.desk, session, &Heard::codex(answer), &names, moment).unwrap()
        }

        fn says(&self, session: i64, answer: &str, moment: Moment) -> (Say, &'static str) {
            let seen = self.hears(session, answer, moment);
            (seen.say, seen.code)
        }
    }

    /// Before the program is asked who is logged in: nothing of it starts, not even for a question.
    #[test]
    fn no_conversation_begins_while_a_file_comes_into_its_project() {
        let p = place();
        let project = p.desk.projects().unwrap().project_of(p.claude).unwrap();
        let _comes = p.desk.quiet.comes_into(project);
        assert!(!lets_claude_talk(&p.desk, &format!("session-{}", p.claude)));
        assert!(!p.desk.accounts.of_claude().asking.contains(&p.claude));
        let codex = desk_conversation::Heard::Account(ANA);
        assert!(!lets_talk(
            &p.desk,
            &format!("session-{}", p.sessions[0]),
            codex
        ));
        assert!(p.desk.accounts.lock().is_empty());
    }

    /// One that runs already has a message in its field: it does not go while the files are half changed.
    #[test]
    fn no_message_goes_while_the_files_of_its_project_go_back() {
        let p = place();
        let project = p.desk.projects().unwrap().project_of(p.claude).unwrap();
        let sends = || other_models::may_send(&p.desk, &format!("session-{}", p.claude));
        assert_eq!(sends(), Ok(()));
        let held = p.desk.quiet.goes_back(project);
        assert_eq!(sends(), Err(crate::quiet::Why::GoesBack.words().into()));
        drop(held);
        assert_eq!(sends(), Ok(()));
    }

    /// The session of Claude Code, whose account has the tick or not.
    fn ticks(p: &Place, yes: bool) {
        let done = from_windows(&p.desk, "claude-work", yes).unwrap();
        let mut all = done.profiles.into_iter();
        assert!(all.any(|one| one.id == "claude-work" && one.from_windows == yes));
    }

    #[test]
    fn with_the_login_of_windows_each_start_waits_for_a_press() {
        let p = place();
        ticks(&p, true);
        let start = |name: &str| Start {
            program: "claude.exe".into(),
            arguments: vec![],
            folder: p.desk.launcher.store.root.clone(),
            variables: vec![(name.into(), "made-up".into())],
            conversation: None,
        };
        let version_is_fine = false;
        let asks_beside = |beside, name: &str, moment, pressed: bool| {
            let press = pressed.then_some(Press { version_is_fine });
            let asked = Asked { moment, press };
            let seen = check_windows(&p.desk, p.claude, &start(name), beside, asked).unwrap();
            assert_eq!(seen.code, "other-model");
            let mut variables = start(name).variables;
            let place = format!("session-{}", p.claude);
            let other = &p.desk.other_models;
            other.put_key(&p.desk, &place, &mut variables);
            (seen.held, variables.len() == 1)
        };
        let asks = |name: &str, moment, pressed| asks_beside(None, name, moment, pressed);
        let key = "ANTHROPIC_API_KEY";
        let beside = || Some(Held::LoginBesideAddress);
        let refused = asks_beside(beside(), key, Moment::Start, true);
        assert_eq!(refused, (beside(), false));
        let held = Some(Held::NotPressed);
        assert_eq!(asks(key, Moment::Start, false), (held, false));
        assert_eq!(asks(key, Moment::Start, true), (None, true));
        assert_eq!(asks(key, Moment::Look, false), (None, false));
        // Nothing is set: it does not go on with the login in the folder.
        for name in ["OTHER", "ANTHROPIC_BASE_URL", "ANTHROPIC_MODEL"] {
            let nothing = Some(Held::NothingInWindows);
            assert_eq!(asks(name, Moment::Start, true).0, nothing, "{name}");
        }
        // Nobody can be told to log in there, and nobody was confirmed by it.
        assert_eq!(p.desk.accounts.lets_visit(p.claude), None);
        let kept = p.desk.projects().unwrap().accounts().unwrap();
        assert!(kept.iter().all(|one| one.confirmed.is_none()));
    }

    /// The program has the key by then, so nothing else would keep the message back.
    #[test]
    fn a_program_with_the_login_of_windows_sends_nothing_once_the_tick_is_gone() {
        let p = place();
        let place = format!("session-{}", p.claude);
        let other = &p.desk.other_models;
        let sends = || other_models::may_send(&p.desk, &place);
        assert_eq!(sends(), Ok(()));
        ticks(&p, true);
        other.lets_windows(p.claude);
        let mut all = vec![("ANTHROPIC_API_KEY".into(), "made-up".into())];
        other.put_key(&p.desk, &place, &mut all);
        assert_eq!(sends(), Ok(()));
        // What was heard of the login of Windows says nothing of the one in the folder.
        settle(&p.desk, p.claude, true, Some(Held::NotPressed));
        assert_eq!(p.desk.accounts.seen().len(), 1);
        ticks(&p, false);
        assert!(p.desk.accounts.seen().is_empty());
        // One in a terminal would still be paid, and the page has to say so.
        assert_eq!(other.with_windows(), [p.claude]);
        assert!(sends().unwrap_err().contains("Windows"));
        // Started again, with the login in its folder.
        other.put_key(&p.desk, &place, &mut vec![]);
        assert_eq!(sends(), Ok(()));
    }

    const ASKS: (Say, &str) = (Say::Ask, "not-enough");
    const BY_WORD: (Say, &str) = (Say::GoOn, "not-enough");

    #[test]
    fn a_yes_makes_the_record_and_a_no_makes_nothing() {
        use Moment::*;
        let p = place();
        let [one, two] = p.sessions;
        let seen = p.hears(one, ANA, Start);
        assert_eq!((seen.say, seen.code), (Say::Ask, "never-confirmed"));
        assert!(!p.desk.accounts.take_cleared(one));
        let no = answer(&p.desk, one, seen.at, false).unwrap();
        assert_eq!((no.say, no.answered), (Say::Hold, Some(false)));
        assert!(
            p.desk.database().unwrap().accounts().unwrap()[3]
                .confirmed
                .is_none()
        );
        // The question is over; a "yes" needs a new one.
        assert_eq!(
            answer(&p.desk, one, seen.at, true).err(),
            Some(DeskError::NotAskedNow)
        );

        let seen = p.hears(one, ANA, Look);
        assert_eq!(
            answer(&p.desk, one, seen.at - 1, true).err(),
            Some(DeskError::NotAskedNow)
        );
        let later = p.hears(one, BORIS, Look);
        assert!(later.at > seen.at);
        assert!(
            answer(&p.desk, one, seen.at, true).is_err(),
            "it was about somebody else"
        );
        let seen = p.hears(one, ANA, Look);
        assert_eq!(answer(&p.desk, one, seen.at, true).unwrap().say, Say::GoOn);
        assert!(
            !p.desk.accounts.take_cleared(one),
            "a yes starts nothing by itself"
        );
        assert_eq!(p.says(one, ANA, Start), (Say::GoOn, "same"));
        assert_eq!(p.says(two, ANA, Start), (Say::GoOn, "same"));
        assert_eq!(p.says(two, BORIS, Start), (Say::Hold, "other"));
        assert_eq!(
            answer(&p.desk, two, 1, true).err(),
            Some(DeskError::NotAskedNow)
        );
    }

    #[test]
    fn what_is_not_enough_goes_on_by_the_word_of_the_user_for_one_session_and_one_start() {
        use Moment::*;
        let p = place();
        let [one, two] = p.sessions;
        let seen = p.hears(one, PART, Start);
        answer(&p.desk, one, seen.at, true).unwrap();
        // Confirmed, and still without the workspace.
        assert_eq!(
            p.says(one, PART, Look),
            BY_WORD,
            "a look does not use it up"
        );
        assert_eq!(p.says(one, PART, Start), BY_WORD);
        assert_eq!(p.says(one, PART, Middle), BY_WORD, "it works on");
        assert_eq!(p.says(two, PART, Start), ASKS, "another session");
        // Another answer is not the one that was seen, and a stop is stronger than a word.
        assert_eq!(p.says(one, "damaged", Middle), ASKS);
        assert_eq!(p.says(one, BORIS, Middle).0, Say::Hold);
        assert_eq!(p.says(one, PART, Middle), BY_WORD);
        assert_eq!(p.says(one, PART, Start), ASKS, "the next start");
        assert_eq!(p.says(one, PART, Middle), ASKS);
    }

    #[test]
    fn a_check_lets_one_start_and_only_a_check_for_a_start_does() {
        let p = place();
        let [one, two] = p.sessions;
        let seen = p.hears(one, ANA, Moment::Look);
        answer(&p.desk, one, seen.at, true).unwrap();
        p.hears(one, ANA, Moment::Look);
        assert!(!p.desk.accounts.take_cleared(one));
        p.hears(one, ANA, Moment::Start);
        assert!(!p.desk.accounts.take_cleared(two));
        assert!(p.desk.accounts.take_cleared(one));
        assert!(!p.desk.accounts.take_cleared(one), "once");
        p.hears(one, ANA, Moment::Start);
        // Too long ago; or something was heard meanwhile.
        if let Some(kept) = p.desk.accounts.lock().get_mut(&one) {
            kept.cleared = Instant::now().checked_sub(STILL_FRESH);
        }
        assert!(!p.desk.accounts.take_cleared(one));
        p.hears(one, ANA, Moment::Start);
        p.hears(one, "damaged", Moment::Middle);
        assert!(!p.desk.accounts.take_cleared(one));
    }

    #[test]
    fn the_client_opens_for_a_login_only_when_a_login_can_help() {
        let p = place();
        let one = p.sessions[0];
        let lets = || p.desk.accounts.lets_visit(one);
        assert_eq!(lets(), None, "nobody has asked yet");
        p.hears(
            one,
            r#"{"account":null,"requiresOpenaiAuth":true}"#,
            Moment::Start,
        );
        assert_eq!(lets(), Some(Visit::Login), "nobody is logged in");
        let seen = p.hears(one, ANA, Moment::Start);
        assert_eq!(
            lets(),
            Some(Visit::Look),
            "somebody is: is it the right one"
        );
        answer(&p.desk, one, seen.at, false).unwrap();
        assert_eq!(lets(), Some(Visit::Login), "it is not");
        let seen = p.hears(one, ANA, Moment::Start);
        answer(&p.desk, one, seen.at, true).unwrap();
        assert_eq!(lets(), None, "it may start");
        let names = ["OPENAI_API_KEY".to_string()];
        let seen = decide(&p.desk, one, &Heard::codex(ANA), &names, Moment::Start).unwrap();
        assert_eq!((seen.code, lets()), ("payer", None));
    }

    #[test]
    fn another_account_forgets_what_was_heard_of_the_earlier_one() {
        let p = place();
        let [one, two] = p.sessions;
        let codex = |p: &Place| find(Client::Codex, p.desk.launcher.programs.as_os_str()).unwrap();
        let to = |id, profile| change(&p.desk, id, profile, Way::Terminal, &codex(&p));
        let seen = p.hears(one, ANA, Moment::Start);
        answer(&p.desk, one, seen.at, true).unwrap();
        p.hears(two, ANA, Moment::Look);
        let all = to(one, "codex-personal").unwrap();
        assert_eq!(all.sessions[0].profile, "codex-personal");
        let left: Vec<_> = p.desk.accounts.seen().iter().map(|(id, _)| *id).collect();
        assert_eq!(left, [two]);
        assert!(!p.desk.accounts.take_cleared(one));
        // An open conversation works with the account that it has.
        if let Some(kept) = p.desk.accounts.lock().get_mut(&two) {
            kept.talks = true;
        }
        assert!(to(two, "codex-personal").is_err());
        assert_eq!(p.desk.accounts.seen().len(), 1);
    }

    #[test]
    fn the_last_answer_of_each_session_stays() {
        let p = place();
        let [one, two] = p.sessions;
        p.hears(two, BORIS, Moment::Look);
        p.hears(one, ANA, Moment::Look);
        p.hears(one, "damaged", Moment::Look);
        let seen = p.desk.accounts.seen();
        let codes: Vec<_> = seen.iter().map(|(id, s)| (*id, s.code)).collect();
        assert_eq!(codes, [(one, "not-enough"), (two, "never-confirmed")]);
    }

    #[test]
    fn a_place_that_is_no_session_does_not_talk() {
        let p = place();
        for name in ["terminal-1-1", "login-1", "session-99", "codex", ""] {
            assert!(!lets_talk(
                &p.desk,
                name,
                desk_conversation::Heard::Account(ANA)
            ));
        }
        assert!(p.desk.accounts.seen().is_empty());
        for name in ["terminal-1-1", "login-1", "claude", ""] {
            assert!(!lets_claude_talk(&p.desk, name));
        }
    }

    fn ended(asked: bool) -> Option<ClaudeServer> {
        Some(ClaudeServer::Ended {
            code: Some(0),
            asked,
            last_words: String::new(),
        })
    }

    #[test]
    fn an_account_works_for_claude_from_the_yes_until_the_program_has_ended() {
        let p = place();
        let works = || p.desk.accounts.talks(p.claude);
        // The question about the folder waits: nothing runs.
        p.claude_is(ended(true), None);
        assert!(!works());
        // At an end that the person asked for, as also when it goes to a terminal; at a fall; when
        // it did not start; when its place was closed.
        for end in [ended(true), ended(false), Some(ClaudeServer::Failed), None] {
            p.claude_starts();
            assert!(works());
            p.claude_is(Some(ClaudeServer::Starting), None);
            assert!(works(), "it is on its way");
            p.claude_is(Some(ClaudeServer::Alive), None);
            assert!(works());
            p.claude_is(end.clone(), None);
            assert!(!works(), "{end:?}");
        }
        // The word of the end can come after the next yes. What is alive counts.
        p.claude_starts();
        p.claude_is(ended(true), None);
        p.claude_is(Some(ClaudeServer::Alive), None);
        assert!(works());
    }

    #[test]
    fn a_conversation_that_was_closed_while_the_account_was_asked_does_not_start() {
        let p = place();
        let accounts = &p.desk.accounts;
        accounts.asked(p.claude);
        p.claude_is(Some(ClaudeServer::Starting), None);
        p.claude_is(None, None);
        assert!(!accounts.agreed(p.claude, true));
        assert!(!accounts.talks(p.claude));
        // And one that was not let, of course.
        accounts.asked(p.claude);
        assert!(!accounts.agreed(p.claude, false));
        assert!(!accounts.talks(p.claude));
    }

    #[test]
    fn a_login_that_is_refused_in_the_middle_is_asked_about_once_a_turn() {
        let p = place();
        p.claude_starts();
        let alive = || Some(ClaudeServer::Alive);
        let refused = Some("authentication_failed");
        assert!(!p.claude_is(alive(), Some("rate_limit")), "another failure");
        assert!(p.claude_is(alive(), refused));
        let seen = |p: &Place| p.desk.accounts.lock()[&p.claude].seen.clone();
        let first = seen(&p);
        assert_eq!(
            (first.say, first.code, first.open),
            (Say::Hold, "refused", true)
        );
        // It is told again whenever something else has changed, until the next turn.
        assert!(!p.claude_is(alive(), refused));
        assert_eq!(seen(&p).at, first.at);
        assert!(!p.claude_is(alive(), None));
        assert!(p.claude_is(alive(), refused));
        assert!(seen(&p).at > first.at);
    }

    fn on_the_list(listed: &Listed) -> Vec<&str> {
        let on = listed.profiles.iter().filter(|p| p.off_since.is_none());
        on.map(|p| p.label.as_str()).collect()
    }

    #[test]
    fn the_list_is_changed_and_the_page_gets_all_of_it_anew() {
        let p = place();
        let desk = &p.desk;
        let new = add(desk, Client::Codex, " Преводи ", true).unwrap();
        assert_eq!(new.account, "codex-3");
        assert_eq!(on_the_list(&new)[4], "Codex · Преводи");
        let allowed = |listed: &Listed| listed.arrangement.projects[0].allowed.clone();
        assert!(allowed(&new).contains(&new.account));
        let folder = desk.launcher.store.profiles().join(&new.account);
        assert!(folder.is_dir());

        let named = rename(desk, &new.account, "Книги").unwrap();
        assert_eq!(on_the_list(&named)[4], "Codex · Книги");
        let off = take_off(desk, &new.account).unwrap();
        assert_eq!(on_the_list(&off).len(), 4);
        assert_eq!(off.profiles.len(), 5, "its sessions still say its name");
        assert!(!allowed(&off).contains(&new.account));
        assert!(folder.is_dir());

        // Its folder went meanwhile, by a hand outside the program.
        fs::remove_dir_all(&folder).unwrap();
        let back = put_back(desk, &new.account).unwrap();
        assert_eq!(on_the_list(&back), on_the_list(&named));
        assert_eq!(allowed(&back), allowed(&named));
        assert!(folder.is_dir());

        let taken = add(desk, Client::Codex, "книги", true).err();
        assert!(taken.unwrap().contains("Вече има акаунт на Codex"));
        assert!(put_back(desk, "codex-9").is_err());
    }

    #[test]
    fn an_account_stays_on_the_list_while_something_of_it_works() {
        let p = place();
        let desk = &p.desk;
        let [one, two] = p.sessions;
        let stays = |words: &str| {
            let why = take_off(desk, "codex-work").err().unwrap();
            assert!(why.contains(words), "{why}");
            assert!(desk.profile("codex-work").unwrap().off_since.is_none());
        };
        // In a terminal.
        desk.picture.nothing_known(two);
        stays("работи в сесията");
        desk.picture.ended(two, Some(0));
        // As a conversation.
        p.hears(one, ANA, Moment::Look);
        let talks = |open| {
            let mut all = desk.accounts.lock();
            all.get_mut(&one).unwrap().talks = open;
        };
        talks(true);
        stays("работи в сесията");
        talks(false);
        // Open, so that the user logs in.
        desk.accounts.visited(one, true);
        stays("вход");
        // A session of another account is no reason.
        desk.accounts.visited(one, false);
        p.claude_starts();
        desk.accounts.visited(p.claude, true);
        assert!(take_off(desk, "codex-work").is_ok());
    }

    #[test]
    fn a_start_is_not_let_when_its_account_went_off_the_list_while_the_client_was_asked() {
        let p = place();
        let [one, _] = p.sessions;
        let seen = p.hears(one, ANA, Moment::Look);
        answer(&p.desk, one, seen.at, true).unwrap();
        take_off(&p.desk, "codex-work").unwrap();
        let names = ["CODEX_HOME".to_string()];
        let start = decide(&p.desk, one, &Heard::codex(ANA), &names, Moment::Start);
        assert!(matches!(start, Err(DeskError::AccountOffTheList(_))));
        assert!(!p.desk.accounts.take_cleared(one));
    }

    /// Claude Code outside a terminal asks about the folder between the check and the start. For
    /// each of these the check of a moment ago is still good, so no client is looked for here.
    #[test]
    fn a_check_of_a_moment_ago_lets_nothing_start_that_may_not_start_now() {
        let p = place();
        let one = p.sessions[0];
        let seen = p.hears(one, ANA, Moment::Look);
        answer(&p.desk, one, seen.at, true).unwrap();
        let checked = || assert_eq!(p.hears(one, ANA, Moment::Start).say, Say::GoOn);
        checked();
        assert!(lets_start(&p.desk, one));
        checked();
        take_off(&p.desk, "codex-work").unwrap();
        assert!(!lets_start(&p.desk, one), "its account is off the list");
        put_back(&p.desk, "codex-work").unwrap();
        checked();
        assert!(lets_start(&p.desk, one));
    }
}
