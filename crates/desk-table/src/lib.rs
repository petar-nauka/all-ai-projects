//! A table: one Markdown file of a project that holds a question, the rules, who sits, and what
//! each seat wrote in its turn. And independent opinions: one question to several at once. See README.md.
#![cfg(windows)]

mod clock;
mod compare;
mod cover;
mod error;
mod kept;
mod marks;
mod opinion_words;
mod opinions;
mod paper;
mod tables;
mod words;

pub use clock::Now;
pub use compare::{Outside, compare, hashes};
pub use cover::COVER;
pub use error::TableError;
pub use opinion_words::{Line as ComparisonLine, MOST, Quote};
pub use opinions::{AskedView, ComparisonView, OpinionView, OpinionsRow, OpinionsView, Who, Why};
pub use paper::{Kind, Paper, Seat, Section};
pub use tables::{
    Handing, LONG, Project, Row, SeatView, SectionView, Session, Strayed, Tables, TurnView, View,
};
pub use words::{FOLDER, Prepared};
