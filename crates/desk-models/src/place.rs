//! The places, and what can be asked of each.

use crate::asked::{PATIENCE, Question, Trouble, Who, good_key, json};
use crate::model::{List, Model};
use crate::money::{self, Money};
use crate::platform::{self, Check, PLATFORMS, Platform};
use crate::typed::{self, Typed};
use crate::{cloud, local};
use desk_web::{Address, Server};
use serde_json::Value;
use std::ffi::OsStr;

pub(crate) const OLLAMA: Server = Server::Web("ollama.com");
/// Ollama on this computer, by the number: `localhost` can be two places, and `OLLAMA_HOST` another computer.
pub(crate) const OLLAMA_HERE: Server = Server::Here(11434);
/// Nobody listens there.
const NOBODY: Server = Server::Here(1);

pub const OLLAMA_CLOUD_ID: &str = "ollama-cloud";
pub const OLLAMA_HERE_ID: &str = "ollama-here";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    OllamaCloud,
    OllamaHere,
    Platform(&'static Platform),
    Other(Typed),
}

impl Place {
    /// One that is ready, by its name. For another platform the address is needed: [`Typed::of`].
    pub fn ready(id: &str) -> Option<Self> {
        match id {
            OLLAMA_CLOUD_ID => Some(Self::OllamaCloud),
            OLLAMA_HERE_ID => Some(Self::OllamaHere),
            _ => PLATFORMS.iter().find(|one| one.id == id).map(Self::Platform),
        }
    }

    /// One that the user typed and that is in no list: nothing is known of it but the name. `None` when that cannot be a
    /// name, or when it would make the place choose another model, look on the web or answer hours later.
    pub fn model(&self, name: &str) -> Option<Model> {
        let model = Model::new(name.trim())?;
        let good = !matches!(self, Self::Platform(one) if one.chooses(&model.name));
        good.then_some(model)
    }

    /// Whether it says what is left of the money.
    pub fn tells_money(&self) -> bool {
        matches!(self, Self::OllamaCloud | Self::Platform(Platform { check: Check::Money, .. }))
    }

    /// Whether a key goes there.
    pub fn takes_key(&self) -> bool {
        match self {
            Self::OllamaCloud | Self::Platform(_) => true,
            Self::OllamaHere => false,
            Self::Other(typed) => typed.takes_key(),
        }
    }
}

/// Where the messages of a conversation go, for the relay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Goal {
    /// A name from the source, and the path there.
    Known(Server, String),
    /// An address that the user typed.
    Written(Address),
}

/// Whom to ask.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Servers {
    /// Of a trial: the name of a place and its port on this computer. A place that is not here cannot be reached.
    made_up: Option<Vec<(String, u16)>>,
}

/// A key that the place has taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    /// The place knows the key. Not that the key may ask models, nor that there is money. `false`: the place answers to
    /// everybody, or has not got the page that tells, so nothing was learned of the key.
    pub sure: bool,
    pub money: Option<Money>,
    /// When the list came with it.
    pub list: Option<List>,
    /// The key was let in, but what came with it, the money or the list, has another form than its page says.
    pub unread: bool,
}

impl Servers {
    /// The variable of a trial: `ollama-cloud=51001,ollama-here=51002`.
    pub const PORTS: &str = "PROJECT_DESK_MODEL_PORTS";

    /// In a trial nothing leaves the computer, whatever `ports` says. Else `ports` is not looked at: a variable of
    /// Windows must not lead a key elsewhere.
    pub fn of(trial: bool, ports: Option<&OsStr>) -> Self {
        let text = ports.and_then(OsStr::to_str).unwrap_or_default();
        let one = |part: &str| {
            let (id, port) = part.trim().split_once('=')?;
            (!id.is_empty()).then_some(())?;
            Some((id.to_owned(), port.parse().ok()?))
        };
        Self { made_up: trial.then(|| text.split(',').filter_map(one).collect()) }
    }

    fn server(&self, id: &str, real: Server) -> Server {
        let Some(all) = &self.made_up else { return real };
        all.iter().find(|one| one.0 == id).map_or(NOBODY, |one| Server::Here(one.1))
    }

    /// Whether anybody can be there. In a trial only what has a port of its own is.
    pub fn reaches(&self, place: &Place) -> bool {
        let Some(all) = &self.made_up else { return true };
        let has = |id: &str| all.iter().any(|one| one.0 == id);
        match place {
            Place::OllamaCloud => has(OLLAMA_CLOUD_ID),
            Place::OllamaHere => has(OLLAMA_HERE_ID),
            Place::Platform(one) => has(one.id),
            Place::Other(typed) => self.may(typed).is_ok(),
        }
    }

    /// In a trial also a written address is only one on this computer.
    fn may(&self, typed: &Typed) -> Result<(), Trouble> {
        let here = typed.address().port_here().is_some();
        if here || self.made_up.is_none() { Ok(()) } else { Err(Trouble::NoNet) }
    }

    /// Where the messages go. `None` for an address that a trial may not reach.
    pub fn goal(&self, place: &Place) -> Option<Goal> {
        const PAGE: &str = "/chat/completions";
        let known =
            |id, real, base: &str| Goal::Known(self.server(id, real), format!("{base}{PAGE}"));
        Some(match place {
            Place::OllamaCloud => known(OLLAMA_CLOUD_ID, OLLAMA, "/v1"),
            Place::OllamaHere => known(OLLAMA_HERE_ID, OLLAMA_HERE, "/v1"),
            Place::Platform(one) => known(one.id, one.server, one.base),
            Place::Other(typed) => {
                self.may(typed).ok()?;
                Goal::Written(typed.address().under(PAGE)?)
            }
        })
    }

    /// Which models there are. The key goes only where the list is not for everybody.
    pub fn list(
        &self,
        place: &Place,
        key: Option<&str>,
        stop: &dyn Fn() -> bool,
    ) -> Result<List, Trouble> {
        match place {
            Place::OllamaCloud => cloud::models(self.server(OLLAMA_CLOUD_ID, OLLAMA), stop),
            Place::OllamaHere => local::models(self.server(OLLAMA_HERE_ID, OLLAMA_HERE), stop),
            Place::Platform(one) => {
                let key = key.filter(|_| !one.open_list);
                if let Some(key) = key {
                    belongs(place, key)?;
                }
                platform::models(one, self.server(one.id, one.server), key, stop)
            }
            Place::Other(typed) => {
                self.may(typed)?;
                if let Some(key) = key {
                    belongs(place, key)?;
                }
                typed::models(typed, key, stop)
            }
        }
    }

    /// What the place says of the money, and how it is read.
    fn said_of_money(
        &self,
        place: &Place,
        key: &str,
        stop: &dyn Fn() -> bool,
    ) -> Result<Option<(Value, money::Read)>, Trouble> {
        let (server, path, read): (_, _, money::Read) = match place {
            Place::OllamaCloud => {
                (self.server(OLLAMA_CLOUD_ID, OLLAMA), "/api/balance", money::ollama)
            }
            Place::Platform(one) if one.check == Check::Money => {
                (self.server(one.id, one.server), "/api/v1/key", money::router)
            }
            _ => return Ok(None),
        };
        let who = Who::Known(server);
        let asked = Question { who, path, key: Some(key), body: None, patience: PATIENCE };
        Ok(Some((json(&asked, stop)?, read)))
    }

    /// What is left. `None`: this place does not say it. Ollama lets it be asked ten times a minute.
    pub fn money(
        &self,
        place: &Place,
        key: &str,
        stop: &dyn Fn() -> bool,
    ) -> Result<Option<Money>, Trouble> {
        belongs(place, key)?;
        let said = self.said_of_money(place, key, stop)?;
        said.map(|(said, read)| read(&said).ok_or(Trouble::BadAnswer)).transpose()
    }

    /// Whether a key is good, by questions that cost nothing.
    pub fn check(
        &self,
        place: &Place,
        key: &str,
        stop: &dyn Fn() -> bool,
    ) -> Result<Checked, Trouble> {
        belongs(place, key)?;
        let known = Checked { sure: true, money: None, list: None, unread: false };
        match place {
            Place::Platform(Platform { check: Check::Page(real, path), id, .. }) => {
                let who = Who::Known(self.server(id, *real));
                let asked = Question { who, path, key: Some(key), body: None, patience: PATIENCE };
                // Who he is stands there. Nobody here looks at it.
                match json(&asked, stop) {
                    Ok(_) => Ok(known),
                    Err(Trouble::NotFound) => Ok(Checked { sure: false, ..known }),
                    Err(why) => Err(why),
                }
            }
            Place::Platform(one) if one.check == Check::List => {
                let server = self.server(one.id, one.server);
                let said = platform::said(one, server, Some(key), stop)?;
                let list = platform::read(one, &said, &Default::default()).ok();
                Ok(Checked { unread: list.is_none(), list, ..known })
            }
            Place::Other(typed) => {
                let list = self.list(place, Some(key), stop)?;
                // Many give their list to everybody. Then it has said nothing of the key.
                let without = typed::models(typed, None, stop);
                let sure = without == Err(Trouble::NeedsKey);
                Ok(Checked { sure, list: Some(list), ..known })
            }
            _ => match self.said_of_money(place, key, stop) {
                Ok(Some((said, read))) => {
                    let money = read(&said);
                    Ok(Checked { unread: money.is_none(), money, ..known })
                }
                Ok(None) => Ok(Checked { sure: false, ..known }),
                Err(Trouble::NotFound) => Ok(Checked { sure: false, unread: true, ..known }),
                Err(why) => Err(why),
            },
        }
    }

    /// Whether this model of Ollama on this computer runs here, and not in the cloud. To be asked just before a start:
    /// what cannot be told is a trouble and not a yes.
    pub fn runs_here(&self, name: &str, stop: &dyn Fn() -> bool) -> Result<bool, Trouble> {
        local::runs_here(self.server(OLLAMA_HERE_ID, OLLAMA_HERE), name, stop)
    }
}

/// How the keys of others begin, and of those platforms whose pages do not say it. From memory: a wrong one here stops a
/// key only in the card of somebody else.
const OTHERS: &[(&str, &str)] = &[
    ("sk-ant-", ""),
    ("ghp_", ""),
    ("github_pat_", ""),
    ("AIza", ""),
    ("gsk_", ""),
    ("xai-", ""),
    // Of OpenAI, and of others that took its form.
    ("sk-", ""),
    ("fw_", "fireworks"),
    ("tgp_", "together"),
];

/// The last two words of a name.
fn site(name: &str) -> String {
    let words: Vec<_> = name.rsplit(['.', '/']).take(2).collect();
    words.join(".")
}

/// A key that plainly is of another service is not sent: it would be known there.
fn belongs(place: &Place, key: &str) -> Result<(), Trouble> {
    let key = good_key(key)?;
    let ready = PLATFORMS.iter().filter_map(|one| Some((one.begins?, one.id)));
    let mut known = ready.chain(OTHERS.iter().copied());
    let owner = known.find(|one| key.starts_with(one.0)).map(|one| one.1);
    let good = match place {
        Place::OllamaHere => return Err(Trouble::BadKey),
        Place::Other(typed) if !typed.takes_key() => return Err(Trouble::BadKey),
        Place::OllamaCloud => owner.is_none(),
        Place::Platform(one) => match one.begins {
            Some(begins) => key.starts_with(begins),
            None => owner.is_none_or(|owner| owner == one.id),
        },
        // He can have typed the address of any other. Only the key of a ready one has to stay with its own company.
        Place::Other(typed) => PLATFORMS
            .iter()
            .find(|one| owner == Some(one.id))
            .is_none_or(|one| site(&one.server.start()) == site(&typed.name())),
    };
    if good { Ok(()) } else { Err(Trouble::KeyOfAnother) }
}
