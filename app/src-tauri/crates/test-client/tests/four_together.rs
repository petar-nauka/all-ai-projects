//! Real processes on generated folders: the test client is started, not imitated.

use desk_core::error::DeskError;
use desk_core::launch::{Launcher, Outcome, ran_together};
use desk_core::profile::{Profile, Provider, SignIn, four_logins};
use desk_core::store::{Store, TEST_FOLDERS};
use std::collections::HashSet;
use std::path::Path;
use std::time::{Duration, Instant};

fn launcher(root: &Path) -> Launcher {
    let store = Store { root: root.into() };
    store.prepare(&four_logins()).unwrap();
    let client = Path::new(env!("CARGO_BIN_EXE_desk-test-client"));
    Launcher {
        store,
        programs: client.parent().unwrap().into(),
    }
}

fn seen<'a>(o: &'a Outcome, what: &str) -> &'a str {
    &o.checks.iter().find(|c| c.what == what).unwrap().seen
}

#[test]
fn four_profiles_started_at_once_each_see_their_own_folder() {
    let t = tempfile::tempdir().unwrap();
    let l = launcher(t.path());
    let pairs: Vec<_> = four_logins()
        .into_iter()
        .zip(TEST_FOLDERS)
        .map(|(p, f)| (p, f.to_string()))
        .collect();

    let outcomes: Vec<Outcome> = l
        .run_together(&pairs)
        .into_iter()
        .map(|r| r.unwrap())
        .collect();

    for o in &outcomes {
        assert!(o.ok, "{o:#?}");
    }
    let ids: Vec<_> = outcomes.iter().map(|o| o.profile_id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "claude-personal",
            "claude-work",
            "codex-personal",
            "codex-work"
        ]
    );
    for what in [
        "working-folder",
        "working-marker",
        "profile-folder",
        "profile-marker",
    ] {
        let different: HashSet<_> = outcomes.iter().map(|o| seen(o, what)).collect();
        assert_eq!(different.len(), 4, "{what}");
    }
    for (o, variable) in outcomes.iter().zip([
        "CLAUDE_CONFIG_DIR",
        "CLAUDE_CONFIG_DIR",
        "CODEX_HOME",
        "CODEX_HOME",
    ]) {
        assert_eq!(seen(o, "profile-variable"), variable);
        assert_eq!(seen(o, "family-names"), variable);
    }
    assert!(
        ran_together(&outcomes),
        "the four were not running at the same moment"
    );
}

#[test]
fn a_missing_marker_is_noticed() {
    let t = tempfile::tempdir().unwrap();
    let l = launcher(t.path());
    let profile = four_logins().remove(0);
    let marker = l
        .store
        .test_folders()
        .join(TEST_FOLDERS[0])
        .join("project-desk-marker.txt");
    assert!(l.run(&profile, TEST_FOLDERS[0]).unwrap().ok);
    std::fs::remove_file(&marker).unwrap();
    let bad = l.run(&profile, TEST_FOLDERS[0]).unwrap();
    assert!(!bad.ok, "a folder without a marker must not count as proof");
}

#[test]
fn refusals_start_nothing() {
    let t = tempfile::tempdir().unwrap();
    let l = launcher(t.path());
    let good = four_logins().remove(0);

    for bad in ["..", r"..\profiles", r"C:\Windows", "няма такава"] {
        let e = l.run(&good, bad).unwrap_err();
        assert!(
            matches!(e, DeskError::BadFolderName | DeskError::FolderMissing),
            "{bad}: {e:?}"
        );
    }

    let other = Profile {
        provider: Provider::Other("example".into()),
        sign_in: SignIn::Key,
        ..good.clone()
    };
    assert_eq!(
        l.run(&other, TEST_FOLDERS[0]).unwrap_err(),
        DeskError::OtherModelNotChosen
    );

    let nowhere = Launcher {
        store: l.store.clone(),
        programs: t.path().into(),
    };
    assert_eq!(
        nowhere.run(&good, TEST_FOLDERS[0]).unwrap_err(),
        DeskError::ProgramMissing
    );
}

#[test]
fn one_refused_profile_does_not_stop_the_other_three() {
    let t = tempfile::tempdir().unwrap();
    let l = launcher(t.path());
    let mut pairs: Vec<_> = four_logins()
        .into_iter()
        .zip(TEST_FOLDERS)
        .map(|(p, f)| (p, f.to_string()))
        .collect();
    pairs[1].0.sign_in = SignIn::Key;
    let began = Instant::now();
    let results = l.run_together(&pairs);
    assert!(
        began.elapsed() < Duration::from_secs(20),
        "they waited for it"
    );
    let ok: Vec<_> = results
        .iter()
        .map(|r| r.as_ref().is_ok_and(|o| o.ok))
        .collect();
    assert_eq!(ok, [true, false, true, true]);
}
