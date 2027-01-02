//! The Git of a copy itself. In a folder without one the search of a session goes through the packages too,
//! and the session does not see what it changed. Nothing is written in the repository of the project.

use crate::Go;
use desk_changes::Git;
use desk_versions::{Refused, Step};
use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const NO_WINDOW: u32 = 0x0800_0000;
const PATIENCE: Duration = Duration::from_secs(600);
const OFTEN: Duration = Duration::from_millis(20);

/// Before every command: nothing of somebody else starts, and nothing goes on after the end.
const ALWAYS: [&str; 8] = [
    "core.hooksPath=/dev/null",
    "core.fsmonitor=false",
    "core.longpaths=true",
    "core.safecrlf=false",
    "commit.gpgSign=false",
    "gc.auto=0",
    "maintenance.auto=false",
    "init.templateDir=",
];

/// The files of the copy are those of the project, byte for byte: no filter and no other ends of lines.
const AS_THEY_ARE: &str = "* -text -filter -ident -working-tree-encoding\n";

/// Git does not take the form for paths of any length as a folder to work in.
pub fn plain(path: &Path) -> PathBuf {
    let path = path.to_string_lossy();
    let short = path.strip_prefix(r"\\?\").map(|rest| {
        rest.strip_prefix(r"UNC\").map_or_else(|| rest.to_owned(), |net| format!(r"\\{net}"))
    });
    short.unwrap_or_else(|| path.into_owned()).into()
}

fn not_done(words: String) -> Refused {
    Refused::Git { why: words }
}

/// `git.exe` from the folders of `PATH`, and never one that lies in the project or in the copy.
fn find(git: &Git, never: &[&Path]) -> Option<PathBuf> {
    let path: OsString = git
        .variables()
        .find(|(name, _)| name.eq_ignore_ascii_case("PATH"))
        .map(|(_, path)| path.to_owned())?;
    let never: Vec<_> = never.iter().filter_map(|folder| folder.canonicalize().ok()).collect();
    std::env::split_paths(&path)
        .filter(|folder| folder.is_absolute())
        .map(|folder| folder.join("git.exe"))
        .find(|program| {
            let real = program.canonicalize().ok().filter(|real| real.is_file());
            real.is_some_and(|real| !never.iter().any(|folder| real.starts_with(folder)))
        })
}

struct Asked<'a> {
    program: PathBuf,
    git: &'a Git,
}

impl Asked<'_> {
    fn run(&self, folder: &Path, what: &[&str], input: &str, go: Go) -> Result<String, Refused> {
        let mut command = Command::new(&self.program);
        for one in ALWAYS {
            command.args(["-c", one]);
        }
        command.arg("-C").arg(plain(folder)).args(what);
        command.env_clear().envs(self.git.variables());
        for (name, value) in [
            ("GIT_TERMINAL_PROMPT", "0"),
            ("GIT_AUTHOR_NAME", desk_words::NAME),
            ("GIT_AUTHOR_EMAIL", "copy@invalid"),
            ("GIT_COMMITTER_NAME", desk_words::NAME),
            ("GIT_COMMITTER_EMAIL", "copy@invalid"),
            ("LC_ALL", "C"),
        ] {
            command.env(name, value);
        }
        // Windows looks for programs in the current folder too.
        command.current_dir(self.program.parent().unwrap_or(Path::new("\\")));
        command.creation_flags(NO_WINDOW);
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = command.spawn()?;
        let pipes = (child.stdin.take(), child.stdout.take(), child.stderr.take());
        let (Some(mut stdin), Some(mut stdout), Some(mut stderr)) = pipes else {
            let _ = child.kill();
            return Err(Refused::Disk { code: 0 });
        };
        let until = Instant::now() + PATIENCE;
        let (ended, out, words) = std::thread::scope(|threads| {
            threads.spawn(move || {
                // It can end before it has read everything.
                let _ = stdin.write_all(input.as_bytes());
            });
            let read = |from: &mut dyn Read| {
                let mut all = vec![];
                let _ = from.read_to_end(&mut all);
                String::from_utf8_lossy(&all).into_owned()
            };
            let out = threads.spawn(move || read(&mut stdout));
            let words = threads.spawn(move || read(&mut stderr));
            let ended = loop {
                match child.try_wait() {
                    Ok(Some(status)) => break Ok(status.code().unwrap_or(-1)),
                    Ok(None) if Instant::now() > until => break Err(Refused::Disk { code: 0 }),
                    Ok(None) if !go(Step { packs: true, done: 0, all: 0 }) => {
                        break Err(Refused::Stopped);
                    }
                    Ok(None) => std::thread::sleep(OFTEN),
                    Err(e) => break Err(e.into()),
                }
            };
            if ended.is_err() {
                let _ = child.kill();
                let _ = child.wait();
            }
            (ended, out.join().unwrap_or_default(), words.join().unwrap_or_default())
        });
        match ended? {
            0 => Ok(out),
            code => {
                let first = words.lines().next().unwrap_or("").trim_start_matches("fatal: ");
                Err(not_done(desk_words::say!(
                    "Git отговори с грешка {code}: {first}",
                    "Git answered with error {code}: {first}"
                )))
            }
        }
    }
}

/// What Git is told not to see by files that do not come into the copy: `.git/info/exclude`, and, when the
/// project is a folder of a larger repository, the `.gitignore` of each folder above it. The rules are
/// written for the folder of the project.
fn rules_above(asked: &Asked, project: &Path, go: Go) -> Result<String, Refused> {
    let what = ["rev-parse", "--path-format=absolute", "--show-toplevel", "--git-common-dir"];
    let places = asked.run(project, &what, "", &mut *go)?;
    let way = asked.run(project, &["rev-parse", "--show-prefix"], "", go)?;
    let mut places = places.lines();
    let (Some(top), Some(git)) = (places.next(), places.next()) else { return Ok(String::new()) };
    let way: Vec<_> = way.trim_end().split('/').filter(|part| !part.is_empty()).collect();

    let mut from = vec![(Path::new(git).join("info/exclude"), &way[..])];
    let mut folder = PathBuf::from(top);
    for (at, part) in way.iter().enumerate() {
        from.push((folder.join(".gitignore"), &way[at..]));
        folder.push(part);
    }
    let mut all = String::new();
    for (file, way) in from {
        let Ok(text) = fs::read(file) else { continue };
        for line in String::from_utf8_lossy(&text).lines().filter_map(|line| rule(line, way)) {
            all += &line;
            all.push('\n');
        }
    }
    Ok(all)
}

/// A line of a `.gitignore` as it reads from the folder to which `way` leads. `None`: it says nothing of
/// what is there.
fn rule(line: &str, way: &[&str]) -> Option<String> {
    let line = line.trim_end_matches('\r');
    let (not, rule) = line.strip_prefix('!').map_or(("", line), |rule| ("!", rule));
    if rule.trim().is_empty() || rule.starts_with('#') {
        return None;
    }
    // Without a `/` but at the end it holds at any depth.
    if !rule.trim_end_matches('/').contains('/') {
        return Some(line.to_owned());
    }
    let mut rest = rule.strip_prefix('/').unwrap_or(rule);
    for part in way {
        match rest.split_once('/') {
            _ if rest.starts_with("**/") => break,
            Some((first, behind)) if !behind.is_empty() && (first == *part || first == "*") => {
                rest = behind;
            }
            _ => return None,
        }
    }
    Some(if rest.starts_with("**/") { format!("{not}{rest}") } else { format!("{not}/{rest}") })
}

/// A path as a rule for exactly that file.
fn exactly(path: &str) -> String {
    let mut rule = String::from("/");
    for c in path.chars() {
        if r"\*?[] ".contains(c) {
            rule.push('\\');
        }
        rule.push(c);
    }
    rule
}

/// Begins a repository in the copy, with one record that holds these files. `secret`: files that came by
/// his tick, which the session should not give to Git.
pub fn begin<'a>(
    git: &Git,
    project: &Path,
    copy: &Path,
    files: impl Iterator<Item = &'a String>,
    secret: &[String],
    go: Go,
) -> Result<(), Refused> {
    let Some(program) = find(git, &[project, copy]) else {
        return Err(not_done(
            desk_words::text("Git не е намерен.", "Git was not found.").to_owned(),
        ));
    };
    let asked = Asked { program, git };
    let mut rules = rules_above(&asked, project, &mut *go)?;
    for path in secret {
        rules += &exactly(path);
        rules.push('\n');
    }
    asked.run(copy, &["init", "-q", "-b", "main"], "", &mut *go)?;
    let info = copy.join(".git/info");
    fs::create_dir_all(&info)?;
    fs::write(info.join("attributes"), AS_THEY_ARE)?;
    fs::write(info.join("exclude"), rules)?;
    asked.run(copy, &["config", "core.longpaths", "true"], "", &mut *go)?;
    // By their names, so that one that is ignored and followed all the same is among them.
    let mut names = String::new();
    for path in files {
        names += path;
        names.push('\0');
    }
    asked.run(copy, &["update-index", "-z", "--add", "--stdin"], &names, &mut *go)?;
    let name = desk_words::text("Начало", "Start");
    asked.run(copy, &["commit", "-q", "--no-verify", "--allow-empty", "-m", name], "", go)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_from_above_is_said_from_the_folder_of_the_project() {
        let way = ["сайтове", "мой"];
        for (line, is) in [
            ("node_modules/", Some("node_modules/")),
            ("*.log\r", Some("*.log")),
            ("!важно.log", Some("!важно.log")),
            ("/сайтове/мой/build/", Some("/build/")),
            ("сайтове/*/tmp", Some("/tmp")),
            ("!сайтове/мой/а/б", Some("!/а/б")),
            ("**/cache/x", Some("**/cache/x")),
            ("сайтове/**/out", Some("**/out")),
            ("сайтове/друг/build", None),
            ("/build", None),
            ("сайтове/мой/", None),
            ("# бележка", None),
            ("  ", None),
        ] {
            assert_eq!(rule(line, &way).as_deref(), is, "{line}");
        }
        assert_eq!(rule("/build", &[]).as_deref(), Some("/build"));
        assert_eq!(rule("а/б", &[]).as_deref(), Some("/а/б"));
    }

    #[test]
    fn a_git_that_lies_in_the_project_or_in_the_copy_is_not_started() {
        let place = tempfile::tempdir().unwrap();
        let [project, copy, near, own] =
            ["проект/tools", "копие/tools", "тук", "git"].map(|name| {
                let folder = place.path().join(name);
                fs::create_dir_all(&folder).unwrap();
                fs::write(folder.join("git.exe"), "").unwrap();
                folder
            });
        let mut git = Git::here();
        // Without its drive it is there only for who stands on that drive.
        let near: PathBuf = near.components().skip(1).collect();
        assert!(!near.is_absolute());
        let path = [&near, &project, &copy, &own];
        git.set("PATH", std::env::join_paths(path).unwrap());
        let never = [place.path().join("проект"), place.path().join("копие")];
        assert_eq!(find(&git, &[&never[0], &never[1]]), Some(own.join("git.exe")));
    }

    #[test]
    fn the_rule_for_one_file_has_no_signs() {
        assert_eq!(exactly("п/.env[1]*"), r"/п/.env\[1\]\*");
    }
}
