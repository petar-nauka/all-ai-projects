//! Describes the start of a program for a profile: what a terminal panel is given. Nothing
//! is started here.

use crate::environment;
use crate::error::DeskError;
use crate::paths::{folder_in, project_folder, real, session_folder};
use crate::profile::{Client, Profile};
use crate::programs::Installed;
use crate::store::Store;
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// Which conversation the program opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Conversation {
    New,
    /// Back to the one with this number.
    Return(String),
    /// The program shows its own list of the earlier ones. Needed for Codex, which does
    /// not take a number for a new conversation, so that its number may be unknown.
    Choose,
}

/// What every start of Codex gets. Read in the source of 0.180.0: what is given here comes
/// before the settings of the profile and of the project.
///
/// - `--no-daemon`: Codex can work through a background server that several of its windows
///   share. Without it a panel depends neither on that server nor on the panel that began it.
/// - Every approval comes to the user. Without a choice this version may give them to its
///   own automatic review.
/// - No question about a new version at the start: a "yes" would replace the program while
///   other windows use it.
const ALWAYS_FOR_CODEX: [&str; 7] = [
    "--no-daemon",
    "-c",
    "approvals_reviewer=user",
    "--ask-for-approval",
    "on-request",
    "-c",
    "check_for_update_on_startup=false",
];

/// For a return, by a number or from the list of Codex: among its conversations are those of the
/// panel, where the user can allow everything. By the source of 0.180.0 a return without a sandbox
/// can bring back the one of the last turn, and so also that there was none. One that is named goes
/// before it, and the list and a number go the same way. With this one Codex asks for the rest.
/// What `/resume` brings back inside a terminal that is open already is not known.
const READS_ONLY: [&str; 2] = ["--sandbox", "read-only"];

/// Claude Code looks for a new version at each start and installs it. For an installation
/// by npm that takes the program away from the windows that use it. The first variable stops
/// every update; no page says since which version. The second is known since 2.0.36 and stops
/// those that nobody asked for.
const NO_UPDATES_OF_CLAUDE: [&str; 2] = ["DISABLE_UPDATES", "DISABLE_AUTOUPDATER"];

/// How the person works in a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Way {
    Terminal,
    /// Outside a terminal: Project Desk speaks with the program and shows what it asks.
    Conversation,
}

impl Way {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Terminal => "terminal",
            Self::Conversation => "conversation",
        }
    }

    /// What the database holds. Anything unknown is the way that every program has.
    pub(crate) fn read(name: &str) -> Self {
        match name {
            "conversation" => Self::Conversation,
            _ => Self::Terminal,
        }
    }
}

/// All that is needed to start the program, in the form `desk_pty::Start` asks for.
#[derive(Clone, PartialEq, Eq)]
pub struct Start {
    pub program: PathBuf,
    pub arguments: Vec<OsString>,
    pub folder: PathBuf,
    /// The whole environment of the new process, not an addition to that of this one.
    pub variables: Vec<(OsString, OsString)>,
    /// The number of the conversation, to be kept for a return. None when only the
    /// program knows it.
    pub conversation: Option<String>,
}

/// `parent` holds the variables of this process. What the profile must not inherit is
/// left out here, so nobody has to clean them first.
pub fn describe(
    store: &Store,
    profile: &Profile,
    installed: &Installed,
    project: &Path,
    way: Way,
    conversation: &Conversation,
    parent: impl IntoIterator<Item = (OsString, OsString)>,
) -> Result<Start, DeskError> {
    profile.check()?;
    if installed.client != profile.client {
        return Err(DeskError::ProgramOfAnotherProfile);
    }
    let folder = session_folder(project, &store.root)?;
    let variables = variables(store, profile, parent)?;
    if profile.client == Client::OpenCode {
        // Its library says the rest: the settings, the relay and the word in place of the key.
        let back = match (way, conversation) {
            (Way::Terminal, _) => return Err(DeskError::OnlyAConversation),
            (_, Conversation::Return(id)) => Some(of_opencode(id)?),
            _ => None,
        };
        return Ok(Start {
            program: installed.program.clone(),
            arguments: vec![SPEAKS_ACP.into()],
            folder,
            variables,
            conversation: back,
        });
    }

    let (program, arguments, conversation) = match way {
        Way::Terminal => {
            let (own, conversation) = arguments(profile.client, conversation, &folder)?;
            // Without a choice a model decides what may run, and a model that nobody here knows.
            let asks: &[&str] = match profile.other {
                Some(_) => &["--permission-mode", "manual"],
                None => &[],
            };
            let all = installed.first_arguments.iter().cloned().chain(own);
            let all = all.chain(asks.iter().map(OsString::from));
            (installed.program.clone(), all.collect(), conversation)
        }
        // Which conversation, and that the person approves, is said after the start.
        Way::Conversation => {
            let back = match conversation {
                Conversation::Return(id) => Some(uuid(id)?),
                Conversation::New | Conversation::Choose => None,
            };
            let (program, all) = match profile.client {
                Client::Codex => (installed.codex_itself()?, vec![SERVER.into()]),
                Client::ClaudeCode => {
                    let mut all = installed.first_arguments.clone();
                    all.extend(WITHOUT_ITS_SCREEN.map(OsString::from));
                    all.extend(back.iter().flat_map(|id| ["--resume".into(), id.into()]));
                    (installed.program.clone(), all)
                }
                Client::OpenCode => return Err(DeskError::ProgramOfAnotherProfile),
            };
            (program, all, back)
        }
    };
    Ok(Start {
        program,
        arguments,
        folder,
        variables,
        conversation,
    })
}

/// Why the client is opened outside a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visit {
    /// Its own command that only logs in and then ends: no question can be typed there.
    Login,
    /// The whole client, for its official screen.
    Look,
}

/// Read in `claude auth login --help` of 2.1.280 and `codex login --help` of 0.180.0.
fn login_command(client: Client) -> Option<&'static [&'static str]> {
    match client {
        Client::ClaudeCode => Some(&["auth", "login"]),
        Client::Codex => Some(&["login"]),
        // It works with a key, and nobody logs in in it.
        Client::OpenCode => None,
    }
}

/// The client by itself, so that the user logs in or looks at its official screen: with the
/// variables of the account, in an empty folder and with no conversation to return to.
pub fn visit(
    why: Visit,
    store: &Store,
    profile: &Profile,
    installed: &Installed,
    parent: impl IntoIterator<Item = (OsString, OsString)>,
) -> Result<Start, DeskError> {
    profile.check()?;
    if installed.client != profile.client {
        return Err(DeskError::ProgramOfAnotherProfile);
    }
    let always: &[&str] = match (why, profile.client) {
        (Visit::Login, client) => {
            login_command(client).ok_or(DeskError::ProgramOfAnotherProfile)?
        }
        (Visit::Look, Client::OpenCode) => return Err(DeskError::ProgramOfAnotherProfile),
        (Visit::Look, Client::ClaudeCode) => &[],
        (Visit::Look, Client::Codex) => &ALWAYS_FOR_CODEX,
    };
    let own = always.iter().map(OsString::from);
    std::fs::create_dir_all(store.login())?;
    Ok(Start {
        program: installed.program.clone(),
        arguments: installed
            .first_arguments
            .iter()
            .cloned()
            .chain(own)
            .collect(),
        folder: real(&store.login())?,
        variables: variables(store, profile, parent)?,
        conversation: None,
    })
}

/// All variables of a program that works with this account.
fn variables(
    store: &Store,
    profile: &Profile,
    parent: impl IntoIterator<Item = (OsString, OsString)>,
) -> Result<Vec<(OsString, OsString)>, DeskError> {
    let settings = folder_in(&store.profiles(), &profile.settings_folder)?;
    if profile.client == Client::OpenCode {
        // Its folders are given by its library. The commands that it runs see these and no more.
        return Ok(environment::clean(parent));
    }
    let parent: Vec<_> = parent.into_iter().collect();
    let folder = profile.client.folder_variable();
    let mut variables = environment::for_profile(parent.clone(), folder, &settings);
    // What a service gets with a key does not go past anybody else: see `WAY_OUT` there.
    if profile.other.is_none() {
        variables.extend(environment::network(parent.clone()));
        if profile.from_windows {
            variables.extend(environment::login(parent));
        }
    }
    if profile.client == Client::ClaudeCode {
        // Claude Code also takes logins from a folder that all profiles would share,
        // `%APPDATA%\Anthropic`. This variable gives each profile one of its own, and
        // leaves APPDATA as it is for npm, git and the other tools an agent runs.
        let own = folder_in(&store.anthropic(), &profile.settings_folder)?;
        variables.push(("ANTHROPIC_CONFIG_DIR".into(), own.into()));
        variables.extend(NO_UPDATES_OF_CLAUDE.map(|name| (name.into(), "1".into())));
    }
    if let Some(other) = &profile.other {
        variables.extend(other.variables()?);
    }
    Ok(variables)
}

/// Codex speaks with another program and not with a person.
const SERVER: &str = "app-server";

/// And OpenCode, in the Agent Client Protocol.
const SPEAKS_ACP: &str = "acp";

/// So does Claude Code, which draws no screen then and asks for each permission. The library
/// `desk-claude` gives these by itself: here they are only for the plan, and the trial of the
/// window compares the two.
const WITHOUT_ITS_SCREEN: [&str; 11] = [
    "-p",
    "--input-format",
    "stream-json",
    "--output-format",
    "stream-json",
    "--verbose",
    "--include-partial-messages",
    "--permission-mode",
    "manual",
    "--permission-prompt-tool",
    "stdio",
];

/// Of the arguments of a conversation with Claude Code, those that come before its own: the
/// script, when Node runs it.
pub fn before_its_own(arguments: &[OsString]) -> &[OsString] {
    let own = arguments.iter().position(|a| a == WITHOUT_ITS_SCREEN[0]);
    &arguments[..own.unwrap_or(arguments.len())]
}

type Arguments = (Vec<OsString>, Option<String>);

fn arguments(
    client: Client,
    conversation: &Conversation,
    folder: &Path,
) -> Result<Arguments, DeskError> {
    use Conversation::*;
    let words = |w: &[&str]| w.iter().map(OsString::from).collect::<Vec<_>>();
    let codex = |first: &[&str]| words(&[first, &ALWAYS_FOR_CODEX].concat());
    Ok(match (client, conversation) {
        (Client::ClaudeCode, New) => {
            let id = Uuid::new_v4().to_string();
            (words(&["--session-id", &id]), Some(id))
        }
        (Client::ClaudeCode, Return(id)) => {
            let id = uuid(id)?;
            (words(&["--resume", &id]), Some(id))
        }
        (Client::ClaudeCode, Choose) => (words(&["--resume"]), None),
        (Client::Codex, New) => (codex(&[]), None),
        (Client::Codex, Return(id)) => {
            let id = uuid(id)?;
            let mut all = codex(&["resume"]);
            all.extend(words(&READS_ONLY));
            all.extend(["--cd".into(), folder.into(), OsString::from(&id)]);
            (all, Some(id))
        }
        (Client::Codex, Choose) => {
            let mut all = codex(&["resume"]);
            all.extend(words(&READS_ONLY));
            (all, None)
        }
        (Client::OpenCode, _) => return Err(DeskError::OnlyAConversation),
    })
}

/// Windows PowerShell in the folder of a project, with no account. What is typed in it runs
/// with the rights of the user and joins the history of their other PowerShells, except
/// with a `history` file of its own: a trial types too, and its lines do not belong there.
pub fn plain(
    data_folder: &Path,
    project: &Path,
    parent: impl IntoIterator<Item = (OsString, OsString)>,
    history: Option<&Path>,
) -> Result<Start, DeskError> {
    let variables = environment::for_a_command(parent);
    let program = variables
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("SystemRoot"))
        .map(|(_, w)| Path::new(w).join(r"System32\WindowsPowerShell\v1.0\powershell.exe"))
        .filter(|p| p.is_file())
        .ok_or(DeskError::NotInstalled("Windows PowerShell"))?;
    let mut arguments: Vec<OsString> = vec!["-NoLogo".into()];
    if let Some(file) = history {
        let file = file.to_string_lossy().replace('\'', "''");
        let own = format!("Set-PSReadLineOption -HistorySavePath '{file}'");
        arguments.extend(["-NoProfile", "-NoExit", "-Command", &own].map(OsString::from));
    }
    Ok(Start {
        program,
        arguments,
        folder: project_folder(project, data_folder)?,
        variables,
        conversation: None,
    })
}

/// The number of a conversation, as one of the programs gives it.
pub(crate) fn number(id: &str) -> Result<String, DeskError> {
    uuid(id).or_else(|_| of_opencode(id))
}

/// As OpenCode 2.6.7 makes them: `ses_` and letters and digits.
fn of_opencode(id: &str) -> Result<String, DeskError> {
    let own = id.strip_prefix("ses_").unwrap_or_default();
    let good = (1..=60).contains(&own.len()) && own.chars().all(|c| c.is_ascii_alphanumeric());
    good.then(|| id.into()).ok_or(DeskError::BadConversation)
}

/// Claude Code and Codex number their conversations with a UUID. Anything else is refused: it
/// could be read as an option, or as a name that fits another conversation.
fn uuid(id: &str) -> Result<String, DeskError> {
    Uuid::try_parse(id)
        .ok()
        .map(|u| u.to_string())
        .filter(|u| u.eq_ignore_ascii_case(id))
        .ok_or(DeskError::BadConversation)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::other_model::OtherModel;
    use crate::profile::{Provider, SignIn, four_logins};
    use std::collections::HashSet;
    use std::fs;

    const ID: &str = "0199f3a2-7c11-7d02-9b1e-5a3c2f7e8d10";

    struct Place {
        _all: tempfile::TempDir,
        store: Store,
        project: PathBuf,
    }

    fn place() -> Place {
        let all = tempfile::tempdir().unwrap();
        let store = Store {
            root: all.path().join("данни"),
        };
        store.prepare(&four_logins()).unwrap();
        let project = all.path().join("Моят проект");
        fs::create_dir(&project).unwrap();
        Place {
            _all: all,
            store,
            project,
        }
    }

    fn installed(client: Client) -> Installed {
        Installed {
            client,
            program: r"C:\made up\program.exe".into(),
            first_arguments: match client {
                Client::ClaudeCode => vec![],
                Client::Codex => vec![r"C:\made up\codex.js".into()],
                Client::OpenCode => vec![],
            },
        }
    }

    fn parent() -> Vec<(OsString, OsString)> {
        [
            "SystemRoot",
            "PATH",
            "APPDATA",
            "CLAUDE_CONFIG_DIR",
            "CLAUDE_CODE_CHILD_SESSION",
            "ANTHROPIC_API_KEY",
            "ANTHROPIC_CONFIG_DIR",
            "ANTHROPIC_PROFILE",
            "CODEX_HOME",
            "CODEX_SQLITE_HOME",
            "OPENAI_API_KEY",
            "OLLAMA_HOST",
        ]
        .map(|n| (n.into(), "inherited".into()))
        .into()
    }

    fn start(p: &Place, profile: &Profile, c: &Conversation) -> Result<Start, DeskError> {
        let program = installed(profile.client);
        let way = Way::Terminal;
        describe(&p.store, profile, &program, &p.project, way, c, parent())
    }

    fn talk(p: &Place, profile: &Profile, c: &Conversation) -> Result<Start, DeskError> {
        let program = Installed {
            first_arguments: vec![],
            ..installed(profile.client)
        };
        let way = Way::Conversation;
        describe(&p.store, profile, &program, &p.project, way, c, parent())
    }

    fn text(arguments: &[OsString]) -> Vec<&str> {
        arguments.iter().map(|a| a.to_str().unwrap()).collect()
    }

    #[test]
    fn each_profile_gets_its_own_folders_and_nothing_inherited_that_chooses_an_account() {
        let p = place();
        let mut folders = HashSet::new();
        for profile in four_logins() {
            let s = start(&p, &profile, &Conversation::New).unwrap();
            assert!(s.folder.is_absolute() && s.folder.ends_with("Моят проект"));
            assert_eq!(s.program, Path::new(r"C:\made up\program.exe"));

            let names: Vec<_> = s
                .variables
                .iter()
                .map(|(n, _)| n.to_str().unwrap())
                .collect();
            let own: &[&str] = match profile.client {
                Client::ClaudeCode => &["CLAUDE_CONFIG_DIR", "ANTHROPIC_CONFIG_DIR"],
                Client::Codex => &["CODEX_HOME"],
                Client::OpenCode => &[],
            };
            let names: Vec<_> = names
                .into_iter()
                .filter(|n| !["DISABLE_UPDATES", "DISABLE_AUTOUPDATER"].contains(n))
                .collect();
            assert_eq!(names[..3], ["SystemRoot", "PATH", "APPDATA"]);
            assert_eq!(&names[3..], own, "{}", profile.id);
            for (name, value) in &s.variables[3..3 + own.len()] {
                let folder = Path::new(value);
                assert!(folder.is_absolute() && folder.is_dir(), "{name:?}");
                assert!(folder.ends_with(&profile.id), "{name:?}");
                assert!(folders.insert(folder.to_path_buf()), "{name:?} is shared");
            }
            // The shared folder stays for the other tools an agent runs.
            assert_eq!(s.variables[2].1, "inherited");
        }
        assert_eq!(folders.len(), 6);
    }

    #[test]
    fn a_new_conversation_of_claude_gets_a_number_and_a_return_names_it() {
        let p = place();
        let claude = &four_logins()[0];
        let first = start(&p, claude, &Conversation::New).unwrap();
        let second = start(&p, claude, &Conversation::New).unwrap();
        assert_ne!(first.conversation, second.conversation);
        let id = first.conversation.unwrap();
        assert_eq!(text(&first.arguments), ["--session-id", &id]);

        let back = start(&p, claude, &Conversation::Return(id.clone())).unwrap();
        assert_eq!(text(&back.arguments), ["--resume", &id]);
        assert_eq!(back.conversation, Some(id));
        let list = start(&p, claude, &Conversation::Choose).unwrap();
        assert_eq!(text(&list.arguments), ["--resume"]);
    }

    #[test]
    fn codex_starts_after_its_script_and_returns_by_number() {
        let p = place();
        let codex = &four_logins()[3];
        let script = r"C:\made up\codex.js";
        let new = start(&p, codex, &Conversation::New).unwrap();
        let always = [
            "--no-daemon",
            "-c",
            "approvals_reviewer=user",
            "--ask-for-approval",
            "on-request",
            "-c",
            "check_for_update_on_startup=false",
        ];
        assert_eq!(text(&new.arguments), [&[script][..], &always].concat());
        assert_eq!(new.conversation, None);

        let back = start(&p, codex, &Conversation::Return(ID.into())).unwrap();
        let folder = back.folder.to_str().unwrap();
        assert_eq!(
            text(&back.arguments),
            [
                &[script, "resume"][..],
                &always,
                &["--sandbox", "read-only", "--cd", folder, ID]
            ]
            .concat()
        );
        assert_eq!(back.conversation.as_deref(), Some(ID));
        let list = start(&p, codex, &Conversation::Choose).unwrap();
        assert_eq!(
            text(&list.arguments),
            [
                &[script, "resume"][..],
                &always,
                &["--sandbox", "read-only"]
            ]
            .concat()
        );
    }

    #[test]
    fn a_conversation_has_the_folder_and_variables_of_a_terminal_and_no_settings() {
        let p = place();
        let [_, _, one, two] = four_logins().try_into().unwrap();
        for profile in [&one, &two] {
            let s = talk(&p, profile, &Conversation::New).unwrap();
            let terminal = start(&p, profile, &Conversation::New).unwrap();
            assert_eq!(s.program, Path::new(r"C:\made up\program.exe"));
            assert_eq!(text(&s.arguments), ["app-server"]);
            assert!(s.folder == terminal.folder && s.variables == terminal.variables);
            assert_eq!(s.conversation, None);
        }
        let back = |id: &str| talk(&p, &two, &Conversation::Return(id.into()));
        let s = back(ID).unwrap();
        assert_eq!(s.conversation.as_deref(), Some(ID));
        assert_eq!(text(&s.arguments), ["app-server"]);
        assert_eq!(back("--last").err(), Some(DeskError::BadConversation));
        // The one list of the terminal has no place here.
        let list = talk(&p, &two, &Conversation::Choose).unwrap();
        assert_eq!(list.conversation, None);
    }

    #[test]
    fn so_has_one_with_claude_which_draws_no_screen_and_asks_for_every_permission() {
        let p = place();
        let shown = [
            "-p",
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
            "--verbose",
            "--include-partial-messages",
            "--permission-mode",
            "manual",
            "--permission-prompt-tool",
            "stdio",
        ];
        for profile in &four_logins()[..2] {
            let new = talk(&p, profile, &Conversation::New).unwrap();
            let terminal = start(&p, profile, &Conversation::New).unwrap();
            assert_eq!(new.program, terminal.program);
            assert!(new.folder == terminal.folder && new.variables == terminal.variables);
            // The number of a new one is made when it is opened, and not here.
            assert_eq!(
                (text(&new.arguments), &new.conversation),
                (shown.into(), &None)
            );
            let back = talk(&p, profile, &Conversation::Return(ID.into())).unwrap();
            assert_eq!(
                text(&back.arguments),
                [&shown[..], &["--resume", ID]].concat()
            );
            assert_eq!(back.conversation.as_deref(), Some(ID));
            let bad = talk(&p, profile, &Conversation::Return("--continue".into()));
            assert_eq!(bad.err(), Some(DeskError::BadConversation));
            // Its own list is a screen of the terminal.
            let list = talk(&p, profile, &Conversation::Choose).unwrap();
            assert_eq!(
                (text(&list.arguments), list.conversation),
                (shown.into(), None)
            );
        }
    }

    #[test]
    fn a_claude_that_node_runs_keeps_its_script_before_everything_else() {
        let p = place();
        let program = Installed {
            first_arguments: vec![r"C:\made up\cli.js".into()],
            ..installed(Client::ClaudeCode)
        };
        let (claude, new) = (&four_logins()[0], Conversation::New);
        let way = Way::Conversation;
        let s = describe(&p.store, claude, &program, &p.project, way, &new, parent()).unwrap();
        assert_eq!(text(&s.arguments)[..2], [r"C:\made up\cli.js", "-p"]);
        assert_eq!(before_its_own(&s.arguments), &program.first_arguments);
    }

    #[test]
    fn a_conversation_with_a_codex_from_npm_starts_it_without_node() {
        let p = place();
        let (package, kind) = crate::programs::CODEX_FOR_THIS;
        let root = p
            .project
            .with_file_name("npm")
            .join(r"node_modules\@openai");
        let exe = root.join(package).join("vendor").join(kind);
        let exe = exe.join(r"bin\codex.exe");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::write(&exe, "never run").unwrap();
        let program = Installed {
            first_arguments: vec![root.join(r"codex\bin\codex.js").into()],
            ..installed(Client::Codex)
        };
        let codex = &four_logins()[3];
        let [talk, terminal] = [Way::Conversation, Way::Terminal].map(|way| {
            let new = Conversation::New;
            describe(&p.store, codex, &program, &p.project, way, &new, parent()).unwrap()
        });
        assert_eq!(talk.program, crate::paths::real(&exe).unwrap());
        assert_eq!(text(&talk.arguments), ["app-server"]);
        assert_eq!(terminal.program, program.program);
        assert_eq!(terminal.arguments[..1], program.first_arguments);
    }

    #[test]
    fn opencode_is_a_conversation_only_and_nothing_of_an_account_goes_to_it() {
        let p = place();
        let other = OtherModel {
            service: "opencode-ollama".into(),
            model: "glm-5.3-flash".into(),
            key: 4,
            key_since: 1,
            worked_with: None,
        };
        let profile = Profile::login("opencode-3", "Проба", Client::OpenCode).with_model(other);
        assert_eq!(profile.label, "OpenCode · Проба");
        fs::create_dir_all(p.store.profiles().join("opencode-3")).unwrap();
        let program = installed(Client::OpenCode);
        let start = |way, conversation: &Conversation| {
            describe(
                &p.store,
                &profile,
                &program,
                &p.project,
                way,
                conversation,
                parent(),
            )
        };
        let one = start(Way::Conversation, &Conversation::New).unwrap();
        assert_eq!(text(&one.arguments), ["acp"]);
        let names: Vec<_> = one.variables.iter().map(|(n, _)| n.clone()).collect();
        assert_eq!(names, ["SystemRoot", "PATH", "APPDATA"]);

        let back = Conversation::Return("ses_4f0aBc".into());
        let one = start(Way::Conversation, &back).unwrap();
        assert_eq!(one.conversation.as_deref(), Some("ses_4f0aBc"));
        for bad in [ID, "ses_", "ses_a-b", "--help", "ses_../x"] {
            let one = start(Way::Conversation, &Conversation::Return(bad.into()));
            assert_eq!(one.err(), Some(DeskError::BadConversation), "{bad}");
        }
        let one = start(Way::Terminal, &Conversation::New);
        assert_eq!(one.err(), Some(DeskError::OnlyAConversation));
        for why in [Visit::Login, Visit::Look] {
            assert!(visit(why, &p.store, &profile, &program, parent()).is_err());
        }
        // And its number leads to no conversation of the other two.
        for client in [Client::ClaudeCode, Client::Codex] {
            assert!(arguments(client, &back, &p.project).is_err());
        }
    }

    #[test]
    fn for_a_login_the_client_opens_with_the_account_and_without_the_project() {
        let p = place();
        for profile in four_logins() {
            let program = installed(profile.client);
            let s = visit(Visit::Look, &p.store, &profile, &program, parent()).unwrap();
            let session = start(&p, &profile, &Conversation::New).unwrap();
            assert!(s.variables == session.variables && s.program == session.program);
            assert_eq!(s.folder, real(&p.store.login()).unwrap());
            assert_eq!(s.conversation, None);
            let given = text(&s.arguments);
            match profile.client {
                Client::ClaudeCode => assert!(given.is_empty()),
                Client::Codex => assert_eq!(s.arguments, session.arguments),
                Client::OpenCode => unreachable!(),
            }
            let login = visit(Visit::Login, &p.store, &profile, &program, parent()).unwrap();
            assert!(login.variables == s.variables && login.folder == s.folder);
            let given = text(&login.arguments);
            match profile.client {
                Client::ClaudeCode => assert_eq!(given, ["auth", "login"]),
                Client::Codex => assert_eq!(given[1..], ["login"], "after its own script"),
                Client::OpenCode => unreachable!(),
            }
        }
        let [claude, _, codex, _] = four_logins().try_into().unwrap();
        let other = visit(
            Visit::Look,
            &p.store,
            &claude,
            &installed(codex.client),
            parent(),
        );
        assert_eq!(other.err(), Some(DeskError::ProgramOfAnotherProfile));
    }

    #[test]
    fn the_variables_of_the_network_go_to_a_login_and_never_to_a_service_with_a_key() {
        let p = place();
        let set = [
            "HTTPS_PROXY",
            "CLAUDE_CODE_CLIENT_CERT",
            "CODEX_CA_CERTIFICATE",
        ];
        let more = || {
            let set = set.map(|n| (OsString::from(n), OsString::from("made-up")));
            parent().into_iter().chain(set)
        };
        let has = |s: &Start| {
            set.map(|name| s.variables.iter().any(|(n, v)| n == name && v == "made-up"))
        };
        for profile in four_logins() {
            let program = installed(profile.client);
            for why in [Visit::Login, Visit::Look] {
                let s = visit(why, &p.store, &profile, &program, more()).unwrap();
                assert_eq!(has(&s), [true; 3], "{}", profile.id);
            }
            let (way, new) = (Way::Terminal, Conversation::New);
            let s = describe(&p.store, &profile, &program, &p.project, way, &new, more());
            assert_eq!(has(&s.unwrap()), [true; 3], "{}", profile.id);
        }
        let paid = Profile {
            provider: Provider::Other("Ollama".into()),
            sign_in: SignIn::Key,
            other: Some(OtherModel {
                service: "ollama".into(),
                model: "glm-5.3-flash".into(),
                key: 1,
                key_since: 1,
                worked_with: None,
            }),
            ..four_logins().remove(0)
        };
        let program = installed(paid.client);
        let (way, new) = (Way::Terminal, Conversation::New);
        let s = describe(&p.store, &paid, &program, &p.project, way, &new, more());
        assert_eq!(has(&s.unwrap()), [false; 3]);
    }

    #[test]
    fn the_login_of_windows_goes_only_to_the_account_that_has_the_tick() {
        let p = place();
        let more = || {
            let set = [
                "ANTHROPIC_API_KEY",
                "ANTHROPIC_CONFIG_DIR",
                "CLAUDE_CODE_USE_BEDROCK",
                "AWS_REGION",
                "CLAUDE_CODE_SESSION_ID",
                "OPENAI_API_KEY",
                "HTTPS_PROXY",
            ];
            set.map(|n| (OsString::from(n), OsString::from("made-up")))
        };
        let made_up = |profile: &Profile| {
            let program = installed(profile.client);
            let (way, new) = (Way::Terminal, Conversation::New);
            let s = describe(&p.store, profile, &program, &p.project, way, &new, more()).unwrap();
            let mut names: Vec<_> = s.variables.iter().map(|(n, _)| n.clone()).collect();
            names.sort();
            let all = names.len();
            names.dedup();
            assert_eq!(names.len(), all, "a start with a name twice is refused");
            let given = s.variables.into_iter().filter(|(_, v)| v == "made-up");
            given
                .map(|(n, _)| n.into_string().unwrap())
                .collect::<Vec<_>>()
        };
        for profile in four_logins() {
            assert_eq!(made_up(&profile), ["HTTPS_PROXY"], "{}", profile.id);
        }
        let ticked = Profile {
            from_windows: true,
            ..four_logins().remove(0)
        };
        let own = [
            "HTTPS_PROXY",
            "ANTHROPIC_API_KEY",
            "CLAUDE_CODE_USE_BEDROCK",
            "AWS_REGION",
        ];
        assert_eq!(made_up(&ticked), own);
    }

    #[test]
    fn claude_does_not_update_itself_whatever_it_inherits() {
        let p = place();
        let both = [("DISABLE_UPDATES", "1"), ("DISABLE_AUTOUPDATER", "1")];
        for (profile, wanted) in four_logins().iter().zip([true, true, false, false]) {
            let s = start(&p, profile, &Conversation::New).unwrap();
            let seen: Vec<_> = s
                .variables
                .iter()
                .filter(|(n, _)| n.to_string_lossy().starts_with("DISABLE_"))
                .map(|(n, v)| (n.to_str().unwrap(), v.to_str().unwrap()))
                .collect();
            assert_eq!(seen, if wanted { both.to_vec() } else { vec![] });
        }
    }

    #[test]
    fn a_plain_terminal_has_no_account_and_opens_only_in_a_project() {
        let p = place();
        let windows = std::env::var_os("SystemRoot").unwrap();
        let mut given = parent();
        given.retain(|(name, _)| name != "SystemRoot");
        given.push(("SystemRoot".into(), windows));
        let root = &p.store.root;
        let s = plain(root, &p.project, given.clone(), None).unwrap();
        assert!(s.program.ends_with(r"v1.0\powershell.exe"));
        assert_eq!(text(&s.arguments), ["-NoLogo"]);
        assert!(s.folder.ends_with("Моят проект"));
        let mut names: Vec<_> = s
            .variables
            .iter()
            .map(|(n, _)| n.to_str().unwrap())
            .collect();
        names.sort_unstable();
        assert_eq!(names, ["APPDATA", "PATH", "SystemRoot"]);

        let own = plain(
            root,
            &p.project,
            given.clone(),
            Some(Path::new(r"C:\Ива'н\h")),
        )
        .unwrap();
        assert!(text(&own.arguments)[4].ends_with(r"'C:\Ива''н\h'"));

        let missing = p.project.join("няма");
        assert!(plain(root, &missing, given.clone(), None).is_err());
        assert!(plain(root, &p.store.profiles(), given, None).is_err());
        let nothing = Vec::<(OsString, OsString)>::new();
        assert!(plain(root, &p.project, nothing, None).is_err());
    }

    #[test]
    fn what_is_not_the_number_of_a_conversation_is_refused() {
        let p = place();
        let simple = ID.replace('-', "");
        for bad in [
            "",
            "--last",
            "my-session",
            &simple,
            &format!("{{{ID}}}"),
            &format!("{ID} x"),
        ] {
            for profile in four_logins() {
                let c = Conversation::Return(bad.into());
                assert_eq!(
                    start(&p, &profile, &c).err(),
                    Some(DeskError::BadConversation)
                );
            }
        }
    }

    #[test]
    fn a_wrong_folder_program_or_profile_is_refused() {
        let mut p = place();
        let [claude, _, codex, _] = four_logins().try_into().unwrap();
        let (new, good) = (Conversation::New, p.project.clone());
        for (folder, problem) in [
            (good.join("няма такава"), DeskError::FolderMissing),
            (p.store.profiles(), DeskError::FolderOfTheProgram),
        ] {
            p.project = folder;
            assert_eq!(start(&p, &claude, &new).err(), Some(problem));
        }
        let other = installed(Client::Codex);
        assert_eq!(
            describe(
                &p.store,
                &claude,
                &other,
                &good,
                Way::Terminal,
                &new,
                parent()
            )
            .err(),
            Some(DeskError::ProgramOfAnotherProfile)
        );
        let elsewhere = Profile {
            provider: Provider::Other("example".into()),
            sign_in: SignIn::Key,
            ..codex
        };
        p.project = good;
        assert_eq!(
            start(&p, &elsewhere, &new).err(),
            Some(DeskError::OtherModelNotChosen)
        );
    }

    #[test]
    fn another_model_gets_its_address_and_the_user_approves_in_a_terminal_too() {
        let p = place();
        let account = four_logins().remove(0);
        let other = Profile {
            provider: Provider::Other("Ollama".into()),
            sign_in: SignIn::Key,
            other: Some(OtherModel {
                service: "ollama".into(),
                model: "glm-5.3-flash".into(),
                key: 1,
                key_since: 1,
                worked_with: None,
            }),
            ..account.clone()
        };
        let mode = |s: &Start| text(&s.arguments).contains(&"--permission-mode");
        let names = |s: &Start| -> Vec<OsString> {
            s.variables.iter().map(|(name, _)| name.clone()).collect()
        };
        for conversation in [Conversation::New, Conversation::Return(ID.into())] {
            let own = start(&p, &account, &conversation).unwrap();
            assert!(!mode(&own));
            assert!(!names(&own).contains(&"ANTHROPIC_BASE_URL".into()));
            for s in [
                start(&p, &other, &conversation).unwrap(),
                talk(&p, &other, &conversation).unwrap(),
            ] {
                let arguments = text(&s.arguments);
                let at = arguments.iter().position(|a| *a == "--permission-mode");
                assert_eq!(arguments[at.unwrap() + 1], "manual");
                let all = names(&s);
                let once: HashSet<_> = all.iter().collect();
                assert_eq!(once.len(), all.len());
                assert!(all.contains(&"ANTHROPIC_BASE_URL".into()));
                for key in ["ANTHROPIC_AUTH_TOKEN", "ANTHROPIC_API_KEY"] {
                    assert!(!all.contains(&key.into()), "{key}");
                }
            }
        }
    }
}
