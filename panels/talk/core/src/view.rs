//! What a conversation is to the page, in the words of the web side. The bridge of a panel keeps
//! it, so that the panel can leave the page and come back.

use crate::deeds::Mark;
use serde::de::{DeserializeOwned, Error};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

/// What the press will do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Rests {
    /// Go on in the earlier conversation.
    Returns,
    /// Begin the first one.
    New,
}

/// Of a conversation that was kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Earlier {
    /// When it was kept, in milliseconds since 1970.
    pub at: u64,
    /// The oldest part is left out, because it was too large.
    pub cut: bool,
    /// The place is opened with another account now.
    pub other: Option<Other>,
    /// It is not from before the closing: the person took it from the list of the program, and `at` is
    /// when something last happened in it.
    pub listed: bool,
    /// It came with the file of the project from another computer. Told only when it is so.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub brought: bool,
}

/// The names of two accounts, for the person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Other {
    /// With which the conversation was held.
    pub was: String,
    pub now: String,
}

/// What is typed and not sent. The page gives it, and gets it back after the closing.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Line {
    pub text: String,
    pub skills: Vec<String>,
    pub files: Vec<Spot>,
}

/// A file that is named in it, as [`Named`], with [`Found::whole`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spot {
    pub at: usize,
    pub name: String,
    pub path: String,
    pub whole: String,
}

/// One of a few fixed words. It has a name of its own, because serde would borrow a `&str`.
type Word = &'static str;

/// Gives a word that was kept its fixed form again.
pub fn one_of<'de, D: Deserializer<'de>>(from: D, all: &[Word]) -> Result<Word, D::Error> {
    let word = String::deserialize(from)?;
    let known = all.iter().find(|w| **w == word);
    known.copied().ok_or_else(|| Error::custom("a word that is not known"))
}

fn ended<'de, D: Deserializer<'de>>(from: D) -> Result<Word, D::Error> {
    one_of(from, &["interrupted", "failed", "lost"])
}

/// What was found by the letters that the person wrote.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Search {
    /// The best first.
    pub files: Vec<Found>,
    /// The program gave as many as it gives at once, so there can be others.
    pub more: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Found {
    pub name: String,
    /// In the folder of the project, with `/`.
    pub path: String,
    /// The whole path, as the program will get it.
    pub whole: String,
}

/// A file of the project in the text of a message.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Named {
    /// Where `@` and the name begin in the text, in units of UTF-16, as a page counts.
    pub at: usize,
    /// What stands in the text after `@`.
    pub name: String,
    /// [`Found::path`].
    pub path: String,
}

/// In tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fill {
    pub used: u64,
    pub whole: Option<u64>,
}

/// Which model answered, and how long it was to think.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct By {
    pub model: String,
    pub effort: Option<String>,
}

/// A picture for a message, with its name for the person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Picture {
    pub name: String,
    /// `data:image/…;base64,…`: the page gives what it holds and never a path.
    pub url: String,
}

impl Picture {
    pub const MOST_BYTES: usize = 8 * 1024 * 1024;
    /// As long as the text of a picture of 8 MB.
    const LONGEST: usize = Self::MOST_BYTES / 3 * 4 + 64;

    /// Whether a file that begins with these bytes is a PNG, a JPEG, a GIF or a WebP.
    pub fn is_one(bytes: &[u8]) -> bool {
        let begins = [&b"\x89PNG\r\n\x1a\n"[..], b"\xff\xd8\xff", b"GIF87a", b"GIF89a"];
        begins.iter().any(|head| bytes.starts_with(head))
            || (bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP"))
    }

    /// Whether the page gave a picture itself, of a kind and a size that is taken.
    pub fn is_good(&self) -> bool {
        let kinds = ["png", "jpeg", "gif", "webp"];
        let data = self
            .url
            .strip_prefix("data:image/")
            .and_then(|rest| rest.split_once(";base64,"))
            .filter(|(kind, _)| kinds.contains(kind))
            .map(|(_, data)| data);
        data.is_some_and(|data| {
            let sign = |b: u8| b.is_ascii_alphanumeric() || b"+/=".contains(&b);
            !data.is_empty() && data.len() <= Self::LONGEST && data.bytes().all(sign)
        })
    }
}

/// Files that the person drags over the window from another program. `at` is in the points of
/// the screen, from the upper left corner of the page.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Drag {
    Over {
        at: [f64; 2],
    },
    /// They are not over the window any more.
    Gone,
    Dropped {
        at: [f64; 2],
        files: Vec<Fallen>,
    },
}

/// One file that was dropped. Its path is not told.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Fallen {
    pub number: u32,
    pub name: String,
}

/// Why a picture of the project is not given to the page: as of a dropped one, or in words when
/// the file itself may not be given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum NotGiven {
    Taken(NotTaken),
    Words(String),
}

/// Why a file that was dropped is not given to the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum NotTaken {
    /// It is no PNG, JPEG, GIF or WebP.
    Kind,
    /// Over 8 MB.
    Size,
    /// The disk did not give it, or it is not what was dropped last.
    Unread,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(tag = "stage", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Server {
    #[default]
    Starting,
    Alive,
    /// It never got as far as a conversation; the problem says why.
    Failed,
    Ended {
        code: Option<u32>,
        /// By the person, and not by itself.
        asked: bool,
        last_words: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Turn {
    /// Sent; the program has not said yet that it began.
    Asked,
    /// The program said that it began.
    Works,
    /// The interruption was asked for.
    Stops,
}

/// How the last turn ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LastTurn {
    Done,
    Interrupted,
    /// The program said so, or it did not take the line, or it did not say that it took it.
    Failed,
    /// The server ended in the middle of it.
    Lost,
}

/// One thing in the conversation, in the order in which they came. `O` holds the kinds that only
/// this program has.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Entry<O = Nothing> {
    /// What the person wrote.
    Person {
        text: String,
        sent: Sent,
        /// The names of the pictures and of the skills that went with it.
        pictures: Vec<String>,
        skills: Vec<String>,
        /// The whole paths of the files that are named in it, in the order of the text.
        files: Vec<String>,
        /// It was sent while the program worked, for the turn that went on.
        middle: bool,
        /// Only when whoever sent it wants to know what became of it: see
        /// [`outcome`](crate::outcome).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mark: Option<Mark>,
    },
    Answer {
        text: String,
        finished: bool,
        /// `None` for an answer of an earlier time.
        by: Option<By>,
    },
    Command {
        command: String,
        folder: String,
        status: String,
        code: Option<i64>,
    },
    Files {
        changes: Vec<Change>,
        status: String,
    },
    /// Something else that the program did, by the name of its kind.
    Did {
        what: String,
        text: String,
        /// How it stands, in the words of a command: only when it did not end well. The page says
        /// it in its language. Until 0.6 the text has it too, in Bulgarian at its end, as 0.4.0 kept it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        end: Option<String>,
    },
    Request(Request),
    Question {
        number: u32,
        /// `false`: the program goes on without the answer.
        blocking: bool,
        parts: Vec<Ask>,
        state: Waits,
    },
    /// The program asks something that has no answer in this window.
    Cannot {
        number: u32,
        method: String,
        raw: Value,
        state: Waits,
    },
    /// A turn that did not simply finish: `interrupted`, `failed` or `lost`.
    TurnEnded {
        #[serde(deserialize_with = "ended")]
        how: Word,
        why: String,
    },
    /// A turn ended well, and took so many milliseconds. It stands at the end of the turn, and
    /// `turn` is its number in the words of the program.
    Worked {
        turn: String,
        ms: u64,
    },
    /// The program says that something went wrong.
    Trouble {
        why: String,
        goes_on: bool,
    },
    /// A new server took up the conversation.
    Returned {
        turns: usize,
    },
    /// Here the text went to another computer, with the file of its project (`desk-parcel` writes
    /// this line). While it is the last one, nothing was said in the conversation since, and the
    /// number beside the text is of the other computer.
    Brought {
        /// The program has a conversation of its own there, and remembers its part of what stands
        /// above; otherwise it remembers nothing of it.
        knows: bool,
        /// So many turns it had in it when it went on, if it gives them back.
        #[serde(default)]
        turns: usize,
        /// The person gave it the text above, with the first message: see [`crate::above`]. Written
        /// only when it is so.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        given: bool,
        /// The record of the program came with the file too: it remembers all of what stands above.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        whole: bool,
    },
    /// A kind that only this program has. On the page and on the disk it stands among the others,
    /// by its own `kind`.
    #[serde(untagged)]
    Own(O),
}

/// The kinds of a program that has some of its own. Each must be written with a `kind` that none of
/// the common ones has.
pub trait Own: Clone + Serialize + DeserializeOwned {
    /// The program that this waited for is gone.
    fn over(&mut self) {}

    /// What the program answered in this form of its own, for the search in what was said. Nothing
    /// for what is no answer.
    fn says(&self) -> Option<String> {
        None
    }
}

/// For a program that has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Nothing {}

impl Own for Nothing {}

impl<O> Entry<O> {
    /// What became of the words of the person.
    pub fn sent(&mut self, how: Sent) {
        if let Self::Person { sent, .. } = self {
            *sent = how;
        }
    }

    /// The turn that these words began ended at a limit of the account.
    pub fn at_limit(&mut self) {
        if let Self::Person { mark: Some(mark), .. } = self {
            mark.limit = true;
        }
    }

    /// How a request or a question ended.
    pub(crate) fn settle(&mut self, how: Waits) {
        match self {
            Self::Request(Request { state, .. })
            | Self::Question { state, .. }
            | Self::Cannot { state, .. } => *state = how,
            _ => {}
        }
    }

    /// What a request or a question is about, in one short line for a place that has no room for
    /// the whole of it. Nobody decides by it: the request itself is shown whole.
    pub fn asks(&self) -> Option<String> {
        const LONGEST: usize = 160;
        let text = match self {
            Self::Request(Request { server: Some(of), .. }) => match &of.tool {
                Some(tool) => format!("{}: {tool}", of.name),
                None => format!("{}: {}", of.name, of.words.as_deref()?),
            },
            Self::Request(Request { what, command, changes, reason, .. }) => match &**what {
                "command" => command.as_ref().or(reason.as_ref())?.clone(),
                "files" if !changes.is_empty() => {
                    changes.iter().map(|c| &*c.path).collect::<Vec<_>>().join(", ")
                }
                _ => reason.clone()?,
            },
            Self::Question { parts, .. } => parts.first()?.text.clone(),
            _ => return None,
        };
        // One line.
        let seen = |c: char| match c {
            c if c.is_whitespace() => ' ',
            c if is_hidden_sign(c) => '⍰',
            c => c,
        };
        let mut short: String = text.trim().chars().take(LONGEST).map(seen).collect();
        if text.trim().chars().count() > LONGEST {
            short.push('…');
        }
        Some(short).filter(|s| !s.is_empty())
    }
}

/// Where the path of a finding leads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Place {
    /// `path` is in the folder of the project, with `/`.
    Inside { path: String, whole: String },
    /// It would lie in the project, and there is no such file.
    Missing { path: String },
    /// As the program wrote it.
    Outside { path: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "how", rename_all = "camelCase")]
pub enum Sent {
    Sending,
    Yes,
    /// The program refused it, in its own words.
    Refused {
        why: String,
        /// It had been taken at first. Then the text of a message for a turn that went on did not go
        /// back into the line for writing, and stands only here. Written only when it is so: what was
        /// kept before there was such a word went back.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        late: bool,
    },
    /// No answer came. It may have been received, and it is not sent again.
    Unsure,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub path: String,
    /// `add`, `delete`, `update`, or another name that the program gives.
    pub how: String,
    pub to: Option<String>,
    pub diff: String,
}

/// A request for approval, whole.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    pub number: u32,
    /// `command`, `input`, `files`, `permissions`, `tool` or `serverAsks` (then `server` is there), or another
    /// name that the program gives.
    pub what: String,
    pub reason: Option<String>,
    pub command: Option<String>,
    pub folder: Option<String>,
    /// The program wants to write in this folder from now on.
    pub root: Option<String>,
    pub network: Option<Value>,
    pub permissions: Option<Value>,
    pub changes: Vec<Change>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server: Option<Box<OfServer>>,
    /// It comes from another conversation of the same server.
    pub elsewhere: bool,
    /// Every field, as the program sent it.
    pub raw: Value,
    pub state: Waits,
}

/// What an MCP server is asked to do, or asks itself. Only its name is of the program; the rest are words
/// of the server.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfServer {
    pub name: String,
    /// It is not one of those that the window gave: the program has it from settings of its own.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub foreign: bool,
    pub tool: Option<String>,
    pub title: Option<String>,
    /// What the tool does, or the question.
    pub words: Option<String>,
    /// Beside a tool: the question, when it is not the one that the program itself asks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    /// What the tool gets.
    pub given: Option<Value>,
    /// The server wants this page to be opened.
    pub page: Option<String>,
    /// Whether a "yes" is an answer.
    pub yes: bool,
}

/// A sign that has no picture, or that turns round what stands beside it. The same as `visible.ts` writes
/// out on the page: `hidden-signs.json` holds both to one list. A new line and a tab are among them.
pub fn is_hidden_sign(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{ad}'
            | '\u{600}'..='\u{605}'
            | '\u{61c}'
            | '\u{6dd}'
            | '\u{70f}'
            | '\u{890}'..='\u{891}'
            | '\u{8e2}'
            | '\u{115f}'..='\u{1160}'
            | '\u{180e}'
            | '\u{200b}'..='\u{200f}'
            | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{2800}'
            | '\u{3164}'
            | '\u{feff}'
            | '\u{ffa0}'
            | '\u{fff9}'..='\u{fffb}'
            | '\u{110bd}'
            | '\u{110cd}'
            | '\u{13430}'..='\u{1343f}'
            | '\u{1bca0}'..='\u{1bca3}'
            | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0001}'
            | '\u{e0020}'..='\u{e007f}'
        )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Waits {
    Waiting,
    Accepted,
    Declined,
    Cancelled,
    Answered,
    /// The program waits for it no more, and nobody answered it here.
    Gone,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ask {
    pub id: String,
    pub header: String,
    pub text: String,
    pub choices: Vec<(String, String)>,
    pub other: bool,
    pub secret: bool,
    /// What the person answered. A secret one is not kept.
    pub answer: Option<String>,
}

/// What has changed since the last one. First the entries, then the added texts.
/// `T` is the line of states above the conversation, in the words of its maker.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Update<T, O = Nothing> {
    /// Everything: what the panel had before is forgotten.
    pub whole: bool,
    pub top: Option<T>,
    pub entries: Vec<(usize, Entry<O>)>,
    pub added: Vec<(usize, String)>,
    /// What was typed and not sent, as the disk has it, with the first word to a panel. A bridge can
    /// give it to every panel: the page takes it once, and from then on knows it better.
    pub typed: Option<Line>,
}

impl<T, O> Default for Update<T, O> {
    /// Nothing has changed.
    fn default() -> Self {
        Self { whole: false, top: None, entries: vec![], added: vec![], typed: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_picture_that_the_page_holds_is_taken() {
        let good = |url: &str| Picture { name: String::new(), url: url.into() }.is_good();
        for url in ["data:image/png;base64,AAAA", "data:image/webp;base64,a+/9AA=="] {
            assert!(good(url), "{url}");
        }
        for url in [
            "https://example.com/a.png",
            "file:///C:/a.png",
            "C:\\a.png",
            "data:image/svg+xml;base64,AAAA",
            "data:text/html;base64,AAAA",
            "data:image/png;base64,",
            "data:image/png;base64,AA AA",
            "data:image/png,AAAA",
        ] {
            assert!(!good(url), "{url}");
        }
        let of = |length: usize| format!("data:image/png;base64,{}", "A".repeat(length));
        assert!(good(&of(Picture::LONGEST)));
        assert!(!good(&of(Picture::LONGEST + 1)));
    }

    /// What was kept before there was a word for it is read, and written, as it was.
    #[test]
    fn a_refusal_that_came_late_is_told_apart() {
        let refused = |late| Sent::Refused { why: "не".into(), late };
        for (sent, line) in [
            (refused(false), r#"{"how":"refused","why":"не"}"#),
            (refused(true), r#"{"how":"refused","why":"не","late":true}"#),
        ] {
            assert_eq!(serde_json::to_string(&sent).unwrap(), line);
            assert_eq!(serde_json::from_str::<Sent>(line).unwrap(), sent);
        }
    }

    #[test]
    fn what_is_asked_is_one_short_line_without_hidden_signs() {
        let question = |text: &str| Entry::<Nothing>::Question {
            number: 1,
            blocking: true,
            parts: vec![Ask {
                id: "q".into(),
                header: String::new(),
                text: text.into(),
                choices: vec![],
                other: false,
                secret: false,
                answer: None,
            }],
            state: Waits::Waiting,
        };
        assert_eq!(question(" Кой\nден? ").asks().unwrap(), "Кой ден?");
        assert_eq!(question("rm \u{202e}x\u{1b}[8m").asks().unwrap(), "rm ⍰x⍰[8m");
        assert_eq!(question(&"а".repeat(500)).asks().unwrap().chars().count(), 161);
        assert_eq!(question("  ").asks(), None);
    }
}
