//! The bridge as a host uses it, on made-up projects in a temporary folder, without a window.
use desk_table_bridge::{Project, Session, TableDesk, Told};
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

const SHOP: i64 = 1;

fn session(number: i64, name: &str, maker: &str) -> Session {
    Session {
        number,
        project: SHOP,
        name: Some(name.into()),
        program: "Claude Code".into(),
        account: "Личен".into(),
        maker: Some(maker.into()),
        writes: true,
    }
}

struct Trial {
    desk: TableDesk,
    folder: tempfile::TempDir,
}

impl Trial {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let (data, shop) = (folder.path().join("data"), folder.path().join("shop"));
        fs::create_dir(&data).unwrap();
        fs::create_dir(&shop).unwrap();
        let desk = TableDesk::open(&data, "Петър").unwrap();
        desk.set_projects(vec![Project { number: SHOP, folder: shop }]);
        desk.set_sessions(vec![session(1, "Първа", "Anthropic"), session(2, "Втора", "Anthropic")]);
        Self { desk, folder }
    }

    fn watch(&self, file: Option<&str>) -> Receiver<Told> {
        let (send, told) = channel();
        self.desk.watch("main", SHOP, file, Box::new(move |t| send.send(t).is_ok()));
        told
    }

    fn path(&self, file: &str) -> PathBuf {
        self.folder.path().join("shop").join(desk_table::FOLDER).join(file)
    }
}

/// The next words that this accepts, within the time that a loaded computer may need.
fn heard<T>(told: &Receiver<Told>, what: impl Fn(Told) -> Option<T>) -> T {
    loop {
        let one = told.recv_timeout(Duration::from_secs(20)).expect("nothing more was told");
        if let Some(it) = what(one) {
            return it;
        }
    }
}

#[test]
fn a_page_with_the_list_hears_of_new_sessions_and_tables() {
    let trial = Trial::new();
    let told = trial.watch(None);
    let count = |wanted: usize| {
        heard(&told, |t| match t {
            Told::Project(p) if p.sessions.len() == wanted => Some(p),
            _ => None,
        })
    };
    assert!(count(2).tables.is_empty());

    let three = [(1, "Първа"), (2, "Втора"), (3, "Трета")];
    trial.desk.set_sessions(three.map(|(n, name)| session(n, name, "Anthropic")).into());
    count(3);

    trial.desk.begin(SHOP, "Какво липсва?", &[1, 2]).unwrap();
    let row = heard(&told, |t| match t {
        Told::Project(p) => p.tables.into_iter().next(),
        _ => None,
    });
    assert_eq!((row.title.as_str(), row.turns, row.waits), ("Какво липсва?", 0, false));
}

#[test]
fn a_page_hears_of_another_name() {
    let trial = Trial::new();
    let told = trial.watch(None);
    trial.desk.with(|t| t.rename("Анна")).unwrap();
    heard(&told, |t| matches!(t, Told::Project(p) if p.owner == "Анна").then_some(()));
    assert_eq!(trial.desk.with(|t| t.rename("…")).unwrap_err().kind, "noName");
}

#[test]
fn what_a_seat_writes_in_the_file_is_told_and_ends_the_turn() {
    let trial = Trial::new();
    let file = trial.desk.begin(SHOP, "Какво липсва?", &[1, 2]).unwrap();
    let told = trial.watch(Some(&file));
    let version = heard(&told, |t| match t {
        Told::Table(v) => Some(v.version),
        _ => None,
    });
    trial.desk.with(|t| t.give(SHOP, &file, 0, &version)).unwrap();
    heard(&told, |t| matches!(t, Told::Table(v) if v.turn.is_some()).then_some(()));

    let path = trial.path(&file);
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, format!("{text}\nЛипсва цената.\n\nКрай на ход 1.\n")).unwrap();
    let view = heard(&told, |t| match t {
        Told::Table(v) if v.turn.is_none() => Some(v),
        _ => None,
    });
    assert!(view.sections.last().unwrap().text.contains("Липсва цената."));
}

#[test]
fn a_page_that_has_gone_hears_nothing_more() {
    let trial = Trial::new();
    let told = trial.watch(None);
    heard(&told, |t| matches!(t, Told::Project(_)).then_some(()));
    trial.desk.unwatch("main");
    trial.desk.begin(SHOP, "Какво липсва?", &[1, 2]).unwrap();
    // The page is let go, so nobody is left who could say anything.
    while told.try_recv().is_ok() {}
    assert!(told.recv_timeout(Duration::from_secs(5)).is_err());
}

#[test]
fn a_file_that_is_gone_is_told_as_trouble() {
    let trial = Trial::new();
    let file = trial.desk.begin(SHOP, "Какво липсва?", &[1, 2]).unwrap();
    let told = trial.watch(Some(&file));
    heard(&told, |t| matches!(t, Told::Table(_)).then_some(()));
    fs::remove_file(trial.path(&file)).unwrap();
    let kind = heard(&told, |t| match t {
        Told::Trouble(t) => Some(t.kind),
        _ => None,
    });
    assert_eq!(kind, "noTable");
}
