//! The bridge without a window: made-up sources on one side, a page that has only what was
//! sent to it on the other, and a Windows that writes the notices down.

mod common;

use common::*;
use desk_claude_state::For;
use desk_overview_bridge::*;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn show(session: i64, text: &str) -> Told {
    Told::Show(session, text.into())
}

/// Line 137 of the plan: 25 conversations, four work, one waits, the others are saved.
#[test]
fn the_picture_of_the_plan() {
    let room = Room::new();
    for session in [1, 2, 6, 11] {
        room.claude(session, Claude::Works);
    }
    room.desk.task(&task(1, 3, Task::Working, 1));
    room.claude(3, waits(For::Answer));
    room.desk.task(&task(1, 3, Task::Waiting, 2));
    room.settled();
    room.page.see(|p| {
        let numbers: Vec<_> = (1..=5).map(|n| p.numbers(n)).collect();
        assert_eq!(numbers, [(2, 1), (1, 0), (1, 0), (0, 0), (0, 0)]);
        assert_eq!(p.projects[&1].words, "работят: 2 · чакат те: 1");
        let groups: Vec<_> = p.groups.iter().map(|g| g.words).collect();
        assert_eq!(groups, ["Чакат те", "Грешки", "Готови за преглед", "Работят"]);
        assert_eq!(p.part("Чакат те"), ["s3"]);
        assert_eq!(p.part("Работят").len(), 4);
        // Project, session, account, task and question: everything that a row names.
        let row = &p.rows["s3"];
        let names = [&row.project_name, &row.session_name, &row.account_name, &row.task_name];
        let names = names.map(|name| name.as_deref().unwrap());
        assert_eq!(names, ["Проект 1", "Сесия 3", "Claude, служебен", "Класиране"]);
        assert_eq!(row.question.as_deref(), Some("Да включим ли съвместими продукти?"));
        assert_eq!(row.words, "Чака те: отговор");
        assert_eq!(row.place, Where { project: 1, session: 3, task: Some(1) });
        assert_eq!(p.marks[&3].behind, ["Чака те: отговор", "Чака те: въпрос по задачата"]);
        assert_eq!(p.words(20), "Още не се знае");
    });
    assert_eq!(room.ended(), [show(3, "Проект 1\nСесия 3: Чака те")]);
}

#[test]
fn every_event_of_the_strip_gives_its_mark_and_one_notice() {
    let room = Room::new();
    let one = "Проект 1";
    room.claude(1, Claude::Works);
    assert_eq!(room.words(1), "Работи");
    assert_eq!(room.told(0), []);

    room.claude(1, permission());
    room.desk.set_question(1, Some("Да изпълня ли „npm test“?".into()));
    assert_eq!(room.words(1), "Чака те: разрешение за Bash");
    let question = || room.page.see(|p| p.rows.get("s1").and_then(|row| row.question.clone()));
    assert_eq!(question().as_deref(), Some("Да изпълня ли „npm test“?"));

    // What can be answered on the row goes with its question, and with nothing else.
    let answer = || room.page.see(|p| p.rows.get("s1").and_then(|row| row.answer.clone()));
    assert_eq!(answer(), None);
    room.desk.set_answer(1, Some(serde_json::json!({ "who": "Codex" })));
    room.settled();
    assert_eq!(answer().unwrap()["who"], "Codex");

    // Answered: the notice is no longer true, and the question belongs to what is over.
    room.claude(1, Claude::Works);
    assert_eq!(room.words(1), "Работи");
    room.claude(1, permission());
    room.settled();
    assert_eq!(question(), None);
    assert_eq!(answer(), None);
    room.claude(1, failed());
    assert_eq!(room.words(1), "Грешка: лимитът е достигнат");
    room.claude(2, Claude::Works);
    room.claude(2, done());
    assert_eq!(room.words(2), "Готово");
    assert_eq!(room.page.see(|p| p.part("Готови за преглед").join(",")), "s2");

    room.desk.account(6, &account("ina@example.com"));
    assert_eq!(room.words(6), "Чака те: влязъл е друг акаунт");
    room.desk.account(6, &account("ana@example.com"));
    assert_eq!(room.words(6), "Още не се знае");

    room.desk.codex(11, &codex(Some(Turn::Works), 2, None));
    assert_eq!(room.words(11), "Чака те: искане от Codex (и още 1)");
    assert_eq!(room.page.see(|p| p.numbers(3)), (0, 1), "two requests are one that waits");
    assert_eq!(
        room.ended(),
        [
            show(1, &format!("{one}\nСесия 1: Чака те")),
            Told::Back(1),
            show(1, &format!("{one}\nСесия 1: Чака те")),
            Told::Back(1),
            show(1, &format!("{one}\nСесия 1: Грешка")),
            show(2, &format!("{one}\nСесия 2: Готово")),
            show(6, "Проект 2\nСесия 6: Чака те"),
            Told::Back(6),
            show(11, "Проект 3\nСесия 11: Чака те"),
        ]
    );
}

#[test]
fn never_started_and_stopped_reach_the_page_apart_from_the_rest() {
    let room = Room::new();
    let look = |session| {
        room.settled();
        room.page.see(|p| (p.words(session).to_owned(), p.marks[&session].look))
    };
    room.desk.set_never_started([1, 2]);
    assert_eq!(look(1), ("Не е пускана".into(), Look::NotStarted));
    assert_eq!(look(3), ("Още не се знае".into(), Look::NotKnown));
    room.claude(1, Claude::Works);
    room.claude(1, Claude::Over { how: desk_claude_state::End::Interrupted, background: 0 });
    assert_eq!(look(1), ("Спряна от теб".into(), Look::Stopped));
    assert!(room.desk.broke_off(1) && !room.desk.rests(1) && !room.desk.broke_off(2));
    room.claude(1, done());
    assert!(!room.desk.broke_off(1));
    assert_eq!(look(1), ("Готово".into(), Look::Over));
    assert_eq!(look(2), ("Не е пускана".into(), Look::NotStarted));
    room.desk.set_running([1]);
    room.claude(1, Claude::Ended { why: Some("logout".into()) });
    assert_eq!(look(1), ("Приключила, програмата още работи".into(), Look::Closed));
    room.desk.set_running([]);
    assert_eq!(look(1), ("Приключила".into(), Look::Closed));
}

/// The word at the end of a narrow row. The mark has it too, for a row whose entry is gone.
#[test]
fn a_state_has_one_short_word() {
    let room = Room::new();
    let short = |session: i64| {
        room.settled();
        let key = format!("s{session}");
        room.page.see(|p| (p.rows.get(&key).map(|row| row.short), p.marks[&session].short))
    };
    let is = |session, word| assert_eq!(short(session), (Some(word), word));
    assert_eq!(short(1), (None, "Не се знае"));
    room.desk.set_never_started([2]);
    assert_eq!(short(2), (None, "Не е пускана"));
    room.claude(1, Claude::Works);
    is(1, "Работи");
    let all = [
        (For::Answer, "Въпрос"),
        (For::Plan, "План"),
        (For::Permission { tool: Some("Bash".into()) }, "Разрешение"),
    ];
    for (what, word) in all {
        room.claude(1, waits(what));
        is(1, word);
    }
    room.claude(1, failed());
    is(1, "Грешка");
    room.claude(3, Claude::Works);
    room.claude(3, done());
    is(3, "Готово");
    room.claude(4, Claude::Works);
    room.claude(4, Claude::Over { how: desk_claude_state::End::Interrupted, background: 0 });
    assert_eq!(short(4).1, "Спряна");
    room.desk.account(6, &account("ina@example.com"));
    is(6, "Акаунт");
    room.desk.codex(11, &codex(Some(Turn::Works), 2, None));
    is(11, "Искане");
    // A failed task is told by its session, one that broke off by itself.
    let all = [
        (7, Task::Review, "За преглед"),
        (8, Task::Failed, "Грешка"),
        (9, Task::Interrupted, "Прекъсната"),
    ];
    for (number, state, word) in all {
        let cause = (state == Task::Interrupted).then_some(desk_tasks::Cause::Restart);
        room.desk.task(&desk_tasks::Task { cause, ..task(number, number + 9, state, 1) });
        room.settled();
        let seen = room.page.see(|p| {
            let mut about = p.rows.values().filter(|row| row.place.task == Some(number));
            about.next().map(|row| (row.key.clone(), row.short))
        });
        assert_eq!(seen.map(|(_, short)| short), Some(word));
    }
}

/// Without the sign of `settled`, which makes everything look new.
#[test]
fn one_report_alone_reaches_the_page() {
    let room = Room::new();
    room.claude(1, Claude::Works);
    room.page.until("its mark", |p| (p.words(1) == "Работи").then_some(()));
    room.page.see(|p| {
        let last = p.pieces.last().unwrap();
        assert_eq!((last.marks.len(), last.rows.len(), last.projects.len()), (1, 1, 1));
    });
    room.desk.set_sessions(sessions(26));
    room.page.until("the new one", |p| p.marks.contains_key(&26).then_some(()));
    room.desk.task(&task(1, 9, Task::Waiting, 1));
    room.page.until("the task", |p| (p.words(9) == "Чака те: въпрос по задачата").then_some(()));
}

#[test]
fn the_tasks_of_the_beginning_are_no_news() {
    let paper = Paper::default();
    let desk = Desk::new(paper.clone(), |_| {});
    let tasks = [task(1, 3, Task::Waiting, 1), task(2, 4, Task::Review, 2)];
    desk.begin(names(), sessions(5), None, &tasks);
    let page = watch(&desk, "main");
    page.until("the rows", |p| (p.order == ["s3", "t2"]).then_some(()));
    let asked = page.see(|p| p.rows["s3"].question.clone());
    assert_eq!(asked.as_deref(), Some("Да включим ли съвместими продукти?"));
    assert_eq!(ended(desk, &paper), []);
}

#[test]
fn after_the_end_nothing_is_heard() {
    let room = Room::new();
    room.claude(1, permission());
    assert_eq!(room.told(1), [show(1, "Проект 1\nСесия 1: Чака те")]);
    room.desk.close();
    let memory = room.memories.see(|all| all.last().cloned());
    // The programs of the sessions end after it.
    room.claude(1, failed());
    room.claude(2, failed());
    room.desk.set_front(Some(2));
    std::thread::sleep(Duration::from_millis(1300));
    assert_eq!(room.memories.see(|all| all.last().cloned()), memory);
    assert_eq!(room.ended(), [show(1, "Проект 1\nСесия 1: Чака те")]);
}

#[test]
fn what_is_told_twice_is_one_notice_and_nothing_new_for_the_page() {
    let room = Room::new();
    room.claude(1, permission());
    room.settled();
    let pieces = room.page.see(|p| p.pieces.len());
    for _ in 0..5 {
        room.claude(1, permission());
    }
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(room.page.see(|p| p.pieces.len()), pieces, "nothing is sent when nothing changed");
    assert_eq!(room.ended(), [show(1, "Проект 1\nСесия 1: Чака те")]);
}

#[test]
fn the_session_in_front_gives_no_notice() {
    let room = Room::new();
    room.desk.set_front(Some(1));
    room.claude(1, permission());
    room.claude(2, permission());
    assert_eq!(room.told(1), [show(2, "Проект 1\nСесия 2: Чака те")]);
    // He came to it by himself: the notice says nothing new.
    room.desk.set_front(Some(2));
    assert_eq!(room.told(2).last(), Some(&Told::Back(2)));
    // Still waiting, and no word of it when he goes away.
    room.desk.set_front(None);
    room.settled();
    assert_eq!(room.page.see(|p| p.numbers(1)), (0, 2));
    assert_eq!(room.ended(), [show(2, "Проект 1\nСесия 2: Чака те"), Told::Back(2)]);
}

#[test]
fn the_switch() {
    let room = Room::new();
    let on = |on| Some(Switch { on, trouble: None });
    room.settled();
    assert_eq!(room.page.see(|p| p.notices.clone()), on(true));
    room.claude(1, permission());
    room.desk.set_notices(false);
    room.claude(2, permission());
    assert_eq!(room.told(2), [show(1, "Проект 1\nСесия 1: Чака те"), Told::Back(1)]);
    assert_eq!(room.page.see(|p| p.notices.clone()), on(false));
    // What came meanwhile is on the screen and is not told later.
    assert_eq!(room.words(2), "Чака те: разрешение за Bash");
    room.desk.set_notices(true);
    room.claude(2, permission());
    room.claude(3, permission());
    assert_eq!(room.ended()[2..], [show(3, "Проект 1\nСесия 3: Чака те")]);
}

#[test]
fn a_restart_shows_what_was_and_says_nothing_works() {
    let before = Room::new();
    before.claude(1, Claude::Works);
    before.claude(2, permission());
    before.claude(3, Claude::Works);
    before.claude(3, done());
    before.claude(4, failed());
    before.desk.set_notices(false);
    before.desk.close();
    let memory = before.memories.see(|all| all.last().cloned().unwrap());
    // The end of the programs, after the last word, changes nothing.
    before.claude(1, failed());
    before.claude(2, Claude::Ended { why: None });
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(before.memories.see(|all| all.last().cloned().unwrap()), memory);
    // Three notices, taken back by the switch; the last thing is the clearing.
    assert_eq!(before.ended()[3..], [Told::Back(2), Told::Back(3), Told::Back(4)]);

    // As it is written on the disk: numbers and states, no name and no text.
    let text = serde_json::to_string(&memory).unwrap();
    assert!(!text.contains("Проект") && !text.contains("Bash"), "{text}");
    let memory: Memory = serde_json::from_str(&text).unwrap();
    let room = Room::with(25, Some(&memory), Paper::default());
    room.page.see(|p| {
        assert_eq!(p.words(1), "Още не се знае. Преди затварянето работеше");
        assert_eq!(p.words(2), "Още не се знае. Преди затварянето те чакаше");
        assert_eq!(p.words(3), "Готово (отпреди)");
        assert_eq!(p.words(4), "Грешка (отпреди)");
        assert!(p.marks[&3].kept && !p.marks[&9].kept);
        assert!(p.marks[&3].behind.is_empty(), "no source has spoken yet");
        assert!(p.marks.values().all(|mark| mark.words != "Работи"));
        assert_eq!(p.part("Работят"), Vec::<&str>::new());
        assert_eq!(p.part("Готови за преглед"), ["s3"]);
        assert_eq!(p.numbers(1), (0, 0), "what is remembered is not counted");
        assert_eq!(p.notices, Some(Switch { on: false, trouble: None }));
    });
    // Only the clearing at the start, which takes away what a sudden end had left.
    assert_eq!(room.ended(), []);
}

#[test]
fn the_memory_is_written_when_it_changed_and_not_with_every_event() {
    let room = Room::new();
    let begun = Instant::now();
    let pieces = room.page.see(|p| p.pieces.len());
    for _ in 0..100 {
        room.claude(1, Claude::Works);
        std::thread::sleep(Duration::from_millis(3));
        room.claude(1, permission());
        std::thread::sleep(Duration::from_millis(3));
    }
    // The page too gets what comes fast in pieces, at most 40 a second.
    let most = begun.elapsed().as_millis() as usize / 25 + 2;
    let pieces = room.page.see(|p| p.pieces.len()) - pieces;
    assert!(pieces <= most, "{pieces} pieces, {most} at most");
    let last = |m: &Vec<Memory>| m.last().is_some_and(|m| format!("{m:?}").contains("Waits"));
    room.memories.until("the last state", |m| last(m).then_some(()));
    // One at once, and one for each second that has begun.
    let most = begun.elapsed().as_secs() as usize + 2;
    assert!(room.memories.see(Vec::len) <= most, "{}", room.memories.see(Vec::len));
    let written = room.memories.see(Vec::len);
    room.claude(1, permission());
    std::thread::sleep(Duration::from_millis(1300));
    assert_eq!(room.memories.see(Vec::len), written);
}

#[test]
fn a_thousand_sessions_at_once() {
    let room = Room::with(1000, None, Paper::default());
    let begun = Instant::now();
    for session in 1..=1000 {
        room.claude(session, if session % 2 == 0 { Claude::Works } else { permission() });
    }
    room.settled();
    assert!(begun.elapsed() < Duration::from_secs(5), "{:?}", begun.elapsed());
    room.page.see(|p| {
        assert_eq!((p.part("Чакат те").len(), p.part("Работят").len()), (500, 500));
        assert_eq!(p.projects.values().map(|one| one.waits).sum::<usize>(), 500);
        assert!(p.pieces.len() < 200, "joined: {}", p.pieces.len());
    });
    assert_eq!(room.told(500).len(), 500);
    // One more event sends only what it changed.
    room.claude(2, permission());
    room.settled();
    let last = room.page.see(|p| p.pieces.iter().rev().find(|u| !u.marks.is_empty()).cloned());
    let last = last.unwrap();
    assert_eq!((last.marks.len(), last.rows.len(), last.projects.len()), (1, 1, 1));
    assert_eq!(room.ended().len(), 501);
}

#[test]
fn many_threads_tell_and_the_page_has_the_last_word() {
    let room = Room::new();
    std::thread::scope(|scope| {
        for session in 1..=25 {
            let desk = room.desk.clone();
            scope.spawn(move || {
                for _ in 0..100 {
                    desk.claude(session, &standing(Claude::Works));
                    desk.claude(session, &standing(permission()));
                }
                desk.claude(session, &standing(Claude::Works));
            });
        }
    });
    room.settled();
    room.page.see(|p| {
        assert_eq!(p.part("Работят").len(), 25);
        assert_eq!(p.order.len(), 25);
    });
    // Every notice that was shown was taken back: nobody waits.
    let told = room.ended();
    let count = |what: fn(&Told) -> bool| told.iter().filter(|one| what(one)).count();
    assert_eq!(
        count(|one| matches!(one, Told::Show(..))),
        count(|one| matches!(one, Told::Back(_)))
    );
}

#[test]
fn a_page_that_comes_later_or_again_gets_everything() {
    let room = Room::new();
    room.claude(1, permission());
    room.settled();
    let other = watch(&room.desk, "other");
    other.see(|p| {
        assert_eq!(p.pieces.len(), 1);
        assert_eq!((p.marks.len(), p.part("Чакат те")), (25, vec!["s1"]));
    });
    // Loaded again: the new one takes the place of the old one.
    let again = watch(&room.desk, "main");
    let pieces = room.page.see(|p| p.pieces.len());
    room.claude(2, permission());
    again.until("both", |p| (p.part("Чакат те").len() == 2).then_some(()));
    other.until("both", |p| (p.part("Чакат те").len() == 2).then_some(()));
    assert_eq!(room.page.see(|p| p.pieces.len()), pieces);
}

#[test]
fn sessions_and_names_come_and_go() {
    let room = Room::new();
    room.claude(1, permission());
    room.claude(6, Claude::Works);
    room.settled();
    // Without the first project, and with a name less.
    let mut left: Vec<_> = sessions(25).into_iter().filter(|s| s.project != 1).collect();
    left[0].name = None;
    room.desk.set_sessions(left);
    let mut names = names();
    names.projects.remove(&1);
    names.projects.remove(&2);
    names.accounts.clear();
    room.desk.set_names(names);
    room.settled();
    room.page.see(|p| {
        assert_eq!(p.marks.len(), 20);
        assert_eq!(p.projects.keys().copied().collect::<Vec<_>>(), [2, 3, 4, 5]);
        assert_eq!(p.order, ["s6"]);
        let row = &p.rows["s6"];
        assert_eq!(
            (&row.project_name, &row.session_name, &row.account_name),
            (&None, &None, &None)
        );
    });
    room.claude(6, permission());
    let told = room.told(3);
    assert_eq!(told[1..], [Told::Back(1), show(6, "Проект без име\nЧака те")]);
    // One that the window does not have is not heard.
    room.claude(1, permission());
    assert_eq!(room.ended(), told);
}

#[test]
fn a_task_has_its_own_row_and_goes_when_forgotten() {
    let room = Room::new();
    room.desk.task(&task(7, 8, Task::Working, 1));
    room.desk.task(&task(7, 8, Task::Review, 2));
    room.settled();
    room.page.see(|p| {
        assert_eq!(p.part("Готови за преглед"), ["t7"]);
        let row = &p.rows["t7"];
        assert_eq!((row.words.as_str(), &row.question), ("Резултат за преглед", &None));
        assert_eq!(row.place, Where { project: 2, session: 8, task: Some(7) });
    });
    // Its session asks about something else: that is not the question of this task.
    room.claude(8, permission());
    room.desk.set_question(8, Some("Да изпълня ли „npm test“?".into()));
    room.desk.set_answer(8, Some(serde_json::json!({})));
    room.settled();
    room.page.see(|p| {
        assert_eq!(p.order, ["s8", "t7"]);
        assert!(p.rows["s8"].question.is_some() && p.rows["t7"].question.is_none());
        assert!(p.rows["s8"].answer.is_some() && p.rows["t7"].answer.is_none());
    });
    room.claude(8, Claude::Ready);
    room.desk.forget_task(7);
    room.settled();
    assert!(room.page.see(|p| p.order.is_empty() && p.rows.is_empty()));
}

#[test]
fn a_pressed_notice_leads_to_its_session() {
    let mut names = names();
    names.projects.insert(2, "натисни ме".into());
    let room = Room::new();
    room.desk.set_names(names);
    // This Windows presses the notice at once, while it is still being shown.
    room.claude(7, permission());
    let place = room.page.until("the way", |p| p.went.first().copied());
    assert_eq!(place, Where { project: 2, session: 7, task: None });
    // A notice that stayed after its session was closed leads nowhere.
    room.desk.press(400);
    room.desk.press(8);
    let went = room.page.until("the second", |p| (p.went.len() > 1).then(|| p.went.clone()));
    assert_eq!(went.iter().map(|w| w.session).collect::<Vec<_>>(), [7, 8]);
}

#[test]
fn a_notice_that_windows_did_not_take_is_said() {
    let room = Room::with(25, None, Paper { refuses: true, ..Paper::default() });
    room.claude(1, permission());
    let trouble = |p: &Page| p.notices.clone().and_then(|n| n.trouble);
    let said = room.page.until("the trouble", trouble);
    assert_eq!(said, "Windows не прие");
    room.desk.set_notices(false);
    room.settled();
    assert_eq!(room.page.see(trouble), None);
}

#[test]
fn nothing_is_heard_before_the_beginning_and_the_threads_end_with_the_desk() {
    let paper = Paper::default();
    let alive = Arc::new(());
    let held = Arc::clone(&alive);
    let desk = Desk::new(paper.clone(), move |_| drop(Arc::clone(&held)));
    desk.claude(1, &standing(permission()));
    desk.set_notices(false);
    let page = watch(&desk, "main");
    std::thread::sleep(Duration::from_millis(100));
    page.see(|p| assert!(p.marks.is_empty() && p.order.is_empty()));
    desk.begin(names(), sessions(5), None, []);
    page.until("the beginning", |p| (p.marks.len() == 5).then_some(()));
    assert_eq!(page.see(|p| p.notices.clone()), Some(Switch { on: true, trouble: None }));
    drop(desk);
    gone(&alive);
    // In order: a notice from before the beginning would stand before the clearing.
    gone(&paper.told);
    assert_eq!(paper.told.see(Vec::clone), [Told::Clear]);
}

#[test]
fn the_page_gets_the_forms_that_it_expects() {
    let room = Room::new();
    room.claude(3, done());
    room.settled();
    let page = room.page.see(|p| p.pieces.iter().rev().find(|u| u.order.is_some()).cloned());
    let text = serde_json::to_value(Word::Picture(page.unwrap())).unwrap();
    let row = &text["picture"]["rows"][0];
    assert_eq!(row["group"], "review");
    assert_eq!(row["where"], serde_json::json!({ "project": 1, "session": 3, "task": null }));
    assert_eq!(row["projectName"], "Проект 1");
    assert_eq!(text["picture"]["marks"][0]["class"], "over");
    assert_eq!(text["picture"]["projects"][0]["colour"], "over");
    let go = Word::Go(Where { project: 1, session: 3, task: None });
    assert_eq!(serde_json::to_value(go).unwrap()["go"]["session"], 3);
}

/// For the record of the day: each change once and at once, and none that the page alone sees.
#[test]
fn the_standings_are_told_in_their_order() {
    let desk = Desk::new(Paper::default(), |_| {});
    let (tell, told) = std::sync::mpsc::channel();
    desk.on_standings(move |all: Vec<Stands>| tell.send(all).unwrap());
    let one = |state: Claude| desk.claude(1, &standing(state));
    one(Claude::Works);
    assert!(told.try_recv().is_err(), "nothing is said before the beginning");
    desk.begin(names(), sessions(2), None, []);
    desk.set_running([1, 2]);
    one(Claude::Works);
    one(Claude::Works);
    desk.set_front(Some(1));
    desk.set_notices(false);
    one(waits(For::Answer));
    one(done());
    desk.set_running([2]);
    desk.close();
    one(Claude::Works);
    let all: Vec<_> = told.try_iter().collect();
    assert!(all.iter().all(|now| now.len() == 2 && now[1].state == Said::NotKnown));
    let first: Vec<_> = all.iter().map(|now| (&now[0].state, now[0].runs)).collect();
    let over = Said::Over { how: End::Done, background: 0 };
    let wait = Said::Waits { what: desk_overview_bridge::For::Answer, more: 0 };
    let expected = [
        (&Said::NotKnown, false),
        (&Said::NotKnown, true),
        (&Said::Works, true),
        (&wait, true),
        (&over, true),
        (&over, false),
    ];
    assert_eq!(first, expected);
}

/// What a session did before the closing is not what it does now.
#[test]
fn what_is_only_remembered_is_no_standing() {
    let kept = Arc::new(std::sync::Mutex::new(None));
    let last = Arc::clone(&kept);
    let desk = Desk::new(Paper::default(), move |memory| {
        *last.lock().unwrap() = Some(memory.clone());
    });
    desk.begin(names(), sessions(1), None, []);
    desk.claude(1, &standing(done()));
    desk.close();
    let memory = kept.lock().unwrap().clone();
    let desk = Desk::new(Paper::default(), |_| {});
    let (tell, told) = std::sync::mpsc::channel();
    desk.on_standings(move |all: Vec<Stands>| tell.send(all).unwrap());
    desk.begin(names(), sessions(1), memory.as_ref(), []);
    let all: Vec<_> = told.try_iter().flatten().map(|one| (one.state, one.runs)).collect();
    assert_eq!(all, [(Said::NotKnown, false)]);
}
