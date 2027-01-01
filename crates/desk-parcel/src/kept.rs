//! Where the data folder keeps what the sessions of a project showed, and what the same things
//! are called in the file. Here a name holds the number of a session, and there its mark.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

const TALKS: [&str; 2] = ["codex", "claude"];
/// The text, the line that was not sent and the message that waits.
const TALK_ENDS: [&str; 3] = ["kept", "line", "queue"];
const PICTURES: [&str; 4] = ["png", "jpg", "gif", "webp"];

/// The folders of one project in the data folder.
pub struct Kept {
    pub terminals: PathBuf,
    pub talks: PathBuf,
    pub pictures: PathBuf,
    pub drafts: PathBuf,
    project: i64,
}

impl Kept {
    pub fn of(data: &Path, project: i64) -> Self {
        let own = |folder: &str| data.join(folder).join(format!("project-{project}"));
        Self {
            terminals: own("kept/terminals"),
            talks: own("kept/conversations"),
            pictures: own("pictures"),
            drafts: own("drafts"),
            project,
        }
    }

    /// Every text that a session may have, and what it is called after the mark of the session.
    fn texts_of(&self, session: i64) -> Vec<(PathBuf, Text)> {
        let terminal = self.terminals.join(format!("terminal-session-{session}.kept"));
        let mut all = vec![(terminal, Text::Terminal)];
        for talk in TALKS {
            for end in TALK_ENDS {
                let name = format!("{talk}-session-{session}.{end}");
                all.push((self.talks.join(name), Text::Talk(talk, end)));
            }
        }
        all
    }

    /// Those that are there.
    pub fn texts(&self, session: i64) -> Vec<(PathBuf, Text)> {
        self.texts_of(session).into_iter().filter(|(path, _)| path.is_file()).collect()
    }

    pub fn text(&self, session: i64, text: Text) -> PathBuf {
        let mut all = self.texts_of(session).into_iter();
        all.find(|(_, t)| *t == text).map(|(path, _)| path).unwrap_or_default()
    }

    /// The text of a plain terminal, by its number in the project.
    pub fn plain(&self, number: u32) -> PathBuf {
        self.terminals.join(format!("terminal-terminal-{}-{number}.kept", self.project))
    }

    /// The pictures of a session: where each is, and its name without that of the session.
    pub fn pictures_of(&self, session: i64) -> io::Result<Vec<(PathBuf, String)>> {
        let begin = format!("picture-session-{session}.");
        let mut all: Vec<_> = files(&self.pictures)?
            .into_iter()
            .filter_map(|path| {
                let name = path.file_name()?.to_str()?.strip_prefix(&begin)?.to_string();
                is_picture(&name).then_some((path, name))
            })
            .collect();
        all.sort();
        Ok(all)
    }

    pub fn picture(&self, session: i64, name: &str) -> PathBuf {
        self.pictures.join(format!("picture-session-{session}.{name}"))
    }

    /// The drafts, by the names of their files.
    pub fn drafts(&self) -> io::Result<Vec<(PathBuf, String)>> {
        let named = |path: PathBuf| {
            let name = path.file_name()?.to_str().filter(|name| is_draft(name))?.to_string();
            Some((path, name))
        };
        let mut all: Vec<_> = files(&self.drafts)?.into_iter().filter_map(named).collect();
        all.sort();
        Ok(all)
    }
}

/// The files that lie directly in a folder. None when it is not there.
fn files(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(folder) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]),
        entries => entries?,
    };
    let mut all = vec![];
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            all.push(entry.path());
        }
    }
    Ok(all)
}

fn is_picture(name: &str) -> bool {
    name.split_once('.').is_some_and(|(number, kind)| {
        !number.is_empty()
            && number.len() <= 20
            && number.bytes().all(|b| b.is_ascii_digit())
            && PICTURES.contains(&kind)
    })
}

fn is_draft(name: &str) -> bool {
    name.strip_suffix(".draft").is_some_and(is_mark)
}

/// 32 signs, as this library and the drafts make them. So it is good for the name of a file.
pub fn is_mark(mark: &str) -> bool {
    mark.len() == 32 && mark.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Text {
    Terminal,
    Talk(&'static str, &'static str),
}

/// A part of the file that holds something of the data folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Thing<'a> {
    Text(&'a str, Text),
    Plain(u32),
    Picture(&'a str, &'a str),
    Draft(&'a str),
    /// The record of Claude Code of a session, by the mark of the session: see records.rs.
    Record(&'a str),
}

impl Thing<'_> {
    pub fn part(&self) -> String {
        match self {
            Self::Text(mark, Text::Terminal) => format!("kept/terminals/session-{mark}.kept"),
            Self::Text(mark, Text::Talk(talk, end)) => {
                format!("kept/conversations/{talk}-{mark}.{end}")
            }
            Self::Plain(number) => format!("kept/terminals/plain-{number}.kept"),
            Self::Picture(mark, name) => format!("pictures/{mark}/{name}"),
            Self::Draft(name) => format!("drafts/{name}"),
            Self::Record(mark) => format!("records/{mark}.jsonl"),
        }
    }
}

/// Reads such a name. Nothing when this library would not write it so.
pub fn thing(part: &str) -> Option<Thing<'_>> {
    let (area, name) = part.split_once('/')?;
    let thing = match area {
        "records" => {
            let mark = name.strip_suffix(".jsonl").filter(|mark| is_mark(mark))?;
            Thing::Record(mark)
        }
        "drafts" => is_draft(name).then_some(Thing::Draft(name))?,
        "pictures" => {
            let (mark, name) = name.split_once('/')?;
            (is_mark(mark) && is_picture(name)).then_some(Thing::Picture(mark, name))?
        }
        "kept" => {
            let (stem, end) = name.split_once('/')?.1.split_once('.')?;
            let (what, which) = stem.split_once('-')?;
            match what {
                "plain" => Thing::Plain(which.parse().ok()?),
                "session" => Thing::Text(which, Text::Terminal),
                _ => {
                    let talk = TALKS.into_iter().find(|talk| *talk == what)?;
                    Thing::Text(which, Text::Talk(talk, TALK_ENDS.into_iter().find(|e| *e == end)?))
                }
            }
        }
        _ => return None,
    };
    let marked = !matches!(&thing, Thing::Text(mark, _) if !is_mark(mark));
    // Only the one way of writing it.
    (marked && thing.part() == part).then_some(thing)
}
