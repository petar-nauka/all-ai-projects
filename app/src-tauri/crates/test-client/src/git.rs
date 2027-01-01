//! As `git.exe` first in the PATH of a trial: writes down what the window asked of Git, one line
//! of JSON with the arguments for each question, and lets the real Git answer it. So a trial sees
//! how often Git was asked, and that nothing but reading was asked.

use std::fs::OpenOptions;
use std::io::Write;
use std::process::Command;

/// The program of the real Git, and the file for what was asked.
const REAL: &str = "TRIAL_REAL_GIT";
const ASKED: &str = "TRIAL_GIT_ASKED";

pub fn is_asked() -> bool {
    let me = std::env::current_exe().unwrap_or_default();
    me.file_stem()
        .is_some_and(|name| name.eq_ignore_ascii_case("git"))
}

/// Answers with the exit code of the real one.
pub fn pass_on() -> Result<i32, Box<dyn std::error::Error>> {
    let real = std::env::var_os(REAL).ok_or("TRIAL_REAL_GIT is not set")?;
    let asked = std::env::var_os(ASKED).ok_or("TRIAL_GIT_ASKED is not set")?;
    let said: Vec<_> = std::env::args_os().skip(1).collect();
    let line: Vec<_> = said.iter().map(|a| a.to_string_lossy()).collect();
    // In one piece: several can run at the same time.
    let line = format!("{}\n", serde_json::to_string(&line)?);
    let mut file = OpenOptions::new().create(true).append(true).open(asked)?;
    file.write_all(line.as_bytes())?;
    let end = Command::new(real).args(said).status()?;
    Ok(end.code().unwrap_or(1))
}
