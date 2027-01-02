//! Which of the instructions of a project name its own folder by the full path. A session in a copy that
//! follows them works in the project.

use desk_keys_in_files::{Kind, kind};
use std::fs;
use std::path::Path;

const FILES: [&str; 5] =
    ["CLAUDE.md", "CLAUDE.local.md", "AGENTS.md", "AGENTS.override.md", ".mcp.json"];
const FOLDERS: [&str; 2] = [".claude", ".codex"];
/// A longer one is no instruction.
const LONGEST: u64 = 1 << 20;
/// Of a folder no more are opened.
const MOST: usize = 1000;

/// Small letters, and `/` for each of the ways in which a path is written.
fn plain(text: &str) -> String {
    text.to_lowercase().replace(r"\\", r"\").replace('\\', "/").replace("%20", " ")
}

/// Whether a text names this folder, or something in it, by its full path.
pub fn names(text: &str, folder: &str) -> bool {
    let (text, folder) = (plain(text), plain(folder));
    let folder = folder.trim_end_matches('/');
    // `C:\a` is `/c/a` in Git Bash and `/mnt/c/a` in Linux on Windows.
    let bash = folder.split_once(":/").map(|(disk, rest)| format!("/{disk}/{rest}"));
    let ends =
        |rest: &str| !rest.starts_with(|c: char| c.is_alphanumeric() || matches!(c, '-' | '_'));
    [Some(folder.to_owned()), bash]
        .into_iter()
        .flatten()
        .any(|one| text.match_indices(&one).any(|(at, _)| ends(&text[at + one.len()..])))
}

/// By their paths in the project. A key is not opened, and no link is followed.
pub fn points(project: &Path) -> Vec<String> {
    let folder = project.to_string_lossy();
    let folder = folder.strip_prefix(r"\\?\").unwrap_or(&folder).to_owned();
    let mut all: Vec<_> = FILES.map(String::from).into();
    let mut wait: Vec<_> = FOLDERS.map(String::from).into();
    while let Some(path) = wait.pop() {
        let here = project.join(&path);
        if !here.symlink_metadata().is_ok_and(|is| is.is_dir()) {
            continue;
        }
        for entry in fs::read_dir(here).into_iter().flatten().flatten() {
            let path = format!("{path}/{}", entry.file_name().to_string_lossy());
            match entry.file_type() {
                // Copies of the whole project, which Claude Code makes itself.
                Ok(is) if is.is_dir() && path != ".claude/worktrees" => wait.push(path),
                Ok(is) if is.is_file() && all.len() < MOST => all.push(path),
                _ => {}
            }
        }
    }
    all.retain(|path| {
        let at = project.join(path);
        let small = at.symlink_metadata().is_ok_and(|is| is.is_file() && is.len() <= LONGEST);
        let secret = matches!(kind(path), Some(Kind::Env | Kind::Login | Kind::Surely));
        small
            && !secret
            && fs::read(at).is_ok_and(|text| names(&String::from_utf8_lossy(&text), &folder))
    });
    all.sort();
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_known_in_all_its_forms() {
        let folder = r"C:\Сайтове\Мой сайт";
        for text in [
            r"Работи в C:\Сайтове\Мой сайт.",
            "c:/сайтове/мой сайт/а.md",
            r#"{"cwd":"C:\\Сайтове\\Мой сайт"}"#,
            "cd '/c/Сайтове/Мой сайт'",
            "/mnt/c/Сайтове/Мой сайт/",
            "file:///C:/Сайтове/Мой%20сайт/а.html",
        ] {
            assert!(names(text, folder), "{text}");
        }
        for text in [
            "Мой сайт",
            r"C:\Сайтове\Мой сайт-2",
            r"C:\Сайтове\Мой сайтове",
            r"D:\Сайтове\Мой сайт",
        ] {
            assert!(!names(text, folder), "{text}");
        }
    }

    #[test]
    fn only_instructions_are_looked_at_and_no_key_is_opened() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        let text = root.to_string_lossy().into_owned();
        for path in [
            "AGENTS.md",
            "README.md",
            ".claude/skills/а/SKILL.md",
            ".claude/worktrees/б/AGENTS.md",
            ".claude/.credentials.json",
            ".codex/config.toml",
        ] {
            let at = root.join(path);
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(at, &text).unwrap();
        }
        fs::write(root.join("CLAUDE.md"), "@AGENTS.md").unwrap();
        assert_eq!(points(root), [".claude/skills/а/SKILL.md", ".codex/config.toml", "AGENTS.md"]);
    }
}
