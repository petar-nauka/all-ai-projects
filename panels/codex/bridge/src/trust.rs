//! What the person has answered about what a project has set for Codex: "yes", it is used, or "no", Codex
//! starts without it. An answer is for one folder, by its real path, and for exactly what stood there: its
//! number is that of [`Seen`](crate::inside::Seen). It lies in one file, that the host names, and without
//! one only in memory. The account is not touched.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

const FIRST: &str = "desk-codex-trusted 1";
/// So many bytes are read at most. A larger file is not one of ours.
const LARGEST: u64 = 1024 * 1024;

/// The folder, the number and the answer.
type Answer = (String, String, bool);

#[derive(Default)]
pub(crate) struct Answers {
    file: Option<PathBuf>,
    /// One reads and writes at a time. What is in it counts only without a file.
    all: Mutex<Vec<Answer>>,
}

impl Answers {
    pub fn at(file: PathBuf) -> Self {
        Self { file: Some(file), all: Mutex::default() }
    }

    /// Nothing when nobody has answered for exactly this, and whether there is an answer for something else
    /// in this folder. What cannot be read is no answer.
    pub fn of(&self, folder: &Path, number: &str) -> (Option<bool>, bool) {
        let all = self.all.lock().unwrap_or_else(PoisonError::into_inner);
        let Ok(real) = real(folder) else { return (None, false) };
        let read = self.file.as_deref().map(read);
        let mut all = read.as_ref().unwrap_or(&all).iter();
        let one = all.find(|(folder, ..)| *folder == real);
        let answer = one.filter(|(_, of, _)| of == number).map(|(.., yes)| *yes);
        (answer, one.is_some() && answer.is_none())
    }

    /// Remembers the answer of the person in the place of the one before it; without one nothing is
    /// remembered of this folder. Only a press of the person leads here.
    pub fn set(&self, folder: &Path, answer: Option<(&str, bool)>) -> io::Result<()> {
        let mut kept = self.all.lock().unwrap_or_else(PoisonError::into_inner);
        let real = real(folder)?;
        let mut all = self.file.as_deref().map_or_else(|| kept.clone(), read);
        all.retain(|(folder, ..)| *folder != real);
        all.extend(answer.map(|(number, yes)| (real, number.into(), yes)));
        if let Some(file) = &self.file {
            write(file, &all)?;
        } else {
            *kept = all;
        }
        Ok(())
    }
}

fn write(file: &Path, all: &[Answer]) -> io::Result<()> {
    let mut text = format!("{FIRST}\n");
    for one in all {
        text += &serde_json::to_string(one)?;
        text.push('\n');
    }
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    let new = file.with_extension("new");
    fs::write(&new, text).and_then(|()| fs::rename(&new, file))
}

/// Nothing when the file is missing, or when one line of it is not as it was written.
fn read(file: &Path) -> Vec<Answer> {
    let small = fs::metadata(file).is_ok_and(|about| about.len() <= LARGEST);
    let Some(text) = small.then(|| fs::read_to_string(file).ok()).flatten() else {
        return vec![];
    };
    let Some(lines) = text.strip_prefix(FIRST).and_then(|rest| rest.strip_prefix('\n')) else {
        return vec![];
    };
    let read = lines.lines().map(|line| serde_json::from_str(line).ok());
    read.collect::<Option<_>>().unwrap_or_default()
}

/// The path without links, as Windows writes it.
fn real(folder: &Path) -> io::Result<String> {
    let real = folder.canonicalize()?;
    real.into_os_string().into_string().map_err(|_| ErrorKind::InvalidData.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const YES: (Option<bool>, bool) = (Some(true), false);
    const NONE: (Option<bool>, bool) = (None, false);
    const OTHER: (Option<bool>, bool) = (None, true);

    #[test]
    fn an_answer_is_for_one_folder_and_for_exactly_what_stood_there() {
        let place = tempfile::tempdir().unwrap();
        let (one, inside) = (place.path().join("Проект ѝ"), place.path().join("Проект ѝ/вътре"));
        fs::create_dir_all(&inside).unwrap();
        let file = place.path().join("data/answers");
        let answers = Answers::at(file.clone());
        assert_eq!(answers.of(&one, "a"), NONE);
        answers.set(&one, Some(("a", true))).unwrap();
        let again = Answers::at(file.clone());
        assert_eq!(again.of(&one, "a"), YES);
        // The same folder by another way.
        assert_eq!(again.of(&inside.join(".."), "a"), YES);
        assert_eq!((again.of(&one, "b"), again.of(&inside, "a")), (OTHER, NONE));
        again.set(&inside, Some(("a", true))).unwrap();
        // Another answer takes the place of the one before.
        again.set(&one, Some(("b", false))).unwrap();
        assert_eq!((again.of(&one, "a"), again.of(&one, "b")), (OTHER, (Some(false), false)));
        again.set(&one, None).unwrap();
        assert_eq!((again.of(&one, "b"), again.of(&inside, "a")), (NONE, YES));
        assert_eq!(fs::read_to_string(&file).unwrap().lines().count(), 2);
    }

    #[test]
    fn a_damaged_file_is_no_answer() {
        let place = tempfile::tempdir().unwrap();
        let file = place.path().join("answers");
        let answers = Answers::at(file.clone());
        answers.set(place.path(), Some(("a", true))).unwrap();
        let good = fs::read_to_string(&file).unwrap();
        for bad in [good.replace(FIRST, "other 1"), format!("{good}[half"), String::new()] {
            fs::write(&file, bad).unwrap();
            assert_eq!(answers.of(place.path(), "a"), NONE);
        }
        assert_eq!(answers.of(&place.path().join("няма такава"), "a"), NONE);
    }

    #[test]
    fn without_a_file_an_answer_holds_while_the_program_runs() {
        let place = tempfile::tempdir().unwrap();
        let answers = Answers::default();
        answers.set(place.path(), Some(("a", false))).unwrap();
        assert_eq!(answers.of(place.path(), "a"), (Some(false), false));
        assert_eq!(Answers::default().of(place.path(), "a"), NONE);
    }
}
