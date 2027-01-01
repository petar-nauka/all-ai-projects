//! The file of a table as text: what stands where in it. Nothing here opens a file.
use crate::compare::hash;
use crate::marks::{ALL, Marks};
use serde::{Deserialize, Serialize};

const BETWEEN: &str = " · ";

/// Who sits, as the file says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seat {
    pub name: String,
    pub program: String,
    pub account: String,
    /// `None`: not known.
    pub maker: Option<String>,
}

impl Seat {
    pub(crate) fn line(&self, marks: &Marks) -> String {
        let maker = self.maker.as_deref().unwrap_or(marks.no_maker);
        [&self.name, &self.program, &self.account, maker].join(BETWEEN)
    }

    fn read(line: &str, marks: &Marks) -> Option<Self> {
        let parts: Vec<_> = line.strip_prefix("- ")?.split(BETWEEN).collect();
        let [name, program, account, maker] = parts[..] else { return None };
        let maker = (maker != marks.no_maker).then(|| maker.to_owned());
        Some(Self { name: name.into(), program: program.into(), account: account.into(), maker })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    Question,
    Rules,
    Seats,
    /// The seat is its place in `Paper::seats`; `None` when none has this name.
    Turn {
        number: u32,
        seat: Option<usize>,
    },
    Owner,
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub kind: Kind,
    /// The line of the heading, from 0, and the line after the last one.
    pub from: usize,
    pub to: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paper {
    pub title: String,
    /// Under which name the lines of its owner stand in it.
    pub owner: String,
    pub seats: Vec<Seat>,
    pub sections: Vec<Section>,
}

impl Paper {
    /// `ours`: the headings that Project Desk itself wrote after the first three, by their
    /// hashes. Any other line that looks like a heading of the table is only a line in the part
    /// where it stands. `None`: nothing is known about this file, and each is taken.
    /// `otherwise`: the name of the owner, when the file does not say it.
    pub fn read(lines: &[&str], otherwise: &str, ours: Option<&[u64]>) -> Option<Self> {
        // Only the headings of its own language: a question may hold those of the other.
        let marks = Marks::of(lines)?;
        let title = lines.first()?.strip_prefix(marks.title)?.to_owned();
        let owner = marks.owner_in(lines).unwrap_or(otherwise);
        let mut starts: Vec<(usize, Kind)> = vec![];
        let mut seats: Vec<Seat> = vec![];
        let mut last = 0;
        for (n, line) in lines.iter().enumerate().skip(1) {
            let kind = match starts.len() {
                0 => (*line == marks.question).then_some(Kind::Question),
                1 => (*line == marks.rules).then_some(Kind::Rules),
                2 => (*line == marks.seats).then_some(Kind::Seats),
                _ if !line.starts_with("## ") => None,
                _ if ours.is_some_and(|ours| !ours.contains(&hash(line))) => None,
                _ if *line == marks.closed => Some(Kind::Closed),
                _ => match turn_of(line, marks) {
                    Some((number, name)) if number > last => {
                        last = number;
                        let seat = seats.iter().position(|s| s.name == name);
                        Some(Kind::Turn { number, seat })
                    }
                    Some(_) => None,
                    None => (ours.is_some()
                        || line[3..].strip_prefix(owner).is_some_and(|r| r.starts_with(BETWEEN)))
                    .then_some(Kind::Owner),
                },
            };
            match kind {
                Some(kind) => starts.push((n, kind)),
                None if matches!(starts.last(), Some((_, Kind::Seats))) => {
                    seats.extend(Seat::read(line, marks));
                }
                None => {}
            }
        }
        if starts.len() < 3 || seats.is_empty() {
            return None;
        }
        let ends = starts.iter().skip(1).map(|(n, _)| *n).chain([lines.len()]);
        let ends: Vec<_> = ends.collect();
        let sections = starts
            .into_iter()
            .zip(ends)
            .map(|((from, kind), to)| Section { kind, from, to })
            .collect();
        Some(Self { title, owner: owner.into(), seats, sections })
    }

    pub fn closed(&self) -> bool {
        self.sections.iter().any(|s| s.kind == Kind::Closed)
    }

    /// The headings after the first three, to be known again.
    pub(crate) fn headings(&self, lines: &[&str]) -> Vec<u64> {
        self.sections.iter().skip(3).map(|s| hash(lines[s.from])).collect()
    }

    /// The number of the last turn, 0 when there was none.
    pub(crate) fn last_turn(&self) -> u32 {
        let number = |s: &Section| match s.kind {
            Kind::Turn { number, .. } => Some(number),
            _ => None,
        };
        self.sections.iter().filter_map(number).max().unwrap_or(0)
    }
}

fn turn_of<'a>(line: &'a str, marks: &Marks) -> Option<(u32, &'a str)> {
    let (number, name) = line.strip_prefix(marks.turn)?.split_once(BETWEEN)?;
    Some((number.parse().ok()?, name))
}

pub(crate) fn turn_heading(marks: &Marks, number: u32, seat: &str) -> String {
    format!("{}{number}{BETWEEN}{seat}", marks.turn)
}

pub(crate) fn owner_heading(owner: &str, when: &str) -> String {
    format!("## {owner}{BETWEEN}{when}")
}

/// Whether a reader would take this line for a heading that only the table writes: a turn, a
/// line of the user's, the end of the table. Signs that are not seen do not hide one.
pub(crate) fn reserved(line: &str, owner: &str, marks: &Marks) -> bool {
    let line = line.trim_start();
    let words = line.trim_start_matches('#');
    if words.len() == line.len() {
        return false;
    }
    let bare = bare(words);
    let first =
        |name: &str| bare.strip_prefix(name).is_some_and(|r| r.is_empty() || r.starts_with(' '));
    let of = |mark: &str| self::bare(mark.trim_start_matches('#'));
    let turn = first(&of(marks.turn))
        && bare[of(marks.turn).len()..].trim_start().starts_with(|c: char| c.is_ascii_digit());
    let owner = self::bare(owner);
    turn || (!owner.is_empty() && first(&owner))
        || first(&of(marks.closed))
        || [marks.question, marks.rules, marks.seats].iter().any(|one| of(one) == bare)
}

/// Only what is read of a heading: small letters and digits, with single spaces between.
fn bare(words: &str) -> String {
    let mut bare = String::new();
    for c in words.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            bare.push(c);
        } else if (c.is_whitespace() || "·-–—:,.*_".contains(c)) && !bare.ends_with(' ') {
            bare.push(' ');
        }
    }
    bare.trim().to_owned()
}

/// A name for the owner of the tables, as it can stand in their headings. `None`: nobody would
/// read a name in it, or it is a heading that only the table writes, in either language: the next
/// table may be in the other.
pub(crate) fn owner_name(name: &str) -> Option<String> {
    let name = clean_name(name);
    let good = !bare(&name).is_empty()
        && !ALL.iter().any(|marks| reserved(&format!("## {name}"), "", marks));
    good.then_some(name)
}

/// A name as it can stand in a heading: one line, without signs that are not seen or that part
/// a line of the file, and not too long.
pub(crate) fn clean_name(name: &str) -> String {
    let shown = |c: char| !c.is_control() && !hidden(c);
    let name: String = name
        .chars()
        .map(|c| if c.is_whitespace() || c == '·' { ' ' } else { c })
        .filter(|c| shown(*c))
        .collect();
    let words: Vec<_> = name.split_whitespace().collect();
    words.join(" ").chars().take(40).collect::<String>().trim_end().to_owned()
}

fn hidden(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{180b}'..='\u{180f}'
        | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{3164}'
        | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{e0000}'..='\u{e0fff}')
}
