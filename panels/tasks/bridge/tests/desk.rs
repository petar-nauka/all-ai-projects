//! The host and the page are played here. The sessions and their answers are made up.

use desk_tasks::{
    Draft, Fault, Gap, Heard, LONGEST_PROPOSAL, Outcome, Proof, Run, State, Take, Why,
};
use desk_tasks::{Place, Problem, Task, Unapproved, Unfinished, Unsaved};
use desk_tasks_bridge::*;
use std::path::Path;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const EXAMPLE: &str = include_str!("../../trial/example.txt");
const FAULTS: &str = include_str!("../../trial/faults.txt");
/// Only a test that fails comes to it.
const PATIENCE: Duration = Duration::from_secs(60);
const LEAD: i64 = 1;
/// The sessions of the example in the order of its tasks.
const WORKERS: [i64; 4] = [2, 3, 4, LEAD];

struct Room {
    folder: TempDir,
    desk: TaskDesk,
    told: Arc<Mutex<Vec<String>>>,
}

fn session(number: i64, project: i64, program: &str) -> Session {
    Session {
        number,
        project,
        name: Some(format!("Сесия {number}")),
        program: program.into(),
        account: format!("secret-id-{number}"),
        account_name: "Служебен".into(),
    }
}

fn sessions() -> Vec<Session> {
    let mut all: Vec<_> = (1..=9).map(|n| session(n, 1, "Claude Code")).collect();
    all.extend((11..=19).map(|n| session(n, 2, "Codex")));
    all
}

fn projects(folder: &Path) -> Vec<Project> {
    let project = |number: i64, lead| {
        let folder = folder.join(format!("project-{number}")).to_string_lossy().into_owned();
        Project { number, folder, lead }
    };
    vec![project(1, Some(LEAD)), project(2, None)]
}

fn open(folder: &Path, told: &Arc<Mutex<Vec<String>>>) -> TaskDesk {
    let told = Arc::clone(told);
    let desk = TaskDesk::open(&folder.join("data"), move |what| {
        told.lock().unwrap().push(match what {
            Told::Task(task) => said(task),
            Told::Gone(number) => format!("{number} gone"),
        });
    });
    let desk = desk.unwrap();
    desk.set_projects(projects(folder)).unwrap();
    desk.set_sessions(sessions());
    desk
}

fn said(task: &Task) -> String {
    let handed = if task.handed { " handed" } else { "" };
    let aside = if task.aside { " aside" } else { "" };
    format!("{} {:?}{handed}{aside}", task.number, task.state)
}

impl Room {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        std::fs::create_dir(folder.path().join("data")).unwrap();
        let told = Arc::default();
        let desk = open(folder.path(), &told);
        Self { folder, desk, told }
    }

    /// What the host heard since the last time.
    fn told(&self) -> Vec<String> {
        std::mem::take(&mut self.told.lock().unwrap())
    }

    /// The numbers of the example, approved.
    fn example(&self) -> [i64; 4] {
        let read = self.desk.read(1, EXAMPLE).unwrap();
        let orders = read.drafts.into_iter().zip(WORKERS).map(|(d, s)| (d.draft, s, false));
        let made = self.desk.approve(&read.key.unwrap(), 1, orders.collect()).unwrap();
        made.try_into().unwrap()
    }

    /// Tasks that change these files, each with a session of its own.
    fn simple(&self, project: i64, files: &[&str]) -> Vec<i64> {
        let key = self.desk.read(project, EXAMPLE).unwrap().key.unwrap();
        let orders = files.iter().enumerate().map(|(n, file)| {
            let files: &[&str] = if file.is_empty() { &[] } else { &[file] };
            let from = (project - 1) * 10 + 2;
            (draft(&format!("Задача {n}"), files, &[]), from + n as i64, false)
        });
        self.desk.approve(&key, project, orders.collect()).unwrap()
    }

    fn start(&self, number: i64) -> Run {
        let Take::Taken(run) = self.desk.take(number).unwrap() else { panic!("not taken") };
        let session = self.desk.task(number).ok().unwrap().task.worker.session;
        assert_eq!(self.desk.works(session).unwrap(), Heard::Changed);
        run
    }

    /// The changed files that the page shows him now.
    fn shown(&self, number: i64) -> Vec<ChangedFile> {
        let stale = self.desk.task(number).ok().unwrap().stale;
        stale.shown().cloned().collect()
    }

    /// The user has read it himself.
    fn check(&self, number: i64, accept: usize) {
        let seen = self.shown(number);
        self.desk.prove(number, &Proof { accept, text: "Прочетох го".into() }, &seen).unwrap();
    }

    /// Where a file of the first project is on the disk, with its folder made.
    fn file(&self, name: &str) -> std::path::PathBuf {
        let file = self.folder.path().join("project-1").join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        file
    }

    /// Writes a file with an hour that is so many seconds from now.
    fn write(&self, name: &str, text: &str, seconds: i64) {
        std::fs::write(self.file(name), text).unwrap();
        let now = std::time::SystemTime::now();
        let by = Duration::from_secs(seconds.unsigned_abs());
        let at = if seconds < 0 { now - by } else { now + by };
        let file = std::fs::File::options().write(true).open(self.file(name)).unwrap();
        file.set_modified(at).unwrap();
    }

    /// What is told of the files when the user opens the task.
    fn stale(&self, number: i64) -> Vec<(String, How)> {
        let stale = self.desk.task(number).ok().unwrap().stale;
        stale.files.into_iter().map(|one| (one.path, one.how)).collect()
    }

    /// In review with these files, and checked by the user.
    fn checked(&self, files: &[&str]) -> i64 {
        self.checked_with(0, files)
    }

    /// The same, for more than one task in a test: each has a session of its own.
    fn checked_with(&self, session: usize, files: &[&str]) -> i64 {
        let mut names = vec![""; session];
        names.push("src");
        let number = self.simple(1, &names)[session];
        let run = self.start(number);
        self.desk.result(run, &outcome("Готово", files, &["тестовете минаха"])).unwrap();
        self.check(number, 0);
        number
    }

    fn state(&self, number: i64) -> State {
        self.desk.task(number).ok().unwrap().task.state
    }

    /// What a page that opens now is given.
    fn page(&self) -> Update {
        let (send, got) = mpsc::channel();
        self.desk.watch("one more", move |update| send.send(update).is_ok());
        let first = got.recv_timeout(PATIENCE).unwrap();
        assert!(first.whole);
        first
    }

    fn row(&self, number: i64) -> Row {
        self.page().rows.into_iter().find(|row| row.number == number).unwrap()
    }

    fn group(&self, group: Group) -> Vec<i64> {
        let page = self.page();
        let of = |n: &i64| page.rows.iter().find(|r| r.number == *n).unwrap().group;
        page.order.unwrap().into_iter().filter(|n| of(n) == group).collect()
    }
}

fn draft(name: &str, files: &[&str], depends: &[&str]) -> Draft {
    let all = |list: &[&str]| list.iter().map(|one| (*one).to_owned()).collect();
    Draft {
        name: name.into(),
        goal: "Цел".into(),
        expected: "Списък".into(),
        files: all(files),
        depends: all(depends),
        accept: vec!["Минава".into()],
    }
}

fn outcome(text: &str, files: &[&str], proofs: &[&str]) -> Outcome {
    let proof = |(accept, text): (usize, &&str)| Proof { accept, text: (*text).into() };
    Outcome {
        text: text.into(),
        files: files.iter().map(|f| (*f).into()).collect(),
        proofs: proofs.iter().enumerate().map(proof).collect(),
    }
}

#[test]
fn the_example_of_the_plan_from_the_answer_to_the_last_acceptance() {
    let room = Room::new();
    let read = room.desk.read(1, EXAMPLE).unwrap();
    assert_eq!(read.problems, []);
    let names: Vec<_> = read.drafts.iter().map(|d| (d.line, d.draft.name.as_str())).collect();
    assert_eq!(names, [(4, "Каталог"), (12, "Класиране"), (20, "Проверка"), (28, "Решение")]);
    assert!(read.drafts[0].draft.goal.contains("„№ 40-17 ѝ липсва тире“"));
    assert!(room.told().is_empty(), "a preview stores nothing");

    let all = room.example();
    assert_eq!(room.told(), all.map(|n| format!("{n} Queued")));
    assert_eq!(room.group(Group::MayStart), all[..1]);
    assert_eq!(room.group(Group::Queued), all[1..]);
    for (at, number) in all.into_iter().enumerate() {
        let Take::Taken(run) = room.desk.take(number).unwrap() else { panic!("{number}") };
        assert_eq!(room.group(Group::Handed), [number]);
        let session = WORKERS[at];
        room.desk.works(session).unwrap();
        assert_eq!(room.group(Group::Works), [number]);
        let answer = Answer { text: "Ето го.".into(), files: vec!["src/search/a.php".into()] };
        room.desk.answered(session, answer.clone()).unwrap();
        assert!(room.row(number).answered);
        assert!(room.desk.task(number).ok().unwrap().answer == Some(answer));
        room.desk
            .result(run, &outcome("Ето го.", &[], &["Проверих", "И това"][..accepts(at)]))
            .unwrap();
        assert_eq!(room.group(Group::Review), [number]);
        for accept in 0..accepts(at) {
            room.check(number, accept);
        }
        assert_eq!(room.desk.accept(number, &[]).unwrap(), Heard::Changed);
        // Each check of his own is told of too.
        let mut states = vec!["Queued handed", "Working", "Review"];
        states.extend(vec!["Review"; accepts(at)]);
        states.push("Done");
        let states: Vec<_> = states.iter().map(|state| format!("{number} {state}")).collect();
        assert_eq!(room.told(), states);
    }
    // The last one first.
    assert_eq!(room.group(Group::Done), [all[3], all[2], all[1], all[0]]);
}

fn accepts(at: usize) -> usize {
    if at == 0 { 2 } else { 1 }
}

#[test]
fn every_fault_has_its_line_and_nothing_can_be_approved() {
    let room = Room::new();
    let read = room.desk.read(1, FAULTS).unwrap();
    assert_eq!(read.key, None);
    let seen: Vec<_> = read
        .problems
        .iter()
        .map(|p| (p.line.unwrap(), p.draft, p.field.unwrap_or(""), p.fault.clone()))
        .collect();
    assert_eq!(
        seen,
        [
            (4, Some(0), "accept", Fault::Missing),
            (7, None, "", Fault::NotOfTheForm),
            (9, Some(1), "expected", Fault::Missing),
            (11, Some(1), "files", Fault::BadFile),
            (12, Some(1), "depends", Fault::UnknownTask),
            (15, Some(2), "name", Fault::SameName),
        ]
    );
    assert!(room.told().is_empty());
    assert!(room.page().rows.is_empty());
}

/// The bridge sorts the problems of the library into those of the text and those of a draft.
/// None may be lost or moved on the way.
#[test]
fn the_problems_are_those_of_the_library_with_the_same_lines() {
    let room = Room::new();
    let good = |more: &str| {
        format!("=== ЗАДАЧИ ===\nЗадача: а\nЦел: ц\nРезултат: р\nПриемане: п\n{more}\n=== КРАЙ ===")
    };
    let mut texts = vec![EXAMPLE.to_owned(), FAULTS.to_owned(), String::new(), "a\nb".into()];
    for more in [
        "Цел: втора",
        "Задача: #7\nЦел: ц\nРезултат: р\nПриемане: п",
        "нещо друго",
        "=== ЗАДАЧИ ===",
        "=== КРАЙ ===\nслед края\n=== ЗАДАЧИ ===",
        "Файл: \nФайл: src\nФайл: C:\\Windows\nЗависи от: \nЗависи от: а",
        "Задача: б\nЦел: ц\nРезултат: р\nПриемане: п\nЗависи от: в\nЗадача: в\nЦел: ц\nРезултат: р\nПриемане: п\nЗависи от: б",
        "Задача:\n  Цел: навътре\nПриемане: п\nПриемане: скрит\u{202e}знак",
        "  продължение\n**Цел:** украса",
    ] {
        texts.push(good(more));
    }
    texts.push(good("").replace("\n=== КРАЙ ===", ""));
    texts.push("Цел: преди\n=== ЗАДАЧИ ===\nЦел: преди задача\n=== КРАЙ ===".into());
    texts.push("=== ЗАДАЧИ ===\n=== КРАЙ ===".into());
    for text in texts {
        let sorted = |mut all: Vec<(Option<usize>, String)>| {
            all.sort();
            all
        };
        let theirs = desk_tasks::read(&text).problems.into_iter();
        let theirs = theirs.map(|Problem { place, fault }| match place {
            Place::Line(n) => (Some(n), format!("{fault:?}")),
            _ => (None, format!("{fault:?}")),
        });
        let read = room.desk.read(1, &text).unwrap();
        let ours = read.problems.iter().map(|p| (p.line, format!("{:?}", p.fault)));
        assert_eq!(sorted(ours.collect()), sorted(theirs.collect()), "{text}");
        let in_text = read.problems.iter().any(|p| p.draft.is_none());
        assert_eq!(read.key.is_none(), in_text, "{text}");
    }
}

#[test]
fn a_problem_is_at_its_field_and_a_line_outside_the_form_is_not_one() {
    let room = Room::new();
    let text = "Задача: Преди\nЦел: Преди\n=== ЗАДАЧИ ===\nЗадача: Каталог\nРезултат: да\n\
        Приемане: да\nПриемане: a\u{202e}b\nФайл: src\nФайл: ../x\nЗависи от: Няма я\n=== КРАЙ ===\n\
        Цел: След\nЗадача: След";
    let read = room.desk.read(1, text).unwrap();
    assert_eq!(read.drafts.iter().map(|d| d.line).collect::<Vec<_>>(), [4]);
    let mut at: Vec<_> = read.problems.iter().map(|p| (p.line, p.field.unwrap(), p.at)).collect();
    at.sort_unstable();
    let expected = [(4, "goal", 0), (7, "accept", 1), (9, "files", 1), (10, "depends", 0)];
    assert_eq!(at, expected.map(|(line, field, at)| (Some(line), field, at)));
}

#[test]
fn a_name_like_a_number_is_corrected_in_the_draft() {
    let room = Room::new();
    let text = EXAMPLE.replace("Задача: Решение", "Задача: #9");
    let read = room.desk.read(1, &text).unwrap();
    assert!(read.key.is_some());
    assert_eq!(read.problems.len(), 1);
    assert_eq!((read.problems[0].draft, read.problems[0].field), (Some(3), Some("name")));
}

#[test]
fn too_much_is_said_and_not_shown() {
    let room = Room::new();
    let one = "Задача: а\nЦел: ц\nРезултат: р\nПриемане: п\n";
    let many = format!("=== ЗАДАЧИ ===\n{}=== КРАЙ ===", one.repeat(51));
    let long = format!("{EXAMPLE}{}", "а".repeat(LONGEST_PROPOSAL));
    for (text, fault) in [(many, Fault::TooMany), (long, Fault::TooLong)] {
        let read = room.desk.read(1, &text).unwrap();
        assert!(read.key.is_none() && read.drafts.is_empty());
        assert_eq!(read.problems.iter().map(|p| &p.fault).collect::<Vec<_>>(), [&fault]);
    }
}

#[test]
fn changed_drafts_are_checked_as_a_whole_and_nothing_is_stored() {
    let room = Room::new();
    let a = draft("а", &[], &[]);
    let good = [a.clone(), draft("б", &["src"], &["а"])];
    assert_eq!(room.desk.check(1, &good).unwrap(), []);
    let found = |drafts: &[Draft]| {
        let all = room.desk.check(1, drafts).unwrap().into_iter();
        all.map(|p| (p.draft, p.field, p.at, p.fault)).collect::<Vec<_>>()
    };
    // The one that the other depends on was removed.
    let alone = [draft("б", &["src"], &["#1", "а"])];
    let unknown = |at| (Some(0), Some("depends"), at, Fault::UnknownTask);
    assert_eq!(found(&alone), [unknown(1), unknown(0)]);
    let circle = [draft("а", &[], &["б"]), good[1].clone()];
    assert_eq!(found(&circle).len(), 2);
    assert_eq!(found(&[]), [(None, None, 0, Fault::NoTasks)]);
    assert!(room.told().is_empty());
    assert!(room.page().rows.is_empty());
    // Their number is not used up either.
    assert_eq!(room.simple(1, &[""]), [1]);
    assert_eq!(found(&[draft("б", &[], &["#1"])]), []);
    // It is a task of another project.
    assert_eq!(room.desk.check(2, &[draft("б", &[], &["#1"])]).unwrap().len(), 1);
}

#[test]
fn an_approval_is_whole_and_happens_once() {
    let room = Room::new();
    let key = room.desk.read(1, EXAMPLE).unwrap().key.unwrap();
    let orders =
        |session| vec![(draft("а", &[], &[]), 2, false), (draft("б", &[], &[]), session, true)];
    // A session of another project, and one that is not there.
    for session in [12, 99] {
        assert_eq!(room.desk.approve(&key, 1, orders(session)), Err(Trouble::NoSession));
    }
    let same = vec![(draft("а", &[], &[]), 2, false), (draft("а", &[], &[]), 3, false)];
    assert!(
        matches!(room.desk.approve(&key, 1, same), Err(Trouble::Drafts(all)) if all.len() == 1)
    );
    assert!(room.page().rows.is_empty());
    let made = room.desk.approve(&key, 1, orders(3)).unwrap();
    assert_eq!(room.told().len(), 2);
    assert_eq!(room.desk.approve(&key, 1, orders(3)).unwrap(), made);
    assert!(room.told().is_empty());
    assert_eq!(room.page().rows.len(), 2);
    let task = room.desk.task(made[1]).ok().unwrap().task;
    assert_eq!((task.worker.session, task.worker.account.as_str()), (3, "secret-id-3"));
    assert!(task.own_copy);
    assert_eq!(task.given_by, desk_tasks::By::Session(LEAD));
    // Without a lead session they are the user's.
    let other = room.simple(2, &[""]);
    assert_eq!(room.desk.task(other[0]).ok().unwrap().task.given_by, desk_tasks::By::Person);
}

#[test]
fn the_queue_says_every_reason() {
    let room = Room::new();
    let a = room.simple(1, &["src", "docs", "src/a.php", ""]);
    let b = room.simple(2, &["", "", ""]);
    assert_eq!(room.group(Group::MayStart).len(), 4);
    for number in [a[0], a[1], b[0]] {
        room.start(number);
    }
    let page = room.page();
    let why = |n: i64| page.rows.iter().find(|r| r.number == n).unwrap().why.clone();
    let project = Why::Project { limit: 2 };
    let file = Why::File { file: "src/a.php".into(), task: a[0] };
    // Three have a place, and the fourth is for the one that may start.
    let total = Why::Total { limit: 4 };
    assert_eq!(why(a[2]), [file, total.clone(), project.clone()]);
    assert_eq!(why(a[3]), [total.clone(), project.clone()]);
    assert_eq!(why(b[1]), []);
    assert_eq!(why(b[2]), [total, project]);
    let limits = page.limits.unwrap();
    assert_eq!((limits.total, limits.in_project, limits.taken), (4, 2, 3));
    let taken: Vec<_> =
        page.projects.unwrap().iter().map(|p| (p.number, p.lead, p.taken)).collect();
    assert_eq!(taken, [(1, Some(LEAD), 2), (2, None, 1)]);
    assert!(matches!(room.desk.take(a[3]).unwrap(), Take::NotYet(_)));

    room.desk.set_limits(7, 7).unwrap();
    assert_eq!(room.group(Group::Queued), [a[2]]);
    assert!(matches!(room.desk.set_limits(0, 1), Err(desk_tasks::Error::BadLimits)));
}

#[test]
fn a_task_is_taken_once_and_given_back_when_its_text_did_not_arrive() {
    let room = Room::new();
    let number = room.simple(1, &[""])[0];
    let taken = std::thread::scope(|all| {
        let one = || all.spawn(|| matches!(room.desk.take(number).unwrap(), Take::Taken(_)));
        let every: Vec<_> = (0..8).map(|_| one()).collect();
        every.into_iter().map(|t| t.join().unwrap()).filter(|t| *t).count()
    });
    assert_eq!(taken, 1);
    assert_eq!(room.told().last().unwrap(), "1 Queued handed");
    let run = Run { task: number, attempt: 1 };
    assert_eq!(room.desk.give_back(run).unwrap(), Heard::Changed);
    assert_eq!(room.group(Group::MayStart), [number]);
    let Take::Taken(second) = room.desk.take(number).unwrap() else { panic!() };
    assert_eq!(second.attempt, 2);
    // The refusal of the first one comes a second time.
    assert_eq!(room.desk.give_back(run).unwrap(), Heard::Late);
    assert_eq!(room.group(Group::Handed), [number]);
}

#[test]
fn a_question_waits_and_the_others_go_on() {
    let room = Room::new();
    let all = room.simple(1, &["", "", "src", "src"]);
    room.start(all[0]);
    room.start(all[2]);
    assert!(room.group(Group::MayStart).is_empty());
    let question = "Да ги показвам ли в отделна група?";
    room.desk.asks(2, question).unwrap();
    let row = room.row(all[0]);
    assert_eq!((row.group, row.question.as_deref()), (Group::Waits, Some(question)));
    assert_eq!(room.group(Group::MayStart), [all[1]]);
    room.start(all[1]);
    room.desk.works(2).unwrap();
    assert_eq!(room.group(Group::Works).len(), 3);
    // A session without a task, and one that nobody knows.
    for session in [LEAD, 99] {
        assert_eq!(room.desk.asks(session, "?").unwrap(), Heard::Late);
        assert_eq!(room.desk.failed(session, "?").unwrap(), Heard::Late);
    }
}

#[test]
fn the_lead_session_steps_aside_and_takes_no_place() {
    let room = Room::new();
    let key = room.desk.read(1, EXAMPLE).unwrap().key.unwrap();
    let orders = vec![(draft("Води", &[], &[]), LEAD, false), (draft("б", &[], &[]), 2, false)];
    let made = room.desk.approve(&key, 1, orders).unwrap();
    room.start(made[0]);
    room.start(made[1]);
    room.told();
    room.desk.steps_aside(LEAD).unwrap();
    assert_eq!(room.told(), ["1 Working aside"]);
    let page = room.page();
    assert_eq!(page.limits.unwrap().taken, 1);
    assert!(page.rows[0].aside && page.rows[0].group == Group::Works);
    assert!(matches!(room.desk.steps_aside(2), Err(desk_tasks::Error::NotLead)));
}

#[test]
fn without_proof_it_stays_for_review_and_a_foreign_file_is_marked() {
    let room = Room::new();
    let number = room.simple(1, &["src/search"])[0];
    let run = room.start(number);
    let files = ["src/search/a.php", "SRC\\Search\\b.php", "src/cart.php", "src/search-2/c.php"];
    room.desk.result(run, &outcome("Готово, №7 ѝ е първи.", &files, &[])).unwrap();
    let detail = room.desk.task(number).ok().unwrap();
    assert_eq!(detail.outside, ["src/cart.php", "src/search-2/c.php"]);
    assert_eq!(detail.gaps, [desk_tasks::Gap::Proof(0)]);
    let refused = room.desk.accept(number, &[]).unwrap_err();
    assert!(matches!(refused, Trouble::Gaps(gaps) if gaps.len() == 1));
    assert_eq!(room.state(number), State::Review);
    let before = room.row(number).revision;
    room.check(number, 0);
    assert!(room.row(number).revision > before, "the page asks for the task again");
    room.desk.accept(number, &[]).unwrap();
    assert_eq!(room.state(number), State::Done);
}

#[test]
fn stopped_and_given_again_the_earlier_attempt_is_not_heard() {
    let room = Room::new();
    let number = room.simple(1, &[""])[0];
    let first = room.start(number);
    let answer = Answer { text: "старо".into(), files: vec![] };
    room.desk.answered(2, answer.clone()).unwrap();
    room.desk.stop(number).unwrap();
    assert_eq!(room.group(Group::Failed), [number]);
    assert_eq!(room.row(number).cause, Some(desk_tasks::Cause::Person));
    assert_eq!(room.desk.again(number, 12, ""), Err(Trouble::NoSession));
    room.desk.again(number, 5, "Опитай без кеша").unwrap();
    let detail = room.desk.task(number).ok().unwrap();
    assert_eq!(
        (detail.task.worker.session, detail.task.worker.account.as_str()),
        (5, "secret-id-5")
    );
    assert_eq!(detail.task.note.as_deref(), Some("Опитай без кеша"));
    assert!(detail.answer.is_none());
    room.start(number);
    assert!(room.desk.task(number).ok().unwrap().answer.is_none(), "of the earlier attempt");
    // The session that had it has no task now.
    assert_eq!(room.desk.failed(2, "rate_limit").unwrap(), Heard::Late);
    assert_eq!(room.desk.answered(2, answer.clone()).unwrap(), Heard::Late);
    assert_eq!(room.desk.result(first, &outcome("старо", &[], &[])).unwrap(), Heard::Late);
    assert_eq!(room.state(number), State::Working);
    room.desk.failed(5, "rate_limit").unwrap();
    assert_eq!(room.row(number).failure.as_deref(), Some("rate_limit"));
    room.desk.again(number, 5, "").unwrap();
    assert_eq!(room.state(number), State::Queued);
}

#[test]
fn an_answer_is_offered_until_the_session_works_again() {
    let room = Room::new();
    let number = room.simple(1, &[""])[0];
    let answer = |text: &str| Answer { text: text.into(), files: vec![] };
    assert_eq!(room.desk.answered(2, answer("а")).unwrap(), Heard::Late);
    room.desk.take(number).unwrap();
    // It is handed over, and what the session ends now is something else.
    assert_eq!(room.desk.answered(2, answer("а")).unwrap(), Heard::Late);
    room.desk.works(2).unwrap();
    assert_eq!(room.desk.answered(2, answer("а")).unwrap(), Heard::Changed);
    assert_eq!(room.desk.answered(2, answer("а")).unwrap(), Heard::Same);
    assert!(room.row(number).answered);
    room.desk.works(2).unwrap();
    assert!(!room.row(number).answered, "it works on");
    assert!(room.desk.task(number).ok().unwrap().answer.is_none());
}

#[test]
fn after_a_restart_nothing_goes_by_itself() {
    let Room { folder, desk, told } = Room::new();
    let room = Room { folder, desk, told };
    let all = room.simple(1, &["", "", ""]);
    room.start(all[0]);
    room.start(all[1]);
    room.desk.asks(3, "Кой номер?").unwrap();
    room.desk.take(all[2]).unwrap();
    let Room { folder, desk, told } = room;
    drop(desk);
    told.lock().unwrap().clear();
    let desk = open(folder.path(), &told);
    let room = Room { folder, desk, told };
    assert!(room.told().is_empty());
    let states: Vec<_> = room.desk.tasks().iter().map(said).collect();
    assert_eq!(states, ["1 Interrupted", "2 Interrupted", "3 Interrupted"]);
    assert_eq!(room.row(all[0]).cause, Some(desk_tasks::Cause::Restart));
    assert_eq!(room.row(all[1]).question.as_deref(), Some("Кой номер?"));
    // None waits for the user, and none is with its session any more.
    assert!(room.group(Group::Waits).is_empty());
    assert_eq!(room.group(Group::Failed).len(), 3);
    assert_eq!(room.desk.works(2).unwrap(), Heard::Late);
    assert_eq!(room.desk.works(3).unwrap(), Heard::Late);
    // The answer was found in the conversation.
    let run = Run { task: all[0], attempt: 1 };
    assert_eq!(room.desk.result(run, &outcome("ето", &[], &["да"])).unwrap(), Heard::Changed);
}

#[test]
fn what_he_typed_is_there_after_a_restart_and_goes_with_his_press() {
    let Room { folder, desk, told } = Room::new();
    let room = Room { folder, desk, told };
    let read = room.desk.read(1, EXAMPLE).unwrap();
    let what = Unapproved {
        text: EXAMPLE.into(),
        key: read.key.clone(),
        changed: true,
        drafts: Some(vec![Unfinished {
            goal: "Моя поправка".into(), ..Unfinished::default()
        }]),
        ..Unapproved::default()
    };
    let task = room.simple(1, &[""])[0];
    let run = room.start(task);
    let before = room.page();
    room.desk.keep_unapproved(1, &what).unwrap();
    let typed = Unsaved { text: "наполовина".into(), ..Unsaved::default() };
    assert_eq!(room.desk.keep_unsaved(run, &typed).unwrap(), Heard::Changed);
    // Typing is no change of a task.
    assert_eq!(before.rows[0].revision, room.page().rows[0].revision);
    let Room { folder, desk, told } = room;
    drop(desk);
    let desk = open(folder.path(), &told);
    let room = Room { folder, desk, told };
    assert!(room.desk.unapproved(1).unwrap().unwrap().what == what);
    assert!(room.desk.unapproved(2).unwrap().is_none());
    assert!(room.desk.task(task).ok().unwrap().unsaved.unwrap().what == typed);

    let orders = read.drafts.into_iter().zip(WORKERS).map(|(d, s)| (d.draft, s, false));
    room.desk.approve(&read.key.unwrap(), 1, orders.collect()).unwrap();
    assert!(room.desk.unapproved(1).unwrap().is_none());
    room.desk.result(run, &outcome("ето", &[], &["да"])).unwrap();
    assert!(room.desk.task(task).ok().unwrap().unsaved.is_none());
    assert_eq!(room.desk.task(task).ok().unwrap().told_lead, None);
    // The page asks for the task again, so it hears of this.
    let revision = room.row(task).revision;
    room.desk.tell_lead(run).unwrap();
    assert!(room.desk.task(task).ok().unwrap().told_lead.is_some());
    assert!(room.row(task).revision > revision);
}

#[test]
fn a_page_gets_all_and_then_what_became_different() {
    let room = Room::new();
    let all = room.simple(1, &["", ""]);
    let (send, got) = mpsc::channel();
    let next = |got: &mpsc::Receiver<Update>| got.recv_timeout(PATIENCE).unwrap();
    let (gone, still) = mpsc::channel();
    room.desk.watch("gone", move |update| gone.send(update).is_ok());
    room.desk.watch("page", move |update| send.send(update).is_ok());
    let first = next(&got);
    assert!(first.whole && first.rows.len() == 2 && first.sessions.unwrap().len() == 18);
    drop(still);

    room.desk.take(all[0]).unwrap();
    let one = next(&got);
    assert!(!one.whole && one.sessions.is_none() && one.trouble.is_none());
    assert_eq!(one.rows.iter().map(|r| r.number).collect::<Vec<_>>(), [all[0]]);
    assert_eq!(one.order.unwrap(), [all[1], all[0]]);
    // Many at once are joined.
    std::thread::sleep(Duration::from_millis(60));
    let begin = Instant::now();
    for n in 0..20 {
        room.desk.asks(2, &format!("Въпрос {n}?")).unwrap();
    }
    let took = begin.elapsed();
    let mut pieces = 0;
    loop {
        pieces += 1;
        if next(&got).rows.iter().any(|r| r.question.as_deref() == Some("Въпрос 19?")) {
            break;
        }
    }
    assert!(pieces <= 2 + took.as_millis() / 25, "{pieces} in {took:?}");
    assert!(rest(&room, &got).is_empty(), "nothing is new");
    // The sessions changed, the tasks did not.
    room.desk.set_sessions(sessions().into_iter().take(3));
    let last = next(&got);
    assert!(last.rows.is_empty() && last.order.is_none() && last.sessions.unwrap().len() == 3);
}

/// All that a page was told of what has happened until now, however long the telling takes. Another
/// page that opens now is told in a round of the teller. That round may have looked before the last
/// change; the next one has not, and the third begins when the second has ended.
fn rest(room: &Room, got: &mpsc::Receiver<Update>) -> Vec<Update> {
    for _ in 0..3 {
        room.page();
    }
    got.try_iter().collect()
}

#[test]
fn a_page_gets_each_part_when_it_changes_and_nothing_when_none_does() {
    let room = Room::new();
    let all = room.simple(2, &["", ""]);
    let (send, got) = mpsc::channel();
    room.desk.watch("page", move |update| send.send(update).is_ok());
    rest(&room, &got);
    room.desk.set_sessions(sessions());
    assert!(rest(&room, &got).is_empty(), "the same again");

    room.desk.set_limits(9, 8).unwrap();
    let limits = rest(&room, &got).pop().unwrap().limits.unwrap();
    assert_eq!((limits.total, limits.in_project), (9, 8));

    let mut now = projects(room.folder.path());
    now[0].lead = Some(5);
    room.desk.set_projects(now.clone()).unwrap();
    let update = rest(&room, &got).pop().unwrap();
    assert_eq!(update.projects.unwrap()[0].lead, Some(5));
    assert!(update.rows.is_empty(), "the tasks are the same");

    now.pop();
    room.desk.set_projects(now).unwrap();
    assert_eq!(rest(&room, &got).pop().unwrap().gone, all);
}

#[test]
fn a_page_that_is_gone_or_replaced_is_told_nothing_more() {
    let room = Room::new();
    let (send, got) = mpsc::channel();
    let gone = send.clone();
    room.desk.watch("gone", move |_| {
        gone.send("gone").unwrap();
        false
    });
    let old = send.clone();
    room.desk.watch("page", move |_| old.send("old").is_ok());
    let mut told = vec![];
    let mut until = |who: &str| {
        while told.last() != Some(&who) || told.len() < 2 {
            told.push(got.recv_timeout(PATIENCE).unwrap());
        }
    };
    until("old");
    room.desk.watch("page", move |_| send.send("new").is_ok());
    until("new");
    room.simple(1, &[""]);
    told.push(got.recv_timeout(PATIENCE).unwrap());
    assert_eq!(told, ["gone", "old", "new", "new"]);
}

#[test]
fn quick_changes_are_joined_for_the_page() {
    let room = Room::new();
    let (send, got) = mpsc::channel();
    room.desk.watch("page", move |update| send.send(update).is_ok());
    rest(&room, &got);
    let begin = Instant::now();
    for n in 0..200 {
        room.desk.set_sessions(sessions().into_iter().take(1 + n % 2));
        std::thread::sleep(Duration::from_millis(1));
    }
    let most = 2 + begin.elapsed().as_millis() as usize / 25;
    let pieces = rest(&room, &got).len();
    assert!(pieces <= most, "{pieces}, at most {most}");
}

#[test]
fn the_list_is_in_the_order_of_what_needs_the_user() {
    let room = Room::new();
    let all = room.simple(1, &["", "", "", "", "", ""]);
    room.desk.set_limits(9, 9).unwrap();
    // The later one fails first.
    for number in [all[1], all[0]] {
        let run = room.start(number);
        room.desk.failed(run.task - all[0] + 2, "rate_limit").unwrap();
        std::thread::sleep(Duration::from_millis(5));
    }
    room.start(all[2]);
    room.desk.asks(4, "Кой номер?").unwrap();
    room.start(all[3]);
    room.desk.take(all[4]).unwrap();
    let order = room.page().order.unwrap();
    assert_eq!(order, [all[2], all[1], all[0], all[5], all[4], all[3]]);
}

#[test]
fn a_session_speaks_for_the_task_that_it_has_now() {
    let room = Room::new();
    let first = room.simple(1, &[""])[0];
    let run = room.start(first);
    room.desk.result(run, &outcome("ето", &[], &["да"])).unwrap();
    room.check(first, 0);
    room.desk.accept(first, &[]).unwrap();
    let second = room.simple(1, &[""])[0];
    room.start(second);
    assert_eq!((room.state(first), room.state(second)), (State::Done, State::Working));
}

#[test]
fn a_task_shows_on_what_it_stands() {
    let room = Room::new();
    let all = room.example();
    let of = |n: i64| -> Vec<_> {
        let depends = room.desk.task(n).ok().unwrap().depends;
        depends.into_iter().map(|on| (on.number, on.name, on.state)).collect()
    };
    let named = |at: usize, name: &str| (all[at], name.to_owned(), State::Queued);
    assert_eq!(of(all[0]), []);
    assert_eq!(of(all[2]), [named(0, "Каталог"), named(1, "Класиране")]);
}

#[test]
fn what_was_read_already_is_not_read_again() {
    let room = Room::new();
    let number = room.simple(1, &[""])[0];
    room.start(number);
    let before = room.row(number).revision;
    assert!(before > 0);
    room.desk.set_projects(projects(room.folder.path())).unwrap();
    assert_eq!(room.row(number).revision, before, "the page would think that it has it already");
}

#[test]
fn a_question_takes_a_place_when_the_library_is_told_so() {
    let Room { folder, desk, told } = Room::new();
    drop(desk);
    let tasks = desk_tasks::Tasks::open(&folder.path().join("data")).unwrap();
    let limits = desk_tasks::Limits { waiting_counts: true, ..tasks.limits().unwrap() };
    tasks.set_limits(limits).unwrap();
    drop(tasks);
    let desk = open(folder.path(), &told);
    let room = Room { folder, desk, told };
    let number = room.simple(1, &[""])[0];
    room.start(number);
    room.desk.asks(2, "Кой номер?").unwrap();
    assert_eq!(room.page().limits.unwrap().taken, 1);
    room.desk.set_limits(5, 5).unwrap();
    assert_eq!(room.page().limits.unwrap().taken, 1, "a new limit leaves that as it was");
}

#[test]
fn a_project_that_goes_takes_its_tasks_along() {
    let room = Room::new();
    let (a, b) = (room.simple(1, &["", ""]), room.simple(2, &[""]));
    room.start(a[0]);
    assert!(matches!(room.desk.forget_project(1), Err(desk_tasks::Error::Not(State::Working))));
    // Not named any more, but not removed.
    let two = projects(room.folder.path());
    room.desk.set_projects(vec![two[1].clone()]).unwrap();
    assert_eq!(room.page().order.unwrap(), b);
    room.desk.set_projects(two.clone()).unwrap();
    assert_eq!(room.page().rows.len(), 3);
    // One that holds the data of the program is refused, and the others stay.
    let bad = Project { folder: room.folder.path().to_string_lossy().into(), ..two[0].clone() };
    let refused = room.desk.set_projects(vec![bad]).unwrap_err();
    assert_eq!(Trouble::from(refused), Trouble::InsideProject);
    assert_eq!(room.page().rows.len(), 3);
    room.desk.stop(a[0]).unwrap();
    room.told();
    room.desk.forget_project(1).unwrap();
    assert_eq!(room.told(), ["1 gone", "2 gone"]);
    assert_eq!(room.page().order.unwrap(), b);
}

#[test]
fn the_page_never_gets_the_id_of_an_account_in_its_list() {
    let room = Room::new();
    room.example();
    let page = serde_json::to_string(&room.page()).unwrap();
    assert!(page.contains("Сесия 3") && !page.contains("secret-id"));
}

/// Where the overview has a word for the same thing, the page shows the same one.
#[test]
fn the_words_are_those_of_the_overview() {
    use desk_overview::{End, For, Group, State};
    let words = include_str!("../../src/words.ts");
    let mut wanted: Vec<String> = [Group::Waits, Group::Failed, Group::Works, Group::Review]
        .map(|g| g.words().to_owned())
        .into();
    wanted.push(State::Works.words());
    wanted.push(State::Waits { what: For::Task, more: 0 }.words());
    wanted.push(State::Over { how: End::Done, background: 0 }.words());
    for why in [
        "rate_limit",
        "authentication_failed",
        "oauth_org_not_allowed",
        "account_on_hold",
        "cloud_credential_error",
        "billing_error",
        "invalid_request",
        "model_not_found",
        "server_error",
        "max_output_tokens",
        "server_ended",
    ] {
        let said = State::Failed { why: Some(why.into()) }.words();
        wanted.push(format!("{why}: \"{}\"", said.strip_prefix("Грешка: ").unwrap()));
    }
    wanted.extend(["Резултат за преглед", "беше прекъсната при затварянето"].map(str::to_owned));
    for one in wanted {
        assert!(words.contains(&one), "{one}");
    }
}

#[test]
fn a_file_changed_after_the_check_is_told_and_one_put_back_is_not() {
    let room = Room::new();
    for (name, text) in [("src/a.rs", "едно"), ("src/b.rs", "две"), ("src/в.rs", "три")]
    {
        room.write(name, text, -100);
    }
    let number = room.checked(&["src/a.rs", "src/b.rs", "src/в.rs", "src/new.rs"]);
    let detail = room.desk.task(number).ok().unwrap();
    assert_eq!((detail.follows, detail.stale), (Follows::Yes, Stale::default()));
    assert!(detail.apart.is_empty());

    // Another content of the same length, the same content at another hour, gone, and one that
    // was not there.
    room.write("src/a.rs", "ЕДНО", 50);
    room.write("src/b.rs", "две", 50);
    std::fs::remove_file(room.file("src/в.rs")).unwrap();
    room.write("src/new.rs", "ново", 0);
    assert!(room.row(number).stale.is_empty(), "nobody has looked");
    let before = room.row(number).revision;
    room.desk.look(1).unwrap();
    let row = room.row(number);
    let changed =
        [("src/a.rs", How::Changed), ("src/в.rs", How::Gone), ("src/new.rs", How::Changed)];
    let changed = changed.map(|(path, how)| (path.to_owned(), how));
    let told: Vec<_> = row.stale.iter().map(|one| (one.path.clone(), one.how)).collect();
    assert_eq!(told, changed);
    assert!(row.stale[0].hour.is_some() && row.stale[1].hour.is_none());
    assert_eq!(row.revision, before, "the task itself is the same");
    assert_eq!(room.stale(number), changed);
    room.told();

    // Put back by hand: the warning goes away.
    room.write("src/a.rs", "едно", 80);
    room.write("src/в.rs", "три", 80);
    std::fs::remove_file(room.file("src/new.rs")).unwrap();
    room.desk.look(1).unwrap();
    assert!(room.row(number).stale.is_empty());
    assert!(room.told().is_empty(), "the overview hears nothing of it");
}

#[test]
fn what_he_accepts_is_what_he_has_seen() {
    let room = Room::new();
    room.write("src/a.rs", "едно", -100);
    let number = room.checked(&["src/a.rs"]);
    room.write("src/a.rs", "две", 10);
    // The page does not know of it yet.
    assert_eq!(room.desk.accept(number, &[]), Err(Trouble::ChangedAgain));
    let seen = room.desk.task(number).ok().unwrap().stale;
    assert_eq!(seen.checks.len(), 1);
    room.write("src/a.rs", "три", 20);
    assert_eq!(room.desk.prove_again(number, &seen.files), Err(Trouble::ChangedAgain));
    let seen = room.desk.task(number).ok().unwrap().stale.files;
    // An old check is no reason to refuse: he decides.
    assert_eq!(room.desk.accept(number, &seen).unwrap(), Heard::Changed);
    assert_eq!(room.state(number), State::Done);
    assert_eq!(room.stale(number), [("src/a.rs".to_owned(), How::Changed)]);
    room.desk.prove_again(number, &seen).unwrap();
    assert!(room.stale(number).is_empty() && room.row(number).stale.is_empty());
    room.write("src/a.rs", "четири", 30);
    assert_eq!(room.stale(number).len(), 1, "it goes on from the new check");
    room.desk.unfollow(number).unwrap();
    let detail = room.desk.task(number).ok().unwrap();
    assert_eq!((detail.follows, detail.stale), (Follows::Off, Stale::default()));
}

#[test]
fn what_cannot_be_followed_is_said() {
    let room = Room::new();
    let secret = "KEY=1";
    room.write("src/.env", secret, -100);
    room.write("src/a.rs", "едно", -100);
    let number = room.checked(&["src/.env", "src", "src/a.rs"]);
    let apart = room.desk.task(number).ok().unwrap().apart;
    let apart: Vec<_> = apart.iter().map(|one| (one.path.as_str(), one.by_size)).collect();
    assert_eq!(apart, [("src", false), ("src/.env", true)]);
    // It is not opened, so another hour is all that is known.
    room.write("src/.env", secret, 0);
    assert_eq!(room.stale(number), [("src/.env".to_owned(), How::Changed)]);
    // The disk of the project is not here: that is no change.
    let project = room.folder.path().join("project-1");
    std::fs::rename(&project, room.folder.path().join("away")).unwrap();
    assert!(room.stale(number).is_empty());

    let other = room.checked_with(2, &[]);
    assert_eq!(room.desk.task(other).ok().unwrap().follows, Follows::NoFiles);
    let many: Vec<_> = (0..501).map(|n| format!("f{n}")).collect();
    let many: Vec<_> = many.iter().map(String::as_str).collect();
    let other = room.checked_with(3, &many);
    let detail = room.desk.task(other).ok().unwrap();
    assert_eq!((detail.follows, detail.stale), (Follows::TooMany, Stale::default()));
}

#[test]
fn a_file_that_came_into_the_list_after_the_check_was_not_checked() {
    let room = Room::new();
    room.write("src/a.rs", "едно", -100);
    room.write("src/b.rs", "две", -100);
    let number = room.checked(&["src/a.rs"]);
    let run = Run { task: number, attempt: 1 };
    room.desk.result(run, &outcome("Готово", &["src/a.rs", "src/b.rs"], &[])).unwrap();
    assert_eq!(room.stale(number), [("src/b.rs".to_owned(), How::Added)]);
}

/// What the session of [`Room::seeing`] does. `ended`: how many milliseconds ago.
fn ran(room: &Room, command: &str, good: bool, ended: i64) -> Did {
    let at = millis() - ended;
    let folder = room.folder.path().join("project-1").to_str().unwrap().to_owned();
    let (exact, helper) = (false, false);
    Did::Ran { command: command.into(), folder, exact, helper, good, code: None, began: at, at }
}

fn millis() -> i64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.unwrap().as_millis() as i64
}

impl Room {
    /// A task in work whose first condition names a command.
    fn seeing(&self) -> (Run, i64) {
        let key = self.desk.read(1, EXAMPLE).unwrap().key.unwrap();
        let mut one = draft("Задача", &["src"], &[]);
        one.accept = vec!["`npm test` минава".into(), "чете се".into()];
        let number = self.desk.approve(&key, 1, vec![(one, WORKERS[0], false)]).unwrap()[0];
        (self.start(number), WORKERS[0])
    }

    /// The deeds are looked at on another thread.
    fn sees(&self, number: i64, so: impl Fn(&Detail) -> bool) -> Detail {
        for _ in 0..500 {
            let detail = self.desk.task(number).ok().unwrap();
            if so(&detail) {
                return detail;
            }
            std::thread::sleep(Duration::from_millis(10)); // until: the deed is written down
        }
        panic!("nobody has seen it");
    }

    fn wrote(&self, session: i64, turn: i64, name: &str) {
        let files = vec![self.file(name).to_str().unwrap().to_owned()];
        self.desk.did(session, turn, Did::Wrote { files, at: millis() });
    }
}

#[test]
fn a_named_command_that_was_seen_checks_its_condition_and_a_change_makes_it_old() {
    let room = Room::new();
    let (run, session) = room.seeing();
    let turn = millis();
    room.write("src/a.rs", "едно", -100);
    room.write("src/old.rs", "старо", -100);
    // A turn from before the task, and a session that has none.
    room.desk.did(session, turn - 1_000_000, ran(&room, "npm test", false, 0));
    room.desk.did(WORKERS[1], turn, ran(&room, "npm test", false, 0));
    room.wrote(session, turn, "src/a.rs");
    room.desk.did(session, turn, ran(&room, "npm test", true, 0));
    room.desk.did(session, turn, ran(&room, "npm run lint", true, 0));
    let detail = room.sees(run.task, |d| d.runs.len() == 2 && d.task.checks.len() == 1);
    assert!(!detail.forgot, "it was taken by this program");
    assert_eq!(detail.wrote, ["src/a.rs"]);
    assert_eq!(
        (detail.runs[0].command.as_str(), detail.runs[0].folder.as_str()),
        ("npm run lint", "")
    );
    assert_eq!(detail.task.checks.len(), 1);

    room.desk.result(run, &outcome("Готово", &["src/a.rs", "src/old.rs"], &[])).unwrap();
    let detail = room.desk.task(run.task).ok().unwrap();
    assert_eq!(detail.gaps, [Gap::Proof(1)]);
    assert_eq!(detail.stale, Stale::default(), "both were there when it ran");
    room.desk.prove_by(run.task, 1, detail.runs[0].id, &[]).unwrap();
    assert!(room.desk.task(run.task).ok().unwrap().gaps.is_empty());

    room.write("src/a.rs", "друго", 0);
    room.wrote(WORKERS[1], turn, "src/a.rs");
    let detail = room.sees(run.task, |d| d.stale.files.len() == 1 && d.writers.len() == 1);
    assert_eq!(detail.stale.checks.len(), 2);
    assert_eq!(detail.writers[0].session, Some(WORKERS[1]));
    // Written later by nobody who was seen.
    room.write("src/a.rs", "трето", 60);
    let detail = room.desk.task(run.task).ok().unwrap();
    assert!(detail.stale.files.len() == 1 && detail.writers.is_empty());
    room.desk.saved(1, "src/old.rs".into());
    room.write("src/old.rs", "ново", 0);
    let detail = room.sees(run.task, |d| !d.writers.is_empty());
    assert_eq!((detail.writers[0].path.as_str(), detail.writers[0].session), ("src/old.rs", None));

    room.desk.prove_again(run.task, &detail.stale.files).unwrap();
    let detail = room.desk.task(run.task).ok().unwrap();
    assert_eq!(detail.stale, Stale::default());
    assert!(detail.task.checks.iter().all(|check| check.again.is_some()));
}

#[test]
fn a_check_that_failed_is_told_to_the_host() {
    let room = Room::new();
    let (run, session) = room.seeing();
    let turn = millis();
    room.write("src/a.rs", "едно", 0);
    room.desk.did(session, turn, ran(&room, "npm test", false, 0));
    room.sees(run.task, |d| !d.runs.is_empty());
    let failed = room.desk.failed_checks(1, 0).unwrap();
    assert_eq!(
        failed.iter().map(|one| (one.task, one.session)).collect::<Vec<_>>(),
        [(run.task, session)]
    );
    room.desk.did(session, turn, ran(&room, "npm test", true, 0));
    room.sees(run.task, |d| d.runs.len() == 2);
    assert!(room.desk.failed_checks(1, 0).unwrap().is_empty());
}

#[test]
fn a_copy_of_its_own_has_other_files_with_the_same_names() {
    let room = Room::new();
    let key = room.desk.read(1, EXAMPLE).unwrap().key.unwrap();
    let mut one = draft("Задача", &["src"], &[]);
    one.accept = vec!["`npm test` минава".into()];
    let number = room.desk.approve(&key, 1, vec![(one, WORKERS[0], true)]).unwrap()[0];
    room.start(number);
    let turn = millis();
    room.write("src/a.rs", "едно", 0);
    room.wrote(WORKERS[0], turn, "src/a.rs");
    let copy = Did::Ran {
        command: "npm test".into(),
        folder: r"C:\copy".into(),
        exact: false,
        helper: false,
        good: true,
        code: Some(0),
        began: turn,
        at: turn,
    };
    room.desk.did(WORKERS[0], turn, copy);
    let detail = room.sees(number, |d| !d.runs.is_empty());
    assert!(detail.wrote.is_empty() && detail.task.checks.is_empty());
    assert_eq!(detail.runs[0].folder, r"C:\copy");
}

#[test]
fn files_written_while_it_worked_are_offered() {
    let room = Room::new();
    room.write("src/before.rs", "1", -100);
    room.write("other/outside.rs", "1", 100);
    let number = room.simple(1, &["src"])[0];
    assert_eq!(room.desk.written(number).unwrap(), Written::default(), "it was not taken");
    room.start(number);
    for name in ["src/deep/Ѝ.md", "src/a.rs", "src/node_modules/x/i.js", "src/.git/index"] {
        room.write(name, "1", 100);
    }
    let written = room.desk.written(number).unwrap();
    assert_eq!(
        (written.files, written.more),
        (vec!["src/a.rs".into(), "src/deep/Ѝ.md".into()], false)
    );
}

#[test]
fn a_press_speaks_only_for_the_files_that_he_has_seen() {
    let room = Room::new();
    let (run, session) = room.seeing();
    let turn = millis();
    room.write("src/a.rs", "едно", -100);
    room.desk.did(session, turn, ran(&room, "npm run lint", true, 0));
    let lint = room.sees(run.task, |d| !d.runs.is_empty()).runs[0].id;
    room.desk.result(run, &outcome("Готово", &["src/a.rs"], &[])).unwrap();
    assert!(room.shown(run.task).is_empty());
    // No check is there yet, and the session goes on writing.
    room.write("src/a.rs", "друго", 0);
    let read = Proof { accept: 1, text: "Прочетох го".into() };
    assert_eq!(room.desk.prove(run.task, &read, &[]), Err(Trouble::ChangedAgain));
    assert_eq!(room.desk.prove_by(run.task, 1, lint, &[]), Err(Trouble::ChangedAgain));
    let detail = room.desk.task(run.task).ok().unwrap();
    assert!(detail.stale.files.is_empty() && detail.task.checks.is_empty());
    assert_eq!(
        detail.stale.since.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(),
        ["src/a.rs"]
    );
    room.desk.saved(1, "src/a.rs".into());
    let writer = room.sees(run.task, |d| !d.writers.is_empty()).writers.remove(0);
    assert_eq!(
        (writer.path.as_str(), writer.session),
        ("src/a.rs", None),
        "the user, in the editor"
    );
    // The list of the page is asked for again when this changes.
    assert_eq!(room.row(run.task).since, detail.stale.since);
    // Saving other words shows him no file.
    room.desk.result(run, &outcome("Готово, с други думи", &["src/a.rs"], &[])).unwrap();
    assert_eq!(room.shown(run.task), detail.stale.since);
    room.desk.prove(run.task, &read, &detail.stale.since).unwrap();
    assert!(room.shown(run.task).is_empty());

    // After it a change is said once: by the check that is older.
    room.write("src/a.rs", "трето", 0);
    let stale = room.desk.task(run.task).ok().unwrap().stale;
    assert_eq!((stale.files.len(), stale.since.len()), (1, 0));
}

#[test]
fn a_copy_with_an_old_hour_was_not_there_at_the_check() {
    let room = Room::new();
    let (run, session) = room.seeing();
    room.desk.did(session, millis(), ran(&room, "npm test", true, 1000));
    room.sees(run.task, |d| !d.task.checks.is_empty());
    room.write("src/b.rs", "от другаде", -100);
    room.desk.result(run, &outcome("Готово", &["src/b.rs"], &[])).unwrap();
    let stale = room.desk.task(run.task).ok().unwrap().stale;
    assert_eq!(stale.files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["src/b.rs"]);
    assert!(
        stale.files[0].hour.unwrap() > millis() - 50_000,
        "when it came, not when it was written"
    );
}

#[test]
fn a_command_of_a_helper_or_after_a_move_checks_nothing_by_itself() {
    let room = Room::new();
    let (run, session) = room.seeing();
    let turn = millis();
    let by_helper = |good, ended| {
        let mut did = ran(&room, "npm test", good, ended);
        if let Did::Ran { helper, .. } = &mut did {
            *helper = true;
        }
        did
    };
    room.desk.did(session, turn, by_helper(true, 500));
    let detail = room.sees(run.task, |d| d.runs.len() == 1);
    assert!(detail.task.checks.is_empty() && !detail.runs[0].sure);
    room.desk.did(session, turn, ran(&room, "npm test", true, 400));
    let good = |d: &Detail| d.task.checks.first().map(|one| one.vouches());
    assert!(room.sees(run.task, |d| good(d) == Some(true)).runs[0].sure);
    room.desk.did(session, turn, by_helper(false, 300));
    room.sees(run.task, |d| good(d) == Some(false));
    room.desk.did(session, turn, ran(&room, "npm test", true, 200));
    room.sees(run.task, |d| good(d) == Some(true));

    // In a turn from before the task, and too long to be kept: it moved all the same.
    let long = format!("cd app && echo {}", "а".repeat(2000));
    room.desk.did(session, turn - 1_000_000, ran(&room, &long, true, 150));
    room.desk.did(session, turn, ran(&room, "npm test", false, 100));
    room.desk.did(session, turn, ran(&room, "npm test", true, 50));
    let detail = room.sees(run.task, |d| d.runs.len() == 6);
    assert_eq!((good(&detail), detail.runs[0].sure), (Some(false), false));
}

#[test]
fn a_tool_that_changes_the_folder_leaves_its_mark_on_that_session_only() {
    let room = Room::new();
    let (run, session) = room.seeing();
    room.desk.did(WORKERS[1], 0, Did::Moved);
    room.desk.did(session, millis(), ran(&room, "dir", true, 0));
    assert!(room.sees(run.task, |d| d.runs.len() == 1).runs[0].sure);
    room.desk.did(session, 0, Did::Moved);
    room.desk.did(session, millis(), ran(&room, "npm test", true, 0));
    let detail = room.sees(run.task, |d| d.runs.len() == 2);
    assert!(!detail.runs[0].sure && detail.task.checks.is_empty());
    // Codex says of each command where it ran.
    let mut codex = ran(&room, "npm test", true, 0);
    if let Did::Ran { exact, .. } = &mut codex {
        *exact = true;
    }
    room.desk.did(session, millis(), codex);
    let detail = room.sees(run.task, |d| d.runs.len() == 3);
    assert!(detail.runs[0].sure && detail.task.checks[0].vouches());
}

#[test]
fn a_repair_while_the_result_waits_is_of_the_task() {
    let room = Room::new();
    let (run, session) = room.seeing();
    let turn = millis();
    room.write("src/a.rs", "едно", -100);
    room.wrote(session, turn, "src/a.rs");
    room.sees(run.task, |d| d.wrote.len() == 1);
    room.desk.result(run, &outcome("Готово", &["SRC/a.rs"], &[])).unwrap();
    std::thread::sleep(Duration::from_millis(5)); // later than the result
    let row = room.row(run.task);
    // Of a file that nobody follows, only this tells the page.
    room.write("package.json", "{}", -50);
    room.wrote(session, turn, "package.json");
    room.sees(run.task, |d| !d.later.is_empty() && room.row(run.task) != row);
    for name in ["src/a.rs", "src/b.rs"] {
        room.write(name, "{}", -50);
        room.wrote(session, turn, name);
    }
    let detail = room.sees(run.task, |d| d.later.len() == 2);
    assert_eq!(detail.later, ["package.json", "src/b.rs"], "the page can name them");
    room.desk.did(session, turn, ran(&room, "npm test", true, 0));
    let detail = room.sees(run.task, |d| !d.task.checks.is_empty());
    assert_eq!(detail.decides[0].files, ["package.json"]);
    // He has taken one into the result and left the other out.
    std::thread::sleep(Duration::from_millis(5)); // later than the writings
    room.desk.result(run, &outcome("Готово", &["src/a.rs", "src/b.rs"], &[])).unwrap();
    assert!(room.desk.task(run.task).ok().unwrap().later.is_empty());
}

#[test]
fn the_files_that_decide_a_check_are_named_when_the_session_wrote_them() {
    let room = Room::new();
    let (run, session) = room.seeing();
    let turn = millis();
    for name in ["package.json", "src/a.rs"] {
        room.write(name, "{}", -100);
        room.wrote(session, turn, name);
    }
    room.desk.did(session, turn, ran(&room, "npm test", true, 0));
    let detail = room.sees(run.task, |d| !d.task.checks.is_empty());
    assert_eq!(detail.decides.len(), 1);
    assert_eq!(detail.decides[0].check, detail.task.checks[0].id);
    assert_eq!(detail.decides[0].files, ["package.json"]);
}

#[test]
fn the_commands_go_with_the_program_and_the_page_can_say_it() {
    let room = Room::new();
    let (run, session) = room.seeing();
    let turn = millis();
    room.desk.did(session, turn, ran(&room, "npm run lint", true, 20));
    for n in 0..25 {
        room.desk.did(session, turn, ran(&room, &format!("dir {n}"), true, 10));
    }
    let detail = room.sees(run.task, |d| d.runs.first().is_some_and(|one| one.command == "dir 24"));
    assert_eq!(detail.runs.len(), 20);
    room.desk.result(run, &outcome("Готово", &[], &[])).unwrap();
    let pushed_out = room.desk.prove_by(run.task, 1, 1, &[]);
    assert_eq!(pushed_out, Err(Trouble::NoCommand));
    let bad = Did::Ran {
        command: "dir 24".into(),
        folder: room.folder.path().join("project-1").to_str().unwrap().into(),
        exact: false,
        helper: true,
        good: false,
        code: None,
        began: millis(),
        at: millis(),
    };
    room.desk.did(session, turn, bad);
    room.sees(run.task, |d| !d.runs[0].good);
    let earlier = room.desk.prove_by(run.task, 1, detail.runs[0].id, &[]);
    assert_eq!(earlier, Err(Trouble::EndedBadly));

    let Room { folder, desk, .. } = room;
    drop(desk);
    let desk = (0..500).find_map(|_| {
        std::thread::sleep(Duration::from_millis(10)); // until: its threads have let the file go
        TaskDesk::open(&folder.path().join("data"), |_| {}).ok()
    });
    let desk = desk.unwrap();
    desk.set_projects(projects(folder.path())).unwrap();
    let detail = desk.task(run.task).ok().unwrap();
    assert!(detail.runs.is_empty() && detail.forgot);
}

#[test]
fn the_check_can_be_run_again_while_the_task_waits_for_him() {
    let room = Room::new();
    let (run, session) = room.seeing();
    let turn = millis();
    room.write("src/a.rs", "едно", -100);
    room.wrote(session, turn, "src/a.rs");
    room.write("src/b.rs", "две", -100);
    room.desk.did(session, turn, ran(&room, "npm test", true, 0));
    room.sees(run.task, |d| !d.task.checks.is_empty());
    room.desk.result(run, &outcome("Готово", &["src/a.rs", "src/b.rs"], &[])).unwrap();
    room.write("src/b.rs", "друго", 0);
    room.sees(run.task, |d| d.stale.files.len() == 1);
    std::thread::sleep(Duration::from_millis(5)); // later than the hour of the file
    room.desk.did(session, turn, ran(&room, "npm test", true, 0));
    let detail = room.sees(run.task, |d| d.runs.len() == 2 && d.stale.files.is_empty());
    assert_eq!(detail.gaps, [Gap::Proof(1)]);
    // The user himself has not seen the new file.
    assert_eq!(detail.stale.since.len(), 1);
}

#[test]
fn without_the_folder_nothing_is_said_of_the_files() {
    let room = Room::new();
    let (run, _) = room.seeing();
    room.write("src/a.rs", "едно", -100);
    room.desk.result(run, &outcome("Готово", &["src/a.rs"], &[])).unwrap();
    let follows = || room.desk.task(run.task).ok().unwrap().follows;
    assert!(follows() == Follows::Yes);
    let folder = room.folder.path().join("project-1");
    std::fs::rename(&folder, folder.with_file_name("away")).unwrap();
    assert!(follows() == Follows::NoFolder);
}

/// `cargo test --release -p desk-tasks-bridge -- --ignored --nocapture`: it depends on the computer.
#[test]
#[ignore = "a measure"]
fn how_long_a_look_at_the_files_takes() {
    let room = Room::new();
    for n in 0..10_000 {
        let text = "ред\n".repeat(150 + n % 1500);
        std::fs::write(room.file(&format!("src/{}/{n}.txt", n % 100)), text).unwrap();
    }
    let names: Vec<_> = (0..50).map(|n| format!("src/{n}/{n}.txt")).collect();
    let number = room.checked(&names.iter().map(String::as_str).collect::<Vec<_>>());
    let times = |what: &str, work: &mut dyn FnMut(u64)| {
        let mut all: Vec<_> = (0..20)
            .map(|n| {
                let begun = Instant::now();
                work(n);
                begun.elapsed()
            })
            .collect();
        all.sort();
        println!("{what}: middle {:?}, longest {:?}", all[10], all[19]);
    };
    times("50 files, nothing has changed", &mut |_| room.desk.look(1).unwrap());
    times("50 files, all with a new hour, so all are read", &mut |n| {
        let at = std::time::SystemTime::now() + Duration::from_secs(n);
        for name in &names {
            let file = std::fs::File::options().write(true).open(room.file(name)).unwrap();
            file.set_modified(at).unwrap();
        }
        let begun = Instant::now();
        room.desk.look(1).unwrap();
        println!("  the look alone {:?}", begun.elapsed());
    });
    times("10000 files for the form of the result", &mut |_| drop(room.desk.written(number)));
}
