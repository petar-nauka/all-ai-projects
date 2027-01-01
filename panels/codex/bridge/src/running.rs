//! For the tests: whether one process runs, asked of Windows directly. `tasklist` goes through all
//! of them, and on a busy computer one call of it took 28 seconds.

use windows_sys::Win32::Foundation::{CloseHandle, WAIT_TIMEOUT};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
    QueryFullProcessImageNameW, WaitForSingleObject,
};

/// Whether the process with this number runs and is of this program: Windows gives a number again.
pub fn is_running(id: u32, program: &str) -> bool {
    // SAFETY: the handle is checked and closed once; the length is that of the buffer.
    unsafe {
        let process = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, 0, id);
        if process.is_null() {
            return false;
        }
        let runs = WaitForSingleObject(process, 0) == WAIT_TIMEOUT;
        let mut name = [0; 1024];
        let mut length = name.len() as u32;
        let named = QueryFullProcessImageNameW(process, 0, name.as_mut_ptr(), &mut length) != 0;
        CloseHandle(process);
        let name = String::from_utf16_lossy(&name[..if named { length as usize } else { 0 }]);
        // Of one that is just ending Windows gives no name any more.
        runs && (!named
            || name.rsplit('\\').next().is_some_and(|n| n.eq_ignore_ascii_case(program)))
    }
}
