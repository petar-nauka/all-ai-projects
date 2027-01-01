//! The Codex that is installed on this computer, with a clean list of variables.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// What Windows itself sets for every program. No key and no folder of an agent is here.
const KEPT: [&str; 28] = [
    "ALLUSERSPROFILE",
    "APPDATA",
    "CommonProgramFiles",
    "CommonProgramFiles(x86)",
    "CommonProgramW6432",
    "COMPUTERNAME",
    "ComSpec",
    "HOMEDRIVE",
    "HOMEPATH",
    "LOCALAPPDATA",
    "NUMBER_OF_PROCESSORS",
    "OS",
    "PATH",
    "PATHEXT",
    "PROCESSOR_ARCHITECTURE",
    "ProgramData",
    "ProgramFiles",
    "ProgramFiles(x86)",
    "ProgramW6432",
    "PUBLIC",
    "SystemDrive",
    "SystemRoot",
    "TEMP",
    "TMP",
    "USERDOMAIN",
    "USERNAME",
    "USERPROFILE",
    "windir",
];

pub struct Installed {
    pub program: PathBuf,
    pub first_arguments: Vec<OsString>,
}

/// npm installs a `codex.cmd`, which runs a script with node; other ways give a `codex.exe`.
pub fn codex() -> Installed {
    let path = std::env::var_os("PATH").expect("PATH is not set");
    let find =
        |name: &str| std::env::split_paths(&path).map(|p| p.join(name)).find(|f| f.is_file());
    if let Some(cmd) = find("codex.cmd") {
        let script = cmd.with_file_name(r"node_modules\@openai\codex\bin\codex.js");
        if let (true, Some(node)) = (script.is_file(), find("node.exe")) {
            return Installed { program: node, first_arguments: vec![script.into()] };
        }
    }
    let program = find("codex.exe").expect("no Codex was found in PATH: this test needs one");
    Installed { program, first_arguments: vec![] }
}

/// The complete list for a Codex that keeps its things in `home`.
pub fn variables(home: &Path) -> Vec<(OsString, OsString)> {
    let mut all: Vec<_> = std::env::vars_os()
        .filter(|(name, _)| KEPT.iter().any(|k| name.eq_ignore_ascii_case(k)))
        .collect();
    all.push(("CODEX_HOME".into(), home.into()));
    all
}

/// A new empty folder in the build folder. Codex refuses to live in the one for temporary
/// files of Windows.
pub fn new_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join(name);
    if folder.exists() {
        std::fs::remove_dir_all(&folder).unwrap();
    }
    std::fs::create_dir_all(&folder).unwrap();
    folder
}
