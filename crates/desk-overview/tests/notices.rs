mod common;
use common::*;
use desk_claude_state as claude;
use desk_overview::*;

/// Every change from one kind of state to another, and the notice that it gives.
#[test]
fn every_change_and_its_notice() {
    let states = [
        (Claude::NotKnown, None),
        (Claude::Ready, None),
        (Claude::Works, None),
        (permission(), Some(Kind::Waits)),
        (done(), Some(Kind::Over(End::Done))),
        (failed(), Some(Kind::Failed)),
        (Claude::Ended { why: None }, None),
    ];
    for (i, (from, _)) in states.iter().enumerate() {
        for (j, (to, due)) in states.iter().enumerate() {
            let mut desk = desk(1, &[1]);
            desk.claude(1, &standing(from.clone(), NOW));
            let heard = desk.claude(1, &standing(to.clone(), NOW + 1));
            let due = if i == j { None } else { *due };
            assert_eq!(kind(heard), due, "{from:?} -> {to:?}");
            assert_eq!(heard.changed, i != j, "{from:?} -> {to:?}");
            // The same event told twice.
            assert_eq!(desk.claude(1, &standing(to.clone(), NOW + 1)), Heard::default());
            assert_eq!(desk.claude(1, &standing(to.clone(), NOW + 2)), Heard::default());
        }
    }
}

#[test]
fn a_change_inside_a_wait_is_no_new_notice() {
    let mut desk = desk(1, &[1]);
    assert_eq!(kind(desk.claude(1, &standing(permission(), NOW))), Some(Kind::Waits));
    let answer = Claude::Waits { what: claude::For::Answer, more: 1 };
    let heard = desk.claude(1, &standing(answer, NOW + 1));
    assert_eq!((heard.changed, heard.notice), (true, None));
    // The check of the account comes on top, and goes.
    let heard = desk.account(1, &other_account(), NOW + 2);
    assert_eq!((heard.changed, heard.notice), (true, None));
    let heard = desk.account(1, &right_account(), NOW + 3);
    assert_eq!((heard.changed, heard.notice), (true, None));
}

#[test]
fn a_new_wait_after_work_is_a_new_notice() {
    let mut desk = desk(1, &[1]);
    for n in 0..3 {
        assert_eq!(kind(desk.claude(1, &standing(permission(), NOW + n * 10))), Some(Kind::Waits));
        assert_eq!(kind(desk.claude(1, &standing(Claude::Works, NOW + n * 10 + 5))), None);
    }
}

/// A helper asks after the conversation has ended. When it is answered, the conversation
/// is over as it was: that was told already.
#[test]
fn a_helper_that_asks_while_the_conversation_is_done() {
    let mut desk = desk(1, &[1]);
    desk.claude(1, &standing(Claude::Works, NOW));
    assert_eq!(kind(desk.claude(1, &standing(done(), NOW + 1))), Some(Kind::Over(End::Done)));
    assert_eq!(kind(desk.claude(1, &standing(permission(), NOW + 2))), Some(Kind::Waits));
    assert_eq!(class(&desk, 1), Class::Waits);
    let answered = desk.claude(1, &standing(done(), NOW + 3));
    assert_eq!((answered.changed, answered.notice), (true, None));
    assert_eq!(desk.mark(1).unwrap().since, Some(NOW + 1), "it is over since then");
    // A second helper, the same.
    assert_eq!(kind(desk.claude(1, &standing(permission(), NOW + 4))), Some(Kind::Waits));
    assert_eq!(kind(desk.claude(1, &standing(done(), NOW + 5))), None);
    // The answer can also begin new work: it works since then, and its end is a new one.
    desk.claude(1, &standing(permission(), NOW + 5));
    desk.claude(1, &standing(Claude::Works, NOW + 6));
    assert_eq!(desk.mark(1).unwrap().since, Some(NOW + 6));
    desk.claude(1, &standing(permission(), NOW + 7));
    assert_eq!(kind(desk.claude(1, &standing(done(), NOW + 8))), Some(Kind::Over(End::Done)));
}

#[test]
fn the_same_with_codex() {
    let mut desk = desk(1, &[1]);
    let over = alive(None, 0, Some(LastTurn::Done));
    desk.codex(1, &alive(Some(Turn::Works), 0, None), NOW);
    assert_eq!(kind(desk.codex(1, &over, NOW + 1)), Some(Kind::Over(End::Done)));
    let asks = alive(None, 1, Some(LastTurn::Done));
    assert_eq!(kind(desk.codex(1, &asks, NOW + 2)), Some(Kind::Waits));
    assert_eq!(kind(desk.codex(1, &over, NOW + 3)), None);
}

#[test]
fn a_hold_and_its_end() {
    let mut desk = desk(1, &[1]);
    desk.claude(1, &standing(done(), NOW));
    assert_eq!(kind(desk.account(1, &other_account(), NOW + 1)), Some(Kind::Waits));
    assert_eq!(desk.account(1, &other_account(), NOW + 2), Heard::default());
    // Another reason to hold is shown, and is the same wait since the same time.
    let heard = desk.account(1, &never_confirmed(), NOW + 2);
    assert_eq!((heard.changed, heard.notice), (true, None));
    assert_eq!(words(&desk, 1), "Чака те: потвърди акаунта");
    assert_eq!(desk.mark(1).unwrap().since, Some(NOW + 1));
    // It is over since long ago, and that was told.
    assert_eq!(kind(desk.account(1, &right_account(), NOW + 3)), None);
    assert_eq!(kind(desk.account(1, &other_account(), NOW + 4)), Some(Kind::Waits));
    // The turn ended under the hold: that was not told yet.
    desk.claude(1, &standing(Claude::Works, NOW + 5));
    assert_eq!(kind(desk.claude(1, &standing(done(), NOW + 6))), None);
    assert_eq!(kind(desk.account(1, &right_account(), NOW + 7)), Some(Kind::Over(End::Done)));
    // A failure that was told is not told again when the hold goes.
    assert_eq!(kind(desk.claude(1, &standing(failed(), NOW + 8))), Some(Kind::Failed));
    assert_eq!(kind(desk.account(1, &other_account(), NOW + 9)), Some(Kind::Waits));
    assert_eq!(kind(desk.account(1, &right_account(), NOW + 10)), None);
}

#[test]
fn none_for_the_session_in_front() {
    let mut desk = desk(1, &[1, 2]);
    desk.set_front(Some(1));
    assert_eq!(kind(desk.claude(1, &standing(permission(), NOW))), None);
    assert_eq!(kind(desk.claude(2, &standing(permission(), NOW))), Some(Kind::Waits));
    // He saw it, so it is not told when he goes away.
    assert_eq!(desk.set_front(None).notice, None);
    assert_eq!(desk.claude(1, &standing(permission(), NOW + 1)), Heard::default());
    // Hidden, a helper asks and is answered: the end that he saw is not told now.
    desk.set_front(Some(2));
    desk.claude(2, &standing(done(), NOW + 1));
    desk.set_front(None);
    assert_eq!(kind(desk.claude(2, &standing(permission(), NOW + 2))), Some(Kind::Waits));
    assert_eq!(kind(desk.claude(2, &standing(done(), NOW + 3))), None);
    // The window is hidden: now the first one is told of too.
    desk.claude(1, &standing(Claude::Works, NOW + 2));
    assert_eq!(kind(desk.claude(1, &standing(done(), NOW + 3))), Some(Kind::Over(End::Done)));
}

#[test]
fn a_task_gives_a_notice_only_where_no_client_speaks() {
    let mut desk = desk(1, &[1, 2]);
    desk.task(&task(7, 1, Task::Queued, NOW));
    desk.task(&task(8, 2, Task::Queued, NOW));
    assert_eq!(kind(desk.task(&task(7, 1, Task::Working, NOW + 1))), None);
    assert_eq!(kind(desk.task(&task(7, 1, Task::Review, NOW + 2))), Some(Kind::Over(End::Done)));
    assert_eq!(desk.task(&task(7, 1, Task::Review, NOW + 2)), Heard::default());
    assert_eq!(kind(desk.task(&task(7, 1, Task::Done, NOW + 3))), None);

    // Claude Code said that the turn is over. That its result was taken is no second event.
    desk.claude(2, &standing(Claude::Works, NOW + 1));
    assert_eq!(kind(desk.claude(2, &standing(done(), NOW + 2))), Some(Kind::Over(End::Done)));
    let heard = desk.task(&task(8, 2, Task::Review, NOW + 3));
    assert_eq!((heard.changed, heard.notice), (true, None));
}

/// The question of a task and the wait of its client are one event, whichever comes first.
#[test]
fn a_question_told_by_both_is_one_notice() {
    let asks = Claude::Waits { what: claude::For::Answer, more: 0 };
    for client_first in [true, false] {
        let mut desk = desk(1, &[1]);
        desk.task(&task(7, 1, Task::Queued, NOW));
        desk.claude(1, &standing(Claude::Works, NOW));
        let (first, second) = if client_first {
            let first = desk.claude(1, &standing(asks.clone(), NOW + 1));
            (first, desk.task(&task(7, 1, Task::Waiting, NOW + 1)))
        } else {
            let first = desk.task(&task(7, 1, Task::Waiting, NOW + 1));
            (first, desk.claude(1, &standing(asks.clone(), NOW + 1)))
        };
        assert_eq!((kind(first), kind(second)), (Some(Kind::Waits), None));
        assert_eq!(keys(&desk), ["s1"]);
    }
}

#[test]
fn a_notice_holds_the_project_the_session_and_the_kind_and_nothing_else() {
    let mut desk = desk(4, &[31]);
    let waits = desk.claude(31, &standing(permission(), NOW)).notice.unwrap();
    assert_eq!(waits, Notice { kind: Kind::Waits, project: 4, session: 31 });
    assert_eq!(waits.text("Example Works", Some("Цени")), "Example Works\nЦени: Чака те");
    assert_eq!(waits.text("Example Works", None), "Example Works\nЧака те");
    let failed = desk.claude(31, &standing(failed(), NOW + 1)).notice.unwrap();
    assert_eq!(failed.text("Example Works", Some("Цени")), "Example Works\nЦени: Грешка");
    let over = desk.claude(31, &standing(done(), NOW + 2)).notice.unwrap();
    assert_eq!(over.text("Example Works", Some("Цени")), "Example Works\nЦени: Готово");
}

/// Whoever reads the notice and then the mark reads the same word.
#[test]
fn a_notice_of_an_end_says_the_word_of_the_mark() {
    use claude::{End as How, State::Over};
    for (how, word) in [(How::Done, "Готово"), (How::Unsaid, "Спряла")] {
        let mut desk = desk(4, &[31]);
        desk.claude(31, &standing(Claude::Works, NOW));
        let over = desk.claude(31, &standing(Over { how, background: 0 }, NOW + 1)).notice.unwrap();
        assert_eq!(over.text("Example Works", None), format!("Example Works\n{word}"));
        assert_eq!(over.kind.class(), class(&desk, 31));
        assert_eq!(desk.mark(31).unwrap().words(), word);
    }
}

/// The mark changes, and nothing is told of it. The next end is told as any other.
#[test]
fn what_the_user_stopped_himself_gives_no_notice() {
    let stopped = Claude::Over { how: claude::End::Interrupted, background: 0 };
    let mut desk = desk(4, &[31, 32]);
    desk.claude(31, &standing(Claude::Works, NOW));
    let heard = desk.claude(31, &standing(stopped.clone(), NOW + 1));
    assert_eq!((heard.changed, heard.notice), (true, None));
    assert_eq!(desk.mark(31).unwrap().words(), "Спряна от теб");
    desk.claude(31, &standing(Claude::Works, NOW + 2));
    assert_eq!(kind(desk.claude(31, &standing(done(), NOW + 3))), Some(Kind::Over(End::Done)));
    // Also when it was stopped out of a question, and with Codex.
    desk.claude(31, &standing(permission(), NOW + 4));
    assert_eq!(kind(desk.claude(31, &standing(stopped, NOW + 5))), None);
    desk.codex(32, &alive(Some(Turn::Works), 0, None), NOW);
    let heard = desk.codex(32, &alive(None, 0, Some(LastTurn::Interrupted)), NOW + 1);
    assert_eq!((heard.changed, heard.notice), (true, None));
    assert_eq!(words(&desk, 32), "Спряна от теб");
    // One that nobody stopped is still told.
    desk.codex(32, &alive(Some(Turn::Works), 0, None), NOW + 2);
    let lost = desk.codex(32, &alive(None, 0, Some(LastTurn::Failed)), NOW + 3);
    assert_eq!(kind(lost), Some(Kind::Failed));
}

/// What goes to a log or to the page holds no question, no file and no email.
#[test]
fn no_text_of_anyone_is_kept() {
    let mut desk = desk(1, &[1, 2, 3]);
    desk.account(1, &other_account(), NOW);
    let mut heard = vec![];
    for (number, state) in [(7, Task::Waiting), (8, Task::Failed)] {
        desk.task(&task(number, number - 5, Task::Queued, NOW));
        heard.push(desk.task(&task(number, number - 5, state, NOW + 1)));
    }
    assert!(heard.iter().all(|h| h.notice.is_some()));
    let (entries, kept) = (desk.entries(), desk.kept());
    let all = format!(
        "{heard:?} {entries:?} {kept:?} {:?} {}",
        desk.behind(1),
        serde_json::to_string(&entries).unwrap()
    );
    for word in ["example.com", "Example", "ana", "Класиране", "съвместими", "ranking", "src/"]
    {
        assert!(!all.contains(word), "{word} in {all}");
    }
}
