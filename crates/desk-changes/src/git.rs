//! How Git is asked. Every argument and every variable that it gets is in this file.

use crate::{
    Changes, File, Kind, Listed, Middle, OfDay, Side, Standing, Stop, Texts, Unseen, place, state,
    text, win,
};
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::io::{BufRead, BufReader, Read, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::{ChildStdout, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// For all the questions behind one call.
const PATIENCE: Duration = Duration::from_secs(20);
/// Of what Git says when it refuses.
const WORDS: u64 = 4096;

/// Before every command.
const ALWAYS: [&str; 8] = [
    // The index is not written again only because the time of a file is new.
    "--no-optional-locks",
    "--no-pager",
    // The program that watches the files, also the one that is built into Git.
    "-c",
    "core.fsmonitor=false",
    "-c",
    "core.hooksPath=/dev/null",
    "-c",
    "core.longpaths=true",
];

/// Over the variables of the program.
const RULES: [(&str, &str); 5] = [
    ("GIT_OPTIONAL_LOCKS", "0"),
    // What is missing from a partial copy is not fetched, and no way to fetch is allowed.
    ("GIT_NO_LAZY_FETCH", "1"),
    ("GIT_ALLOW_PROTOCOL", "none"),
    ("GIT_TERMINAL_PROMPT", "0"),
    // Its words are compared here.
    ("LC_ALL", "C"),
];

/// The variables of Git that may come from outside: where its settings are. All others of its
/// own could name another repository, a file to write in or a program.
const LET_IN: [&str; 3] = ["GIT_CONFIG_GLOBAL", "GIT_CONFIG_SYSTEM", "GIT_CONFIG_NOSYSTEM"];

/// Shows that Git reads the settings that are given with variables. Older ones than 2.31 do not.
const HEARD: &str = "projectdesk.heard";

/// How this computer asks Git.
#[derive(Debug, Clone)]
pub struct Git {
    variables: Vec<(OsString, OsString)>,
    /// PATH is asked anew each time: Git may have been installed since the start.
    of_the_program: bool,
    pub patience: Duration,
}

/// The words for a fault that is known.
fn refused(why: &str) -> Unseen {
    Unseen::Refused { why: why.into() }
}

fn not_started(e: std::io::Error) -> Unseen {
    // Only the number: the text of Windows would be in its own language.
    let code = e.raw_os_error().unwrap_or_default();
    Unseen::Refused {
        why: desk_words::say!(
            "Git не можа да бъде пуснат (грешка {code} на Windows).",
            "Git could not be started (Windows error {code})."
        ),
    }
}

struct Answer<T> {
    out: T,
    code: i32,
    words: String,
}

impl<T> Answer<T> {
    fn good(self) -> Result<T, Unseen> {
        if self.code == 0 {
            return Ok(self.out);
        }
        let words = self.words;
        Err(if words.contains("not a git repository") {
            Unseen::NoRepository
        } else if words.contains("dubious ownership") {
            refused(desk_words::text(
                "Папката е на друг потребител на Windows и затова Git не я отваря.",
                "The folder belongs to another Windows user, so Git does not open it.",
            ))
        } else {
            let first = words.lines().next().unwrap_or("").trim_start_matches("fatal: ");
            let end = if first.is_empty() { ".".into() } else { format!(": {first}") };
            Unseen::Refused {
                why: desk_words::say!(
                    "Git отговори с грешка {}{end}",
                    "Git answered with error {}{end}",
                    self.code
                ),
            }
        })
    }
}

/// One call: its program, its end and the settings that it adds.
struct Asked<'a> {
    program: PathBuf,
    git: &'a Git,
    project: &'a Path,
    until: Instant,
    stop: &'a Stop,
    settings: Vec<(String, &'static str)>,
}

impl Git {
    /// With the variables of this program.
    pub fn here() -> Self {
        Self { of_the_program: true, ..Self::from(std::env::vars_os()) }
    }

    pub fn from(variables: impl IntoIterator<Item = (OsString, OsString)>) -> Self {
        let steers = |name: &OsStr| {
            let name = name.to_string_lossy().to_uppercase();
            name.starts_with("GIT_") && !LET_IN.contains(&name.as_str())
        };
        let variables = variables.into_iter().filter(|(name, _)| !steers(name)).collect();
        Self { variables, of_the_program: false, patience: PATIENCE }
    }

    pub fn set(&mut self, name: &str, value: impl Into<OsString>) {
        // One that is given stands in the place of that of the program.
        self.of_the_program &= !name.eq_ignore_ascii_case("PATH");
        self.variables.retain(|(n, _)| !n.eq_ignore_ascii_case(name));
        self.variables.push((name.into(), value.into()));
    }

    pub fn variables(&self) -> impl Iterator<Item = (&OsStr, &OsStr)> {
        self.variables.iter().map(|(name, value)| (name.as_os_str(), value.as_os_str()))
    }

    /// What differs from the last commit.
    pub fn look(&self, project: &Path, stop: &Stop) -> Result<Changes, Unseen> {
        let mut asked = self.ask(project, stop)?;
        let prefix = asked.place()?;
        let filters = asked.filters_off()?;
        let status = [
            "status",
            "--porcelain=v2",
            "--branch",
            "-z",
            "--untracked-files=all",
            "--ignored=no",
            "--find-renames",
            // Git would start itself in each of them, with the settings that they name.
            "--ignore-submodules=dirty",
            "--",
            ".",
        ];
        let answer = asked.run(&status, vec![], |out| state::read(out, &prefix))?;
        let mut seen = answer.good()?.map_err(not_started)?;
        if let Some(whole) = &seen.commit {
            let short = asked.say(&["rev-parse", "--short", "--verify", whole])?;
            seen.commit = Some(short.trim().into());
        }
        asked.mark_filtered(&mut seen.files, &filters)?;
        Ok(seen)
    }

    /// How many files and commits a day left. The hours of the files are read from the disk; a
    /// link is not followed.
    pub fn of_day(
        &self,
        project: &Path,
        day: &Range<SystemTime>,
        stop: &Stop,
    ) -> Result<OfDay, Unseen> {
        let seen = self.look(project, stop)?;
        let written = |file: &&File| {
            let about = std::fs::symlink_metadata(project.join(&file.path));
            place::plain(&file.path)
                && about.and_then(|a| a.modified()).is_ok_and(|at| day.contains(&at))
        };
        let mut files = 0;
        for file in &seen.files {
            if stop.asked() {
                return Err(Unseen::Stopped);
            }
            files += usize::from(written(&file));
        }
        let commits = match seen.commit {
            Some(_) => self.ask(project, stop)?.commits(day, seen.above)?,
            None => 0,
        };
        Ok(OfDay { files, more: seen.more > 0, commits })
    }

    /// What of the project Git keeps and what it does not see. `None`: a larger repository is told not to
    /// see the whole project.
    pub fn listed(&self, project: &Path, stop: &Stop) -> Result<Option<Listed>, Unseen> {
        let mut asked = self.ask(project, stop)?;
        asked.place()?;
        asked.filters_off()?;
        // Deep in such a folder Git 2.52 falls over the second question below.
        let whole = asked.run(&["check-ignore", "-q", "--", "."], vec![], all)?;
        if whole.code == 0 {
            return Ok(None);
        }
        let list = |what: &[&str]| -> Result<Vec<String>, Unseen> {
            let always = ["ls-files", "-z", "--exclude-standard"];
            let answer = asked.say(&[&always, what, &["--", "."]].concat())?;
            Ok(answer.split_terminator('\0').map(String::from).collect())
        };
        // A file in the middle of a merge stands there three times without `--deduplicate`.
        let files = list(&["--cached", "--others", "--deduplicate"])?;
        let ignored = list(&["--others", "--ignored", "--directory"])?;
        Ok(Some(Listed { files, ignored }))
    }

    pub fn standing(&self, project: &Path, stop: &Stop) -> Result<Standing, Unseen> {
        let asked = self.ask(project, stop)?;
        asked.place()?;
        // No branch and no commit are answers too.
        let one = |what: &[&str]| -> Result<Option<String>, Unseen> {
            let answer = asked.run(what, vec![], all)?;
            Ok(Some(answer.out.trim().to_owned()).filter(|out| answer.code == 0 && !out.is_empty()))
        };
        let folder = PathBuf::from(asked.say(&["rev-parse", "--absolute-git-dir"])?.trim_end());
        let begun = [
            ("index.lock", Middle::Locked),
            ("rebase-merge", Middle::Rebase),
            ("rebase-apply", Middle::Rebase),
            ("MERGE_HEAD", Middle::Merge),
            ("CHERRY_PICK_HEAD", Middle::Pick),
            ("REVERT_HEAD", Middle::Revert),
            ("BISECT_LOG", Middle::Bisect),
        ];
        Ok(Standing {
            branch: one(&["symbolic-ref", "-q", "--short", "HEAD"])?,
            commit: one(&["rev-parse", "-q", "--verify", "HEAD"])?,
            middle: begun
                .into_iter()
                .find(|(name, _)| folder.join(name).exists())
                .map(|(_, what)| what),
        })
    }

    /// The two texts of a file from the list.
    pub fn texts(&self, project: &Path, file: &File, stop: &Stop) -> Result<Texts, Unseen> {
        let both = |old, new| Ok(Texts { same: text::same(&old, &new), old, new });
        let before = file.was.as_ref().unwrap_or(&file.path);
        if !place::plain(&file.path) || !place::plain(before) {
            return both(Side::Outside, Side::Outside);
        }
        if [&file.path, before].iter().any(|path| place::secret(Path::new(path))) {
            return both(Side::Secret, Side::Secret);
        }
        if file.folder {
            return both(Side::Folder, Side::Folder);
        }
        let old = match file.kind {
            Kind::New | Kind::Added => Side::None,
            _ => self.ask(project, stop)?.committed(before)?,
        };
        both(old, text::on_disk(project, &file.path))
    }

    fn ask<'a>(&'a self, project: &'a Path, stop: &'a Stop) -> Result<Asked<'a>, Unseen> {
        let program = self.find(project).ok_or(Unseen::NoGit)?;
        let until = Instant::now() + self.patience;
        let settings = vec![(HEARD.into(), "yes")];
        Ok(Asked { program, git: self, project, until, stop, settings })
    }

    /// `git.exe` from the folders of `PATH`, and never one that lies in the project, also
    /// behind a link.
    fn find(&self, project: &Path) -> Option<PathBuf> {
        let given = || {
            self.variables()
                .find(|(name, _)| name.eq_ignore_ascii_case("PATH"))
                .map(|(_, path)| path.to_owned())
        };
        let path = if self.of_the_program { std::env::var_os("PATH") } else { given() }?;
        let project = project.canonicalize().ok();
        std::env::split_paths(&path)
            .filter(|folder| folder.is_absolute())
            .map(|folder| folder.join("git.exe"))
            .find(|program| {
                let real = program.canonicalize().ok().filter(|real| real.is_file());
                real.is_some_and(|real| !project.as_ref().is_some_and(|p| real.starts_with(p)))
            })
    }
}

impl Asked<'_> {
    /// The way from the top of the repository to the project.
    fn place(&self) -> Result<String, Unseen> {
        let place = self.say(&[
            "rev-parse",
            "--is-inside-work-tree",
            "--is-inside-git-dir",
            "--show-prefix",
        ])?;
        let mut lines = place.lines();
        match (lines.next(), lines.next()) {
            (Some("true"), _) => Ok(lines.next().unwrap_or("").into()),
            (_, Some("true")) => Err(refused(desk_words::text(
                "Папката е вътре в самото хранилище на Git, а не в неговите файлове.",
                "The folder is inside the Git repository itself, not among its files.",
            ))),
            _ => Err(refused(desk_words::text(
                "Настройките на хранилището казват, че файловете му са в друга папка.",
                "The repository settings say that its files are in another folder.",
            ))),
        }
    }

    /// Git passes the files that `.gitattributes` names through programs from its settings,
    /// also when it only compares. All of them are switched off, whoever named them: the one
    /// of Git LFS writes in the repository.
    fn filters_off(&mut self) -> Result<Vec<String>, Unseen> {
        let names = ["config", "-z", "--name-only", "--get-regexp", r"^(filter\.|projectdesk\.)"];
        // No answer at all is 1, and then the variables were not heard either.
        let answer = self.run(&names, vec![], all)?;
        let answer = if answer.code == 1 { String::new() } else { answer.good()? };
        let mut heard = false;
        let mut filters = vec![];
        for name in answer.split_terminator('\0') {
            heard |= name == HEARD;
            let filter = name.strip_prefix("filter.").and_then(|rest| rest.rsplit_once('.'));
            if let Some((filter, _)) = filter
                && !filters.iter().any(|known| known == filter)
            {
                filters.push(filter.to_owned());
            }
        }
        if !heard {
            return Err(refused(desk_words::text(
                "Тази версия на Git е твърде стара. Нужна е 2.31 или по-нова.",
                "This version of Git is too old. 2.31 or a newer one is needed.",
            )));
        }
        if filters.iter().any(|filter| filter.contains('\u{fffd}')) {
            return Err(refused(desk_words::text(
                "Настройките на Git назовават програма, която не може да бъде изключена.",
                "The Git settings name a program that cannot be switched off.",
            )));
        }
        for filter in &filters {
            for (what, value) in
                [("clean", ""), ("smudge", ""), ("process", ""), ("required", "false")]
            {
                self.settings.push((format!("filter.{filter}.{what}"), value));
            }
        }
        Ok(filters)
    }

    /// Marks the files that would have gone through one of these.
    fn mark_filtered(&self, files: &mut [File], filters: &[String]) -> Result<(), Unseen> {
        let followed = |f: &&mut File| matches!(f.kind, Kind::Changed | Kind::Renamed);
        let mut files: Vec<_> = files.iter_mut().filter(followed).collect();
        if files.is_empty() || filters.is_empty() {
            return Ok(());
        }
        let paths = files.iter().flat_map(|f| [f.path.as_bytes(), b"\0"].concat()).collect();
        // It answers path, `filter`, value for each.
        let answer = self.run(&["check-attr", "-z", "--stdin", "filter"], paths, all)?.good()?;
        let parts: Vec<_> = answer.split_terminator('\0').collect();
        let by: HashMap<_, _> =
            parts.as_chunks::<3>().0.iter().map(|[path, _, filter]| (*path, *filter)).collect();
        for file in &mut files {
            file.filtered =
                by.get(file.path.as_str()).is_some_and(|by| filters.iter().any(|f| f == by));
        }
        Ok(())
    }

    /// In whole seconds, as Git keeps them. The last second of the range is not in it.
    fn commits(&self, day: &Range<SystemTime>, above: bool) -> Result<usize, Unseen> {
        let second = |at: SystemTime| at.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let from = format!("--max-age={}", second(day.start));
        let to = format!("--min-age={}", second(day.end).saturating_sub(1));
        let mut what = vec!["rev-list", "--count", &from, &to, "HEAD", "--"];
        if above {
            what.push(".");
        }
        let count = self.say(&what)?;
        count.trim().parse().map_err(|_| {
            refused(desk_words::text("Git прекъсна отговора си.", "Git broke off its answer."))
        })
    }

    /// What the last commit has under this name. The bytes are as they were saved: nothing
    /// converts them.
    fn committed(&self, path: &str) -> Result<Side, Unseen> {
        let ask = format!("HEAD:./{path}\n").into_bytes();
        let answer: Answer<std::io::Result<_>> =
            self.run(&["cat-file", "--batch"], ask, |mut out| {
                let mut head = String::new();
                out.read_line(&mut head)?;
                // `<number> <type> <size>`, or the question and `missing`.
                let mut parts = head.trim_end().rsplitn(3, ' ');
                let (size, kind) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
                Ok(match (kind, size.parse::<u64>()) {
                    _ if size == "missing" => Some(Side::None),
                    ("blob", Ok(size)) if size > text::TEXT_LIMIT => Some(Side::TooLarge { size }),
                    ("blob", Ok(size)) => {
                        let mut bytes = vec![0; size as usize];
                        out.read_exact(&mut bytes)?;
                        Some(text::side(&bytes))
                    }
                    ("tree" | "commit", _) => Some(Side::Folder),
                    _ => None,
                })
            })?;
        // A Git whose answer was not read to its end does not end well, and that is no fault.
        let answer = match answer {
            // It says the same of a name that is not in the commit and of contents that this
            // copy of the repository was made without.
            Answer { out: Ok(Some(Side::None)), .. } => {
                let name = format!("HEAD:./{path}");
                let known = self.run(&["rev-parse", "--verify", "--quiet", &name], vec![], all)?;
                return Ok(if known.code == 0 { Side::Missing } else { Side::None });
            }
            Answer { out: Ok(Some(side)), .. } => return Ok(side),
            other => other,
        };
        let _ = answer.good()?;
        Err(refused(desk_words::text("Git прекъсна отговора си.", "Git broke off its answer.")))
    }

    fn say(&self, what: &[&str]) -> Result<String, Unseen> {
        self.run(what, vec![], all)?.good()
    }

    fn run<T: Send>(
        &self,
        what: &[&str],
        input: Vec<u8>,
        read: impl FnOnce(BufReader<ChildStdout>) -> T + Send,
    ) -> Result<Answer<T>, Unseen> {
        let mut command = Command::new(&self.program);
        command.args(ALWAYS).arg("-C").arg(self.project).args(what);
        command.env_clear().envs(self.git.variables()).envs(RULES);
        command.env("GIT_CONFIG_COUNT", self.settings.len().to_string());
        for (n, (name, value)) in self.settings.iter().enumerate() {
            command.env(format!("GIT_CONFIG_KEY_{n}"), name);
            command.env(format!("GIT_CONFIG_VALUE_{n}"), value);
        }
        // Not the folder of the project: Windows looks for programs in the current one too.
        command.current_dir(self.program.parent().unwrap_or(Path::new("\\")));
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let (mut child, job) = win::start(&mut command).map_err(not_started)?;
        let pipes = (child.stdin.take(), child.stdout.take(), child.stderr.take());
        let (Some(mut stdin), Some(stdout), Some(stderr)) = pipes else {
            return Err(refused(desk_words::text(
                "Git не можа да бъде пуснат.",
                "Git could not be started.",
            )));
        };
        std::thread::scope(|threads| {
            // It can end before it has read everything.
            threads.spawn(move || {
                let _ = stdin.write_all(&input);
            });
            let words = threads.spawn(move || {
                let mut words = vec![];
                let mut stderr = stderr;
                let _ = stderr.by_ref().take(WORDS).read_to_end(&mut words);
                let _ = std::io::copy(&mut stderr, &mut std::io::sink());
                String::from_utf8_lossy(&words).into_owned()
            });
            let out = threads.spawn(move || read(BufReader::new(stdout)));
            let ended = loop {
                match child.try_wait() {
                    Ok(Some(status)) => break Ok(status.code().unwrap_or(-1)),
                    Err(e) => break Err(not_started(e)),
                    Ok(None) if self.stop.asked() => break Err(Unseen::Stopped),
                    Ok(None) if Instant::now() > self.until => {
                        let seconds = self.git.patience.as_secs();
                        let why = desk_words::say!(
                            "Git не отговори за {seconds} секунди.",
                            "Git did not answer in {seconds} seconds."
                        );
                        break Err(Unseen::Refused { why });
                    }
                    Ok(None) => std::thread::sleep(Duration::from_millis(5)),
                }
            };
            // Also after a good end: nothing that it started stays, and the pipes close.
            job.end();
            let _ = child.wait();
            let gone = |_| {
                refused(desk_words::text(
                    "Отговорът на Git не можа да бъде прочетен.",
                    "Git’s answer could not be read.",
                ))
            };
            let (out, words) = (out.join().map_err(gone), words.join().map_err(gone));
            Ok(Answer { code: ended?, out: out?, words: words? })
        })
    }
}

fn all(mut out: BufReader<ChildStdout>) -> String {
    let mut bytes = vec![];
    let _ = out.read_to_end(&mut bytes);
    String::from_utf8_lossy(&bytes).into_owned()
}
