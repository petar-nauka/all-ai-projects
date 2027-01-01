//! Which programs are on this computer now, also one that was installed after Project Desk was
//! started. Nothing is started for it, and of the registry the two PATHs are read alone.

use crate::Desk;
use desk_core::places::{self, Later};
use desk_core::programs::{self, Here};
use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;
use std::ptr::null_mut;
use std::sync::{Arc, OnceLock};
use tauri::State;
use windows_sys::Win32::Foundation::{ERROR_MORE_DATA, ERROR_SUCCESS};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW,
};

/// For a trial: what Windows would have added to PATH. Without it a trial finds what its own PATH
/// has and nothing more. It hides the real programs of this computer in that way, and starts what
/// it finds.
const OF_A_TRIAL: &str = "PROJECT_DESK_LATER_PATH";

const OF_THE_COMPUTER: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment";
const OF_THE_USER: &str = "Environment";
/// In bytes. A variable of Windows is never so long.
const LONGEST: u32 = 1024 * 1024;

/// PATH as it was when this program was started.
static START: OnceLock<OsString> = OnceLock::new();

fn start() -> &'static OsStr {
    START.get_or_init(|| std::env::var_os("PATH").unwrap_or_default())
}

/// Decided before Windows is asked anything.
fn later(trial: bool) -> Later {
    if trial {
        return Later {
            now: std::env::var_os(OF_A_TRIAL).into_iter().collect(),
            known: vec![],
        };
    }
    let folder = |name| std::env::var_os(name).map(PathBuf::from);
    Later {
        now: [
            (HKEY_LOCAL_MACHINE, OF_THE_COMPUTER),
            (HKEY_CURRENT_USER, OF_THE_USER),
        ]
        .into_iter()
        .filter_map(|(root, key)| written(root, key))
        .collect(),
        known: Later::known(
            folder("USERPROFILE").as_deref(),
            folder("LOCALAPPDATA").as_deref(),
        ),
    }
}

/// The value `Path` of a key, with the names of other variables in it replaced by Windows.
fn written(root: HKEY, key: &str) -> Option<OsString> {
    let wide = |text: &str| {
        OsStr::new(text)
            .encode_wide()
            .chain([0])
            .collect::<Vec<_>>()
    };
    let (key, value) = (wide(key), wide("Path"));
    let mut size = 16 * 1024;
    while size <= LONGEST {
        let mut text = vec![0u16; size as usize / 2];
        let mut used = size;
        // SAFETY: the names end with a zero, `text` has room for `used` bytes, and all of them live
        // until the call returns.
        let answer = unsafe {
            RegGetValueW(
                root,
                key.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_SZ,
                null_mut(),
                text.as_mut_ptr().cast(),
                &mut used,
            )
        };
        match answer {
            ERROR_SUCCESS => {
                let end = text.iter().position(|&c| c == 0).unwrap_or(text.len());
                return Some(OsString::from_wide(&text[..end]));
            }
            ERROR_MORE_DATA => size *= 2,
            _ => return None,
        }
    }
    None
}

/// Gives this process the PATH in which programs are looked for. All that is started from here
/// takes its own from it, and so does the search for Git. Windows and other programs keep theirs.
pub fn renew(trial: bool) {
    let path = places::path(start(), &later(trial));
    if std::env::var_os("PATH").as_ref() != Some(&path) {
        // SAFETY: on Windows the variables may be changed while other threads run.
        unsafe { std::env::set_var("PATH", path) };
    }
}

#[tauri::command(async)]
pub fn programs_here(desk: State<'_, Arc<Desk>>) -> Vec<Here> {
    renew(desk.trial);
    programs::here(&crate::path(), start())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Before any window is opened: a trial that found the real programs would start them.
    #[test]
    fn a_trial_asks_windows_nothing_and_has_no_folder_of_ours() {
        assert!(
            std::env::var_os(OF_A_TRIAL).is_none(),
            "the test runs without it"
        );
        assert_eq!(later(true), Later::default());
        assert_eq!(
            places::path(OsStr::new(r"C:\given"), &later(true)),
            r"C:\given"
        );
    }

    #[test]
    fn windows_tells_the_path_of_the_computer_with_its_names_replaced() {
        let path = written(HKEY_LOCAL_MACHINE, OF_THE_COMPUTER).unwrap();
        let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32");
        let same = |one: PathBuf| {
            let (one, system) = (
                one.to_string_lossy().to_lowercase(),
                system.to_string_lossy(),
            );
            one.trim_end_matches('\\') == system.to_lowercase()
        };
        assert!(std::env::split_paths(&path).any(same));
        assert_eq!(
            written(HKEY_CURRENT_USER, r"Software\Project Desk, made up"),
            None
        );
    }
}
