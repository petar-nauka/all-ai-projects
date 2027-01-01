//! The bytes of a shortcut, made and read by Windows itself, in memory. Reading one looks for
//! nothing: Windows is not asked to find a program that is gone.

use crate::error::{Result, ShortcutError};
use crate::same;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::panic::resume_unwind;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::sync::Once;
use std::thread;
use windows::Win32::Foundation::E_OUTOFMEMORY;
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoIncrementMTAUsage,
    CoInitializeEx, CoUninitialize, IPersistStream, IStream, STREAM_SEEK_END, STREAM_SEEK_SET,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{IShellLinkW, SHCreateMemStream, SLGP_RAWPATH, ShellLink};
use windows::core::{BSTR, HSTRING, Interface};

pub struct Link {
    pub program: PathBuf,
    /// Empty when it has none.
    pub known_as: String,
}

/// Without a sign of its own: Windows then shows that of the program.
pub fn make(program: &Path, known_as: &str) -> Result<Vec<u8>> {
    let bytes = apart(|| {
        let link = empty()?;
        let store: IPropertyStore = link.cast()?;
        // SAFETY: the texts and the value live through the calls, which copy them.
        unsafe {
            link.SetPath(&HSTRING::from(program))?;
            if let Some(folder) = program.parent() {
                link.SetWorkingDirectory(&HSTRING::from(folder))?;
            }
            store.SetValue(&PKEY_AppUserModel_ID, &known_as.into())?;
            store.Commit()?;
        }
        let stream = memory(None)?;
        // SAFETY: both are alive.
        unsafe { link.cast::<IPersistStream>()?.Save(&stream, true) }?;
        all_of(&stream)
    })?;
    // Asked before the disk is touched. Windows may write the path in other letters.
    let kept = read(&bytes)?;
    if !same(&kept.program, program) || kept.known_as != known_as {
        return Err(ShortcutError::NotKept);
    }
    Ok(bytes)
}

pub fn read(bytes: &[u8]) -> Result<Link> {
    apart(|| {
        let link = empty()?;
        let mut path = vec![0; 0x8000];
        // SAFETY: the stream is alive; the buffer is given with its length, and what Windows would
        // say of the file itself is not asked for.
        let known_as = unsafe {
            link.cast::<IPersistStream>()?.Load(&memory(Some(bytes))?)?;
            link.GetPath(&mut path, null_mut(), SLGP_RAWPATH.0 as u32)?;
            link.cast::<IPropertyStore>()?.GetValue(&PKEY_AppUserModel_ID)?
        };
        let end = path.iter().position(|unit| *unit == 0).unwrap_or(path.len());
        Ok(Link {
            program: OsString::from_wide(&path[..end]).into(),
            known_as: BSTR::try_from(&known_as).map(|id| id.to_string()).unwrap_or_default(),
        })
    })
}

fn empty() -> Result<IShellLinkW> {
    // SAFETY: called only inside `apart`.
    Ok(unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }?)
}

fn memory(bytes: Option<&[u8]>) -> Result<IStream> {
    // SAFETY: Windows copies the bytes.
    unsafe { SHCreateMemStream(bytes) }.ok_or(ShortcutError::Windows(E_OUTOFMEMORY.0))
}

fn all_of(stream: &IStream) -> Result<Vec<u8>> {
    let mut size = 0;
    // SAFETY: the number is ours and lives through the call.
    unsafe {
        stream.Seek(0, STREAM_SEEK_END, Some(&mut size))?;
        stream.Seek(0, STREAM_SEEK_SET, None)?;
    }
    let mut bytes = vec![0; size as usize];
    let mut came = 0;
    // SAFETY: the buffer has the length that is given with it.
    unsafe { stream.Read(bytes.as_mut_ptr().cast(), bytes.len() as u32, Some(&mut came)) }.ok()?;
    bytes.truncate(came as usize);
    Ok(bytes)
}

/// On a thread of its own, which begins and ends its use of COM: whatever the caller's thread has
/// done with COM neither stops this nor is changed by it.
///
/// COM itself stays begun until the program ends. When its last user ends it while others begin,
/// the shortcuts of Windows fall and take the program with them (measured, see README.md).
fn apart<T: Send>(what: impl FnOnce() -> Result<T> + Send) -> Result<T> {
    struct Begun;
    impl Drop for Begun {
        fn drop(&mut self) {
            // SAFETY: made only after COM has begun on this thread, and dropped last.
            unsafe { CoUninitialize() };
        }
    }
    static STAYS: Once = Once::new();
    // SAFETY: the call takes nothing; what it gives is for ending it, which nobody does. When it
    // is refused, the next call is refused too and says why.
    STAYS.call_once(|| drop(unsafe { CoIncrementMTAUsage() }));
    let work = || {
        // SAFETY: a new thread.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.ok()?;
        let _begun = Begun;
        what()
    };
    thread::scope(|all| all.spawn(work).join()).unwrap_or_else(|panic| resume_unwind(panic))
}
