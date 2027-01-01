//! The real clipboard calls, in a window station that nobody sees. A clipboard belongs to a window
//! station, so that of the user's own desktop is neither read nor written, and its number is looked
//! at to show it.
//!
//! Without an administrator Windows gives a login one such station, without a name to choose. Git
//! Bash, for one, may have made it already, and then it is shared. So the test goes on only when
//! the station is not the one on the screen and nothing is copied in it, and it leaves it empty.
//! Else it says that the calls are not checked, and is no failure.
use desk_secrets::{Clipboard, Hidden, SecretError, WindowsClipboard};
use std::ptr::{null, null_mut};
use std::sync::mpsc::channel;
use std::{env, process, thread};
use windows_sys::Win32::Foundation::GetLastError;
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, CountClipboardFormats, GetClipboardData, GetClipboardSequenceNumber,
    IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW,
};
use windows_sys::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows_sys::Win32::System::StationsAndDesktops::{
    CreateDesktopW, CreateWindowStationW, GetProcessWindowStation, GetUserObjectInformationW,
    SetProcessWindowStation, SetThreadDesktop, UOI_NAME,
};
use windows_sys::core::w;

const UNSEEN: &str = "DESK_SECRETS_UNSEEN_STATION";
/// How the run in that station ends when it may not begin.
const NOT_CHECKED: i32 = 3;
const TEXT: u32 = 13;
const ALL_OF_A_STATION: u32 = 0x37f;
const ALL_OF_A_DESKTOP: u32 = 0x1ff;

fn main() {
    if env::var_os(UNSEEN).is_some() {
        return in_a_station_that_nobody_sees();
    }
    // The number tells that something was copied, and never what. The user may copy something of his
    // own in the meantime, so it is tried three times.
    for _ in 0..3 {
        // SAFETY: the call takes nothing.
        let before = unsafe { GetClipboardSequenceNumber() };
        let run = process::Command::new(env::current_exe().unwrap()).env(UNSEEN, "1").status();
        let code = run.unwrap().code();
        if code == Some(NOT_CHECKED) {
            return;
        }
        assert_eq!(code, Some(0));
        // SAFETY: as above.
        if unsafe { GetClipboardSequenceNumber() } == before {
            println!(
                "the clipboard of the user's own desktop was not touched: {before} before and after"
            );
            return;
        }
    }
    panic!("the clipboard of the user's own desktop changed in each of three runs");
}

fn in_a_station_that_nobody_sees() {
    // SAFETY: texts of this program that end with zero, a buffer of the size that is told, and
    // handles that live until the process ends. This thread has made no window before.
    unsafe {
        let station = CreateWindowStationW(null(), 0, ALL_OF_A_STATION, null());
        if station.is_null() || SetProcessWindowStation(station) == 0 {
            not_checked(&format!("Windows gives no other station, {}", GetLastError()));
        }
        let name = format!("desk-secrets-{}\0", process::id()).encode_utf16().collect::<Vec<_>>();
        let desktop = CreateDesktopW(name.as_ptr(), null(), null(), 0, ALL_OF_A_DESKTOP, null());
        if desktop.is_null() || SetThreadDesktop(desktop) == 0 {
            not_checked(&format!("Windows gives no desktop there, {}", GetLastError()));
        }

        let mut name = [0u16; 256];
        let size = size_of_val(&name) as u32;
        let now = GetProcessWindowStation();
        let told =
            GetUserObjectInformationW(now, UOI_NAME, name.as_mut_ptr().cast(), size, null_mut());
        let end = name.iter().position(|unit| *unit == 0).unwrap();
        let name = String::from_utf16_lossy(&name[..end]);
        if told == 0 || name.is_empty() || name.eq_ignore_ascii_case("WinSta0") {
            not_checked("no station but the one on the screen");
        }
        if CountClipboardFormats() != 0 {
            not_checked("somebody has copied something in that station");
        }
        let before = GetClipboardSequenceNumber();
        there(desktop as usize);
        assert_eq!(CountClipboardFormats(), 0, "left in {name}");
        println!("in the station {name}: {} changes", GetClipboardSequenceNumber() - before);
    }
}

/// Before the first call to the clipboard.
fn not_checked(why: &str) -> ! {
    println!("NOT CHECKED, the real clipboard calls: {why}");
    process::exit(NOT_CHECKED)
}

fn there(desktop: usize) {
    let mut place = WindowsClipboard;
    let value = Hidden::new("example-key 🔑 ключ\nsecond line\r\n".into());

    assert!(read(TEXT).is_none());
    place.put(&value).unwrap();
    assert_eq!(text().as_deref(), Some(value.expose()));
    let zero = Some(vec![0u8; 4]);
    assert_eq!(read(format(w!("CanIncludeInClipboardHistory"))), zero);
    assert_eq!(read(format(w!("CanUploadToCloudClipboard"))), zero);
    // SAFETY: the call takes a number.
    let excluded = format(w!("ExcludeClipboardContentFromMonitorProcessing"));
    assert!(unsafe { IsClipboardFormatAvailable(excluded) } != 0);
    println!("put, with the three marks that it is not to be kept");

    place.clear(&value).unwrap();
    // SAFETY: the call takes nothing.
    assert_eq!(unsafe { CountClipboardFormats() }, 0);
    place.clear(&value).unwrap();
    println!("cleared, to the last format");

    for other in ["example-key", "example-key 🔑 ключ\nsecond line\r\n and more", "another"] {
        let other = Hidden::new(other.into());
        place.put(&other).unwrap();
        place.clear(&value).unwrap();
        assert_eq!(text().as_deref(), Some(other.expose()));
    }
    println!("what is not the value stays");

    let (is_open, opened) = channel();
    let (close, closing) = channel::<()>();
    let holder = thread::spawn(move || {
        // SAFETY: the desktop lives until the process ends; closed by the thread that opened.
        unsafe {
            assert!(SetThreadDesktop(desktop as _) != 0);
            assert!(OpenClipboard(null_mut()) != 0);
            is_open.send(()).unwrap();
            closing.recv().unwrap();
            CloseClipboard();
        }
    });
    opened.recv().unwrap();
    assert!(matches!(place.put(&value), Err(SecretError::Busy)));
    assert!(matches!(place.clear(&value), Err(SecretError::Busy)));
    close.send(()).unwrap();
    holder.join().unwrap();
    assert_eq!(text().as_deref(), Some("another"));
    place.put(&value).unwrap();
    place.clear(&value).unwrap();
    println!("held by another: said, and nothing changed");
}

fn format(name: *const u16) -> u32 {
    // SAFETY: the names here end with zero.
    unsafe { RegisterClipboardFormatW(name) }
}

fn text() -> Option<String> {
    let bytes = read(TEXT)?;
    let units = bytes.as_chunks::<2>().0.iter().map(|two| u16::from_le_bytes(*two));
    Some(String::from_utf16(&units.take_while(|unit| *unit != 0).collect::<Vec<_>>()).unwrap())
}

fn read(format: u32) -> Option<Vec<u8>> {
    // SAFETY: opened and closed here; the bytes are copied while the clipboard is open.
    unsafe {
        assert!(OpenClipboard(null_mut()) != 0);
        let there = GetClipboardData(format);
        let bytes = (!there.is_null()).then(|| {
            let place = GlobalLock(there).cast::<u8>();
            let bytes = std::slice::from_raw_parts(place, GlobalSize(there)).to_vec();
            GlobalUnlock(there);
            bytes
        });
        CloseClipboard();
        bytes
    }
}
