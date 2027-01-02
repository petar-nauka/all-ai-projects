//! For the short trials with the real OpenCode and the real Ollama, which cost money. Only
//! `work/2026-12-31-opencode-in-window/build/paid.py` drives it, which counts and stops.
//! The key is in a variable, and OpenCode does not get it.

mod orders;

use desk_opencode::{Price, Server};

/// Thousandths of a dollar for a million tokens, read at ollama.com/pricing on 2026-12-31.
const PRICES: [(&str, u32, u32); 7] = [
    ("gpt-oss:20b", 70, 300),
    ("mimo-v2.6-flash", 140, 280),
    ("glm-5.3-flash", 150, 500),
    ("minimax-m3.1-flash", 150, 600),
    ("nemotron-3.5-super", 190, 630),
    ("kimi-k2.7-code", 950, 4000),
    ("glm-5.3", 1400, 4400),
];

fn main() {
    let leads = |order: &serde_json::Value| {
        let named = |one: &&(&str, u32, u32)| order["model"] == one.0;
        let (id, input, output) = PRICES.iter().find(named).expect("a model with a price");
        let key = std::env::var("DESK_TRIAL_KEY").expect("the key");
        let price = Price { input: *input, output: *output };
        (Server::Web("ollama.com"), key, orders::model(id, price, order))
    };
    orders::run(leads, None);
}
