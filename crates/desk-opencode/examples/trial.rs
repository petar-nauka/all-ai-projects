//! For the trials with the real OpenCode and a made-up model.
//! `work/2026-12-31-opencode-in-window/build/doors.py` drives it, under a watch that ends all of it at
//! the first connection that leaves the computer.
//! It leads only to a port of this computer: the real service cannot be asked with it.

mod orders;

use desk_opencode::{Price, Server};

fn main() {
    let leads = |order: &serde_json::Value| {
        let port = order["port"].as_u64().unwrap() as u16;
        let key = order["key"].as_str().unwrap_or_default().to_owned();
        let model = orders::model("made-up", Price { input: 150, output: 500 }, order);
        (Server::Here(port), key, model)
    };
    orders::run(leads, None);
}
