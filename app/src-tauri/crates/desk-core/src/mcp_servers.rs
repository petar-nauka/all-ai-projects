//! The MCP servers that he has added, each as one text with what his "yes" has left.
//! `panels/secret-use/bridge` knows what is in them.

use crate::error::DeskError;
use crate::projects::Projects;
use rusqlite::params;

/// Its number, its text and the mark.
pub type McpServerKept = (i64, String, Vec<u8>);

impl Projects {
    /// In the order in which they were added.
    pub fn mcp_servers(&self) -> Result<Vec<McpServerKept>, DeskError> {
        let mut all = self
            .db
            .prepare("SELECT number, server, mark FROM mcp_servers ORDER BY number")?;
        let known = |row: &rusqlite::Row<'_>| Ok((row.get(0)?, row.get(1)?, row.get(2)?));
        Ok(all.query_map([], known)?.collect::<Result<_, _>>()?)
    }

    /// A number that none has had, those removed neither: a mark is for one number.
    pub fn next_mcp_server(&self) -> Result<i64, DeskError> {
        let step = self.db.unchecked_transaction()?;
        step.execute(
            "INSERT INTO mcp_servers (server, mark) VALUES ('', x'')",
            [],
        )?;
        let number = step.last_insert_rowid();
        step.execute("DELETE FROM mcp_servers WHERE number = ?1", [number])?;
        step.commit()?;
        Ok(number)
    }

    /// In place of the one with the same number.
    pub fn put_mcp_server(&self, (number, server, mark): &McpServerKept) -> Result<(), DeskError> {
        self.db.execute(
            "INSERT OR REPLACE INTO mcp_servers (number, server, mark) VALUES (?1, ?2, ?3)",
            params![number, server, mark],
        )?;
        Ok(())
    }

    pub fn remove_mcp_server(&self, number: i64) -> Result<(), DeskError> {
        self.db
            .execute("DELETE FROM mcp_servers WHERE number = ?1", [number])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_is_kept_changed_and_removed_and_its_number_is_not_given_again() {
        let folder = tempfile::tempdir().unwrap();
        let projects = Projects::open(folder.path()).unwrap();
        let [one, two] = [(); 2].map(|()| projects.next_mcp_server().unwrap());
        assert!(two > one);
        assert_eq!(projects.mcp_servers().unwrap(), []);
        for (number, server, mark) in [(two, "b", 2), (one, "a", 1), (two, "c", 3)] {
            let kept = (number, server.into(), vec![mark, 0]);
            projects.put_mcp_server(&kept).unwrap();
        }
        drop(projects);
        let projects = Projects::open(folder.path()).unwrap();
        let first = (one, String::from("a"), vec![1, 0]);
        let second = (two, String::from("c"), vec![3, 0]);
        assert_eq!(projects.mcp_servers().unwrap(), [first.clone(), second]);
        projects.remove_mcp_server(two).unwrap();
        assert_eq!(projects.mcp_servers().unwrap(), [first]);
        drop(projects);
        let projects = Projects::open(folder.path()).unwrap();
        assert!(projects.next_mcp_server().unwrap() > two);
    }
}
