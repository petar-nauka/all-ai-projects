//! The ready messages of the user, those that wait for the end of a turn and those that wait for
//! an hour, each in a small file of the data folder; the clock for that hour; and the notice when
//! one did not go. What a message is and when it may go is the matter of the page
//! (`src/lib/messages`): here is a list, whole or not at all. A file that does not open is never
//! written over; the user puts it aside himself. What went wrong is told by its kind, and the page
//! has the words. No text of a message goes into it.

use crate::picture::Outlet;
use crate::{Desk, corner};
use desk_core::error::DeskError;
use desk_core::profile::{Payment, Provider};
use desk_core::projects::Projects;
use desk_core::sessions::ToStart;
use desk_core::start::Conversation;
use desk_overview_bridge::{Notices, Pressed, Word as Picture};
use serde::Serialize;
use serde_json::Value;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tauri::{AppHandle, Manager, State};

const READY: &str = "messages";
const WAITING: &str = "messages-waiting";
const HOURS: &str = "messages-hours";
/// More than the page lets him write, with room for what surrounds it.
const LARGEST: usize = 8 * 1024 * 1024;

type List = Vec<Value>;
type Kept<T> = Result<T, Fault>;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Fault {
    /// It is no list.
    Damaged {
        file: String,
    },
    /// Windows said no, with its own words.
    Disk {
        file: String,
        words: String,
    },
    TooLong,
}

fn disk(file: &str) -> impl Fn(io::Error) -> Fault {
    move |e| Fault::Disk {
        file: file.into(),
        words: e.to_string(),
    }
}

/// Held while a file is written or moved: the page may ask again before the disk has answered.
static ALONE: Mutex<()> = Mutex::new(());

/// Whether the page can read all of it. What it does not know in one stays there.
fn fits(name: &str, list: &List) -> bool {
    list.iter().all(|one| {
        one["text"].is_string()
            && match name {
                READY => one["name"].is_string() && one["sends"].is_boolean(),
                HOURS => one["session"].is_i64() && one["at"].is_i64() && one["of"].is_object(),
                _ => one["session"].is_i64(),
            }
    })
}

/// `None`: there is no such file yet.
fn read(root: &Path, name: &str) -> Kept<Option<List>> {
    let file = format!("{name}.json");
    match fs::read(root.join(&file)) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(disk(&file)(e)),
        Ok(bytes) => serde_json::from_slice(&bytes)
            .ok()
            .filter(|list| fits(name, list))
            .map(Some)
            .ok_or(Fault::Damaged { file }),
    }
}

/// In one step: after a sudden end the file is the old one or the new one.
fn write(root: &Path, name: &str, list: &List) -> Kept<()> {
    let _alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
    // What does not open stays as it is.
    read(root, name)?;
    let file = format!("{name}.json");
    let bytes = serde_json::to_vec_pretty(list).map_err(|e| disk(&file)(e.into()))?;
    if bytes.len() > LARGEST {
        return Err(Fault::TooLong);
    }
    let next = root.join(format!("{name}.json.new"));
    let put = || {
        let mut out = File::create(&next)?;
        out.write_all(&bytes)?;
        out.sync_all()?;
        drop(out);
        fs::rename(&next, root.join(&file))
    };
    put().map_err(|e: io::Error| {
        // Ours, and only half of a file.
        let _ = fs::remove_file(&next);
        disk(&file)(e)
    })
}

/// Gives a file that does not open another name, beside the old one. One that opens by now is not
/// touched.
fn put_aside(root: &Path, name: &str) -> Kept<()> {
    let _alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
    match read(root, name) {
        Err(Fault::Damaged { .. }) => {}
        other => return other.map(|_| ()),
    }
    let free = (1..)
        .map(|n| root.join(format!("{name}.damaged-{n}.json")))
        .find(|to| fs::symlink_metadata(to).is_err_and(|e| e.kind() == io::ErrorKind::NotFound))
        .expect("there is always a next number");
    let file = format!("{name}.json");
    fs::rename(root.join(&file), free).map_err(disk(&file))
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Messages {
    /// `None` before he has changed anything: then the page has its first text.
    ready: Option<List>,
    waiting: List,
    hours: List,
    /// Why one of them does not open.
    broken: Option<Fault>,
}

fn all(root: &Path) -> Messages {
    let [ready, waiting, hours] = [READY, WAITING, HOURS].map(|name| read(root, name));
    let broken = [&ready, &waiting, &hours]
        .into_iter()
        .find_map(|one| one.as_ref().err());
    let broken = broken.cloned();
    Messages {
        ready: ready.unwrap_or_default(),
        waiting: waiting.unwrap_or_default().unwrap_or_default(),
        hours: hours.unwrap_or_default().unwrap_or_default(),
        broken,
    }
}

#[tauri::command(async)]
pub fn messages(desk: State<'_, Arc<Desk>>) -> Messages {
    all(&desk.launcher.store.root)
}

#[tauri::command(async)]
pub fn keep_messages(desk: State<'_, Arc<Desk>>, list: List) -> Kept<()> {
    write(&desk.launcher.store.root, READY, &list)
}

#[tauri::command(async)]
pub fn keep_waiting_messages(desk: State<'_, Arc<Desk>>, list: List) -> Kept<()> {
    write(&desk.launcher.store.root, WAITING, &list)
}

/// Only what does not open is moved.
#[tauri::command(async)]
pub fn put_messages_aside(desk: State<'_, Arc<Desk>>) -> Kept<Messages> {
    let root = &desk.launcher.store.root;
    put_aside(root, READY)?;
    put_aside(root, WAITING)?;
    put_aside(root, HOURS)?;
    Ok(all(root))
}

#[tauri::command(async)]
pub fn keep_hour_messages(desk: State<'_, Arc<Desk>>, list: List) -> Kept<()> {
    write(&desk.launcher.store.root, HOURS, &list)
}

/// The longest rest between two looks at the clock. A sleep of the computer is seen by it.
const BEAT: Duration = Duration::from_secs(5);

/// The clock of the page. The browser may slow the one of a page that is not seen down to once in a
/// minute, or stop it.
#[tauri::command]
pub async fn message_beat(ms: u64) {
    let rests = move || std::thread::sleep(BEAT.min(Duration::from_millis(ms)));
    let _ = tauri::async_runtime::spawn_blocking(rests).await;
}

/// To whom a message of this session goes: another one of these, and it does not go by itself.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Belongs {
    conversation: Option<String>,
    account: String,
    provider: Provider,
    payment: Payment,
}

fn belongs(projects: &Projects, session: i64) -> Result<Belongs, DeskError> {
    let ToStart {
        profile,
        conversation,
        ..
    } = projects.to_show(session)?;
    Ok(Belongs {
        conversation: match conversation {
            Conversation::Return(number) => Some(number),
            Conversation::Choose | Conversation::New => None,
        },
        account: profile.id,
        provider: profile.provider,
        payment: profile.payment,
    })
}

#[tauri::command(async)]
pub fn message_belongs(desk: State<'_, Arc<Desk>>, session: i64) -> Result<Belongs, String> {
    belongs(&*desk.projects()?, session).map_err(|e| e.to_string())
}

/// What did not go in this session, in words of the page, or nothing any more.
type Stays = (i64, Option<String>);

/// The way to the notices of Windows.
pub struct Bell(Mutex<Sender<Stays>>);

/// While the window is not before the eyes and the notices are not switched off. A press on one
/// brings the window, and over the session stands what it is about.
pub fn notify(app: &AppHandle, desk: &Arc<Desk>, outlet: Outlet) -> Bell {
    let wanted = Arc::new(AtomicBool::new(true));
    let switch = Arc::clone(&wanted);
    // The one switch, in „Общ преглед“.
    desk.picture.shown().watch("messages", move |word| {
        if let Picture::Picture(now) = word
            && let Some(notices) = now.notices
        {
            switch.store(notices.on, Ordering::Release);
        }
        true
    });
    let app = app.clone();
    let pressed: Pressed = Arc::new(move |_| {
        if let Some(window) = app.get_webview_window("main") {
            corner::show(&window);
        }
    });
    let (say, hears) = channel();
    let desk = Arc::clone(desk);
    std::thread::spawn(move || {
        let tells = || wanted.load(Ordering::Acquire) && !desk.picture.is_before_the_eyes();
        ring(outlet, &hears, tells, &pressed);
    });
    Bell(Mutex::new(say))
}

fn ring(
    mut notices: impl Notices,
    hears: &Receiver<Stays>,
    tells: impl Fn() -> bool,
    pressed: &Pressed,
) {
    for (session, words) in hears {
        match words {
            // That Windows takes no notices is said in „Общ преглед“.
            Some(words) if tells() => _ = notices.show(notice(session), &words, pressed.clone()),
            Some(_) => {}
            None => notices.take_back(notice(session)),
        }
    }
}

/// The overview has the number of the session for its notices, and the secrets the same below
/// zero. This is a third one, and none may take another back.
fn notice(session: i64) -> i64 {
    session + (1 << 40)
}

#[tauri::command(async)]
pub fn message_stays(bell: State<'_, Bell>, session: i64, words: Option<String>) {
    let say = bell.0.lock().unwrap_or_else(PoisonError::into_inner);
    let _ = say.send((session, words));
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ready(text: &str) -> Value {
        json!({ "name": "Докъде си", "text": text, "sends": true })
    }

    fn names(root: &Path) -> Vec<String> {
        let all = fs::read_dir(root).unwrap().flatten();
        let mut names: Vec<_> = all.map(|e| e.file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }

    #[test]
    fn before_the_first_change_there_is_nothing_and_no_file_is_made() {
        let root = tempfile::tempdir().unwrap();
        let nothing = Messages {
            ready: None,
            waiting: vec![],
            hours: vec![],
            broken: None,
        };
        assert_eq!(all(root.path()), nothing);
        assert!(names(root.path()).is_empty());
    }

    #[test]
    fn what_was_kept_is_there_at_the_next_start_also_an_empty_list() {
        let root = tempfile::tempdir().unwrap();
        let one = vec![
            json!({ "name": "Докъде си", "text": "Запиши\nго.", "sends": true, "session": 7, "later": 1 }),
        ];
        write(root.path(), READY, &one).unwrap();
        write(root.path(), WAITING, &one).unwrap();
        let kept = all(root.path());
        assert_eq!(
            (kept.ready, kept.waiting, kept.broken),
            (Some(one.clone()), one, None)
        );
        write(root.path(), READY, &vec![]).unwrap();
        assert_eq!(all(root.path()).ready, Some(vec![]));
        assert_eq!(
            names(root.path()),
            ["messages-waiting.json", "messages.json"]
        );
    }

    #[test]
    fn what_does_not_open_is_never_written_over_and_is_put_aside_by_a_press() {
        let root = tempfile::tempdir().unwrap();
        for (n, what) in [(1, "{ half"), (2, r#"[{"name":1}]"#)] {
            fs::write(root.path().join("messages.json"), what).unwrap();
            let kept = all(root.path());
            assert_eq!(kept.ready, None);
            assert_eq!(
                kept.broken,
                Some(Fault::Damaged {
                    file: "messages.json".into()
                })
            );
            assert!(write(root.path(), READY, &vec![]).is_err());
            assert_eq!(
                fs::read(root.path().join("messages.json")).unwrap(),
                what.as_bytes()
            );
            put_aside(root.path(), READY).unwrap();
            let aside = root.path().join(format!("messages.damaged-{n}.json"));
            assert_eq!(fs::read(aside).unwrap(), what.as_bytes());
            assert_eq!(all(root.path()).broken, None);
        }
    }

    #[test]
    fn one_that_opens_is_not_put_aside() {
        let root = tempfile::tempdir().unwrap();
        write(root.path(), READY, &vec![ready("one")]).unwrap();
        put_aside(root.path(), READY).unwrap();
        put_aside(root.path(), WAITING).unwrap();
        assert_eq!(names(root.path()), ["messages.json"]);
    }

    #[test]
    fn a_write_that_fails_leaves_the_old_file_and_nothing_beside_it() {
        let root = tempfile::tempdir().unwrap();
        write(root.path(), READY, &vec![ready("old")]).unwrap();
        // A folder with the name of the next file: it can not be made.
        fs::create_dir(root.path().join("messages.json.new")).unwrap();
        let why = write(root.path(), READY, &vec![json!("a-text-of-his")]).unwrap_err();
        assert!(matches!(&why, Fault::Disk { file, .. } if file == "messages.json"));
        assert!(!format!("{why:?}").contains("a-text-of-his"));
        assert_eq!(all(root.path()).ready, Some(vec![ready("old")]));
    }

    #[test]
    fn the_page_reads_the_kind_of_a_fault() {
        let told = |fault| serde_json::to_value(fault).unwrap();
        let file = || "messages.json".to_owned();
        let damaged = json!({ "kind": "damaged", "file": "messages.json" });
        assert_eq!(told(Fault::Damaged { file: file() }), damaged);
        let disk = json!({ "kind": "disk", "file": "messages.json", "words": "no" });
        assert_eq!(
            told(Fault::Disk {
                file: file(),
                words: "no".into()
            }),
            disk
        );
        assert_eq!(told(Fault::TooLong), json!({ "kind": "tooLong" }));
    }

    #[test]
    fn what_is_too_large_is_not_written() {
        let root = tempfile::tempdir().unwrap();
        let large = vec![json!("x".repeat(LARGEST))];
        assert_eq!(write(root.path(), READY, &large), Err(Fault::TooLong));
        assert!(names(root.path()).is_empty());
    }

    #[test]
    fn a_message_belongs_to_a_conversation_an_account_and_a_way_of_paying() {
        use desk_core::{profile::four_logins, programs::find, start::Way, store::Store};
        const ID: &str = "0199f3a2-7c11-7d02-9b1e-5a3c2f7e8d10";
        let all = tempfile::tempdir().unwrap();
        let [root, programs, project] =
            ["данни", "програми", "Моят проект"].map(|n| all.path().join(n));
        for folder in [&root, &programs, &project] {
            fs::create_dir(folder).unwrap();
        }
        fs::write(programs.join("claude.exe"), "never run").unwrap();
        Store { root: root.clone() }
            .prepare(&four_logins())
            .unwrap();
        let mut projects = Projects::open(&root).unwrap();
        let id = projects.add(&project).unwrap();
        let client = projects.profile("claude-work").unwrap().client;
        let program = find(client, programs.as_os_str()).unwrap();
        let added = projects.add_session(id, "claude-work", Way::Conversation, &program);
        let session = added.unwrap().chosen.unwrap();
        let told = |projects: &Projects| {
            serde_json::to_value(belongs(projects, session).unwrap()).unwrap()
        };
        let of = |number: Option<&str>| json!({ "conversation": number, "account": "claude-work", "provider": "anthropic", "payment": "subscription" });
        assert_eq!(told(&projects), of(None));
        projects.keep_conversation(session, ID).unwrap();
        assert_eq!(told(&projects), of(Some(ID)));
        projects.forget_conversation(session).unwrap();
        assert_eq!(told(&projects), of(None));
        assert!(belongs(&projects, session + 1).is_err());
    }

    /// Writes down what Windows would have been given.
    #[derive(Clone, Default)]
    struct Told(Arc<Mutex<Vec<String>>>);

    impl Notices for Told {
        fn show(&mut self, session: i64, text: &str, _: Pressed) -> Result<(), String> {
            self.0.lock().unwrap().push(format!("{session} {text}"));
            Ok(())
        }

        fn take_back(&mut self, session: i64) {
            self.0.lock().unwrap().push(format!("{session} back"));
        }

        fn clear(&mut self) {}
    }

    #[test]
    fn a_notice_comes_only_when_it_is_wanted_and_goes_with_the_message() {
        let told = |wanted: bool| {
            let (say, hears) = channel();
            say.send((7, Some("Проект\nСесия: не тръгна".into())))
                .unwrap();
            say.send((7, None)).unwrap();
            drop(say);
            let told = Told::default();
            let pressed: Pressed = Arc::new(|_| ());
            ring(told.clone(), &hears, || wanted, &pressed);
            told.0.lock().unwrap().clone()
        };
        let number = notice(7);
        let back = format!("{number} back");
        assert_eq!(
            told(true),
            [format!("{number} Проект\nСесия: не тръгна"), back.clone()]
        );
        assert_eq!(told(false), [back]);
    }
}
