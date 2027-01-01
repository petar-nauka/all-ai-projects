//! The search in what was said, over the conversations that are kept for the account and the
//! project of a place, and one of them read as it is on the disk. Codex is not asked, nothing
//! starts, and nothing is written. No error says a word of a conversation or one that was typed.

use super::past::is_one_of;
use super::{Talk, Talks, lock};
use crate::kept::{FORM, Head, Kept};
use crate::view::{Entry, Open, Own, Who};
use desk_talk::kept::{Files, Record};
use desk_talk::search::{Portion, Search, Shelf, Words};
use desk_words::{say, text};
use serde::Serialize;
use std::path::Path;
use std::sync::Arc;

/// The search that goes on, and the number that it has. There is one for a place.
#[derive(Default)]
pub(super) struct Looks {
    count: u32,
    now: Option<Arc<Search>>,
}

/// A kept conversation, to be read.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SaidCopy {
    pub id: String,
    /// When it was kept, in milliseconds since 1970.
    pub at: u64,
    /// The oldest part is left out.
    pub cut: bool,
    pub entries: Vec<Entry>,
}

impl Talk {
    fn kept_here(&self) -> Result<&Record, String> {
        let not_kept = text(
            "Тази сесия не се пази на диска, затова няма в какво да се търси.",
            "This session is not kept on the disk, so there is nothing to search in.",
        );
        self.record.as_ref().ok_or_else(|| not_kept.into())
    }

    fn find_said(&self, typed: &str) -> Result<u32, String> {
        let keep = self.kept_here()?.keep.clone();
        let folders = self.folders();
        let mine = move |open: &Open| {
            is_one_of(&folders, Path::new(&open.folder)).then(|| open.id.clone())
        };
        let words = Words::of(typed)
            .ok_or(text("Няма дума, която да се търси.", "There is no word to search for."))?;
        let mut looks = lock(&self.looks);
        // Nothing of the one before is read any more when the new one begins.
        if let Some(before) = looks.now.take() {
            before.stop();
        }
        looks.count += 1;
        let shelf = Shelf::of::<Who, Open, Own>(keep, FORM, mine);
        looks.now = Some(Arc::new(Search::start(vec![shelf], words)));
        Ok(looks.count)
    }

    fn more_said(&self, number: u32) -> Option<Portion> {
        let search = {
            let looks = lock(&self.looks);
            looks.now.as_ref().filter(|_| looks.count == number).map(Arc::clone)
        };
        search?.next()
    }

    /// Calls the search off: when this returns, nothing of it is read any more.
    pub(super) fn said_over(&self) {
        let now = lock(&self.looks).now.take();
        if let Some(search) = now {
            search.stop();
        }
    }

    fn read_said(&self, of: &str) -> Result<SaidCopy, String> {
        let gone = text(
            "Този разговор вече го няма сред запазените.",
            "This conversation is no longer among those that are kept.",
        );
        let keep = &self.kept_here()?.keep;
        let files = Files::of(&keep.folder, of, FORM).map_err(|_| gone)?;
        let kept: Kept = files
            .look()
            .map_err(|e| {
                say!(
                    "Запазеният разговор не се чете. {e}",
                    "The kept conversation cannot be read. {e}"
                )
            })?
            .filter(|kept: &Kept| kept.head.account == keep.account)
            .filter(|kept| is_one_of(&self.folders(), Path::new(&kept.head.open.folder)))
            .ok_or(gone)?;
        let Kept { at, head: Head { open, cut, .. }, entries } = kept;
        Ok(SaidCopy { id: open.id, at, cut, entries })
    }
}

impl Talks {
    /// Begins a search for these words in what was said in the conversations that
    /// [`Talks::keeping`] keeps in the folder of this place, for its account and its project. The
    /// one before it is called off. Gives its number for [`Talks::more_said`].
    pub fn find_said(&self, owner: &str, place: &str, typed: &str) -> Result<u32, String> {
        self.get(owner, place)?.find_said(typed)
    }

    /// Waits for the next part of the search with this number. Nothing when it was called off, or
    /// when its last part was given.
    pub fn more_said(
        &self,
        owner: &str,
        place: &str,
        number: u32,
    ) -> Result<Option<Portion>, String> {
        Ok(self.get(owner, place)?.more_said(number))
    }

    /// Calls it off. [`Talks::past_over`] and the closing of the place do the same.
    pub fn said_over(&self, owner: &str, place: &str) {
        if let Ok(talk) = self.get(owner, place) {
            talk.said_over();
        }
    }

    /// The conversation that is kept for the place `of`, in the folder and for the account and the
    /// project of this one. It is only read: what stands here stays, and nothing starts.
    pub fn read_said(&self, owner: &str, place: &str, of: &str) -> Result<SaidCopy, String> {
        self.get(owner, place)?.read_said(of)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Me, Opening, What};
    use desk_codex::Start;
    use desk_talk::kept::Keep;
    use std::path::PathBuf;
    use std::time::Duration;

    /// Asked of the search itself: its number is refused after a new one, stopped or not.
    #[test]
    fn a_new_search_stops_the_one_before_it() {
        let folder = tempfile::tempdir().unwrap();
        let (project, kept) = (folder.path().to_owned(), folder.path().join("kept"));
        let me = Me { name: "a".into(), title: "a".into(), version: "1".into() };
        let talks = Talks::new(me).keeping(move |_, _| {
            Some(Keep { folder: kept.clone(), account: "work".into(), account_name: "work".into() })
        });
        let what = What {
            start: Start {
                program: PathBuf::new(),
                first_arguments: vec![],
                folder: project.clone(),
                variables: vec![],
                patience: Duration::ZERO,
            },
            project,
            approvals: None,
            sandbox: None,
            model: None,
            conversation: None,
        };
        let how = Opening { waits: true, keep: true };
        talks.open_as("window", "a", how, || Some(what), |_| true).unwrap();
        let talk = talks.get("window", "a").unwrap();
        talk.find_said("word").unwrap();
        let before = lock(&talk.looks).now.clone().unwrap();
        talk.find_said("word").unwrap();
        assert!(before.next().is_none(), "it still gives what it finds");
    }
}
