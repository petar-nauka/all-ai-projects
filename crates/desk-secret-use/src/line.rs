//! The two texts that Windows takes for a new program: the command line and the variables.
use crate::replace::Wiped;
use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

/// So that the usual rules of splitting give the same list back.
pub(crate) fn for_program(program: &Path, arguments: &[String]) -> OsString {
    let mut line = quoted(program);
    for argument in arguments {
        line.push(" ");
        let special = |c: char| [' ', '\t', '\n', '\u{b}', '"'].contains(&c);
        push(argument, argument.is_empty() || argument.contains(special), &mut line);
    }
    line
}

/// For `cmd.exe`, which runs the batch file. The signs that it would read in a way of its own were
/// refused before (`command.rs`); what else is not plain goes into quotes.
pub(crate) fn for_batch(cmd: &Path, program: &Path, arguments: &[String]) -> OsString {
    let mut line = quoted(cmd);
    // No autorun, no late variables, and of the text only the outer quotes go.
    line.push(" /e:ON /v:OFF /d /s /c \"");
    line.push(quoted(program));
    for argument in arguments {
        line.push(" ");
        let plain = |c: char| c.is_alphanumeric() || "#$*+-./:?@\\_".contains(c);
        let simple = !argument.is_empty() && argument.chars().all(plain);
        push(argument, !simple || argument.ends_with('\\'), &mut line);
    }
    line.push("\"");
    line
}

fn quoted(path: &Path) -> OsString {
    let mut text = OsString::from("\"");
    text.push(path);
    text.push("\"");
    text
}

fn push(argument: &str, in_quotes: bool, line: &mut OsString) {
    if !in_quotes {
        return line.push(argument);
    }
    line.push("\"");
    let mut slashes = 0;
    for sign in argument.chars() {
        if sign == '\\' {
            slashes += 1;
        } else {
            if sign == '"' {
                // Backslashes before a quote are doubled, and the quote gets its own.
                line.push("\\".repeat(slashes + 1));
            }
            slashes = 0;
        }
        line.push(sign.encode_utf8(&mut [0; 4]));
    }
    line.push("\\".repeat(slashes));
    line.push("\"");
}

/// `NAME=value` one after another, sorted by name, with an empty one at the end.
pub(crate) fn variables<'a>(list: impl Iterator<Item = (&'a OsStr, &'a OsStr)>) -> Wiped<u16> {
    // Windows does not tell capital from small letters in names.
    let mut list: Vec<_> = list.map(|(n, v)| (n.to_string_lossy().to_uppercase(), n, v)).collect();
    list.sort_unstable();
    list.dedup_by(|b, a| a.0 == b.0);
    let length: usize = list.iter().map(|(_, n, v)| n.len() + v.len() + 2).sum();
    // Made in one piece: one that grows leaves its earlier pieces in memory.
    let mut block = Wiped(Vec::with_capacity(length + 2));
    for (_, name, value) in list {
        block.0.extend(name.encode_wide());
        block.0.push(b'=' as u16);
        block.0.extend(value.encode_wide());
        block.0.push(0);
    }
    block.0.push(0);
    if block.0.len() == 1 {
        block.0.push(0);
    }
    block
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(arguments: &[&str]) -> String {
        let arguments: Vec<String> = arguments.iter().map(|a| a.to_string()).collect();
        for_program(Path::new(r"C:\a b\x.exe"), &arguments).into_string().unwrap()
    }

    #[test]
    fn arguments_come_back_as_they_were() {
        assert_eq!(line(&["a", "--b=c", ""]), r#""C:\a b\x.exe" a --b=c """#);
        assert_eq!(line(&["два реда", r#"a"b"#]), r#""C:\a b\x.exe" "два реда" "a\"b""#);
        assert_eq!(line(&[r"C:\my dir\", r"C:\d\"]), r#""C:\a b\x.exe" "C:\my dir\\" C:\d\"#);
        assert_eq!(line(&[r#"a\"b"#]), r#""C:\a b\x.exe" "a\\\"b""#);
    }

    #[test]
    fn what_is_not_plain_goes_to_cmd_in_quotes() {
        let arguments = ["run", "--name=Цена 1", "", r"C:\d\", "a;b"].map(String::from);
        let line = for_batch(Path::new(r"C:\W\cmd.exe"), Path::new(r"C:\a b\npm.cmd"), &arguments);
        assert_eq!(
            line.to_str().unwrap(),
            r#""C:\W\cmd.exe" /e:ON /v:OFF /d /s /c ""C:\a b\npm.cmd" run "--name=Цена 1" "" "C:\d\\" "a;b"""#
        );
    }

    #[test]
    fn the_variables_are_sorted_each_once_and_closed_twice() {
        let text = |list: &[(&str, &str)]| {
            let list = list.iter().map(|(n, v)| (OsStr::new(*n), OsStr::new(*v)));
            String::from_utf16(&variables(list).0).unwrap()
        };
        assert_eq!(text(&[("b", "2"), ("A", "1"), ("a", "3")]), "A=1\0b=2\0\0");
        assert_eq!(text(&[]), "\0\0");
    }
}
