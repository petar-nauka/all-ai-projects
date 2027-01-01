//! Fills an empty data folder with projects, for a trial of the window without the folder
//! dialog: `cargo run -p desk-core --example seed -- <data folder> <folder with folders>`.
//! It uses the same code as the program and refuses the same things. `TRIAL_LOOK` holds an
//! `Appearance` in JSON, as if the user had chosen it.
//!
//! With the test client as a third argument, somebody who does not exist is logged in with
//! each account, unless the trial has written who, and is confirmed: a trial of other
//! things is then not asked about the account.

use desk_accounts::Now;
use desk_core::accounts::Heard;
use desk_core::profile::{Client, Profile, four_logins};
use desk_core::projects::Projects;
use desk_core::store::Store;
use std::error::Error;
use std::path::Path;
use std::process::Command;

fn main() -> Result<(), Box<dyn Error>> {
    let mut given = std::env::args_os().skip(1);
    let (Some(data), Some(folders)) = (given.next(), given.next()) else {
        return Err("two folders are needed: the data folder and the folder with projects".into());
    };
    std::fs::create_dir_all(&data)?;
    let mut projects = Projects::open(Path::new(&data))?;
    let mut names: Vec<_> = std::fs::read_dir(&folders)?
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .map(|e| e.path())
        .collect();
    names.sort();
    let ids = names
        .iter()
        .map(|p| projects.add(p))
        .collect::<Result<Vec<_>, _>>()?;
    projects.set_tabs(&ids, None)?;
    if let Ok(look) = std::env::var("TRIAL_LOOK") {
        projects.set_appearance(serde_json::from_str(&look)?)?;
    }
    if let Some(client) = given.next() {
        let store = Store { root: data.into() };
        store.prepare(&four_logins())?;
        for profile in four_logins() {
            let home = store.profiles().join(&profile.settings_folder);
            projects.confirm(&profile.id, &log_in(&client, &profile, &home)?, 1)?;
        }
    }
    println!("{} projects, all open", ids.len());
    Ok(())
}

fn log_in(client: &std::ffi::OsStr, profile: &Profile, home: &Path) -> Result<Now, Box<dyn Error>> {
    let (variable, file) = match profile.client {
        Client::ClaudeCode => ("CLAUDE_CONFIG_DIR", home.join("login.json")),
        Client::Codex => ("CODEX_HOME", home.join("account.json")),
        Client::OpenCode => return Err("nobody logs in in OpenCode".into()),
    };
    let run = |arguments: &[&str]| {
        Command::new(client)
            .args(arguments)
            .env_remove("CLAUDE_CONFIG_DIR")
            .env_remove("CODEX_HOME")
            .env(variable, home)
            .output()
    };
    if !file.exists() {
        let who = if profile.id.ends_with("work") {
            "boris"
        } else {
            "ana"
        };
        run(&["--log-in", who])?;
    }
    let now = match profile.client {
        Client::ClaudeCode => {
            let answer = run(&["auth", "status", "--json"])?.stdout;
            // The trials count the questions of the window, not this one.
            std::fs::remove_file(home.join("asked.txt"))?;
            Heard::claude(&String::from_utf8(answer)?, home).now
        }
        Client::Codex => Heard::codex(&std::fs::read_to_string(file)?).now,
        Client::OpenCode => unreachable!("refused above"),
    };
    match now {
        Now::Login(_) => Ok(now),
        _ => Err(format!("nobody is logged in with {}", profile.id).into()),
    }
}
