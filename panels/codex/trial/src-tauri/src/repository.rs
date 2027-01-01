//! A made-up repository of Git for the scenes with a review, in the folder of the scene.

use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const COMMITS: usize = 24;
const OLD: &str = "По-старо съдържание.\n";

/// `committed` are the files that stand on the disk as in the last commit, `changed` those that
/// stand otherwise. Without a Git on this computer nothing is made, and the scene shows that.
pub fn make(
    folder: &Path,
    committed: &[&str],
    changed: &[&str],
    text: &str,
) -> std::io::Result<()> {
    git(folder, &["init", "-q", "-b", "main"], "")?;
    // The keys of the project are in no repository.
    std::fs::write(folder.join(".git/info/exclude"), ".env\n")?;
    let mut all = String::new();
    for n in 1..=COMMITS {
        let title = format!("Подреждане на снимките, стъпка {n}");
        let at = 1_798_000_000 + n * 3_600;
        all += &format!("commit refs/heads/main\nmark :{n}\n");
        all += &format!("committer Проба <proba@example.com> {at} +0200\n{}", data(&title));
        all += &format!("M 100644 inline дневник.md\n{}", data(&title));
        if n == 1 {
            for (files, text) in [(committed, text), (changed, OLD)] {
                for file in files {
                    all += &format!("M 100644 inline {file}\n{}", data(text));
                }
            }
        }
    }
    for (name, n) in [("опит/по-бързо", 20), ("стара подредба", 3), ("същото", COMMITS)]
    {
        all += &format!("reset refs/heads/{}\nfrom :{n}\n\n", name.replace(' ', "-"));
    }
    git(folder, &["fast-import", "--quiet"], &all)?;
    std::fs::write(folder.join("дневник.md"), format!("Подреждане на снимките, стъпка {COMMITS}"))?;
    git(folder, &["reset", "-q", "--mixed"], "")
}

fn data(text: &str) -> String {
    format!("data {}\n{text}\n", text.len())
}

fn git(folder: &Path, arguments: &[&str], given: &str) -> std::io::Result<()> {
    let mut child = Command::new("git")
        .args(["-c", "core.autocrlf=false", "-C"])
        .arg(folder)
        .args(arguments)
        // Nothing of the settings of the person.
        .env("GIT_CONFIG_GLOBAL", "NUL")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()?;
    if let Some(mut input) = child.stdin.take() {
        input.write_all(given.as_bytes())?;
    }
    if child.wait()?.success() { Ok(()) } else { Err(std::io::Error::other("git refused")) }
}
