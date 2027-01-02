//! Projects that each test makes for itself in the temporary folder. Git gets an empty file as the settings
//! of the user and none of the computer.
// Not every test uses all of it.
#![allow(dead_code)]

use desk_versions::{Ask, Difference, Done, Git, Refused, Versions};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, SystemTime};

pub const ONE: i64 = 7;

pub struct Place {
    pub folder: tempfile::TempDir,
    pub root: PathBuf,
    pub data: PathBuf,
    pub git: Git,
    pub versions: Versions,
}

pub type Whole = BTreeMap<PathBuf, (Vec<u8>, SystemTime)>;

/// Each file below with its bytes and its time.
pub fn whole(folder: &Path) -> Whole {
    let (mut all, mut wait) = (Whole::new(), vec![folder.to_owned()]);
    while let Some(folder) = wait.pop() {
        for entry in fs::read_dir(folder).into_iter().flatten() {
            let entry = entry.unwrap();
            let about = entry.metadata().unwrap();
            if about.is_dir() {
                wait.push(entry.path());
            } else if about.is_file() {
                let bytes = fs::read(entry.path()).unwrap_or_default();
                all.insert(entry.path(), (bytes, about.modified().unwrap()));
            }
        }
    }
    all
}

pub fn git_in(folder: &Path) -> Git {
    let mut git = Git::here();
    git.set("GIT_CONFIG_GLOBAL", folder.join("settings"));
    git.set("GIT_CONFIG_NOSYSTEM", "1");
    // The temporary folder itself may lie in a repository of somebody.
    git.set("GIT_CEILING_DIRECTORIES", folder);
    // On a busy computer the 20 seconds of the program were not enough for many tests at once.
    git.patience = Duration::from_secs(300);
    git
}

pub fn junction(link: &Path, to: &Path) {
    // With "/" in a path without a space `mklink` takes what follows for a switch.
    let [link, to] = [link, to].map(|p| p.components().collect::<std::path::PathBuf>());
    let made = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(link).arg(to).output();
    assert!(made.unwrap().status.success());
}

impl Place {
    /// Not a repository.
    pub fn plain(files: &[(&str, &str)]) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let (root, data) = (folder.path().join("моят проект"), folder.path().join("данни"));
        fs::create_dir(&root).unwrap();
        fs::create_dir(&data).unwrap();
        fs::write(folder.path().join("settings"), "").unwrap();
        let git = git_in(folder.path());
        let versions = Versions::of(&data, &[], git.clone());
        let place = Self { folder, root, data, git, versions };
        for (path, text) in files {
            place.write(path, text);
        }
        place
    }

    /// With one commit that holds these.
    pub fn with(files: &[(&str, &str)]) -> Self {
        let place = Self::plain(files);
        place.run(&["init", "-q", "-b", "главен"]);
        for (name, value) in [
            ("user.name", "Проба"),
            ("user.email", "proba@example.invalid"),
            ("core.autocrlf", "false"),
        ] {
            place.run(&["config", name, value]);
        }
        place.commit();
        place
    }

    pub fn try_run(&self, what: &[&str]) -> Output {
        let mut git = Command::new("git");
        git.arg("-C").arg(&self.root).args(what).env_clear().envs(self.git.variables());
        git.output().unwrap()
    }

    pub fn run(&self, what: &[&str]) -> String {
        let done = self.try_run(what);
        assert!(done.status.success(), "{what:?}: {}", String::from_utf8_lossy(&done.stderr));
        String::from_utf8(done.stdout).unwrap()
    }

    pub fn commit(&self) {
        self.run(&["add", "-A"]);
        self.run(&["commit", "-q", "--allow-empty", "-m", "проба"]);
    }

    pub fn write(&self, path: &str, text: impl AsRef<[u8]>) {
        let path = self.root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub fn remove(&self, path: &str) {
        fs::remove_file(self.root.join(path)).unwrap();
    }

    pub fn junction(&self, name: &str, to: &Path) {
        junction(&self.root.join(name), to);
    }

    pub fn try_keep(&self, ask: &Ask) -> Result<Done, Refused> {
        self.versions.keep(ONE, &self.root, ask, &mut |_| true)
    }

    pub fn keep(&self, name: &str) -> Done {
        self.try_keep(&Ask { name: name.into(), ..Ask::default() }).unwrap()
    }

    pub fn compare(&self, number: u64) -> Difference {
        self.versions.compare(ONE, number, &self.root, &mut |_| true).unwrap()
    }

    pub fn file(&self, number: u64, path: &str) -> Option<Vec<u8>> {
        self.versions.file(ONE, number, path, u64::MAX).unwrap()
    }

    /// All contents of all versions, unpacked.
    pub fn all_bytes(&self) -> Vec<u8> {
        let mut all = vec![];
        for (path, (bytes, _)) in whole(&self.data.join("versions")) {
            if path.extension().is_some() {
                all.extend(bytes);
            } else {
                io::copy(&mut flate2::read::ZlibDecoder::new(&*bytes), &mut all).unwrap();
            }
        }
        all
    }
}
