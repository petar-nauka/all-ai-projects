//! How the window looks: what the user chose, and nothing about the colours themselves, which
//! are in `project-desk/theme`.

use crate::error::DeskError;
use crate::projects::Projects;
use desk_words::Language;
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};

/// Which look: its file of colours, and for the seven of 2027 its file of forms too. The words are
/// in the names of the files.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum Colours {
    #[default]
    #[serde(rename = "modern")]
    Modern,
    #[serde(rename = "2026")]
    Of2026,
    #[serde(rename = "islands")]
    Islands,
    #[serde(rename = "thin-line")]
    ThinLine,
    #[serde(rename = "warm-paper")]
    WarmPaper,
    #[serde(rename = "project")]
    Project,
    #[serde(rename = "glass")]
    Glass,
    #[serde(rename = "console")]
    Console,
    #[serde(rename = "colour-islands")]
    ColourIslands,
}

impl Colours {
    pub const ALL: [Self; 9] = [
        Self::Modern,
        Self::Of2026,
        Self::Islands,
        Self::ThinLine,
        Self::WarmPaper,
        Self::Project,
        Self::Glass,
        Self::Console,
        Self::ColourIslands,
    ];
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// As Windows is set.
    #[default]
    System,
    Light,
    Dark,
}

/// The terminals while the window is light. In a dark one they are dark in any case.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Terminals {
    #[default]
    Follow,
    Dark,
}

/// The three forms of the buttons in `theme/controls.css`. Here until the user has named one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Forms {
    Lined,
    #[default]
    Plain,
    Compact,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Appearance {
    pub colours: Colours,
    pub theme: Theme,
    pub terminals: Terminals,
    /// Not in what an earlier build kept.
    #[serde(default)]
    pub forms: Forms,
    /// The same: whoever had the program before there was a choice goes on in Bulgarian.
    #[serde(default, with = "word")]
    pub language: Language,
    /// How much larger the letters are than the look gives, in halves of a point.
    #[serde(default, rename = "lettersInTerminal")]
    pub letters_in_terminal: i8,
    #[serde(default, rename = "lettersInFiles")]
    pub letters_in_files: i8,
}

mod word {
    use super::Language;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(language: &Language, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(language.word())
    }

    /// One that a later program knows and this one does not costs only itself, not the whole look.
    pub fn deserialize<'d, D: Deserializer<'d>>(from: D) -> Result<Language, D::Error> {
        let word = String::deserialize(from)?;
        Ok(Language::of(&word).unwrap_or_default())
    }
}

impl Projects {
    /// What cannot be read is not worth a program that does not open: it is as the first time.
    pub fn appearance(&self) -> Appearance {
        self.db
            .query_row("SELECT choice FROM appearance", [], |row| {
                row.get::<_, String>(0)
            })
            .optional()
            .ok()
            .flatten()
            .and_then(|choice| serde_json::from_str(&choice).ok())
            .unwrap_or_default()
    }

    pub fn set_appearance(&self, appearance: Appearance) -> Result<(), DeskError> {
        self.db.execute(
            "INSERT OR REPLACE INTO appearance (only_row, choice) VALUES (1, ?1)",
            [serde_json::json!(appearance).to_string()],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_look_is_as_windows_at_first_and_as_chosen_after_a_restart() {
        let place = tempfile::tempdir().unwrap();
        let open = || Projects::open(place.path()).unwrap();
        let p = open();
        assert_eq!(p.appearance(), Appearance::default());
        assert_eq!(p.appearance().theme, Theme::System);
        for theme in [Theme::Dark, Theme::Light] {
            let chosen = Appearance {
                colours: Colours::Of2026,
                theme,
                terminals: Terminals::Dark,
                forms: Forms::Compact,
                language: Language::English,
                letters_in_terminal: 3,
                letters_in_files: -2,
            };
            p.set_appearance(chosen).unwrap();
            assert_eq!(p.appearance(), chosen);
        }
        drop(p);
        let p = open();
        assert_eq!(p.appearance().theme, Theme::Light);
        assert_eq!(p.appearance().colours, Colours::Of2026);
        assert_eq!(p.appearance().forms, Forms::Compact);
        assert_eq!(p.appearance().language, Language::English);
        assert_eq!(p.appearance().letters_in_terminal, 3);
        assert_eq!(p.appearance().letters_in_files, -2);

        p.db.execute("UPDATE appearance SET choice = '{\"theme\":\"pink\"}'", [])
            .unwrap();
        assert_eq!(p.appearance(), Appearance::default());
    }

    fn words_of_all() -> String {
        serde_json::to_string(&Colours::ALL).unwrap()
    }

    #[test]
    fn the_page_and_the_window_call_the_choices_by_the_same_words() {
        let words = |a: Appearance| serde_json::to_string(&a).unwrap();
        assert_eq!(
            words(Appearance::default()),
            r#"{"colours":"modern","theme":"system","terminals":"follow","forms":"plain","language":"bg","lettersInTerminal":0,"lettersInFiles":0}"#
        );
        let other = r#"{"colours":"2026","theme":"dark","terminals":"dark","forms":"lined","language":"en","lettersInTerminal":3,"lettersInFiles":-1}"#;
        assert_eq!(words(serde_json::from_str(other).unwrap()), other);
        assert_eq!(
            words_of_all(),
            r#"["modern","2026","islands","thin-line","warm-paper","project","glass","console","colour-islands"]"#
        );
        // As the build before the choice of the buttons kept it.
        let before = r#"{"colours":"2026","theme":"dark","terminals":"dark"}"#;
        let read: Appearance = serde_json::from_str(before).unwrap();
        assert_eq!((read.theme, read.forms), (Theme::Dark, Forms::Plain));
        assert_eq!(read.language, Language::Bulgarian);
        assert_eq!((read.letters_in_terminal, read.letters_in_files), (0, 0));
        let of_later = other.replace(r#""en""#, r#""de""#);
        let read: Appearance = serde_json::from_str(&of_later).unwrap();
        assert_eq!(
            (read.theme, read.language),
            (Theme::Dark, Language::Bulgarian)
        );
    }
}
