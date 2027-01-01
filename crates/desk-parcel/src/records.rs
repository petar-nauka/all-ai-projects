//! The records of Claude Code: of each conversation one file, called by its number, in the folder of
//! its account. Of such a folder nothing is opened but the record with a known number, and nothing is
//! listed but the names of the folders in which Claude Code keeps its records. No link is followed.
//!
//! Where a record lies is written in https://code.claude.com/docs/en/sessions and in
//! https://code.claude.com/docs/en/agent-sdk/sessions, read on 31 December 2026: it may be put into
//! any folder under `projects`, and a number that is there twice is not found.

use crate::form::{Known, Session};
use crate::look::time_of;
use std::fs::{self, File, FileTimes, OpenOptions};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;

/// The folders of the accounts of Claude Code, by the ids of the accounts.
pub type Homes = Vec<(String, PathBuf)>;

/// As [`crate::form::Account::program`] has it. Of no other program is a record taken.
const PROGRAM: &str = "Claude Code";
/// In the folder of an account.
const PROJECTS: &str = "projects";
const END: &str = "jsonl";
/// The longest name that Claude Code gives to the folder of a project.
const LONGEST: usize = 200;

/// The number of the conversation of a session, when Claude Code has a record of it and the number
/// is good for the name of a file.
pub fn number_of<K>(session: &Session<K>) -> Option<&str> {
    let number = session.conversation.as_deref()?;
    (session.account.program == PROGRAM && is_uuid(number)).then_some(number)
}

/// Whether Claude Code would go on with a conversation of its own here.
pub fn has_conversation<K>(session: &Session<K>) -> bool {
    session.account.program == PROGRAM && session.conversation.is_some()
}

fn is_uuid(number: &str) -> bool {
    number.len() == 36
        && number.bytes().enumerate().all(|(at, b)| match at {
            8 | 13 | 18 | 23 => b == b'-',
            // Claude Code writes small letters, and Windows takes large ones for the same.
            _ => matches!(b, b'0'..=b'9' | b'a'..=b'f'),
        })
}

/// The folder of the account of a session.
pub fn home<'a>(homes: &'a Homes, id: Option<&str>) -> Option<&'a Path> {
    homes.iter().find(|(own, _)| Some(&**own) == id).map(|(_, folder)| &**folder)
}

pub fn home_of<'a, K>(homes: &'a Homes, known: &[Known], session: &Session<K>) -> Option<&'a Path> {
    home(homes, known.iter().find(|k| k.is(&session.account)).map(|k| &*k.id))
}

/// Where the record of a conversation in this project belongs.
pub fn place(home: &Path, project: &Path, number: &str) -> PathBuf {
    home.join(PROJECTS).join(name_of(project)).join(format!("{number}.{END}"))
}

/// The name that Claude Code gives to the folder of a project: what is no letter and no digit is a
/// dash. What it does to a letter that is not Latin is not written there, and a longer name gets an
/// end that is not known here. In both cases it finds the record by its number.
fn name_of(project: &Path) -> String {
    let path = project.to_string_lossy();
    let path = path.strip_prefix(r"\\?\").unwrap_or(&path);
    let one = |unit: u16| match char::from_u32(unit.into()) {
        Some(c) if c.is_ascii_alphanumeric() => c,
        _ => '-',
    };
    path.encode_utf16().map(one).take(LONGEST).collect()
}

/// Whether this is a folder and no link to one.
fn is_folder(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|about| about.is_dir())
}

/// Everything under the folder of an account that has the name of this record, whatever it is.
pub fn all(home: &Path, number: &str) -> io::Result<Vec<PathBuf>> {
    let projects = home.join(PROJECTS);
    if !is_folder(home) || !is_folder(&projects) {
        return Ok(vec![]);
    }
    let mut all = vec![];
    for entry in fs::read_dir(&projects)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            let path = entry.path().join(format!("{number}.{END}"));
            match fs::symlink_metadata(&path) {
                Err(e) if e.kind() == ErrorKind::NotFound => {}
                Err(e) => return Err(e),
                Ok(_) => all.push(path),
            }
        }
    }
    Ok(all)
}

/// The one record with this number. Nothing when it is not there, and when there are two and none of
/// them is in the folder of the project: Claude Code would find none either.
pub fn find(home: &Path, project: &Path, number: &str) -> io::Result<Option<PathBuf>> {
    let is_file = |path: &Path| fs::symlink_metadata(path).is_ok_and(|about| about.is_file());
    let own = place(home, project, number);
    if own.ancestors().skip(1).take(3).all(is_folder) && is_file(&own) {
        return Ok(Some(own));
    }
    Ok(match &all(home, number)?[..] {
        [one] if is_file(one) => Some(one.clone()),
        _ => None,
    })
}

/// What has to be made for this file, from the uppermost: nothing when its folder is there. An error
/// when a link or something else stands there.
pub fn missing(path: &Path) -> io::Result<Option<PathBuf>> {
    let folders: Vec<_> = path.ancestors().skip(1).take(3).collect();
    for (at, folder) in folders.iter().rev().enumerate() {
        match fs::symlink_metadata(folder) {
            Ok(about) if about.is_dir() => {}
            // The folder of the account itself is never made.
            Err(e) if e.kind() == ErrorKind::NotFound && at > 0 => {
                return Ok(Some(folder.to_path_buf()));
            }
            _ => return Err(ErrorKind::NotADirectory.into()),
        }
    }
    Ok(None)
}

/// Without this Claude Code would delete an old one soon: it counts the days.
pub fn is_of_now(path: &Path) -> io::Result<()> {
    let file = OpenOptions::new().write(true).open(path)?;
    file.set_times(FileTimes::new().set_modified(SystemTime::now()))
}

/// A record as it stands now, to its last whole line: the session may go on writing below.
pub struct Lines {
    file: File,
    /// When it was written last, in milliseconds since 1970.
    pub time: u64,
    pub len: u64,
    at: u64,
}

impl Lines {
    pub fn open(path: &Path) -> io::Result<Self> {
        let mut file =
            OpenOptions::new().read(true).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT).open(path)?;
        let about = file.metadata()?;
        if !about.is_file() {
            return Err(ErrorKind::InvalidInput.into());
        }
        let len = whole(&mut file, about.len())?;
        file.seek(SeekFrom::Start(0))?;
        Ok(Self { file, time: time_of(&about), len, at: 0 })
    }
}

/// How long it is down to the end of its last whole line. One without a line is taken as it is.
fn whole(file: &mut File, len: u64) -> io::Result<u64> {
    let mut piece = vec![0; 64 * 1024];
    let mut end = len;
    while end > 0 {
        let begin = end.saturating_sub(piece.len() as u64);
        let piece = &mut piece[..(end - begin) as usize];
        file.seek(SeekFrom::Start(begin))?;
        file.read_exact(piece)?;
        if let Some(at) = piece.iter().rposition(|b| *b == b'\n') {
            return Ok(begin + at as u64 + 1);
        }
        end = begin;
    }
    Ok(len)
}

impl Read for Lines {
    fn read(&mut self, to: &mut [u8]) -> io::Result<usize> {
        let most = (self.len - self.at).min(to.len() as u64) as usize;
        let n = self.file.read(&mut to[..most])?;
        self.at += n as u64;
        Ok(n)
    }
}

impl Seek for Lines {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.at = self.file.seek(to)?.min(self.len);
        Ok(self.at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_number_in_its_one_form_becomes_a_name() {
        assert!(is_uuid("0f8b3c1a-1d2e-4a5b-8c7d-9e0f1a2b3c4d"));
        for bad in [
            "",
            "0000-11",
            "0f8b3c1a-1d2e-4a5b-8c7d-9e0f1a2b3c4",
            "0F8B3C1A-1D2E-4A5B-8C7D-9E0F1A2B3C4D",
            "0f8b3c1a-1d2e-4a5b-8c7d-9e0f1a2b3c4d5",
            "0f8b3c1a11d2e-4a5b-8c7d-9e0f1a2b3c4d1",
            r"..\..\.credentials.json-------------",
            "0f8b3c1a-1d2e-4a5b-8c7d-9e0f1a2b3c4г",
        ] {
            assert!(!is_uuid(bad), "{bad}");
        }
    }

    #[test]
    fn the_folder_of_a_project_is_called_as_claude_code_calls_it() {
        let name = |path: &str| name_of(Path::new(path));
        assert_eq!(name(r"C:\Users\me\My proj_2.0"), "C--Users-me-My-proj-2-0");
        assert_eq!(name(r"\\?\C:\Users\me"), "C--Users-me");
        assert_eq!(name(&format!(r"C:\{}", "a".repeat(400))).len(), 200);
    }

    #[test]
    fn a_line_that_is_still_written_is_left() {
        let t = tempfile::tempdir().unwrap();
        let path = t.path().join("а.jsonl");
        let long = "я".repeat(50_000);
        for (text, wanted) in [
            (format!("{{1}}\n{long}\n{{\"half"), format!("{{1}}\n{long}\n")),
            (format!("{{1}}\n{long}{long}"), "{1}\n".into()),
            ("{1}\n".into(), "{1}\n".into()),
            ("{1}".into(), "{1}".into()),
            (String::new(), String::new()),
        ] {
            fs::write(&path, text).unwrap();
            let mut lines = Lines::open(&path).unwrap();
            for _ in 0..2 {
                let mut read = String::new();
                lines.read_to_string(&mut read).unwrap();
                assert!(read == wanted && lines.len == wanted.len() as u64);
                lines.seek(SeekFrom::Start(0)).unwrap();
            }
        }
    }
}
