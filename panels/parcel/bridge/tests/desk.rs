//! Two made-up computers with the real library and real files. What plays the database and the
//! dialogs of Windows is the same as in the trial window.

#[path = "../../trial/src-tauri/src/sample.rs"]
#[allow(dead_code)]
mod sample;
#[path = "../../trial/src-tauri/src/table.rs"]
#[allow(dead_code)]
mod table;

use desk_parcel::form::{Known, Why};
use desk_parcel::{Disk, Parcels, Room, Since, Take};
use desk_parcel_bridge::{
    Clipboard, Dialogs, Given, Hidden, ParcelDesk, SecretError, Shown, Target, Ticks, Told,
    Trouble, View, Way, Work,
};
use desk_words::NAME;
use sample::{Computer, KEY, PLAN, SHELF, SHELF_PLAN, SHOP};
use std::collections::VecDeque;
use std::fs;
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};
use table::Table;
use tempfile::{TempDir, tempdir};

/// What the dialogs answer next, and what was asked of them.
type Dialog = (VecDeque<Option<PathBuf>>, Vec<String>);
#[derive(Clone, Default)]
struct Answers(Arc<Mutex<Dialog>>);

impl Answers {
    fn next(&self, asked: String) -> Option<PathBuf> {
        let mut state = self.0.lock().unwrap();
        state.1.push(asked);
        state.0.pop_front().expect("a dialog that nobody expects")
    }
    fn will(&self, path: impl Into<PathBuf>) {
        self.0.lock().unwrap().0.push_back(Some(path.into()));
    }
    fn will_close(&self) {
        self.0.lock().unwrap().0.push_back(None);
    }
    fn asked(&self) -> Vec<String> {
        std::mem::take(&mut self.0.lock().unwrap().1)
    }
}

impl Dialogs for Answers {
    fn place(&self, name: &str) -> Option<PathBuf> {
        self.next(format!("place {name}"))
    }
    fn file(&self) -> Option<PathBuf> {
        self.next("file".into())
    }
    fn folder(&self) -> Option<PathBuf> {
        self.next("folder".into())
    }
    fn show(&self, path: &Path) -> io::Result<()> {
        let name = path.file_name().unwrap().to_string_lossy();
        self.0.lock().unwrap().1.push(format!("show {name}"));
        Ok(())
    }
}

#[derive(Clone, Default)]
struct Copied(Arc<Mutex<Option<String>>>);

impl Clipboard for Copied {
    fn put(&mut self, value: &Hidden) -> Result<(), SecretError> {
        *self.0.lock().unwrap() = Some(value.expose().into());
        Ok(())
    }
    fn clear(&mut self, _: &Hidden) -> Result<(), SecretError> {
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}

/// Ends the program when a file with this name gets it.
struct Ends(&'static str);
impl Disk for Ends {
    fn room(&self, _: &Path) -> io::Result<Room> {
        Ok(Room { free: u64::MAX, most: None, volume: "C:\\".into() })
    }
    fn moves(&self, to: &Path) -> io::Result<()> {
        assert!(!to.ends_with(self.0), "a sudden end");
        Ok(())
    }
}

struct One {
    desk: ParcelDesk,
    table: Table,
    answers: Answers,
    copied: Copied,
    at: Computer,
    root: PathBuf,
    /// The disk that he carries.
    stick: PathBuf,
    name: &'static str,
    _all: Arc<TempDir>,
}

impl One {
    fn new(all: &Arc<TempDir>, second: bool) -> Self {
        let name = if second { "ВТОРИ" } else { "ПЪРВИ" };
        let root = all.path().join(name);
        let at = Computer::at(&root).unwrap();
        let next = if second { (5, 40) } else { (1, 11) };
        let table = Table::open(&at.data, sample::known(second), next).unwrap();
        let stick = all.path().join("флашка");
        fs::create_dir_all(&stick).unwrap();
        let (answers, copied) = (Answers::default(), Copied::default());
        let (data, dialogs, clipboard) = (at.data.clone(), answers.clone(), copied.clone());
        let parcels = move || Parcels::new(&data, name, "0.9.0");
        let desk = ParcelDesk::new(parcels, table.clone(), dialogs, clipboard);
        Self { desk, table, answers, copied, at, root, stick, name, _all: Arc::clone(all) }
    }

    /// The program is started again, perhaps with another disk.
    fn again(&mut self, ends: Option<&'static str>) {
        let (data, name) = (self.at.data.clone(), self.name);
        let parcels = move || {
            let usual = Parcels::new(&data, name, "0.9.0");
            match ends {
                Some(at) => usual.on(Box::new(Ends(at))),
                None => usual,
            }
        };
        let (answers, copied) = (self.answers.clone(), self.copied.clone());
        self.desk = ParcelDesk::new(parcels, self.table.clone(), answers, copied);
    }

    fn folder(&self) -> PathBuf {
        self.at.projects.join(SHOP)
    }

    fn held(&self) -> Vec<i64> {
        self.table.state().held.clone()
    }

    /// With the files, and what else is said.
    fn save(&self, ticks: &Ticks, password: Option<&str>) -> PathBuf {
        let to = self.stick.join("Магазин.zip");
        self.answers.will(&to);
        self.desk.count(1, &mut |_| {}).unwrap();
        let password = password.map(String::from);
        let way = Way::default();
        let saved = self.desk.save(ticks, password, "2026-12-30 02-10", way, &mut |_| {});
        self.stick.join(saved.unwrap().unwrap().name)
    }

    fn check(&self, file: &Path) -> desk_parcel_bridge::Checked {
        self.answers.will(file);
        assert!(self.desk.choose().unwrap().is_some());
        self.desk.check(None, &mut |_| {}).unwrap()
    }

    fn compare(&self, project: i64) -> View {
        let target = Target::Project { number: project, restore: false };
        self.desk.compare(target, &mut |_| {}).unwrap().unwrap()
    }

    /// Into a new folder, with the accounts that are not here waiting.
    fn bring_new(&self, file: &Path) -> desk_parcel_bridge::Told {
        self.check(file);
        fs::create_dir(self.folder()).unwrap();
        self.answers.will(self.folder());
        let view = self.desk.compare(Target::Folder, &mut |_| {}).unwrap().unwrap();
        assert!(view.project.is_none(), "{view:?}");
        self.desk.bring(vec![], waits(&view), &mut |_| {}).unwrap()
    }
}

fn waits(view: &View) -> Vec<Given> {
    let one = |a: &desk_parcel_bridge::Asked| Given {
        program: a.program.clone(),
        name: a.name.clone(),
        id: None,
    };
    view.accounts.iter().map(one).collect()
}

fn files() -> Ticks {
    Ticks { files: true, git: true, ..Ticks::default() }
}

/// The one with the project, and one with nothing yet.
fn two() -> (One, One) {
    let all = Arc::new(tempdir().unwrap());
    let (first, second) = (One::new(&all, false), One::new(&all, true));
    assert_eq!(sample::shop(&first.folder(), &first.at.data, &first.table).unwrap(), 1);
    (first, second)
}

fn kind<T: std::fmt::Debug>(done: Result<T, Trouble>) -> &'static str {
    done.unwrap_err().kind
}

fn proposed(view: &View) -> Vec<Option<Take>> {
    view.differences.iter().map(|d| d.take).collect()
}

fn shown(view: &View) -> Vec<(&str, Since)> {
    view.differences.iter().map(|d| (d.name.as_str(), d.since)).collect()
}

#[test]
fn before_he_saves_he_sees_what_is_there_and_how_large() {
    let (first, _) = two();
    let count = first.desk.count(1, &mut |_| {}).unwrap();
    assert_eq!((count.name.as_str(), count.folder), (SHOP, true));
    assert_eq!(count.files.many, 7);
    assert_eq!(count.git.many, 0);
    // Two texts of sessions, one of a plain terminal and a draft.
    assert_eq!(count.kept.many, 4);
    let names = |all: &[desk_parcel_bridge::Item]| -> Vec<String> {
        all.iter().map(|one| one.path.clone()).collect()
    };
    assert_eq!(names(&count.again), ["node_modules"]);
    assert_eq!((count.again[0].many, count.again[0].len), (2, 23));
    assert_eq!(names(&count.keys), [".env", "ключове/server.key"]);
    assert_eq!(count.heavy[0].path, "снимки");

    // Each tick changes what is said by what it adds, and by a little for its name.
    let size = |ticks: &Ticks| first.desk.sized(ticks, false).unwrap().most;
    let (texts, all) = (size(&Ticks::default()), size(&files()));
    assert!((count.kept.len..count.kept.len + 20_000).contains(&texts), "{texts}");
    assert!((texts + count.files.len..texts + count.files.len + 10_000).contains(&all), "{all}");
    let key = size(&Ticks { keys: vec![".env".into()], ..files() }) - all;
    assert!((KEY.len() as u64..1000).contains(&key), "{key}");
    let again = size(&Ticks { again: vec!["node_modules".into()], ..files() }) - all;
    assert!((23..3000).contains(&again), "{again}");
    let without = all - size(&Ticks { without: vec!["снимки".into()], ..files() });
    assert!((300_000..302_000).contains(&without), "{without}");
}

/// „Най-много“ is a promise: also for the texts only, and for a locked file.
#[test]
fn the_file_is_never_larger_than_was_said() {
    let (first, _) = two();
    let all = Ticks {
        keys: vec![".env".into(), "ключове/server.key".into()],
        again: vec!["node_modules".into()],
        ..files()
    };
    // Without what is much larger than all the rest.
    let small = Ticks { without: vec!["снимки".into()], ..all.clone() };
    for (what, ticks) in [("texts", Ticks::default()), ("small", small), ("all", all)] {
        for password in [None, Some("only-made-up-123")] {
            let written = fs::metadata(first.save(&ticks, password)).unwrap().len();
            let said = first.desk.sized(&ticks, password.is_some()).unwrap().most;
            assert!(written <= said, "{what}, {password:?}: {said} said, {written} written");
        }
    }
}

const NUMBER: &str = "0f8b3c1a-1d2e-4a5b-8c7d-9e0f1a2b3c4d";
const REVIEW: &str = "Преглед на кода";
const SAID: &str = "{\"type\":\"user\",\"text\":\"кимион-41\"}\n";

/// Where Claude Code of this made-up computer keeps the record of the conversation.
fn record(of: &One) -> PathBuf {
    let folder = of.folder().to_string_lossy().into_owned();
    let dash = |c: char| if c.is_ascii_alphanumeric() { c } else { '-' };
    let name: String =
        folder.encode_utf16().map(|u| char::from_u32(u.into()).map_or('-', dash)).collect();
    of.at
        .data
        .join("profiles/claude-work/projects")
        .join(&name[..name.len().min(200)])
        .join(format!("{NUMBER}.jsonl"))
}

fn asked_homes(of: &One) -> usize {
    of.table.state().asked_homes
}

/// The folder of an account is looked into only after his tick, also for how many and how large.
#[test]
fn the_records_of_claude_code_are_looked_for_only_after_their_tick() {
    let (first, _) = two();
    first.table.session(1, REVIEW, |s| s.conversation = Some(NUMBER.into())).unwrap();
    sample::write(&record(&first), SAID).unwrap();
    assert!(first.desk.count(1, &mut |_| {}).unwrap().records);
    let without = first.desk.sized(&files(), false).unwrap();
    assert!(without.records.is_none());
    let plain = fs::metadata(first.save(&files(), None)).unwrap().len();
    assert_eq!(asked_homes(&first), 0);

    let ticks = Ticks { records: true, ..files() };
    first.desk.count(1, &mut |_| {}).unwrap();
    let with = first.desk.sized(&ticks, false).unwrap();
    let records = with.records.unwrap();
    assert_eq!((records.many, records.len), (1, SAID.len() as u64));
    assert!(with.most >= without.most + records.len, "{} and {}", with.most, without.most);
    // The tick is taken off: nothing of them is said any more.
    let off = first.desk.sized(&files(), false).unwrap();
    assert_eq!((off.most, off.records.is_none()), (without.most, true));
    for password in [None, Some("only-made-up-123")] {
        let written = fs::metadata(first.save(&ticks, password)).unwrap().len();
        let said = first.desk.sized(&ticks, password.is_some()).unwrap().most;
        assert!(plain < written && written <= said, "{said} said, {written} written");
    }

    // Nobody to look for: neither a number, nor a session of Claude Code.
    first.table.session(1, REVIEW, |s| s.conversation = None).unwrap();
    assert!(!first.desk.count(1, &mut |_| {}).unwrap().records);
}

#[test]
fn the_same_conversation_of_claude_code_goes_on_there_and_he_is_told() {
    let (first, second) = two();
    first.table.session(1, REVIEW, |s| s.conversation = Some(NUMBER.into())).unwrap();
    sample::write(&record(&first), SAID).unwrap();
    // A file without them asks for no folder of an account.
    let without = first.save(&files(), None);
    assert_eq!(second.check(&without).records, 0);
    second.bring_new(&without);
    assert_eq!(asked_homes(&second), 0);
    second.table.session(5, REVIEW, |s| assert_eq!(s.conversation, None)).unwrap();

    let file = first.save(&Ticks { records: true, ..files() }, None);
    assert_eq!(second.check(&file).records, 1);
    fs::create_dir_all(second.at.data.join("profiles/claude-work")).unwrap();
    let view = second.compare(5);
    assert_eq!(shown(&view), [(REVIEW, Since::NewerThere)]);
    let told = second.desk.bring(proposed(&view), waits(&view), &mut |_| {}).unwrap();
    let Told::Finished { records, without, sessions, .. } = told else { panic!("{told:?}") };
    assert_eq!((records, without.len(), sessions), (1, 0, 1));
    assert_eq!(fs::read_to_string(record(&second)).unwrap(), SAID);
    let is = |s: &mut desk_parcel_bridge::form::Session<i64>| {
        assert_eq!((s.conversation.as_deref(), &*s.way), (Some(NUMBER), "conversation"));
    };
    second.table.session(5, REVIEW, is).unwrap();
    assert_eq!(second.held(), Vec::<i64>::new());
}

#[test]
fn a_project_without_its_folder_can_still_give_its_texts() {
    let (first, _) = two();
    fs::rename(first.folder(), first.root.join("другаде")).unwrap();
    let count = first.desk.count(1, &mut |_| {}).unwrap();
    assert_eq!((count.folder, count.files.many, count.kept.many), (false, 0, 4));
    assert!(first.save(&Ticks::default(), None).is_file());
}

#[test]
fn it_is_saved_where_he_says_and_he_is_told_what_stayed_out() {
    let (first, _) = two();
    first.desk.count(1, &mut |_| {}).unwrap();
    let when = "2026-12-30 02-10";
    let save = |ticks: &Ticks, password: Option<&str>| {
        let way = Way::default();
        first.desk.save(ticks, password.map(Into::into), when, way, &mut |_| {})
    };
    first.answers.will_close();
    assert!(save(&files(), None).unwrap().is_none());
    assert_eq!(first.answers.asked(), [format!("place {SHOP} ({NAME} {when}).zip")]);
    assert_eq!(fs::read_dir(&first.stick).unwrap().count(), 0);

    first.answers.will(first.stick.join("Магазин.zip"));
    let saved = save(&files(), None).unwrap().unwrap();
    assert_eq!(saved.name, "Магазин.zip");
    assert_eq!(saved.len, fs::metadata(first.stick.join("Магазин.zip")).unwrap().len());
    let out = |why| saved.left_out.iter().filter(|l| l.why == why).count();
    assert_eq!((out(Why::MadeAgain), out(Why::Key), out(Why::Login)), (1, 2, 1));
    first.answers.asked();
    first.desk.show(Shown::Saved).unwrap();
    assert_eq!(first.answers.asked(), ["show Магазин.zip"]);

    // The name of a locked one does not say which project it is.
    first.answers.will_close();
    assert!(save(&files(), Some("only-made-up-123")).unwrap().is_none());
    assert_eq!(first.answers.asked(), [format!("place {NAME} {when}.zip")]);
}

#[test]
fn a_bad_password_is_told_before_the_dialog() {
    let (first, _) = two();
    first.desk.count(1, &mut |_| {}).unwrap();
    let way = Way::default();
    let saved = first.desk.save(&files(), Some("къса".into()), "1", way, &mut |_| {});
    assert_eq!(kind(saved), "password");
    assert!(first.answers.asked().is_empty());
    assert_eq!(kind(first.desk.good("short".into())), "password");
    let made = first.desk.made_up().unwrap();
    first.desk.good(made.clone()).unwrap();
    first.desk.copy(made.clone()).unwrap();
    assert_eq!(first.copied.0.lock().unwrap().as_deref(), Some(made.as_str()));
    first.desk.forget_copied();
    assert_eq!(*first.copied.0.lock().unwrap(), None);
}

#[test]
fn a_file_in_the_project_itself_is_refused() {
    let (first, _) = two();
    first.desk.count(1, &mut |_| {}).unwrap();
    for place in ["копие.zip", "БЕЛЕЖКИ/копие.zip"] {
        first.answers.will(first.folder().join(place));
        let way = Way::default();
        let saved = first.desk.save(&files(), None, "1", way, &mut |_| {});
        assert_eq!(kind(saved), "inside", "{place}");
    }
}

#[test]
fn what_does_not_open_is_named_and_he_goes_on_in_the_same_place() {
    use std::os::windows::fs::OpenOptionsExt;
    let (first, _) = two();
    first.desk.count(1, &mut |_| {}).unwrap();
    let held = first.folder().join(PLAN);
    let _held = fs::OpenOptions::new().read(true).share_mode(0).open(held).unwrap();
    first.answers.will(first.stick.join("Магазин.zip"));
    let saved = first.desk.save(&files(), None, "1", Way::default(), &mut |_| {}).unwrap_err();
    assert_eq!(saved.kind, "notRead");
    assert!(saved.words.contains(PLAN), "{}", saved.words);
    first.answers.asked();
    let way = Way { same_place: true, without_unread: true };
    let saved = first.desk.save(&files(), None, "1", way, &mut |_| {}).unwrap().unwrap();
    assert!(first.answers.asked().is_empty(), "he chose the place already");
    assert!(saved.left_out.iter().any(|l| l.path == PLAN && l.why == Why::Unread));
}

#[test]
fn a_stop_leaves_no_file_and_does_not_stop_the_next_work() {
    let (first, _) = two();
    first.desk.count(1, &mut |_| {}).unwrap();
    first.answers.will(first.stick.join("Магазин.zip"));
    let way = Way::default();
    let mut far = vec![];
    let saved = first.desk.save(&files(), None, "1", way, &mut |step| {
        far.push(step);
        first.desk.stop(Work::Save);
    });
    assert_eq!(kind(saved), "stopped");
    assert!(!far.is_empty());
    assert_eq!(fs::read_dir(&first.stick).unwrap().count(), 0);
    assert!(first.save(&files(), None).is_file());
}

/// The program ends in the middle: nobody pressed „Спри“, and half a file is no copy.
#[test]
fn the_end_of_the_program_stops_a_saving_but_waits_for_nothing_for_long() {
    let (first, _) = two();
    let folder = |one: &One| fs::read_dir(&one.stick).unwrap().count();
    let begin = |first: &One| {
        first.desk.count(1, &mut |_| {}).unwrap();
        first.answers.will(first.stick.join("Магазин.zip"));
    };
    begin(&first);
    let (began, begins) = mpsc::channel();
    let (go, goes) = mpsc::channel::<()>();
    thread::scope(|all| {
        let saving = all.spawn(|| {
            let mut tell = |_| {
                let _ = began.send(());
                thread::sleep(Duration::from_millis(20));
            };
            kind(first.desk.save(&files(), None, "1", Way::default(), &mut tell))
        });
        begins.recv().unwrap();
        first.desk.leave(Duration::from_secs(60));
        assert_eq!(folder(&first), 0, "when it is left, nothing of it is there");
        assert_eq!(saving.join().unwrap(), "stopped");

        // A disk that does not answer.
        begin(&first);
        let (began, begins) = mpsc::channel();
        let saving = all.spawn(|| {
            let (began, goes) = (began, goes);
            let mut tell = |_| {
                let _ = began.send(());
                let _ = goes.recv();
            };
            kind(first.desk.save(&files(), None, "1", Way::default(), &mut tell))
        });
        begins.recv().unwrap();
        let at = Instant::now();
        first.desk.leave(Duration::from_millis(100));
        let waited = at.elapsed();
        drop(go);
        assert!(waited >= Duration::from_millis(100) && waited < Duration::from_secs(20));
        assert_eq!(saving.join().unwrap(), "stopped");
    });
}

#[test]
fn a_copy_is_checked_and_nothing_here_changes() {
    let (first, second) = two();
    let file = first.save(&files(), None);
    let there = second.check(&file);
    assert_eq!((there.name.as_str(), there.computer.as_str()), (SHOP, "ПЪРВИ"));
    assert_eq!((there.files, there.sessions, there.has_files), (7, 2, true));
    assert_eq!((there.made_here, there.known, there.alike), (false, None, None));
    assert_eq!(there.left_out.iter().filter(|l| l.why == Why::Key).count(), 2);
    let data: Vec<_> = fs::read_dir(&second.at.data).unwrap().collect();
    assert!(data.is_empty(), "{data:?}");
    // On the first one it is a project that is here.
    let here = first.check(&file);
    assert!(here.made_here);
    assert_eq!(here.known.unwrap().number, 1);

    second.answers.will_close();
    assert!(second.desk.choose().unwrap().is_none());
    fs::write(&file, "нещо друго").unwrap();
    second.answers.will(&file);
    second.desk.choose().unwrap();
    assert_eq!(kind(second.desk.check(None, &mut |_| {})), "other");
}

#[test]
fn a_locked_one_asks_for_its_password() {
    let (first, second) = two();
    let file = first.save(&files(), Some("only-made-up-123"));
    second.answers.will(&file);
    second.desk.choose().unwrap();
    assert_eq!(kind(second.desk.check(None, &mut |_| {})), "locked");
    let wrong = second.desk.check(Some("not-the-one-456".into()), &mut |_| {});
    assert_eq!(kind(wrong), "wrongPassword");
    let there = second.desk.check(Some("only-made-up-123".into()), &mut |_| {}).unwrap();
    assert_eq!(there.name, SHOP);
    // Then the password is needed no more.
    fs::create_dir(second.folder()).unwrap();
    second.answers.will(second.folder());
    let view = second.desk.compare(Target::Folder, &mut |_| {}).unwrap().unwrap();
    second.desk.bring(vec![], waits(&view), &mut |_| {}).unwrap();
    assert!(second.folder().join(PLAN).is_file());
}

#[test]
fn a_new_project_comes_into_an_empty_folder() {
    let (first, second) = two();
    let file = first.save(&files(), None);
    second.check(&file);

    second.answers.will(&second.at.projects);
    fs::write(second.at.projects.join("друго.txt"), "").unwrap();
    assert_eq!(kind(second.desk.compare(Target::Folder, &mut |_| {})), "notEmpty");
    second.answers.will_close();
    assert!(second.desk.compare(Target::Folder, &mut |_| {}).unwrap().is_none());

    fs::create_dir(second.folder()).unwrap();
    second.answers.will(second.folder());
    let view = second.desk.compare(Target::Folder, &mut |_| {}).unwrap().unwrap();
    assert!(view.differences.is_empty(), "nothing is chosen for a new one");
    assert_eq!((view.files, view.sessions), (7, 2));
    let asked: Vec<_> =
        view.accounts.iter().map(|a| (a.program.as_str(), a.name.as_str())).collect();
    assert_eq!(asked, [("Codex", "Служебен")]);
    let offered: Vec<_> = view.accounts[0].choices.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(offered, ["Домашен"], "only of the same program");

    let wrong = Given { id: Some("claude-work".into()), ..waits(&view).remove(0) };
    assert_eq!(kind(second.desk.bring(vec![], vec![wrong], &mut |_| {})), "noAccount");
    let given = Given { id: Some("codex-one".into()), ..waits(&view).remove(0) };
    let told = second.desk.bring(vec![], vec![given], &mut |_| {}).unwrap();
    let Told::Finished {
        project,
        name,
        files,
        sessions,
        histories,
        drafts,
        removed,
        replaced,
        texts,
        stayed,
        records,
        without,
    } = told
    else {
        panic!("{told:?}")
    };
    assert_eq!((project, name.as_str(), files, sessions), (5, SHOP, 7, 2));
    assert_eq!((histories, drafts, removed), (0, 1, 0));
    assert_eq!((replaced, texts, stayed.len()), (None, None, 0));
    assert_eq!((records, without.len()), (0, 0));
    let accounts: Vec<_> = second.table.state().rows.projects[0]
        .rows
        .sessions
        .iter()
        .map(|s| s.account.name.clone())
        .collect();
    assert_eq!(accounts, ["Служебен", "Домашен"]);
    // The key of the parcel is not kept after it.
    assert_eq!(kind(second.desk.compare(Target::Folder, &mut |_| {})), "nothing");
}

/// He put it aside, so nothing new goes to it. A session of its own is told by its name.
#[test]
fn an_account_off_the_list_is_known_and_is_not_offered() {
    let (first, second) = two();
    let file = first.save(&files(), None);
    fs::create_dir(second.folder()).unwrap();
    let off = |id: &str, name: &str| {
        let mut state = second.table.state();
        state.known.push(Known { id: id.into(), account: sample::account("Codex", name) });
        state.off.push(id.into());
    };
    let compare = || {
        second.answers.will(second.folder());
        second.desk.compare(Target::Folder, &mut |_| {}).unwrap().unwrap()
    };
    second.check(&file);

    off("codex-old", "Стар");
    let view = compare();
    let offered: Vec<_> = view.accounts[0].choices.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(offered, ["Домашен"]);
    let old = Given { id: Some("codex-old".into()), ..waits(&view).remove(0) };
    assert_eq!(kind(second.desk.bring(vec![], vec![old], &mut |_| {})), "noAccount");

    off("codex-work", "Служебен");
    assert!(compare().accounts.is_empty(), "nothing is asked about it");
    second.desk.bring(vec![], vec![], &mut |_| {}).unwrap();
    let state = second.table.state();
    let sessions = &state.rows.projects[0].rows.sessions;
    assert!(sessions.iter().all(|s| s.account.name == "Служебен"), "{sessions:?}");
}

/// Such a project would take the whole disk with it, or the texts and the keys of all the others.
#[test]
fn a_whole_disk_and_the_data_of_the_program_are_no_place_for_a_project() {
    let (first, second) = two();
    let refused = |folder: &Path| {
        second.answers.will(folder);
        let refused =
            second.desk.compare(Target::Folder, &mut |_| {}).map(|_| folder.to_path_buf());
        let refused = refused.unwrap_err();
        (refused.kind, refused.words)
    };
    second.check(&first.save(&files(), None));
    let (kind, words) = refused(second.root.ancestors().last().unwrap());
    assert_eq!(kind, "disk", "{words}");

    // With no file of the project the folder may have something in it.
    second.check(&first.save(&Ticks::default(), None));
    let own = second.at.data.join("ново");
    fs::create_dir(&own).unwrap();
    for folder in [&second.at.data, &own, &second.root] {
        let (kind, words) = refused(folder);
        assert_eq!(kind, "ownData", "{}: {words}", folder.display());
    }
    // One beside it with a name that begins as its own is another folder.
    let beside = second.root.join(format!("{} 2", second.at.data.file_name().unwrap().display()));
    fs::create_dir(&beside).unwrap();
    second.answers.will(&beside);
    assert!(second.desk.compare(Target::Folder, &mut |_| {}).unwrap().is_some());
}

#[test]
fn a_folder_of_a_project_that_is_here_is_asked_about() {
    let (first, _) = two();
    let all = &first;
    let file = all.save(&files(), None);
    // As if it had never been saved here: the program does not know it by its mark.
    fs::remove_dir_all(all.at.data.join("carried")).unwrap();
    let there = all.check(&file);
    assert_eq!((there.known, there.alike.unwrap().number), (None, 1));
    all.answers.will(all.folder());
    let taken = all.desk.compare(Target::Folder, &mut |_| {}).unwrap_err();
    assert_eq!((taken.kind, taken.project.unwrap().number), ("taken", 1));
}

#[test]
fn what_differs_is_chosen_and_what_is_replaced_can_be_seen() {
    let (first, second) = two();
    second.bring_new(&first.save(&files(), None));
    let there = |file: &str, text: &str| fs::write(first.folder().join(file), text).unwrap();
    let here = |file: &str, text: &str| fs::write(second.folder().join(file), text).unwrap();
    there("README.md", "по-ново там");
    here("код/цени.js", "по-ново тук");
    there(PLAN, "там");
    here(PLAN, "тук");
    fs::remove_file(first.folder().join("бележки/стари цени.md")).unwrap();
    fs::remove_file(second.folder().join("бележки/въпроси.md")).unwrap();
    first.table.session(1, "Преглед на кода", |s| s.name = "Преглед 2".into()).unwrap();

    let there = second.check(&first.save(&files(), None));
    let known = there.known.unwrap();
    assert_eq!((known.number, known.name.as_str()), (5, SHOP));
    let view = second.compare(5);
    let wanted = [
        ("README.md", Since::NewerThere),
        ("бележки/въпроси.md", Since::GoneHere),
        (PLAN, Since::Both),
        ("бележки/стари цени.md", Since::GoneThere),
        ("код/цени.js", Since::NewerHere),
        ("Преглед 2", Since::NewerThere),
    ];
    assert_eq!(shown(&view), wanted);
    let kinds: Vec<_> = view.differences.iter().map(|d| d.what).collect();
    assert_eq!(kinds, ["file", "file", "file", "file", "file", "session"]);
    assert_eq!(view.differences[2].ways, [Take::Here, Take::There, Take::Both]);

    let mut takes = proposed(&view);
    let left = second.desk.bring(takes.clone(), vec![], &mut |_| {}).unwrap_err();
    assert_eq!(
        (left.kind, left.words.as_str()),
        ("notChosen", "Остава едно нещо, за което не е избрано.")
    );
    assert_eq!(kind(second.desk.bring(vec![], vec![], &mut |_| {})), "nothing");
    takes[2] = Some(Take::There);
    takes[3] = Some(Take::There);
    let told = second.desk.bring(takes, vec![], &mut |_| {}).unwrap();
    let Told::Finished { files, removed, replaced, stayed, .. } = told else { panic!("{told:?}") };
    assert_eq!((files, removed, stayed.len()), (2, 1, 0));
    assert!(!second.folder().join("бележки/стари цени.md").exists());
    let read = |file: &str| fs::read_to_string(second.folder().join(file)).unwrap();
    assert_eq!((read(PLAN), read("README.md")), ("там".into(), "по-ново там".into()));
    assert_eq!(read("код/цени.js"), "по-ново тук");
    second.answers.asked();
    second.desk.show(Shown::Replaced).unwrap();
    assert_eq!(second.answers.asked(), [format!("show {}", replaced.unwrap())]);
}

#[test]
fn a_session_that_runs_refuses_with_its_name() {
    let (first, second) = two();
    second.bring_new(&first.save(&files(), None));
    fs::write(first.folder().join(PLAN), "там").unwrap();
    second.check(&first.save(&files(), None));
    let run = |name: Option<&str>| second.table.state().running = name.map(|n| (5, n.into()));
    run(Some("Преглед на кода"));
    let target = || Target::Project { number: 5, restore: false };
    let refused = second.desk.compare(target(), &mut |_| {}).unwrap_err();
    assert_eq!(refused.kind, "sessionWorks");
    assert!(refused.words.contains("„Преглед на кода“"));
    run(None);
    let view = second.compare(5);
    // It began while he was choosing.
    run(Some("Превод на каталога"));
    let refused = second.desk.bring(proposed(&view), vec![], &mut |_| {}).unwrap_err();
    assert_eq!(refused.kind, "sessionWorks");
    run(None);
    second.desk.bring(proposed(&view), vec![], &mut |_| {}).unwrap();
}

/// From the moment in which its differences are looked for, nothing starts in the project. It is let
/// go in every way in which that can end, and by nobody's care for it.
#[test]
fn a_project_is_held_while_something_comes_into_it() {
    let (first, mut second) = two();
    second.bring_new(&first.save(&files(), None));
    assert_eq!(second.held(), [0; 0], "nobody can start anything in one that is new");
    fs::write(first.folder().join(PLAN), "там").unwrap();
    let file = first.save(&files(), None);
    let target = |restore| Target::Project { number: 5, restore };
    let compare = |one: &One| {
        let view = one.compare(5);
        assert_eq!(one.held(), [5]);
        view
    };
    second.check(&file);
    assert_eq!(second.held(), [0; 0]);

    compare(&second);
    second.desk.close(Work::Bring);
    assert_eq!(second.held(), [0; 0], "he closed the page");

    second.check(&file);
    compare(&second);
    assert_eq!(second.desk.resumed(), Told::Nothing);
    assert_eq!(second.held(), [0; 0], "the page was loaded again");
    assert_eq!(kind(second.desk.bring(vec![], vec![], &mut |_| {})), "nothing");

    second.check(&file);
    compare(&second);
    compare(&second);
    second.answers.will_close();
    assert!(second.desk.compare(Target::Folder, &mut |_| {}).unwrap().is_none());
    assert_eq!(second.held(), [0; 0], "he looks for another folder");

    second.table.state().running = Some((5, "Преглед".into()));
    assert_eq!(kind(second.desk.compare(target(false), &mut |_| {})), "sessionWorks");
    second.table.state().running = None;
    assert_eq!(second.held(), [0; 0], "refused");
    let away = second.root.join("извадена");
    fs::rename(second.folder(), &away).unwrap();
    assert_eq!(kind(second.desk.compare(target(false), &mut |_| {})), "noFolder");
    fs::rename(&away, second.folder()).unwrap();
    assert_eq!(second.held(), [0; 0], "refused");

    // He is told what is wrong and goes on from there.
    let view = compare(&second);
    assert_eq!(kind(second.desk.bring(vec![None], vec![], &mut |_| {})), "notChosen");
    assert_eq!(second.held(), [5]);
    let mut meanwhile = vec![];
    let mut tell = |_| meanwhile.push(second.held());
    second.desk.bring(proposed(&view), vec![], &mut tell).unwrap();
    assert!(!meanwhile.is_empty() && meanwhile.iter().all(|held| held == &[5]));
    assert_eq!(second.held(), [0; 0], "it is in");

    fs::write(first.folder().join(PLAN), "там пак").unwrap();
    let file = first.save(&files(), None);
    second.again(Some(PLAN.rsplit('/').next().unwrap()));
    second.check(&file);
    let view = compare(&second);
    let ended = AssertUnwindSafe(|| second.desk.bring(proposed(&view), vec![], &mut |_| {}));
    assert!(catch_unwind(ended).is_err());
    assert_eq!(second.held(), [0; 0], "the work broke");
    assert_eq!(kind(second.desk.bring(proposed(&view), vec![], &mut |_| {})), "nothing");
}

/// The page is loaded again while a file is written: nobody would hear of its end.
#[test]
fn a_page_that_is_loaded_again_leaves_no_saving_behind() {
    let (first, _) = two();
    first.desk.count(1, &mut |_| {}).unwrap();
    assert_eq!(first.desk.resumed(), Told::Nothing);
    assert_eq!(kind(first.desk.sized(&files(), false)), "nothing");
}

#[test]
fn a_saving_that_breaks_does_not_close_the_project_for_what_comes() {
    let (first, _) = two();
    let file = first.save(&files(), None);
    first.desk.count(1, &mut |_| {}).unwrap();
    first.answers.will(first.stick.join("второ.zip"));
    let mut breaks = |_| panic!("the work broke");
    let ended =
        AssertUnwindSafe(|| first.desk.save(&files(), None, "1", Way::default(), &mut breaks));
    assert!(catch_unwind(ended).is_err());
    first.check(&file);
    first.compare(1);
}

/// After a loss: the project is still in the list, and its folder is gone.
/// Else the file would hold one half from before and one from after.
#[test]
fn nothing_comes_into_a_project_that_is_being_saved() {
    let (first, _) = two();
    let file = first.save(&files(), None);
    first.check(&file);
    first.desk.count(1, &mut |_| {}).unwrap();
    first.answers.will(first.stick.join("второ.zip"));
    let mut meanwhile = vec![];
    let mut tell = |_| {
        let target = Target::Project { number: 1, restore: false };
        meanwhile.push(kind(first.desk.compare(target, &mut |_| {})));
    };
    let saved = first.desk.save(&files(), None, "1", Way::default(), &mut tell).unwrap();
    assert!(saved.is_some() && !meanwhile.is_empty());
    assert!(meanwhile.iter().all(|kind| *kind == "saving"), "{meanwhile:?}");
    assert_eq!(first.compare(1).differences.len(), 0, "after it he may");
}

#[test]
fn a_file_that_he_took_away_is_not_shown() {
    let (first, _) = two();
    let file = first.save(&files(), None);
    first.answers.asked();
    first.desk.show(Shown::Saved).unwrap();
    fs::remove_file(file).unwrap();
    let gone = first.desk.show(Shown::Saved).unwrap_err();
    assert_eq!(gone.words, "Файлът вече не е там.");
    assert_eq!(first.answers.asked(), ["show Магазин.zip"], "Windows is not asked");
}

#[test]
fn a_folder_that_was_lost_comes_back_whole_from_the_file() {
    let (first, _) = two();
    let file = first.save(&files(), None);
    fs::remove_dir_all(first.folder()).unwrap();
    first.check(&file);
    let away = Target::Project { number: 1, restore: false };
    let refused = first.desk.compare(away, &mut |_| {}).unwrap_err();
    assert_eq!(refused.kind, "noFolder");
    let target = Target::Project { number: 1, restore: true };
    let view = first.desk.compare(target, &mut |_| {}).unwrap().unwrap();
    assert_eq!(view.differences.len(), 7);
    let all = view.differences.iter();
    assert!(all.clone().all(|d| d.take == Some(Take::There) && d.since == Since::NewerThere));
    first.desk.bring(proposed(&view), vec![], &mut |_| {}).unwrap();
    assert!(first.folder().join(PLAN).is_file());
    assert_eq!(first.table.state().rows.projects.len(), 1);
}

#[test]
fn texts_that_are_not_kept_here_are_told() {
    let (first, second) = two();
    second.table.state().keeps_texts = false;
    second.check(&first.save(&files(), None));
    fs::create_dir(second.folder()).unwrap();
    second.answers.will(second.folder());
    let view = second.desk.compare(Target::Folder, &mut |_| {}).unwrap().unwrap();
    assert!(!view.keeps_texts);
}

#[test]
fn after_a_sudden_end_the_next_start_finishes_it_and_says_so() {
    let (first, mut second) = two();
    second.bring_new(&first.save(&files(), None));
    fs::write(first.folder().join(PLAN), "там").unwrap();
    let file = first.save(&files(), None);
    second.again(Some("план.md"));
    assert_eq!(second.desk.resumed(), Told::Nothing);
    second.check(&file);
    let view = second.compare(5);
    let ended = AssertUnwindSafe(|| second.desk.bring(proposed(&view), vec![], &mut |_| {}));
    assert!(catch_unwind(ended).is_err());
    assert_ne!(fs::read_to_string(second.folder().join(PLAN)).unwrap(), "там");

    // The disk with the project is away.
    let away = second.root.join("извадена");
    fs::rename(second.folder(), &away).unwrap();
    second.again(None);
    let Told::Away { name, folder } = second.desk.resumed() else { panic!("it waits") };
    assert_eq!((name.as_str(), folder), (SHOP, second.folder().display().to_string()));
    // It is said again to a page that asks again, and nothing else comes in meanwhile.
    assert!(matches!(second.desk.resumed(), Told::Away { .. }));
    assert!(matches!(second.desk.resume_again(), Told::Away { .. }));
    fs::rename(&away, second.folder()).unwrap();
    let told = second.desk.resume_again();
    let Told::Finished { name, files, replaced, .. } = &told else { panic!("{told:?}") };
    assert_eq!((name.as_str(), *files), (SHOP, 1));
    assert!(replaced.is_some());
    assert_eq!(fs::read_to_string(second.folder().join(PLAN)).unwrap(), "там");
    assert_eq!(second.desk.resumed(), told, "until he has seen it");
    second.desk.heard();
    assert_eq!(second.desk.resumed(), Told::Nothing);
}

#[test]
fn a_project_whose_folder_he_removed_is_given_up() {
    let (first, mut second) = two();
    second.bring_new(&first.save(&files(), None));
    fs::write(first.folder().join(PLAN), "там").unwrap();
    let file = first.save(&files(), None);
    second.again(Some("план.md"));
    second.check(&file);
    let view = second.compare(5);
    let ended = AssertUnwindSafe(|| second.desk.bring(proposed(&view), vec![], &mut |_| {}));
    assert!(catch_unwind(ended).is_err());
    second.again(None);
    // While its folder is here there is nothing to give up.
    assert_eq!(kind(second.desk.forget()), "unfinished");
    fs::remove_dir_all(second.folder()).unwrap();
    assert!(matches!(second.desk.resumed(), Told::Away { .. }));
    second.desk.forget().unwrap();
    assert_eq!(second.desk.resumed(), Told::Nothing);
    second.again(None);
    assert_eq!(second.desk.resumed(), Told::Nothing);
}

/// What was begun and not finished is undone, and he is told which project it was.
#[test]
fn an_end_in_the_first_half_changes_nothing() {
    let (first, mut second) = two();
    let file = first.save(&files(), None);
    second.again(Some("carried/going.json"));
    second.check(&file);
    fs::create_dir(second.folder()).unwrap();
    second.answers.will(second.folder());
    let view = second.desk.compare(Target::Folder, &mut |_| {}).unwrap().unwrap();
    let accounts = waits(&view);
    let ended = AssertUnwindSafe(|| second.desk.bring(vec![], accounts, &mut |_| {}));
    assert!(catch_unwind(ended).is_err());
    second.again(None);
    let told = second.desk.resumed();
    assert!(matches!(told, Told::Nothing | Told::Undone { .. }), "{told:?}");
    assert_eq!(fs::read_dir(second.folder()).unwrap().count(), 0);
    assert!(second.table.state().rows.projects.is_empty());
}

#[test]
fn a_closed_window_forgets_the_file_and_the_key() {
    let (first, second) = two();
    second.check(&first.save(&files(), None));
    second.desk.close(Work::Bring);
    second.answers.will(second.folder());
    assert_eq!(kind(second.desk.compare(Target::Folder, &mut |_| {})), "nothing");
    assert_eq!(kind(second.desk.check(None, &mut |_| {})), "nothing");
    first.desk.close(Work::Save);
    assert_eq!(kind(first.desk.sized(&files(), false)), "nothing");
}

/// What goes to the page has no path but those that are for his eyes, and no password.
#[test]
fn the_page_gets_these_words_and_no_more() {
    let (first, _) = two();
    let count = serde_json::to_value(first.desk.count(1, &mut |_| {}).unwrap()).unwrap();
    let keys: Vec<_> = count.as_object().unwrap().keys().cloned().collect();
    assert_eq!(
        keys,
        ["again", "files", "folder", "git", "heavy", "kept", "keys", "name", "records"]
    );
    assert!(count["records"].is_boolean(), "how many there are is not said before the tick");
    let fits = serde_json::to_value(first.desk.sized(&files(), false).unwrap()).unwrap();
    assert!(fits["most"].is_u64() && fits["records"].is_null(), "{fits}");
    let told = serde_json::to_value(Told::Away { name: "а".into(), folder: "б".into() }).unwrap();
    assert_eq!(told, serde_json::json!({ "kind": "away", "name": "а", "folder": "б" }));
    let ticks: Ticks = serde_json::from_value(serde_json::json!({
        "files": true, "git": false, "keys": [], "again": [], "without": [], "records": false
    }))
    .unwrap();
    assert!(ticks.files && !ticks.git && !ticks.records);
    let target: Target =
        serde_json::from_value(serde_json::json!({ "number": 5, "restore": false })).unwrap();
    assert!(matches!(target, Target::Project { number: 5, restore: false }));
}

/// Two computers, each with a project of its own. They have only the name in common.
fn two_of_one_name() -> (One, One) {
    let all = Arc::new(tempdir().unwrap());
    let (first, second) = (One::new(&all, false), One::new(&all, true));
    for (one, number) in [(&first, 1), (&second, 5)] {
        let folder = one.at.projects.join(SHELF);
        assert_eq!(sample::other(&folder, &one.at.data, &one.table, one.name).unwrap(), number);
    }
    (first, second)
}

#[test]
fn of_another_project_with_the_same_name_nothing_is_chosen() {
    let (first, second) = two_of_one_name();
    let there = second.check(&first.save(&files(), None));
    assert_eq!((there.known, there.alike.unwrap().number), (None, 5));
    // „Същият е“ was a mistake.
    let view = second.compare(5);
    let common = view.common.unwrap();
    assert_eq!((common.same, common.there, common.here), (0, 4, 3));
    assert!(view.strangers && !common.other);
    let wanted = [
        ("витрина.md", Some(Take::Here)),
        ("книги.md", None),
        (SHELF_PLAN, None),
        ("рафтове/1.md", None),
        ("рафтове/2.md", None),
        ("Подредба на книгите", None),
        ("Цени на витрината", Some(Take::Here)),
    ];
    let seen: Vec<_> = view.differences.iter().map(|d| (d.name.as_str(), d.take)).collect();
    assert_eq!(seen, wanted);
    assert_eq!(kind(second.desk.bring(proposed(&view), vec![], &mut |_| {})), "notChosen");
    // He goes back, and it is still not this project.
    let there = second.check(&first.save(&files(), None));
    assert_eq!((there.known, there.alike.unwrap().number), (None, 5));
    assert!(!second.at.data.join("carried/project-5").exists());
}

#[test]
fn the_same_project_that_was_never_saved_here_is_known_by_its_files() {
    let (first, second) = two();
    second.bring_new(&first.save(&files(), None));
    fs::remove_dir_all(second.at.data.join("carried")).unwrap();
    fs::write(first.folder().join("ново.md"), "там").unwrap();
    let there = second.check(&first.save(&files(), None));
    assert_eq!((there.known, there.alike.unwrap().number), (None, 5));
    let view = second.compare(5);
    let common = view.common.unwrap();
    assert!(common.same > 3 && !common.known && !view.strangers, "{common:?}");
    let new = view.differences.iter().find(|d| d.name == "ново.md").unwrap();
    assert_eq!(new.take, Some(Take::There));
    second.desk.bring(proposed(&view), waits(&view), &mut |_| {}).unwrap();
    // It is known by its mark now.
    second.check(&first.save(&files(), None));
    assert!(second.compare(5).common.unwrap().known);
}

/// „Покажи“ is on a page that he closes. The way back does not go with it.
#[test]
fn what_was_replaced_is_found_again_after_the_page_is_closed() {
    let (first, mut second) = two();
    second.bring_new(&first.save(&files(), None));
    assert!(!second.desk.replaced_before());
    assert_eq!(kind(second.desk.show(Shown::Before)), "nothing");

    fs::write(first.folder().join(PLAN), "там").unwrap();
    first.table.session(1, "Преглед на кода", |s| s.name = "Преглед 2".into()).unwrap();
    second.check(&first.save(&files(), None));
    let view = second.compare(5);
    let told = second.desk.bring(proposed(&view), waits(&view), &mut |_| {}).unwrap();
    let Told::Finished { replaced, texts, .. } = told else { panic!("{told:?}") };
    let (replaced, texts) = (replaced.unwrap(), texts.unwrap());
    assert_ne!(replaced, texts);
    second.answers.asked();
    second.desk.show(Shown::Texts).unwrap();
    assert_eq!(second.answers.asked(), [format!("show {texts}")]);

    second.again(None);
    assert_eq!(kind(second.desk.show(Shown::Replaced)), "nothing");
    assert!(second.desk.replaced_before());
    second.desk.show(Shown::Before).unwrap();
    assert_eq!(second.answers.asked(), [format!("show {replaced}")]);
}
