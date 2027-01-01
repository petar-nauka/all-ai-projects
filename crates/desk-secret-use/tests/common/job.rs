//! A program in a job of its own, as the window starts each session. Used by the tests and by the
//! stand-in.
use desk_secret_use::Group;
use std::io::{Error, Result};
use std::mem::{size_of, zeroed};
use std::os::windows::io::{AsRawHandle, BorrowedHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::{ChildExt, CommandExt};
use std::process::{Child, Command};
use std::ptr::null;
use windows_sys::Win32::Foundation::WAIT_TIMEOUT;
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, IsProcessInJob, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};
use windows_sys::Win32::System::Threading::{
    CREATE_NO_WINDOW, CREATE_SUSPENDED, OpenProcess, PROCESS_SYNCHRONIZE, ResumeThread,
    WaitForSingleObject,
};

/// Whether a process with this number runs.
#[allow(dead_code)]
pub fn runs(number: u32) -> bool {
    // SAFETY: the handle is new, or null; it is open while it is asked.
    unsafe {
        let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, number);
        if handle.is_null() {
            return false;
        }
        let process = OwnedHandle::from_raw_handle(handle);
        WaitForSingleObject(process.as_raw_handle(), 0) == WAIT_TIMEOUT
    }
}

pub struct Job(OwnedHandle);

impl Group for Job {
    fn holds(&self, process: BorrowedHandle<'_>) -> bool {
        let mut is = 0;
        // SAFETY: both handles are open, and `is` is written to.
        let asked =
            unsafe { IsProcessInJob(process.as_raw_handle(), self.0.as_raw_handle(), &mut is) };
        asked != 0 && is != 0
    }
}

/// It is made standing still and runs only when it is in the job.
pub fn start(command: &mut Command) -> Result<(Child, Job)> {
    // SAFETY: the handle is new; zero is a valid value for the plain structure.
    let job = unsafe {
        let handle = CreateJobObjectW(null(), null());
        if handle.is_null() {
            return Err(Error::last_os_error());
        }
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(
            handle,
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        Job(OwnedHandle::from_raw_handle(handle))
    };
    let mut child = command.creation_flags(CREATE_SUSPENDED | CREATE_NO_WINDOW).spawn()?;
    // SAFETY: the three handles are open.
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
