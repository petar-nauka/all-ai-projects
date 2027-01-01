//! The whole list of what this window can start.

use desk_terminal::{Size, Start};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// What Windows and its programs need, the same list as in `environment.rs` of the program.
const PASSED_ON: [&str; 28] = [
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

fn clean(all: impl Iterator<Item = (OsString, OsString)>) -> Vec<(OsString, OsString)> {
    let wanted = |name: &OsString| {
        let name = name.to_string_lossy().to_uppercase();
        PASSED_ON.contains(&name.as_str())
    };
    all.filter(|(name, _)| wanted(name)).collect()
}

/// `beside` is the folder of this program, `work` the one that it made for the terminals.
pub fn find(name: &str, beside: &Path, work: &Path) -> Option<Start> {
    let (program, arguments) = match name {
        "powershell" => {
            let windows = PathBuf::from(std::env::var_os("SystemRoot")?);
            let place = r"System32\WindowsPowerShell\v1.0\powershell.exe";
            // PowerShell writes each line that is typed into one history for the whole user.
            // Trials do not belong there: this one is in the data folder of the window.
            let history = "Set-PSReadLineOption -HistorySavePath \
                           (Join-Path (Split-Path $PWD.Path) 'history.txt')";
            let arguments = ["-NoLogo", "-NoExit", "-Command", history];
            (windows.join(place), arguments.map(OsString::from).to_vec())
        }
        "helper" => (beside.join("desk-pty-helper.exe"), vec!["plain".into()]),
        "paste-helper" => (beside.join("desk-paste-helper.exe"), vec![]),
        "colours-helper" => (beside.join("desk-paste-helper.exe"), vec!["colours".into()]),
        "screen-helper" => (beside.join("desk-paste-helper.exe"), vec!["screen".into()]),
        "agent-helper" => (beside.join("desk-paste-helper.exe"), vec!["agent".into()]),
        "links-helper" => (beside.join("desk-paste-helper.exe"), vec!["links".into()]),
        "failing-helper" => (beside.join("desk-paste-helper.exe"), vec!["fails".into()]),
        "failing-late-helper" => (beside.join("desk-paste-helper.exe"), vec!["fails-late".into()]),
        "keys-helper" => (beside.join("desk-paste-helper.exe"), vec!["keys".into()]),
        _ => return None,
    };
    Some(Start {
        program,
        arguments,
        folder: work.into(),
        variables: clean(std::env::vars_os()),
        // The panel gives the real one.
        size: Size { columns: 80, rows: 25 },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_these_names_are_on_the_list() {
        let here = Path::new(r"C:\x");
        assert!(find("powershell", here, here).is_some());
        assert!(find("helper", here, here).is_some());
        assert!(find("paste-helper", here, here).is_some());
        assert!(find("keys-helper", here, here).is_some());
        assert!(find("colours-helper", here, here).is_some());
        assert!(find("screen-helper", here, here).is_some());
        assert!(find("agent-helper", here, here).is_some());
        assert!(find("links-helper", here, here).is_some());
        assert!(find("failing-helper", here, here).is_some());
        assert!(find("failing-late-helper", here, here).is_some());
        for other in ["", "cmd", "PowerShell", "powershell.exe", r"C:\Windows\System32\cmd.exe"] {
            assert!(find(other, here, here).is_none(), "{other}");
        }
    }

    #[test]
    fn nothing_of_the_agents_is_passed_on() {
        let given = [
            "Path",
            "SystemRoot",
            "CLAUDE_CONFIG_DIR",
            "ANTHROPIC_API_KEY",
            "CODEX_HOME",
            "OPENAI_API_KEY",
            "OLLAMA_HOST",
            "claude_code",
            "GITHUB_TOKEN",
        ];
        let names: Vec<_> =
            clean(given.iter().map(|n| (n.into(), "x".into()))).into_iter().map(|v| v.0).collect();
        assert_eq!(names, ["Path", "SystemRoot"]);
    }
}
