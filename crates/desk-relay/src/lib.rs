//! A relay on this computer between a program and a paid model. The program gets an address on
//! 127.0.0.1 and a word that is worth something only here. The key stays with the relay, which answers
//! only the processes that it was told, lets one model of one service through, bounds each answer and
//! counts what it costs. A call of a tool that names a place on the network does not come through.
//! See README.md.
#![cfg(windows)]

mod answer;
mod body;
mod count;
mod http;
mod places;
mod relay;
mod win;

pub use answer::Held;
pub use count::{Count, Price};
pub use desk_web::{Address, Patience, Server};
pub use relay::{Goal, Relay, Rules, Service};
