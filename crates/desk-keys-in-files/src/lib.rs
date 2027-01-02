//! Which files hold keys, known by their names alone: the one list, for all that asks. It is in
//! `names.json`, which the pages read too; `samples.json` holds both sides to the same answers.

use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `.env` and its kin. Another model does not read it, and nobody is asked.
    Env,
    /// The login of Claude Code or of Codex. It never leaves this computer.
    Login,
    /// Another model reads it only after a question, and it goes nowhere without a tick.
    Surely,
    /// An ordinary file with the name of such a one, as `credentials.ts` and `id_rsa.pub`. Before another
    /// model reads it there is a question, which costs little. Left out of a copy it would be missed.
    Perhaps,
}

/// `*` stands for anything, also for a folder. Case does not count.
#[derive(Debug)]
pub struct Names {
    pub env: Vec<String>,
    /// Of those before them these are not meant. They hold no value.
    pub free: Vec<String>,
    pub logins: Vec<String>,
    /// One with a `/` is a folder and what is in it.
    pub surely: Vec<String>,
    /// Of `surely` these are only perhaps: the half of a key that everybody may have.
    pub open: Vec<String>,
    pub perhaps: Vec<String>,
}

static NAMES: LazyLock<Names> = LazyLock::new(|| {
    let mut all: HashMap<String, Vec<String>> =
        serde_json::from_str(include_str!("../names.json")).expect("names.json");
    let mut of = |kind: &str| all.remove(kind).unwrap_or_else(|| panic!("names.json: {kind}"));
    let names = Names {
        env: of("env"),
        free: of("free"),
        logins: of("logins"),
        surely: of("surely"),
        open: of("open"),
        perhaps: of("perhaps"),
    };
    assert!(all.is_empty(), "names.json: {all:?}");
    names
});

pub fn names() -> &'static Names {
    &NAMES
}

/// Those before which a model is asked about, each once: one that a wider one holds already is left out.
/// For programs that take only such patterns. They compare the whole path, so each has to stand also
/// behind a folder.
pub fn asked() -> impl Iterator<Item = &'static str> {
    let all = || NAMES.logins.iter().chain(&NAMES.surely).chain(&NAMES.perhaps);
    all()
        .filter(move |one| !all().any(|other| other != *one && fits(other, one)))
        .map(String::as_str)
}

/// By the name alone: nothing is opened, and a key that stands in another file is not seen. A login in a
/// folder `.env` is a login: who asks only about the folder asks `in_env`.
pub fn kind(path: &str) -> Option<Kind> {
    let parts = parts(path);
    // A place: the folder, and all behind it.
    let lies = |all: &[String]| {
        all.iter().filter_map(|one| one.split_once('/')).any(|(folder, rest)| {
            (1..parts.len())
                .any(|at| parts[at - 1] == folder && fits_lower(rest, &parts[at..].join("/")))
        })
    };
    let last = parts.last()?;
    if parts.iter().any(|name| NAMES.logins.contains(name)) {
        Some(Kind::Login)
    } else if parts.iter().any(|name| env(name)) {
        Some(Kind::Env)
    } else if (any(&NAMES.surely, last) || lies(&NAMES.surely)) && !any(&NAMES.open, last) {
        Some(Kind::Surely)
    } else {
        let named = |name: &String| any(&NAMES.surely, name) || any(&NAMES.perhaps, name);
        let perhaps = parts.iter().any(named) || lies(&NAMES.surely) || lies(&NAMES.perhaps);
        perhaps.then_some(Kind::Perhaps)
    }
}

/// Whether it is of the `.env` family, or lies in a folder with such a name, whatever else it is.
pub fn in_env(path: &str) -> bool {
    parts(path).iter().any(|name| env(name))
}

fn parts(path: &str) -> Vec<String> {
    // Windows opens the same file by a name with such an end, and by that of a stream of it.
    let plain =
        |part: &str| part.split(':').next().unwrap_or("").trim_end_matches(['.', ' ']).to_owned();
    lower(path).replace('\\', "/").split('/').map(plain).collect()
}

fn any(all: &[String], name: &str) -> bool {
    all.iter().any(|one| fits_lower(one, name))
}

fn env(name: &str) -> bool {
    // `ENV~1` is the short name that Windows may have given to it.
    name.starts_with("env~") || any(&NAMES.env, name) && !any(&NAMES.free, name)
}

/// Whether the whole path is as `what` says.
pub fn fits(what: &str, path: &str) -> bool {
    fits_lower(&lower(what), &lower(path))
}

/// Letter by letter, as the names are written in the list.
pub fn lower(text: &str) -> String {
    text.chars().flat_map(char::to_lowercase).collect()
}

/// The same for two that are in small letters already. A search asks it some hundred times for each file.
pub fn fits_lower(what: &str, path: &str) -> bool {
    let (what, path) = (what.as_bytes(), path.as_bytes());
    // Where the last `*` stands, and from where the path is tried behind it.
    let (mut w, mut p, mut star) = (0, 0, None);
    while p < path.len() {
        if what.get(w) == Some(&b'*') {
            star = Some((w, p));
            w += 1;
        } else if what.get(w) == Some(&path[p]) {
            (w, p) = (w + 1, p + 1);
        } else if let Some((at, from)) = star {
            (w, p) = (at + 1, from + 1);
            star = Some((at, from + 1));
        } else {
            return false;
        }
    }
    what[w..].iter().all(|one| *one == b'*')
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn each_sample_is_what_it_is_said_to_be() {
        let all: BTreeMap<String, Vec<String>> =
            serde_json::from_str(include_str!("../samples.json")).unwrap();
        assert_eq!(all.len(), 5);
        for (said, paths) in all {
            let said = match said.as_str() {
                "env" => Some(Kind::Env),
                "login" => Some(Kind::Login),
                "surely" => Some(Kind::Surely),
                "perhaps" => Some(Kind::Perhaps),
                other => {
                    assert_eq!(other, "none");
                    None
                }
            };
            for path in paths {
                assert_eq!(kind(&path), said, "{path}");
                // A login may lie in such a folder too: below.
                assert!(said == Some(Kind::Login) || in_env(&path) == (said == Some(Kind::Env)));
            }
        }
    }

    #[test]
    fn a_login_in_a_folder_env_is_both() {
        assert_eq!(kind(".env/auth.json"), Some(Kind::Login));
        assert!(in_env(".env/auth.json") && !in_env("a/auth.json"));
    }

    #[test]
    fn what_is_asked_about_leaves_nothing_out_and_says_nothing_twice() {
        let asked: Vec<_> = asked().collect();
        let all = [&NAMES.logins, &NAMES.surely, &NAMES.perhaps];
        for one in all.into_iter().flatten() {
            assert!(asked.iter().any(|wider| fits(wider, one)), "{one}");
        }
        assert!(asked.contains(&"credentials*") && !asked.contains(&"credentials.json"));
        assert!(asked.iter().all(|one| *one == lower(one)));
        assert!(asked.contains(&"auth.json") && asked.contains(&"wp-config.php"));
    }

    #[test]
    fn a_star_is_for_anything() {
        for (what, path) in [
            ("*.pem", "a/b.PEM"),
            ("*ключ*", "МОЯТ КЛЮЧ.md"),
            ("a*b*c", "a-b-b-c"),
            ("*", ""),
            (".ssh/*", ".ssh/a/b"),
        ] {
            assert!(fits(what, path), "{what} {path}");
        }
        for (what, path) in [("*.pem", "a.pem.txt"), ("a*b", "ab-"), ("a", "")] {
            assert!(!fits(what, path), "{what} {path}");
        }
    }
}
