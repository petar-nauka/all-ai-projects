//! The whole copy as files, for a session that is asked for a plan: it reads them, and the program
//! writes them only when they are asked for.

use crate::{COPY, Fault, VERSION};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Makes the copy in the data folder, or looks through the one that is there: a file that is not as
/// inside the program is written again. Something that does not belong there stops it: a session
/// would read it as a part of the harness.
pub fn copy_for_sessions(data: &Path) -> Result<PathBuf, Fault> {
    let disk = |e: io::Error| Fault::Disk { said: e.to_string() };
    let folder = data.join(format!("project-harness-{VERSION}"));
    fs::create_dir_all(&folder).map_err(disk)?;
    let mut folders = vec![(folder.clone(), String::new())];
    while let Some((at, name)) = folders.pop() {
        for one in fs::read_dir(at).map_err(disk)? {
            let one = one.map_err(disk)?;
            let path = format!("{name}{}", one.file_name().to_string_lossy());
            let kind = one.file_type().map_err(disk)?;
            let inside = format!("{path}/");
            if kind.is_dir() && COPY.iter().any(|(name, _)| name.starts_with(&inside)) {
                folders.push((one.path(), inside));
            } else if !kind.is_file() || !COPY.iter().any(|(name, _)| *name == path) {
                return Err(Fault::Copy { path: one.path().display().to_string() });
            }
        }
    }
    for (name, text) in COPY {
        let file = folder.join(name);
        if fs::read(&file).is_ok_and(|bytes| bytes == text.as_bytes()) {
            continue;
        }
        fs::create_dir_all(file.parent().unwrap_or(&folder)).map_err(disk)?;
        fs::write(&file, text).map_err(disk)?;
    }
    Ok(folder)
}
