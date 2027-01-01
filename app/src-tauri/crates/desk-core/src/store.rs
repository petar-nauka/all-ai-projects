use crate::error::DeskError;
use crate::profile::{Client, Profile};
use crate::report::MARKER_FILE;
use std::fs;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::Write;
use std::path::{Path, PathBuf};

/// The folders of the program. The place is given from outside: the user's own
/// `%LOCALAPPDATA%` in the program, a temporary folder in the tests.
#[derive(Debug, Clone)]
pub struct Store {
    pub root: PathBuf,
}

pub const TEST_FOLDERS: [&str; 4] = ["Проба 1", "Проба 2", "Проба 3", "Проба 4"];

impl Store {
    pub fn profiles(&self) -> PathBuf {
        self.root.join("profiles")
    }

    pub fn test_folders(&self) -> PathBuf {
        self.root.join("test-folders")
    }

    /// For the logins that Claude Code keeps outside its settings folder: one folder for
    /// each Claude profile, in place of the one that all of them would share.
    pub fn anthropic(&self) -> PathBuf {
        self.root.join("anthropic")
    }

    /// Where a client is opened only so that the user logs in. No project, and nothing in it.
    pub fn login(&self) -> PathBuf {
        self.root.join("login")
    }

    /// Texts of this project that were not saved. The number of a project is never given again.
    pub fn drafts(&self, project: i64) -> PathBuf {
        self.root.join("drafts").join(folder_name(project))
    }

    /// What the terminals of this project showed. Plain text, with whatever a program printed.
    pub fn terminal_texts(&self, project: i64) -> PathBuf {
        self.all_terminal_texts().join(folder_name(project))
    }

    pub fn all_terminal_texts(&self) -> PathBuf {
        self.root.join("kept").join("terminals")
    }

    /// The conversations with Codex of this project, as they were shown.
    pub fn talk_texts(&self, project: i64) -> PathBuf {
        self.all_talk_texts().join(folder_name(project))
    }

    pub fn all_talk_texts(&self) -> PathBuf {
        self.root.join("kept").join("conversations")
    }

    /// Pictures that were pasted into the terminals of its sessions.
    pub fn pictures(&self, project: i64) -> PathBuf {
        self.root.join("pictures").join(folder_name(project))
    }

    /// The folders of one more account, and its id. `taken` are the ids that are known. A folder
    /// that nobody knows is not given to it either: it can hold a login, as after a return to an
    /// earlier copy of the data.
    pub fn make_account(&self, client: Client, taken: &[String]) -> Result<String, DeskError> {
        // The first two of each program have names in the place of a number.
        for id in (3..).map(|n| format!("{}-{n}", client.begins_id())) {
            let (folder, other) = (self.profiles().join(&id), self.anthropic().join(&id));
            if taken.contains(&id) || other.symlink_metadata().is_ok() {
                continue;
            }
            fs::create_dir_all(self.profiles())?;
            match fs::create_dir(&folder) {
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                made => made?,
            }
            make_marked(&folder, &id)?;
            if client == Client::ClaudeCode {
                fs::create_dir_all(other)?;
            }
            return Ok(id);
        }
        unreachable!("there is always one more number")
    }

    /// Makes what is missing and leaves what is there as it is.
    pub fn prepare(&self, profiles: &[Profile]) -> Result<(), DeskError> {
        for p in profiles {
            make_marked(&self.profiles().join(&p.settings_folder), &p.id)?;
            if p.client == Client::ClaudeCode {
                fs::create_dir_all(self.anthropic().join(&p.settings_folder))?;
            }
        }
        for (i, name) in TEST_FOLDERS.iter().enumerate() {
            make_marked(&self.test_folders().join(name), &format!("test-{}", i + 1))?;
        }
        Ok(())
    }
}

fn folder_name(project: i64) -> String {
    format!("project-{project}")
}

/// A new folder gets a marker that no other folder has. An existing marker is kept.
fn make_marked(folder: &Path, name: &str) -> Result<(), DeskError> {
    fs::create_dir_all(folder)?;
    match fs::File::create_new(folder.join(MARKER_FILE)) {
        Ok(mut f) => Ok(f.write_all(format!("{name}-{:08x}", random() as u32).as_bytes())?),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e.into()),
    }
}

/// Different at each call. Only to tell folders apart, not a secret.
fn random() -> u64 {
    RandomState::new().build_hasher().finish()
}

pub fn read_marker(folder: &Path) -> Option<String> {
    let text = fs::read_to_string(folder.join(MARKER_FILE)).ok()?;
    Some(text.trim().chars().take(80).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::four_logins;
    use std::collections::HashSet;

    #[test]
    fn first_start_makes_eight_folders_with_different_markers_and_keeps_them_after() {
        let t = tempfile::tempdir().unwrap();
        let store = Store {
            root: t.path().join("не съществува още"),
        };
        let all = || -> Vec<_> {
            let p = four_logins()
                .into_iter()
                .map(|p| store.profiles().join(p.settings_folder));
            let f = TEST_FOLDERS.iter().map(|n| store.test_folders().join(n));
            p.chain(f).map(|d| read_marker(&d).unwrap()).collect()
        };
        store.prepare(&four_logins()).unwrap();
        let first = all();
        assert_eq!(first.iter().collect::<HashSet<_>>().len(), 8);
        store.prepare(&four_logins()).unwrap();
        assert_eq!(all(), first);
    }

    #[test]
    fn a_profile_folder_holds_nothing_but_its_marker() {
        let t = tempfile::tempdir().unwrap();
        let store = Store {
            root: t.path().into(),
        };
        store.prepare(&four_logins()).unwrap();
        for p in four_logins() {
            let inside: Vec<_> = fs::read_dir(store.profiles().join(p.settings_folder))
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .collect();
            assert_eq!(inside, [MARKER_FILE]);
        }
    }
}
