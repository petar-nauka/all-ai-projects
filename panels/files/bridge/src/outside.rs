//! A file of the project, given to the program that Windows has for it. What would run is not given.
//!
//! No test and no trial calls `by_windows`: it opens programs of the user.
use crate::address::in_browser;
use crate::bin::in_apartment;
use crate::shapes::Opens;
use desk_files::{open_in_explorer, show_in_explorer};
use std::fmt;
use std::io;
use std::path::Path;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{ERROR_CANCELLED, ERROR_NO_ASSOCIATION, GetLastError};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// What is opened outside the program. The paths are whole, real and inside an allowed folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outside<'a> {
    /// `http` or `https`.
    Address(&'a str),
    /// An `.html` or `.htm` file, for the browser.
    Page(&'a str),
    /// A file, for the program that Windows has for it.
    File(&'a str),
    /// A file or a folder, chosen in the folder that holds it.
    Shown(&'a str),
    /// A folder, opened in the Explorer.
    Folder(&'a str),
}

/// One line, for a test that writes down what would have been opened.
impl fmt::Display for Outside<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Outside::Address(one) | Outside::Page(one) => f.write_str(one),
            Outside::File(path) => write!(f, "file {path}"),
            Outside::Shown(path) => write!(f, "shown {path}"),
            Outside::Folder(path) => write!(f, "folder {path}"),
        }
    }
}

/// Asks Windows to do it.
pub fn by_windows(what: Outside<'_>) -> io::Result<()> {
    match what {
        Outside::Address(one) | Outside::Page(one) => in_browser(one),
        Outside::File(path) => with_its_program(path),
        Outside::Shown(path) => show_in_explorer(Path::new(path)),
        Outside::Folder(path) => open_in_explorer(Path::new(path)),
    }
}

/// What Windows says about a kind of file.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Known {
    /// It counts such files among the dangerous ones.
    pub dangerous: bool,
    /// It has a program for them, or an app.
    pub has_program: bool,
    /// The line that starts the program. An app has none.
    pub command: Option<String>,
}

/// What `AssocIsDangerous` leaves out, asked on Windows 11, build 26300, on 2026-12-30: installers,
/// what a program loads as a part of itself, connections and searches elsewhere. The scripts are
/// for a computer that has the program that runs them.
const RUNS: &[&str] = &[
    "appinstaller",
    "application",
    "appx",
    "appxbundle",
    "msix",
    "msixbundle",
    "vsix", // installers
    "diagcab",
    "rdp",
    "search-ms",
    "searchconnector-ms",
    "themepack",
    "deskthemepack",
    "wsb",
    "wll",
    "xll", // of Word and Excel
    "ahk",
    "au3",
    "bash",
    "jar",
    "jnlp",
    "lua",
    "mjs",
    "cjs",
    "php",
    "ps1xml",
    "psd1",
    "py",
    "pyc",
    "pyw",
    "pyz",
    "rb",
    "sh",
    "tcl",
];

/// Programs that run what they are given. By the line that Windows has for the kind.
const RUNNERS: &[&str] = &[
    "autohotkey",
    "bash",
    "bun",
    "cmd",
    "cscript",
    "deno",
    "java",
    "javaw",
    "mmc",
    "mshta",
    "msiexec",
    "node",
    "perl",
    "php",
    "powershell",
    "pwsh",
    "py",
    "python",
    "pythonw",
    "pyw",
    "regedit",
    "regsvr32",
    "ruby",
    "rundll32",
    "sh",
    "wscript",
    "wsl",
];

/// `ending` is without its dot. A file with none has no program: Windows would look for one with
/// this name and `.exe` after it.
pub(crate) fn opens(ending: &str, ask: &dyn Fn(&str) -> Known) -> Opens {
    if ending.is_empty() {
        return Opens::NoProgram;
    }
    let ending = ending.to_lowercase();
    let kind = ask(&ending);
    if kind.dangerous || RUNS.contains(&&*ending) || kind.command.as_deref().is_some_and(runs) {
        Opens::Runs
    } else if kind.has_program {
        Opens::Opens
    } else {
        Opens::NoProgram
    }
}

/// Whether this line starts the file itself, or a program that runs what it is given.
fn runs(command: &str) -> bool {
    let command = command.trim_start();
    let program = match command.strip_prefix('"') {
        Some(rest) => rest.split('"').next().unwrap_or(rest),
        // Without quotes a path can have spaces in it.
        None => match command.to_ascii_lowercase().find(".exe") {
            Some(at) => &command[..at + 4],
            None => command.split(' ').next().unwrap_or(command),
        },
    };
    let name = program.rsplit(['\\', '/']).next().unwrap_or(program).to_lowercase();
    let name = name.strip_suffix(".exe").unwrap_or(&name);
    program.starts_with('%') || RUNNERS.contains(&name)
}

/// Only reads what Windows has written down.
pub fn known(ending: &str) -> Known {
    let dotted = wide(&format!(".{ending}"));
    let command = asked(&dotted, ASSOCSTR_COMMAND, true);
    let has_program = command.is_some()
        || asked(&dotted, ASSOCSTR_DELEGATEEXECUTE, true).is_some()
        || asked(&dotted, ASSOCSTR_PROGID, false).is_some();
    // SAFETY: the text ends with a zero and lives until the call returns.
    let dangerous = unsafe { AssocIsDangerous(dotted.as_ptr()) } != 0;
    Known { dangerous, has_program, command }
}

fn asked(dotted: &[u16], what: ASSOCSTR, to_open: bool) -> Option<String> {
    let verb = wide("open");
    let verb = if to_open { verb.as_ptr() } else { null() };
    let mut answer = [0_u16; 2048];
    let mut length = answer.len() as u32;
    // SAFETY: both texts end with a zero, `length` is that of `answer`, and all live until the call
    // returns.
    let done = unsafe {
        AssocQueryStringW(
            ASSOCF_INIT_IGNOREUNKNOWN,
            what,
            dotted.as_ptr(),
            verb,
            answer.as_mut_ptr(),
            &mut length,
        )
    };
    let end = answer.iter().position(|&unit| unit == 0).unwrap_or(answer.len());
    (done == 0 && end > 0).then(|| String::from_utf16_lossy(&answer[..end]))
}

/// A program may be asked through COM or by a message, so the thread is an apartment of its own and
/// stays until Windows is ready. Windows shows no box for an error: the page says it.
fn with_its_program(path: &str) -> io::Result<()> {
    let path = wide(path);
    std::thread::Builder::new()
        .name("desk-files-outside".into())
        .spawn(move || in_apartment(|| open(&path), io::Error::from))?
        .join()
        .unwrap_or_else(|_| Err(io::Error::other("outside")))
}

fn open(path: &[u16]) -> io::Result<()> {
    let verb = wide("open");
    let mut what = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        hwnd: null_mut(),
        lpVerb: verb.as_ptr(),
        lpFile: path.as_ptr(),
        nShow: SW_SHOWNORMAL,
        ..Default::default()
    };
    // SAFETY: both texts end with a zero, and all of it lives until the call returns.
    if unsafe { ShellExecuteExW(&mut what) } != 0 {
        return Ok(());
    }
    // SAFETY: it only reads the error of the call before it.
    match unsafe { GetLastError() } {
        // A question of Windows, answered with no.
        ERROR_CANCELLED => Ok(()),
        code => Err(io::Error::from_raw_os_error(code as i32)),
    }
}

pub(crate) fn is_no_program(error: &io::Error) -> bool {
    error.raw_os_error() == Some(ERROR_NO_ASSOCIATION as i32)
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opens_with(command: &str) -> Known {
        Known { dangerous: false, has_program: true, command: Some(command.into()) }
    }

    #[test]
    fn a_line_that_runs_the_file_is_known() {
        for line in [
            r#""%1" %*"#,
            "%1",
            r#""C:\Windows\System32\WScript.exe" "%1" %*"#,
            r"C:\Windows\system32\cmd.exe /c %1",
            r#"C:\Program Files\nodejs\node.exe "%1""#,
            r#""C:\Windows\py.exe" "%L" %*"#,
            "powershell -File %1",
            r#""rundll32.exe" "dfshim.dll",ShOpenVerbApplication %1"#,
        ] {
            assert!(runs(line), "{line}");
        }
        for line in [
            r#""C:\Program Files\Microsoft Office\Root\Office16\EXCEL.EXE" "%1""#,
            r#""C:\Program Files\Google\Chrome\Application\chrome.exe" --single-argument %1"#,
            r"C:\Windows\system32\NOTEPAD.EXE %1",
            r#""C:\Tools\cmd.exe\viewer.exe" "%1""#,
            "",
        ] {
            assert!(!runs(line), "{line}");
        }
    }

    #[test]
    fn what_would_run_is_known_by_each_of_the_three() {
        let excel = || opens_with(r#""C:\Office\EXCEL.EXE" "%1""#);
        assert_eq!(opens("xlsx", &|_| excel()), Opens::Opens);
        assert_eq!(opens("XLL", &|_| excel()), Opens::Runs);
        assert_eq!(opens("нещо", &|_| Known { dangerous: true, ..excel() }), Opens::Runs);
        assert_eq!(opens("ts", &|_| opens_with("node.exe %1")), Opens::Runs);
        // An app of Windows has no line.
        let app = |_: &str| Known { has_program: true, ..Known::default() };
        assert_eq!(opens("png", &app), Opens::Opens);
        assert_eq!(opens("нищо", &|_| Known::default()), Opens::NoProgram);
    }

    #[test]
    fn a_name_without_an_ending_is_not_asked_about() {
        assert_eq!(opens("", &|_| panic!("asked")), Opens::NoProgram);
    }

    /// What every Windows has. It reads the registry and opens nothing.
    #[test]
    fn windows_itself_says_what_runs() {
        for ending in ["exe", "bat", "cmd", "vbs", "lnk", "reg", "msi", "scr", "ps1", "hta"] {
            assert_eq!(opens(ending, &known), Opens::Runs, "{ending}");
        }
        assert_eq!(opens("txt", &known), Opens::Opens);
        assert_eq!(opens("няма-такъв-вид", &known), Opens::NoProgram);
    }
}
