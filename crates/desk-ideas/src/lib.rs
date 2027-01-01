//! The ideas that the user writes down while he works. Each is kept by the program first, in its
//! data folder; when he has chosen a Markdown file of the project for them, it goes to the end of
//! that file and leaves the data folder only once it was read there. Of a file only its end is
//! written, and only an idea that still stands as it was written is taken out of it.
//!
//! No clock and no window: the hour comes from the caller, and so does the folder of a project.
#![cfg(windows)]

mod file;
mod item;
mod kept;

pub use desk_files::Root;
pub use file::{InFile, Why, has_draft, inside, is_markdown};
pub use item::{Item, LONGEST};
pub use kept::{Draft, FILE, Fault, Idea, Ideas, Kept, Projects, Put};
