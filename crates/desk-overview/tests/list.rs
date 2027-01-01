mod common;
use common::*;
use desk_overview::*;
use desk_tasks as tasks;

/// Line 137 of the plan: five projects with five sessions each, four at work, one that
/// waits, and the rest kept.
#[test]
fn the_picture_of_twenty_five_conversations() {
    let mut desk = Overview::new();
    let all = (1..=5)
        .flat_map(|p| places(p, &[p * 10 + 1, p * 10 + 2, p * 10 + 3, p * 10 + 4, p * 10 + 5]));
    desk.set_sessions(all);
    let rest: Vec<Kept> = (1..=5)
        .flat_map(|p| (1..=5).map(move |s| p * 10 + s))
        .map(|session| kept(session, "over", NOW - 1000))
        .collect();
    desk.restore(&rest);
    for session in [11, 12, 21, 31] {
        desk.claude(session, &standing(Claude::Works, NOW));
    }
    let heard = desk.claude(41, &standing(permission(), NOW));
    assert_eq!(heard.notice, Some(Notice { kind: Kind::Waits, project: 4, session: 41 }));

    let counts: Vec<_> = (1..=5).map(|p| desk.counts(p)).map(|c| (c.works, c.waits)).collect();
    assert_eq!(counts, [(2, 0), (1, 0), (1, 0), (0, 1), (0, 0)]);
    let colours: Vec<_> = (1..=5).map(|p| desk.counts(p).colour()).collect();
    use Colour::*;
    assert_eq!(colours, [Some(Works), Some(Works), Some(Works), Some(Waits), None]);
    assert_eq!(keys(&desk), ["s41", "s11", "s12", "s21", "s31"]);
    let first = &desk.entries()[0];
    assert_eq!((first.project, first.session, &*first.account), (4, 41, "claude-work"));
    assert_eq!(words(&desk, 55), "Готово (отпреди)");
}

fn kept(session: i64, class: &str, since: Time) -> Kept {
    let text = format!(
        r#"{{"session":{session},"class":"{class}","end":"done","since":{since},"seen":true}}"#
    );
    serde_json::from_str(&text).unwrap()
}

#[test]
fn the_groups_come_in_their_order() {
    let mut desk = desk(1, &[1, 2, 3, 4, 5, 6]);
    for (session, state) in [
        (1, done()),
        (2, Claude::Works),
        (3, failed()),
        (4, permission()),
        (5, Claude::Ready),
        (6, Claude::Ended { why: None }),
    ] {
        desk.claude(session, &standing(state, NOW + session));
    }
    let groups: Vec<_> = desk.entries().iter().map(|e| (e.group, e.session)).collect();
    use Group::*;
    assert_eq!(groups, [(Waits, 4), (Failed, 3), (Review, 1), (Works, 2)]);
    let names: Vec<_> = groups.iter().map(|(group, _)| group.words()).collect();
    assert_eq!(names, ["Чакат те", "Грешки", "Готови за преглед", "Работят"]);
}

#[test]
fn a_permission_comes_before_any_other_question() {
    let mut desk = desk(1, &[1, 2, 3, 4, 5]);
    let asks = |what| Claude::Waits { what, more: 0 };
    desk.claude(1, &standing(asks(desk_claude_state::For::Answer), NOW + 1));
    desk.claude(2, &standing(failed(), NOW + 2));
    desk.claude(3, &standing(permission(), NOW + 3));
    desk.claude(4, &standing(asks(desk_claude_state::For::Plan), NOW + 4));
    desk.claude(5, &standing(asks(desk_claude_state::For::Answer), NOW + 5));
    assert_eq!(keys(&desk), ["s3", "s4", "s1", "s5", "s2"]);
}

/// The oldest is first, new ones come after it, and nothing moves while others come and go.
#[test]
fn the_order_stays_while_entries_come_and_go() {
    let mut desk = desk(1, &[1, 2, 3, 4]);
    desk.claude(3, &standing(permission(), NOW + 1));
    desk.claude(1, &standing(permission(), NOW + 2));
    assert_eq!(keys(&desk), ["s3", "s1"]);
    desk.claude(2, &standing(permission(), NOW + 3));
    assert_eq!(keys(&desk), ["s3", "s1", "s2"]);
    // Something changes inside the first wait: the check of the account comes on top.
    desk.account(3, &other_account(), NOW + 4);
    assert_eq!(keys(&desk), ["s3", "s1", "s2"]);
    // The one in the middle is answered.
    desk.claude(1, &standing(Claude::Works, NOW + 5));
    assert_eq!(keys(&desk), ["s3", "s2", "s1"]);
    // It waits again: a new wait, behind the others.
    desk.claude(1, &standing(permission(), NOW + 6));
    assert_eq!(keys(&desk), ["s3", "s2", "s1"]);
    assert_eq!(desk.entries()[2].group, Group::Waits);
    // At the same moment the number decides, and it is always the same.
    desk.claude(4, &standing(permission(), NOW + 3));
    assert_eq!(keys(&desk), ["s3", "s2", "s4", "s1"]);
    assert_eq!(desk.entries(), desk.entries());
}

#[test]
fn a_finished_conversation_stays_until_the_user_has_seen_it() {
    let mut desk = desk(1, &[1, 2]);
    desk.claude(1, &standing(Claude::Works, NOW));
    desk.claude(1, &standing(done(), NOW + 1));
    assert_eq!(keys(&desk), ["s1"]);
    // Another one in front changes nothing.
    assert!(!desk.set_front(Some(2)).changed);
    assert_eq!(keys(&desk), ["s1"]);
    assert!(desk.set_front(Some(1)).changed);
    assert!(keys(&desk).is_empty());
    assert_eq!(words(&desk, 1), "Готово");
    // It ends again while he looks at it, and then while he does not.
    desk.claude(1, &standing(Claude::Works, NOW + 2));
    desk.claude(1, &standing(done(), NOW + 3));
    assert!(keys(&desk).is_empty());
    desk.set_front(None);
    desk.claude(1, &standing(Claude::Works, NOW + 4));
    desk.claude(1, &standing(done(), NOW + 5));
    assert_eq!(keys(&desk), ["s1"]);
}

/// The check of the account lies over a finished conversation when the program closes.
#[test]
fn an_unseen_result_under_a_hold_is_kept_as_unseen() {
    for seen in [false, true] {
        let mut before = desk(1, &[1]);
        before.claude(1, &standing(done(), NOW));
        before.account(1, &other_account(), NOW + 1);
        if seen {
            before.set_front(Some(1));
        }
        let mut desk = desk(1, &[1]);
        desk.restore(&before.kept());
        assert_eq!(words(&desk, 1), "Готово (отпреди)");
        assert_eq!(keys(&desk).is_empty(), seen);
    }
}

/// A turn that the user interrupted is no result.
#[test]
fn an_interrupted_conversation_is_not_for_review() {
    let mut desk = desk(1, &[1]);
    desk.codex(1, &alive(Some(Turn::Works), 0, None), NOW);
    desk.codex(1, &alive(None, 0, Some(LastTurn::Interrupted)), NOW + 1);
    assert!(keys(&desk).is_empty());
}

#[test]
fn a_task_is_named_in_the_entry_of_its_session_and_told_once() {
    let mut desk = desk(1, &[1]);
    desk.task(&task(7, 1, Task::Queued, NOW));
    desk.claude(1, &standing(Claude::Works, NOW + 1));
    desk.task(&task(7, 1, Task::Working, NOW + 1));
    let one = |desk: &Overview| {
        let entries = desk.entries();
        assert_eq!(entries.len(), 1, "{entries:?}");
        entries.into_iter().next().unwrap()
    };
    let entry = one(&desk);
    assert_eq!((&*entry.key, entry.group, entry.task), ("s1", Group::Works, Some(7)));
    // Another task of the session, stopped later by the user, is not the one that it does
    // and has no entry.
    desk.task(&task(6, 1, Task::Interrupted, NOW + 2));
    assert_eq!(one(&desk), entry);
    // The question, by the client and by the task.
    desk.claude(1, &standing(permission(), NOW + 2));
    desk.task(&task(7, 1, Task::Waiting, NOW + 2));
    let entry = one(&desk);
    assert_eq!((&*entry.key, entry.group, entry.task), ("s1", Group::Waits, Some(7)));
    // An error, by both.
    desk.claude(1, &standing(failed(), NOW + 3));
    desk.task(&task(7, 1, Task::Failed, NOW + 3));
    let entry = one(&desk);
    assert_eq!((&*entry.key, entry.group, entry.task), ("s1", Group::Failed, Some(7)));
    // The session goes on with something else; the failed task stays by itself.
    desk.claude(1, &standing(Claude::Works, NOW + 4));
    let entries = desk.entries();
    let found: Vec<_> = entries.iter().map(|e| (&*e.key, e.task)).collect();
    assert_eq!(found, [("t7", Some(7)), ("s1", None)]);
    assert_eq!(entries[0].words(), "Задачата спря с грешка");
    assert_eq!(entries[0].account, "claude-work");
}

#[test]
fn a_result_is_there_until_it_is_accepted() {
    let mut desk = desk(1, &[1, 2]);
    desk.task(&task(7, 1, Task::Queued, NOW));
    desk.task(&task(8, 2, Task::Queued, NOW));
    desk.claude(1, &standing(Claude::Works, NOW));
    desk.claude(1, &standing(done(), NOW + 1));
    desk.task(&task(7, 1, Task::Review, NOW + 2));
    // The other session has no client that speaks.
    desk.task(&task(8, 2, Task::Review, NOW + 3));
    assert_eq!(keys(&desk), ["t7", "t8"]);
    assert_eq!(desk.entries()[0].words(), "Резултат за преглед");
    // Seen is not accepted.
    desk.set_front(Some(1));
    assert_eq!(keys(&desk), ["t7", "t8"]);
    desk.set_front(None);
    desk.task(&task(7, 1, Task::Done, NOW + 4));
    desk.task(&task(8, 2, Task::Done, NOW + 4));
    assert!(keys(&desk).is_empty());
}

#[test]
fn a_task_given_to_another_session_leaves_the_first() {
    let mut desk = desk(1, &[1, 2]);
    desk.task(&task(7, 1, Task::Queued, NOW));
    desk.task(&task(7, 1, Task::Working, NOW + 1));
    assert_eq!(words(&desk, 1), "Работи");
    desk.task(&task(7, 2, Task::Queued, NOW + 2));
    assert_eq!((class(&desk, 1), class(&desk, 2)), (Class::NotKnown, Class::NotKnown));
    desk.task(&task(7, 2, Task::Working, NOW + 3));
    assert_eq!((class(&desk, 1), class(&desk, 2)), (Class::NotKnown, Class::Works));
}

/// The session of a task was removed: the entry stands by itself, with the account of the
/// task.
#[test]
fn a_task_without_its_session() {
    let mut desk = desk(1, &[1]);
    desk.task(&task(7, 9, Task::Review, NOW));
    let entry = &desk.entries()[0];
    assert_eq!((entry.session, &*entry.account), (9, "codex-work"));
    desk.forget_task(7);
    assert!(desk.entries().is_empty());
}

#[test]
fn after_a_restart_nothing_works_and_nothing_waits_until_it_is_said_again() {
    let mut before = desk(1, &[1, 2, 3, 4, 5, 6, 7]);
    for (session, state) in [
        (1, Claude::Works),
        (2, permission()),
        (3, done()),
        (4, failed()),
        (5, Claude::Ended { why: None }),
        (6, Claude::Ready),
    ] {
        before.claude(session, &standing(state, NOW + session));
    }
    let text = serde_json::to_string(&before.kept()).unwrap();
    let kept: Vec<Kept> = serde_json::from_str(&text).unwrap();

    let mut desk = desk(1, &[1, 2, 3, 4, 5, 6, 7]);
    desk.restore(&kept);
    let said: Vec<_> = (1..=7).map(|s| words(&desk, s)).collect();
    assert_eq!(
        said,
        [
            "Още не се знае. Преди затварянето работеше",
            "Още не се знае. Преди затварянето те чакаше",
            "Готово (отпреди)",
            "Грешка (отпреди)",
            "Приключила (отпреди)",
            "Още не се знае",
            "Още не се знае",
        ]
    );
    assert_eq!(desk.mark(1).unwrap().since, Some(NOW + 1));
    assert_eq!((desk.counts(1), desk.counts(1).colour()), (Counts::default(), None));
    // The error and the result that he has not seen are still there, as kept.
    let entries = desk.entries();
    assert_eq!(keys(&desk), ["s4", "s3"]);
    assert!(entries.iter().all(|entry| entry.kept));
    assert_eq!(entries[0].words(), "Грешка (отпреди)");
    // A second restart before anything is said keeps the same.
    assert_eq!(desk.kept(), kept);

    // What was stopped before stays apart from what was done.
    let mut before = common::desk(1, &[1]);
    before.claude(
        1,
        &standing(Claude::Over { how: desk_claude_state::End::Interrupted, background: 0 }, NOW),
    );
    let mut after = common::desk(1, &[1]);
    after.restore(&before.kept());
    assert_eq!(
        (words(&after, 1), look(&after, 1)),
        ("Спряна от теб (отпреди)".into(), Look::Stopped)
    );

    // A new start says nothing yet; then the client speaks, and that is news.
    desk.claude(1, &standing(Claude::NotKnown, NOW + 50));
    assert_eq!(words(&desk, 1), "Още не се знае");
    desk.claude(1, &standing(Claude::Works, NOW + 51));
    assert_eq!(desk.counts(1).works, 1);
    assert_eq!(kind(desk.claude(4, &standing(failed(), NOW + 52))), Some(Kind::Failed));
    assert_eq!(kind(desk.claude(3, &standing(done(), NOW + 53))), Some(Kind::Over(End::Done)));
    assert_eq!(desk.counts(1), Counts { works: 1, failed: 1, over: 1, waits: 0 });
    // Codex that opens again is open, not over.
    desk.codex(2, &alive(None, 0, None), NOW + 54);
    assert_eq!(words(&desk, 2), "Отворена");
    // What is told late about before the restart does not go over the client.
    desk.restore(&kept);
    assert_eq!(words(&desk, 1), "Работи");
}

/// With the real library of the tasks, its database and its restart.
#[test]
fn the_tasks_after_a_restart_give_no_notice() {
    let place = tempfile::tempdir().unwrap();
    println!("folder: {}", place.path().display());
    let data = place.path().join("data");
    let order = |name: &str, session| tasks::Order {
        draft: tasks::Draft {
            name: name.into(),
            goal: "Прочети".into(),
            expected: "Списък".into(),
            files: vec![],
            depends: vec![],
            accept: vec!["Има списък".into()],
        },
        worker: tasks::Worker { session, account: "codex-work".into() },
        own_copy: false,
    };
    let folder = place.path().join("project");
    let numbers = {
        let store = tasks::Tasks::open(&data).unwrap();
        store
            .set_limits(tasks::Limits { total: 4, in_project: 4, ..store.limits().unwrap() })
            .unwrap();
        store.set_project(1, folder.to_str().unwrap(), None).unwrap();
        let orders = [order("едно", 1), order("две", 2), order("три", 3), order("четири", 4)];
        let key = store.new_key().unwrap();
        let numbers = store.approve(&key, 1, tasks::By::Person, &orders).unwrap().tasks;
        let mut desk = desk(1, &[1, 2, 3, 4]);
        let mut told = vec![];
        for (n, number) in numbers.iter().enumerate() {
            desk.task(&store.task(*number).unwrap());
            if n == 3 {
                continue;
            }
            let tasks::Take::Taken(run) = store.take(*number).unwrap() else { panic!() };
            store.works(run).unwrap();
            told.push(kind(desk.task(&store.task(*number).unwrap())));
            match n {
                1 => store.asks(run, "Кое?").unwrap(),
                2 => store.result(run, &tasks::Outcome::default()).unwrap(),
                _ => continue,
            };
            told.push(kind(desk.task(&store.task(*number).unwrap())));
        }
        assert_eq!(told, [None, None, Some(Kind::Waits), None, Some(Kind::Over(End::Done))]);
        assert_eq!(desk.counts(1), Counts { works: 1, waits: 1, failed: 0, over: 1 });
        let view = diagnostic(&store.queue().unwrap(), 9);
        assert_eq!(view, Diagnostic { in_work: 1, handed: 0, processes: 9, in_queue: 1 });
        assert_eq!(
            view.words(),
            "Задачи в работа: 1 · подадени: 0 · живи процеси: 9 · в опашката: 1"
        );
        numbers
    };
    let store = tasks::Tasks::open(&data).unwrap();
    let mut desk = desk(1, &[1, 2, 3, 4]);
    for number in &numbers {
        let heard = desk.task(&store.task(*number).unwrap());
        assert_eq!(heard.notice, None);
    }
    assert_eq!(desk.counts(1).works, 0);
    let entries = desk.entries();
    let found: Vec<_> = entries.iter().map(|e| (e.group, e.session, e.words())).collect();
    assert_eq!(
        found,
        [
            (Group::Failed, 1, "Задачата беше прекъсната при затварянето".into()),
            // It waited for an answer: nobody can give it to a session that is gone.
            (Group::Failed, 2, "Задачата беше прекъсната при затварянето".into()),
            (Group::Review, 3, "Резултат за преглед".into()),
        ]
    );
    assert_eq!(entries[1].task, Some(numbers[1]));
}

/// A living process, a task that is handed over and the queue are three numbers.
#[test]
fn the_diagnostic_view_counts_no_process_as_work() {
    let one = |task, handed, aside| tasks::InWork { task, project: 1, handed, aside };
    let queue = tasks::Queue {
        in_work: vec![one(1, false, false), one(2, true, false), one(3, false, true)],
        waits_for_person: vec![4],
        may_start: vec![5],
        waiting: vec![(6, vec![]), (7, vec![])],
    };
    let view = diagnostic(&queue, 25);
    assert_eq!(view, Diagnostic { in_work: 1, handed: 1, processes: 25, in_queue: 3 });
}

/// Held to the sources: no file, no program, no network and no clock.
#[test]
fn the_library_only_decides() {
    let sources = [
        include_str!("../src/lib.rs"),
        include_str!("../src/mark.rs"),
        include_str!("../src/overview.rs"),
        include_str!("../src/sources.rs"),
        include_str!("../src/words.rs"),
    ];
    assert_eq!(std::fs::read_dir("src").unwrap().count(), sources.len());
    for source in sources {
        for word in [
            "std::fs",
            "std::process",
            "std::net",
            "std::env",
            "std::io",
            "::now()",
            "Tasks::",
            "Listener",
        ] {
            assert!(!source.contains(word), "{word}");
        }
    }
}
