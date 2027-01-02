//! A request for permission as a place beside the conversation shows it, where the person answers
//! without opening the conversation. It is the whole question or it has no "yes": what the row cannot
//! say whole and plainly is answered on the card, which shows everything.
//!
//! The page gives the whole [`Glance`] back with the press, and the bridge answers only when
//! [`Glance::is_still`] the one that waits, under the lock of the conversation. A number would not do:
//! Codex changes a request that waits under the same number.

use crate::view::{Request, is_hidden_sign};
use desk_words::text;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A command of so many signs, in so many lines, stands on the row whole.
const LONGEST: usize = 600;
const LINES: usize = 8;
const REASON: usize = 200;
/// So many files are named; of the others it is said how many they are.
const FILES: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Command,
    /// The names do not show what changes: never with a "yes".
    Files,
}

/// Why a command is answered only on its card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Why {
    /// It does not fit whole.
    Long,
    /// The card warns of something, or a sign in it is hidden.
    Warns,
    /// The request holds something that the row does not say.
    More,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Glance {
    /// The opening of the conversation: another one begins to count the requests again.
    pub talk: u64,
    pub number: u32,
    pub kind: Kind,
    /// The whole command, or nothing when it cannot stand here.
    pub command: Option<String>,
    pub files: Vec<String>,
    /// How many files are not named.
    pub others: usize,
    pub folder: Option<String>,
    pub reason: Option<String>,
    /// A helper asks, and not the conversation itself.
    pub helper: bool,
    /// How many wait behind it in the same conversation.
    pub behind: usize,
    /// A "no" ends the turn, and with it all that waits behind.
    pub ends: bool,
    /// Why there is no "yes" for a command.
    pub why: Option<Why>,
}

/// What only the bridge of a program knows of its request.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Beside {
    /// In the place of the reason of the request.
    pub reason: Option<String>,
    pub helper: bool,
    /// The card warns of something that is not in the request itself.
    pub warns: bool,
    /// The program sent something that stands in no field of the request.
    pub more: bool,
    /// See [`Glance::ends`].
    pub ends: bool,
}

impl Glance {
    /// Nothing for what is neither a command nor a change of files: that is answered on its card.
    pub(crate) fn of(talk: u64, request: &Request, behind: usize, beside: Beside) -> Option<Self> {
        let kind = match &*request.what {
            "command" if request.network.is_none() && request.server.is_none() => Kind::Command,
            "files" if request.server.is_none() => Kind::Files,
            _ => return None,
        };
        // Claude Code gives the beginning of the command when the model said nothing of it.
        let again = |reason: &String| {
            let begins = reason.trim_end_matches('…').trim_end();
            request.command.as_ref().is_some_and(|command| command.starts_with(begins))
        };
        let reason = beside.reason.or_else(|| request.reason.clone()).filter(|one| !again(one));
        let helper = beside.helper || request.elsewhere;
        let why = match kind {
            Kind::Files => None,
            Kind::Command => {
                let warns = beside.warns || helper || request.root.is_some();
                why(request, reason.as_deref(), warns, beside.more)
            }
        };
        let is_command = kind == Kind::Command;
        let plain = |text: &String| is_plain(text);
        Some(Self {
            talk,
            number: request.number,
            kind,
            command: request.command.clone().filter(|_| is_command && why.is_none()),
            files: request.changes.iter().take(FILES).map(|one| seen(&one.path)).collect(),
            others: request.changes.len().saturating_sub(FILES),
            folder: request.folder.clone().filter(plain),
            reason: reason.filter(|text| is_plain(text) && !is_longer(text, REASON)),
            helper,
            behind,
            ends: beside.ends,
            why,
        })
    }

    /// Whether a "yes" can be given to it here.
    pub fn may(&self) -> bool {
        self.kind == Kind::Command && self.command.is_some() && self.why.is_none()
    }

    /// Whether the one that waits now is the one that was read. What came behind it in the meantime
    /// changes nothing for a "yes", and for a "no" only when that takes the others with it.
    pub fn is_still(&self, now: &Self, yes: bool) -> bool {
        if yes || !self.ends {
            return Self { behind: now.behind, ..self.clone() } == *now;
        }
        self == now
    }
}

fn why(request: &Request, reason: Option<&str>, warns: bool, more: bool) -> Option<Why> {
    let Some(command) = request.command.as_deref().filter(|one| !one.trim().is_empty()) else {
        return Some(Why::Warns);
    };
    let texts = [Some(command), reason, request.folder.as_deref()];
    if warns || !texts.into_iter().flatten().all(is_plain) {
        return Some(Why::Warns);
    }
    // A command that changes files is not one that the row can say.
    if more || !request.changes.is_empty() {
        return Some(Why::More);
    }
    let long = is_longer(command, LONGEST)
        || command.lines().count() > LINES
        || reason.is_some_and(|reason| is_longer(reason, REASON));
    long.then_some(Why::Long)
}

/// What is said when an answer came for what is not asked any more.
pub fn other_by_now() -> &'static str {
    text(
        "Искането вече е друго и нищо не е отговорено. Прочети го отново.",
        "The request is another one by now, and nothing was answered. Read it again.",
    )
}

/// The form in which a known field is understood.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Text,
    Number,
    Flag,
    /// Looked at elsewhere, or nothing that it can hold widens what the command may do.
    Any,
}

/// Whether `of` has a field that says something and is not among `known`, or is there in another form. What
/// is not an object at all is not understood. A name belongs in `known` when the row says it, when something
/// else here looks at it, or when it does not widen what the command may do.
pub fn holds_more(of: &Value, known: &[(&str, Field)]) -> bool {
    let says = |value: &Value| match value {
        Value::Null | Value::Bool(false) => false,
        Value::String(text) => !text.is_empty(),
        Value::Array(all) => !all.is_empty(),
        Value::Object(all) => !all.is_empty(),
        _ => true,
    };
    let fits = |value: &Value, form: Field| match form {
        Field::Text => value.is_string(),
        Field::Number => value.is_number(),
        Field::Flag => value.is_boolean(),
        Field::Any => true,
    };
    let is_known = |name: &str, value: &Value| {
        known.iter().any(|(one, form)| *one == name && fits(value, *form))
    };
    of.as_object()
        .is_none_or(|all| all.iter().any(|(name, value)| says(value) && !is_known(name, value)))
}

fn is_longer(text: &str, most: usize) -> bool {
    text.chars().nth(most).is_some()
}

/// Nothing in it is hidden. Lines and tabs are seen; a `\r` alone draws over what stands before it.
fn is_plain(text: &str) -> bool {
    !text.replace("\r\n", "\n").contains(|c| !matches!(c, '\n' | '\t') && is_hidden_sign(c))
}

/// The name of a file, in one line.
fn seen(path: &str) -> String {
    path.chars().map(|c| if is_hidden_sign(c) { '⍰' } else { c }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::{Change, Waits};
    use serde_json::{Value, json};

    fn command(text: &str) -> Request {
        Request {
            number: 1,
            what: "command".into(),
            reason: Some("опит".into()),
            command: Some(text.into()),
            folder: Some(r"C:\проект".into()),
            root: None,
            network: None,
            permissions: None,
            changes: vec![],
            server: None,
            elsewhere: false,
            raw: Value::Null,
            state: Waits::Waiting,
        }
    }

    fn glance(request: &Request) -> Glance {
        Glance::of(7, request, 0, Beside::default()).unwrap()
    }

    fn change(path: &str) -> Change {
        serde_json::from_value(json!({ "path": path, "how": "update", "diff": "+1\n" })).unwrap()
    }

    #[test]
    fn a_plain_command_stands_whole_and_can_be_allowed() {
        let text = "git add .\n\tgit commit -m \"опит\"";
        let one = glance(&command(text));
        assert!(one.may());
        assert_eq!(one.command.as_deref(), Some(text));
        assert!(glance(&command("dir\r\ncd ..")).may());
        assert!(glance(&command(&"а".repeat(LONGEST))).may());
        assert!(glance(&command(&["dir"; LINES].join("\n"))).may());
    }

    #[test]
    fn what_does_not_fit_whole_has_no_yes_and_is_not_shown_cut() {
        let reason = Request { reason: Some("а".repeat(REASON + 1)), ..command("dir") };
        for request in
            [command(&"а".repeat(LONGEST + 1)), command(&["dir"; LINES + 1].join("\n")), reason]
        {
            let one = glance(&request);
            assert_eq!((one.may(), one.why, &one.command), (false, Some(Why::Long), &None));
        }
    }

    #[test]
    fn what_the_card_warns_of_has_no_yes() {
        let plain = command("dir");
        for request in [
            Request { command: None, ..plain.clone() },
            Request { command: Some(" ".into()), ..plain.clone() },
            Request { root: Some(r"C:\".into()), ..plain.clone() },
            Request { elsewhere: true, ..plain.clone() },
            Request { reason: Some("а\u{202e}б".into()), ..plain.clone() },
            Request { folder: Some("C:\\а\u{ad}б".into()), ..plain.clone() },
            command("dir\rcls"),
        ] {
            assert_eq!(glance(&request).why, Some(Why::Warns), "{request:?}");
        }
        let with = |beside| Glance::of(7, &plain, 0, beside).unwrap();
        assert_eq!(with(Beside { warns: true, ..Beside::default() }).why, Some(Why::Warns));
        assert_eq!(with(Beside { helper: true, ..Beside::default() }).why, Some(Why::Warns));
        assert_eq!(with(Beside { more: true, ..Beside::default() }).why, Some(Why::More));
        let changes = Request { changes: vec![change("а.md")], ..plain };
        assert_eq!(glance(&changes).why, Some(Why::More));
    }

    /// Every sign that the card writes out, one by one: `hidden-signs.json` is what the page knows, and
    /// `scripts/hidden.mjs` holds the page to it.
    #[test]
    fn no_hidden_sign_stands_beside_a_yes() {
        let ranges: Vec<(String, String)> =
            serde_json::from_str(include_str!("../../hidden-signs.json")).unwrap();
        let number = |text: &str| u32::from_str_radix(text, 16).unwrap();
        let listed = |c: char| {
            ranges.iter().any(|(from, to)| (number(from)..=number(to)).contains(&(c as u32)))
        };
        for c in '\0'..=char::MAX {
            assert_eq!(is_hidden_sign(c), listed(c), "U+{:04X}", c as u32);
            if listed(c) && !matches!(c, '\n' | '\t') {
                assert!(!glance(&command(&format!("dir {c} x"))).may(), "U+{:04X}", c as u32);
            }
        }
    }

    #[test]
    fn a_reason_that_is_the_beginning_of_the_command_is_not_said() {
        let of = |reason: &str| {
            glance(&Request { reason: Some(reason.into()), ..command("mkdir нова папка") })
        };
        assert_eq!(of("mkdir нова…").reason, None);
        assert!(of("mkdir нова…").may());
        assert_eq!(of("Прави папка").reason.as_deref(), Some("Прави папка"));
    }

    #[test]
    fn a_field_that_is_not_known_is_seen_when_it_says_something() {
        let known = [
            ("command", Field::Text),
            ("background", Field::Flag),
            ("timeout", Field::Number),
            ("seen", Field::Any),
        ];
        for quiet in [
            json!({ "command": "dir" }),
            json!({ "a": null, "b": false, "c": "", "d": [], "e": {} }),
        ] {
            assert!(!holds_more(&quiet, &known), "{quiet}");
        }
        for loud in [
            json!({ "a": true }),
            json!({ "a": 0 }),
            json!({ "a": "б" }),
            json!({ "a": [null] }),
            json!("dir"),
        ] {
            assert!(holds_more(&loud, &known), "{loud}");
        }
    }

    #[test]
    fn files_are_named_and_never_allowed_here() {
        let names: Vec<_> = (0..FILES + 2).map(|n| change(&format!("{n}\u{202e}.md"))).collect();
        let one = glance(&Request { what: "files".into(), changes: names, ..command("dir") });
        assert_eq!(
            (one.kind, one.may(), one.others, one.files.len()),
            (Kind::Files, false, 2, FILES)
        );
        assert_eq!((&*one.files[0], &one.command), ("0⍰.md", &None));
    }

    /// The kind comes from the word of the request: in `command` OpenCode has also the code of a
    /// script, the path of a reading and the words of a search.
    #[test]
    fn what_is_no_command_is_not_taken_for_one() {
        for what in ["execute", "read", "grep", "input", "permissions", "tool", "serverAsks"] {
            let request = Request { what: what.into(), ..command("dir") };
            assert_eq!(Glance::of(7, &request, 0, Beside::default()), None, "{what}");
        }
        let network = Request { network: Some(json!({ "host": "а.bg" })), ..command("dir") };
        assert_eq!(Glance::of(7, &network, 0, Beside::default()), None);
    }

    #[test]
    fn an_answer_goes_only_to_what_was_read() {
        let read = glance(&command("dir"));
        assert!(read.is_still(&read, true));
        let others = [
            glance(&command("del *")),
            glance(&Request { number: 2, ..command("dir") }),
            glance(&Request { folder: Some(r"C:\".into()), ..command("dir") }),
            glance(&Request { reason: None, ..command("dir") }),
            Glance { talk: 8, ..read.clone() },
        ];
        for other in others {
            assert!(!read.is_still(&other, true) && !read.is_still(&other, false), "{other:?}");
        }
        let more = Glance { behind: 1, ..read.clone() };
        assert!(read.is_still(&more, true) && read.is_still(&more, false));
        // Its "no" would take away a second one that nobody has read.
        let ends = |behind| Glance { ends: true, behind, ..read.clone() };
        assert!(ends(0).is_still(&ends(1), true) && !ends(0).is_still(&ends(1), false));
    }

    #[test]
    fn the_page_gives_it_back_as_it_was() {
        let one = glance(&command("dir\n\"ѝ\""));
        let line = serde_json::to_string(&one).unwrap();
        assert_eq!(serde_json::from_str::<Glance>(&line).unwrap(), one);
    }
}
