//! Hears that nobody is at the computer any more: Windows is locked, somebody else takes its screen,
//! or it goes to sleep. The window of Project Desk is not asked for it. A small one that is never
//! shown hears it, on a thread of its own, also when the other is hidden by the clock or busy.

use std::cell::RefCell;
use std::ptr::null;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Power::RegisterSuspendResumeNotification;
use windows_sys::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DEVICE_NOTIFY_WINDOW_HANDLE, DefWindowProcW, DispatchMessageW, GetMessageW,
    KillTimer, MSG, PBT_APMSUSPEND, RegisterClassW, SetTimer, WM_POWERBROADCAST, WM_TIMER,
    WM_WTSSESSION_CHANGE, WNDCLASSW, WTS_CONSOLE_DISCONNECT, WTS_REMOTE_DISCONNECT,
    WTS_SESSION_LOCK, WTS_SESSION_LOGOFF,
};
use windows_sys::core::w;

const CLASS: *const u16 = w!("ProjectDeskLeaving");
/// Between two asks for the word about the lock of Windows. It is refused while the service behind it
/// has not started yet, just after a login.
const AGAIN: u32 = 5000;
const ASKS: usize = 1;

/// Windows does not tell of its lock, or of a sleep. One for the program, as its listening is.
static NO_LOCK: AtomicBool = AtomicBool::new(false);
static NO_SLEEP: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// Of the one window that this thread has.
    static LEFT: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
}

/// `left` is called on that thread, each time, and must be back at once: before a sleep Windows waits
/// only a moment.
pub fn hear(left: impl Fn() + Send + 'static) {
    let _ = begin(left);
}

/// False when he must not count on it: Windows refused to tell of the one or the other.
pub fn hears() -> bool {
    !NO_LOCK.load(Ordering::Relaxed) && !NO_SLEEP.load(Ordering::Relaxed)
}

/// Gives the window by its number, when it hears; nothing when Windows gave none.
fn begin(left: impl Fn() + Send + 'static) -> Receiver<Option<isize>> {
    let (say, heard) = channel();
    thread::spawn(move || {
        LEFT.set(Some(Box::new(left)));
        let window = window();
        let _ = say.send(window.map(|window| window as isize));
        if window.is_none() {
            NO_LOCK.store(true, Ordering::Relaxed);
            NO_SLEEP.store(true, Ordering::Relaxed);
            return;
        }
        let mut message = MSG::default();
        // SAFETY: the place for the message is ours. A trouble, which is under zero, ends it too.
        while unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) } > 0 {
            // SAFETY: as Windows has filled it.
            unsafe { DispatchMessageW(&message) };
        }
    });
    heard
}

/// Not one „for messages only“: to those Windows does not tell of a sleep.
fn window() -> Option<HWND> {
    // SAFETY: the names end with zero and live as long as the program, the function has the form that
    // Windows asks for, and everything is made and used on this thread.
    unsafe {
        let program = GetModuleHandleW(null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(told),
            hInstance: program,
            lpszClassName: CLASS,
            ..Default::default()
        };
        // A second one in the same program finds it there.
        RegisterClassW(&class);
        let none = std::ptr::null_mut();
        let window = CreateWindowExW(0, CLASS, CLASS, 0, 0, 0, 0, 0, none, none, program, null());
        if window.is_null() {
            return None;
        }
        // On a computer with Modern Standby only a window that asked is told of a sleep.
        let sleep = RegisterSuspendResumeNotification(window, DEVICE_NOTIFY_WINDOW_HANDLE);
        NO_SLEEP.store(sleep == 0, Ordering::Relaxed);
        if WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION) == 0 {
            NO_LOCK.store(true, Ordering::Relaxed);
            SetTimer(window, ASKS, AGAIN, None);
        }
        Some(window)
    }
}

fn is_leaving(message: u32, what: u32) -> bool {
    match message {
        WM_WTSSESSION_CHANGE => [
            WTS_SESSION_LOCK,
            WTS_SESSION_LOGOFF,
            WTS_CONSOLE_DISCONNECT,
            WTS_REMOTE_DISCONNECT,
        ]
        .contains(&what),
        WM_POWERBROADCAST => what == PBT_APMSUSPEND,
        _ => false,
    }
}

unsafe extern "system" fn told(window: HWND, message: u32, what: WPARAM, more: LPARAM) -> LRESULT {
    if message == WM_TIMER && what == ASKS {
        // SAFETY: the window is the one of this thread.
        unsafe {
            if WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION) != 0 {
                NO_LOCK.store(false, Ordering::Relaxed);
                KillTimer(window, ASKS);
            }
        }
        return 0;
    }
    if is_leaving(message, what as u32) {
        LEFT.with_borrow(|left| {
            if let Some(left) = left {
                left();
            }
        });
    }
    // SAFETY: what Windows gave, given on.
    unsafe { DefWindowProcW(window, message, what, more) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsWindowVisible, PBT_APMRESUMEAUTOMATIC, PostMessageW, SendMessageW, WTS_SESSION_UNLOCK,
    };

    /// The messages of Windows are played here: nothing is locked and nothing sleeps.
    #[test]
    fn it_hears_that_windows_is_locked_and_that_the_computer_sleeps() {
        let (say, heard) = channel();
        let window = begin(move || say.send(()).unwrap()).recv().unwrap();
        let window = window.expect("Windows gives a window") as HWND;
        assert!(hears(), "Windows here tells of both");
        let once = Duration::from_secs(5);
        for (message, what) in [
            (WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK),
            (WM_WTSSESSION_CHANGE, WTS_CONSOLE_DISCONNECT),
            (WM_POWERBROADCAST, PBT_APMSUSPEND),
        ] {
            // SAFETY: the window is there for as long as its thread, which does not end.
            assert_ne!(
                unsafe { PostMessageW(window, message, what as WPARAM, 0) },
                0
            );
            heard.recv_timeout(once).unwrap();
        }
        for (message, what) in [
            (WM_WTSSESSION_CHANGE, WTS_SESSION_UNLOCK),
            (WM_POWERBROADCAST, PBT_APMRESUMEAUTOMATIC),
        ] {
            // SAFETY: as above. It is back when the window has heard it.
            unsafe { SendMessageW(window, message, what as WPARAM, 0) };
        }
        assert!(heard.try_recv().is_err(), "coming back is no leaving");
        // SAFETY: as above.
        assert_eq!(unsafe { IsWindowVisible(window) }, 0);
    }
}
