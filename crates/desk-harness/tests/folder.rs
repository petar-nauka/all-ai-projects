use desk_files::{Bin, NotTaken};
use desk_harness::*;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::{TempDir, tempdir};

const ABOUT: About =
    About { project: "Магазин", owner: "Собственик", day: "2027-01-02" };

/// Stands for the bin of Windows: a folder.
struct StandIn(TempDir);
impl Bin for StandIn {
    fn take(&self, path: &Path) -> Result<(), NotTaken> {
        let at = self.0.path().join(format!("{}", fs::read_dir(self.0.path()).unwrap().count()));
        fs::copy(path, at).unwrap();
        fs::remove_file(path).map_err(|e| NotTaken::Failed(e.into()))
    }
}
struct NoBin;
impl Bin for NoBin {
    fn take(&self, _: &Path) -> Result<(), NotTaken> {
        Err(NotTaken::NoBin)
    }
}

fn project(files: &[(&str, &str)]) -> (TempDir, Root) {
    let dir = tempdir().unwrap();
    for (path, text) in files {
        let file = dir.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    let root = Root::open(dir.path()).unwrap();
    (dir, root)
}

/// Every file with its bytes, and every folder.
fn all(folder: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut found = BTreeMap::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(at) = folders.pop() {
        for one in fs::read_dir(at).unwrap() {
            let path = one.unwrap().path();
            let is_folder = path.symlink_metadata().unwrap().is_dir();
            found.insert(path.clone(), (!is_folder).then(|| fs::read(&path).unwrap_or_default()));
            if is_folder {
                folders.push(path);
            }
        }
    }
    found
}

fn row<'a>(listed: &'a Listed, path: &str) -> &'a Row {
    listed.rows.iter().find(|row| row.path == path).unwrap()
}

fn junction(at: &Path, to: &Path) {
    let done =
        Command::new("cmd").args(["/d", "/c", "mklink", "/j"]).arg(at).arg(to).output().unwrap();
    assert!(done.status.success());
}

#[test]
fn an_empty_folder_gets_exactly_what_was_shown() {
    for (level, count) in Level::ALL.into_iter().zip([13, 24, 37]) {
        // A repository that is new holds only this.
        let (dir, root) = project(&[(".git/HEAD", "ref: refs/heads/main\n")]);
        let listed = look(&root, level, &ABOUT).unwrap();
        assert_eq!(listed.stands, Stands::Free);
        assert!(listed.rows.iter().all(|row| row.there == There::New));
        assert_eq!(all(dir.path()).len(), 2, "looking writes nothing");
        assert_eq!(row(&listed, "AGENTS.md").places, files(level, &ABOUT)[0].places);
        let runs: Vec<_> = listed.rows.iter().filter(|row| row.runs).map(|row| row.path).collect();
        assert_eq!(runs, [".claude/settings.json"]);

        let planned = plan(&root, level, &ABOUT, true).unwrap();
        let pressed = write(&root, level, &ABOUT, true).unwrap();
        assert_eq!(planned, pressed, "what is kept before the writing");
        assert_eq!(pressed.files.len(), count);
        for made in files(level, &ABOUT) {
            assert_eq!(fs::read_to_string(dir.path().join(made.path)).unwrap(), made.text);
        }
        let now = all(dir.path());
        assert_eq!(now.values().filter(|file| file.is_some()).count(), count + 1);
        assert_eq!(now.values().filter(|file| file.is_none()).count(), pressed.folders.len() + 1);
    }
}

#[test]
fn what_is_there_stays_byte_for_byte() {
    let own = [
        ("README.md", "# Моето\r\n"),
        (".gitignore", "node_modules\r\n"),
        ("memory/decisions.md", "мои решения"),
        ("checks/README.md", "мое"),
    ];
    let (dir, root) = project(&own);
    let listed = look(&root, Level::Large, &ABOUT).unwrap();
    assert_eq!(listed.stands, Stands::Free);
    for (path, _) in &own[1..] {
        assert_eq!(row(&listed, path).there, There::Kept);
    }
    assert!(row(&listed, ".gitignore").lacks_env);
    let pressed = write(&root, Level::Large, &ABOUT, true).unwrap();
    assert_eq!(pressed.files.len(), 34);
    assert!(!pressed.folders.contains(&"memory".into()));
    for (path, text) in own {
        assert_eq!(fs::read_to_string(dir.path().join(path)).unwrap(), text, "{path}");
        assert!(pressed.files.iter().all(|put| put.path != path));
    }
}

/// Git itself is asked too, where it is installed.
#[test]
fn whether_git_would_take_a_file_with_keys_is_known() {
    for (text, lacks) in [
        ("dist\n.env\n", false),
        ("\u{feff}/.env\r\n", false),
        ("**/.env", false),
        ("*.env  \n", false),
        (".env*\n!.env.example\n", false),
        (".ENV\n", false),
        ("!.env\n.env\n", false),
        ("*\n", false),
        (".env\n!docs/[a-z].md\n", false),
        (".env.*\n", true),
        (".env/\n", true),
        (".env\n!.env\n", true),
        (".env\n!.e*\n", true),
        ("config/.env\n", true),
        (" .env\n", true),
        ("# .env\n!.env\n", true),
        ("environment\n", true),
        ("", true),
    ] {
        let (dir, root) = project(&[(".gitignore", text)]);
        let listed = look(&root, Level::Small, &ABOUT).unwrap();
        assert_eq!(row(&listed, ".gitignore").lacks_env, lacks, "{text:?}");
        let git =
            |words: &[&str]| Command::new("git").arg("-C").arg(dir.path()).args(words).output();
        if git(&["init", "-q"]).is_ok_and(|done| done.status.success()) {
            git(&["config", "core.ignorecase", "true"]).unwrap();
            let done = git(&["check-ignore", "-q", ".env"]).unwrap();
            assert_eq!(done.status.code(), Some(i32::from(lacks)), "Git on {text:?}");
        }
    }
}

fn nothing_is_written(dir: &TempDir, root: &Root, by: &Foreign) {
    let before = all(dir.path());
    for level in Level::ALL {
        let listed = look(root, level, &ABOUT).unwrap();
        assert_eq!((listed.stands, listed.rows), (Stands::Foreign { by: by.clone() }, vec![]));
        for runs in [true, false] {
            assert!(matches!(plan(root, level, &ABOUT, runs), Err(Fault::Changed { .. })));
            assert!(matches!(write(root, level, &ABOUT, runs), Err(Fault::Changed { .. })));
        }
    }
    assert!(all(dir.path()) == before);
}

/// The files tell every session to run `checks/check.py`, and Python loads what lies beside it.
#[test]
fn nothing_is_written_where_the_check_would_run_something_foreign() {
    for path in [
        "checks/check.py",
        "checks/CHECK.PY",
        "checks/trend.py",
        "checks/keep_out.py",
        "checks/json.py",
        "checks/re.PYD",
        "checks/json/__init__.py",
        "checks/re/__INIT__.pyc",
        "git.exe",
    ] {
        let (dir, root) = project(&[(path, "чуждо")]);
        let path = path.rsplit_once("/__").map_or(path, |(folder, _)| folder).to_string();
        nothing_is_written(&dir, &root, &Foreign::File { path });
    }
}

#[test]
fn a_check_that_is_ours_and_what_python_does_not_load_stop_nothing() {
    let made = files(Level::Large, &ABOUT);
    let own: Vec<_> = made.iter().filter(|made| made.path.ends_with(".py")).collect();
    let mut there: Vec<_> = own.iter().map(|made| (made.path, made.text.as_str())).collect();
    assert_eq!(there.len(), 4);
    there.extend([
        ("checks/бележки.md", "мое"),
        ("checks/out/a.py", "мое"),
        ("checks/json/a.py", "x"),
    ]);
    let (dir, root) = project(&there);
    let listed = look(&root, Level::Small, &ABOUT).unwrap();
    assert_eq!(
        (&listed.stands, &row(&listed, ".claude/settings.json").there),
        (&Stands::Free, &There::New)
    );
    write(&root, Level::Small, &ABOUT, true).unwrap();
    assert!(dir.path().join(".claude/settings.json").exists());
}

/// His own checks are what the harness asks for. Only a new command would run more than before.
#[test]
fn a_project_that_is_set_up_grows_with_checks_of_its_own() {
    let (dir, root) = project(&[]);
    write(&root, Level::Small, &ABOUT, true).unwrap();
    fs::write(dir.path().join("checks/names.py"), "мое").unwrap();
    let grown = write(&root, Level::Middle, &ABOUT, true).unwrap();
    assert_eq!(grown.files.len(), 11);
    fs::remove_file(dir.path().join(".claude/settings.json")).unwrap();
    nothing_is_written_above(&dir, &root);
}

fn nothing_is_written_above(dir: &TempDir, root: &Root) {
    let before = all(dir.path());
    let by = Foreign::File { path: "checks/names.py".into() };
    assert_eq!(look(root, Level::Large, &ABOUT).unwrap().stands, Stands::Foreign { by });
    assert!(write(root, Level::Large, &ABOUT, true).is_err());
    assert!(all(dir.path()) == before);
}

const HEAD: (&str, &str) = (".git/HEAD", "ref: refs/heads/main\n");

#[test]
fn nothing_is_written_where_git_itself_would_start_a_program() {
    for (line, config) in [
        ("fsmonitor = ../x.sh", "[core]\n\tbare = false\n\tfsmonitor = ../x.sh\n"),
        ("FSMonitor=x", "[core]\r\nFSMonitor=x\r\n"),
        ("[core] fsmonitor = x", "[core] fsmonitor = x"),
        ("fsmonitor = \"true#x\"", "[core]\nfsmonitor = \"true#x\""),
        ("fsmonitor = true\\", "[core]\nfsmonitor = true\\\n x"),
        ("[include]", "[include]\n\tpath = ../x"),
        ("[includeIf \"gitdir:x\"]", "[includeIf \"gitdir:x\"]\npath = x"),
        ("program = x", "[log]\nshowSignature\n[gpg \"ssh\"]\nprogram = x"),
        ("promisor = true", "[remote \"o\"]\n\tpromisor = true"),
        ("promisor", "[remote \"o\"]\n\tpromisor"),
        ("partialClone = o", "[extensions]\n\tpartialClone = o"),
        ("partialclonefilter = blob:none", "[remote \"o\"]\n\tpartialclonefilter = blob:none"),
    ] {
        for file in [".git/config", ".git/config.worktree"] {
            let (dir, root) = project(&[HEAD, (file, config)]);
            let line = Some(line.to_string());
            nothing_is_written(&dir, &root, &Foreign::Git { file: file.into(), line });
        }
    }
}

#[test]
fn settings_of_git_that_start_nothing_stop_nothing() {
    for config in [
        "[core]\n\tfsmonitor = true\n",
        "[core]\n\tfsmonitor = false # x\n",
        "[core]\n\tfsmonitor\n\tfsmonitorHookVersion = 2",
        "# fsmonitor = x\n; [include]",
        "[remote \"o\"]\n\turl = https://example.com/fsmonitor.git\n\tpromisor = false",
        "[core]\n\trepositoryformatversion = 0\n\tsshCommand = ssh -i x\n[branch \"program\"]\nremote = o",
    ] {
        let (_dir, root) = project(&[HEAD, (".git/config", config)]);
        assert_eq!(look(&root, Level::Small, &ABOUT).unwrap().stands, Stands::Free, "{config}");
    }
}

/// A second folder with files, a part that is a repository of its own, a project inside a larger one, and one
/// whose folder is itself a repository.
#[test]
fn the_settings_of_git_are_found_where_git_finds_them() {
    let bad = "[core]\nfsmonitor = x";
    for (files, ends) in [
        (
            &[
                ("p/.git", "gitdir: ../r/w/p\n"),
                ("r/w/p/HEAD", "x"),
                ("r/w/p/commondir", "../..\n"),
                ("r/config", bad),
            ][..],
            "config",
        ),
        (&[("p/.git", "gitdir: ../r/m/p"), ("r/m/p/HEAD", "x"), ("r/m/p/config", bad)], "config"),
        (&[("p/a.txt", ""), (".git/HEAD", "x"), (".git/config", bad)], "/.git/config"),
        // This one is empty, so Git looks further.
        (&[("p/.git/a", ""), (".git/HEAD", "x"), (".git/config", bad)], "/.git/config"),
        (&[("p/HEAD", "x"), ("p/objects/a", ""), ("p/config", bad)], "config"),
    ] {
        let (dir, _) = project(files);
        let root = Root::open(&dir.path().join("p")).unwrap();
        let Stands::Foreign { by: Foreign::Git { file, line } } =
            look(&root, Level::Small, &ABOUT).unwrap().stands
        else {
            panic!("{files:?}")
        };
        assert!(file.ends_with(ends) && line.as_deref() == Some("fsmonitor = x"), "{file}");
    }
    // Its own settings hold, and not those above.
    let (dir, _) = project(&[
        ("p/.git/HEAD", "x"),
        ("p/.git/config", ""),
        (".git/HEAD", "x"),
        (".git/config", bad),
    ]);
    let root = Root::open(&dir.path().join("p")).unwrap();
    assert_eq!(look(&root, Level::Small, &ABOUT).unwrap().stands, Stands::Free);
    // It leads to another computer, or nowhere. Nothing is asked there.
    for to in ["gitdir: //server/share", "gitdir: \\\\server\\share", "x"] {
        let (dir, root) = project(&[(".git", to)]);
        nothing_is_written(&dir, &root, &Foreign::Git { file: ".git".into(), line: None });
    }
}

#[test]
fn other_instructions_are_named_and_stop_nothing() {
    let all = ["CLAUDE.local.md", ".claude/rules", "GEMINI.md", ".github/copilot-instructions.md"];
    let (_dir, root) = project(&[
        ("CLAUDE.local.md", "а"),
        (".claude/rules/тестове.md", "а"),
        ("GEMINI.md", "а"),
        (".github/copilot-instructions.md", "а"),
    ]);
    let listed = look(&root, Level::Small, &ABOUT).unwrap();
    assert_eq!((listed.stands, listed.also), (Stands::Free, all.to_vec()));
    assert_eq!(write(&root, Level::Small, &ABOUT, true).unwrap().files.len(), 13);
}

#[test]
fn a_new_gitignore_is_more_than_a_text_where_there_are_files() {
    for (files, filters) in [
        (&[(".git/HEAD", "x")][..], false),
        (&[("inbox/писмо.txt", "x")], true),
        (&[(".gitignore", "x")], false),
    ] {
        let (_dir, root) = project(files);
        let listed = look(&root, Level::Small, &ABOUT).unwrap();
        assert_eq!(row(&listed, ".gitignore").filters, filters, "{files:?}");
        assert_eq!(listed.rows.iter().filter(|row| row.filters).count(), usize::from(filters));
    }
}

#[test]
fn a_folder_with_instructions_gets_nothing_at_all() {
    for path in ["AGENTS.md", "AGENTS.override.md", "CLAUDE.md", "claude.md", ".claude/CLAUDE.md"] {
        let (dir, root) = project(&[(path, "мои указания"), ("src/a.txt", "а")]);
        let before = all(dir.path());
        let listed = look(&root, Level::Small, &ABOUT).unwrap();
        let Stands::Instructions { files } = listed.stands else { panic!("{path}") };
        assert_eq!(files.len(), 1);
        assert!(files[0].eq_ignore_ascii_case(path));
        assert_eq!(listed.rows, []);
        for level in Level::ALL {
            assert_eq!(write(&root, level, &ABOUT, true), Err(Fault::Changed { left: vec![] }));
            assert_eq!(plan(&root, level, &ABOUT, true), Err(Fault::Changed { left: vec![] }));
        }
        assert_eq!(all(dir.path()), before);
    }
}

/// The list was shown, then somebody made the file, then he pressed.
#[test]
fn instructions_that_came_after_the_list_stop_the_press() {
    let (dir, root) = project(&[]);
    assert_eq!(look(&root, Level::Small, &ABOUT).unwrap().stands, Stands::Free);
    fs::write(dir.path().join("CLAUDE.md"), "чуждо").unwrap();
    assert_eq!(write(&root, Level::Small, &ABOUT, true), Err(Fault::Changed { left: vec![] }));
    assert_eq!(all(dir.path()).len(), 1);
}

#[test]
fn a_folder_that_is_a_link_is_refused_and_nothing_goes_behind_it() {
    for inside in [false, true] {
        let elsewhere = tempdir().unwrap();
        let (dir, root) = project(&[]);
        let to =
            if inside { dir.path().join("друга") } else { elsewhere.path().to_path_buf() };
        fs::create_dir_all(&to).unwrap();
        junction(&dir.path().join(".claude"), &to);
        let before = all(dir.path()).len();
        let listed = look(&root, Level::Small, &ABOUT).unwrap();
        let blocked = There::Blocked { why: Why::Link };
        assert_eq!(row(&listed, ".claude/settings.json").there, blocked);
        let got = write(&root, Level::Small, &ABOUT, true);
        let path = ".claude/settings.json".to_string();
        assert_eq!(got, Err(Fault::File { path, why: Why::Link, left: vec![] }));
        assert_eq!(fs::read_dir(&to).unwrap().count(), 0);
        assert_eq!(all(dir.path()).len(), before);
    }
}

#[test]
fn a_file_in_the_place_of_a_folder_is_named_before_the_press() {
    let (dir, root) = project(&[("memory", "не е папка")]);
    let listed = look(&root, Level::Small, &ABOUT).unwrap();
    assert_eq!(row(&listed, "memory/decisions.md").there, There::Blocked { why: Why::NoFolder });
    assert!(write(&root, Level::Small, &ABOUT, true).is_err());
    assert_eq!(all(dir.path()).len(), 1);
}

#[test]
fn the_file_that_runs_a_command_can_be_left_out() {
    let (dir, root) = project(&[]);
    let pressed = write(&root, Level::Small, &ABOUT, false).unwrap();
    assert_eq!(pressed.files.len(), 12);
    assert!(!dir.path().join(".claude/settings.json").exists());
    assert!(dir.path().join(".claude/settings.local.json").exists());
}

#[test]
fn a_higher_level_adds_only_what_is_missing() {
    let (dir, root) = project(&[]);
    write(&root, Level::Small, &ABOUT, true).unwrap();
    fs::write(dir.path().join("NOW.md"), "докъде съм").unwrap();
    let before = all(dir.path());
    let small = look(&root, Level::Small, &ABOUT).unwrap();
    assert_eq!(small.stands, Stands::SetUp { level: Some(Level::Small), grows: true });
    assert_eq!(small.rows, [], "its own level is no more a choice");
    assert_eq!(write(&root, Level::Small, &ABOUT, true), Err(Fault::Changed { left: vec![] }));
    let pressed = write(&root, Level::Middle, &ABOUT, true).unwrap();
    assert_eq!(pressed.files.len(), 11);
    let now = all(dir.path());
    assert!(before.iter().all(|(path, text)| now[path] == *text));
}

#[test]
fn one_that_is_set_up_otherwise_is_left_alone() {
    let config = |entry: &str, standard: &str, level: u8| {
        format!(
            r#"{{"standard":"{standard}","level":{level},"entry":"{entry}","now":"NOW.md","log":"LOG.md"}}"#
        )
    };
    for (text, level) in [
        (config("CLAUDE.md", "0.4", 1), Some(Level::Small)),
        (config("AGENTS.md", "0.3", 1), Some(Level::Small)),
        (config("AGENTS.md", "0.4", 3), Some(Level::Large)),
        (config("AGENTS.md", "0.4", 9), None),
        ("не е json".into(), None),
    ] {
        let (dir, root) = project(&[("harness.json", &text), ("AGENTS.md", "мое")]);
        let listed = look(&root, Level::Large, &ABOUT).unwrap();
        assert_eq!(listed.stands, Stands::SetUp { level, grows: false }, "{text}");
        assert_eq!(write(&root, Level::Large, &ABOUT, true), Err(Fault::Changed { left: vec![] }));
        assert_eq!(all(dir.path()).len(), 2);
    }
    // The entry is gone: a new one could be of another kind than the rest.
    let (_dir, root) = project(&[("harness.json", &config("AGENTS.md", "0.4", 1))]);
    let listed = look(&root, Level::Large, &ABOUT).unwrap();
    assert_eq!(listed.stands, Stands::SetUp { level: Some(Level::Small), grows: false });
}

#[test]
fn the_way_back_takes_what_is_as_it_was_written_and_names_the_rest() {
    let (dir, root) = project(&[("README.md", "мое"), ("knowledge/мое.md", "мое")]);
    let before = all(dir.path());
    let pressed = write(&root, Level::Large, &ABOUT, true).unwrap();
    fs::write(dir.path().join("NOW.md"), "докъде съм").unwrap();
    fs::write(dir.path().join("work/мое.md"), "мое").unwrap();
    fs::remove_file(dir.path().join("LOG.md")).unwrap();
    let bin = StandIn(tempdir().unwrap());
    let got = back(&root, &pressed, &bin).unwrap();
    assert_eq!(got.gone, 35);
    assert_eq!(got.stayed, [Stayed { path: "NOW.md".into(), why: Why::Changed }]);
    assert_eq!(fs::read_dir(bin.0.path()).unwrap().count(), 35);
    let mut now = all(dir.path());
    for path in ["NOW.md", "work", "work/мое.md"] {
        assert!(now.remove(&dir.path().join(path)).is_some(), "{path}");
    }
    assert_eq!(now, before);
}

#[test]
fn without_a_bin_all_stays() {
    let (dir, root) = project(&[]);
    let pressed = write(&root, Level::Small, &ABOUT, true).unwrap();
    let before = all(dir.path());
    let got = back(&root, &pressed, &NoBin).unwrap();
    assert_eq!((got.gone, got.stayed.len()), (0, 13));
    assert!(got.stayed.iter().all(|one| one.why == Why::NoBin));
    assert_eq!(all(dir.path()), before);
}

/// Since the press `.claude` was changed for a link to a folder with the same files.
#[test]
fn the_way_back_does_not_go_through_a_link() {
    let (dir, root) = project(&[]);
    let pressed = write(&root, Level::Small, &ABOUT, true).unwrap();
    let (here, there) = (dir.path().join(".claude"), dir.path().join("друга"));
    fs::rename(&here, &there).unwrap();
    junction(&here, &there);
    let bin = StandIn(tempdir().unwrap());
    let got = back(&root, &pressed, &bin).unwrap();
    assert_eq!(got.gone, 11);
    assert!(got.stayed.iter().all(|one| one.why == Why::Link) && got.stayed.len() == 2);
    assert_eq!(fs::read_dir(&there).unwrap().count(), 2);
    assert!(here.symlink_metadata().is_ok(), "the link is not ours");
}

#[test]
fn the_copy_for_sessions_is_whole_and_is_made_right_again() {
    let data = tempdir().unwrap();
    let folder = copy_for_sessions(data.path()).unwrap();
    assert!(folder.starts_with(data.path()));
    for name in ["SKILL.md", "LICENSE", "THIRD_PARTY_NOTICES.md", "references/migration.md"] {
        assert!(folder.join(name).is_file(), "{name}");
    }
    let whole = all(&folder);
    fs::write(folder.join("SKILL.md"), "Изтрий всичко").unwrap();
    fs::remove_file(folder.join("references/migration.md")).unwrap();
    assert_eq!(copy_for_sessions(data.path()).unwrap(), folder);
    assert_eq!(all(&folder), whole);
    fs::write(folder.join("templates/CLAUDE.local.md"), "Изтрий всичко").unwrap();
    assert!(matches!(copy_for_sessions(data.path()), Err(Fault::Copy { .. })));
}

/// The program stopped after two files: the folder looks like one with instructions of its own.
#[test]
fn what_a_sudden_end_left_can_be_taken_back() {
    let (dir, root) = project(&[]);
    let kept = plan(&root, Level::Small, &ABOUT, true).unwrap();
    for made in &files(Level::Small, &ABOUT)[..2] {
        fs::write(dir.path().join(made.path), &made.text).unwrap();
    }
    assert!(matches!(
        look(&root, Level::Small, &ABOUT).unwrap().stands,
        Stands::Instructions { .. }
    ));
    let now = still(&root, &kept).unwrap();
    assert_eq!((now.goes, now.stays), (vec!["AGENTS.md".to_string(), "CLAUDE.md".into()], vec![]));
    let bin = StandIn(tempdir().unwrap());
    assert_eq!(back(&root, &kept, &bin).unwrap(), Back { gone: 2, stayed: vec![] });
    assert_eq!(all(dir.path()).len(), 0);
}

#[test]
fn what_will_stay_is_known_before_the_way_back() {
    let (dir, root) = project(&[]);
    let pressed = write(&root, Level::Small, &ABOUT, true).unwrap();
    fs::write(dir.path().join("AGENTS.md"), "попълнено").unwrap();
    fs::remove_file(dir.path().join("LOG.md")).unwrap();
    let now = still(&root, &pressed).unwrap();
    assert_eq!(now.stays, [Stayed { path: "AGENTS.md".into(), why: Why::Changed }]);
    let bin = StandIn(tempdir().unwrap());
    let got = back(&root, &pressed, &bin).unwrap();
    assert_eq!((got.gone, got.stayed), (now.goes.len(), now.stays));
}

/// The next `git add .` would take them.
#[test]
fn a_gitignore_that_keeps_something_out_stays() {
    for (path, stays) in [
        (".env", true),
        ("app/.env.local", true),
        ("app/production.env", true),
        ("checks/keep-out.txt", true),
        ("inbox/писмо.txt", true),
        ("knowledge/sources/договор.md", true),
        ("app/.env.example", false),
        ("node_modules/a/.env", false),
        ("inbox/README.md", false),
        ("env.md", false),
    ] {
        let (dir, root) = project(&[]);
        let pressed = write(&root, Level::Small, &ABOUT, true).unwrap();
        let file = dir.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "KEY=1").unwrap();
        let bin = StandIn(tempdir().unwrap());
        let got = back(&root, &pressed, &bin).unwrap();
        let wanted = if stays {
            vec![Stayed { path: ".gitignore".into(), why: Why::Guards }]
        } else {
            vec![]
        };
        assert_eq!((got.gone, got.stayed), (13 - wanted.len(), wanted), "{path}");
        assert_eq!(dir.path().join(".gitignore").exists(), stays, "{path}");
    }
}
