//! Names of files inside a project, and when two of them are the same place on Windows.
//! Nothing here looks at the disk.

/// The parts of a path in the form in which they are compared: without a difference between
/// large and small letters, and without the dots and spaces that Windows drops at the end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key(Vec<String>);

impl Key {
    /// Of a name that [`is_inside`] accepts, in the folder of its project.
    pub fn new(folder: &str, name: &str) -> Self {
        let parts = folder.split(['/', '\\']).chain(name.split(['/', '\\']));
        Self(parts.filter(|p| !matches!(*p, "" | "." | "?")).map(same).collect())
    }

    /// The same place, or one is a folder that holds the other.
    pub fn meets(&self, other: &Self) -> bool {
        self.0.iter().zip(&other.0).all(|(a, b)| a == b)
    }

    pub fn holds(&self, other: &Self) -> bool {
        other.0.starts_with(&self.0)
    }
}

fn same(part: &str) -> String {
    let one = |c: char, mut to: Box<dyn Iterator<Item = char>>| match (to.next(), to.next()) {
        (Some(only), None) => only,
        // A letter that becomes two is left as it is, as Windows does.
        _ => c,
    };
    let part = part.trim_end_matches([' ', '.']).chars();
    let large = part.map(|c| one(c, Box::new(c.to_uppercase())));
    large.map(|c| one(c, Box::new(c.to_lowercase()))).collect()
}

/// A name that stays in the folder of the project, whatever the folder is. `.` is all of it.
pub fn is_inside(name: &str) -> bool {
    let fits = |part: &str| match part {
        "." => true,
        // Empty is a doubled slash inside, or one at the end.
        "" => true,
        _ => !part.trim_end_matches([' ', '.']).is_empty(),
    };
    !name.trim().is_empty()
        && !name.starts_with(['/', '\\'])
        && !name.contains([':', '*', '?', '"', '<', '>', '|'])
        && name.split(['/', '\\']).all(fits)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meet(a: &str, b: &str) -> bool {
        let (a, b) = (Key::new(r"C:\Проект", a), Key::new(r"c:/проект/", b));
        assert_eq!(a.meets(&b), b.meets(&a));
        a.meets(&b)
    }

    #[test]
    fn the_same_file_in_other_words() {
        for other in
            ["SRC/Main.rs", r"src\main.rs", "./src//main.rs", "src/main.rs. ", r"src\.\MAIN.RS"]
        {
            assert!(meet("src/main.rs", other), "{other}");
        }
        assert!(meet("Документи/Цени.md", r"ДОКУМЕНТИ\цени.MD"));
        for other in ["src/main.r", "src/main.rs2", "main.rs", "src2/main.rs"] {
            assert!(!meet("src/main.rs", other), "{other}");
        }
    }

    #[test]
    fn a_folder_holds_what_is_in_it() {
        for folder in ["src", "SRC/", ".", "src/deep"] {
            assert!(meet(folder, "src/deep/a.rs"), "{folder}");
        }
        assert!(!meet("sr", "src/a.rs"));
        let (all, one) = (Key::new(r"C:\p", "src"), Key::new(r"C:\p", "SRC/a"));
        assert!(all.holds(&one) && !one.holds(&all));
        // One project in the folder of another.
        assert!(Key::new(r"C:\p", "docs").meets(&Key::new(r"\\?\C:\P\Docs", "a.md")));
    }

    #[test]
    fn only_names_inside_the_project() {
        for good in ["a", "src/a.rs", ".", ".gitignore", "a..b", "папка с интервал/файл.md", "src/"]
        {
            assert!(is_inside(good), "{good}");
        }
        for bad in [
            "",
            " ",
            "..",
            "../a",
            r"src\..\..\a",
            ". .",
            "...",
            r"C:\a",
            "C:a",
            "/a",
            r"\\pc\a",
            "a:b",
            "*.rs",
            "a?",
        ] {
            assert!(!is_inside(bad), "{bad}");
        }
    }

    /// The rule for letters, held to the disk of this computer.
    #[test]
    fn windows_agrees_about_large_and_small_letters() {
        let folder = tempfile::tempdir().unwrap();
        let letters = ('a'..='z').chain('а'..='я').chain("ѝёéüßøčžğıſſάωςπµÿ".chars());
        for (n, small) in letters.enumerate() {
            let large: String = small.to_uppercase().collect();
            std::fs::write(folder.path().join(format!("{n}{small}")), "").unwrap();
            let windows = folder.path().join(format!("{n}{large}")).exists();
            let ours = same(&small.to_string()) == same(&large);
            // Said to be the same where Windows knows two files: one waits for nothing. The
            // other way round two would write into one file.
            assert!(ours || !windows, "{small} {large}");
        }
    }
}
