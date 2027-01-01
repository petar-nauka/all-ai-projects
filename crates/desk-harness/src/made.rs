//! The files of a level, as the starter of the repository (`scripts/init.py`) makes them.

use crate::copied;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum Level {
    Small = 1,
    Middle,
    Large,
}

impl Level {
    pub const ALL: [Self; 3] = [Self::Small, Self::Middle, Self::Large];
}

impl From<Level> for u8 {
    fn from(level: Level) -> Self {
        level as Self
    }
}

impl TryFrom<u8> for Level {
    type Error = &'static str;
    fn try_from(number: u8) -> Result<Self, Self::Error> {
        Self::ALL.into_iter().find(|one| *one as u8 == number).ok_or("no such level")
    }
}

/// What is filled in.
#[derive(Debug, Clone, Copy)]
pub struct About<'a> {
    pub project: &'a str,
    /// Who decides, in his own words.
    pub owner: &'a str,
    /// `2027-01-02`.
    pub day: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Made {
    /// From the folder of the project, with `/`.
    pub path: &'static str,
    pub text: String,
    /// Places in curly brackets that only the user can fill in. One is the folder of the project: its path
    /// often has the name of the user in it, and the file goes into Git.
    pub places: usize,
}

const TEMPLATES: [&[&str]; 3] = [
    &[
        "AGENTS.md",
        "CLAUDE.md",
        "NOW.md",
        "LOG.md",
        "harness.json",
        ".gitignore",
        ".env.example",
        ".gitattributes",
        "memory/decisions.md",
        ".claude/settings.json",
        ".claude/settings.local.json",
    ],
    &[
        "PLAN.md",
        "TASKS.md",
        "memory/README.md",
        "knowledge/README.md",
        "knowledge/traps.md",
        "knowledge/_templates/core.md",
        "knowledge/_templates/section.md",
        "knowledge/sources/README.md",
        "guides/README.md",
        "guides/harness-work.md",
        "checks/README.md",
    ],
    &[
        "memory/lessons.md",
        "memory/reviews/README.md",
        "guides/channels.md",
        "checks/rubric.md",
        "checks/walk-test.md",
        "checks/keep-out.example.txt",
        "work/README.md",
        "work/_templates/task.md",
        "work/_templates/verdict.md",
        "inbox/README.md",
        "skills/README.md",
    ],
];
/// Where each lies in the copy, and where it goes.
const SCRIPTS: [&[(&str, &str)]; 3] = [
    &[("scripts/check.py", "checks/check.py"), ("scripts/trend.py", "checks/trend.py")],
    &[],
    &[("scripts/keep_out.py", "checks/keep_out.py"), ("scripts/new_task.py", "checks/new_task.py")],
];
const CONTRACT_DIRS: [&[&str]; 3] =
    [&[], &["knowledge", "guides", "checks", "memory"], &["work", "inbox", "skills"]];
/// Keys of `harness.json` that belong to the third level alone.
const ONLY_LARGE: [&str; 6] =
    ["work_dirs", "task_file", "verdict_file", "task_templates", "keep_out_list", "internal_dirs"];
/// The optional files of the starter. Not offered here, so their rows go.
const OPTIONS: [&str; 5] = ["verify", "reviewer", "tools", "principles", "upkeep"];

/// The text of a program of the harness, by where it goes in a project.
pub(crate) fn script(path: &str) -> Option<&'static str> {
    let (from, _) = SCRIPTS.iter().copied().flatten().find(|(_, to)| *to == path)?;
    copied(from)
}

fn source(path: &str) -> String {
    let name = match path {
        ".gitignore" => "gitignore.txt",
        ".gitattributes" => "gitattributes.txt",
        ".claude/settings.local.json" => "settings-local.json",
        path => path,
    };
    format!("templates/{name}")
}

/// All of a level, with those of the lower ones, in the order of the starter.
pub fn files(level: Level, about: &About) -> Vec<Made> {
    let to = level as usize;
    let templates = TEMPLATES[..to].iter().copied().flatten().map(|path| {
        let text = copied(&source(path)).expect("a test asks for each of them");
        if *path == "harness.json" {
            return Made { path, text: config(text, level), places: 0 };
        }
        let text = without_options(&of_level(text, level));
        let places = places(&text);
        Made { path, text: filled(&text, level, about), places }
    });
    let scripts = SCRIPTS[..to].iter().copied().flatten().map(|(from, path)| {
        let text = copied(from).expect("a test asks for each of them").into();
        Made { path, text, places: 0 }
    });
    templates.chain(scripts).collect()
}

/// Without what is marked for a higher level, and without the marks of what stays.
fn of_level(text: &str, level: Level) -> String {
    let mut text = text.to_string();
    for mark in [2, 3] {
        let (open, close) = (format!("<!-- L{mark} -->"), format!("<!-- /L{mark} -->"));
        let keep = level as u8 >= mark;
        // First the phrases inside one line, so that the marks left are lines of their own.
        text = text.split_inclusive('\n').map(|line| phrases(line, &open, &close, keep)).collect();
        text = blocks(&text, &open, &close, keep);
    }
    text
}

fn phrases(line: &str, open: &str, close: &str, keep: bool) -> String {
    let (mut done, mut rest) = (String::new(), line);
    while let Some((before, after)) = rest.split_once(open)
        && let Some((inside, next)) = after.split_once(close)
    {
        done += before;
        if keep {
            done += inside;
        }
        rest = next;
    }
    done + rest
}

fn blocks(text: &str, open: &str, close: &str, keep: bool) -> String {
    let mut inside = false;
    let stays = |line: &&str| match line.trim_start_matches([' ', '\t']).strip_suffix('\n') {
        Some(mark) if mark == open => {
            inside = true;
            false
        }
        Some(mark) if mark == close => {
            inside = false;
            false
        }
        _ => keep || !inside,
    };
    text.split_inclusive('\n').filter(stays).collect()
}

fn without_options(text: &str) -> String {
    OPTIONS.iter().fold(text.to_string(), |text, option| {
        blocks(&text, &format!("<!-- +{option} -->"), &format!("<!-- /+{option} -->"), false)
    })
}

fn filled(text: &str, level: Level, about: &About) -> String {
    text.replace("{{PROJECT}}", &one_line(about.project))
        .replace("{{OWNER}}", &one_line(about.owner))
        .replace("{{DATE}}", about.day)
        .replace("{{LEVEL}}", &(level as u8).to_string())
}

/// A name stands in headings and in rows of tables.
fn one_line(name: &str) -> String {
    name.split(|c: char| c.is_control() || c.is_whitespace())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The places in curly brackets, before anything is filled in.
fn places(text: &str) -> usize {
    let text = text.replace("{{", "").replace("}}}", "}").replace("}}", "");
    text.matches('{').count()
}

/// The template is written as the starter writes: two spaces, one thing on a line.
fn config(template: &str, level: Level) -> String {
    let mut now = String::new();
    let mut key = "";
    for line in template.split_inclusive('\n') {
        if let Some(name) = line.strip_prefix("  \"").and_then(|rest| rest.split('"').next()) {
            key = name;
            if key == "level" {
                now += &format!("  \"level\": {},\n", level as u8);
            } else if key == "contract_dirs" {
                now += &contract_dirs(level);
            }
        }
        let dropped = ONLY_LARGE.contains(&key) && level != Level::Large;
        if !dropped && !["level", "contract_dirs"].contains(&key) {
            now += line;
        }
    }
    now
}

fn contract_dirs(level: Level) -> String {
    let all: Vec<_> = CONTRACT_DIRS[..level as usize]
        .iter()
        .copied()
        .flatten()
        .map(|name| format!("    \"{name}\""))
        .collect();
    if all.is_empty() {
        return "  \"contract_dirs\": [],\n".into();
    }
    format!("  \"contract_dirs\": [\n{}\n  ],\n", all.join(",\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_stays_on_its_line() {
        assert_eq!(one_line(" Магазин\r\n# за  всичко\t"), "Магазин # за всичко");
    }

    #[test]
    fn a_place_is_counted_once_and_a_filled_one_not_at_all() {
        assert_eq!(places("{a step from {{OWNER}}} {{DATE}} {x} {{OWNER}}"), 2);
    }
}
