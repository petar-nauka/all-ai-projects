//! A review of changes: what can be asked for, and what comes back. Codex 0.180.0 gives the
//! findings as one text and not as fields (`protocol/src/review_format.rs`), so they are read
//! out of it here. What does not have that form stays as a text: nothing is dropped.

use serde_json::{Value, json};

/// What is reviewed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// What is not committed: staged, not staged, and new files.
    Uncommitted,
    /// One commit. The title is only for the words around it.
    Commit { sha: String, title: Option<String> },
    /// What the current branch and the files on the disk have beside this branch.
    Branch(String),
    /// What Codex says in words that are not known here. It cannot be asked for.
    Other(String),
}

impl Target {
    /// `None` for what cannot be asked for.
    pub(crate) fn params(&self, conversation: &str) -> Option<Value> {
        let target = match self {
            Self::Uncommitted => json!({ "type": "uncommittedChanges" }),
            Self::Commit { sha, title } => json!({ "type": "commit", "sha": sha, "title": title }),
            Self::Branch(branch) => json!({ "type": "baseBranch", "branch": branch }),
            Self::Other(_) => return None,
        };
        Some(json!({ "threadId": conversation, "target": target, "delivery": "inline" }))
    }

    /// From the words by which Codex names it in an `enteredReviewMode`
    /// (`prompts/src/review_request.rs`, `user_facing_hint`).
    pub fn read(words: &str) -> Self {
        let branch = words.strip_prefix("changes against '").and_then(|w| w.strip_suffix('\''));
        if words == "current changes" {
            return Self::Uncommitted;
        }
        if let Some(branch) = branch {
            return Self::Branch(branch.into());
        }
        let commit = words.strip_prefix("commit ").map(|rest| match rest.split_once(": ") {
            Some((sha, title)) => (sha, Some(title.to_owned())),
            None => (rest, None),
        });
        match commit {
            Some((sha, title)) if is_sha(sha) => Self::Commit { sha: sha.into(), title },
            _ => Self::Other(words.into()),
        }
    }
}

fn is_sha(text: &str) -> bool {
    (4..=64).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// What a review ended with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Review {
    /// Nothing: it was stopped, it failed, or the model said nothing.
    Empty,
    /// Only words, with no finding apart from them. By the guidelines of Codex this is how a
    /// review looks that found nothing; a model that did not keep to its form looks so too.
    Words(String),
    /// The words about the whole, which can be empty, and what was found.
    Found { words: String, parts: Vec<Piece> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece {
    Finding(Finding),
    /// Something among the findings that does not have their form.
    Text(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub title: String,
    /// How grave the model called it, from 0, the gravest, to 3. `None`: it did not say.
    pub grave: Option<u8>,
    /// As Codex wrote it: it asks the model for a whole path, and does not look at it.
    pub path: String,
    pub from: u32,
    pub to: u32,
    /// Markdown.
    pub body: String,
}

const NOTHING: &str = "Reviewer failed to output a response.";
const HEADS: [&str; 2] = ["Full review comments:", "Review comment:"];

impl Review {
    /// From the text of an `exitedReviewMode`.
    pub fn read(text: &str) -> Self {
        let text = text.trim();
        if text.is_empty() || text == NOTHING {
            return Self::Empty;
        }
        let lines: Vec<&str> = text.lines().collect();
        // The words about the whole can hold such a line too: the findings come after the first
        // one that is followed by nothing else.
        let heads: Vec<usize> = (0..lines.len())
            .filter(|&at| HEADS.contains(&lines[at]) && (at == 0 || lines[at - 1].is_empty()))
            .collect();
        let found = |at: usize| (at, pieces(&lines[at + 1..]));
        let whole = |parts: &[Piece]| {
            !parts.is_empty() && parts.iter().all(|p| matches!(p, Piece::Finding(_)))
        };
        let some = |parts: &[Piece]| parts.iter().any(|p| matches!(p, Piece::Finding(_)));
        let all: Vec<_> = heads.into_iter().map(found).collect();
        let best = all.iter().find(|(_, p)| whole(p)).or_else(|| all.iter().find(|(_, p)| some(p)));
        match best {
            Some((at, parts)) => {
                Self::Found { words: lines[..*at].join("\n").trim().into(), parts: parts.clone() }
            }
            None => Self::Words(text.into()),
        }
    }
}

/// Each finding is `- title — path:from-to`, and its body stands under it, two spaces in.
fn pieces(lines: &[&str]) -> Vec<Piece> {
    let mut all: Vec<Piece> = vec![];
    // The last finding still takes lines of a body.
    let mut open = false;
    for line in lines {
        let last = all.last_mut();
        if let Some(finding) = line.strip_prefix("- ").and_then(head) {
            all.push(Piece::Finding(finding));
            open = true;
        } else if line.trim().is_empty() || (open && line.starts_with("  ")) {
            let (Some(Piece::Finding(Finding { body: text, .. })) | Some(Piece::Text(text))) = last
            else {
                continue;
            };
            text.push_str(line.strip_prefix("  ").unwrap_or(line));
            text.push('\n');
        } else {
            open = false;
            if let Some(Piece::Text(text)) = last {
                text.push_str(line);
                text.push('\n');
            } else {
                all.push(Piece::Text(format!("{line}\n")));
            }
        }
    }
    for piece in &mut all {
        let (Piece::Finding(Finding { body: text, .. }) | Piece::Text(text)) = piece;
        text.truncate(text.trim_end().len());
    }
    all
}

/// The line of a finding without its dash.
fn head(line: &str) -> Option<Finding> {
    let (rest, range) = line.rsplit_once(':')?;
    let (from, to) = range.split_once('-')?;
    let (from, to): (u32, u32) = (from.parse().ok()?, to.parse().ok()?);
    // The title and the folders can hold the dash too. The path is the longest end that can be
    // one: after its letter a path of Windows has no other colon.
    const DASH: &str = " — ";
    let ends = || rest.match_indices(DASH).map(|(at, _)| (at, &rest[at + DASH.len()..]));
    let whole = ends().find(|(_, path)| is_whole(path));
    let (at, path) = whole.or_else(|| ends().last())?;
    if path.trim().is_empty() {
        return None;
    }
    let (grave, title) = grave(rest[..at].trim());
    Some(Finding {
        title: title.into(),
        grave,
        path: path.into(),
        from: from.max(1),
        to: to.max(from).max(1),
        body: String::new(),
    })
}

fn is_whole(path: &str) -> bool {
    let b = path.as_bytes();
    let drive = b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && br"\/".contains(&b[2]);
    if drive { !path[2..].contains(':') } else { path.starts_with(['/', '\\']) }
}

/// The guidelines of the review have the model begin a title with `[P0]` to `[P3]`
/// (`prompts/templates/review/rubric.md`). The number that it also gives apart does not come.
fn grave(title: &str) -> (Option<u8>, &str) {
    let tag = title.strip_prefix("[P").or_else(|| title.strip_prefix("[p"));
    let read = tag.and_then(|rest| {
        let (number, title) = rest.split_once(']')?;
        let number = number.parse().ok().filter(|n| *n <= 3)?;
        Some((Some(number), title.trim_start()))
    });
    read.unwrap_or((None, title))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(grave: Option<u8>, title: &str, path: &str, at: (u32, u32), body: &str) -> Piece {
        let (title, path, body) = (title.into(), path.into(), body.into());
        Piece::Finding(Finding { title, grave, path, from: at.0, to: at.1, body })
    }

    fn found(text: &str) -> (String, Vec<Piece>) {
        match Review::read(text) {
            Review::Found { words, parts } => (words, parts),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_findings_are_read_out_of_the_text_of_codex() {
        // As `format_review_findings_block` of 0.180.0 writes them.
        let text = "Има две грешки.\n\nFull review comments:\n\n- [P1] Не дели на нула — C:\\п\\а.py:10-12\n  Първи ред.\n  \n  ```suggestion\n    x\n  ```\n\n- Без оценка — C:/п/б.py:3-3\n  Друг.";
        let (words, parts) = found(text);
        assert_eq!(words, "Има две грешки.");
        assert_eq!(
            parts,
            [
                finding(
                    Some(1),
                    "Не дели на нула",
                    "C:\\п\\а.py",
                    (10, 12),
                    "Първи ред.\n\n```suggestion\n  x\n```"
                ),
                finding(None, "Без оценка", "C:/п/б.py", (3, 3), "Друг."),
            ]
        );
        // One, with no words about the whole.
        let (words, parts) = found("Review comment:\n\n- [P0] Спира — /tmp/file.rs:10-20");
        assert_eq!(
            (&*words, parts),
            ("", vec![finding(Some(0), "Спира", "/tmp/file.rs", (10, 20), "")])
        );
    }

    #[test]
    fn a_dash_in_the_title_or_in_a_folder_does_not_break_the_path() {
        let one = |line: &str| found(&format!("Review comment:\n\n- {line}")).1.remove(0);
        assert_eq!(
            one("[P2] А — б — C:\\в\\г.md:1-1"),
            finding(Some(2), "А — б", "C:\\в\\г.md", (1, 1), "")
        );
        assert_eq!(
            one("А — C:\\Моят — проект\\г.md:1-2"),
            finding(None, "А", "C:\\Моят — проект\\г.md", (1, 2), "")
        );
        assert_eq!(
            one("Виж C:\\а — C:\\б: в — C:\\г.md:7-9"),
            finding(None, "Виж C:\\а — C:\\б: в", "C:\\г.md", (7, 9), "")
        );
        // Not whole: it is still one.
        assert_eq!(one("А — б — src/a.rs:4-4"), finding(None, "А — б", "src/a.rs", (4, 4), ""));
        // Lines that cannot be.
        assert_eq!(one("А — C:\\б:0-0"), finding(None, "А", "C:\\б", (1, 1), ""));
        assert_eq!(one("А — C:\\б:9-2"), finding(None, "А", "C:\\б", (9, 9), ""));
        for (title, grave) in [("[P4] А", None), ("[P] А", None), ("[p3] А", Some(3))] {
            let Piece::Finding(f) = one(&format!("{title} — C:\\б:1-1")) else { panic!() };
            assert_eq!(f.grave, grave, "{title}");
            assert_eq!(f.title, if grave.is_some() { "А" } else { title });
        }
    }

    #[test]
    fn what_has_another_form_is_a_text_and_stays_in_its_place() {
        let (words, parts) = found(
            "Общо.\n\nFull review comments:\n\n- [P1] А — C:\\а:1-1\n  Тяло.\n\n- Без място\n  Още за него.\n\n- Б — C:\\б:2-2\n\nИ последно.",
        );
        assert_eq!(words, "Общо.");
        assert_eq!(
            parts,
            [
                finding(Some(1), "А", "C:\\а", (1, 1), "Тяло."),
                Piece::Text("- Без място\n  Още за него.".into()),
                finding(None, "Б", "C:\\б", (2, 2), ""),
                Piece::Text("И последно.".into()),
            ]
        );
        // With no finding at all the whole text is words, with its head.
        for text in [
            "Всичко е наред.",
            "Full review comments:\n\n- Без място",
            "Full review comments:",
            "Виж\nReview comment:\n\n- А — C:\\а:1-1",
        ] {
            assert_eq!(Review::read(text), Review::Words(text.into()));
        }
        for text in ["", " \n", NOTHING] {
            assert_eq!(Review::read(text), Review::Empty);
        }
    }

    #[test]
    fn a_head_in_the_words_about_the_whole_is_not_the_one_of_the_findings() {
        let (words, parts) = found(
            "Гледах\n\nReview comment:\n\nпо стария начин.\n\nReview comment:\n\n- А — C:\\а:1-1",
        );
        assert_eq!(words, "Гледах\n\nReview comment:\n\nпо стария начин.");
        assert_eq!(parts, [finding(None, "А", "C:\\а", (1, 1), "")]);
    }

    #[test]
    fn what_is_reviewed_is_known_by_the_words_of_codex() {
        let commit = |sha: &str, title: Option<&str>| Target::Commit {
            sha: sha.into(),
            title: title.map(Into::into),
        };
        for (words, target) in [
            ("current changes", Target::Uncommitted),
            ("changes against 'main'", Target::Branch("main".into())),
            ("commit 1234567: Tidy: colours", commit("1234567", Some("Tidy: colours"))),
            ("commit 1234567", commit("1234567", None)),
            ("commit all of it", Target::Other("commit all of it".into())),
            ("look at it", Target::Other("look at it".into())),
        ] {
            assert_eq!(Target::read(words), target);
        }
    }
}
