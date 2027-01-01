//! What goes to the Recycle Bin and what is refused. The bin here is a folder that each test
//! makes: this library knows no other, so nothing here can reach the one of Windows.
use desk_files::*;
use std::cell::RefCell;
use std::fs::{self, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

/// Takes a thing as Windows does, by moving it whole.
struct StandIn {
    folder: PathBuf,
    asked: RefCell<Vec<PathBuf>>,
}

impl Bin for StandIn {
    fn take(&self, path: &Path) -> Result<(), NotTaken> {
        self.asked.borrow_mut().push(path.into());
        let to = self.folder.join(path.file_name().unwrap());
        fs::rename(path, to).map_err(|e| NotTaken::Failed(e.into()))
    }
}

/// Answers with an error, after it did something of its own.
struct Refuses<F: Fn(&Path) -> NotTaken>(F);

impl<F: Fn(&Path) -> NotTaken> Bin for Refuses<F> {
    fn take(&self, path: &Path) -> Result<(), NotTaken> {
        Err((self.0)(path))
    }
}

struct Place {
    _temp: tempfile::TempDir,
    dir: PathBuf,
    root: Root,
    bin: StandIn,
}

/// `Проект` with `а.md`, a page with the folder that a browser saves beside it, and `Архив` with
/// two files, one of them in a folder of its own. Beside it `чуждо` with one file, and the bin.
fn place() -> Place {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("Проект");
    let bin = temp.path().join("кошче");
    for folder in [&dir.join("Архив/Стари"), &dir.join("Страница_files"), &bin] {
        fs::create_dir_all(folder).unwrap();
    }
    fs::create_dir(temp.path().join("чуждо")).unwrap();
    for (file, words) in [
        ("Проект/а.md", "а"),
        ("Проект/Страница.html", "<p>"),
        ("Проект/Страница_files/стил.css", "p{}"),
        ("Проект/Архив/б.md", "б"),
        ("Проект/Архив/Стари/в.md", "в"),
        ("чуждо/чужд.md", "чуждо"),
    ] {
        fs::write(temp.path().join(file), words).unwrap();
    }
    let root = Root::open(&dir).unwrap();
    let bin = StandIn { folder: bin, asked: RefCell::default() };
    Place { _temp: temp, dir, root, bin }
}

impl Place {
    fn outside(&self) -> PathBuf {
        self.dir.with_file_name("чуждо")
    }

    /// The question and the press after it.
    fn delete(&self, path: &str) -> Result<(), NotGone> {
        let goes = self.root.what_goes(p(path), &[])?;
        self.root.to_bin(p(path), &goes, &[], &self.bin)
    }

    /// Nothing was asked of the bin, and everything is where it was.
    fn untouched(&self) {
        assert!(self.bin.asked.borrow().is_empty(), "{:?}", self.bin.asked);
        for file in ["а.md", "Архив/б.md", "Архив/Стари/в.md"] {
            assert!(self.dir.join(file).exists(), "{file}");
        }
        assert_eq!(fs::read_to_string(self.outside().join("чужд.md")).unwrap(), "чуждо");
    }
}

fn p(s: &str) -> &Path {
    Path::new(s)
}

fn goes(kind: Kind, files: usize, folders: usize, links: usize) -> Goes {
    Goes { kind, files, folders, links }
}

fn junction(link: &Path, target: &Path) {
    let made = std::process::Command::new("cmd")
        .args(["/d", "/c", "mklink", "/J"])
        .args([link, target])
        .output()
        .unwrap();
    assert!(made.status.success(), "the junction was not made");
}

macro_rules! refused {
    ($call:expr, $error:pat) => {
        match $call {
            Err($error) => {}
            other => panic!("expected {}, got {other:?}", stringify!($error)),
        }
    };
}

#[test]
fn a_file_goes_whole_and_alone() {
    let t = place();
    assert_eq!(t.root.what_goes(p("Страница.html"), &[]).unwrap(), goes(Kind::File, 1, 0, 0));
    t.delete("Страница.html").unwrap();
    assert_eq!(fs::read_to_string(t.bin.folder.join("Страница.html")).unwrap(), "<p>");
    assert!(!t.dir.join("Страница.html").exists());
    assert!(t.dir.join("Страница_files/стил.css").exists());
}

/// The shell of Windows does not know the form with `\\?\` in front.
#[test]
fn the_bin_gets_the_path_as_other_programs_write_it() {
    let t = place();
    t.delete("Архив/б.md").unwrap();
    let asked = t.bin.asked.borrow();
    let path = asked[0].to_str().unwrap();
    assert!(!path.starts_with(r"\\") && path.ends_with(r"Проект\Архив\б.md"), "{path}");
}

#[test]
fn a_folder_goes_with_all_that_is_in_it() {
    let t = place();
    assert_eq!(t.root.what_goes(p("Архив"), &[]).unwrap(), goes(Kind::Folder, 2, 1, 0));
    t.delete("Архив").unwrap();
    assert_eq!(fs::read_to_string(t.bin.folder.join("Архив/Стари/в.md")).unwrap(), "в");
    assert!(!t.dir.join("Архив").exists());
    assert!(t.dir.join("а.md").exists());
}

#[test]
fn an_empty_folder_goes_too() {
    let t = place();
    fs::create_dir(t.dir.join("Празна")).unwrap();
    assert_eq!(t.root.what_goes(p("Празна"), &[]).unwrap(), goes(Kind::Folder, 0, 0, 0));
    t.delete("Празна").unwrap();
    assert!(t.bin.folder.join("Празна").is_dir());
}

#[test]
fn a_link_goes_as_a_link() {
    let t = place();
    junction(&t.dir.join("навън"), &t.outside());
    assert_eq!(t.root.what_goes(p("навън"), &[]).unwrap(), goes(Kind::Link, 0, 0, 1));
    t.delete("навън").unwrap();
    assert!(fs::symlink_metadata(t.dir.join("навън")).is_err());
    assert_eq!(fs::read_to_string(t.outside().join("чужд.md")).unwrap(), "чуждо");
}

#[test]
fn a_link_in_a_folder_is_counted_and_not_entered() {
    let t = place();
    junction(&t.dir.join("Архив").join("навън"), &t.outside());
    assert_eq!(t.root.what_goes(p("Архив"), &[]).unwrap(), goes(Kind::Folder, 2, 1, 1));
    t.delete("Архив").unwrap();
    assert_eq!(fs::read_to_string(t.outside().join("чужд.md")).unwrap(), "чуждо");
}

#[test]
fn nothing_outside_the_project_is_reached() {
    let t = place();
    junction(&t.dir.join("навън"), &t.outside());
    let whole = t.outside().join("чужд.md");
    for bad in ["../чуждо/чужд.md", r"Архив\..\..\чуждо", "навън/чужд.md", whole.to_str().unwrap()]
    {
        refused!(t.root.what_goes(p(bad), &[]), NotGone::Not(FileError::OutsideRoot));
        let asked = goes(Kind::File, 1, 0, 0);
        let answer = t.root.to_bin(p(bad), &asked, &[], &t.bin);
        refused!(answer, NotGone::Not(FileError::OutsideRoot));
    }
    t.untouched();
}

#[test]
fn a_project_and_its_git_folder_stay() {
    let t = place();
    fs::create_dir_all(t.dir.join(".git/objects")).unwrap();
    fs::create_dir(t.dir.join("Архив/.GIT")).unwrap();
    for kept in ["", ".", ".git", "Архив/.GIT"] {
        refused!(t.root.what_goes(p(kept), &[]), NotGone::Kept);
        let asked = goes(Kind::Folder, 0, 1, 0);
        refused!(t.root.to_bin(p(kept), &asked, &[], &t.bin), NotGone::Kept);
    }
    // Another open project lies in it.
    let other = Root::open(&t.dir.join("Архив/Стари")).unwrap();
    for kept in ["Архив", "Архив/Стари"] {
        refused!(t.root.what_goes(p(kept), std::slice::from_ref(&other)), NotGone::Kept);
    }
    assert!(t.root.what_goes(p("Архив/Стари/в.md"), &[other]).is_ok());
    t.untouched();
}

/// `GIT~1` is another name of the same folder, on drives that make short names.
#[test]
fn a_short_name_does_not_hide_a_git_folder() {
    let t = place();
    fs::create_dir(t.dir.join(".git")).unwrap();
    if !t.dir.join("GIT~1").exists() {
        return eprintln!("NOT RUN: this drive makes no short names");
    }
    refused!(t.root.what_goes(p("GIT~1"), &[]), NotGone::Kept);
}

/// The shell would take `а.md.` for `а.md` and delete another file.
#[test]
fn a_name_that_the_shell_reads_as_another_is_refused() {
    let t = place();
    let whole = t.dir.canonicalize().unwrap();
    fs::write(whole.join("а.md."), "друг").unwrap();
    fs::create_dir(whole.join("Архив ")).unwrap();
    fs::write(whole.join("Архив /б.md".replace('/', r"\")), "друг").unwrap();
    for bad in ["а.md.", "Архив /б.md"] {
        refused!(t.delete(bad), NotGone::Not(FileError::BadName));
    }
    t.untouched();
}

#[test]
fn what_is_not_there_is_said() {
    let t = place();
    refused!(t.root.what_goes(p("няма.md"), &[]), NotGone::Not(FileError::NotFound));
    refused!(t.root.what_goes(p("няма/а.md"), &[]), NotGone::Not(FileError::FolderGone));
}

#[test]
fn a_file_that_another_program_holds_stays() {
    let t = place();
    let hold =
        |file: &str| OpenOptions::new().read(true).share_mode(1).open(t.dir.join(file)).unwrap();
    let held = hold("а.md");
    refused!(t.delete("а.md"), NotGone::Not(FileError::Locked));
    drop(held);
    let held = hold("Архив/Стари/в.md");
    match t.delete("Архив") {
        Err(NotGone::Inside { path, why }) if matches!(*why, FileError::Locked) => {
            assert_eq!(path, p(r"Архив\Стари\в.md"));
        }
        other => panic!("{other:?}"),
    }
    t.untouched();
    drop(held);
    t.delete("Архив").unwrap();
}

#[test]
fn a_file_that_may_not_be_changed_stays() {
    let t = place();
    let only_read = |file: &str, yes: bool| {
        let mut rights = fs::metadata(t.dir.join(file)).unwrap().permissions();
        rights.set_readonly(yes);
        fs::set_permissions(t.dir.join(file), rights).unwrap();
    };
    only_read("а.md", true);
    only_read("Архив/б.md", true);
    refused!(t.delete("а.md"), NotGone::Not(FileError::ReadOnly));
    match t.delete("Архив") {
        Err(NotGone::Inside { path, why }) if matches!(*why, FileError::ReadOnly) => {
            assert_eq!(path, p(r"Архив\б.md"));
        }
        other => panic!("{other:?}"),
    }
    t.untouched();
    only_read("а.md", false);
    only_read("Архив/б.md", false);
}

/// The question named two files. Three are not taken on it.
#[test]
fn only_what_the_question_named_goes() {
    let t = place();
    let asked = t.root.what_goes(p("Архив"), &[]).unwrap();
    fs::write(t.dir.join("Архив/нов.md"), "нов").unwrap();
    match t.root.to_bin(p("Архив"), &asked, &[], &t.bin) {
        Err(NotGone::Changed(now)) => assert_eq!(now, goes(Kind::Folder, 3, 1, 0)),
        other => panic!("{other:?}"),
    }
    t.untouched();
}

#[test]
fn without_a_bin_nothing_is_deleted() {
    let t = place();
    for path in ["а.md", "Архив"] {
        let goes = t.root.what_goes(p(path), &[]).unwrap();
        let none = Refuses(|_: &Path| NotTaken::NoBin);
        refused!(t.root.to_bin(p(path), &goes, &[], &none), NotGone::NoBin);
        let long = Refuses(|_: &Path| NotTaken::TooLong);
        refused!(t.root.to_bin(p(path), &goes, &[], &long), NotGone::TooLong);
        let failed = Refuses(|_: &Path| NotTaken::Failed(FileError::AccessDenied));
        let answer = t.root.to_bin(p(path), &goes, &[], &failed);
        refused!(answer, NotGone::Not(FileError::AccessDenied));
    }
    t.untouched();
}

#[test]
fn a_folder_that_went_in_part_is_told_with_what_is_left() {
    let t = place();
    let goes_now = t.root.what_goes(p("Архив"), &[]).unwrap();
    let to = t.bin.folder.join("б.md");
    let half = Refuses(|path: &Path| {
        fs::rename(path.join("б.md"), &to).unwrap();
        NotTaken::Failed(FileError::AccessDenied)
    });
    match t.root.to_bin(p("Архив"), &goes_now, &[], &half) {
        Err(NotGone::Partly(left)) => assert_eq!(left, goes(Kind::Folder, 1, 1, 0)),
        other => panic!("{other:?}"),
    }
}

/// It is gone, and Windows did not say that it lies in the bin.
#[test]
fn what_is_gone_without_a_word_is_not_called_deleted() {
    let t = place();
    for answer in [NotTaken::Unsure, NotTaken::NoBin] {
        fs::write(t.dir.join("г.md"), "г").unwrap();
        let goes = t.root.what_goes(p("г.md"), &[]).unwrap();
        let answer = RefCell::new(Some(answer));
        let away = Refuses(|path: &Path| {
            fs::rename(path, t.bin.folder.join("г.md")).unwrap();
            answer.take().unwrap()
        });
        refused!(t.root.to_bin(p("г.md"), &goes, &[], &away), NotGone::Unsure);
    }
}

#[test]
fn a_watched_folder_can_go() {
    let t = place();
    let all = ["", "Архив", "Архив/Стари", "Архив/б.md"];
    let what = all.map(|path| Watched { path: path.into(), seen: None });
    let mut watch = t.root.watch(what.into()).unwrap();
    watch.look();
    t.delete("Архив").unwrap();
    watch.look();
    let gone: Vec<_> = watch.look().into_iter().filter(|c| c.now.is_none()).collect();
    assert_eq!(gone.len(), 3, "{gone:?}");
}
