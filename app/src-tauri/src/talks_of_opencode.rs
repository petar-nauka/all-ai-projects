//! A conversation with OpenCode and a paid model: what it is opened with, and how it stands in the
//! words of the marks. The page names a session; the program, the folder, the model and the key come
//! from here. OpenCode never has the key: it is in the relay, which is in this program.

use crate::talks::{only_shown, to_open};
use crate::terminals::{Wanted, wanted};
use crate::{Desk, accounts, answer, model_places, other_models};
use desk_claude_state::{End, For, State};
use desk_core::other_model::OtherModel;
use desk_core::profile::{Client, Provider};
use desk_core::sessions::prepare;
use desk_core::start::{Conversation, Way};
use desk_models::{OLLAMA_CLOUD_ID, OLLAMA_HERE_ID, Place, Price as Said};
use desk_opencode_talk::{
    After, Begins, Goal, LastTurn, Let, Model, Patience, Price, Server, Service, Told, Turn, What,
};
use serde_json::{Value, json};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tauri::AppHandle;

/// In the data: the conversations of OpenCode itself, for all projects, and its settings while it runs.
pub const DATA: &str = "opencode";
/// The only program that a conversation may start when the window has data of its own, and that only when
/// its place has a port of this computer: `desk_models::Servers::PORTS`.
const STAND_IN: &str = "desk-opencode-play.exe";
/// Searches in place of the ripgrep of OpenCode, which would print `.env`. Beside the other small programs.
const SEARCHES: &str = "desk-opencode-search.exe";
/// On a busy computer a start took 20 seconds here.
const START: Duration = Duration::from_secs(60);
/// For the next piece of an answer, and for the whole of it.
const ANSWER: Patience = Patience {
    step: Duration::from_secs(3 * 60),
    all: Duration::from_secs(30 * 60),
};

/// What the closures of a conversation do with the window.
type Lets = Arc<dyn Fn(&str) -> Option<other_models::OfStart> + Send + Sync>;

/// Nothing for a name that is no session, for one of another program, and for one that may not start;
/// the page has the reason from `plan_session`.
pub fn conversation(app: &AppHandle, desk: &Arc<Desk>, name: &str) -> Option<What> {
    let (asked, page) = (Arc::clone(desk), app.clone());
    let lets = move |place: &str| {
        let key = accounts::lets_opencode_talk(&asked, place);
        accounts::tell(&page);
        key
    };
    opened(
        desk,
        name,
        &crate::own_opencode::path(desk, Client::OpenCode),
        crate::network::parent(),
        Arc::new(lets),
    )
}

fn opened(
    desk: &Arc<Desk>,
    name: &str,
    path: &OsStr,
    parent: impl IntoIterator<Item = (OsString, OsString)>,
    lets: Lets,
) -> Option<What> {
    let Wanted::Session(session) = wanted(name)? else {
        return None;
    };
    let (what, may) = to_open(desk, session)?;
    if what.way != Way::Conversation || what.profile.client != Client::OpenCode {
        return None;
    }
    let other = what.profile.other.clone()?;
    let Provider::Other(service) = &what.profile.provider else {
        return None;
    };
    let id = other.place()?.to_owned();
    // From the account alone: no file and no call says where the key goes.
    let at = model_places::known(desk, &id).ok()?;
    let (to, here) = (goal(desk, &at)?, id == OLLAMA_HERE_ID);
    let earlier = match &what.conversation {
        Conversation::Return(id) => Some(id.clone()),
        _ => None,
    };
    let data = desk.launcher.store.root.join(DATA);
    let told = model_places::told_or_kept(desk, &id, &other.model);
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
                desk.other_models.forgets(session);
                if !only_shown(&what, &why) {
                    return None;
                }
                (PathBuf::new(), what.folder, vec![], earlier)
            }
        };
    let program = if !desk.trial {
        program
    } else if model_places::servers(desk).reaches(&at) {
        stand_in(&program)
    } else {
        PathBuf::new()
    };
    let (model, priced) = model(&other, told, here);
    let (of_key, of_message, place) = (Arc::clone(desk), Arc::clone(desk), name.to_owned());
    let same = place.clone();
    let (of_start, counted) = (Arc::clone(desk), place.clone());
    Some(What {
        program,
        project,
        data,
        variables,
        to: service_of(service, &id, to, model.price),
        here,
        key: {
            let name = other.model.clone();
            Arc::new(move || {
                // From before the question, so that no project file comes in between.
                let until_over = Box::new(of_key.quiet.runs(&place));
                // Ollama on this computer also has models that answer in the cloud, and a name can have become
                // one of them since it was chosen.
                if here && !model_places::runs_here(&of_key, &name).unwrap_or(false) {
                    return None;
                }
                let key = lets(&place)?.key;
                Some(Let { key, until_over })
            })
        },
        model,
        servers: Default::default(),
        priced,
        // Not all of `around`: that puts the key of the account into the variables, and OpenCode has none.
        before: Some(Arc::new(move |variables, skips| {
            let (desk, place) = (&of_start, counted.clone());
            let uses = desk.secret_uses.before(desk, &place, &[], variables);
            let told = desk
                .secret_uses
                .told_when(desk, session, uses.is_some(), skips);
            let asks_itself = desk.secret_uses.asks_itself(uses.as_ref(), variables);
            let loads = desk.loads.clone();
            let after: After = Box::new(move |first, holds, load| {
                let counted = loads.begins(place, first, load);
                Box::new((uses.and_then(|one| one.begins(first, holds)), counted))
            });
            Begins {
                told: told.unwrap_or_default(),
                asks_itself,
                after,
            }
        })),
        search: search(),
        may_send: Arc::new(move || other_models::may_send(&of_message, &same)),
        answer: ANSWER,
        patience: START,
        conversation,
    })
}

/// In a build it stands beside the program. One that is not there is told by OpenCode's part.
pub fn search() -> Option<PathBuf> {
    let programs = std::env::current_exe().ok()?.parent()?.to_owned();
    let places = [programs.join(crate::secret_use::TOOLS), programs];
    let at = places.each_ref().map(|place| place.join(SEARCHES));
    let found = at.iter().find(|path| path.is_file());
    found.or(at.first()).cloned()
}

/// Where the messages go, as the relay has it. Nothing for an address that a trial may not reach.
fn goal(desk: &Desk, at: &Place) -> Option<Goal> {
    Some(match model_places::servers(desk).goal(at)? {
        desk_models::Goal::Known(server, path) => Goal::Known(server, path),
        desk_models::Goal::Written(address) => Goal::Written(address),
    })
}

/// What is peculiar to a place, for the relay.
fn service_of(name: &str, id: &str, goal: Goal, price: Option<Price>) -> Service {
    let ollama = [OLLAMA_CLOUD_ID, OLLAMA_HERE_ID].contains(&id);
    Service {
        // Both names for the most of an answer were tried with Ollama alone.
        both_limits: ollama,
        also: if id == "openrouter" {
            vec![("provider", of_openrouter(price))]
        } else {
            vec![]
        },
        ..Service::new(name, goal)
    }
}

/// OpenRouter chooses who answers. Nobody who keeps the text to learn from it, and nobody dearer than the
/// price that he has seen: https://openrouter.ai/docs/guides/routing/provider-selection.
fn of_openrouter(price: Option<Price>) -> Value {
    let mut only = json!({ "data_collection": "deny" });
    if let Some(price) = price {
        // In dollars for a million tokens.
        let dollars = |thousandths: u32| f64::from(thousandths) / 1000.0;
        only["max_price"] = json!({
            "prompt": dollars(price.input),
            "completion": dollars(price.output),
        });
    }
    only
}

/// The model with its price and its lengths, by what the place has said, and the day of the price when the
/// place does not say it itself. Of two prices the higher one.
fn model(other: &OtherModel, told: Option<model_places::Told>, here: bool) -> (Model, String) {
    let (known, said) = (other.known(), told.as_ref().map(|told| &told.model));
    let price = match said.map(|model| model.price) {
        _ if here => Some((0, 0)),
        Some(Said::Known {
            input_most,
            output_most,
            ..
        }) => Some((input_most, output_most)),
        Some(Said::Free) => Some((0, 0)),
        Some(Said::Unknown) => None,
        None => known.map(|one| (one.input, one.output)),
    };
    let day = match &told {
        Some(told) => told.priced.clone().unwrap_or_default(),
        None => known
            .map_or("", |_| other.check().map_or("", |s| s.read_on))
            .into(),
    };
    // On this computer what Ollama gives counts, and not what the model could take.
    let context = said.and_then(|model| model.context_here.or(model.context));
    let (context, output) = other.bounds(context, said.and_then(|model| model.answer));
    let model = Model {
        id: other.model.clone(),
        price: price.map(|(input, output)| Price { input, output }),
        context,
        output,
    };
    (model, day)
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
    let glance = waits.then(|| desk_opencode_talk::glance(app, &told.window, &told.place));
    answer::show(desk, &told.place, "OpenCode", glance.flatten().as_ref());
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_places::Told as Heard;
    use desk_models::{Fits, Model as Listed, Tools};

    fn told(price: Said, context: Option<u32>, context_here: Option<u32>) -> Heard {
        Heard {
            model: Listed {
                name: "a/model".into(),
                title: None,
                context,
                context_here,
                answer: None,
                tools: Tools::Yes,
                price,
                cache_write: None,
                other_charges: false,
                stores_nothing: false,
                fits: Fits::Yes,
            },
            priced: None,
        }
    }

    fn known(input: u32, output: u32) -> Said {
        Said::Known {
            input,
            output,
            input_most: input * 2,
            output_most: output * 3,
        }
    }

    fn price(input: u32, output: u32) -> Option<Price> {
        Some(Price { input, output })
    }

    #[test]
    fn the_price_is_the_highest_that_the_place_said_and_never_a_guess() {
        let router = OtherModel::at("openrouter", None, "a/model").unwrap();
        let of = |told| model(&router, told, false).0.price;
        assert_eq!(
            of(Some(told(known(300, 900), None, None))),
            price(600, 2700)
        );
        assert_eq!(of(Some(told(Said::Free, None, None))), price(0, 0));
        assert_eq!(of(Some(told(Said::Unknown, None, None))), None);
        assert_eq!(of(None), None);
        // Of Ollama a few were read by hand, with the day on which that was.
        let cloud = OtherModel::at("ollama-cloud", None, "glm-5.3-flash").unwrap();
        let (one, day) = model(&cloud, None, false);
        assert_eq!(one.price, price(150, 500));
        assert!(!day.is_empty());
        // What the place says now counts more, also when it says nothing of the price.
        let now = model(&cloud, Some(told(Said::Unknown, None, None)), false).0;
        assert_eq!(now.price, None);
    }

    #[test]
    fn on_this_computer_it_is_free_and_as_long_as_ollama_gives_it() {
        let here = OtherModel::at("ollama-here", None, "a/model").unwrap();
        let said = told(Said::Unknown, Some(131_072), Some(65_536));
        let (one, day) = model(&here, Some(said), true);
        assert_eq!((one.price, one.context), (price(0, 0), 65_536));
        assert!(one.output <= one.context / 2 && day.is_empty());
    }

    #[test]
    fn only_openrouter_is_told_whom_it_may_ask_and_for_how_much() {
        let goal = || {
            Goal::Known(
                desk_opencode_talk::To::Here(1),
                "/v1/chat/completions".into(),
            )
        };
        let to = |id, price| service_of("Name", id, goal(), price);
        let router = to("openrouter", price(150, 2500));
        assert_eq!(
            router.also,
            [(
                "provider",
                json!({
                    "data_collection": "deny",
                    "max_price": { "prompt": 0.15, "completion": 2.5 },
                })
            )]
        );
        // Without a known price nothing is made up, and the text is still not for learning.
        let unknown = to("openrouter", None);
        assert_eq!(
            unknown.also,
            [("provider", json!({ "data_collection": "deny" }))]
        );
        for id in ["ollama-cloud", "ollama-here", "huggingface", "other-1"] {
            assert!(to(id, price(1, 1)).also.is_empty(), "{id}");
        }
        assert!(to("ollama-cloud", None).both_limits && !router.both_limits);
    }
}
