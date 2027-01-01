//! The form in which tasks are proposed. It is strict: what does not fit is said with its
//! place, and nothing is guessed. A text that is read here stays a text.

use crate::files;
use serde::Serialize;
use std::collections::HashMap;

/// The first and the last line, in Bulgarian and in English. Both languages are always read, also
/// one beside the other: a proposal is asked for in the language of the page, and may come back
/// after that was changed.
pub const BEGIN: [&str; 2] = ["=== ЗАДАЧИ ===", "=== TASKS ==="];
pub const END: [&str; 2] = ["=== КРАЙ ===", "=== END ==="];

/// What a line of the form says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Task,
    Goal,
    Expected,
    File,
    Depends,
    Accept,
}

const KEYS: [(Key, [&str; 2]); 6] = [
    (Key::Task, ["Задача", "Task"]),
    (Key::Goal, ["Цел", "Goal"]),
    (Key::Expected, ["Резултат", "Result"]),
    (Key::File, ["Файл", "File"]),
    (Key::Depends, ["Зависи от", "Depends on"]),
    (Key::Accept, ["Приемане", "Accepted when"]),
];

impl Key {
    /// The key and what stands after it. `None`: the line is not one of the form.
    pub fn of(line: &str) -> Option<(Self, &str)> {
        let (word, value) = line.split_once(':')?;
        let (key, _) = KEYS.iter().find(|(_, words)| words.contains(&word))?;
        Some((*key, value))
    }
}

/// In bytes. A longer one is not read at all.
pub const LONGEST_PROPOSAL: usize = 256 * 1024;
const MOST_TASKS: usize = 50;
const MOST_LINES: usize = 100;
const MOST_PROBLEMS: usize = 100;
/// In characters.
const LONGEST_NAME: usize = 80;
const LONGEST_LINE: usize = 1000;
pub const LONGEST_TEXT: usize = 20_000;

/// A task that is not one yet. The window shows it and the user may change it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Draft {
    /// Short, and different from the others of the same proposal.
    pub name: String,
    pub goal: String,
    /// What it is expected to give back.
    pub expected: String,
    /// What it may change, as names inside the project; a folder means all that is in it.
    /// Empty: it only reads.
    pub files: Vec<String>,
    /// The name of another draft of this proposal, or `#12` for a task that exists.
    pub depends: Vec<String>,
    /// By what it is accepted.
    pub accept: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum Field {
    Name,
    Goal,
    Expected,
    /// Which one, from 0.
    File(usize),
    Depends(usize),
    Accept(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Place {
    /// Of the text that was read, from 1.
    Line(usize),
    /// Of the drafts that were given, from 0.
    Draft(usize, Field),
    /// The whole.
    All,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Fault {
    /// There is no line that begins the form.
    NoBegin,
    /// There is no line that ends it, as when an answer was cut off.
    NoEnd,
    /// The form begins or ends a second time.
    Twice,
    /// There is no task in it.
    NoTasks,
    TooMany,
    TooLong,
    /// A line that is none of the form.
    NotOfTheForm,
    /// It stands before the first task.
    OutsideATask,
    /// The second one in a task that can have only one.
    Again,
    Missing,
    SameName,
    /// Not a name inside the project.
    BadFile,
    /// No such draft in this proposal, and no such task in this project.
    UnknownTask,
    Circle,
    /// A sign that is not seen and can change what is seen, or act as a key in a terminal.
    HiddenSign,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problem {
    pub place: Place,
    pub fault: Fault,
}

/// With a problem in it nothing can be approved as it is.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Preview {
    pub drafts: Vec<Draft>,
    pub problems: Vec<Problem>,
}

/// What a lead session proposes. The form can stand in the middle of an answer; what is
/// around it is not read.
pub fn read(text: &str) -> Preview {
    let mut preview = Preview::default();
    let problems = &mut preview.problems;
    let mut say = |place, fault| {
        if problems.len() < MOST_PROBLEMS {
            problems.push(Problem { place, fault });
        }
    };
    if text.len() > LONGEST_PROPOSAL {
        say(Place::All, Fault::TooLong);
        return preview;
    }
    // Where each field of each draft was read.
    let mut lines: Vec<HashMap<Field, usize>> = vec![];
    let drafts = &mut preview.drafts;
    let (mut begun, mut ended) = (false, false);
    let mut last = None;
    for (n, line) in text.lines().enumerate() {
        let here = Place::Line(n + 1);
        let whole = line.trim_end();
        if BEGIN.contains(&whole) || END.contains(&whole) {
            let begins = BEGIN.contains(&whole);
            if ended || begins == begun {
                // An end without a beginning is said below.
                if begun {
                    say(here, Fault::Twice);
                }
                continue;
            }
            (begun, ended) = (true, !begins);
            continue;
        }
        if !begun || ended || whole.is_empty() {
            continue;
        }
        // Two spaces carry on the line above.
        if let Some(more) = whole.strip_prefix("  ") {
            let goes_on = match last {
                Some(Field::Goal) => drafts.last_mut().map(|d| &mut d.goal),
                Some(Field::Expected) => drafts.last_mut().map(|d| &mut d.expected),
                _ => None,
            };
            match goes_on {
                Some(text) => *text = format!("{text}\n{more}"),
                None => say(here, Fault::NotOfTheForm),
            }
            continue;
        }
        last = None;
        let Some((key, value)) = Key::of(whole) else {
            say(here, Fault::NotOfTheForm);
            continue;
        };
        let value = value.trim().to_owned();
        if key == Key::Task {
            drafts.push(Draft { name: value, ..Draft::default() });
            lines.push(HashMap::from([(Field::Name, n + 1)]));
            continue;
        }
        let (Some(draft), Some(lines)) = (drafts.last_mut(), lines.last_mut()) else {
            say(here, Fault::OutsideATask);
            continue;
        };
        let add = |list: &mut Vec<String>, field: fn(usize) -> Field| {
            list.push(value.clone());
            field(list.len() - 1)
        };
        let field = match key {
            // Begun above.
            Key::Task => continue,
            Key::Goal => Field::Goal,
            Key::Expected => Field::Expected,
            Key::File => add(&mut draft.files, Field::File),
            Key::Depends => add(&mut draft.depends, Field::Depends),
            Key::Accept => add(&mut draft.accept, Field::Accept),
        };
        if lines.contains_key(&field) {
            say(here, Fault::Again);
            continue;
        }
        match field {
            Field::Goal => draft.goal = value,
            Field::Expected => draft.expected = value,
            _ => {}
        }
        lines.insert(field, n + 1);
        last = Some(field);
    }
    if !begun {
        say(Place::All, Fault::NoBegin);
        return preview;
    }
    if !ended {
        say(Place::All, Fault::NoEnd);
    }
    for problem in check(drafts) {
        let place = match problem.place {
            Place::Draft(n, field) => {
                let lines = &lines[n];
                // What is missing has no line of its own.
                Place::Line(lines.get(&field).copied().unwrap_or(lines[&Field::Name]))
            }
            other => other,
        };
        say(place, problem.fault);
    }
    preview.problems.sort_by_key(|p| match p.place {
        Place::Line(n) => n,
        _ => 0,
    });
    preview
}

/// The same for a text that was read and for drafts that the user has changed. Whether a task
/// with a number exists is not known here.
pub fn check(drafts: &[Draft]) -> Vec<Problem> {
    let mut problems = vec![];
    if drafts.is_empty() {
        return vec![Problem { place: Place::All, fault: Fault::NoTasks }];
    }
    if drafts.len() > MOST_TASKS {
        return vec![Problem { place: Place::All, fault: Fault::TooMany }];
    }
    let mut names = HashMap::new();
    for (n, draft) in drafts.iter().enumerate() {
        names.entry(draft.name.as_str()).or_insert(n);
    }
    for (n, draft) in drafts.iter().enumerate() {
        let mut say = |field, fault: Option<Fault>| {
            let place = Place::Draft(n, field);
            problems.extend(fault.map(|fault| Problem { place, fault }));
        };
        say(Field::Name, line(&draft.name, LONGEST_NAME));
        // It would be taken for a task that exists.
        say(Field::Name, draft.name.starts_with('#').then_some(Fault::NotOfTheForm));
        say(Field::Name, (names[draft.name.as_str()] != n).then_some(Fault::SameName));
        say(Field::Goal, needed(&draft.goal, LONGEST_TEXT));
        say(Field::Expected, needed(&draft.expected, LONGEST_TEXT));
        say(Field::Accept(0), draft.accept.is_empty().then_some(Fault::Missing));
        for (field, list) in [
            (Field::File as fn(usize) -> Field, &draft.files),
            (Field::Depends, &draft.depends),
            (Field::Accept, &draft.accept),
        ] {
            say(field(0), (list.len() > MOST_LINES).then_some(Fault::TooMany));
            for (i, one) in list.iter().enumerate().take(MOST_LINES) {
                say(field(i), line(one, LONGEST_LINE));
            }
        }
        for (i, file) in draft.files.iter().enumerate().take(MOST_LINES) {
            let bad = !file.is_empty() && !files::is_inside(file);
            say(Field::File(i), bad.then_some(Fault::BadFile));
        }
        for (i, other) in draft.depends.iter().enumerate().take(MOST_LINES) {
            let fault = match names.get(other.as_str()) {
                Some(&other) if reaches(drafts, &names, other, n) => Some(Fault::Circle),
                Some(_) => None,
                None if number(other).is_some() || other.is_empty() => None,
                None => Some(Fault::UnknownTask),
            };
            say(Field::Depends(i), fault);
        }
    }
    problems.truncate(MOST_PROBLEMS);
    problems
}

/// `#12` is the task with the number 12.
pub fn number(name: &str) -> Option<i64> {
    name.strip_prefix('#')?.parse().ok()
}

/// Whether the one draft depends on the other, directly or through others.
fn reaches(drafts: &[Draft], names: &HashMap<&str, usize>, from: usize, to: usize) -> bool {
    let mut seen = vec![false; drafts.len()];
    let mut open = vec![from];
    while let Some(n) = open.pop() {
        if n == to {
            return true;
        }
        if !std::mem::replace(&mut seen[n], true) {
            open.extend(drafts[n].depends.iter().filter_map(|d| names.get(d.as_str())));
        }
    }
    false
}

fn line(text: &str, longest: usize) -> Option<Fault> {
    if text.contains(['\n', '\t']) { Some(Fault::HiddenSign) } else { needed(text, longest) }
}

pub fn needed(text: &str, longest: usize) -> Option<Fault> {
    if text.trim().is_empty() { Some(Fault::Missing) } else { any(text, longest) }
}

pub fn any(text: &str, longest: usize) -> Option<Fault> {
    let hidden = |c: char| {
        // The rest turn the direction of writing.
        c.is_control() && !matches!(c, '\n' | '\t')
            || matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    };
    if text.contains(hidden) {
        Some(Fault::HiddenSign)
    } else {
        (text.chars().count() > longest).then_some(Fault::TooLong)
    }
}
