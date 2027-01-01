//! What is of OpenCode alone in a conversation that is kept on the disk. How it is written and read is
//! in `desk_talk::kept`.

use crate::view::{Open, Own};
use desk_talk::kept::{self, Form};
use std::io;
use std::path::Path;

pub(crate) use desk_talk::kept::{KeptError, body};

/// Never changed: the conversations that the person has are found and read by it.
pub(crate) const FORM: Form = Form { name: "opencode", first: "desk-opencode-kept 1" };

/// Nobody is logged in: the key belongs to the window, and no word of it is kept.
pub(crate) type Head = kept::Head<(), Open>;
pub(crate) type Kept = kept::Kept<(), Open, Own>;

/// Removes every kept conversation in this folder, and the folder when nothing else is in it.
pub fn remove_kept(folder: &Path) -> io::Result<()> {
    kept::remove_kept(folder, FORM)
}

/// Whether a conversation with OpenCode is kept in this folder for this place.
pub fn is_kept(folder: &Path, place: &str) -> bool {
    kept::is_kept(folder, place, FORM)
}
