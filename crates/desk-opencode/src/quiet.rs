//! What needs no question of OpenCode: a command that asks by itself (see `Begins`), and a search. Our own
//! program leaves out the lines of files that hold keys (see `search.rs`), so a search inside the project
//! shows only what OpenCode may read there without a question too. Whatever is not surely one of the two
//! goes to the person.

use crate::message::Tool;
use serde_json::Value;
use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::{Component, Path};

/// The fields of `grep` in 2.6.7. A search with another one is not known here.
const FIELDS: [&str; 6] = ["pattern", "path", "include", "literal", "caseSensitive", "limit"];
/// `FILE_ATTRIBUTE_REPARSE_POINT`: a link, a junction, and all else that can lead elsewhere.
const LEADS_ELSEWHERE: u32 = 0x400;

/// Whether this is such a search of the conversation itself. A step of a script asks under another name,
/// and a helper always asks.
pub fn is_quiet(tool: &Tool, project: &Path) -> bool {
    tool.helper.is_none() && searches_inside(tool, project)
}

/// Whether it searches in the project, or in a part of it that is reached through no link, whoever asks.
/// In 2.6.7 a helper stands in the folder of its conversation: it can be given no other.
pub fn searches_inside(tool: &Tool, project: &Path) -> bool {
    let Some(Value::Object(input)) = &tool.input else { return false };
    let is_known = input.iter().all(|(name, value)| {
        FIELDS.contains(&name.as_str())
            && match name.as_str() {
                "pattern" | "path" | "include" => value.is_string(),
                "limit" => value.is_u64(),
                _ => value.is_boolean(),
            }
    });
    tool.name.as_deref() == Some("grep")
        && is_known
        && input.contains_key("pattern")
        && input.get("path").and_then(Value::as_str).is_none_or(|path| is_inside(path, project))
}

/// The line of a command of the conversation itself, when nothing stands beside it that changes where or how it
/// runs: one in another folder or in the background is for the person.
pub fn only_a_command(tool: &Tool) -> Option<&str> {
    let Some(Value::Object(input)) = &tool.input else { return None };
    let is_known = input.iter().all(|(name, value)| match name.as_str() {
        "command" | "description" => value.is_string(),
        "timeout" => value.is_u64(),
        _ => false,
    });
    let is_it = tool.name.as_deref() == Some("shell") && tool.helper.is_none() && is_known;
    input.get("command").and_then(Value::as_str).filter(|_| is_it)
}

/// Whether it is in the project, and is there, and no link leads to it. By the text first: a path of the
/// network must not be looked at, for Windows then connects to that computer with the name of the user.
pub fn is_inside(path: &str, project: &Path) -> bool {
    let is_slash = |sign: char| matches!(sign, '\\' | '/');
    if path.starts_with(is_slash) || path.contains(['~', '*', '?', '"', '<', '>', '|']) {
        return false;
    }
    if path.chars().any(char::is_control) {
        return false;
    }
    let rest = match path.split_once(':') {
        None => Path::new(path),
        // A whole path of a disk. `C:name` and the second stream of a file are neither.
        Some((disk, after)) => {
            if disk.len() != 1 || !after.starts_with(is_slash) || after.contains(':') {
                return false;
            }
            match after_project(Path::new(path), project) {
                Some(rest) => rest,
                None => return false,
            }
        }
    };
    let mut at = project.to_path_buf();
    rest.components().all(|part| match part {
        Component::CurDir => true,
        // Windows leaves out a point and a space at the end, and finds another name.
        Component::Normal(name) => {
            at.push(name);
            !name.to_string_lossy().ends_with(['.', ' '])
                && fs::symlink_metadata(&at)
                    .is_ok_and(|found| found.file_attributes() & LEADS_ELSEWHERE == 0)
        }
        _ => false,
    })
}

/// What stands after the folder of the project in a whole path, whatever the case of its letters.
fn after_project<'a>(path: &'a Path, project: &Path) -> Option<&'a Path> {
    let mut parts = path.components();
    for wanted in project.components() {
        let part = parts.next()?;
        if !part.as_os_str().eq_ignore_ascii_case(wanted.as_os_str()) {
            return None;
        }
    }
    Some(parts.as_path())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::process::Command;

    fn asks(input: Value) -> Tool {
        Tool { name: Some("grep".into()), input: Some(input), ..Tool::default() }
    }

    #[test]
    fn a_search_in_the_project_is_quiet_and_every_other_place_asks() {
        let home = tempfile::tempdir().unwrap();
        let (project, outside) = (home.path().join("Project"), home.path().join("outside"));
        fs::create_dir_all(project.join("in").join("er")).unwrap();
        fs::create_dir_all(outside.join("er")).unwrap();
        fs::write(project.join("in").join("a.txt"), "x").unwrap();
        fs::create_dir(home.path().join("Project-2")).unwrap();
        for link in [project.join("link"), project.join("in").join("er").join("link")] {
            let made = Command::new(r"C:\Windows\System32\cmd.exe")
                .args(["/d", "/c", "mklink", "/J"])
                .args([&link, &outside])
                .output();
            assert!(made.unwrap().status.success());
        }
        let quiet = |path: &str| is_quiet(&asks(json!({ "pattern": "x", "path": path })), &project);
        let whole = project.to_str().unwrap();
        for path in ["", ".", "./", "in", "IN/er", r".\in\a.txt", "in/a.txt"] {
            assert!(quiet(path), "{path}");
        }
        assert!(quiet(whole) && quiet(&whole.to_uppercase()) && quiet(&format!("{whole}/in")));
        for path in [
            "..",
            "in/../..",
            "in/..",
            "link",
            "link/er",
            "in/er/link",
            "in/er/link/er",
            "gone",
            "in.",
            "in ",
            "in/a.txt::$DATA",
            "IN~1",
            "/in",
            r"\in",
            "C:in",
            "C:",
            "in\n",
        ] {
            assert!(!quiet(path), "{path:?}");
        }
        assert!(!quiet(outside.to_str().unwrap()));
        assert!(!quiet(&format!("{whole}-2")) && !quiet(&format!(r"{whole}\link")));
        assert!(!quiet(&format!(r"{whole}\..\outside")));
    }

    /// Ours by the name of this computer would be found, so a look at it would say yes or take time.
    #[test]
    fn a_path_of_the_network_or_of_a_device_is_not_looked_at() {
        // Nothing is there, and nobody may ask: this address is for examples only.
        let begun = std::time::Instant::now();
        for path in [
            r"\\192.0.2.1\share",
            "//192.0.2.1/share",
            r"\/192.0.2.1\share",
            r"/\192.0.2.1/share",
            r"\\?\UNC\192.0.2.1\share",
            r"\\.\C:\",
            r"\\?\C:\",
            r"\??\UNC\192.0.2.1\share",
            "file://192.0.2.1/share",
        ] {
            let tool = asks(json!({ "pattern": "x", "path": path }));
            assert!(!is_quiet(&tool, Path::new(r"C:\Windows")), "{path}");
        }
        assert!(begun.elapsed() < std::time::Duration::from_millis(500), "{:?}", begun.elapsed());
    }

    #[test]
    fn only_a_command_with_nothing_beside_it_can_ask_by_itself() {
        let one = Tool {
            name: Some("shell".into()),
            input: Some(json!({ "command": "x", "timeout": 600_000, "description": "y" })),
            ..Tool::default()
        };
        assert_eq!(only_a_command(&one), Some("x"));
        for (name, value) in [
            ("workdir", json!("C:\\other")),
            ("background", json!(true)),
            ("background", json!(false)),
            ("timeout", json!("1")),
            ("new", json!(1)),
            ("command", json!(["x"])),
        ] {
            let mut input = one.input.clone().unwrap();
            input[name] = value;
            assert_eq!(only_a_command(&Tool { input: Some(input), ..one.clone() }), None, "{name}");
        }
        for name in [Some("execute"), Some("Shell"), None] {
            let name = name.map(Into::into);
            assert_eq!(only_a_command(&Tool { name, ..one.clone() }), None);
        }
        let helper = Some(("1".to_owned(), "one".to_owned()));
        assert_eq!(only_a_command(&Tool { helper, ..one.clone() }), None);
        assert_eq!(only_a_command(&Tool { input: None, ..one }), None);
    }

    #[test]
    fn only_a_search_that_is_known_whole_is_quiet() {
        let project = Path::new(r"C:\Windows");
        let all = json!({ "pattern": "x", "include": "*.md", "literal": true, "caseSensitive": false, "limit": 5 });
        assert!(is_quiet(&asks(all), project));
        for input in [
            json!({ "pattern": "x", "follow": true }),
            json!({ "pattern": "x", "path": ["."] }),
            json!({ "pattern": "x", "path": null }),
            json!({ "pattern": "x", "limit": "5" }),
            json!({ "path": "." }),
            json!("x"),
        ] {
            assert!(!is_quiet(&asks(input.clone()), project), "{input}");
        }
        let one = asks(json!({ "pattern": "x" }));
        for name in ["Grep", "grep2", "glob", "execute", "shell", "read", "webfetch"] {
            assert!(!is_quiet(&Tool { name: Some(name.into()), ..one.clone() }, project), "{name}");
        }
        assert!(!is_quiet(&Tool { name: None, ..one.clone() }, project));
        assert!(!is_quiet(&Tool { input: None, ..one.clone() }, project));
        let helper = Some(("1".to_owned(), "one".to_owned()));
        assert!(!is_quiet(&Tool { helper, ..one }, project));
    }
}
