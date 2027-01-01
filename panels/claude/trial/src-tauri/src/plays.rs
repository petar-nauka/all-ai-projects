//! What can be opened: only the stand-in, never the real Claude Code. It calls no model, reads
//! nothing outside its own folder and reaches no network. The folders and the texts are made up.

use desk_claude_talk::What;
use serde_json::{Value, json};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The program that the trial window starts, by its name beside the window. There is no other: no
/// field, no setting and no variable names one.
pub const STAND_IN: &str = "desk-claude-stand-in.exe";

pub struct Plays {
    /// The folder of the program of this window.
    pub beside: PathBuf,
    /// The data of this window.
    pub root: PathBuf,
}

/// Every scene has the commands and the models, and goes on after a closing.
const ALL: [&str; 2] = ["commands", "remembers"];

/// The number of a conversation that was in a terminal alone. The stand-in finds it in `talks.txt`.
const IN_A_TERMINAL: &str = "00000000-0000-4000-8000-00000000000c";

/// The words for the stand-in: see `crates/desk-claude/src/bin/stand_in.rs`.
fn play(name: &str) -> Option<&'static str> {
    Some(match name {
        // The text of the message chooses, and any other one is repeated.
        "echo" | "words" | "trust" | "missing" | "model" | "known" | "another" | "who" => "",
        "whonot" => "no-auto",
        "whomodel" => "no-auto-haiku",
        "wholate" => "mute-mode",
        "whounnamed" => "no-name",
        "answer" | "mode" => "play=say",
        "allow" => "play=allow",
        "question" => "play=question",
        "long" => "play=long",
        "fail" => "play=fail",
        "login" => "no-login",
        "crash" => "play=crash",
        "retry" => "play=retry",
        "helper" => "play=helper",
        "withdrawn" => "play=withdrawn",
        "odd" => "play=odd-request",
        "strange" => "play=strange",
        "broken" => "play=broken",
        // Its first answer comes late: until then the line about the earlier conversation stands.
        "steady" => "late play=steady",
        "near" => "play=limit-near",
        "reached" => "play=limit-hit",
        "forgotten" => "forgets",
        "flag" => "bad-flag",
        _ => return None,
    })
}

impl Plays {
    /// `name` is a scene and a number of the tab: `answer@17`. Nothing for any other one.
    pub fn find(&self, name: &str) -> Option<What> {
        let (scene, key) = name.split_once('@')?;
        let mode = play(scene)?;
        if key.is_empty() || !key.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let home = self.root.join("homes").join(key);
        let project = match scene {
            // A folder of its own, for which nobody has said "yes" yet.
            "trust" => self.root.join("Проекти").join(format!("Нов проект {key}")),
            _ => self.root.join("Проекти").join("Градина"),
        };
        // What the real window has in its database. Here a conversation has begun in this home when the
        // stand-in was sent something.
        let begun = home.join("record.jsonl").exists();
        let in_a_terminal = matches!((scene, begun), ("known", false) | ("another", true));
        prepare(scene, &home, &project).ok()?;
        let mut variables: Vec<_> =
            std::env::vars_os().filter(|(n, _)| n.eq_ignore_ascii_case("SystemRoot")).collect();
        variables.push(("CLAUDE_CONFIG_DIR".into(), home.into()));
        Some(What {
            program: match scene {
                // Plays a computer without Claude Code.
                "missing" => PathBuf::new(),
                _ => self.beside.join(STAND_IN),
            },
            first_arguments: mode
                .split(' ')
                .chain(ALL)
                .filter(|m| !m.is_empty())
                .map(Into::into)
                .collect(),
            project,
            variables,
            conversation: in_a_terminal.then(|| IN_A_TERMINAL.into()),
            service: None,
        })
    }
}

fn prepare(scene: &str, home: &Path, project: &Path) -> io::Result<()> {
    fs::create_dir_all(home)?;
    fs::create_dir_all(project)?;
    // For the list of `@`. What stands there already is left as it is.
    for (name, text) in FILES {
        let file = project.join(name);
        if !file.exists() {
            fs::create_dir_all(file.parent().unwrap_or(project))?;
            fs::write(file, text)?;
        }
    }
    let lines = match scene {
        "answer" => answer(),
        "known" | "another" => {
            let talks = home.join("talks.txt");
            if !talks.exists() {
                fs::write(talks, format!("{IN_A_TERMINAL}\n"))?;
            }
            return Ok(());
        }
        "mode" => vec![json!({ "type": "system", "subtype": "init",
            "permissionMode": "bypassPermissions" })],
        _ => return Ok(()),
    };
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    fs::write(home.join("say.jsonl"), text)
}

const FILES: [(&str, &str); 3] = [
    ("план.md", "домати\nчушки\n"),
    ("лехи/първа леха.md", "домати\n"),
    ("лехи/втора.md", "чушки\n"),
];

const PLAN: &str = "# Какво има за засаждане

Прегледах **план.md** и добавих датите. Ето подредбата:

| Леха | Растение | Засаждане |
|---|---|---|
| 1 | домати | 15 май |
| 2 | чушки | 20 май |
| 3 | босилек | 1 юни |

Следват две неща:

1. Провери дали лехите са `три` или повече.
2. Кажи ми, ако искаш и напомняния.

```python
for leha in range(1, 4):
    print(\"Леха\", leha)
```
";

/// An answer with what was done before it, in the lines that the stand-in repeats.
fn answer() -> Vec<Value> {
    let says = |content: Value| {
        json!({ "type": "assistant", "parent_tool_use_id": null,
            "message": { "role": "assistant", "content": content } })
    };
    let uses = |id: &str, name: &str, input: Value| {
        says(json!([{ "type": "tool_use", "id": id, "name": name, "input": input }]))
    };
    let done = |id: &str| {
        json!({ "type": "user", "parent_tool_use_id": null, "message": { "role": "user",
            "content": [{ "type": "tool_result", "tool_use_id": id, "content": "готово" }] } })
    };
    let step = |event: Value| json!({ "type": "stream_event", "parent_tool_use_id": null, "event": event });
    let first = "Първо ще погледна какво има в плана.";
    let edit = json!({ "file_path": "план.md", "old_string": "домати\nчушки",
        "new_string": "домати, 15 май\nчушки, 20 май" });
    let mut lines = vec![
        says(json!([{ "type": "text", "text": first }])),
        uses("r1", "Read", json!({ "file_path": "план.md" })),
        done("r1"),
        uses("e1", "Edit", edit),
        done("e1"),
        uses("b1", "PowerShell", json!({ "command": "Get-ChildItem *.md" })),
        done("b1"),
        step(json!({ "type": "content_block_start", "index": 0 })),
    ];
    let letters: Vec<char> = PLAN.chars().collect();
    lines.extend(letters.chunks(40).map(|part| {
        step(json!({ "type": "content_block_delta", "index": 0,
            "delta": { "type": "text_delta", "text": part.iter().collect::<String>() } }))
    }));
    lines.push(says(json!([{ "type": "text", "text": PLAN }])));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = include_str!("../../src/Trial.svelte");

    /// The names of the scenes, as the page offers them.
    fn scenes() -> Vec<&'static str> {
        let list = PAGE.split_once("const PLAYS = {").unwrap().1.split_once("};").unwrap().0;
        list.lines().filter_map(|line| Some(line.trim().split_once(": \"")?.0)).collect()
    }

    #[test]
    fn every_scene_starts_the_stand_in_beside_the_window_or_nothing() {
        let root = std::env::temp_dir().join(format!("desk-claude-plays-{}", std::process::id()));
        let beside = PathBuf::from("C:\\прозорец");
        let plays = Plays { beside: beside.clone(), root: root.clone() };
        let scenes = scenes();
        assert!(scenes.len() > 12, "{scenes:?}");
        let mut empty = vec![];
        for scene in scenes {
            let what = plays.find(&format!("{scene}@1")).unwrap_or_else(|| panic!("{scene}"));
            if what.program.as_os_str().is_empty() {
                empty.push(scene);
            } else {
                assert_eq!(what.program, beside.join("desk-claude-stand-in.exe"), "{scene}");
            }
            assert!(what.project.starts_with(&root), "{scene}");
            let names: Vec<_> =
                what.variables.iter().map(|(n, _)| n.to_ascii_uppercase()).collect();
            assert_eq!(names, ["SYSTEMROOT", "CLAUDE_CONFIG_DIR"], "{scene}");
        }
        assert_eq!(empty, ["missing"]);
        for other in ["", "echo", "echo@", "echo@../1", "C:\\x.exe@1", "claude@1", "@1"] {
            assert!(plays.find(other).is_none(), "{other}");
        }
        fs::remove_dir_all(root).unwrap();
    }

    /// Nothing that a person or a script can give this window names a program.
    #[test]
    fn no_variable_and_no_command_of_the_window_names_a_program() {
        let main = include_str!("main.rs");
        let plays = include_str!("plays.rs").split_once("#[cfg(test)]").unwrap().0;
        let all = format!("{main}{plays}");
        for way in ["Command", "invoke_handler", "args()", "args_os", "read_to_string", "fs::read"]
        {
            assert!(!all.contains(way), "{way}");
        }
        assert_eq!(all.matches(".exe\"").count(), 1);
        assert_eq!(all.matches("What {\n            program:").count(), 1);
        // The whole list is only filtered by one name.
        assert_eq!(all.matches("vars_os").count(), 1);
        let named = all.split("\"DESK_CLAUDE_TRIAL_").skip(1);
        let variables: Vec<_> = named.map(|rest| rest.split_once('"').unwrap().0).collect();
        assert_eq!(variables, ["DIR", "FRESH", "DROPS"]);
        assert_eq!(all.matches("\"DESK_").count(), 3);
        assert_eq!(main.matches("var_os(").count(), 3);
        // What the page can say of itself: a file that is dropped, for the tests, and whether the
        // account is the right one.
        assert_eq!(all.matches(".listen").count(), 2);
    }
}
