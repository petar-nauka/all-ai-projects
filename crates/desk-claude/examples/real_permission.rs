//! **Only the user runs this, after his "yes": it sends one real message from his subscription.**
//! It asks the Claude Code that is installed for a file, waits for the request for permission and
//! answers nothing. Then the program is ended, and the file must not be there. It is trial 4 of
//! the research.
//!
//! `cargo run --example real_permission -- claude-work`. Without the name of an account it sends
//! nothing.

mod common;

use std::time::Duration;

fn main() {
    common::main_of(|start, out| {
        common::permission(start, out, Duration::from_secs(180), Duration::from_secs(10));
    });
}
