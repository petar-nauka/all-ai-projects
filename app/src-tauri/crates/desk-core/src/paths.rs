use crate::error::DeskError;
use std::path::{Component, Path, PathBuf};

/// In the data folder: the separate copies of projects.
pub const COPIES: &str = "copies";

/// The real folder behind `root\name`. Refuses anything but the name of a folder that
/// lies directly in `root`: `..`, a full path, and a junction or link that leads away.
pub fn folder_in(root: &Path, name: &str) -> Result<PathBuf, DeskError> {
    let mut parts = Path::new(name).components();
    let single =
        matches!((parts.next(), parts.next()), (Some(Component::Normal(p)), None) if p == name);
    // A colon would name a hidden stream of a file, or a drive.
    if !single || name.contains([':', '/', '\\']) {
        return Err(DeskError::BadFolderName);
    }
    let real_root = real(root)?;
    let found = real(&root.join(name))?;
    if found.parent() != Some(real_root.as_path()) {
        return Err(DeskError::FolderOutsideRoot);
    }
    if !found.is_dir() {
        return Err(DeskError::FolderMissing);
    }
    Ok(found)
}

/// The real folder of a project. Refuses what is not a folder, and the data folder of the
/// program with all that is in it. Nothing in the folder is read or listed.
pub fn project_folder(folder: &Path, data_folder: &Path) -> Result<PathBuf, DeskError> {
    if !folder.is_absolute() {
        return Err(DeskError::FolderMissing);
    }
    let found = real(folder)?;
    if !found.is_dir() {
        return Err(DeskError::NotAFolder);
    }
    if found.starts_with(real(data_folder)?) {
        return Err(DeskError::FolderOfTheProgram);
    }
    Ok(found)
}

/// The folder in which a session works: that of its project, or one copy of it. Of the data folder only what
/// lies directly in `copies` is such a folder, and no link that stands there.
pub fn session_folder(folder: &Path, data_folder: &Path) -> Result<PathBuf, DeskError> {
    let copies = real(data_folder)?.join(COPIES);
    let ours = data_folder.join(COPIES);
    if !folder.parent().is_some_and(|at| at == copies || at == ours) {
        return project_folder(folder, data_folder);
    }
    match real(folder) {
        Ok(found) if found.parent() == Some(&*copies) && found.is_dir() => Ok(found),
        Ok(_) | Err(DeskError::FolderMissing) => Err(DeskError::CopyGone),
        Err(why) => Err(why),
    }
}

/// Follows links and junctions to the end, and gives the path in the form that other
/// programs understand, without the `\\?\` that Windows puts in front.
pub fn real(path: &Path) -> Result<PathBuf, DeskError> {
    let found = path.canonicalize().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => DeskError::FolderMissing,
        _ => e.into(),
    })?;
    Ok(match found.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(short) if short.as_bytes().get(1) == Some(&b':') => PathBuf::from(short),
        // A folder on another computer: \\server\share.
        Some(short) => match short.strip_prefix(r"UNC\") {
            Some(share) => PathBuf::from(format!(r"\\{share}")),
            None => found,
        },
        None => found,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn of_the_data_folder_only_one_copy_is_open_to_a_session() {
        let t = tempfile::tempdir().unwrap();
        let data = real(t.path()).unwrap().join("данни");
        let project = real(t.path()).unwrap().join("Проект");
        for folder in ["copies/abc-site/src", "accounts", "versions"] {
            fs::create_dir_all(data.join(folder)).unwrap();
        }
        fs::create_dir(&project).unwrap();
        let link = data.join(COPIES).join("link");
        let made = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([&link, &data.join("accounts")])
            .output();
        assert!(made.unwrap().status.success());

        let copy = data.join(COPIES).join("abc-site");
        assert_eq!(session_folder(&copy, &data), Ok(copy.clone()));
        assert_eq!(session_folder(&project, &data), Ok(project.clone()));
        assert_eq!(
            project_folder(&copy, &data),
            Err(DeskError::FolderOfTheProgram)
        );
        for other in [
            data.clone(),
            data.join("accounts"),
            data.join(COPIES),
            copy.join("src"),
        ] {
            let why = session_folder(&other, &data);
            assert_eq!(why, Err(DeskError::FolderOfTheProgram), "{other:?}");
        }
        for gone in [link, data.join(COPIES).join("няма")] {
            assert_eq!(
                session_folder(&gone, &data),
                Err(DeskError::CopyGone),
                "{gone:?}"
            );
        }
    }

    #[test]
    fn a_folder_directly_in_the_root_is_found() {
        let t = tempfile::tempdir().unwrap();
        fs::create_dir(t.path().join("Проба 1")).unwrap();
        let found = folder_in(t.path(), "Проба 1").unwrap();
        assert!(found.is_absolute() && found.ends_with("Проба 1"));
        assert!(!found.to_str().unwrap().starts_with(r"\\?\"));
    }

    #[test]
    fn names_that_are_paths_are_refused() {
        let t = tempfile::tempdir().unwrap();
        fs::create_dir_all(t.path().join("a/b")).unwrap();
        for bad in [
            "",
            ".",
            "..",
            "a/b",
            r"a\b",
            r"..\a",
            r"C:\Windows",
            "C:",
            "a:stream",
            r"\\server\share",
        ] {
            assert_eq!(
                folder_in(t.path(), bad),
                Err(DeskError::BadFolderName),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn a_missing_folder_and_a_file_are_refused() {
        let t = tempfile::tempdir().unwrap();
        fs::write(t.path().join("file"), "x").unwrap();
        for name in ["none", "file"] {
            assert_eq!(folder_in(t.path(), name), Err(DeskError::FolderMissing));
        }
    }

    #[cfg(windows)]
    #[test]
    fn a_junction_that_leads_away_is_refused() {
        let root = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        let link = root.path().join("junction");
        let made = std::process::Command::new("cmd")
            .args(["/d", "/c", "mklink", "/J"])
            .arg(&link)
            .arg(elsewhere.path())
            .output()
            .unwrap();
        assert!(made.status.success(), "the junction was not made");
        assert_eq!(
            folder_in(root.path(), "junction"),
            Err(DeskError::FolderOutsideRoot)
        );
    }
}
