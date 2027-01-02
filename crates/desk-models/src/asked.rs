//! One question, and its whole answer or a trouble.

use desk_web::{
    Address, Ask, End, Patience, Request, Secret, Server, Verb, Waits, ask, ask_address,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;

const NAME: &str = "Project-Desk";
/// A list of OpenRouter was 1 MB on 2027-01-01.
pub(crate) const MOST: usize = 8 * 1024 * 1024;
const LONGEST_KEY: usize = 1024;

/// Why there is no answer. Only a word of ours: what the service said is not given on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Trouble {
    /// Nothing has left the computer: no net, or nobody there.
    NoNet,
    /// Ollama on this computer does not answer.
    NotRunning,
    /// It took too long.
    Late,
    /// The connection broke, or its certificate is not trusted.
    Broken,
    /// 401.
    WrongKey,
    /// 403: the service knows who it is and does not let. Ollama says so of an account that is stopped.
    Refused,
    /// 404: nothing of this kind is at the address.
    NotFound,
    /// 429.
    TooMany,
    /// 5xx.
    ServiceDown,
    /// Anything else that is no such answer, also one that wants to lead elsewhere.
    BadAnswer,
    /// Longer than such an answer can be.
    TooLong,
    /// It cannot be a key: empty, with a space or a letter in it that no key has, or far too long. Not sent.
    BadKey,
    /// It is a key of another service. Not sent.
    KeyOfAnother,
    /// This list is only for who has a key.
    NeedsKey,
    Stopped,
}

/// Who is asked.
#[derive(Clone, Copy)]
pub(crate) enum Who<'a> {
    Known(Server),
    /// The address of the page itself, and not what it stands under.
    Written(&'a Address),
}

pub(crate) struct Question<'a> {
    pub who: Who<'a>,
    /// For a known server. A written address has its own.
    pub path: &'a str,
    pub key: Option<&'a str>,
    /// With one it is a `POST`. Only for a known server.
    pub body: Option<&'a [u8]>,
    pub patience: Patience,
}

pub(crate) const PATIENCE: Patience =
    Patience { step: Duration::from_secs(10), all: Duration::from_secs(30) };

/// A key goes in one line. What was pasted can have spaces and a new line around it.
pub(crate) fn good_key(key: &str) -> Result<&str, Trouble> {
    let key = key.trim();
    let good = (1..=LONGEST_KEY).contains(&key.len()) && key.bytes().all(|b| b.is_ascii_graphic());
    if good { Ok(key) } else { Err(Trouble::BadKey) }
}

pub(crate) fn json(question: &Question, stop: &dyn Fn() -> bool) -> Result<Value, Trouble> {
    let key = question.key.map(good_key).transpose()?;
    let mut body = Vec::new();
    let mut long = false;
    let mut more = |piece: &[u8]| {
        long = body.len() + piece.len() > MOST;
        if !long {
            body.extend_from_slice(piece);
        }
        !long
    };
    let (status, end) = match question.who {
        Who::Known(server) => {
            let request = Request {
                name: NAME,
                path: question.path,
                headers: question.body.map_or(&[], |_| &[("Content-Type", "application/json")]),
                key,
                body: question.body,
            };
            let take = &mut |status: u32, piece: &[u8]| status == 200 && more(piece);
            let answer = ask(server, &request, question.patience, stop, take);
            (answer.status, answer.end)
        }
        Who::Written(address) => {
            let asked = Ask {
                name: NAME,
                verb: Verb::Get,
                headers: &[],
                key: key.map(|value| Secret { header: "Authorization", bearer: true, value }),
                body: &[],
                line: "Retry-After",
            };
            let Patience { step, all } = question.patience;
            let take = &mut |head: &desk_web::Head, piece: &[u8]| head.status == 200 && more(piece);
            let reply = ask_address(address, &asked, Waits { begin: step, step, all }, stop, take);
            (reply.head.map(|head| head.status), reply.end)
        }
    };
    if long {
        return Err(Trouble::TooLong);
    }
    match (status, end) {
        (Some(200), End::Whole) => {}
        (_, End::Stopped) => return Err(Trouble::Stopped),
        (None | Some(200), End::Late) => return Err(Trouble::Late),
        (None, End::NotSent) => return Err(Trouble::NoNet),
        (None | Some(200), _) => return Err(Trouble::Broken),
        (Some(401), _) => return Err(Trouble::WrongKey),
        (Some(403), _) => return Err(Trouble::Refused),
        (Some(404), _) => return Err(Trouble::NotFound),
        (Some(429), _) => return Err(Trouble::TooMany),
        (Some(500..600), _) => return Err(Trouble::ServiceDown),
        (Some(_), _) => return Err(Trouble::BadAnswer),
    }
    let said: Value = serde_json::from_slice(&body).map_err(|_| Trouble::BadAnswer)?;
    if said.is_object() || said.is_array() { Ok(said) } else { Err(Trouble::BadAnswer) }
}

pub(crate) fn list<'a>(said: &'a Value, name: &str) -> Result<&'a [Value], Trouble> {
    said[name].as_array().map(Vec::as_slice).ok_or(Trouble::BadAnswer)
}

/// A count of tokens that can be one.
pub(crate) fn count(said: &Value) -> Option<u32> {
    said.as_u64().and_then(|n| u32::try_from(n).ok()).filter(|n| *n > 0)
}
