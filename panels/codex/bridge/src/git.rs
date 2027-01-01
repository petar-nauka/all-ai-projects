//! What of a project can be reviewed, by the words of Git itself. Only commands that read are
//! run here: none of them changes the repository, asks for a password or uses the network.

use crate::view::{Branch, Commit, Repository};
use desk_codex::start_whole;
use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const COMMITS: &str = "20";
const BRANCHES: usize = 100;
/// For all the questions about one project.
const PATIENCE: Duration = Duration::from_secs(20);
/// Between the fields of a line: Git allows no such sign in a name of a branch.
const FIELD: char = '\u{1f}';

/// Set for every command, over what the program has: no index is written, nothing is fetched,
/// nobody is asked, and the words of Git are the ones that are compared here.
const RULES: [(&str, &str); 4] = [
    ("GIT_OPTIONAL_LOCKS", "0"),
    ("GIT_NO_LAZY_FETCH", "1"),
    ("GIT_TERMINAL_PROMPT", "0"),
    ("LC_ALL", "C"),
];

struct Git<'a> {
    program: PathBuf,
    variables: &'a [(OsString, OsString)],
    project: &'a Path,
    until: Instant,
}

/// Asks Git with the variables that Codex gets, so that both see the same repository.
pub fn ask(project: &Path, variables: &[(OsString, OsString)]) -> Repository {
    let Some(program) = find(project, variables) else { return Repository::NoGit };
    let git = Git { program, variables, project, until: Instant::now() + PATIENCE };
    match git.look() {
        Ok(found) => found,
        Err(why) if why.contains("not a git repository") => Repository::None,
        Err(why) if why.contains("dubious ownership") => Repository::Unclear {
            why: desk_words::text(
                "Папката е на друг потребител на Windows и затова Git не я отваря.",
                "The folder belongs to another Windows user, so Git does not open it.",
            )
            .into(),
        },
        Err(why) => Repository::Unclear { why },
    }
}

/// `git.exe` from the folders of `PATH`, and never one that lies in the project.
fn find(project: &Path, variables: &[(OsString, OsString)]) -> Option<PathBuf> {
    let given = variables.iter().find(|(name, _)| name.eq_ignore_ascii_case("PATH"));
    let path = given.map(|(_, path)| path.clone()).or_else(|| std::env::var_os("PATH"))?;
    std::env::split_paths(&path)
        .filter(|folder| folder.is_absolute() && !folder.starts_with(project))
        .map(|folder| folder.join("git.exe"))
        .find(|program| program.is_file())
}

impl Git<'_> {
    fn look(&self) -> Result<Repository, String> {
        let place =
            self.run(&["rev-parse", "--is-inside-work-tree", "--show-toplevel", "--show-prefix"])?;
        let mut place = place.lines();
        if place.next() != Some("true") {
            return Err(desk_words::text(
                "Папката е вътре в самото хранилище, а не в неговите файлове.",
                "The folder is inside the repository itself, not among its files.",
            )
            .into());
        }
        let top = place.next().unwrap_or_default().to_owned();
        let above = place.next().is_some_and(|within| !within.is_empty());
        let state =
            self.run(&["status", "--porcelain=v2", "--branch", "-z", "--untracked-files=normal"])?;
        let state = State::read(&state);
        let (mut commits, mut branches) = (vec![], vec![]);
        if state.has_commits {
            let format = "--format=%H%x1f%h%x1f%ct%x1f%s";
            let log = self.run(&[
                "log",
                "-n",
                COMMITS,
                "-z",
                "--no-show-signature",
                "--no-color",
                "--encoding=UTF-8",
                format,
            ])?;
            commits = log.split_terminator('\0').filter_map(commit).collect();
            branches = self.branches()?;
        }
        let more = branches.len() > BRANCHES;
        branches.truncate(BRANCHES);
        Ok(Repository::Here {
            top: above.then(|| top.replace('/', "\\")),
            branch: state.branch,
            changed: state.changed,
            new: state.new,
            commits,
            branches,
            more,
        })
    }

    /// Those of the project and those that were fetched, the last changed first, without the
    /// one that is open now.
    fn branches(&self) -> Result<Vec<Branch>, String> {
        let list = |own: &str| {
            let format = format!("--format=%(HEAD)%1f%(refname:short)%1f%(symref)%1f{own}");
            let most = format!("--count={}", BRANCHES * 2);
            self.run(&[
                "for-each-ref",
                "--sort=-committerdate",
                &most,
                &format,
                "refs/heads",
                "refs/remotes",
            ])
        };
        // An older Git cannot count, and then nothing is said of a branch.
        let all = list("%(ahead-behind:HEAD)").or_else(|_| list(""))?;
        Ok(all.lines().filter_map(branch).collect())
    }

    /// What it wrote, or its words when it refuses.
    fn run(&self, what: &[&str]) -> Result<String, String> {
        let failed = |e: std::io::Error| {
            desk_words::say!("Git не можа да бъде пуснат: {e}", "Git could not be started: {e}")
        };
        let mut command = Command::new(&self.program);
        command
            // A program that the repository names to watch its files is not started.
            .args(["--no-optional-locks", "--no-pager", "-c", "core.fsmonitor=false", "-C"])
            .arg(self.project)
            .args(what)
            .env_clear()
            .envs(self.variables.iter().map(|(name, value)| (name, value)))
            .envs(RULES)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        // `git.exe` is often only the one that starts the real one.
        let (mut child, group) = start_whole(&mut command).map_err(failed)?;
        let read = |mut from: Box<dyn Read + Send>| {
            std::thread::spawn(move || {
                let mut all = vec![];
                let _ = from.read_to_end(&mut all);
                String::from_utf8_lossy(&all).into_owned()
            })
        };
        let out = read(Box::new(child.stdout.take().ok_or("")?));
        let err = read(Box::new(child.stderr.take().ok_or("")?));
        let status = loop {
            if let Some(status) = child.try_wait().map_err(failed)? {
                break status;
            }
            if Instant::now() > self.until {
                group.end(1);
                let _ = child.wait();
                return Err(desk_words::say!(
                    "Git не отговори за {} секунди.",
                    "Git did not answer in {} seconds.",
                    PATIENCE.as_secs()
                ));
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        // What it left behind would hold the pipes open.
        group.end(1);
        let (out, err) = (out.join().unwrap_or_default(), err.join().unwrap_or_default());
        if status.success() { Ok(out) } else { Err(err.trim().to_owned()) }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct State {
    has_commits: bool,
    /// `None`: no branch is open.
    branch: Option<String>,
    changed: usize,
    new: usize,
}

impl State {
    fn read(text: &str) -> Self {
        let mut state = Self::default();
        let mut lines = text.split_terminator('\0');
        while let Some(line) = lines.next() {
            if let Some(oid) = line.strip_prefix("# branch.oid ") {
                state.has_commits = oid != "(initial)";
            } else if let Some(name) = line.strip_prefix("# branch.head ") {
                state.branch = (name != "(detached)").then(|| name.into());
            } else if line.starts_with("? ") {
                state.new += 1;
            } else if line.starts_with(['1', '2', 'u']) {
                state.changed += 1;
                if line.starts_with('2') {
                    // The name before the move.
                    lines.next();
                }
            }
        }
        state
    }
}

fn commit(line: &str) -> Option<Commit> {
    let mut parts = line.splitn(4, FIELD);
    let (sha, short) = (parts.next()?.to_owned(), parts.next()?.to_owned());
    let at = parts.next()?.parse().ok()?;
    Some(Commit { sha, short, at, title: parts.next()?.into() })
}

fn branch(line: &str) -> Option<Branch> {
    let mut parts = line.split(FIELD);
    let (open, name, points) = (parts.next()?, parts.next()?, parts.next()?);
    // `origin/HEAD` only points to another one.
    if open == "*" || !points.is_empty() || name.is_empty() {
        return None;
    }
    // What the open branch has and this one does not.
    let own = parts.next().and_then(|counts| counts.split_once(' ')?.1.parse().ok());
    Some(Branch { name: name.into(), own })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_state_is_read_with_moves_and_odd_names() {
        let text = "# branch.oid 1234\0# branch.head проба\0# stash 2\0\
                    1 .M N... 100644 100644 100644 1 1 ? не е нов.md\0\
                    2 R. N... 100644 100644 100644 1 1 R100 ново.md\0? старо.md\0\
                    u UU N... 1 1 1 1 1 1 1 спор.md\0? нов файл.md\0";
        let seen =
            State { has_commits: true, branch: Some("проба".into()), changed: 3, new: 1 };
        assert_eq!(State::read(text), seen);
        assert_eq!(
            State::read("# branch.oid (initial)\0# branch.head (detached)\0"),
            State::default()
        );
    }

    #[test]
    fn the_open_branch_and_what_only_points_are_left_out() {
        let f = |line: &str| branch(&line.replace('|', "\u{1f}"));
        assert_eq!(f("*|main||0 0"), None);
        assert_eq!(f(" |origin/HEAD|refs/remotes/origin/main|0 0"), None);
        assert_eq!(f(" |друг||3 7"), Some(Branch { name: "друг".into(), own: Some(7) }));
        assert_eq!(f(" |друг||"), Some(Branch { name: "друг".into(), own: None }));
    }

    #[test]
    fn git_is_not_taken_from_the_project_or_from_a_folder_without_a_beginning() {
        let place = tempfile::tempdir().unwrap();
        println!("folder: {}", place.path().display());
        let project = place.path().join("проект");
        let other = place.path().join("друга");
        for folder in [&project, &other] {
            std::fs::create_dir(folder).unwrap();
            std::fs::write(folder.join("git.exe"), "").unwrap();
        }
        let path = |all: &[&Path]| vec![("Path".into(), std::env::join_paths(all).unwrap())];
        assert_eq!(
            find(&project, &path(&[&project, Path::new("."), &other])),
            Some(other.join("git.exe"))
        );
        assert_eq!(find(&project, &path(&[&project, Path::new("")])), None);
        assert_eq!(ask(&project, &path(&[&project])), Repository::NoGit);
    }

    /// As the `git.exe` of the usual installer: the one that works is a child of the one that was
    /// started. This one never answers, and writes down both.
    const ANOTHER: &str = r#"
        use std::io::Write;
        fn main() {
            let me = std::env::current_exe().unwrap();
            let list = me.with_file_name("running");
            let mut list = std::fs::OpenOptions::new().create(true).append(true).open(list).unwrap();
            list.write_all(format!("{}\n", std::process::id()).as_bytes()).unwrap();
            if std::env::args().nth(1).as_deref() != Some("child") {
                let _ = std::process::Command::new(me).arg("child").status();
            }
            std::thread::sleep(std::time::Duration::from_secs(60));
        }"#;

    #[test]
    fn a_git_that_does_not_answer_is_ended_with_all_that_it_started() {
        let place = tempfile::tempdir().unwrap();
        println!("folder: {}", place.path().display());
        let (source, program) = (place.path().join("git.rs"), place.path().join("git.exe"));
        std::fs::write(&source, ANOTHER).unwrap();
        let rustc = Path::new(env!("CARGO")).with_file_name("rustc.exe");
        let made = Command::new(rustc).arg("-o").arg(&program).arg(&source).status().unwrap();
        assert!(made.success());

        // Until both run, however long this computer takes for it.
        let running = || {
            let list = std::fs::read_to_string(place.path().join("running")).unwrap_or_default();
            list.lines().map(|id| id.parse::<u32>().unwrap()).collect::<Vec<_>>()
        };
        let variables: Vec<_> =
            std::env::vars_os().filter(|(n, _)| n.eq_ignore_ascii_case("SystemRoot")).collect();
        let mut until = Duration::from_secs(1);
        let ended = loop {
            let _ = std::fs::remove_file(place.path().join("running"));
            let git = Git {
                program: program.clone(),
                variables: &variables,
                project: place.path(),
                until: Instant::now() + until,
            };
            let why = git.run(&["status"]).unwrap_err();
            assert_eq!(why, "Git не отговори за 20 секунди.");
            match running() {
                both if both.len() == 2 => break both,
                _ => until *= 2,
            }
            assert!(until < Duration::from_secs(60), "it did not start");
        };
        let end = Instant::now() + Duration::from_secs(10);
        while ended.iter().any(|id| crate::running::is_running(*id, "git.exe")) {
            assert!(Instant::now() < end, "left running");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Run by the next test, in a process whose variables name another repository.
    #[test]
    #[ignore = "needs the variables that the next test gives"]
    fn asked_with_the_variables_of_another() {
        let place = PathBuf::from(std::env::var_os("ASKED_OF").unwrap());
        let path = vec![("PATH".into(), std::env::var_os("PATH").unwrap())];
        assert_eq!(ask(&place, &path), Repository::None);
    }

    #[test]
    fn git_gets_the_variables_of_the_session_and_no_others() {
        let place = tempfile::tempdir().unwrap();
        println!("folder: {}", place.path().display());
        let project = place.path().join("проект");
        std::fs::create_dir(&project).unwrap();
        let other = place.path().join("друга");
        let made = Command::new("git").arg("init").arg("-q").arg(&other).status().unwrap();
        assert!(made.success());
        let done = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "git::tests::asked_with_the_variables_of_another"])
            .env("ASKED_OF", &project)
            .env("GIT_DIR", other.join(".git"))
            .env("GIT_WORK_TREE", &other)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&done.stdout);
        assert!(done.status.success() && said.contains("1 passed"), "{said}");
    }
}
