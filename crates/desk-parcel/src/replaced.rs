//! What a file replaces is kept in the data folder before it goes, in two copies: one of the
//! project, and one of the texts of its sessions. The program may have promised him that no text of
//! a session is left on the disk, and then the second one goes without the first.

use crate::Parcels;
use crate::going::{Going, Move, Thing};
use crate::wanted::replaces;
use desk_words::{NAME, say, text};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

const FOLDER: &str = "replaced";
/// In the one above.
const TEXTS: &str = "texts";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spare {
    /// Files, histories and drafts.
    Project,
    Texts,
}

impl Spare {
    pub const BOTH: [Self; 2] = [Self::Texts, Self::Project];

    pub fn of(what: &Thing) -> Self {
        match what {
            Thing::File(_) | Thing::Git(_) => Self::Project,
            Thing::Other(part) if part.starts_with("drafts/") => Self::Project,
            Thing::Session { .. } | Thing::Other(_) => Self::Texts,
        }
    }

    /// Whether this goes into it.
    pub fn takes(self, m: &Move) -> bool {
        replaces(m) && Self::of(&m.what) == self
    }

    /// The name under which it waits.
    pub fn waits(self) -> &'static str {
        match self {
            Self::Project => FOLDER,
            Self::Texts => TEXTS,
        }
    }

    pub fn folder(self, data: &Path) -> PathBuf {
        match self {
            Self::Project => data.join(FOLDER),
            Self::Texts => data.join(FOLDER).join(TEXTS),
        }
    }

    /// What ends its name, so that he knows the two apart.
    pub fn end(self) -> &'static str {
        match self {
            Self::Project => "",
            Self::Texts => text(" сесии", " sessions"),
        }
    }

    /// `sessions` are the names of those whose text is in it, by their marks.
    pub fn readme(self, name: &str, sessions: &BTreeMap<String, String>) -> String {
        let mut lines: Vec<String> = match self {
            Self::Project => [
                say!("Това е замененото в проекта „{name}“, когато в него беше взет файл от {NAME}.", "This is what was replaced in the project “{name}” when a file from “{NAME}” was imported into it."),
                text("Всичко е, както е било преди това. Нищо тук не се трие само.", "Everything is as it was before that. Nothing here is deleted by itself.").into(),
                String::new(),
                text("Как да върнеш файл: отвори „files“. Там всичко е подредено както в папката на проекта. Копирай файла оттук на мястото му там.", "How to bring a file back: open “files”. Everything there is arranged as in the project folder. Copy the file from here to its place there.").into(),
                text("Чернова се чете тук, но не се връща в програмата.", "A draft can be read here, but it does not go back into the program.").into(),
                String::new(),
                text("files    файловете на проекта", "files    the files of the project").into(),
                text("git      историята на Git, цялата", "git      the history of Git, all of it").into(),
                text("drafts   текстове, които не са били записани", "drafts   texts that had not been saved").into(),
            ]
            .into(),
            Self::Texts => [
                say!("Това е предишният текст на сесиите в проекта „{name}“, когато в него беше взет файл от {NAME}.", "This is the earlier text of the sessions in the project “{name}”, from when a file from “{NAME}” was imported into it."),
                text("Чете се тук, но не се връща в програмата.", "It can be read here, but it does not go back into the program.").into(),
                text("Маха се заедно с пазените текстове: „Облик“, „Пази текста на сесиите след затваряне“.", "It is removed together with the kept texts: “Appearance”, “Keep the text of the sessions after the program is closed”.").into(),
                String::new(),
            ]
            .into(),
        };
        lines.extend(sessions.iter().map(|(mark, name)| {
            say!("{mark}  е сесията „{name}“", "{mark}  is the session “{name}”")
        }));
        lines.push(String::new());
        lines.join("\r\n")
    }
}

impl Going {
    /// Where this copy goes. Nothing: nothing of its kind is replaced.
    pub fn copy(&self, copy: Spare) -> Option<&PathBuf> {
        match copy {
            Spare::Project => self.replaced.as_ref(),
            Spare::Texts => self.texts.as_ref(),
        }
    }
}

impl Parcels {
    /// A copy from some earlier time, for the way back to it: the newest of the projects, and that
    /// of the texts only when there is no other.
    pub fn replaced_before(&self) -> Option<PathBuf> {
        [Spare::Project, Spare::Texts].into_iter().find_map(|copy| {
            let all = zips(&copy.folder(&self.data)).ok()?;
            all.into_iter().max_by_key(|path| fs::metadata(path).and_then(|a| a.modified()).ok())
        })
    }

    /// Takes the copies away with their folders, when those hold nothing else.
    pub(crate) fn without_copies(&self, going: &Going) -> io::Result<()> {
        for copy in Spare::BOTH {
            if let Some(path) = going.copy(copy) {
                gone(fs::remove_file(path))?;
            }
        }
        no_empty_folders(&self.data);
        Ok(())
    }
}

/// Deletes the texts of sessions that files have replaced, in all projects. `data` is the data
/// folder. What was replaced of the projects themselves stays.
pub fn remove_replaced_texts(data: &Path) -> io::Result<()> {
    let all = match zips(&Spare::Texts.folder(data)) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        all => all?,
    };
    // One that is held by another program is no reason to leave the others.
    let done: Vec<_> = all.into_iter().map(|path| gone(fs::remove_file(path))).collect();
    no_empty_folders(data);
    done.into_iter().collect()
}

fn zips(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut all = vec![];
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.extension().is_some_and(|end| end == "zip") && path.is_file() {
            all.push(path);
        }
    }
    Ok(all)
}

/// The one of the texts lies in the other.
fn no_empty_folders(data: &Path) {
    for copy in Spare::BOTH {
        let _ = fs::remove_dir(copy.folder(data));
    }
}

/// What is not there needs no removing.
pub fn gone(done: io::Result<()>) -> io::Result<()> {
    match done {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        done => done,
    }
}
