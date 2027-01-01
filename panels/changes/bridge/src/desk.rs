use desk_changes::{Changes, File, Git, OfDay, Stop, Texts, Unseen};
use desk_words::text;
use std::collections::HashMap;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

/// Which folders may be looked at, and what each page was told last.
#[derive(Clone)]
pub struct ChangesDesk(Arc<Shared>);

struct Shared {
    git: Mutex<Git>,
    projects: Mutex<HashMap<i64, PathBuf>>,
    /// By the label of the webview.
    pages: Mutex<HashMap<String, Page>>,
}

#[derive(Default)]
struct Page {
    project: i64,
    /// The page can ask for the texts of these and of nothing else.
    files: Vec<File>,
    looking: Stop,
    reading: Stop,
}

pub(crate) fn refused(why: &str) -> Unseen {
    Unseen::Refused { why: why.into() }
}

/// What is held here stays whole also when a thread broke while it had it.
fn hold<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl ChangesDesk {
    /// `Git::here()` is the Git of this computer with the variables of this program.
    pub fn new(git: Git) -> Self {
        let (projects, pages) = Default::default();
        Self(Arc::new(Shared { git: Mutex::new(git), projects, pages }))
    }

    pub fn set_git(&self, git: Git) {
        *hold(&self.0.git) = git;
    }

    /// All the projects of the window, by its own numbers.
    pub fn set_projects(&self, projects: impl IntoIterator<Item = (i64, PathBuf)>) {
        *hold(&self.0.projects) = projects.into_iter().collect();
    }

    fn folder(&self, project: i64) -> Result<PathBuf, Unseen> {
        let known = hold(&self.0.projects).get(&project).cloned();
        known.ok_or_else(|| {
            refused(text(
                "Този проект не е отворен в програмата.",
                "This project is not open in the program.",
            ))
        })
    }

    /// Asks Git now. An earlier question of the same page is given up.
    pub fn look(&self, page: &str, project: i64) -> Result<Changes, Unseen> {
        let stop = Stop::default();
        {
            let mut pages = hold(&self.0.pages);
            let page = pages.entry(page.into()).or_default();
            page.looking.now();
            page.looking = stop.clone();
            if page.project != project {
                page.reading.now();
                *page = Page { project, looking: stop.clone(), ..Page::default() };
            }
        }
        let folder = self.folder(project)?;
        let git = hold(&self.0.git).clone();
        let answer = git.look(&folder, &stop);
        let mut pages = hold(&self.0.pages);
        // One that was given up at its very end must not take the place of a newer one.
        if stop.asked() {
            return Err(Unseen::Stopped);
        }
        if let Some(page) = pages.get_mut(page) {
            page.files = answer.as_ref().map(|seen| seen.files.clone()).unwrap_or_default();
        }
        answer
    }

    /// The two texts of a file from the last list of this page.
    pub fn texts(&self, page: &str, project: i64, path: &str) -> Result<Texts, Unseen> {
        let gone = || {
            refused(text(
                "Файлът вече не е в списъка. Натисни „Обнови“.",
                "The file is no longer in the list. Press “Refresh”.",
            ))
        };
        let folder = self.folder(project)?;
        let stop = Stop::default();
        let file = {
            let mut pages = hold(&self.0.pages);
            let page = pages.get_mut(page).filter(|p| p.project == project).ok_or_else(gone)?;
            page.reading.now();
            page.reading = stop.clone();
            page.files.iter().find(|file| file.path == path).cloned().ok_or_else(gone)?
        };
        let git = hold(&self.0.git).clone();
        git.texts(&folder, &file, &stop)
    }

    /// What a day left in a project, for the page of the day. It touches no list of a page.
    pub fn of_day(
        &self,
        project: i64,
        day: &Range<SystemTime>,
        stop: &Stop,
    ) -> Result<OfDay, Unseen> {
        let folder = self.folder(project)?;
        let git = hold(&self.0.git).clone();
        git.of_day(&folder, day, stop)
    }

    pub fn stop(&self, page: &str) {
        if let Some(page) = hold(&self.0.pages).get(page) {
            page.looking.now();
        }
    }

    pub fn leave(&self, page: &str) {
        if let Some(page) = hold(&self.0.pages).remove(page) {
            page.looking.now();
            page.reading.now();
        }
    }
}
