mod common;
use common::*;
use desk_claude_state as claude;
use desk_overview::*;

#[test]
fn a_silent_session_is_not_known() {
    let desk = desk(1, &[1]);
    assert_eq!(desk.mark(1), Some(&Mark::default()));
    assert_eq!(words(&desk, 1), "Още не се знае");
    assert_eq!(desk.counts(1), Counts::default());
    assert_eq!(desk.counts(1).colour(), None);
    assert_eq!(desk.mark(2), None);
}

#[test]
fn every_state_of_claude_code_has_its_mark_and_words() {
    let waits = |what, more| Claude::Waits { what, more };
    let over = |how, background| Claude::Over { how, background };
    for (state, is, said) in [
        (Claude::NotKnown, Class::NotKnown, "Още не се знае"),
        (Claude::Ready, Class::Open, "Отворена"),
        (Claude::Works, Class::Works, "Работи"),
        (permission(), Class::Waits, "Чака те: разрешение за Bash"),
        (
            waits(claude::For::Permission { tool: None }, 2),
            Class::Waits,
            "Чака те: разрешение (и още 2)",
        ),
        (waits(claude::For::Answer, 0), Class::Waits, "Чака те: отговор"),
        (waits(claude::For::Plan, 0), Class::Waits, "Чака те: план за одобрение"),
        (waits(claude::For::Server, 0), Class::Waits, "Чака те: отговор за външен инструмент"),
        (waits(claude::For::Something, 0), Class::Waits, "Чака те"),
        (done(), Class::Over, "Готово"),
        (over(claude::End::Done, 2), Class::Over, "Готово, още работи на заден план: 2"),
        (over(claude::End::Interrupted, 0), Class::Over, "Спряна от теб"),
        (over(claude::End::Unsaid, 0), Class::Over, "Спряла"),
        (failed(), Class::Failed, "Грешка: лимитът е достигнат"),
        (
            Claude::Failed { why: "process_ended".into() },
            Class::Failed,
            "Грешка: Claude Code спря неочаквано",
        ),
        (Claude::Failed { why: "something new".into() }, Class::Failed, "Грешка"),
        (Claude::Ended { why: None }, Class::Closed, "Приключила"),
    ] {
        let mut desk = desk(1, &[1]);
        desk.claude(1, &standing(state, NOW));
        assert_eq!(class(&desk, 1), is);
        assert_eq!(words(&desk, 1), said);
        assert_eq!(desk.mark(1).unwrap().since, Some(NOW));
    }
}

#[test]
fn every_state_of_a_conversation_with_codex() {
    use LastTurn::*;
    for (now, said) in [
        (alive(None, 0, None), "Отворена"),
        (alive(Some(Turn::Asked), 0, None), "Отворена"),
        (alive(Some(Turn::Works), 0, None), "Работи"),
        (alive(Some(Turn::Works), 0, Some(Failed)), "Работи"),
        (alive(Some(Turn::Stops), 0, None), "Работи"),
        (alive(Some(Turn::Works), 1, None), "Чака те: искане от Codex"),
        (alive(None, 1, Some(Done)), "Чака те: искане от Codex"),
        (alive(None, 0, Some(Done)), "Готово"),
        (alive(None, 0, Some(Interrupted)), "Спряна от теб"),
        (alive(None, 0, Some(Failed)), "Грешка"),
        (alive(None, 0, Some(Lost)), "Грешка: Codex спря неочаквано"),
        (Conversation { server: Server::Starting, ..alive(None, 0, None) }, "Още не се знае"),
        // The window asks whether Codex uses what the project has set, and starts nothing before.
        (
            Conversation { server: Server::Starting, ..alive(None, 1, None) },
            "Чака те: искане от Codex",
        ),
        (
            Conversation { server: Server::Failed, ..alive(None, 0, None) },
            "Грешка: Codex спря неочаквано",
        ),
        // What waited is gone with the server.
        (
            Conversation { server: Server::Ended { asked: false }, ..alive(None, 2, None) },
            "Грешка: Codex спря неочаквано",
        ),
        (
            Conversation { server: Server::Ended { asked: true }, ..alive(None, 2, None) },
            "Приключила",
        ),
    ] {
        let mut desk = desk(1, &[1]);
        desk.codex(1, &now, NOW);
        assert_eq!(words(&desk, 1), said, "{now:?}");
    }
}

/// The panel does not say today how a turn ended.
#[test]
fn a_codex_turn_that_ended_without_a_word_is_over_and_not_done() {
    let mut desk = desk(1, &[1]);
    desk.codex(1, &alive(Some(Turn::Works), 0, None), NOW);
    let heard = desk.codex(1, &alive(None, 0, None), NOW + 5);
    assert_eq!(words(&desk, 1), "Спряла");
    assert_eq!(kind(heard), Some(Kind::Over(End::Unsaid)));
    // Asked again it stays so, and is not told again.
    assert_eq!(desk.codex(1, &alive(None, 0, None), NOW + 9), Heard::default());
    assert_eq!(desk.mark(1).unwrap().since, Some(NOW + 5));
}

#[test]
fn a_codex_conversation_with_two_requests_is_one_wait() {
    let mut desk = desk(1, &[1]);
    desk.codex(1, &alive(Some(Turn::Works), 0, None), NOW);
    assert_eq!(kind(desk.codex(1, &alive(Some(Turn::Works), 1, None), NOW + 1)), Some(Kind::Waits));
    let second = desk.codex(1, &alive(Some(Turn::Works), 2, None), NOW + 2);
    assert_eq!((second.changed, second.notice), (true, None));
    assert_eq!(words(&desk, 1), "Чака те: искане от Codex (и още 1)");
    assert_eq!(desk.counts(1), Counts { waits: 1, ..Counts::default() });
    assert_eq!(keys(&desk), ["s1"]);
    // One is answered: it still waits, since the first.
    let one = desk.codex(1, &alive(Some(Turn::Works), 1, None), NOW + 3);
    assert_eq!((one.changed, one.notice), (true, None));
    assert_eq!(desk.mark(1).unwrap().since, Some(NOW + 1));
    desk.codex(1, &alive(Some(Turn::Works), 0, None), NOW + 4);
    assert_eq!(words(&desk, 1), "Работи");
}

#[test]
fn the_check_of_the_account_is_a_wait_and_lies_over_everything() {
    for state in [Claude::Works, permission(), done(), failed(), Claude::Ready] {
        let mut desk = desk(1, &[1]);
        desk.claude(1, &standing(state.clone(), NOW));
        desk.account(1, &other_account(), NOW + 1);
        let more = if state == permission() { " (и още 1)" } else { "" };
        assert_eq!(words(&desk, 1), format!("Чака те: влязъл е друг акаунт{more}"));
        // Behind it is what the client said.
        assert_eq!(desk.behind(1).len(), 2);
        // The right account again: what was before comes back, with its own time.
        desk.account(1, &right_account(), NOW + 2);
        assert_eq!(class(&desk, 1), {
            let mut plain = common::desk(1, &[1]);
            plain.claude(1, &standing(state, NOW));
            class(&plain, 1)
        });
        assert_eq!(desk.mark(1).unwrap().since, Some(NOW));
    }
}

#[test]
fn a_hold_before_a_new_start_is_seen_on_a_closed_session() {
    let mut desk = desk(1, &[1]);
    desk.account(1, &never_confirmed(), NOW);
    assert_eq!(words(&desk, 1), "Чака те: потвърди акаунта");
    // The session is closed: nothing is asked of the user any more.
    desk.claude(1, &standing(Claude::Ended { why: None }, NOW + 1));
    assert_eq!(words(&desk, 1), "Приключила");
    // Before the next start the check holds again, and an old word takes nothing back.
    desk.account(1, &other_account(), NOW + 2);
    desk.claude(1, &standing(Claude::Ended { why: None }, NOW + 1));
    assert_eq!(words(&desk, 1), "Чака те: влязъл е друг акаунт");
}

#[test]
fn a_task_speaks_for_a_session_without_a_source() {
    for (state, said) in [
        (Task::Queued, "Още не се знае"),
        (Task::Working, "Работи"),
        (Task::Waiting, "Чака те: въпрос по задачата"),
        (Task::Review, "Готово"),
        (Task::Done, "Готово"),
        (Task::Interrupted, "Спряна от теб"),
        (Task::Failed, "Грешка"),
    ] {
        let mut desk = desk(1, &[1]);
        desk.task(&task(7, 1, state, NOW));
        assert_eq!(words(&desk, 1), said);
    }
}

#[test]
fn the_word_of_the_client_goes_before_the_task_except_for_its_question() {
    let mut desk = desk(1, &[1]);
    desk.task(&task(7, 1, Task::Queued, NOW));
    desk.claude(1, &standing(Claude::Ready, NOW));
    desk.task(&task(7, 1, Task::Failed, NOW + 1));
    assert_eq!(words(&desk, 1), "Отворена");
    desk.claude(1, &standing(done(), NOW + 2));
    desk.task(&task(7, 1, Task::Waiting, NOW + 3));
    assert_eq!(words(&desk, 1), "Чака те: въпрос по задачата");
    // Under a hold the question is told as one more.
    desk.account(1, &other_account(), NOW + 3);
    assert_eq!(words(&desk, 1), "Чака те: влязъл е друг акаунт (и още 1)");
    desk.account(1, &right_account(), NOW + 3);
    // The client waits for the same answer: one question, not two.
    desk.claude(1, &standing(Claude::Waits { what: claude::For::Answer, more: 0 }, NOW + 4));
    assert_eq!(words(&desk, 1), "Чака те: отговор");
    assert_eq!(desk.behind(1).len(), 2);
}

/// A turn that was not finished never looks like one that was, whoever stopped it.
#[test]
fn what_was_stopped_does_not_look_done() {
    let over = |how| Claude::Over { how, background: 0 };
    let mut desk = desk(1, &[1, 2, 3, 4, 5]);
    desk.claude(1, &standing(done(), NOW));
    desk.claude(2, &standing(over(claude::End::Interrupted), NOW));
    desk.claude(3, &standing(over(claude::End::Unsaid), NOW));
    // Project Desk was closed while the task was in work: not by the user's word.
    let mut broken = task(7, 4, Task::Interrupted, NOW);
    broken.cause = Some(desk_tasks::Cause::Restart);
    desk.task(&broken);
    broken = task(8, 5, Task::Interrupted, NOW);
    broken.cause = None;
    desk.task(&broken);
    let seen: Vec<_> = (1..=5).map(|s| (words(&desk, s), look(&desk, s))).collect();
    let stopped = |words: &str| (words.to_owned(), Look::Stopped);
    assert_eq!(
        seen,
        [
            ("Готово".to_owned(), Look::Over),
            stopped("Спряна от теб"),
            stopped("Спряла"),
            stopped("Прекъсната"),
            stopped("Спряла"),
        ]
    );
}

#[test]
fn a_session_that_was_never_started_says_so_until_it_speaks() {
    let mut desk = desk(1, &[1, 2, 3]);
    // Of 9 the window tells first, and gives the session after that.
    assert_eq!(desk.set_never_started([1, 2, 9]), Heard { changed: true, notice: None });
    assert_eq!(words(&desk, 1), "Не е пускана");
    assert_eq!((class(&desk, 1), look(&desk, 1)), (Class::NotKnown, Look::NotStarted));
    assert_eq!(desk.mark(1).unwrap().since, None);
    assert_eq!((words(&desk, 3).as_str(), look(&desk, 3)), ("Още не се знае", Look::NotKnown));
    assert_eq!(desk.set_never_started([1, 2, 9]), Heard::default());
    desk.set_sessions(places(1, &[1, 2, 3, 9]));
    assert_eq!(words(&desk, 9), "Не е пускана");
    assert_eq!((desk.counts(1), desk.entries()), (Counts::default(), vec![]));

    // A task that only waits for it changes nothing; the check of the account goes before it.
    desk.task(&task(7, 2, Task::Queued, NOW));
    assert_eq!(words(&desk, 2), "Не е пускана");
    desk.account(2, &never_confirmed(), NOW);
    assert_eq!(words(&desk, 2), "Чака те: потвърди акаунта");
    assert_eq!(desk.behind(2)[1], State::NotStarted);
    desk.account(2, &right_account(), NOW);
    assert_eq!(words(&desk, 2), "Не е пускана");

    // Its program runs: from here on nothing is known, also before the window says so.
    desk.claude(1, &standing(Claude::NotKnown, NOW + 1));
    assert_eq!(words(&desk, 1), "Още не се знае");
    desk.codex(9, &Conversation { server: Server::Starting, ..alive(None, 0, None) }, NOW + 1);
    assert_eq!(words(&desk, 9), "Още не се знае");
    // A program with no source of its own: the word of the window is enough.
    assert!(desk.set_never_started([]).changed);
    assert_eq!(words(&desk, 2), "Още не се знае");
}

/// Between the end of a conversation and the end of its program, and when a program stays.
#[test]
fn a_conversation_that_is_over_says_that_its_program_still_runs() {
    let mut desk = desk(1, &[1, 2, 3]);
    let ended = || standing(Claude::Ended { why: Some("prompt_input_exit".into()) }, NOW + 1);
    desk.claude(1, &standing(done(), NOW));
    // That a program runs says nothing of what it does.
    assert_eq!(desk.set_running([1, 2]), Heard::default());
    assert_eq!([1, 2].map(|n| words(&desk, n)), ["Готово", "Още не се знае"]);
    let heard = desk.claude(1, &ended());
    assert_eq!((heard.changed, heard.notice), (true, None));
    assert_eq!(words(&desk, 1), "Приключила, програмата още работи");
    assert_eq!((class(&desk, 1), look(&desk, 1)), (Class::Closed, Look::Closed));
    assert_eq!(desk.set_running([2]), Heard { changed: true, notice: None });
    assert_eq!(words(&desk, 1), "Приключила");
    assert_eq!(desk.mark(1).unwrap().since, Some(NOW + 1));
    // Of an earlier time: what runs now is another program.
    desk.claude(3, &ended());
    let kept = desk.kept();
    let mut desk = common::desk(1, &[1, 2, 3]);
    desk.restore(&kept);
    desk.set_running([3]);
    assert_eq!(words(&desk, 3), "Приключила (отпреди)");
}

/// Of several tasks the one that is done now speaks, else the last one.
#[test]
fn the_active_task_speaks_before_a_later_one() {
    let mut desk = desk(1, &[1]);
    desk.task(&task(3, 1, Task::Queued, NOW));
    desk.task(&task(4, 1, Task::Queued, NOW));
    desk.task(&task(3, 1, Task::Working, NOW + 1));
    desk.task(&task(4, 1, Task::Interrupted, NOW + 2));
    assert_eq!(words(&desk, 1), "Работи");
    desk.task(&task(3, 1, Task::Review, NOW + 3));
    assert_eq!(words(&desk, 1), "Готово");
    // The last one is gone, so the earlier word stands.
    desk.forget_task(3);
    assert_eq!(words(&desk, 1), "Спряна от теб");
}

#[test]
fn handed_over_is_not_work() {
    let mut desk = desk(1, &[1]);
    let mut handed = task(7, 1, Task::Queued, NOW);
    desk.task(&handed);
    handed.handed = true;
    assert!(desk.task(&handed).changed);
    assert_eq!(class(&desk, 1), Class::NotKnown);
    assert_eq!(desk.counts(1).works, 0);
}

/// The lead waits for the results of the others.
#[test]
fn a_lead_that_stepped_aside_does_not_work() {
    let mut desk = desk(1, &[1]);
    desk.task(&task(7, 1, Task::Queued, NOW));
    let mut lead = task(7, 1, Task::Working, NOW + 1);
    desk.task(&lead);
    lead.aside = true;
    let heard = desk.task(&lead);
    assert_eq!((heard.changed, heard.notice), (true, None));
    assert_eq!(words(&desk, 1), "Отворена");
}

#[test]
fn a_report_for_a_session_that_is_not_there_changes_nothing() {
    let mut desk = desk(1, &[1]);
    assert_eq!(desk.claude(9, &standing(permission(), NOW)), Heard::default());
    assert_eq!(desk.codex(9, &alive(None, 1, None), NOW), Heard::default());
    assert_eq!(desk.account(9, &other_account(), NOW), Heard::default());
    assert_eq!(desk.set_front(Some(9)), Heard::default());
    assert!(desk.entries().is_empty() && desk.behind(9).is_empty());
}

#[test]
fn a_removed_session_is_forgotten_and_the_others_stay() {
    let mut desk = desk(1, &[1, 2]);
    desk.claude(1, &standing(permission(), NOW));
    desk.claude(2, &standing(done(), NOW));
    desk.set_sessions(places(5, &[2, 3]));
    assert_eq!(desk.mark(1), None);
    assert_eq!(keys(&desk), ["s2"], "it is still not seen");
    assert_eq!(desk.counts(5), Counts { over: 1, ..Counts::default() });
    // The number comes back as a new session.
    desk.set_sessions(places(1, &[1]));
    assert_eq!(class(&desk, 1), Class::NotKnown);
}

#[test]
fn the_two_numbers_and_the_one_colour() {
    let mut desk = desk(1, &[1, 2, 3, 4, 5]);
    let mut colours = vec![];
    for (session, state) in
        [(1, done()), (2, Claude::Works), (3, failed()), (4, permission()), (5, Claude::Works)]
    {
        desk.claude(session, &standing(state, NOW));
        colours.push(desk.counts(1).colour().unwrap());
    }
    use Colour::*;
    assert_eq!(colours, [Over, Works, Failed, Waits, Waits]);
    assert_eq!(desk.counts(1), Counts { works: 2, waits: 1, failed: 1, over: 1 });
    assert_eq!(desk.counts(1).words(), "работят: 2 · чакат те: 1");
    assert_eq!(desk.counts(2).words(), "");
}

/// The words for the account cover every code of `desk-accounts`.
#[test]
fn every_answer_about_the_account_has_its_words() {
    let mut codes = vec![];
    for answer in every_answer() {
        let mut desk = desk(1, &[1]);
        desk.account(1, &answer, NOW);
        codes.push(answer.code());
        if answer.code().starts_with("same") {
            assert_eq!(class(&desk, 1), Class::NotKnown);
        } else {
            assert_eq!(class(&desk, 1), Class::Waits);
            assert_ne!(words(&desk, 1), "Чака те: провери акаунта", "{}", answer.code());
        }
    }
    let source = include_str!("../../desk-accounts/src/check.rs");
    let (_, all) = source.split_once("pub fn code(").unwrap();
    let (all, _) = all.split_once("\n    }\n").unwrap();
    for code in all.split('"').skip(1).step_by(2).filter(|code| *code != "refused") {
        assert!(codes.contains(&code), "{code}");
    }
}

#[test]
fn a_program_rests_only_when_it_has_said_that_nothing_of_it_goes_on() {
    let over = |how, background| Claude::Over { how, background };
    for (state, rests) in [
        (Claude::Ready, true),
        (done(), true),
        (over(claude::End::Done, 1), false),
        (over(claude::End::Interrupted, 0), false),
        (over(claude::End::Unsaid, 0), false),
        (failed(), false),
        (Claude::NotKnown, false),
        (Claude::Works, false),
        (permission(), false),
        (Claude::Ended { why: None }, false),
    ] {
        let mut desk = desk(1, &[1]);
        desk.claude(1, &standing(state.clone(), NOW));
        assert_eq!(desk.own(1).unwrap().rests(), rests, "{state:?}");
    }
}
