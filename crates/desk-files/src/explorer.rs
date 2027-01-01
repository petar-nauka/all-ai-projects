//! A file or a folder, shown in the Explorer of the user.
use std::ffi::OsString;
use std::io;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

/// Opens the folder that holds this one, with it chosen. The path is whole and without `\\?\`.
pub fn show_in_explorer(path: &Path) -> io::Result<()> {
    explorer("/select,", path)
}

/// Opens the Explorer in this folder.
pub fn open_in_explorer(folder: &Path) -> io::Result<()> {
    explorer("", folder)
}

/// Explorer is a program of the user, with no waiting for its end. It ends with 1 also when all is
/// well. It is started by its own path, never by its name: one could lie in a project.
fn explorer(how: &str, path: &Path) -> io::Result<()> {
    let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    Command::new(Path::new(&windows).join("explorer.exe"))
        .raw_arg(line(how, path))
        .spawn()
        .map(drop)
}

/// A path of Windows has no quotation mark in it.
fn line(how: &str, path: &Path) -> OsString {
    let mut line = OsString::from(how);
    line.push("\"");
    line.push(path);
    line.push("\"");
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_with_spaces_and_commas_stays_one() {
        let path = Path::new(r"C:\Мои проекти\цени, нови.xlsx");
        assert_eq!(line("/select,", path), r#"/select,"C:\Мои проекти\цени, нови.xlsx""#);
        assert_eq!(line("", Path::new(r"C:\а б")), r#""C:\а б""#);
    }
}
