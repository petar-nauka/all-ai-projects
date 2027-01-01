//! The calls into Windows. All `unsafe` code of the library is here.

use crate::command::{Size, Start};
use crate::error::PtyError;
use std::ffi::c_void;
use std::fs::File;
use std::io::Error;
use std::mem::{offset_of, size_of, zeroed};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, BorrowedHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::ptr::{null, null_mut};
use std::time::Duration;
use windows_sys::Win32::Foundation::{
    ERROR_MORE_DATA, HANDLE, INVALID_HANDLE_VALUE, WAIT_FAILED, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::System::Console::{
    COORD, ClosePseudoConsole, CreatePseudoConsole, HPCON, ResizePseudoConsole,
    SetConsoleCtrlHandler,
};
use windows_sys::Win32::System::JobObjects::{
    CreateJobObjectW, IsProcessInJob, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_BASIC_PROCESS_ID_LIST,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectBasicAccountingInformation,
    JobObjectBasicProcessIdList, JobObjectExtendedLimitInformation, QueryInformationJobObject,
    SetInformationJobObject, TerminateJobObject,
};
use windows_sys::Win32::System::Pipes::CreatePipe;
use windows_sys::Win32::System::Threading::{
    CREATE_UNICODE_ENVIRONMENT, CreateProcessW, DeleteProcThreadAttributeList,
    EXTENDED_STARTUPINFO_PRESENT, GetExitCodeProcess, INFINITE, InitializeProcThreadAttributeList,
    LPPROC_THREAD_ATTRIBUTE_LIST, PROC_THREAD_ATTRIBUTE_JOB_LIST,
    PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE, PROCESS_INFORMATION, STARTF_USESTDHANDLES, STARTUPINFOEXW,
    UpdateProcThreadAttribute, WaitForSingleObject,
};

fn raw(handle: &OwnedHandle) -> HANDLE {
    handle.as_raw_handle()
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain([0]).collect()
}

/// The reading and the writing end.
fn pipe() -> Result<(OwnedHandle, OwnedHandle), PtyError> {
    let (mut read, mut write) = (null_mut(), null_mut());
    // SAFETY: both pointers are valid; on success both handles are new and ours.
    unsafe {
        if CreatePipe(&mut read, &mut write, null(), 0) == 0 {
            return Err(PtyError::last("CreatePipe"));
        }
        Ok((
            OwnedHandle::from_raw_handle(read),
            OwnedHandle::from_raw_handle(write),
        ))
    }
}

fn coord(size: Size) -> COORD {
    COORD {
        X: size.columns as i16,
        Y: size.rows as i16,
    }
}

/// The console window that is not shown. Closed when dropped.
pub struct Console(HPCON);

impl Console {
    pub fn resize(&self, size: Size) -> Result<(), PtyError> {
        // SAFETY: the console is open for as long as `self` lives.
        match unsafe { ResizePseudoConsole(self.0, coord(size)) } {
            0 => Ok(()),
            code => Err(PtyError::Windows {
                what: "ResizePseudoConsole",
                code,
            }),
        }
    }
}

impl Drop for Console {
    /// Before Windows 11 24H2 this waits until all output is read, so it must not run on
    /// the thread that reads.
    fn drop(&mut self) {
        // SAFETY: closed once, here.
        unsafe { ClosePseudoConsole(self.0) }
    }
}

/// The group of the program and everything it starts. When the last handle to it closes,
/// even because this process crashed, Windows ends the whole group.
pub struct Job(OwnedHandle);

impl Job {
    fn new() -> Result<Self, PtyError> {
        // SAFETY: no name and no security attributes; the handle is new and ours.
        let job = unsafe {
            let handle = CreateJobObjectW(null(), null());
            if handle.is_null() {
                return Err(PtyError::last("CreateJobObject"));
            }
            Self(OwnedHandle::from_raw_handle(handle))
        };
        // SAFETY: zero is a valid value for this plain structure; the size is its own.
        let set = unsafe {
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                raw(&job.0),
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        };
        if set == 0 {
            return Err(PtyError::last("SetInformationJobObject"));
        }
        Ok(job)
    }

    pub fn end(&self, code: u32) -> Result<(), PtyError> {
        // SAFETY: the handle is open for as long as `self` lives.
        if unsafe { TerminateJobObject(raw(&self.0), code) } == 0 {
            return Err(PtyError::last("TerminateJobObject"));
        }
        Ok(())
    }

    /// Whether this process is in the group, or in one that was made inside it. When Windows
    /// gives no answer: no.
    pub fn holds(&self, process: BorrowedHandle<'_>) -> bool {
        let mut is = 0;
        // SAFETY: both handles are open during the call, and `is` lives until it returns.
        let asked = unsafe { IsProcessInJob(process.as_raw_handle(), raw(&self.0), &mut is) };
        asked != 0 && is != 0
    }

    /// How many processes of the group are running.
    pub fn running(&self) -> Result<u32, PtyError> {
        // SAFETY: as in `new`.
        unsafe {
            let mut now: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = zeroed();
            let read = QueryInformationJobObject(
                raw(&self.0),
                JobObjectBasicAccountingInformation,
                (&raw mut now).cast(),
                size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                null_mut(),
            );
            if read == 0 {
                return Err(PtyError::last("QueryInformationJobObject"));
            }
            Ok(now.ActiveProcesses)
        }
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
                    raw(&self.0),
                    JobObjectBasicProcessIdList,
                    answer.as_mut_ptr().cast(),
                    size_of_val(&answer[..]) as u32,
                    null_mut(),
                );
                (
                    read,
                    *answer.as_ptr().cast::<JOBOBJECT_BASIC_PROCESS_ID_LIST>(),
                )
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
                raw(&self.0),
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

pub struct Process(OwnedHandle);

/// What Windows says about a process at the moment of asking.
pub enum Asked {
    Running,
    Ended(u32),
    NoAnswer,
}

impl Process {
    /// Waits for the end, at most `millis`; `None` waits without a limit.
    pub fn wait(&self, millis: Option<u32>) -> Asked {
        // SAFETY: the handle is open for as long as `self` lives.
        unsafe {
            match WaitForSingleObject(raw(&self.0), millis.unwrap_or(INFINITE)) {
                WAIT_OBJECT_0 => {
                    let mut code = 0;
                    if GetExitCodeProcess(raw(&self.0), &mut code) == 0 {
                        return Asked::NoAnswer;
                    }
                    Asked::Ended(code)
                }
                WAIT_TIMEOUT => Asked::Running,
                WAIT_FAILED => Asked::NoAnswer,
                _ => Asked::NoAnswer,
            }
        }
    }
}

/// The two extra things a new process gets: its console and its group.
struct Extras {
    list: Vec<usize>,
}

impl Extras {
    /// `job` must live until the process is started: Windows keeps the pointer.
    fn new(console: &Console, job: &HANDLE) -> Result<Self, PtyError> {
        let mut bytes = 0;
        // SAFETY: the first call only asks for the size; the list is then that big, and
        // aligned as pointers are.
        unsafe {
            InitializeProcThreadAttributeList(null_mut(), 2, 0, &mut bytes);
            let mut list = vec![0usize; bytes.div_ceil(size_of::<usize>())];
            if InitializeProcThreadAttributeList(list.as_mut_ptr().cast(), 2, 0, &mut bytes) == 0 {
                return Err(PtyError::last("InitializeProcThreadAttributeList"));
            }
            let mut extras = Self { list };
            // The console is passed as the value itself, the group by its address.
            extras.add(
                PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE,
                console.0 as *const c_void,
                size_of::<HPCON>(),
            )?;
            extras.add(
                PROC_THREAD_ATTRIBUTE_JOB_LIST,
                (job as *const HANDLE).cast(),
                size_of::<HANDLE>(),
            )?;
            Ok(extras)
        }
    }

    fn pointer(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.list.as_mut_ptr().cast()
    }

    /// SAFETY: `value` must stay valid until the process is started.
    unsafe fn add(&mut self, what: u32, value: *const c_void, size: usize) -> Result<(), PtyError> {
        let list = self.pointer();
        // SAFETY: the list is initialised, and the caller answers for `value`.
        let added = unsafe {
            UpdateProcThreadAttribute(list, 0, what as usize, value, size, null_mut(), null_mut())
        };
        if added == 0 {
            return Err(PtyError::last("UpdateProcThreadAttribute"));
        }
        Ok(())
    }
}

impl Drop for Extras {
    fn drop(&mut self) {
        // SAFETY: only an initialised list is ever made into `Extras`.
        unsafe { DeleteProcThreadAttributeList(self.pointer()) }
    }
}

/// A process can be set to ignore Ctrl+C, and everything it starts inherits that: then an
/// interrupt would reach no program and nothing would say so. Some shells and scripts
/// start their programs in this way. This takes the setting off from this process, and so
/// from what it starts. Handlers that a program has set for itself are not touched.
fn allow_interrupts() {
    // SAFETY: with no function given, the call only changes that one setting. If it
    // fails, everything is as before.
    unsafe { SetConsoleCtrlHandler(None, 0) };
}

pub struct Started {
    pub console: Console,
    pub job: Job,
    pub process: Process,
    pub process_id: u32,
    pub input: File,
    pub output: File,
}

/// Starts the program. On an error everything made on the way is closed again, and no
/// process was started.
pub fn start(what: &Start) -> Result<Started, PtyError> {
    what.check()?;
    let program = wide(&what.program);
    let folder = wide(&what.folder);
    let mut line = what.command_line()?;
    let variables = what.environment_block()?;

    allow_interrupts();
    let job = Job::new()?;
    let (console_reads, input) = pipe()?;
    let (output, console_writes) = pipe()?;
    let mut console: HPCON = 0;
    // SAFETY: the pipes are open; the console makes its own copies of the two ends.
    let made = unsafe {
        CreatePseudoConsole(
            coord(what.size),
            raw(&console_reads),
            raw(&console_writes),
            0,
            &mut console,
        )
    };
    if made != 0 {
        return Err(PtyError::Windows {
            what: "CreatePseudoConsole",
            code: made,
        });
    }
    let console = Console(console);

    let job_handle = raw(&job.0);
    let mut extras = Extras::new(&console, &job_handle)?;
    // SAFETY: zero is a valid value for both plain structures.
    let (mut info, mut new): (STARTUPINFOEXW, PROCESS_INFORMATION) =
        unsafe { (zeroed(), zeroed()) };
    info.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
    // Without this, a parent whose own output goes to a file or a pipe passes that on, and
    // the program writes there instead of into its console.
    info.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    info.StartupInfo.hStdInput = INVALID_HANDLE_VALUE;
    info.StartupInfo.hStdOutput = INVALID_HANDLE_VALUE;
    info.StartupInfo.hStdError = INVALID_HANDLE_VALUE;
    info.lpAttributeList = extras.pointer();
    // SAFETY: all texts end with a zero, the block with two; everything the structures
    // point to lives until after the call; no handle is inherited.
    let started = unsafe {
        CreateProcessW(
            program.as_ptr(),
            line.as_mut_ptr(),
            null(),
            null(),
            0,
            EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT,
            variables.as_ptr().cast(),
            folder.as_ptr(),
            &info.StartupInfo,
            &mut new,
        )
    };
    if started == 0 {
        let error = PtyError::last("CreateProcess");
        // The console closes on this thread, and nobody reads: let go of the pipe first.
        drop((output, console_writes));
        return Err(error);
    }
    // SAFETY: both handles are new and ours. The thread is not needed.
    let process = unsafe {
        drop(OwnedHandle::from_raw_handle(new.hThread));
        Process(OwnedHandle::from_raw_handle(new.hProcess))
    };
    Ok(Started {
        console,
        job,
        process,
        process_id: new.dwProcessId,
        input: input.into(),
        output: output.into(),
    })
}
