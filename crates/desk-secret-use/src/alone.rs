//! A line for Windows PowerShell that is nothing but one call of `desk-secret`. For such a line a window that
//! also asks before each command need not ask: what runs with a key is shown whole in the question that comes
//! right after. Whatever is not surely such a line is none.

use crate::command::is_unseen;
use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

pub(crate) const NAME: &str = "desk-secret";

/// Beside letters and digits these stand for themselves outside quotes.
const PLAIN: &str = "-_=./\\:+";
/// Windows PowerShell takes each of these for a quote or a dash of its own.
const LIKE_QUOTES: &str = "‘’‚‛“”„–—―";

/// The words after the name, exactly as the program gets them. Nothing when PowerShell would do anything else
/// with the line, or could give the program other words than these.
pub(crate) fn words(line: &str) -> Option<Vec<String>> {
    let line = line.trim_matches([' ', '\r', '\n']);
    if line.chars().any(|sign| is_unseen(sign) || LIKE_QUOTES.contains(sign)) {
        return None;
    }
    let (mut signs, mut all) = (line.chars().peekable(), Vec::new());
    loop {
        while signs.next_if_eq(&' ').is_some() {}
        let Some(first) = signs.peek().copied() else { break };
        let mut word = String::new();
        while let Some(sign) = signs.next_if(|sign| *sign != ' ') {
            match sign {
                '\'' => loop {
                    match signs.next()? {
                        // Two of them are one that belongs to the text.
                        '\'' if signs.next_if_eq(&'\'').is_none() => break,
                        sign => word.push(sign),
                    }
                },
                '"' => loop {
                    match signs.next()? {
                        '"' => break,
                        '$' | '`' => return None,
                        sign => word.push(sign),
                    }
                },
                sign if sign.is_alphanumeric() || PLAIN.contains(sign) => word.push(sign),
                _ => return None,
            }
            // What stands after a word in quotes would be a word of its own.
            if matches!(first, '\'' | '"') && signs.peek().is_some_and(|next| *next != ' ') {
                return None;
            }
        }
        // It hands these to a program in another form than they have, or not at all. And a word such as `-a.b`
        // comes as two.
        let is_cut = first == '-' && word.contains(['.', ':']);
        if word.is_empty() || word.contains('"') || word.ends_with('\\') || is_cut {
            return None;
        }
        // In quotes the first word is a text that is printed, and no program.
        if all.is_empty() && matches!(first, '\'' | '"') {
            return None;
        }
        all.push(word);
    }
    let name = all.first()?.to_lowercase();
    (name == NAME || name == format!("{NAME}.exe")).then(|| all.split_off(1))
}

/// Whether this name finds our own program on this `PATH`, and nothing else there could be taken for it. Which
/// endings count is said by `PATHEXT`, and PowerShell takes more: a file with none, `.ps1`, and for a typed
/// `.exe` also `.exe.cmd`. So no other file may begin with the name. A folder that cannot be read says no.
pub(crate) fn finds_only(path: &OsStr, tool: &Path) -> bool {
    let (mut is_there, before) = (false, format!("{NAME}."));
    for folder in std::env::split_paths(path).filter(|part| !part.as_os_str().is_empty()) {
        // One that counts from the folder where the command stands can be in the project.
        if !folder.is_absolute() {
            return false;
        }
        let entries = match fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(why) if why.kind() == ErrorKind::NotFound => continue,
            Err(_) => return false,
        };
        for entry in entries {
            let Ok(entry) = entry else { return false };
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if name != NAME && !name.starts_with(&before) {
                continue;
            }
            if entry.path() != tool {
                return false;
            }
            is_there = true;
        }
    }
    is_there
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is(line: &str, wanted: &[&str]) {
        let wanted = wanted.iter().map(|word| (*word).to_owned()).collect();
        assert_eq!(words(line), Some::<Vec<String>>(wanted), "{line}");
    }

    #[test]
    fn one_call_is_read_as_the_program_gets_it() {
        is("desk-secret", &[]);
        is(" desk-secret.exe  list \r\n", &["list"]);
        is(
            r"desk-secret run --as KEY=1 -- curl.exe -s https://n8n.example.com/api/v1",
            &["run", "--as", "KEY=1", "--", "curl.exe", "-s", "https://n8n.example.com/api/v1"],
        );
        is(
            r#"desk-secret run --as KEY="Общ ключ" -- cmd /c 'echo %KEY% & it''s; $x'"#,
            &["run", "--as", "KEY=Общ ключ", "--", "cmd", "/c", "echo %KEY% & it's; $x"],
        );
    }

    #[test]
    fn whatever_else_could_run_is_no_such_line() {
        for line in [
            "",
            "desk-secret list; calc",
            "desk-secret list | iex",
            "desk-secret list & calc",
            "desk-secret list\ncalc",
            "desk-secret list\rcalc",
            "desk-secret list\u{2028}calc",
            "desk-secret list\u{85}calc",
            "desk-secret list > a.txt",
            "desk-secret list 2>&1",
            "desk-secret (calc)",
            "desk-secret $(calc)",
            r#"desk-secret "$(calc)""#,
            "desk-secret \"`n\"",
            "desk-secret a`;b",
            "desk-secret @x",
            "desk-secret {calc}",
            "desk-secret list # calc",
            "desk-secret a,b",
            "desk-secret 'a’;calc;‘b'",
            "desk-secret \"a”;calc;“b\"",
            "desk-secret –x",
            "desk-secret 'a",
            "desk-secret 'a'b",
            "desk-secret ''",
            r#"desk-secret 'a"b'"#,
            r#"desk-secret "a""b""#,
            r"desk-secret 'a b\'",
            "desk-secret -a.b",
            "'desk-secret' list",
            "& desk-secret list",
            ". desk-secret list",
            r".\desk-secret list",
            r"C:\project\desk-secret.exe list",
            "desk-secret.cmd list",
            "desk-secret.ps1 list",
            "desk-helper list",
            "x=1 desk-secret list",
        ] {
            assert_eq!(words(line), None, "{line:?}");
        }
    }

    #[test]
    fn only_our_own_program_may_have_the_name() {
        let home = tempfile::tempdir().unwrap();
        let folder = |name: &str| {
            let folder = home.path().join(name);
            fs::create_dir_all(&folder).unwrap();
            folder
        };
        let (tools, other) = (folder("tools"), folder("other"));
        let tool = tools.join("desk-secret.exe");
        fs::write(&tool, "").unwrap();
        let on = |all: &[&Path]| finds_only(&std::env::join_paths(all).unwrap(), &tool);
        assert!(on(&[&other, &tools]));
        assert!(!on(&[&other]));
        assert!(!on(&[Path::new("bin"), &tools]) && !on(&[Path::new("."), &tools]));
        // One that is not there finds nothing. One that is there and is no folder cannot be read.
        assert!(on(&[&other.join("gone"), &tools]) && !on(&[&tool, &tools]));
        // Before or after it, and under any other ending, or none.
        for name in [
            "desk-secret",
            "Desk-Secret.CMD",
            "desk-secret.ps1",
            "desk-secret.exe",
            "desk-secret.wsf",
            "desk-secret.cpl",
            "desk-secret.py",
            "desk-secret.exe.cmd",
            "desk-secret.exe.exe",
        ] {
            fs::write(other.join(name), "").unwrap();
            assert!(!on(&[&other, &tools]) && !on(&[&tools, &other]), "{name}");
            fs::remove_file(other.join(name)).unwrap();
        }
        // Beside ours too. And what only begins alike is another name.
        fs::write(other.join("desk-secrets.exe"), "").unwrap();
        assert!(on(&[&other, &tools]));
        fs::write(tools.join("desk-secret.cmd"), "").unwrap();
        assert!(!on(&[&other, &tools]));
        fs::remove_file(tools.join("desk-secret.cmd")).unwrap();
        assert!(on(&[&other, &tools]));
    }
}
