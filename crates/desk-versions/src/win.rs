//! What is asked of Windows itself.

use std::ffi::{OsString, c_void};
use std::fs::{File, OpenOptions};
use std::io;
use std::mem::{offset_of, size_of};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use windows_sys::Win32::Foundation::{
    ERROR_INVALID_FUNCTION, ERROR_INVALID_PARAMETER, ERROR_LOCK_VIOLATION, ERROR_NOT_SUPPORTED,
    ERROR_SHARING_VIOLATION, GENERIC_READ,
};
use windows_sys::Win32::Storage::FileSystem::{
    DELETE, FILE_DISPOSITION_FLAG_DELETE, FILE_DISPOSITION_FLAG_IGNORE_READONLY_ATTRIBUTE,
    FILE_DISPOSITION_FLAG_POSIX_SEMANTICS, FILE_DISPOSITION_INFO, FILE_DISPOSITION_INFO_EX,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_INFO_BY_HANDLE_CLASS,
    FILE_LIST_DIRECTORY, FILE_RENAME_INFO, FILE_SHARE_READ, FILE_SHARE_WRITE, FileDispositionInfo,
    FileDispositionInfoEx, FileRenameInfo, GetFinalPathNameByHandleW, SetFileInformationByHandle,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentThread, GetThreadPriority, SetThreadPriority, THREAD_PRIORITY_LOWEST,
};

/// Where an open file really lies, in the form of `canonicalize`.
pub fn lies(file: &File) -> io::Result<PathBuf> {
    let mut name = vec![0_u16; 1024];
    loop {
        // SAFETY: the handle is that of an open file, and the length is that of the memory.
        let length = unsafe {
            GetFinalPathNameByHandleW(file.as_raw_handle(), name.as_mut_ptr(), name.len() as u32, 0)
        } as usize;
        if length == 0 {
            return Err(io::Error::last_os_error());
        }
        if length < name.len() {
            return Ok(OsString::from_wide(&name[..length]).into());
        }
        name.resize(length + 1, 0);
    }
}

/// Another program has it open in a way that does not go with ours.
pub fn is_held(e: &io::Error) -> bool {
    let code = e.raw_os_error().map(|code| code as u32);
    matches!(code, Some(ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION))
}

/// Opens a file to be read, moved and removed. While it is open others can only read it; it does not open
/// while somebody can write in it.
pub fn hold(path: &Path) -> io::Result<File> {
    OpenOptions::new().access_mode(GENERIC_READ | DELETE).share_mode(FILE_SHARE_READ).open(path)
}

/// Opens a folder, or the link in its place. While it is open nobody can rename or remove it, and all that
/// is in it goes on as before.
pub fn hold_folder(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .access_mode(FILE_LIST_DIRECTORY)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
}

fn set(
    file: &File,
    what: FILE_INFO_BY_HANDLE_CLASS,
    about: *const c_void,
    len: usize,
) -> io::Result<()> {
    // SAFETY: the handle is that of an open file. Both callers give memory of their own that lives
    // through the call, in the form that belongs to `what`, and its length.
    let done = unsafe { SetFileInformationByHandle(file.as_raw_handle(), what, about, len as u32) };
    if done == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}

/// Gives a file that is held another name on the same disk, by its full path in the form of
/// `canonicalize`. One that is there already stays, and it is an error.
pub fn name(file: &File, to: &Path) -> io::Result<()> {
    let name: Vec<u16> = to.as_os_str().encode_wide().chain([0]).collect();
    let begin = offset_of!(FILE_RENAME_INFO, FileName);
    let len = (begin + name.len() * 2).max(size_of::<FILE_RENAME_INFO>());
    // Memory of zeros that begins where a handle may: nothing is replaced, and there is no other folder
    // from which the name is counted.
    let mut about = vec![0_u64; len.div_ceil(8)];
    let form = about.as_mut_ptr().cast::<FILE_RENAME_INFO>();
    // SAFETY: the memory has room for the form and for the whole name after it.
    unsafe {
        (*form).FileNameLength = ((name.len() - 1) * 2) as u32;
        let at = form.cast::<u8>().add(begin).cast::<u16>();
        at.copy_from_nonoverlapping(name.as_ptr(), name.len());
    }
    set(file, FileRenameInfo, about.as_ptr().cast(), len)
}

/// Removes a file that is held, also one that is only for reading.
pub fn remove(file: File) -> io::Result<()> {
    let flags = FILE_DISPOSITION_FLAG_DELETE
        | FILE_DISPOSITION_FLAG_POSIX_SEMANTICS
        | FILE_DISPOSITION_FLAG_IGNORE_READONLY_ATTRIBUTE;
    let about = FILE_DISPOSITION_INFO_EX { Flags: flags };
    let done = set(&file, FileDispositionInfoEx, (&raw const about).cast(), size_of_val(&about));
    let old = [ERROR_INVALID_FUNCTION, ERROR_INVALID_PARAMETER, ERROR_NOT_SUPPORTED];
    match done {
        // Not every disk knows the newer way, such as one on a network.
        Err(e) if e.raw_os_error().is_some_and(|code| old.contains(&(code as u32))) => {
            let about = FILE_DISPOSITION_INFO { DeleteFile: true };
            set(&file, FileDispositionInfo, (&raw const about).cast(), size_of_val(&about))
        }
        done => done,
    }
}

/// While it lives this thread gives way to all others.
pub struct Quiet(i32);

impl Quiet {
    pub fn now() -> Self {
        // SAFETY: the handle stands for this thread, and nothing else is given.
        unsafe {
            let before = GetThreadPriority(GetCurrentThread());
            SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST);
            Self(before)
        }
    }
}

impl Drop for Quiet {
    fn drop(&mut self) {
        // SAFETY: as above.
        unsafe { SetThreadPriority(GetCurrentThread(), self.0) };
    }
}
