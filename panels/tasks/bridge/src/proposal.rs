//! What a lead session proposes, as the page shows it: the drafts, and every problem with its
//! line and with the field that the user can correct.

use desk_tasks::{BEGIN, Draft, END, Fault, Field, Key, Place, Problem, Tasks, read};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Proposal {
    /// With it the drafts can be approved, once. None while the text itself has a fault: a
    /// part of it was not understood, so the drafts may not be all.
    pub key: Option<String>,
    pub drafts: Vec<ReadDraft>,
    pub problems: Vec<Said>,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct ReadDraft {
    #[serde(flatten)]
    pub draft: Draft,
    /// Where it begins in the text, from 1.
    pub line: usize,
}

/// A problem, in the text or in one of the drafts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Said {
    pub line: Option<usize>,
    /// Which draft, from 0. None: it is in the text and is corrected there.
    pub draft: Option<usize>,
    pub field: Option<&'static str>,
    /// Which one of the files, of what it depends on or of the conditions, from 0.
    pub at: usize,
    pub fault: Fault,
}

impl From<Problem> for Said {
    fn from(Problem { place, fault }: Problem) -> Self {
        let mut said = Self { line: None, draft: None, field: None, at: 0, fault };
        match place {
            Place::All => {}
            Place::Line(line) => said.line = Some(line),
            Place::Draft(draft, field) => {
                let (name, at) = match field {
                    Field::Name => ("name", 0),
                    Field::Goal => ("goal", 0),
                    Field::Expected => ("expected", 0),
                    Field::File(at) => ("files", at),
                    Field::Depends(at) => ("depends", at),
                    Field::Accept(at) => ("accept", at),
                };
                (said.draft, said.field, said.at) = (Some(draft), Some(name), at);
            }
        }
        said
    }
}

pub fn propose(tasks: &Tasks, project: i64, text: &str) -> desk_tasks::Result<Proposal> {
    let preview = read(text);
    let lines: Vec<&str> = text.lines().collect();
    let mut problems: Vec<Said> = preview
        .problems
        .into_iter()
        .filter(|p| is_of_the_text(p, &lines))
        .map(Said::from)
        .collect();
    let too_many = problems.iter().any(|p| p.fault == Fault::TooMany);
    let drafts = if too_many { vec![] } else { preview.drafts };
    let key = if problems.is_empty() { Some(tasks.new_key()?) } else { None };
    let places = places(&lines);
    if !drafts.is_empty() {
        for problem in tasks.check(project, &drafts)? {
            let Place::Draft(draft, field) = problem.place else { continue };
            let place = &places[draft];
            // What is missing has no line of its own.
            let line = place.get(&field).unwrap_or(&place[&Field::Name]);
            problems.push(Said { line: Some(*line), ..problem.into() });
        }
    }
    problems.sort_by_key(|p| p.line);
    let begins = places.iter().map(|place| place[&Field::Name]);
    let drafts = drafts.into_iter().zip(begins).map(|(draft, line)| ReadDraft { draft, line });
    Ok(Proposal { key, drafts: drafts.collect(), problems })
}

/// Those that cannot be corrected in a draft. The others are found again by `Tasks::check`.
fn is_of_the_text(problem: &Problem, lines: &[&str]) -> bool {
    match (problem.place, &problem.fault) {
        (Place::All, _) => true,
        (Place::Line(_), Fault::Twice | Fault::OutsideATask | Fault::Again) => true,
        // A task whose name looks like a number can be given another one.
        (Place::Line(n), Fault::NotOfTheForm) => {
            !matches!(Key::of(lines[n - 1]), Some((Key::Task, _)))
        }
        _ => false,
    }
}

/// The line of each field of each draft.
fn places(lines: &[&str]) -> Vec<HashMap<Field, usize>> {
    let mut all: Vec<HashMap<Field, usize>> = vec![];
    let form = lines.iter().enumerate().skip_while(|(_, l)| !BEGIN.contains(&l.trim_end()));
    for (n, line) in form.take_while(|(_, l)| !END.contains(&l.trim_end())) {
        let Some((key, _)) = Key::of(line) else { continue };
        if key == Key::Task {
            all.push(HashMap::from([(Field::Name, n + 1)]));
        }
        let Some(place) = all.last_mut() else { continue };
        let next = |field: fn(usize) -> Field| (0..).map(field).find(|f| !place.contains_key(f));
        let field = match key {
            Key::Task => None,
            Key::Goal => Some(Field::Goal),
            Key::Expected => Some(Field::Expected),
            Key::File => next(Field::File),
            Key::Depends => next(Field::Depends),
            Key::Accept => next(Field::Accept),
        };
        if let Some(field) = field {
            place.entry(field).or_insert(n + 1);
        }
    }
    all
}
