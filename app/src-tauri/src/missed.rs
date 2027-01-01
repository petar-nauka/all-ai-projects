//! „Какво изпуснах?“: what happened in a project while the user was away from it. Only hours, numbers
//! and states; the page has the names. What waits for them now, the page knows already.

use crate::{Desk, text};
use desk_changes_bridge::{OfDay, Stop, Unseen};
use desk_core::programs::now_ms;
use desk_core::projects::Work;
use desk_day::{Ended, Is, Time};
use desk_tasks::{FailedCheck, State as TaskState, Task};
use serde::Serialize;
use std::ops::Range;
use std::sync::Arc;
use tauri::State;

/// So long without them a project has something to tell. In milliseconds.
const AWAY: Time = 60 * 60 * 1000;

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Missed {
    /// When they were there last, and when they came.
    since: Time,
    to: Time,
    /// Those that ended by themselves, each with its hour, the first one first.
    turns: Vec<Ended>,
    /// The hours were recorded all the way: there were no other turns.
    whole: bool,
    /// Finished, or handed in to be looked at. The numbers, the newest last.
    done: Vec<i64>,
    failed: Vec<i64>,
    /// Those that stand failed now, whenever that was: the page keeps a line that began earlier.
    checks: Vec<FailedCheck>,
}

/// They are in the project now, or were until now. What it tells is only for one who comes after
/// [`AWAY`].
#[tauri::command(async)]
pub fn visit_project(desk: State<'_, Arc<Desk>>, project: i64) -> Result<Option<Missed>, String> {
    let to = now_ms() as Time;
    let last = desk.projects()?.here(project, to).map_err(text)?;
    let Some(between) = away(last, to) else {
        return Ok(None);
    };
    let ends = desk.days.recorder().ends(&between);
    // A record that cannot be read is one that is not there.
    let (turns, whole) = ends.map_or((vec![], false), |ends| (ends.turns, ends.whole));
    let (done, failed) = tasks(desk.tasks.all(), project, &between);
    Ok(Some(Missed {
        since: between.start,
        to,
        turns: by_themselves(turns, project),
        whole,
        done,
        failed,
        checks: desk.tasks.failed_checks(project),
    }))
}

/// For „Върни ме там“.
#[tauri::command(async)]
pub fn last_work(desk: State<'_, Arc<Desk>>, project: i64) -> Result<Option<Work>, String> {
    desk.projects()?.last_work(project).map_err(text)
}

#[tauri::command(async)]
pub fn keep_last_work(desk: State<'_, Arc<Desk>>, project: i64, work: Work) -> Result<(), String> {
    desk.projects()?
        .keep_last_work(project, &work)
        .map_err(text)
}

/// Which files changed is asked apart: Git can be slow. Only what is not in a commit counts.
#[tauri::command]
pub async fn files_missed(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    since: Time,
    to: Time,
) -> Result<OfDay, Unseen> {
    let desk = Arc::clone(&desk);
    let ask = move || {
        let never = Stop::default();
        desk.days.ask(&desk.changes, project, since..to, never)
    };
    tauri::async_runtime::spawn_blocking(ask)
        .await
        .unwrap_or_else(|_| Err(crate::day::silent()))
}

/// Not for a project where nobody was before, nor with a clock that was set back.
fn away(last: Option<Time>, now: Time) -> Option<Range<Time>> {
    last.filter(|last| now - last >= AWAY).map(|last| last..now)
}

/// What the user ended is nothing that they missed.
fn by_themselves(mut turns: Vec<Ended>, project: i64) -> Vec<Ended> {
    turns.retain(|one| one.project == project && !matches!(one.how, Is::Stopped | Is::Closed));
    turns
}

fn tasks(all: Vec<Task>, project: i64, between: &Range<Time>) -> (Vec<i64>, Vec<i64>) {
    let mut all: Vec<_> = all
        .into_iter()
        .filter(|task| task.project == project && between.contains(&task.changed_at))
        .collect();
    all.sort_by_key(|task| task.changed_at);
    let of = |states: &[TaskState]| {
        let those = all.iter().filter(|task| states.contains(&task.state));
        those.map(|task| task.number).collect()
    };
    (
        of(&[TaskState::Review, TaskState::Done]),
        of(&[TaskState::Failed]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_after_an_hour_and_not_the_first_time() {
        assert_eq!(away(None, AWAY * 9), None);
        assert_eq!(away(Some(5), AWAY + 4), None);
        assert_eq!(away(Some(5), AWAY + 5), Some(5..AWAY + 5));
        assert_eq!(away(Some(AWAY * 9), 5), None, "a clock that was set back");
    }

    #[test]
    fn what_they_ended_themselves_is_not_told_nor_what_is_of_another_project() {
        let one = |session, project, how| Ended {
            at: 1,
            session,
            project,
            how,
        };
        let all = vec![
            one(1, 1, Is::Done),
            one(2, 1, Is::Stopped),
            one(3, 1, Is::Closed),
            one(4, 1, Is::Broken),
            one(5, 2, Is::Done),
            one(6, 1, Is::Failed),
        ];
        let left: Vec<_> = by_themselves(all, 1)
            .iter()
            .map(|one| one.session)
            .collect();
        assert_eq!(left, [1, 4, 6]);
    }
}
