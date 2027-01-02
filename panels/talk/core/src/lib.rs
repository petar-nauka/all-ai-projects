//! What a conversation with any program needs behind its page: the parts that the page draws,
//! the sheet that takes what happens and says what has changed, the copy on the disk, the files
//! and the pictures that a person puts in a message. Nothing here knows which program it is, and
//! nothing here knows about Tauri: both are of the bridge of the panel.

pub mod above;
mod deeds;
pub mod drops;
pub mod files;
mod glance;
pub mod kept;
mod news;
mod queue;
pub mod search;
mod sheet;
mod view;

pub use deeds::{Act, Deed, How, Mark, Outcome, Ran, Stage, Wrote, now, outcome};
pub use glance::{Beside, Field, Glance, Kind, Why, holds_more, other_by_now};
pub use news::{News, Teller};
pub use queue::{Held, Message, Queue, Queued};
pub use sheet::{Changed, Sheet};
pub use view::{
    Ask, By, Change, Drag, Earlier, Entry, Fallen, Fill, Found, LastTurn, Line, Named, NotGiven,
    NotTaken, Nothing, OfServer, Other, Own, Picture, Place, Request, Rests, Search, Sent, Server,
    Spot, Turn, Update, Waits, is_hidden_sign, one_of,
};
