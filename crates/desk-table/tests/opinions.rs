//! One question to several at once. Whoever is asked here is a line of this test: no client is started and no
//! model is asked.
use desk_table::{COVER, Now, Project, Seat, Session, TableError, Tables, Who, Why};
use desk_words::Language::{Bulgarian, English};
use desk_words::in_language;
use std::fs;
use std::path::{Path, PathBuf};

const NOW: Now = Now { year: 2026, month: 12, day: 31, hour: 12, minute: 5 };
const P: i64 = 7;
const CLAUDE: i64 = 1;
const CODEX: i64 = 2;
const QUESTION: &str = "Къде да пазим цените?";

struct Trial {
    _dir: tempfile::TempDir,
    data: PathBuf,
    project: PathBuf,
    tables: Tables,
}

fn session(number: i64, name: &str, program: &str, maker: &str) -> Session {
    Session {
        number,
        project: P,
        name: Some(name.into()),
        program: program.into(),
        account: "Служебен".into(),
        maker: Some(maker.into()),
        writes: true,
    }
}

fn model(name: &str, maker: Option<&str>) -> Who {
    Who::Model(Seat {
        name: name.into(),
        program: "Ollama".into(),
        account: "ключ 1".into(),
        maker: maker.map(Into::into),
    })
}

fn open(data: &Path, project: &Path) -> Tables {
    let mut tables = Tables::open(data, "Петър").unwrap();
    tables.set_projects(vec![Project { number: P, folder: project.into() }]);
    tables.set_sessions(vec![
        session(CLAUDE, "Сесия 1", "Claude Code", "Anthropic"),
        session(CODEX, "Сесия 2", "Codex", "OpenAI"),
        session(3, "Сесия 3", "Claude Code", "Anthropic"),
    ]);
    tables
}

/// Everything that lies in a folder, name and content.
fn all_files(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut all = vec![];
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            all.extend(all_files(&path));
        } else {
            all.push((path.clone(), fs::read(path).unwrap()));
        }
    }
    all
}

fn holds(bytes: &[u8], word: &str) -> bool {
    let wide: Vec<u8> = word.encode_utf16().flat_map(u16::to_le_bytes).collect();
    [word.as_bytes(), &wide].iter().any(|word| bytes.windows(word.len()).any(|w| w == *word))
}

impl Trial {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let (data, project) = (dir.path().join("data"), dir.path().join("проект"));
        fs::create_dir(&project).unwrap();
        let tables = open(&data, &project);
        Self { _dir: dir, data, project, tables }
    }

    fn restart(&mut self) {
        self.tables = open(&self.data, &self.project);
    }

    fn begin(&mut self, whom: &[Who]) -> u64 {
        self.tables.begin_opinions(P, QUESTION, whom).unwrap()
    }

    fn answer(&mut self, id: u64, seat: usize, text: &str) {
        self.tables.ask_for_opinion(id, seat).unwrap();
        self.tables.opinion_given(id, seat, Some(format!("turn-{seat}"))).unwrap();
        self.tables.opinion_answered(id, seat, text, false).unwrap();
    }

    /// Two sessions and a model, each with a word of its own.
    fn three(&mut self) -> u64 {
        let id = self.begin(&[
            Who::Session(CLAUDE),
            Who::Session(CODEX),
            model("glm-5.3", Some("Z.ai")),
        ]);
        self.answer(
            id,
            0,
            "Като Claude Opus 5.6 казвам: ябълка.\n\nПрепоръка: в базата\nРиск: стара цена",
        );
        self.answer(id, 1, "Аз, Codex на OpenAI, казвам: круша.");
        self.answer(id, 2, "GLM казва: слива.");
        id
    }

    /// The letter that this one got, found by its word.
    fn letter_of(&self, id: u64, word: &str) -> usize {
        let all = self.tables.look_at_opinions(id).unwrap().opinions.unwrap();
        all.iter().position(|one| one.text.contains(word)).unwrap()
    }

    fn states(&self, id: u64) -> Vec<(&'static str, Option<Why>)> {
        let view = self.tables.look_at_opinions(id).unwrap();
        view.asked.iter().map(|one| (one.state, one.why)).collect()
    }
}

macro_rules! refused {
    ($what:expr, $why:pat) => {
        match $what {
            Err($why) => {}
            other => panic!("{other:?}"),
        }
    };
}

#[test]
fn until_the_last_has_ended_no_word_of_an_answer_is_anywhere() {
    let mut t = Trial::new();
    let id = t.begin(&[Who::Session(CLAUDE), Who::Session(CODEX), model("glm-5.3", None)]);
    let words = ["ябълка", "круша", "слива"];
    let mut given = vec![];
    for (seat, word) in words.iter().enumerate() {
        given.push(t.tables.ask_for_opinion(id, seat).unwrap());
        t.tables.opinion_given(id, seat, None).unwrap();
        if seat < 2 {
            t.tables.opinion_answered(id, seat, word, false).unwrap();
        }
    }
    assert!(given.iter().all(|text| *text == given[0]), "one text for all");
    for other in ["Claude", "Codex", "glm", "Сесия", "ябълка", "круша"] {
        assert!(!given[2].contains(other), "{other}");
    }
    let view = t.tables.look_at_opinions(id).unwrap();
    assert!(view.opinions.is_none());
    let said = format!("{view:?} {:?}", t.tables.list_opinions(P));
    assert!(!words.iter().any(|word| said.contains(word)));
    refused!(t.tables.show_names(id), TableError::Awaited);
    refused!(t.tables.choose_opinion(id, None), TableError::Awaited);
    refused!(t.tables.write_opinions(id, NOW), TableError::Awaited);
    refused!(t.tables.ask_to_compare(id, &model("mimo", None), "c"), TableError::Awaited);
    assert!(all_files(&t.project).is_empty(), "nothing in the project, not even the question");

    t.tables.opinion_answered(id, 2, "слива", false).unwrap();
    assert_eq!(t.tables.look_at_opinions(id).unwrap().opinions.unwrap().len(), 3);
    assert!(all_files(&t.project).is_empty());
    let kept = all_files(&t.data);
    assert!(kept.iter().any(|(path, _)| path.extension().is_some_and(|e| e == "sealed")));
    for (path, bytes) in kept {
        for word in words.iter().chain(&[QUESTION, "Claude", "glm"]) {
            assert!(!holds(&bytes, word), "{word} in {}", path.display());
        }
    }
}

#[test]
fn it_is_there_after_a_restart_with_the_same_letters() {
    let mut t = Trial::new();
    let id = t.three();
    let before = t.tables.look_at_opinions(id).unwrap();
    t.restart();
    assert_eq!(t.tables.look_at_opinions(id).unwrap(), before);
    assert_eq!(t.tables.list_opinions(P)[0].title, QUESTION);
    assert!(t.tables.list_opinions(8).is_empty());
}

#[test]
fn nothing_goes_twice() {
    let mut t = Trial::new();
    let id = t.begin(&[Who::Session(CLAUDE), model("glm-5.3", None), model("glm-5.3", None)]);
    assert_eq!(t.states(id).len(), 2, "the same one twice is one");
    t.tables.ask_for_opinion(id, 1).unwrap();
    refused!(t.tables.ask_for_opinion(id, 1), TableError::UnderWay);
    t.tables.opinion_given(id, 1, None).unwrap();
    refused!(t.tables.ask_for_opinion(id, 1), TableError::UnderWay);
    t.tables.opinion_answered(id, 1, "слива", false).unwrap();
    refused!(t.tables.ask_for_opinion(id, 1), TableError::UnderWay);
    refused!(t.tables.opinion_answered(id, 1, "друго", false), TableError::SeatEnded);
    refused!(t.tables.opinion_answered(id, 0, "рано", false), TableError::NoTurn);
}

#[test]
fn a_restart_in_each_state_sends_nothing_again() {
    let mut t = Trial::new();
    let id = t.begin(&[
        Who::Session(CLAUDE),
        Who::Session(CODEX),
        Who::Session(3),
        model("glm-5.3", None),
        model("mimo", None),
    ]);
    t.tables.ask_for_opinion(id, 1).unwrap();
    t.tables.ask_for_opinion(id, 2).unwrap();
    t.tables.opinion_given(id, 2, Some("turn-9".into())).unwrap();
    t.tables.ask_for_opinion(id, 3).unwrap();
    t.restart();
    let not_asked = ("ended", Some(Why::NotAsked));
    let lost = ("ended", Some(Why::Lost));
    assert_eq!(t.states(id), [not_asked, ("goes", None), ("asked", None), lost, not_asked]);
    let view = t.tables.look_at_opinions(id).unwrap();
    assert_eq!(view.asked[2].turn.as_deref(), Some("turn-9"), "its answer can still be read");
    for seat in 0..5 {
        assert!(t.tables.ask_for_opinion(id, seat).is_err(), "{seat}");
    }
    t.tables.opinion_answered(id, 2, "ябълка", false).unwrap();
    t.tables.opinion_ended(id, 1, Why::Left).unwrap();
    let view = t.tables.look_at_opinions(id).unwrap();
    assert_eq!(view.opinions.unwrap().len(), 1);
    refused!(t.tables.ask_to_compare(id, &model("mimo", None), "c"), TableError::FewSeats);
    refused!(t.tables.opinion_answered(id, 1, "късно", false), TableError::SeatEnded);
}

#[test]
fn an_answer_faster_than_the_word_that_it_was_given_stays() {
    let mut t = Trial::new();
    let id = t.begin(&[model("glm-5.3", None), model("mimo", None)]);
    t.tables.ask_for_opinion(id, 0).unwrap();
    t.tables.opinion_answered(id, 0, "слива", true).unwrap();
    t.tables.opinion_given(id, 0, Some("late".into())).unwrap();
    assert_eq!(t.states(id)[0].0, "answered");
    t.tables.ask_for_opinion(id, 1).unwrap();
    t.tables.opinion_ended(id, 1, Why::Limit).unwrap();
    t.tables.opinion_given(id, 1, None).unwrap();
    let view = t.tables.look_at_opinions(id).unwrap();
    assert!(view.opinions.unwrap()[0].cut);
    assert_eq!(view.asked[1].why, Some(Why::Limit));
}

#[test]
fn when_nobody_answers_it_opens_with_nothing() {
    let mut t = Trial::new();
    let id = t.begin(&[Who::Session(CLAUDE), Who::Session(CODEX)]);
    t.tables.opinion_ended(id, 0, Why::NotSent).unwrap();
    t.tables.opinion_ended(id, 1, Why::Left).unwrap();
    assert_eq!(t.tables.look_at_opinions(id).unwrap().opinions, Some(vec![]));
    refused!(t.tables.write_opinions(id, NOW), TableError::NothingThere);
    assert!(all_files(&t.project).is_empty());
}

#[test]
fn the_names_are_hidden_until_he_chooses_and_then_shown_for_good() {
    let mut t = Trial::new();
    let id = t.three();
    let view = t.tables.look_at_opinions(id).unwrap();
    let opinions = view.opinions.unwrap();
    for one in &opinions {
        assert!(one.text.contains(COVER) && one.covered > 0 && one.who.is_none());
        for name in ["Claude", "Opus", "Codex", "OpenAI", "GLM"] {
            assert!(!one.text.contains(name), "{}", one.text);
        }
    }
    let letters: Vec<_> = opinions.iter().map(|one| one.letter).collect();
    assert_eq!(letters, ["А", "Б", "В"]);
    let apple = t.letter_of(id, "ябълка");
    assert_eq!(opinions[apple].recommends.as_deref(), Some("в базата"));
    assert_eq!(opinions[apple].risk.as_deref(), Some("стара цена"));

    refused!(t.tables.choose_opinion(id, Some(3)), TableError::NoSession);
    t.tables.choose_opinion(id, Some(apple)).unwrap();
    t.restart();
    let view = t.tables.look_at_opinions(id).unwrap();
    let opinions = view.opinions.unwrap();
    assert!(view.named && view.decided && view.chosen == Some(apple));
    assert_eq!(opinions[apple].who, Some(0));
    assert!(opinions[apple].text.starts_with("Като Claude Opus 5.6"), "the answer was not changed");
}

#[test]
fn a_name_in_the_question_itself_is_not_covered() {
    let mut t = Trial::new();
    let whom = [Who::Session(CLAUDE), Who::Session(CODEX)];
    let question = "Кой да пише, Codex или друг?";
    assert_eq!(
        t.tables.names_in_question(P, question, &whom).unwrap(),
        ["Codex"],
        "before it goes"
    );
    assert!(t.tables.names_in_question(P, QUESTION, &whom).unwrap().is_empty());
    let id = t.tables.begin_opinions(P, question, &whom).unwrap();
    t.answer(id, 0, "Аз съм Claude. Нека е Codex.");
    t.answer(id, 1, "Нека е Codex.");
    let view = t.tables.look_at_opinions(id).unwrap();
    assert_eq!(view.uncovered, ["Codex"]);
    let texts: Vec<_> = view.opinions.unwrap().into_iter().map(|one| one.text).collect();
    assert!(texts.contains(&format!("Аз съм {COVER}. Нека е Codex.")), "{texts:?}");
}

#[test]
fn another_maker_compares_only_where_he_has_allowed_it() {
    let mut t = Trial::new();
    let id = t.three();
    let by = model("mimo", Some("Xiaomi"));
    refused!(t.tables.comparison_text(id, &by), TableError::Makers);
    refused!(t.tables.ask_to_compare(id, &by, "c"), TableError::Makers);
    assert!(t.tables.look_at_opinions(id).unwrap().comparison.is_none());
    t.tables.allow(P, true).unwrap();
    assert!(t.tables.ask_to_compare(id, &by, "c").is_ok());

    // All of one maker, and so is the one that compares. One that is not known may be another.
    let mut t = Trial::new();
    let id = t.begin(&[Who::Session(CLAUDE), Who::Session(3)]);
    t.answer(id, 0, "ябълка");
    t.answer(id, 1, "круша");
    refused!(t.tables.comparison_text(id, &model("някой", None)), TableError::Makers);
    refused!(t.tables.comparison_text(id, &Who::Session(CODEX)), TableError::Makers);
    assert!(t.tables.comparison_text(id, &Who::Session(3)).is_ok());

    // A model of the same maker at the service is another place: what a session quotes of the project goes there.
    let mut t = Trial::new();
    let id = t.begin(&[Who::Session(CODEX), model("gpt-oss:120b", Some("OpenAI"))]);
    t.answer(id, 0, "ябълка");
    t.answer(id, 1, "круша");
    let by = model("gpt-oss:20b", Some("OpenAI"));
    refused!(t.tables.comparison_text(id, &by), TableError::Makers);
    assert!(t.tables.comparison_text(id, &Who::Session(CODEX)).is_ok(), "it comes to the program");
    let id =
        t.begin(&[model("gpt-oss:20b", Some("OpenAI")), model("gpt-oss:120b", Some("OpenAI"))]);
    t.answer(id, 0, "ябълка");
    t.answer(id, 1, "круша");
    assert!(t.tables.comparison_text(id, &by).is_ok(), "both are there already");

    // Of nobody here the maker is known: they may be three.
    let mut t = Trial::new();
    let id = t.begin(&[model("един", None), model("друг", None)]);
    t.answer(id, 0, "ябълка");
    t.answer(id, 1, "круша");
    refused!(t.tables.comparison_text(id, &model("трети", None)), TableError::Makers);
}

#[test]
fn the_letters_do_not_follow_the_order_of_the_seats() {
    let mut t = Trial::new();
    let mut seen = std::collections::BTreeSet::new();
    // By chance all the same once in 2^39.
    for _ in 0..40 {
        let id = t.begin(&[Who::Session(CLAUDE), Who::Session(CODEX)]);
        t.answer(id, 0, "ябълка");
        t.answer(id, 1, "круша");
        seen.insert(t.letter_of(id, "ябълка"));
    }
    assert_eq!(seen.len(), 2);
}

#[test]
fn whoever_compares_gets_letters_and_its_quotations_are_looked_up() {
    let mut t = Trial::new();
    let id = t.three();
    t.tables.allow(P, true).unwrap();
    let by = model("mimo-v2.6", Some("Xiaomi"));
    let text = t.tables.ask_to_compare(id, &by, "one").unwrap();
    refused!(t.tables.ask_to_compare(id, &by, "two"), TableError::UnderWay);
    for name in ["Claude", "Codex", "OpenAI", "GLM", "Сесия", "Ollama", "mimo"] {
        assert!(!text.contains(name), "{name}");
    }
    for part in [QUESTION, "Мнение А:", "Мнение В:", "ябълка", "круша", "слива"]
    {
        assert!(text.contains(part), "{part}");
    }
    // Every line of an answer is a quotation, so it cannot pass for a line of ours.
    assert!(text.lines().any(|line| line.starts_with("> ") && line.contains("ябълка")));

    let letters = ["А", "Б", "В"];
    let apple = letters[t.letter_of(id, "ябълка")];
    let pear = letters[t.letter_of(id, "круша")];
    let answer = format!(
        "## Съгласни са\n- няма\n\n## Противоречат си\n- {apple}, {pear}: кое | {apple}: „казвам: ябълка“ | {pear}: „казвам: банан“\n\n\
         ## Риск, видян само от един\n- {apple}: цената | {apple}: „стара цена“\n\n## Какво препоръчва всеки\n- {apple}: базата"
    );
    t.tables.comparison_given(id, "one", None).unwrap();
    t.tables.compared(id, "one", &answer, false).unwrap();
    t.restart();
    let compared = t.tables.look_at_opinions(id).unwrap().comparison.unwrap();
    let parts = compared.parts.unwrap();
    let found: Vec<_> = parts[1][0].quotes.iter().map(|quote| quote.found).collect();
    assert_eq!(found, [true, false], "the second was invented");
    assert!(parts[2][0].quotes[0].found && parts[3][0].quotes.is_empty());

    // Another one in its place, which does not keep to the form: shown as it came.
    t.tables.ask_to_compare(id, &by, "two").unwrap();
    t.tables.compared(id, "two", "Всички са прави.", false).unwrap();
    let compared = t.tables.look_at_opinions(id).unwrap().comparison.unwrap();
    assert_eq!((compared.text.as_deref(), compared.parts), (Some("Всички са прави."), None));

    t.tables.ask_to_compare(id, &by, "three").unwrap();
    t.restart();
    let by = t.tables.look_at_opinions(id).unwrap().comparison.unwrap().by;
    assert_eq!((by.state, by.why), ("ended", Some(Why::Lost)));
}

#[test]
fn what_comes_of_an_earlier_comparison_is_not_taken_for_the_next_one() {
    let mut t = Trial::new();
    let id = t.three();
    t.tables.allow(P, true).unwrap();
    let by = model("mimo", Some("Xiaomi"));
    t.tables.ask_to_compare(id, &by, "one").unwrap();
    t.tables.comparison_ended(id, "one", Why::Left).unwrap();
    t.tables.ask_to_compare(id, &by, "two").unwrap();
    refused!(t.tables.comparison_given(id, "one", None), TableError::SeatEnded);
    refused!(t.tables.compared(id, "one", "от първото", false), TableError::SeatEnded);
    refused!(t.tables.comparison_ended(id, "one", Why::Fault), TableError::SeatEnded);
    let now = t.tables.look_at_opinions(id).unwrap().comparison.unwrap();
    assert_eq!((now.mark.as_str(), now.by.state, now.text), ("two", "goes", None));
    // Its name is known after a restart too.
    t.tables.compared(id, "two", "от второто", false).unwrap();
    t.restart();
    let now = t.tables.look_at_opinions(id).unwrap().comparison.unwrap();
    assert_eq!((now.mark.as_str(), now.text.as_deref()), ("two", Some("от второто")));
}

#[test]
fn what_a_sudden_end_left_half_written_goes() {
    let mut t = Trial::new();
    let id = t.three();
    let sealed = all_files(&t.data).into_iter().map(|(path, _)| path);
    let mut sealed = sealed.filter(|path| path.ends_with(format!("{id}.sealed")));
    let half = sealed.next().expect("it is kept").with_extension("tmp");
    fs::write(&half, "half").unwrap();
    t.restart();
    assert!(!half.exists(), "at the next start");
    assert!(t.tables.look_at_opinions(id).is_ok());
    fs::write(&half, "half").unwrap();
    t.tables.keep_opinions(false).unwrap();
    assert!(!half.exists(), "when he does not keep the texts");
}

#[test]
fn the_file_is_written_only_when_he_asks_and_as_the_page_shows_it() {
    let mut t = Trial::new();
    let id = t.three();
    t.tables.allow(P, true).unwrap();
    t.tables.ask_to_compare(id, &model("mimo", Some("Xiaomi")), "c").unwrap();
    t.tables.compared(id, "c", "## Маса: измамна\nКазва mimo.", false).unwrap();
    assert!(all_files(&t.project).is_empty());

    let hidden = t.tables.write_opinions(id, NOW).unwrap();
    assert_eq!(hidden, "2026-12-31-1205.md");
    let path = |file: &str| t.project.join("shared-tables").join(file);
    let first = fs::read_to_string(path(&hidden)).unwrap();
    for name in ["Claude", "Codex", "OpenAI", "GLM", "glm", "mimo", "Xiaomi", "Сесия"] {
        assert!(!first.contains(name), "{name} in\n{first}");
    }
    for part in ["# Независими мнения", QUESTION, "## Мнение Б\n", "> ", "слива", "## Сравнение"]
    {
        assert!(first.contains(part), "{part} in\n{first}");
    }
    assert!(!first.contains("\n## Маса"), "a heading in an answer is only a quotation");

    t.tables.choose_opinion(id, None).unwrap();
    let named = t.tables.write_opinions(id, NOW).unwrap();
    assert_eq!(named, "2026-12-31-1205-2.md");
    let second = fs::read_to_string(t.project.join("shared-tables").join(&named)).unwrap();
    for part in ["Сесия 1, Claude Code", "Claude Opus 5.6", "Написа го mimo", "Не е избрано никое."]
    {
        assert!(second.contains(part), "{part} in\n{second}");
    }
    let still = fs::read_to_string(t.project.join("shared-tables").join(&hidden)).unwrap();
    assert_eq!(still, first, "the first never gets the names");
    assert!(t.tables.list(P).unwrap().is_empty(), "it is no table");
    assert_eq!(t.tables.look_at_opinions(id).unwrap().file.as_deref(), Some(named.as_str()));
}

#[test]
fn texts_that_are_not_to_be_kept_live_as_long_as_the_program() {
    let mut t = Trial::new();
    let kept = t.three();
    let sealed = |t: &Trial| all_files(&t.data.join("opinions")).len();
    assert_eq!(sealed(&t), 1);
    t.tables.keep_opinions(false).unwrap();
    assert_eq!(sealed(&t), 0, "also those from before");
    let id = t.three();
    assert_eq!(sealed(&t), 0);
    assert!(t.tables.look_at_opinions(kept).is_ok() && t.tables.look_at_opinions(id).is_ok());
    t.tables.keep_opinions(true).unwrap();
    assert_eq!(sealed(&t), 2);
    t.tables.keep_opinions(false).unwrap();
    t.restart();
    assert!(t.tables.list_opinions(P).is_empty());
}

#[test]
fn what_is_taken_out_is_gone_from_the_disk() {
    let mut t = Trial::new();
    let (first, second) = (t.three(), t.three());
    assert!(second > first);
    assert_eq!(t.tables.list_opinions(P)[0].id, second, "the newest first");
    t.tables.forget_opinions(first).unwrap();
    refused!(t.tables.look_at_opinions(first), TableError::NoOpinions);
    t.tables.forget_project(P).unwrap();
    t.restart();
    assert!(t.tables.list_opinions(P).is_empty());
    assert!(all_files(&t.data.join("opinions")).is_empty());
}

#[test]
fn a_damaged_file_is_counted_and_left() {
    let mut t = Trial::new();
    let id = t.three();
    let file = t.data.join("opinions").join(format!("{id}.sealed"));
    fs::write(&file, b"not ours").unwrap();
    t.restart();
    assert_eq!((t.tables.list_opinions(P).len(), t.tables.unread_opinions()), (0, 1));
    assert_eq!(fs::read(&file).unwrap(), b"not ours");
}

#[test]
fn when_the_disk_refuses_nothing_is_sent_and_nothing_that_came_is_lost() {
    let mut t = Trial::new();
    let id = t.begin(&[Who::Session(CLAUDE), model("glm-5.3", None)]);
    t.tables.ask_for_opinion(id, 0).unwrap();
    // A folder where the unfinished file has to stand.
    let in_the_way = t.data.join("opinions").join(format!("{id}.tmp"));
    fs::create_dir(&in_the_way).unwrap();
    refused!(t.tables.ask_for_opinion(id, 1), TableError::Kept(_));
    assert_eq!(t.states(id)[1].0, "waits", "it can be asked when the disk is well again");
    refused!(t.tables.opinion_answered(id, 0, "ябълка", false), TableError::Kept(_));
    assert_eq!(t.states(id)[0].0, "answered");
    fs::remove_dir(&in_the_way).unwrap();
    t.answer(id, 1, "слива");
    t.restart();
    assert_eq!(t.tables.look_at_opinions(id).unwrap().opinions.unwrap().len(), 2);
}

#[test]
fn it_refuses_what_cannot_be_asked() {
    let mut t = Trial::new();
    let two = [Who::Session(CLAUDE), Who::Session(CODEX)];
    refused!(t.tables.begin_opinions(P, " \n", &two), TableError::NoQuestion);
    refused!(t.tables.begin_opinions(8, QUESTION, &two), TableError::NoProject);
    refused!(t.tables.begin_opinions(P, QUESTION, &two[..1]), TableError::FewSeats);
    refused!(t.tables.begin_opinions(P, QUESTION, &[Who::Session(99)]), TableError::NoSession);
    let many: Vec<_> = (0..9).map(|n| model(&format!("m{n}"), None)).collect();
    refused!(t.tables.begin_opinions(P, QUESTION, &many), TableError::ManySeats);
}

#[test]
fn it_stays_in_the_language_in_which_it_was_begun() {
    let mut t = Trial::new();
    let id = in_language(English, || t.begin(&[Who::Session(CLAUDE), Who::Session(CODEX)]));
    in_language(Bulgarian, || {
        let text = t.tables.ask_for_opinion(id, 0).unwrap();
        assert!(text.starts_with("I want your own opinion") && text.contains("Recommendation:"));
        t.tables.opinion_answered(id, 0, "Apple. Recommendation: none", false).unwrap();
        t.answer(id, 1, "Pear");
        assert_eq!(t.tables.look_at_opinions(id).unwrap().opinions.unwrap()[1].letter, "B");
        let file = t.tables.write_opinions(id, NOW).unwrap();
        let written = fs::read_to_string(t.project.join("shared-tables").join(file)).unwrap();
        assert!(written.starts_with("# Independent opinions\n") && written.contains("31 December"));
    });
}
