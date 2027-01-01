//! Whose Windows Hello a window may have. The question of Windows comes over everything that he does,
//! so a window that nobody sees, which is a window of a trial, must never bring it up.

use crate::here::{SEEN, desktop, mark_of};
use desk_secrets::{SecretError, Signer};
use std::fs;
use std::path::PathBuf;
use std::ptr::null;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;
use windows::Security::Credentials::{
    KeyCredentialCreationOption, KeyCredentialManager, KeyCredentialStatus,
};
use windows::Security::Cryptography::CryptographicBuffer;
use windows::core::{Array, HSTRING};
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, SetForegroundWindow};
use windows_sys::core::w;

/// For the desktop on which the window is, as with the clipboard: nothing else chooses it.
#[derive(Debug)]
pub enum HelloHere {
    Windows,
    /// A stand-in, for a trial. The first word of the file says what it does: `signs`, `cancel`,
    /// `differs`, `gone`. Without the file there is no Windows Hello. What it signs is no secret, so
    /// a lock that was made with it is one of a trial only; it opens nothing that Windows has signed.
    Unseen {
        told: PathBuf,
        count: AtomicU64,
    },
    /// Windows did not say which desktop it is.
    Unknown,
}

impl HelloHere {
    /// For the thread that calls it.
    pub fn new(told: PathBuf) -> Self {
        desktop().map_or(Self::Unknown, |name| Self::on(&name, told))
    }

    fn on(desktop: &str, told: PathBuf) -> Self {
        if desktop.eq_ignore_ascii_case(SEEN) {
            Self::Windows
        } else {
            Self::Unseen { told, count: AtomicU64::new(0) }
        }
    }
}

impl Signer for HelloHere {
    fn make(&self, name: &str) -> Result<(), SecretError> {
        match self {
            Self::Windows => make(name),
            Self::Unseen { told, .. } => play(told).map(drop),
            Self::Unknown => Err(SecretError::HelloUnfit),
        }
    }

    fn sign(&self, name: &str, text: &[u8]) -> Result<Vec<u8>, SecretError> {
        match self {
            Self::Windows => sign(name, text),
            Self::Unseen { told, count } => {
                let differs = play(told)?;
                let turn = if differs { count.fetch_add(1, Ordering::Relaxed) } else { 0 };
                Ok(format!("{:016x} {turn}", mark_of(&format!("{name} {text:?}"))).into_bytes())
            }
            Self::Unknown => Err(SecretError::HelloUnfit),
        }
    }

    fn forget(&self, name: &str) {
        // One that stays behind opens nothing.
        if let Self::Windows = self {
            let _ = KeyCredentialManager::DeleteAsync(&HSTRING::from(name)).and_then(|a| a.join());
        }
    }
}

/// Whether each signature of the stand-in is another one.
fn play(told: &PathBuf) -> Result<bool, SecretError> {
    match fs::read_to_string(told).unwrap_or_default().trim() {
        "signs" => Ok(false),
        "differs" => Ok(true),
        "cancel" => Err(SecretError::HelloCancelled),
        "gone" => Err(SecretError::HelloRefused(KeyCredentialStatus::NotFound.0 as u32)),
        _ => Err(SecretError::HelloUnfit),
    }
}

fn make(name: &str) -> Result<(), SecretError> {
    let can = KeyCredentialManager::IsSupportedAsync().and_then(|asked| asked.join());
    if !can.map_err(refused)? {
        return Err(SecretError::HelloUnfit);
    }
    let _front = Front::bring();
    let option = KeyCredentialCreationOption::ReplaceExisting;
    let asked = KeyCredentialManager::RequestCreateAsync(&HSTRING::from(name), option);
    let made = asked.and_then(|asked| asked.join()).and_then(|made| made.Status());
    said(made.map_err(refused)?)
}

fn sign(name: &str, text: &[u8]) -> Result<Vec<u8>, SecretError> {
    let asked = KeyCredentialManager::OpenAsync(&HSTRING::from(name));
    let found = asked.and_then(|asked| asked.join()).map_err(refused)?;
    said(found.Status().map_err(refused)?)?;
    let text = CryptographicBuffer::CreateFromByteArray(text).map_err(refused)?;
    let _front = Front::bring();
    let asked = found.Credential().and_then(|key| key.RequestSignAsync(&text));
    let signed = asked.and_then(|asked| asked.join()).map_err(refused)?;
    said(signed.Status().map_err(refused)?)?;
    let mut signature = Array::<u8>::new();
    signed
        .Result()
        .and_then(|place| CryptographicBuffer::CopyToByteArray(&place, &mut signature))
        .map_err(refused)?;
    Ok(signature.to_vec())
}

fn said(status: KeyCredentialStatus) -> Result<(), SecretError> {
    match status {
        KeyCredentialStatus::Success => Ok(()),
        KeyCredentialStatus::UserCanceled | KeyCredentialStatus::UserPrefersPassword => {
            Err(SecretError::HelloCancelled)
        }
        other => Err(SecretError::HelloRefused(other.0 as u32)),
    }
}

fn refused(e: windows::core::Error) -> SecretError {
    SecretError::HelloRefused(e.code().0 as u32)
}

/// The question of Windows can come up behind our window. While this is held it is looked for, and
/// brought in front once.
struct Front(Arc<AtomicBool>);

impl Front {
    fn bring() -> Self {
        let over = Arc::new(AtomicBool::new(false));
        let ends = Arc::clone(&over);
        std::thread::spawn(move || {
            for _ in 0..50 {
                std::thread::sleep(Duration::from_millis(100));
                if ends.load(Ordering::Relaxed) {
                    return;
                }
                // SAFETY: the name ends with zero, and a window that is gone meanwhile is refused.
                unsafe {
                    let question = FindWindowW(w!("Credential Dialog Xaml Host"), null());
                    if !question.is_null() {
                        SetForegroundWindow(question);
                        return;
                    }
                }
            }
        });
        Self(over)
    }
}

impl Drop for Front {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// None of these tests makes the one of Windows sign: it would ask the person here.
    #[test]
    fn only_the_desktop_that_is_seen_has_windows_hello() {
        for name in ["Default", "default"] {
            assert!(matches!(HelloHere::on(name, "told".into()), HelloHere::Windows), "{name}");
        }
        for name in ["desk-quiet-1-2", "Winlogon", "Default 2", ""] {
            let here = HelloHere::on(name, "told".into());
            assert!(matches!(here, HelloHere::Unseen { .. }), "{name}");
        }
    }

    #[test]
    fn the_stand_in_does_what_the_file_says() {
        let folder = tempfile::tempdir().unwrap();
        let told = folder.path().join("hello.txt");
        let here = HelloHere::on("desk-quiet-1-2", told.clone());
        assert!(matches!(here.make("a"), Err(SecretError::HelloUnfit)));
        fs::write(&told, "signs\n").unwrap();
        here.make("a").unwrap();
        let one = here.sign("a", b"text").unwrap();
        assert_eq!(here.sign("a", b"text").unwrap(), one);
        assert_ne!(here.sign("b", b"text").unwrap(), one);
        assert_ne!(here.sign("a", b"other").unwrap(), one);
        fs::write(&told, "differs").unwrap();
        assert_ne!(here.sign("a", b"text").unwrap(), here.sign("a", b"text").unwrap());
        fs::write(&told, "cancel").unwrap();
        assert!(matches!(here.sign("a", b"text"), Err(SecretError::HelloCancelled)));
        fs::write(&told, "gone").unwrap();
        assert!(matches!(here.sign("a", b"text"), Err(SecretError::HelloRefused(2))));
    }

    #[test]
    fn what_windows_answers_is_one_of_three() {
        said(KeyCredentialStatus::Success).unwrap();
        for he in [KeyCredentialStatus::UserCanceled, KeyCredentialStatus::UserPrefersPassword] {
            assert!(matches!(said(he), Err(SecretError::HelloCancelled)));
        }
        let gone = said(KeyCredentialStatus::NotFound);
        assert!(matches!(gone, Err(SecretError::HelloRefused(2))));
    }
}
