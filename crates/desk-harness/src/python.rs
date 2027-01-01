use std::ffi::OsStr;
use std::path::Path;

/// The names that the hook of the templates tries.
const NAMES: [&str; 3] = ["python3.exe", "python.exe", "py.exe"];

/// Whether a Python is on this PATH. It is not started, so its version is not known. Windows puts
/// a `python.exe` of its own there that only opens the Store: it lies among the names of apps, and
/// beside a real one of the Store there is its folder.
pub fn is_python(path: &OsStr) -> bool {
    std::env::split_paths(path).filter(|folder| folder.is_absolute()).any(|folder| {
        NAMES
            .iter()
            .any(|name| folder.join(name).symlink_metadata().is_ok_and(|file| !file.is_dir()))
            && (!of_apps(&folder) || is_from_store(&folder))
    })
}

fn of_apps(folder: &Path) -> bool {
    folder.file_name().is_some_and(|name| name.eq_ignore_ascii_case("WindowsApps"))
}

fn is_from_store(folder: &Path) -> bool {
    folder.read_dir().is_ok_and(|mut all| {
        all.any(|one| {
            one.is_ok_and(|one| {
                one.file_name().to_string_lossy().starts_with("PythonSoftwareFoundation.Python")
            })
        })
    })
}
