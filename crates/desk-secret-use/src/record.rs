//! `secret-uses.jsonl`: which session used which secret, when and with which command. Never a value
//! and never what a command printed.
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

const FILE: &str = "secret-uses.jsonl";
/// The one before. An older one goes.
const EARLIER: &str = "secret-uses.earlier.jsonl";
const LARGEST: u64 = 1024 * 1024;

/// One line. A use has one before the command starts and one at its end; a "no" has one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Written {
    /// In milliseconds since 1970.
    pub at: u64,
    /// The same in both lines of a use.
    pub number: u64,
    pub session: String,
    pub session_name: String,
    pub project: i64,
    pub project_name: String,
    pub secrets: Vec<Wanted>,
    /// The program and its arguments. Empty in the line of the end.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub command: Vec<String>,
    pub what: What,
}

/// One secret, and the variable in which the command gets it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Wanted {
    pub number: i64,
    pub name: String,
    pub variable: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    Started(Allowed),
    /// After so many seconds.
    Ended {
        how: How,
        seconds: u64,
    },
    SaidNo,
    NobodyAnswered,
    /// He was asked, and it did not come to a start. Why, in Bulgarian, as the end of a sentence:
    /// „check.mjs се промени, докато четеше“. When Windows did not start it, after a `Started`.
    NotStarted(String),
}

/// Which "yes" a command runs with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Allowed {
    /// „Само този път“
    Once,
    /// „До края на сесията“, given now.
    UntilTheEnd,
    /// The same, given for an earlier command. Nobody was asked.
    Earlier,
    /// An MCP server of his list, which he has seen and said yes to.
    Server,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum How {
    /// By itself, with this code.
    Exit(i32),
    StoppedByUser,
    SessionOver,
    /// The session stopped `desk-secret`.
    AskerGone,
    WindowClosed,
    /// An MCP server that he has removed or changed, or whose key is gone or another one.
    ServerChanged,
}

pub(crate) struct Record {
    folder: PathBuf,
    alone: Mutex<()>,
}

impl Record {
    pub fn at(folder: PathBuf) -> Self {
        Self { folder, alone: Mutex::new(()) }
    }

    /// When this comes back with no error, the line is on the disk.
    pub fn write(&self, line: &Written) -> io::Result<()> {
        let _alone = self.alone.lock().unwrap_or_else(PoisonError::into_inner);
        let mut text = serde_json::to_vec(line)?;
        text.push(b'\n');
        fs::create_dir_all(&self.folder)?;
        let path = self.folder.join(FILE);
        if fs::metadata(&path).is_ok_and(|about| about.len() + text.len() as u64 > LARGEST) {
            fs::rename(&path, self.folder.join(EARLIER))?;
        }
        let mut file = OpenOptions::new().read(true).append(true).create(true).open(&path)?;
        if !ends_a_line(&mut file)? {
            // The power went in the middle of the last one.
            text.insert(0, b'\n');
        }
        file.write_all(&text)?;
        file.sync_data()
    }
}

fn ends_a_line(file: &mut File) -> io::Result<bool> {
    if file.metadata()?.len() == 0 {
        return Ok(true);
    }
    file.seek(SeekFrom::End(-1))?;
    let mut last = [0];
    file.read_exact(&mut last)?;
    Ok(last == *b"\n")
}

/// What is written down in a folder, the oldest first. A line that cannot be read is left out.
pub fn past_uses(folder: &Path) -> io::Result<Vec<Written>> {
    let mut all = Vec::new();
    for name in [EARLIER, FILE] {
        match File::open(folder.join(name)) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
            Ok(file) => {
                for line in BufReader::new(file).split(b'\n') {
                    all.extend(serde_json::from_slice(&line?).ok());
                }
            }
        }
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(number: u64, command: &str) -> Written {
        Written {
            at: 1,
            number,
            session: "s1".into(),
            session_name: "Каталог".into(),
            project: 1,
            project_name: "Магазин".into(),
            secrets: vec![Wanted { number: 3, name: "Ключ".into(), variable: "K".into() }],
            command: vec![command.into()],
            what: What::Started(Allowed::Once),
        }
    }

    #[test]
    fn lines_come_back_in_their_order_and_a_broken_one_is_left_out() {
        let folder = tempfile::tempdir().unwrap();
        let record = Record::at(folder.path().join("new"));
        let path = folder.path().join("new").join(FILE);
        assert_eq!(past_uses(folder.path()).unwrap(), []);
        record.write(&line(1, "a\nb")).unwrap();
        File::options().append(true).open(&path).unwrap().write_all(b"{\"at\":5,\"nu").unwrap();
        let end = Written {
            command: vec![],
            what: What::Ended { how: How::Exit(-1), seconds: 2 },
            ..line(1, "")
        };
        record.write(&end).unwrap();
        assert_eq!(past_uses(path.parent().unwrap()).unwrap(), [line(1, "a\nb"), end]);
    }

    #[test]
    fn it_does_not_grow_without_an_end() {
        let folder = tempfile::tempdir().unwrap();
        let record = Record::at(folder.path().into());
        let long = "x".repeat(200_000);
        for number in 0..14 {
            record.write(&line(number, &long)).unwrap();
        }
        let left: Vec<u64> = past_uses(folder.path()).unwrap().iter().map(|l| l.number).collect();
        assert_eq!(left, (5..14).collect::<Vec<_>>());
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 2);
    }

    #[test]
    fn a_folder_that_cannot_be_written_is_an_error() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("file"), "").unwrap();
        assert!(Record::at(folder.path().join("file")).write(&line(1, "a")).is_err());
    }
}
