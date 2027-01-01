//! Made-up repositories. Git gets an empty file as the settings of the user here and none of the
//! computer. A folder that is there from before is opened as it is: nothing is deleted.

use desk_changes_bridge::Git;
use serde::Deserialize;
use std::fs;
use std::io::{Error, Result};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Case {
    /// Every kind of change.
    Every,
    Clean,
    NoCommit,
    Many,
    NoRepository,
    NoGit,
    Broken,
    /// Its settings name a program for its files.
    Filter,
}

impl Case {
    fn folder(self) -> &'static str {
        match self {
            Self::Every | Self::NoGit => "Пробен магазин",
            Self::Clean => "Без промени",
            Self::NoCommit => "Още без commit",
            Self::Many => "Много файлове",
            Self::NoRepository => "Папка без Git",
            Self::Broken => "Счупено хранилище",
            Self::Filter => "С програма за файловете",
        }
    }
}

pub fn git(data: &Path) -> Result<Git> {
    let settings = data.join("празни настройки");
    if !settings.exists() {
        fs::write(&settings, "")?;
    }
    let mut git = Git::here();
    git.set("GIT_CONFIG_GLOBAL", settings);
    git.set("GIT_CONFIG_NOSYSTEM", "1");
    Ok(git)
}

pub fn without_git(mut git: Git) -> Git {
    git.set("PATH", "");
    git
}

pub fn make(data: &Path, case: Case, git: &Git) -> Result<PathBuf> {
    let made = data.join(case.folder());
    if made.exists() {
        return Ok(made);
    }
    // Under another name until it is whole, so that a half-made one is not opened later.
    let begun = data.join(format!("{} (прави се {})", case.folder(), std::process::id()));
    fs::create_dir(&begun)?;
    Repository { root: begun.clone(), git }.fill(case)?;
    fs::rename(&begun, &made)?;
    Ok(made)
}

struct Repository<'a> {
    root: PathBuf,
    git: &'a Git,
}

impl Repository<'_> {
    fn write(&self, file: &str, text: impl AsRef<[u8]>) -> Result<()> {
        let file = self.root.join(file);
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(file, text)
    }

    fn run(&self, what: &[&str]) -> Result<bool> {
        let mut git = Command::new("git");
        git.arg("-C").arg(&self.root).args(["-c", "user.name=Проба"]);
        git.args(["-c", "user.email=proba@example.invalid", "-c", "commit.gpgSign=false"]);
        git.args(what).env_clear().envs(self.git.variables()).creation_flags(CREATE_NO_WINDOW);
        Ok(git.output()?.status.success())
    }

    fn must(&self, what: &[&str]) -> Result<()> {
        match self.run(what)? {
            true => Ok(()),
            false => Err(Error::other(format!("git {}", what[0]))),
        }
    }

    fn begin(&self) -> Result<()> {
        self.must(&["init", "-q", "-b", "главен"])?;
        self.must(&["config", "core.autocrlf", "false"])
    }

    fn commit(&self) -> Result<()> {
        self.must(&["add", "-A"])?;
        self.must(&["commit", "-q", "-m", "Пробен commit"])
    }

    fn fill(&self, case: Case) -> Result<()> {
        if case == Case::NoRepository {
            return self.write("бележки.md", "Папка, която Git не следи.\n");
        }
        self.begin()?;
        match case {
            Case::Every | Case::NoGit => self.every(),
            Case::NoCommit => {
                self.write("план.md", "# План\n\n- Първа стъпка\n")?;
                self.write("код/търсене.js", "export const search = () => [];\n")?;
                self.must(&["add", "план.md"])
            }
            Case::Clean => {
                self.write("план.md", "# План\n\n- Първа стъпка\n")?;
                self.commit()
            }
            Case::Many => {
                self.write("план.md", "# План\n")?;
                self.commit()?;
                self.write("план.md", "# План\n\nНов ред.\n")?;
                (1..=2000).try_for_each(|n| {
                    self.write(&format!("изтеглени/пакет {:02}/файл {n}.txt", n % 40), "x\n")
                })
            }
            Case::Broken => {
                self.write("план.md", "# План\n")?;
                self.commit()?;
                self.write(".git/config", "[core\n")
            }
            Case::Filter => {
                self.write(".gitattributes", "*.md filter=чужд\n")?;
                self.write("план.md", "# План\n")?;
                self.commit()?;
                self.write("план.md", "# План\n\nНов ред.\n")?;
                // It would leave a file beside the folder, which the script looks for.
                self.must(&["config", "filter.чужд.clean", "touch ../следа; cat"])
            }
            Case::NoRepository => Ok(()),
        }
    }

    fn every(&self) -> Result<()> {
        let search = |limit: &str, fold: &str| {
            format!(
                "// Търсене в каталога\nconst LIMIT = {limit};\n\nexport function normalize(text) {{\n  return text{fold};\n}}\n\nfunction open(catalog) {{\n  return catalog.items;\n}}\n\nfunction count(items) {{\n  return items.length;\n}}\n\nexport function search(catalog, text) {{\n  const wanted = normalize(text);\n  const found = open(catalog).filter((item) => normalize(item.number).includes(wanted));\n  return {{ all: count(found), first: found.slice(0, LIMIT) }};\n}}\n"
            )
        };
        self.write("код/търсене.js", search("20", ".trim()"))?;
        self.write(
            "README.md",
            "# Пробен магазин\n\nКаталог с части.\n\n## Търсене\n\nТърси се по име.\n",
        )?;
        self.write(
            "бележки/стари цени.md",
            "# Стари цени\n\n| Част | Цена |\n|---|---|\n| Филтър | 12,40 |\n| Ремък | 31,00 |\n",
        )?;
        self.write(
            "бележки/план.md",
            "# План за търсенето\n\n1. Номерата без тирета\n2. Подредба\n3. Проверка с 24 заявки\n",
        )?;
        self.write("код/цени.js", "export const VAT = 0.2;\n")?;
        self.write("стилове.css", "body {\n  margin: 0;\n}\n")?;
        self.write("картина.png", b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR one")?;
        self.write("старо описание.txt", "Описание\n")?;
        self.write(".env", "KEY=made-up-1\n")?;
        self.write(".env.example", "KEY=\n")?;
        self.commit()?;
        // A conflict: two branches change the same line.
        self.must(&["checkout", "-q", "-b", "друг"])?;
        self.write("код/цени.js", "export const VAT = 0.09;\n")?;
        self.commit()?;
        self.must(&["checkout", "-q", "главен"])?;
        self.write("код/цени.js", "export const VAT = 0.2;\nexport const CURRENCY = \"EUR\";\n")?;
        self.commit()?;
        if self.run(&["merge", "-q", "друг"])? {
            return Err(Error::other("без конфликт"));
        }
        self.must(&["mv", "бележки/план.md", "бележки/план за търсенето.md"])?;
        self.write(
            "код/номера.js",
            "export const clean = (number) => number.replace(/[^\\p{L}\\d]/gu, \"\");\n",
        )?;
        self.must(&["add", "код/номера.js"])?;
        self.write(
            "README.md",
            "# Пробен магазин\n\nКаталог с части.\n\n## Търсене\n\nТърси се по име и по номер.\n",
        )?;
        self.must(&["add", "README.md"])?;
        self.write("README.md", "# Пробен магазин\n\nКаталог с части.\n\n## Търсене\n\nТърси се по име и по номер, с тире и без тире.\n")?;
        self.write(
            "код/търсене.js",
            search("50", ".trim().replaceAll(\"-\", \"\").toLowerCase()"),
        )?;
        fs::remove_file(self.root.join("бележки/стари цени.md"))?;
        self.write("стилове.css", "body {\r\n  margin: 0;\r\n}\r\n")?;
        self.write("картина.png", b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR two")?;
        // „Описание“ in Windows-1251.
        self.write("старо описание.txt", [0xce, 0xef, 0xe8, 0xf1, 0xe0, 0xed, 0xe8, 0xe5, 0x0a])?;
        self.write(".env", "KEY=made-up-2\n")?;
        self.write(
            "бележки/нови въпроси.md",
            "# Въпроси\n\n- Кои номера са непълни?\n- Кой ги поправя?\n",
        )?;
        self.write("дневник.csv", "ред;стойност\n".repeat(260_000))?;
        self.write("внос/част.md", "Файл в друго хранилище.\n")?;
        self.must(&["init", "-q", "внос"])
    }
}
