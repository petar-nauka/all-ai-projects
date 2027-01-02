//! Files of the project that the person names in a message. The program gets the whole path of
//! each in the text and reads the file itself; nothing here opens one.

use crate::view::{Found, Named, Place, Search, is_hidden_sign};
use desk_keys_in_files::in_env;
use desk_words::{say, text};
use std::path::{Component, Path, PathBuf};

/// A part of a path that is a plain name: nothing that leads up, no stream, no hidden sign.
fn plain(part: Component) -> bool {
    match part {
        Component::Normal(name) => {
            name.to_str().is_some_and(|n| !n.contains(':') && !n.contains(is_hidden_sign))
        }
        _ => false,
    }
}

/// What of the files that a program found is offered: those inside the project, by the name that the
/// person sees and nothing that turns that name round, no keys and nothing of git itself.
/// `found` holds their paths in the folder of the project, `more` says that there can be others.
pub fn offered<'a>(
    project: &Path,
    found: impl IntoIterator<Item = &'a Path>,
    more: bool,
) -> Search {
    let root = project.canonicalize().ok();
    let of = |found: &Path| {
        let path = inside(project, root.as_deref()?, found)?;
        let name = path.file_name()?.to_str()?.to_owned();
        let within = path.strip_prefix(project).ok()?.to_str()?.replace('\\', "/");
        let whole = path.to_str()?.to_owned();
        Some(Found { name, path: within, whole })
    };
    Search { files: found.into_iter().filter_map(of).collect(), more }
}

/// The whole path, if it is a file that may be named: see [`offered`].
fn inside(project: &Path, root: &Path, within: &Path) -> Option<PathBuf> {
    if within.as_os_str().is_empty() || !within.components().all(plain) {
        return None;
    }
    // One separator, however the program or the page wrote it.
    let path: PathBuf = project.components().chain(within.components()).collect();
    // A link can lead out of the project, or to the keys under another name.
    let real = path.canonicalize().ok()?;
    let good = real.is_file()
        && real.strip_prefix(root).is_ok_and(|p| !of_git(p) && !is_env(p))
        && !is_env(within);
    good.then_some(path)
}

fn of_git(path: &Path) -> bool {
    path.components().any(|c| c.as_os_str().eq_ignore_ascii_case(".git"))
}

/// A file that the window points at, by its path in the folder of the project or by its whole
/// one, and where it really lies. The rule is the one of [`inside`]; an error says in words why
/// not, and names no path.
pub fn pointed(project: &Path, given: &str) -> Result<(Found, PathBuf), &'static str> {
    let gone = text(
        "Файлът вече го няма или не се чете.",
        "The file is no longer there or cannot be read.",
    );
    let outside =
        text("Файлът не е в папката на проекта.", "The file is not in the project folder.");
    let root = project.canonicalize().map_err(|_| gone)?;
    let within = from_project(project, Some(&root), given).ok_or(outside)?;
    if let Some(path) = inside(project, &root, &within) {
        let real = path.canonicalize().map_err(|_| gone)?;
        let name = path.file_name().and_then(|n| n.to_str()).ok_or(gone)?.to_owned();
        let whole = path.to_str().ok_or(gone)?.to_owned();
        let within = within.to_str().ok_or(gone)?.replace('\\', "/");
        return Ok((Found { name, path: within, whole }, real));
    }
    let normal = |c: Component| matches!(c, Component::Normal(_));
    if within.as_os_str().is_empty() || !within.components().all(normal) {
        return Err(outside);
    }
    if !within.components().all(plain) {
        return Err(text(
            "В името има скрит знак, затова файлът не се дава.",
            "The name has a hidden character, so the file is not given.",
        ));
    }
    // Only now is it looked for: a path that leads out is not touched on the disk.
    let path = project.join(&within);
    let real = path.canonicalize().map_err(|_| gone)?;
    let Ok(below_root) = real.strip_prefix(&root) else {
        return Err(text(
            "Това е връзка към място извън папката на проекта.",
            "This is a link to a place outside the project folder.",
        ));
    };
    Err(if is_env(&within) || is_env(below_root) {
        text(
            "Файловете .env пазят ключове и не се дават на сесия.",
            "The .env files hold keys and are not given to a session.",
        )
    } else if of_git(&within) || of_git(below_root) {
        text(
            "Файловете в папката .git не се дават на сесия.",
            "The files in the .git folder are not given to a session.",
        )
    } else if real.is_dir() {
        text("Това е папка, а не файл.", "This is a folder, not a file.")
    } else {
        gone
    })
}

/// The path from the folder of the project, when it is written so or is a whole one below it.
/// Without the disk: it can still lead up again.
fn from_project(project: &Path, root: Option<&Path>, given: &str) -> Option<PathBuf> {
    let text = given.replace('/', "\\");
    let text = text.strip_prefix("\\\\?\\").filter(|t| !t.starts_with("UNC\\")).unwrap_or(&text);
    let path = Path::new(text);
    if !path.has_root() && !text.contains(':') {
        return Some(path.to_path_buf());
    }
    // The name of the project, and the one that it has behind a link.
    let real = root.and_then(Path::to_str);
    let real = real.map(|r| PathBuf::from(r.strip_prefix("\\\\?\\").unwrap_or(r)));
    [Some(project), real.as_deref()].into_iter().flatten().find_map(|start| below(start, path))
}

/// Where the path of a finding leads. The program may not look whether it is right, and reads
/// texts that others wrote: only a file that lies in the project is one to be opened. Nothing
/// outside of it is touched on the disk, since a path can name another computer.
pub fn place(project: &Path, given: &str) -> Place {
    let outside = || Place::Outside { path: given.into() };
    let root = project.canonicalize().ok();
    let within = from_project(project, root.as_deref(), given);
    let Some(within) = within.filter(|w| w.components().all(plain)) else { return outside() };
    let shown = within.to_string_lossy().replace('\\', "/");
    if shown.is_empty() {
        return outside();
    }
    let whole: PathBuf = project.components().chain(within.components()).collect();
    match (whole.canonicalize(), root) {
        // A link can lead out of the project.
        (Ok(real), Some(root)) if !real.starts_with(&root) => outside(),
        // As the disk writes it: an editor knows by the name that a file is open already.
        (Ok(real), Some(root)) if real.is_file() => {
            let within = real.strip_prefix(&root).unwrap_or(&within);
            let whole: PathBuf = project.components().chain(within.components()).collect();
            Place::Inside {
                path: within.to_string_lossy().replace('\\', "/"),
                whole: whole.to_string_lossy().into_owned(),
            }
        }
        _ => Place::Missing { path: shown },
    }
}

/// What is left of the path below this folder, whatever the size of the letters is.
fn below(folder: &Path, path: &Path) -> Option<PathBuf> {
    let mut parts = path.components();
    for part in folder.components() {
        let same = |a: Component, b: Component| {
            a.as_os_str().to_string_lossy().to_lowercase()
                == b.as_os_str().to_string_lossy().to_lowercase()
        };
        parts.next().filter(|p| same(*p, part))?;
    }
    Some(parts.collect())
}

/// `.env` and its kin, by the one list. Another file with keys is his to give: the window warns of it where it
/// gives a file, and the program that reads it has its own question. `path` is in the folder of the project.
fn is_env(path: &Path) -> bool {
    in_env(&path.to_string_lossy())
}

/// The whole paths of the files of a message, looked for again: a file can be gone since it
/// was chosen.
pub fn whole(project: &Path, files: &[Named]) -> Result<Vec<String>, String> {
    let root = project.canonicalize().ok();
    let of = |file: &Named| {
        let path = inside(project, root.as_deref()?, Path::new(&file.path))?;
        Some(path.to_str()?.to_owned())
    };
    let gone = |file: &Named| {
        say!(
            "Файлът „{}“ вече не е в папката на проекта или не може да се посочи.",
            "The file “{}” is no longer in the project folder or cannot be mentioned.",
            file.path
        )
    };
    files.iter().map(|file| of(file).ok_or_else(|| gone(file))).collect()
}

/// The text for the program: in the place of each `@name` stands the whole path in quotes. `None`:
/// the names do not stand where the page says.
pub fn with_paths(text: &str, files: &[Named], whole: &[String]) -> Option<String> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let (mut out, mut from) = (String::with_capacity(text.len()), 0);
    for (file, whole) in files.iter().zip(whole) {
        let name: Vec<u16> = format!("@{}", file.name).encode_utf16().collect();
        let to = file.at.checked_add(name.len())?;
        if file.at < from || units.get(file.at..to)? != name {
            return None;
        }
        out += &String::from_utf16(&units[from..file.at]).ok()?;
        out += &format!("\"{whole}\"");
        from = to;
    }
    Some(out + &String::from_utf16(&units[from..]).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(at: usize, name: &str) -> Named {
        Named { at, name: name.into(), path: name.into() }
    }

    #[test]
    fn a_path_stands_where_the_name_stood_and_nowhere_else() {
        let text = "виж @a.md и 🙂 @a.md, но не @a.md";
        let whole = ["C:\\п\\a.md".to_owned(), "C:\\п\\a.md".to_owned()];
        let files = [named(4, "a.md"), named(15, "a.md")];
        assert_eq!(
            with_paths(text, &files, &whole).unwrap(),
            "виж \"C:\\п\\a.md\" и 🙂 \"C:\\п\\a.md\", но не @a.md"
        );
        for bad in [named(5, "a.md"), named(0, "a.md"), named(400, "a.md"), named(usize::MAX, "")] {
            assert_eq!(with_paths(text, &[bad], &whole), None);
        }
        // One over the other, or in another order than in the text.
        assert_eq!(with_paths(text, &[named(15, "a.md"), named(4, "a.md")], &whole), None);
        assert_eq!(with_paths(text, &[named(4, "a.md"), named(4, "a.md")], &whole), None);
    }

    #[test]
    fn only_a_file_that_lies_in_the_project_is_one_to_be_opened() {
        let home = tempfile::tempdir().unwrap();
        println!("folder: {}", home.path().display());
        let project = home.path().join("Моят проект");
        std::fs::create_dir_all(project.join("бележки")).unwrap();
        std::fs::write(project.join("бележки/списък.md"), "").unwrap();
        std::fs::write(home.path().join("тайна.md"), "").unwrap();
        std::fs::create_dir(home.path().join("Моят проект 2")).unwrap();
        std::fs::write(home.path().join("Моят проект 2/a.md"), "").unwrap();
        let p = project.to_str().unwrap();
        let whole = format!("{p}\\бележки\\списък.md");
        let inside =
            Place::Inside { path: "бележки/списък.md".into(), whole: whole.clone() };
        for good in [
            whole.clone(),
            whole.replace('\\', "/"),
            format!("\\\\?\\{whole}"),
            whole.replace("Моят проект", "МОЯТ ПРОЕКТ").replace("списък.md", "Списък.MD"),
            "бележки/списък.md".into(),
        ] {
            assert_eq!(place(&project, &good), inside, "{good}");
        }
        for gone in ["бележки/няма.md".into(), format!("{p}\\бележки")] {
            assert!(matches!(place(&project, &gone), Place::Missing { .. }), "{gone}");
        }
        for out in [
            format!("{p}\\..\\тайна.md"),
            "..\\тайна.md".into(),
            "бележки/../../тайна.md".into(),
            format!("{p} 2\\a.md"),
            p.into(),
            String::new(),
            "C:\\Windows\\win.ini".into(),
            "C:тайна.md".into(),
            "\\Windows\\win.ini".into(),
            "/etc/passwd".into(),
            "\\\\nowhere.example\\share\\a.md".into(),
            "\\\\?\\UNC\\nowhere.example\\share\\a.md".into(),
            "file:///C:/Windows/win.ini".into(),
            format!("{whole}:скрит"),
            "бележки/списък\u{202e}.md".into(),
        ] {
            assert_eq!(place(&project, &out), Place::Outside { path: out.clone() }, "{out}");
        }
        // A folder that only points outside.
        let link = project.join("връзка");
        let made = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([&link, home.path()])
            .output()
            .unwrap();
        assert!(made.status.success());
        assert!(matches!(place(&project, "връзка/тайна.md"), Place::Outside { .. }));
        std::fs::remove_dir(link).unwrap();
    }

    #[test]
    fn keys_are_known_by_their_name() {
        for keys in [".env", "a\\.ENV", "a/.env.local", ".Env.Production", "prod.env", ".env\\a.md"]
        {
            assert!(is_env(Path::new(keys)), "{keys}");
        }
        for other in [".env.example", "a\\env", "a\\.envrc", "server.pem"] {
            assert!(!is_env(Path::new(other)), "{other}");
        }
    }
}
