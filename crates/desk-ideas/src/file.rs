//! The Markdown file of a project that the user has chosen for its ideas.

use crate::item::{self, Item};
use desk_files::{Drafts, FileError, LineEndings, Opened, Root, TextFile, WhyViewOnly};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// In bytes. A longer file is no list of ideas, and each writing makes it anew.
const LARGEST: u64 = 1024 * 1024;
/// How many times it is read again when somebody writes in it at the same moment.
const TRIES: usize = 3;

/// Why the file does not take an idea. The words are for the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Why {
    NoRight,
    /// The file, its folder or the disk.
    Gone,
    /// It is open in the editor of the program with a text that is not saved.
    Unsaved,
    NotText,
    TooLarge,
    DiskFull,
    /// Another program holds it, or changes it all the time.
    Busy,
    /// Only `.md`.
    NotMarkdown,
    /// The name cannot be used, or it leads out of the project.
    BadName,
    /// A new file with the name of one that is there.
    Taken,
    Other,
}

impl From<FileError> for Why {
    fn from(e: FileError) -> Self {
        match e {
            FileError::ReadOnly | FileError::AccessDenied => Self::NoRight,
            FileError::NotFound | FileError::FolderGone | FileError::NotAFolder => Self::Gone,
            FileError::NotUtf8 | FileError::NotAFile => Self::NotText,
            FileError::TooLarge => Self::TooLarge,
            FileError::DiskFull => Self::DiskFull,
            FileError::Locked | FileError::Conflict { .. } => Self::Busy,
            FileError::OutsideRoot | FileError::BadName => Self::BadName,
            FileError::AlreadyExists => Self::Taken,
            _ => Self::Other,
        }
    }
}

/// What stands in the file now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InFile {
    pub items: Vec<Item>,
    /// There is a text in it that is no idea of the program.
    pub other: bool,
}

/// By the name alone.
pub fn is_markdown(file: &Path) -> Result<(), Why> {
    let ends = file.extension().is_some_and(|e| e.eq_ignore_ascii_case("md"));
    ends.then_some(()).ok_or(Why::NotMarkdown)
}

fn open(root: &Root, file: &Path) -> Result<TextFile, Why> {
    is_markdown(file)?;
    match root.read(file, LARGEST)? {
        Opened::Text(text) => Ok(text),
        Opened::ViewOnly(WhyViewOnly::NotUtf8) => Err(Why::NotText),
        Opened::ViewOnly(WhyViewOnly::TooLarge { .. }) => Err(Why::TooLarge),
    }
}

pub fn list(root: &Root, file: &Path) -> Result<InFile, Why> {
    let (items, other) = item::read(&open(root, file)?.text);
    Ok(InFile { items, other })
}

/// Makes an empty one. It replaces nothing.
pub fn make(root: &Root, file: &Path) -> Result<(), Why> {
    is_markdown(file)?;
    root.create_text(file, "", false, LineEndings::Lf)?;
    Ok(())
}

/// Reads it anew, gives its text for a change, and saves only over what it has read. Nothing from
/// `change` leaves the file as it is.
fn change(
    root: &Root,
    file: &Path,
    change: impl Fn(&str) -> Option<String>,
    mut read: impl FnMut(),
) -> Result<bool, Why> {
    for _ in 0..TRIES {
        let now = open(root, file)?;
        read();
        let Some(new) = change(&now.text) else { return Ok(false) };
        if new.len() as u64 > LARGEST {
            return Err(Why::TooLarge);
        }
        match root.save(file, &now.version, &new) {
            Ok(_) => return Ok(true),
            Err(FileError::Conflict { .. }) => {}
            Err(e) => return Err(e.into()),
        }
    }
    Err(Why::Busy)
}

/// At the end of the file. It is good only when all of them were read there afterwards.
pub fn add(root: &Root, file: &Path, items: &[Item]) -> Result<(), Why> {
    add_with(root, file, items, || {})
}

/// `read` is called after each reading.
fn add_with(root: &Root, file: &Path, items: &[Item], read: impl FnMut()) -> Result<(), Why> {
    change(root, file, |text| Some(item::with(text, items)), read)?;
    let there = list(root, file)?.items;
    items.iter().all(|item| there.contains(item)).then_some(()).ok_or(Why::Busy)
}

/// Whether it stood there as it was written, and is gone now.
pub fn take_out(root: &Root, file: &Path, item: &Item) -> Result<bool, Why> {
    change(root, file, |text| item::without(text, item), || {})
}

/// Whether the program keeps a text for this file that is not saved. `drafts` is where those of
/// the project are; nothing is made there. What cannot be read counts as one.
pub fn has_draft(drafts: &Path, file: &str) -> bool {
    let read = |all: Drafts| match all.read(file) {
        Err(FileError::NotFound | FileError::FolderGone) => false,
        Ok(_) | Err(_) => true,
    };
    drafts.is_dir() && Drafts::open(drafts, &[]).is_ok_and(read)
}

/// Where a file that the user has pointed at lies in this folder, with `/`. Nothing when it lies
/// elsewhere, also through a link.
pub fn inside(folder: &Path, file: &Path) -> Option<String> {
    let (folder, file) = (folder.canonicalize().ok()?, file.canonicalize().ok()?);
    let below: PathBuf = file.strip_prefix(folder).ok()?.into();
    let names: Option<Vec<_>> = below.iter().map(|name| name.to_str()).collect();
    names.filter(|names| !names.is_empty()).map(|names| names.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use desk_files::{Draft, DraftLimits};
    use std::cell::Cell;
    use std::fs;

    const FILE: &str = "мои бележки.md";

    fn place() -> (tempfile::TempDir, Root) {
        let place = tempfile::tempdir().unwrap();
        let root = Root::open(place.path()).unwrap();
        (place, root)
    }

    fn item(text: &str) -> Item {
        Item { at: "2026-12-31 14:05".into(), text: text.into() }
    }

    /// A file that was there before, with a name that has a space and Cyrillic letters.
    #[test]
    fn of_a_file_of_the_user_every_byte_stays_and_the_idea_comes_after_them() {
        let own = "тук ще записвам идеите си за приложението, без да прекъсвам";
        for (before, between) in [
            (own.to_owned(), "\n"),
            (format!("{own}\n"), ""),
            (format!("\u{feff}# Мое\r\n\r\n{own}"), "\r\n"),
            (format!("{own}\r\n- точка\r\n"), ""),
            // Ends of lines of two kinds.
            (format!("а\r\nб\n{own}\n"), ""),
            (String::new(), ""),
        ] {
            let (place, root) = place();
            let path = place.path().join(FILE);
            fs::write(&path, &before).unwrap();
            add(&root, Path::new(FILE), &[item("първа\nс ред")]).unwrap();
            let after = fs::read(&path).unwrap();
            assert!(after.starts_with(before.as_bytes()), "{before:?}");
            let new = String::from_utf8(after[before.len()..].into()).unwrap();
            let end =
                if before.contains("\r\n") && !before.contains("б\n") { "\r\n" } else { "\n" };
            assert_eq!(new, format!("{between}- 2026-12-31 14:05 · първа{end}  с ред{end}"));
            let seen = list(&root, Path::new(FILE)).unwrap();
            assert_eq!(
                seen,
                InFile { items: vec![item("първа\nс ред")], other: !before.is_empty() }
            );
            assert_eq!(fs::read_dir(place.path()).unwrap().count(), 1, "nothing is left beside it");
        }
    }

    #[test]
    fn what_another_wrote_in_the_meantime_stays() {
        let (place, root) = place();
        let path = place.path().join(FILE);
        fs::write(&path, "мое\n").unwrap();
        let first = Cell::new(true);
        add_with(&root, Path::new(FILE), &[item("идея")], || {
            if first.replace(false) {
                fs::write(&path, "мое\nдописано отвън\n").unwrap();
            }
        })
        .unwrap();
        let now = fs::read_to_string(&path).unwrap();
        assert_eq!(now, "мое\nдописано отвън\n- 2026-12-31 14:05 · идея\n");

        let times = Cell::new(0);
        let busy = add_with(&root, Path::new(FILE), &[item("друга")], || {
            times.set(times.get() + 1);
            fs::write(&path, format!("все друго {}\n", times.get())).unwrap();
        });
        assert_eq!((busy, times.get()), (Err(Why::Busy), TRIES));
        assert_eq!(fs::read_to_string(&path).unwrap(), format!("все друго {TRIES}\n"));
    }

    #[test]
    fn every_reason_not_to_write_has_its_name_and_the_file_is_as_it_was() {
        let (place, root) = place();
        let write = |name: &str, bytes: &[u8]| fs::write(place.path().join(name), bytes).unwrap();
        write("само за четене.md", b"text");
        let locked = place.path().join("само за четене.md");
        let mut rights = fs::metadata(&locked).unwrap().permissions();
        rights.set_readonly(true);
        fs::set_permissions(&locked, rights.clone()).unwrap();
        write("windows.md", &[0xc8, 0xe4, 0xe5, 0xff]);
        write("голям.md", &vec![b'a'; LARGEST as usize]);
        write("бележки.txt", b"text");
        fs::create_dir(place.path().join("папка.md")).unwrap();
        for (name, why) in [
            ("само за четене.md", Why::NoRight),
            ("windows.md", Why::NotText),
            ("голям.md", Why::TooLarge),
            ("бележки.txt", Why::NotMarkdown),
            ("папка.md", Why::NotText),
            ("няма.md", Why::Gone),
            ("няма/и папка.md", Why::Gone),
            ("../отвън.md", Why::BadName),
        ] {
            let before = fs::read(place.path().join(name)).ok();
            assert_eq!(add(&root, Path::new(name), &[item("идея")]), Err(why), "{name}");
            assert_eq!(fs::read(place.path().join(name)).ok(), before, "{name}");
        }
        #[allow(clippy::permissions_set_readonly_false)]
        rights.set_readonly(false);
        fs::set_permissions(&locked, rights).unwrap();
        assert_eq!(make(&root, Path::new("windows.md")), Err(Why::Taken));
        assert_eq!(make(&root, Path::new("нов.txt")), Err(Why::NotMarkdown));
    }

    #[test]
    fn a_text_that_waits_for_its_saving_is_seen_and_no_folder_is_made() {
        let (place, _) = place();
        let folder = place.path().join("чернови");
        assert!(!has_draft(&folder, FILE) && !folder.exists());
        let drafts = Drafts::open(&folder, &[]).unwrap();
        let limits = DraftLimits { text: 100, count: 9, bytes: 10_000 };
        let version = {
            fs::write(place.path().join(FILE), "a").unwrap();
            let root = Root::open(place.path()).unwrap();
            let Opened::Text(text) = root.read(Path::new(FILE), 10).unwrap() else { panic!() };
            text.version
        };
        let (file, text) = (FILE.to_owned(), "незаписано".to_owned());
        let draft = Draft { file, text, bom: false, line_endings: LineEndings::Lf, version };
        drafts.write(&draft, &limits).unwrap();
        assert!(has_draft(&folder, FILE) && !has_draft(&folder, "друг.md"));
    }

    #[test]
    fn a_file_is_pointed_at_only_inside_the_folder() {
        let (place, _) = place();
        let (folder, other) = (place.path().join("проект"), place.path().join("друг"));
        fs::create_dir_all(folder.join("бележки")).unwrap();
        fs::create_dir(&other).unwrap();
        fs::write(folder.join("бележки/нови идеи.md"), "").unwrap();
        fs::write(other.join("а.md"), "").unwrap();
        let found = inside(&folder, &folder.join("бележки").join("нови идеи.md"));
        assert_eq!(found.as_deref(), Some("бележки/нови идеи.md"));
        assert_eq!(inside(&folder, &other.join("а.md")), None);
        assert_eq!(inside(&folder, &folder), None);
    }
}
