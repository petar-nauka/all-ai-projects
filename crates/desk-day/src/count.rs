//! The sums of a day, from its lines.

use crate::record::{Line, Window, lasts};
use crate::{Is, LONGEST, Time};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

/// One turn that ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Ended {
    pub at: Time,
    pub session: i64,
    pub project: i64,
    /// `Done`, `Failed`, `Stopped`, `Broken` or `Unsaid`; `Closed` when it ended because the user
    /// closed the session or the window.
    pub how: Is,
}

/// The turns that ended in some hours.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Ends {
    pub turns: Vec<Ended>,
    /// The record holds all of these hours. Without it there may have been more.
    pub whole: bool,
}

/// All times are in milliseconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub session: i64,
    pub project: i64,
    /// From the message of the user to the end of the turn.
    pub works: Time,
    pub waits: Time,
    /// Both of them, and the time in which it stood open or only ran. After a turn it stands
    /// finished, and that is not counted.
    pub open: Time,
    /// It has told what it does. Without it only `open` says something. The check of the account can
    /// let a session wait for the user before its program is there, so a waiting says nothing of this.
    pub heard: bool,
    /// Those that ended on this day, with the three kinds below.
    pub turns: usize,
    pub failed: usize,
    /// By the user.
    pub stopped: usize,
    /// Its program ended in the middle.
    pub broken: usize,
    /// At the last line a turn had not ended.
    pub under_way: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum GapWhy {
    /// The program was closed.
    Closed,
    /// The record was switched off.
    Off,
    /// The computer slept, or the program ended suddenly.
    Unseen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Gap {
    pub from: Time,
    pub to: Time,
    pub why: GapWhy,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Counted {
    pub from: Option<Time>,
    pub to: Option<Time>,
    pub gaps: Vec<Gap>,
    pub sessions: Vec<Session>,
    /// By project, the time in which at least one of its sessions worked.
    pub projects: BTreeMap<i64, Time>,
    /// How long exactly these sessions worked side by side. From it comes the time of any other whole,
    /// such as an account, in which two at once count once.
    #[serde(skip)]
    pub together: BTreeMap<Vec<i64>, Time>,
    /// There is a line that cannot be read. The others are counted.
    pub damaged: bool,
}

struct Stands {
    is: Is,
    /// A turn began and has not ended.
    turn: bool,
}

#[derive(Default)]
struct Sums {
    done: Counted,
    sessions: BTreeMap<i64, Session>,
    now: BTreeMap<i64, Stands>,
    last: Option<(Time, Option<Window>)>,
    ends: Vec<Ended>,
    /// From when to when nothing was recorded because the user had switched it off.
    off: Vec<Range<Time>>,
}

/// The text of one day, or of some days one after another.
fn read(text: &str) -> Sums {
    let mut sums = Sums::default();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        match serde_json::from_str(line) {
            Ok(line) => sums.take(line),
            Err(_) => sums.done.damaged = true,
        }
    }
    sums
}

/// The turns that ended between two moments, from the days that hold them and the one before.
pub(crate) fn ends(text: &str, between: &Range<Time>) -> Ends {
    let mut sums = read(text);
    if let Some((from, Some(Window::Off))) = sums.last {
        sums.off.push(from..Time::MAX);
    }
    let off = sums.off.iter().any(|off| off.start < between.end && between.start < off.end);
    sums.ends.retain(|one| between.contains(&one.at));
    Ends { turns: sums.ends, whole: !off && !sums.done.damaged }
}

pub fn count(text: &str) -> Counted {
    let mut sums = read(text);
    for (number, stands) in &sums.now {
        if let Some(session) = sums.sessions.get_mut(number) {
            session.under_way = stands.turn;
        }
    }
    let Sums { mut done, sessions, .. } = sums;
    // One that was over before this day and did nothing in it has nothing to tell.
    done.sessions = sessions.into_values().filter(|s| s.open > 0 || s.turns > 0).collect();
    done
}

impl Sums {
    fn take(&mut self, line: Line) {
        let (at, window) = match line {
            Line::Session { t, .. } => (t, None),
            Line::Window { t, w } => (t, Some(w)),
        };
        self.pass(at, window);
        if let Some((from, Some(Window::Off))) = self.last {
            self.off.push(from..at);
        }
        self.last = Some((at, window));
        self.done.from = Some(self.done.from.map_or(at, |from| from.min(at)));
        self.done.to = self.done.to.max(Some(at));
        match line {
            Line::Session { s, p, is, .. } => self.says(at, s, p, is),
            Line::Window { w: w @ (Window::Start | Window::End), .. } => {
                let how = if w == Window::End { Is::Closed } else { Is::Broken };
                // With the window every program goes, also when nobody could say so.
                for (&number, _) in self.now.iter().filter(|(_, stands)| stands.turn) {
                    if let Some(session) = self.sessions.get_mut(&number) {
                        let project = session.project;
                        self.ends.push(Ended { at, session: number, project, how });
                        (session.turns, session.broken) = (session.turns + 1, session.broken + 1);
                    }
                }
                self.now.clear();
            }
            Line::Window { w: Window::Off | Window::Here, .. } => self.now.clear(),
            Line::Window { w: Window::Alive, .. } => {}
        }
    }

    /// The time from the line before to this one.
    fn pass(&mut self, at: Time, window: Option<Window>) {
        let Some((from, before)) = self.last else { return };
        let long = at - from;
        if long > LONGEST {
            let runs = self.now.values().any(|stands| lasts(stands.is));
            let why = match before {
                Some(Window::End) => Some(GapWhy::Closed),
                Some(Window::Off) => Some(GapWhy::Off),
                _ if runs || window == Some(Window::Start) => Some(GapWhy::Unseen),
                // Nothing ran, so nobody gave a sign.
                _ => None,
            };
            self.done.gaps.extend(why.map(|why| Gap { from, to: at, why }));
            return;
        }
        // A clock that was set back; or it is not known how long after the last sign the window
        // before this one ended, or the record was broken off.
        if long <= 0 || matches!(window, Some(Window::Start | Window::Here)) {
            return;
        }
        let mut worked = BTreeSet::new();
        let mut together = vec![];
        for (number, stands) in &self.now {
            let Some(session) = self.sessions.get_mut(number) else { continue };
            if lasts(stands.is) {
                session.open += long;
            }
            match stands.is {
                Is::Works => {
                    session.works += long;
                    worked.insert(session.project);
                    together.push(*number);
                }
                Is::Waits => session.waits += long,
                _ => {}
            }
        }
        for project in worked {
            *self.done.projects.entry(project).or_default() += long;
        }
        if !together.is_empty() {
            *self.done.together.entry(together).or_default() += long;
        }
    }

    fn says(&mut self, at: Time, number: i64, project: i64, is: Is) {
        let session = self.sessions.entry(number).or_insert(Session {
            session: number,
            project,
            works: 0,
            waits: 0,
            open: 0,
            heard: false,
            turns: 0,
            failed: 0,
            stopped: 0,
            broken: 0,
            under_way: false,
        });
        session.heard |= !matches!(is, Is::Waits | Is::Runs | Is::Closed);
        let turn = self.now.get(&number).is_some_and(|stands| stands.turn);
        if turn && !matches!(is, Is::Works | Is::Waits) {
            session.turns += 1;
            self.ends.push(Ended { at, session: number, project, how: is });
            match is {
                Is::Failed => session.failed += 1,
                Is::Stopped => session.stopped += 1,
                Is::Broken | Is::Closed => session.broken += 1,
                _ => {}
            }
        }
        let turn = is == Is::Works || (turn && is == Is::Waits);
        if is == Is::Closed {
            self.now.remove(&number);
        } else {
            self.now.insert(number, Stands { is, turn });
        }
    }
}
