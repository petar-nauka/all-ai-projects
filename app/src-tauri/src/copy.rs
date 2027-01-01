//! One copy of the program for one folder of data. A second start wakes the first copy and
//! ends. The first is known by an event of Windows named after the folder, so a trial with
//! data of its own does not meet the window of the user, and another build of the program
//! does. Windows removes the event with the process, also after a crash.

use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::ptr::null;
use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::{
    CreateEventW, INFINITE, SetEvent, WaitForSingleObject,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};

pub enum Copy {
    First(Call),
    /// Another one has the folder, and it has been called.
    Second,
    /// Windows did not say. The database still lets only one window work.
    Unknown,
}

/// Heard by the first copy when another one starts. A call that comes early waits.
pub struct Call(OwnedHandle);

impl Call {
    /// Waits for the next call. False when no more can come.
    pub fn wait(&self) -> bool {
        // SAFETY: the handle is ours and open.
        unsafe { WaitForSingleObject(self.0.as_raw_handle(), INFINITE) == WAIT_OBJECT_0 }
    }
}

/// The same for every spelling of upper and lower case, and in every build: so not a hash
/// of the standard library, which may change with the compiler. This one is FNV-1a.
fn name(data: &Path) -> String {
    let path = data.to_string_lossy().to_lowercase();
    let hash = path.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!(r"Local\ProjectDesk-{hash:016x}")
}

pub fn claim(data: &Path) -> Copy {
    let name: Vec<u16> = name(data).encode_utf16().chain([0]).collect();
    // SAFETY: the name ends with a zero and lives through the call. The handle is checked
    // and has no other owner.
    unsafe {
        let handle = CreateEventW(null(), 0, 0, name.as_ptr());
        let there = GetLastError() == ERROR_ALREADY_EXISTS;
        if handle.is_null() {
            return Copy::Unknown;
        }
        let call = Call(OwnedHandle::from_raw_handle(handle));
        if !there {
            return Copy::First(call);
        }
        // This process was started by the user, so Windows lets it give the front away.
        AllowSetForegroundWindow(ASFW_ANY);
        SetEvent(call.0.as_raw_handle());
        Copy::Second
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_copy_on_the_same_data_calls_the_first() {
        let here = tempfile::tempdir().unwrap();
        let (one, other) = (here.path().join("Данни"), here.path().join("други"));
        let Copy::First(call) = claim(&one) else {
            panic!("nobody else has it");
        };
        assert!(matches!(claim(&other), Copy::First(_)));
        let same = here.path().join("ДАННИ");
        assert!(matches!(claim(&same), Copy::Second));
        // It was called before it began to wait.
        assert!(call.wait());
        drop(call);
        assert!(matches!(claim(&one), Copy::First(_)));
    }

    #[test]
    fn the_name_is_the_same_in_every_build() {
        assert_eq!(
            name(Path::new(r"C:\x")),
            r"Local\ProjectDesk-7f89e591ebb8e85c"
        );
    }
}
