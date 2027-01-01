//! What the tasks for a helper cost, a second time beside the file `helper-uses.jsonl`: a session can
//! delete the file, and so it is seen that it shows less. `crates/desk-helper` compares the two.
//! And what he has chosen for the helpers, here alone: `panels/secret-use/bridge` knows what is in it.

use crate::error::DeskError;
use crate::projects::Projects;
use rusqlite::{OptionalExtension, params};

/// The number of the task, its hour in milliseconds and its cost in billionths of a dollar.
pub type HelperCost = (u64, u64, u64);

/// The database has no larger number.
fn whole(number: u64) -> i64 {
    i64::try_from(number).unwrap_or(i64::MAX)
}

impl Projects {
    pub fn helper_costs(&self) -> Result<Vec<HelperCost>, DeskError> {
        let mut all = self
            .db
            .prepare("SELECT number, at, cost FROM helper_costs ORDER BY number")?;
        let known = |row: &rusqlite::Row<'_>| -> rusqlite::Result<HelperCost> {
            let [number, at, cost] = [row.get(0)?, row.get(1)?, row.get(2)?].map(i64::unsigned_abs);
            Ok((number, at, cost))
        };
        Ok(all.query_map([], known)?.collect::<Result<_, _>>()?)
    }

    /// In place of the one with the same number.
    pub fn keep_helper_cost(&self, (number, at, cost): HelperCost) -> Result<(), DeskError> {
        self.db.execute(
            "INSERT OR REPLACE INTO helper_costs (number, at, cost) VALUES (?1, ?2, ?3)",
            params![whole(number), whole(at), whole(cost)],
        )?;
        Ok(())
    }

    /// All that are not later than this.
    pub fn forget_helper_costs(&self, until: u64) -> Result<(), DeskError> {
        self.db
            .execute("DELETE FROM helper_costs WHERE at <= ?1", [whole(until)])?;
        Ok(())
    }

    pub fn helper_choices(&self) -> Result<Option<String>, DeskError> {
        let read = "SELECT choices FROM helper_choices";
        Ok(self.db.query_row(read, [], |row| row.get(0)).optional()?)
    }

    pub fn keep_helper_choices(&self, choices: &str) -> Result<(), DeskError> {
        self.db.execute(
            "INSERT OR REPLACE INTO helper_choices (one, choices) VALUES (1, ?1)",
            [choices],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_choices_are_kept_as_one_text() {
        let folder = tempfile::tempdir().unwrap();
        let projects = Projects::open(folder.path()).unwrap();
        assert_eq!(projects.helper_choices().unwrap(), None);
        for choices in ["{}", "{\"day\":1}"] {
            projects.keep_helper_choices(choices).unwrap();
        }
        drop(projects);
        let projects = Projects::open(folder.path()).unwrap();
        assert_eq!(
            projects.helper_choices().unwrap().as_deref(),
            Some("{\"day\":1}")
        );
    }

    #[test]
    fn a_cost_is_kept_changed_and_forgotten() {
        let folder = tempfile::tempdir().unwrap();
        let projects = Projects::open(folder.path()).unwrap();
        projects.keep_helper_cost((7, 1_000, 60)).unwrap();
        projects.keep_helper_cost((8, 2_000, u64::MAX)).unwrap();
        projects.keep_helper_cost((7, 1_500, 10)).unwrap();
        drop(projects);
        let projects = Projects::open(folder.path()).unwrap();
        let largest = i64::MAX as u64;
        assert_eq!(
            projects.helper_costs().unwrap(),
            [(7, 1_500, 10), (8, 2_000, largest)]
        );
        projects.forget_helper_costs(1_500).unwrap();
        assert_eq!(projects.helper_costs().unwrap(), [(8, 2_000, largest)]);
        projects.forget_helper_costs(u64::MAX).unwrap();
        assert_eq!(projects.helper_costs().unwrap(), []);
    }
}
