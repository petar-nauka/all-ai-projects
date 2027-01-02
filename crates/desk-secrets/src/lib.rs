//! Keys and passwords of the user of Project Desk: one file that Windows encrypts for him, and a
//! copy for his own hand that clears itself. By his choice a password locks the values, and
//! Windows Hello opens them beside it. Nothing here writes a log. See README.md.
#![cfg(windows)]

mod aead;
mod copied;
mod digits;
mod error;
mod hello;
mod hidden;
mod opened;
mod password;
mod sealed;
mod store;
mod windows_clipboard;

pub use copied::{Clipboard, Copier, Holds, STAYS};
pub use error::SecretError;
pub use hello::Signer;
pub use hidden::Hidden;
pub use opened::Guarded;
pub use password::{Cost, SHORTEST_PASSWORD};
pub use sealed::{seal, unseal};
pub use store::{
    Change, Entry, For, LONGEST_NAME, LONGEST_NOTE, LONGEST_VALUE, Project, State, Store,
};
pub use windows_clipboard::WindowsClipboard;
