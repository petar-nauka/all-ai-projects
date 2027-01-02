//! A place with models is connected, taken away, and chosen for a session: what of it is an account. How a
//! place is asked is in `model_places.rs`, and which accounts it has in `desk_core::account_list`.
//!
//! What is connected is on in every project. His words of 1 January 2027: „Щом съм го сложил значи го искам“.

use crate::accounts::{Listed, change_list, forget_seen, rests};
use crate::model_places::{self, Fresh, LISTS, Ours, Why};
use crate::{Answered, Desk, text};
use desk_core::error::DeskError;
use desk_core::other_model::{NO_KEY, OtherModel};
use desk_core::profile::Client;
use desk_core::sessions::Sessions;
use desk_core::start::Way;
use desk_models::{
    Fits, List, NotTyped, OLLAMA_CLOUD_ID, OLLAMA_HERE_ID, PLATFORMS, Trouble, Typed,
};
use serde::Serialize;
use std::path::Path;
use std::sync::{Arc, PoisonError};
use tauri::State;

/// He writes the address of a new platform, and its number is chosen here.
const NEW: &str = "other";
const OTHER: &str = "other-";
/// Cheap, and it can do all that a session wants.
const FIRST_OF_OLLAMA: &str = "glm-5.3-flash";

/// Of a place that he has just connected. The key is not here.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Connection {
    /// Another one than was asked when the number of a written address was not free.
    place: String,
    /// Nothing for a place that wants no key.
    key_id: Option<i64>,
    /// As „Тайни“ calls it.
    key_name: Option<String>,
    /// The name of the key that the place had before, when it is another one: that one stays in „Тайни“.
    had_key: Option<String>,
    /// `false`: nothing was learned of the key.
    sure: bool,
    listed: Listed,
    #[serde(flatten)]
    fresh: Fresh,
}

/// Which place is meant, and its address when he wrote it. An account is of one address: the same address
/// is the same place, and another one gets a number of its own, whatever number was asked.
fn meant(desk: &Desk, place: &str, address: Option<&str>) -> Result<(String, Option<String>), Why> {
    let Some(address) = address.filter(|_| place == NEW || place.starts_with(OTHER)) else {
        return Ok((place.into(), address.map(String::from)));
    };
    let typed = Typed::of(address).map_err(|why| match why {
        NotTyped::Bad => Ours::BadAddress,
        NotTyped::Ready(id) => Ours::HasItsCard(id),
    })?;
    let profiles = desk.profiles().map_err(|_| Ours::DataShut)?;
    let his: Vec<_> = profiles
        .iter()
        .filter_map(|one| {
            let other = one.other.as_ref()?;
            Some((other.place()?, other.address()?))
        })
        .collect();
    let same = |one: &str| Typed::of(one).is_ok_and(|one| one == typed);
    let id = if let Some((id, _)) = his.iter().find(|(_, one)| same(one)) {
        (*id).to_owned()
    } else if place == NEW || his.iter().any(|(id, _)| *id == place) {
        let numbers = his
            .iter()
            .filter_map(|(id, _)| id.strip_prefix(OTHER)?.parse().ok());
        let last: u32 = numbers.max().unwrap_or_default();
        format!("{OTHER}{}", last.saturating_add(1))
    } else {
        place.into()
    };
    Ok((id, Some(typed.text().into())))
}

/// A key that „Тайни“ has for another place goes only there.
fn is_of_another(desk: &Desk, place: &str, number: i64) -> Result<bool, Why> {
    let profiles = desk.profiles().map_err(|_| Ours::DataShut)?;
    let mut with = profiles
        .iter()
        .filter_map(|one| one.other.as_ref())
        .filter(|other| other.key == number);
    Ok(number != NO_KEY && with.any(|other| other.place() != Some(place)))
}

/// The one that the account begins with. Each session has its own.
fn first_model(place: &str, list: Option<&List>) -> String {
    if place == OLLAMA_CLOUD_ID {
        return FIRST_OF_OLLAMA.into();
    }
    let all = list.map_or(&[][..], |list| &list.models);
    let works = |fits: Fits| !matches!(fits, Fits::NoTools | Fits::ShortContext);
    let first = all.iter().find(|one| works(one.fits)).or(all.first());
    first.map_or_else(|| "unknown".into(), |one| one.name.clone())
}

/// As the account is called when the program makes it.
fn name_of(place: &str, address: Option<&str>, typed: Option<&str>) -> String {
    if place == OLLAMA_CLOUD_ID {
        return "Ollama".into();
    }
    if place == OLLAMA_HERE_ID {
        return desk_words::text("Ollama на този компютър", "Ollama on this computer").into();
    }
    if let Some(one) = PLATFORMS.iter().find(|one| one.id == place) {
        return one.name.into();
    }
    let typed = typed.map(str::trim).filter(|name| !name.is_empty());
    let host = || Some(Typed::of(address?).ok()?.host().to_owned());
    typed
        .map(String::from)
        .or_else(host)
        .unwrap_or_else(|| place.into())
}

struct Given<'a> {
    address: Option<&'a str>,
    name: Option<&'a str>,
    /// Pasted now.
    key: Option<&'a str>,
    /// Or one that „Тайни“ has already.
    number: Option<i64>,
}

fn connect(desk: &Desk, place: &str, given: &Given<'_>) -> Result<Connection, Why> {
    let (id, address) = meant(desk, place, given.address)?;
    let address = address.as_deref();
    let there = desk
        .database()
        .and_then(|projects| projects.of_place(&id))
        .map_err(|_| Ours::DataShut)?;
    let before = there.iter().filter(|one| one.off_since.is_none());
    let before = before
        .filter_map(|one| one.other.as_ref())
        .find(|o| o.key != NO_KEY);
    let own_address = there
        .iter()
        .find_map(|one| one.other.as_ref()?.address().map(String::from));
    let needs_none = wants_none(&id, address.or(own_address.as_deref()));
    // The page sends the field as it is, also when it was left empty.
    let pasted = given.key.filter(|key| !key.trim().is_empty());
    if needs_none && (pasted.is_some() || given.number.is_some()) {
        return Err(Ours::NoKeyHere.into());
    }
    let with = match (pasted, given.number) {
        (Some(key), _) => Some(model_places::paste(desk, &id, address, given.name, key)?),
        (None, Some(number)) => {
            if is_of_another(desk, &id, number)? {
                return Err(Trouble::KeyOfAnother.into());
            }
            Some(model_places::use_kept(desk, &id, address, number)?)
        }
        (None, None) => None,
    };
    let fresh = match &with {
        Some(with) => with.fresh.clone(),
        None if needs_none => model_places::ask(desk, &id, address)?,
        None => return Err(Trouble::NeedsKey.into()),
    };
    let begins = first_model(&id, fresh.list.as_ref());
    let other = OtherModel::at(&id, address.or(own_address.as_deref()), &begins);
    let other = OtherModel {
        key: with.as_ref().map_or(NO_KEY, |with| with.key_id),
        key_since: with.as_ref().map_or(0, |with| with.key_since),
        ..other.ok_or(Ours::NoPlace)?
    };
    let name = name_of(&id, address, given.name);
    let store = &desk.launcher.store;
    let listed = change_list(desk, |p| p.connect_place(store, &name, &other)).map_err(|_| {
        // What he is told did not work has left no key behind.
        if let Some(with) = with.as_ref().filter(|with| with.new) {
            let _ = model_places::secrets(desk).remove(with.key_id);
        }
        Ours::DataShut
    })?;
    let had = before.filter(|was| was.key != other.key);
    let had_key = had.and_then(|was| {
        let all = model_places::secrets(desk).list().ok()?;
        Some(all.into_iter().find(|one| one.number == was.key)?.name)
    });
    Ok(Connection {
        place: id,
        key_id: with.as_ref().map(|with| with.key_id),
        key_name: with.as_ref().map(|with| with.key_name.clone()),
        had_key,
        sure: with.as_ref().is_none_or(|with| with.sure),
        listed,
        fresh,
    })
}

/// Only what is on this computer.
fn wants_none(place: &str, address: Option<&str>) -> bool {
    let typed = address.and_then(|address| Typed::of(address).ok());
    place == OLLAMA_HERE_ID || typed.is_some_and(|typed| !typed.takes_key())
}

/// „Махни от всички“. Not while a session of it works. Its key stays in „Тайни“, and its accounts stay
/// off the list: what was said with them is there.
fn remove(desk: &Desk, place: &str) -> Answered<Listed> {
    let store = &desk.launcher.store;
    change_list(desk, |projects| {
        let mut there = projects.of_place(place)?;
        if there.is_empty() && place == OLLAMA_HERE_ID {
            // It was there without an account until now. So that it is known that he does not want it.
            let here = OtherModel::at(place, None, "unknown").ok_or(DeskError::UnknownService)?;
            projects.connect_place(store, &name_of(place, None, None), &here)?;
            there = projects.of_place(place)?;
        }
        for one in &there {
            rests(desk, projects, &one.id)?;
        }
        projects.remove_place(place)?;
        Ok(there.first().map(|one| one.id.clone()).unwrap_or_default())
    })
}

/// A model for a session, with what the page shows after it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Choice {
    listed: Listed,
    sessions: Sessions,
}

/// His choice from the list „Друг модел“. Nothing starts by it.
fn choose(
    desk: &Desk,
    session: i64,
    place: &str,
    model: &str,
    client: Client,
) -> Result<Choice, String> {
    if desk.accounts.talks(session) || desk.picture.runs(session) {
        return Err(text(DeskError::AlreadyStarted));
    }
    // What the place says of the model. Nothing for one that he typed.
    let said = model_places::told_or_kept(desk, place, model).map(|told| told.model.fits);
    match said {
        Some(Fits::NoTools) => return Err(text(DeskError::ModelWithoutTools)),
        Some(Fits::ShortContext | Fits::SetShort) => return Err(text(DeskError::ModelTooShort)),
        _ => {}
    }
    let address = match model_places::known(desk, place) {
        Ok(desk_models::Place::Other(typed)) => Some(typed.text().to_owned()),
        Ok(_) => None,
        Err(_) => return Err(text(DeskError::UnknownService)),
    };
    let other = OtherModel::at(place, address.as_deref(), model)
        .and_then(|other| match client {
            Client::OpenCode => Some(other),
            Client::ClaudeCode => other.in_claude(),
            Client::Codex => None,
        })
        .ok_or_else(|| text(DeskError::UnknownService))?;
    let store = &desk.launcher.store;
    let name = name_of(place, address.as_deref(), None);
    let mut sessions = None;
    let listed = change_list(desk, |projects| {
        let account = projects.account_of_place(store, &name, &other)?;
        let way = match account.client {
            Client::OpenCode => Way::Conversation,
            Client::ClaudeCode | Client::Codex => Way::Terminal,
        };
        sessions = Some(projects.choose_other(session, &account.id, model, way)?);
        Ok(account.id)
    })?;
    forget_seen(desk, session);
    let sessions = sessions.ok_or_else(|| text(DeskError::UnknownSession))?;
    Ok(Choice { listed, sessions })
}

/// The model that stands chosen when he opens the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Last {
    place: String,
    model: String,
}

/// The one that was used last in this project, else anywhere, else the first of Ollama in the cloud. Only
/// of a place that is on in this project.
fn last(desk: &Desk, project: i64) -> Option<Last> {
    let projects = desk.database().ok()?;
    let allowed = projects.allowed(project).ok()?;
    let is_on = |id: &str| allowed.iter().any(|one| one == id);
    let used = projects.models_used(project).ok()?;
    let used = used.into_iter().find_map(|(account, model)| {
        let profile = projects.profile(&account).ok()?;
        // Its tick stays when the place is taken away from all.
        let works = profile.off_since.is_none() && is_on(&account);
        let other = profile.other.filter(|_| works)?;
        let place = other.place()?.to_owned();
        Some(Last { place, model })
    });
    used.or_else(|| {
        let there = projects.of_place(OLLAMA_CLOUD_ID).ok()?;
        let on = there
            .iter()
            .any(|one| one.off_since.is_none() && is_on(&one.id));
        on.then(|| Last {
            place: OLLAMA_CLOUD_ID.into(),
            model: FIRST_OF_OLLAMA.into(),
        })
    })
}

#[tauri::command(async)]
pub fn connect_place(
    desk: State<'_, Arc<Desk>>,
    place: String,
    address: Option<String>,
    name: Option<String>,
    key: Option<String>,
    key_id: Option<i64>,
) -> Result<Connection, Why> {
    let given = Given {
        address: address.as_deref(),
        name: name.as_deref(),
        key: key.as_deref(),
        number: key_id,
    };
    connect(&desk, &place, &given)
}

#[tauri::command(async)]
pub fn remove_place(desk: State<'_, Arc<Desk>>, place: String) -> Answered<Listed> {
    remove(&desk, &place)
}

#[tauri::command(async)]
pub fn choose_place_model(
    desk: State<'_, Arc<Desk>>,
    id: i64,
    place: String,
    model: String,
    client: Client,
) -> Answered<Choice> {
    choose(&desk, id, &place, &model, client)
}

#[tauri::command(async)]
pub fn last_model(desk: State<'_, Arc<Desk>>, project: i64) -> Option<Last> {
    last(&desk, project)
}

/// Beside the kept lists: what an update turned on, as long as he has not read it.
const TURNED_ON: &str = "turned-on.json";

/// What was turned on now, with what he has not read from before. It happens once, so it is kept: he can
/// close the program before he has come to the page.
pub fn until_read(root: &Path, now: Vec<String>) -> Vec<String> {
    let folder = root.join(LISTS);
    let file = folder.join(TURNED_ON);
    let before = std::fs::read(&file).ok();
    let before = before.and_then(|text| serde_json::from_slice::<Vec<String>>(&text).ok());
    let mut all = before.unwrap_or_default();
    if now.is_empty() {
        return all;
    }
    all.extend(now);
    // Without it the line is there until the program is closed.
    if let (Ok(()), Ok(text)) = (std::fs::create_dir_all(&folder), serde_json::to_vec(&all)) {
        let _ = std::fs::write(&file, text);
    }
    all
}

/// What an update turned on in every project, for one line: the names of the accounts, until he has read it.
#[tauri::command(async)]
pub fn places_turned_on(desk: State<'_, Arc<Desk>>, read: bool) -> Vec<String> {
    let mut all = desk
        .model_places
        .turned_on
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if read {
        let folder = desk.launcher.store.root.join(LISTS);
        let _ = std::fs::remove_file(folder.join(TURNED_ON));
        all.clear();
    }
    all.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_places::tests::{KEY, data, ollama, paths};
    use desk_core::programs::find;

    const A: &str = "https://a.example/v1";
    const B: &str = "https://b.example/v1";

    fn pasted(key: &str) -> Given<'_> {
        Given {
            address: None,
            name: None,
            key: Some(key),
            number: None,
        }
    }

    /// A session of Codex that was never started, as „Друг модел“ finds it.
    fn fresh(desk: &Desk, project: i64) -> i64 {
        let mut projects = desk.projects().unwrap();
        let program = find(Client::Codex, desk.launcher.programs.as_os_str()).unwrap();
        let made = projects.add_session(project, "codex-work", Way::Terminal, &program);
        made.unwrap().chosen.unwrap()
    }

    fn start_of(desk: &Desk, session: i64) -> (Client, String, i64) {
        let what = desk.projects().unwrap().to_start(session).unwrap();
        let other = what.profile.other.unwrap();
        (what.profile.client, other.model, other.key)
    }

    #[test]
    fn a_pasted_key_is_enough_for_a_session_in_every_project() {
        let (port, told) = ollama();
        let p = data(port);
        let desk = &p.here.0;
        assert_eq!(last(desk, p.project), None);
        let done = connect(desk, OLLAMA_CLOUD_ID, &pasted(KEY)).unwrap();
        let text = serde_json::to_string(&done).unwrap();
        assert!(!text.contains(KEY), "the page never has the key");
        assert!(done.sure && done.fresh.list.is_some() && done.had_key.is_none());
        let first = Last {
            place: OLLAMA_CLOUD_ID.into(),
            model: FIRST_OF_OLLAMA.into(),
        };
        assert_eq!(last(desk, p.project).as_ref(), Some(&first));

        // One press, and nothing was asked for it.
        paths(&told);
        let session = fresh(desk, p.project);
        choose(desk, session, OLLAMA_CLOUD_ID, "glm-5.3", Client::OpenCode).unwrap();
        let key = done.key_id.unwrap();
        assert_eq!(
            start_of(desk, session),
            (Client::OpenCode, "glm-5.3".into(), key)
        );
        // The same in Claude Code, and back.
        choose(
            desk,
            session,
            OLLAMA_CLOUD_ID,
            "glm-5.3",
            Client::ClaudeCode,
        )
        .unwrap();
        assert_eq!(start_of(desk, session).0, Client::ClaudeCode);
        choose(
            desk,
            session,
            OLLAMA_CLOUD_ID,
            "not-in:list",
            Client::OpenCode,
        )
        .unwrap();
        assert_eq!(start_of(desk, session).1, "not-in:list");
        assert_eq!(paths(&told), Vec::<String>::new());
        // What was only chosen was not used yet: the last one is of a session that was started.
        assert_eq!(last(desk, p.project), Some(first));
        desk.projects().unwrap().started(session, None).unwrap();
        assert_eq!(last(desk, p.project).unwrap().model, "not-in:list");

        // From all: its key stays in „Тайни“, and it does not come back by itself.
        remove(desk, OLLAMA_CLOUD_ID).unwrap();
        assert_eq!(last(desk, p.project), None);
        let no = choose(
            desk,
            fresh(desk, p.project),
            OLLAMA_CLOUD_ID,
            "glm-5.3",
            Client::OpenCode,
        );
        assert!(no.is_err());
        assert_eq!(model_places::secrets(desk).list().unwrap().len(), 1);
        let again = Given {
            key: None,
            number: Some(key),
            ..pasted("")
        };
        assert_eq!(
            connect(desk, OLLAMA_CLOUD_ID, &again).unwrap().key_id,
            Some(key)
        );
        assert_eq!(start_of(desk, session).1, "not-in:list");
    }

    #[test]
    fn a_refused_key_leaves_nothing() {
        let (port, _told) = ollama();
        let p = data(port);
        let desk = &p.here.0;
        let before = desk.profiles().unwrap();
        assert!(connect(desk, OLLAMA_CLOUD_ID, &pasted("another-key")).is_err());
        assert!(connect(desk, "openrouter", &pasted(KEY)).is_err());
        assert_eq!(desk.profiles().unwrap(), before);
        assert!(model_places::secrets(desk).list().unwrap().is_empty());
    }

    /// An account of a written address at A: no call makes its key go to B, and nobody is asked with it.
    #[test]
    fn the_key_of_one_address_never_goes_to_another() {
        let (port, told) = ollama();
        let p = data(port);
        let desk = &p.here.0;
        let at_a = OtherModel {
            key: 4,
            key_since: 7,
            ..OtherModel::at("other-3", Some(A), "m").unwrap()
        };
        let id = {
            let projects = desk.projects().unwrap();
            let id = projects.add_other(&desk.launcher.store, "Мой", &at_a);
            id.unwrap()
        };
        let is_a = |place: desk_models::Place| matches!(place, desk_models::Place::Other(typed) if typed == Typed::of(A).unwrap());
        assert!(is_a(model_places::known(desk, "other-3").unwrap()));
        // Not for want of a net, as all that is elsewhere in a trial: before it.
        let no = Some(Why::from(Ours::NoPlace));
        let given = model_places::paste(desk, "other-3", Some(B), None, KEY);
        assert_eq!(model_places::ask(desk, "other-3", Some(B)).err(), no);
        assert_eq!(given.err(), no);
        let kept = model_places::use_kept(desk, "other-3", Some(B), 4);
        assert_eq!(kept.err(), no);
        let to_b = Given {
            address: Some(B),
            number: Some(4),
            key: None,
            ..pasted("")
        };
        for (place, why) in [
            ("other-3", Trouble::KeyOfAnother.into()),
            (NEW, Trouble::KeyOfAnother.into()),
            ("openrouter", Why::from(Trouble::KeyOfAnother)),
            (OLLAMA_CLOUD_ID, Trouble::KeyOfAnother.into()),
        ] {
            assert_eq!(connect(desk, place, &to_b).err(), Some(why), "{place}");
        }
        // Another address is another place, and the same one written otherwise is the same.
        assert_eq!(meant(desk, "other-3", Some(B)).unwrap().0, "other-4");
        assert_eq!(meant(desk, NEW, Some(B)).unwrap().0, "other-4");
        assert_eq!(
            meant(desk, NEW, Some("https://A.example/v1/")).unwrap().0,
            "other-3"
        );
        let now = desk.projects().unwrap().profile(&id).unwrap();
        assert_eq!(now.other, Some(at_a));
        assert_eq!(paths(&told), Vec::<String>::new());
    }

    /// As LM Studio: an address on this computer.
    #[test]
    fn a_platform_on_this_computer_is_connected_with_an_empty_field() {
        let (port, told) = ollama();
        let p = data(port);
        let desk = &p.here.0;
        let address = format!("http://127.0.0.1:{port}/v1");
        let with = |key| Given {
            address: Some(&address),
            ..pasted(key)
        };
        // A key that was typed all the same is sent nowhere.
        let typed = connect(desk, NEW, &with(KEY));
        assert_eq!(typed.err(), Some(Ours::NoKeyHere.into()));
        assert_eq!(paths(&told), Vec::<String>::new());
        let done = connect(desk, NEW, &with(" ")).unwrap();
        assert_eq!((done.place.as_str(), done.key_id), ("other-1", None));
        assert!(told.try_iter().all(|(_, key)| !key));
        let session = fresh(desk, p.project);
        choose(desk, session, "other-1", "a-model", Client::OpenCode).unwrap();
        let start = (Client::OpenCode, "a-model".into(), NO_KEY);
        assert_eq!(start_of(desk, session), start);
        // Where a key is needed, an empty field says so.
        let none = connect(desk, OLLAMA_CLOUD_ID, &pasted(""));
        assert_eq!(none.err(), Some(Trouble::NeedsKey.into()));
    }

    #[test]
    fn what_an_update_turned_on_waits_until_he_has_read_it() {
        let root = tempfile::tempdir().unwrap();
        let none = Vec::<String>::new();
        assert_eq!(until_read(root.path(), vec![]), none);
        assert!(!root.path().join(LISTS).exists(), "nothing is made for it");
        let one = vec!["OpenCode · Ollama".to_owned()];
        assert_eq!(until_read(root.path(), one.clone()), one);
        // The program was closed and opened.
        assert_eq!(until_read(root.path(), vec![]), one);
        std::fs::write(root.path().join(LISTS).join(TURNED_ON), "{").unwrap();
        assert_eq!(until_read(root.path(), vec![]), none);
    }

    #[test]
    fn what_cannot_work_in_a_session_is_not_taken() {
        let (port, _told) = ollama();
        let p = data(port);
        let desk = &p.here.0;
        let session = fresh(desk, p.project);
        for (place, model, client) in [
            (OLLAMA_CLOUD_ID, "glm-5.3", Client::OpenCode),
            ("openrouter", "a/b", Client::OpenCode),
            ("other-9", "a", Client::OpenCode),
            ("nowhere", "a", Client::OpenCode),
        ] {
            assert!(
                choose(desk, session, place, model, client).is_err(),
                "{place}: not connected"
            );
        }
        connect(desk, OLLAMA_CLOUD_ID, &pasted(KEY)).unwrap();
        for (model, client) in [
            ("a b", Client::OpenCode),
            ("?glm-5.3", Client::OpenCode),
            ("glm-5.3", Client::Codex),
        ] {
            assert!(
                choose(desk, session, OLLAMA_CLOUD_ID, model, client).is_err(),
                "{model}"
            );
        }
        let what = desk.projects().unwrap().to_start(session).unwrap();
        assert_eq!(what.profile.id, "codex-work");
    }
}
