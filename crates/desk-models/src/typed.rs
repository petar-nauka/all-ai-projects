//! An address that the user wrote, which speaks the form of OpenAI: a list at `/models`, under it.

use crate::asked::{PATIENCE, Question, Trouble, Who, json};
use crate::model::{List, Model, title};
use crate::place::{OLLAMA, OLLAMA_CLOUD_ID, OLLAMA_HERE, OLLAMA_HERE_ID};
use crate::platform::{PLATFORMS, length};
use desk_web::Address;
use serde_json::Value;

/// Why an address is not taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotTyped {
    /// Not an address, or one to another computer without `https`.
    Bad,
    /// It is that of a place that is ready, by this name. There it has rules that an address alone has not: whom the
    /// text may go to, the highest price, and what runs on this computer.
    Ready(&'static str),
}

/// By `https`, or on this computer. Never the address of a ready place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typed {
    text: String,
    address: Address,
}

impl Typed {
    /// From what was written or pasted, also when it is the address of one page under it.
    pub fn of(text: &str) -> Result<Self, NotTyped> {
        let mut text = text.trim().trim_end_matches('/');
        for page in ["/chat/completions", "/models"] {
            text = text.strip_suffix(page).unwrap_or(text).trim_end_matches('/');
        }
        // The name of a computer is the same in any letters, the path is not.
        let whole = text.split_once("://").map_or(text.len(), |(before, rest)| {
            before.len() + 3 + rest.find('/').unwrap_or(rest.len())
        });
        let text = text[..whole].to_ascii_lowercase() + &text[whole..];
        let address = Address::of(&text).ok_or(NotTyped::Bad)?;
        // Nothing can stand under an address with a question in it.
        address.under("/models").ok_or(NotTyped::Bad)?;
        let typed = Self { text, address };
        typed.ready().map_or(Ok(typed), |id| Err(NotTyped::Ready(id)))
    }

    /// To be kept.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The name alone, and the port when it was written: a long line can look like another place.
    pub fn host(&self) -> &str {
        let rest = self.text.split_once("://").map_or("", |(_, rest)| rest);
        rest.split('/').next().unwrap_or_default()
    }

    /// The name without the port, in small letters and without the point that may stand at its end.
    pub(crate) fn name(&self) -> String {
        let host = self.host();
        let name = host.rsplit_once(':').map_or(host, |(name, _)| name);
        name.trim_end_matches('.').to_ascii_lowercase()
    }

    /// Whose address it is, when a place is ready for it. A name under that of the place counts too.
    fn ready(&self) -> Option<&'static str> {
        if self.address.port_here() == OLLAMA_HERE.start().rsplit(':').next()?.parse().ok() {
            return Some(OLLAMA_HERE_ID);
        }
        let name = self.name();
        let all = PLATFORMS.iter().map(|one| (one.server, one.id));
        all.chain([(OLLAMA, OLLAMA_CLOUD_ID)]).find_map(|(server, id)| {
            let own = server.start().strip_prefix("https://")?.to_owned();
            (name == own || name.ends_with(&format!(".{own}"))).then_some(id)
        })
    }

    /// What he typed; a page of it is [`Address::under`].
    pub fn address(&self) -> &Address {
        &self.address
    }

    /// To this computer a key would go to whoever listens there.
    pub fn takes_key(&self) -> bool {
        self.address.port_here().is_none()
    }
}

pub(crate) fn models(
    typed: &Typed,
    key: Option<&str>,
    stop: &dyn Fn() -> bool,
) -> Result<List, Trouble> {
    if key.is_some() && !typed.takes_key() {
        return Err(Trouble::BadKey);
    }
    let page = typed.address.under("/models").ok_or(Trouble::NotFound)?;
    let who = Who::Written(&page);
    let said = json(&Question { who, path: "", key, body: None, patience: PATIENCE }, stop);
    let said = said.map_err(|why| match why {
        Trouble::WrongKey | Trouble::Refused if key.is_none() => Trouble::NeedsKey,
        why => why,
    })?;
    // Some give the list alone.
    let all = said["data"].as_array().or(said.as_array()).ok_or(Trouble::BadAnswer)?;
    Ok(List::of(all.iter().map(model)))
}

/// The form has only the name. Some say more, each under another word. No price is believed: in which money and for how
/// much it is, each says otherwise.
fn model(one: &Value) -> Option<Model> {
    let model = Model::new(one["id"].as_str()?)?;
    Some(Model { title: title(&one["name"]), context: length(one), ..model }.judged(false))
}
