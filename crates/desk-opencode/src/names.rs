//! Which files OpenCode may not read, and which only after a question: for its reading, in `settings.rs`, and
//! for its searching, in `search.rs`. The names are those of `desk-keys-in-files`, the one list. The window
//! takes them from here also for another model inside Claude Code: `kept_from_it` in `other_models.rs`.

pub use desk_keys_in_files::asked as keys;
use desk_keys_in_files::{fits_lower, kind, lower, names};
use std::sync::LazyLock;

/// What is never read, and what of it is free all the same. The last that fits decides. `.env::$DATA` is for
/// Windows the same file as `.env`, and so is `ENV~1`, its short name.
pub fn secret() -> impl Iterator<Item = (&'static str, &'static str)> {
    let all = |names: &'static [String], effect| names.iter().map(move |one| (&**one, effect));
    let names = names();
    all(&names.env, "deny")
        .chain(all(&names.free, "allow"))
        .chain([("*::*", "deny"), ("*~*", "deny")])
}

/// Files that hold keys by custom. They are asked for: to read one sends it to the service. OpenCode
/// compares the whole path without case, so each stands also behind a folder.
pub fn asks_first() -> impl Iterator<Item = String> {
    let behind = |name: &str| (!name.starts_with('*')).then(|| format!("*/{name}"));
    keys().flat_map(move |name| [Some(name.to_owned()), behind(name)]).flatten()
}

/// Whether it is read without a question, by its name alone.
pub fn is_open(path: &str) -> bool {
    // A search asks this of each file.
    static ASKED: LazyLock<Vec<String>> = LazyLock::new(|| asks_first().collect());
    let path = lower(path).replace('\\', "/");
    let named = secret().filter(|(what, _)| fits_lower(what, &path)).last();
    named.is_none_or(|(_, effect)| effect == "allow")
        // OpenCode lets a `*` stand for a folder too, and so asks about more than the list means.
        && !ASKED.iter().any(|what| fits_lower(what, &path))
        && kind(&path).is_none()
}
