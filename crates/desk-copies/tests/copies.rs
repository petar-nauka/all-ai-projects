//! Made-up projects in the temporary folder. Git gets an empty file as the settings of the user and none of
//! the computer.

use desk_copies::{Ask, Copies, Copy, Made, Removed, Untaken};
use desk_versions::{Git, Kind, Left, Refused, Step, Three, Versions, Why};
use std::collections::BTreeMap;
use std::fs;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;

const ONE: i64 = 7;

fn go() -> impl FnMut(Step) -> bool {
    |_| true
}

struct Place {
    _folder: tempfile::TempDir,
    root: PathBuf,
    data: PathBuf,
    git: Git,
    versions: Arc<Versions>,
    copies: Copies,
}

/// Each file below with its bytes, those of Git too.
fn whole(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let (mut all, mut wait) = (BTreeMap::new(), vec![folder.to_owned()]);
    while let Some(folder) = wait.pop() {
        for entry in fs::read_dir(folder).into_iter().flatten() {
            let (path, is) = entry.map(|entry| (entry.path(), entry.file_type().unwrap())).unwrap();
            if is.is_dir() {
                wait.push(path);
            } else if is.is_file() {
                all.insert(path.clone(), fs::read(path).unwrap());
            }
        }
    }
    all
}

fn write(folder: &Path, path: &str, text: &str) {
    let path = folder.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn text(folder: &Path, path: &str) -> Option<String> {
    fs::read_to_string(folder.join(path)).ok()
}

fn owned(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| path.to_string()).collect()
}

fn paths(lines: &[desk_versions::Line]) -> Vec<&str> {
    lines.iter().map(|line| &*line.path).collect()
}

impl Place {
    fn plain(files: &[(&str, &str)]) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let (root, data) = (folder.path().join("моят проект"), folder.path().join("данни"));
        fs::create_dir(&root).unwrap();
        fs::create_dir(&data).unwrap();
        fs::write(folder.path().join("settings"), "").unwrap();
        let mut git = Git::here();
        git.set("GIT_CONFIG_GLOBAL", folder.path().join("settings"));
        git.set("GIT_CONFIG_NOSYSTEM", "1");
        git.set("GIT_CEILING_DIRECTORIES", folder.path());
        for (path, text) in files {
            write(&root, path, text);
        }
        let versions = Arc::new(Versions::of(&data, &[], git.clone()));
        let copies = Copies::of(&data, Arc::clone(&versions), git.clone());
        Self { _folder: folder, root, data, git, versions, copies }
    }

    fn with(files: &[(&str, &str)]) -> Self {
        let place = Self::plain(files);
        place.begin(&place.root);
        place
    }

    fn begin(&self, folder: &Path) {
        self.run(folder, &["init", "-q", "-b", "главен"]);
        self.run(folder, &["config", "user.name", "Проба"]);
        self.run(folder, &["config", "user.email", "proba@example.invalid"]);
        self.run(folder, &["config", "core.autocrlf", "false"]);
        self.run(folder, &["add", "-A"]);
        self.run(folder, &["commit", "-q", "-m", "проба"]);
    }

    fn run(&self, folder: &Path, what: &[&str]) -> String {
        let mut git = Command::new("git");
        git.arg("-c").arg("core.quotePath=false").arg("-C").arg(folder).args(what);
        let done = git.env_clear().envs(self.git.variables()).output().unwrap();
        assert!(done.status.success(), "{what:?}: {}", String::from_utf8_lossy(&done.stderr));
        String::from_utf8(done.stdout).unwrap()
    }

    fn try_make(&self, name: &str, with: &[&str]) -> Result<Made, Refused> {
        let ask = Ask { name: name.into(), with: owned(with), much: false };
        self.copies.make(ONE, &self.root, &ask, &mut go())
    }

    fn make(&self, name: &str) -> (Copy, PathBuf) {
        let copy = self.try_make(name, &[]).unwrap().copy;
        let folder = copy.folder.clone().unwrap();
        (copy, folder)
    }

    fn list(&self, copy: &Copy) -> Three {
        self.copies.compare(copy.number, &self.root, &mut go()).unwrap()
    }

    fn take(&self, copy: &Copy, what: &[&str]) -> u64 {
        let read = self.list(copy);
        let taken = self.copies.take(copy.number, &self.root, &read, &owned(what), &mut go());
        taken.unwrap().before
    }

    /// „Отмени вземането“, as the window has to do it.
    fn go_back(&self, version: u64) {
        self.copies.before_return(ONE).unwrap();
        let read = self.versions.compare(ONE, version, &self.root, &mut go()).unwrap();
        self.versions.go_back(ONE, version, &self.root, &read, &mut go()).unwrap();
    }

    fn untaken(&self, copy: &Copy) -> Untaken {
        self.copies.untaken(copy.number, &self.root, &mut go()).unwrap()
    }

    fn remove(&self, copy: &Copy) -> Result<Removed, Refused> {
        self.copies.remove(copy.number, &self.root, &self.untaken(copy), &mut go())
    }

    fn versions(&self) -> Vec<Kind> {
        self.versions.list(ONE).unwrap().versions.into_iter().map(|one| one.kind).collect()
    }

    fn all(&self) -> Vec<Copy> {
        let all = self.copies.list(Some(ONE)).unwrap();
        assert_eq!(all.damaged, Vec::<String>::new());
        all.copies
    }
}

#[test]
fn a_copy_has_a_git_of_its_own_and_the_project_stays_as_it_was() {
    let place = Place::with(&[
        ("а.md", "ред\r\nред\n"),
        ("п/б.txt", "мръсен"),
        (".gitignore", "node_modules/\nследен.md\n"),
        (".gitattributes", "*.txt filter=lose\n*.md text eol=lf\n"),
    ]);
    // What would start by itself, and a file that is followed though it is ignored.
    place.run(&place.root, &["config", "filter.lose.clean", "echo changed"]);
    place.run(&place.root, &["config", "filter.lose.smudge", "echo changed"]);
    write(&place.root, ".git/hooks/post-commit", "#!/bin/sh\necho x > ../hook-ran\n");
    write(&place.root, "следен.md", "1");
    place.run(&place.root, &["add", "-f", "следен.md"]);
    write(&place.root, "нов.md", "още не е даден на Git");
    write(&place.root, "node_modules/x.js", "пакет");
    write(&place.root, ".env", "KEY=НИКОГА");
    let before = whole(&place.root);

    let made = place.try_make("плащане", &[]).unwrap();
    assert_eq!(whole(&place.root), before);
    let folder = made.copy.folder.clone().unwrap();
    assert_eq!(folder.parent(), Some(&*place.data.join("copies")));
    assert_eq!(text(&folder, "а.md").as_deref(), Some("ред\r\nред\n"));
    assert_eq!(text(&folder, "п/б.txt").as_deref(), Some("мръсен"));
    assert!(!folder.join(".env").exists() && !folder.join("node_modules").exists());
    let listed = place.run(&folder, &["ls-files"]);
    let listed: Vec<_> = listed.lines().collect();
    assert_eq!(listed, [".gitattributes", ".gitignore", "а.md", "нов.md", "п/б.txt", "следен.md"]);
    assert_eq!(made.files, 6);
    assert_eq!(place.run(&folder, &["status", "--porcelain"]), "");
    assert_eq!(place.run(&folder, &["show", "HEAD:а.md"]), "ред\r\nред\n");
    assert_eq!(place.run(&folder, &["rev-list", "--count", "HEAD"]).trim(), "1");
    assert_eq!(place.run(&folder, &["remote"]), "");
    let long = folder.as_os_str().to_string_lossy().encode_utf16().count() + 1;
    assert_eq!(made.longest, long + ".gitattributes".len());
    assert!(made.left.iter().any(|left| left.path == ".env" && left.why == Why::Key));
    assert_eq!(place.list(&made.copy), Three::default());
    assert_eq!(place.untaken(&made.copy), Untaken::default());
    assert_eq!(place.copies.path(made.copy.number), Ok(folder));
}

/// The settings of his Git hold for every repository of his, and so for the one of the copy.
#[test]
fn nothing_that_his_git_settings_name_starts_or_changes_a_file() {
    let place = Place::with(&[("а.md", "ред\r\nред\n"), (".gitattributes", "*.md filter=lose\n")]);
    let (hooks, template) = (place.data.join("hooks"), place.data.join("template"));
    write(&hooks, "post-commit", "#!/bin/sh\necho x > hook-ran\n");
    write(&template, "hooks/post-index-change", "#!/bin/sh\necho x > hook-ran\n");
    let named = |folder: &Path| folder.to_string_lossy().replace('\\', "/");
    let settings = format!(
        "[filter \"lose\"]\n\tclean = echo changed\n\tsmudge = echo changed\n\
         [core]\n\thooksPath = \"{}\"\n\tautocrlf = true\n\
         [init]\n\ttemplateDir = \"{}\"\n\
         [commit]\n\tgpgSign = true\n[gpg]\n\tprogram = no-such-program\n",
        named(&hooks),
        named(&template),
    );
    fs::write(place.data.parent().unwrap().join("settings"), settings).unwrap();
    let before = whole(&place.root);

    let (copy, folder) = place.make("");
    assert_eq!(whole(&place.root), before);
    assert_eq!(text(&folder, "а.md").as_deref(), Some("ред\r\nред\n"));
    assert_eq!(place.run(&folder, &["cat-file", "blob", "HEAD:а.md"]), "ред\r\nред\n");
    assert!(!folder.join("hook-ran").exists());
    assert!(!folder.join(".git/hooks/post-index-change").exists());
    assert_eq!(place.list(&copy), Three::default());
}

#[test]
fn a_project_without_git_gets_a_copy_without_git() {
    let place = Place::plain(&[("а.md", "1")]);
    let (copy, folder) = place.make("");
    assert!(!copy.git && !folder.join(".git").exists());
    assert_eq!(whole(&folder).len(), 1);
}

#[test]
fn a_folder_of_a_larger_repository_brings_the_rules_above_it() {
    let place = Place::plain(&[
        (".gitignore", "node_modules/\n/сайт/build/\n/друг/\n"),
        ("сайт/а.md", "1"),
        ("друг/б.md", "1"),
    ]);
    place.begin(&place.root);
    fs::write(place.root.join(".git/info/exclude"), "сайт/чернова.md\n").unwrap();
    let site = place.root.join("сайт");
    let copy = place.copies.make(ONE, &site, &Ask::default(), &mut go()).unwrap().copy;
    let folder = copy.folder.unwrap();
    for path in ["node_modules/x.js", "build/y.js", "чернова.md", "нов.md"] {
        write(&folder, path, "2");
    }
    let list = place.copies.compare(copy.number, &site, &mut go()).unwrap();
    assert_eq!(paths(&list.come), ["нов.md"]);
    assert!(!folder.join("друг").exists());
}

#[test]
fn only_what_he_ticked_comes_and_git_does_not_see_it() {
    let place = Place::with(&[("а.md", "1"), (".gitignore", ".claude/settings.local.json\n")]);
    write(&place.root, ".claude/settings.json", "{}");
    write(&place.root, ".claude/settings.local.json", "{\"мои\":1}");
    write(&place.root, ".env", "KEY=ИЗМИСЛЕН");
    write(&place.root, ".env.local", "KEY=НИКОГА");
    write(&place.root, "auth.json", "НИКОГА");
    write(&place.root, "база.db", "данни");
    let with =
        [".env", ".claude/settings.local.json", "auth.json", "база.db", "../settings", "няма"];
    let made = place.try_make("", &with).unwrap();
    let folder = made.copy.folder.clone().unwrap();
    assert_eq!(made.without, ["auth.json", "база.db", "../settings", "няма"]);
    assert_eq!(text(&folder, ".env").as_deref(), Some("KEY=ИЗМИСЛЕН"));
    assert_eq!(text(&folder, ".claude/settings.local.json").as_deref(), Some("{\"мои\":1}"));
    let bytes = whole(&folder).into_values().flatten().collect::<Vec<_>>();
    assert!(!String::from_utf8_lossy(&bytes).contains("НИКОГА"));
    assert_eq!(place.run(&folder, &["status", "--porcelain"]), "");
    let left: Vec<_> = made.left.iter().map(|left| &*left.path).collect();
    assert!(left.contains(&".env.local") && !left.contains(&".env"));

    // It is never offered back, also when the session changed it. Then it is named, and so is one that it wrote
    // without him, where the project has its own.
    let named = |list: &Three| list.named.iter().map(|one| one.path.clone()).collect::<Vec<_>>();
    assert_eq!(named(&place.list(&made.copy)), Vec::<String>::new());
    write(&folder, ".env", "KEY=ДРУГ");
    write(&folder, ".env.local", "KEY=ДРУГ");
    write(&folder, "а.md", "2");
    let list = place.list(&made.copy);
    assert_eq!((list.changed.len(), list.come.len(), list.both.len()), (1, 0, 0));
    assert_eq!(named(&list), [".env", ".env.local"]);
    place.take(&made.copy, &["а.md"]);
    assert_eq!(text(&place.root, ".env").as_deref(), Some("KEY=ИЗМИСЛЕН"));
    assert!(place.untaken(&made.copy).lost.iter().any(|left| left.path == ".env"));
}

#[test]
fn a_ticked_file_behind_a_link_does_not_come() {
    let place = Place::with(&[("а.md", "1")]);
    let other = place.data.join("друга");
    write(&other, ".env", "KEY=НИКОГА");
    junction(&place.root.join("връзка"), &other);
    let made = place.try_make("", &["връзка/.env"]).unwrap();
    assert_eq!(made.without, ["връзка/.env"]);
    assert!(!made.copy.folder.unwrap().join("връзка").exists());
}

fn junction(link: &Path, to: &Path) {
    let made = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(link).arg(to).output();
    assert!(made.unwrap().status.success());
}

#[test]
fn what_was_taken_is_the_new_start_and_comes_back_with_the_undoing() {
    let place = Place::with(&[("а.md", "1"), ("б.md", "1"), ("стар.md", "1"), ("мой.md", "1")]);
    let (copy, folder) = place.make("плащане");
    write(&folder, "а.md", "2");
    write(&folder, "б.md", "2");
    write(&folder, "нов.md", "2");
    fs::remove_file(folder.join("стар.md")).unwrap();
    let first = place.list(&copy);
    assert_eq!(
        (paths(&first.changed), paths(&first.come), paths(&first.gone)),
        (vec!["а.md", "б.md"], vec!["нов.md"], vec!["стар.md"])
    );
    let before = place.take(&copy, &["а.md", "нов.md", "стар.md"]);
    assert_eq!(text(&place.root, "а.md").as_deref(), Some("2"));
    assert!(!place.root.join("стар.md").exists());
    assert_eq!(place.untaken(&copy).files, ["б.md"]);
    // The version that was only for the taking is gone.
    assert!(!place.versions().iter().any(|kind| matches!(kind, Kind::FromCopy { .. })));

    // He changes one that was taken: it is his change alone. The session goes on with another.
    write(&place.root, "а.md", "3");
    write(&folder, "нов.md", "3");
    let list = place.list(&copy);
    assert_eq!((paths(&list.changed), paths(&list.both)), (vec!["б.md", "нов.md"], vec![]));
    write(&place.root, "а.md", "2");

    place.go_back(before);
    let again = place.list(&copy);
    assert_eq!(
        (paths(&again.changed), paths(&again.come), paths(&again.gone), paths(&again.both)),
        (vec!["а.md", "б.md"], vec!["нов.md"], vec!["стар.md"], vec![])
    );
    place.take(&copy, &["а.md", "б.md", "нов.md", "стар.md"]);
    assert_eq!(text(&place.root, "нов.md").as_deref(), Some("3"));
    assert_eq!(place.untaken(&copy).files, Vec::<String>::new());
}

#[test]
fn what_both_changed_is_again_in_both_after_the_undoing() {
    let place = Place::with(&[("а.md", "1"), ("б.md", "1")]);
    let (copy, folder) = place.make("");
    write(&folder, "а.md", "1 копие");
    write(&place.root, "а.md", "1 проект");
    fs::remove_file(folder.join("б.md")).unwrap();
    write(&place.root, "б.md", "1 проект");
    assert_eq!(paths(&place.list(&copy).both), ["а.md", "б.md"]);
    let before = place.take(&copy, &["а.md", "б.md"]);
    assert_eq!(text(&place.root, "а.md").as_deref(), Some("1 копие"));
    assert_eq!(place.untaken(&copy).files, Vec::<String>::new());

    place.go_back(before);
    assert_eq!(text(&place.root, "а.md").as_deref(), Some("1 проект"));
    // Also when he goes to the removal and has not looked at the list.
    assert_eq!(place.untaken(&copy).files, ["а.md", "б.md"]);
    let list = place.list(&copy);
    assert_eq!(
        (paths(&list.both), list.changed.len(), list.gone.len()),
        (vec!["а.md", "б.md"], 0, 0)
    );
    place.take(&copy, &["а.md", "б.md"]);
    assert_eq!(place.list(&copy), Three::default());
}

#[test]
fn a_file_that_he_puts_back_by_hand_is_not_offered_again() {
    let place = Place::with(&[("а.md", "1")]);
    let (copy, folder) = place.make("");
    write(&folder, "а.md", "2");
    write(&folder, "нов.md", "2");
    place.take(&copy, &["а.md", "нов.md"]);
    write(&place.root, "а.md", "1");
    fs::remove_file(place.root.join("нов.md")).unwrap();
    assert_eq!(place.list(&copy), Three::default());
}

#[test]
fn of_two_copies_with_one_file_the_second_is_a_conflict() {
    let place = Place::with(&[("а.md", "1")]);
    let ((one, first), (two, second)) = (place.make("едно"), place.make("две"));
    assert_ne!(one.number, two.number);
    write(&first, "а.md", "едно");
    write(&second, "а.md", "две");
    place.take(&one, &["а.md"]);
    let list = place.list(&two);
    assert_eq!((paths(&list.both), list.changed.len()), (vec!["а.md"], 0));
    assert_eq!(place.all().iter().map(|one| &*one.name).collect::<Vec<_>>(), ["две", "едно"]);
}

#[test]
fn what_both_changed_is_laid_beside_for_the_session_and_stays_his_choice() {
    let place = Place::with(&[("стр/меню.php", "1")]);
    let (copy, folder) = place.make("");
    let about = |list: &Three| place.copies.gathered(copy.number, list).unwrap();
    let gather = |list: &Three| {
        place.copies.gather(copy.number, &place.root, list, "стр/меню.php", &mut go())
    };
    write(&folder, "стр/меню.php", "1 плащане");
    write(&place.root, "стр/меню.php", "1 търсене");
    let list = place.list(&copy);
    let beside = gather(&list).unwrap().beside;
    assert_eq!(beside, "стр/меню.from-project.php");
    assert_eq!(text(&folder, &beside).as_deref(), Some("1 търсене"));
    assert_eq!(text(&place.root, &beside), None);
    assert!(text(&place.root, "стр/меню.php").as_deref() == Some("1 търсене"));

    // The session did nothing: it is said, and the laid file is no work of it.
    assert_eq!(place.list(&copy), list);
    assert!(!about(&list)[0].changed);
    assert_eq!(place.untaken(&copy).files, ["стр/меню.php"]);
    // A second time it is the same one.
    assert_eq!(gather(&list).unwrap().beside, beside);

    write(&folder, "стр/меню.php", "1 плащане търсене");
    let list = place.list(&copy);
    assert_eq!(paths(&list.both), ["стр/меню.php"], "it is never taken by itself");
    assert!(about(&list)[0].changed);

    // The project changes it again: what was asked is over, and the laid one goes.
    write(&place.root, "стр/меню.php", "2");
    let again = place.list(&copy);
    assert!(about(&again).is_empty() && text(&folder, &beside).is_none());
    assert!(matches!(gather(&list), Err(Refused::OtherThree { .. })));

    // After the taking it is over too.
    gather(&again).unwrap();
    place.take(&copy, &["стр/меню.php"]);
    assert_eq!(text(&place.root, "стр/меню.php").as_deref(), Some("1 плащане търсене"));
    let list = place.list(&copy);
    assert!(list.both.is_empty() && list.come.is_empty() && text(&folder, &beside).is_none());
}

#[test]
fn a_laid_file_that_the_session_changed_is_its_work() {
    let place = Place::with(&[("меню.php", "1")]);
    let (copy, folder) = place.make("");
    write(&folder, "меню.php", "2");
    write(&place.root, "меню.php", "3");
    write(&folder, "меню.from-project.php", "негово");
    let list = place.list(&copy);
    let laid = place.copies.gather(copy.number, &place.root, &list, "меню.php", &mut go()).unwrap();
    assert_eq!(laid.beside, "меню.from-project-2.php");
    assert_eq!(text(&folder, "меню.from-project.php").as_deref(), Some("негово"));
    write(&folder, &laid.beside, "събрано тук");
    assert_eq!(
        paths(&place.list(&copy).come),
        ["меню.from-project-2.php", "меню.from-project.php"]
    );
    write(&place.root, "меню.php", "4");
    place.list(&copy);
    assert_eq!(text(&folder, &laid.beside).as_deref(), Some("събрано тук"));
}

#[test]
fn with_another_list_nothing_is_taken_and_no_version_stays() {
    let place = Place::with(&[("а.md", "1")]);
    let (copy, folder) = place.make("");
    write(&folder, "а.md", "2");
    let read = place.list(&copy);
    write(&folder, "а.md", "3");
    let take = |read: &Three| {
        place.copies.take(copy.number, &place.root, read, &owned(&["а.md"]), &mut go())
    };
    assert!(matches!(take(&read), Err(Refused::OtherThree { .. })));
    assert_eq!(text(&place.root, "а.md").as_deref(), Some("1"));
    assert_eq!(place.versions().len(), 1);
    // Somebody writes in the file of the project: the version that was made for the taking goes.
    let held = fs::OpenOptions::new().append(true).open(place.root.join("а.md")).unwrap();
    let why = take(&place.list(&copy)).unwrap_err();
    assert!(matches!(why, Refused::Held { .. } | Refused::Unread { .. }), "{why:?}");
    drop(held);
    assert!(!place.versions().iter().any(|kind| matches!(kind, Kind::FromCopy { .. })));
    assert_eq!(place.list(&copy).changed.len(), 1);
}

#[test]
fn a_removed_copy_leaves_what_was_not_taken_and_only_that() {
    let place = Place::with(&[("а.md", "1"), ("б.md", "1"), ("в.md", "1")]);
    let (copy, folder) = place.make("плащане");
    write(&folder, "а.md", "2");
    write(&folder, "б.md", "2");
    fs::remove_file(folder.join("в.md")).unwrap();
    write(&folder, "база.db", "данни");
    let before = place.take(&copy, &["а.md"]);
    let untaken = place.untaken(&copy);
    assert_eq!(untaken.files, ["б.md", "в.md"]);
    let lost = Left { path: "база.db".into(), folder: false, why: Why::Database };
    assert_eq!(untaken.lost, [lost]);

    let Ok(Removed::Done { rest: Some(rest), stays: false }) = place.remove(&copy) else {
        panic!("not removed");
    };
    assert!(!folder.exists());
    assert_eq!(place.copies.path(copy.number), Err(Refused::NoFolder));
    let [left] = &place.all()[..] else { panic!("not one") };
    assert_eq!((left.rest, &left.folder), (Some(rest), &None));
    let list = place.list(&copy);
    assert_eq!((paths(&list.changed), paths(&list.gone)), (vec!["б.md"], vec!["в.md"]));
    // The project goes back to before the first taking: then that one is offered too, without the folder.
    place.go_back(before);
    assert_eq!(paths(&place.list(&copy).changed), ["а.md", "б.md"]);
    place.take(&copy, &["а.md", "б.md", "в.md"]);
    assert_eq!(text(&place.root, "а.md").as_deref(), Some("2"));
    assert!(!place.root.join("в.md").exists());

    place.copies.forget(copy.number).unwrap();
    assert_eq!(place.all(), []);
    let only = |kind: &Kind| matches!(kind, Kind::ForCopy { .. } | Kind::FromCopy { .. });
    assert!(!place.versions().iter().any(only));
    assert_eq!(fs::read_dir(place.data.join("copies")).unwrap().count(), 0);
}

#[test]
fn a_copy_with_nothing_left_goes_whole_and_its_number_does_not_come_again() {
    // With Git it is Git that says what is made again: without this line the package would be work of the session.
    let place = Place::with(&[("а.md", "1"), (".gitignore", "node_modules/\n")]);
    let (copy, folder) = place.make("");
    let other = place.data.join("друга");
    write(&other, "важно.md", "стои");
    junction(&folder.join("връзка"), &other);
    write(&folder, "node_modules/x.js", "пакет");
    let untaken = place.untaken(&copy);
    assert_eq!(untaken.files, Vec::<String>::new());
    assert!(untaken.lost.iter().any(|left| left.why == Why::Link));
    assert_eq!(place.remove(&copy), Ok(Removed::Done { rest: None, stays: false }));
    assert_eq!(text(&other, "важно.md").as_deref(), Some("стои"));
    assert_eq!(text(&place.root, "а.md").as_deref(), Some("1"));
    assert!(!folder.exists() && place.all().is_empty() && place.versions().is_empty());
}

#[test]
fn nothing_is_removed_while_something_works_there_or_after_another_question() {
    let place = Place::with(&[("а.md", "1")]);
    let (copy, folder) = place.make("");
    let asked = place.untaken(&copy);
    write(&folder, "а.md", "2");
    let now = place.untaken(&copy);
    let removed = place.copies.remove(copy.number, &place.root, &asked, &mut go());
    assert_eq!(removed, Ok(Removed::Other { now }));

    // A program that stands in the folder, as a session does.
    let mut works = Command::new("cmd")
        .args(["/d", "/q", "/k"])
        .current_dir(&folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let why = place.remove(&copy);
    works.kill().unwrap();
    works.wait().unwrap();
    assert!(matches!(why, Err(Refused::Held { .. })), "{why:?}");
    assert_eq!(text(&folder, "а.md").as_deref(), Some("2"));
    assert_eq!(place.all().len(), 1);
    assert_eq!(place.versions().len(), 1);

    // A file that is open.
    let held = fs::File::open(folder.join("а.md")).unwrap();
    let why = place.remove(&copy);
    drop(held);
    assert!(matches!(why, Err(Refused::Held { .. })), "{why:?}");
    assert!(matches!(place.remove(&copy), Ok(Removed::Done { rest: Some(_), stays: false })));
}

#[test]
fn a_making_that_stops_leaves_nothing() {
    let place = Place::with(&[("а.md", "1"), ("б.md", "2")]);
    let all = {
        let mut all = 0;
        let mut count = |_: Step| {
            all += 1;
            true
        };
        let made = place.copies.make(ONE, &place.root, &Ask::default(), &mut count).unwrap();
        place.remove(&made.copy).unwrap();
        all
    };
    let mut stopped = 0;
    // Every making starts Git several times: a dozen places, and the first ones each.
    for at in (0..all).filter(|at| *at < 4 || at % (all / 12).max(1) == 0) {
        let mut step = 0;
        let mut go = |_: Step| {
            step += 1;
            step <= at
        };
        // How often Git is waited for is not the same each time.
        match place.copies.make(ONE, &place.root, &Ask::default(), &mut go) {
            Err(why) => {
                assert_eq!(why, Refused::Stopped, "{at}");
                stopped += 1;
                assert!(place.all().is_empty() && place.versions().is_empty(), "{at}");
                assert_eq!(fs::read_dir(place.data.join("copies")).unwrap().count(), 0, "{at}");
            }
            Ok(made) => _ = place.remove(&made.copy).unwrap(),
        }
    }
    assert!(stopped > 3, "{stopped}");
}

/// The record as it is after a sudden end at that step.
fn said(place: &Place, copy: &Copy, is: &str) {
    let folder = copy.folder.as_ref().unwrap().file_name().unwrap().to_string_lossy().into_owned();
    let name = folder.split('-').next().unwrap();
    let file = place.data.join("copies").join(format!("{name}.json"));
    let text = fs::read_to_string(&file).unwrap();
    assert_eq!(text.matches(r#""is":"ready""#).count(), 1);
    fs::write(file, text.replace(r#""is":"ready""#, &format!(r#""is":"{is}""#))).unwrap();
}

#[test]
fn the_next_start_ends_what_a_sudden_end_left() {
    let place = Place::with(&[("а.md", "1")]);
    let (half, folder) = place.make("половин");
    let (stays, standing) = place.make("стои");
    let (going, went) = place.make("отива си");
    said(&place, &half, "making");
    said(&place, &stays, "going");
    said(&place, &going, "going");
    let away =
        went.with_file_name(format!("{}.going", went.file_name().unwrap().to_string_lossy()));
    fs::rename(&went, &away).unwrap();
    // None of them is a copy until then.
    assert!(place.all().is_empty());
    assert_eq!(place.copies.path(half.number), Err(Refused::NoFolder));

    place.copies.tidy().unwrap();
    assert!(!folder.exists() && !away.exists() && standing.is_dir());
    let all = place.all();
    assert_eq!(all.iter().map(|one| one.number).collect::<Vec<_>>(), [stays.number]);
    assert_eq!(place.versions().len(), 1);
    place.copies.tidy().unwrap();
    assert_eq!(place.all(), all);
}

#[test]
fn a_record_that_does_not_open_is_said_and_nothing_of_it_is_removed() {
    let place = Place::with(&[("а.md", "1")]);
    let (copy, folder) = place.make("");
    let file = fs::read_dir(place.data.join("copies"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().is_some())
        .unwrap();
    let text = fs::read_to_string(&file).unwrap();
    let name = folder.file_name().unwrap().to_string_lossy().into_owned();
    for bad in ["{", &text.replace(&name, "..\\\\..\\\\моят проект"), &text.replace(&name, "1-а")]
    {
        fs::write(&file, bad).unwrap();
        place.copies.tidy().unwrap();
        let all = place.copies.list(None).unwrap();
        assert_eq!((all.copies.len(), all.damaged.len()), (0, 1));
        assert_eq!(
            place.copies.untaken(copy.number, &place.root, &mut go()),
            Err(Refused::Damaged)
        );
        place.copies.forget_all(ONE).unwrap();
        assert!(folder.is_dir() && place.root.join("а.md").is_file());
    }
    // A laid file is removed by its path: none that leads out of the copy.
    let laid = r#""laid":[{"path":"../../моят проект/а.md","is":{"len":1,"sum":"x"}}]"#;
    let bad = text.replace(r#""laid":[]"#, laid);
    assert_ne!(bad, text);
    fs::write(&file, bad).unwrap();
    assert_eq!(place.copies.untaken(copy.number, &place.root, &mut go()), Err(Refused::Damaged));
    fs::write(&file, text.replace(r#""form":1"#, r#""form":9"#)).unwrap();
    assert_eq!(place.copies.path(copy.number), Err(Refused::Newer));
}

/// Two can be made in one second, and the clock of the computer can go back.
#[test]
fn a_number_that_was_there_is_not_given_again() {
    let place = Place::with(&[("а.md", "1")]);
    let later = place.data.join("copies/zzzzzz-стар");
    fs::create_dir_all(&later).unwrap();
    let (copy, folder) = place.make("нов");
    assert_eq!(copy.number, 36_u64.pow(6));
    assert!(folder.file_name().unwrap().to_string_lossy().starts_with("1000000-"));
    assert_eq!(fs::read_dir(later).unwrap().count(), 0);
}

#[test]
fn with_the_project_all_its_copies_go_and_no_other() {
    let place = Place::with(&[("а.md", "1")]);
    let (first, folder) = place.make("едно");
    write(&folder, "а.md", "2");
    place.remove(&first).unwrap();
    let (_, second) = place.make("две");
    let other = place.copies.make(8, &place.root, &Ask::default(), &mut go()).unwrap().copy;
    place.copies.forget_all(ONE).unwrap();
    assert!(!second.exists() && place.all().is_empty());
    assert_eq!(place.copies.list(None).unwrap().copies, [other]);
}

#[test]
fn what_is_held_when_its_project_goes_is_ended_by_a_later_start() {
    let place = Place::with(&[("а.md", "1")]);
    let (held, folder) = place.make("едно");
    let (_, free) = place.make("две");
    write(&folder, "а.md", "2");
    // Nobody may give it another name, as with a program that was started there.
    let hold = fs::OpenOptions::new()
        .access_mode(0x8000_0000)
        .share_mode(1)
        .custom_flags(0x0200_0000)
        .open(&folder)
        .unwrap();
    assert!(matches!(place.copies.forget_all(ONE), Err(Refused::Held { .. })));
    assert!(folder.is_dir() && !free.exists(), "the others go");
    assert!(place.all().is_empty(), "it is offered no more");
    assert_eq!(place.copies.path(held.number), Err(Refused::NoFolder));
    drop(hold);
    place.copies.tidy().unwrap();
    assert!(!folder.exists() && place.versions().is_empty());
}

#[test]
fn a_link_in_the_place_of_a_copy_goes_and_what_it_leads_to_stays() {
    let place = Place::with(&[("а.md", "1")]);
    let (copy, folder) = place.make("");
    let other = place.data.join("друга");
    write(&other, "важно.md", "стои");
    fs::rename(&folder, place.data.join("преместено")).unwrap();
    junction(&folder, &other);
    assert_eq!(place.copies.path(copy.number), Err(Refused::NoFolder));
    place.copies.forget_all(ONE).unwrap();
    assert!(folder.symlink_metadata().is_err());
    assert_eq!(text(&other, "важно.md").as_deref(), Some("стои"));
}

#[test]
fn the_size_is_that_of_all_files_and_not_behind_a_link() {
    let place = Place::plain(&[("а.md", "12345")]);
    let (copy, folder) = place.make("");
    write(&folder, "node_modules/x.js", "123");
    let other = place.data.join("друга");
    write(&other, "голям", "1234567890");
    junction(&folder.join("връзка"), &other);
    assert_eq!(place.copies.size(copy.number), Ok(8));
}
