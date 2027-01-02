//! The orders of both trial programs: they come as lines of JSON on the input, and events go out the
//! same way.

use desk_opencode::{
    Before, Event, Goal, Model, Open, OpenCode, Patience, Price, Server, Service, Start,
};
use serde_json::{Value, json};
use std::io::{BufRead, Write, stdin, stdout};
use std::thread;
use std::time::{Duration, Instant};

pub fn tell(what: &Value) {
    let mut out = stdout().lock();
    writeln!(out, "{what}").and_then(|()| out.flush()).unwrap();
}

fn said(event: &Event) -> Value {
    match event {
        Event::Text { text, helper } => json!({ "text": text, "helper": helper }),
        Event::Tool(tool) => json!({
            "tool": tool.id, "name": tool.name, "title": tool.title, "status": tool.status, "helper": tool.helper,
        }),
        Event::Permission(p) => json!({
            "permission": p.id, "name": p.tool.name, "title": p.tool.title, "kind": p.tool.kind,
            "input": p.tool.input, "content": p.tool.content, "places": p.tool.places, "helper": p.tool.helper,
        }),
        Event::PermissionGone(id) => json!({ "gone": id }),
        Event::Helper { id, title, state } => {
            json!({ "child": id, "title": title, "state": format!("{state:?}") })
        }
        Event::TurnEnded(end) => json!({ "ended": format!("{end:?}") }),
        Event::Works(w) => {
            json!({ "works": [w.turn, w.asks, w.commands, w.waits, w.helpers], "idle": w.is_idle() })
        }
        Event::Count(c) => json!({
            "count": [c.counted, c.into, c.out, c.cost], "running": c.running, "unknown": c.unknown,
            "at_most": c.unknown_at_most, "refused": [c.refused, c.last_refusal.unwrap_or(0)],
        }),
        Event::Managed(what) => json!({ "managed": what }),
        Event::NoSearch => json!({ "no_search": true }),
        Event::Strayed => json!({ "strayed": true }),
        Event::Held(why) => json!({ "held": format!("{why:?}") }),
        other => json!({ "other": format!("{other:?}") }),
    }
}

/// `leads` gives where the relay asks and with which key, for an order to open. `before`: as in [`Start`].
pub fn run(leads: impl Fn(&Value) -> (Server, String, Model), before: Option<Before>) {
    let mut open: Option<OpenCode> = None;
    for line in stdin().lock().lines() {
        let order: Value = serde_json::from_str(&line.unwrap()).unwrap();
        let text = |name: &str| order[name].as_str().unwrap_or_default().to_owned();
        let begun = Instant::now();
        let done = match text("do").as_str() {
            "open" => {
                let (to, key, model) = leads(&order);
                let start = Start {
                    program: text("program").into(),
                    project: text("project").into(),
                    data: text("data").into(),
                    variables: std::env::vars_os().collect(),
                    model,
                    to: Service::new("Ollama", Goal::Known(to, "/v1/chat/completions".into())),
                    key: Some(key),
                    servers: serde_json::Map::new(),
                    answer: Patience {
                        step: Duration::from_secs(60),
                        all: Duration::from_secs(600),
                    },
                    patience: Duration::from_secs(60),
                    before: before.clone(),
                    search: order["search"].as_str().map(Into::into),
                };
                let what = match text("again") {
                    id if id.is_empty() => Open::New,
                    id => Open::Again(id),
                };
                // A folder that stands for `C:\ProgramData`, which no trial may touch.
                let system = std::path::PathBuf::from(text("system"));
                OpenCode::open_in_trial(start, &what, &system).map(|(one, events)| {
                    thread::spawn(move || events.iter().for_each(|event| tell(&said(&event))));
                    open = Some(one);
                })
            }
            "send" => open.as_ref().unwrap().send(&text("text")),
            "answer" => {
                open.as_ref().unwrap().answer(order["id"].as_u64().unwrap(), order["yes"] == true)
            }
            "stop" => {
                open.as_ref().unwrap().stop();
                Ok(())
            }
            "close" => {
                open = None;
                Ok(())
            }
            other => panic!("{other}"),
        };
        tell(&json!({
            "done": order["do"],
            "error": done.err().map(|e| format!("{e:?}")),
            "took": begun.elapsed().as_secs_f64(),
            "conversation": open.as_ref().map(OpenCode::conversation),
        }));
    }
}

pub fn model(id: &str, price: Price, order: &Value) -> Model {
    let number = |name: &str, or: u64| order[name].as_u64().unwrap_or(or) as u32;
    Model {
        id: id.into(),
        price: Some(price),
        context: number("context", 200_000),
        output: number("output", 32_000),
    }
}
