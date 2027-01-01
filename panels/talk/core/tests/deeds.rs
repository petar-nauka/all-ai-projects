//! Which turn a message began, what was said last in it and what it wrote.

use desk_talk::{Change, Entry, Mark, Message, Nothing, Outcome, Queue, Sent, Stage, outcome};

type One = Entry<Nothing>;

fn person(text: &str, mark: Option<&str>) -> One {
    Entry::Person {
        text: text.into(),
        sent: Sent::Yes,
        pictures: vec![],
        skills: vec![],
        files: vec![],
        middle: false,
        mark: mark.and_then(Mark::new),
    }
}

fn middle(text: &str) -> One {
    let mut one = person(text, None);
    let Entry::Person { middle, .. } = &mut one else { unreachable!() };
    *middle = true;
    one
}

fn answer(text: &str, finished: bool) -> One {
    Entry::Answer { text: text.into(), finished, by: None }
}

fn files(all: &[(&str, &str, Option<&str>)], status: &str) -> One {
    let change = |(path, how, to): &(&str, &str, Option<&str>)| Change {
        path: (*path).into(),
        how: (*how).into(),
        to: to.map(Into::into),
        diff: String::new(),
    };
    Entry::Files { changes: all.iter().map(change).collect(), status: status.into() }
}

fn worked() -> One {
    Entry::Worked { turn: "1".into(), ms: 5 }
}

fn ended(how: &'static str) -> One {
    Entry::TurnEnded { how, why: "думи".into() }
}

fn stage(entries: &[One], going: bool) -> Stage {
    outcome(entries, going, "x").unwrap().stage
}

#[test]
fn the_answer_is_of_the_turn_that_the_message_began() {
    let all = [
        person("преди", None),
        answer("старо", true),
        worked(),
        person("въпрос", Some("x")),
        answer("Гледам.", true),
        middle("и още"),
        answer("Отговорът.", true),
        worked(),
        // By itself, after something in the background.
        answer("Само.", true),
        worked(),
        person("друго", Some("y")),
        answer("Ново", false),
    ];
    let seen = outcome(&all, true, "x").unwrap();
    let answer = Some("Отговорът.".into());
    assert_eq!(seen, Outcome { stage: Stage::Done, answer, wrote: vec![] });
    let seen = outcome(&all, true, "y").unwrap();
    assert_eq!((seen.stage, seen.answer), (Stage::Works, None), "only a whole answer");
    assert_eq!(outcome(&all, true, "z"), None);
}

#[test]
fn how_a_turn_ended_is_never_better_than_it_was_said() {
    let one = || person("въпрос", Some("x"));
    assert_eq!(stage(&[one()], true), Stage::Works);
    // Nobody is there any more and nobody said an end.
    assert_eq!(stage(&[one(), answer("Да", true)], false), Stage::Lost);
    assert_eq!(stage(&[one(), person("друго", None), worked()], false), Stage::Lost);
    assert_eq!(stage(&[one(), ended("interrupted")], false), Stage::Interrupted);
    assert_eq!(stage(&[one(), ended("lost")], false), Stage::Lost);
    assert_eq!(stage(&[one(), ended("failed")], false), Stage::Failed);
    let mut limited = one();
    limited.at_limit();
    assert_eq!(stage(&[limited, ended("failed")], false), Stage::Limit);
    let mut refused = one();
    refused.sent(Sent::Refused { why: "не".into(), late: false });
    assert_eq!(stage(&[refused], true), Stage::NotSent);
}

#[test]
fn a_file_is_told_once_and_only_when_it_is_there() {
    let all = [
        person("въпрос", Some("x")),
        files(&[("а.md", "update", None), ("б.md", "add", None)], "completed"),
        files(&[("в.md", "whole", None)], "failed"),
        files(&[("г.md", "update", Some("д.md")), ("б.md", "delete", None)], "completed"),
        files(&[("а.md", "update", None)], "completed"),
        worked(),
        files(&[("после.md", "add", None)], "completed"),
    ];
    assert_eq!(outcome(&all, false, "x").unwrap().wrote, ["д.md", "а.md"]);
}

#[test]
fn a_message_on_the_queue_keeps_its_name() {
    let mut queue = Queue::default();
    let line = desk_talk::Line { text: "после".into(), ..Default::default() };
    queue.put(Message { line, mark: Mark::new("x"), ..Message::default() }).unwrap();
    let stage = |queue: &Queue, name| queue.outcome(name).map(|one| one.stage);
    assert_eq!((stage(&queue, "x"), stage(&queue, "y")), (Some(Stage::Waits), None));
    let kept = serde_json::to_string(&queue.shown().unwrap()).unwrap();
    let mut later = Queue::default();
    later.restore(Some(serde_json::from_str(&kept).unwrap()));
    // After a closing nothing goes by itself.
    assert_eq!(stage(&later, "x"), Some(Stage::Held));
    assert_eq!(later.take().unwrap().mark, Mark::new("x"));
    assert_eq!(stage(&later, "x"), None);
}

/// Whoever goes back to 0.5.0 reads the same file: what is new in it is left out when it says nothing.
#[test]
fn a_message_without_a_name_is_kept_as_before() {
    let kept = serde_json::to_string(&person("а", None)).unwrap();
    assert!(!kept.contains("mark"), "{kept}");
    let before = r#"{"kind":"person","text":"а","sent":{"how":"yes"},"pictures":[],"skills":[],"files":[],"middle":false}"#;
    assert_eq!(serde_json::from_str::<One>(before).unwrap(), person("а", None));
    let named = serde_json::to_string(&person("а", Some("x"))).unwrap();
    assert!(named.ends_with(r#""mark":{"name":"x"}}"#), "{named}");
    assert_eq!(serde_json::from_str::<One>(&named).unwrap(), person("а", Some("x")));
}

#[test]
fn a_name_is_short_and_plain() {
    for good in ["x", "opinion-12_a"] {
        assert!(Mark::new(good).is_some(), "{good}");
    }
    for bad in ["", "а", "a b", "a\n", &"x".repeat(65)] {
        assert!(Mark::new(bad).is_none(), "{bad}");
    }
}
