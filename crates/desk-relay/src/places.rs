//! Whether a call of a tool names a place on the network. OpenCode 2.6.7 looks at the disk before it asks:
//! for `\\host\share` that is a connection of Windows to `host`, with the name of the user, and the name
//! `host` itself can carry words of the project out. No setting of OpenCode comes before it:
//! `work/2026-12-31-opencode-in-window/third-reading.md`, finding 1, tried by `build/net.py`.

use crate::answer::Held;
use serde_json::{Map, Value};

/// Whether a drive of this computer, by its letter, stands for a place on the network.
pub type Far<'a> = &'a dyn Fn(char) -> bool;

/// So much of the place is shown.
const LONGEST: usize = 200;

/// The first place that this call names and that is not plainly on this computer. `given` is what the
/// tool gets.
pub fn network(tool: &str, given: &Map<String, Value>, far: Far) -> Option<Held> {
    given.iter().find_map(|(name, value)| within(tool, name, value, far))
}

fn within(tool: &str, name: &str, value: &Value, far: Far) -> Option<Held> {
    match value {
        Value::String(text) => match (tool, name) {
            // Texts, and no paths. A line of a program can begin with two slashes.
            ("write", "content")
            | ("edit", "oldString" | "newString")
            | ("grep", "pattern")
            | ("question" | "todowrite", _)
            | ("subagent", "prompt" | "description")
            | ("shell", "description") => None,
            // OpenCode looks for the folders in a command by itself, before the question.
            (_, "command" | "code") => {
                in_line(text).map(Held::Network).or_else(|| changes_folder(text, far))
            }
            (_, "patchText") => {
                // As the `trim` of JavaScript, which takes this mark away as well.
                let bare = |c: char| c.is_whitespace() || c == '\u{feff}';
                let mut heads = text
                    .lines()
                    .map(|line| line.trim_matches(bare))
                    .filter(|line| line.starts_with("***"));
                heads.find_map(|line| {
                    let (_, file) = line.split_once(':')?;
                    in_line(line)
                        .map(Held::Network)
                        .or_else(|| elsewhere(file.trim_matches(bare), far))
                })
            }
            // By their names in 2.6.7. It looks at these before it asks.
            (_, "path" | "workdir" | "cwd" | "directory") => elsewhere(text, far),
            _ => path(text).map(Held::Network),
        },
        Value::Array(all) => all.iter().find_map(|value| within(tool, name, value, far)),
        Value::Object(all) => all.iter().find_map(|(name, value)| within(tool, name, value, far)),
        _ => None,
    }
}

fn is_slash(c: char) -> bool {
    c == '/' || c == '\\'
}

fn two(text: &str) -> bool {
    text.chars().take(2).filter(|c| is_slash(*c)).count() == 2
}

fn shown(place: &str) -> String {
    let ends = |c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '`');
    place.split(ends).next().unwrap_or_default().chars().take(LONGEST).collect()
}

/// A whole text that is a path: also `\\?\UNC\`, slashes of both kinds, and `file:` or the name of a machine
/// before it.
fn path(text: &str) -> Option<String> {
    let text = text.trim_start_matches(|c: char| {
        c.is_whitespace() || c.is_control() || matches!(c, '"' | '\'' | '`')
    });
    let after = text.split_once(':').is_some_and(|(before, after)| leads(before, after));
    (two(text) || after).then(|| shown(text))
}

/// Whether what comes after a word with `:` is a place on the network, and not a drive or an address of
/// the web.
fn leads(before: &str, after: &str) -> bool {
    let word = before.rsplit(|c: char| !c.is_alphanumeric() && c != '_' && c != '-' && c != '.');
    let word = word.into_iter().next().unwrap_or_default();
    let is_drive = word.chars().count() == 1;
    two(after)
        && !is_drive
        && (!after.starts_with("//") || word.is_empty() || word.eq_ignore_ascii_case("file"))
}

/// A line of a shell or of a program: a word in it that begins with two slashes, a name and one more.
fn in_line(text: &str) -> Option<String> {
    let mut at = 0;
    while let Some(next) = text[at..].find(is_slash) {
        let start = at + next;
        let rest = &text[start..];
        let slashes = rest.find(|c| !is_slash(c)).unwrap_or(rest.len());
        at = start + slashes;
        let ends = |c: char| {
            is_slash(c) || c.is_whitespace() || matches!(c, '"' | '\'' | '`' | ';' | '|' | '&')
        };
        let name = &rest[slashes..];
        let length = name.find(ends).unwrap_or(name.len());
        let goes_on = length > 0 && name[length..].starts_with(is_slash);
        let before = &text[..start];
        let begins = match before.chars().next_back() {
            Some(':') => leads(&before[..start - 1], rest),
            Some(c) => {
                !c.is_alphanumeric() && !matches!(c, '.' | '_' | '-' | '~' | '%' | ')' | ']' | '}')
            }
            None => true,
        };
        if slashes > 1 && goes_on && begins {
            return Some(shown(rest));
        }
    }
    None
}

/// For these OpenCode undoes the quotes and the signs of the shell, puts in the variables, and looks at
/// the folder that comes out before it asks (`shell/parse.ts` of 2.6.7).
const CHANGE: [&str; 5] = ["cd", "chdir", "pushd", "push-location", "set-location"];
/// After these a command can begin. After most of them the end of a line ends nothing.
const BEFORE: [&str; 35] = [
    "begin",
    "break",
    "catch",
    "class",
    "clean",
    "configuration",
    "continue",
    "data",
    "do",
    "dynamicparam",
    "else",
    "elseif",
    "end",
    "enum",
    "exit",
    "filter",
    "finally",
    "for",
    "foreach",
    "function",
    "if",
    "in",
    "parallel",
    "param",
    "process",
    "return",
    "sequence",
    "switch",
    "throw",
    "trap",
    "try",
    "until",
    "using",
    "while",
    "workflow",
];

/// A change of the folder goes through only when each word after it is written plainly: a list of the
/// signs that lead elsewhere would never be whole.
fn changes_folder(text: &str, far: Far) -> Option<Held> {
    let lower = text.to_ascii_lowercase();
    CHANGE.iter().find_map(|word| {
        lower.match_indices(word).find_map(|(at, _)| {
            let (before, after) = (&text[..at], &text[at + word.len()..]);
            let ends = |c: char| c.is_whitespace() || ";|&(){}]`<>*".contains(c);
            if !after.is_empty() && !after.starts_with(ends) {
                return None;
            }
            goes_to(after, line_ends_it(before)?, far)
        })
    })
}

/// Whether the end of a line ends a command that begins after this. `None`: none begins here, the word is
/// the name of something else or stands in a text.
fn line_ends_it(before: &str) -> Option<bool> {
    let last = |text: &str| {
        let ends = |c: char| c.is_whitespace() || ";|&(){}[=>`".contains(c);
        text.rsplit(ends).next().unwrap_or_default().to_ascii_lowercase()
    };
    let here = before.trim_end_matches(|c: char| c.is_whitespace() && c != '\n' && c != '\r');
    let word = last(here);
    let begins = word.is_empty()
        || BEFORE.contains(&word.as_str())
        || (here.len() < before.len() && word == ".");
    let is_open = before.contains(['#', '`']) || BEFORE.contains(&last(before.trim_end()).as_str());
    begins.then_some(!is_open)
}

/// The words after a change of the folder, up to the end of the command.
fn goes_to(text: &str, line_ends: bool, far: Far) -> Option<Held> {
    let unclear = || Some(Held::Unclear(text.trim().chars().take(LONGEST).collect()));
    let mut rest = text;
    loop {
        rest = rest.trim_start_matches([' ', '\t']);
        let first = rest.chars().next()?;
        match first {
            ';' | '|' | '&' | ')' | '}' => return None,
            '\r' | '\n' if line_ends => return None,
            '\r' | '\n' => rest = &rest[1..],
            '#' => rest = &rest[rest.find(['\r', '\n']).unwrap_or(rest.len())..],
            '\'' | '"' => {
                let Some((word, after)) = rest[1..].split_once(first) else { return unclear() };
                let odd = |c: char| c.is_control() || c == '$' || is_quote(c);
                // After a comma the command goes on in the next line.
                let is_plain = !word.is_empty() && !word.contains(odd) && !word.ends_with(',');
                if !is_plain || !after.chars().next().is_none_or(ends_word) {
                    return unclear();
                }
                let held = elsewhere(word, far);
                if held.is_some() {
                    return held;
                }
                rest = after;
            }
            _ => {
                let (word, after) = rest.split_at(rest.find(ends_word).unwrap_or(rest.len()));
                let is_plain = |c: char| c.is_alphanumeric() || r"._-~\/:+=*?!^@#".contains(c);
                if word.is_empty() || word.starts_with('@') || !word.chars().all(is_plain) {
                    return unclear();
                }
                // `-Path:folder`
                let given = word.starts_with('-').then(|| word.split_once(':')).flatten();
                let held = elsewhere(given.map_or(word, |(_, given)| given), far);
                if held.is_some() {
                    return held;
                }
                rest = after;
            }
        }
    }
}

fn ends_word(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\r' | '\n' | ';' | '|' | '&' | ')' | '}')
}

fn is_quote(c: char) -> bool {
    matches!(c, '\'' | '"' | '`') || ('\u{2018}'..='\u{201f}').contains(&c)
}

/// A path that OpenCode looks at before it asks goes through only when it is plainly on this computer:
/// without a scheme, and on no drive that stands for a place on the network.
fn elsewhere(text: &str, far: Far) -> Option<Held> {
    if let Some(place) = path(text) {
        return Some(Held::Network(place));
    }
    let lower = text.to_ascii_lowercase().replace('\\', "/");
    // OpenCode takes the ways of other shells to name a drive as well.
    let named = ["/cygdrive/", "/mnt/", "/"].iter().find_map(|start| {
        let mut after = lower.strip_prefix(start)?.chars();
        let drive = after.next().filter(char::is_ascii_alphabetic)?;
        let rest = after.as_str();
        let rest = rest.strip_prefix(':').filter(|_| *start == "/").unwrap_or(rest);
        (rest.is_empty() || rest.starts_with('/')).then_some((drive, rest))
    });
    let plain = lower.split_once(':').and_then(|(drive, rest)| {
        let one = drive.chars().next().filter(|c| drive.len() == 1 && c.is_ascii_alphabetic());
        one.filter(|_| rest.is_empty() || rest.starts_with('/')).map(|drive| (drive, rest))
    });
    let drive = named.or(plain);
    let odd = |c: char| c.is_control() || matches!(c, ':' | '\u{feff}');
    let begins = |c: char| c.is_whitespace() || is_quote(c);
    if text.starts_with(begins) || drive.map_or(lower.as_str(), |(_, rest)| rest).contains(odd) {
        return Some(Held::Unclear(text.trim().chars().take(LONGEST).collect()));
    }
    drive.filter(|(drive, _)| far(*drive)).map(|_| Held::Network(shown(text)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn of(tool: &str, given: Value) -> Option<Held> {
        network(tool, given.as_object().unwrap(), &|drive| drive == 'z')
    }

    #[test]
    fn a_place_on_the_network_is_found_in_each_form() {
        for path in [
            r"\\host\share\x",
            "//host/share/x",
            r"/\host/share",
            r"\/host\share",
            r"\\host",
            r"\\\host\share",
            r"\\?\UNC\host\share",
            r"\\.\UNC\host\share",
            r"//?/UNC/host/share",
            "  \\\\host\\share",
            "\t\"\\\\host\\share\"",
            "file://host/share",
            "FILE:////host/share",
            r"local:\\host\share",
            r"gpu:\\host\share",
        ] {
            for (tool, name) in [
                ("read", "path"),
                ("glob", "path"),
                ("glob", "pattern"),
                ("shell", "workdir"),
                ("new-tool", "x"),
            ] {
                assert!(of(tool, json!({ name: path })).is_some(), "{tool} {name} {path}");
            }
            assert!(of("read", json!({ "all": [{ "path": "a" }, { "path": path }] })).is_some());
        }
        let held = of("read", json!({ "path": r"\\host\share\x y" }));
        assert_eq!(held, Some(Held::Network(r"\\host\share\x".into())));
    }

    #[test]
    fn a_place_in_a_command_is_found() {
        for line in [
            r"cd \\host\share",
            r"type '\\host\share\x'",
            r#"Get-Content "\\host\share\x""#,
            "cat //host/share/x",
            r"dir >\\host\share\x",
            r"x=\\host\share\x; dir",
            r"cp a \\\\host\\share\\b",
            r"Get-Item FileSystem::\\host\share",
            "curl file://host/share/x",
            r"git clone https://example.org/a \\host\share\b",
            r"dir \\$env:NAME.example.org\a",
        ] {
            assert!(of("shell", json!({ "command": line })).is_some(), "{line}");
            assert!(of("execute", json!({ "code": line })).is_some(), "{line}");
        }
        let patch =
            "*** Begin Patch\n*** Add File: \\\\host\\share\\x\n+// a line/of text\n*** End Patch";
        assert!(of("patch", json!({ "patchText": patch })).is_some());
    }

    /// OpenCode undoes the signs of the shell itself, and looks at the folder before it asks.
    #[test]
    fn a_change_of_the_folder_goes_through_only_when_it_is_written_plainly() {
        for line in [
            r#"cd \\ho"st"\share"#,
            r"cd \'\host\share'",
            r"cd `\`\host\share",
            r"cd `u{5c}`u{005C}host\share",
            r"cd \$env:none\host\share",
            r"cd \${env:none}\$env:USERNAME.example.org\a",
            r"cd $env:LOGONSERVER\share",
            r"cd \$env:TEMP\host\share",
            r"cd $env:TEMP\\host\share",
            r"cd \$env:HOMEPATH",
            r"cd $env:HOMEPATH$env:HOMEPATH",
            r#"cd \$"env:none"\host\share"#,
            r#"cd \$"env:none"\$"env:USERNAME".example.org\a"#,
            r"cd \`u{24}env:none\host\share",
            r"cd \$`Env:none\host\share",
            r#"cd -P:\\ho"st"\share"#,
            r"cd -P:$env:none\\host",
            "cd a,\n\\\\ho\"st\"\\share",
            "cd a, # why\n\\\\ho\"st\"\\share",
            "cd \"a,\"\n\\\\ho\"st\"\\share",
            "cd $x::\n\\\\ho\"st\"\\share",
            r#"cd a 2>&1 \\ho"st"\share"#,
            r#"cd (1;2) \\ho"st"\share"#,
            r#"cd {;} \\ho"st"\share"#,
            r#"cd ${a;} \\ho"st"\share"#,
            r#"if cd a \\ho"st""#,
            "if cd a\n\\\\ho\"st\" > b",
            "if\ncd a\n\\\\ho\"st\" > b",
            "if # why\ncd a\n\\\\ho\"st\" > b",
            "if <#c#>cd a\n\\\\ho\"st\" > b",
            r#"$x = cd \\ho"st""#,
            r#". cd \\ho"st""#,
            r#"& cd \\ho"st""#,
            r#"dir; PUSHD "/"/ho'st'/share"#,
            "cd \\`\r\n\\host\\share",
            r#"cd "a`";" \\host"#,
            r"cd $'\x2f\x2fhost'",
            r#"cd a\';' \\ho"st""#,
            r#"cd "a\"; cd \\ho"st""#,
            r"cd <# ; #> \\host",
            r"cd $(';') \\host",
            "cd `0\\\\host",
            "cd a\u{a0}\\\\host",
            r#"cd --% \\ho"st""#,
            "cd \u{201c}a\u{201d}",
            "cd $env:",
            r"cd $env:TEMP\a",
            r"cd $folder",
            r"cd '$env:none\a'",
            r"cd HKLM:\Software",
            r"cd FileSystem::\\host",
            // Found by project-code-93 with the reader of 2.6.7 itself, over made-up lines.
            r#"cd a] \\ho"st"\share"#,
            r#"cd ] \\ho"st"\share"#,
            r#"cd 'a'] \\ho"st"\share"#,
            r#"$a[cd \\ho"st" > b]"#,
            r#"[cd \\ho"st" > b]"#,
            r#"using cd \\ho"st" > b"#,
            r#"break cd` \\ho"st" > b"#,
            r#"break cd<#x#>\\ho"st" > b"#,
            r#"break cd>b \\ho"st""#,
            r#"continue cd*>b \\ho"st""#,
            r#"@{cd<#a#>\\ho"st" > b}"#,
            r"cd -Path:Env:",
            "cd 'a",
        ] {
            let held = of("shell", json!({ "command": line }));
            assert!(matches!(held, Some(Held::Unclear(_))), "{line} {held:?}");
        }
        for line in [
            r"cd \\host",
            r"cd '\\host'",
            r"cd ' \\host'",
            r"cd a \\host",
            r"cd -Path://host/share",
            r"cd -P://host/share",
            r"Set-Location -LiteralPath \\host\share",
            r#"if (1) {cd "\\host"}"#,
            "# why\ncd a\n\\\\host",
            r"cd z:\a",
            r"cd 'Z:'",
        ] {
            let held = of("shell", json!({ "command": line }));
            assert!(matches!(held, Some(Held::Network(_))), "{line} {held:?}");
        }
        for line in [
            r"cd src; $a -replace '\\','/'",
            "cd src\n$env:NODE_ENV = \"test\"; npm test",
            "# where the tests are\ncd src\nnpm test",
            "cd src # that's it\nnpm run 'x'",
            r"cd 'C:\a b'",
            "cd \"C:\\a (b), c\" && dir",
            r"cd C:\\a\\b",
            r"cd C:\Проекти\сайт",
            "cd src//x && curl https://example.org//a",
            r"foreach ($d in $all) { cd src; npm test $d; cd .. }",
            "if (Test-Path src) { cd src } else { \"no\" }",
            r"cd ..\..",
            r"cd ~\\a",
            r"cd node_modules/@scope/a",
            r"cd -Path src -PassThru",
            r"cd -Path:src",
            r"cd -LiteralPath 'app/[id]'",
            r"dir | % { $_ -replace '\\','' } # abcd",
            r"$env:NAME; .\cd.exe '\\'",
            r#"git commit -m "the fix of cd (it's \\ now)""#,
            r#"echo "cd" '\\' 'cd'"#,
            "popd",
            "cd",
        ] {
            assert_eq!(of("shell", json!({ "command": line })), None, "{line}");
        }
        let patch = |name: &str| of("patch", json!({ "patchText": name }));
        assert!(patch(r"*** Add File: \\a&b\share\x").is_some());
        assert!(patch(r"*** Move to: \\a b").is_some());
        assert!(patch("*** Update File: C:/a//b\n+//a/b\n*** End Patch").is_none());
    }

    /// OpenCode looks at these before it asks.
    #[test]
    fn a_path_goes_through_only_when_it_is_plainly_on_this_computer() {
        let read = |path: &str| of("read", json!({ "path": path }));
        for path in [
            "local:C:\\a",
            "gpu:/a",
            "a.txt:x",
            "C:a",
            "/c:a",
            " a",
            "'a'",
            "a\nb",
            "http://example.org//x",
            "https://example.org",
            "skill://a",
            ":",
            "ab:",
            "/mnt/c:/a",
        ] {
            assert!(matches!(read(path), Some(Held::Unclear(_))), "{path} {:?}", read(path));
        }
        for path in
            ["z:", "Z:\\a", "z:/a", "/z", "/z/a", "/Z:/a", "/cygdrive/z/a", "/mnt/z", "\\z\\a"]
        {
            assert!(matches!(read(path), Some(Held::Network(_))), "{path} {:?}", read(path));
        }
        for path in [
            "a",
            ".",
            "../a b",
            "C:\\a\\b",
            "c:/a",
            "c:",
            "/c/a",
            "/zz/a",
            "/mnt/za",
            "~/a",
            "$id.tsx",
            "app/[id]/@x/(y)/a,b.ts",
            "Сметки/май.txt",
            "",
        ] {
            assert_eq!(read(path), None, "{path}");
        }
        let patch = |line: &str| of("patch", json!({ "patchText": line }));
        assert!(patch("*** Add File: z:/a").is_some() && patch("*** Move to: gpu:/a").is_some());
        assert!(patch("*** Add File: C:/a\n+gpu:/a").is_none());
        assert!(of("shell", json!({ "command": "dir", "workdir": "z:/a" })).is_some());
        assert!(of("webfetch", json!({ "url": "https://example.org/a" })).is_none());
    }

    #[test]
    fn what_is_no_place_on_the_network_goes_through() {
        for path in [r"C:\\a\\b", "C://a/b", r"a\\b", "src//x.ts", "../x", r"\x", "/x", "", "~/x"] {
            assert_eq!(of("read", json!({ "path": path })), None, "{path}");
        }
        for line in [
            "curl https://example.org/a//b",
            "psql postgres://me@host/db",
            r"type C:\\a\\b",
            "sed 's//x/' a",
            r"sed 's/\\/\//g' a",
            r"$a -replace '\\','/'",
            r#"rg "\bword\b" src"#,
            r#"printf "%s\\n" x"#,
            "node -e \"a() // and so on\"",
            "ls ./a//b",
            "",
        ] {
            assert_eq!(of("shell", json!({ "command": line })), None, "{line}");
        }
        let text = "// a line\n//host/share\n\\\\host\\share";
        assert_eq!(of("write", json!({ "path": "a.js", "content": text })), None);
        assert_eq!(
            of("edit", json!({ "path": "a.js", "oldString": text, "newString": text })),
            None
        );
        assert_eq!(of("grep", json!({ "pattern": r"\\host\\x", "path": "." })), None);
        assert_eq!(
            of("patch", json!({ "patchText": format!("*** Update File: a.js\n{text}") })),
            None
        );
        assert_eq!(of("read", json!({ "path": "a", "offset": 3, "x": null })), None);
        let marked = "*** Add File: a.txt\n+\u{feff}first";
        assert_eq!(of("patch", json!({ "patchText": marked })), None);
    }

    /// JavaScript takes this mark off the ends of a text, and `str::trim` does not.
    #[test]
    fn a_mark_that_is_not_seen_hides_no_path() {
        let patch = |text: &str| of("patch", json!({ "patchText": text }));
        let network = |place: &str| Some(Held::Network(place.into()));
        let host = "\u{feff}*** Add File: \\\\host\\share\\x\n+x";
        assert_eq!(patch(host), network(r"\\host\share\x"));
        assert_eq!(patch("\u{feff}*** Add File: Z:/x\n+x"), network("Z:/x"));
        assert_eq!(patch("*** Add File: \u{feff}/z/x\n+x"), network("/z/x"));
        for path in ["\u{feff}/z/x", "\u{feff}\\\\host\\x", "a\u{feff}"] {
            assert!(
                matches!(of("read", json!({ "path": path })), Some(Held::Unclear(_))),
                "{path}"
            );
        }
    }
}
