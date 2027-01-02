//! The calls into Windows. All `unsafe` code of the library is here.

use std::ffi::OsString;
use std::io::{Error, Result};
use std::mem::{size_of, zeroed};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::io::{AsRawHandle, BorrowedHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::{ChildExt, CommandExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::ptr::{null, null_mut};
use std::time::Duration;
use windows_sys::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND, HANDLE, INVALID_HANDLE_VALUE, LocalFree, WAIT_OBJECT_0,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1, SE_FILE_OBJECT,
    SetNamedSecurityInfoW,
};
use windows_sys::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};
use windows_sys::Win32::Security::{
    DACL_SECURITY_INFORMATION, GetSecurityDescriptorDacl, UNPROTECTED_DACL_SECURITY_INFORMATION,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_NOTIFY_CHANGE_DIR_NAME, FILE_NOTIFY_CHANGE_FILE_NAME, FindCloseChangeNotification,
    FindFirstChangeNotificationW, FindNextChangeNotification,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, IsProcessInJob, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_BASIC_PROCESS_ID_LIST,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectBasicAccountingInformation,
    JobObjectBasicProcessIdList, JobObjectExtendedLimitInformation, QueryInformationJobObject,
    SetInformationJobObject, TerminateJobObject,
};
use windows_sys::Win32::System::Registry::{
    HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY, RegCloseKey, RegOpenKeyExW,
};
use windows_sys::Win32::System::SystemInformation::GetSystemWindowsDirectoryW;
use windows_sys::Win32::System::Threading::{
    CREATE_NO_WINDOW, CREATE_SUSPENDED, GetCurrentThread, OpenProcess,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW, ResumeThread, SetThreadPriority,
    THREAD_PRIORITY_TIME_CRITICAL, WaitForSingleObject,
};

fn wide(text: &std::ffi::OsStr) -> Vec<u16> {
    text.encode_wide().chain([0]).collect()
}

/// The group of the program and everything it starts. When the last handle to it closes, even because
/// this process crashed, Windows ends the whole group.
pub struct Job(OwnedHandle);

impl Job {
    fn new() -> Result<Self> {
        // SAFETY: no name and no security attributes; the handle is new and ours. Zero is a valid
        // value for the plain structure, and the size is its own.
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
            match SetInformationJobObject(handle, JobObjectExtendedLimitInformation, limits, size) {
                0 => Err(Error::last_os_error()),
                _ => Ok(job),
            }
        }
    }

    /// Ends all that is in it, now.
    pub fn end(&self) {
        // SAFETY: the handle is open for as long as `self` lives. It can only fail for a group that
        // has nothing left to end.
        unsafe { TerminateJobObject(self.0.as_raw_handle(), 0xDE5C) };
    }

    /// The processes in it. `None` when Windows does not say, or when there are more than anybody starts.
    pub fn processes(&self) -> Option<Vec<u32>> {
        const HEAD: usize =
            std::mem::offset_of!(JOBOBJECT_BASIC_PROCESS_ID_LIST, ProcessIdList) / 8;
        let mut room = vec![0_usize; HEAD + 2048];
        // SAFETY: the room is as long as the size says and aligned as the structure is, which holds
        // two numbers of four bytes and then the list.
        let given = unsafe {
            let size = (room.len() * size_of::<usize>()) as u32;
            let (handle, what) = (self.0.as_raw_handle(), JobObjectBasicProcessIdList);
            QueryInformationJobObject(handle, what, room.as_mut_ptr().cast(), size, null_mut())
        };
        // The second number says how many are in the list.
        let count = room[0] >> 32;
        (given != 0).then(|| room[HEAD..].iter().take(count).map(|id| *id as u32).collect())
    }

    /// Whether this process is in it. When Windows gives no answer: no.
    pub fn holds(&self, process: BorrowedHandle<'_>) -> bool {
        let mut is = 0;
        // SAFETY: both handles are open, and the answer is written into a number that is ours.
        let given =
            unsafe { IsProcessInJob(process.as_raw_handle(), self.0.as_raw_handle(), &mut is) };
        given != 0 && is != 0
    }

    /// The processor time of all that was ever in it, also of what has ended.
    pub fn used(&self) -> Option<Duration> {
        // SAFETY: zero is a valid value for the plain structure, and the size is its own.
        unsafe {
            let mut now: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = zeroed();
            let size = size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32;
            let (handle, what) = (self.0.as_raw_handle(), JobObjectBasicAccountingInformation);
            let to = (&raw mut now).cast();
            let given = QueryInformationJobObject(handle, what, to, size, null_mut());
            // In 100 nanoseconds.
            let used = (now.TotalUserTime + now.TotalKernelTime) as u64;
            (given != 0).then(|| Duration::from_nanos(used * 100))
        }
    }
}

/// Starts the program inside a group of its own. It is made standing still and runs only when it is in
/// the group, so nothing that it starts can be outside.
pub fn start(command: &mut Command) -> Result<(Child, Job)> {
    let job = Job::new()?;
    let mut child = command.creation_flags(CREATE_SUSPENDED | CREATE_NO_WINDOW).spawn()?;
    // SAFETY: the three handles are open. The answer of the second is the count before it, or the
    // largest number when it failed.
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

/// The full path of the program that a process runs.
pub fn program_of(process: u32) -> Option<PathBuf> {
    // SAFETY: only numbers go in; the handle is new and ours. The room is as long as the size says.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process);
        if handle.is_null() {
            return None;
        }
        let handle = OwnedHandle::from_raw_handle(handle);
        let mut room = vec![0_u16; 32_768];
        let mut size = room.len() as u32;
        let to = room.as_mut_ptr();
        if QueryFullProcessImageNameW(handle.as_raw_handle(), 0, to, &raw mut size) == 0 {
            return None;
        }
        Some(OsString::from_wide(&room[..size as usize]).into())
    }
}

/// From now on nobody can put a file or a folder in this one, or write in what is there; also not
/// this program. Reading and removing stay as they were.
pub fn close_folder(folder: &Path) -> Result<()> {
    // Refused to everybody, here and below: to write or add a file (2) and to append or add a folder (4).
    let rule = wide("D:(D;OICI;0x6;;;WD)".as_ref());
    let folder = wide(folder.as_os_str());
    // SAFETY: both texts end with a zero. The descriptor is made by the first call, which says so,
    // is used while it is whole, and is freed once. The list of rules lies inside it.
    unsafe {
        let mut all = null_mut();
        let (from, to) = (rule.as_ptr(), &raw mut all);
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(
            from,
            SDDL_REVISION_1,
            to,
            null_mut(),
        ) == 0
        {
            return Err(Error::last_os_error());
        }
        let (mut there, mut list, mut by_default) = (0, null_mut(), 0);
        GetSecurityDescriptorDacl(all, &raw mut there, &raw mut list, &raw mut by_default);
        // What the folder above gives still comes down: the rule only stands before it.
        let what = DACL_SECURITY_INFORMATION | UNPROTECTED_DACL_SECURITY_INFORMATION;
        let none = null_mut();
        let answer = if there == 0 || list.is_null() {
            ERROR_FILE_NOT_FOUND
        } else {
            SetNamedSecurityInfoW(folder.as_ptr(), SE_FILE_OBJECT, what, none, none, list, null())
        };
        LocalFree(all);
        match answer {
            0 => Ok(()),
            code => Err(Error::from_raw_os_error(code as i32)),
        }
    }
}

/// In small letters and digits. `None` when Windows does not give it.
pub fn sha_256(all: &[u8]) -> Option<String> {
    let (mut sum, length) = ([0_u8; 32], u32::try_from(all.len()).ok()?);
    // SAFETY: the first is a fixed handle of Windows, with no key. Both rooms are as long as is said.
    let answer = unsafe {
        let (by, to) = (BCRYPT_SHA256_ALG_HANDLE, sum.as_mut_ptr());
        BCryptHash(by, null(), 0, all.as_ptr(), length, to, sum.len() as u32)
    };
    (answer == 0).then(|| sum.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// This thread goes before those of other programs, also on a busy computer. For one that only waits.
pub fn goes_first() {
    // SAFETY: the handle stands for the thread that calls, and is not closed. A failure costs only time.
    unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL) };
}

/// Tells as soon as something is made, renamed or removed in a folder.
pub struct Changes(HANDLE);

// SAFETY: it is a number that Windows takes from any thread.
unsafe impl Send for Changes {}

impl Changes {
    pub fn of(folder: &Path) -> Result<Self> {
        let folder = wide(folder.as_os_str());
        let what = FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_DIR_NAME;
        // SAFETY: the name ends with a zero; the handle is new and ours.
        let handle = unsafe { FindFirstChangeNotificationW(folder.as_ptr(), 0, what) };
        if handle == INVALID_HANDLE_VALUE { Err(Error::last_os_error()) } else { Ok(Self(handle)) }
    }

    /// Until a change, or at most so long.
    pub fn wait(&self, most: Duration) {
        // SAFETY: the handle is open as long as `self` lives. The second call makes it ready again.
        unsafe {
            if WaitForSingleObject(self.0, most.as_millis() as u32) == WAIT_OBJECT_0
                && FindNextChangeNotification(self.0) == 0
            {
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

impl Drop for Changes {
    fn drop(&mut self) {
        // SAFETY: it is open, and closed once.
        unsafe { FindCloseChangeNotification(self.0) };
    }
}

fn windows() -> PathBuf {
    let mut room = [0_u16; 260];
    // SAFETY: the room is as long as the size says.
    let length = unsafe { GetSystemWindowsDirectoryW(room.as_mut_ptr(), 260) } as usize;
    PathBuf::from(OsString::from_wide(room.get(..length).unwrap_or_default()))
}

/// `C:\ProgramData`. By its source 2.6.7 asks Windows for it in the same way and not the variable.
pub fn program_data() -> PathBuf {
    windows().ancestors().last().map(|root| root.join("ProgramData")).unwrap_or_default()
}

/// Windows PowerShell, which every Windows has at this place.
pub fn shell() -> PathBuf {
    windows().join(r"System32\WindowsPowerShell\v1.0\powershell.exe")
}

/// Where settings of an organisation would lie, which win over ours. The places are from the source of
/// 2.6.7. What Windows does not say counts as there.
pub fn managed(program_data: &[PathBuf]) -> Option<&'static str> {
    let is_free = |folder: &PathBuf| {
        folder.is_absolute() && matches!(folder.join("opencode").try_exists(), Ok(false))
    };
    if !program_data.iter().all(is_free) {
        return Some(r"ProgramData\opencode");
    }
    let name = wide(r"SOFTWARE\Policies\opencode".as_ref());
    let mut key = null_mut();
    // SAFETY: the name ends with a zero; a key that was opened is closed once.
    let answer = unsafe {
        let how = KEY_READ | KEY_WOW64_64KEY;
        let answer = RegOpenKeyExW(HKEY_LOCAL_MACHINE, name.as_ptr(), 0, how, &raw mut key);
        if answer == 0 {
            RegCloseKey(key);
        }
        answer
    };
    (answer != ERROR_FILE_NOT_FOUND).then_some(r"HKLM\SOFTWARE\Policies\opencode")
}
