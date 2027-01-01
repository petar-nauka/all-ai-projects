//! In which language the program speaks from its first word on. The choice is kept with the look, in
//! the database, and also in a small file of its own: so a database that does not open is told in
//! the language of whoever uses the program.

use crate::Answered;
use desk_core::projects::DATABASE_FILE;
use desk_words::{Language, say};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

/// For a trial, in place of what Windows says: `bg` or `en`.
const OF_A_TRIAL: &str = "PROJECT_DESK_FIRST_LANGUAGE";

const FILE: &str = "language.txt";
/// The next file until it is whole.
const NEXT: &str = "language.txt.new";

/// Asked before the database is made: the names of the first accounts are written into it.
pub fn before_the_data(root: &Path, trial: bool) -> Language {
    if let Some(kept) = kept(root) {
        return kept;
    }
    // Whoever has data from before the choice has it in Bulgarian.
    if root.join(DATABASE_FILE).exists() {
        return Language::Bulgarian;
    }
    let Some(first) = first(trial) else {
        return Language::Bulgarian;
    };
    // At the next start there is data, and without the file it would be taken for data from before
    // the choice.
    let _ = keep(root, first);
    first
}

/// The database has opened, and says `chosen`. The file is newer when 0.4.0 has kept a look
/// meanwhile, which knows no language; without a file the choice is in the database alone.
pub fn with_the_data(root: &Path, chosen: Language) -> Language {
    kept(root).unwrap_or(chosen)
}

/// None: nothing says it, and it is Bulgarian without being kept as a choice.
fn first(trial: bool) -> Option<Language> {
    if trial {
        return Language::of(&std::env::var(OF_A_TRIAL).ok()?);
    }
    // SAFETY: it takes nothing and always answers.
    Some(of_windows(unsafe { GetUserDefaultUILanguage() }))
}

/// The language in which Windows itself is shown. Its lower ten bits are the language, the rest
/// the country.
fn of_windows(shown: u16) -> Language {
    const BULGARIAN: u16 = 0x02;
    match shown & 0x3ff {
        BULGARIAN => Language::Bulgarian,
        _ => Language::English,
    }
}

/// A file that does not open or says something else is as none.
fn kept(root: &Path) -> Option<Language> {
    Language::of(fs::read_to_string(root.join(FILE)).ok()?.trim())
}

/// In one step: after a sudden end the file is the old one or the new one.
pub fn keep(root: &Path, language: Language) -> Answered<()> {
    let next = root.join(NEXT);
    let put = || {
        let mut out = File::create(&next)?;
        out.write_all(language.word().as_bytes())?;
        out.sync_all()?;
        drop(out);
        fs::rename(&next, root.join(FILE))
    };
    put().map_err(|e: io::Error| {
        // Ours, and only half of a file.
        let _ = fs::remove_file(&next);
        say!(
            "Windows не записа файла „{FILE}“: {e}.",
            "Windows did not save the file “{FILE}”: {e}."
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use desk_words::Language::{Bulgarian, English};

    #[test]
    fn what_is_known_decides_before_the_database_opens() {
        assert!(
            std::env::var_os(OF_A_TRIAL).is_none(),
            "the test runs without it"
        );
        let place = tempfile::tempdir().unwrap();
        let root = place.path();
        let begins = || before_the_data(root, true);
        // No data, and nothing says a language: nothing is kept as a choice.
        assert_eq!((begins(), kept(root)), (Bulgarian, None));
        // Data from before the choice, whether it opens or not.
        fs::write(root.join(DATABASE_FILE), "damaged").unwrap();
        assert_eq!((begins(), kept(root)), (Bulgarian, None));
        // A choice only in the database is heard when that has opened.
        assert_eq!(with_the_data(root, English), English);
        // A choice in the file is there also when the database does not open.
        keep(root, English).unwrap();
        assert_eq!(begins(), English);
        assert_eq!(with_the_data(root, Bulgarian), English);
        keep(root, Bulgarian).unwrap();
        assert_eq!(begins(), Bulgarian);
        assert!(!root.join(NEXT).exists());
        for other in ["", "de", "\u{0}"] {
            fs::write(root.join(FILE), other).unwrap();
            assert_eq!((begins(), kept(root)), (Bulgarian, None), "{other:?}");
        }
    }

    #[test]
    fn a_choice_that_cannot_be_kept_says_so_and_leaves_no_half_file() {
        let place = tempfile::tempdir().unwrap();
        fs::create_dir(place.path().join(FILE)).unwrap();
        assert!(keep(place.path(), English).unwrap_err().contains(FILE));
        assert!(!place.path().join(NEXT).exists());
    }

    #[test]
    fn a_new_computer_is_spoken_to_as_windows_is_shown() {
        assert_eq!(of_windows(0x0402), Bulgarian);
        for other in [0x0409, 0x0809, 0x0407, 0] {
            assert_eq!(of_windows(other), English, "{other:#x}");
        }
    }
}
