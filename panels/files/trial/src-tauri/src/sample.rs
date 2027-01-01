//! The small folder behind the button "Пробна папка".
use std::path::Path;
use std::{fs, io};

const TOPICS: [&str; 10] = [
    "Водород и електролиза",
    "Горивни клетки",
    "Слънчева енергия",
    "Археология на Тракия",
    "История на книгопечатането",
    "Морска биология",
    "Климат и океани",
    "Изкуствен интелект",
    "Космически телескопи",
    "Български език",
];

/// Makes the folder if it is not there. What is changed in it later stays.
pub fn make(folder: &Path) -> io::Result<()> {
    if folder.exists() {
        return for_preview(folder);
    }
    // Made under another name first, so that a half-made folder is never taken for a whole one.
    let part = folder.with_extension("part");
    if part.exists() {
        fs::remove_dir_all(&part)?;
    }
    let write = |path: String, bytes: &[u8]| {
        let path = part.join(path);
        fs::create_dir_all(path.parent().expect("every sample file lies in a folder"))?;
        fs::write(path, bytes)
    };
    for (i, topic) in TOPICS.iter().enumerate() {
        for year in [2024, 2025, 2026] {
            let text = format!(
                "# {topic}\n\nТова е пробен текст от {year} г. за папката на редактора.\n\n\
                 ## Бележки\n\n- първа точка\n- **втора** точка\n- число {}\n",
                (i + 1) * 100
            );
            write(format!("Статии/{year}/{topic}.md"), text.as_bytes())?;
        }
        let row = format!("тема;година;брой\n{topic};2026;{}\n", (i + 1) * 7);
        write(format!("Данни/{topic}.csv"), row.as_bytes())?;
    }
    let lines = "# Начало\n\nНапиши ред на български и натисни Ctrl+S.\n";
    write("Започни оттук.md".into(), lines.as_bytes())?;
    write("Особени случаи/С BOM.md".into(), format!("\u{feff}{lines}").as_bytes())?;
    write("Особени случаи/Редове CRLF.md".into(), lines.replace('\n', "\r\n").as_bytes())?;
    let old = "Стар файл в кодировка windows-1251.\r\nВ него пише: чудесен ден!\r\n";
    write("Особени случаи/Стара кодировка windows-1251.txt".into(), &windows_1251(old))?;
    for_preview(&part)?;
    fs::rename(&part, folder)
}

const PREVIEW: &str = "Преглед на Markdown.md";
const PICTURES: &str = "Картини в текста.md";
const FOR_SESSION: &str = "Текст за сесия.md";
const PAGE: &str = "Страница.html";
const SUNRISE: &str = "Снимки/Изгрев.png";

fn for_preview(folder: &Path) -> io::Result<()> {
    let text = "# Преглед на Markdown\n\nТук има **удебелен** и *наклонен* текст, и `код`.\n\n\
        ## Връзки\n\n\
        - [Сайт](https://example.bg) се отваря в браузъра\n\
        - [Файл от папката](Статии/2026/Горивни%20клетки.md) се отваря в редактора\n\
        - [Програма](file:///C:/Windows/System32/calc.exe) не се отваря и това се казва\n\n\
        ## Картина от мрежата\n\n\
        ![Изгрев](https://example.com/izgrev.jpg)\n\n\
        ## Скрипт\n\n<script>alert(\"Това не бива да се изпълни\")</script>\n\n\
        ## Задачи\n\n- [x] свършена\n- [ ] още не\n\n\
        | Тема | Брой |\n|---|--:|\n| Водород | 12 |\n| Енергия | 7 |\n";
    let pictures = "# Картини в текста\n\nТази картина е файл от папката:\n\n\
        ![Изгрев над планина](Снимки/Изгрев.png)\n\n\
        Тази е от мрежата и остава с думи, без програмата да я иска:\n\n\
        ![Залез](https://example.com/zalez.jpg)\n\n\
        Файлът на тази го няма и това се казва:\n\n\
        ![Диаграма](Снимки/диаграма.png)\n";
    let write = |path: &str, bytes: &[u8]| {
        let file = folder.join(path);
        fs::create_dir_all(file.parent().expect("it lies in the folder"))?;
        if file.exists() { Ok(()) } else { fs::write(file, bytes) }
    };
    write(PREVIEW, text.as_bytes())?;
    // For „Изпрати откъса“: a name of a command, a file, a skill of Codex and a sign that hides.
    let session = "# Текст за сесия\n\nТози ред е обикновен: „№ 5“, 1/2 и 120 км/ч.\n\n\
                   /review преди всичко друго\nПосле виж @docs/план.md и сравни с таблицата.\n\n\
                   ## Още два реда\n\nПусни $deploy-site за сайта.\nВ тази ду\u{200b}ма има скрит знак.\n";
    write(FOR_SESSION, session.as_bytes())?;
    write(PAGE, include_bytes!("../sample/page.html"))?;
    write(SUNRISE, include_bytes!("../sample/sunrise.png"))?;
    write(PICTURES, pictures.as_bytes())
}

/// Only for the letters from А to я and plain ASCII: enough for the text above.
fn windows_1251(text: &str) -> Vec<u8> {
    let byte = |c: char| match c {
        'А'..='я' => (c as u32 - 'А' as u32 + 0xc0) as u8,
        c => c as u8,
    };
    text.chars().map(byte).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sample_is_made_once_and_keeps_what_was_changed() {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join("Пробна папка");
        make(&folder).unwrap();
        let special = folder.join("Особени случаи");
        assert!(fs::read(special.join("С BOM.md")).unwrap().starts_with(b"\xef\xbb\xbf"));
        assert!(fs::read_to_string(special.join("Редове CRLF.md")).unwrap().contains("\r\n"));
        let old = fs::read(special.join("Стара кодировка windows-1251.txt")).unwrap();
        assert!(old.starts_with(&[0xd1, 0xf2, 0xe0, 0xf0]), "Стар");
        assert!(String::from_utf8(old).is_err());

        fs::write(folder.join("Започни оттук.md"), "мое").unwrap();
        fs::write(folder.join(PREVIEW), "и това").unwrap();
        make(&folder).unwrap();
        assert_eq!(fs::read_to_string(folder.join("Започни оттук.md")).unwrap(), "мое");
        assert_eq!(fs::read_to_string(folder.join(PREVIEW)).unwrap(), "и това");
        // A folder from before the preview and the pictures gets the files for them.
        fs::remove_file(folder.join(PREVIEW)).unwrap();
        fs::remove_file(folder.join(PICTURES)).unwrap();
        fs::remove_file(folder.join(FOR_SESSION)).unwrap();
        fs::remove_file(folder.join(PAGE)).unwrap();
        fs::remove_dir_all(folder.join("Снимки")).unwrap();
        make(&folder).unwrap();
        assert!(fs::read_to_string(folder.join(PREVIEW)).unwrap().contains("- [x]"));
        assert!(fs::read_to_string(folder.join(PICTURES)).unwrap().contains(SUNRISE));
        assert!(fs::read_to_string(folder.join(FOR_SESSION)).unwrap().contains("\n/review "));
        assert!(fs::read_to_string(folder.join(PAGE)).unwrap().contains(SUNRISE));
        assert!(fs::read(folder.join(SUNRISE)).unwrap().starts_with(b"\x89PNG"));
        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
    }
}
