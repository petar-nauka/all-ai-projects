//! The language in which Project Desk speaks now, and the two texts of whatever Rust says.

use std::cell::Cell;
use std::sync::atomic::{AtomicU8, Ordering};

/// The name of the program, for a text that has to be written out, as in `concat!`. `words/name.mjs`
/// changes it here and in its other places. The folder of the data keeps the first one.
#[macro_export]
macro_rules! name {
    () => {
        "All AI Projects"
    };
}

/// The same, for `say!` and `format!`. In an English sentence it reads as a description of something
/// else: there it is "the app", or the name in quotation marks where a stranger has to know which.
pub const NAME: &str = name!();

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Language {
    /// Also of whoever had the program before there was a choice.
    #[default]
    Bulgarian = 0,
    English = 1,
}

impl Language {
    /// The word that the page and the database have for it: `Language` of `words/both.ts`.
    pub fn word(self) -> &'static str {
        match self {
            Self::Bulgarian => "bg",
            Self::English => "en",
        }
    }

    pub fn of(word: &str) -> Option<Self> {
        [Self::Bulgarian, Self::English].into_iter().find(|one| one.word() == word)
    }
}

static NOW: AtomicU8 = AtomicU8::new(Language::Bulgarian as u8);

thread_local! {
    static OF_THIS_THREAD: Cell<Option<Language>> = const { Cell::new(None) };
}

pub fn now() -> Language {
    OF_THIS_THREAD.get().unwrap_or_else(|| match NOW.load(Ordering::Relaxed) {
        1 => Language::English,
        _ => Language::Bulgarian,
    })
}

/// From here on, for every thread. What was said already stays as it was said.
pub fn speak(language: Language) {
    NOW.store(language as u8, Ordering::Relaxed);
}

/// For the tests, which run side by side: only what this thread says in `work` is in this language.
pub fn in_language<T>(language: Language, work: impl FnOnce() -> T) -> T {
    struct Before(Option<Language>);
    impl Drop for Before {
        fn drop(&mut self) {
            OF_THIS_THREAD.set(self.0);
        }
    }
    let _before = Before(OF_THIS_THREAD.replace(Some(language)));
    work()
}

/// A text with nothing put in it.
pub fn text(bulgarian: &'static str, english: &'static str) -> &'static str {
    match now() {
        Language::Bulgarian => bulgarian,
        Language::English => english,
    }
}

/// The Bulgarian text, the English one, and what is put in them, as for `format!`.
#[macro_export]
macro_rules! say {
    ($bulgarian:literal, $english:literal $(, $($given:tt)*)?) => {
        match $crate::now() {
            $crate::Language::Bulgarian => ::std::format!($bulgarian $(, $($given)*)?),
            $crate::Language::English => ::std::format!($english $(, $($given)*)?),
        }
    };
}

#[cfg(test)]
mod tests {
    use super::Language::{Bulgarian, English};
    use super::*;

    #[test]
    fn each_language_has_its_word() {
        for one in [Bulgarian, English] {
            assert_eq!(Language::of(one.word()), Some(one));
        }
        assert_eq!(Language::of("BG"), None);
        assert_eq!(Language::default(), Bulgarian);
    }

    #[test]
    fn a_text_is_in_the_language_of_now_with_what_is_put_in_it() {
        let name = "Codex";
        let said = || {
            [
                say!("{name} не е намерен.", "{name} was not found."),
                say!("Файлове: {n}", "{n} files", n = 1 + 2),
                say!("Готово", "Done"),
                text("Да", "Yes").into(),
            ]
        };
        let bulgarian = ["Codex не е намерен.", "Файлове: 3", "Готово", "Да"];
        assert_eq!(in_language(Bulgarian, said), bulgarian);
        let english = ["Codex was not found.", "3 files", "Done", "Yes"];
        assert_eq!(in_language(English, said), english);
    }

    #[test]
    fn a_test_changes_only_its_own_thread_and_gives_the_language_back() {
        in_language(English, || {
            in_language(Bulgarian, || assert_eq!(now(), Bulgarian));
            assert_eq!(now(), English);
            let failed = std::panic::catch_unwind(|| {
                in_language(Bulgarian, || assert_eq!(now(), English, "as in a test"))
            });
            assert!(failed.is_err());
            assert_eq!(now(), English);
            std::thread::spawn(|| assert!(OF_THIS_THREAD.get().is_none())).join().unwrap();
        });
        assert!(OF_THIS_THREAD.get().is_none());
    }

    /// The only test that changes it for all: the others look at their own thread.
    #[test]
    fn one_choice_is_for_every_thread() {
        speak(English);
        assert_eq!(std::thread::spawn(now).join().unwrap(), English);
        speak(Bulgarian);
        assert_eq!(std::thread::spawn(now).join().unwrap(), Bulgarian);
    }
}
