//! Says which of the programs are on this computer, their versions, and how each profile
//! would be started: `cargo run -p desk-core --example agents -- <data folder> <project>`.
//! The programs are started only with `--version`. Of the variables it prints the names,
//! and values only for the folders of the profile.

use desk_core::environment;
use desk_core::profile::four_logins;
use desk_core::programs::{Installed, find, warning};
use desk_core::start::{Conversation, Way, describe};
use desk_core::store::Store;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut given = std::env::args_os().skip(1).map(PathBuf::from);
    let (Some(data), Some(project)) = (given.next(), given.next()) else {
        return Err("two folders are needed: the data folder and the folder of a project".into());
    };
    let store = Store {
        root: std::path::absolute(data)?,
    };
    store.prepare(&four_logins())?;
    let path = std::env::var_os("PATH").unwrap_or_default();
    for profile in four_logins() {
        println!("\n{}", profile.label);
        let installed = match find(profile.client, &path) {
            Ok(i) => i,
            Err(e) => {
                println!("  {e}");
                continue;
            }
        };
        match installed.ask_version(&store, std::env::vars_os()) {
            Ok(a) => {
                println!("  version   {} (asked at {})", a.version, a.at_ms);
                if let Some(text) = warning(profile.client, a.version) {
                    println!("  warning   {text}");
                }
            }
            Err(e) => println!("  version   {e}"),
        }
        let new = Conversation::New;
        let s = describe(
            &store,
            &profile,
            &installed,
            &project,
            Way::Terminal,
            &new,
            std::env::vars_os(),
        )?;
        println!("  program   {}", s.program.display());
        println!("  arguments {:?}", s.arguments);
        if let Ok(program) = installed.codex_itself() {
            // The same program without the script of npm before it.
            let direct = Installed {
                program,
                first_arguments: vec![],
                ..installed.clone()
            };
            let asked = direct.ask_version(&store, std::env::vars_os());
            println!("  itself    {}", direct.program.display());
            println!("  says      {:?}", asked.map(|a| a.version.to_string()));
        }
        println!("  folder    {}", s.folder.display());
        let (inherited, own): (Vec<_>, Vec<_>) = s
            .variables
            .iter()
            .partition(|(name, _)| environment::is_passed_on(&name.to_string_lossy()));
        println!("  own       {own:?}");
        println!(
            "  inherited {:?}",
            inherited.iter().map(|v| &v.0).collect::<Vec<_>>()
        );
    }
    Ok(())
}
