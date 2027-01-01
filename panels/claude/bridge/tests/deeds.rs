//! What the host hears of what a conversation did, and what became of one message, with the stand-in
//! of Claude Code. **Nothing here is the real Claude Code**: that the lines of its tools have these
//! fields is of its documentation.

mod common;

use common::*;
use desk_claude_talk::{
    Act, Deed, How, LastTurn, Letter, Line, Mark, Message, Opening, Outcome, Ran, Server, Stage,
    Wrote,
};
use serde_json::{Value, json};

fn uses(id: &str, name: &str, input: Value) -> Value {
    claude(json!([{ "type": "tool_use", "id": id, "name": name, "input": input }]))
}

fn bash(id: &str, command: &str) -> Value {
    uses(id, "Bash", json!({ "command": command }))
}

/// What Claude Code says of a result beside the text for Claude.
fn result_with(id: &str, is_error: bool, more: Value) -> Value {
    let mut line = result_of(id, is_error);
    line["tool_use_result"] = more;
    line
}

/// The deeds of one turn with these lines, with what was told of it last.
fn deeds_of(lines: &[Value]) -> Vec<Deed> {
    let desk = Desk::new(&["play=say"]);
    desk.plays(lines);
    let panel = desk.started();
    desk.say("x");
    over(&panel, LastTurn::Done);
    // All that it did is told before this word.
    desk.told("the end", |one| {
        one.now.as_ref().is_some_and(|now| now.last == Some(LastTurn::Done))
    });
    desk.deeds.lock().unwrap().clone()
}

fn ends(deeds: &[Deed]) -> Vec<(&str, Ran)> {
    let mut all = vec![];
    for deed in deeds {
        let Act::Ran { command, end, code: None, .. } = &deed.act else { panic!("{deed:?}") };
        all.push((&**command, *end));
    }
    all
}

#[test]
fn each_command_is_told_once_with_how_it_ended() {
    let long = format!("echo {}", "а".repeat(500));
    let deeds = deeds_of(&[
        bash("1", "npm test"),
        result_with("1", false, json!({ "stdout": "", "interrupted": false })),
        bash("2", &long),
        result_of("2", true),
        uses("3", "PowerShell", json!({ "command": "dev", "run_in_background": true })),
        result_of("3", false),
        bash("4", "slow"),
        result_with("4", false, json!({ "interrupted": false, "backgroundTaskId": "b1" })),
        bash("5", "cut"),
        result_with("5", true, json!({ "interrupted": true })),
        uses("6", "Read", json!({ "file_path": "а" })),
        result_of("6", false),
        bash("7", "without an end"),
    ]);
    assert_eq!(
        ends(&deeds),
        [
            ("npm test", Ran::Good),
            (&*long, Ran::Failed),
            ("dev", Ran::Background),
            ("slow", Ran::Background),
            ("cut", Ran::Interrupted),
            ("without an end", Ran::Unknown),
        ]
    );
    let turn = deeds[0].turn;
    for deed in &deeds {
        let Act::Ran { began, folder, .. } = &deed.act else { panic!() };
        assert!(turn > 0 && turn <= *began && *began <= deed.at, "{deed:?}");
        assert!(deed.turn == turn && !deed.helper && folder.ends_with("project"), "{deed:?}");
    }
}

#[test]
fn of_two_results_in_one_line_nobody_knows_which_is_meant() {
    let mut both = result_with("1", false, json!({ "backgroundTaskId": "b1" }));
    let other = result_of("2", false)["message"]["content"][0].clone();
    both["message"]["content"].as_array_mut().unwrap().push(other);
    let deeds = deeds_of(&[bash("1", "а"), bash("2", "б"), both]);
    assert_eq!(ends(&deeds), [("а", Ran::Unknown), ("б", Ran::Unknown)]);
}

#[test]
fn a_file_is_told_when_it_is_written_and_not_before() {
    let edit = json!({ "file_path": "C:\\п\\а.md", "old_string": "1", "new_string": "2" });
    let mut helper = uses("4", "Write", json!({ "file_path": "в.md", "content": "" }));
    helper["parent_tool_use_id"] = json!("t9");
    let deeds = deeds_of(&[
        uses("1", "Edit", edit.clone()),
        result_of("1", false),
        uses("2", "Edit", edit),
        result_of("2", true),
        uses("3", "NotebookEdit", json!({ "notebook_path": "б.ipynb", "new_source": "" })),
        result_with("3", false, json!({ "error": "" })),
        uses("6", "NotebookEdit", json!({ "notebook_path": "не.ipynb", "new_source": "" })),
        result_with("6", false, json!({ "error": "no such cell" })),
        uses("7", "Write", json!({ "file_path": "нов.md", "content": "" })),
        result_with("7", false, json!({ "type": "create" })),
        helper,
        result_of("4", false),
        uses("5", "Write", json!({ "file_path": "г.md", "content": "" })),
    ]);
    let wrote = |deed: &Deed| match &deed.act {
        Act::Wrote { files } => (files.clone(), deed.helper),
        Act::Ran { .. } | Act::Moved => panic!("{deed:?}"),
    };
    let one = |path: &str, how| vec![Wrote { path: path.into(), how, to: None }];
    let expected = [
        (one("C:\\п\\а.md", How::Changed), false),
        (one("б.ipynb", How::Changed), false),
        (one("нов.md", How::Made), false),
        (one("в.md", How::Whole), true),
    ];
    assert_eq!(deeds.iter().map(wrote).collect::<Vec<_>>(), expected);
}

#[test]
fn a_tool_that_goes_to_a_copy_is_told_whatever_came_of_it() {
    let mut helper = uses("4", "EnterWorktree", json!({}));
    helper["parent_tool_use_id"] = json!("t9");
    let deeds = deeds_of(&[
        uses("1", "EnterWorktree", json!({ "name": "а" })),
        result_of("1", false),
        bash("2", "npm test"),
        result_of("2", false),
        uses("3", "ExitWorktree", json!({ "action": "keep" })),
        result_of("3", true),
        helper,
        result_of("4", false),
        uses("5", "Read", json!({ "file_path": "а" })),
        result_of("5", false),
        uses("6", "EnterWorktree", json!({})),
    ]);
    let moved: Vec<_> = deeds.iter().map(|one| (one.act == Act::Moved, one.helper)).collect();
    // The last one has no end: the turn was over first.
    let expected = [(true, false), (false, false), (true, false), (true, true), (true, false)];
    assert_eq!(moved, expected);
}

#[test]
fn what_was_not_allowed_did_not_run() {
    let denied = json!({ "type": "system", "subtype": "permission_denied", "tool_name": "Bash",
        "tool_use_id": "1", "decision_reason_type": "classifier", "decision_reason": "опасно" });
    let deeds = deeds_of(&[bash("1", "format c:"), denied, result_of("1", true)]);
    assert_eq!(ends(&deeds), [("format c:", Ran::Refused)]);
}

// ---- One message ----

fn marked(text: &str, name: &str) -> Letter {
    Letter { mark: Mark::new(name), ..text.into() }
}

fn outcome(desk: &Desk, name: &str) -> Option<Outcome> {
    desk.talks().outcome(WINDOW, PLACE, name).unwrap()
}

#[test]
fn the_answer_to_one_message_stays_that_of_its_turn() {
    let mut desk = Desk::new(&[]);
    let panel = desk.started();
    desk.talks().say_with(WINDOW, PLACE, marked("първо", "a-1")).unwrap();
    over(&panel, LastTurn::Done);
    desk.say("второ");
    over(&panel, LastTurn::Done);
    let expected =
        Outcome { stage: Stage::Done, answer: Some("You wrote: първо".into()), wrote: vec![] };
    assert_eq!(outcome(&desk, "a-1"), Some(expected.clone()));
    assert_eq!(outcome(&desk, "a-2"), None);
    // The name is ours alone.
    assert!(!format!("{:?}", desk.record("user")).contains("a-1"));
    // Also when the window was closed and nobody has opened the place yet, and after that.
    desk.again();
    assert_eq!(outcome(&desk, "a-1"), Some(expected.clone()));
    desk.open(Opening::default());
    assert_eq!(outcome(&desk, "a-1"), Some(expected));
    assert!(desk.deeds.lock().unwrap().is_empty(), "what is read again is not told");
}

#[test]
fn a_limit_is_told_from_an_error_also_after_a_closing() {
    let mut desk = Desk::new(&[]);
    let panel = desk.started();
    for (words, name) in [("limit-hit", "limit"), ("fail", "error")] {
        desk.talks().say_with(WINDOW, PLACE, marked(words, name)).unwrap();
        over(&panel, LastTurn::Failed);
    }
    let stages = |desk: &Desk| ["limit", "error"].map(|name| outcome(desk, name).unwrap().stage);
    assert_eq!(stages(&desk), [Stage::Limit, Stage::Failed]);
    desk.again();
    assert_eq!(stages(&desk), [Stage::Limit, Stage::Failed]);
}

#[test]
fn a_message_on_the_queue_is_followed_into_its_own_turn() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("allow");
    let asked = request(&panel);
    let line = Line { text: "после".into(), ..Line::default() };
    let message = Message { line, mark: Mark::new("later"), ..Message::default() };
    desk.talks().queue(WINDOW, PLACE, message).unwrap();
    assert_eq!(outcome(&desk, "later").unwrap().stage, Stage::Waits);
    desk.talks().refuse(WINDOW, PLACE, asked.number, "").unwrap();
    let answer = Some("You wrote: после".to_owned());
    panel.until("its end", |_| {
        outcome(&desk, "later").filter(|one| one.stage == Stage::Done && one.answer == answer)
    });
}

#[test]
fn a_program_that_ends_in_the_middle_leaves_no_good_end() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    desk.talks().say_with(WINDOW, PLACE, marked("crash", "x")).unwrap();
    panel.until("the end", |s| matches!(s.top.server, Server::Ended { .. }).then_some(()));
    assert_eq!(outcome(&desk, "x").unwrap().stage, Stage::Lost);
}
