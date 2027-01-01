//! What is of Codex alone in a conversation that is kept on the disk: the words for who was
//! logged in and for the opened conversation, and the name of the files. How it is written and
//! read is in `desk_talk::kept`.

use crate::view::{Open, Own, Who};
use desk_talk::kept::{self, Form};
use std::io;
use std::path::Path;

pub(crate) use desk_talk::kept::{KeptError, body};

/// Never changed: the conversations that the person has are found and read by it.
pub(crate) const FORM: Form = Form { name: "codex", first: "desk-codex-kept 1" };

pub(crate) type Head = kept::Head<Who, Open>;
pub(crate) type Kept = kept::Kept<Who, Open, Own>;

/// Removes every kept conversation in this folder, and the folder when nothing else is in it.
pub fn remove_kept(folder: &Path) -> io::Result<()> {
    kept::remove_kept(folder, FORM)
}

/// Whether a conversation with Codex is kept in this folder for this place.
pub fn is_kept(folder: &Path, place: &str) -> bool {
    kept::is_kept(folder, place, FORM)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::{Entry, Form as Shape, Piece, Reviewed};
    use desk_talk::kept::Files;
    use desk_talk::{Ask, By, Change, Fill, Place, Request, Sent, Waits};
    use serde_json::json;

    fn head() -> Head {
        Head {
            account: "work".into(),
            account_name: "Работа".into(),
            who: Some(Who::Chatgpt {
                email: Some("az@example.com".into()),
                plan: "plus".into(),
                workspace: None,
            }),
            open: Open {
                id: "conversation-1".into(),
                folder: "C:\\проект".into(),
                model: "stand-in".into(),
                effort: None,
                reviewer: "person",
                approvals: json!("on-request"),
                sandbox_asked: Some("workspaceWrite"),
                sandbox: json!({ "type": "readOnly" }),
            },
            fill: Some(Fill { used: 7, whole: None }),
            going: false,
            cut: false,
        }
    }

    fn request(state: Waits) -> Entry {
        Entry::Request(Request {
            number: 1,
            what: "command".into(),
            reason: None,
            command: Some("echo ѝ".into()),
            folder: None,
            root: None,
            network: None,
            permissions: Some(json!({ "network": { "enabled": true } })),
            changes: vec![],
            server: None,
            elsewhere: false,
            raw: serde_json::Value::Null,
            state,
        })
    }

    /// One of every kind, as it stands when nothing waits.
    fn all() -> Vec<Entry> {
        let change = Change {
            path: "а.md".into(),
            how: "update".into(),
            to: None,
            diff: "-старо\n+ново\r\n".into(),
        };
        let ask = Ask {
            id: "q".into(),
            header: "Цвят".into(),
            text: "Какъв?".into(),
            choices: vec![("Зелен".into(), "като бутоните".into())],
            other: true,
            secret: true,
            answer: None,
        };
        let finding = |place| Piece::Finding {
            title: "Пази се".into(),
            grave: Some(1),
            place,
            from: 1,
            to: 2,
            body: "**тук**".into(),
        };
        vec![
            Entry::Person {
                text: "ред\nред \u{2028} „ѝ“ \\ \" 👨‍👩‍👧".into(),
                sent: Sent::Refused { why: "не".into(), late: false },
                pictures: vec!["снимка.png".into()],
                skills: vec!["s".into()],
                files: vec!["C:\\а.md".into()],
                middle: true,
                mark: None,
            },
            Entry::Answer {
                text: "# Да".into(),
                finished: true,
                by: Some(By { model: "m".into(), effort: Some("low".into()) }),
            },
            Entry::Command {
                command: "dir".into(),
                folder: "C:\\".into(),
                status: "failed".into(),
                code: Some(-1),
            },
            Entry::Files { changes: vec![change], status: "completed".into() },
            Entry::Did { what: "plan".into(), text: "1".into(), end: None },
            request(Waits::Accepted),
            Entry::Question { number: 2, blocking: true, parts: vec![ask], state: Waits::Answered },
            Entry::Cannot {
                number: 3,
                method: "x/y".into(),
                raw: serde_json::Value::Null,
                state: Waits::Gone,
            },
            Entry::Own(Own::Review {
                of: Reviewed::Commit { short: "abc".into(), title: "т".into() },
                sent: Sent::Yes,
            }),
            Entry::Own(Own::Findings {
                form: Shape::List,
                words: "Две".into(),
                parts: vec![
                    finding(Place::Inside { path: "а".into(), whole: "C:\\а".into() }),
                    finding(Place::Missing { path: "б".into() }),
                    finding(Place::Outside { path: "..".into() }),
                    Piece::Text { text: "друго".into() },
                ],
            }),
            Entry::TurnEnded { how: "failed", why: "лимит".into() },
            Entry::TurnEnded { how: "lost", why: String::new() },
            Entry::Trouble { why: "мрежа".into(), goes_on: true },
            Entry::Own(Own::SelfReview { decided: None }),
            Entry::Returned { turns: 3 },
        ]
    }

    fn files(folder: &Path) -> Files {
        Files::of(folder, "session-1", FORM).unwrap()
    }

    #[test]
    fn every_kind_of_entry_comes_back_as_it_was() {
        let folder = tempfile::tempdir().unwrap();
        let files = files(folder.path());
        files.write(&body(head(), &all())).unwrap();
        let kept: Kept = files.read().unwrap().unwrap();
        assert_eq!((kept.head, kept.entries), (head(), all()));
        assert!(kept.at > 1_700_000_000_000);
        let names: Vec<_> = std::fs::read_dir(folder.path()).unwrap().collect();
        assert_eq!(names.len(), 1, "no unfinished file is left");
    }

    /// What a review found is an answer too, and the rest of what only Codex has is none.
    #[test]
    fn the_search_looks_in_what_a_review_found() {
        use desk_talk::search::{Search, Shelf, Words};
        let folder = tempfile::tempdir().unwrap();
        files(folder.path()).write(&body(head(), &all())).unwrap();
        let entries = |typed: &str| {
            let keep = kept::Keep {
                folder: folder.path().into(),
                account: "work".into(),
                account_name: String::new(),
            };
            let shelf = Shelf::of::<Who, Open, Own>(keep, FORM, |open| Some(open.id.clone()));
            let search = Search::start(vec![shelf], Words::of(typed).unwrap());
            let places = search.next().unwrap().places;
            places.iter().map(|place| (place.entry, place.person)).collect::<Vec<_>>()
        };
        for typed in ["две пази", "друго", "тук"] {
            assert_eq!(entries(typed), [(9, false)], "{typed}");
        }
        // The words of the person were refused in the middle of a turn: they went back into the line.
        for typed in ["dir", "ново", "зелен", "лимит", "мрежа", "echo", "abc", "ред"]
        {
            assert_eq!(entries(typed), [], "{typed}");
        }
    }

    /// Codex has no conversation yet in which the first message was refused.
    #[test]
    fn what_codex_does_not_have_is_not_written() {
        let now = crate::talk::written_of(head().open, all());
        assert_eq!(now.map(|said| said.is_some()), [false, true]);
    }
}
