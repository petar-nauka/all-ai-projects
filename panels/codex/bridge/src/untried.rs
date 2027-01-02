//! A Codex that is newer than those with which the library was tried. It is asked for its own description,
//! and when that has all that the library says and reads, the person is asked. Their "yes" is for exactly this
//! file of the program: after an update they are asked again. It lies in one file, that the host names, and
//! without one only in memory.

use crate::trust::Answers;
use desk_codex::Start;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::UNIX_EPOCH;

#[derive(Default)]
pub(crate) struct Untried {
    let_in: Answers,
    /// Where Codex writes its description, which is gone afterwards.
    place: Option<PathBuf>,
    /// The program, the number of its file, and whether its description was as it should be: for as long as the
    /// host runs. Held while one is asked, so that several conversations ask once.
    known: Mutex<Vec<(PathBuf, String, bool)>>,
}

impl Untried {
    pub fn at(file: PathBuf) -> Self {
        let place = file.with_extension("description");
        Self { let_in: Answers::at(file), place: Some(place), known: Mutex::default() }
    }

    /// The number of this file as it is now. npm gives all its files one time, so how long it is and when it
    /// came here count too.
    pub fn number(program: &Path) -> Option<String> {
        let about = fs::metadata(program).ok().filter(fs::Metadata::is_file)?;
        let of = |time: io::Result<std::time::SystemTime>| {
            time.ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |t| t.as_nanos())
        };
        Some(format!("{} {} {}", about.len(), of(about.modified()), of(about.created())))
    }

    pub fn is_let_in(&self, program: &Path, number: &str) -> bool {
        self.let_in.of(program, number).0 == Some(true)
    }

    /// Only a press of the person leads here.
    pub fn let_in(&self, program: &Path, number: &str) -> io::Result<()> {
        self.let_in.set(program, Some((number, true)))
    }

    /// Whether its messages are the ones of the library. It can take as long as a start of Codex.
    pub fn is_known(&self, start: &Start, number: &str) -> bool {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        let same =
            |(program, of, _): &&(PathBuf, String, bool)| *program == start.program && of == number;
        if let Some((.., answer)) = known.iter().find(same) {
            return *answer;
        }
        let temporary = || std::env::temp_dir().join(format!("desk-codex-{}", std::process::id()));
        let place = self.place.clone().unwrap_or_else(temporary);
        // What a program that was ended meanwhile has left there.
        let _ = fs::remove_dir_all(&place);
        // Without the settings of this start: they are for a conversation, and can name other programs.
        let first: Vec<_> =
            start.first_arguments.iter().take_while(|a| *a != "-c").cloned().collect();
        let Start { program, variables, patience, .. } = start;
        let answer = desk_codex::is_known(program, &first, variables, &place, *patience);
        known.push((program.clone(), number.into(), answer));
        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_yes_is_for_this_file_of_the_program_alone() {
        let place = tempfile::tempdir().unwrap();
        let (program, file) = (place.path().join("codex.exe"), place.path().join("let-in"));
        fs::write(&program, "one").unwrap();
        let untried = Untried::at(file.clone());
        let number = Untried::number(&program).unwrap();
        assert!(!untried.is_let_in(&program, &number));
        untried.let_in(&program, &number).unwrap();
        assert!(Untried::at(file.clone()).is_let_in(&program, &number), "also at the next start");
        fs::write(&program, "other").unwrap();
        let next = Untried::number(&program).unwrap();
        assert!(!Untried::at(file).is_let_in(&program, &next));
        assert_eq!(Untried::number(place.path()), None);
    }
}
