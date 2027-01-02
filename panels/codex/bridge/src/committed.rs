//! What the committed code of 2026-12-28 (`c85c185`) wrote on the disk and gave to the page, kept
//! in `tests/committed/`: a conversation that a person has must be read, and written, as it was.

use crate::kept::{FORM, Head, Kept, body};
use crate::{
    Ask, By, Change, Choice, Credits, Doing, Drag, Earlier, Entry, Fallen, Fill, Form, Found, Gone,
    Hold, LastTurn, Limit, Limits, Line, NotGiven, NotTaken, Open, Other, Own, Piece, Place,
    Problem, Request, Rests, Reviewed, Search, Sent, Server, Spending, Spot, Standing, Top, Turn,
    Update, Waits, Who, Window,
};
use desk_talk::kept::Files;
use serde_json::{Value, json};
use std::path::Path;

fn open() -> Open {
    Open {
        id: "conversation-1".into(),
        folder: "C:\\проект".into(),
        model: "stand-in".into(),
        effort: Some("low".into()),
        reviewer: "person",
        approvals: json!("on-request"),
        sandbox_asked: Some("workspaceWrite"),
        sandbox: json!({ "type": "readOnly" }),
    }
}

fn who() -> Who {
    Who::Chatgpt { email: Some("az@example.com".into()), plan: "plus".into(), workspace: None }
}

fn request(number: u32, what: &str, state: Waits) -> Entry {
    Entry::Request(Request {
        number,
        what: what.into(),
        reason: Some("Трябва".into()),
        command: Some("echo ѝ".into()),
        folder: Some("C:\\проект".into()),
        root: Some("C:\\".into()),
        network: Some("https://example.com".into()),
        permissions: Some(json!({ "network": { "enabled": true } })),
        changes: vec![change()],
        server: None,
        elsewhere: true,
        raw: json!({ "сурово": [1, null] }),
        state,
    })
}

fn change() -> Change {
    let diff = "-старо\n+ново\r\n".into();
    Change { path: "а.md".into(), how: "update".into(), to: Some("б.md".into()), diff }
}

fn person(sent: Sent, middle: bool) -> Entry {
    Entry::Person {
        text: "ред\nред \u{2028} „ѝ“ \\ \" 👨‍👩‍👧".into(),
        sent,
        pictures: vec!["снимка.png".into()],
        skills: vec!["s".into()],
        files: vec!["C:\\а.md".into()],
        middle,
        mark: None,
    }
}

/// Every kind of entry, and every state in which one can stand.
fn entries() -> Vec<Entry> {
    let ask = |answer: Option<&str>| Ask {
        id: "q".into(),
        header: "Цвят".into(),
        text: "Какъв?".into(),
        choices: vec![("Зелен".into(), "като бутоните".into())],
        other: true,
        secret: false,
        answer: answer.map(Into::into),
    };
    let finding = |place| Piece::Finding {
        title: "Пази се".into(),
        grave: Some(1),
        place,
        from: 1,
        to: 2,
        body: "**тук**".into(),
    };
    let findings = |form| {
        let parts = vec![
            finding(Place::Inside { path: "а".into(), whole: "C:\\а".into() }),
            finding(Place::Missing { path: "б".into() }),
            finding(Place::Outside { path: "..".into() }),
            Piece::Text { text: "друго".into() },
        ];
        Entry::Own(Own::Findings { form, words: "Две".into(), parts })
    };
    let review = |of, sent| Entry::Own(Own::Review { of, sent });
    let by = || Some(By { model: "m".into(), effort: Some("low".into()) });
    vec![
        person(Sent::Yes, false),
        person(Sent::Refused { why: "не".into(), late: false }, true),
        person(Sent::Unsure, false),
        person(Sent::Sending, false),
        Entry::Answer { text: "# Да".into(), finished: true, by: by() },
        Entry::Answer { text: "поло".into(), finished: false, by: None },
        Entry::Command {
            command: "dir".into(),
            folder: "C:\\".into(),
            status: "inProgress".into(),
            code: None,
        },
        Entry::Command {
            command: "dir".into(),
            folder: "C:\\".into(),
            status: "failed".into(),
            code: Some(-1),
        },
        Entry::Files { changes: vec![change()], status: "completed".into() },
        Entry::Did { what: "plan".into(), text: "1".into(), end: None },
        request(1, "command", Waits::Waiting),
        request(2, "files", Waits::Accepted),
        request(3, "permissions", Waits::Declined),
        Entry::Question {
            number: 4,
            blocking: true,
            parts: vec![ask(None), ask(Some("Зелен"))],
            state: Waits::Answered,
        },
        Entry::Cannot {
            number: 5,
            method: "x/y".into(),
            raw: json!({ "a": 1 }),
            state: Waits::Gone,
        },
        review(Reviewed::Changes, Sent::Yes),
        review(Reviewed::Commit { short: "abc".into(), title: "т".into() }, Sent::Sending),
        review(Reviewed::Branch { name: "main".into() }, Sent::Unsure),
        review(Reviewed::Other { words: "друго".into() }, Sent::Yes),
        findings(Form::List),
        findings(Form::Nothing),
        findings(Form::Unread),
        findings(Form::Earlier),
        findings(Form::Words),
        findings(Form::Silent),
        Entry::TurnEnded { how: "failed", why: "лимит".into() },
        Entry::TurnEnded { how: "lost", why: String::new() },
        Entry::TurnEnded { how: "interrupted", why: String::new() },
        Entry::Trouble { why: "мрежа".into(), goes_on: true },
        Entry::Own(Own::SelfReview { decided: None }),
        Entry::Returned { turns: 3 },
    ]
}

fn line() -> Line {
    let spot = Spot {
        at: 3,
        name: "а.md".into(),
        path: "под/а.md".into(),
        whole: "C:\\проект\\под\\а.md".into(),
    };
    Line { text: "виж а.md\nи още".into(), skills: vec!["s".into()], files: vec![spot] }
}

/// What the page is given, one of each kind.
fn page() -> Vec<Value> {
    let window =
        |used_percent| Window { used_percent, resets_at: Some(2), minutes: Some(300), at: 1 };
    let limit = Limit {
        id: "codex".into(),
        name: Some("Codex".into()),
        primary: Some(window(5)),
        secondary: Some(window(6)),
        own: Some(Spending {
            used: "1".into(),
            limit: "2".into(),
            unit: "USD".into(),
            remaining_percent: 50,
            resets_at: 3,
            at: 1,
        }),
        credits: Some(Credits { has: true, unlimited: false, balance: Some("4".into()) }),
        reached: Some("weekly".into()),
        spending_reached: Some(false),
    };
    let by = || By { model: "m".into(), effort: None };
    let top = Top {
        server: Server::Ended { code: Some(7), asked: true, last_words: "край".into() },
        version: Some("0.180.0".into()),
        // Newer than that code too, and named only when it is so.
        untried: false,
        problem: Some(Problem::Version {
            found: None,
            checked: vec!["0.180.0".into()],
            differs: false,
        }),
        // Newer than that code, and named only while the person does not approve.
        approves: crate::view::Approves::Person,
        asked_approves: None,
        after_turn: false,
        account: Some(who()),
        hold: Some(Hold::AccountChanged),
        waits_for_account: true,
        conversation: Some(open()),
        state: Some(Doing::WaitsForApproval),
        turn: Some(Turn::Works),
        last: Some(LastTurn::Failed),
        why: Some("rate_limit"),
        waiting: 2,
        unknown: [("x/y".to_owned(), 3)].into(),
        choice: Choice { model: Some("m".into()), effort: None },
        fill: Some(Fill { used: 7, whole: Some(9) }),
        gone: Some(Gone { model: "стар".into(), effort: None, now: by() }),
        limits: Some(Limits { all: vec![limit], none: false, why: Some("няма".into()) }),
        compacts: true,
        reviews: Some(Reviewed::Changes),
        decides: false,
        rests: Some(Rests::Returns),
        missing: true,
        earlier: Some(Earlier {
            at: 5,
            cut: true,
            other: Some(Other { was: "А".into(), now: "Б".into() }),
            listed: true,
            brought: false,
        }),
        unread: Some("а".into()),
        unkept: Some("б".into()),
        // Newer than that code. The page is told of them only while there is one.
        queued: None,
        asks_trust: None,
        uses_project: None,
        above: None,
    };
    let update = Update {
        whole: true,
        typed: Some(line()),
        top: Some(top),
        entries: entries().into_iter().enumerate().collect(),
        added: vec![(4, "още".into())],
    };
    let turn = |turn, last, rests| {
        let top = Top { turn, rests, ..Top::default() };
        let standing = Standing {
            place: "a".into(),
            waiting: 1,
            server: top.server.clone(),
            turn,
            conversation: None,
            last,
            approves: top.approves,
        };
        json!([Update { top: Some(top), ..Update::default() }, standing])
    };
    let found = Found { name: "а".into(), path: "б/а".into(), whole: "C:\\б\\а".into() };
    vec![
        json!(update),
        json!(Update::default()),
        turn(Some(Turn::Asked), Some(LastTurn::Done), Some(Rests::New)),
        turn(Some(Turn::Stops), Some(LastTurn::Interrupted), None),
        turn(None, Some(LastTurn::Failed), None),
        turn(None, Some(LastTurn::Lost), None),
        json!([Server::Starting, Server::Alive, Server::Failed]),
        json!(Search { files: vec![found.clone()], more: true }),
        json!(found),
        json!([
            Drag::Over { at: [1.0, 2.5] },
            Drag::Gone,
            Drag::Dropped { at: [1.0, 2.0], files: vec![Fallen { number: 1, name: "a".into() }] },
        ]),
        json!([
            NotGiven::Taken(NotTaken::Kind),
            NotGiven::Taken(NotTaken::Size),
            NotGiven::Taken(NotTaken::Unread),
            NotGiven::Words("не".into()),
        ]),
    ]
}

/// What the top was given since then: how the last turn ended and why, and that the program is
/// missing. All else is as it was.
fn without_the_new(value: &mut Value) {
    match value {
        Value::Array(all) => all.iter_mut().for_each(without_the_new),
        Value::Object(all) => {
            if let Some(Value::Object(top)) = all.get_mut("top") {
                for name in ["last", "why", "missing"] {
                    assert!(top.remove(name).is_some(), "{name}");
                }
            }
        }
        _ => {}
    }
}

/// The text of the page: the order of the keys is of the maker and not of the page.
fn page_text() -> String {
    let mut page = page();
    page.iter_mut().for_each(without_the_new);
    let lines: Vec<_> = page.iter().map(Value::to_string).collect();
    lines.join("\n") + "\n"
}

/// As Git gives it: it may write its own ends of lines.
fn committed(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/committed").join(name);
    std::fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

/// The time of writing stands in the first line, and nothing else changes.
fn without_time(file: &str) -> (Vec<&str>, &str) {
    let (first, rest) = file.split_once('\n').unwrap();
    let mut words: Vec<_> = first.split(' ').collect();
    words.remove(2);
    (words, rest)
}

#[test]
fn a_conversation_that_the_committed_code_kept_is_read_and_written_the_same() {
    let folder = tempfile::tempdir().unwrap();
    let files = Files::of(folder.path(), "a", FORM).unwrap();
    // The names of the files are part of the form.
    let [talk, line_file] = ["codex-a.kept", "codex-a.line"].map(|name| {
        let text = committed(name);
        std::fs::write(folder.path().join(name), &text).unwrap();
        text
    });
    let head = Head {
        account: "work".into(),
        account_name: "Работа".into(),
        who: Some(who()),
        open: open(),
        fill: Some(Fill { used: 7, whole: Some(9) }),
        going: true,
        cut: true,
    };
    let kept: Kept = files.read().unwrap().unwrap();
    assert_eq!(kept.head, head);
    // One more: the turn that went on was cut.
    assert_eq!(kept.entries.len(), entries().len() + 1);
    let as_it_was = |at: usize| kept.entries[at] == entries()[at];
    let changed: Vec<_> = (0..entries().len()).filter(|at| !as_it_was(*at)).collect();
    // What was being sent, written, done or asked, and the raw words of the requests.
    assert_eq!(changed, [3, 5, 6, 10, 11, 12, 14, 16]);
    assert_eq!(files.read_line().unwrap(), Some(line()));

    files.write(&body(head, &entries())).unwrap();
    files.write_line(&line()).unwrap();
    let now = |name| std::fs::read_to_string(folder.path().join(name)).unwrap();
    assert_eq!(without_time(&now("codex-a.kept")), without_time(&talk));
    assert_eq!(without_time(&now("codex-a.line")), without_time(&line_file));
}

#[test]
fn the_page_is_given_word_for_word_what_the_committed_code_gave() {
    let (now, was) = (page_text(), committed("page.jsonl"));
    for (now, was) in now.lines().zip(was.lines()) {
        assert_eq!(now, was);
    }
    assert_eq!(now, was);
}
