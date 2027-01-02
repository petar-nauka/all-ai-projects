//! What is written down of a copy: one file beside its folder.

use crate::Copies;
use crate::gather::{Asked, Laid};
use crate::start::Earlier;
use desk_parcel::disk;
use desk_parcel::names::plain;
use desk_versions::{Refused, State};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::time::SystemTime;

const FORM: u32 = 1;
const END: &str = "json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Stage {
    /// It is being made. After a sudden end all of it is removed.
    Making,
    Ready,
    /// It is being removed: what was to be kept is kept.
    Going,
    /// The folder is gone, and something that was not taken is left.
    Gone,
    /// Its project was removed from the program: nothing of it is kept, and what does not go now goes later.
    Dropped,
}

/// A file that he ticked, as it came. Its contents are not written down, and no sum of them: it can hold keys.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Brought {
    pub path: String,
    pub len: u64,
    pub at: Option<SystemTime>,
}

/// What is left of a removed copy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rest {
    pub version: u64,
    /// The copy as it was at the end.
    pub copy: State,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    pub form: u32,
    pub number: u64,
    pub project: i64,
    pub name: String,
    /// The name of its folder in `copies`.
    pub folder: String,
    pub is: Stage,
    pub git: bool,
    /// The version from which it was filled.
    pub first: Option<u64>,
    /// What the copy and the project have in common. It moves with each taking.
    pub start: State,
    /// What he ticked and came beside that.
    pub brought: Vec<Brought>,
    /// What it was before, by the folded path.
    pub earlier: Earlier,
    /// The project goes back to a version, or went since the last look.
    pub returned: bool,
    /// The versions of takings that have ended.
    pub spent: Vec<u64>,
    /// Files of the project that lie in the copy, for the session to bring together with its own.
    pub laid: Vec<Laid>,
    /// What he asked it to bring together.
    pub asked: Vec<Asked>,
    pub rest: Option<Rest>,
}

/// The name of a number, short and in small letters and digits.
pub fn named(mut number: u64) -> String {
    let mut all = vec![];
    loop {
        all.push(char::from_digit((number % 36) as u32, 36).unwrap_or('0'));
        number /= 36;
        if number == 0 {
            break;
        }
    }
    all.into_iter().rev().collect()
}

impl Copies {
    fn file(&self, name: &str) -> PathBuf {
        self.folder.join(format!("{name}.{END}"))
    }

    /// The names of all.
    pub(crate) fn records(&self) -> Result<Vec<String>, Refused> {
        let all = match fs::read_dir(&self.folder) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]),
            all => all?,
        };
        let mut names = vec![];
        for entry in all {
            let (entry, end) = (entry?, format!(".{END}"));
            let name = entry.file_name().to_string_lossy().into_owned();
            if let Some(name) = name.strip_suffix(&end)
                && entry.file_type()?.is_file()
            {
                names.push(name.to_owned());
            }
        }
        names.sort();
        Ok(names)
    }

    /// `NoFolder`: there is no such copy.
    pub(crate) fn read(&self, name: &str) -> Result<Record, Refused> {
        let text = match fs::read(self.file(name)) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Err(Refused::NoFolder),
            text => text?,
        };
        #[derive(Deserialize)]
        struct Form {
            form: u32,
        }
        let form: Form = serde_json::from_slice(&text).map_err(|_| Refused::Damaged)?;
        if form.form > FORM {
            return Err(Refused::Newer);
        }
        let one: Record = serde_json::from_slice(&text).map_err(|_| Refused::Damaged)?;
        // The folder is removed by this name.
        let folder = one.folder.strip_prefix(name).and_then(|rest| rest.strip_prefix('-'));
        let good = named(one.number) == name && folder.is_some_and(|rest| rest == short(rest));
        // A laid file is removed by its path.
        let within = one.laid.iter().map(|laid| &laid.path);
        let within =
            within.chain(one.asked.iter().map(|asked| &asked.beside)).all(|path| plain(path));
        if good && within { Ok(one) } else { Err(Refused::Damaged) }
    }

    pub(crate) fn write(&self, one: &Record) -> Result<(), Refused> {
        let one = Record { form: FORM, ..one.clone() };
        let text = serde_json::to_vec(&one).map_err(io::Error::from)?;
        Ok(disk::put(&self.file(&named(one.number)), &text)?)
    }

    pub(crate) fn forget_record(&self, one: &Record) -> Result<(), Refused> {
        match fs::remove_file(self.file(&named(one.number))) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }
}

/// Of the name of a project what may stand in the name of a folder. It is short, because whole paths may not
/// be long: no program starts in a folder of more than 258 signs, and Git stops at 260.
pub fn short(name: &str) -> String {
    const LONGEST: usize = 12;
    let good = |c: char| if c.is_alphanumeric() { c } else { '-' };
    let name: String = name.trim().chars().map(good).take(LONGEST).collect();
    let name = name.trim_matches('-');
    if name.is_empty() { "copy".into() } else { name.into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_has_a_short_name() {
        assert_eq!((named(0), named(35), named(36)), ("0".into(), "z".into(), "10".into()));
        assert_eq!(named(1_798_800_000).len(), 6);
    }

    #[test]
    fn a_name_of_a_folder_is_short_and_plain() {
        for (name, is) in [
            ("Сайт", "Сайт"),
            ("0-Examples 26 и още", "0-Examples-2"),
            ("  ..\\..\\а ", "а"),
            ("a/b:c", "a-b-c"),
            ("12345678901 23", "12345678901"),
            ("***", "copy"),
            ("", "copy"),
        ] {
            assert_eq!(short(name), is, "{name}");
            assert_eq!(short(is), is);
        }
    }
}
