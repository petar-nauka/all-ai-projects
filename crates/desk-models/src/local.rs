//! Ollama on this computer. It is only asked and never started, and no key goes there. Its answers:
//! <https://docs.ollama.com/api-reference/show-model-details>, read on 2027-01-01. Nothing here loads a model.

use crate::asked::{Question, Trouble, Who, count, json, list};
use crate::cloud::tools;
use crate::model::{List, Model};
use crate::price::Price;
use desk_web::{Patience, Server};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::time::{Duration, Instant};

const SHORT: Patience = Patience { step: Duration::from_secs(4), all: Duration::from_secs(8) };
/// For the questions about each model, all together. Who is not reached by then is not known.
const ALL: Duration = Duration::from_secs(12);
/// So many are asked about.
const MOST: usize = 100;
const LONGEST_VERSION: usize = 30;

fn ask(
    server: Server,
    path: &str,
    body: Option<&[u8]>,
    stop: &dyn Fn() -> bool,
) -> Result<Value, Trouble> {
    let said =
        json(&Question { who: Who::Known(server), path, key: None, body, patience: SHORT }, stop);
    said.map_err(|why| if why == Trouble::NoNet { Trouble::NotRunning } else { why })
}

/// A model of the cloud stands in the same list, and a request to it goes on under the login of Ollama itself.
fn is_away(one: &Value) -> bool {
    let name = one["name"].as_str().unwrap_or_default();
    let says = |field: &str| one.get(field).is_some_and(|said| *said != "" && !said.is_null());
    says("remote_host") || says("remote_model") || name.ends_with("cloud")
}

pub(crate) fn models(server: Server, stop: &dyn Fn() -> bool) -> Result<List, Trouble> {
    // First whether it is Ollama that listens there.
    let said = ask(server, "/api/version", None, stop)?;
    let plain = |v: &&str| {
        (1..=LONGEST_VERSION).contains(&v.len())
            && v.bytes().all(|b| b.is_ascii_alphanumeric() || b".-+".contains(&b))
    };
    let version = said["version"].as_str().filter(plain).ok_or(Trouble::BadAnswer)?.to_owned();
    let tags = ask(server, "/api/tags", None, stop)?;
    // The loaded ones, with the length that they were given. It is no harm when this cannot be told.
    let loaded = ask(server, "/api/ps", None, stop).unwrap_or_default();
    let given: HashMap<_, _> = list(&loaded, "models")
        .unwrap_or_default()
        .iter()
        .filter_map(|one| Some((one["name"].as_str()?, count(&one["context_length"])?)))
        .collect();
    let until = Instant::now() + ALL;
    let (mut away, mut here) = (0, Vec::new());
    for one in list(&tags, "models")? {
        if is_away(one) {
            away += 1;
            continue;
        }
        let Some(model) = one["name"].as_str().and_then(Model::new) else {
            here.push(None);
            continue;
        };
        let mut said = Value::Null;
        if here.len() < MOST && Instant::now() < until && !stop() {
            let body = json!({ "model": model.name }).to_string();
            said = ask(server, "/api/show", Some(body.as_bytes()), stop).unwrap_or_default();
        }
        if is_away(&said) {
            away += 1;
            continue;
        }
        let context_here = given.get(model.name.as_str()).copied();
        let model = Model {
            context: longest(&said["model_info"]),
            context_here: context_here.or_else(|| set(&said["parameters"])),
            tools: tools(&said["capabilities"]),
            price: Price::Free,
            ..model
        };
        here.push(Some(model.judged(true)));
    }
    if stop() {
        return Err(Trouble::Stopped);
    }
    Ok(List { version: Some(version), away, ..List::of(here.into_iter()) })
}

/// Whether this one runs here now: to be asked just before a start, for a name can come to mean another model.
pub(crate) fn runs_here(
    server: Server,
    name: &str,
    stop: &dyn Fn() -> bool,
) -> Result<bool, Trouble> {
    let tags = ask(server, "/api/tags", None, stop)?;
    let mut same = list(&tags, "models")?.iter().filter(|one| one["name"] == name).peekable();
    if same.peek().is_none() {
        return Err(Trouble::NotFound);
    }
    if same.any(is_away) {
        return Ok(false);
    }
    let body = json!({ "model": name }).to_string();
    Ok(!is_away(&ask(server, "/api/show", Some(body.as_bytes()), stop)?))
}

/// Under the name of its kind: `gemma4.context_length`.
fn longest(said: &Value) -> Option<u32> {
    let kind = said["general.architecture"].as_str()?;
    count(&said[format!("{kind}.context_length")])
}

/// What the model itself sets: a line `num_ctx 65536` among others.
fn set(said: &Value) -> Option<u32> {
    let mut lines = said.as_str()?.lines().map(str::split_whitespace);
    lines.find_map(|mut words| (words.next()? == "num_ctx").then(|| words.next()?.parse().ok())?)
}
