//! What may start now and why the others wait. No database and no clock.

use crate::files::Key;
use crate::tasks::State;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limits {
    pub total: usize,
    pub in_project: usize,
    /// Whether a task that waits for a person counts among them.
    pub waiting_counts: bool,
}

impl Default for Limits {
    fn default() -> Self {
        Self { total: 4, in_project: 2, waiting_counts: false }
    }
}

/// Why a task does not start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Why {
    /// This one is not done.
    Depends {
        task: i64,
        state: State,
    },
    /// This one may change the same file, or a folder that holds it.
    File {
        file: String,
        task: i64,
    },
    /// The session has this one.
    Session {
        task: i64,
    },
    /// All places are taken, or will be by those that go before it.
    Total {
        limit: usize,
    },
    Project {
        limit: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InWork {
    pub task: i64,
    pub project: i64,
    /// Handed over, and no event has said yet that it is worked on.
    pub handed: bool,
    /// The lead session waits for the results of others and takes no place.
    pub aside: bool,
}

/// The three answers, and what waits for a person.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Queue {
    pub in_work: Vec<InWork>,
    pub waits_for_person: Vec<i64>,
    /// In this order. All of them can start together.
    pub may_start: Vec<i64>,
    /// In the order of the queue, each with every reason that holds.
    pub waiting: Vec<(i64, Vec<Why>)>,
}

/// A task that is not finished.
pub struct Open {
    pub task: i64,
    pub project: i64,
    pub session: i64,
    pub state: State,
    pub handed: bool,
    pub aside: bool,
    /// Works on a copy, so it shares no file with anyone.
    pub own_copy: bool,
    pub files: Vec<(String, Key)>,
    /// Those that are not done.
    pub depends: Vec<(i64, State)>,
}

impl Open {
    fn waits_its_turn(&self) -> bool {
        self.state == State::Queued && !self.handed
    }

    fn takes_a_place(&self, limits: Limits) -> bool {
        match self.state {
            State::Waiting => limits.waiting_counts,
            _ => !self.aside,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Project {
    pub lead: Option<i64>,
    /// Grows with every start in any project. 0: none yet.
    pub last_turn: i64,
}

/// The open tasks in the order of the queue.
pub struct Board {
    pub open: Vec<Open>,
    pub projects: HashMap<i64, Project>,
    pub limits: Limits,
}

impl Board {
    pub fn why_not(&self, task: i64) -> Option<Vec<Why>> {
        let active: Vec<_> = self.open.iter().filter(|o| !o.waits_its_turn()).collect();
        let one = self.open.iter().find(|o| o.task == task && o.waits_its_turn())?;
        Some(self.reasons(one, &active))
    }

    fn reasons(&self, one: &Open, active: &[&Open]) -> Vec<Why> {
        let mut why: Vec<_> =
            one.depends.iter().map(|&(task, state)| Why::Depends { task, state }).collect();
        for other in active {
            if other.session == one.session {
                why.push(Why::Session { task: other.task });
            }
            if !one.own_copy && !other.own_copy {
                let meets = |(_, a): &&(String, Key)| other.files.iter().any(|(_, b)| a.meets(b));
                let file = one.files.iter().find(meets);
                why.extend(file.map(|(f, _)| Why::File { file: f.clone(), task: other.task }));
            }
        }
        let places = active.iter().filter(|o| o.takes_a_place(self.limits));
        let (mut total, mut in_project) = (0, 0);
        for other in places {
            total += 1;
            in_project += usize::from(other.project == one.project);
        }
        if total >= self.limits.total {
            why.push(Why::Total { limit: self.limits.total });
        }
        if in_project >= self.limits.in_project {
            why.push(Why::Project { limit: self.limits.in_project });
        }
        why
    }

    pub fn decide(&self) -> Queue {
        let mut queue = Queue::default();
        let mut active = vec![];
        let mut rest = vec![];
        for open in &self.open {
            if open.waits_its_turn() {
                rest.push(open);
                continue;
            }
            active.push(open);
            if open.state == State::Waiting {
                queue.waits_for_person.push(open.task);
            } else {
                let Open { task, project, handed, aside, .. } = *open;
                queue.in_work.push(InWork { task, project, handed, aside });
            }
        }
        let mut projects = self.projects.clone();
        let mut turn = projects.values().map(|p| p.last_turn).max().unwrap_or(0);
        loop {
            let project = |o: &Open| projects.get(&o.project).copied().unwrap_or_default();
            // The project whose last turn is the longest ago; then the lead session; then the
            // order of the queue, which `min_by_key` keeps.
            let next = rest
                .iter()
                .enumerate()
                .filter(|(_, o)| self.reasons(o, &active).is_empty())
                .min_by_key(|(_, o)| (project(o).last_turn, project(o).lead != Some(o.session)))
                .map(|(n, _)| n);
            let Some(next) = next else { break };
            let next = rest.remove(next);
            turn += 1;
            projects.entry(next.project).or_default().last_turn = turn;
            active.push(next);
            queue.may_start.push(next.task);
        }
        queue.waiting = rest.iter().map(|o| (o.task, self.reasons(o, &active))).collect();
        queue
    }
}
