//! A conversation with OpenCode, for one project and one paid model. OpenCode never has the key: it
//! asks a relay of ours. It asks a person before a command and before a change. See README.md.
#![cfg(windows)]

mod error;
mod message;
mod names;
pub mod own;
mod quiet;
mod search;
mod session;
mod settings;
mod win;

pub use desk_relay::{Address, Count, Goal, Held, Patience, Price, Server, Service};
pub use error::Error;
pub use message::{Event, HelperState, Permission, Tool, TurnEnd, Works};
pub use names::{is_open as is_read_unasked, keys, secret};
pub use quiet::{is_inside, searches_inside};
pub use search::run as search;
pub use session::{
    After, AsksItself, Before, Begins, CHECKED_VERSION, Holds, Load, Moment, Open, OpenCode, Start,
};
pub use settings::{Model, own_variables};
