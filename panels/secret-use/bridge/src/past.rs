//! What was written down of the uses, put together for a person: one entry for each request, and
//! not one for its start and one for its end.

use desk_secret_use::{Allowed, How, What, Written};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Past {
    pub number: u64,
    /// When it began, or when it was refused. In milliseconds since 1970.
    pub at: u64,
    pub session: String,
    pub project: String,
    pub secrets: Vec<String>,
    /// The program with its full path, and its arguments.
    pub command: Vec<String>,
    /// Which "yes" it ran with. None: it did not run.
    pub allowed: Option<Allowed>,
    pub end: End,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum End {
    Runs,
    Ended {
        how: How,
        seconds: u64,
    },
    SaidNo,
    NobodyAnswered,
    /// Why, in words for the user.
    NotStarted(String),
    /// The end was not written: the program was ended by force, or the power went.
    Unknown,
}

/// The newest first. `runs`: whether the use with this number goes on now.
pub fn together(lines: Vec<Written>, runs: impl Fn(u64) -> bool) -> Vec<Past> {
    let mut all = BTreeMap::<u64, Past>::new();
    for line in lines {
        let allowed = if let What::Started(allowed) = line.what { Some(allowed) } else { None };
        let end = match line.what {
            What::Ended { how, seconds } => {
                // The file is cut at its beginning, so an end may stand there without its start.
                if let Some(past) = all.get_mut(&line.number) {
                    past.end = End::Ended { how, seconds };
                }
                continue;
            }
            What::Started(_) if runs(line.number) => End::Runs,
            What::Started(_) => End::Unknown,
            What::SaidNo => End::SaidNo,
            What::NobodyAnswered => End::NobodyAnswered,
            What::NotStarted(why) => End::NotStarted(why),
        };
        let past = Past {
            number: line.number,
            at: line.at,
            session: line.session_name,
            project: line.project_name,
            secrets: line.secrets.into_iter().map(|s| s.name).collect(),
            command: line.command,
            allowed,
            end,
        };
        all.insert(line.number, past);
    }
    let mut all: Vec<Past> = all.into_values().collect();
    all.sort_by_key(|past| std::cmp::Reverse((past.at, past.number)));
    all
}

/// As many as this, and whether there are more. What goes on now stands before the rest: he may want
/// to stop it, however long ago it began.
pub fn first(mut past: Vec<Past>, count: usize) -> (Vec<Past>, bool) {
    past.sort_by_key(|one| one.end != End::Runs);
    let more = past.len() > count;
    past.truncate(count);
    (past, more)
}

#[cfg(test)]
mod tests {
    use super::*;
    use desk_secret_use::Wanted;

    fn line(number: u64, what: What) -> Written {
        let ends = matches!(what, What::Ended { .. });
        Written {
            at: number * 100 + u64::from(ends),
            number,
            session: "s1".into(),
            session_name: "Каталог".into(),
            project: 1,
            project_name: "Магазин".into(),
            secrets: vec![Wanted { number: 3, name: "Ключ".into(), variable: "K".into() }],
            command: if ends { vec![] } else { vec!["shop.exe".into(), number.to_string()] },
            what,
        }
    }

    #[test]
    fn a_use_is_one_entry_and_the_newest_is_first() {
        let how = How::Exit(0);
        let lines = vec![
            line(1, What::Started(Allowed::Once)),
            line(2, What::Started(Allowed::Earlier)),
            line(1, What::Ended { how, seconds: 5 }),
            line(3, What::SaidNo),
        ];
        let all = together(lines, |_| false);
        let short: Vec<_> = all.iter().map(|p| (p.number, p.at, p.allowed, &p.end)).collect();
        assert_eq!(
            short,
            [
                (3, 300, None, &End::SaidNo),
                // Its end was never written.
                (2, 200, Some(Allowed::Earlier), &End::Unknown),
                (1, 100, Some(Allowed::Once), &End::Ended { how, seconds: 5 }),
            ]
        );
        assert_eq!(all[2].command, ["shop.exe", "1"]);
        assert_eq!((all[2].session.as_str(), all[2].project.as_str()), ("Каталог", "Магазин"));
        assert_eq!(all[2].secrets, ["Ключ"]);
    }

    #[test]
    fn what_goes_on_now_is_not_one_that_was_cut_off() {
        let lines = [1, 2].map(|n| line(n, What::Started(Allowed::Once))).into();
        let ends: Vec<_> =
            together(lines, |number| number == 2).into_iter().map(|p| p.end).collect();
        assert_eq!(ends, [End::Runs, End::Unknown]);
    }

    #[test]
    fn what_goes_on_now_stands_before_the_rest_however_long_ago_it_began() {
        let lines = [1, 2, 3, 4].map(|n| line(n, What::Started(Allowed::Once))).into();
        let all = together(lines, |number| number == 1 || number == 3);
        let short = |count| {
            let (past, more) = first(all.clone(), count);
            (past.iter().map(|p| p.number).collect::<Vec<_>>(), more)
        };
        assert_eq!(short(3), (vec![3, 1, 4], true));
        assert_eq!(short(4), (vec![3, 1, 4, 2], false));
    }

    #[test]
    fn a_start_that_windows_refused_is_told_as_no_start() {
        let why = "Windows не я пусна (грешка 5)".to_owned();
        let lines =
            vec![line(1, What::Started(Allowed::Once)), line(1, What::NotStarted(why.clone()))];
        let all = together(lines, |_| false);
        assert_eq!((all.len(), &all[0].end, all[0].allowed), (1, &End::NotStarted(why), None));
    }

    #[test]
    fn an_end_whose_start_was_cut_off_is_left_out() {
        let ended = What::Ended { how: How::WindowClosed, seconds: 1 };
        assert_eq!(together(vec![line(7, ended)], |_| false), []);
    }
}
