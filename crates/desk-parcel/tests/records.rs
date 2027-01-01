//! The records of Claude Code: with the tick only, one file for each conversation with a known
//! number, and into the account that he chose. The folders of the accounts here are made up, with
//! made-up logins beside the records.

mod common;

use common::desk::*;
use common::*;
use desk_parcel::form::{Account, Known, Why};
use desk_parcel::{
    Brought, Choice, Difference, Disk, Homes, Parcels, Refused, Resumed, Room, Save, Since, Take,
    came, came_and_started,
};
use desk_talk::Entry;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write as _};
use std::os::windows::fs::OpenOptionsExt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const NUMBER: &str = "0f8b3c1a-1d2e-4a5b-8c7d-9e0f1a2b3c4d";
const SECOND: &str = "11111111-2222-4333-8444-555555555555";
/// Of another project.
const FOREIGN: &str = "99999999-2222-4333-8444-555555555555";
const SAID: &str = "{\"type\":\"user\",\"text\":\"кимион-41\"}\n{\"type\":\"assistant\"}\n";

fn home(desk: &Desk) -> PathBuf {
    desk.place.data().join("profiles/claude-work")
}

fn homes(desk: &Desk) -> Homes {
    vec![("claude-work".into(), home(desk))]
}

/// Where Claude Code would keep it for this project.
fn at(desk: &Desk, number: &str) -> PathBuf {
    let name: String = desk
        .folder()
        .to_string_lossy()
        .encode_utf16()
        .map(|unit| match char::from_u32(unit.into()) {
            Some(c) if c.is_ascii_alphanumeric() => c,
            _ => '-',
        })
        .take(200)
        .collect();
    home(desk).join("projects").join(name).join(format!("{number}.jsonl"))
}

/// The first computer, with the record of „Преглед“ and with everything that must not go beside it.
fn first() -> Desk {
    let mut desk = Desk::first();
    desk.session("Преглед").conversation = Some(NUMBER.into());
    desk.session("Превод").conversation = Some(SECOND.into());
    let place = at(&desk, NUMBER);
    let beside = place.parent().unwrap().to_owned();
    write(&place, SAID);
    write(&beside.join(".credentials.json"), LOGIN);
    write(&beside.join("auth.json"), LOGIN);
    write(&beside.join(format!("{FOREIGN}.jsonl")), OTHER);
    // The session of Codex has a number too, and a file that is called by it.
    write(&beside.join(format!("{SECOND}.jsonl")), OTHER);
    write(&beside.join(NUMBER).join("subagents/agent-1.jsonl"), SECRET);
    write(&beside.join(NUMBER).join("tool-results/1.txt"), SECRET);
    write(&home(&desk).join("history.jsonl"), OTHER);
    junction(&home(&desk).join("projects/връзка"), &desk.place.data().join("profiles/codex-work"));
    desk
}

fn saved(desk: &Desk, records: Homes) -> PathBuf {
    let choice = Choice::default();
    let what = Save { records, ..desk.place.what(desk.rows(), Some(&choice)) };
    let to = desk.place.stick().join("Водород.zip");
    desk.place.parcels().save(&what, &to, &mut go).unwrap().path
}

fn with(desk: &Desk) -> PathBuf {
    saved(desk, homes(desk))
}

/// The parts that are records, without the name of the session.
fn records(file: &Path) -> Vec<String> {
    let all = parts(file).into_iter().filter(|(name, _)| name.starts_with("records/"));
    all.map(|(_, bytes)| String::from_utf8(bytes).unwrap()).collect()
}

struct Taken<'a> {
    parcels: Parcels,
    known: Vec<Known>,
    accounts: &'a [(Account, Option<String>)],
    homes: Homes,
}

impl Taken<'_> {
    fn of(desk: &Desk) -> Self {
        Self { parcels: desk.place.parcels(), known: known(), accounts: &[], homes: homes(desk) }
    }

    fn take(
        &self,
        desk: &mut Desk,
        file: &Path,
        choose: impl Fn(&mut Difference),
    ) -> Result<Brought, Refused> {
        let parcel = desk.place.parcels().check(file, &mut go).unwrap();
        assert!(parcel.unknown.is_empty(), "{:?}", parcel.unknown);
        let mut table = desk.table.clone();
        let mut here = desk.here();
        (here.records, here.accounts) = (self.homes.clone(), self.known.clone());
        let mut all = desk.place.parcels().compare(&parcel, &here, &mut go).unwrap();
        all.iter_mut().for_each(choose);
        let done = self.parcels.bring(&parcel, &here, &all, self.accounts, &mut table, &mut go);
        desk.table = table;
        done
    }
}

fn take(desk: &mut Desk, file: &Path) -> Brought {
    let taken = Taken::of(desk).take(desk, file, |_| {});
    taken.unwrap()
}

/// The second computer, whose account of Claude Code was used for something else already.
fn second() -> Desk {
    let desk = Desk::second();
    let other = home(&desk).join("projects/C--other").join(format!("{FOREIGN}.jsonl"));
    write(&other, OTHER);
    write(&home(&desk).join(".credentials.json"), LOGIN);
    desk
}

fn number(desk: &mut Desk, name: &str) -> Option<String> {
    desk.session(name).conversation.clone()
}

/// A conversation in the panel of Claude Code, as it is kept.
fn talk(desk: &Desk, name: &str) -> PathBuf {
    let project = desk.place.project;
    let folder = desk.place.data().join(format!("kept/conversations/project-{project}"));
    folder.join(format!("claude-{}.kept", desk.at(name)))
}

fn put_talk(desk: &Desk, name: &str) {
    const CLAUDE: desk_talk::kept::Form =
        desk_talk::kept::Form { name: "claude", first: "desk-claude-kept 1" };
    let head = desk_talk::kept::Head {
        account: "claude-work".into(),
        account_name: "Claude Code · Служебен".into(),
        who: None::<Value>,
        open: serde_json::json!({ "id": NUMBER, "folder": "C:\\там", "handed": true }),
        fill: None,
        going: false,
        cut: false,
    };
    let said: Entry<Nothing> =
        Entry::Answer { text: "готово".into(), finished: true, by: None };
    let kept = talk(desk, name);
    let files = desk_talk::kept::Files::of(kept.parent().unwrap(), &desk.at(name), CLAUDE).unwrap();
    files.write(&desk_talk::kept::body(head, &[said])).unwrap();
}

/// The first line of the text, and its last one.
fn head_and_line(desk: &Desk, name: &str) -> (Value, Value) {
    let text = fs::read_to_string(talk(desk, name)).unwrap();
    let lines: Vec<_> = text.lines().skip(1).collect();
    let head = serde_json::from_str(lines[0]).unwrap();
    (head, serde_json::from_str(lines[lines.len() - 1]).unwrap())
}

#[test]
fn only_the_records_with_a_known_number_go_and_only_with_the_tick() {
    let desk = first();
    let before = snapshot(&home(&desk));
    let without = saved(&desk, vec![]);
    assert_eq!(records(&without), Vec::<String>::new());
    let readme = |file: &Path| String::from_utf8(parts(file)["ПРОЧЕТИ.txt"].clone()).unwrap();
    assert!(!readme(&without).contains("records"));

    let file = with(&desk);
    assert_eq!(records(&file), [SAID]);
    assert!(readme(&file).contains("records   записите на Claude Code"));
    // Nothing else of the account is in it, by its words and by its names.
    for (name, bytes) in parts(&file) {
        let text = String::from_utf8_lossy(&bytes);
        for word in [LOGIN, SECRET, OTHER] {
            assert!(!text.contains(word), "{word} in {name}");
        }
        for word in ["credentials", "auth.json", FOREIGN, "agent-1", "tool-results"] {
            assert!(!name.contains(word), "{name}");
        }
    }
    // The number stands beside the session, as in every file.
    assert_eq!(snapshot(&home(&desk)), before, "nothing changes there");
    // How many they are and how large is what he is told.
    let size = |homes: &Homes| {
        desk.place.parcels().records(&desk.folder(), desk.rows(), &known(), homes).unwrap()
    };
    let parcels = desk.place.parcels();
    let named = |records: Homes| {
        let what = Save { records, ..desk.place.what(desk.rows(), None) };
        parcels.save(&what, &desk.place.stick().join("Имена.zip"), &mut go).unwrap().no_record
    };
    assert_eq!(named(homes(&desk)), Vec::<String>::new());
    // The account is there, and its folder has nothing.
    let empty = vec![("claude-work".to_string(), desk.place.stick())];
    assert_eq!(named(empty), ["Преглед"], "Codex keeps none, so it is not named");
    assert_eq!(named(vec![]), Vec::<String>::new());
    let one = size(&homes(&desk));
    assert_eq!((one.many, one.len), (1, SAID.len() as u64));
    assert_eq!(size(&vec![]).many, 0);
}

#[test]
fn a_record_is_found_in_another_folder_of_the_account_and_never_behind_a_link() {
    let mut desk = first();
    let place = at(&desk, NUMBER);
    // He worked in a folder inside the project.
    let other = home(&desk).join("projects/C--inside").join(format!("{NUMBER}.jsonl"));
    fs::create_dir_all(other.parent().unwrap()).unwrap();
    fs::rename(&place, &other).unwrap();
    assert_eq!(records(&with(&desk)), [SAID]);
    // Twice, and none of them in the folder of the project: which one it is nobody knows.
    let third = home(&desk).join("projects/C--third").join(format!("{NUMBER}.jsonl"));
    write(&third, "{}\n");
    assert_eq!(records(&with(&desk)), Vec::<String>::new());
    // The one of the project itself is that which Claude Code would open.
    write(&place, "{\"own\":1}\n");
    assert_eq!(records(&with(&desk)), ["{\"own\":1}\n"]);
    for path in [&place, &other, &third] {
        fs::remove_file(path).unwrap();
    }

    // The folder of the project is a link, and then the whole of `projects`, and the account.
    let away = desk.place.all.path().join("другаде/записи");
    write(&away.join(format!("{NUMBER}.jsonl")), SECRET);
    let own = place.parent().unwrap();
    fs::rename(own, desk.place.all.path().join("предишна")).unwrap();
    junction(own, &away);
    assert_eq!(records(&with(&desk)), Vec::<String>::new());
    fs::remove_dir(own).unwrap();
    let projects = home(&desk).join("projects");
    fs::rename(&projects, desk.place.all.path().join("предишни")).unwrap();
    let away = desk.place.all.path().join("другаде/всички");
    write(&away.join(own.file_name().unwrap()).join(format!("{NUMBER}.jsonl")), SECRET);
    junction(&projects, &away);
    assert_eq!(records(&with(&desk)), Vec::<String>::new());

    // A number that is no number is not looked for.
    desk.session("Преглед").conversation = Some(r"..\..\..\.credentials".into());
    assert_eq!(records(&with(&desk)), Vec::<String>::new());
    desk.session("Преглед").conversation = None;
    assert_eq!(records(&with(&desk)), Vec::<String>::new());
}

/// A link with the name of the record itself needs a right that not every Windows gives.
#[test]
fn a_link_with_the_name_of_a_record_is_not_followed() {
    let desk = first();
    let place = at(&desk, NUMBER);
    fs::remove_file(&place).unwrap();
    let secret = home(&desk).join(".credentials.json");
    write(&secret, LOGIN);
    if std::os::windows::fs::symlink_file(&secret, &place).is_err() {
        eprintln!("not checked: Windows gives no right to make a link to a file");
        // A folder with that name is no record either.
        fs::create_dir(&place).unwrap();
    }
    assert_eq!(records(&with(&desk)), Vec::<String>::new());
}

#[test]
fn what_a_session_writes_meanwhile_does_not_stop_the_saving() {
    let desk = first();
    let place = at(&desk, NUMBER);
    // Longer than what is packed in memory, for a locked file it is read twice.
    let long = format!("{{\"text\":\"{}\"}}\n", "x".repeat(1000)).repeat(9_000);
    write(&place, format!("{long}{{\"half\":"));
    let password = desk_parcel::Password::new("only-made-up-123".into());
    for password in [None, Some(&password)] {
        let mut more = OpenOptions::new().append(true).open(&place).unwrap();
        let what = Save { records: homes(&desk), password, ..desk.place.what(desk.rows(), None) };
        let to = desk.place.stick().join("Работи.zip");
        let mut writes = |_| {
            more.write_all(b"\"more\"}\n{\"half\":").unwrap();
            true
        };
        let saved = desk.place.parcels().save(&what, &to, &mut writes).unwrap();
        assert_eq!(saved.left_out.iter().filter(|l| l.why == Why::Unread).count(), 0);
        if password.is_none() {
            // It wrote before its turn came too. What goes ends with a whole line.
            let went = records(&saved.path).remove(0);
            assert!(went.starts_with(&long) && went.ends_with("}\n"));
            assert!(went.lines().all(|line| serde_json::from_str::<Value>(line).is_ok()));
        }
    }
}

#[test]
fn a_record_that_does_not_open_is_named_by_its_session() {
    let desk = first();
    let _held = OpenOptions::new().read(true).share_mode(0).open(at(&desk, NUMBER)).unwrap();
    let to = desk.place.stick().join("Заета.zip");
    // Also when the files of the project do not go.
    let all = Choice::default();
    for files in [Some(&all), None] {
        let save = |without_unread| {
            let records = homes(&desk);
            let what = Save { records, without_unread, ..desk.place.what(desk.rows(), files) };
            desk.place.parcels().save(&what, &to, &mut go)
        };
        let refused = save(false).unwrap_err();
        let is_it = matches!(&refused, Refused::NotRead(names) if names == &["Преглед"]);
        assert!(is_it, "{refused:?}");
        let saved = save(true).unwrap();
        let unread = saved.left_out.iter().filter(|l| l.why == Why::Unread);
        assert_eq!(unread.map(|l| l.path.as_str()).collect::<Vec<_>>(), ["Преглед"]);
        assert_eq!((records(&saved.path), saved.no_record), (vec![], vec![]));
    }
}

#[test]
fn on_another_computer_the_same_conversation_goes_on() {
    let first = first();
    put_talk(&first, "Преглед");
    let old = UNIX_EPOCH + Duration::from_secs(1_600_000_000);
    let place = OpenOptions::new().write(true).open(at(&first, NUMBER)).unwrap();
    place.set_modified(old).unwrap();
    let file = with(&first);
    let mut second = second();
    let before = snapshot(&home(&second));
    let brought = take(&mut second, &file);
    assert_eq!((brought.records, brought.without.len()), (1, 0));

    let there = at(&second, NUMBER);
    assert_eq!(fs::read_to_string(&there).unwrap(), SAID);
    // By an old hour Claude Code would delete it soon.
    let age = SystemTime::now().duration_since(fs::metadata(&there).unwrap().modified().unwrap());
    assert!(age.unwrap_or_default() < Duration::from_secs(600));
    let mut after = snapshot(&home(&second));
    after.retain(|name, _| !before.contains_key(name));
    let folder = there.parent().unwrap().file_name().unwrap().to_string_lossy().into_owned();
    let new: Vec<_> = after.into_keys().collect();
    assert_eq!(new, [format!("projects/{folder}/"), format!("projects/{folder}/{NUMBER}.jsonl")]);

    assert_eq!(number(&mut second, "Преглед").as_deref(), Some(NUMBER));
    assert!(second.session("Преглед").started.is_some());
    // It begins where the person is asked, and whoever starts it in a terminal can know why.
    assert_eq!(second.session("Преглед").way, "conversation");
    assert_eq!(second.session("Превод").way, first.rows().sessions[1].way);
    let data = second.place.data();
    assert_eq!((came(&data, NUMBER), came(&data, SECOND)), (Some(false), None));
    came_and_started(&data, NUMBER).unwrap();
    came_and_started(&data, SECOND).unwrap();
    assert_eq!((came(&data, NUMBER), came(&data, SECOND)), (Some(true), None));
    // Codex has no record, so its number is good for nothing here.
    assert_eq!(number(&mut second, "Превод"), None);
    // The panel knows that all of it is remembered, and nothing of the terminal there.
    let (head, line) = head_and_line(&second, "Преглед");
    assert_eq!(head["open"]["id"], NUMBER);
    assert_eq!(head["open"]["folder"], second.folder().to_string_lossy().as_ref());
    assert_eq!(head["open"].get("handed"), None);
    assert_eq!(
        (&line["kind"], &line["knows"], &line["whole"]),
        (&"brought".into(), &true.into(), &true.into())
    );
    // The program draws the text of a terminal again: no line says that it does not know it.
    let text = second.place.terminal_text(5, &second.at("Преглед")).unwrap();
    assert!(!text.contains("друг компютър"), "{text}");
    second.clean();

    // The same file again has nothing new, and the way back brings no second one.
    assert_eq!(told(&second.compare(&file)), []);
}

#[test]
fn what_is_in_the_account_already_stays() {
    let first = first();
    let file = with(&first);
    // In another folder of the account, as a folder, and a whole other text.
    for folder in [false, true] {
        let mut second = second();
        let own = home(&second).join("projects/C--elsewhere").join(format!("{NUMBER}.jsonl"));
        if folder {
            fs::create_dir_all(&own).unwrap()
        } else {
            write(&own, "{\"longer\":1}\n")
        }
        let before = snapshot(&home(&second));
        let brought = take(&mut second, &file);
        assert_eq!((brought.records, brought.without), (0, vec!["Преглед".to_string()]));
        assert_eq!(snapshot(&home(&second)), before);
        // As without a record: the text is there to be read, and can be given.
        assert_eq!(number(&mut second, "Преглед"), None);
        let text = second.place.terminal_text(5, &second.at("Преглед")).unwrap();
        assert!(text.contains("друг компютър"), "{text}");
    }
}

#[test]
fn it_goes_under_the_account_that_he_chose_and_nowhere_when_that_waits() {
    let first = first();
    let file = with(&first);
    let there = account("Claude Code", "Служебен");
    let mine = Known { id: "claude-9".into(), account: account("Claude Code", "Личен") };
    let codex = known().into_iter().find(|k| k.id == "codex-work").unwrap();
    for chosen in [Some("claude-9".to_string()), None] {
        let mut second = second();
        let folder = second.place.data().join("profiles/claude-9");
        fs::create_dir_all(&folder).unwrap();
        let accounts = [(there.clone(), chosen.clone())];
        let taken = Taken {
            parcels: second.place.parcels(),
            known: vec![mine.clone(), codex.clone()],
            accounts: &accounts,
            homes: vec![("claude-9".into(), folder.clone())],
        };
        // The table of these tests knows only its own names.
        let parcel = second.place.parcels().check(&file, &mut go).unwrap();
        let mut here = second.here();
        (here.records, here.accounts) = (taken.homes.clone(), taken.known.clone());
        let all = taken.parcels.compare(&parcel, &here, &mut go).unwrap();
        let mut heard = Heard::default();
        let done = taken.parcels.bring(&parcel, &here, &all, &accounts, &mut heard, &mut go);
        let brought = done.unwrap();
        let number = heard.0[0].as_deref();
        let there = snapshot(&folder).into_keys().filter(|name| name.ends_with(".jsonl")).count();
        match chosen {
            Some(_) => assert_eq!((brought.records, number, there), (1, Some(NUMBER), 1)),
            None => assert_eq!((brought.without.len(), number, there), (1, None, 0)),
        }
        assert!(!home(&second).join("projects").join(folder.file_name().unwrap()).exists());
        second.table.projects.clear();
    }
}

/// Only the numbers of the sessions that the database would get.
#[derive(Default)]
struct Heard(Vec<Option<String>>);

impl desk_parcel::Rows for Heard {
    fn find(&mut self, _: &Path) -> Result<Option<(i64, Vec<i64>)>, String> {
        Ok(None)
    }
    fn write(&mut self, what: &desk_parcel::Write) -> Result<(i64, Vec<i64>), String> {
        let desk_parcel::Change::New(new) = &what.project else { panic!("a new one") };
        self.0 = new.sessions.iter().map(|s| s.conversation.clone()).collect();
        Ok((5, (40..40 + new.sessions.len() as i64).collect()))
    }
}

#[test]
fn a_session_that_is_here_gets_the_record_only_when_it_has_no_conversation() {
    let first = first();
    // It came once without the records. The texts are the same after that.
    let mut second = second();
    second.take(&saved(&first, vec![]), |_| {}).unwrap();
    assert_eq!(number(&mut second, "Преглед"), None);
    let file = with(&first);

    let differences = |desk: &Desk, homes: Homes| {
        let parcel = desk.place.parcels().check(&file, &mut go).unwrap();
        let mut here = desk.here();
        here.records = homes;
        let all = desk.place.parcels().compare(&parcel, &here, &mut go).unwrap();
        all.iter().map(|d| (d.name.clone(), d.since, d.take)).collect::<Vec<_>>()
    };
    assert_eq!(differences(&second, vec![]), []);
    let wanted = [("Преглед".to_string(), Since::NewerThere, Some(Take::There))];
    assert_eq!(differences(&second, homes(&second)), wanted);

    // It began a conversation of its own meanwhile: that one stays.
    let mut own = Desk { place: second.place, table: second.table };
    own.session("Преглед").conversation = Some(SECOND.into());
    assert_eq!(differences(&own, homes(&own)), []);
    own.place.terminal(5, &own.at("Преглед"), "и тук");
    let done = Taken::of(&own).take(&mut own, &file, of("Преглед", Take::There)).unwrap();
    assert_eq!((done.records, done.without), (0, vec!["Преглед".to_string()]));
    assert_eq!(number(&mut own, "Преглед").as_deref(), Some(SECOND));
    assert!(!at(&own, NUMBER).exists());

    own.session("Преглед").conversation = None;
    let done = take(&mut own, &file);
    assert_eq!((done.sessions, done.records, done.without.len()), (1, 1, 0));
    assert_eq!(number(&mut own, "Преглед").as_deref(), Some(NUMBER));
    assert_eq!(fs::read_to_string(at(&own, NUMBER)).unwrap(), SAID);
    assert_eq!(differences(&own, homes(&own)), []);
}

#[test]
fn on_the_same_computer_the_record_that_is_there_goes_on() {
    let mut desk = first();
    let file = with(&desk);
    // Beside the one that is here: the number is of the first one.
    write(&at(&desk, NUMBER), "{\"later\":1}\n");
    desk.place.terminal(1, "session-11", "след това");
    let done = Taken::of(&desk).take(&mut desk, &file, of("Преглед", Take::Both)).unwrap();
    assert_eq!((done.records, done.without), (0, vec!["Преглед".to_string()]));
    assert_eq!(number(&mut desk, "Преглед").as_deref(), Some(NUMBER));

    // He removed the project from the list: its number is good, and the record is the one of here.
    for removed in [false, true] {
        desk.table.projects.clear();
        let _ = fs::remove_dir_all(desk.folder());
        if removed {
            // Claude Code deletes an old record by itself.
            fs::remove_file(at(&desk, NUMBER)).unwrap();
        }
        desk.place.project = desk.table.next.0;
        let done = take(&mut desk, &file);
        assert_eq!((done.records, done.without.len()), (usize::from(removed), 0));
        // That this computer made the file is only what the file says: a record that was written is
        // one that came. The one that was here is his own.
        let (of_file, way) =
            if removed { (Some(false), "conversation") } else { (None, "terminal") };
        assert_eq!(came(&desk.place.data(), NUMBER), of_file);
        assert_eq!(desk.session("Преглед").way, way);
        assert_eq!(number(&mut desk, "Преглед").as_deref(), Some(NUMBER));
        let wanted = if removed { SAID } else { "{\"later\":1}\n" };
        assert_eq!(fs::read_to_string(at(&desk, NUMBER)).unwrap(), wanted);
    }
}

/// Fails at this step, or ends the program there.
struct Fails {
    at: &'static str,
    ends: bool,
}

impl Disk for Fails {
    fn room(&self, _: &Path) -> io::Result<Room> {
        Ok(Room { free: u64::MAX, most: None, volume: "C:\\".into() })
    }
    fn moves(&self, to: &Path) -> io::Result<()> {
        let is_it = to.to_string_lossy().ends_with(self.at);
        assert!(!(is_it && self.ends), "a sudden end");
        if is_it { Err(ErrorKind::PermissionDenied.into()) } else { Ok(()) }
    }
}

const JSONL: &str = "9e0f1a2b3c4d.jsonl";

#[test]
fn a_bringing_that_does_not_end_leaves_nothing_in_the_account() {
    let first = first();
    let file = with(&first);
    for refuses in [false, true] {
        let mut second = second();
        second.table.refuses = refuses;
        let before = second.all();
        let mut taken = Taken::of(&second);
        if !refuses {
            let disk = Fails { at: JSONL, ends: false };
            taken.parcels = taken.parcels.on(Box::new(disk));
        }
        let refused = taken.take(&mut second, &file, |_| {}).unwrap_err();
        match refuses {
            true => assert!(matches!(refused, Refused::Rows(_)), "{refused:?}"),
            false => assert!(matches!(refused, Refused::BrokeInside), "{refused:?}"),
        }
        assert_eq!(second.all(), before);
        second.clean();
    }
    // An account that was never used has no `projects`, and gets none.
    let mut second = Desk::second();
    fs::create_dir_all(home(&second)).unwrap();
    second.table.refuses = true;
    let before = second.all();
    Taken::of(&second).take(&mut second, &file, |_| {}).unwrap_err();
    assert_eq!(second.all(), before);
    second.table.refuses = false;
    assert_eq!(take(&mut second, &file).records, 1);
}

/// Its folder is gone, and he gives the project up: the account is as it was, and the same file can
/// still bring the conversation.
#[test]
fn a_bringing_that_is_given_up_leaves_no_record() {
    let first = first();
    let file = with(&first);
    let mut second = second();
    let before = snapshot(&home(&second));
    let mut taken = Taken::of(&second);
    taken.parcels = taken.parcels.on(Box::new(Fails { at: "данни", ends: true }));
    let cut = catch_unwind(AssertUnwindSafe(|| taken.take(&mut second, &file, |_| {})));
    assert!(cut.is_err() && at(&second, NUMBER).exists());
    fs::remove_dir_all(second.folder()).unwrap();
    let parcels = second.place.parcels();
    assert!(matches!(parcels.resume(&mut second.table), Err(Refused::NoFolder)));
    assert_eq!(came(&second.place.data(), NUMBER), Some(false));
    parcels.forget().unwrap();
    assert_eq!(snapshot(&home(&second)), before);
    assert_eq!(came(&second.place.data(), NUMBER), None);
    assert_eq!(parcels.resume(&mut second.table).unwrap(), Resumed::Nothing);
    second.clean();
    assert_eq!(take(&mut second, &file).records, 1);
}

/// Before the record has its place, and between that and the database.
#[test]
fn after_a_sudden_end_the_record_is_there_with_its_number() {
    let first = first();
    let file = with(&first);
    let data = "данни";
    for end in [JSONL, data] {
        let mut second = second();
        let mut taken = Taken::of(&second);
        taken.parcels = taken.parcels.on(Box::new(Fails { at: end, ends: true }));
        let cut = catch_unwind(AssertUnwindSafe(|| taken.take(&mut second, &file, |_| {})));
        assert!(cut.is_err(), "{end}");
        assert_eq!(at(&second, NUMBER).exists(), end == data);
        let mut table = second.table.clone();
        let Resumed::Finished(done) = second.place.parcels().resume(&mut table).unwrap() else {
            panic!("{end}: it was ready")
        };
        second.table = table;
        assert_eq!(done.records, 1, "{end}");
        assert_eq!(number(&mut second, "Преглед").as_deref(), Some(NUMBER));
        assert_eq!(fs::read_to_string(at(&second, NUMBER)).unwrap(), SAID);
        second.clean();
    }
}

/// What somebody could make on purpose.
#[test]
fn a_file_with_a_false_number_writes_nothing_into_the_account() {
    let first = first();
    let good = parts(&with(&first));
    for false_one in [r"..\\..\\settings", "C:/x", "", "0f8b3c1a-1d2e-4a5b-8c7d-9e0f1a2b3c4d.x"] {
        let mut all: BTreeMap<_, _> = good.clone();
        let about = String::from_utf8(all["parcel.json"].clone()).unwrap();
        all.insert("parcel.json".into(), about.replace(NUMBER, false_one).into());
        let file = first.place.stick().join("чужд.zip");
        sealed(&file, &all, 1);
        let mut second = second();
        let before = snapshot(&home(&second));
        let done = take(&mut second, &file);
        assert_eq!((done.records, done.without.len()), (0, 1), "{false_one}");
        assert_eq!(snapshot(&home(&second)), before);
        assert_eq!(number(&mut second, "Преглед"), None);
    }
    // Something else under this name is of a later version, and is told as such.
    let mut all = good;
    all.insert("records/друго.txt".into(), b"1".to_vec());
    let file = first.place.stick().join("по-нов.zip");
    sealed(&file, &all, 1);
    let parcel = second().place.parcels().check(&file, &mut go).unwrap();
    assert_eq!(
        (parcel.unknown.clone(), parcel.records()),
        (vec!["records/друго.txt".to_string()], 1)
    );
}
