//! The calls into Windows. All `unsafe` code of the library is here, but for the wiping of memory
//! in `replace.rs`.

use crate::replace::Wiped;
use std::ffi::{OsStr, OsString, c_void};
use std::fs::{File, OpenOptions};
use std::io::{Error, Result};
use std::mem::{offset_of, size_of, zeroed};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::io::{AsRawHandle, BorrowedHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows_sys::Win32::Foundation::{
    ERROR_BROKEN_PIPE, ERROR_IO_PENDING, ERROR_MORE_DATA, ERROR_PIPE_CONNECTED, FILETIME, HANDLE,
    HANDLE_FLAG_INHERIT, INVALID_HANDLE_VALUE, LocalFree, SetHandleInformation, WAIT_OBJECT_0,
};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, MIB_TCP6ROW_OWNER_PID, MIB_TCPROW_OWNER_PID, TCP_TABLE_OWNER_PID_LISTENER,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    SE_FILE_OBJECT, SetNamedSecurityInfoW,
};
use windows_sys::Win32::Security::Cryptography::{
    BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom,
};
use windows_sys::Win32::Security::{
    DACL_SECURITY_INFORMATION, GetSecurityDescriptorDacl, GetTokenInformation,
    PROTECTED_DACL_SECURITY_INFORMATION, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, FILE_BASIC_INFO, FILE_FLAG_FIRST_PIPE_INSTANCE,
    FILE_FLAG_OVERLAPPED, FileBasicInfo, GetFileInformationByHandle, GetFileInformationByHandleEx,
    GetFinalPathNameByHandleW, PIPE_ACCESS_DUPLEX, PIPE_ACCESS_INBOUND, PIPE_ACCESS_OUTBOUND,
    ReadFile, WriteFile,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows_sys::Win32::System::JobObjects::{
    CreateJobObjectW, IsProcessInJob, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_BASIC_PROCESS_ID_LIST,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectBasicAccountingInformation,
    JobObjectBasicProcessIdList, JobObjectExtendedLimitInformation, QueryInformationJobObject,
    SetInformationJobObject, TerminateJobObject,
};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, GetNamedPipeClientProcessId,
    PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT, PeekNamedPipe,
};
use windows_sys::Win32::System::RemoteDesktop::{
    WTS_PROCESS_INFOW, WTSEnumerateProcessesW, WTSFreeMemory,
};
use windows_sys::Win32::System::Services::{
    CloseServiceHandle, ENUM_SERVICE_STATUS_PROCESSW, EnumServicesStatusExW, OpenSCManagerW,
    SC_ENUM_PROCESS_INFO, SC_MANAGER_CONNECT, SC_MANAGER_ENUMERATE_SERVICE, SERVICE_ACTIVE,
    SERVICE_WIN32,
};
use windows_sys::Win32::System::Threading::{
    CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT, CreateEventW, CreateProcessW,
    DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT, GetCurrentProcess,
    GetExitCodeProcess, GetProcessId, GetProcessTimes, INFINITE, InitializeProcThreadAttributeList,
    LPPROC_THREAD_ATTRIBUTE_LIST, OpenProcess, OpenProcessToken, PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
    PROC_THREAD_ATTRIBUTE_JOB_LIST, PROCESS_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SYNCHRONIZE, QueryFullProcessImageNameW, STARTF_USESTDHANDLES, STARTUPINFOEXW,
    SetEvent, UpdateProcThreadAttribute, WaitForMultipleObjects, WaitForSingleObject,
};

fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}

fn checked(done: i32) -> Result<()> {
    if done == 0 { Err(Error::last_os_error()) } else { Ok(()) }
}

/// SAFETY: `handle` is new and owned by nobody else, or null.
unsafe fn owned(handle: HANDLE) -> Result<OwnedHandle> {
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return Err(Error::last_os_error());
    }
    // SAFETY: as the caller says.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}

/// 32 letters and digits that nobody can guess.
pub fn random_word() -> Result<String> {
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
fn user() -> Result<String> {
    let mut token = null_mut();
    // SAFETY: the pseudo handle of this process is always valid; `token` is written to.
    checked(unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token) })?;
    // SAFETY: just opened.
    let token = unsafe { owned(token) }?;
    // Aligned for the structure, and longer than the longest user number.
    let mut buffer = [0u64; 32];
    let mut length = 0;
    // SAFETY: the buffer is as long as it is said to be.
    checked(unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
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
    Ok(unsafe {
        let length = (0..).take_while(|&i| *text.add(i) != 0).count();
        String::from_utf16_lossy(std::slice::from_raw_parts(text, length))
    })
}

pub struct Event(OwnedHandle);

impl Event {
    pub fn new() -> Result<Self> {
        // SAFETY: no name and no rules; the event stays set until it is asked otherwise.
        unsafe { owned(CreateEventW(null(), 1, 0, null())) }.map(Self)
    }

    pub fn set(&self) {
        // SAFETY: the handle is open as long as `self` is.
        unsafe { SetEvent(self.0.as_raw_handle()) };
    }
}

/// One end of a pipe, on the side of Project Desk. Only this user can open the other one, and only
/// from this computer.
pub struct Pipe {
    handle: OwnedHandle,
    ready: Event,
    /// Of its own: one thread may read while another one writes.
    comes: Event,
}

/// Which way the bytes go.
#[derive(Clone, Copy, PartialEq)]
pub enum Way {
    Both,
    /// Only to this side.
    In,
    /// Only from it.
    Out,
}

impl Pipe {
    /// `first`: there must be no pipe with this name yet, so that no other program stands in for
    /// this one. `count`: there can be so many ends at once.
    pub fn new(name: &str, way: Way, first: bool, count: u32) -> Result<Self> {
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
        let way = match way {
            Way::Both => PIPE_ACCESS_DUPLEX,
            Way::In => PIPE_ACCESS_INBOUND,
            Way::Out => PIPE_ACCESS_OUTBOUND,
        };
        let first = if first { FILE_FLAG_FIRST_PIPE_INSTANCE } else { 0 };
        // SAFETY: the name ends with a zero, and the rules live until the call returns.
        let handle = unsafe {
            owned(CreateNamedPipeW(
                name.as_ptr(),
                way | FILE_FLAG_OVERLAPPED | first,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                count,
                64 * 1024,
                64 * 1024,
                0,
                &raw const security,
            ))
        }?;
        Ok(Self { handle, ready: Event::new()?, comes: Event::new()? })
    }

    /// The other end, for a program that reads and writes at once. `file` was opened with
    /// `FILE_FLAG_OVERLAPPED`: an ordinary one lets a reader hold up the writer.
    pub fn of(file: File) -> Result<Self> {
        Ok(Self { handle: file.into(), ready: Event::new()?, comes: Event::new()? })
    }

    /// Starts something and waits for it. How many bytes went, or `None` if `longest` was over or
    /// `stop` was set first.
    fn run(
        &self,
        ready: &Event,
        longest: Option<Duration>,
        stop: &Event,
        start: impl FnOnce(*mut OVERLAPPED) -> i32,
    ) -> Result<Option<usize>> {
        let pipe = self.handle.as_raw_handle();
        let mut work = OVERLAPPED { hEvent: ready.0.as_raw_handle(), ..Default::default() };
        let work = &raw mut work;
        if start(work) == 0 {
            match Error::last_os_error() {
                e if e.raw_os_error() == Some(ERROR_IO_PENDING as i32) => {}
                e if e.raw_os_error() == Some(ERROR_PIPE_CONNECTED as i32) => return Ok(Some(0)),
                e => return Err(e),
            }
        }
        let millis = longest.map_or(INFINITE, |longest| longest.as_millis() as u32);
        // What is finished counts before what is to stop: nothing that was read is lost.
        let both = [ready.0.as_raw_handle(), stop.0.as_raw_handle()];
        // SAFETY: both handles are open as long as this call lasts.
        let which = unsafe { WaitForMultipleObjects(2, both.as_ptr(), 0, millis) };
        if which != WAIT_OBJECT_0 {
            // SAFETY: the work was started on this handle.
            unsafe { CancelIoEx(pipe, work) };
        }
        let mut went = 0;
        // SAFETY: this waits until Windows no longer uses `work` and the buffer behind it, also
        // after it was cancelled. Only then does this function return.
        let done = checked(unsafe { GetOverlappedResult(pipe, work, &raw mut went, 1) });
        match done {
            Ok(()) => Ok(Some(went as usize)),
            Err(e) if which == WAIT_OBJECT_0 => Err(e),
            Err(_) => Ok(None),
        }
    }

    /// Until a program comes. False when `stop` was set.
    pub fn wait(&self, stop: &Event) -> Result<bool> {
        let pipe = self.handle.as_raw_handle();
        // SAFETY: `work` lives until `run` returns.
        Ok(self
            .run(&self.ready, None, stop, |work| unsafe { ConnectNamedPipe(pipe, work) })?
            .is_some())
    }

    /// `Some(0)` at the end: the other side has closed.
    pub fn read(
        &self,
        buffer: &mut [u8],
        longest: Option<Duration>,
        stop: &Event,
    ) -> Result<Option<usize>> {
        let pipe = self.handle.as_raw_handle();
        let (start, length) = (buffer.as_mut_ptr(), buffer.len() as u32);
        // SAFETY: the buffer is as long as it is said to be and lives until `run` returns.
        let read = self.run(&self.comes, longest, stop, |work| unsafe {
            ReadFile(pipe, start, length, null_mut(), work)
        });
        match read {
            Err(e) if e.raw_os_error() == Some(ERROR_BROKEN_PIPE as i32) => Ok(Some(0)),
            other => other,
        }
    }

    /// All of it. False when `stop` was set first.
    pub fn write(&self, bytes: &[u8], stop: &Event) -> Result<bool> {
        self.write_until(bytes, None, stop)
    }

    /// The same, and false also when it was not read by then. A part of it may have gone.
    pub fn write_until(
        &self,
        mut bytes: &[u8],
        until: Option<Instant>,
        stop: &Event,
    ) -> Result<bool> {
        let pipe = self.handle.as_raw_handle();
        while !bytes.is_empty() {
            let longest = until.map(|until| until.saturating_duration_since(Instant::now()));
            // SAFETY: as for reading.
            let went = self.run(&self.ready, longest, stop, |work| unsafe {
                WriteFile(pipe, bytes.as_ptr(), bytes.len() as u32, null_mut(), work)
            })?;
            let Some(went) = went else { return Ok(false) };
            bytes = &bytes[went..];
        }
        Ok(true)
    }

    /// Whether somebody still holds the other end.
    pub fn has_somebody(&self) -> bool {
        let nothing = null_mut();
        // SAFETY: nothing is read; the call only says how the pipe is.
        unsafe {
            PeekNamedPipe(self.handle.as_raw_handle(), null_mut(), 0, nothing, nothing, nothing)
                != 0
        }
    }

    /// Lets the program go. What it has not read yet is lost to it.
    pub fn leave(&self) {
        // SAFETY: the handle is open as long as `self` is.
        unsafe { DisconnectNamedPipe(self.handle.as_raw_handle()) };
    }

    /// The process that opened the other end. It is held, so its number is not given to another.
    /// `came`: when it was here at the latest. A later one has only got the number.
    pub fn who(&self, came: u64) -> Result<Process> {
        let mut number = 0;
        // SAFETY: `number` is written to.
        checked(unsafe {
            GetNamedPipeClientProcessId(self.handle.as_raw_handle(), &raw mut number)
        })?;
        let process = Process::open(number)?;
        if process.is_running() && process.began()? <= came {
            Ok(process)
        } else {
            Err(Error::other("the process has ended"))
        }
    }
}

/// A process that is held open.
pub struct Process(OwnedHandle);

impl Process {
    pub fn open(number: u32) -> Result<Self> {
        let rights = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE;
        // SAFETY: the handle is new, or null.
        unsafe { owned(OpenProcess(rights, 0, number)) }.map(Self)
    }

    pub fn handle(&self) -> &OwnedHandle {
        &self.0
    }

    pub fn number(&self) -> u32 {
        // SAFETY: the handle is open as long as `self` is.
        unsafe { GetProcessId(self.0.as_raw_handle()) }
    }

    pub fn is_running(&self) -> bool {
        !self.ends_within(Duration::ZERO)
    }

    pub fn ends_within(&self, longest: Duration) -> bool {
        // SAFETY: the handle is open as long as `self` is.
        let answer =
            unsafe { WaitForSingleObject(self.0.as_raw_handle(), longest.as_millis() as u32) };
        answer == WAIT_OBJECT_0
    }

    /// Of a process that has ended.
    pub fn code(&self) -> i32 {
        let mut code = 0;
        // SAFETY: `code` is written to.
        unsafe { GetExitCodeProcess(self.0.as_raw_handle(), &raw mut code) };
        code as i32
    }

    /// In the time of Windows, in tenths of a microsecond.
    fn began(&self) -> Result<u64> {
        let mut times = [FILETIME::default(); 4];
        let [began, ended, kernel, own] = &mut times;
        // SAFETY: all four are written to.
        checked(unsafe { GetProcessTimes(self.0.as_raw_handle(), began, ended, kernel, own) })?;
        Ok(u64::from(times[0].dwHighDateTime) << 32 | u64::from(times[0].dwLowDateTime))
    }

    /// The file it was started from.
    pub fn file(&self) -> Result<PathBuf> {
        let mut text = vec![0; 32 * 1024];
        let mut length = text.len() as u32;
        // SAFETY: the buffer is as long as it is said to be.
        checked(unsafe {
            QueryFullProcessImageNameW(
                self.0.as_raw_handle(),
                0,
                text.as_mut_ptr(),
                &raw mut length,
            )
        })?;
        Ok(OsString::from_wide(&text[..length as usize]).into())
    }
}

/// Which file on which disk it is, by whatever name it was opened.
pub fn identity(file: &File) -> Result<(u32, u64)> {
    let mut about = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the file is open and the structure is of the kind that the call writes.
    checked(unsafe { GetFileInformationByHandle(file.as_raw_handle(), &raw mut about) })?;
    let number = u64::from(about.nFileIndexHigh) << 32 | u64::from(about.nFileIndexLow);
    Ok((about.dwVolumeSerialNumber, number))
}

/// Where an open file lies, without links and short names, and how many names it has on its disk.
pub fn place(file: &File) -> Result<(PathBuf, u32)> {
    let mut about = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the file is open and the structure is of the kind that the call writes.
    checked(unsafe { GetFileInformationByHandle(file.as_raw_handle(), &raw mut about) })?;
    let mut text = vec![0; 32 * 1024];
    // SAFETY: the buffer is as long as it is said to be.
    let length = unsafe {
        GetFinalPathNameByHandleW(file.as_raw_handle(), text.as_mut_ptr(), text.len() as u32, 0)
    } as usize;
    // A longer one would be the length that is needed.
    match text.get(..length) {
        Some(path) if length > 0 => Ok((OsString::from_wide(path).into(), about.nNumberOfLinks)),
        _ => Err(Error::last_os_error()),
    }
}

/// From now on the user can read what is in this folder, start it and remove it, and nobody can write in it. As
/// its owner the user can open it again; no program does that by mistake.
pub fn close_to_writing(folder: &Path) -> Result<()> {
    // Protected: nothing of the folder above holds here. What is in it takes the same rule.
    let rule = wide(format!("D:P(A;OICI;FRFXSD;;;{})", user()?));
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
    let (mut there, mut by_itself, mut rules) = (0, 0, null_mut());
    // SAFETY: the descriptor is the one that Windows has just made, and lives until the end of this function.
    checked(unsafe {
        GetSecurityDescriptorDacl(descriptor, &raw mut there, &raw mut rules, &raw mut by_itself)
    })?;
    if there == 0 || rules.is_null() {
        return Err(Error::other("there are no rules for the folder"));
    }
    let name = wide(folder);
    let what = DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION;
    // SAFETY: the name ends with a zero, and the rules belong to the descriptor, which is still there.
    let code = unsafe {
        SetNamedSecurityInfoW(
            name.as_ptr(),
            SE_FILE_OBJECT,
            what,
            null_mut(),
            null_mut(),
            rules,
            null_mut(),
        )
    };
    if code == 0 { Ok(()) } else { Err(Error::from_raw_os_error(code as i32)) }
}

/// From 1601, where Windows begins to count, to 1970.
const BEFORE: u64 = 11_644_473_600 * 10_000_000;

/// When a file was written, and when anything of it was changed, its name and its times included.
#[derive(Debug, PartialEq, Eq)]
pub struct Times {
    written: i64,
    changed: i64,
}

impl Times {
    /// The later of the two.
    pub fn latest(&self) -> Option<SystemTime> {
        let since = u64::try_from(self.written.max(self.changed)).ok()?.checked_sub(BEFORE)?;
        UNIX_EPOCH.checked_add(Duration::from_micros(since / 10))
    }
}

pub fn times(file: &File) -> Result<Times> {
    let mut about = FILE_BASIC_INFO::default();
    // SAFETY: the file is open and the structure as long as it is said to be.
    checked(unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FileBasicInfo,
            (&raw mut about).cast(),
            size_of::<FILE_BASIC_INFO>() as u32,
        )
    })?;
    Ok(Times { written: about.LastWriteTime, changed: about.ChangeTime })
}

/// Now, as `Process::began` counts.
pub fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    BEFORE + since.unwrap_or_default().as_nanos() as u64 / 100
}

/// The files of the programs between `asker` and `first`, the nearest to `first` in front, both
/// left out. `None` when one of them has ended: then nobody can say how the asker came to be.
pub fn between(asker: &Process, first: &Process) -> Result<Option<Vec<PathBuf>>> {
    let parents = parents()?;
    let parent = |number: u32| parents.iter().find(|(own, _)| *own == number).map(|(_, p)| *p);
    let (goal, mut number, mut began) = (first.number(), asker.number(), asker.began()?);
    let mut files = Vec::new();
    // Windows itself has no such long line of programs.
    for _ in 0..64 {
        let Some(next) = parent(number) else { return Ok(None) };
        let Ok(process) = Process::open(next) else { return Ok(None) };
        // A parent is older than its child. A younger one has only got its number.
        if !process.is_running() || process.began()? > began {
            return Ok(None);
        }
        if next == goal {
            files.reverse();
            return Ok(Some(files));
        }
        files.push(process.file()?);
        (number, began) = (next, process.began()?);
    }
    Ok(None)
}

/// Each process that runs, and the number of the one that started it.
fn parents() -> Result<Vec<(u32, u32)>> {
    // SAFETY: the handle is new, or the invalid one.
    let list = unsafe { owned(CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)) }?;
    let mut all = Vec::new();
    let mut one =
        PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    // SAFETY: the structure says its own size, and the list is open.
    let mut more = unsafe { Process32FirstW(list.as_raw_handle(), &raw mut one) };
    while more != 0 {
        all.push((one.th32ProcessID, one.th32ParentProcessID));
        // SAFETY: as above.
        more = unsafe { Process32NextW(list.as_raw_handle(), &raw mut one) };
    }
    Ok(all)
}

/// The names of the Windows services by which this process runs: its own, or of the program that started it, as `n8n`
/// is started by the one that made a service of it. `None`: no service, or it cannot be said for sure.
///
/// Windows starts a service, and only an administrator adds one, so no command of a session stands behind it. That it
/// cannot be opened says nothing: a program can shut itself off from others. Its place in the session of the services
/// it cannot change.
pub fn service_of(process: u32) -> Result<Option<String>> {
    let running = running()?;
    let is_there = |number: u32| running.iter().any(|one| one.process == number && one.apart);
    // 0 and 4 are Windows itself. On 4 stands all that listens through `http.sys`, also for a program of the user.
    if process <= 4 || !is_there(process) {
        return Ok(None);
    }
    let (services, parents) = (services()?, parents()?);
    let of = |number: u32| -> Vec<&str> {
        services.iter().filter(|(_, own)| *own == number).map(|(name, _)| name.as_str()).collect()
    };
    let mut names = of(process);
    let mut number = process;
    for _ in 0..8 {
        if !names.is_empty() {
            break;
        }
        let Some(next) = parents.iter().find(|(own, _)| *own == number).map(|(_, parent)| *parent)
        else {
            return Ok(None);
        };
        // These start what a user tells them: a task by its hour, a call by WMI, a login from afar.
        let by_word = running.iter().find(|one| one.process == next).is_none_or(|one| {
            ["svchost.exe", "sshd.exe", "wmiprvse.exe"].contains(&one.name.to_lowercase().as_str())
        });
        if next <= 4 || !is_there(next) || by_word {
            return Ok(None);
        }
        (number, names) = (next, of(next));
    }
    names.sort_unstable();
    Ok((!names.is_empty()).then(|| names.join(", ")))
}

struct Running {
    process: u32,
    name: String,
    /// In the session of the services, where no user is logged in.
    apart: bool,
}

/// All processes, also those that cannot be opened.
fn running() -> Result<Vec<Running>> {
    let (mut all, mut count) = (null_mut::<WTS_PROCESS_INFOW>(), 0);
    // SAFETY: null is this computer, and both places are written to.
    checked(unsafe { WTSEnumerateProcessesW(null_mut(), 0, 1, &raw mut all, &raw mut count) })?;
    // SAFETY: Windows gave so many of them, each with a name that ends with a zero. They are copied before the
    // memory goes back.
    unsafe {
        let rows = std::slice::from_raw_parts(all, count as usize);
        let one = |row: &WTS_PROCESS_INFOW| Running {
            process: row.ProcessId,
            name: text_at(row.pProcessName),
            apart: row.SessionId == 0,
        };
        let rows = rows.iter().map(one).collect();
        WTSFreeMemory(all.cast());
        Ok(rows)
    }
}

/// The name of each service that runs, and its process.
fn services() -> Result<Vec<(String, u32)>> {
    // SAFETY: no names is this computer and its usual list. The rights are those that every user has.
    let list = unsafe {
        OpenSCManagerW(null(), null(), SC_MANAGER_CONNECT | SC_MANAGER_ENUMERATE_SERVICE)
    };
    if list.is_null() {
        return Err(Error::last_os_error());
    }
    let mut all = Err(Error::other("the list of the services grows"));
    let mut size = 256 * 1024_u32;
    for _ in 0..10 {
        // Of eight bytes, as the structures want it.
        let mut place = vec![0_u64; (size as usize).div_ceil(8)];
        let (mut more, mut count) = (0, 0);
        // SAFETY: the place is as long as `size` says, or longer; the rest is written to.
        let done = unsafe {
            EnumServicesStatusExW(
                list,
                SC_ENUM_PROCESS_INFO,
                SERVICE_WIN32,
                SERVICE_ACTIVE,
                place.as_mut_ptr().cast(),
                size,
                &raw mut more,
                &raw mut count,
                null_mut(),
                null(),
            )
        };
        if done != 0 {
            // SAFETY: at the beginning stand so many rows, and their names stand behind them in the same place.
            all = Ok(unsafe {
                let rows = place.as_ptr().cast::<ENUM_SERVICE_STATUS_PROCESSW>();
                std::slice::from_raw_parts(rows, count as usize)
                    .iter()
                    .map(|row| (text_at(row.lpServiceName), row.ServiceStatusProcess.dwProcessId))
                    .collect()
            });
            break;
        }
        let error = Error::last_os_error();
        // ERROR_MORE_DATA: so much is missing.
        if error.raw_os_error() != Some(234) {
            all = Err(error);
            break;
        }
        size += more + 4096;
    }
    // SAFETY: it was opened here and is not used any more.
    unsafe { CloseServiceHandle(list) };
    all
}

/// SAFETY: null, or a text that ends with a zero.
unsafe fn text_at(place: *const u16) -> String {
    if place.is_null() {
        return String::new();
    }
    // SAFETY: up to the zero all of it is the text.
    unsafe {
        let length = (0..).take_while(|at| *place.add(*at) != 0).count();
        String::from_utf16_lossy(std::slice::from_raw_parts(place, length))
    }
}

/// Who takes calls on a port, and on which address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Listener {
    /// One of the fourth version inside one of the sixth is given as that of the fourth.
    pub address: IpAddr,
    pub process: u32,
}

/// All that listen on this port now, whatever their address.
pub fn listeners(port: u16) -> Result<Vec<Listener>> {
    let is_it = |own: u32| u16::from_be(own as u16) == port;
    let fourth =
        tcp_table::<MIB_TCPROW_OWNER_PID>(2)?.into_iter().filter(|row| is_it(row.dwLocalPort));
    let sixth =
        tcp_table::<MIB_TCP6ROW_OWNER_PID>(23)?.into_iter().filter(|row| is_it(row.dwLocalPort));
    let fourth = fourth.map(|row| Listener {
        address: Ipv4Addr::from(row.dwLocalAddr.to_ne_bytes()).into(),
        process: row.dwOwningPid,
    });
    let sixth = sixth.map(|row| Listener {
        address: IpAddr::from(Ipv6Addr::from(row.ucLocalAddr)).to_canonical(),
        process: row.dwOwningPid,
    });
    Ok(fourth.chain(sixth).collect())
}

/// `family`: 2 for the fourth version and 23 for the sixth. `T` is the row that belongs to it.
fn tcp_table<T: Copy>(family: u32) -> Result<Vec<T>> {
    let mut size = 16 * 1024;
    // The table may grow between two calls.
    for _ in 0..10 {
        let mut place = vec![0_u32; (size as usize).div_ceil(4)];
        // SAFETY: the place is as long as `size` says, or longer, and is written to.
        let failed = unsafe {
            let (table, size) = (place.as_mut_ptr().cast(), &raw mut size);
            GetExtendedTcpTable(table, size, 0, family, TCP_TABLE_OWNER_PID_LISTENER, 0)
        };
        match failed {
            0 => {
                let (count, rows) = (place[0] as usize, &place[1..]);
                let count = count.min(size_of_val(rows) / size_of::<T>());
                // SAFETY: behind the count so many rows of this kind stand one after another, all numbers.
                let row = |n: usize| unsafe { rows.as_ptr().cast::<T>().add(n).read_unaligned() };
                return Ok((0..count).map(row).collect());
            }
            122 => {} // ERROR_INSUFFICIENT_BUFFER: `size` says how much it wants.
            code => return Err(Error::from_raw_os_error(code as i32)),
        }
    }
    Err(Error::other("the table of the connections grows"))
}

/// The command and everything it starts. When the last handle to it closes, even because this
/// process crashed, Windows ends all of it.
pub struct Job(OwnedHandle);

impl Job {
    pub fn new() -> Result<Self> {
        // SAFETY: no name and no rules. Zero is a valid value for the plain structure, and the
        // size is its own.
        unsafe {
            let job = Self(owned(CreateJobObjectW(null(), null()))?);
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            checked(SetInformationJobObject(
                job.0.as_raw_handle(),
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            ))?;
            Ok(job)
        }
    }

    /// Whether this process is in it. When Windows gives no answer: no.
    pub fn holds(&self, process: BorrowedHandle<'_>) -> bool {
        let mut is = 0;
        // SAFETY: both handles are open, and `is` is written to.
        let asked =
            unsafe { IsProcessInJob(process.as_raw_handle(), self.0.as_raw_handle(), &raw mut is) };
        asked != 0 && is != 0
    }

    pub fn end(&self) {
        // SAFETY: the handle is open as long as `self` is. It can only fail for a group that has
        // nothing left to end.
        unsafe { TerminateJobObject(self.0.as_raw_handle(), 1) };
    }
}

/// What a group takes of the computer.
impl Job {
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

pub struct Started {
    pub job: Arc<Job>,
    pub process: Process,
    pub output: Pipe,
    pub errors: Pipe,
    /// Only when it was wanted. Letting it go is the end of the input.
    pub input: Option<Pipe>,
}

/// Starts a program in this job, with no window and only these variables. Its input is empty, or
/// comes from here when `input` is set.
/// `line`: the whole command line. Nothing was started when this fails.
pub fn start(
    job: Arc<Job>,
    program: &Path,
    line: &OsStr,
    folder: &Path,
    variables: &Wiped<u16>,
    input: bool,
) -> Result<Started> {
    let (program, folder, mut line) = (wide(program), wide(folder), wide(line));
    let (input, reads_input) = if input {
        let (input, reads) = one_way(Way::Out)?;
        (Some(input), reads)
    } else {
        (None, OpenOptions::new().read(true).open("NUL")?)
    };
    let (output, writes_output) = one_way(Way::In)?;
    let (errors, writes_errors) = one_way(Way::In)?;
    let ends = [&reads_input, &writes_output, &writes_errors].map(|file| file.as_raw_handle());
    for end in ends {
        // SAFETY: the three are open. The list below keeps all others out of the new process.
        checked(unsafe { SetHandleInformation(end, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) })?;
    }
    let jobs = [job.0.as_raw_handle()];
    let mut extras = Extras::new(&jobs, &ends)?;
    // SAFETY: zero is a valid value for both plain structures.
    let (mut info, mut new): (STARTUPINFOEXW, PROCESS_INFORMATION) =
        unsafe { (zeroed(), zeroed()) };
    info.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
    info.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    [info.StartupInfo.hStdInput, info.StartupInfo.hStdOutput, info.StartupInfo.hStdError] = ends;
    info.lpAttributeList = extras.pointer();
    // SAFETY: all texts end with a zero, the block with two; everything the structures point to
    // lives until after the call.
    checked(unsafe {
        CreateProcessW(
            program.as_ptr(),
            line.as_mut_ptr(),
            null(),
            null(),
            1,
            EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT | CREATE_NO_WINDOW,
            variables.0.as_ptr().cast(),
            folder.as_ptr(),
            &info.StartupInfo,
            &mut new,
        )
    })?;
    // SAFETY: both handles are new and ours. The thread is not needed.
    let process = unsafe {
        drop(OwnedHandle::from_raw_handle(new.hThread));
        Process(OwnedHandle::from_raw_handle(new.hProcess))
    };
    Ok(Started { job, process, output, errors, input })
}

/// A pipe for what a command prints or reads: this end can be stopped, the other is an ordinary one.
fn one_way(way: Way) -> Result<(Pipe, File)> {
    let name = format!(r"\\.\pipe\project-desk-output-{}", random_word()?);
    let ours = Pipe::new(&name, way, true, 1)?;
    let other = OpenOptions::new().read(way == Way::Out).write(way == Way::In).open(name)?;
    Ok((ours, other))
}

/// The two extra things a new process gets: its job, and which handles go to it.
struct Extras {
    list: Vec<usize>,
}

impl Extras {
    /// Both must live until the process is started: Windows keeps the pointers.
    fn new(jobs: &[HANDLE; 1], handles: &[HANDLE; 3]) -> Result<Self> {
        let mut bytes = 0;
        // SAFETY: the first call only asks for the size; the list is then that big, and aligned as
        // pointers are.
        unsafe {
            InitializeProcThreadAttributeList(null_mut(), 2, 0, &mut bytes);
            let mut list = vec![0usize; bytes.div_ceil(size_of::<usize>())];
            checked(InitializeProcThreadAttributeList(list.as_mut_ptr().cast(), 2, 0, &mut bytes))?;
            let mut extras = Self { list };
            extras.add(PROC_THREAD_ATTRIBUTE_JOB_LIST, jobs)?;
            extras.add(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, handles)?;
            Ok(extras)
        }
    }

    fn pointer(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.list.as_mut_ptr().cast()
    }

    /// SAFETY: `handles` must stay where they are until the process is started.
    unsafe fn add(&mut self, what: u32, handles: &[HANDLE]) -> Result<()> {
        // SAFETY: the list is initialised, and the caller answers for `handles`.
        checked(unsafe {
            UpdateProcThreadAttribute(
                self.pointer(),
                0,
                what as usize,
                handles.as_ptr().cast(),
                size_of_val(handles),
                null_mut(),
                null_mut(),
            )
        })
    }
}

impl Drop for Extras {
    fn drop(&mut self) {
        // SAFETY: only an initialised list is ever made into `Extras`.
        unsafe { DeleteProcThreadAttributeList(self.pointer()) }
    }
}
