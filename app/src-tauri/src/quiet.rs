//! While a file comes into a project, or its files go back to a version, nothing of that project starts; and
//! while something of it runs, no file comes in. Here is which project it is, and what runs.

use desk_words::text;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Why nothing starts in a project now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    Comes,
    GoesBack,
}

impl Why {
    pub fn words(self) -> &'static str {
        match self {
            Self::Comes => comes(),
            Self::GoesBack => text(
                "Файловете на проекта се връщат към запазена версия. Опитай пак след малко.",
                "The files of the project are going back to a kept version. Try again in a moment.",
            ),
        }
    }
}

/// For the page, where a start is asked for.
pub fn comes() -> &'static str {
    text(
        "В проекта се взема файл. Опитай пак, когато вземането свърши.",
        "A file is being imported into the project. Try again when the import has ended.",
    )
}

#[derive(Default)]
struct Now {
    last: u64,
    /// The projects that something comes into, each under a number of its own.
    comes: BTreeMap<u64, (i64, Why)>,
    /// The places whose program runs, as the panels call them.
    runs: BTreeMap<u64, String>,
}

/// One for the program.
#[derive(Clone, Default)]
pub struct Quiet(Arc<Mutex<Now>>);

/// Something comes into a project, or a program runs in a place, as long as this lives. So no way
/// of ending can be forgotten: an error, a panic and a closed page drop it too.
pub struct Held {
    quiet: Quiet,
    number: u64,
}

impl Quiet {
    pub fn comes_into(&self, project: i64) -> Held {
        self.hold(|now, number| _ = now.comes.insert(number, (project, Why::Comes)))
    }

    /// Its files go back to a version.
    pub fn goes_back(&self, project: i64) -> Held {
        self.hold(|now, number| _ = now.comes.insert(number, (project, Why::GoesBack)))
    }

    pub fn why_not(&self, project: i64) -> Option<Why> {
        let now = self.now();
        now.comes
            .values()
            .find(|(p, _)| *p == project)
            .map(|(_, why)| *why)
    }

    pub fn runs(&self, place: &str) -> Held {
        self.hold(|now, number| _ = now.runs.insert(number, place.to_owned()))
    }

    /// In the order in which they were started.
    pub fn running(&self) -> Vec<String> {
        self.now().runs.values().cloned().collect()
    }

    fn hold(&self, put: impl FnOnce(&mut Now, u64)) -> Held {
        let mut now = self.now();
        now.last += 1;
        let number = now.last;
        put(&mut now, number);
        Held {
            quiet: self.clone(),
            number,
        }
    }

    fn now(&self) -> MutexGuard<'_, Now> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let mut now = self.quiet.now();
        now.comes.remove(&self.number);
        now.runs.remove(&self.number);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    #[test]
    fn a_project_is_held_until_the_last_that_holds_it_is_dropped() {
        let quiet = Quiet::default();
        assert!(quiet.why_not(1).is_none());
        let (first, second) = (quiet.comes_into(1), quiet.comes_into(1));
        assert!(quiet.why_not(1).is_some() && quiet.why_not(2).is_none());
        drop(first);
        assert!(quiet.why_not(1).is_some(), "the late end of the one before");
        drop(second);
        assert!(quiet.why_not(1).is_none());
    }

    #[test]
    fn a_return_holds_its_project_too_and_says_so() {
        let quiet = Quiet::default();
        let held = quiet.goes_back(1);
        assert_eq!(
            (quiet.why_not(1), quiet.why_not(2)),
            (Some(Why::GoesBack), None)
        );
        assert_ne!(Why::GoesBack.words(), Why::Comes.words());
        drop(held);
        assert_eq!(quiet.why_not(1), None);
    }

    #[test]
    fn a_work_that_breaks_lets_its_project_go() {
        let quiet = Quiet::default();
        let broken = catch_unwind(AssertUnwindSafe(|| {
            let _held = quiet.comes_into(1);
            panic!("the work broke");
        }));
        assert!(broken.is_err() && quiet.why_not(1).is_none());
    }

    #[test]
    fn a_place_started_again_runs_after_the_late_end_of_its_first_program() {
        let quiet = Quiet::default();
        let first = quiet.runs("session-7");
        let other = quiet.runs("terminal-1-2");
        let again = quiet.runs("session-7");
        drop(first);
        assert_eq!(quiet.running(), ["terminal-1-2", "session-7"]);
        drop((other, again));
        assert!(quiet.running().is_empty());
    }
}
