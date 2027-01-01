//! The Recycle Bin of Windows.
//!
//! No test and no trial calls `WindowsBin::take`: what it takes lands in the bin of the user. The
//! tests below look at everything up to the one line that starts the work, and at what is made of
//! each answer.
use desk_files::{Bin, FileError, NotTaken};
use std::ffi::OsStr;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoCreateInstance, CoInitializeEx,
    CoUninitialize,
};
use windows::Win32::UI::Shell::*;
use windows_core::{Error, HRESULT, PCWSTR, Ref, Result as Done, implement};

const E_ABORT: HRESULT = HRESULT(0x8000_4004_u32 as i32);

/// Each says that a doubt ends in nothing deleted. The first five: into the bin, for `Ctrl+Z` in
/// Explorer too, no window of Windows, a stop at the first error, and Windows asks if it is about
/// to delete for good after all. The last: `а.html` goes without its folder `а_files`, which the
/// question does not name.
const FLAGS: FILEOPERATION_FLAGS = FILEOPERATION_FLAGS(
    FOFX_RECYCLEONDELETE.0
        | FOFX_ADDUNDORECORD.0
        | FOF_NO_UI.0
        | FOFX_EARLYFAILURE.0
        | FOF_WANTNUKEWARNING.0
        | FOF_NO_CONNECTED_ELEMENTS.0,
);

/// The longest path that the shell takes.
const LONGEST: usize = 259;

/// Puts things in the Recycle Bin of the user, and never deletes for good.
#[derive(Debug, Default, Clone, Copy)]
pub struct WindowsBin;

impl Bin for WindowsBin {
    fn take(&self, path: &Path) -> Result<(), NotTaken> {
        let path = shell_path(path)?;
        // The interface works only on a thread that is an apartment of its own.
        let broken = || NotTaken::Failed(FileError::Other(io::Error::other("bin")));
        std::thread::Builder::new()
            .name("desk-files-bin".into())
            .spawn(move || in_apartment(|| recycle(&path), failed))
            .map_err(|e| NotTaken::Failed(e.into()))?
            .join()
            .unwrap_or_else(|_| Err(broken()))
    }
}

/// Ends with a zero.
fn shell_path(path: &Path) -> Result<Vec<u16>, NotTaken> {
    let wide: Vec<u16> = OsStr::new(path).encode_wide().collect();
    if wide.len() > LONGEST {
        return Err(NotTaken::TooLong);
    }
    Ok(wide.into_iter().chain([0]).collect())
}

/// On a thread that is new. `failed` says what an apartment that could not be made is.
pub(crate) fn in_apartment<T, E>(
    work: impl FnOnce() -> Result<T, E>,
    failed: impl FnOnce(Error) -> E,
) -> Result<T, E> {
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            // SAFETY: made only after the call that this one answers.
            unsafe { CoUninitialize() }
        }
    }
    // SAFETY: the thread is new, and everything made in it is dropped before the apartment.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }
        .ok()
        .map_err(failed)?;
    let _apartment = Apartment;
    work()
}

/// The one place that starts the work.
fn recycle(path: &[u16]) -> Result<(), NotTaken> {
    let told = Arc::<Mutex<Told>>::default();
    let operation = prepare(path, &told).map_err(failed)?;
    // SAFETY: the operation was made in this apartment.
    let (done, aborted) =
        unsafe { (operation.PerformOperations(), operation.GetAnyOperationsAborted()) };
    let told = *told.lock().unwrap_or_else(PoisonError::into_inner);
    verdict(told, done, aborted.is_ok_and(|yes| !yes.as_bool()))
}

/// Everything but the start. Nothing on the disk is touched here.
fn prepare(path: &[u16], told: &Arc<Mutex<Told>>) -> Done<IFileOperation> {
    let watcher: IFileOperationProgressSink = Watcher(told.clone()).into();
    // SAFETY: `path` ends with a zero and lives until the call returns.
    unsafe {
        let operation: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
        operation.SetOperationFlags(FLAGS)?;
        let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(path.as_ptr()), None)?;
        operation.DeleteItem(&item, &watcher)?;
        Ok(operation)
    }
}

/// What Windows said about the thing while it worked.
#[derive(Debug, Default, Clone, Copy)]
struct Told {
    /// It was about to delete for good, and was stopped.
    no_bin: bool,
    error: Option<HRESULT>,
    /// Windows named the thing that now lies in the bin.
    in_bin: bool,
    /// Something was deleted and is not in the bin.
    lost: bool,
}

/// Windows asks it before each deletion, and tells it afterwards.
#[implement(IFileOperationProgressSink)]
struct Watcher(Arc<Mutex<Told>>);

impl Watcher {
    fn note(&self, what: impl FnOnce(&mut Told)) {
        what(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner));
    }
}

#[allow(non_snake_case)]
impl IFileOperationProgressSink_Impl for Watcher_Impl {
    /// Without this mark the thing would not go to the bin. An error here ends the operation.
    fn PreDeleteItem(&self, flags: u32, _: Ref<IShellItem>) -> Done<()> {
        if flags & TSF_DELETE_RECYCLE_IF_POSSIBLE.0 as u32 != 0 {
            return Ok(());
        }
        self.note(|told| told.no_bin = true);
        Err(E_ABORT.into())
    }

    fn PostDeleteItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        answer: HRESULT,
        now: Ref<IShellItem>,
    ) -> Done<()> {
        self.note(|told| match (answer.is_ok(), now.is_some()) {
            (false, _) => told.error = Some(answer),
            (true, true) => told.in_bin = true,
            (true, false) => told.lost = true,
        });
        Ok(())
    }

    fn StartOperations(&self) -> Done<()> {
        Ok(())
    }
    fn FinishOperations(&self, _: HRESULT) -> Done<()> {
        Ok(())
    }
    fn UpdateProgress(&self, _: u32, _: u32) -> Done<()> {
        Ok(())
    }
    fn ResetTimer(&self) -> Done<()> {
        Ok(())
    }
    fn PauseTimer(&self) -> Done<()> {
        Ok(())
    }
    fn ResumeTimer(&self) -> Done<()> {
        Ok(())
    }

    // Nothing is renamed, moved, copied or made here. If Windows means to, it stops.
    fn PreRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Done<()> {
        Err(E_ABORT.into())
    }
    fn PostRenameItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        _: &PCWSTR,
        _: HRESULT,
        _: Ref<IShellItem>,
    ) -> Done<()> {
        Ok(())
    }
    fn PreMoveItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> Done<()> {
        Err(E_ABORT.into())
    }
    fn PostMoveItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        _: Ref<IShellItem>,
        _: &PCWSTR,
        _: HRESULT,
        _: Ref<IShellItem>,
    ) -> Done<()> {
        Ok(())
    }
    fn PreCopyItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> Done<()> {
        Err(E_ABORT.into())
    }
    fn PostCopyItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        _: Ref<IShellItem>,
        _: &PCWSTR,
        _: HRESULT,
        _: Ref<IShellItem>,
    ) -> Done<()> {
        Ok(())
    }
    fn PreNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Done<()> {
        Err(E_ABORT.into())
    }
    fn PostNewItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        _: &PCWSTR,
        _: &PCWSTR,
        _: u32,
        _: HRESULT,
        _: Ref<IShellItem>,
    ) -> Done<()> {
        Ok(())
    }
}

/// It went to the bin only if Windows named it there and nothing speaks against it.
fn verdict(told: Told, done: Done<()>, whole: bool) -> Result<(), NotTaken> {
    if told.lost {
        return Err(NotTaken::Unsure);
    }
    if told.no_bin {
        return Err(NotTaken::NoBin);
    }
    if let Some(error) = told.error.or(done.err().map(|e| e.code())) {
        return Err(failed(error.into()));
    }
    match (told.in_bin, whole) {
        (true, true) => Ok(()),
        (true, false) => Err(failed(E_ABORT.into())),
        (false, _) => Err(NotTaken::Unsure),
    }
}

/// The copy engine of the shell has numbers of its own for what the disk also has.
fn failed(error: Error) -> NotTaken {
    let code = error.code();
    NotTaken::Failed(match code {
        COPYENGINE_E_RECYCLE_FORCE_NUKE
        | COPYENGINE_E_RECYCLE_SIZE_TOO_BIG
        | COPYENGINE_E_RECYCLE_BIN_NOT_FOUND => return NotTaken::NoBin,
        COPYENGINE_E_RECYCLE_PATH_TOO_LONG | COPYENGINE_E_PATH_TOO_DEEP_SRC => {
            return NotTaken::TooLong;
        }
        COPYENGINE_E_SHARING_VIOLATION_SRC => FileError::Locked,
        COPYENGINE_E_ACCESS_DENIED_SRC | COPYENGINE_E_REQUIRES_ELEVATION => FileError::AccessDenied,
        COPYENGINE_E_ACCESSDENIED_READONLY => FileError::ReadOnly,
        COPYENGINE_E_PATH_NOT_FOUND_SRC => FileError::NotFound,
        // 0x8007 in front: an error of the disk, in the shape of the shell.
        _ if code.0 as u32 >> 16 == 0x8007 => io::Error::from_raw_os_error(code.0 & 0xffff).into(),
        _ => FileError::Other(io::Error::other(format!("0x{:08X}", code.0))),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const E_FAIL: HRESULT = HRESULT(0x8000_4005_u32 as i32);

    fn watcher() -> (IFileOperationProgressSink, Arc<Mutex<Told>>) {
        let told = Arc::<Mutex<Told>>::default();
        (Watcher(told.clone()).into(), told)
    }

    /// Called as Windows calls it, through its table of functions.
    #[test]
    fn a_thing_that_would_not_go_to_the_bin_stops_the_operation() {
        let (sink, told) = watcher();
        for flags in [0, 0x1, 0x40, 0xf7f] {
            let answer = unsafe { sink.PreDeleteItem(flags, None) };
            assert_eq!(answer.unwrap_err().code(), E_ABORT, "{flags:x}");
        }
        assert!(told.lock().unwrap().no_bin);
        let (sink, told) = watcher();
        for flags in [0x80, 0x8c1] {
            unsafe { sink.PreDeleteItem(flags, None) }.unwrap();
        }
        assert!(!told.lock().unwrap().no_bin);
        // Deleted, and Windows names nothing in the bin.
        unsafe { sink.PostDeleteItem(0x80, None, HRESULT(0), None) }.unwrap();
        assert!(told.lock().unwrap().lost);
        unsafe { sink.PostDeleteItem(0x80, None, E_FAIL, None) }.unwrap();
        assert_eq!(told.lock().unwrap().error, Some(E_FAIL));
        assert!(unsafe { sink.PreMoveItem(0x80, None, None, None) }.is_err());
    }

    /// Everything but the line that starts the work: the interface, the marks, a path with
    /// Cyrillic letters and spaces. The file is where it was.
    #[test]
    fn the_operation_is_ready_and_not_started() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("Проба с интервали.md");
        std::fs::write(&file, "мое").unwrap();
        let ready = |path: &Path| {
            let path = shell_path(path).unwrap();
            std::thread::spawn(move || {
                in_apartment(|| prepare(&path, &Arc::default()).map(drop).map_err(failed), failed)
            })
            .join()
            .unwrap()
        };
        ready(&file).unwrap();
        ready(temp.path()).unwrap();
        assert!(matches!(
            ready(&temp.path().join("няма.md")),
            Err(NotTaken::Failed(FileError::NotFound))
        ));
        assert_eq!(std::fs::read_to_string(file).unwrap(), "мое");
    }

    #[test]
    fn only_a_thing_that_is_named_in_the_bin_went_there() {
        let good = Told { in_bin: true, ..Told::default() };
        let error = || -> Done<()> { Err(E_FAIL.into()) };
        assert!(verdict(good, Ok(()), true).is_ok());
        for (told, done, whole) in [
            (Told::default(), Ok(()), true),
            (Told { lost: true, ..good }, Ok(()), true),
            (Told { lost: true, no_bin: true, ..good }, error(), false),
        ] {
            assert!(matches!(verdict(told, done, whole), Err(NotTaken::Unsure)), "{told:?}");
        }
        let stopped = Told { no_bin: true, ..Told::default() };
        assert!(matches!(verdict(stopped, error(), false), Err(NotTaken::NoBin)));
        assert!(matches!(verdict(stopped, Ok(()), true), Err(NotTaken::NoBin)));
        for (told, done, whole) in [
            (Told::default(), error(), true),
            (good, Ok(()), false),
            (Told { error: Some(E_FAIL), ..good }, Ok(()), true),
        ] {
            assert!(matches!(verdict(told, done, whole), Err(NotTaken::Failed(_))), "{told:?}");
        }
    }

    #[test]
    fn the_errors_of_the_shell_get_the_words_of_the_disk() {
        let of = |code| failed(Error::from(code));
        assert!(matches!(of(COPYENGINE_E_RECYCLE_SIZE_TOO_BIG), NotTaken::NoBin));
        assert!(matches!(of(COPYENGINE_E_RECYCLE_PATH_TOO_LONG), NotTaken::TooLong));
        for (code, locked) in
            [(COPYENGINE_E_SHARING_VIOLATION_SRC, true), (HRESULT(0x8007_0020_u32 as i32), true)]
        {
            assert_eq!(matches!(of(code), NotTaken::Failed(FileError::Locked)), locked);
        }
        assert!(matches!(
            of(HRESULT(0x8007_0005_u32 as i32)),
            NotTaken::Failed(FileError::AccessDenied)
        ));
        assert!(matches!(of(E_FAIL), NotTaken::Failed(FileError::Other(_))));
        let long = "а".repeat(LONGEST + 1);
        assert!(matches!(shell_path(Path::new(&long)), Err(NotTaken::TooLong)));
    }

    #[test]
    fn the_marks_ask_for_the_bin_and_leave_the_folder_of_a_page() {
        for (mark, set) in [
            (FOFX_RECYCLEONDELETE, true),
            (FOFX_EARLYFAILURE, true),
            (FOF_NO_CONNECTED_ELEMENTS, true),
            (FOFX_SHOWELEVATIONPROMPT, false),
        ] {
            assert_eq!(FLAGS.0 & mark.0 != 0, set, "{mark:?}");
        }
    }
}
