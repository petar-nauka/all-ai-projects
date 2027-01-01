//! Without a window: what a page may ask, on repositories made in the temporary folder.

use desk_changes_bridge::{ChangesDesk, Git, Side, Unseen};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Place {
    _folder: tempfile::TempDir,
    root: PathBuf,
    git: Git,
}

/// Two projects, `1` and `2`, each with one commit and one changed file.
fn place() -> Place {
    let folder = tempfile::tempdir().unwrap();
    let settings = folder.path().join("settings");
    fs::write(&settings, "[user]\nname = a\nemail = a@example.invalid\n").unwrap();
    let mut git = Git::here();
    git.set("GIT_CONFIG_GLOBAL", settings);
    git.set("GIT_CONFIG_NOSYSTEM", "1");
    let place = Place { root: folder.path().into(), _folder: folder, git };
    for project in ["1", "2"] {
        let root = place.root.join(project);
        fs::create_dir(&root).unwrap();
        fs::write(root.join("текст.md"), "едно\n").unwrap();
        for what in [&["init", "-q"][..], &["add", "."], &["commit", "-qm", "проба"]] {
            place.run(&root, what);
        }
        fs::write(root.join("текст.md"), format!("проект {project}\n")).unwrap();
        fs::write(root.join("само тук.md"), "нищо\n").unwrap();
        place.run(&root, &["add", "само тук.md"]);
        place.run(&root, &["commit", "-qm", "проба"]);
    }
    place
}

impl Place {
    fn run(&self, root: &Path, what: &[&str]) {
        let mut git = Command::new("git");
        git.arg("-C").arg(root).args(what).env_clear().envs(self.git.variables());
        assert!(git.status().unwrap().success(), "{what:?}");
    }

    fn desk(&self) -> ChangesDesk {
        let desk = ChangesDesk::new(self.git.clone());
        desk.set_projects([(1, self.root.join("1")), (2, self.root.join("2"))]);
        desk
    }
}

fn refused<T: std::fmt::Debug>(answer: Result<T, Unseen>) -> String {
    match answer {
        Err(Unseen::Refused { why }) => why,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_page_reads_only_what_its_list_names() {
    let place = place();
    let desk = place.desk();
    // Before a list nothing is read, also what is there.
    refused(desk.texts("main", 1, "текст.md"));
    let seen = desk.look("main", 1).unwrap();
    assert_eq!(seen.files.len(), 1);
    let both = desk.texts("main", 1, "текст.md").unwrap();
    assert!(matches!(both.new, Side::Text { text, .. } if text == "проект 1\n"));
    refused(desk.texts("main", 1, "само тук.md"));
    refused(desk.texts("main", 1, "../2/текст.md"));
    refused(desk.texts("main", 2, "текст.md"));
    refused(desk.texts("other", 1, "текст.md"));
    desk.leave("main");
    refused(desk.texts("main", 1, "текст.md"));
}

#[test]
fn a_project_that_the_program_did_not_give_is_not_looked_at() {
    let place = place();
    let desk = place.desk();
    refused(desk.look("main", 3));
    desk.look("main", 1).unwrap();
    desk.set_projects([(2, place.root.join("2"))]);
    refused(desk.look("main", 1));
    refused(desk.texts("main", 1, "текст.md"));
}

#[test]
fn a_new_question_gives_the_old_one_up_and_a_stop_ends_it() {
    let place = place();
    let tools = place.root.join("tools");
    fs::create_dir(&tools).unwrap();
    fs::copy(env!("CARGO_BIN_EXE_desk-changes-slow"), tools.join("git.exe")).unwrap();
    let mut slow = place.git.clone();
    slow.set("PATH", &tools);
    let desk = place.desk();
    desk.set_git(slow);
    let ask = |desk: &ChangesDesk| {
        let desk = desk.clone();
        std::thread::spawn(move || desk.look("main", 1))
    };
    let first = ask(&desk);
    std::thread::sleep(std::time::Duration::from_millis(300));
    let second = ask(&desk);
    assert_eq!(first.join().unwrap(), Err(Unseen::Stopped));
    std::thread::sleep(std::time::Duration::from_millis(300));
    desk.stop("main");
    assert_eq!(second.join().unwrap(), Err(Unseen::Stopped));
}
