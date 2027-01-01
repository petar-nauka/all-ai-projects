//! A made-up program that is not Codex gives what happens in its conversation, and a made-up
//! person answers it: with the common part alone, as the bridge of a second panel would do it.

use desk_talk::kept::{Form, Head, Keep, Kept, Record, body};
use desk_talk::{By, Entry, Nothing, Request, Sent, Sheet, Update, Waits};
use serde::Serialize;
use serde_json::{Value, json};

/// What the page of this program is told besides the entries.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
struct Top {
    waiting: usize,
    turn: Option<String>,
}

/// What this program needs to hear the answer: its own name of the request.
struct Asked(String);

#[derive(Default)]
struct Parrot {
    sheet: Sheet<Nothing, String, Asked>,
    /// What the program heard back.
    heard: Vec<(String, bool)>,
}

impl Parrot {
    /// The person answers. This is the only way that the program hears a decision.
    fn decide(&mut self, number: u32, yes: bool) -> Result<(), &'static str> {
        let name = self.sheet.of(number).map(|asked| asked.0.clone()).ok_or("няма такава")?;
        self.heard.push((name, yes));
        self.sheet.settled(number, if yes { Waits::Accepted } else { Waits::Declined });
        Ok(())
    }

    /// What goes to the page now, as the page gets it.
    fn update(&mut self) -> Value {
        let changed = self.sheet.take();
        let top = Top { waiting: self.sheet.waiting(), turn: None };
        let update = Update {
            whole: changed.whole,
            typed: None,
            top: Some(top),
            added: changed.added,
            entries: changed.entries,
        };
        serde_json::to_value(update).unwrap()
    }
}

fn person(text: &str) -> Entry {
    Entry::Person {
        text: text.into(),
        sent: Sent::Yes,
        pictures: vec![],
        skills: vec![],
        files: vec![],
        middle: false,
        mark: None,
    }
}

fn command(number: u32) -> Entry {
    Entry::Request(Request {
        number,
        what: "command".into(),
        reason: Some("Иска да види файловете.".into()),
        command: Some("dir".into()),
        folder: None,
        root: None,
        network: None,
        permissions: None,
        changes: vec![],
        server: None,
        elsewhere: false,
        raw: Value::Null,
        state: Waits::Waiting,
    })
}

const FORM: Form = Form { name: "parrot", first: "parrot-kept 1" };

#[test]
fn a_program_that_is_not_codex_has_a_whole_conversation() {
    let by = By { model: "папагал".into(), effort: None };
    let mut parrot = Parrot::default();

    // A text in parts: the first makes an answer, the others only add to it.
    parrot.sheet.push(person("Кажи нещо"));
    parrot.sheet.text("m1".into(), "Ето ", Some(&by));
    let first = parrot.update();
    assert_eq!(first["entries"][0][1]["kind"], "person");
    assert_eq!(first["entries"][1][1]["text"], "Ето ");
    assert_eq!(first["added"], json!([]), "what is given whole is not given twice");
    parrot.sheet.text("m1".into(), "какво", Some(&by));
    parrot.sheet.text("m1".into(), " мисля", Some(&by));
    let more = parrot.update();
    assert_eq!((&more["entries"], &more["added"]), (&json!([]), &json!([[1, "какво мисля"]])));
    // A page that comes in the middle gets all of it.
    assert!(
        matches!(&parrot.sheet.whole()[1].1, Entry::Answer { text, finished: false, .. } if text == "Ето какво мисля")
    );
    let text = "Ето какво мисля.".to_owned();
    parrot.sheet.item("m1".into(), Entry::Answer { text, finished: true, by: Some(by) });

    // A tool and its result take one place.
    let tool = |status: &str, code| Entry::Command {
        command: "dir".into(),
        folder: String::new(),
        status: status.into(),
        code,
    };
    parrot.sheet.item("t1".into(), tool("inProgress", None));
    parrot.sheet.item("t1".into(), tool("completed", Some(0)));
    assert_eq!(parrot.sheet.entries().len(), 3);

    // A request waits for the person, however much time passes and whatever comes meanwhile.
    let number = parrot.sheet.wait(Asked("r-а".into()), command);
    parrot.sheet.text("m2".into(), "Чакам.", None);
    assert_eq!(parrot.update()["top"]["waiting"], 1);
    assert_eq!(parrot.update()["entries"], json!([]));
    assert_eq!(parrot.sheet.first(), Some((number, Some("dir".into()))));
    assert!(parrot.heard.is_empty(), "nothing answers by itself");
    assert_eq!(parrot.decide(number + 1, true), Err("няма такава"));
    parrot.decide(number, false).unwrap();
    assert_eq!(parrot.heard, [("r-а".to_owned(), false)]);
    assert_eq!(parrot.decide(number, true), Err("няма такава"), "it is answered once");
    let after = parrot.update();
    assert_eq!(after["top"]["waiting"], 0);
    assert_eq!(after["entries"][0][1]["state"], "declined");

    // The end, while another request waits: it is gone, and nobody has answered it.
    let second = parrot.sheet.wait(Asked("r-б".into()), command);
    assert!(second > number);
    parrot.sheet.none_waits();
    parrot.sheet.lost();
    assert_eq!(parrot.heard.len(), 1);
    let end = parrot.update();
    assert_eq!(end["entries"][0][1]["state"], "gone");
    assert_eq!(end["entries"][1][1], json!({ "kind": "turnEnded", "how": "lost", "why": "" }));
}

#[test]
fn it_is_shown_again_after_the_closing() {
    let folder = tempfile::tempdir().unwrap();
    let keep =
        || Keep { folder: folder.path().into(), account: "a".into(), account_name: "А".into() };
    let mut parrot = Parrot::default();
    parrot.sheet.push(person("Кажи нещо"));
    parrot.sheet.text("m1".into(), "Половин", None);
    parrot.sheet.wait(Asked("r".into()), command);
    let record = Record::of(keep(), "place", FORM).unwrap();
    let head = |keep: &Keep| Head::<String, String> {
        account: keep.account.clone(),
        account_name: keep.account_name.clone(),
        who: None,
        open: "разговор-1".into(),
        fill: None,
        going: true,
        cut: false,
    };
    let written = record.write(true, |keep| Some(body(head(keep), parrot.sheet.entries())));
    assert!(written.unwrap().is_ok());

    let record = Record::of(keep(), "place", FORM).unwrap();
    let kept: Kept<String, String, Nothing> = record.read().unwrap().unwrap();
    assert_eq!(kept.head.open, "разговор-1");
    let mut again = Parrot::default();
    again.sheet.restore(kept.entries);
    let shown = serde_json::to_value(again.sheet.whole()).unwrap();
    assert_eq!(shown[1][1]["text"], "Половин");
    assert_eq!(shown[2][1]["state"], "gone", "it does not wait any more");
    assert_eq!(shown[3][1]["how"], "interrupted");
    assert_eq!(again.sheet.waiting(), 0);
}

#[test]
fn the_same_error_is_said_once() {
    let mut sheet = Sheet::<Nothing, String, ()>::default();
    let ends = |sheet: &Sheet<Nothing, String, ()>| match sheet.entries().last() {
        Some(Entry::TurnEnded { how, why }) => ((*how).to_owned(), why.clone()),
        other => panic!("{other:?}"),
    };
    sheet.trouble("мрежа".into(), true);
    sheet.trouble("мрежа".into(), true);
    sheet.trouble("мрежа".into(), false);
    assert_eq!(sheet.entries().len(), 1);
    sheet.failed("мрежа".into());
    assert_eq!((sheet.entries().len(), ends(&sheet)), (1, ("failed".into(), "мрежа".into())));
    // Something between them: the words stay where they were said.
    sheet.push(person("пак"));
    sheet.trouble("лимит".into(), false);
    sheet.text("m".into(), "но", None);
    sheet.failed("лимит".into());
    assert_eq!(ends(&sheet), ("failed".into(), String::new()));
    // An earlier turn said the same: here it is new.
    sheet.push(person("трети"));
    sheet.failed("лимит".into());
    assert_eq!(ends(&sheet), ("failed".into(), "лимит".into()));
}

#[test]
fn another_conversation_takes_the_place_and_no_number_comes_twice() {
    let mut sheet = Sheet::<Nothing, String, ()>::default();
    let at = sheet.push(person("старо"));
    let first = sheet.wait((), command);
    sheet.text("m".into(), "старо", None);
    sheet.clear();
    assert_eq!((sheet.entries().len(), sheet.waiting()), (0, 0));
    sheet.change(at, |_| panic!("it is not there any more"));
    sheet.text("m".into(), "ново", None);
    assert!(sheet.wait((), command) > first);
    let changed = sheet.take();
    assert!(changed.whole && changed.entries.len() == 2);
    assert!(!sheet.take().whole, "told once");
}

#[test]
fn another_model_is_written_only_under_what_it_wrote() {
    let by = |model: &str| By { model: model.into(), effort: None };
    let mut sheet = Sheet::<Nothing, String, ()>::default();
    sheet.text("1".into(), "а", Some(&by("m")));
    sheet.text("2".into(), "б", Some(&by("m")));
    sheet.text("3".into(), "в", None);
    sheet.take();
    sheet.stamp(1, &by("n"));
    let changed: Vec<_> = sheet.take().entries;
    assert_eq!(changed.len(), 1);
    assert!(matches!(&changed[0], (1, Entry::Answer { by: Some(b), .. }) if b.model == "n"));
}

/// How long a good turn took stands at its end, and is there after the closing.
#[test]
fn the_time_of_a_turn_is_kept_with_it() {
    let folder = tempfile::tempdir().unwrap();
    let keep =
        Keep { folder: folder.path().into(), account: "a".into(), account_name: "А".into() };
    let mut parrot = Parrot::default();
    parrot.sheet.push(person("Кажи нещо"));
    parrot.sheet.worked("ход-1", 134_000);
    let told = parrot.update();
    assert_eq!(told["entries"][1][1], json!({ "kind": "worked", "turn": "ход-1", "ms": 134_000 }));
    let record = Record::of(keep, "place", FORM).unwrap();
    let head = |keep: &Keep| Head::<String, String> {
        account: keep.account.clone(),
        account_name: keep.account_name.clone(),
        who: None,
        open: "разговор-1".into(),
        fill: None,
        going: false,
        cut: false,
    };
    record.write(true, |keep| Some(body(head(keep), parrot.sheet.entries()))).unwrap().unwrap();
    let kept: Kept<String, String, Nothing> = record.read().unwrap().unwrap();
    assert_eq!(kept.entries, parrot.sheet.entries());
}

/// An error after a good turn is not taken for one of that turn.
#[test]
fn an_error_after_the_time_of_a_turn_is_new() {
    let mut sheet = Sheet::<Nothing, String, ()>::default();
    sheet.trouble("мрежа".into(), true);
    sheet.worked("1", 5);
    sheet.failed("мрежа".into());
    assert_eq!(
        sheet.entries().last(),
        Some(&Entry::TurnEnded { how: "failed", why: "мрежа".into() })
    );
}
