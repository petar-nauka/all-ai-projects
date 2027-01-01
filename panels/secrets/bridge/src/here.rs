//! Which clipboard a window may have. All desktops of one person share one clipboard, so a window
//! that nobody sees, which is a window of a trial, must never get the one of Windows.

use desk_secrets::{Clipboard, Hidden, SecretError, WindowsClipboard};
use std::fs;
use std::path::PathBuf;
use windows_sys::Win32::Foundation::GetLastError;
use windows_sys::Win32::System::StationsAndDesktops::{
    GetThreadDesktop, GetUserObjectInformationW, UOI_NAME,
};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;

/// The desktop that a person sees. It is so named in every session of Windows.
pub(crate) const SEEN: &str = "Default";

/// The clipboard for the desktop on which the window is. No variable, argument or setting
/// chooses it: a program that a person started is on the desktop that is seen and has the
/// clipboard of Windows; one that `desk-quiet` started is not, and has none.
#[derive(Debug)]
pub enum ClipboardHere {
    Windows(WindowsClipboard),
    /// Nothing is copied. The file says `empty`, or `holds` and the mark of the text.
    Unseen {
        told: PathBuf,
        mark: Option<u64>,
    },
    /// Windows did not say which desktop it is. Then nothing is copied, and the page says so.
    Unknown(u32),
}

impl ClipboardHere {
    /// For the thread that calls it. `told` is the file of a window that nobody sees; for any
    /// other it is not made.
    pub fn new(told: PathBuf) -> Self {
        match desktop() {
            Ok(name) => Self::on(&name, told),
            Err(code) => Self::Unknown(code),
        }
    }

    fn on(desktop: &str, told: PathBuf) -> Self {
        if desktop.eq_ignore_ascii_case(SEEN) {
            Self::Windows(WindowsClipboard)
        } else {
            Self::Unseen { told, mark: None }
        }
    }
}

impl Clipboard for ClipboardHere {
    fn put(&mut self, value: &Hidden) -> Result<(), SecretError> {
        match self {
            Self::Windows(place) => place.put(value),
            Self::Unseen { told, mark } => {
                let new = mark_of(value.expose());
                fs::write(told, format!("holds {new:016x}")).map_err(SecretError::Disk)?;
                *mark = Some(new);
                Ok(())
            }
            Self::Unknown(code) => Err(SecretError::Windows(*code)),
        }
    }

    fn clear(&mut self, value: &Hidden) -> Result<(), SecretError> {
        match self {
            Self::Windows(place) => place.clear(value),
            Self::Unseen { told, mark } => {
                if *mark == Some(mark_of(value.expose())) {
                    fs::write(told, "empty").map_err(SecretError::Disk)?;
                    *mark = None;
                }
                Ok(())
            }
            Self::Unknown(code) => Err(SecretError::Windows(*code)),
        }
    }
}

/// FNV-1a: a trial computes the same for its made-up value and finds no value in the file.
pub(crate) fn mark_of(text: &str) -> u64 {
    let step = |mark: u64, byte: u8| (mark ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
    text.bytes().fold(0xcbf2_9ce4_8422_2325, step)
}

/// The name of the desktop of this thread.
pub(crate) fn desktop() -> Result<String, u32> {
    let mut name = [0u16; 256];
    let mut needed = 0;
    // SAFETY: the desktop of this thread lives as long as the thread, and Windows writes no more
    // than the size that it is given.
    let told = unsafe {
        let desktop = GetThreadDesktop(GetCurrentThreadId());
        let size = size_of_val(&name) as u32;
        !desktop.is_null()
            && GetUserObjectInformationW(
                desktop,
                UOI_NAME,
                name.as_mut_ptr().cast(),
                size,
                &mut needed,
            ) != 0
    };
    if !told {
        // SAFETY: it only reads what the last call of this thread left.
        return Err(unsafe { GetLastError() });
    }
    let end = name.iter().position(|unit| *unit == 0).unwrap_or(name.len());
    Ok(String::from_utf16_lossy(&name[..end]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr::null_mut;
    use windows_sys::Win32::Foundation::GENERIC_ALL;
    use windows_sys::Win32::System::StationsAndDesktops::{
        CloseDesktop, CreateDesktopW, SetThreadDesktop,
    };

    #[test]
    fn only_the_desktop_that_is_seen_has_the_clipboard_of_windows() {
        for name in ["Default", "default"] {
            let here = ClipboardHere::on(name, "told.txt".into());
            assert!(matches!(here, ClipboardHere::Windows(_)), "{name}");
        }
        for name in ["desk-quiet-1-2", "Winlogon", "Default 2", ""] {
            let here = ClipboardHere::on(name, "told.txt".into());
            assert!(matches!(here, ClipboardHere::Unseen { .. }), "{name}");
        }
    }

    /// On a real desktop that is not shown, as `desk-quiet` makes it.
    #[test]
    fn a_window_on_a_hidden_desktop_gets_no_clipboard() {
        let folder = tempfile::tempdir().unwrap();
        let told = folder.path().join("told.txt");
        let file = told.clone();
        let name = format!("desk-quiet-{}-here", std::process::id());
        std::thread::spawn(move || {
            let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
            // SAFETY: the name ends with zero, and this thread has no window.
            unsafe {
                let was = GetThreadDesktop(GetCurrentThreadId());
                let hidden = CreateDesktopW(
                    wide.as_ptr(),
                    null_mut(),
                    null_mut(),
                    0,
                    GENERIC_ALL,
                    null_mut(),
                );
                assert!(!hidden.is_null());
                assert_ne!(SetThreadDesktop(hidden), 0);
                assert_eq!(desktop().unwrap(), name);
                let mut here = ClipboardHere::new(file);
                assert!(matches!(here, ClipboardHere::Unseen { .. }));
                here.put(&Hidden::new("example-not-real".into())).unwrap();
                SetThreadDesktop(was);
                CloseDesktop(hidden);
            }
        })
        .join()
        .unwrap();
        let said = fs::read_to_string(told).unwrap();
        assert_eq!(said, format!("holds {:016x}", mark_of("example-not-real")));
    }

    #[test]
    fn the_file_says_that_something_is_held_and_never_what() {
        let folder = tempfile::tempdir().unwrap();
        let told = folder.path().join("told.txt");
        let said = || fs::read_to_string(&told).unwrap();
        let mut here = ClipboardHere::on("desk-quiet-1-2", told.clone());
        assert!(!told.exists());
        let [first, other] = ["example-not-real", "another"].map(|v| Hidden::new(v.into()));
        here.put(&first).unwrap();
        assert!(said().starts_with("holds ") && !said().contains("example"));
        here.clear(&other).unwrap();
        assert!(said().starts_with("holds "), "what is not ours stays");
        here.clear(&first).unwrap();
        assert_eq!(said(), "empty");
    }

    /// The known answers of FNV-1a, so that a script can count the same.
    #[test]
    fn the_mark_is_the_one_that_others_count() {
        assert_eq!(mark_of(""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(mark_of("a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(mark_of("foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn when_windows_does_not_say_nothing_is_copied() {
        let value = Hidden::new("example-not-real".into());
        let refused = ClipboardHere::Unknown(5).put(&value);
        assert!(matches!(refused, Err(SecretError::Windows(5))));
    }
}
