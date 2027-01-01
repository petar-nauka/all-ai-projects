//! What is of Claude Code alone in a conversation that is kept on the disk: the opened
//! conversation with the effort and who approves, as they were chosen for it, and the name of the files. How it is written and read is in `desk_talk::kept`.

use crate::view::{EFFORTS, Open, Own, Who};
use desk_talk::kept::{self, Files, Form};
use serde::{Deserialize, Serialize};
use std::io;
use std::path::Path;

pub(crate) use desk_talk::kept::{KeptError, body};

/// Never changed: the conversations that the person has are found and read by it.
pub(crate) const FORM: Form = Form { name: "claude", first: "desk-claude-kept 1" };

/// The opened conversation, and what Claude Code does not remember of it. The model it has itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct With {
    #[serde(flatten)]
    pub open: Open,
    /// None in a file from before 2026-12-30, and then no word of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    effort: Option<String>,
    /// Only when it is not the person. Kept as a word: one that is not known here damages nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    approves: Option<String>,
}

/// The word for [`Who::Claude`].
const BY_ITSELF: &str = "claude";

impl With {
    pub fn of(open: Open, effort: Option<String>, who: Who) -> Self {
        let approves = (who == Who::Claude).then(|| BY_ITSELF.into());
        Self { open, effort, approves }
    }

    /// The person, unless this very word stands there.
    pub fn who(&self) -> Who {
        if self.approves.as_deref() == Some(BY_ITSELF) { Who::Claude } else { Who::Person }
    }

    /// Only one that the page has too: it goes with the next start.
    pub fn effort(&self) -> Option<String> {
        self.effort.clone().filter(|name| EFFORTS.contains(&&**name))
    }
}

/// Who was logged in is not kept: Claude Code says it only with the email of the account.
pub(crate) type Head = kept::Head<(), With>;
pub(crate) type Kept = kept::Kept<(), With, Own>;

/// Removes every kept conversation in this folder, and the folder when nothing else is in it.
pub fn remove_kept(folder: &Path) -> io::Result<()> {
    kept::remove_kept(folder, FORM)
}

/// The number of the conversation of this place that went to a terminal, and who approved in it, as far
/// as the disk has them. For someone who only looks.
pub fn handed_from(folder: &Path, place: &str) -> Option<(String, Who)> {
    let kept: Kept = Files::of(folder, place, FORM).ok()?.look().ok()??;
    let who = kept.head.open.who();
    let open = kept.head.open.open;
    (open.handed && !open.id.is_empty()).then_some((open.id, who))
}

/// Who approves in the conversation that is kept for this place. For someone who only looks. Nothing for
/// one that came from another computer: who approves is chosen on this one.
pub fn kept_who(folder: &Path, place: &str) -> Option<Who> {
    let kept: Kept = Files::of(folder, place, FORM).ok()?.look().ok()??;
    (!kept.is_brought()).then(|| kept.head.open.who())
}

/// Whether a conversation with Claude Code is kept in this folder for this place.
pub fn is_kept(folder: &Path, place: &str) -> bool {
    kept::is_kept(folder, place, FORM)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::Entry;
    use std::collections::BTreeMap;

    #[test]
    fn the_kinds_of_claude_code_come_back_as_they_were() {
        let folder = tempfile::tempdir().unwrap();
        let files = Files::of(folder.path(), "session-1", FORM).unwrap();
        let open = Open {
            id: "00000000-0000-4000-8000-000000000001".into(),
            folder: "C:\\проба".into(),
            version: None,
            model: Some("stand-in".into()),
            mode: Some("default".into()),
            handed: true,
        };
        let head = Head {
            account: "work".into(),
            account_name: "Работа".into(),
            who: None,
            open: With::of(open, Some("high".into()), Who::Claude),
            fill: None,
            going: false,
            cut: false,
        };
        let entries = vec![
            Entry::Own(Own::Helper { text: "**помощник**".into() }),
            Entry::Own(Own::Words { words: "не там".into() }),
            Entry::Own(Own::Refused { name: "x".into(), words: "not found".into() }),
            Entry::Own(Own::StillAsks { words: "auto mode unavailable".into() }),
            Entry::Own(Own::Blocked {
                tool: "Bash".into(), check: true, why: "опасно".into()
            }),
            Entry::Own(Own::Handed { back: true }),
            Entry::Own(Own::Cut),
            Entry::Own(Own::Unnamed { who: Who::Claude }),
            Entry::Own(Own::Unseen { other: true }),
            Entry::Own(Own::Strange { names: BTreeMap::from([("new_kind".into(), 2)]), broken: 1 }),
        ];
        files.write(&body(head.clone(), &entries)).unwrap();
        let kept: Kept = files.read().unwrap().unwrap();
        assert_eq!((kept.head, kept.entries), (head, entries));
    }

    /// As one from 0.2.0 is, and one that somebody has changed.
    #[test]
    fn a_choice_that_is_not_there_or_not_known_comes_back_as_none() {
        let folder = tempfile::tempdir().unwrap();
        let files = Files::of(folder.path(), "session-1", FORM).unwrap();
        for (chosen, who) in [
            ("", Who::Person),
            (r#","effort":"--resume","approves":"bypassPermissions""#, Who::Person),
            (r#","approves":"Claude""#, Who::Person),
            (r#","approves":"claude""#, Who::Claude),
        ] {
            files
                .write(&format!(
                    r#"{{"account":"work","account_name":"Работа","who":null,"open":{{"id":"1","folder":"C:\\проба","version":null,"model":null,"mode":null{chosen}}},"fill":null,"going":false,"cut":false}}"#
                ))
                .unwrap();
            let kept: Kept = files.read().unwrap().unwrap();
            let open = kept.head.open;
            assert_eq!((&*open.open.id, open.effort(), open.who()), ("1", None, who), "{chosen}");
        }
    }
}
