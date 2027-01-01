//! The file half of Project Desk. See README.md.
#![cfg(windows)]

mod bin;
mod drafts;
mod error;
mod explorer;
mod inside;
mod list;
mod picture;
mod root;
mod save;
mod search;
mod text;
mod watch;

pub use bin::{Bin, Goes, NotGone, NotTaken};
pub use drafts::{Draft, DraftLimits, DraftList, Drafted, Drafts};
pub use error::FileError;
pub use explorer::{open_in_explorer, show_in_explorer};
pub use inside::{FoundInside, Line, TextSearch, TextSearchEnd};
pub use list::{Entry, Kind, Listing};
pub use picture::About;
pub use root::Root;
pub use search::{DEFAULT_SKIP, Found, Search, SearchEnd};
pub use text::{Encoding, LineEndings, Opened, TextFile, Version, View, WhyViewOnly};
pub use watch::{Change, Stamp, Watch, Watched};
