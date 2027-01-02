//! Whether there is a newer version, when the user has let the program ask. One question to GitHub in
//! a day at most, and none before the answer „Да“. Nothing is downloaded, started or replaced: the
//! page of the version is opened in the browser of the user, by their press.
//!
//! With the same answer and at the same hours npm is asked which version of OpenCode is the newest. Who
//! said „Да“ when the question named GitHub alone is asked once more, and until then npm hears nothing.
//!
//! The answer, the hours and what was found are in one small file of the data folder. It says nothing
//! that could not be asked again, so one that does not open is the same as none.

use crate::Desk;
use crate::files::{LINKS, open_link};
use desk_core::programs::now_ms;
use desk_newer::{
    End, News, Patience, Release, Repository, Server, Version, ask, ask_opencode, due, end_of,
};
use desk_opencode_talk::CHECKED_VERSION;
use serde::{Deserialize, Serialize};
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;
use tauri::{AppHandle, Manager, State};

/// `account/name` at GitHub: the one place where it stands. With `None` nothing of this is seen and
/// nobody is asked. After the publication neither should be renamed: a name that is free again can be
/// taken by anybody, who would then speak to every older version. The account was renamed on
/// 2 January 2027: 0.6.1 still asks the old name, and GitHub leads it to this one.
const REPOSITORY: Option<&str> = Some("petar-teodosiev/all-ai-projects");
/// On data of its own, as in every trial, only a server on this computer is asked: this is its port.
/// Without it nobody is.
pub const PORT_VARIABLE: &str = "PROJECT_DESK_NEWER_PORT";
const OF_A_TRIAL: &str = "trial/some-program";

const FILE: &str = "newer-version.json";
/// The next file until it is whole.
const NEXT: &str = "newer-version.json.new";
/// How long the user waits for an answer to their press.
const ALL: Duration = Duration::from_secs(30);

/// Who is asked, and about what.
pub struct Place {
    server: Server,
    /// Who knows the versions of OpenCode.
    npm: Server,
    repository: Repository,
    pace: Pace,
}

#[derive(Clone, Copy)]
struct Pace {
    /// From the start of the program to the first look at the clock.
    first: Duration,
    /// Between two looks at it.
    look: Duration,
}

impl Place {
    pub fn of(trial: bool, port: Option<&OsStr>) -> Option<Self> {
        Self::with(REPOSITORY, trial, port)
    }

    fn with(real: Option<&str>, trial: bool, port: Option<&OsStr>) -> Option<Self> {
        if trial {
            let port = port?.to_str()?.parse().ok().filter(|port| *port != 0)?;
            let short = Duration::from_millis(300);
            return Some(Self {
                server: Server::Here(port),
                npm: Server::Here(port),
                repository: Repository::new(OF_A_TRIAL)?,
                pace: Pace {
                    first: short,
                    look: short,
                },
            });
        }
        Some(Self {
            server: Server::GitHub,
            npm: Server::Npm,
            repository: Repository::new(real?)?,
            pace: Pace {
                first: Duration::from_secs(60),
                look: Duration::from_secs(10 * 60),
            },
        })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Kept {
    /// Nothing until the user has answered: for the network that is the same as no.
    lets: Option<bool>,
    /// Whether npm may be asked too. Nothing with a „Да“ from before the question named it.
    npm: Option<bool>,
    /// The newest version of OpenCode, as npm said it last.
    opencode: Option<Version>,
    /// When it was asked last, whoever asked, and how that ended.
    asked: Option<i64>,
    end: Option<End>,
    /// When there was an answer last.
    told: Option<i64>,
    found: Option<Release>,
    /// The version whose notice the user has put away.
    hidden: Option<Version>,
}

#[derive(Default)]
struct Now {
    kept: Kept,
    /// A request is on its way.
    busy: bool,
    /// Another one after each answer of the user: what began before it does not count after it.
    turn: u64,
}

struct Inner {
    place: Place,
    own: Version,
    file: PathBuf,
    now: Mutex<Now>,
    /// Rings when a request has ended and when the user has answered.
    bell: Condvar,
    /// Tells the page.
    tell: OnceLock<Box<dyn Fn() + Send + Sync>>,
    /// How many threads were begun. Each request has one, and there is no other way to the network.
    threads: AtomicUsize,
}

/// Nothing inside when there is nobody to ask.
#[derive(Clone)]
pub struct Newer(Option<Arc<Inner>>);

/// What the page gets.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stands {
    lets: Option<bool>,
    npm: Option<bool>,
    /// A version of OpenCode that is newer than the one that was tried.
    opencode: Option<Version>,
    own: Version,
    newer: Option<Found>,
    end: Option<End>,
    told: Option<i64>,
}

#[derive(Debug, PartialEq, Serialize)]
struct Found {
    version: Version,
    news: News,
    hidden: bool,
}

/// The page has the words for them.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Fault {
    NotKept,
    NotOpened,
    /// There is nobody to ask, so the page has no such button.
    Nobody,
}

impl Newer {
    /// Begins to ask by the clock only when the user has let it.
    pub fn open(root: &Path, place: Option<Place>) -> Self {
        let own = Version::new(env!("CARGO_PKG_VERSION"));
        let Some((place, own)) = place.zip(own) else {
            return Self(None);
        };
        let file = root.join(FILE);
        let kept: Kept = fs::read(&file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let lets = kept.lets == Some(true);
        let first = place.pace.first;
        let inner = Arc::new(Inner {
            place,
            own,
            file,
            now: Mutex::new(Now {
                kept,
                ..Now::default()
            }),
            bell: Condvar::new(),
            tell: OnceLock::new(),
            threads: AtomicUsize::new(0),
        });
        if lets {
            inner.watch(0, first);
        }
        Self(Some(inner))
    }

    pub fn ring(&self, tell: impl Fn() + Send + Sync + 'static) {
        if let Some(inner) = &self.0 {
            let _ = inner.tell.set(Box::new(tell));
        }
    }

    fn stands(&self) -> Option<Stands> {
        self.0.as_ref().map(|inner| inner.stands())
    }

    fn known(&self) -> Result<&Arc<Inner>, Fault> {
        self.0.as_ref().ok_or(Fault::Nobody)
    }
}

impl Inner {
    fn now(&self) -> MutexGuard<'_, Now> {
        self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn stands(&self) -> Stands {
        let kept = self.now().kept.clone();
        // After the user has put the newer version in place, it is no longer newer.
        let found = kept.found.filter(|found| found.version > self.own);
        Stands {
            lets: kept.lets,
            npm: kept.npm,
            opencode: kept
                .opencode
                .filter(|one| Some(*one) > Version::new(CHECKED_VERSION)),
            own: self.own,
            newer: found.map(|found| Found {
                hidden: kept.hidden == Some(found.version),
                version: found.version,
                news: found.news,
            }),
            end: kept.end,
            told: kept.told,
        }
    }

    /// The one way to begin a thread here.
    fn thread(self: &Arc<Self>, work: impl FnOnce(&Arc<Self>) + Send + 'static) {
        self.threads.fetch_add(1, Ordering::Relaxed);
        let me = Arc::clone(self);
        std::thread::spawn(move || work(&me));
    }

    /// Looks at the clock until the user says something else.
    fn watch(self: &Arc<Self>, turn: u64, first: Duration) {
        self.thread(move |me| {
            let mut pause = first;
            loop {
                let same = |now: &mut Now| now.turn == turn;
                let (now, _) = me
                    .bell
                    .wait_timeout_while(me.now(), pause, same)
                    .unwrap_or_else(PoisonError::into_inner);
                if now.turn != turn {
                    return;
                }
                pause = me.place.pace.look;
                let ready = due(now_ms() as i64, now.kept.asked, now.kept.end);
                // Asked anew under the same lock: between the two the user may have said no.
                if ready && !now.busy {
                    me.begin(now, false);
                }
            }
        });
    }

    /// One request, in a thread of its own: neither the window nor the closing waits for it. The hour is
    /// kept before it, so that a program that is started again and again does not ask each time; when
    /// the hour cannot be kept, only a press of the user asks.
    fn begin(self: &Arc<Self>, mut now: MutexGuard<'_, Now>, pressed: bool) {
        let next = Kept {
            asked: Some(now_ms() as i64),
            end: None,
            ..now.kept.clone()
        };
        if self.write(&next).is_err() && !pressed {
            return;
        }
        now.kept = next;
        now.busy = true;
        let turn = now.turn;
        drop(now);
        self.thread(move |me| {
            let place = &me.place;
            let (end, found) = end_of(&ask(place.server, &place.repository, Patience::default()));
            me.heard(turn, end, found);
            me.ask_npm(turn);
        });
    }

    /// After the answer about our own version, so that nobody waits for it. What goes wrong is not told:
    /// it is asked again with the next one.
    fn ask_npm(&self, turn: u64) {
        let may = |now: &Now| {
            now.turn == turn && now.kept.lets == Some(true) && now.kept.npm == Some(true)
        };
        if !may(&self.now()) {
            return;
        }
        let Some(newest) = ask_opencode(self.place.npm, Patience::default()) else {
            return;
        };
        let mut now = self.now();
        // Between the two the user may have said no.
        if !may(&now) {
            return;
        }
        now.kept.opencode = Some(newest);
        let _ = self.write(&now.kept);
        drop(now);
        if let Some(tell) = self.tell.get() {
            tell();
        }
    }

    /// For who let GitHub be asked before npm was named, and for the tick in „Диагностика“. A „Да“ asks at
    /// once; nothing changes for the question about our own version.
    fn choose_npm(self: &Arc<Self>, lets: bool) -> Result<(), Fault> {
        let mut now = self.now();
        let next = Kept {
            npm: Some(lets),
            opencode: now.kept.opencode.filter(|_| lets),
            ..now.kept.clone()
        };
        self.write(&next).map_err(|_| Fault::NotKept)?;
        now.kept = next;
        let turn = now.turn;
        drop(now);
        if lets {
            self.thread(move |me| me.ask_npm(turn));
        }
        Ok(())
    }

    fn heard(&self, turn: u64, end: End, found: Option<Release>) {
        let mut now = self.now();
        now.busy = false;
        if now.turn == turn {
            now.kept.end = Some(end);
            if let Some(found) = found {
                now.kept.told = Some(now_ms() as i64);
                now.kept.found = Some(found);
            }
            // What is not kept is asked again another day.
            let _ = self.write(&now.kept);
        }
        drop(now);
        self.bell.notify_all();
        if let Some(tell) = self.tell.get() {
            tell();
        }
    }

    fn choose(self: &Arc<Self>, lets: bool) -> Result<(), Fault> {
        let mut now = self.now();
        let next = Kept {
            lets: Some(lets),
            // The question names both.
            npm: lets.then_some(true),
            // Of a „Не“ nothing is left but the „Не“.
            ..if lets {
                now.kept.clone()
            } else {
                Kept::default()
            }
        };
        self.write(&next).map_err(|_| Fault::NotKept)?;
        now.kept = next;
        now.turn += 1;
        let turn = now.turn;
        drop(now);
        self.bell.notify_all();
        if lets {
            self.watch(turn, Duration::ZERO);
        }
        Ok(())
    }

    /// A press is one request, whatever the user has let. When one is on its way already, its answer is
    /// waited for.
    fn check(self: &Arc<Self>) {
        let now = self.now();
        if now.busy {
            drop(now);
        } else {
            self.begin(now, true);
        }
        let waited = self
            .bell
            .wait_timeout_while(self.now(), ALL, |now| now.busy);
        let (mut now, late) = waited.unwrap_or_else(PoisonError::into_inner);
        if late.timed_out() {
            // Its answer may still come; until then this is how it stands.
            now.kept.end = Some(End::NoNetwork);
        }
    }

    fn hide(&self) -> Result<(), Fault> {
        let mut now = self.now();
        let next = Kept {
            hidden: now.kept.found.as_ref().map(|found| found.version),
            ..now.kept.clone()
        };
        self.write(&next).map_err(|_| Fault::NotKept)?;
        now.kept = next;
        Ok(())
    }

    /// In one step: after a sudden end the file is the old one or the new one. The caller holds the
    /// lock, so nobody else writes.
    fn write(&self, kept: &Kept) -> io::Result<()> {
        let next = self.file.with_file_name(NEXT);
        let put = || {
            let mut out = File::create(&next)?;
            out.write_all(&serde_json::to_vec_pretty(kept)?)?;
            out.sync_all()?;
            drop(out);
            fs::rename(&next, &self.file)
        };
        put().inspect_err(|_| {
            // Ours, and only half of a file.
            let _ = fs::remove_file(&next);
        })
    }
}

/// The page asks for `newer_stands` when it hears this.
pub fn tell(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.eval("window.dispatchEvent(new Event('desk-newer'))");
    }
}

/// Nothing when there is nobody to ask: then the page shows nothing of it.
#[tauri::command(async)]
pub fn newer_stands(newer: State<'_, Newer>) -> Option<Stands> {
    newer.stands()
}

#[tauri::command(async)]
pub fn newer_choose(newer: State<'_, Newer>, lets: bool) -> Result<Stands, Fault> {
    let inner = newer.known()?;
    inner.choose(lets)?;
    Ok(inner.stands())
}

#[tauri::command(async)]
pub fn newer_choose_npm(newer: State<'_, Newer>, lets: bool) -> Result<Stands, Fault> {
    let inner = newer.known()?;
    inner.choose_npm(lets)?;
    Ok(inner.stands())
}

#[tauri::command(async)]
pub fn newer_check(newer: State<'_, Newer>) -> Result<Stands, Fault> {
    let inner = newer.known()?;
    inner.check();
    Ok(inner.stands())
}

#[tauri::command(async)]
pub fn newer_hide(newer: State<'_, Newer>) -> Result<Stands, Fault> {
    let inner = newer.known()?;
    inner.hide()?;
    Ok(inner.stands())
}

/// The page of the latest version. The address is ours: neither the page nor an answer can give one.
#[tauri::command(async)]
pub fn newer_open(newer: State<'_, Newer>, desk: State<'_, Arc<Desk>>) -> Result<(), Fault> {
    let address = newer.known()?.place.repository.page();
    let links = desk.trial.then(|| desk.launcher.store.root.join(LINKS));
    open_link(&address, links.as_deref()).map_err(|_| Fault::NotOpened)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::net::TcpListener;
    use std::time::Instant;

    /// A server of ours that counts who comes, and says what stands in `says`.
    struct Here {
        port: u16,
        came: Arc<AtomicUsize>,
        /// Those who asked for the versions of OpenCode: they are not counted in `came`.
        of_npm: Arc<AtomicUsize>,
        says: Arc<Mutex<Vec<u8>>>,
    }

    impl Here {
        fn new(body: &str) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            let (came, says) = (Arc::<AtomicUsize>::default(), Arc::default());
            let of_npm = Arc::<AtomicUsize>::default();
            let here = Self {
                port,
                came: Arc::clone(&came),
                of_npm: Arc::clone(&of_npm),
                says: Arc::clone(&says),
            };
            here.say(body);
            std::thread::spawn(move || {
                for one in listener.incoming() {
                    let mut one = one.unwrap();
                    let mut asked = [0; 4096];
                    let count = one.read(&mut asked).unwrap_or(0);
                    if asked[..count].starts_with(b"GET /-/package/") {
                        of_npm.fetch_add(1, Ordering::SeqCst);
                        let _ = one.write_all(NPM.as_bytes());
                        continue;
                    }
                    came.fetch_add(1, Ordering::SeqCst);
                    let answer = says.lock().unwrap().clone();
                    let _ = one.write_all(&answer);
                }
            });
            here
        }

        fn say(&self, body: &str) {
            let head = format!(
                "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            *self.says.lock().unwrap() = head.into_bytes();
        }

        fn place(&self) -> Option<Place> {
            let port = self.port.to_string();
            let mut place = Place::with(None, true, Some(OsStr::new(&port)))?;
            place.pace = Pace {
                first: Duration::ZERO,
                look: Duration::from_millis(20),
            };
            Some(place)
        }

        fn of_npm(&self) -> usize {
            self.of_npm.load(Ordering::SeqCst)
        }

        fn came(&self) -> usize {
            self.came.load(Ordering::SeqCst)
        }
    }

    const NPM: &str = "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 20\r\n\r\n{\"latest\":\"99.1.0\"} ";
    const NEWER: &str =
        r#"{"tag_name":"v99.0.1","body":"<!-- program:bg -->По-бързо.<!-- /program:bg -->"}"#;

    fn threads(newer: &Newer) -> usize {
        let inner = newer.0.as_ref();
        inner.map_or(0, |inner| inner.threads.load(Ordering::Relaxed))
    }

    fn until(what: impl Fn() -> bool) {
        let at = Instant::now();
        while !what() {
            assert!(at.elapsed() < Duration::from_secs(20), "waited too long");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Long enough for many looks at the clock.
    fn a_while() {
        std::thread::sleep(Duration::from_millis(400));
    }

    fn found(newer: &Newer) -> Option<String> {
        let found = newer.stands().unwrap().newer?;
        Some(found.version.to_string())
    }

    #[test]
    fn the_constant_is_a_name_that_can_be_asked_for() {
        assert!(REPOSITORY.is_some_and(|name| Repository::new(name).is_some()));
    }

    #[test]
    fn with_no_repository_no_thread_is_begun_and_no_socket_is_opened() {
        let here = Here::new(NEWER);
        let port = here.port.to_string();
        let root = tempfile::tempdir().unwrap();
        // Also when an earlier program was let, and when the variable of a trial is there.
        fs::write(root.path().join(FILE), r#"{"lets":true}"#).unwrap();
        let newer = Newer::open(
            root.path(),
            Place::with(None, false, Some(OsStr::new(&port))),
        );
        assert!(newer.0.is_none(), "there is nothing that could ask");
        assert_eq!(newer.stands(), None);
        assert_eq!(newer.known().err(), Some(Fault::Nobody));
        a_while();
        assert_eq!((threads(&newer), here.came()), (0, 0));
    }

    #[test]
    fn a_trial_never_reaches_github() {
        let real = Some("some-account/some-program");
        for port in [
            None,
            Some(""),
            Some("0"),
            Some("https://api.github.com"),
            Some("70000"),
        ] {
            assert!(
                Place::with(real, true, port.map(OsStr::new)).is_none(),
                "{port:?}"
            );
        }
        let place = Place::with(real, true, Some(OsStr::new("4321"))).unwrap();
        assert_eq!(place.server, Server::Here(4321));
        // And the variable alone changes nothing for the user.
        let place = Place::with(real, false, Some(OsStr::new("4321"))).unwrap();
        assert_eq!(place.server, Server::GitHub);
        assert_eq!(
            place.repository.page(),
            "https://github.com/some-account/some-program/releases/latest"
        );
    }

    #[test]
    fn no_answer_and_no_are_the_same_for_the_network() {
        let here = Here::new(NEWER);
        for (kept, lets) in [
            (None, None),
            (Some(r#"{"lets":false}"#), Some(false)),
            (Some(r#"{"lets":null}"#), None),
            (Some(r#"{"lets":tr"#), None),
            (Some(r#"{"lets":"true"}"#), None),
        ] {
            let root = tempfile::tempdir().unwrap();
            if let Some(kept) = kept {
                fs::write(root.path().join(FILE), kept).unwrap();
            }
            let newer = Newer::open(root.path(), here.place());
            assert_eq!(newer.stands().unwrap().lets, lets, "{kept:?}");
            a_while();
            assert_eq!((threads(&newer), here.came()), (0, 0), "{kept:?}");
        }
        // The same with „Да“, so that the silence above says something.
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join(FILE), r#"{"lets":true}"#).unwrap();
        let newer = Newer::open(root.path(), here.place());
        until(|| found(&newer).is_some());
        assert_eq!(here.came(), 1);
    }

    #[test]
    fn after_yes_it_is_asked_once_and_not_again_after_new_starts() {
        let here = Here::new(NEWER);
        let root = tempfile::tempdir().unwrap();
        let newer = Newer::open(root.path(), here.place());
        let rang = Arc::new(AtomicUsize::new(0));
        let bell = Arc::clone(&rang);
        newer.ring(move || _ = bell.fetch_add(1, Ordering::SeqCst));
        newer.known().unwrap().choose(true).unwrap();
        until(|| rang.load(Ordering::SeqCst) >= 1);
        assert_eq!(found(&newer).as_deref(), Some("99.0.1"));
        let stands = newer.stands().unwrap();
        assert_eq!(stands.end, Some(End::Told));
        assert!(stands.told.is_some());
        for _ in 0..10 {
            let again = Newer::open(root.path(), here.place());
            assert_eq!(found(&again).as_deref(), Some("99.0.1"), "it is remembered");
        }
        a_while();
        assert_eq!(here.came(), 1);
    }

    #[test]
    fn no_after_yes_forgets_all_and_stops_the_clock() {
        let here = Here::new(NEWER);
        let root = tempfile::tempdir().unwrap();
        let newer = Newer::open(root.path(), here.place());
        let inner = newer.known().unwrap();
        inner.choose(true).unwrap();
        until(|| found(&newer).is_some());
        inner.choose(false).unwrap();
        let only_no = Kept {
            lets: Some(false),
            ..Kept::default()
        };
        assert_eq!(inner.now().kept, only_no);
        let kept = fs::read(root.path().join(FILE)).unwrap();
        assert_eq!(serde_json::from_slice::<Kept>(&kept).unwrap(), only_no);
        // The clock would ask now, for no hour is kept any more.
        a_while();
        assert_eq!(here.came(), 1);
    }

    fn opencode(newer: &Newer) -> Option<String> {
        Some(newer.stands().unwrap().opencode?.to_string())
    }

    #[test]
    fn with_yes_npm_is_asked_as_often_as_github() {
        let here = Here::new(NEWER);
        let root = tempfile::tempdir().unwrap();
        let newer = Newer::open(root.path(), here.place());
        a_while();
        assert_eq!(here.of_npm(), 0, "before the answer nobody is asked");
        let inner = newer.known().unwrap();
        inner.choose(true).unwrap();
        until(|| opencode(&newer).as_deref() == Some("99.1.0"));
        a_while();
        assert_eq!((here.came(), here.of_npm()), (1, 1));
        inner.choose(false).unwrap();
        assert_eq!(
            (newer.stands().unwrap().npm, opencode(&newer)),
            (None, None)
        );
        // A press after „Не“ is for our own version alone.
        inner.check();
        a_while();
        assert_eq!((here.came(), here.of_npm()), (2, 1));
    }

    #[test]
    fn a_yes_from_before_npm_was_named_does_not_hold_for_it() {
        let here = Here::new(NEWER);
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join(FILE), r#"{"lets":true}"#).unwrap();
        let newer = Newer::open(root.path(), here.place());
        until(|| found(&newer).is_some());
        let inner = newer.known().unwrap();
        inner.check();
        a_while();
        assert_eq!((here.of_npm(), newer.stands().unwrap().npm), (0, None));
        inner.choose_npm(false).unwrap();
        a_while();
        assert_eq!(
            (here.of_npm(), newer.stands().unwrap().lets),
            (0, Some(true))
        );
        inner.choose_npm(true).unwrap();
        until(|| opencode(&newer).is_some());
        assert_eq!(here.of_npm(), 1);
        inner.choose_npm(false).unwrap();
        assert_eq!(opencode(&newer), None);
        // It is kept.
        let again = Newer::open(root.path(), here.place());
        assert_eq!(again.stands().unwrap().npm, Some(false));
    }

    #[test]
    fn an_answer_that_comes_after_no_is_dropped() {
        let here = Here::new(NEWER);
        let root = tempfile::tempdir().unwrap();
        let newer = Newer::open(root.path(), here.place());
        let inner = newer.known().unwrap();
        let turn = inner.now().turn;
        inner.choose(false).unwrap();
        let release = desk_newer::read(NEWER.as_bytes());
        inner.heard(turn, End::Told, release);
        assert_eq!(found(&newer), None);
        assert_eq!(newer.stands().unwrap().end, None);
    }

    #[test]
    fn a_press_asks_once_also_after_no() {
        let here = Here::new(r#"{"tag_name":"v0.0.1"}"#);
        let root = tempfile::tempdir().unwrap();
        let newer = Newer::open(root.path(), here.place());
        let inner = newer.known().unwrap();
        inner.choose(false).unwrap();
        inner.check();
        let stands = newer.stands().unwrap();
        assert_eq!(
            (stands.end, stands.newer),
            (Some(End::Told), None),
            "an older one is no news"
        );
        here.say("<html>");
        inner.check();
        let stands = newer.stands().unwrap();
        assert_eq!(stands.end, Some(End::Strange));
        assert!(
            stands.told.is_some(),
            "the hour of the last good answer stays"
        );
        a_while();
        assert_eq!(
            (here.came(), threads(&newer)),
            (2, 2),
            "and nothing goes on by itself"
        );
    }

    #[test]
    fn a_notice_is_put_away_until_a_newer_version() {
        let here = Here::new(NEWER);
        let root = tempfile::tempdir().unwrap();
        let newer = Newer::open(root.path(), here.place());
        let inner = newer.known().unwrap();
        let hidden = || newer.stands().unwrap().newer.unwrap().hidden;
        inner.check();
        assert!(!hidden());
        inner.hide().unwrap();
        inner.check();
        assert!(hidden());
        here.say(r#"{"tag_name":"v99.0.2"}"#);
        inner.check();
        assert!(!hidden());
    }

    #[test]
    fn a_version_that_the_user_has_put_in_place_is_not_newer() {
        let here = Here::new(NEWER);
        let root = tempfile::tempdir().unwrap();
        let own = env!("CARGO_PKG_VERSION");
        let kept = format!(r#"{{"found":{{"version":"{own}","news":{{"bg":null,"en":null}}}}}}"#);
        fs::write(root.path().join(FILE), kept).unwrap();
        assert_eq!(found(&Newer::open(root.path(), here.place())), None);
    }

    #[test]
    fn when_the_answer_cannot_be_kept_it_is_told_and_nobody_is_asked() {
        let here = Here::new(NEWER);
        let root = tempfile::tempdir().unwrap();
        // Windows does not put a file in the place of a folder.
        fs::create_dir(root.path().join(FILE)).unwrap();
        let newer = Newer::open(root.path(), here.place());
        assert_eq!(newer.known().unwrap().choose(true), Err(Fault::NotKept));
        assert_eq!(newer.stands().unwrap().lets, None);
        assert!(!root.path().join(NEXT).exists());
        a_while();
        assert_eq!((threads(&newer), here.came()), (0, 0));
    }
}
