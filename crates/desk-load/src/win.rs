//! The questions to Windows. All `unsafe` code of the library is here. Nothing is changed by them.

use std::ffi::OsString;
use std::io::{Error, Result};
use std::mem::{offset_of, size_of, zeroed};
use std::os::windows::ffi::OsStringExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::PathBuf;
use windows_sys::Wdk::System::SystemInformation::{
    NtQuerySystemInformation, SystemProcessInformation,
};
use windows_sys::Win32::Foundation::{FILETIME, STATUS_INFO_LENGTH_MISMATCH};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::{
    GetSystemTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::System::WindowsProgramming::SYSTEM_PROCESS_INFORMATION;

/// One process, as it stands at the moment of the question. Times are in 100 nanoseconds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Process {
    pub id: u32,
    /// The number of the one that started it. It may have ended, and its number may be another's.
    pub parent: u32,
    /// Only the name of the file, such as `node.exe`.
    pub name: String,
    pub began: u64,
    /// What only this process holds in RAM now, in bytes: shared memory is not in it.
    pub memory: u64,
    /// What it has asked Windows for and nobody else can use, whether it is in RAM now or not.
    pub asked: u64,
    /// The processor time that it has had so far.
    pub used: u64,
}

/// The first of the 48 bytes that windows-sys gives no names, as in Windows 10 and 11. They are not
/// in the documentation: the test `the_numbers_are_those_that_windows_documents` holds them to what
/// `GetProcessMemoryInfo` and `GetProcessTimes` answer.
#[repr(C)]
#[derive(Clone, Copy)]
struct Unnamed {
    private_working_set: u64,
    _hard_faults: u32,
    _most_threads: u32,
    _cycles: u64,
    began: u64,
    user: u64,
    kernel: u64,
}

const _: () = assert!(size_of::<Unnamed>() == 48);

/// All processes of the computer in one question.
pub fn processes() -> Result<Vec<Process>> {
    // Whole 8 bytes, as the structure wants. There is room for some hundreds; it grows by itself.
    let mut answer = vec![0u64; 64 * 1024];
    loop {
        let mut wanted = 0;
        let size = size_of_val(&answer[..]) as u32;
        // SAFETY: the buffer is as large as it is said to be.
        let status = unsafe {
            NtQuerySystemInformation(
                SystemProcessInformation,
                answer.as_mut_ptr().cast(),
                size,
                &mut wanted,
            )
        };
        if status == STATUS_INFO_LENGTH_MISMATCH && size < 256 * 1024 * 1024 {
            // More may start before the next question.
            let wanted = wanted.max(size) as usize + 64 * 1024;
            answer = vec![0; wanted.div_ceil(8)];
            continue;
        }
        if status < 0 {
            return Err(Error::other(format!("NtQuerySystemInformation: {status:#x}")));
        }
        return Ok(read(&answer));
    }
}

fn read(answer: &[u64]) -> Vec<Process> {
    let mut all = Vec::new();
    let mut at = 0;
    while at + size_of::<SYSTEM_PROCESS_INFORMATION>() <= size_of_val(answer) {
        // SAFETY: Windows wrote whole entries, each at the distance that the one before it says;
        // the one here is inside the buffer. The name stands in the same buffer.
        let (entry, unnamed, name) = unsafe {
            let entry = answer.as_ptr().byte_add(at).cast::<SYSTEM_PROCESS_INFORMATION>();
            let unnamed = entry.byte_add(offset_of!(SYSTEM_PROCESS_INFORMATION, Reserved1));
            let entry = &*entry;
            let letters = match entry.ImageName.Buffer.is_null() {
                true => &[],
                false => std::slice::from_raw_parts(
                    entry.ImageName.Buffer,
                    usize::from(entry.ImageName.Length / 2),
                ),
            };
            (entry, unnamed.cast::<Unnamed>().read_unaligned(), String::from_utf16_lossy(letters))
        };
        all.push(Process {
            id: entry.UniqueProcessId as usize as u32,
            parent: entry.Reserved2 as usize as u32,
            name,
            began: unnamed.began,
            memory: unnamed.private_working_set,
            asked: entry.PrivatePageCount as u64,
            used: unnamed.user + unnamed.kernel,
        });
        match entry.NextEntryOffset {
            0 => break,
            next => at += next as usize,
        }
    }
    all
}

/// The whole computer, with every other program in it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Computer {
    pub memory: u64,
    pub whole: u64,
    /// The time of all processors together since Windows started, and how much of it they worked.
    pub all: u64,
    pub used: u64,
}

pub fn computer() -> Result<Computer> {
    let number = |t: FILETIME| u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime);
    // SAFETY: zero is a valid value for the plain structures, and the first says its own size.
    unsafe {
        let mut memory: MEMORYSTATUSEX = zeroed();
        memory.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        let [mut idle, mut kernel, mut user]: [FILETIME; 3] = zeroed();
        if GlobalMemoryStatusEx(&mut memory) == 0
            || GetSystemTimes(&mut idle, &mut kernel, &mut user) == 0
        {
            return Err(Error::last_os_error());
        }
        // Documented: the time of the kernel has the idle time in it.
        let all = number(kernel) + number(user);
        Ok(Computer {
            memory: memory.ullTotalPhys - memory.ullAvailPhys,
            whole: memory.ullTotalPhys,
            all,
            used: all.saturating_sub(number(idle)),
        })
    }
}

/// The file of a program. `None` when it has ended or Windows does not say.
pub fn file(id: u32) -> Option<PathBuf> {
    // SAFETY: the handle is new and ours; the length is that of the buffer, and becomes that of
    // the name.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id);
        if process.is_null() {
            return None;
        }
        let process = OwnedHandle::from_raw_handle(process);
        let mut name = vec![0u16; 32 * 1024];
        let mut length = name.len() as u32;
        let asked =
            QueryFullProcessImageNameW(process.as_raw_handle(), 0, name.as_mut_ptr(), &mut length);
        (asked != 0).then(|| OsString::from_wide(&name[..length as usize]).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX2,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

    /// The private memory in RAM, the start and the processor time of this process, by the calls
    /// that Windows documents.
    fn documented() -> (u64, u64, u64) {
        let number = |t: FILETIME| u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime);
        // SAFETY: zero is a valid value for the plain structures; the size is given with it.
        unsafe {
            let mut memory: PROCESS_MEMORY_COUNTERS_EX2 = zeroed();
            memory.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32;
            let me = GetCurrentProcess();
            assert_ne!(GetProcessMemoryInfo(me, (&raw mut memory).cast(), memory.cb), 0);
            let [mut began, mut ended, mut kernel, mut user]: [FILETIME; 4] = zeroed();
            assert_ne!(GetProcessTimes(me, &mut began, &mut ended, &mut kernel, &mut user), 0);
            (memory.PrivateWorkingSetSize as u64, number(began), number(kernel) + number(user))
        }
    }

    #[test]
    fn the_numbers_are_those_that_windows_documents() {
        let held = std::hint::black_box(vec![7u8; 200 << 20]);
        let begun = std::time::Instant::now();
        while begun.elapsed().as_millis() < 300 {
            std::hint::black_box(held.iter().map(|b| u64::from(*b)).sum::<u64>());
        }
        let me = |all: Vec<Process>| all.into_iter().find(|p| p.id == std::process::id()).unwrap();
        let (memory, began, used) = documented();
        let here = me(processes().unwrap());
        println!("{here:?}, documented {memory} bytes, {used} of the processor");
        assert_eq!(here.began, began);
        assert!(here.memory.abs_diff(memory) < 8 << 20 && here.memory > 200 << 20);
        assert!(here.asked >= here.memory);
        // A quarter of a second, in 100 nanoseconds.
        assert!(used > 1_000_000 && here.used.abs_diff(used) < 2_500_000);
        drop(held);
        assert!(me(processes().unwrap()).memory < 100 << 20);
    }

    #[test]
    fn the_file_and_the_name_are_of_this_program() {
        let own = std::env::current_exe().unwrap();
        assert_eq!(file(std::process::id()).unwrap().file_name(), own.file_name());
        let all = processes().unwrap();
        let here = all.iter().find(|p| p.id == std::process::id()).unwrap();
        assert_eq!(Some(here.name.as_ref()), own.file_name());
        assert_eq!(file(0), None);
    }

    #[test]
    fn the_computer_has_more_memory_than_is_in_use() {
        let now = computer().unwrap();
        assert!(0 < now.memory && now.memory < now.whole && now.used < now.all, "{now:?}");
    }

    /// `cargo test --release --lib -- --ignored --nocapture`: it depends on the computer.
    #[test]
    #[ignore = "a measure"]
    fn how_long_one_question_takes() {
        let mut times: Vec<_> = (0..60)
            .map(|_| {
                let begun = std::time::Instant::now();
                let count = processes().unwrap().len();
                (begun.elapsed(), count)
            })
            .collect();
        times.sort();
        println!("all processes in one question: middle {:?}, longest {:?}", times[30], times[59]);
    }
}
