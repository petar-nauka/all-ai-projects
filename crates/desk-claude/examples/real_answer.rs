//! **Only the user runs this, after his "yes": it sends one real message from his subscription.**
//! It sends one short text to the Claude Code that is installed, with an account of Project Desk,
//! and shows what came back. It is trial 1 of the research.
//!
//! `cargo run --example real_answer -- claude-work`. Without the name of an account it sends
//! nothing.

mod common;

use std::time::Duration;

fn main() {
    common::main_of(|start, out| common::answer(start, out, Duration::from_secs(180)));
}
