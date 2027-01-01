use crate::error::refused;
use crate::hidden::wipe;
use crate::{Clipboard, Hidden, SecretError};
use std::ptr::null_mut;
use std::thread::sleep;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{GlobalFree, HWND};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, RegisterClipboardFormatW,
    SetClipboardData,
};
use windows_sys::Win32::System::Memory::{
    GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, HWND_MESSAGE};
use windows_sys::core::{PCWSTR, w};

/// `CF_UNICODETEXT`, here and not from `Win32_System_Ole`, which brings much for one number.
const TEXT: u32 = 13;

/// What Windows and the programs that keep a history look for ("Cloud Clipboard and Clipboard
/// History Formats" in the documentation of Windows).
const NOT_KEPT: [PCWSTR; 3] = [
    w!("ExcludeClipboardContentFromMonitorProcessing"),
    w!("CanIncludeInClipboardHistory"),
    w!("CanUploadToCloudClipboard"),
];

/// The real place of Windows for copied things.
#[derive(Debug)]
pub struct WindowsClipboard;

impl Clipboard for WindowsClipboard {
    fn put(&mut self, value: &Hidden) -> Result<(), SecretError> {
        let _opened = Opened::now()?;
        // SAFETY: this thread has the clipboard open.
        if unsafe { EmptyClipboard() } == 0 {
            return Err(refused());
        }
        // The text last: it is never there without the other three.
        let done = NOT_KEPT
            .iter()
            .try_for_each(|name| {
                // SAFETY: the name is a text of this program that ends with zero.
                match unsafe { RegisterClipboardFormatW(*name) } {
                    0 => Err(refused()),
                    // The number zero in four bytes: "no".
                    format => set(format, 2, [0; 2].into_iter()),
                }
            })
            .and_then(|()| {
                let text = value.expose();
                set(TEXT, text.encode_utf16().count() + 1, text.encode_utf16().chain([0]))
            });
        if done.is_err() {
            // SAFETY: as above.
            unsafe { EmptyClipboard() };
        }
        done
    }

    fn clear(&mut self, value: &Hidden) -> Result<(), SecretError> {
        let _opened = Opened::now()?;
        // SAFETY: this thread has the clipboard open, and what is given stays the clipboard's.
        unsafe {
            let there = GetClipboardData(TEXT);
            if there.is_null() {
                return Ok(());
            }
            let place = GlobalLock(there).cast::<u16>();
            if place.is_null() {
                return Err(refused());
            }
            // Compared where it lies: what somebody else has copied is not taken out.
            let there_now = std::slice::from_raw_parts(place, GlobalSize(there) / 2);
            let same = there_now.iter().copied().take_while(|unit| *unit != 0);
            let same = same.eq(value.expose().encode_utf16());
            GlobalUnlock(there);
            if same && EmptyClipboard() == 0 { Err(refused()) } else { Ok(()) }
        }
    }
}

/// Gives the clipboard `count` units in memory of its own.
fn set(format: u32, count: usize, units: impl Iterator<Item = u16>) -> Result<(), SecretError> {
    // SAFETY: the memory has room for `count` units and nobody else has it; after a success it is
    // the clipboard's, and otherwise it is wiped and freed here.
    unsafe {
        let memory = GlobalAlloc(GMEM_MOVEABLE, count * 2);
        if memory.is_null() {
            return Err(refused());
        }
        let place = GlobalLock(memory).cast::<u16>();
        if place.is_null() {
            let e = refused();
            GlobalFree(memory);
            return Err(e);
        }
        for (n, unit) in units.take(count).enumerate() {
            place.add(n).write(unit);
        }
        GlobalUnlock(memory);
        if SetClipboardData(format, memory).is_null() {
            let e = refused();
            let place = GlobalLock(memory).cast::<u16>();
            if !place.is_null() {
                wipe(std::slice::from_raw_parts_mut(place, count));
                GlobalUnlock(memory);
            }
            GlobalFree(memory);
            return Err(e);
        }
        Ok(())
    }
}

/// The clipboard while this thread has it open. Windows wants a window as its owner; this one is
/// seen by nobody and goes at the end.
struct Opened(HWND);

impl Opened {
    fn now() -> Result<Self, SecretError> {
        // SAFETY: a class of Windows itself and no parameter.
        let window = unsafe {
            CreateWindowExW(
                0,
                w!("Static"),
                w!(""),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                null_mut(),
                null_mut(),
                null_mut(),
            )
        };
        if window.is_null() {
            return Err(refused());
        }
        // Other programs hold it for a moment after each copy.
        let end = Instant::now() + Duration::from_secs(1);
        // SAFETY: the window was made above and lives.
        while unsafe { OpenClipboard(window) } == 0 {
            if Instant::now() >= end {
                // SAFETY: as above.
                unsafe { DestroyWindow(window) };
                return Err(SecretError::Busy);
            }
            sleep(Duration::from_millis(20));
        }
        Ok(Self(window))
    }
}

impl Drop for Opened {
    fn drop(&mut self) {
        // SAFETY: opened and made by this thread.
        unsafe {
            CloseClipboard();
            DestroyWindow(self.0);
        }
    }
}
