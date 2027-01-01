//! The calls into Windows. All `unsafe` code of the library is here.

use std::ffi::{OsStr, c_void};
use std::io::{Error, Result};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
use std::ptr::{null, null_mut};
use std::time::Duration;
use windows_sys::Win32::Foundation::{
    ERROR_IO_PENDING, ERROR_PIPE_CONNECTED, INVALID_HANDLE_VALUE, LocalFree, WAIT_OBJECT_0,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::Cryptography::{
    BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom,
};
use windows_sys::Win32::Security::{
    GetTokenInformation, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, PIPE_ACCESS_DUPLEX, ReadFile, WriteFile,
};
use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE,
    PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, GetCurrentProcess, INFINITE, OpenProcessToken, SetEvent, WaitForMultipleObjects,
};

fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}

fn checked(done: i32) -> Result<()> {
    if done == 0 { Err(Error::last_os_error()) } else { Ok(()) }
}

/// 32 letters and digits that nobody can guess.
pub fn secret() -> Result<String> {
    let mut bytes = [0u8; 16];
    // SAFETY: the buffer is as long as it is said to be.
    let status = unsafe {
        BCryptGenRandom(null_mut(), bytes.as_mut_ptr(), 16, BCRYPT_USE_SYSTEM_PREFERRED_RNG)
    };
    if status != 0 {
        return Err(Error::other("Windows gave no random number"));
    }
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// Something that Windows gave and wants back.
struct Local(*mut c_void);

impl Drop for Local {
    fn drop(&mut self) {
        // SAFETY: it came from a function that asks for LocalFree, and is freed once.
        unsafe { LocalFree(self.0) };
    }
}

/// The user of this process, as Windows writes him in a rule.
pub fn user() -> Result<String> {
    let mut token = null_mut();
    // SAFETY: the pseudo handle of this process is always valid; `token` is written to.
    checked(unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token) })?;
    // SAFETY: it was just opened and is owned by nobody else.
    let token = unsafe { OwnedHandle::from_raw_handle(token as RawHandle) };
    // Aligned for the structure, and longer than the longest user number.
    let mut buffer = [0u64; 32];
    let mut length = 0;
    // SAFETY: the buffer is as long as it is said to be.
    checked(unsafe {
        GetTokenInformation(
            token.as_raw_handle() as _,
            TokenUser,
            buffer.as_mut_ptr().cast(),
            size_of_val(&buffer) as u32,
            &raw mut length,
        )
    })?;
    let mut text = null_mut();
    // SAFETY: Windows has filled the buffer with a TOKEN_USER that points into it.
    checked(unsafe {
        let user = &*buffer.as_ptr().cast::<TOKEN_USER>();
        ConvertSidToStringSidW(user.User.Sid, &raw mut text)
    })?;
    let _free = Local(text.cast());
    // SAFETY: it is a text that ends with a zero.
    let text = unsafe {
        let length = (0..).take_while(|&i| *text.add(i) != 0).count();
        String::from_utf16_lossy(std::slice::from_raw_parts(text, length))
    };
    Ok(text)
}

pub struct Event(OwnedHandle);

impl Event {
    pub fn new() -> Result<Self> {
        // SAFETY: no name and no rules; the event stays set until it is asked otherwise.
        let event = unsafe { CreateEventW(null(), 1, 0, null()) };
        if event.is_null() {
            return Err(Error::last_os_error());
        }
        // SAFETY: just made, owned by nobody else.
        Ok(Self(unsafe { OwnedHandle::from_raw_handle(event as RawHandle) }))
    }

    pub fn set(&self) {
        // SAFETY: the handle is open as long as `self` is.
        unsafe { SetEvent(self.0.as_raw_handle() as _) };
    }
}

/// One end of the pipe, on the side of Project Desk.
pub struct Pipe {
    handle: OwnedHandle,
    ready: Event,
}

enum Until<'a> {
    Stopped(&'a Event),
    /// Or stopped.
    Past(Duration, &'a Event),
}

impl Pipe {
    /// All ends of one pipe. Only this user can open it, and only from this computer. That
    /// the first end must be the first, and that there can be no more of them, keeps another
    /// program from standing in for this one.
    pub fn all(name: &str, count: u32) -> Result<Vec<Self>> {
        // Protected: nothing is inherited. One rule: this user, everything.
        let rule = wide(format!("D:P(A;;GA;;;{})", user()?));
        let mut descriptor = null_mut();
        // SAFETY: the text ends with a zero; the result is written to `descriptor`.
        checked(unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                rule.as_ptr(),
                SDDL_REVISION_1,
                &raw mut descriptor,
                null_mut(),
            )
        })?;
        let _free = Local(descriptor);
        let security = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor,
            bInheritHandle: 0,
        };
        let name = wide(name);
        (0..count)
            .map(|n| {
                let first = if n == 0 { FILE_FLAG_FIRST_PIPE_INSTANCE } else { 0 };
                // SAFETY: the name ends with a zero, and the rules live until the call returns.
                let pipe = unsafe {
                    CreateNamedPipeW(
                        name.as_ptr(),
                        PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | first,
                        PIPE_TYPE_BYTE
                            | PIPE_READMODE_BYTE
                            | PIPE_WAIT
                            | PIPE_REJECT_REMOTE_CLIENTS,
                        count,
                        16,
                        4096,
                        0,
                        &raw const security,
                    )
                };
                if pipe == INVALID_HANDLE_VALUE {
                    return Err(Error::last_os_error());
                }
                // SAFETY: just made, owned by nobody else.
                let handle = unsafe { OwnedHandle::from_raw_handle(pipe as RawHandle) };
                Ok(Self { handle, ready: Event::new()? })
            })
            .collect()
    }

    /// Starts something and waits for it. How many bytes went, or `None` if the time or the
    /// whole work was over first.
    fn run(
        &self,
        until: Until,
        start: impl FnOnce(*mut OVERLAPPED) -> i32,
    ) -> Result<Option<usize>> {
        let pipe = self.handle.as_raw_handle() as _;
        let mut work =
            OVERLAPPED { hEvent: self.ready.0.as_raw_handle() as _, ..Default::default() };
        let work = &raw mut work;
        if start(work) == 0 {
            match Error::last_os_error() {
                e if e.raw_os_error() == Some(ERROR_IO_PENDING as i32) => {}
                e if e.raw_os_error() == Some(ERROR_PIPE_CONNECTED as i32) => return Ok(Some(0)),
                e => return Err(e),
            }
        }
        let (millis, stop) = match until {
            Until::Stopped(stop) => (INFINITE, stop),
            Until::Past(longest, stop) => (longest.as_millis() as u32, stop),
        };
        let both = [stop.0.as_raw_handle() as _, self.ready.0.as_raw_handle() as _];
        // SAFETY: both handles are open as long as this call lasts.
        let which = unsafe { WaitForMultipleObjects(2, both.as_ptr(), 0, millis) };
        let ready = which == WAIT_OBJECT_0 + 1;
        if !ready {
            // SAFETY: the work was started on this handle.
            unsafe { CancelIoEx(pipe, work) };
        }
        let mut went = 0;
        // SAFETY: this waits until Windows no longer uses `work` and the buffer behind it,
        // also after it was cancelled. Only then does this function return.
        let done = checked(unsafe { GetOverlappedResult(pipe, work, &raw mut went, 1) });
        if ready { done.map(|()| Some(went as usize)) } else { Ok(None) }
    }

    /// Until a program comes. False when the work is over.
    pub fn wait(&self, stop: &Event) -> Result<bool> {
        let pipe = self.handle.as_raw_handle() as _;
        // SAFETY: `work` lives until `run` returns.
        let came =
            self.run(Until::Stopped(stop), |work| unsafe { ConnectNamedPipe(pipe, work) })?;
        Ok(came.is_some())
    }

    pub fn read(
        &self,
        buffer: &mut [u8],
        longest: Duration,
        stop: &Event,
    ) -> Result<Option<usize>> {
        let pipe = self.handle.as_raw_handle() as _;
        let (start, length) = (buffer.as_mut_ptr(), buffer.len() as u32);
        // SAFETY: the buffer is as long as it is said to be and lives until `run` returns.
        self.run(Until::Past(longest, stop), |work| unsafe {
            ReadFile(pipe, start, length, null_mut(), work)
        })
    }

    pub fn write(&self, bytes: &[u8], longest: Duration, stop: &Event) -> Result<Option<usize>> {
        let pipe = self.handle.as_raw_handle() as _;
        // SAFETY: as for reading.
        self.run(Until::Past(longest, stop), |work| unsafe {
            WriteFile(pipe, bytes.as_ptr(), bytes.len() as u32, null_mut(), work)
        })
    }

    /// Lets the program go. What it has not read yet is lost to it.
    pub fn leave(&self) {
        // SAFETY: the handle is open as long as `self` is.
        unsafe { DisconnectNamedPipe(self.handle.as_raw_handle() as _) };
    }
}
