//! The list of variables a started process gets. Only names on the list below pass,
//! so a new variable that chooses an account or a payer is kept out without being known.

use std::ffi::{OsStr, OsString};
use std::path::Path;

/// What Windows and ordinary programs need. No name here chooses an account.
const PASSED_ON: &[&str] = &[
    "ALLUSERSPROFILE",
    "APPDATA",
    "COMMONPROGRAMFILES",
    "COMMONPROGRAMFILES(X86)",
    "COMMONPROGRAMW6432",
    "COMPUTERNAME",
    "COMSPEC",
    "HOMEDRIVE",
    "HOMEPATH",
    "LOCALAPPDATA",
    "NUMBER_OF_PROCESSORS",
    "OS",
    "PATH",
    "PATHEXT",
    "PROCESSOR_ARCHITECTURE",
    "PROGRAMDATA",
    "PROGRAMFILES",
    "PROGRAMFILES(X86)",
    "PROGRAMW6432",
    "PUBLIC",
    "SYSTEMDRIVE",
    "SYSTEMROOT",
    "TEMP",
    "TMP",
    "USERDOMAIN",
    "USERNAME",
    "USERPROFILE",
    "WINDIR",
];

/// Families that choose an account, a folder or a payer. None is on the list above;
/// they are refused by name as well, in case the list grows.
const REFUSED_FAMILIES: &[&str] = &["CLAUDE", "ANTHROPIC", "CODEX", "OPENAI", "OLLAMA"];

/// True for a name on the list. All others stay behind.
pub fn is_passed_on(name: &str) -> bool {
    // Windows does not tell upper from lower case in these names.
    let name = name.to_ascii_uppercase();
    PASSED_ON.contains(&name.as_str()) && !REFUSED_FAMILIES.iter().any(|f| name.starts_with(f))
}

/// The safe part of the parent's variables, and nothing that chooses an account.
pub fn clean(parent: impl IntoIterator<Item = (OsString, OsString)>) -> Vec<(OsString, OsString)> {
    parent
        .into_iter()
        .filter(|(name, _)| name.to_str().is_some_and(is_passed_on))
        .collect()
}

/// What a program needs to get out of a network with a proxy, or with certificates of its own:
/// https://code.claude.com/docs/en/network-config and https://learn.chatgpt.com/docs/auth, read on
/// 2026-12-31. None chooses an account. They are not on the list above, because a value can hold a
/// password: whether they go along is the choice of the user, and only their names are shown.
const OF_THE_NETWORK: &[&str] = &[
    "HTTPS_PROXY",
    "HTTP_PROXY",
    "NO_PROXY",
    "NODE_EXTRA_CA_CERTS",
    "SSL_CERT_FILE",
    "CLAUDE_CODE_CERT_STORE",
    "CLAUDE_CODE_CLIENT_CERT",
    "CLAUDE_CODE_CLIENT_KEY",
    "CLAUDE_CODE_CLIENT_KEY_PASSPHRASE",
    "CODEX_CA_CERTIFICATE",
];

pub fn is_of_the_network(name: &str) -> bool {
    OF_THE_NETWORK.iter().any(|n| n.eq_ignore_ascii_case(name))
}

/// Those of the parent's variables. Who does not want them to go along gives a parent without them.
pub fn network(
    parent: impl IntoIterator<Item = (OsString, OsString)>,
) -> impl Iterator<Item = (OsString, OsString)> {
    let ours = |name: &OsString| name.to_str().is_some_and(is_of_the_network);
    parent.into_iter().filter(move |(name, _)| ours(name))
}

/// How Claude Code is told to log in or to go to a cloud: whole families of them, because each cloud
/// has regions and logins of its own. https://code.claude.com/docs/en/env-vars and /authentication,
/// read on 2026-12-31. Of `CLAUDE_CODE_` only these three: a session of Claude Code gives the
/// programs that it starts many others of that family, and this program can be one of them.
const OF_A_LOGIN: &[&str] = &[
    "ANTHROPIC_",
    "AWS_",
    "AZURE_",
    "CLAUDE_CODE_OAUTH_",
    "CLAUDE_CODE_SKIP_",
    "CLAUDE_CODE_USE_",
    "CLOUD_ML_",
    "GOOGLE_",
    "VERTEX_",
];
/// The folder of the account, which is given to every start of Claude Code.
const FOLDER_OF_A_LOGIN: &str = "ANTHROPIC_CONFIG_DIR";

/// Those of the pages above that are a login by themselves, whatever else is set.
const LOGINS: &[&str] = &[
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "CLAUDE_CODE_OAUTH_TOKEN",
];
/// Those that send every request to a cloud, once they are on. A profile, `ANTHROPIC_PROFILE`, is not
/// here: it is looked for in the folder of the account, where the one of Windows is not.
const CLOUDS: &[&str] = &[
    "CLAUDE_CODE_USE_BEDROCK",
    "CLAUDE_CODE_USE_VERTEX",
    "CLAUDE_CODE_USE_FOUNDRY",
    "CLAUDE_CODE_USE_ANTHROPIC_AWS",
    "CLAUDE_CODE_USE_ANTHROPIC_GOOGLE_CLOUD",
    "CLAUDE_CODE_USE_MANTLE",
];

/// Whether Claude Code would work with this one and not with the login in its folder. The rest of the
/// families only goes along: an address or a model alone changes nothing about who pays.
pub fn is_a_login(name: &str, value: &OsStr) -> bool {
    let among = |all: &[&str]| all.iter().any(|one| one.eq_ignore_ascii_case(name));
    let on = |word: &str| value.eq_ignore_ascii_case(word);
    among(LOGINS) && !value.is_empty()
        || among(CLOUDS) && ["1", "true", "yes", "on"].into_iter().any(on)
}

pub fn is_of_a_login(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    name != FOLDER_OF_A_LOGIN && OF_A_LOGIN.iter().any(|f| name.starts_with(f))
}

/// Those of the parent's variables. They go only to an account for which the user has said so, and
/// each start of it waits for a press: with a key somebody pays for every message.
pub fn login(
    parent: impl IntoIterator<Item = (OsString, OsString)>,
) -> impl Iterator<Item = (OsString, OsString)> {
    let ours = |name: &OsString| name.to_str().is_some_and(is_of_a_login);
    parent.into_iter().filter(move |(name, _)| ours(name))
}

/// The safe part of the parent's variables and those of the network, for a program with no
/// account: a terminal, a command.
pub fn for_a_command(
    parent: impl IntoIterator<Item = (OsString, OsString)>,
) -> Vec<(OsString, OsString)> {
    let safe = |name: &str| is_passed_on(name) || is_of_the_network(name);
    parent
        .into_iter()
        .filter(|(name, _)| name.to_str().is_some_and(safe))
        .collect()
}

/// The whole environment of a new process: the safe part of the parent's, and the one
/// variable of the profile.
pub fn for_profile(
    parent: impl IntoIterator<Item = (OsString, OsString)>,
    variable: &str,
    folder: &Path,
) -> Vec<(OsString, OsString)> {
    let mut list = clean(parent);
    list.push((variable.into(), folder.into()));
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(parent: &[&str]) -> Vec<String> {
        let parent = parent
            .iter()
            .map(|n| (OsString::from(n), OsString::from("made-up")));
        for_profile(parent, "CODEX_HOME", Path::new(r"C:\x"))
            .into_iter()
            .map(|(n, _)| n.into_string().unwrap())
            .collect()
    }

    #[test]
    fn what_windows_needs_is_passed_on_in_any_case() {
        assert_eq!(
            names(&["SystemRoot", "Path", "TEMP", "ProgramFiles(x86)"]),
            [
                "SystemRoot",
                "Path",
                "TEMP",
                "ProgramFiles(x86)",
                "CODEX_HOME"
            ]
        );
    }

    #[test]
    fn the_five_families_are_not_passed_on() {
        let inherited = [
            "CLAUDECODE",
            "CLAUDE_CODE_CHILD_SESSION",
            "CLAUDE_CONFIG_DIR",
            "ANTHROPIC_API_KEY",
            "Anthropic_Base_Url",
            "CODEX_HOME",
            "OPENAI_API_KEY",
            "OLLAMA_API_KEY",
        ];
        assert_eq!(names(&inherited), ["CODEX_HOME"]);
    }

    #[test]
    fn an_unknown_variable_is_not_passed_on() {
        assert_eq!(
            names(&["OPENROUTER_API_KEY", "HTTPS_PROXY", "NODE_OPTIONS"]),
            ["CODEX_HOME"]
        );
    }

    #[test]
    fn those_of_the_network_go_only_where_they_are_asked_for() {
        let parent = || {
            [
                "Path",
                "https_proxy",
                "CLAUDE_CODE_CERT_STORE",
                "ALL_PROXY",
                "ANTHROPIC_API_KEY",
            ]
            .map(|n| (OsString::from(n), OsString::from("made-up")))
        };
        let names = |all: Vec<(OsString, OsString)>| {
            all.into_iter()
                .map(|(n, _)| n.into_string().unwrap())
                .collect::<Vec<_>>()
        };
        assert_eq!(names(clean(parent())), ["Path"]);
        assert_eq!(
            names(network(parent()).collect()),
            ["https_proxy", "CLAUDE_CODE_CERT_STORE"]
        );
        assert_eq!(
            names(for_a_command(parent())),
            ["Path", "https_proxy", "CLAUDE_CODE_CERT_STORE"]
        );
    }

    #[test]
    fn a_login_is_told_from_the_folder_and_from_what_a_session_gives_its_programs() {
        for name in [
            "ANTHROPIC_API_KEY",
            "anthropic_auth_token",
            "CLAUDE_CODE_USE_BEDROCK",
            "CLAUDE_CODE_OAUTH_TOKEN",
            "CLAUDE_CODE_SKIP_VERTEX_AUTH",
            "AWS_REGION",
            "CLOUD_ML_REGION",
        ] {
            assert!(is_of_a_login(name), "{name}");
            assert!(!is_passed_on(name) && !is_of_the_network(name), "{name}");
        }
        for name in [
            "ANTHROPIC_CONFIG_DIR",
            "CLAUDE_CONFIG_DIR",
            "CLAUDE_CODE_SESSION_ID",
            "CLAUDE_CODE_SESSION_ACCESS_TOKEN",
            "CLAUDE_CODE_CERT_STORE",
            "CLAUDE_CODE_PROVIDER_MANAGED_BY_HOST",
            "DISABLE_UPDATES",
            "OPENAI_API_KEY",
            "PATH",
        ] {
            assert!(!is_of_a_login(name), "{name}");
        }
    }

    #[test]
    fn the_list_itself_holds_none_of_the_families() {
        for name in PASSED_ON {
            assert!(is_passed_on(name), "{name}");
        }
    }

    #[test]
    fn the_profile_folder_replaces_an_inherited_one() {
        let parent = [(
            OsString::from("CODEX_HOME"),
            OsString::from(r"C:\inherited"),
        )];
        let list = for_profile(parent, "CODEX_HOME", Path::new(r"C:\own"));
        assert_eq!(list, [("CODEX_HOME".into(), r"C:\own".into())]);
    }
}
