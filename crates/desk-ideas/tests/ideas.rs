//! What the user has: his ideas in the program and in a file of a project, over a restart and with
//! somebody else writing there.
#![cfg(windows)]

use desk_files::Root;
use desk_ideas::{Draft, FILE, Fault, Ideas, Item, LONGEST, Projects, Put, Why};
use std::cell::Cell;
use std::fs;
use std::path::PathBuf;

const AT: &str = "2026-12-31 14:05";
const SHOP: i64 = 1;
const MAGAZINE: i64 = 2;

struct Place {
    all: tempfile::TempDir,
    unsaved: Cell<bool>,
}

impl Projects for Place {
    fn root(&self, project: i64) -> Result<Root, Why> {
        Ok(Root::open(&self.folder(project))?)
    }

    fn is_unsaved(&self, _: i64, _: &str) -> bool {
        self.unsaved.get()
    }
}

impl Place {
    fn new() -> (Self, Ideas) {
        let place = Self { all: tempfile::tempdir().unwrap(), unsaved: Cell::new(false) };
        fs::create_dir(place.data()).unwrap();
        for project in [SHOP, MAGAZINE] {
            fs::create_dir(place.folder(project)).unwrap();
        }
        let ideas = Ideas::new(&place.data());
        (place, ideas)
    }

    fn data(&self) -> PathBuf {
        self.all.path().join("данни")
    }

    fn folder(&self, project: i64) -> PathBuf {
        self.all.path().join(format!("проект {project}"))
    }

    fn text(&self, file: &str) -> String {
        fs::read_to_string(self.folder(SHOP).join(file)).unwrap()
    }
}

fn texts(ideas: &Ideas) -> Vec<String> {
    ideas.kept().unwrap().ideas.into_iter().map(|idea| idea.item.text).collect()
}

fn item(text: &str) -> Item {
    Item { at: AT.into(), text: text.into() }
}

/// As the page does it: kept here, and then into the file.
fn put(ideas: &Ideas, place: &Place, project: i64, at: &str, text: &str) -> Result<Put, Fault> {
    let number = ideas.add(Some(project), at, text, true)?;
    ideas.to_file(place, project, Some(number))
}

fn there(file: &str) -> Put {
    Put { file: Some(file.into()), why: None }
}

#[test]
fn the_first_idea_asks_nothing_and_makes_no_file_in_the_project() {
    let (place, ideas) = Place::new();
    assert!(
        ideas.kept().unwrap().ideas.is_empty() && fs::read_dir(place.data()).unwrap().count() == 0
    );
    assert_eq!(put(&ideas, &place, SHOP, AT, " една \r\nс ред "), Ok(Put::default()));
    ideas.add(None, AT, "за никой проект", true).unwrap();
    assert_eq!(fs::read_dir(place.folder(SHOP)).unwrap().count(), 0);
    // After a restart.
    let again = Ideas::new(&place.data());
    assert_eq!(texts(&again), ["една \nс ред", "за никой проект"]);
    assert_eq!(again.in_file(&place, SHOP), Ok(None));
}

#[test]
fn what_is_no_idea_is_refused_and_nothing_is_written() {
    let (place, ideas) = Place::new();
    let long = "ж".repeat(LONGEST + 1);
    for (at, text, fault) in
        [(AT, " \n ", Fault::Empty), (AT, &*long, Fault::TooLong), ("вчера", "а", Fault::BadHour)]
    {
        assert_eq!(ideas.add(None, at, text, true), Err(fault));
    }
    assert!(!place.data().join(FILE).exists());
    assert!(ideas.add(None, AT, &long[2..], true).is_ok(), "as long as may be");
}

#[test]
fn a_file_that_he_has_already_gets_them_at_its_end_and_keeps_its_own() {
    let (place, ideas) = Place::new();
    let own = "тук ще записвам идеите които имам\r\nбез край на реда";
    fs::write(place.folder(SHOP).join("нови идеи.md"), own).unwrap();
    put(&ideas, &place, SHOP, AT, "отпреди").unwrap();
    put(&ideas, &place, MAGAZINE, AT, "на другия").unwrap();
    assert_eq!(ideas.keep_in(&place, SHOP, "нови идеи.md", false), Ok(there("нови идеи.md")));
    assert_eq!(put(&ideas, &place, SHOP, "2027-01-01 00:00", "нова"), Ok(there("нови идеи.md")));
    let wanted = format!("{own}\r\n- {AT} · отпреди\r\n- 2027-01-01 00:00 · нова\r\n");
    assert_eq!(place.text("нови идеи.md"), wanted);
    assert_eq!(texts(&ideas), ["на другия"], "they are in one place only");

    let seen = ideas.in_file(&place, SHOP).unwrap().unwrap();
    assert!(seen.other && seen.items.len() == 2);
    ideas.remove_from_file(&place, SHOP, &item("отпреди")).unwrap();
    assert_eq!(ideas.remove_from_file(&place, SHOP, &item("отпреди")), Err(Fault::Changed));
    assert_eq!(place.text("нови идеи.md"), wanted.replace(&format!("- {AT} · отпреди\r\n"), ""));

    // The file is his: only the new ones stay here.
    ideas.keep_here(SHOP).unwrap();
    assert_eq!(put(&ideas, &place, SHOP, AT, "вече тук"), Ok(Put::default()));
    assert!(!place.text("нови идеи.md").contains("вече тук"));
}

#[test]
fn a_new_file_replaces_none() {
    let (place, ideas) = Place::new();
    fs::write(place.folder(SHOP).join("идеи.md"), "чужд").unwrap();
    assert_eq!(ideas.keep_in(&place, SHOP, "идеи.md", true), Err(Fault::File { why: Why::Taken }));
    assert_eq!(place.text("идеи.md"), "чужд");
    assert!(ideas.kept().unwrap().files.is_empty());
    assert_eq!(ideas.keep_in(&place, SHOP, "няма.md", false), Err(Fault::File { why: Why::Gone }));
    assert_eq!(ideas.keep_in(&place, SHOP, "ideas.md", true), Ok(there("ideas.md")));
    assert_eq!(place.text("ideas.md"), "");
}

#[test]
fn what_the_file_does_not_take_stays_here_with_its_reason_until_he_tries_again() {
    let (place, ideas) = Place::new();
    ideas.keep_in(&place, SHOP, "идеи.md", true).unwrap();
    let file = place.folder(SHOP).join("идеи.md");
    let refused = |why| Ok(Put { file: Some("идеи.md".into()), why: Some(why) });

    place.unsaved.set(true);
    assert_eq!(put(&ideas, &place, SHOP, AT, "отворен"), refused(Why::Unsaved));
    place.unsaved.set(false);
    fs::remove_file(&file).unwrap();
    assert_eq!(put(&ideas, &place, SHOP, AT, "без файл"), refused(Why::Gone));
    fs::rename(place.folder(SHOP), place.all.path().join("другаде")).unwrap();
    assert_eq!(put(&ideas, &place, SHOP, AT, "без папка"), refused(Why::Gone));
    fs::rename(place.all.path().join("другаде"), place.folder(SHOP)).unwrap();

    // A new one that goes in takes none of these along.
    fs::write(&file, "").unwrap();
    assert_eq!(put(&ideas, &place, SHOP, AT, "влиза"), Ok(there("идеи.md")));
    assert_eq!(place.text("идеи.md"), format!("- {AT} · влиза\n"));
    let whys: Vec<_> = ideas.kept().unwrap().ideas.into_iter().map(|idea| idea.why).collect();
    assert_eq!(whys, [Some(Why::Unsaved), Some(Why::Gone), Some(Why::Gone)]);
    assert_eq!(ideas.to_file(&place, SHOP, None), Ok(there("идеи.md")));
    assert!(texts(&ideas).is_empty());
    assert_eq!(place.text("идеи.md").lines().count(), 4);
}

/// As after a sudden end between the file and the program: it is in both.
#[test]
fn an_idea_that_is_in_both_is_not_written_again() {
    let (place, ideas) = Place::new();
    ideas.keep_in(&place, SHOP, "идеи.md", true).unwrap();
    place.unsaved.set(true);
    put(&ideas, &place, SHOP, AT, "в двете").unwrap();
    place.unsaved.set(false);
    let whole = format!("- {AT} · в двете\n");
    fs::write(place.folder(SHOP).join("идеи.md"), &whole).unwrap();
    ideas.to_file(&place, SHOP, None).unwrap();
    assert_eq!((place.text("идеи.md"), texts(&ideas).len()), (whole, 0));
}

#[test]
fn one_that_is_here_is_changed_moved_and_removed() {
    let (place, ideas) = Place::new();
    ideas.keep_in(&place, SHOP, "идеи.md", true).unwrap();
    ideas.add(None, AT, "първа", true).unwrap();
    ideas.add(None, AT, "втора", true).unwrap();
    let [one, two] = [0, 1].map(|n| ideas.kept().unwrap().ideas[n].number);
    ideas.rewrite(one, "друга").unwrap();
    assert_eq!(ideas.rewrite(one, " "), Err(Fault::Empty));
    ideas.give_to(one, Some(SHOP)).unwrap();
    assert_eq!(ideas.to_file(&place, SHOP, Some(one)), Ok(there("идеи.md")));
    assert_eq!(place.text("идеи.md"), format!("- {AT} · друга\n"));
    assert_eq!(ideas.rewrite(one, "късно"), Err(Fault::Changed), "it is in the file now");
    ideas.remove(two).unwrap();
    assert_eq!(ideas.remove(two), Err(Fault::Changed));
    ideas.add(None, AT, "трета", true).unwrap();
    assert!(ideas.kept().unwrap().ideas[0].number > two, "a number is not used again");
}

#[test]
fn of_a_project_that_is_taken_off_the_list_nothing_is_lost() {
    let (place, ideas) = Place::new();
    ideas.keep_in(&place, SHOP, "идеи.md", true).unwrap();
    place.unsaved.set(true);
    put(&ideas, &place, SHOP, AT, "чака").unwrap();
    ideas.keep_draft(Draft { project: Some(SHOP), text: "начало".into() }).unwrap();
    ideas.without_project(SHOP).unwrap();
    let kept = ideas.kept().unwrap();
    assert_eq!((kept.ideas[0].project, kept.ideas[0].why), (None, None));
    assert_eq!(kept.draft, Draft { project: None, text: "начало".into() });
    assert!(kept.files.is_empty() && place.folder(SHOP).join("идеи.md").exists());
}

#[test]
fn what_is_typed_and_not_kept_is_there_after_a_restart_and_leaves_with_the_idea() {
    let (place, ideas) = Place::new();
    let draft = Draft { project: Some(SHOP), text: "половин ид".into() };
    ideas.keep_draft(draft.clone()).unwrap();
    let again = Ideas::new(&place.data());
    assert_eq!(again.kept().unwrap().draft, draft);
    assert!(texts(&again).is_empty(), "it is no idea yet");
    again.add(None, AT, "върната", false).unwrap();
    assert_eq!(again.kept().unwrap().draft, draft, "it came from elsewhere");
    again.add(Some(SHOP), AT, "половин идея", true).unwrap();
    assert_eq!(again.kept().unwrap().draft, Draft::default());
}

#[test]
fn a_damaged_file_or_one_of_a_later_version_is_never_written_over() {
    let (place, ideas) = Place::new();
    let file = place.data().join(FILE);
    for (bytes, fault) in [
        ("", Fault::Damaged),
        ("{\"form\":1,\"ide", Fault::Damaged),
        ("[1]", Fault::Damaged),
        ("{\"form\":2,\"ideas\":7}", Fault::Newer),
    ] {
        fs::write(&file, bytes).unwrap();
        assert_eq!(ideas.kept(), Err(fault.clone()), "{bytes}");
        assert_eq!(ideas.add(None, AT, "нова", true), Err(fault));
        assert_eq!(fs::read_to_string(&file).unwrap(), bytes);
    }
    assert_eq!(ideas.put_aside(), Err(Fault::Newer));
    for n in 1..=2 {
        fs::write(&file, "повреден").unwrap();
        ideas.put_aside().unwrap();
        let aside = place.data().join(format!("ideas.damaged-{n}.json"));
        assert_eq!(fs::read_to_string(aside).unwrap(), "повреден");
    }
    ideas.add(None, AT, "нова", true).unwrap();
    assert_eq!(ideas.put_aside(), Ok(()), "one that opens is not touched");
    assert_eq!(texts(&ideas), ["нова"]);
}

#[test]
fn without_a_right_to_write_he_is_told_and_nothing_half_is_left() {
    let (place, ideas) = Place::new();
    // A folder in the place of the file: Windows gives neither the reading nor the writing.
    fs::create_dir(place.data().join(FILE)).unwrap();
    assert!(matches!(ideas.add(None, AT, "нова", true), Err(Fault::Disk { .. })));
    fs::remove_dir(place.data().join(FILE)).unwrap();
    fs::create_dir(place.data().join("ideas.json.new")).unwrap();
    assert!(matches!(ideas.add(None, AT, "нова", true), Err(Fault::Disk { .. })));
    assert!(texts(&ideas).is_empty());
}
