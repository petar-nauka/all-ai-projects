//! Alone in its file: it changes the variables of its own process, and each file of
//! tests is a process of its own.

use desk_core::launch::Launcher;
use desk_core::profile::four_logins;
use desk_core::report::ClientReport;
use desk_core::store::{Store, TEST_FOLDERS};
use std::path::Path;
use std::process::Command;

const MADE_UP: [&str; 5] = [
    "ANTHROPIC_API_KEY",
    "CLAUDE_CODE_CHILD_SESSION",
    "CODEX_MADE_UP",
    "OPENAI_API_KEY",
    "OLLAMA_API_KEY",
];

#[test]
fn a_key_of_the_parent_does_not_reach_the_client() {
    // SAFETY: the only test in this process, before it starts any thread.
    unsafe {
        for name in MADE_UP {
            std::env::set_var(name, "made-up-value");
        }
        std::env::set_var("CODEX_HOME", "made-up-folder");
    }
    let client = Path::new(env!("CARGO_BIN_EXE_desk-test-client"));

    // Started plainly, the client does see them: the test can fail.
    let plain = Command::new(client).output().unwrap();
    let text = String::from_utf8(plain.stdout).unwrap();
    let plain: ClientReport = serde_json::from_str(&text).unwrap();
    for name in MADE_UP {
        assert!(plain.family_names.iter().any(|n| n == name), "{name}");
    }
    assert!(!text.contains("made-up-value"), "a value was printed");

    // Started by Project Desk, it sees the variable of its profile and nothing else.
    let t = tempfile::tempdir().unwrap();
    let store = Store {
        root: t.path().into(),
    };
    store.prepare(&four_logins()).unwrap();
    let l = Launcher {
        store,
        programs: client.parent().unwrap().into(),
    };
    for (profile, folder) in four_logins().iter().zip(TEST_FOLDERS) {
        let o = l.run(profile, folder).unwrap();
        assert!(o.ok, "{o:#?}");
        let names = &o
            .checks
            .iter()
            .find(|c| c.what == "family-names")
            .unwrap()
            .seen;
        assert_eq!(names, profile.client.folder_variable());
    }
}
