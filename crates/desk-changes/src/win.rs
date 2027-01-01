//! The calls into Windows. All `unsafe` code of the library is here. The same as in
//! `desk-codex`: a program and all that it starts are one group, which ends together. The thread
//! that waits is taken from the standard library, not from the list of all threads of Windows:
//! that list took 0.3 seconds for each question with 10 000 threads.

use std::io::{Error, Result};
use std::mem::{size_of, zeroed};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::{ChildExt, CommandExt};
use std::process::{Child, Command};
use std::ptr::null;
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject, TerminateJobObject,
};
use windows_sys::Win32::System::Threading::{CREATE_NO_WINDOW, CREATE_SUSPENDED, ResumeThread};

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

    pub fn end(&self) {
        // SAFETY: the handle is open for as long as `self` lives. It can only fail for a
        // group that has nothing left to end.
        unsafe { TerminateJobObject(self.0.as_raw_handle(), 1) };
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
