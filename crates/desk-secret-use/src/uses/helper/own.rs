//! „Питай помощник“: a task that the user gives himself. His press, after he has seen how long it is
//! and the most that it costs, is the "yes" for this one task. The key, the search for values of
//! „Тайни“, the record of the costs and the most for a day are those of a task of a session.
use super::{
    About, Came, End, Ended, HelperUse, How, Inner, NoHelp, Pending, Project, Uses, Wish,
    first_line, helper, no_more,
};
use crate::command::marked;
use crate::uses::{Halt, now_ms};
use crate::win::Event;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, OnceLock};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnTask {
    pub project: Project,
    pub project_name: String,
    pub model: String,
    pub task: String,
    /// By it „Спри“ stops this one and no other.
    #[serde(default)]
    pub name: Option<String>,
}

/// What he sees before he presses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Look {
    /// So many signs would be sent.
    pub signs: usize,
    /// Whether some of them are not seen: what he took from a session can have such.
    pub unseen: bool,
    /// The most it can cost, and what is left of the day. In billionths of a dollar.
    pub worst: u64,
    pub left: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OwnAnswer {
    pub text: String,
    /// Whether some of its signs are not seen.
    pub unseen: bool,
    /// Whether it is whole, and what it cost.
    pub end: End,
}

impl OwnTask {
    /// As long an answer as a session gets when it names no length.
    fn wish(&self) -> Wish<'_> {
        Wish { model: &self.model, task: &self.task, most: helper::MOST, think: false }
    }
}

/// One that he has pressed for. Nothing has gone out before `answer`; when it is let go, it is over.
pub struct Own {
    inner: Arc<Inner>,
    number: u64,
    halt: Arc<Halt>,
    task: OwnTask,
}

impl Uses {
    /// It reads no secret and sends nothing.
    pub fn look(&self, own: &OwnTask) -> Result<Look, NoHelp> {
        let wish = own.wish();
        wish.can_be_sent()?;
        let (choices, models) = self.inner.choices_of(&own.project)?;
        let model = super::ticked(&models, wish.model)?;
        Ok(Look {
            signs: own.task.chars().count(),
            unseen: has_unseen(&own.task),
            worst: model.worst(wish.task, wish.most),
            left: self.inner.left(&choices)?.0,
        })
    }

    /// From here on `stop_own` ends it.
    pub fn own(&self, task: OwnTask) -> Result<Own, NoHelp> {
        let event = Event::new().map_err(|_| NoHelp::Over)?;
        let halt = Arc::new(Halt { event, why: OnceLock::new() });
        let mut state = self.inner.lock();
        if state.over {
            return Err(NoHelp::Over);
        }
        state.next += 1;
        let number = state.next;
        let pending = Pending {
            word: String::new(),
            name: task.name.clone(),
            halt: halt.clone(),
            running: None,
            job: None,
            helping: None,
            serves: None,
        };
        state.requests.insert(number, pending);
        // The end of the window waits for it, as for a request of a session.
        state.busy += 1;
        Ok(Own { inner: self.inner.clone(), number, halt, task })
    }

    /// „Спри“ of the task with this name, or of all his own ones, also before one has gone out. False when there is
    /// none.
    pub fn stop_own(&self, name: Option<&str>) -> bool {
        let state = self.inner.lock();
        let own = state.requests.values().filter(|r| {
            r.word.is_empty() && name.is_none_or(|name| r.name.as_deref() == Some(name))
        });
        let any = own.map(|r| r.halt.set(How::StoppedByUser)).count() > 0;
        self.inner.changed.notify_all();
        any
    }
}

impl Own {
    /// Waits for the answer, so it is called from a thread that may wait for minutes.
    pub fn answer(self) -> Result<OwnAnswer, NoHelp> {
        let (inner, own, wish) = (&*self.inner, &self.task, self.task.wish());
        let gone = || self.halt.why.get().copied();
        wish.can_be_sent()?;
        let ready = || inner.ready_for(&own.project, inner.choices_of(&own.project)?, &wish);
        // What cannot be sent does not wait for a place. The key is not kept while it waits.
        let model = ready()?.model;
        let waits = HelperUse {
            number: self.number,
            session: String::new(),
            session_name: String::new(),
            model: model.name.into(),
            first_line: first_line(wish.task),
            worst: model.worst(wish.task, wish.most),
            since: now_ms(),
            not_asked: false,
        };
        let _known = inner.known(waits.clone());
        let _place = inner.place(&waits, &gone)?;
        let ready = ready()?;
        inner.look_at_the_plan(&ready, &gone)?;
        if let Some(why) = gone() {
            return Err(no_more(Some(why)));
        }
        let about = About {
            session: String::new(),
            session_name: String::new(),
            project: own.project.number,
            project_name: own.project_name.clone(),
            model: model.name.into(),
            first_line: waits.first_line.clone(),
        };
        let mut text = Vec::new();
        let mut give = |some: &[u8]| text.extend_from_slice(some);
        let (end, ended, _): Came =
            inner.written_and_sent((about, waits), &wish, &ready, &gone, (&|| (), &mut give))?;
        match ended {
            Ended::Refused(status, words) => {
                Err(NoHelp::Service { status, words: ready.forms.clean(&words) })
            }
            Ended::NotSent => Err(NoHelp::NotSent),
            Ended::Stopped => Err(no_more(gone())),
            // What came is his to read, and `end` says that it is not whole.
            _ => {
                let text = String::from_utf8_lossy(&text).into_owned();
                Ok(OwnAnswer { unseen: has_unseen(&text), text, end })
            }
        }
    }
}

fn has_unseen(text: &str) -> bool {
    marked(text) != text.replace("\r\n", "\n")
}

impl Drop for Own {
    fn drop(&mut self) {
        let mut state = self.inner.lock();
        state.requests.remove(&self.number);
        state.busy -= 1;
        self.inner.changed.notify_all();
    }
}
