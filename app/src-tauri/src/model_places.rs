//! „Други модели“: which models each place has, a key that is pasted there, and what is left of the
//! money. How a place is asked is in `desk-models`; whose key is whose is in the accounts.
//!
//! Nothing is asked before the page asks for it. The value of a key goes to its own place and into
//! „Тайни“: it is in no answer, no error and no log.

use crate::Desk;
use desk_core::other_model::{NO_KEY, OtherModel};
use desk_core::profile::{Client, Profile};
use desk_models::{
    Checked, Kept, List, Model, Money, NotTyped, OLLAMA_CLOUD_ID, OLLAMA_HERE_ID, PLATFORMS, Place,
    Servers, Trouble, Typed,
};
use desk_secret_use_bridge::{Hidden, SecretError, Store};
use desk_secrets_bridge::{For, LockState};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};
use tauri::State;

/// Of the folder of the data.
pub const LISTS: &str = "models";
const OTHER: &str = "other-";
const KEYS_OF_OLLAMA: &str = "https://ollama.com/settings/keys";
/// So long what is left is not asked again.
const MONEY_IS_NEW: Duration = Duration::from_secs(60);
/// Ollama lets it be asked ten times a minute.
const AFTER_A_TROUBLE: Duration = Duration::from_secs(6);
const LONGEST_NAME: usize = 60;

/// Why not, for the page, which has the words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Why {
    OfPlace(Trouble),
    OfOurs(Ours),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Ours {
    NoPlace,
    BadAddress,
    /// This place takes no key, and one was given. It was sent to nobody.
    NoKeyHere,
    /// The address is that of this place, which has a card of its own.
    HasItsCard(&'static str),
    /// „Тайни“ is locked. Nothing was asked.
    Locked,
    /// „Тайни“ does not open, or did not keep the key.
    SecretsShut,
    /// The key is not in „Тайни“ any more, or it is another one since it was chosen.
    KeyGone,
    DataShut,
}

impl From<Trouble> for Why {
    fn from(why: Trouble) -> Self {
        Self::OfPlace(why)
    }
}

impl From<Ours> for Why {
    fn from(why: Ours) -> Self {
        Self::OfOurs(why)
    }
}

impl From<SecretError> for Why {
    fn from(why: SecretError) -> Self {
        Self::OfOurs(match why {
            SecretError::Locked => Ours::Locked,
            SecretError::NoSecret => Ours::KeyGone,
            _ => Ours::SecretsShut,
        })
    }
}

/// The key that a place was connected with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Key {
    number: i64,
    since: u64,
}

struct Asked {
    key: Key,
    at: Instant,
    said: Result<Option<Money>, Why>,
}

type OfOne = Arc<Mutex<Option<Asked>>>;

#[derive(Default)]
pub struct ModelPlaces {
    servers: OnceLock<Servers>,
    /// By the name of the place. Held while it is asked, so that it is asked once at a time.
    asked: Mutex<HashMap<String, OfOne>>,
    /// The last list of each place since the program began. Never held while a place is asked: a start
    /// reads it.
    told: Mutex<HashMap<String, Arc<List>>>,
    /// The accounts that an update turned on in every project, until he has read the line about it.
    pub turned_on: Mutex<Vec<String>>,
}

fn held<T>(one: &Mutex<T>) -> MutexGuard<'_, T> {
    one.lock().unwrap_or_else(PoisonError::into_inner)
}

impl ModelPlaces {
    pub fn with(turned_on: Vec<String>) -> Self {
        let turned_on = Mutex::new(turned_on);
        Self {
            turned_on,
            ..Self::default()
        }
    }

    fn of(&self, id: &str) -> OfOne {
        held(&self.asked).entry(id.into()).or_default().clone()
    }
}

/// Whom to ask and where the messages go. The relay asks it too, so that a trial has one list of ports.
pub fn servers(desk: &Desk) -> &Servers {
    let ports = || std::env::var_os(Servers::PORTS);
    let made = || Servers::of(desk.trial, ports().as_deref());
    desk.model_places.servers.get_or_init(made)
}

fn kept(desk: &Desk) -> Kept {
    Kept::at(&desk.launcher.store.root.join(LISTS))
}

pub fn secrets(desk: &Desk) -> Store {
    desk.secret_uses.store(&desk.launcher.store.root)
}

/// The accounts of the places that are connected, the one with OpenCode first of its place. Not those that
/// he took away, and not one that only a file of a project brought.
fn accounts(desk: &Desk) -> Result<Vec<(Profile, OtherModel)>, Why> {
    let profiles = desk.profiles().map_err(|_| Ours::DataShut)?;
    let mut all: Vec<_> = profiles
        .into_iter()
        .filter(|one| one.off_since.is_none())
        .filter_map(|one| {
            let other = one.other.clone()?;
            let works = other.key != NO_KEY || !other.needs_key();
            (works && !other.is_of_a_file()).then_some((one, other))
        })
        .collect();
    all.sort_by_key(|(one, _)| one.client != Client::OpenCode);
    Ok(all)
}

/// The keys of the connected places. Of two accounts at one place the one with OpenCode counts.
fn keys(desk: &Desk) -> Result<HashMap<String, Key>, Why> {
    let mut keys = HashMap::new();
    for (_, other) in accounts(desk)? {
        if let Some(id) = other.place().filter(|_| other.key != NO_KEY) {
            let key = Key {
                number: other.key,
                since: other.key_since,
            };
            keys.entry(id.to_owned()).or_insert(key);
        }
    }
    Ok(keys)
}

/// The address of a platform that the user wrote, from its account alone and never from a call.
fn kept_address(desk: &Desk, id: &str) -> Option<Typed> {
    let all = accounts(desk).ok()?;
    let mut all = all.iter().filter(|(_, other)| other.place() == Some(id));
    // The same rules as on the day when it was written.
    Typed::of(all.find_map(|(_, other)| other.address())?).ok()
}

/// The place that is meant by a name alone. One that the user added has its address from its account:
/// the page cannot send the key of a place to another address.
pub fn known(desk: &Desk, id: &str) -> Result<Place, Why> {
    Place::ready(id)
        .or_else(|| kept_address(desk, id).map(Place::Other))
        .ok_or(Ours::NoPlace.into())
}

/// For a key that comes in the same press. The address is for a platform that the user adds:
/// `other-<n>`.
fn find(desk: &Desk, id: &str, address: Option<&str>) -> Result<Place, Why> {
    if let Some(address) = address {
        let number = id.strip_prefix(OTHER).ok_or(Ours::NoPlace)?;
        if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
            return Err(Ours::NoPlace.into());
        }
        let typed = Typed::of(address).map_err(|why| match why {
            NotTyped::Bad => Ours::BadAddress,
            NotTyped::Ready(id) => Ours::HasItsCard(id),
        })?;
        // A number is of one address for ever: its key was given for that one.
        let profiles = desk.profiles().map_err(|_| Ours::DataShut)?;
        let others = profiles.iter().filter_map(|one| one.other.as_ref());
        let mut same = others.filter(|other| other.place() == Some(id));
        if same.any(|other| other.address().and_then(|a| Typed::of(a).ok()) != Some(typed.clone()))
        {
            return Err(Ours::NoPlace.into());
        }
        return Ok(Place::Other(typed));
    }
    known(desk, id)
}

/// The value as it was when the place was connected.
fn value(desk: &Desk, key: Key) -> Result<Hidden, Why> {
    let store = secrets(desk);
    let all = store.list()?;
    let same = all
        .iter()
        .any(|one| one.number == key.number && one.value_since == key.since);
    if !same {
        return Err(Ours::KeyGone.into());
    }
    Ok(store.value(key.number)?)
}

/// A card, by what is on this computer. Nobody is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    id: String,
    name: String,
    /// It can be used: its key is here, or it wants none and he has not taken it away.
    connected: bool,
    /// Those through which it works. By them the page knows in which projects it is on.
    accounts: Vec<String>,
    /// Of a platform that he wrote himself.
    address: Option<String>,
    takes_key: bool,
    tells_money: bool,
    /// Without a key there is no list either.
    list_needs_key: bool,
    keys_page: Option<&'static str>,
    /// Each name on the web that gets the key.
    hosts: Vec<String>,
    /// What the platform says of the text that it gets.
    text_page: Option<&'static str>,
    key_id: Option<i64>,
    /// When its list was read, if there is one on the disk.
    list_at: Option<u64>,
}

fn rows(desk: &Desk) -> Result<Vec<Row>, Why> {
    let keys = keys(desk)?;
    let accounts = accounts(desk)?;
    let of = |id: &str| {
        let own = accounts
            .iter()
            .filter(|(_, other)| other.place() == Some(id));
        own.map(|(one, _)| one.id.clone()).collect::<Vec<_>>()
    };
    // This computer wants nothing from him: it is there until he takes it away.
    let here = || {
        let there = desk.database().and_then(|p| p.of_place(OLLAMA_HERE_ID));
        there.is_ok_and(|all| all.is_empty() || all.iter().any(|one| one.off_since.is_none()))
    };
    let hosts = |id: &str| match PLATFORMS.iter().find(|one| one.id == id) {
        Some(one) => one.hosts(),
        None if id == OLLAMA_CLOUD_ID => vec!["ollama.com".into()],
        None => vec![],
    };
    let row = |id: &str, name: &str, keys_page, text_page| Row {
        id: id.into(),
        name: name.into(),
        connected: if id == OLLAMA_HERE_ID {
            here()
        } else {
            keys.contains_key(id)
        },
        accounts: of(id),
        address: None,
        takes_key: id != OLLAMA_HERE_ID,
        tells_money: Place::ready(id).is_some_and(|place| place.tells_money()),
        list_needs_key: PLATFORMS
            .iter()
            .any(|one| one.id == id && one.list_needs_key()),
        keys_page,
        text_page,
        hosts: hosts(id),
        key_id: keys.get(id).map(|key| key.number),
        list_at: kept(desk).read(id).map(|list| list.at),
    };
    let ollama = [
        row(OLLAMA_CLOUD_ID, "Ollama", Some(KEYS_OF_OLLAMA), None),
        row(OLLAMA_HERE_ID, "Ollama", None, None),
    ];
    let ready = PLATFORMS
        .iter()
        .map(|o| row(o.id, o.name, Some(o.keys_page), Some(o.text_page)));
    let his = accounts.iter().filter_map(|(one, other)| {
        let (id, typed) = (other.place()?, Typed::of(other.address()?).ok()?);
        Some(Row {
            id: id.into(),
            name: one.name.clone(),
            connected: true,
            accounts: of(id),
            address: Some(typed.text().into()),
            takes_key: typed.takes_key(),
            tells_money: false,
            list_needs_key: false,
            keys_page: None,
            text_page: None,
            hosts: vec![typed.host().into()],
            key_id: keys.get(id).map(|key| key.number),
            list_at: kept(desk).read(id).map(|list| list.at),
        })
    });
    Ok(ollama.into_iter().chain(ready).chain(his).collect())
}

/// What a question brought. One of the two can fail alone, and then the earlier list stays.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fresh {
    pub list: Option<List>,
    list_trouble: Option<Why>,
    money: Option<Money>,
    money_trouble: Option<Why>,
}

fn go() -> bool {
    false
}

/// What is installed here is not kept: a list from yesterday would offer what is not there.
fn keep_list(desk: &Desk, id: &str, list: &List) {
    held(&desk.model_places.told).insert(id.into(), Arc::new(list.clone()));
    if id != OLLAMA_HERE_ID {
        // Without it the page only waits for the next answer.
        let _ = kept(desk).write(id, list);
    }
}

fn refresh(desk: &Desk, id: &str, place: &Place, key: Option<Key>) -> Fresh {
    let one = desk.model_places.of(id);
    let mut last = held(&one);
    // Opened once, and never while „Тайни“ is locked.
    let opened = key.map(|key| value(desk, key));
    let with = match &opened {
        Some(Ok(value)) => Some(value.expose()),
        _ => None,
    };
    let list = servers(desk)
        .list(place, with, &go)
        .map_err(|why| match (&opened, why) {
            // It says more than that a key is needed.
            (Some(Err(shut)), Trouble::NeedsKey) => *shut,
            _ => why.into(),
        });
    if let Ok(list) = &list {
        keep_list(desk, id, list);
    }
    let money = match (key, &opened) {
        (Some(key), Some(Ok(value))) => {
            let still = last.as_ref().filter(|last| {
                let new = if last.said.is_ok() {
                    MONEY_IS_NEW
                } else {
                    AFTER_A_TROUBLE
                };
                last.key == key && last.at.elapsed() < new
            });
            if let Some(still) = still {
                still.said.clone()
            } else {
                let said = servers(desk)
                    .money(place, value.expose(), &go)
                    .map_err(Why::from);
                *last = Some(Asked {
                    key,
                    at: Instant::now(),
                    said: said.clone(),
                });
                said
            }
        }
        (_, Some(Err(shut))) => Err(*shut),
        _ => Ok(None),
    };
    Fresh {
        list_trouble: list.as_ref().err().copied(),
        list: list.ok(),
        money_trouble: money.as_ref().err().copied(),
        money: money.ok().flatten(),
    }
}

/// The list of a place that wants no key, as he connects it.
pub fn ask(desk: &Desk, id: &str, address: Option<&str>) -> Result<Fresh, Why> {
    let fresh = refresh(desk, id, &find(desk, id, address)?, None);
    match fresh.list_trouble {
        Some(why) => Err(why),
        None => Ok(fresh),
    }
}

/// A key that its place has taken.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Connected {
    pub key_id: i64,
    /// For the account: later it is known by it that the key is still this one.
    pub key_since: u64,
    /// The name under which „Тайни“ has it.
    pub key_name: String,
    /// `false`: the place answers to everybody, so it was not learned whether the key is good.
    pub sure: bool,
    /// „Тайни“ did not have it before.
    #[serde(skip)]
    pub new: bool,
    #[serde(flatten)]
    pub fresh: Fresh,
}

/// Asks with this key. Nothing is kept yet.
fn check(desk: &Desk, place: &Place, key: &Hidden) -> Result<Checked, Why> {
    Ok(servers(desk).check(place, key.expose(), &go)?)
}

fn connected(
    desk: &Desk,
    id: &str,
    place: &Place,
    (number, value): (i64, &Hidden),
    checked: Checked,
) -> Result<Connected, Why> {
    let all = secrets(desk).list()?;
    let entry = all
        .into_iter()
        .find(|one| one.number == number)
        .ok_or(Ours::KeyGone)?;
    let key = Key {
        number,
        since: entry.value_since,
    };
    let one = desk.model_places.of(id);
    let mut last = held(&one);
    // What was not understood is not for the key to answer for.
    let money_trouble =
        (checked.unread && place.tells_money()).then_some(Why::from(Trouble::BadAnswer));
    let said = money_trouble.map_or_else(|| Ok(checked.money.clone()), Err);
    *last = Some(Asked {
        key,
        at: Instant::now(),
        said,
    });
    let list = match checked.list {
        Some(list) => Ok(list),
        None => servers(desk).list(place, Some(value.expose()), &go),
    };
    if let Ok(list) = &list {
        keep_list(desk, id, list);
    }
    Ok(Connected {
        key_id: number,
        key_since: entry.value_since,
        key_name: entry.name,
        sure: checked.sure,
        new: false,
        fresh: Fresh {
            list_trouble: list.as_ref().err().copied().map(Why::from),
            list: list.ok(),
            money: checked.money,
            money_trouble,
        },
    })
}

/// Into „Тайни“ for no project: no session can ask for it, and the place has it by its number.
/// Another secret with this name stays as it is.
fn into_secrets(store: &Store, name: &str, value: &Hidden) -> Result<i64, Why> {
    let name: String = name.chars().take(LONGEST_NAME).collect();
    for number in 1..100 {
        let name = if number == 1 {
            name.clone()
        } else {
            format!("{name} {number}")
        };
        match store.add(&name, value, For::Chosen(vec![]), true) {
            Err(SecretError::NameTaken) => {}
            done => return Ok(done?),
        }
    }
    Err(Ours::SecretsShut.into())
}

/// Checks a pasted key and keeps it. When the place does not take it, or cannot be asked, nothing is
/// kept. The account is made by whoever calls this.
pub fn paste(
    desk: &Desk,
    id: &str,
    address: Option<&str>,
    name: Option<&str>,
    key: &str,
) -> Result<Connected, Why> {
    let place = find(desk, id, address)?;
    let value = Hidden::new(key.trim().into());
    let store = secrets(desk);
    // Before the question, so that he does not paste it a second time for that.
    if store.state()? == LockState::Locked {
        return Err(Ours::Locked.into());
    }
    let now = keys(desk)?.get(id).copied();
    let checked = check(desk, &place, &value)?;
    let ready = PLATFORMS
        .iter()
        .find(|one| one.id == id)
        .map(|one| one.name);
    let typed = name.map(str::trim).filter(|name| !name.is_empty());
    let name = ready.or(typed).unwrap_or(match &place {
        Place::Other(typed) => typed.host(),
        _ => "Ollama",
    });
    // The same key once more is no second secret.
    let same =
        now.filter(|now| self::value(desk, *now).is_ok_and(|v| v.expose() == value.expose()));
    let (number, new) = match same {
        Some(now) => (now.number, false),
        None => (into_secrets(&store, name, &value)?, true),
    };
    let done = connected(desk, id, &place, (number, &value), checked).inspect_err(|_| {
        // What he is told did not work has left no key behind.
        if new {
            let _ = store.remove(number);
        }
    })?;
    Ok(Connected { new, ..done })
}

/// As [`paste`], with a key that „Тайни“ has already. It is not changed there.
pub fn use_kept(
    desk: &Desk,
    id: &str,
    address: Option<&str>,
    number: i64,
) -> Result<Connected, Why> {
    let place = find(desk, id, address)?;
    let value = secrets(desk).value(number)?;
    let checked = check(desk, &place, &value)?;
    connected(desk, id, &place, (number, &value), checked)
}

#[tauri::command(async)]
pub fn model_places(desk: State<'_, Arc<Desk>>) -> Result<Vec<Row>, Why> {
    rows(&desk)
}

/// The last list, from the disk.
#[tauri::command(async)]
pub fn kept_models(desk: State<'_, Arc<Desk>>, place: String) -> Option<List> {
    kept(&desk).read(&place)
}

/// Asks the place, when the page is opened or „Обнови“ is pressed.
#[tauri::command(async)]
pub fn refresh_place(desk: State<'_, Arc<Desk>>, place: String) -> Result<Fresh, Why> {
    let found = known(&desk, &place)?;
    let key = keys(&desk)?.get(&place).copied();
    Ok(refresh(&desk, &place, &found, key))
}

/// A model that he typed and that is in no list. Nothing when it cannot be a name, or when the place
/// would answer with another one.
#[tauri::command(async)]
pub fn model_by_name(
    desk: State<'_, Arc<Desk>>,
    place: String,
    name: String,
) -> Result<Option<Model>, Why> {
    Ok(known(&desk, &place)?.model(&name))
}

/// A model as its place tells it, and the day of its price when the place does not say that itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Told {
    pub model: Model,
    pub priced: Option<String>,
}

/// For a start: the model as the place has told it since the program began, and not as a file says.
/// The highest price that the relay lets comes from here.
pub fn told(desk: &Desk, id: &str, name: &str) -> Option<Told> {
    let list = held(&desk.model_places.told).get(id).cloned()?;
    Some(Told {
        model: list.models.iter().find(|one| one.name == name)?.clone(),
        priced: list.prices_read_on.clone(),
    })
}

/// The same, or as it was kept on the disk: for a conversation that only stands here. Before each start
/// comes [`is_asked`].
pub fn told_or_kept(desk: &Desk, id: &str, name: &str) -> Option<Told> {
    told(desk, id, name).or_else(|| {
        let list = kept(desk).read(id)?;
        Some(Told {
            model: list.models.into_iter().find(|one| one.name == name)?,
            priced: list.prices_read_on,
        })
    })
}

/// With his press on „Пусни“: a place that has said nothing since the program began is asked for its list
/// now, so that the price of the start is its own. Without an answer the start goes on with what is known.
pub fn is_asked(desk: &Desk, id: &str) {
    let has = held(&desk.model_places.told).contains_key(id);
    // What is installed here can have changed since.
    if has && id != OLLAMA_HERE_ID {
        return;
    }
    let (Ok(place), Ok(keys)) = (known(desk, id), keys(desk)) else {
        return;
    };
    let opened = keys.get(id).and_then(|key| value(desk, *key).ok());
    let with = opened.as_ref().map(Hidden::expose);
    if let Ok(list) = servers(desk).list(&place, with, &go) {
        keep_list(desk, id, &list);
    }
}

/// Just before each start of a model on this computer: whether it runs here, and not in the cloud.
pub fn runs_here(desk: &Desk, name: &str) -> Result<bool, Why> {
    Ok(servers(desk).runs_here(name, &go)?)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::parcels::tests::{Place as Data, place};
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::mpsc::{Receiver, channel};
    use std::thread;

    /// Made up, and looked for everywhere.
    pub const KEY: &str = "made-up-key-0f3a9c";
    const MONEY: &str = r#"{"included":{"balance_usd":1.5,"allowance_usd":60,"period":{}},"purchased":{"balance_usd":0}}"#;

    /// Ollama in the cloud, made up. What was asked, and whether with a key.
    pub fn ollama() -> (u16, Receiver<(String, bool)>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let (tell, told) = channel();
        thread::spawn(move || {
            for one in listener.incoming() {
                let mut one = one.unwrap();
                let head = head(&mut one);
                let path = head.split(' ').nth(1).unwrap().to_owned();
                let (status, body) = match path.as_str() {
                    "/api/tags" => (
                        200,
                        r#"{"models":[{"name":"glm-5.3","capabilities":["tools"]}]}"#,
                    ),
                    "/v1/models" => (200, r#"{"data":[{"id":"a-model"}],"models":[]}"#),
                    "/api/balance" if head.contains(KEY) => (200, MONEY),
                    "/api/balance" if head.contains("other-form") => (200, r#"{"left":"5 USD"}"#),
                    _ => (401, "{}"),
                };
                let length = body.len();
                let _ = tell.send((path, head.contains("Authorization")));
                let answer = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
                );
                let _ = one.write_all(answer.as_bytes());
            }
        });
        (port, told)
    }

    fn head(one: &mut TcpStream) -> String {
        one.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let (mut head, mut byte) = (Vec::new(), [0]);
        while !head.ends_with(b"\r\n\r\n") && matches!(one.read(&mut byte), Ok(1)) {
            head.push(byte[0]);
        }
        String::from_utf8(head).unwrap()
    }

    pub fn data(port: u16) -> Data {
        let data = place();
        let ports = format!("{OLLAMA_CLOUD_ID}={port}");
        let servers = Servers::of(true, Some(ports.as_ref()));
        data.here.0.model_places.servers.set(servers).unwrap();
        data
    }

    /// As „Свържи“ makes it after the key was taken.
    fn account(desk: &Desk, connected: &Connected) {
        let other = OtherModel {
            service: "ollama".into(),
            model: "glm-5.3".into(),
            key: connected.key_id,
            key_since: connected.key_since,
            worked_with: None,
        };
        let projects = desk.projects().unwrap();
        let _ = projects.add_other(&desk.launcher.store, "Ollama", &other);
    }

    pub fn paths(told: &Receiver<(String, bool)>) -> Vec<String> {
        told.try_iter().map(|one| one.0).collect()
    }

    #[test]
    fn a_pasted_key_goes_into_secrets_for_no_project_and_comes_back_nowhere() {
        let (port, told) = ollama();
        let p = data(port);
        let desk = &p.here.0;
        secrets(desk)
            .add("Ollama", &Hidden::new("another".into()), For::All, false)
            .unwrap();
        let pasted = format!("  {KEY}\r\n");
        let good = paste(desk, OLLAMA_CLOUD_ID, None, None, &pasted).unwrap();
        assert_eq!((good.sure, good.key_name.as_str()), (true, "Ollama 2"));
        assert_eq!(good.fresh.list.as_ref().unwrap().models.len(), 1);
        assert!(good.fresh.money.is_some());
        let said = serde_json::to_string(&good).unwrap();
        assert!(!said.contains(KEY) && said.contains("\"keyId\"") && said.contains("\"list\""));
        // The lists are for everybody, and the key goes only where it is needed.
        let heard: Vec<_> = told.try_iter().collect();
        assert!(
            heard
                .iter()
                .all(|(path, key)| *key == (path == "/api/balance")),
            "{heard:?}"
        );

        let all = secrets(desk).list().unwrap();
        let entry = all.iter().find(|one| one.number == good.key_id).unwrap();
        assert_eq!((&entry.projects, all.len()), (&For::Chosen(vec![]), 2));
        assert_eq!(secrets(desk).value(good.key_id).unwrap().expose(), KEY);

        // The same key once more is the same secret.
        account(desk, &good);
        let again = paste(desk, OLLAMA_CLOUD_ID, None, None, KEY).unwrap();
        assert_eq!(
            (again.key_id, secrets(desk).list().unwrap().len()),
            (good.key_id, 2)
        );
        let row = rows(desk)
            .unwrap()
            .into_iter()
            .find(|one| one.id == OLLAMA_CLOUD_ID)
            .unwrap();
        assert_eq!(
            (row.key_id, row.list_at.is_some()),
            (Some(good.key_id), true)
        );
        assert!(told_has(desk, "glm-5.3") && !told_has(desk, "glm-9"));
    }

    #[test]
    fn a_good_key_is_kept_also_when_the_money_cannot_be_read() {
        let (port, _told) = ollama();
        let p = data(port);
        let desk = &p.here.0;
        let good = paste(desk, OLLAMA_CLOUD_ID, None, None, "made-up-other-form").unwrap();
        let fresh = &good.fresh;
        assert!(good.sure && fresh.list.is_some() && fresh.money.is_none());
        assert_eq!(fresh.money_trouble, Some(Trouble::BadAnswer.into()));
        assert_eq!(secrets(desk).list().unwrap().len(), 1);
    }

    #[test]
    fn a_start_does_not_wait_for_a_place_that_is_asked() {
        let (port, _told) = ollama();
        let p = data(port);
        let desk = &p.here.0;
        paste(desk, OLLAMA_CLOUD_ID, None, None, KEY).unwrap();
        // As while the page is refreshed.
        let one = desk.model_places.of(OLLAMA_CLOUD_ID);
        let _asked = held(&one);
        assert!(told_has(desk, "glm-5.3"));
    }

    fn told_has(desk: &Desk, name: &str) -> bool {
        super::told(desk, OLLAMA_CLOUD_ID, name).is_some()
    }

    #[test]
    fn what_is_not_taken_is_not_kept() {
        let (port, told) = ollama();
        let p = data(port);
        let desk = &p.here.0;
        let try_ = |id: &str, address: Option<&str>, key: &str| {
            paste(desk, id, address, None, key).unwrap_err()
        };
        assert_eq!(
            try_(OLLAMA_CLOUD_ID, None, "wrong"),
            Trouble::WrongKey.into()
        );
        assert_eq!(paths(&told), ["/api/balance"]);
        for (id, address, key, why) in [
            (
                OLLAMA_CLOUD_ID,
                None,
                "sk-or-made-up",
                Trouble::KeyOfAnother.into(),
            ),
            (OLLAMA_CLOUD_ID, None, "", Trouble::BadKey.into()),
            // Nobody can be reached there.
            ("openrouter", None, "sk-or-made-up", Trouble::NoNet.into()),
            ("nobody", None, KEY, Ours::NoPlace.into()),
            ("other-1", None, KEY, Ours::NoPlace.into()),
            (
                "openrouter",
                Some("https://api.example.com/v1"),
                KEY,
                Ours::NoPlace.into(),
            ),
            (
                "other-../x",
                Some("https://api.example.com/v1"),
                KEY,
                Ours::NoPlace.into(),
            ),
            (
                "other-1",
                Some("http://api.example.com/v1"),
                KEY,
                Ours::BadAddress.into(),
            ),
            (
                "other-1",
                Some("https://openrouter.ai/api/v1"),
                KEY,
                Ours::HasItsCard("openrouter").into(),
            ),
            (
                "other-1",
                Some("http://127.0.0.1:5/v1"),
                KEY,
                Trouble::BadKey.into(),
            ),
        ] {
            assert_eq!(try_(id, address, key), why, "{id} {address:?}");
        }
        assert_eq!(paths(&told).len(), 0);
        assert!(secrets(desk).list().unwrap().is_empty());
        assert_eq!(
            use_kept(desk, OLLAMA_CLOUD_ID, None, 7).unwrap_err(),
            Ours::KeyGone.into()
        );
        let why = |why: Why| serde_json::to_string(&why).unwrap();
        assert_eq!(why(Trouble::WrongKey.into()), r#""wrongKey""#);
        assert_eq!(why(Ours::KeyGone.into()), r#""keyGone""#);
        let card = why(Ours::HasItsCard("openrouter").into());
        assert_eq!(card, r#"{"hasItsCard":"openrouter"}"#);

        // Locked: said before anything is asked.
        let word = Hidden::new("a long password 1".into());
        secrets(desk).set_password(&word, &word).unwrap();
        secrets(desk).lock_now();
        assert_eq!(try_(OLLAMA_CLOUD_ID, None, KEY), Ours::Locked.into());
        assert_eq!(paths(&told).len(), 0);
    }

    #[test]
    fn what_is_left_is_asked_once_a_minute_and_only_with_the_key_that_was_chosen() {
        let (port, told) = ollama();
        let p = data(port);
        let desk = &p.here.0;
        let ask = || {
            let key = keys(desk).unwrap().get(OLLAMA_CLOUD_ID).copied();
            refresh(
                desk,
                OLLAMA_CLOUD_ID,
                &find(desk, OLLAMA_CLOUD_ID, None).unwrap(),
                key,
            )
        };
        // Without a key there is a list and nothing of money.
        let fresh = ask();
        assert!(fresh.list.is_some() && fresh.money.is_none() && fresh.money_trouble.is_none());
        let value = Hidden::new(KEY.into());
        let number = secrets(desk)
            .add("Моят", &value, For::Chosen(vec![]), true)
            .unwrap();
        let good = use_kept(desk, OLLAMA_CLOUD_ID, None, number).unwrap();
        assert_eq!((good.key_id, good.key_name.as_str()), (number, "Моят"));
        account(desk, &good);
        paths(&told);
        for _ in 0..3 {
            assert!(ask().money.is_some());
        }
        assert!(!paths(&told).contains(&"/api/balance".to_owned()));

        // Another value under the same number was not chosen for this place.
        let other = Hidden::new("another-made-up".into());
        thread::sleep(Duration::from_millis(5));
        let change = desk_secrets_bridge::Change {
            value: Some(other),
            ..Default::default()
        };
        secrets(desk).change(number, change).unwrap();
        let fresh = ask();
        assert_eq!(fresh.money_trouble, Some(Ours::KeyGone.into()));
        assert!(fresh.list.is_some());
        assert!(!paths(&told).contains(&"/api/balance".to_owned()));
    }
}
