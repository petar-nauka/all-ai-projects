//! Starts a program from the approved list for a profile, and compares what it saw
//! with what it should have seen.

use crate::error::DeskError;
use crate::profile::Profile;
use crate::report::ClientReport;
use crate::store::{Store, TEST_FOLDERS, read_marker};
use crate::{environment, paths};
use serde::Serialize;
use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Barrier, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// The approved list. The window can name nothing else, and no text from it becomes
/// a command or an argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Program {
    TestClient,
}

impl Program {
    fn file_name(self) -> &'static str {
        match self {
            Self::TestClient => "desk-test-client.exe",
        }
    }

    /// Approved programs lie beside the program itself; PATH is not searched.
    fn find(self, folder: &Path) -> Result<PathBuf, DeskError> {
        let file = folder.join(self.file_name());
        let file = file.canonicalize().map_err(|_| DeskError::ProgramMissing)?;
        file.is_file()
            .then_some(file)
            .ok_or(DeskError::ProgramMissing)
    }
}

pub struct Launcher {
    pub store: Store,
    pub programs: PathBuf,
}

const ANSWER_WITHIN: Duration = Duration::from_secs(10);
/// Until a client is up, and how long one that is up waits for the rest. On a busy computer
/// twelve of them need some seconds.
const UP_WITHIN: Duration = Duration::from_secs(30);
const LONGEST_ANSWER: u64 = 64 * 1024;

/// One line of the comparison.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Check {
    pub what: &'static str,
    pub expected: String,
    pub seen: String,
    pub ok: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub profile_id: String,
    pub checks: Vec<Check>,
    pub ok: bool,
    pub started_ms: u128,
    pub ended_ms: u128,
}

impl Launcher {
    /// It is only for tests and for the diagnostic view, and need not be there.
    pub fn has_test_client(&self) -> bool {
        Program::TestClient.find(&self.programs).is_ok()
    }

    /// Starts the test client with the variables of this process, cleaned.
    pub fn run(&self, profile: &Profile, test_folder: &str) -> Result<Outcome, DeskError> {
        self.run_with(profile, test_folder, std::env::vars_os(), || {}, || {})
    }

    /// Starts all pairs at the same moment, each on a thread of its own.
    pub fn run_together(&self, pairs: &[(Profile, String)]) -> Vec<Result<Outcome, DeskError>> {
        self.run_held(pairs, UP_WITHIN, |_| {})
    }

    /// The same, with `before` called just before the start of each, by its place in `pairs`, and
    /// with `limit` for how long those that are up wait for the rest. The tests hold one back.
    pub fn run_held(
        &self,
        pairs: &[(Profile, String)],
        limit: Duration,
        before: impl Fn(usize) + Sync,
    ) -> Vec<Result<Outcome, DeskError>> {
        let gate = Barrier::new(pairs.len());
        let rest = Rest {
            left: Mutex::new(pairs.len()),
            none: Condvar::new(),
            limit,
        };
        std::thread::scope(|s| {
            let threads: Vec<_> = pairs
                .iter()
                .enumerate()
                .map(|(n, (profile, folder))| {
                    let (gate, rest, before) = (&gate, &rest, &before);
                    s.spawn(move || {
                        let (mut waited, mut up) = (false, false);
                        let start = || {
                            gate.wait();
                            waited = true;
                            before(n);
                        };
                        let stay = || {
                            up = true;
                            rest.one_less();
                            rest.wait();
                        };
                        let result =
                            self.run_with(profile, folder, std::env::vars_os(), start, stay);
                        // A refused profile must not leave the others waiting, nor one that did
                        // not come up.
                        if !waited {
                            gate.wait();
                        }
                        if !up {
                            rest.one_less();
                        }
                        result
                    })
                })
                .collect();
            threads
                .into_iter()
                .map(|t| t.join().unwrap_or(Err(DeskError::BadAnswer)))
                .collect()
        })
    }

    fn run_with(
        &self,
        profile: &Profile,
        test_folder: &str,
        parent: impl IntoIterator<Item = (OsString, OsString)>,
        just_before: impl FnOnce(),
        stay: impl FnOnce(),
    ) -> Result<Outcome, DeskError> {
        profile.check()?;
        let program = Program::TestClient.find(&self.programs)?;
        let settings = paths::folder_in(&self.store.profiles(), &profile.settings_folder)?;
        let work = paths::folder_in(&self.store.test_folders(), test_folder)?;
        let variable = profile.client.folder_variable();

        let mut command = Command::new(program);
        command
            .current_dir(&work)
            .env_clear()
            .envs(environment::for_profile(parent, variable, &settings));
        without_console(&mut command);
        just_before();
        let report = answer(command, stay)?;
        Ok(compare(profile, &settings, &work, report))
    }
}

/// Every account that is on the list, each with a test folder. The folders go round.
pub fn all_together(profiles: Vec<Profile>) -> Vec<(Profile, String)> {
    let offered = profiles.into_iter().filter(|p| p.off_since.is_none());
    let folders = TEST_FOLDERS.iter().cycle();
    offered
        .zip(folders.map(|name| (*name).to_string()))
        .collect()
}

/// Those of the clients that are not up yet. Each that is up stays until there are none, so what is
/// measured is whether they can work at the same moment and not how fast Windows starts them.
struct Rest {
    left: Mutex<usize>,
    none: Condvar,
    limit: Duration,
}

impl Rest {
    fn left(&self) -> MutexGuard<'_, usize> {
        self.left.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn one_less(&self) {
        *self.left() -= 1;
        self.none.notify_all();
    }

    fn wait(&self) {
        let _ = (self.none).wait_timeout_while(self.left(), self.limit, |left| *left > 0);
    }
}

/// The client writes an empty line when it is up, and stays until its input is closed. That is
/// done after `stay`.
fn answer(mut command: Command, stay: impl FnOnce()) -> Result<ClientReport, DeskError> {
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = command.spawn()?;
    let input = child.stdin.take();
    let mut out = child.stdout.take().ok_or(DeskError::BadAnswer)?;
    let (tell, told) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        out.read_exact(&mut [0])?;
        let _ = tell.send(());
        all_of(out)
    });
    if let Err(why) = told.recv_timeout(UP_WITHIN) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(match why {
            RecvTimeoutError::Timeout => DeskError::TooSlow,
            RecvTimeoutError::Disconnected => DeskError::BadAnswer,
        });
    }
    stay();
    drop(input);
    match ended(child, reader, ANSWER_WITHIN)? {
        (status, text) if status.success() => {
            serde_json::from_slice(&text).map_err(|_| DeskError::BadAnswer)
        }
        _ => Err(DeskError::BadAnswer),
    }
}

fn all_of(out: impl Read) -> std::io::Result<Vec<u8>> {
    let mut text = Vec::new();
    out.take(LONGEST_ANSWER).read_to_end(&mut text)?;
    Ok(text)
}

/// Runs the command and gives what it wrote; stops it if it takes too long.
pub(crate) fn output_of(command: Command, within: Duration) -> Result<Vec<u8>, DeskError> {
    match ended_with(command, within)? {
        (status, text) if status.success() => Ok(text),
        _ => Err(DeskError::BadAnswer),
    }
}

/// The same, for a program that says something also by the code with which it ends.
pub(crate) fn ended_with(
    mut command: Command,
    within: Duration,
) -> Result<(ExitStatus, Vec<u8>), DeskError> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = command.spawn()?;
    let out = child.stdout.take().ok_or(DeskError::BadAnswer)?;
    let reader = std::thread::spawn(move || all_of(out));
    ended(child, reader, within)
}

fn ended(
    mut child: Child,
    reader: JoinHandle<std::io::Result<Vec<u8>>>,
    within: Duration,
) -> Result<(ExitStatus, Vec<u8>), DeskError> {
    let until = Instant::now() + within;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() > until {
            let _ = child.kill();
            let _ = child.wait();
            return Err(DeskError::TooSlow);
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let text = reader.join().map_err(|_| DeskError::BadAnswer)??;
    Ok((status, text))
}

#[cfg(windows)]
pub(crate) fn without_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
pub(crate) fn without_console(_: &mut Command) {}

fn compare(profile: &Profile, settings: &Path, work: &Path, r: ClientReport) -> Outcome {
    let variable = profile.client.folder_variable();
    let show = |p: &Path| p.display().to_string();
    let marker = |m: Option<String>| m.unwrap_or_else(|| "—".into());
    let joined = |f: fn(&crate::report::ProfileVariable) -> String| {
        r.profile_variables
            .iter()
            .map(f)
            .collect::<Vec<_>>()
            .join(", ")
    };

    let pairs = [
        ("working-folder", show(work), r.working_folder.clone()),
        (
            "working-marker",
            marker(read_marker(work)),
            marker(r.working_marker.clone()),
        ),
        (
            "profile-variable",
            variable.to_string(),
            joined(|v| v.name.clone()),
        ),
        (
            "profile-folder",
            show(settings),
            joined(|v| v.folder.clone()),
        ),
        (
            "profile-marker",
            marker(read_marker(settings)),
            joined(|v| v.marker.clone().unwrap_or_else(|| "—".into())),
        ),
        (
            "family-names",
            variable.to_string(),
            r.family_names.join(", "),
        ),
    ];
    let checks: Vec<Check> = pairs
        .into_iter()
        .map(|(what, expected, seen)| Check {
            what,
            // Two missing markers are equal and prove nothing.
            ok: expected == seen && expected != "—",
            expected,
            seen,
        })
        .collect();
    Outcome {
        profile_id: profile.id.clone(),
        ok: checks.iter().all(|c| c.ok),
        checks,
        started_ms: r.started_ms,
        ended_ms: r.ended_ms,
    }
}

/// True when there was a moment at which all of them were running.
pub fn ran_together(outcomes: &[Outcome]) -> bool {
    let last_start = outcomes.iter().map(|o| o.started_ms).max();
    let first_end = outcomes.iter().map(|o| o.ended_ms).min();
    matches!((last_start, first_end), (Some(s), Some(e)) if s <= e)
}
