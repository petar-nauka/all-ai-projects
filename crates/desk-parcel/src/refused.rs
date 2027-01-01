//! Why something was not done, in the words that the user sees.

use crate::form::Account;
use desk_words::{Language, name, say, text};
use std::fmt;
use std::io;

#[derive(Debug)]
pub enum Refused {
    // The file.
    NoFile,
    Foreign,
    Cut,
    /// The part that is not what was written.
    Damaged(String),
    Newer,
    Outside(String),
    // Its password.
    /// It has one, and none was given.
    Locked,
    WrongPassword,
    ShortPassword,
    LongPassword,
    PasswordSigns,
    // The disk.
    NoRoom {
        free: u64,
        needed: u64,
    },
    TooLargeForDisk,
    Broke,
    /// The same, while a project came in.
    BrokeInside,
    /// The file with what is replaced was taken away before anything was replaced.
    Lost,
    // The project.
    NoFolder,
    NotRead(Vec<String>),
    GitWorks,
    /// The name of a session that runs.
    SessionWorks(String),
    // The choice.
    NotChosen(usize),
    NoAccount(Account),
    /// An earlier bringing was cut and has to be finished first.
    Unfinished,
    /// What the database said.
    Rows(String),
    Stopped,
    Disk(io::Error),
}

impl From<io::Error> for Refused {
    fn from(e: io::Error) -> Self {
        Self::Disk(e)
    }
}

/// Bytes in the way that the user reads them, with a comma.
pub fn size(bytes: u64) -> String {
    let (n, unit) = match bytes {
        0..1024 => return format!("{bytes} B"),
        1024..1_048_576 => (bytes as f64 / 1024.0, "KB"),
        1_048_576..1_073_741_824 => (bytes as f64 / 1_048_576.0, "MB"),
        _ => (bytes as f64 / 1_073_741_824.0, "GB"),
    };
    let said = format!("{n:.1} {unit}").replace(".0 ", " ");
    if desk_words::now() == Language::Bulgarian { said.replace('.', ",") } else { said }
}

/// The first few names, and how many more there are.
fn some(names: &[String]) -> String {
    const SHOWN: usize = 5;
    let shown =
        names.iter().take(SHOWN).map(|n| say!("„{n}“", "“{n}”")).collect::<Vec<_>>().join(", ");
    match names.len().saturating_sub(SHOWN) {
        0 => shown,
        more => say!("{shown} и още {more}", "{shown} and {more} more"),
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFile => f.write_str(text("Файлът го няма.", "The file is not there.")),
            Self::Foreign => f.write_str(text(concat!("Това не е проект, запазен от ", name!(), "."), concat!("This is not a project saved by “", name!(), "”."))),
            Self::Cut => f.write_str(text("Файлът не е цял: краят му липсва. Копирай го пак.", "The file is not whole: its end is missing. Copy it again.")),
            Self::Damaged(part) => {
                f.write_str(&say!("Файлът е повреден: „{part}“ не е каквото беше записано. Нищо не е взето.", "The file is damaged: “{part}” is not what was written. Nothing has been imported."))
            }
            Self::Newer => f.write_str(
                text(concat!("Запазен е от по-нова версия на ", name!(), ". Обнови програмата тук и опитай пак."), "It was saved by a newer version of the app. Update the app here and try again."),
            ),
            Self::Outside(_) => f.write_str(
                text("Във файла има път извън проекта. Нищо не е взето. Вземай само файл, който ти си запазил.", "The file has a path outside the project. Nothing has been imported. Import only a file that you saved yourself."),
            ),
            Self::Locked => f.write_str(text("Файлът е заключен. Напиши паролата му.", "The file is locked. Type its password.")),
            Self::WrongPassword => f.write_str(
                text("Паролата не е тази. Нищо не е взето. Виж дали пишеш на латиница и дали е включен Caps Lock.", "This is not the password. Nothing has been imported. See whether you are typing in Latin letters and whether Caps Lock is on."),
            ),
            Self::ShortPassword => f.write_str(text("Паролата е къса: трябват поне 12 знака.", "The password is short: at least 12 characters are needed.")),
            Self::LongPassword => f.write_str(text("Паролата е дълга: може най-много 99 знака.", "The password is long: at most 99 characters are allowed.")),
            Self::PasswordSigns => f.write_str(
                text(concat!("В паролата може само латински букви, цифри и знаци като - или !, без интервал в началото и в края. Така файлът се отваря и без ", name!(), "."), "The password can have only Latin letters, digits and symbols such as - or !, with no space at the beginning or the end. Then the file also opens without the app."),
            ),
            Self::NoRoom { free, needed } => f.write_str(&say!("На диска има {}, а трябват {}. Нищо не е записано.", "The disk has {} free, but {} is needed. Nothing has been written.", 
                size(*free),
                size(*needed))),
            Self::TooLargeForDisk => f.write_str(
                text("Този диск не приема файл над 4 GB. Махни голяма папка или избери друг диск.", "This disk does not accept a file over 4 GB. Untick a large folder or choose another disk."),
            ),
            Self::Broke => f.write_str(
                text("Записът прекъсна: дискът го няма или се напълни. Няма запазен файл.", "The writing was interrupted: the disk is gone or full. No file has been saved."),
            ),
            Self::BrokeInside => f.write_str(
                text("Вземането прекъсна: дискът го няма или се напълни. Нищо не е променено.", "The import was interrupted: the disk is gone or full. Nothing has been changed."),
            ),
            Self::Lost => f.write_str(
                text("Копието на това, което щеше да се замени, изчезна. Може би го взе антивирусната програма. Нищо не е променено.", "The copy of what was going to be replaced has disappeared. Perhaps the antivirus program took it. Nothing has been changed."),
            ),
            Self::NoFolder => f.write_str(text("Папката на проекта я няма.", "The project folder is not there.")),
            Self::NotRead(files) if files.len() == 1 => {
                f.write_str(&say!("Не се прочете 1 файл: {}.", "1 file could not be read: {}.", some(files)))
            }
            Self::NotRead(files) => {
                f.write_str(&say!("Не се прочетоха {} файла: {}.", "{} files could not be read: {}.", files.len(), some(files)))
            }
            Self::GitWorks => f.write_str(
                text("Git пише в проекта. Опитай пак след малко или запази без историята.", "Git is writing to the project. Try again in a little while or save without the history."),
            ),
            Self::SessionWorks(name) => {
                f.write_str(&say!("В проекта работи сесията „{name}“. Спри я и опитай пак.", "The session “{name}” is working in the project. Stop it and try again."))
            }
            Self::NotChosen(1) => f.write_str(text("Остава едно нещо, за което не е избрано.", "There is one thing left to choose.")),
            Self::NotChosen(n) => f.write_str(&say!("Остават {n} неща, за които не е избрано.", "There are {n} things left to choose.")),
            Self::NoAccount(a) => f.write_str(&say!("Тук няма „{} · {}“. Избери с кой акаунт да са сесиите му.", "There is no “{} · {}” here. Choose which account its sessions should use.", 
                a.program, a.name)),
            Self::Unfinished => f.write_str(
                text("Предишното вземане прекъсна и още не е довършено. Пусни програмата наново.", "The previous import was interrupted and is not finished yet. Start the program again."),
            ),
            Self::Rows(why) => f.write_str(why),
            Self::Stopped => f.write_str(text("Спряно е. Нищо не е променено.", "It has been stopped. Nothing has been changed.")),
            Self::Disk(e) => f.write_str(&say!("Дискът отказа: {e}", "The disk refused: {e}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_is_read_as_people_say_it() {
        for (bytes, said) in [
            (0, "0 B"),
            (1023, "1023 B"),
            (1024, "1 KB"),
            (1_181_116_006, "1,1 GB"),
            (2_469_606_195, "2,3 GB"),
            (10 * 1_048_576, "10 MB"),
        ] {
            assert_eq!(size(bytes), said);
        }
    }

    #[test]
    fn a_long_list_is_cut() {
        let names = |n: usize| (1..=n).map(|i| format!("{i}.md")).collect();
        assert_eq!(Refused::NotRead(names(1)).to_string(), "Не се прочете 1 файл: „1.md“.");
        assert!(Refused::NotRead(names(7)).to_string().ends_with("„5.md“ и още 2."));
    }
}
