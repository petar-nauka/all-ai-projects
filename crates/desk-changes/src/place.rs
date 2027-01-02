//! What of a project may be read, by its path.

use crate::Side;
use desk_keys_in_files::in_env;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

/// `.env` and its kin, by the one list. A folder with such a name hides what is in it.
pub fn secret(path: &Path) -> bool {
    in_env(&path.to_string_lossy())
}

/// Whether the path has only plain names, none of which leads up or to a hidden stream.
pub fn plain(path: &str) -> bool {
    !path.is_empty()
        && !path.contains([':', '\0', '\n'])
        && Path::new(path).components().all(|part| matches!(part, Component::Normal(_)))
}

/// The real path of a file that lies in the project and may be read, or what to say of it.
pub fn real(project: &Path, path: &str) -> Result<PathBuf, Side> {
    let failed = |e: std::io::Error| match e.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => Side::None,
        _ => Side::Closed,
    };
    let root = project.canonicalize().map_err(failed)?;
    // From the real root, because only its form allows long paths.
    let full = root.join(path.replace('/', "\\"));
    let link = fs::symlink_metadata(&full).map_err(failed)?.is_symlink();
    let real = full.canonicalize().map_err(if link { |_| Side::Link } else { failed })?;
    let Ok(within) = real.strip_prefix(&root) else { return Err(Side::Outside) };
    if secret(within) {
        return Err(Side::Secret);
    }
    match link {
        true => Err(Side::Link),
        false => Ok(real),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_is_known_by_its_name() {
        for path in [
            ".env",
            "a/.env",
            ".ENV",
            "prod.env",
            ".env.local",
            ".env.example.bak",
            ".env. ",
            ".env/a",
            ".env/auth.json",
        ] {
            assert!(secret(Path::new(path)), "{path}");
        }
        for path in [".env.example", ".environment", "env", ".envrc", ".npmrc"] {
            assert!(!secret(Path::new(path)), "{path}");
        }
    }

    #[test]
    fn only_plain_names_are_taken() {
        assert!(plain("а б/в.md"));
        for path in ["", "..", "a/../b", "./a", "/a", "\\a", "C:\\a", "C:a", "a:b", "\\\\x\\y\\a"] {
            assert!(!plain(path), "{path}");
        }
    }
}
