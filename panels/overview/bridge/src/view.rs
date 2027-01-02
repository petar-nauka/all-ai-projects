//! What the page gets. Every word of a state is made here from the library, so that the page
//! has none of its own. Names are missing where the window gave none.

use desk_overview::{Class, Colour, Group, Look, Time};
use serde::Serialize;
use serde_json::Value;

/// Where a row and a notice lead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Where {
    pub project: i64,
    pub session: i64,
    pub task: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Word {
    Picture(Update),
    /// A notice was pressed.
    Go(Where),
}

/// What became different. With `whole` it is everything, and what was before is dropped.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    pub whole: bool,
    /// The parts of the overview in their order. Only with `whole`: they do not change.
    pub groups: Vec<GroupView>,
    pub marks: Vec<MarkView>,
    pub marks_gone: Vec<i64>,
    pub projects: Vec<ProjectView>,
    pub projects_gone: Vec<i64>,
    pub rows: Vec<Row>,
    /// The keys of all rows, when one came, went or moved. A row that is not here is gone.
    pub order: Option<Vec<String>>,
    pub notices: Option<Switch>,
    /// Empty while the window gives no numbers.
    pub diagnostic: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GroupView {
    pub id: Group,
    pub words: &'static str,
}

/// The mark of a session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MarkView {
    pub session: i64,
    pub class: Class,
    /// For its sign and its colour. Finer than the class: a turn that was stopped is not done.
    pub look: Look,
    /// It is from before the program was closed.
    pub kept: bool,
    pub words: String,
    /// One word of it, for a narrow place.
    pub short: &'static str,
    pub since: Option<Time>,
    /// What each source says, the one that outranks the others first.
    pub behind: Vec<String>,
    /// What the program itself says, whatever stands over it. Nothing of what was before the closing.
    pub own: Option<Class>,
    /// It has said that it does nothing, also not in the background, so nothing of it can ask by itself.
    pub rests: bool,
}

/// The two numbers of a project and the colour of its tab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProjectView {
    pub project: i64,
    pub works: usize,
    pub waits: usize,
    pub colour: Option<Colour>,
    pub words: String,
}

/// One line of the overview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub key: String,
    pub group: Group,
    #[serde(rename = "where")]
    pub place: Where,
    pub project_name: Option<String>,
    pub session_name: Option<String>,
    pub account_name: Option<String>,
    pub task_name: Option<String>,
    pub question: Option<String>,
    /// What can be answered here, as the window gave it: see `Desk::set_answer`.
    pub answer: Option<Value>,
    pub words: String,
    /// One word of it, for a narrow place.
    pub short: &'static str,
    pub since: Option<Time>,
    pub kept: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Switch {
    pub on: bool,
    /// Why Windows did not take the last notice.
    pub trouble: Option<String>,
}
