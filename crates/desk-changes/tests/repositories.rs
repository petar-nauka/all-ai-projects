//! On repositories that each test makes for itself in the temporary folder. Git gets an empty
//! file as the settings of the user and none of the computer.

use desk_changes::{Changes, Ends, File, Git, Kind, LIST_LIMIT, Same, Side, Stop, TEXT_LIMIT};
use desk_changes::{Listed, Middle, OfDay, Standing, Taken, Texts, Unseen};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const STAND_IN: &str = env!("CARGO_BIN_EXE_desk-changes-stand-in");

struct Place {
    _folder: tempfile::TempDir,
    root: PathBuf,
    git: Git,
}

impl Place {
    /// A folder with a space and Cyrillic in its name, not yet a repository.
    fn empty() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().join("моят проект");
        fs::create_dir(&root).unwrap();
        let settings = folder.path().join("settings");
        fs::write(&settings, "").unwrap();
        let mut git = Git::here();
        git.set("GIT_CONFIG_GLOBAL", settings);
        git.set("GIT_CONFIG_NOSYSTEM", "1");
        Self { _folder: folder, root, git }
    }

    fn fresh() -> Self {
        let place = Self::empty();
        place.run(&["init", "-q", "-b", "главен"]);
        for (name, value) in [("user.name", "Проба"), ("user.email", "proba@example.invalid")]
        {
            place.run(&["config", name, value]);
        }
        place.run(&["config", "core.autocrlf", "false"]);
        place
    }

    /// With one commit that holds these.
    fn with(files: &[(&str, &str)]) -> Self {
        let place = Self::fresh();
        for (file, text) in files {
            place.write(file, text);
        }
        place.commit();
        place
    }

    fn try_run(&self, what: &[&str]) -> Output {
        Command::new("git")
            .arg("-C")
            .arg(&self.root)
            .args(what)
            .env_clear()
            .envs(self.git.variables())
            .output()
            .unwrap()
    }

    fn run(&self, what: &[&str]) -> String {
        let done = self.try_run(what);
        assert!(done.status.success(), "{what:?}: {}", String::from_utf8_lossy(&done.stderr));
        String::from_utf8(done.stdout).unwrap()
    }

    fn commit(&self) {
        self.run(&["add", "-A"]);
        self.run(&["commit", "-q", "-m", "проба"]);
    }

    fn write(&self, file: &str, text: impl AsRef<[u8]>) {
        let file = self.root.join(file);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    fn remove(&self, file: &str) {
        fs::remove_file(self.root.join(file)).unwrap();
    }

    fn look(&self) -> Changes {
        self.git.look(&self.root, &Stop::default()).unwrap()
    }

    fn listed(&self) -> Option<Listed> {
        self.git.listed(&self.root, &Stop::default()).unwrap()
    }

    fn standing(&self) -> Standing {
        self.git.standing(&self.root, &Stop::default()).unwrap()
    }

    fn file(&self, path: &str) -> File {
        let all = self.look().files;
        all.iter().find(|f| f.path == path).unwrap_or_else(|| panic!("{path}: {all:?}")).clone()
    }

    fn texts(&self, path: &str) -> Texts {
        self.git.texts(&self.root, &self.file(path), &Stop::default()).unwrap()
    }

    /// Each file of the repository with `.git`, its bytes and its time.
    fn whole(&self) -> BTreeMap<PathBuf, (Vec<u8>, SystemTime)> {
        fn walk(folder: &Path, all: &mut BTreeMap<PathBuf, (Vec<u8>, SystemTime)>) {
            for entry in fs::read_dir(folder).unwrap() {
                let entry = entry.unwrap();
                let about = entry.metadata().unwrap();
                if about.is_dir() {
                    walk(&entry.path(), all);
                } else if about.is_file() {
                    let bytes = fs::read(entry.path()).unwrap();
                    all.insert(entry.path(), (bytes, about.modified().unwrap()));
                }
            }
        }
        let mut all = BTreeMap::new();
        walk(&self.root, &mut all);
        all
    }

    /// A folder outside of the project, with one file in it.
    fn outside(&self) -> PathBuf {
        let outside = self._folder.path().join("чуждо");
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("тайна.txt"), "ТАЙНА").unwrap();
        outside
    }

    fn junction(&self, name: &str, to: &Path) {
        let link = self.root.join(name);
        let made = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(link).arg(to).output();
        assert!(made.unwrap().status.success());
    }
}

fn text(side: &Side) -> &str {
    match side {
        Side::Text { text, .. } => text,
        other => panic!("not a text: {other:?}"),
    }
}

fn brief(changes: &Changes) -> Vec<(Kind, &str)> {
    let mut all: Vec<_> = changes.files.iter().map(|f| (f.kind, f.path.as_str())).collect();
    all.sort();
    all
}

#[test]
fn a_folder_without_a_repository_and_a_computer_without_git() {
    let place = Place::empty();
    assert_eq!(place.git.look(&place.root, &Stop::default()), Err(Unseen::NoRepository));
    let mut none = place.git.clone();
    none.set("PATH", "");
    assert_eq!(none.look(&place.root, &Stop::default()), Err(Unseen::NoGit));
}

#[test]
fn a_clean_repository_names_its_branch_and_its_last_commit() {
    let place = Place::with(&[("а.md", "едно\n")]);
    let seen = place.look();
    assert_eq!(seen.branch.as_deref(), Some("главен"));
    assert_eq!(seen.commit.as_deref(), Some(place.run(&["rev-parse", "--short", "HEAD"]).trim()));
    assert!(seen.files.is_empty() && seen.more == 0 && !seen.above);
    place.run(&["checkout", "-q", "--detach"]);
    assert_eq!(place.look().branch, None);
}

#[test]
fn each_kind_of_change_is_named() {
    let place = Place::with(&[
        ("сменен.md", "едно\nдве\n"),
        ("взет.md", "едно\n"),
        ("отчасти.md", "едно\n"),
        ("махнат.md", "беше\n"),
        ("старо име.md", "дълъг ред, по който се познава\nи още един\n"),
        ("непроменен.md", "същият\n"),
        (".gitignore", "*.log\n"),
    ]);
    place.write("сменен.md", "едно\nтри\n");
    place.write("взет.md", "друго\n");
    place.write("отчасти.md", "второ\n");
    place.run(&["add", "взет.md", "отчасти.md"]);
    place.write("отчасти.md", "трето\n");
    place.remove("махнат.md");
    fs::create_dir(place.root.join("нова папка")).unwrap();
    place.run(&["mv", "старо име.md", "нова папка/ново име.md"]);
    place.write("добавен.md", "нов\n");
    place.run(&["add", "добавен.md"]);
    place.write("папка/вътре/нов файл.md", "нов\n");
    place.write("дневник.log", "без значение\n");

    let seen = place.look();
    assert_eq!(
        brief(&seen),
        [
            (Kind::Changed, "взет.md"),
            (Kind::Changed, "отчасти.md"),
            (Kind::Changed, "сменен.md"),
            (Kind::Renamed, "нова папка/ново име.md"),
            (Kind::Added, "добавен.md"),
            (Kind::Deleted, "махнат.md"),
            (Kind::New, "папка/вътре/нов файл.md"),
        ]
    );
    let taken = |path: &str| seen.files.iter().find(|f| f.path == path).unwrap().taken;
    assert_eq!(taken("сменен.md"), Taken::No);
    assert_eq!(taken("взет.md"), Taken::Whole);
    assert_eq!(taken("отчасти.md"), Taken::Part);
    assert_eq!(taken("папка/вътре/нов файл.md"), Taken::No);
    assert_eq!(place.file("нова папка/ново име.md").was.as_deref(), Some("старо име.md"));
    assert_eq!(seen.counts.get(&Kind::Changed), Some(&3));
    assert_eq!(seen.counts.values().sum::<usize>(), 7);

    let both = place.texts("отчасти.md");
    assert_eq!((text(&both.old), text(&both.new)), ("едно\n", "трето\n"));
    let moved = place.texts("нова папка/ново име.md");
    assert_eq!(text(&moved.old), text(&moved.new));
    assert_eq!(moved.same, Some(Same::Whole));
    let gone = place.texts("махнат.md");
    assert_eq!((text(&gone.old), &gone.new), ("беше\n", &Side::None));
    let new = place.texts("папка/вътре/нов файл.md");
    assert_eq!((&new.old, text(&new.new)), (&Side::None, "нов\n"));
}

#[test]
fn a_file_taken_out_of_the_commit_but_left_on_the_disk_is_one_entry() {
    let place = Place::with(&[("а.md", "едно\n"), ("б.md", "две\n")]);
    place.run(&["rm", "-q", "--cached", "а.md"]);
    let seen = place.look();
    assert_eq!(brief(&seen), [(Kind::Changed, "а.md")]);
    assert_eq!(seen.files[0].taken, Taken::Part);
    assert_eq!(seen.counts.values().sum::<usize>(), 1);
    let both = place.texts("а.md");
    assert_eq!((text(&both.old), both.same), ("едно\n", Some(Same::Whole)));
}

#[test]
fn without_a_commit_every_file_is_new() {
    let place = Place::fresh();
    place.write("първи.md", "едно\n");
    place.write("втори.md", "две\n");
    place.run(&["add", "втори.md"]);
    let seen = place.look();
    assert_eq!((seen.branch.as_deref(), &seen.commit), (Some("главен"), &None));
    assert_eq!(brief(&seen), [(Kind::New, "втори.md"), (Kind::New, "първи.md")]);
    assert_eq!(place.texts("втори.md").old, Side::None);
}

#[test]
fn a_conflict_is_named_and_shows_what_is_on_the_disk() {
    let place = Place::with(&[("спор.md", "общо\n")]);
    place.run(&["checkout", "-q", "-b", "друг"]);
    place.write("спор.md", "тяхното\n");
    place.commit();
    place.run(&["checkout", "-q", "главен"]);
    place.write("спор.md", "нашето\n");
    place.commit();
    assert!(!place.try_run(&["merge", "друг"]).status.success());
    assert_eq!(brief(&place.look()), [(Kind::Conflict, "спор.md")]);
    let both = place.texts("спор.md");
    assert_eq!(text(&both.old), "нашето\n");
    assert!(text(&both.new).contains("<<<<<<<") && text(&both.new).contains("тяхното"));
}

#[test]
fn two_thousand_new_files_are_counted_and_the_first_are_listed() {
    let place = Place::with(&[("а.md", "едно\n")]);
    for n in 0..2000 {
        place.write(&format!("много/файл {n}.txt"), "x");
    }
    place.write("а.md", "друго\n");
    let begun = Instant::now();
    let seen = place.look();
    println!("2001 files: {:?}", begun.elapsed());
    assert_eq!(seen.files.len(), LIST_LIMIT);
    assert_eq!(seen.more, 2001 - LIST_LIMIT);
    assert_eq!(seen.counts.get(&Kind::New), Some(&2000));
    // What Git follows comes before what is only new.
    assert_eq!(seen.files[0].path, "а.md");
}

#[test]
fn what_is_no_text_too_large_or_in_another_encoding_is_named() {
    let place = Place::with(&[("знак.bin", "a\0b"), ("стар.txt", "а"), ("голям.txt", "малък")]);
    place.write("знак.bin", b"a\0c");
    place.write("стар.txt", [0xcf, 0xf0, 0xee, 0xe1, 0xe0]);
    place.write("голям.txt", vec![b'x'; TEXT_LIMIT as usize + 1]);
    place.write("широк.txt", [0xff, 0xfe, 0x10, 0x04]);
    let both = place.texts("знак.bin");
    assert_eq!((both.old, both.new, both.same), (Side::NotText, Side::NotText, None));
    let both = place.texts("стар.txt");
    assert_eq!((text(&both.old), &both.new), ("а", &Side::Encoding));
    assert_eq!(place.texts("широк.txt").new, Side::Encoding);
    let size = TEXT_LIMIT + 1;
    assert_eq!(place.texts("голям.txt").new, Side::TooLarge { size });
    // Above the limit in the commit too: Git is not left to write it all.
    place.commit();
    place.write("голям.txt", "малък");
    let both = place.texts("голям.txt");
    assert_eq!((&both.old, text(&both.new)), (&Side::TooLarge { size }, "малък"));
}

#[test]
fn the_ends_of_the_lines_and_the_mark_at_the_start_are_kept_and_named() {
    let place = Place::with(&[("краища.md", "а\nб\n"), ("знак.md", "а\n"), ("смес.md", "а\nб\n")]);
    place.write("краища.md", "а\r\nб\r\n");
    place.write("знак.md", "\u{feff}а\n");
    place.write("смес.md", "а\r\nв\n");
    let both = place.texts("краища.md");
    assert_eq!(both.same, Some(Same::Ends));
    assert_eq!(both.old, Side::Text { text: "а\nб\n".into(), bom: false, ends: Ends::Lf });
    assert_eq!(both.new, Side::Text { text: "а\r\nб\r\n".into(), bom: false, ends: Ends::CrLf });
    let both = place.texts("знак.md");
    assert_eq!(both.same, Some(Same::Bom));
    assert_eq!(both.new, Side::Text { text: "а\n".into(), bom: true, ends: Ends::Lf });
    let both = place.texts("смес.md");
    assert_eq!(both.same, None);
    assert!(matches!(both.new, Side::Text { ends: Ends::Mixed, .. }));
}

#[test]
fn a_project_that_is_a_folder_of_a_larger_repository_sees_only_its_own() {
    let place = Place::with(&[("горе.md", "1\n"), ("под папка/вътре.md", "едно\n")]);
    place.write("горе.md", "2\n");
    place.write("под папка/вътре.md", "две\n");
    place.write("под папка/нов.md", "нов\n");
    let project = place.root.join("под папка");
    let seen = place.git.look(&project, &Stop::default()).unwrap();
    assert!(seen.above);
    assert_eq!(brief(&seen), [(Kind::Changed, "вътре.md"), (Kind::New, "нов.md")]);
    let both = place.git.texts(&project, &seen.files[0], &Stop::default()).unwrap();
    assert_eq!((text(&both.old), text(&both.new)), ("едно\n", "две\n"));
}

#[test]
fn a_path_over_two_hundred_and_sixty_signs_is_whole() {
    let place = Place::with(&[("а.md", "едно\n")]);
    let long = format!("{0}/{0}/{0}/дълъг файл.md", "папка с много дълго име ".repeat(4) + "x");
    let real = place.root.canonicalize().unwrap().join(long.replace('/', "\\"));
    fs::create_dir_all(real.parent().unwrap()).unwrap();
    fs::write(&real, "дълбоко\n").unwrap();
    assert!(real.as_os_str().len() > 300);
    assert_eq!(text(&place.texts(&long).new), "дълбоко\n");
    // The one who removes the temporary folder must not meet it.
    let first = place.root.canonicalize().unwrap().join(long.split('/').next().unwrap());
    fs::remove_dir_all(first).unwrap();
}

#[test]
fn secrets_are_listed_and_never_read() {
    let place = Place::with(&[(".env", "КЛЮЧ=1\n"), (".env.example", "КЛЮЧ=\n"), ("а", "1")]);
    place.write(".env", "КЛЮЧ=2\n");
    place.write(".env.example", "КЛЮЧ=\nДРУГ=\n");
    place.write("под/.ENV.local", "КЛЮЧ=3\n");
    for path in [".env", "под/.ENV.local"] {
        assert!(place.file(path).secret, "{path}");
        let both = place.texts(path);
        assert_eq!((both.old, both.new, both.same), (Side::Secret, Side::Secret, None));
    }
    assert!(!place.file(".env.example").secret);
    assert_eq!(text(&place.texts(".env.example").new), "КЛЮЧ=\nДРУГ=\n");
    // Under a new name it is still what it was.
    place.run(&["checkout", "-q", ".env"]);
    place.run(&["mv", ".env", "настройки.txt"]);
    let both = place.texts("настройки.txt");
    assert_eq!((both.old, both.new), (Side::Secret, Side::Secret));
}

#[test]
fn what_lies_outside_is_not_read_even_behind_a_link() {
    let place = Place::with(&[("а.md", "едно\n"), ("вътре/б.md", "две\n")]);
    let outside = place.outside();
    place.junction("връзка", &outside);
    // Git itself walks through such a link and lists what is behind it.
    assert_eq!(place.texts("връзка/тайна.txt").new, Side::Outside);
    let asked = |path: &str| {
        let file = File { path: path.into(), ..place.file("връзка/тайна.txt") };
        place.git.texts(&place.root, &file, &Stop::default()).unwrap()
    };
    assert_eq!(asked("връзка").new, Side::Outside);
    let full = outside.join("тайна.txt");
    for path in ["../чуждо/тайна.txt", full.to_str().unwrap(), "а.md:скрито", "вътре/../../чуждо"]
    {
        let both = asked(path);
        assert_eq!((both.old, both.new), (Side::Outside, Side::Outside), "{path}");
    }
    // A link that stays inside is read, and what it hides is still a secret.
    place.write("скрито/.env", "КЛЮЧ=1\n");
    place.junction("насам", &place.root.join("вътре"));
    place.junction(".env.example", &place.root.join("скрито"));
    assert_eq!(asked("насам").new, Side::Link);
    assert_eq!(text(&asked("насам/б.md").new), "две\n");
    assert_eq!(asked(".env.example/.env").new, Side::Secret);
}

#[test]
fn a_repository_inside_the_project_is_one_entry_without_texts() {
    let place = Place::with(&[("а.md", "едно\n")]);
    fs::create_dir(place.root.join("вътрешен")).unwrap();
    place.run(&["init", "-q", "вътрешен"]);
    place.write("вътрешен/файл.md", "нещо\n");
    let seen = place.look();
    assert_eq!(brief(&seen), [(Kind::New, "вътрешен")]);
    assert!(seen.files[0].folder);
    assert_eq!(place.texts("вътрешен").new, Side::Folder);
}

/// Everything that the settings of a repository can name for Git to start.
fn traps(place: &Place) {
    let program = format!("\"{}\"", STAND_IN.replace('\\', "/"));
    let hooks = place.root.join(".git/куки");
    fs::create_dir(&hooks).unwrap();
    for hook in ["post-index-change", "pre-commit", "post-checkout"] {
        fs::write(hooks.join(hook), format!("#!/bin/sh\n{program} hook\n")).unwrap();
    }
    for (name, words) in [
        ("core.fsmonitor", "fsmonitor"),
        ("diff.external", "external"),
        ("diff.captured.textconv", "textconv"),
        ("diff.captured.command", "command"),
        ("core.pager", "pager"),
        ("pager.status", "pager"),
        ("core.askPass", "askpass"),
        ("core.sshCommand", "ssh"),
        ("credential.helper", "credential"),
        ("filter.captured.clean", "clean"),
        ("filter.captured.smudge", "smudge"),
        // A name that would break an argument of the form name=value in two.
        ("filter.a=b.clean", "clean"),
    ] {
        place.run(&["config", name, &format!("{program} {words}")]);
    }
    place.run(&["config", "filter.captured.required", "true"]);
    place.run(&["config", "core.hooksPath", hooks.to_str().unwrap()]);
}

#[test]
fn no_program_that_the_repository_names_is_started_and_nothing_is_changed() {
    let mut place = Place::with(&[
        (".gitattributes", "*.md diff=captured filter=captured\n*.txt filter=a=b\n"),
        ("а.md", "едно\n"),
        ("б.txt", "едно\n"),
        ("в.dat", "едно\n"),
    ]);
    traps(&place);
    let mark = place._folder.path().join("следа");
    place.git.set("DESK_STAND_IN_MARK", &mark);
    place.write("а.md", "друг\n");
    place.write("б.txt", "друг\n");
    place.write("в.dat", "друг\n");
    // The trap works: a Git without the rules starts them.
    place.try_run(&["status"]);
    place.try_run(&["diff"]);
    let caught = fs::read_to_string(&mark).unwrap();
    for word in ["fsmonitor", "clean", "external"] {
        assert!(caught.contains(word), "{word}: {caught}");
    }
    fs::remove_file(&mark).unwrap();
    // Git writes its index again when only the time of a file is new.
    place.write("в.dat", "едно\n");
    let before = place.whole();

    let seen = place.look();
    assert_eq!(brief(&seen), [(Kind::Changed, "а.md"), (Kind::Changed, "б.txt")]);
    for file in &seen.files {
        assert!(file.filtered, "{file:?}");
        let both = place.git.texts(&place.root, file, &Stop::default()).unwrap();
        assert_eq!((text(&both.old), text(&both.new)), ("едно\n", "друг\n"));
    }
    place.listed().unwrap();
    place.standing();
    assert!(!mark.exists(), "{}", fs::read_to_string(&mark).unwrap());
    assert_eq!(place.whole(), before);
}

#[test]
fn a_git_that_lies_in_the_project_is_not_started() {
    let mut place = Place::with(&[("а.md", "едно\n")]);
    fs::copy(STAND_IN, place.root.join("git.exe")).unwrap();
    let inner = place.root.join("tools");
    fs::create_dir(&inner).unwrap();
    fs::copy(STAND_IN, inner.join("git.exe")).unwrap();
    let linked = place._folder.path().join("наглед отвън");
    let made = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&linked).arg(&inner).output();
    assert!(made.unwrap().status.success());
    let mark = place._folder.path().join("следа");
    place.git.set("DESK_STAND_IN_MARK", &mark);
    let real = std::env::var_os("PATH").unwrap();
    let mut path = vec![place.root.clone(), inner, linked, PathBuf::from("."), PathBuf::new()];
    place.git.set("PATH", std::env::join_paths(&path).unwrap());
    assert_eq!(place.git.look(&place.root, &Stop::default()), Err(Unseen::NoGit));
    path.extend(std::env::split_paths(&real));
    place.git.set("PATH", std::env::join_paths(&path).unwrap());
    let seen = place.look();
    assert_eq!(brief(&seen), [(Kind::New, "git.exe"), (Kind::New, "tools/git.exe")]);
    assert!(!mark.exists());
}

/// Whether Windows still has this process. A number is used again, but not so soon.
fn runs(process: &str) -> bool {
    let filter = format!("PID eq {process}");
    let list = Command::new("tasklist").args(["/FI", &filter, "/NH", "/FO", "CSV"]).output();
    String::from_utf8_lossy(&list.unwrap().stdout).contains(&format!("\"{process}\""))
}

/// A Git that starts another and never answers.
fn slow() -> (Place, PathBuf) {
    let mut place = Place::with(&[("а.md", "едно\n")]);
    let tools = place._folder.path().join("tools");
    fs::create_dir(&tools).unwrap();
    fs::copy(STAND_IN, tools.join("git.exe")).unwrap();
    let list = place._folder.path().join("процеси");
    place.git.set("PATH", tools);
    place.git.set("DESK_STAND_IN_SLOW", &list);
    (place, list)
}

fn both_are_gone(list: &Path) {
    let all = fs::read_to_string(list).unwrap();
    let all: Vec<_> = all.lines().collect();
    assert_eq!(all.len(), 2, "one and the one it started");
    let until = Instant::now() + Duration::from_secs(5);
    while all.iter().any(|p| runs(p)) {
        assert!(Instant::now() < until, "left running");
    }
}

#[test]
fn a_git_that_does_not_answer_is_ended_with_all_that_it_started() {
    let (mut place, list) = slow();
    place.git.patience = Duration::from_secs(2);
    let begun = Instant::now();
    let Err(Unseen::Refused { why }) = place.git.look(&place.root, &Stop::default()) else {
        panic!("an answer")
    };
    assert_eq!(why, "Git не отговори за 2 секунди.");
    assert!(begun.elapsed() < Duration::from_secs(10));
    both_are_gone(&list);
}

#[test]
fn a_question_that_is_given_up_leaves_nothing_behind() {
    let (place, list) = slow();
    let stop = Stop::default();
    let other = stop.clone();
    let asked = std::thread::spawn(move || {
        let answer = place.git.look(&place.root, &other);
        (answer, place)
    });
    let until = Instant::now() + Duration::from_secs(20);
    while fs::read_to_string(&list).unwrap_or_default().lines().count() < 2 {
        assert!(Instant::now() < until, "it did not begin");
        std::thread::sleep(Duration::from_millis(20));
    }
    let begun = Instant::now();
    stop.now();
    let (answer, _place) = asked.join().unwrap();
    assert_eq!(answer, Err(Unseen::Stopped));
    assert!(begun.elapsed() < Duration::from_secs(5));
    both_are_gone(&list);
}

#[test]
fn a_repository_that_points_elsewhere_or_is_broken_is_refused_with_a_reason() {
    let place = Place::with(&[("а.md", "едно\n")]);
    let refused = |project: &Path| match place.git.look(project, &Stop::default()) {
        Err(Unseen::Refused { why }) => why,
        other => panic!("{other:?}"),
    };
    let inside = refused(&place.root.join(".git"));
    assert!(inside.contains("самото хранилище"), "{inside}");
    // Settings of a repository can say that its files are in another folder.
    let outside = place.outside();
    place.run(&["config", "core.worktree", outside.to_str().unwrap()]);
    let elsewhere = refused(&place.root);
    assert!(elsewhere.contains("друга папка"), "{elsewhere}");
    fs::write(place.root.join(".git/config"), "[core\n").unwrap();
    let broken = refused(&place.root);
    assert!(broken.starts_with("Git отговори с грешка"), "{broken}");
}

#[test]
fn the_variables_of_the_program_that_steer_git_do_not_reach_it() {
    let git = Git::from(
        [
            ("PATH", "x"),
            ("GIT_DIR", "x"),
            ("git_external_diff", "x"),
            ("GIT_TRACE", "x"),
            ("GIT_CONFIG_GLOBAL", "x"),
            ("HOME", "x"),
        ]
        .map(|(name, value)| (OsString::from(name), OsString::from(value))),
    );
    let names: Vec<_> = git.variables().map(|(name, _)| name.to_str().unwrap()).collect();
    assert_eq!(names, ["PATH", "GIT_CONFIG_GLOBAL", "HOME"]);
}

#[test]
fn a_folder_of_another_owner_is_refused_in_plain_words() {
    let mut place = Place::with(&[("а.md", "едно\n")]);
    // Git has this variable for its own tests.
    place.git.set("GIT_TEST_ASSUME_DIFFERENT_OWNER", "1");
    let Err(Unseen::Refused { why }) = place.git.look(&place.root, &Stop::default()) else {
        panic!("an answer")
    };
    assert_eq!(why, "Папката е на друг потребител на Windows и затова Git не я отваря.");
}

#[test]
fn what_is_missing_from_a_partial_copy_is_not_fetched_and_is_said() {
    let place = Place::with(&[("а.md", "едно\n")]);
    place.run(&["config", "uploadpack.allowFilter", "true"]);
    place.write("а.md", "две\n");
    place.commit();
    let from = format!("file:///{}", place.root.to_str().unwrap().replace('\\', "/"));
    let copy = place._folder.path().join("копие");
    let to = copy.to_str().unwrap();
    place.run(&["clone", "-q", "--filter=blob:none", "--no-checkout", &from, to]);
    let objects = || {
        let all = Command::new("git").arg("-C").arg(&copy).args(["count-objects", "-v"]).output();
        String::from_utf8(all.unwrap().stdout).unwrap()
    };
    let before = objects();
    let seen = place.git.look(&copy, &Stop::default()).unwrap();
    assert_eq!(brief(&seen), [(Kind::Deleted, "а.md")]);
    let both = place.git.texts(&copy, &seen.files[0], &Stop::default()).unwrap();
    assert_eq!((both.old, both.new), (Side::Missing, Side::None));
    assert_eq!(objects(), before);
}

#[test]
fn a_link_to_a_file_is_not_followed() {
    let place = Place::with(&[("а.md", "едно\n")]);
    let outside = place.outside().join("тайна.txt");
    if std::os::windows::fs::symlink_file(outside, place.root.join("връзка.txt")).is_err() {
        println!("NOT CHECKED: Windows does not let this user make a symbolic link");
        return;
    }
    assert_eq!(place.texts("връзка.txt").new, Side::Link);
}

#[test]
fn a_submodule_is_one_entry_and_git_is_not_started_in_it() {
    let mut place = Place::with(&[("а.md", "едно\n")]);
    let other = Place::with(&[("част.md", "едно\n"), (".gitattributes", "*.md filter=own\n")]);
    let from = other.root.to_str().unwrap();
    place.run(&["-c", "protocol.file.allow=always", "submodule", "add", "-q", from, "част"]);
    place.commit();
    let clean = format!("\"{}\" clean", STAND_IN.replace('\\', "/"));
    place.run(&["-C", "част", "config", "filter.own.clean", &clean]);
    let mark = place._folder.path().join("следа");
    place.git.set("DESK_STAND_IN_MARK", &mark);
    place.write("част/част.md", "друг\n");
    place.try_run(&["status"]);
    assert!(mark.exists(), "the trap works");
    fs::remove_file(&mark).unwrap();
    // What changed inside it is not said here: that is the price.
    assert!(place.look().files.is_empty());
    assert!(!mark.exists());
    // Another commit in it is a change of the project.
    place.run(&["-C", "част", "config", "--unset", "filter.own.clean"]);
    let identity = ["-c", "user.name=Проба", "-c", "user.email=proba@example.invalid"];
    place.run(&[&["-C", "част"], &identity[..], &["commit", "-qam", "нов"]].concat());
    let seen = place.look();
    assert_eq!(brief(&seen), [(Kind::Changed, "част")]);
    assert!(seen.files[0].folder);
    assert_eq!(place.texts("част").new, Side::Folder);
}

/// 2 March 2026, in universal time.
const NOON: u64 = 1_772_452_800;

fn of_day(place: &Place, root: &Path) -> OfDay {
    let at = |second| UNIX_EPOCH + Duration::from_secs(second);
    let day = at(NOON - 43_200)..at(NOON + 43_200);
    place.git.of_day(root, &day, &Stop::default()).unwrap()
}

impl Place {
    fn commit_at(&self, second: u64) {
        self.run(&["add", "-A"]);
        let done = Command::new("git")
            .arg("-C")
            .arg(&self.root)
            .args(["commit", "-q", "--allow-empty", "-m", "проба"])
            .env_clear()
            .envs(self.git.variables())
            .env("GIT_COMMITTER_DATE", format!("@{second} +0000"))
            .status()
            .unwrap();
        assert!(done.success());
    }

    fn write_at(&self, file: &str, second: u64) {
        self.write(file, format!("{file} {second}"));
        let file = fs::File::options().write(true).open(self.root.join(file)).unwrap();
        file.set_modified(UNIX_EPOCH + Duration::from_secs(second)).unwrap();
    }
}

#[test]
fn a_day_has_its_files_and_its_commits() {
    let place = Place::fresh();
    place.write_at("нов.md", NOON);
    assert_eq!(of_day(&place, &place.root), OfDay { files: 1, more: false, commits: 0 });
    place.write_at("махнат.md", NOON);
    place.write_at("вътре/стар.md", NOON);
    // The first and the last second of the day, and those beside them.
    for second in [NOON - 43_201, NOON - 43_200, NOON, NOON + 43_199, NOON + 43_200] {
        place.commit_at(second);
    }
    assert_eq!(of_day(&place, &place.root), OfDay { files: 0, more: false, commits: 3 });
    place.write_at("нов.md", NOON + 5);
    place.write_at("вътре/стар.md", NOON - 43_201);
    place.write_at("вътре/друг.md", NOON - 43_200);
    place.write_at("утре.md", NOON + 43_200);
    place.remove("махнат.md");
    assert_eq!(of_day(&place, &place.root), OfDay { files: 2, more: false, commits: 3 });
    // Of a project that is a folder of it only its own: the commit before the day brought it.
    assert_eq!(
        of_day(&place, &place.root.join("вътре")),
        OfDay { files: 1, more: false, commits: 0 }
    );
}

#[test]
fn a_day_with_more_files_than_are_listed_says_so() {
    let place = Place::fresh();
    for n in 0..LIST_LIMIT + 1 {
        place.write_at(&format!("{n}.md"), NOON);
    }
    assert_eq!(of_day(&place, &place.root), OfDay { files: LIST_LIMIT, more: true, commits: 0 });
}

#[test]
fn a_day_of_a_folder_without_git() {
    let place = Place::empty();
    let day = UNIX_EPOCH..SystemTime::now();
    let answer = place.git.of_day(&place.root, &day, &Stop::default());
    assert_eq!(answer, Err(Unseen::NoRepository));
}

#[test]
fn what_git_keeps_and_what_it_does_not_see_is_listed_once() {
    let mut place = Place::with(&[
        (".gitignore", "скрито/\n*.log\n"),
        ("а.md", "1"),
        ("под/б.md", "1"),
        ("под/изтрит.md", "1"),
    ]);
    for new in ["под/нов.md", "под/а.log", "скрито/дълбоко/в.md", "хранилище/г.md"]
    {
        place.write(new, "2");
    }
    place.remove("под/изтрит.md");
    let inside = place.root.join("хранилище");
    place.try_run(&["init", "-q", inside.to_str().unwrap()]);
    let listed = place.listed().unwrap();
    let mut files: Vec<_> = listed.files.iter().map(String::as_str).collect();
    files.sort();
    let all = [".gitignore", "а.md", "под/б.md", "под/изтрит.md", "под/нов.md", "хранилище/"];
    assert_eq!(files, all);
    assert_eq!(listed.ignored, ["под/а.log", "скрито/"]);

    // A project that is a folder of it, and two that the larger one is told not to see.
    let top = place.root.clone();
    place.root = top.join("под");
    let listed = place.listed().unwrap();
    assert!(listed.files.contains(&"нов.md".into()), "{listed:?}");
    assert_eq!(listed.ignored, ["а.log"]);
    for hidden in ["скрито", "скрито/дълбоко"] {
        place.root = top.join(hidden);
        assert_eq!(place.listed(), None, "{hidden}");
    }
}

#[test]
fn where_a_repository_stands_is_said_also_in_the_middle_of_a_merge() {
    let place = Place::fresh();
    let branch = Some("главен".to_owned());
    assert_eq!(place.standing(), Standing { branch: branch.clone(), commit: None, middle: None });
    place.write("а.md", "едно\n");
    place.commit();
    let commit = Some(place.run(&["rev-parse", "HEAD"]).trim().to_owned());
    assert_eq!(place.standing(), Standing { branch, commit, middle: None });

    place.run(&["checkout", "-q", "-b", "друг"]);
    place.write("а.md", "две\n");
    place.commit();
    place.run(&["checkout", "-q", "главен"]);
    place.write("а.md", "три\n");
    place.commit();
    assert!(!place.try_run(&["merge", "друг"]).status.success());
    assert_eq!(place.standing().middle, Some(Middle::Merge));
    let listed = place.listed().unwrap();
    assert_eq!(listed.files, ["а.md"], "once, and not once for each side");
    place.write(".git/index.lock", "");
    assert_eq!(place.standing().middle, Some(Middle::Locked));
}
