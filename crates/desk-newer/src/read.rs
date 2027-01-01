//! What an answer says: a number, and a short text for each language. All of it was written by others,
//! so it is taken as a text to be shown and nothing more.

use serde::{Deserialize, Serialize};
use std::fmt;

const MOST_SIGNS: usize = 400;
const MOST_LINES: usize = 6;

/// Three numbers. Kept and told as „0.5.0“.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct Version([u32; 3]);

impl Version {
    /// „0.5.0“ or „v0.5.0“ and nothing else: a number that is not surely one is no number.
    pub fn new(given: &str) -> Option<Self> {
        let mut parts = given.strip_prefix('v').unwrap_or(given).split('.');
        let mut next = || {
            let part = parts.next()?;
            let digits = (1..=6).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit());
            (digits && (part == "0" || !part.starts_with('0'))).then(|| part.parse().ok())?
        };
        let all = [next()?, next()?, next()?];
        parts.next().is_none().then_some(Self(all))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [a, b, c] = self.0;
        write!(f, "{a}.{b}.{c}")
    }
}

impl From<Version> for String {
    fn from(version: Version) -> Self {
        version.to_string()
    }
}

impl TryFrom<String> for Version {
    type Error = &'static str;
    fn try_from(given: String) -> Result<Self, Self::Error> {
        Self::new(&given).ok_or("no version")
    }
}

/// What is new, in the words of whoever made the release; nothing in a language that they left out.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct News {
    pub bg: Option<String>,
    pub en: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    pub version: Version,
    pub news: News,
}

/// Of all that GitHub sends only this is looked at.
#[derive(Deserialize)]
struct Sent {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    body: Option<String>,
}

/// Nothing when it is not a release that is out, with a number.
pub fn read(answer: &[u8]) -> Option<Release> {
    let sent: Sent = serde_json::from_slice(answer).ok()?;
    if sent.draft || sent.prerelease {
        return None;
    }
    let body = sent.body.unwrap_or_default();
    Some(Release {
        version: Version::new(&sent.tag_name)?,
        news: News { bg: part(&body, "bg"), en: part(&body, "en") },
    })
}

/// What stands between the two marks, which GitHub does not show on its page.
fn part(body: &str, language: &str) -> Option<String> {
    let (_, after) = body.split_once(&format!("<!-- program:{language} -->"))?;
    let (text, _) = after.split_once(&format!("<!-- /program:{language} -->"))?;
    plain(text)
}

/// Signs that nobody sees: they turn the direction of the writing or hide something in it.
fn unseen(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
        | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e007f}')
}

fn plain(text: &str) -> Option<String> {
    let seen = |line: &str| {
        let line = line.replace('\t', " ");
        let line: String = line.chars().filter(|c| !c.is_control() && !unseen(*c)).collect();
        line.trim().to_owned()
    };
    // Enough for what is shown, however long the text is.
    let some: String = text.chars().take(MOST_SIGNS * 10).collect();
    let mut lines = some.lines().map(seen).filter(|line| !line.is_empty());
    let mut whole = lines.by_ref().take(MOST_LINES).collect::<Vec<_>>().join("\n");
    let more = lines.next().is_some() || text.chars().nth(MOST_SIGNS * 10).is_some();
    if whole.chars().count() + usize::from(more) > MOST_SIGNS {
        whole = whole.chars().take(MOST_SIGNS - 1).collect();
        // At the end of a word, when there is one.
        if let Some((words, _)) = whole.rsplit_once(char::is_whitespace) {
            whole = words.trim_end().to_owned();
        }
        whole.push('…');
    } else if more {
        whole.push('…');
    }
    (!whole.is_empty()).then_some(whole)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(given: &str) -> Version {
        Version::new(given).unwrap()
    }

    #[test]
    fn numbers_are_compared_as_numbers() {
        assert!(number("0.10.0") > number("0.9.0"));
        assert!(number("1.0.0") > number("0.99.99"));
        assert!(number("0.5.1") > number("v0.5.0"));
        assert_eq!(number("v0.5.0"), number("0.5.0"));
        assert_eq!(number("v0.5.0").to_string(), "0.5.0");
    }

    #[test]
    fn what_is_not_surely_a_number_is_none() {
        for strange in [
            "",
            "v",
            "0.5",
            "0.5.0.1",
            "0.5.0-beta",
            "V0.5.0",
            "vv0.5.0",
            " 0.5.0",
            "0.5.0\n",
            "0..0",
            "0.5.",
            "00.5.0",
            "0.05.0",
            "+0.5.0",
            "0.5.-1",
            "0.5.x",
            "٠.٥.٠",
            "1.0.9999999",
            "latest",
        ] {
            assert_eq!(Version::new(strange), None, "{strange:?}");
        }
    }

    fn sent(tag: &str, body: &str) -> Vec<u8> {
        let all = serde_json::json!({
            "tag_name": tag, "body": body, "draft": false, "prerelease": false,
            "html_url": "https://example.com/", "assets": [{ "browser_download_url": "https://example.com/a.exe" }],
        });
        serde_json::to_vec(&all).unwrap()
    }

    #[test]
    fn a_release_gives_its_number_and_the_text_for_each_language() {
        let body = "# 0.6.0\n<!-- program:bg -->\nПо-бързо.\r\n\r\n  Две  неща.\n<!-- /program:bg -->\n\
                    <!-- program:en -->Faster.<!-- /program:en -->\n**All** the rest";
        let release = read(&sent("v0.6.0", body)).unwrap();
        assert_eq!(release.version, number("0.6.0"));
        assert_eq!(release.news.bg.as_deref(), Some("По-бързо.\nДве  неща."));
        assert_eq!(release.news.en.as_deref(), Some("Faster."));
    }

    #[test]
    fn without_the_marks_there_is_a_number_alone() {
        for body in [
            "",
            "Текст",
            "<!-- program:bg -->без край",
            "<!-- /program:bg -->",
            "<!-- program:bg --> \n <!-- /program:bg -->",
            "<!-- program:bg -->\u{202e}\u{200b}<!-- /program:bg -->",
        ] {
            let release = read(&sent("0.6.0", body)).unwrap();
            assert_eq!(release.news, News::default(), "{body:?}");
        }
        let nothing = read(br#"{"tag_name":"v0.6.0","body":null}"#).unwrap();
        assert_eq!(nothing.news, News::default());
    }

    #[test]
    fn an_answer_that_is_something_else_is_nothing() {
        for strange in [
            "",
            "<html>",
            "[]",
            "7",
            "null",
            "{}",
            r#"{"tag_name":7}"#,
            r#"{"tag_name":"v0.6"}"#,
            r#"{"tag_name":"v0.6.0","draft":true}"#,
            r#"{"tag_name":"v0.6.0","prerelease":true}"#,
            r#"{"tag_name":"v0.6.0""#,
            r#"{"tag_name":"v0.6.0","body":[1]}"#,
        ] {
            assert_eq!(read(strange.as_bytes()), None, "{strange}");
        }
        assert_eq!(read(&[0xff, 0xfe, 0]), None);
        assert_eq!(read("[".repeat(100_000).as_bytes()), None);
    }

    #[test]
    fn a_text_is_short_and_has_no_sign_that_cannot_be_seen() {
        let of = |text: &str| {
            let body = format!("<!-- program:bg -->{text}<!-- /program:bg -->");
            read(&sent("0.6.0", &body)).unwrap().news.bg
        };
        let long = of(&"дума ".repeat(20_000)).unwrap();
        assert!(long.chars().count() <= MOST_SIGNS, "{}", long.chars().count());
        assert!(long.ends_with("дума…"), "{long}");
        assert_eq!(of(&"а".repeat(100_000)).unwrap().chars().count(), MOST_SIGNS);
        assert_eq!(of(&"ред\n".repeat(50)).unwrap(), format!("{}…", ["ред"; 6].join("\n")));
        assert_eq!(of(&"а".repeat(MOST_SIGNS)).unwrap(), "а".repeat(MOST_SIGNS));
        assert_eq!(of("едно\u{202e}две\u{0}\u{1b}[31m\u{200b}\tтри").unwrap(), "еднодве[31m три");
        // It stays what it is, a text: the page shows it as one.
        assert_eq!(
            of("<b>x</b> [a](https://b.example)").unwrap(),
            "<b>x</b> [a](https://b.example)"
        );
    }

    #[test]
    fn it_is_kept_as_it_is_read() {
        let release =
            read(&sent("v0.6.0", "<!-- program:en -->Faster.<!-- /program:en -->")).unwrap();
        let kept = serde_json::to_string(&release).unwrap();
        assert_eq!(kept, r#"{"version":"0.6.0","news":{"bg":null,"en":"Faster."}}"#);
        assert_eq!(serde_json::from_str::<Release>(&kept).unwrap(), release);
        assert!(serde_json::from_str::<Version>("\"0.6\"").is_err());
    }
}
