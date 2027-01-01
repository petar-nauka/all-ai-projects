//! The calls into Windows. All `unsafe` code of the library is here. The first thread of a
//! program is taken from the standard library: the list of all threads of Windows took 0.2
//! seconds of each start with 10 000 threads.

use std::io::{Error, Result};
use std::mem::{offset_of, size_of, zeroed};
use std::os::windows::io::{AsRawHandle, BorrowedHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::{ChildExt, CommandExt};
use std::process::{Child, Command};
use std::ptr::{null, null_mut};
use std::time::Duration;
use windows_sys::Win32::Foundation::{ERROR_MORE_DATA, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, IsProcessInJob, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_BASIC_PROCESS_ID_LIST,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectBasicAccountingInformation,
    JobObjectBasicProcessIdList, JobObjectExtendedLimitInformation, QueryInformationJobObject,
    SetInformationJobObject, TerminateJobObject,
};
use windows_sys::Win32::System::Threading::{
    CREATE_NO_WINDOW, CREATE_SUSPENDED, GetExitCodeProcess, ResumeThread, WaitForSingleObject,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Asks Windows to open this with the program that is set for it. **Only for an address that
/// was already found to be `http` or `https`:** Windows would also start a program by its path.
pub fn open_address(address: &str) -> Result<()> {
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<_>>();
    let (verb, address) = (wide("open"), wide(address));
    // SAFETY: both texts end with a zero and live until the call returns.
    let answer = unsafe {
        ShellExecuteW(null_mut(), verb.as_ptr(), address.as_ptr(), null(), null(), SW_SHOWNORMAL)
    };
    // Documented: more than 32 means that it was done; the rest are codes of errors.
    match answer as usize {
        0..=32 => Err(Error::from_raw_os_error(answer as i32)),
        _ => Ok(()),
    }
}

/// The group of the program and everything it starts. When the last handle to it closes,
/// even because this process crashed, Windows ends the whole group.
pub struct Job(OwnedHandle);

impl Job {
    fn new() -> Result<Self> {
        // SAFETY: no name and no security attributes; the handle is new and ours. Zero is a
        // valid value for the plain structure, and the size is its own.
        unsafe {
            let handle = CreateJobObjectW(null(), null());
            if handle.is_null() {
                return Err(Error::last_os_error());
            }
            let job = Self(OwnedHandle::from_raw_handle(handle));
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let size = size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32;
            let limits = (&raw const limits).cast();
            if SetInformationJobObject(handle, JobObjectExtendedLimitInformation, limits, size) == 0
            {
                return Err(Error::last_os_error());
            }
            Ok(job)
        }
    }

    pub fn end(&self, code: u32) {
        // SAFETY: the handle is open for as long as `self` lives. It can only fail for a
        // group that has nothing left to end.
        unsafe { TerminateJobObject(self.0.as_raw_handle(), code) };
    }

    /// Whether this process is in the group, or in one that was made inside it. When Windows
    /// gives no answer: no.
    pub fn holds(&self, process: BorrowedHandle<'_>) -> bool {
        let mut is = 0;
        // SAFETY: both handles are open during the call, and `is` lives until it returns.
        let asked =
            unsafe { IsProcessInJob(process.as_raw_handle(), self.0.as_raw_handle(), &mut is) };
        asked != 0 && is != 0
    }

    /// The numbers of the processes that run in the group, and in those that were made inside it.
    /// Nothing when Windows gives no answer.
    pub fn list(&self) -> Option<Vec<u32>> {
        const HEAD: usize = offset_of!(JOBOBJECT_BASIC_PROCESS_ID_LIST, ProcessIdList);
        // Whole 8 bytes, as the numbers want.
        let mut answer = vec![0usize; 128];
        loop {
            // SAFETY: the handle is open for as long as `self` lives, and the buffer is as large as
            // it is said to be. Windows writes the two counts first, also when there is no room for
            // all the numbers.
            let (read, list) = unsafe {
                let read = QueryInformationJobObject(
                    self.0.as_raw_handle(),
                    JobObjectBasicProcessIdList,
                    answer.as_mut_ptr().cast(),
                    size_of_val(&answer[..]) as u32,
                    null_mut(),
                );
                (read, *answer.as_ptr().cast::<JOBOBJECT_BASIC_PROCESS_ID_LIST>())
            };
            let all = list.NumberOfAssignedProcesses as usize;
            if read != 0 && list.NumberOfProcessIdsInList as usize >= all {
                let numbers = answer.iter().skip(HEAD / size_of::<usize>());
                return Some(numbers.take(all).map(|id| *id as u32).collect());
            }
            if read == 0 && Error::last_os_error().raw_os_error() != Some(ERROR_MORE_DATA as i32) {
                return None;
            }
            // More may start before the next question.
            answer = vec![0; (all * 2).max(answer.len() * 2)];
        }
    }

    /// The processor time of all that was ever in the group, also of what has ended.
    pub fn used(&self) -> Option<Duration> {
        // SAFETY: zero is a valid value for the plain structure, and the size is its own.
        unsafe {
            let mut now: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = zeroed();
            let read = QueryInformationJobObject(
                self.0.as_raw_handle(),
                JobObjectBasicAccountingInformation,
                (&raw mut now).cast(),
                size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                null_mut(),
            );
            // In 100 nanoseconds.
            let used = (now.TotalUserTime + now.TotalKernelTime) as u64;
            (read != 0).then(|| Duration::from_nanos(used * 100))
        }
    }
}

/// What Windows says about the program at the moment of asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Now {
    Runs,
    Ended(u32),
    NoAnswer,
}

/// Waits for the end of the program, at most `millis`.
pub fn wait(process: &OwnedHandle, millis: u32) -> Now {
    // SAFETY: the handle is open for as long as the reference lives.
    unsafe {
        match WaitForSingleObject(process.as_raw_handle(), millis) {
            WAIT_OBJECT_0 => {
                let mut code = 0;
                match GetExitCodeProcess(process.as_raw_handle(), &mut code) {
                    0 => Now::NoAnswer,
                    _ => Now::Ended(code),
                }
            }
            WAIT_TIMEOUT => Now::Runs,
            _ => Now::NoAnswer,
        }
    }
}

/// Starts the program inside a group of its own. It is made standing still and runs only
/// when it is in the group, so nothing that it starts can be outside.
pub fn start(command: &mut Command) -> Result<(Child, Job)> {
    let job = Job::new()?;
    let mut child = command.creation_flags(CREATE_SUSPENDED | CREATE_NO_WINDOW).spawn()?;
    // SAFETY: the three handles are open. The answer of the second is the count before it, or
    // the largest number when it failed.
    let runs = unsafe {
        AssignProcessToJobObject(job.0.as_raw_handle(), child.as_raw_handle()) != 0
            && ResumeThread(child.main_thread_handle().as_raw_handle()) != u32::MAX
    };
    if !runs {
        let why = Error::last_os_error();
        let _ = child.kill();
        return Err(why);
    }
    Ok((child, job))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn a_group_tells_who_is_in_it_and_what_they_used() {
        let mut command = Command::new("cmd.exe");
        // It waits for a line, after some work, with a second one that it has started.
        command.args(["/D", "/Q", "/C", "(for /L %i in (1,1,60000) do @rem) & cmd /D /Q /C pause"]);
        command.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null());
        let (mut child, job) = start(&mut command).unwrap();
        let until = Instant::now() + std::time::Duration::from_secs(20);
        // The console that Windows gives it can be in the group too.
        while job.list().unwrap().len() < 2 || job.used().unwrap().is_zero() {
            assert!(Instant::now() < until, "{:?} {:?}", job.list(), job.used());
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(job.list().unwrap().contains(&child.id()));
        assert!(!job.list().unwrap().contains(&std::process::id()));
        let used = job.used().unwrap();
        job.end(1);
        child.wait().unwrap();
        while !job.list().unwrap().is_empty() {
            assert!(Instant::now() < until);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(job.used().unwrap() >= used, "what has ended is counted too");
    }

    /// `cargo test --lib -- --ignored --nocapture`: only a measure, it depends on the computer.
    #[test]
    #[ignore = "a measure"]
    fn how_long_one_start_takes() {
        let mut times: Vec<_> = (0..60)
            .map(|_| {
                let mut command = Command::new("cmd.exe");
                command.args(["/D", "/C", "exit"]);
                let begun = Instant::now();
                let started = start(&mut command).unwrap();
                let took = begun.elapsed();
                started.1.end(1);
                took
            })
            .collect();
        times.sort();
        println!("one start: middle {:?}, longest {:?}", times[times.len() / 2], times.last());
    }
}
