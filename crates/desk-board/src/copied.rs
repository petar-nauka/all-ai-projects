//! A ready text that stands in another file: a whole `.txt`, or what is between two lines of ``` in any
//! other, also under a given heading. It may lie outside the project, and then it says so. Never of a file
//! that by its name usually holds keys.

use crate::form::{From, NoCopy};
use crate::leads::{There, leads};
use desk_files::{FileError, Opened, Root, WhyViewOnly};
use std::path::Path;

/// In bytes.
const LARGEST: u64 = 1024 * 1024;

pub(crate) fn copied(root: &Root, from: &From, may_far: bool) -> Result<(String, There), NoCopy> {
    let there = leads(root, &from.file, may_far)?;
    let why = |e: FileError| match e {
        FileError::NotFound | FileError::FolderGone | FileError::NotAFolder => NoCopy::Gone,
        FileError::NotAFile => NoCopy::NotText,
        _ => NoCopy::Other,
    };
    let (Some(folder), Some(name)) = (there.path.parent(), there.path.file_name()) else {
        return Err(NoCopy::NotText);
    };
    let read = Root::open(folder).and_then(|folder| folder.read(Path::new(name), LARGEST));
    let text = match read.map_err(why)? {
        Opened::Text(file) => file.text,
        Opened::ViewOnly(WhyViewOnly::TooLarge { .. }) => return Err(NoCopy::TooLarge),
        Opened::ViewOnly(WhyViewOnly::NotUtf8) => return Err(NoCopy::NotText),
    };
    let whole = there.path.extension().is_some_and(|end| end.eq_ignore_ascii_case("txt"));
    let text = if whole {
        text.trim_matches('\n').into()
    } else {
        block(&text, &from.heading, from.block)?
    };
    Ok((text, there))
}

/// How deep a heading is, and its words.
fn heading(line: &str) -> Option<(usize, &str)> {
    let deep = line.bytes().take_while(|one| *one == b'#').count();
    let words = line.get(deep..)?.strip_prefix(' ')?;
    (1..=6).contains(&deep).then_some((deep, words.trim()))
}

/// Where each block begins and ends: the two lines of ```.
fn blocks(lines: &[&str]) -> Vec<(usize, usize)> {
    let is = |at: &usize| lines[*at].starts_with("```");
    let mut all = vec![];
    let mut from = 0;
    while let Some(begins) = (from..lines.len()).find(is) {
        let Some(ends) = (begins + 1..lines.len()).find(is) else { break };
        all.push((begins, ends));
        from = ends + 1;
    }
    all
}

fn block(text: &str, under: &str, number: usize) -> Result<String, NoCopy> {
    let mut lines: Vec<_> = text.split('\n').collect();
    if !under.is_empty() {
        let mut all = lines.iter().map(|line| heading(line)).enumerate();
        let (at, deep) = all
            .find_map(|(at, one)| {
                one.filter(|(_, words)| *words == under).map(|(deep, _)| (at, deep))
            })
            .ok_or(NoCopy::NoHeading)?;
        lines.drain(..=at);
        let inside = blocks(&lines);
        // A line with # in a block is no heading.
        let ends = (0..lines.len()).find(|at| {
            heading(lines[*at]).is_some_and(|(other, _)| other <= deep)
                && !inside.iter().any(|(from, to)| (from..=to).contains(&at))
        });
        lines.truncate(ends.unwrap_or(lines.len()));
    }
    let all = blocks(&lines);
    let (begins, ends) = *all.get(number).ok_or(NoCopy::NoBlock { has: all.len() })?;
    Ok(lines[begins + 1..ends].join("\n").trim_matches('\n').into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LETTERS: &str = "# Писма\n\n## До дизайнера\n\n```\nПърво писмо\n# ред с диез\n```\n\n## До счетоводството\n\n```text\nВторо писмо\n```\n\n```\nТрето\n```\n";

    #[test]
    fn a_block_is_found_by_its_heading_and_its_number() {
        for (under, number, text) in [
            ("До дизайнера", 0, Ok("Първо писмо\n# ред с диез")),
            ("До счетоводството", 0, Ok("Второ писмо")),
            ("До счетоводството", 1, Ok("Трето")),
            ("Писма", 2, Ok("Трето")),
            ("", 1, Ok("Второ писмо")),
            ("До дизайнера", 1, Err(NoCopy::NoBlock { has: 1 })),
            ("До никого", 0, Err(NoCopy::NoHeading)),
        ] {
            assert_eq!(block(LETTERS, under, number), text.map(Into::into), "{under} {number}");
        }
        assert_eq!(block("```\nбез край", "", 0), Err(NoCopy::NoBlock { has: 0 }));
    }
}
