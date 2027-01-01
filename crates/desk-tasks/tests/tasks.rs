//! What happens to one task, and the example of the plan from the proposal to the report.

mod common;

use common::*;
use desk_tasks::{
    By, Cause, Error, Fault, Field, Gap, Heard, Order, Outcome, Place, Problem, Proof, Run, State,
    Take, Why, read,
};

const LEAD: i64 = 10;

/// The plan, lines 101 to 112. A stand-in plays the window and the sessions.
#[test]
fn the_example_of_the_plan() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    // The user gives the goal to the lead session.
    let mut goal = draft("Водеща", &[], &[]);
    goal.accept = vec!["Петър е прочел отчета".into()];
    let lead = tasks.approve("goal", 1, By::Person, &[order(LEAD, goal)]).unwrap().tasks[0];
    let lead = start(&tasks, lead);

    // It answers with a proposal.
    let answer = "Предлагам:\n=== ЗАДАЧИ ===
Задача: Каталог
Цел: Прочети тестовия експорт и подготви представителни заявки.
Резултат: Списък с очаквани продуктови номера
Приемане: Има точни номера, модели с тире и грешки

Задача: Класиране
Цел: Промени само логиката за класиране в работно копие.
Резултат: Разлики в кода и засегнати файлове
Файл: src/search
Зависи от: Каталог
Приемане: Променени са само файлове в src/search

Задача: Проверка
Цел: Изпълни същия набор преди промяната и върху одобрената версия.
Резултат: За всяка заявка позиция преди и след
Зависи от: Каталог
Зависи от: Класиране
Приемане: Всички заявки са минали два пъти

Задача: Описание
Цел: Опиши правилата, които са сега.
Резултат: Една страница
Файл: docs/rules.md
Приемане: Страницата е прочетена
=== КРАЙ ===";
    let preview = read(answer);
    assert_eq!(preview.problems, []);
    // Nothing is a task until the user approves.
    assert_eq!(tasks.tasks(1).unwrap().len(), 1);
    let account = |n: usize| if n % 2 == 0 { "claude-personal" } else { "codex-work" };
    let orders: Vec<_> = (0..4)
        .map(|n| {
            let mut one = order(101 + n as i64, preview.drafts[n].clone());
            one.worker.account = account(n).into();
            one
        })
        .collect();
    let made = tasks.approve("plan", 1, By::Session(LEAD), &orders).unwrap().tasks;
    let [catalog, ranking, last, rules] = made[..] else { panic!() };
    assert_eq!(tasks.task(last).unwrap().depends, [catalog, ranking]);
    assert_eq!(tasks.task(ranking).unwrap().given_by, By::Session(LEAD));
    assert_eq!(tasks.task(ranking).unwrap().worker.account, "codex-work");

    // The lead waits for results, and two others may start.
    tasks.steps_aside(lead).unwrap();
    assert_eq!(tasks.queue().unwrap().may_start, [catalog, rules]);
    let (run, other) = (start(&tasks, catalog), start(&tasks, rules));
    let proof = |text: &str| vec![Proof { accept: 0, text: text.into() }];
    let list =
        Outcome { text: "PRO-123, AB-7".into(), files: vec![], proofs: proof("20 заявки") };
    tasks.result(run, &list).unwrap();
    assert!(tasks.queue().unwrap().may_start.is_empty());
    check(&tasks, catalog);
    tasks.accept(catalog, By::Session(LEAD)).unwrap();

    // The ranking asks the user. The rules do not depend on it and go on.
    let run = start(&tasks, ranking);
    let question = "Да показвам ли сходните продукти в отделна група?";
    tasks.asks(run, question).unwrap();
    assert_eq!(tasks.queue().unwrap().waits_for_person, [ranking]);
    assert_eq!(tasks.task(ranking).unwrap().question.as_deref(), Some(question));
    let written = Outcome {
        text: "Описано".into(),
        files: vec!["docs/rules.md".into()],
        proofs: proof("прочетена от водещата"),
    };
    tasks.result(other, &written).unwrap();
    check(&tasks, rules);
    tasks.accept(rules, By::Session(LEAD)).unwrap();
    assert!(tasks.queue().unwrap().may_start.is_empty());

    // The user answers in the session, and it says that it works.
    tasks.works(run).unwrap();
    let mut changed = Outcome {
        text: "Точните номера са първи".into(),
        files: vec!["src/search/rank.php".into(), "config/shop.php".into()],
        proofs: vec![],
    };
    tasks.result(run, &changed).unwrap();
    // It went outside, and nobody has checked it.
    let task = tasks.task(ranking).unwrap();
    assert_eq!((task.outside(), task.gaps()), (vec!["config/shop.php"], vec![Gap::Proof(0)]));
    assert!(matches!(tasks.accept(ranking, By::Person), Err(Error::Gaps(_))));
    changed.files.pop();
    changed.proofs = proof("git diff --stat");
    tasks.result(run, &changed).unwrap();
    // What the session says of its own work is not enough.
    assert_eq!(tasks.task(ranking).unwrap().gaps(), [Gap::Proof(0)]);
    check(&tasks, ranking);
    assert!(tasks.task(ranking).unwrap().outside().is_empty());
    tasks.accept(ranking, By::Person).unwrap();

    let run = start(&tasks, last);
    tasks.result(run, &proved("20 преди и след, 0 регресии")).unwrap();
    check(&tasks, last);
    tasks.accept(last, By::Session(LEAD)).unwrap();

    // The lead writes the report, and the user has read it.
    tasks.works(lead).unwrap();
    tasks.result(lead, &Outcome { text: "Отчет".into(), ..Outcome::default() }).unwrap();
    check(&tasks, lead.task);
    tasks.accept(lead.task, By::Person).unwrap();
    assert!(tasks.tasks(1).unwrap().iter().all(|t| t.state == State::Done && t.attempt == 1));
    assert_eq!(tasks.queue().unwrap(), Default::default());
}

#[test]
fn only_an_event_makes_it_work() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    let number = add(&tasks, 1, 101, &[], &[]);
    let run = take(&tasks, number);
    // The text is on its way: the place is taken, and it is not called work.
    let task = tasks.task(number).unwrap();
    assert_eq!((task.state, task.handed), (State::Queued, true));
    assert!(tasks.queue().unwrap().in_work[0].handed);
    assert_eq!(tasks.works(run).unwrap(), Heard::Changed);
    assert_eq!(tasks.works(run).unwrap(), Heard::Same);
    let task = tasks.task(number).unwrap();
    assert_eq!((task.state, task.handed), (State::Working, false));
    // A text that was not sent gives the place back.
    let number = add(&tasks, 2, 201, &[], &[]);
    let run = take(&tasks, number);
    assert_eq!(tasks.give_back(run).unwrap(), Heard::Changed);
    assert_eq!(tasks.give_back(run).unwrap(), Heard::Late);
    assert_eq!(tasks.works(run).unwrap(), Heard::Late);
    assert_eq!(tasks.queue().unwrap().may_start, [number]);
}

#[test]
fn the_same_number_given_twice_starts_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    let number = add(&tasks, 1, 101, &[], &[]);
    let run = take(&tasks, number);
    assert_eq!(tasks.take(number).unwrap(), Take::Known(State::Queued));
    tasks.works(run).unwrap();
    assert_eq!(tasks.take(number).unwrap(), Take::Known(State::Working));
    finish(&tasks, run);
    assert_eq!(tasks.take(number).unwrap(), Take::Known(State::Done));
    assert_eq!(tasks.task(number).unwrap().attempt, 1);
    assert!(matches!(tasks.take(99), Err(Error::NoTask)));
}

#[test]
fn the_same_approval_twice_makes_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    let key = tasks.new_key().unwrap();
    assert_ne!(key, tasks.new_key().unwrap());
    let orders = [order(101, draft("а", &[], &[])), order(102, draft("б", &[], &["а"]))];
    let first = tasks.approve(&key, 1, By::Person, &orders).unwrap();
    let second = tasks.approve(&key, 1, By::Person, &orders).unwrap();
    assert_eq!((first.known, second.known), (false, true));
    assert_eq!(first.tasks, second.tasks);
    assert_eq!(tasks.tasks(1).unwrap().len(), 2);
}

#[test]
fn what_the_user_changed_in_the_preview_is_checked_again() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    let theirs = add(&tasks, 2, 201, &[], &[]);
    let bad = |field, fault, draft| {
        let drafts = [common::draft("първа", &[], &[]), draft];
        let alone = tasks.check(1, &drafts).unwrap();
        let orders = drafts.map(|draft| order(101, draft));
        let Err(Error::Drafts(problems)) = tasks.approve("k", 1, By::Person, &orders) else {
            panic!("{fault:?}")
        };
        assert_eq!(problems, [Problem { place: Place::Draft(1, field), fault }]);
        assert_eq!(alone, problems);
    };
    bad(Field::Name, Fault::SameName, draft("първа", &[], &[]));
    bad(Field::File(1), Fault::BadFile, draft("б", &["a", "../a"], &[]));
    bad(Field::Depends(0), Fault::UnknownTask, draft("б", &[], &["няма я"]));
    bad(Field::Depends(0), Fault::Circle, draft("б", &[], &["б"]));
    // A number that is not there, and one of another project.
    bad(Field::Depends(0), Fault::UnknownTask, draft("б", &[], &["#999"]));
    bad(Field::Depends(0), Fault::UnknownTask, draft("б", &[], &[&format!("#{theirs}")]));
    // All or nothing, and the key is still free.
    assert!(tasks.tasks(1).unwrap().is_empty());
    let good = [order(101, draft("а", &[], &[]))];
    assert!(!tasks.approve("k", 1, By::Person, &good).unwrap().known);
    assert!(matches!(tasks.approve("m", 9, By::Person, &good), Err(Error::NoProject)));
    let nobody =
        Order { worker: desk_tasks::Worker { session: 1, account: "".into() }, ..good[0].clone() };
    assert!(matches!(tasks.approve("m", 1, By::Person, &[nobody]), Err(Error::Text(_))));
}

#[test]
fn a_check_alone_stores_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    let first = add(&tasks, 1, 101, &[], &[]);
    let disk = || {
        let files = std::fs::read_dir(folder.path()).unwrap().map(|f| f.unwrap().path());
        let files =
            files.filter(|f| f.extension().is_some_and(|e| e == "sqlite" || e == "sqlite-wal"));
        files.map(|f| std::fs::read(f).unwrap()).collect::<Vec<_>>()
    };
    let before = disk();
    // What was written last is in the second one.
    assert_eq!(before.len(), 2);
    let good = [draft("а", &["src"], &[]), draft("б", &[], &["а", &format!("#{first}")])];
    assert_eq!(tasks.check(1, &good).unwrap(), []);
    // The number is of a task in another project.
    assert_eq!(tasks.check(2, &good).unwrap().len(), 1);
    assert_eq!(tasks.check(1, &[]).unwrap()[0].fault, Fault::NoTasks);
    assert!(matches!(tasks.check(9, &good), Err(Error::NoProject)));
    assert_eq!(disk(), before);
    assert_eq!(tasks.tasks(1).unwrap().len(), 1);
    // No number was used up.
    assert_eq!(add(&tasks, 1, 101, &[], &[]), first + 1);
}

#[test]
fn a_result_without_proof_stays_for_review_and_says_what_is_missing() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    let mut one = draft("а", &[], &[]);
    one.accept = vec!["първо".into(), "второ".into()];
    let number = tasks.approve("k", 1, By::Person, &[order(101, one)]).unwrap().tasks[0];
    let run = start(&tasks, number);
    assert!(matches!(tasks.accept(number, By::Person), Err(Error::Not(State::Working))));
    tasks.result(run, &Outcome::default()).unwrap();
    assert_eq!(state(&tasks, number), State::Review);
    let gaps = tasks.task(number).unwrap().gaps();
    assert_eq!(gaps, [Gap::Text, Gap::Proof(0), Gap::Proof(1)]);
    let proof = |accept| Proof { accept, text: "видях".into() };
    let mut outcome = Outcome { text: "т".into(), files: vec![], proofs: vec![proof(1)] };
    assert_eq!(tasks.result(run, &outcome).unwrap(), Heard::Changed);
    // The same message a second time.
    assert_eq!(tasks.result(run, &outcome).unwrap(), Heard::Same);
    let Err(Error::Gaps(gaps)) = tasks.accept(number, By::Person) else { panic!() };
    assert_eq!(gaps, [Gap::Proof(0), Gap::Proof(1)], "the session said the second, no more");
    assert!(matches!(tasks.prove(number, &proof(2), &[]), Err(Error::Text(_))));
    tasks.prove(number, &proof(0), &[]).unwrap();
    tasks.prove(number, &proof(1), &[]).unwrap();
    // The one who did it does not check it.
    assert!(matches!(tasks.accept(number, By::Session(101)), Err(Error::OwnWork)));
    assert_eq!(tasks.accept(number, By::Session(LEAD)).unwrap(), Heard::Changed);
    assert_eq!(tasks.accept(number, By::Person).unwrap(), Heard::Same);
    let task = tasks.task(number).unwrap();
    assert_eq!((task.state, task.checked_by), (State::Done, Some(By::Session(LEAD))));
    // Nothing that comes later changes it.
    outcome.text = "друго".into();
    assert_eq!(tasks.result(run, &outcome).unwrap(), Heard::Late);
    assert_eq!(tasks.works(run).unwrap(), Heard::Late);
    assert!(matches!(tasks.stop(number), Err(Error::Not(State::Done))));
    assert!(matches!(tasks.again(number, None, ""), Err(Error::Not(State::Done))));
}

#[test]
fn an_earlier_attempt_can_say_nothing_more() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    let number = add(&tasks, 1, 101, &[], &[]);
    let later = add(&tasks, 1, 102, &[], &[]);
    let old = start(&tasks, number);
    tasks.failed(old, "rate_limit").unwrap();
    assert_eq!(tasks.failed(old, "rate_limit").unwrap(), Heard::Same);
    assert_eq!(tasks.task(number).unwrap().failure.as_deref(), Some("rate_limit"));
    assert_eq!(tasks.works(old).unwrap(), Heard::Late);
    // Another session takes it over, at the end of the queue.
    let note = "Опитай с другия акаунт";
    assert_eq!(tasks.again(number, Some(&worker(103)), note).unwrap(), Heard::Changed);
    assert_eq!(tasks.again(number, None, note).unwrap(), Heard::Same);
    assert_eq!(tasks.queue().unwrap().may_start, [later, number]);
    let task = tasks.task(number).unwrap();
    assert_eq!((task.worker.session, task.note.as_deref()), (103, Some(note)));
    assert_eq!((task.failure, task.outcome), (None, None));
    let new = start(&tasks, number);
    assert_eq!(new, Run { task: number, attempt: 2 });
    for heard in [
        tasks.works(old),
        tasks.asks(old, "?"),
        tasks.failed(old, "x"),
        tasks.result(old, &proved("старо")),
        tasks.give_back(old),
        tasks.steps_aside(old),
    ] {
        assert_eq!(heard.unwrap(), Heard::Late);
    }
    assert_eq!(state(&tasks, number), State::Working);
}

#[test]
fn a_person_stops_it_anywhere() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    for step in 0..5 {
        let number = add(&tasks, 1, 101, &[], &[]);
        if step > 0 {
            let run = take(&tasks, number);
            if step > 1 {
                tasks.works(run).unwrap();
            }
            if step == 3 {
                tasks.asks(run, "?").unwrap();
            }
            if step == 4 {
                tasks.result(run, &Outcome::default()).unwrap();
            }
        }
        assert_eq!(tasks.stop(number).unwrap(), Heard::Changed, "{step}");
        assert_eq!(tasks.stop(number).unwrap(), Heard::Same);
        let task = tasks.task(number).unwrap();
        assert_eq!((task.state, task.cause), (State::Interrupted, Some(Cause::Person)));
        assert_eq!((task.question, task.handed), (None, false));
        // A result that was on its way does not bring back what he stopped.
        let run = Run { task: number, attempt: task.attempt };
        assert_eq!(tasks.result(run, &proved("късно")).unwrap(), Heard::Late);
        assert_eq!(tasks.queue().unwrap(), Default::default());
    }
}

#[test]
fn texts_that_are_too_long_or_hide_something_are_refused() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    let run = start(&tasks, add(&tasks, 1, 101, &[], &[]));
    assert!(matches!(tasks.asks(run, "\u{1b}[2J"), Err(Error::Text(Fault::HiddenSign))));
    assert!(matches!(tasks.asks(run, " "), Err(Error::Text(Fault::Missing))));
    let outcome = Outcome { text: "а".repeat(200_001), ..Outcome::default() };
    assert!(matches!(tasks.result(run, &outcome), Err(Error::Text(Fault::TooLong))));
    let outcome = Outcome { files: vec![r"C:\a".into()], ..Outcome::default() };
    assert!(matches!(tasks.result(run, &outcome), Err(Error::Text(Fault::BadFile))));
    assert_eq!(state(&tasks, run.task), State::Working);
}

#[test]
fn a_line_for_a_log_holds_no_text() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    let number = add(&tasks, 1, 101, &["src/тайна.php"], &[]);
    let run = start(&tasks, number);
    tasks.result(run, &proved("тайна")).unwrap();
    let line = format!("{:?}", tasks.task(number).unwrap());
    println!("{line}");
    assert!(line.starts_with("task 1 project 1 session 101 review attempt 1 files 1"));
    assert!(line.is_ascii(), "every text of the tests is in Cyrillic: {line}");
}

#[test]
fn two_threads_ask_for_the_same_task() {
    let folder = tempfile::tempdir().unwrap();
    let tasks = tasks(folder.path());
    let numbers: Vec<_> = (0..6).map(|n| add(&tasks, 1 + n % 3, 100 + n, &[], &[])).collect();
    let taken: Vec<_> = std::thread::scope(|scope| {
        let one = || {
            let all = numbers.iter().map(|n| tasks.take(*n).unwrap());
            all.filter(|t| matches!(t, Take::Taken(_))).count()
        };
        let threads: Vec<_> = (0..8).map(|_| scope.spawn(one)).collect();
        threads.into_iter().map(|t| t.join().unwrap()).collect()
    });
    assert_eq!(taken.iter().sum::<usize>(), 4, "{taken:?}");
    assert!(tasks.tasks(1).unwrap().iter().all(|t| t.attempt <= 1));
    let queue = tasks.queue().unwrap();
    assert!(queue.waiting.iter().all(|w| w.1 == [Why::Total { limit: 4 }]));
}
