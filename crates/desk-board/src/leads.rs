//! Where a path in the board leads: into the project, elsewhere on this computer, or to another one. A path of
//! another computer is known by its text and by the kind of its disk, and is not touched before the person has
//! said so: Windows would connect to that computer with the name of the user.

use crate::form::NoCopy;
use desk_files::Root;
use std::fs;
use std::io::ErrorKind;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;

/// `DRIVE_REMOTE`, which windows-sys keeps among the things of old programs.
const REMOTE: u32 = 4;
/// `FILE_ATTRIBUTE_REPARSE_POINT`. A file of a cloud folder has it too, and is no link.
const LEADS_ELSEWHERE: u32 = 0x400;
/// Windows follows 63 at most.
const LINKS: usize = 63;

/// Something that is there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct There {
    /// Whole, after all links, as other programs write it.
    pub path: PathBuf,
    pub outside: bool,
}

impl There {
    /// Its name in the project, with `/`.
    pub fn inside(&self, root: &Root) -> Option<String> {
        let project = root.whole_path(Path::new("")).ok()?;
        let skip = project.components().count();
        let names: Option<Vec<_>> =
            self.path.components().skip(skip).map(|one| one.as_os_str().to_str()).collect();
        names.filter(|names| !self.outside && !names.is_empty()).map(|names| names.join("/"))
    }
}

/// `may_far`: the person has said that what stands on another computer is read.
pub(crate) fn leads(root: &Root, path: &str, may_far: bool) -> Result<There, NoCopy> {
    let project = root.whole_path(Path::new("")).map_err(|_| NoCopy::Gone)?;
    if holds_keys(path) {
        return Err(NoCopy::Keys);
    }
    let mut at = whole(&project, path)?;
    let mut links = 0;
    loop {
        if may_far {
            break;
        }
        // The project itself may stand on a disk of another computer: it is open already.
        if is_far(&at) && !lies_in(&at, &project) {
            return Err(NoCopy::Far);
        }
        let Some(next) = through_link(&at)? else { break };
        links += 1;
        if links > LINKS {
            return Err(NoCopy::Gone);
        }
        at = next;
    }
    let real = at.canonicalize().map_err(|e| match e.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => NoCopy::Gone,
        _ => NoCopy::Other,
    })?;
    let real = plain(&real).ok_or(NoCopy::Other)?;
    if !may_far && is_far(&real) && !lies_in(&real, &project) {
        return Err(NoCopy::Far);
    }
    // Under its long name, and after the links.
    if holds_keys(&real.to_string_lossy()) {
        return Err(NoCopy::Keys);
    }
    let outside = !lies_in(&real, &project);
    Ok(There { path: real, outside })
}

/// Whether the board names something outside the project, also when nothing is there. Outside nothing is looked at.
pub(crate) fn is_outside(root: &Root, path: &str) -> bool {
    let Ok(project) = root.whole_path(Path::new("")) else { return false };
    let Ok(mut at) = whole(&project, path) else { return false };
    for _ in 0..=LINKS {
        if !lies_in(&at, &project) {
            return true;
        }
        match through_link(&at) {
            Ok(Some(next)) => at = next,
            _ => return false,
        }
    }
    false
}

/// Beside the one list. Of a `.txt` the whole text comes onto the board, and keys written down by hand stand
/// in files with such names.
const BY_HAND: [&str; 6] =
    ["*credentials*", "secrets.*", "passwords.*", "password.*", "пароли.*", "парола.*"];

fn holds_keys(path: &str) -> bool {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    desk_keys_in_files::kind(path).is_some()
        || BY_HAND.iter().any(|one| desk_keys_in_files::fits(one, name))
}

/// Without `\\?\` in front.
fn plain(path: &Path) -> Option<PathBuf> {
    let text = path.to_str()?;
    Some(match text.strip_prefix(r"\\?\UNC\") {
        Some(rest) => format!(r"\\{rest}").into(),
        None => text.strip_prefix(r"\\?\").unwrap_or(text).into(),
    })
}

/// The path as it is meant from this folder, with its `..` worked out. Nothing is looked at.
fn whole(from: &Path, path: &str) -> Result<PathBuf, NoCopy> {
    let path = path.trim().replace('/', "\\");
    // A device, or a path that Windows is to take as it stands.
    let strange = ["\\\\?\\", "\\\\.\\", "\\??\\"].iter().any(|one| path.starts_with(one));
    let after_disk = match path.split_once(':') {
        Some((disk, rest)) if disk.len() == 1 && rest.starts_with('\\') => rest,
        // `C:name`, a hidden stream of a file, or an address of the web.
        Some(_) => return Err(NoCopy::Other),
        None => &path,
    };
    if strange || path.is_empty() || after_disk.contains([':', '*', '?', '"', '<', '>', '|']) {
        return Err(NoCopy::Other);
    }
    let mut all = PathBuf::new();
    for part in from.join(&path).components() {
        match part {
            Component::ParentDir => {
                all.pop();
            }
            Component::CurDir => {}
            part => all.push(part),
        }
    }
    Ok(all)
}

fn is_far(path: &Path) -> bool {
    let mut disk = match path.components().next() {
        Some(Component::Prefix(prefix)) => prefix.as_os_str().to_os_string(),
        _ => return true,
    };
    if disk.to_string_lossy().starts_with('\\') {
        return true;
    }
    disk.push("\\");
    let disk: Vec<u16> = disk.encode_wide().chain([0]).collect();
    // SAFETY: the text ends with a zero and lives until the call returns.
    unsafe { GetDriveTypeW(disk.as_ptr()) == REMOTE }
}

/// By the names, whatever the case of their letters.
fn lies_in(path: &Path, folder: &Path) -> bool {
    let mut parts = path.components();
    folder.components().all(|wanted| {
        let same = |part: Component| {
            let [a, b] = [part, wanted]
                .map(|one| desk_keys_in_files::lower(&one.as_os_str().to_string_lossy()));
            a == b
        };
        parts.next().is_some_and(same)
    })
}

/// Where the path goes through its first link, or nothing when it has none.
fn through_link(path: &Path) -> Result<Option<PathBuf>, NoCopy> {
    let parts: Vec<_> = path.components().collect();
    let mut at = PathBuf::new();
    for (i, part) in parts.iter().enumerate() {
        at.push(part);
        if !matches!(part, Component::Normal(_)) {
            continue;
        }
        let about = fs::symlink_metadata(&at).map_err(|e| match e.kind() {
            ErrorKind::NotFound | ErrorKind::NotADirectory => NoCopy::Gone,
            _ => NoCopy::Other,
        })?;
        if about.file_attributes() & LEADS_ELSEWHERE == 0 {
            continue;
        }
        let Ok(target) = fs::read_link(&at) else { continue };
        let target = plain(&target).ok_or(NoCopy::Other)?;
        at.pop();
        let mut next = if target.to_string_lossy().starts_with("\\\\") {
            target
        } else {
            whole(&at, &target.to_string_lossy())?
        };
        next.extend(&parts[i + 1..]);
        return Ok(Some(next));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;
    use std::time::{Duration, Instant};

    fn place() -> (tempfile::TempDir, Root) {
        let all = tempfile::tempdir().unwrap();
        for folder in ["проект/вътре", "проект-2", "друга папка"] {
            fs::create_dir_all(all.path().join(folder)).unwrap();
        }
        for file in [
            "проект/а.md",
            "проект/вътре/б.md",
            "проект/.env",
            "проект-2/в.md",
            "друга папка/г.md",
            "друга папка/server.key",
        ] {
            fs::write(all.path().join(file), "x").unwrap();
        }
        let root = Root::open(&all.path().join("проект")).unwrap();
        (all, root)
    }

    fn link(from: &Path, to: &str) {
        // With / in it cmd takes the rest for a switch.
        let from = from.to_str().unwrap().replace('/', "\\");
        let made = Command::new(r"C:\Windows\System32\cmd.exe")
            .args(["/d", "/c", "mklink", "/J"])
            .arg(from)
            .arg(to)
            .output();
        assert!(made.unwrap().status.success());
    }

    #[test]
    fn what_is_inside_and_what_is_outside_is_told_apart() {
        let (all, root) = place();
        let other = all.path().join("друга папка");
        link(&all.path().join("проект/връзка"), other.to_str().unwrap());
        let keys = all.path().join("друга папка/.ssh");
        fs::create_dir(&keys).unwrap();
        fs::write(keys.join("бележка.txt"), "x").unwrap();
        link(&all.path().join("проект/писма"), keys.to_str().unwrap());
        let outside = |path: &str| leads(&root, path, false).map(|there| there.outside);
        for path in ["а.md", "А.MD", "./вътре/б.md", r"вътре\..\а.md", "../проект/а.md"]
        {
            assert_eq!(outside(path), Ok(false), "{path}");
        }
        let whole = other.join("г.md");
        for path in
            ["../друга папка/г.md", whole.to_str().unwrap(), "връзка/г.md", "../проект-2/в.md"]
        {
            assert_eq!(outside(path), Ok(true), "{path}");
        }
        assert!(leads(&root, "връзка/г.md", false).unwrap().path.ends_with("друга папка/г.md"));
        for path in [
            ".env",
            "../друга папка/server.key",
            "връзка/server.key",
            r"C:\никъде\.env.local",
            "писма/бележка.txt",
            "server.pem:скрито.txt",
            "my-credentials-old.txt",
            "Пароли.txt",
        ] {
            assert_eq!(outside(path), Err(NoCopy::Keys), "{path}");
        }
        for path in ["няма.md", "../няма/а.md"] {
            assert_eq!(outside(path), Err(NoCopy::Gone), "{path}");
        }
        for path in
            ["C:а.md", "а.md:x", r"\\.\C:\а.md", r"\\?\C:\а.md", "", "а*.md", "file://x/а.md"]
        {
            assert_eq!(outside(path), Err(NoCopy::Other), "{path}");
        }
    }

    /// A look at it would take time, and Windows would give the name of the user to that computer.
    #[test]
    fn another_computer_is_not_touched() {
        let (all, root) = place();
        // This address is for examples only.
        link(&all.path().join("проект/назад"), all.path().to_str().unwrap());
        let begun = Instant::now();
        for path in [
            r"\\192.0.2.1\share\а.md",
            "//192.0.2.1/share/а.md",
            r"назад/../../\\192.0.2.1/а.md",
            r"\\192.0.2.1\share\x\..\а.md",
        ] {
            let found = leads(&root, path, false);
            assert!(matches!(found, Err(NoCopy::Far | NoCopy::Gone)), "{path}: {found:?}");
        }
        assert_eq!(leads(&root, r"\\192.0.2.1\share\.env", false), Err(NoCopy::Keys));
        assert!(begun.elapsed() < Duration::from_millis(500), "{:?}", begun.elapsed());
        assert!(is_far(Path::new(r"\\192.0.2.1\share")) && !is_far(all.path()));
    }
}
