//! Ollama in the cloud. Two lists without a key, read on 2027-01-01: `/api/tags` says what a model can, and
//! `/v1/models` how long a conversation it takes.

use crate::asked::{PATIENCE, Question, Trouble, Who, count, json, list};
use crate::model::{List, Model, Tools};
use crate::price::{PRICES_READ_ON, of_ollama};
use desk_web::Server;
use serde_json::Value;
use std::collections::HashMap;

pub(crate) fn models(server: Server, stop: &dyn Fn() -> bool) -> Result<List, Trouble> {
    let ask = |path| {
        let who = Who::Known(server);
        json(&Question { who, path, key: None, body: None, patience: PATIENCE }, stop)
    };
    let (tags, lengths) = (ask("/api/tags")?, ask("/v1/models")?);
    // Beside `data`, the list that every such service has, there is one with more in it.
    let long: HashMap<_, _> = list(&lengths, "models")?
        .iter()
        .filter_map(|one| Some((one["slug"].as_str()?, count(&one["context_window"])?)))
        .collect();
    let all = list(&tags, "models")?.iter().map(|one| {
        let name = one["name"].as_str()?;
        let model = Model::new(name)?;
        let (tools, price) = (tools(&one["capabilities"]), of_ollama(name));
        Some(Model { context: long.get(name).copied(), tools, price, ..model }.judged(false))
    });
    let all = List::of(all);
    Ok(List { prices_read_on: Some(PRICES_READ_ON.into()), ..all })
}

/// By the list of what Ollama says that a model can.
pub(crate) fn tools(said: &Value) -> Tools {
    match said.as_array() {
        Some(all) if all.iter().any(|one| one == "tools") => Tools::Yes,
        Some(all) if !all.is_empty() => Tools::No,
        _ => Tools::Unknown,
    }
}
