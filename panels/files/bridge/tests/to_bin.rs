//! The two calls for deleting, with a folder in place of the Recycle Bin.
use desk_files::{Bin, FileError, NotTaken};
use desk_files_bridge::*;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

struct StandIn(PathBuf);

impl Bin for StandIn {
    fn take(&self, path: &Path) -> Result<(), NotTaken> {
        let to = self.0.join(path.file_name().unwrap());
        fs::rename(path, to).map_err(|e| NotTaken::Failed(e.into()))
    }
}

struct Says(fn() -> NotTaken);

impl Bin for Says {
    fn take(&self, _: &Path) -> Result<(), NotTaken> {
        Err(self.0())
    }
}

struct Place {
    _temp: TempDir,
    dir: PathBuf,
    files: Files,
    root: u32,
    bin: StandIn,
}

fn place() -> Place {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("Проект");
    fs::create_dir_all(dir.join("Архив/Стари")).unwrap();
    fs::create_dir(temp.path().join("кошче")).unwrap();
    fs::write(dir.join("а.md"), "а").unwrap();
    fs::write(dir.join("Архив/Стари/б.md"), "б").unwrap();
    let files = Files::default();
    let root = files.allow(&dir).unwrap();
    let bin = StandIn(temp.path().join("кошче"));
    Place { _temp: temp, dir, files, root, bin }
}

fn code<T: std::fmt::Debug>(answer: Result<T, Stopped>) -> &'static str {
    answer.unwrap_err().code
}

#[test]
fn a_folder_is_asked_about_and_goes() {
    let p = place();
    let goes = p.files.what_goes(p.root, "Архив").unwrap();
    assert_eq!(goes, Going { kind: What::Folder, files: 1, folders: 1, links: 0 });
    p.files.to_bin(p.root, "Архив", goes, &p.bin).unwrap();
    assert!(p.bin.0.join("Архив/Стари/б.md").exists() && !p.dir.join("Архив").exists());
}

#[test]
fn another_open_project_stays() {
    let p = place();
    let inner = p.files.allow(&p.dir.join("Архив/Стари")).unwrap();
    assert_eq!(code(p.files.what_goes(p.root, "Архив")), "kept");
    p.files.forget(inner);
    assert!(p.files.what_goes(p.root, "Архив").is_ok());
}

#[test]
fn each_refusal_has_its_code_and_its_place() {
    let p = place();
    let goes = p.files.what_goes(p.root, "а.md").unwrap();
    let ask = |says| code(p.files.to_bin(p.root, "а.md", goes, &Says(says)));
    assert_eq!(ask(|| NotTaken::NoBin), "noBin");
    assert_eq!(ask(|| NotTaken::TooLong), "pathTooLong");
    assert_eq!(ask(|| NotTaken::Unsure), "unsure");
    assert_eq!(ask(|| NotTaken::Failed(FileError::AccessDenied)), "accessDenied");

    assert_eq!(code(p.files.what_goes(p.root, "")), "kept");
    assert_eq!(code(p.files.what_goes(p.root, "../кошче")), "outsideRoot");
    assert_eq!(code(p.files.what_goes(p.root + 1, "а.md")), "unknownRoot");
    assert_eq!(code(p.files.to_bin(p.root + 1, "а.md", goes, &p.bin)), "unknownRoot");

    let other = Going { files: 2, ..goes };
    let stopped = p.files.to_bin(p.root, "а.md", other, &p.bin).unwrap_err();
    assert_eq!((stopped.code, stopped.goes), ("changed", Some(goes)));

    let folder = p.files.what_goes(p.root, "Архив").unwrap();
    let mut rights = fs::metadata(p.dir.join("Архив/Стари/б.md")).unwrap().permissions();
    rights.set_readonly(true);
    fs::set_permissions(p.dir.join("Архив/Стари/б.md"), rights.clone()).unwrap();
    let stopped = p.files.to_bin(p.root, "Архив", folder, &p.bin).unwrap_err();
    assert_eq!((stopped.code, stopped.path.as_deref()), ("readOnly", Some("Архив/Стари/б.md")));
    #[allow(clippy::permissions_set_readonly_false)] // Windows only
    rights.set_readonly(false);
    fs::set_permissions(p.dir.join("Архив/Стари/б.md"), rights).unwrap();
    assert!(p.dir.join("а.md").exists() && p.dir.join("Архив").exists());
}
