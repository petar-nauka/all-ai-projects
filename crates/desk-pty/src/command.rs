//! What is started, checked and put into the form Windows wants.

use crate::error::PtyError;
use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf, Prefix};

const QUOTE: u16 = b'"' as u16;
const BACKSLASH: u16 = b'\\' as u16;

/// The size of the terminal, in characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub columns: u16,
    pub rows: u16,
}

impl Size {
    pub(crate) fn check(self) -> Result<Self, PtyError> {
        let fits = |n: u16| (1..=i16::MAX as u16).contains(&n);
        if fits(self.columns) && fits(self.rows) {
            Ok(self)
        } else {
            Err(PtyError::BadSize)
        }
    }
}

/// Everything the program gets. Not `Debug` on purpose: the variables may hold a key, and
/// a log must not.
#[derive(Clone)]
pub struct Start {
    /// The full path of an `.exe`. It is never looked for in PATH.
    pub program: PathBuf,
    /// The arguments one by one, without the program itself.
    pub arguments: Vec<OsString>,
    pub folder: PathBuf,
    /// The complete list. The program sees these and no others.
    pub variables: Vec<(OsString, OsString)>,
    pub size: Size,
}

impl Start {
    pub(crate) fn check(&self) -> Result<(), PtyError> {
        self.size.check()?;
        for path in [&self.program, &self.folder] {
            if !is_full(path) {
                return Err(PtyError::NotAFullPath(path.clone()));
            }
        }
        if !self.program.is_file() {
            return Err(PtyError::ProgramMissing(self.program.clone()));
        }
        let exe = self.program.extension();
        if !exe.is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
            return Err(PtyError::NotAnExe(self.program.clone()));
        }
        if !self.folder.is_dir() {
            return Err(PtyError::FolderMissing(self.folder.clone()));
        }
        Ok(())
    }

    /// Windows takes one text and the program splits it again. This writes the list so
    /// that the usual rules of splitting give the same list back.
    pub(crate) fn command_line(&self) -> Result<Vec<u16>, PtyError> {
        let mut line = vec![QUOTE];
        line.extend(self.program.as_os_str().encode_wide());
        line.push(QUOTE);
        for argument in &self.arguments {
            line.push(b' ' as u16);
            append_quoted(argument, &mut line);
        }
        if line.contains(&0) {
            return Err(PtyError::BadArgument);
        }
        line.push(0);
        Ok(line)
    }

    /// `NAME=value` one after another, sorted by name, with an empty one at the end.
    pub(crate) fn environment_block(&self) -> Result<Vec<u16>, PtyError> {
        let mut seen = HashSet::new();
        let mut list = Vec::new();
        for (name, value) in &self.variables {
            let bad = || PtyError::BadVariable(name.to_string_lossy().into_owned());
            let wide: Vec<u16> = name.encode_wide().collect();
            let value: Vec<u16> = value.encode_wide().collect();
            let wrong = wide.is_empty() || wide.contains(&(b'=' as u16));
            if wrong || wide.contains(&0) || value.contains(&0) {
                return Err(bad());
            }
            // Windows does not tell upper from lower case in names.
            let key = name.to_string_lossy().to_uppercase();
            if !seen.insert(key.clone()) {
                return Err(bad());
            }
            list.push((key, wide, value));
        }
        list.sort();
        let mut block = Vec::new();
        for (_, name, value) in list {
            block.extend(name);
            block.push(b'=' as u16);
            block.extend(value);
            block.push(0);
        }
        if block.is_empty() {
            block.push(0);
        }
        block.push(0);
        Ok(block)
    }
}

/// `C:\...` or `\\server\share\...`. The `\\?\` form is refused: many programs do not
/// understand it as their working folder.
fn is_full(path: &Path) -> bool {
    let plain = match path.components().next() {
        Some(Component::Prefix(p)) => matches!(p.kind(), Prefix::Disk(_) | Prefix::UNC(..)),
        _ => false,
    };
    plain && path.is_absolute() && !path.as_os_str().encode_wide().any(|c| c == 0)
}

fn append_quoted(argument: &OsStr, line: &mut Vec<u16>) {
    let text: Vec<u16> = argument.encode_wide().collect();
    let special = |c: &u16| [QUOTE, b' ' as u16, b'\t' as u16, b'\n' as u16, 0x0b].contains(c);
    if !text.is_empty() && !text.iter().any(special) {
        line.extend(text);
        return;
    }
    line.push(QUOTE);
    let mut slashes = 0;
    for c in text {
        if c == BACKSLASH {
            slashes += 1;
        } else {
            if c == QUOTE {
                // Backslashes before a quote are doubled, and the quote gets its own.
                line.extend(std::iter::repeat_n(BACKSLASH, slashes + 1));
            }
            slashes = 0;
        }
        line.push(c);
    }
    line.extend(std::iter::repeat_n(BACKSLASH, slashes));
    line.push(QUOTE);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start(arguments: &[&str], variables: &[(&str, &str)]) -> Start {
        Start {
            program: r"C:\a b\x.exe".into(),
            arguments: arguments.iter().map(OsString::from).collect(),
            folder: r"C:\".into(),
            variables: variables
                .iter()
                .map(|(n, v)| (n.into(), v.into()))
                .collect(),
            size: Size {
                columns: 80,
                rows: 25,
            },
        }
    }

    fn line(arguments: &[&str]) -> String {
        let line = start(arguments, &[]).command_line().unwrap();
        String::from_utf16(line.strip_suffix(&[0]).unwrap()).unwrap()
    }

    #[test]
    fn arguments_are_quoted_only_where_needed() {
        assert_eq!(line(&["a", "--b=c"]), r#""C:\a b\x.exe" a --b=c"#);
        assert_eq!(line(&["два реда", ""]), r#""C:\a b\x.exe" "два реда" """#);
    }

    #[test]
    fn quotes_and_backslashes_survive() {
        assert_eq!(line(&[r#"a"b"#]), r#""C:\a b\x.exe" "a\"b""#);
        assert_eq!(line(&[r"C:\my dir\"]), r#""C:\a b\x.exe" "C:\my dir\\""#);
        assert_eq!(line(&[r#"a\"b"#]), r#""C:\a b\x.exe" "a\\\"b""#);
        assert_eq!(line(&[r"C:\dir\"]), r#""C:\a b\x.exe" C:\dir\"#);
    }

    #[test]
    fn a_zero_in_an_argument_is_refused() {
        let made = start(&["a\0b"], &[]).command_line();
        assert_eq!(made, Err(PtyError::BadArgument));
    }

    #[test]
    fn the_block_is_sorted_and_closed_twice() {
        let block = start(&[], &[("b", "2"), ("A", "1")]).environment_block();
        assert_eq!(String::from_utf16(&block.unwrap()).unwrap(), "A=1\0b=2\0\0");
        assert_eq!(start(&[], &[]).environment_block().unwrap(), [0, 0]);
    }

    #[test]
    fn bad_variables_are_refused_by_name_without_the_value() {
        for list in [
            &[("", "secret")][..],
            &[("A=B", "secret")],
            &[("A\0", "secret")],
            &[("A", "sec\0ret")],
            &[("Path", "secret"), ("PATH", "secret")],
        ] {
            let error = start(&[], list).environment_block().unwrap_err();
            assert!(matches!(error, PtyError::BadVariable(_)));
            assert!(!format!("{error:?} {error}").contains("sec"));
        }
    }

    #[test]
    fn only_full_plain_paths_are_taken() {
        assert!(is_full(Path::new(r"C:\Проба 1")));
        assert!(is_full(Path::new(r"\\server\share\x")));
        for bad in [
            "x.exe",
            r"C:x.exe",
            r"\x.exe",
            r"\\?\C:\x.exe",
            "",
            "C:\\a\0b",
        ] {
            assert!(!is_full(Path::new(bad)), "{bad:?}");
        }
    }
}
