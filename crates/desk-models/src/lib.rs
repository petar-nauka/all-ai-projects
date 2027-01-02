//! What a place with models says of itself. Nothing is asked by itself: each request is a call of the one who uses
//! this. What comes from outside is data: it has a limit in size and in time, only names of plain signs pass, and no
//! text of a service is given on, also not in a trouble.
#![cfg(windows)]

mod asked;
mod cloud;
mod kept;
mod local;
mod model;
mod money;
mod place;
mod platform;
mod price;
mod typed;

pub use asked::Trouble;
pub use kept::Kept;
pub use model::{ENOUGH, Fits, List, Model, Tools};
pub use money::{Included, Money};
pub use place::{Checked, Goal, OLLAMA_CLOUD_ID, OLLAMA_HERE_ID, Place, Servers};
pub use platform::{PLATFORMS, Platform};
pub use price::{PRICES_READ_ON, Price};
pub use typed::{NotTyped, Typed};
