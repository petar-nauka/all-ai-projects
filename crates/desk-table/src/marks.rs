//! The signs by which the file of a table is read again. They are of the file and not of the page:
//! a table that somebody has must stay readable, so none of them is ever changed for a better word.
use desk_words::Language;

pub(crate) struct Marks {
    /// All that the program writes on this table, and all that it asks of its seats, is in it.
    pub language: Language,
    pub title: &'static str,
    pub question: &'static str,
    pub rules: &'static str,
    pub seats: &'static str,
    pub closed: &'static str,
    /// Before the number of a turn.
    pub turn: &'static str,
    pub no_maker: &'static str,
    /// Around the name of the owner, in the line before the question. The name of the program
    /// comes after the second, and is not read: it may be another by now.
    pub by: &'static str,
    pub kept_by: &'static str,
    /// Before the number, in the line that ends a turn.
    end: &'static str,
}

const BULGARIAN: Marks = Marks {
    language: Language::Bulgarian,
    title: "# Маса: ",
    question: "## Въпрос",
    rules: "## Правила",
    seats: "## Кой седи на масата",
    closed: "## Масата е затворена",
    turn: "## Ход ",
    no_maker: "производител: не се знае",
    by: "Прави я ",
    kept_by: ", а файлът се води от ",
    end: "Край на ход ",
};

const ENGLISH: Marks = Marks {
    language: Language::English,
    title: "# Table: ",
    question: "## Question",
    rules: "## Rules",
    seats: "## Who sits at the table",
    closed: "## The table is closed",
    turn: "## Turn ",
    no_maker: "maker: not known",
    by: "Created by ",
    kept_by: "; the file is kept by ",
    end: "End of turn ",
};

pub(crate) static ALL: [Marks; 2] = [BULGARIAN, ENGLISH];

impl Marks {
    /// For a table that begins now.
    pub fn now() -> &'static Self {
        let now = desk_words::now();
        ALL.iter().find(|marks| marks.language == now).unwrap_or(&ALL[0])
    }

    /// Of the table that these lines are, by its first one. `None`: they are not a table.
    pub fn of(lines: &[&str]) -> Option<&'static Self> {
        let title = lines.first()?;
        ALL.iter().find(|marks| title.starts_with(marks.title))
    }

    /// Whose table it is, by the line that is written before the question.
    pub fn owner_in<'a>(&self, lines: &[&'a str]) -> Option<&'a str> {
        let before = lines.iter().take_while(|line| **line != self.question);
        let mut names = before
            .filter_map(|line| Some(line.split_once(self.by)?.1.rsplit_once(self.kept_by)?.0));
        names.next().filter(|name| !name.trim().is_empty())
    }

    /// The end of a part, by which the end of a turn is known on disk.
    pub fn end_line(&self, number: u32) -> String {
        format!("{}{number}.", self.end)
    }
}

/// Whether this line ends the turn. A model may put it in bold or leave out the full stop, and
/// may write it in the other language: the turn is over all the same.
pub(crate) fn is_end(line: &str, number: u32) -> bool {
    let bare = line.trim_matches(|c: char| c.is_whitespace() || "*_.„“”\"`".contains(c));
    let bare = bare.to_lowercase();
    ALL.iter().any(|marks| bare == format!("{}{number}", marks.end.to_lowercase()))
}
