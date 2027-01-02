//! Whether the texts of a board are as short and as plain as the board wants them. The limits are those of
//! `tablo.py`, the script of the skill, as they stood on 28 December 2026, and they change by a word of the
//! owner only. Never stricter than it. Looser in two things: the titles of sessions are not compared, because
//! for that the histories of the sessions are opened; and a file of `source` or `links` that is missing
//! outside the project is a note and no error, as with `copy_from`.

use crate::form::{Board, Copy, JUST_NOW, KINDS, LIVE, NOT_YET, NoCopy, WHEN};
use crate::leads::is_outside;
use crate::{FILE, Found, Time, there};
use desk_files::Root;
use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;

const MOST_NOW: usize = 3;
const MOST_WEEK: usize = 6;
const MOST_DONE: usize = 6;
const MOST_NEXT: usize = 6;
const MOST_STATIONS: usize = 7;
/// Words in one sentence.
const SENTENCE: usize = 20;
/// Words in the headline, the lead and the health together.
const TOP: usize = 60;
/// In minutes: clocks differ a little.
const AHEAD: i64 = 5;

const STATIONS: [&str; 4] = ["done", "you", "next", "next-you"];

/// Words for a machine, and what to write in their place. Each has to be a whole pattern.
const JARGON: [(&str, &str); 7] = [
    (r"\bcommit|\bкомит", "„записано“ / “saved”"),
    (r"\bdiff\b", "„промените“ / “the changes”"),
    (r"\bgate\b|\bгейт", "„проверките“ / “the checks”"),
    (r"\bmerge|\bмърдж|\bbranch\b|\bбранч", "what has changed"),
    (r"\bdeploy|\bдеплой", "„качено“, „пуснато“ / “put online”"),
    (r"\brefactor|\bрефактор|\bendpoint|\bинстанция", "a plain word"),
    (r"\b[\w-]+\.(?:py|mjs|json|md|ya?ml|sh|css|tsx?|html)\b", "what the file does, not its name"),
];
const CODE: &str = "nothing: no codes of records";

fn pattern(text: &str) -> Result<Regex, regex::Error> {
    Regex::new(&format!("(?i){text}"))
}

static MACHINE: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
    JARGON
        .iter()
        .map(|(of, instead)| (pattern(of).expect("a pattern of our own"), *instead))
        .collect()
});
static CODES: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"\b[0-9a-f]{7,40}\b").expect("a pattern of our own"));

/// What has to be changed, and what is only to be known.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub errors: Vec<String>,
    pub warns: Vec<String>,
}

fn words(text: &str) -> usize {
    let between = |c: char| c.is_whitespace() || "—–·→".contains(c);
    text.split(between).filter(|word| !word.is_empty()).count()
}

/// Cut where a space comes after a full stop, a question or an exclamation.
fn sentences(text: &str) -> Vec<&str> {
    let mut all = vec![];
    let (mut from, mut last) = (0, ' ');
    for (at, c) in text.char_indices() {
        if c.is_whitespace() && ".!?".contains(last) {
            all.push(&text[from..at]);
            from = at;
        }
        last = c;
    }
    all.push(&text[from..]);
    all
}

struct Look<'a> {
    report: Report,
    root: &'a Root,
    own: Vec<(Regex, &'a str)>,
}

impl Look<'_> {
    fn error(&mut self, text: String) {
        self.report.errors.push(text);
    }

    fn warn(&mut self, text: String) {
        self.report.warns.push(text);
    }

    /// What holds for every text that the person sees.
    fn human(&mut self, at: &str, text: &str, most: Option<usize>) {
        if text.trim().is_empty() {
            return self.error(format!("{at}: empty"));
        }
        let count = words(text);
        if let Some(most) = most.filter(|most| count > *most) {
            self.error(format!("{at}: {count} words, at most {most}: „{text}“"));
        }
        for one in sentences(text) {
            let count = words(one);
            if count > SENTENCE {
                self.error(format!(
                    "{at}: a sentence of {count} words, at most {SENTENCE}: „{}“",
                    one.trim()
                ));
            }
        }
        let code = CODES.find_iter(text).map(|found| found.as_str()).find(|one| {
            one.bytes().any(|b| b.is_ascii_digit()) && one.bytes().any(|b| b.is_ascii_alphabetic())
        });
        let found: Vec<_> = MACHINE
            .iter()
            .chain(&self.own)
            .filter_map(|(of, instead)| Some((of.find(text)?.as_str(), *instead)))
            .chain(code.map(|code| (code, CODE)))
            .map(|(word, instead)| {
                format!("{at}: „{word}“ is a word for a machine; write {instead}")
            })
            .collect();
        self.report.errors.extend(found);
    }

    fn file(&mut self, at: &str, path: &str) {
        let path = path.split('#').next().unwrap_or_default();
        if path.is_empty() || path.starts_with("http://") || path.starts_with("https://") {
            return;
        }
        match there(self.root, path, false) {
            Err(NoCopy::Keys) => {
                self.warn(format!("{at}: {path} usually holds keys; the app does not open it"));
            }
            // It is not looked at.
            Err(NoCopy::Far) | Ok(_) => {}
            // What is outside is not for the session to repair, and it stops nothing.
            Err(_) if is_outside(self.root, path) => {
                self.warn(format!("{at}: there is no file {path}; it is outside the project"));
            }
            Err(_) => self.error(format!("{at}: there is no file {path}")),
        }
    }

    /// Whether there is a text, or it is said already why there is none.
    fn copy(&mut self, at: &str, copy: &Copy) -> bool {
        let Some(from) = &copy.from else { return !copy.text.is_empty() };
        let outside = copy.outside.is_some() || is_outside(self.root, &from.file);
        let Some(fault) = &copy.fault else {
            if outside && copy.text.trim().is_empty() {
                self.warn(format!("{at}: „{}“ is empty; it is outside the project", from.file));
            }
            return outside || !copy.text.is_empty();
        };
        let why = match fault {
            NoCopy::Far => "it is on another computer, and the app reads it when the user says so",
            NoCopy::Keys => "such a file usually holds keys, and the app does not read it",
            NoCopy::Gone => "there is no such file",
            NoCopy::TooLarge => "it is over 1 MB",
            NoCopy::NotText => "it is no UTF-8 text",
            NoCopy::NoHeading => "there is no such heading",
            NoCopy::NoBlock { .. } => "there is no such block between two lines of ```",
            NoCopy::Other => "Windows did not open it",
        };
        let text = format!("{at}: the text from „{}“ cannot be taken: {why}", from.file);
        match fault {
            NoCopy::Far | NoCopy::Keys => self.warn(text),
            _ if outside => self.warn(format!("{text}; it is outside the project")),
            _ => self.error(text),
        }
        true
    }

    fn within(&mut self, at: &str, name: &str, count: usize, least: usize, most: usize) {
        if !(least..=most).contains(&count) {
            self.error(format!(
                "{at}: {name}: {count} of them, and there have to be {least} to {most}"
            ));
        }
    }
}

/// `Да видя ли`, `Искаш ли`: that the session asks the person.
fn asks_him(question: &str) -> bool {
    let mut words = question.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty());
    matches!(
        (words.next(), words.next(), words.next()),
        (Some("Да"), Some(_), Some("ли"))
            | (Some("Искаш"), Some("ли"), _)
            | (Some("Should" | "Shall"), Some("I" | "we"), _)
            | (Some("Do"), Some("you"), Some("want"))
    )
}

pub fn check(found: &Found, root: &Root, now: Time) -> Report {
    let Found { board, gaps, .. } = found;
    let mut look = Look { report: Report::default(), root, own: vec![] };
    for gap in gaps {
        let of = if gap.of.is_empty() { String::new() } else { format!(" „{}“", gap.of) };
        let at = if gap.at.is_empty() { FILE } else { &gap.at };
        let text = format!("{at}{of}: \"{}\" is missing or has another form", gap.field);
        if gap.needed { look.error(text) } else { look.warn(text) }
    }
    if !look.report.errors.is_empty() {
        return look.report;
    }
    for (of, instead) in &board.jargon {
        match pattern(of) {
            Ok(of) => look.own.push((of, instead)),
            Err(_) => look.warn(format!(
                "jargon: „{of}“ is a pattern that is not read here, so it is not looked for"
            )),
        }
    }
    top(&mut look, board, now);
    tasks(&mut look, board);
    rest(&mut look, board);
    look.report
}

fn top(look: &mut Look, board: &Board, now: Time) {
    let health = &board.health;
    let parts = [
        ("headline", &board.headline),
        ("lead", &board.lead),
        ("health.text", &health.text),
        ("health.proof", &health.proof),
    ];
    for (at, text) in parts {
        look.human(at, text, None);
    }
    if !["ok", "bad"].contains(&&*health.state) {
        look.error(format!("health.state is „{}“; it is ok or bad", health.state));
    }
    let count: usize = parts.iter().map(|(_, text)| words(text)).sum();
    if count > TOP {
        look.error(format!("headline, lead and health together: {count} words, at most {TOP}"));
    }
    if JUST_NOW.contains(&&*board.updated) {
        return;
    }
    let Some(updated) = Time::read(&board.updated) else {
        return look.error(format!(
            "updated is „{}“ or an hour like 2026-12-28 16:55",
            JUST_NOW.join("“, „")
        ));
    };
    let age = now.minutes() - updated.minutes();
    if age < -AHEAD {
        look.error("updated is in the future: look at the clock".into());
    }
    if age > i64::from(board.stale_days) * 24 * 60 {
        look.warn(format!("the board is {} days old: look at what is still true", age / (24 * 60)));
    }
}

fn tasks(look: &mut Look, board: &Board) {
    let topics: HashSet<_> = board.topics.iter().map(|topic| &topic.id).collect();
    let mut ids = HashSet::new();
    for task in &board.tasks {
        if !ids.insert(&task.id) {
            look.error(format!("two tasks with one id: {}", task.id));
        }
    }
    for (when, most) in [("now", MOST_NOW), ("week", MOST_WEEK)] {
        let count = board.tasks.iter().filter(|task| task.when == when).count();
        if count > most {
            look.error(format!("{count} tasks with \"when\": \"{when}\", at most {most}: move the least urgent ones"));
        }
    }
    for task in &board.tasks {
        let at = format!("task „{}“", task.title);
        for name in &task.others {
            look.warn(format!("{at}: \"{name}\" is shown nowhere"));
        }
        if !WHEN.contains(&&*task.when) {
            look.error(format!("{at}: when is „{}“; it is {}", task.when, WHEN.join(", ")));
        }
        let kind = KINDS.iter().find_map(|all| all.iter().position(|one| *one == task.kind));
        if kind.is_none() {
            look.error(format!("{at}: kind is „{}“; it is {}", task.kind, KINDS[0].join(", ")));
        }
        if !topics.contains(&task.topic) {
            look.error(format!("{at}: there is no topic {}", task.topic));
        }
        for (name, text, most) in [
            ("title", &task.title, 9),
            ("why", &task.why, 18),
            ("if_not", &task.if_not, 14),
            ("after", &task.after, 16),
        ] {
            look.human(&format!("{at}, {name}"), text, Some(most));
        }
        let lists = [
            ("steps", &task.steps, 1, 3, Some(16)),
            ("ask", &task.ask, 1, 3, Some(14)),
            ("more", &task.more, 0, 4, None),
        ];
        for (name, all, least, most, long) in lists {
            look.within(&at, name, all.len(), least, most);
            for text in all {
                look.human(&format!("{at}, {name}"), text, long);
            }
        }
        for text in task.ask.iter().filter(|text| asks_him(text)) {
            look.error(format!("{at}: „{text}“ is a question of yours to the user; \"ask\" holds what the user would ask you"));
        }
        let has = look.copy(&at, &task.copy);
        // The places in `KINDS`.
        match kind {
            _ if !task.choices.is_empty() => choices(look, &at, task),
            Some(2) => look.error(format!("{at}: a decision with no choices")),
            Some(0 | 1) if !has => look.error(format!("{at}: there is no text to copy")),
            _ => {}
        }
        look.file(&at, &task.source);
    }
}

fn choices(look: &mut Look, at: &str, task: &crate::Task) {
    look.human(&format!("{at}, because"), &task.because, Some(16));
    if task.choices.iter().filter(|choice| choice.best).count() != 1 {
        look.error(format!("{at}: exactly one choice is the \"best\" one"));
    }
    for choice in &task.choices {
        let at = format!("{at}, choice „{}“", choice.label);
        look.human(&at, &choice.means, Some(16));
        if !look.copy(&at, &choice.copy) {
            look.error(format!("{at}: there is no ready answer in \"copy\""));
        }
    }
}

fn rest(look: &mut Look, board: &Board) {
    let ids: HashSet<_> = board.tasks.iter().map(|task| &task.id).collect();
    look.within("done", "rows", board.done.len(), 0, MOST_DONE);
    look.within("next", "rows", board.next.len(), 0, MOST_NEXT);
    for one in &board.done {
        let at = format!("done „{}“", one.what);
        look.human(&at, &one.what, Some(12));
        look.human(&format!("{at}, effect"), &one.effect, Some(14));
        let not = NOT_YET.iter().flatten().any(|not| *not == one.seen)
            || board.seen.not.contains(&one.seen);
        if !one.live && !not {
            let all: Vec<_> = LIVE[0].iter().chain(&NOT_YET[0]).copied().collect();
            look.error(format!("{at}: seen is „{}“; it is {}", one.seen, all.join(" · ")));
        }
        look.file(&at, &one.source);
    }
    for one in &board.next {
        look.human("next", &one.what, Some(12));
        if !one.needs.is_empty() && !ids.contains(&one.needs) {
            look.error(format!(
                "next „{}“: it waits for a task {} that is not there",
                one.what, one.needs
            ));
        }
    }
    for one in &board.auto {
        look.human("auto", &one.what, Some(12));
        if !["ok", "bad"].contains(&&*one.state) {
            look.error(format!("auto „{}“: state is „{}“; it is ok or bad", one.what, one.state));
        }
    }
    for way in &board.paths {
        let at = format!("path „{}“", way.name);
        if !ids.contains(&way.task) {
            look.error(format!("{at}: there is no task {}", way.task));
        }
        for one in way.stations.iter().filter(|one| !STATIONS.contains(&&*one.s)) {
            look.error(format!(
                "{at}: a station with s „{}“; it is {}",
                one.s,
                STATIONS.join(", ")
            ));
        }
        if way.stations.iter().filter(|one| one.s == "you").count() > 1 {
            look.error(format!("{at}: more than one station is \"you\""));
        }
        look.within(&at, "stations", way.stations.len(), 0, MOST_STATIONS);
    }
    for link in &board.links {
        look.file(&format!("link „{}“", link.t), &link.href);
    }
}

/// For a session: what the board is, what it holds and how it is written.
pub const HELP: &str = include_str!("help.txt");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_sentences_are_counted_as_the_script_counts_them() {
        assert_eq!(words("Прати — до 9 · думи → тук"), 5);
        assert_eq!(words("  "), 0);
        let cut: Vec<_> =
            sentences("Едно. Две!  Три 3.5 четири?Пет").iter().map(|one| one.trim()).collect();
        assert_eq!(cut, ["Едно.", "Две!", "Три 3.5 четири?Пет"]);
    }

    #[test]
    fn a_question_of_the_session_is_known() {
        for (text, is) in [
            ("Да добавя ли нещо към писмото?", true),
            ("Искаш ли да го скъся?", true),
            ("Shall I send it?", true),
            ("Какво точно ще получи Мария?", false),
            ("Данните пълни ли са?", false),
        ] {
            assert_eq!(asks_him(text), is, "{text}");
        }
    }
}
