#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod accounts;
mod answer;
mod around;
mod board;
mod change_notes;
mod closing;
mod copies;
mod copy;
mod corner;
mod costs;
mod day;
mod files;
mod harness;
mod here;
mod ideas;
mod kept;
mod keys;
mod language;
mod leaving;
mod limits;
mod living;
mod load;
mod look;
mod messages;
mod missed;
mod model_places;
mod named;
mod network;
mod newer;
mod other_models;
mod own_opencode;
mod paper;
mod parcels;
mod picture;
mod places;
mod quiet;
mod records;
mod secret_use;
mod secrets;
mod tables;
mod talks;
mod talks_of_claude;
mod talks_of_opencode;
mod tasks;
mod terminals;
mod versions;

use desk_changes_bridge::{ChangesDesk, Git};
use desk_core::appearance::Appearance;
use desk_core::error::DeskError;
use desk_core::launch::{Launcher, Outcome, all_together, ran_together};
use desk_core::profile::{Client, Profile, four_logins};
use desk_core::programs::{self, Look};
use desk_core::projects::{Arrangement, Edge, Panels, Projects, copy_to_read};
use desk_core::sessions::{self, Plan, Sessions};
use desk_core::start::Way;
use desk_core::store::{Store, TEST_FOLDERS};
use picture::{Outlet, Picture};
use serde::Serialize;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

/// Another place for the data folder, for tests and for trying the program out.
const DATA_FOLDER_VARIABLE: &str = "PROJECT_DESK_DATA_DIR";
/// With data of its own the window gives no notice of Windows, unless this is set.
const REAL_NOTICES_VARIABLE: &str = "PROJECT_DESK_REAL_NOTICES";

pub(crate) struct Desk {
    launcher: Launcher,
    /// When the database does not open, the window still does, and shows why.
    projects: Result<Mutex<Projects>, DeskError>,
    /// The data is in another folder than the usual one.
    pub(crate) trial: bool,
    accounts: accounts::Accounts,
    pub(crate) picture: picture::Picture,
    pub(crate) tasks: tasks::Work,
    pub(crate) tables: tables::Tables,
    pub(crate) look: look::Now,
    pub(crate) keeps: kept::Keeps,
    /// Asks Git what is changed in a project, when the page asks.
    pub(crate) changes: ChangesDesk,
    /// How much of its limits each account has used, as it was told last.
    pub(crate) limits: Arc<limits::Limits>,
    /// What runs, and the project that a file comes into: the two may not meet.
    pub(crate) quiet: quiet::Quiet,
    /// The programs of each place, for „Процеси“.
    pub(crate) loads: load::Loads,
    /// Which session may ask for a secret.
    pub(crate) secret_uses: secret_use::SecretUses,
    /// Who approves in what went from the panel of Claude Code to a terminal.
    pub(crate) went: terminals::Went,
    /// What a session with a model of another maker needs for its next start.
    pub(crate) other_models: other_models::OtherModels,
    /// Where models are asked from, and what is left there.
    pub(crate) model_places: model_places::ModelPlaces,
    pub(crate) own_opencode: own_opencode::OwnOpenCode,
    /// Of Claude Code and Codex, so that a program is not started each time to say it.
    pub(crate) versions: programs::Versions,
    /// What he writes down while he works.
    pub(crate) ideas: desk_ideas::Ideas,
    /// In which projects „Табло“ is on, and which text of it a session wrote.
    pub(crate) boards: board::Boards,
    /// Which new projects are asked about Project Harness, and what it made in each.
    pub(crate) harness: desk_harness::Offers,
    /// What each session did on each day, in hours and states.
    pub(crate) days: day::Days,
    /// What is kept of each project, for a return to it.
    pub(crate) project_versions: versions::Work,
}

impl Desk {
    fn projects(&self) -> Result<MutexGuard<'_, Projects>, String> {
        self.database().map_err(text)
    }

    fn database(&self) -> Result<MutexGuard<'_, Projects>, DeskError> {
        match &self.projects {
            Ok(p) => Ok(p.lock().unwrap_or_else(PoisonError::into_inner)),
            Err(e) => Err(e.clone()),
        }
    }

    /// The accounts as they are now, also those off the list. When no database opens, the first
    /// four: the diagnostic view works without it.
    fn profiles(&self) -> Result<Vec<Profile>, DeskError> {
        match &self.projects {
            Ok(_) => self.database()?.profiles(),
            Err(_) => Ok(four_logins()),
        }
    }

    fn profile(&self, id: &str) -> Result<Profile, DeskError> {
        let mut all = self.profiles()?.into_iter();
        all.find(|p| p.id == id).ok_or(DeskError::UnknownProfile)
    }

    /// The one way to change the projects, the accounts, the sessions, their names, their way or
    /// which one leads: the picture, the tasks and the tables get them as they are after it.
    fn change<T>(&self, work: impl FnOnce(&mut Projects) -> Result<T, DeskError>) -> Answered<T> {
        let mut projects = self.projects()?;
        let done = work(&mut projects).map_err(text)?;
        if let Ok(now) = projects.arrangement() {
            let profiles = projects.profiles().map_err(text)?;
            let accounts = account_names(&profiles);
            self.tasks.renew(&now, &accounts);
            self.picture.renew(&now, accounts);
            self.tables.renew(&now, &profiles);
            self.secret_uses.renew(&now);
        }
        // Without them the page is told that it has no such project.
        self.changes
            .set_projects(projects.folders().unwrap_or_default());
        Ok(done)
    }
}

fn account_names(profiles: &[Profile]) -> BTreeMap<String, String> {
    let names = profiles.iter().map(|p| (p.id.clone(), p.label.clone()));
    names.collect()
}

/// What a command answers: the result, or the Bulgarian text that the window shows.
type Answered<T> = Result<T, String>;

fn text(e: DeskError) -> String {
    e.to_string()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Overview {
    profiles: Vec<Profile>,
    test_folders: Vec<&'static str>,
    data_folder: String,
    /// In it each account has its folder.
    profiles_folder: String,
    /// The stand-in for the two buttons of the diagnostic view is beside the program.
    test_client: bool,
    /// Why Claude Code is not heard, if it is not.
    claude_not_heard: Option<String>,
    /// The number of this program, and when it was built, in milliseconds since 1970.
    version: &'static str,
    made: Option<u64>,
    /// The name under which Windows shows the notices, and why it is not ours.
    notices_name: String,
    notices_why: Option<&'static str>,
    /// When the data was changed by a newer program, and this one cannot open it.
    older: Option<Older>,
}

/// What the user needs to know which program this is, and that nothing is lost.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Older {
    /// The program file, and when it was made, in milliseconds since 1970.
    program: String,
    made: Option<u64>,
    /// The data as it was before the newer program changed it.
    copy: Option<String>,
}

impl Older {
    fn of(desk: &Desk) -> Option<Self> {
        if !matches!(desk.projects, Err(DeskError::NewerDatabase)) {
            return None;
        }
        let program = std::env::current_exe().ok();
        Some(Self {
            made: program.as_deref().and_then(made),
            program: program.map_or_else(String::new, |file| file.display().to_string()),
            copy: copy_to_read(&desk.launcher.store.root).map(|copy| copy.display().to_string()),
        })
    }
}

/// When a program was built, in milliseconds since 1970: a copied file keeps the hour.
fn made(program: &Path) -> Option<u64> {
    let time = program.metadata().ok()?.modified().ok()?;
    let since = time.duration_since(std::time::UNIX_EPOCH).ok()?;
    u64::try_from(since.as_millis()).ok()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Together {
    results: Vec<Answer>,
    ran_together: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Answer {
    profile_id: String,
    outcome: Option<Outcome>,
    problem: Option<String>,
}

impl Answer {
    fn new(profile_id: &str, result: Result<Outcome, DeskError>) -> Self {
        let (outcome, problem) = match result {
            Ok(o) => (Some(o), None),
            Err(e) => (None, Some(e.to_string())),
        };
        Self {
            profile_id: profile_id.into(),
            outcome,
            problem,
        }
    }
}

#[tauri::command(async)]
fn overview(
    app: AppHandle,
    desk: State<'_, Arc<Desk>>,
    shortcut: State<'_, named::Outcome>,
) -> Overview {
    let own = app.config().product_name.as_deref().unwrap_or_default();
    Overview {
        // Why the list cannot be read is said by the arrangement, which the page asks for too.
        profiles: desk.profiles().unwrap_or_default(),
        test_folders: TEST_FOLDERS.to_vec(),
        data_folder: desk.launcher.store.root.display().to_string(),
        profiles_folder: desk.launcher.store.profiles().display().to_string(),
        test_client: desk.launcher.has_test_client(),
        claude_not_heard: desk.picture.deaf().map(Into::into),
        version: env!("CARGO_PKG_VERSION"),
        made: std::env::current_exe().ok().as_deref().and_then(made),
        notices_name: named::name(&shortcut, own),
        notices_why: named::why_not(&shortcut),
        older: Older::of(&desk),
    }
}

/// The window sends the id of a profile and the name of a test folder, nothing else.
#[tauri::command(async)]
fn start_one(desk: State<'_, Arc<Desk>>, profile_id: String, test_folder: String) -> Answer {
    let profile = desk.profile(&profile_id);
    let result = profile.and_then(|p| desk.launcher.run(&p, &test_folder));
    Answer::new(&profile_id, result)
}

#[tauri::command(async)]
fn start_all(desk: State<'_, Arc<Desk>>) -> Together {
    let pairs = all_together(desk.profiles().unwrap_or_default());
    let results = desk.launcher.run_together(&pairs);
    let good: Vec<Outcome> = results
        .iter()
        .filter_map(|r| r.as_ref().ok().cloned())
        .collect();
    Together {
        ran_together: good.len() == pairs.len() && ran_together(&good),
        results: pairs
            .iter()
            .zip(results)
            .map(|((p, _), r)| Answer::new(&p.id, r))
            .collect(),
    }
}

#[tauri::command(async)]
fn arrangement(desk: State<'_, Arc<Desk>>) -> Answered<Arrangement> {
    desk.projects()?.arrangement().map_err(text)
}

/// Opens the folder dialog of Windows and adds what the user chooses there. The window
/// sends no path: a page could otherwise name any folder. Answers with the id of the new
/// project, or with nothing when the dialog was cancelled.
#[tauri::command]
async fn add_project(
    window: WebviewWindow,
    desk: State<'_, Arc<Desk>>,
) -> Answered<Option<(i64, Arrangement)>> {
    let chosen = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new()
            .set_title(desk_words::text(
                "Избери папката на проекта",
                "Choose the project folder",
            ))
            .set_parent(&window)
            .pick_folder()
    })
    .await
    .map_err(|_| {
        desk_words::text(
            "Прозорецът за избор на папка не се отвори.",
            "The window for choosing a folder did not open.",
        )
        .to_string()
    })?;
    let Some(folder) = chosen else {
        return Ok(None);
    };
    let added = desk.change(|projects| {
        let id = projects.add(&folder)?;
        Ok((id, projects.arrangement()?))
    })?;
    harness::added(&desk, added.0);
    Ok(Some(added))
}

#[tauri::command(async)]
fn change_project(
    desk: State<'_, Arc<Desk>>,
    id: i64,
    name: String,
    group: String,
    profile: String,
    allowed: Vec<String>,
) -> Answered<Arrangement> {
    desk.change(|projects| {
        projects.change(id, &name, &group, &profile, &allowed)?;
        projects.arrangement()
    })
}

#[tauri::command(async)]
fn remove_project(app: AppHandle, desk: State<'_, Arc<Desk>>, id: i64) -> Answered<Option<String>> {
    // First what can refuse, for a project that is there.
    desk.projects()?.folder(id).map_err(text)?;
    desk.project_versions.lets_go(id)?;
    copies::lets_go(&desk, id)?;
    desk.tasks.forget(id)?;
    desk.change(|projects| projects.remove(id))?;
    files::forget(&app, |project| project == id);
    ideas::without_project(&desk, id);
    desk.boards.forget(id);
    harness::without_project(&desk, id);
    desk.days.work().costs().forget_project(id);
    // What could not be deleted is in the data folder, and no project gets this number again.
    let _ = desk.project_versions.copies.forget_all(id);
    let _ = desk.project_versions.without_project(id);
    Ok(files::remove_drafts(&desk.launcher.store.drafts(id)))
}

#[tauri::command(async)]
fn set_tabs(
    app: AppHandle,
    desk: State<'_, Arc<Desk>>,
    tabs: Vec<i64>,
    front: Option<i64>,
) -> Answered<()> {
    desk.projects()?.set_tabs(&tabs, front).map_err(text)?;
    files::forget(&app, |project| !tabs.contains(&project));
    Ok(())
}

#[tauri::command(async)]
fn set_panels(desk: State<'_, Arc<Desk>>, id: i64, panels: Panels) -> Answered<()> {
    desk.projects()?.set_panels(id, &panels).map_err(text)
}

/// All favourites at once, in their order.
#[tauri::command(async)]
fn set_favourites(desk: State<'_, Arc<Desk>>, ids: Vec<i64>) -> Answered<()> {
    desk.projects()?.set_favourites(&ids).map_err(text)
}

#[tauri::command(async)]
fn set_group(desk: State<'_, Arc<Desk>>, id: i64, group: String) -> Answered<()> {
    desk.projects()?.set_group(id, &group).map_err(text)
}

#[tauri::command(async)]
fn rename_group(desk: State<'_, Arc<Desk>>, from: String, to: String) -> Answered<()> {
    desk.projects()?.rename_group(&from, &to).map_err(text)
}

#[tauri::command(async)]
fn set_edge(desk: State<'_, Arc<Desk>>, edge: Edge) -> Answered<()> {
    desk.projects()?.set_edge(&edge).map_err(text)
}

/// Which folders are not there now. Asked after the window is drawn, and without holding
/// the database: a folder on a disk that is away can take seconds to answer.
#[tauri::command(async)]
fn missing_folders(desk: State<'_, Arc<Desk>>) -> Answered<Vec<i64>> {
    let folders = desk.projects()?.folders().map_err(text)?;
    Ok(folders
        .into_iter()
        .filter(|(_, folder)| !folder.is_dir())
        .map(|(id, _)| id)
        .collect())
}

/// Read anew each time and not kept: it is where Windows says programs are. See `here::renew`.
fn path() -> OsString {
    std::env::var_os("PATH").unwrap_or_default()
}

/// Whether the program is here and which version. Starts it with `--version`, which can
/// take seconds, and so does not hold the database. Later only when its file is another one.
#[tauri::command(async)]
fn look_for_program(desk: State<'_, Arc<Desk>>, client: Client) -> Look {
    let (store, parent) = (&desk.launcher.store, std::env::vars_os());
    programs::look(client, &path(), store, parent, &desk.versions)
}

/// The version, when it was asked before. Nothing is started for it.
#[tauri::command(async)]
fn known_version(desk: State<'_, Arc<Desk>>, client: Client) -> Option<String> {
    let installed = programs::find(client, &path()).ok()?;
    Some(desk.versions.known(&installed)?.to_string())
}

/// The program of an account, if it is on this computer.
fn installed_for(desk: &Desk, profile: &str) -> Answered<programs::Installed> {
    desk.profile(profile)
        .and_then(|p| programs::find(p.client, &own_opencode::path(desk, p.client)))
        .map_err(text)
}

#[tauri::command(async)]
fn add_session(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    profile: String,
    way: Way,
) -> Answered<Sessions> {
    let installed = installed_for(&desk, &profile)?;
    desk.change(|projects| projects.add_session(project, &profile, way, &installed))
}

#[tauri::command(async)]
fn rename_session(desk: State<'_, Arc<Desk>>, id: i64, name: String) -> Answered<Sessions> {
    desk.change(|projects| projects.rename_session(id, &name))
}

/// Another account, and with it perhaps another program, before the first start.
#[tauri::command(async)]
fn change_account(
    desk: State<'_, Arc<Desk>>,
    id: i64,
    profile: String,
    way: Way,
) -> Answered<Sessions> {
    let installed = installed_for(&desk, &profile)?;
    accounts::change(&desk, id, &profile, way, &installed)
}

#[tauri::command(async)]
fn set_way(app: AppHandle, desk: State<'_, Arc<Desk>>, id: i64, way: Way) -> Answered<Sessions> {
    let sessions = desk.change(|projects| projects.set_way(id, way))?;
    terminals::changes_way(&app, &desk, id, way);
    Ok(sessions)
}

/// The number of a conversation outside a terminal, as the panel gives it. It can only be
/// returned to with the account and in the folder of the session.
#[tauri::command(async)]
fn keep_conversation(desk: State<'_, Arc<Desk>>, id: i64, number: String) -> Answered<Sessions> {
    desk.projects()?
        .keep_conversation(id, &number)
        .map_err(text)
}

#[tauri::command(async)]
fn set_lead(desk: State<'_, Arc<Desk>>, id: i64, lead: bool) -> Answered<Sessions> {
    desk.change(|projects| projects.set_lead(id, lead))
}

#[tauri::command(async)]
fn choose_session(desk: State<'_, Arc<Desk>>, id: i64) -> Answered<Sessions> {
    desk.projects()?.choose_session(id).map_err(text)
}

#[tauri::command(async)]
fn close_session(desk: State<'_, Arc<Desk>>, id: i64) -> Answered<Sessions> {
    desk.change(|projects| projects.close_session(id))
}

#[tauri::command(async)]
fn reopen_session(desk: State<'_, Arc<Desk>>, id: i64) -> Answered<Sessions> {
    desk.change(|projects| projects.reopen_session(id))
}

#[tauri::command(async)]
fn remove_session(desk: State<'_, Arc<Desk>>, id: i64) -> Answered<Sessions> {
    desk.change(|projects| projects.remove_session(id))
}

/// What would be started for the session. Starts nothing. A conversation with Codex gets one more
/// `-c projects=…` at its start, by what he answers about a `.codex/`: that is not known here.
#[tauri::command(async)]
fn plan_session(app: AppHandle, desk: State<'_, Arc<Desk>>, id: i64) -> Answered<Plan> {
    if let Some(why) = parcels::why_not(&desk, &format!("session-{id}")) {
        return Err(why.into());
    }
    let what = desk.projects()?.to_start(id).map_err(text)?;
    let store = &desk.launcher.store;
    let mut plan = match sessions::plan(
        store,
        &what,
        &own_opencode::path(&desk, what.profile.client),
        network::parent(),
    ) {
        // The panel says it, above the conversation that was kept.
        Err(why) if talks::only_shown(&what, &why) => Plan {
            program: why.to_string(),
            arguments: vec![],
            folder: what.folder.display().to_string(),
            account: what.profile.label.clone(),
            own_variables: vec![],
            other_variables: vec![],
            servers: vec![],
            servers_stay: vec![],
            servers_only_in_talk: vec![],
            servers_in_project: vec![],
            servers_of_files: vec![],
            servers_of_files_more: 0,
            servers_unread: false,
        },
        plan => plan.map_err(text)?,
    };
    if what.profile.client == Client::OpenCode {
        // Its library gives these at the start itself.
        let own = desk_opencode_talk::own_variables().map(String::from);
        plan.own_variables.extend(own);
    }
    // The panel starts a new conversation in the mode that asks, unless the one before it had the other.
    // With another model the person approves always.
    let in_panel = what.profile.client == Client::ClaudeCode
        && what.profile.other.is_none()
        && what.way == Way::Conversation;
    let next = desk_claude_talk::approver(&app, &format!("session-{id}"));
    let next = next.filter(|who| in_panel && *who == desk_claude_talk::Who::Claude);
    if let Some(who) = next.or_else(|| terminals::who_approves(&desk, &what, id)) {
        plan.arguments.extend(terminals::in_mode(who));
    }
    // Outside a terminal its panel hears it without them.
    let events = what.profile.client == Client::ClaudeCode && what.way == Way::Terminal;
    if events && desk.picture.deaf().is_none() {
        // Their text is long and is made at the start.
        let settings = if what.profile.other.is_some() {
            desk_words::text(
                "‹какво прави сесията, за знака ѝ, и правилата за друг модел›",
                "‹what the session is doing, for its sign, and the rules for another model›",
            )
        } else {
            desk_words::text(
                "‹какво прави сесията, за знака ѝ›",
                "‹what the session is doing, for its sign›",
            )
        };
        plan.arguments
            .extend(["--settings", settings].map(String::from));
    }
    // As it goes: there is no command of a server and no key in it.
    let servers = desk.secret_uses.servers(&desk, id);
    let mut given = servers.shown();
    if !plan.arguments.is_empty() {
        let mut told = vec![];
        let uses = &desk.secret_uses;
        uses.tell(&desk, id, what.profile.client, &mut told);
        given.splice(0..0, told);
    }
    let given = given.iter().map(|one| one.to_string_lossy().into_owned());
    // The library of Codex puts its own word last.
    let talks = what.profile.client == Client::Codex && what.way == Way::Conversation;
    let at = plan.arguments.len() - usize::from(talks && !plan.arguments.is_empty());
    plan.arguments.splice(at..at, given);
    (plan.servers, plan.servers_stay) = servers.names();
    plan.servers_only_in_talk = servers.only_in_talk;
    plan.servers_in_project = servers.in_project;
    if what.profile.client == Client::ClaudeCode {
        let others = desk_claude_talk::servers_of(&what.folder);
        plan.servers_unread = others.unread;
        plan.servers_of_files = others.names.first;
        plan.servers_of_files_more = others.names.all - plan.servers_of_files.len();
    }
    Ok(plan)
}

#[tauri::command(async)]
fn project_sessions(desk: State<'_, Arc<Desk>>, project: i64) -> Answered<Sessions> {
    desk.projects()?.sessions(project).map_err(text)
}

#[tauri::command(async)]
fn forget_conversation(app: AppHandle, desk: State<'_, Arc<Desk>>, id: i64) -> Answered<Sessions> {
    let before = desk.projects()?.to_start(id).ok();
    let sessions = desk.projects()?.forget_conversation(id).map_err(text)?;
    // Before the answer: with it the page asks what will be started.
    if let Some(before) = before {
        terminals::begins_anew(&app, &desk, &before, id);
    }
    Ok(sessions)
}

/// Whether a plain terminal can open for the project; the terminal itself cannot say why not.
#[tauri::command(async)]
fn check_terminal(desk: State<'_, Arc<Desk>>, project: i64) -> Answered<()> {
    terminals::plain(&desk, project).map(drop)
}

/// The window shows its own page and nothing else, whatever is clicked in it.
fn own_page(url: &tauri::Url) -> bool {
    url.host_str() == Some("tauri.localhost") || (cfg!(dev) && url.host_str() == Some("localhost"))
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let other = std::env::var_os(DATA_FOLDER_VARIABLE).filter(|place| !place.is_empty());
            let trial = other.is_some();
            let root = match other {
                Some(place) => std::path::absolute(PathBuf::from(place))?,
                // The first name of the program. His data and logins are there: it does not change with the name.
                None => app.path().local_data_dir()?.join("Project Desk"),
            };
            // Before anything is written or opened.
            let call = match copy::claim(&root) {
                copy::Copy::First(call) => Some(call),
                copy::Copy::Second => std::process::exit(0),
                copy::Copy::Unknown => None,
            };
            // Before anything looks for a program or takes the variables for one.
            here::renew(trial);
            let programs = std::env::current_exe()?
                .parent()
                .ok_or("the program has no folder")?
                .to_path_buf();
            let store = Store { root: root.clone() };
            std::fs::create_dir_all(&root)?;
            desk_words::speak(language::before_the_data(&root, trial));
            network::before_the_data(&root);
            let first = desk_words::text("Личен", "Personal");
            let projects = Projects::open_or_begin(&root, first);
            // What he has connected before works in every project too, once: see `places.rs`.
            let turned_on = projects.as_ref().ok().and_then(|p| {
                let all = p.turn_on_everywhere().ok()?.into_iter();
                let names = all.filter_map(|id| Some(p.profile(&id).ok()?.label));
                Some(names.collect::<Vec<_>>())
            });
            let turned_on = places::until_read(&root, turned_on.unwrap_or_default());
            let listed = projects.as_ref().ok().and_then(|p| p.profiles().ok());
            // A window that says what is wrong is more than none.
            let profiles = listed.unwrap_or_else(four_logins);
            let offered = profiles.iter().filter(|p| p.off_since.is_none());
            store.prepare(&offered.cloned().collect::<Vec<_>>())?;
            let known = projects.as_ref().ok().and_then(|p| p.arrangement().ok());
            let appearance = projects.as_ref().map(Projects::appearance);
            // Without a database the look is as the first time, and the language as it began.
            let mut appearance = appearance.unwrap_or_else(|_| Appearance {
                language: desk_words::now(),
                ..Default::default()
            });
            appearance.language = language::with_the_data(&root, appearance.language);
            desk_words::speak(appearance.language);
            // When it cannot be read, nothing is written that the user may have refused.
            let keeps = projects.as_ref().is_ok_and(|p| p.keeps_texts() == Ok(true));
            let changes_in = ChangesDesk::new(Git::here());
            if let Ok(projects) = &projects {
                changes_in.set_projects(projects.folders().unwrap_or_default());
            }
            // The same two names as in the shortcut that the installer makes.
            let known_as = app.config().identifier.clone();
            let shortcut = named::keep(
                named::may_write(trial, &projects),
                app.config().product_name.clone().unwrap_or_default(),
                known_as.clone(),
                std::env::current_exe()?,
            );
            app.manage(Arc::clone(&shortcut));
            let outlet = || {
                if trial && std::env::var_os(REAL_NOTICES_VARIABLE).is_none() {
                    Outlet::Paper(paper::Paper::new(&root))
                } else {
                    Outlet::Windows(named::Named::new(&known_as, Arc::clone(&shortcut)))
                }
            };
            let (picture, changes) = Picture::new(outlet(), &programs, &root);
            let tasks = tasks::Work::open(&root, picture.shown());
            let tables = tables::Tables::open(&root);
            // Only by his word: a database that does not open takes nothing away. What could not be removed then
            // is tried again here.
            if projects
                .as_ref()
                .is_ok_and(|p| p.keeps_texts() == Ok(false))
            {
                let _ = tables.keep_opinions(false);
            }
            let accounts = account_names(&profiles);
            if let Some(known) = &known {
                tasks.renew(known, &accounts);
                tables.renew(known, &profiles);
            }
            let days = day::Days::new(&root);
            days.listen(&picture.shown());
            picture.begin(&root, known.as_ref(), accounts, &tasks.all());
            let secret_uses = secret_use::SecretUses::open(&root, &programs, trial);
            let of_a_trial = trial.then(|| root.join(secret_use::TOOLS));
            let tools = of_a_trial
                .into_iter()
                .chain([programs.join(secret_use::TOOLS)]);
            let project_versions = versions::Work::new(&root, &programs);
            let limits = Arc::new(limits::Limits::open(&root, limits::program_in(tools)));
            let desk = Arc::new(Desk {
                limits,
                picture,
                tasks,
                tables,
                projects: projects.map(Mutex::new),
                launcher: Launcher { store, programs },
                trial,
                accounts: accounts::Accounts::default(),
                look: look::Now::new(appearance),
                keeps: kept::Keeps::new(keeps),
                changes: changes_in,
                quiet: quiet::Quiet::default(),
                loads: load::Loads::default(),
                secret_uses,
                went: Default::default(),
                other_models: Default::default(),
                model_places: model_places::ModelPlaces::with(turned_on),
                own_opencode: Default::default(),
                versions: Default::default(),
                ideas: desk_ideas::Ideas::new(&root),
                boards: board::Boards::new(&root),
                harness: desk_harness::Offers::new(&root),
                days,
                project_versions,
            });
            versions::settle(&desk);
            desk.secret_uses.has(&desk);
            records::follow(app.handle(), &desk);
            desk.days.work().listen(&desk);
            app.manage(Arc::clone(&desk));
            app.manage(closing::Closing::default());
            app.manage(files::Folders::default());
            // An older program shows only that it is older: nothing is asked for it.
            let place = newer::Place::of(trial, std::env::var_os(newer::PORT_VARIABLE).as_deref());
            let older = matches!(desk.projects, Err(DeskError::NewerDatabase));
            let newer = newer::Newer::open(&root, place.filter(|_| !older));
            let page = app.handle().clone();
            newer.ring(move || newer::tell(&page));
            app.manage(newer);
            app.manage(messages::notify(app.handle(), &desk, outlet()));
            if let Some(changes) = changes {
                let (app, desk) = (app.handle().clone(), Arc::clone(&desk));
                std::thread::spawn(move || picture::hear(&app, &desk, changes));
            }
            let page = app.handle().clone();
            desk.limits.ring(move || limits::tell(&page));
            desk.limits.write_down();
            let page = app.handle().clone();
            desk.other_models.ring(move || accounts::tell(&page));
            if let Some(told) = desk.picture.limits() {
                let desk = Arc::clone(&desk);
                std::thread::spawn(move || limits::hear(&desk, told));
            }
            app.handle().plugin(desk_overview_bridge::init(
                desk.picture.shown(),
                |app: &AppHandle, _| {
                    if let Some(window) = app.get_webview_window("main") {
                        corner::show(&window);
                    }
                },
            ))?;
            app.handle()
                .plugin(desk_changes_bridge::init(desk.changes.clone()))?;
            // Without it the page has no tasks to ask for, and says why. The tables too.
            if let Some(tasks) = desk.tasks.desk() {
                app.handle().plugin(desk_tasks_bridge::init(tasks))?;
            }
            if let Some(tables) = desk.tables.desk() {
                app.handle().plugin(desk_table_bridge::init(tables))?;
            }
            app.handle()
                .plugin(desk_secrets_bridge::init(secrets::desk(
                    &root,
                    Arc::clone(&desk),
                )))?;
            app.handle().plugin(desk_parcel_bridge::init(parcels::desk(
                app.handle(),
                &root,
                Arc::clone(&desk),
            )))?;
            secrets::lock_with_windows(app.handle().clone());
            // Before the three that start the sessions.
            if let Some(uses) = desk.secret_uses.desk() {
                app.handle().plugin(desk_secret_use_bridge::init(uses))?;
                secret_use::notify(app.handle(), &desk, outlet());
            }
            let links = trial.then(|| root.join(files::LINKS));
            let of_answers = links.clone();
            app.handle()
                .plugin(desk_files_bridge::init_with(move |what| {
                    files::open_outside(what, links.as_deref())
                }))?;
            let [
                of_talks,
                told,
                asked,
                model,
                chosen,
                of_look,
                texts,
                screens,
                pictures,
                of_claude,
                heard,
                starts,
                pays,
                sheets,
                works,
                works_too,
                counts,
                counts_too,
            ] = [(); 18].map(|()| Arc::clone(&desk));
            let conversations = desk_conversation::Setup::new(talks::me(), move |name| {
                talks::conversation(&of_talks, name)
            })
            .telling(move |app, one| {
                accounts::heard_of(&told, one);
                talks::heard_of(app, &told, one);
            })
            .doing(move |_, _, place, deed| talks::did(&works_too, place, deed))
            .counting(move |place, says| counts.days.work().says(place, says))
            .asking(move |app, _, place, heard| {
                let goes = accounts::lets_talk(&asked, place, heard);
                accounts::tell(app);
                goes
            })
            .choosing(
                move |_, _, place| talks::kept(&model, place),
                move |_, _, place, choice| talks::chosen(&chosen, place, choice),
            )
            .keeping(move |_, _, place| kept::talk(&texts, place))
            .around(around::around(&desk))
            .trusting(root.join(talks::FOLDERS))
            .letting_in(root.join(talks::UNTRIED))
            .opening(move |address| {
                files::open_link(address, of_answers.as_deref()).map_err(|e| e.to_string())
            });
            app.handle().plugin(conversations.build())?;
            let from_claude = trial.then(|| root.join(files::LINKS));
            let around_claude = around::around(&desk);
            let of_claude = desk_claude_talk::Setup::new(
                move |name| talks_of_claude::conversation(&of_claude, name),
                root.join(talks_of_claude::FOLDERS),
                move |address| {
                    files::open_link(address, from_claude.as_deref()).map_err(|e| e.to_string())
                },
            )
            .telling(move |app, one| talks_of_claude::heard_of(app, &heard, one))
            .doing(move |_, _, place, deed| talks_of_claude::did(&works, place, deed))
            .counting(move |place, says| counts_too.days.work().says(place, says))
            .asking(move |app, _, place| {
                let goes = accounts::lets_claude_talk(&starts, place);
                accounts::tell(app);
                goes
            })
            .paying(move |_, place| other_models::may_send(&pays, place))
            .keeping(move |_, _, place| kept::talk(&sheets, place))
            .around(move |place, variables| around_claude(place, &[], variables));
            app.handle().plugin(of_claude.build())?;
            let [of_opencode, heard, sheets, counts] = [(); 4].map(|()| Arc::clone(&desk));
            let from_opencode = trial.then(|| root.join(files::LINKS));
            let page = app.handle().clone();
            let opencode = desk_opencode_talk::Setup::new(
                move |name| talks_of_opencode::conversation(&page, &of_opencode, name),
                move |address| {
                    files::open_link(address, from_opencode.as_deref()).map_err(|e| e.to_string())
                },
            )
            .telling(move |app, one| talks_of_opencode::heard_of(app, &heard, one))
            .counting(move |place, says| counts.days.work().says(place, says))
            .keeping(move |_, _, place| kept::talk(&sheets, place));
            app.handle().plugin(opencode.build())?;
            let page = app.handle().clone();
            let around_terminals = around::around(&desk);
            app.handle().plugin(desk_terminal::init_around(
                move |name| {
                    let start = terminals::start(&desk, name);
                    accounts::tell(&page);
                    start
                },
                move |name| kept::terminal(&screens, name),
                move |name| kept::pictures(&pictures, name),
                around_terminals,
            ))?;

            // Made here and not in the settings file, so that WebView2 keeps its files in
            // the data folder too.
            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title(picture::TITLE)
                .inner_size(1280.0, 820.0)
                .min_inner_size(720.0, 520.0)
                .data_directory(root.join("webview"))
                .theme(look::theme(appearance))
                .initialization_script(look::told(appearance))
                .initialization_script(keys::told(&root))
                .visible(false)
                // Pasting with the right button reads the clipboard; without this WebView2
                // asks each time.
                .enable_clipboard_access()
                // Without this WebView2 writes what is typed in ordinary fields into a file
                // of its own, `Web Data`.
                .general_autofill_enabled(false)
                // F5 would load the page again. That ends every terminal and loses text that
                // is not saved.
                .browser_accelerator_keys(false)
                .on_navigation(own_page)
                .build()?;
            look::show_first(&window, &of_look)?;
            look::watch(&window, of_look);
            closing::watch(&window);
            picture::watch(&window);
            if let Some(call) = call {
                std::thread::spawn(move || {
                    while call.wait() {
                        corner::show(&window);
                    }
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            overview,
            limits::limits_of,
            limits::limits_of_all,
            limits::ask_limits,
            limits::read_limits_of,
            limits::let_limits_line,
            limits::let_limits_line_of,
            start_one,
            start_all,
            arrangement,
            add_project,
            change_project,
            remove_project,
            set_tabs,
            set_panels,
            set_favourites,
            set_group,
            rename_group,
            set_edge,
            missing_folders,
            look_for_program,
            known_version,
            network::network_stands,
            network::network_choose,
            accounts::windows_login_names,
            accounts::use_windows_login,
            here::programs_here,
            add_session,
            rename_session,
            set_way,
            change_account,
            keep_conversation,
            set_lead,
            choose_session,
            close_session,
            reopen_session,
            remove_session,
            plan_session,
            project_sessions,
            forget_conversation,
            check_terminal,
            secret_use::ask_server_keys,
            secret_use::told_at_start,
            secret_use::forget_server_keys,
            accounts::check_account,
            accounts::confirm_account,
            accounts::seen_accounts,
            accounts::accounts,
            accounts::forget_account,
            accounts::visit_ended,
            accounts::add_account,
            accounts::rename_account,
            accounts::take_off_account,
            accounts::put_back_account,
            model_places::model_places,
            model_places::kept_models,
            model_places::refresh_place,
            model_places::model_by_name,
            own_opencode::own_opencode,
            own_opencode::fetch_own_opencode,
            own_opencode::stop_own_opencode,
            own_opencode::remove_own_opencode,
            places::connect_place,
            places::remove_place,
            places::choose_place_model,
            places::last_model,
            places::places_turned_on,
            other_models::services,
            other_models::other_model_of,
            other_models::pay_for_start,
            other_models::started_with_windows,
            other_models::who_answers,
            answer::answer_here,
            other_models::change_other_account,
            files::open_files,
            files::keep_open_files,
            files::count_drafts,
            files::open_address,
            kept::set_keep_texts,
            kept::forget_kept,
            kept::has_text,
            kept::keep_left,
            harness::harness_asks,
            harness::harness_look,
            harness::harness_text,
            harness::harness_write,
            harness::harness_back,
            harness::harness_answer,
            harness::harness_copy,
            ideas::kept_ideas,
            ideas::add_idea,
            ideas::ideas_to_file,
            ideas::keep_idea_draft,
            ideas::ideas_in_file,
            ideas::choose_ideas_file,
            ideas::keep_ideas_in,
            ideas::keep_ideas_here,
            ideas::rewrite_idea,
            ideas::give_idea_to,
            ideas::remove_idea,
            ideas::remove_idea_from_file,
            ideas::put_ideas_aside,
            day::day_of,
            day::git_of_day,
            day::leave_day,
            day::record_days,
            day::erase_days,
            costs::project_costs,
            costs::erase_costs,
            costs::count_costs,
            versions::versions_of,
            versions::count_versions,
            versions::keep_version,
            versions::left_of_version,
            versions::compare_version,
            versions::file_of_version,
            versions::go_back_to_version,
            versions::stop_version,
            versions::remove_version,
            versions::leave_version,
            copies::copies_choice,
            copies::choose_copies,
            copies::give_copy,
            copies::copies_of,
            copies::size_of_copy,
            copies::compare_copy,
            copies::file_of_copy,
            copies::take_from_copy,
            copies::gather_in_copy,
            copies::untaken_of_copy,
            copies::remove_copy,
            copies::forget_copy,
            missed::visit_project,
            missed::files_missed,
            missed::last_work,
            missed::keep_last_work,
            records::records,
            records::record_asked,
            records::record_over,
            board::boards,
            board::turn_board,
            board::board,
            board::open_from_board,
            change_notes::change_notes,
            change_notes::keep_change_notes,
            change_notes::put_change_notes_aside,
            keys::keep_keys,
            keys::put_keys_aside,
            newer::newer_stands,
            newer::newer_choose,
            newer::newer_choose_npm,
            newer::newer_check,
            newer::newer_hide,
            newer::newer_open,
            messages::messages,
            messages::keep_messages,
            messages::keep_waiting_messages,
            messages::put_messages_aside,
            messages::keep_hour_messages,
            messages::message_beat,
            messages::message_belongs,
            messages::message_stays,
            corner::hide_window,
            closing::say_live,
            closing::closing_heard,
            closing::close_now,
            picture::say_front,
            picture::session_ended,
            picture::say_processes,
            living::talk_processes,
            load::load_now,
            load::second_programs,
            load::may_stop,
            look::set_appearance,
            tasks::tasks_standing,
            tasks::count_tasks,
            tasks::session_rests,
            tasks::session_stopped,
            tables::tables_ready,
            tables::table_page,
            tables::keep_table_page
        ])
        .run(tauri::generate_context!())
        .expect("the program could not start");
}
