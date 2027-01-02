//! `desk-secret names`: a session with a model of another company may not read a `.env` and may know what stands
//! in it. What is a name is said in `names.rs`.

use super::{Asked, Inner};
use crate::command::readable;
use crate::names::names_in;
use crate::question::News;
use crate::refusal::Refusal;
use crate::replace::{Forms, is_long_enough};
use crate::win;
use crate::wire::Kind;
use desk_keys_in_files::in_env;
use desk_words::say;
use std::fs::{self, File, OpenOptions};
use std::io::Read;
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::Arc;
use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;

/// A larger file is no list of names.
const LARGEST: u64 = 1 << 20;
/// So many files of one folder. More are not looked for.
const MOST: usize = 50;
/// Always the same, whether something was left out or not: that alone would say something of a value.
const AFTER: &str =
    "Only what is surely a name is given, never a value. So the list may not be whole.\n";

/// A file, by its path in the project, and its names. `None`: it was not read.
type Found = (String, Option<Vec<String>>);

impl Inner {
    pub(super) fn names(&self, asked: &Asked, folder: Option<&str>) -> Result<(), Refusal> {
        if !asked.session.names {
            return Err(Refusal::NotForThisSession);
        }
        let all = found(Path::new(&asked.session.project.folder), folder.unwrap_or("."));
        let all = all.ok_or_else(|| Refusal::NoFolder(readable(folder.unwrap_or("."))))?;
        let (mut text, mut given) = (String::new(), vec![]);
        for (file, names) in all {
            let file = readable(&file);
            let Some(names) = names else {
                text += &format!("{file}: not read\n");
                continue;
            };
            let names = self.without_values(names);
            text += &format!("{file}\n");
            names.iter().for_each(|name| text += &format!("  {name}\n"));
            if !names.is_empty() {
                given.push(file);
            }
        }
        text += if text.is_empty() {
            "no .env in this folder; a folder of the project can be named: desk-secret names FOLDER\n"
        } else {
            AFTER
        };
        // He is told first: what goes out is never without it.
        self.tell_named(asked, given);
        self.give(asked, Kind::Output, text.as_bytes());
        Ok(())
    }

    /// A line for each file, once in a run of the session.
    fn tell_named(&self, asked: &Asked, files: Vec<String>) {
        let mut state = self.lock();
        let Some(held) = state.sessions.get_mut(&asked.word) else { return };
        let count = held.named.len();
        held.named.extend(files);
        if held.named.len() == count {
            return;
        }
        let files: Vec<_> = held.named.iter().cloned().collect();
        let session = held.name.clone();
        drop(state);
        let more = files.len().saturating_sub(3);
        let mut list = files[..files.len() - more].join(", ");
        if more > 0 {
            list += &say!(" и още {more}", " and {more} more");
        }
        let words = say!(
            "Сесия „{session}“ получи имената от {list}, без стойностите.",
            "Session “{session}” got the names in {list}, without the values."
        );
        self.window.tell(News::Named { session: asked.session.id.clone(), words });
    }

    /// Without those in which a value from „Тайни“ stands, of any project. While they are locked nobody can know.
    fn without_values(&self, mut names: Vec<String>) -> Vec<String> {
        for entry in self.setup.store.list().unwrap_or_default() {
            let Ok(value) = self.setup.store.value(entry.number) else { continue };
            if is_long_enough(value.expose()) {
                let forms = Arc::new(Forms::of([(entry.name.as_str(), &value)]));
                names.retain(|name| forms.clean(name) == *name);
            }
        }
        names
    }
}

/// The `.env` files that lie in this folder of the project itself. `None`: there is no such folder in it.
fn found(project: &Path, folder: &str) -> Option<Vec<Found>> {
    let parts: Vec<&str> =
        folder.split(['/', '\\']).filter(|part| !matches!(*part, "" | ".")).collect();
    // No way up and no second stream. A path that begins at a disk has a `:`, and one of the network would be
    // looked for in the project.
    if parts.iter().any(|part| *part == ".." || part.contains(':')) {
        return None;
    }
    let root = project.canonicalize().ok()?;
    // One by one: an empty path joined to another puts a `\` at its end.
    let wanted = parts.iter().fold(root.clone(), |path, part| path.join(part));
    let real = wanted.canonicalize().ok()?;
    // By a link or a short name it is another one.
    if !is_same(&real, &wanted) || !real.is_dir() {
        return None;
    }
    let below = real.strip_prefix(&root).ok()?.to_string_lossy().replace('\\', "/");
    let mut files: Vec<String> = fs::read_dir(&real)
        .ok()?
        .filter_map(|entry| {
            let entry = entry.ok()?;
            // One that is no folder: a link is named too, and not read.
            let is_folder = entry.file_type().ok()?.is_dir();
            entry.file_name().into_string().ok().filter(|name| !is_folder && in_env(name))
        })
        .collect();
    files.sort();
    files.truncate(MOST);
    let read = |name: String| {
        let names = open(&real.join(&name)).and_then(|file| names_in(&file));
        (if below.is_empty() { name } else { format!("{below}/{name}") }, names)
    };
    Some(files.into_iter().map(read).collect())
}

/// All of a file that lies at this very place: looked at by the handle that is read.
fn open(path: &Path) -> Option<Vec<u8>> {
    let file: File =
        OpenOptions::new().read(true).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT).open(path).ok()?;
    let about = file.metadata().ok()?;
    let (lies, names) = win::place(&file).ok()?;
    // Under a second name it could be a file of another project.
    if !about.is_file() || about.len() > LARGEST || names != 1 || !is_same(&lies, path) {
        return None;
    }
    let mut bytes = vec![];
    file.take(LARGEST + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= LARGEST).then_some(bytes)
}

fn is_same(one: &Path, other: &Path) -> bool {
    one.to_string_lossy().to_lowercase() == other.to_string_lossy().to_lowercase()
}
