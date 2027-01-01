//! The form of the proposals: what fits, and what is said about what does not.

use desk_tasks::{Draft, Fault, Field, LONGEST_PROPOSAL, Place, Problem, read};

const GOOD: &str = "\
Ето какво предлагам. Цел: това тук не се чете.

```
=== ЗАДАЧИ ===
Задача: Каталог
Цел: Прочети тестовия експорт и подготви представителни заявки.
  Включи точни номера, модели с тире и грешки:
  - PRO-123
Резултат: Списък с очаквани продуктови номера

Задача: Класиране
Цел: Промени само логиката за класиране.
Резултат: Разлики в кода
Файл: src/search/ranking.php
Файл: src\\search\\tests
Зависи от: Каталог
Зависи от: #7
Приемане: Тестовете минават
Приемане: Няма промяна извън src/search
=== КРАЙ ===
```
Да започвам ли?
";

fn line(n: usize, fault: Fault) -> Problem {
    Problem { place: Place::Line(n), fault }
}

/// The form with one part changed.
fn with(from: &str, to: &str) -> Vec<Problem> {
    let good = GOOD.replace("номера\n\n", "номера\nПриемане: Поне 20 заявки\n\n");
    assert_eq!(read(&good).problems, []);
    assert_eq!(good.matches(from).count(), 1, "{from}");
    read(&good.replace(from, to)).problems
}

#[test]
fn a_form_in_the_middle_of_an_answer_is_read() {
    let preview = read(GOOD);
    // The first task says nothing about how it is accepted: said at its name.
    assert_eq!(preview.problems, [line(5, Fault::Missing)]);
    assert_eq!(preview.drafts.len(), 2);
    let goal = "Прочети тестовия експорт и подготви представителни заявки.\n\
                Включи точни номера, модели с тире и грешки:\n- PRO-123";
    assert_eq!(preview.drafts[0].goal, goal);
    assert_eq!(
        preview.drafts[1],
        Draft {
            name: "Класиране".into(),
            goal: "Промени само логиката за класиране.".into(),
            expected: "Разлики в кода".into(),
            files: vec!["src/search/ranking.php".into(), r"src\search\tests".into()],
            depends: vec!["Каталог".into(), "#7".into()],
            accept: vec!["Тестовете минават".into(), "Няма промяна извън src/search".into()],
        }
    );
}

#[test]
fn what_does_not_fit_is_said_with_its_line() {
    let mut wrong = vec![];
    // The lines count from the first of the whole answer.
    for (from, to, expected) in [
        (
            "Резултат: Разлики в кода",
            "резултат: Разлики",
            vec![(12, Fault::Missing), (14, Fault::NotOfTheForm)],
        ),
        (
            "Резултат: Разлики в кода",
            "**Резултат:** Р",
            vec![(12, Fault::Missing), (14, Fault::NotOfTheForm)],
        ),
        ("Резултат: Разлики в кода", "Резултат: а\nРезултат: б", vec![(15, Fault::Again)]),
        ("Резултат: Разлики в кода", "Резултат:", vec![(14, Fault::Missing)]),
        ("Резултат: Разлики в кода", "Резултат: а\nпросто текст", vec![(15, Fault::NotOfTheForm)]),
        ("Задача: Класиране", "Задача: Каталог", vec![(12, Fault::SameName)]),
        ("Задача: Класиране", "Задача: #7", vec![(12, Fault::NotOfTheForm), (18, Fault::Circle)]),
        (
            "Задача: Каталог",
            "",
            vec![
                (6, Fault::OutsideATask),
                (7, Fault::NotOfTheForm),
                (8, Fault::NotOfTheForm),
                (9, Fault::OutsideATask),
                (10, Fault::OutsideATask),
                (17, Fault::UnknownTask),
            ],
        ),
        ("Зависи от: Каталог", "Зависи от: Класиране", vec![(17, Fault::Circle)]),
        ("Зависи от: Каталог", "Зависи от: каталог", vec![(17, Fault::UnknownTask)]),
        ("src/search/ranking.php", "../other/a.php", vec![(15, Fault::BadFile)]),
        ("src/search/ranking.php", r"C:\Windows\a.php", vec![(15, Fault::BadFile)]),
        (
            "src/search/ranking.php",
            "\n  още",
            vec![(15, Fault::Missing), (16, Fault::NotOfTheForm)],
        ),
        ("Тестовете минават", "Тестовете\u{1b}[2J", vec![(19, Fault::HiddenSign)]),
        ("Тестовете минават", "\u{202e}назад", vec![(19, Fault::HiddenSign)]),
        ("=== КРАЙ ===", "=== КРАЙ ===\n=== ЗАДАЧИ ===", vec![(22, Fault::Twice)]),
        ("- PRO-123", "=== ЗАДАЧИ ===", vec![]),
    ] {
        let expected: Vec<_> = expected.into_iter().map(|(n, fault)| line(n, fault)).collect();
        if with(from, to) != expected {
            wrong.push(format!("{from} -> {to}: {:?}", with(from, to)));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn an_answer_that_was_cut_off_is_said() {
    let all = Problem { place: Place::All, fault: Fault::NoEnd };
    assert!(with("=== КРАЙ ===", "").contains(&all));
    for (text, fault) in [
        ("", Fault::NoBegin),
        ("Задача: Каталог\nЦел: а", Fault::NoBegin),
        ("=== КРАЙ ===", Fault::NoBegin),
        ("=== ЗАДАЧИ ===\n=== КРАЙ ===", Fault::NoTasks),
    ] {
        assert_eq!(read(text).problems, [Problem { place: Place::All, fault }], "{text}");
    }
}

#[test]
fn a_circle_through_three_is_found_and_a_fork_is_not_one() {
    let task = |name: &str, on: &[&str]| {
        let on: String = on.iter().map(|o| format!("Зависи от: {o}\n")).collect();
        format!("Задача: {name}\nЦел: ц\nРезултат: р\nПриемане: п\n{on}")
    };
    let whole = |tasks: [String; 3]| format!("=== ЗАДАЧИ ===\n{}=== КРАЙ ===", tasks.concat());
    let circle = whole([task("а", &["б"]), task("б", &["в"]), task("в", &["а"])]);
    assert_eq!(read(&circle).problems, [6, 11, 16].map(|n| line(n, Fault::Circle)));
    let fork = whole([task("а", &[]), task("б", &["а"]), task("в", &["а", "б"])]);
    assert_eq!(read(&fork).problems, []);
}

#[test]
fn a_very_long_text_is_not_read_and_a_long_one_is_read_quickly() {
    let long = GOOD.to_owned() + &"а".repeat(1 << 19);
    assert!(long.len() > 1 << 20);
    let preview = read(&long);
    assert_eq!(preview.problems, [Problem { place: Place::All, fault: Fault::TooLong }]);
    assert!(preview.drafts.is_empty());

    // The worst that is read: lines that all are wrong, and tasks that hold each other.
    let begun = std::time::Instant::now();
    let mut wrong = "=== ЗАДАЧИ ===\n".to_owned();
    wrong += &"x\n".repeat((LONGEST_PROPOSAL - 100) / 2);
    assert_eq!(read(&wrong).problems.len(), 100);
    let many = "Задача: а\n".repeat(10_000);
    assert!(read(&format!("=== ЗАДАЧИ ===\n{many}")).problems.len() <= 100);
    println!("{:?}", begun.elapsed());
    assert!(begun.elapsed().as_secs() < 5);
}

/// A command in a proposal is a text like any other: it is kept as it came, for the user to see.
#[test]
fn a_command_stays_a_text() {
    let folder = tempfile::tempdir().unwrap();
    let mark = folder.path().join("ran");
    let command = format!("\"; cmd /c echo x > \"{0}\" & $(New-Item '{0}') `calc`", mark.display());
    let text = format!(
        "=== ЗАДАЧИ ===\nЗадача: а\nЦел: {command}\nРезултат: р\nПриемане: {command}\n=== КРАЙ ==="
    );
    let preview = read(&text);
    assert_eq!(preview.problems, []);
    assert_eq!((&preview.drafts[0].goal, &preview.drafts[0].accept[0]), (&command, &command));
    assert!(!mark.exists());
}

#[test]
fn the_places_of_a_field_are_told_apart() {
    assert_ne!(Field::File(0), Field::File(1));
}

/// Each word of the form in English, beside the Bulgarian one.
const WORDS: [(&str, &str); 8] = [
    ("=== ЗАДАЧИ ===", "=== TASKS ==="),
    ("Задача:", "Task:"),
    ("Цел:", "Goal:"),
    ("Резултат:", "Result:"),
    ("Файл:", "File:"),
    ("Зависи от:", "Depends on:"),
    ("Приемане:", "Accepted when:"),
    ("=== КРАЙ ===", "=== END ==="),
];

/// Only the lines of the form: the first line of `GOOD` has „Цел:“ in its middle.
fn in_english(text: &str, of: impl Fn(usize) -> bool) -> String {
    let line = |(n, line): (usize, &str)| {
        let word = WORDS.iter().find(|(bulgarian, _)| line.starts_with(bulgarian));
        match word.filter(|_| of(n)) {
            Some((bulgarian, english)) => line.replacen(bulgarian, english, 1),
            None => line.into(),
        }
    };
    text.lines().enumerate().map(line).collect::<Vec<_>>().join("\n")
}

#[test]
fn both_languages_are_read_and_a_mixed_one_too() {
    let whole = read(GOOD);
    let english = in_english(GOOD, |_| true);
    assert!(english.contains("=== TASKS ===\nTask: Каталог\nGoal: Прочети"), "{english}");
    assert_eq!(read(&english), whole);
    for part in 0..2 {
        assert_eq!(read(&in_english(GOOD, |n| n % 2 == part)), whole);
    }
    // Every line alone, and every line but one.
    for one in 0..GOOD.lines().count() {
        assert_eq!(read(&in_english(GOOD, |n| n == one)), whole);
        assert_eq!(read(&in_english(GOOD, |n| n != one)), whole);
    }
}

#[test]
fn the_faults_are_the_same_in_english() {
    for (from, to, fault) in [
        ("Result: Разлики в кода", "result: a", line(13, Fault::NotOfTheForm)),
        ("Result: Разлики в кода", "Result: a\nРезултат: б", line(14, Fault::Again)),
        ("Task: Класиране", "Task: Каталог", line(11, Fault::SameName)),
        ("=== END ===", "=== END ===\n=== ЗАДАЧИ ===", line(21, Fault::Twice)),
        ("=== END ===", "", Problem { place: Place::All, fault: Fault::NoEnd }),
        ("=== TASKS ===", "TASKS", Problem { place: Place::All, fault: Fault::NoBegin }),
    ] {
        let english = in_english(GOOD, |_| true);
        assert_eq!(english.matches(from).count(), 1, "{from}");
        let problems = read(&english.replace(from, to)).problems;
        assert!(problems.contains(&fault), "{from} -> {to}: {problems:?}");
    }
}
