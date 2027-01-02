//! What a conversation with Codex outside a terminal is opened with. The page names a
//! session; the program, the folder, the variables and the account come from here. That of
//! Claude Code is in `talks_of_claude.rs`.

use crate::terminals::{Wanted, wanted};
use crate::{Desk, answer, board, limits, path};
use desk_conversation::{Act, Approvals, Choice, Deed, Me, Start, Told, What};
use desk_core::error::DeskError;
use desk_core::profile::Client;
use desk_core::sessions::{ChosenModel, ToStart, prepare};
use desk_core::start::{Conversation, Way};
use std::path::PathBuf;
use std::time::Duration;
use tauri::AppHandle;

/// In the data: what the user has answered about the settings that a project has for Codex.
pub const FOLDERS: &str = "codex-folders";
/// The same, that the user has let in a Codex that was not tried.
pub const UNTRIED: &str = "codex-untried";
/// For one answer of Codex. Its first start after an update took 10 seconds here.
const PATIENCE: Duration = Duration::from_secs(40);

/// How the program presents itself to Codex, which passes it on to OpenAI.
pub fn me() -> Me {
    Me {
        name: "project-desk".into(),
        title: desk_words::NAME.into(),
        version: env!("CARGO_PKG_VERSION").into(),
    }
}

/// Nothing for a name that is no session, for a session in a terminal, and for one that may
/// not start; the page has the reason from `plan_session`. Which account may work is asked
/// by the bridge, with the server that this opens: see `accounts::lets_talk`.
pub fn conversation(desk: &Desk, name: &str) -> Option<What> {
    let Wanted::Session(id) = wanted(name)? else {
        return None;
    };
    let (what, may) = to_open(desk, id)?;
    if what.way != Way::Conversation || what.profile.client != Client::Codex {
        return None;
    }
    let start = match may.and_then(|()| {
        prepare(
            &desk.launcher.store,
            &what,
            &path(),
            crate::network::parent(),
        )
    }) {
        Ok(start) => start,
        // An empty path starts nothing: the panel shows what was kept, and asks here again.
        Err(why) if only_shown(&what, &why) => {
            return Some(What {
                project: what.folder.clone(),
                start: Start {
                    program: PathBuf::new(),
                    first_arguments: vec![],
                    folder: what.folder,
                    variables: vec![],
                    patience: PATIENCE,
                },
                approvals: Some(Approvals::OnRequest),
                sandbox: None,
                model: None,
                conversation: match what.conversation {
                    Conversation::Return(id) => Some(id),
                    _ => None,
                },
            });
        }
        Err(_) => return None,
    };
    let mut first_arguments = desk.secret_uses.servers(desk, id).arguments();
    let uses = &desk.secret_uses;
    uses.tell(desk, id, Client::Codex, &mut first_arguments);
    Some(What {
        project: start.folder.clone(),
        start: Start {
            program: start.program,
            // The library itself adds the one that the plan shows, `app-server`, after these.
            first_arguments,
            folder: start.folder,
            variables: start.variables,
            patience: PATIENCE,
        },
        // As in a terminal: Codex asks before what it may not do by itself. That the person
        // answers is said by the panel at every opening.
        approvals: Some(Approvals::OnRequest),
        // Left to the settings of the account, in which Project Desk sets nothing.
        sandbox: None,
        // What was chosen for this session goes with the next turn: see `kept`.
        model: None,
        conversation: start.conversation,
    })
}

/// The session, and whether its account may work now. When it may not, its text is still read.
pub fn to_open(desk: &Desk, id: i64) -> Option<(ToStart, Result<(), DeskError>)> {
    let projects = desk.projects().ok()?;
    match projects.to_start(id) {
        Ok(what) => Some((what, Ok(()))),
        Err(why) => Some((projects.to_show(id).ok()?, Err(why))),
    }
}

/// An earlier conversation whose program is not on this computer now, or any whose account may not
/// work: it can still be read.
pub fn only_shown(what: &ToStart, why: &DeskError) -> bool {
    use DeskError::{AccountNotAllowed, AccountOffTheList, CopyGone, OtherModelOfFile};
    if matches!(
        why,
        AccountOffTheList(_) | AccountNotAllowed | OtherModelOfFile
    ) {
        // One from another computer has no number here.
        return what.way == Way::Conversation;
    }
    what.way == Way::Conversation
        && what.conversation != Conversation::New
        && matches!(
            why,
            DeskError::NotInstalled(_) | DeskError::ProgramGone(_) | CopyGone
        )
}

/// The model that was chosen for the session of this place. One that has none begins with that
/// of Codex, and not with the choice of another session.
pub fn kept(desk: &Desk, place: &str) -> Choice {
    let Some(Wanted::Session(id)) = wanted(place) else {
        return Choice::default();
    };
    let kept = desk.projects().ok().and_then(|p| p.model(id).ok());
    let ChosenModel { model, effort } = kept.unwrap_or_default();
    Choice { model, effort }
}

/// Keeps a new choice, also none, beside its session. When it cannot be kept, it holds until
/// the conversation is closed.
pub fn chosen(desk: &Desk, place: &str, choice: &Choice) {
    if let Some(Wanted::Session(id)) = wanted(place)
        && let Ok(projects) = desk.projects()
    {
        let Choice { model, effort } = choice.clone();
        let _ = projects.keep_model(id, &ChosenModel { model, effort });
    }
}

/// How a conversation stands now, for its mark, and what it asks.
pub fn heard_of(app: &AppHandle, desk: &Desk, told: &Told) {
    let Some(Wanted::Session(session)) = wanted(&told.place) else {
        return;
    };
    let waits = told.now.as_ref().is_some_and(|now| now.waiting > 0);
    let asks = waits.then(|| desk_conversation::asks(app, &told.window, &told.place));
    desk.picture
        .codex(session, told.now.as_ref(), told.why, asks.flatten());
    let glance = waits.then(|| desk_conversation::glance(app, &told.window, &told.place));
    answer::show(desk, &told.place, "Codex", glance.flatten().as_ref());
    desk.tasks.codex(session, told.now.as_ref());
    if desk.tasks.rests(session).is_err() {
        desk.loads.works(&told.place);
    }
    if told.now.is_some()
        && let Some(account) = limits::account_at(desk, &told.place)
    {
        let limits = desk_conversation::limits(app, &told.window, &told.place);
        desk.limits.codex_talk(session, &account, limits);
    }
}

/// A file that a conversation wrote, or a command that ended in it, for its task. The command is told as
/// the model gave it, and Codex says of each one where it ran.
pub fn did(desk: &Desk, place: &str, deed: &Deed) {
    let Some(Wanted::Session(session)) = wanted(place) else {
        return;
    };
    let mut deed = deed.clone();
    if let Act::Ran { command, .. } = &mut deed.act
        && let Some(script) = script(command)
    {
        *command = script;
    }
    board::did(desk, session, &deed);
    desk.tasks.did(session, deed, true);
}

/// Codex names a command with the shell in which it runs it:
/// `"C:\\WINDOWS\\…\\powershell.exe" -Command "npm test"` (seen with 0.180.0). `None` for every other
/// form: then the command stays whole, and is that of no condition.
fn script(command: &str) -> Option<String> {
    let words = words(command)?;
    let (shell, script) = match &words[..] {
        [shell, how, script] if how == "-Command" => (shell, script),
        [shell, plain, how, script] if plain == "-NoProfile" && how == "-Command" => {
            (shell, script)
        }
        _ => return None,
    };
    let name = shell.rsplit(['\\', '/']).next()?;
    let is = |one: &str| name.eq_ignore_ascii_case(one);
    let known = ["powershell.exe", "powershell", "pwsh.exe", "pwsh"];
    known.into_iter().any(is).then(|| script.clone())
}

/// The words of a line that is quoted as for a shell of Unix, which is how Codex writes its own.
/// `None` when a quote is not closed.
fn words(line: &str) -> Option<Vec<String>> {
    let mut all = Vec::new();
    let mut word: Option<String> = None;
    let mut letters = line.chars();
    while let Some(c) = letters.next() {
        match c {
            ' ' | '\t' | '\n' => all.extend(word.take()),
            '\'' => {
                let word = word.get_or_insert_default();
                loop {
                    match letters.next()? {
                        '\'' => break,
                        c => word.push(c),
                    }
                }
            }
            '"' => {
                let word = word.get_or_insert_default();
                loop {
                    match letters.next()? {
                        '"' => break,
                        '\\' => match letters.next()? {
                            c @ ('$' | '`' | '"' | '\\') => word.push(c),
                            '\n' => {}
                            c => word.extend(['\\', c]),
                        },
                        c => word.push(c),
                    }
                }
            }
            '\\' => word.get_or_insert_default().push(letters.next()?),
            c => word.get_or_insert_default().push(c),
        }
    }
    all.extend(word);
    Some(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first two are of the real 0.180.0, `work/2026-12-31-codex-who-approves/trial/out/real.txt`,
    /// the second one shortened. The others are made up in the same form.
    #[test]
    fn a_command_is_taken_out_of_the_shell_of_codex() {
        const SHELL: &str =
            r#""C:\\WINDOWS\\System32\\WindowsPowerShell\\v1.0\\powershell.exe" -Command"#;
        let of = |rest: &str| script(&format!("{SHELL} {rest}"));
        assert_eq!(
            of(r#""Set-Content -LiteralPath 'one.txt' -Value 'one' -Encoding Ascii -NoNewline""#)
                .unwrap(),
            "Set-Content -LiteralPath 'one.txt' -Value 'one' -Encoding Ascii -NoNewline"
        );
        assert_eq!(
            of(r#"'$target = (Resolve-Path '"'..\\outside' -ErrorAction Stop)""#).unwrap(),
            r"$target = (Resolve-Path '..\outside' -ErrorAction Stop)"
        );
        assert_eq!(of("\"npm test\"").unwrap(), "npm test");
        assert_eq!(of("hostname").unwrap(), "hostname");
        assert_eq!(
            script("pwsh -NoProfile -Command 'npm test'").unwrap(),
            "npm test"
        );
        // Not known: it stays as it is, and checks nothing by itself.
        for other in [
            "npm test",
            "powershell.exe -Command npm test",
            "powershell.exe -File 'npm test'",
            "bash -Command 'npm test'",
            "powershell.exe -Command 'npm test",
            "",
        ] {
            assert_eq!(script(other), None, "{other}");
        }
    }

    use desk_core::launch::Launcher;
    use desk_core::profile::{Client, four_logins};
    use desk_core::programs::find;
    use desk_core::projects::Projects;
    use desk_core::store::Store;
    use std::fs;
    use std::sync::Mutex;

    /// Only what is refused: what is given depends on the PATH of this process, and the
    /// trial of the window sees it from the side of the program that is started.
    #[test]
    fn only_a_session_that_is_a_conversation_has_something_to_open() {
        let all = tempfile::tempdir().unwrap();
        let [root, programs, project] = ["data", "programs", "project"].map(|n| all.path().join(n));
        for folder in [&root, &programs, &project] {
            fs::create_dir(folder).unwrap();
        }
        fs::write(programs.join("codex.exe"), "never run").unwrap();
        let store = Store { root: root.clone() };
        store.prepare(&four_logins()).unwrap();
        let mut projects = Projects::open(&root).unwrap();
        let id = projects.add(&project).unwrap();
        let codex = find(Client::Codex, programs.as_os_str()).unwrap();
        let mut add = |way| {
            let all = projects.add_session(id, "codex-work", way, &codex);
            all.unwrap().chosen.unwrap()
        };
        let [terminal, talk] = [Way::Terminal, Way::Conversation].map(&mut add);
        projects.close_session(talk).unwrap();
        let picture = crate::picture::Picture::for_tests(&root);
        let desk = Desk {
            own_opencode: Default::default(),
            tasks: crate::tasks::Work::open(&root, picture.shown()),
            tables: crate::tables::Tables::open(&root),
            ideas: desk_ideas::Ideas::new(&root),
            boards: crate::board::Boards::new(&root),
            harness: desk_harness::Offers::new(&root),
            days: crate::day::Days::new(&root),
            project_versions: crate::versions::Work::new(&root, &root),
            picture,
            projects: Ok(Mutex::new(projects)),
            launcher: Launcher { store, programs },
            trial: true,
            accounts: Default::default(),
            look: Default::default(),
            keeps: crate::kept::Keeps::new(true),
            changes: crate::ChangesDesk::new(crate::Git::here()),
            limits: Default::default(),
            quiet: Default::default(),
            loads: Default::default(),
            secret_uses: Default::default(),
            went: Default::default(),
            other_models: Default::default(),
            model_places: Default::default(),
            versions: Default::default(),
        };
        for name in [
            format!("session-{terminal}"),
            // Closed, so it may not start.
            format!("session-{talk}"),
            "session-99".into(),
            format!("terminal-{id}-1"),
            "codex".into(),
            r"C:\Windows\System32\cmd.exe".into(),
        ] {
            assert!(conversation(&desk, &name).is_none(), "{name}");
        }
        // And the other way round: no terminal for a conversation.
        desk.projects().unwrap().reopen_session(talk).unwrap();
        assert!(crate::terminals::start(&desk, &format!("session-{talk}")).is_none());
        // While its account is off the list it is there to be read, and nothing can start.
        desk.projects().unwrap().take_off("codex-work").unwrap();
        let what = conversation(&desk, &format!("session-{talk}")).unwrap();
        assert_eq!(what.start.program, PathBuf::new());
        assert!(conversation(&desk, &format!("session-{terminal}")).is_none());
    }
}
