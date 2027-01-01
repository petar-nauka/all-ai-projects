//! Addresses of the web and pages of the project, opened in the browser of the system.
use crate::shapes::{Answer, Problem};
use desk_files::FileError;
use std::io;
use tauri::Url;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Lets through only http and https. `open` gets the address as the parser of addresses wrote
/// it, never as it came: Windows would also open a file or start a program from a text.
pub fn open_address(address: &str, open: &dyn Fn(&str) -> io::Result<()>) -> Answer<()> {
    let url = Url::parse(address).ok().filter(|url| matches!(url.scheme(), "http" | "https"));
    let url = url.ok_or(Problem::new("notWeb"))?;
    Ok(open(url.as_str()).map_err(FileError::from)?)
}

/// Asks Windows to open an address, or the path of a page, with the program that is set for it.
pub fn in_browser(address: &str) -> io::Result<()> {
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<_>>();
    let (verb, address) = (wide("open"), wide(address));
    let none = std::ptr::null();
    // SAFETY: both texts end with a zero and live until the call returns.
    let answer = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            address.as_ptr(),
            none,
            none,
            SW_SHOWNORMAL,
        )
    };
    // Documented: more than 32 means that it was done; the rest are codes of errors.
    match answer as usize {
        0..=32 => Err(io::Error::from_raw_os_error(answer as i32)),
        _ => Ok(()),
    }
}
