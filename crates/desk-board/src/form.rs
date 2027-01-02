//! The form of `tablo.json`. What is there is taken as it is, and what is missing is named: a board with a
//! gap is still a board.

use serde::Serialize;
use serde_json::{Map, Value};

/// How soon. Another word is kept as it stands and counts as `later`.
pub const WHEN: [&str; 3] = ["now", "week", "later"];
/// What to do with a task, in Bulgarian and in English. The places of the two lists are the same.
pub const KINDS: [[&str; 8]; 2] = [
    ["Прати", "Постави", "Избери", "Направи", "Прегледай", "Обади се", "Плати", "Подпиши"],
    ["Send", "Put in", "Choose", "Do", "Review", "Call", "Pay", "Sign"],
];
/// In `updated`: the data were looked at just now, and the hour is not written yet.
pub const JUST_NOW: [&str; 2] = ["сега", "now"];

/// What is missing or has another form, by the names of the file: `tasks[2]` and `if_not`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Gap {
    pub at: String,
    pub field: String,
    /// The title of the task, or the name of the thing, when it has one.
    pub of: String,
    /// The board is not whole without it.
    pub needed: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Health {
    pub state: String,
    pub text: String,
    pub proof: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Topic {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Number {
    pub n: String,
    pub t: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Place {
    pub label: String,
    /// Only shown. It does not say who gets the answer.
    pub session: String,
}

/// A text that stands in another file of the project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct From {
    pub file: String,
    pub heading: String,
    pub block: usize,
}

/// A text to be copied or sent, whole.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Copy {
    pub text: String,
    /// Where it is taken from.
    pub from: Option<From>,
    /// The whole path, when that is outside the project.
    pub outside: Option<String>,
    /// Why it could not be taken from there.
    pub fault: Option<NoCopy>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum NoCopy {
    /// On another computer: it is read only when the person says so.
    Far,
    /// By its name it usually holds keys: this is not read.
    Keys,
    Gone,
    TooLarge,
    NotText,
    NoHeading,
    /// It has this many blocks.
    NoBlock {
        has: usize,
    },
    Other,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Choice {
    pub label: String,
    pub means: String,
    pub copy: Copy,
    pub best: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Task {
    pub id: String,
    pub topic: String,
    pub when: String,
    pub kind: String,
    pub title: String,
    pub effort: String,
    pub why: String,
    pub if_not: String,
    pub steps: Vec<String>,
    #[serde(rename = "where")]
    pub place: Option<Place>,
    pub copy: Copy,
    pub choices: Vec<Choice>,
    pub because: String,
    pub after: String,
    pub ask: Vec<String>,
    pub more: Vec<String>,
    pub source: String,
    pub numbers: Vec<Number>,
    pub due: String,
    pub stale: String,
    /// Names that are not of this form. They are shown nowhere.
    #[serde(skip)]
    pub others: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Station {
    pub t: String,
    pub who: String,
    pub s: String,
    pub when: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Way {
    pub name: String,
    pub task: String,
    pub stations: Vec<Station>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Auto {
    pub what: String,
    pub when: String,
    pub state: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Done {
    pub when: String,
    pub what: String,
    pub effect: String,
    pub seen: String,
    pub source: String,
    /// By the words of `seen`: it is really in use, sent, paid or decided.
    pub live: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Next {
    pub what: String,
    pub needs: String,
    pub when: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Word {
    pub w: String,
    pub m: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Link {
    pub t: String,
    pub href: String,
}

/// The words of a project for how far something has got, beside the common ones.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Seen {
    pub live: Vec<String>,
    pub not: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Board {
    pub project: String,
    pub updated: String,
    pub headline: String,
    pub lead: String,
    pub health: Health,
    pub stale_days: u32,
    pub topics: Vec<Topic>,
    pub tasks: Vec<Task>,
    pub paths: Vec<Way>,
    pub auto: Vec<Auto>,
    pub done: Vec<Done>,
    pub next: Vec<Next>,
    pub words: Vec<Word>,
    pub links: Vec<Link>,
    #[serde(skip)]
    pub seen: Seen,
    /// A pattern of this project, and what to write in its place.
    #[serde(skip)]
    pub jargon: Vec<(String, String)>,
}

/// After how many days it says that it is old, when the file does not say.
pub const STALE_DAYS: u32 = 3;
/// How far something has got: what is really so, and what is not yet.
pub const LIVE: [[&str; 4]; 2] = [
    ["работи и се ползва", "пратено", "платено", "решено"],
    ["works and is in use", "sent", "paid", "decided"],
];
pub const NOT_YET: [[&str; 3]; 2] = [
    ["готово, но още не се ползва", "още не е пратено", "още не е проверено"],
    ["ready, but not in use yet", "not sent yet", "not checked yet"],
];

const TASK: [&str; 21] = [
    "id",
    "topic",
    "when",
    "kind",
    "title",
    "effort",
    "why",
    "if_not",
    "steps",
    "where",
    "copy",
    "copy_from",
    "choices",
    "because",
    "after",
    "ask",
    "more",
    "source",
    "numbers",
    "due",
    "stale",
];

/// One thing of the file, with its place for what is missing there.
struct One<'a> {
    map: &'a Map<String, Value>,
    at: String,
    of: String,
    gaps: &'a mut Vec<Gap>,
}

impl One<'_> {
    fn gap(&mut self, field: &str, needed: bool) {
        self.gaps.push(Gap {
            at: self.at.clone(),
            field: field.into(),
            of: self.of.clone(),
            needed,
        });
    }

    /// A text that has to be there, and not empty.
    fn must(&mut self, field: &str) -> String {
        let text = self.map.get(field).and_then(Value::as_str).unwrap_or_default();
        if text.trim().is_empty() {
            self.gap(field, true);
        }
        text.into()
    }

    /// A text that may be missing. A number is taken as it is written.
    fn may(&mut self, field: &str) -> String {
        match self.map.get(field) {
            None | Some(Value::Null) => String::new(),
            Some(Value::String(text)) => text.clone(),
            Some(Value::Number(number)) => number.to_string(),
            Some(_) => {
                self.gap(field, false);
                String::new()
            }
        }
    }

    fn list(&mut self, field: &str, needed: bool) -> Vec<Value> {
        match self.map.get(field) {
            Some(Value::Array(all)) => all.clone(),
            None | Some(Value::Null) if !needed => vec![],
            _ => {
                self.gap(field, true);
                vec![]
            }
        }
    }

    fn texts(&mut self, field: &str, needed: bool) -> Vec<String> {
        let mut all = vec![];
        for (i, one) in self.list(field, needed).iter().enumerate() {
            match one.as_str().filter(|text| !text.trim().is_empty()) {
                Some(text) => all.push(text.into()),
                None => self.gap(&format!("{field}[{i}]"), true),
            }
        }
        all
    }

    /// Each thing of a list, by `read`. What is no thing is named and left out.
    fn each<T>(
        &mut self,
        field: &str,
        needed: bool,
        name: &str,
        read: impl Fn(&mut One) -> T,
    ) -> Vec<T> {
        let list = self.list(field, needed);
        let at = if self.at.is_empty() { field.into() } else { format!("{}.{field}", self.at) };
        let mut all = vec![];
        for (i, one) in list.iter().enumerate() {
            let Value::Object(map) = one else {
                self.gap(&format!("{field}[{i}]"), true);
                continue;
            };
            let of = map.get(name).and_then(Value::as_str).unwrap_or(&self.of).into();
            all.push(read(&mut One { map, at: format!("{at}[{i}]"), of, gaps: self.gaps }));
        }
        all
    }

    fn copy(&mut self) -> Copy {
        let from = match self.map.get("copy_from") {
            None | Some(Value::Null) => None,
            Some(from) if from["file"].as_str().is_some_and(|file| !file.trim().is_empty()) => {
                Some(From {
                    file: from["file"].as_str().unwrap_or_default().into(),
                    heading: from["heading"].as_str().unwrap_or_default().trim().into(),
                    block: from["block"].as_u64().and_then(|n| n.try_into().ok()).unwrap_or(0),
                })
            }
            Some(_) => {
                self.gap("copy_from", true);
                None
            }
        };
        Copy { text: self.may("copy"), from, ..Copy::default() }
    }
}

/// `None`: it is no thing with names, so there is nothing to show.
pub(crate) fn read(file: &Value) -> Option<(Board, Vec<Gap>)> {
    let mut gaps = vec![];
    let Value::Object(map) = file else { return None };
    let mut all = One { map, at: String::new(), of: String::new(), gaps: &mut gaps };
    let health = map.get("health").and_then(Value::as_object);
    if health.is_none() {
        all.gap("health", true);
    }
    let mut board = Board {
        project: all.must("project"),
        updated: all.must("updated"),
        headline: all.must("headline"),
        lead: all.must("lead"),
        stale_days: map
            .get("stale_days")
            .and_then(Value::as_u64)
            .and_then(|n| n.try_into().ok())
            .unwrap_or(STALE_DAYS),
        topics: all.each("topics", true, "name", |one| Topic {
            id: one.must("id"),
            name: one.must("name"),
        }),
        tasks: all.each("tasks", true, "title", task),
        paths: all.each("paths", false, "name", |one| Way {
            name: one.must("name"),
            task: one.must("task"),
            stations: one.each("stations", true, "t", |one| Station {
                t: one.must("t"),
                who: one.may("who"),
                s: one.must("s"),
                when: one.may("when"),
            }),
        }),
        auto: all.each("auto", false, "what", |one| Auto {
            what: one.must("what"),
            when: one.must("when"),
            state: one.must("state"),
        }),
        done: all.each("done", false, "what", |one| Done {
            when: one.must("when"),
            what: one.must("what"),
            effect: one.must("effect"),
            seen: one.must("seen"),
            source: one.may("source"),
            live: false,
        }),
        next: all.each("next", false, "what", |one| Next {
            what: one.must("what"),
            needs: one.may("needs"),
            when: one.may("when"),
        }),
        words: all.each("words", false, "w", |one| Word { w: one.must("w"), m: one.must("m") }),
        links: all
            .each("links", false, "t", |one| Link { t: one.must("t"), href: one.must("href") }),
        seen: seen(&map.get("seen").cloned().unwrap_or_default()),
        jargon: jargon(&map.get("jargon").cloned().unwrap_or_default()),
        ..Board::default()
    };
    if let Some(map) = health {
        let mut one = One { map, at: "health".into(), of: String::new(), gaps: &mut gaps };
        board.health =
            Health { state: one.must("state"), text: one.must("text"), proof: one.must("proof") };
    }
    for one in &mut board.done {
        one.live = LIVE.iter().flatten().any(|live| *live == one.seen)
            || board.seen.live.contains(&one.seen);
    }
    Some((board, gaps))
}

fn task(one: &mut One) -> Task {
    let place = match one.map.get("where") {
        None | Some(Value::Null) => None,
        Some(Value::Object(map)) => {
            let text = |name: &str| {
                map.get(name).and_then(Value::as_str).unwrap_or_default().trim().to_string()
            };
            Some(Place { label: text("label"), session: text("session") })
                .filter(|place| !place.label.is_empty() || !place.session.is_empty())
                .or_else(|| {
                    one.gap("where", true);
                    None
                })
        }
        Some(_) => {
            one.gap("where", true);
            None
        }
    };
    Task {
        id: one.must("id"),
        topic: one.must("topic"),
        when: one.must("when"),
        kind: one.must("kind"),
        title: one.must("title"),
        effort: one.must("effort"),
        why: one.must("why"),
        if_not: one.must("if_not"),
        steps: one.texts("steps", true),
        place,
        copy: one.copy(),
        choices: one.each("choices", false, "label", |one| Choice {
            label: one.must("label"),
            means: one.must("means"),
            copy: one.copy(),
            best: one.map.get("best").and_then(Value::as_bool).unwrap_or(false),
        }),
        because: one.may("because"),
        after: one.must("after"),
        ask: one.texts("ask", true),
        more: one.texts("more", false),
        source: one.may("source"),
        numbers: one.each("numbers", false, "t", |one| {
            let number = Number { n: one.may("n"), t: one.may("t") };
            for (name, text) in [("n", &number.n), ("t", &number.t)] {
                if text.trim().is_empty() {
                    one.gap(name, true);
                }
            }
            number
        }),
        due: one.may("due"),
        stale: one.may("stale"),
        others: one.map.keys().filter(|name| !TASK.contains(&&***name)).cloned().collect(),
    }
}

fn texts(list: &Value) -> Vec<String> {
    list.as_array().into_iter().flatten().filter_map(Value::as_str).map(Into::into).collect()
}

fn seen(of: &Value) -> Seen {
    Seen { live: texts(&of["live"]), not: texts(&of["not"]) }
}

fn jargon(of: &Value) -> Vec<(String, String)> {
    let pair = |one: &Value| Some((one.get(0)?.as_str()?.into(), one.get(1)?.as_str()?.into()));
    of.as_array().into_iter().flatten().filter_map(pair).collect()
}
