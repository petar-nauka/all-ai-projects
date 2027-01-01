//! A conversation with OpenCode and a paid model: what it is opened with, and how it stands in the
//! words of the marks. The page names a session; the program, the folder, the model and the key come
//! from here. OpenCode never has the key: it is in the relay, which is in this program.

use crate::talks::{only_shown, to_open};
use crate::terminals::{Wanted, wanted};
use crate::{Desk, accounts, other_models};
use desk_claude_state::{End, For, State};
use desk_core::other_model::Bounds;
use desk_core::profile::Client;
use desk_core::sessions::prepare;
use desk_core::start::{Conversation, Way};
use desk_opencode_talk::{LastTurn, Let, Model, Patience, Price, Server, To, Told, Turn, What};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tauri::AppHandle;

/// In the data: the conversations of OpenCode itself, for all projects, and its settings while it runs.
pub const DATA: &str = "opencode";
/// The only program that a conversation may start when the window has data of its own.
const STAND_IN: &str = "desk-opencode-play.exe";
/// And the port of this computer where its made-up model answers. Without it nothing starts then.
pub const PORT_VARIABLE: &str = "PROJECT_DESK_MODEL_PORT";
/// On a busy computer a start took 20 seconds here.
const START: Duration = Duration::from_secs(60);
/// For the next piece of an answer, and for the whole of it.
const ANSWER: Patience = Patience {
    step: Duration::from_secs(3 * 60),
    all: Duration::from_secs(30 * 60),
};

/// What the closures of a conversation do with the window.
type Lets = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// Nothing for a name that is no session, for one of another program, and for one that may not start;
/// the page has the reason from `plan_session`.
pub fn conversation(app: &AppHandle, desk: &Arc<Desk>, name: &str) -> Option<What> {
    let (asked, page) = (Arc::clone(desk), app.clone());
    let lets = move |place: &str| {
        let key = accounts::lets_opencode_talk(&asked, place);
        accounts::tell(&page);
        key
    };
    let port = std::env::var(PORT_VARIABLE).ok();
    let port = port.and_then(|port| port.parse().ok());
    opened(
        desk,
        name,
        &crate::path(),
        crate::network::parent(),
        port,
        Arc::new(lets),
    )
}

fn opened(
    desk: &Arc<Desk>,
    name: &str,
    path: &OsStr,
    parent: impl IntoIterator<Item = (OsString, OsString)>,
    port: Option<u16>,
    lets: Lets,
) -> Option<What> {
    let Wanted::Session(id) = wanted(name)? else {
        return None;
    };
    let (what, may) = to_open(desk, id)?;
    if what.way != Way::Conversation || what.profile.client != Client::OpenCode {
        return None;
    }
    let bounds = what.profile.other.as_ref()?.bounds().ok()?;
    let earlier = match &what.conversation {
        Conversation::Return(id) => Some(id.clone()),
        _ => None,
    };
    let data = desk.launcher.store.root.join(DATA);
    let (program, project, variables, conversation) =
        match may.and_then(|()| prepare(&desk.launcher.store, &what, path, parent)) {
            Ok(start) => {
                std::fs::create_dir_all(&data).ok()?;
                (
                    start.program,
                    start.folder,
                    start.variables,
                    start.conversation,
                )
            }
            // An empty path starts nothing: the panel shows what was kept, and asks here again.
            Err(why) => {
                desk.other_models.forgets(id);
                if !only_shown(&what, &why) {
                    return None;
                }
                (PathBuf::new(), what.folder, vec![], earlier)
            }
        };
    let (program, to) = if desk.trial {
        let stands = port.map(|_| stand_in(&program)).unwrap_or_default();
        (stands, To::Here(port.unwrap_or_default()))
    } else {
        (program, To::Web("ollama.com"))
    };
    let (of_key, of_message, place) = (Arc::clone(desk), Arc::clone(desk), name.to_owned());
    let same = place.clone();
    let (loads, counted) = (desk.loads.clone(), place.clone());
    Some(What {
        program,
        project,
        data,
        variables,
        to,
        model: model(&bounds),
        service: bounds.service.name.into(),
        priced: bounds.service.read_on.into(),
        key: Arc::new(move || {
            // From before the question, so that no project file comes in between.
            let until_over = Box::new(of_key.quiet.runs(&place));
            let key = lets(&place)?;
            Some(Let { key, until_over })
        }),
        // Not all of `around`: that puts the key of the account into the variables, and OpenCode has none.
        begun: Some(Arc::new(move |first, load| {
            Box::new(loads.begins(counted.clone(), first, load))
        })),
        may_send: Arc::new(move || other_models::may_send(&of_message, &same)),
        answer: ANSWER,
        patience: START,
        conversation,
    })
}

fn model(bounds: &Bounds) -> Model {
    Model {
        id: bounds.model.name.into(),
        price: Price {
            input: bounds.model.input,
            output: bounds.model.output,
        },
        context: bounds.context,
        output: bounds.answer,
    }
}

/// In place of what was found, whatever that is. Without it nothing, as when OpenCode is not on this
/// computer.
fn stand_in(found: &Path) -> PathBuf {
    let one = found.with_file_name(STAND_IN);
    if one.is_file() { one } else { PathBuf::new() }
}

/// Every change of a conversation: for its account and its mark. It takes no tasks yet.
pub fn heard_of(app: &AppHandle, desk: &Desk, told: &Told) {
    let Some(Wanted::Session(session)) = wanted(&told.place) else {
        return;
    };
    accounts::heard_of_opencode(desk, told);
    let waits = told.now.as_ref().is_some_and(|now| now.waiting > 0);
    let asks = waits.then(|| desk_opencode_talk::asks(app, &told.window, &told.place));
    let state = state(told);
    if matches!(state, State::Works | State::Waits { .. }) {
        desk.loads.works(&told.place);
    }
    desk.picture.claude_talk(session, state, asks.flatten());
}

/// The one mark of the session.
fn state(told: &Told) -> State {
    let Some(now) = &told.now else {
        return State::Ended { why: None };
    };
    if now.waiting > 0 {
        return State::Waits {
            what: For::Permission { tool: None },
            more: now.waiting - 1,
        };
    }
    let failed = |why: &str| State::Failed { why: why.into() };
    match now.server {
        Server::Starting => return State::NotKnown,
        Server::Failed => return failed(told.why.unwrap_or("unknown")),
        Server::Ended { asked: true, .. } => return State::Ended { why: None },
        Server::Ended { .. } => return failed(FELL),
        Server::Alive => {}
    }
    match (now.turn, now.last) {
        (Some(Turn::Works | Turn::Stops), _) => State::Works,
        // A helper or a command that stayed can still ask the model, and each time is paid.
        (None, _) if now.after_turn => State::Works,
        (Some(Turn::Asked), _) | (None, None) => State::Ready,
        (None, Some(LastTurn::Done)) => over(End::Done),
        (None, Some(LastTurn::Interrupted)) => over(End::Interrupted),
        (None, Some(LastTurn::Failed)) => failed(told.why.unwrap_or("unknown")),
        (None, Some(LastTurn::Lost)) => failed(FELL),
    }
}

fn over(how: End) -> State {
    State::Over { how, background: 0 }
}

/// The marks know it by the words "OpenCode спря неочаквано".
const FELL: &str = "opencode_ended";
