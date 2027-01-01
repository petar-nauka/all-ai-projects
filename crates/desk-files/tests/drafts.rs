//! Drafts lie in a folder of their own, one for each file, and come back whole or not at all.
use desk_files::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const LIMITS: DraftLimits = DraftLimits { text: 1000, count: 3, bytes: 3000 };

struct Place {
    _temp: tempfile::TempDir,
    project: PathBuf,
    root: Root,
    folder: PathBuf,
    drafts: Drafts,
}

fn place() -> Place {
    let temp = tempfile::tempdir().unwrap();
    let project = temp.path().join("Проект");
    fs::create_dir(&project).unwrap();
    fs::write(project.join("а.md"), "на диска\r\n").unwrap();
    let root = Root::open(&project).unwrap();
    let folder = temp.path().join("данни/чернови/17");
    let drafts = Drafts::open(&folder, &[&root]).unwrap();
    Place { _temp: temp, project, root, folder, drafts }
}

fn draft(p: &Place, file: &str, text: &str) -> Draft {
    let Opened::Text(on_disk) = p.root.read(Path::new("а.md"), 1000).unwrap() else { panic!() };
    Draft {
        file: file.into(),
        text: text.into(),
        bom: on_disk.bom,
        line_endings: on_disk.line_endings,
        version: on_disk.version,
    }
}

fn write(p: &Place, file: &str, text: &str) -> Result<(), FileError> {
    p.drafts.write(&draft(p, file, text), &LIMITS)
}

fn files(p: &Place) -> Vec<String> {
    p.drafts.list().unwrap().drafts.into_iter().map(|d| d.file).collect()
}

fn on_disk(p: &Place) -> usize {
    fs::read_dir(&p.folder).unwrap().count()
}

#[test]
fn a_draft_comes_back_as_it_was_and_the_project_is_not_touched() {
    let p = place();
    let started = SystemTime::now() - std::time::Duration::from_secs(2);
    for (file, text) in [
        ("Статии/Водород №1.md", "Тя ѝ каза: „да“.\n\n\tвтори ред\n"),
        ("празен.md", ""),
        ("край.md", "\n\ndesk-draft 1\n\u{0}\u{1b}[201~ без нов ред"),
    ] {
        let mut given = draft(&p, file, text);
        given.bom = true;
        p.drafts.write(&given, &LIMITS).unwrap();
        let back = Drafts::open(&p.folder, &[]).unwrap().read(file).unwrap();
        assert_eq!((back.file.as_str(), back.text.as_str(), back.bom), (file, text, true));
        assert_eq!(back.line_endings, LineEndings::CrLf);
        assert_eq!(back.version, given.version);
        assert_eq!(back.version.modified, given.version.modified);
    }
    let all = p.drafts.list().unwrap();
    assert_eq!((all.drafts.len(), all.damaged, all.unreadable), (3, 0, 0));
    assert!(all.drafts.iter().all(|d| d.written >= started));
    assert_eq!(fs::read_dir(&p.project).unwrap().count(), 1);
    assert_eq!(fs::read_to_string(p.project.join("а.md")).unwrap(), "на диска\r\n");
}

#[test]
fn a_file_has_one_draft_and_it_is_removed_by_its_name() {
    let p = place();
    write(&p, "а.md", "едно").unwrap();
    write(&p, "а.md", "две").unwrap();
    write(&p, "А.md", "друг").unwrap();
    assert_eq!((files(&p).len(), on_disk(&p)), (2, 2));
    assert_eq!(p.drafts.read("а.md").unwrap().text, "две");
    p.drafts.remove("а.md").unwrap();
    p.drafts.remove("а.md").unwrap();
    assert!(matches!(p.drafts.read("а.md"), Err(FileError::NotFound)));
    assert_eq!(files(&p), ["А.md"]);
}

#[test]
fn a_write_that_was_cut_off_leaves_the_earlier_draft() {
    let p = place();
    write(&p, "а.md", "цялата").unwrap();
    // What a program that was ended in the middle leaves behind.
    fs::write(p.folder.join(".desk-4000000000-7.tmp"), "desk-dra").unwrap();
    let all = p.drafts.list().unwrap();
    assert_eq!((all.drafts.len(), all.damaged), (1, 0));
    assert_eq!(p.drafts.read("а.md").unwrap().text, "цялата");
    assert_eq!(on_disk(&p), 1, "the half is swept away");
}

#[test]
fn a_damaged_draft_is_told_once_and_set_aside() {
    let p = place();
    write(&p, "добра.md", "добра").unwrap();
    let name = |p: &Place| -> PathBuf {
        let mut all: Vec<_> = fs::read_dir(&p.folder).unwrap().map(|e| e.unwrap().path()).collect();
        all.retain(|f| fs::read_to_string(f).is_ok_and(|t| t.contains("лоша.md")));
        all.pop().unwrap()
    };
    write(&p, "лоша.md", "беше цяла").unwrap();
    let file = name(&p);
    let whole = fs::read(&file).unwrap();
    let half = &whole[..whole.len() / 2];
    let mut other = whole.clone();
    *other.last_mut().unwrap() ^= 1;
    for broken in [half, &other, &whole[..whole.len() - 1], b"", b"\xff\xfe", b"desk-draft 1\n\n"] {
        fs::write(&file, broken).unwrap();
        let all = p.drafts.list().unwrap();
        assert_eq!((all.drafts.len(), all.damaged), (1, 1), "{broken:?}");
        assert_eq!(p.drafts.list().unwrap().damaged, 0, "once");
        assert_eq!(files(&p), ["добра.md"]);
    }
    fs::write(&file, half).unwrap();
    assert!(matches!(p.drafts.read("лоша.md"), Err(FileError::Damaged)));
}

#[test]
fn a_draft_under_the_name_of_another_file_is_damaged() {
    let p = place();
    write(&p, "а.md", "а").unwrap();
    let file = fs::read_dir(&p.folder).unwrap().next().unwrap().unwrap().path();
    fs::rename(&file, file.with_file_name(format!("{}.draft", "0".repeat(32)))).unwrap();
    assert_eq!(p.drafts.list().unwrap().damaged, 1);
}

#[test]
fn over_a_limit_nothing_is_written_and_nothing_is_lost() {
    let p = place();
    write(&p, "а.md", &"a".repeat(1000)).unwrap();
    assert!(matches!(write(&p, "а.md", &"a".repeat(1001)), Err(FileError::TooLarge)));
    assert!(matches!(write(&p, "б.md", &"я".repeat(501)), Err(FileError::TooLarge)), "bytes");
    assert_eq!(p.drafts.read("а.md").unwrap().text.len(), 1000);
    write(&p, "б.md", &"b".repeat(1000)).unwrap();
    assert!(matches!(write(&p, "в.md", &"c".repeat(1000)), Err(FileError::TooMany)), "disk");
    write(&p, "в.md", "c").unwrap();
    assert!(matches!(write(&p, "г.md", "d"), Err(FileError::TooMany)), "count");
    write(&p, "в.md", "друг текст").unwrap();
    assert_eq!((files(&p).len(), on_disk(&p)), (3, 3));
}

#[test]
fn the_folder_is_never_inside_a_project() {
    let p = place();
    let inside = p.project.join("чернови/нова");
    assert!(matches!(Drafts::open(&inside, &[&p.root]), Err(FileError::InsideRoot)));
    assert!(matches!(Drafts::open(&p.project, &[&p.root]), Err(FileError::InsideRoot)));
    assert_eq!(fs::read_dir(&p.project).unwrap().count(), 1, "nothing was made");
}

#[test]
fn a_path_that_leaves_the_project_gets_no_draft() {
    let p = place();
    for file in ["../а.md", r"C:\а.md", "/а.md"] {
        assert!(matches!(write(&p, file, "а"), Err(FileError::OutsideRoot)), "{file}");
    }
    for file in ["", "а\nб.md", "а.md:скрит"] {
        assert!(matches!(write(&p, file, "а"), Err(FileError::BadName)), "{file:?}");
    }
    assert_eq!(on_disk(&p), 0);
}

#[test]
fn removing_all_leaves_what_is_not_a_draft() {
    let p = place();
    write(&p, "а.md", "а").unwrap();
    write(&p, "б.md", "б").unwrap();
    let first = fs::read_dir(&p.folder).unwrap().next().unwrap().unwrap().path();
    fs::write(&first, "повредена").unwrap();
    p.drafts.list().unwrap();
    fs::write(p.folder.join("чуждо.txt"), "").unwrap();
    Drafts::remove_all(&p.folder).unwrap();
    assert_eq!(on_disk(&p), 1);
    fs::remove_file(p.folder.join("чуждо.txt")).unwrap();
    Drafts::remove_all(&p.folder).unwrap();
    assert!(!p.folder.exists(), "an empty folder goes too");
    Drafts::remove_all(&p.folder).unwrap();
}
