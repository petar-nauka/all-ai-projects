//! Where programs are looked for: in the PATH with which Project Desk was started and, after all
//! of it, in what Windows has added since and in the folders of two installers. So whoever has a
//! program now goes on with the same one, and one that was installed a moment ago is found too.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// What comes after the PATH of the start.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Later {
    /// PATH as Windows would give it to a program that starts now: of the computer, of the user.
    pub now: Vec<OsString>,
    /// Folders in which a program is put and which its installer does not name in PATH.
    pub known: Vec<PathBuf>,
}

impl Later {
    /// The two folders below that of the user and that of the data of the programs. By the page of
    /// Claude Code its installer puts it into the first and "doesn't change PATH itself"
    /// (https://code.claude.com/docs/en/troubleshoot-install, read on 2026-12-31); the second was
    /// read in the script that installs Codex, on 2026-12-27.
    pub fn known(user: Option<&Path>, local: Option<&Path>) -> Vec<PathBuf> {
        let claude = user.map(|folder| folder.join(r".local\bin"));
        let codex = local.map(|folder| folder.join(r"Programs\OpenAI\Codex\bin"));
        claude.into_iter().chain(codex).collect()
    }
}

/// `start` as it is, letter for letter, and after it each folder that is not in it yet.
pub fn path(start: &OsStr, later: &Later) -> OsString {
    let mut there: Vec<String> = std::env::split_paths(start).map(|f| name(&f)).collect();
    let now = later.now.iter().flat_map(std::env::split_paths);
    let known = later.known.iter().filter(|f| f.is_dir()).cloned();
    let mut path = start.to_owned();
    for folder in now.chain(known).filter(|f| f.is_absolute()) {
        // In quotes when there is a semicolon in it. With a quotation mark Windows makes no folder.
        let (name, Ok(folder)) = (name(&folder), std::env::join_paths([&folder])) else {
            continue;
        };
        if there.contains(&name) {
            continue;
        }
        if !path.is_empty() {
            path.push(";");
        }
        path.push(folder);
        there.push(name);
    }
    path
}

/// The same for the same folder, however it is written.
fn name(folder: &Path) -> String {
    let name = folder.to_string_lossy().to_lowercase().replace('/', "\\");
    name.trim_end_matches('\\').into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::Client;
    use crate::programs::{find, here};
    use std::fs;

    struct Place(tempfile::TempDir);

    impl Place {
        fn new() -> Self {
            Self(tempfile::tempdir().unwrap())
        }
        /// A folder with these programs in it.
        fn with(&self, folder: &str, programs: &[&str]) -> PathBuf {
            let folder = crate::paths::real(self.0.path()).unwrap().join(folder);
            fs::create_dir_all(&folder).unwrap();
            for one in programs {
                fs::write(folder.join(one), "").unwrap();
            }
            folder
        }
    }

    fn joined(folders: &[&Path]) -> OsString {
        std::env::join_paths(folders).unwrap()
    }

    #[test]
    fn of_two_the_one_of_the_start_is_found_whatever_came_later() {
        let p = Place::new();
        let first = p.with("от старта", &["claude.exe"]);
        let second = p.with("по-късно", &["claude.exe"]);
        let third = p.with(r"потребител\.local\bin", &["claude.exe"]);
        let start = joined(&[&first]);
        let later = Later {
            now: vec![joined(&[&second, &first])],
            known: vec![third.clone()],
        };
        let all = path(&start, &later);
        assert_eq!(all, joined(&[&first, &second, &third]));
        let found = |path: &OsStr| find(Client::ClaudeCode, path).unwrap().program;
        assert_eq!(found(&start), first.join("claude.exe"));
        assert_eq!(found(&all), found(&start));
        let seen = here(&all, &start);
        assert_eq!(seen[0].at, Some(first.join("claude.exe")));
        assert!(!seen[0].later);
    }

    #[test]
    fn one_that_was_installed_later_is_found_and_said_to_be_so() {
        let p = Place::new();
        let start = joined(&[&p.with("празна", &[])]);
        let user = p.with("потребител", &[]);
        let known = Later::known(Some(&user), None);
        let later = Later {
            // Before Git itself stands a command file, as some installers put one.
            now: vec![joined(&[
                &p.with("команди", &["git.cmd"]),
                &p.with("Git", &["git.exe"]),
            ])],
            known,
        };
        // The folder is not there yet, and nothing of it comes into PATH.
        let before = path(&start, &later);
        assert_eq!(std::env::split_paths(&before).count(), 3);
        let bin = p.with(r"потребител\.local\bin", &["claude.exe"]);
        let all = path(&start, &later);
        let seen = here(&all, &start);
        let told: Vec<_> = seen
            .iter()
            .map(|h| (h.what, h.at.clone(), h.later))
            .collect();
        assert_eq!(told[0], ("claude-code", Some(bin.join("claude.exe")), true));
        assert_eq!(told[1], ("codex", None, false));
        assert_eq!((told[2].0, told[2].2), ("git", true));
        assert!(seen.iter().all(|h| h.problem.is_none()));
    }

    #[test]
    fn the_path_of_the_start_stays_letter_for_letter_and_nothing_is_there_twice() {
        let start = OsStr::new(r"C:\A\;;C:\b;relative");
        assert_eq!(path(start, &Later::default()), start);
        let later = Later {
            now: vec![r"c:/a;C:\B\;also-relative;C:\C".into(), r"C:\c\".into()],
            known: vec![r"C:\not there, made up".into()],
        };
        assert_eq!(
            path(start, &later),
            OsStr::new(r"C:\A\;;C:\b;relative;C:\C")
        );
        assert_eq!(path(OsStr::new(""), &later), OsStr::new(r"c:/a;C:\B\;C:\C"));
    }

    #[test]
    fn a_folder_with_a_semicolon_in_its_name_stays_one() {
        let later = Later {
            now: vec![r#"C:\A;"C:\one; two""#.into()],
            known: vec![],
        };
        let all = path(OsStr::new(r"C:\first"), &later);
        let folders: Vec<_> = std::env::split_paths(&all).collect();
        assert_eq!(
            folders,
            [r"C:\first", r"C:\A", r"C:\one; two"].map(PathBuf::from)
        );
    }

    #[test]
    fn what_is_there_and_cannot_be_started_says_why() {
        let p = Place::new();
        let folder = p.with("npm", &[]);
        fs::write(folder.join("codex.cmd"), "@echo off").unwrap();
        let all = joined(&[&folder]);
        let codex = &here(&all, &all)[1];
        assert_eq!(codex.at, Some(folder.join("codex.cmd")));
        assert!(codex.problem.is_some());
    }
}
