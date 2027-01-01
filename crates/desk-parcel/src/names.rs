//! What the names of files say: which path stays in its place, what looks like a key, and what
//! the programs make again by themselves.

use serde::Serialize;
use std::path::Path;

/// In one name, in the units that Windows counts.
const LONGEST: usize = 255;
const CACHES: [&str; 8] = [
    "node_modules",
    "__pycache__",
    ".cache",
    ".pytest_cache",
    ".mypy_cache",
    ".ruff_cache",
    ".parcel-cache",
    ".turbo",
];
const LOGINS: [&str; 2] = [".credentials.json", "auth.json"];
const KEYS: [&str; 13] = [
    "id_rsa",
    "id_dsa",
    "id_ecdsa",
    "id_ed25519",
    ".npmrc",
    ".pypirc",
    ".netrc",
    "_netrc",
    ".git-credentials",
    ".htpasswd",
    "wp-config.php",
    "secrets.desk",
    "secrets.desk.new",
];
const KEY_ENDS: [&str; 8] = ["pem", "key", "ppk", "pfx", "p12", "jks", "keystore", "kdbx"];
/// `secrets.rs` is a part of a program, and `secrets.yaml` holds the secrets themselves.
const DATA_ENDS: [&str; 10] =
    ["json", "yaml", "yml", "toml", "ini", "env", "txt", "xml", "conf", "cfg"];

/// Whether Windows reads this path as exactly these names, one inside the other. `/` parts them.
pub fn plain(path: &str) -> bool {
    path.split('/').all(plain_name)
}

fn plain_name(name: &str) -> bool {
    !name.is_empty()
        && !name.ends_with(['.', ' '])
        && !name.starts_with(' ')
        && !name.chars().any(|c| c.is_control() || r#"<>:"\|?*"#.contains(c))
        && name.encode_utf16().count() <= LONGEST
        && !device(name)
        && !short_git(name)
}

/// `CON` and its kin are devices with any end after them: `nul.txt` too.
fn device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default().trim_end().to_uppercase();
    let numbered = ["COM", "LPT"].iter().any(|port| {
        stem.strip_prefix(port).is_some_and(|n| {
            let mut n = n.chars();
            matches!((n.next(), n.next()), (Some('0'..='9' | '¹' | '²' | '³'), None))
        })
    });
    numbered || ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&stem.as_str())
}

/// The short name that Windows itself may have given to `.git`.
fn short_git(name: &str) -> bool {
    let name = name.to_lowercase();
    name.strip_prefix("git~")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Two paths that Windows takes for one are the same here.
pub fn folded(path: &str) -> String {
    // Windows changes letter by letter: one that would become two letters stays.
    let one = |c: char| {
        let mut large = c.to_uppercase();
        match (large.next(), large.next()) {
            (Some(only), None) => only,
            _ => c,
        }
    };
    path.chars().map(one).collect()
}

/// Whether some name in the path is that of a login. Such a file never goes out.
pub fn login(path: &str) -> bool {
    names(path).any(|name| LOGINS.contains(&name.as_str()))
}

/// Whether some name in the path looks like a key or a password. The file is not opened for it.
pub fn key(path: &str) -> bool {
    names(path).any(|name| {
        let (begin, end) = name.rsplit_once('.').unwrap_or((&name, ""));
        let json = |begins: &str| end == "json" && begin.starts_with(begins);
        name == ".env"
            || (name.starts_with(".env.") && name != ".env.example")
            || KEYS.contains(&name.as_str())
            || (!begin.is_empty() && KEY_ENDS.contains(&end))
            || (begin == "secrets" && DATA_ENDS.contains(&end))
            // The file of our own keys, put aside: `secrets.locked-1.desk`.
            || (begin.starts_with("secrets.") && end == "desk")
            || ["credentials", "client_secret", "service-account", "service_account"]
                .into_iter()
                .any(json)
    })
}

/// Whether a file with this path goes out, and its draft with it. By the name alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Goes {
    Always,
    /// It looks like a key: only when he said so for it.
    WithTick,
    /// It is a login.
    Never,
}

pub fn goes(path: &str) -> Goes {
    match () {
        () if login(path) => Goes::Never,
        () if key(path) => Goes::WithTick,
        () => Goes::Always,
    }
}

fn names(path: &str) -> impl Iterator<Item = String> {
    // Windows opens the same file by a name with such an end.
    path.split('/').map(|name| name.trim_end_matches(['.', ' ']).to_lowercase())
}

/// Whether this folder holds only what programs make again.
pub fn made_again(folder: &Path) -> bool {
    let name = folder.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    let beside = |file: &str| folder.with_file_name(file).is_file();
    let inside = |file: &str| folder.join(file).is_file();
    match name.as_str() {
        "target" => beside("Cargo.toml") || inside("CACHEDIR.TAG"),
        "dist" => beside("package.json"),
        "venv" | ".venv" => inside("pyvenv.cfg"),
        name => CACHES.contains(&name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn a_path_of_ordinary_names_is_plain() {
        for path in [
            "а.md",
            "Водород и климат/план 2026.md",
            ".gitignore",
            "a/b/c",
            "con-1.txt",
            "~a",
            "a~b",
        ] {
            assert!(plain(path), "{path}");
        }
    }

    #[test]
    fn a_name_that_leads_away_or_that_windows_reads_otherwise_is_not() {
        for path in [
            "",
            "/",
            "/a",
            "a/",
            "a//b",
            ".",
            "..",
            "../a",
            "a/../b",
            "a/./b",
            r"a\b",
            r"..\a",
            "C:/a",
            "C:a",
            "a.txt:b",
            "a.txt::$DATA",
            "a.",
            "a ",
            "a./b",
            " /a",
            "CON",
            "con",
            "a/Nul.txt",
            "aux.tar.gz",
            "COM1",
            "lpt9.log",
            "COM¹",
            "conin$",
            "CONOUT$",
            "nul .txt",
            "a\0b",
            "a\nb",
            "a*b",
            "a?b",
            "a\"b",
            "a<b",
            "a>b",
            "a|b",
            "GIT~1/hooks/x",
            "a/git~2",
        ] {
            assert!(!plain(path), "{path:?}");
        }
        assert!(plain(&"я".repeat(255)));
        assert!(!plain(&"я".repeat(256)));
    }

    #[test]
    fn names_that_differ_only_in_case_are_one() {
        assert_eq!(folded("Път/ПЛАН.md"), folded("път/план.MD"));
        assert_ne!(folded("план.md"), folded("плана.md"));
        assert_ne!(folded("straße"), folded("strasse"), "Windows keeps these apart");
    }

    #[test]
    fn a_key_is_known_by_its_name_in_any_folder() {
        for path in [
            ".env",
            "a/.ENV",
            ".env.local",
            ".env.example.bak",
            ".env. ",
            ".env/a",
            "server.pem",
            "a.KEY",
            "x.ppk",
            "x.pfx",
            "x.p12",
            "пароли.kdbx",
            "id_rsa",
            "id_ed25519",
            ".npmrc",
            ".netrc",
            ".git-credentials",
            "credentials.json",
            "credentials-2.json",
            "client_secret_1.json",
            "service-account.json",
            "secrets.yaml",
            "secrets.desk",
            "secrets.desk.new",
            "a/secrets.locked-1.desk",
            "secrets.not-opened-2.desk",
            "сайт/wp-config.php",
        ] {
            assert!(key(path), "{path}");
        }
        for path in [
            ".env.example",
            ".environment",
            "env",
            "a.env",
            "id_rsa.pub",
            "secrets.rs",
            "secrets/a.md",
            "shop.desk",
            "ключове.md",
            "keys.ts",
            "credentials.md",
            "package.json",
        ] {
            assert!(!key(path), "{path}");
        }
    }

    #[test]
    fn a_login_is_known_too() {
        for path in [".credentials.json", "a/AUTH.json", "auth.json"] {
            assert!(login(path), "{path}");
        }
        assert!(!login("author.json"));
    }

    #[test]
    fn a_folder_is_left_out_only_when_a_program_makes_it_again() {
        let t = tempfile::tempdir().unwrap();
        let folder = |name: &str| {
            let folder = t.path().join(name);
            fs::create_dir_all(&folder).unwrap();
            folder
        };
        for name in ["node_modules", "a/__pycache__", ".cache", ".turbo"] {
            assert!(made_again(&folder(name)), "{name}");
        }
        for name in ["Клиенти/target", "сайт/dist", "venv", "бележки"] {
            assert!(!made_again(&folder(name)), "{name}: these are the user's own");
        }
        fs::write(t.path().join("Клиенти/Cargo.toml"), "").unwrap();
        fs::write(t.path().join("сайт/package.json"), "").unwrap();
        fs::write(t.path().join("venv/pyvenv.cfg"), "").unwrap();
        for name in ["Клиенти/target", "сайт/dist", "venv"] {
            assert!(made_again(&folder(name)), "{name}");
        }
        let marked = folder("общо/target");
        fs::write(marked.join("CACHEDIR.TAG"), "").unwrap();
        assert!(
            made_again(&marked),
            "cargo marks its folder also when it is not beside a Cargo.toml"
        );
    }

    #[test]
    fn every_cache_that_the_search_skips_is_left_out() {
        let t = tempfile::tempdir().unwrap();
        for name in ["Cargo.toml", "package.json"] {
            fs::write(t.path().join(name), "").unwrap();
        }
        for name in desk_files::DEFAULT_SKIP.iter().filter(|name| **name != ".git") {
            fs::create_dir(t.path().join(name)).unwrap();
            assert!(made_again(&t.path().join(name)), "{name}");
        }
    }
}
