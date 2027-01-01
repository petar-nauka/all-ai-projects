//! „Край на деня“: when each session worked last, when it was asked to write down where it is, and
//! which files were seen of it. One row for a session; it goes with its session. Of a conversation
//! nothing is here but the names of these files.

use crate::error::DeskError;
use crate::projects::Projects;
use rusqlite::params;
use serde::{Deserialize, Serialize};

/// All hours in milliseconds.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    pub session: i64,
    /// The last turn: when it began, and when the last one that ended did.
    pub began: Option<i64>,
    pub worked: Option<i64>,
    /// The last asking, with the name of the message in a conversation.
    pub asked: Option<i64>,
    pub mark: Option<String>,
    /// When its turn was over, and how. Neither, while that was not heard.
    pub over: Option<i64>,
    pub became: Option<Became>,
    /// The last record that was seen. A later asking that brought none leaves it.
    pub found: Option<i64>,
    pub files: Vec<RecordFile>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Became {
    Done,
    Stopped,
    Failed,
    Ended,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordFile {
    /// Inside the folder of the project, with `/`; else the whole path.
    pub path: String,
    pub inside: bool,
}

fn word(became: Became) -> &'static str {
    match became {
        Became::Done => "done",
        Became::Stopped => "stopped",
        Became::Failed => "failed",
        Became::Ended => "ended",
    }
}

fn read(word: &str) -> Option<Became> {
    use Became::*;
    [Done, Stopped, Failed, Ended]
        .into_iter()
        .find(|one| self::word(*one) == word)
}

impl Projects {
    pub fn records(&self) -> Result<Vec<Record>, DeskError> {
        let mut all = self.db.prepare(
            "SELECT session_id, began_at, worked_at, asked_at, mark, over_at, became, found_at, files
             FROM records ORDER BY session_id",
        )?;
        let known = |row: &rusqlite::Row<'_>| {
            let became: Option<String> = row.get(6)?;
            let files: String = row.get(8)?;
            Ok(Record {
                session: row.get(0)?,
                began: row.get(1)?,
                worked: row.get(2)?,
                asked: row.get(3)?,
                mark: row.get(4)?,
                over: row.get(5)?,
                became: became.as_deref().and_then(read),
                found: row.get(7)?,
                files: serde_json::from_str(&files).unwrap_or_default(),
            })
        };
        Ok(all.query_map([], known)?.collect::<Result<_, _>>()?)
    }

    /// A turn began, or ended. Of a session that is gone nothing is written.
    pub fn record_turn(&self, session: i64, at: i64, ended: bool) -> Result<(), DeskError> {
        let hour = if ended { "worked_at" } else { "began_at" };
        self.write_record(session, &format!("{hour} = ?2"), &[&at])
    }

    /// It was asked to write down where it is.
    pub fn record_asked(&self, session: i64, at: i64, mark: Option<&str>) -> Result<(), DeskError> {
        let set = "asked_at = ?2, mark = ?3, over_at = NULL, became = NULL";
        self.write_record(session, set, &[&at, &mark])
    }

    /// The turn of the last asking is over. Without a file the record from before stays.
    pub fn record_over(
        &self,
        session: i64,
        at: i64,
        became: Became,
        files: &[RecordFile],
    ) -> Result<(), DeskError> {
        self.write_record(session, "over_at = ?2, became = ?3", &[&at, &word(became)])?;
        if files.is_empty() {
            return Ok(());
        }
        let files = serde_json::to_string(files).unwrap_or_else(|_| "[]".into());
        self.write_record(session, "found_at = ?2, files = ?3", &[&at, &files])
    }

    fn write_record(
        &self,
        session: i64,
        set: &str,
        values: &[&dyn rusqlite::ToSql],
    ) -> Result<(), DeskError> {
        self.db.execute(
            "INSERT OR IGNORE INTO records (session_id) SELECT id FROM sessions WHERE id = ?1",
            params![session],
        )?;
        let all: Vec<_> = std::iter::once(&session as &dyn rusqlite::ToSql)
            .chain(values.iter().copied())
            .collect();
        let change = format!("UPDATE records SET {set} WHERE session_id = ?1");
        self.db.execute(&change, &*all)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(place: &tempfile::TempDir) -> Projects {
        Projects::open(&place.path().join("data")).unwrap()
    }

    fn file(path: &str) -> RecordFile {
        RecordFile {
            path: path.into(),
            inside: true,
        }
    }

    #[test]
    fn a_record_stays_until_another_one_is_seen_and_goes_with_its_session() {
        let place = tempfile::tempdir().unwrap();
        for folder in ["data", "п"] {
            std::fs::create_dir(place.path().join(folder)).unwrap();
        }
        let p = open(&place);
        let project = p.add(&place.path().join("п")).unwrap();
        p.db.execute_batch(&format!(
            "INSERT INTO sessions (project_id, program, profile, folder, name, used_at)
             VALUES ({project}, 'Codex', 'codex-work', 'x', '1', 1), ({project}, 'Codex', 'codex-work', 'x', '2', 1);"
        ))
        .unwrap();
        assert_eq!(p.records().unwrap(), []);
        p.record_turn(1, 10, false).unwrap();
        p.record_turn(1, 20, true).unwrap();
        p.record_asked(1, 30, Some("day-30")).unwrap();
        let mut one = Record {
            session: 1,
            began: Some(10),
            worked: Some(20),
            asked: Some(30),
            mark: Some("day-30".into()),
            ..Record::default()
        };
        assert_eq!(p.records().unwrap(), [one.clone()]);
        p.record_over(1, 40, Became::Done, &[file("а/NOW.md"), file("б.md")])
            .unwrap();
        (one.over, one.became, one.found) = (Some(40), Some(Became::Done), Some(40));
        one.files = vec![file("а/NOW.md"), file("б.md")];
        drop(p);
        let p = open(&place);
        assert_eq!(p.records().unwrap(), [one.clone()]);

        p.record_asked(1, 50, None).unwrap();
        p.record_over(1, 60, Became::Failed, &[]).unwrap();
        (one.asked, one.mark, one.over) = (Some(50), None, Some(60));
        one.became = Some(Became::Failed);
        assert_eq!(p.records().unwrap(), [one], "the one of 40 is still there");

        // Nobody has this session.
        p.record_turn(77, 1, true).unwrap();
        p.record_turn(2, 1, true).unwrap();
        assert_eq!(p.records().unwrap().len(), 2);
        p.remove_session(1).unwrap();
        assert_eq!(p.records().unwrap().len(), 1);
    }
}
