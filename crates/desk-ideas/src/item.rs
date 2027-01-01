//! How an idea stands in a file: one item of a Markdown list, with its hour. The lines after the
//! first are indented, so a heading or a fence in the text stays inside its item.
//!
//! ```text
//! - 2026-12-31 14:05 · бутонът за износ да помни последната папка
//!   и да я показва, преди да запише
//! ```

use serde::{Deserialize, Serialize};
use std::ops::Range;

/// In letters.
pub const LONGEST: usize = 10_000;
const BETWEEN: &str = " · ";
const INDENT: &str = "  ";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    /// By the clock of the user: `2026-12-31 14:05`.
    pub at: String,
    pub text: String,
}

/// Whether it is an hour as this program writes it.
pub fn is_hour(at: &str) -> bool {
    let like = "0000-00-00 00:00";
    let number = |range: Range<usize>| at[range].parse::<u32>().unwrap_or(u32::MAX);
    at.len() == like.len()
        && at
            .bytes()
            .zip(like.bytes())
            .all(|(a, l)| if l == b'0' { a.is_ascii_digit() } else { a == l })
        && (1..=12).contains(&number(5..7))
        && (1..=31).contains(&number(8..10))
        && number(11..13) < 24
        && number(14..16) < 60
}

/// The text as it is kept: one kind of ends of lines, no signs that cannot be seen, nothing empty
/// around it.
pub fn clean(text: &str) -> String {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let seen = |c: &char| !c.is_control() || matches!(c, '\n' | '\t');
    text.chars().filter(seen).collect::<String>().trim().to_owned()
}

impl Item {
    /// With the end of its last line.
    fn written(&self) -> String {
        let mut all = format!("- {}{BETWEEN}", self.at);
        for (n, line) in self.text.split('\n').enumerate() {
            if n > 0 && !line.is_empty() {
                all += INDENT;
            }
            all += line;
            all.push('\n');
        }
        all
    }
}

fn head(line: &str) -> Option<(&str, &str)> {
    let (at, first) = line.strip_prefix("- ")?.split_once(BETWEEN)?;
    is_hour(at).then_some((at, first))
}

/// The ideas of a text and the lines on which each stands.
fn found(text: &str) -> Vec<(Item, Range<usize>)> {
    let lines: Vec<_> = text.split('\n').collect();
    let (mut all, mut n) = (vec![], 0);
    while n < lines.len() {
        let Some((at, first)) = head(lines[n]) else {
            n += 1;
            continue;
        };
        let (from, mut to, mut next) = (n, n + 1, n + 1);
        while let Some(line) = lines.get(next) {
            next += 1;
            if line.starts_with(INDENT) {
                to = next;
            } else if !line.is_empty() {
                break;
            }
        }
        let rest = lines[from + 1..to].iter().map(|line| line.strip_prefix(INDENT).unwrap_or(line));
        let text = std::iter::once(first).chain(rest).collect::<Vec<_>>().join("\n");
        all.push((Item { at: at.into(), text }, from..to));
        n = to;
    }
    all
}

/// The ideas of a text, and whether there is anything else in it.
pub fn read(text: &str) -> (Vec<Item>, bool) {
    let found = found(text);
    let ours = |n: usize| found.iter().any(|(_, lines)| lines.contains(&n));
    let other = text.split('\n').enumerate().any(|(n, line)| !line.trim().is_empty() && !ours(n));
    (found.into_iter().map(|(item, _)| item).collect(), other)
}

/// The text with these at its end, but for those that stand in it already.
pub fn with(text: &str, items: &[Item]) -> String {
    let (there, _) = read(text);
    let mut all = text.to_owned();
    for item in items.iter().filter(|item| !there.contains(item)) {
        if !all.is_empty() && !all.ends_with('\n') {
            all.push('\n');
        }
        all += &item.written();
    }
    all
}

/// The text without this one, or nothing when it does not stand there as it was written.
pub fn without(text: &str, item: &Item) -> Option<String> {
    let (_, gone) = found(text).into_iter().find(|(one, _)| one == item)?;
    let lines = text.split('\n').enumerate();
    let left: Vec<_> = lines.filter(|(n, _)| !gone.contains(n)).map(|(_, line)| line).collect();
    Some(left.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(at: &str, text: &str) -> Item {
        Item { at: at.into(), text: text.into() }
    }

    const AT: &str = "2026-12-31 14:05";

    #[test]
    fn what_is_written_is_read_again_whatever_stands_in_it() {
        for text in [
            "една дума",
            "два реда\nвторият",
            "празен ред\n\nв средата",
            "# заглавие\n## и друго",
            "```\nотворена ограда",
            "- 2026-12-31 14:05 · като друга идея\n- 2026-12-31 14:06 · и още една",
            "  с отстъп\n    и по-голям\n\tи с Tab",
            "с интервали накрая  \nи тук  ",
            "a · b · c",
        ] {
            let one = item(AT, &clean(text));
            let all = with("", std::slice::from_ref(&one));
            assert_eq!(read(&all), (vec![one.clone()], false), "{text}");
            assert_eq!(without(&all, &one).as_deref(), Some(""), "{text}");
        }
    }

    #[test]
    fn the_text_of_another_is_what_it_was_and_stands_before_them() {
        let two = [item(AT, "първа\nс ред"), item("2026-12-31 14:06", "втора")];
        for other in [
            "",
            "без край на реда",
            "с край\n",
            "- точка\n\n\n",
            "```\nотворена",
            "- 2026-13-31 14:05 · не е час\n",
        ] {
            let all = with(other, &two);
            assert!(all.starts_with(other), "{all}");
            let (there, more) = read(&all);
            assert_eq!((there, more), (two.to_vec(), !other.is_empty()), "{all}");
            // And it is so again when they are taken out.
            let left = without(&without(&all, &two[0]).unwrap(), &two[1]).unwrap();
            assert_eq!(left.trim_end_matches('\n'), other.trim_end_matches('\n'));
        }
    }

    #[test]
    fn the_same_idea_is_not_written_twice() {
        let one = item(AT, "една");
        let all = with("", std::slice::from_ref(&one));
        assert_eq!(with(&all, &[one, item(AT, "друга")]), format!("{all}- {AT} · друга\n"));
    }

    #[test]
    fn one_that_was_changed_is_not_taken_out() {
        let one = item(AT, "една\nс ред");
        let all = with("над тях\n", std::slice::from_ref(&one));
        assert_eq!(without(&all.replace("с ред", "с друг ред"), &one), None);
        assert_eq!(without(&all.replace("14:05", "14:07"), &one), None);
        assert_eq!(without("", &one), None);
    }

    #[test]
    fn only_an_hour_of_a_clock_is_an_hour() {
        assert!(is_hour(AT) && is_hour("2027-01-01 00:00"));
        for not in [
            "",
            "2026-12-31",
            "2026-12-31 24:00",
            "2026-00-31 10:00",
            "2026-12-32 10:00",
            "2026-12-31T14:05",
            "2026-12-31 14:60",
            "20 6-12-31 14:05",
            "дддд-дд-дд дд:дд",
        ] {
            assert!(!is_hour(not), "{not}");
        }
    }

    #[test]
    fn a_text_is_cleaned_of_what_cannot_be_seen() {
        assert_eq!(clean(" \r\n a\r\nb\rc\u{7}\u{1b}\t. \n\n"), "a\nb\nc\t.");
        assert_eq!(clean(" \n\u{0}"), "");
    }
}
