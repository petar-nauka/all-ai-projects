//! What the host hears of the tokens, with the stand-in of Claude Code. **Nothing here is the real Claude
//! Code**: that `modelUsage` is the sum of the whole conversation is of its documentation.

mod common;

use common::*;
use desk_claude_talk::{LastTurn, Opening, Server};
use desk_costs::{Otherwise, Says, Sum, Total};

fn sum(sent: u64, answered: u64, cached: u64) -> Sum {
    Sum { sent: Some(sent), answered: Some(answered), cached: Some(cached), ..Sum::default() }
}

/// What is said after this turn of the stand-in.
fn after(turns: u64, new: bool) -> Says {
    let total = |name: &str, sum| Total { counter: name.into(), model: name.into(), sum };
    let all = vec![
        total("stand-in-large", sum(13 * turns, 4 * turns, 100 * turns)),
        total("stand-in-small", sum(turns, turns, 0)),
    ];
    let otherwise = Otherwise::Now(vec![]);
    Says { conversation: String::new(), new, before: false, all, otherwise }
}

/// Without the number of the conversation, which has to be there, and without what is only of the turn:
/// its model is what the stand-in calls itself.
fn heard(desk: &Desk) -> Vec<Says> {
    let mut all = std::mem::take(&mut *desk.used.lock().unwrap());
    for says in &mut all {
        assert!(!std::mem::take(&mut says.conversation).is_empty());
        let Otherwise::Now(now) = &mut says.otherwise else { panic!("{says:?}") };
        assert_eq!(now.iter().map(|(_, sum)| *sum).collect::<Vec<_>>(), [sum_of_turn()]);
        now.clear();
    }
    all
}

fn sum_of_turn() -> Sum {
    sum(13, 4, 100)
}

#[test]
fn the_whole_of_a_conversation_is_told_after_each_turn_and_by_model() {
    let desk = Desk::new(&[]);
    let panel = desk.started();
    assert_eq!(heard(&desk), [], "nothing was said in it yet");
    desk.say("едно");
    over(&panel, LastTurn::Done);
    assert_eq!(heard(&desk), [after(1, true)]);
    desk.say("две");
    over(&panel, LastTurn::Done);
    assert_eq!(heard(&desk), [after(2, true)]);
}

#[test]
fn one_that_goes_on_is_the_same_and_a_fresh_one_is_new() {
    let mut desk = Desk::new(&[]);
    let panel = desk.started();
    desk.say("едно");
    over(&panel, LastTurn::Done);
    let number = |desk: &Desk| desk.used.lock().unwrap()[0].conversation.clone();
    let first = number(&desk);
    heard(&desk);

    desk.again();
    for fresh in [false, true] {
        let panel = desk.open(Opening::default());
        desk.talks().start(WINDOW, PLACE, fresh).unwrap();
        panel.until("the program", |s| (s.top.server == Server::Alive).then_some(()));
        desk.say("пак");
        over(&panel, LastTurn::Done);
        assert_eq!(number(&desk) == first, !fresh);
        assert_eq!(heard(&desk), [after(1, fresh)], "fresh: {fresh}");
        desk.again();
    }
}

#[test]
fn another_service_says_only_the_whole_of_what_was_sent() {
    let mut desk = Desk::new(&[]);
    desk.service = Some("made-up".into());
    desk.again();
    let panel = desk.started();
    desk.say("едно");
    over(&panel, LastTurn::Done);
    let all = std::mem::take(&mut *desk.used.lock().unwrap());
    let whole = Sum { whole: Some(113), answered: Some(4), ..Sum::default() };
    assert_eq!(all[0].all[0].sum, whole);
}
