//! The name under which the notices stand: our own, when our shortcut was in the Start menu before
//! this start, and else that of Windows PowerShell.

use desk_core::error::DeskError;
use desk_overview_bridge::{Notices, Pressed, WindowsNotices};
use desk_shortcut::{Found, Kept, Shortcut, ShortcutError};
use desk_words::text;
use std::ffi::OsString;
use std::mem::take;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::sync::{Arc, OnceLock};
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::UI::Shell::{FOLDERID_Programs, SHGetKnownFolderPath};

pub const POWERSHELL: &str = "Windows PowerShell";

/// The names that the program had before. A shortcut of ours under one of them is taken away: two
/// with the same name for Windows would stand in the Start menu, and which one names a notice is
/// not known.
const EARLIER: [&str; 1] = ["Project Desk"];

/// What came of the shortcut at this start; empty until it is known.
pub type Outcome = Arc<OnceLock<Result<Kept, ShortcutError>>>;

/// Our own name and that of PowerShell.
pub struct Named<N = WindowsNotices> {
    own: N,
    other: N,
    shortcut: Outcome,
    /// What an earlier run has left under our name is still to be cleared.
    to_clear: bool,
}

impl Named {
    /// `known_as` is the name for Windows in the shortcut that [`keep`] looks after.
    pub fn new(known_as: &str, shortcut: Outcome) -> Self {
        Self::of(
            WindowsNotices::of(known_as),
            WindowsNotices::as_powershell(),
            shortcut,
        )
    }
}

impl<N: Notices> Named<N> {
    fn of(own: N, other: N, shortcut: Outcome) -> Self {
        Self {
            own,
            other,
            shortcut,
            to_clear: false,
        }
    }

    /// Asked each time: the first notice can come before the shortcut was looked at. Without the
    /// shortcut, as in a trial, nothing under our name is touched: it may be of the real window.
    fn own(&mut self) -> Option<&mut N> {
        if !is_ours(&self.shortcut) {
            return None;
        }
        if take(&mut self.to_clear) {
            self.own.clear();
        }
        Some(&mut self.own)
    }
}

impl<N: Notices> Notices for Named<N> {
    fn show(&mut self, session: i64, text: &str, pressed: Pressed) -> Result<(), String> {
        // It may stand under that name from before.
        self.other.take_back(session);
        let heard = Arc::clone(&pressed);
        if self
            .own()
            .is_some_and(|own| own.show(session, text, heard).is_ok())
        {
            return Ok(());
        }
        self.other.show(session, text, pressed)
    }

    fn take_back(&mut self, session: i64) {
        if let Some(own) = self.own() {
            own.take_back(session);
        }
        self.other.take_back(session);
    }

    fn clear(&mut self) {
        self.to_clear = true;
        self.own();
        self.other.clear();
    }
}

/// Whether the notices stand under our name: only when the shortcut was there before this start.
/// In the run that has made it Windows may take a notice and show nothing, and a lost notice is one
/// that says that a session waits.
fn is_ours(shortcut: &Outcome) -> bool {
    matches!(shortcut.get(), Some(Ok(Kept::AsItWas | Kept::Moved(_))))
}

/// The name under which the user sees the notices of this run. `own` is ours.
pub fn name(shortcut: &Outcome, own: &str) -> String {
    if is_ours(shortcut) { own } else { POWERSHELL }.into()
}

/// Why the notices do not stand under our name, for the user.
pub fn why_not(shortcut: &Outcome) -> Option<&'static str> {
    Some(match shortcut.get()? {
        Ok(Kept::AsItWas | Kept::Moved(_)) => return None,
        Ok(Kept::Made) => text(
            concat!(
                "От следващото пускане известията ще идват от името ",
                desk_words::name!(),
                "."
            ),
            concat!(
                "From the next start the notices will come under the name “",
                desk_words::name!(),
                "”."
            ),
        ),
        Ok(Kept::NoFolder) => text(
            "В менюто „Старт“ не е записвано нищо, затова известията остават под името Windows PowerShell.",
            "Nothing was written in the Start menu, so the notices stay under the name Windows PowerShell.",
        ),
        Err(ShortcutError::NotOurs) => text(
            concat!(
                "В менюто „Старт“ вече има друг файл с името ",
                desk_words::name!(),
                ", затова известията остават под името Windows PowerShell."
            ),
            concat!(
                "The Start menu already has another file with the name “",
                desk_words::name!(),
                "”, so the notices stay under the name Windows PowerShell."
            ),
        ),
        Err(_) => text(
            "Пряк път в менюто „Старт“ не беше направен, затова известията остават под името Windows PowerShell.",
            "No shortcut was made in the Start menu, so the notices stay under the name Windows PowerShell.",
        ),
    })
}

/// Whether this window looks after the shortcut in the Start menu. One with data of its own is a
/// trial and writes nothing there, and the shortcut does not go to a program that is too old for
/// the data.
pub fn may_write<T>(trial: bool, projects: &Result<T, DeskError>) -> bool {
    !trial && !matches!(projects, Err(DeskError::NewerDatabase))
}

/// Makes the shortcut open this program, on a thread of its own: it takes up to a quarter of a
/// second, and seconds when the file is held. Without `writes`, as in a trial, nothing is written.
pub fn keep(writes: bool, name: String, known_as: String, program: PathBuf) -> Outcome {
    keep_in(writes, start_menu, name, known_as, program)
}

fn keep_in(
    writes: bool,
    folder: impl FnOnce() -> Option<PathBuf> + Send + 'static,
    name: String,
    known_as: String,
    program: PathBuf,
) -> Outcome {
    let outcome = Outcome::default();
    let tell = Arc::clone(&outcome);
    std::thread::spawn(move || {
        // Windows is asked where the Start menu is only when something may be written there.
        let folder = if writes { folder() } else { None };
        let _ = tell.set(put(folder, &name, &known_as, &program));
    });
    outcome
}

/// First the one with the name of now, and only then those with an earlier name are taken away.
fn put(
    folder: Option<PathBuf>,
    name: &str,
    known_as: &str,
    program: &Path,
) -> Result<Kept, ShortcutError> {
    let mut kept = Shortcut::new(folder.clone(), name, known_as)?.keep(program)?;
    for earlier in EARLIER.into_iter().filter(|earlier| *earlier != name) {
        let earlier = Shortcut::new(folder.clone(), earlier, known_as)?;
        // One that cannot be read or is not ours stays, and is no reason to say anything.
        let Ok(Found::Ours(opened)) = earlier.look() else {
            continue;
        };
        // One that is held goes at a later start.
        let _ = earlier.remove();
        // Windows has known the program under this mark from before: it is the same one, renamed.
        if kept == Kept::Made {
            kept = Kept::Moved(opened);
        }
    }
    Ok(kept)
}

/// The programs of this user in the Start menu, the same folder in which an installer for one
/// user writes.
fn start_menu() -> Option<PathBuf> {
    let mut text = null_mut();
    // SAFETY: Windows gives a text that ends with a zero, or nothing, and it is freed once.
    unsafe {
        let said = SHGetKnownFolderPath(&FOLDERID_Programs, 0, null_mut(), &mut text);
        let folder = (said >= 0).then(|| {
            let length = (0..).take_while(|&at| *text.add(at) != 0).count();
            OsString::from_wide(std::slice::from_raw_parts(text, length)).into()
        });
        CoTaskMemFree(text.cast());
        folder
    }
}

/// No test here asks for the Start menu: each gives a folder of its own.
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::windows::fs::OpenOptionsExt;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    const OWN: &str = desk_words::NAME;
    const BEFORE: &str = EARLIER[0];

    fn known(outcome: &Outcome) -> &Result<Kept, ShortcutError> {
        let end = Instant::now() + Duration::from_secs(20);
        while outcome.get().is_none() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(5));
        }
        outcome.get().expect("the shortcut was looked at")
    }

    const KNOWN_AS: &str = "local.project-desk.test";

    fn start(folder: &Path, program: &Path) -> Outcome {
        let folder = folder.to_path_buf();
        let outcome = keep_in(
            true,
            || Some(folder),
            OWN.into(),
            KNOWN_AS.into(),
            program.into(),
        );
        known(&outcome);
        outcome
    }

    #[test]
    fn a_trial_writes_nothing_and_does_not_ask_where_the_start_menu_is() {
        let asked = Arc::new(AtomicBool::default());
        let asks = Arc::clone(&asked);
        let folder = move || {
            asks.store(true, Ordering::SeqCst);
            None
        };
        let program = std::env::current_exe().unwrap();
        let outcome = keep_in(false, folder, OWN.into(), "local.test".into(), program);
        assert!(matches!(known(&outcome), Ok(Kept::NoFolder)));
        assert!(!asked.load(Ordering::SeqCst));
        assert_eq!(name(&outcome, OWN), POWERSHELL);
        let said = "В менюто „Старт“ не е записвано нищо, затова известията остават под името Windows PowerShell.";
        assert_eq!(why_not(&outcome), Some(said));
    }

    #[test]
    fn only_the_window_on_the_usual_data_writes_and_not_when_it_is_too_old_for_them() {
        let opened = Ok(());
        assert!(may_write(false, &opened));
        assert!(!may_write(true, &opened));
        assert!(!may_write(false, &Err::<(), _>(DeskError::NewerDatabase)));
        // The data are of no newer program: this one is as good as any other.
        assert!(may_write(false, &Err::<(), _>(DeskError::UnknownProfile)));
    }

    #[test]
    fn the_name_is_ours_from_the_second_start_on_also_for_another_build() {
        let all = tempfile::tempdir().unwrap();
        let (menu, first) = (all.path().join("menu"), all.path().join("project-desk.exe"));
        fs::create_dir(&menu).unwrap();
        fs::write(&first, "one").unwrap();
        let made = start(&menu, &first);
        assert!(matches!(known(&made), Ok(Kept::Made)));
        assert_eq!(name(&made, OWN), POWERSHELL);
        let said = concat!(
            "От следващото пускане известията ще идват от името ",
            desk_words::name!(),
            "."
        );
        assert_eq!(why_not(&made), Some(said));

        let again = start(&menu, &first);
        assert!(matches!(known(&again), Ok(Kept::AsItWas)));
        assert_eq!((name(&again, OWN).as_str(), why_not(&again)), (OWN, None));

        let second = all.path().join("newer.exe");
        fs::write(&second, "two").unwrap();
        let moved = start(&menu, &second);
        assert!(matches!(known(&moved), Ok(Kept::Moved(_))));
        assert_eq!((name(&moved, OWN).as_str(), why_not(&moved)), (OWN, None));
        assert_eq!(fs::read_dir(&menu).unwrap().count(), 1);
    }

    /// The names of the files in this made-up Start menu.
    fn names(menu: &Path) -> Vec<String> {
        let all = fs::read_dir(menu).unwrap();
        let mut all: Vec<String> = all
            .map(|one| one.unwrap().file_name().into_string().unwrap())
            .collect();
        all.sort();
        all
    }

    #[test]
    fn the_shortcut_with_the_earlier_name_goes_and_the_notices_are_ours_at_once() {
        let all = tempfile::tempdir().unwrap();
        let (menu, old) = (all.path().join("menu"), all.path().join("old.exe"));
        fs::create_dir(&menu).unwrap();
        fs::write(&old, "one").unwrap();
        let new = all.path().join("project-desk.exe");
        fs::write(&new, "two").unwrap();
        // As the version before has left it. It knows of no earlier name, so it is written by hand.
        let before = Shortcut::new(Some(menu.clone()), BEFORE, KNOWN_AS).unwrap();
        before.keep(&old).unwrap();

        let renamed = start(&menu, &new);
        assert!(matches!(known(&renamed), Ok(Kept::Moved(from)) if *from == old));
        assert_eq!(names(&menu), [format!("{OWN}.lnk")]);
        assert_eq!(
            (name(&renamed, OWN).as_str(), why_not(&renamed)),
            (OWN, None)
        );

        // After the way back the older one has made its own again.
        before.keep(&old).unwrap();
        assert!(matches!(known(&start(&menu, &new)), Ok(Kept::AsItWas)));
        assert_eq!(names(&menu), [format!("{OWN}.lnk")]);
    }

    #[test]
    fn a_shortcut_of_the_earlier_name_that_is_not_ours_or_is_held_stays() {
        let all = tempfile::tempdir().unwrap();
        let program = std::env::current_exe().unwrap();
        let file = all.path().join(format!("{BEFORE}.lnk"));
        fs::write(&file, "нещо друго").unwrap();
        assert!(matches!(
            known(&start(all.path(), &program)),
            Ok(Kept::Made)
        ));
        assert_eq!(fs::read_to_string(&file).unwrap(), "нещо друго");
        let other = Shortcut::new(Some(all.path().into()), BEFORE, "local.other").unwrap();
        fs::remove_file(&file).unwrap();
        other.keep(&program).unwrap();
        assert!(matches!(
            known(&start(all.path(), &program)),
            Ok(Kept::AsItWas)
        ));
        assert!(file.exists());

        // Ours, and another program reads it without letting it be deleted.
        fs::remove_file(&file).unwrap();
        let ours = Shortcut::new(Some(all.path().into()), BEFORE, KNOWN_AS).unwrap();
        ours.keep(&program).unwrap();
        let held = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&file)
            .unwrap();
        assert!(matches!(
            known(&start(all.path(), &program)),
            Ok(Kept::AsItWas)
        ));
        assert!(file.exists());
        drop(held);
        start(all.path(), &program);
        assert_eq!(names(all.path()), [format!("{OWN}.lnk")]);
    }

    #[test]
    fn a_new_shortcut_that_cannot_be_written_leaves_the_earlier_one() {
        let all = tempfile::tempdir().unwrap();
        let program = std::env::current_exe().unwrap();
        let ours = Shortcut::new(Some(all.path().into()), BEFORE, KNOWN_AS).unwrap();
        ours.keep(&program).unwrap();
        fs::write(all.path().join(format!("{OWN}.lnk")), "нещо друго").unwrap();
        let start = start(all.path(), &program);
        assert!(matches!(known(&start), Err(ShortcutError::NotOurs)));
        assert_eq!(ours.look().unwrap(), Found::Ours(program));
    }

    #[test]
    fn what_stands_in_the_way_is_said() {
        let all = tempfile::tempdir().unwrap();
        let program = std::env::current_exe().unwrap();
        let file = all.path().join(format!("{OWN}.lnk"));
        fs::write(&file, "нещо друго").unwrap();
        let other = start(all.path(), &program);
        assert!(matches!(known(&other), Err(ShortcutError::NotOurs)));
        assert_eq!(fs::read_to_string(&file).unwrap(), "нещо друго");
        let said = concat!(
            "В менюто „Старт“ вече има друг файл с името ",
            desk_words::name!(),
            ", затова известията остават под името Windows PowerShell."
        );
        assert_eq!(
            (name(&other, OWN).as_str(), why_not(&other)),
            (POWERSHELL, Some(said))
        );

        let nowhere = start(&all.path().join("няма"), &program);
        assert!(known(&nowhere).is_err());
        let said = "Пряк път в менюто „Старт“ не беше направен, затова известията остават под името Windows PowerShell.";
        assert_eq!(
            (name(&nowhere, OWN).as_str(), why_not(&nowhere)),
            (POWERSHELL, Some(said))
        );
        // Before anything is known nothing is claimed.
        let early = Outcome::default();
        assert_eq!(
            (name(&early, OWN).as_str(), why_not(&early)),
            (POWERSHELL, None)
        );
    }

    /// Writes down what Windows would have been given.
    struct Told(&'static str, Arc<Mutex<Vec<String>>>, bool);

    impl Told {
        fn write(&self, what: String) {
            self.1.lock().unwrap().push(format!("{} {what}", self.0));
        }
    }

    impl Notices for Told {
        fn show(&mut self, session: i64, text: &str, _: Pressed) -> Result<(), String> {
            self.write(format!("show {session} {text}"));
            if self.2 { Ok(()) } else { Err("не".into()) }
        }

        fn take_back(&mut self, session: i64) {
            self.write(format!("back {session}"));
        }

        fn clear(&mut self) {
            self.write("clear".into());
        }
    }

    /// `takes`: whether Windows takes a notice under our name.
    fn named(takes: bool) -> (Named<Told>, Outcome, impl Fn() -> Vec<String>) {
        let (all, outcome) = (Arc::<Mutex<Vec<String>>>::default(), Outcome::default());
        let own = Told("own", Arc::clone(&all), takes);
        let other = Told("other", Arc::clone(&all), true);
        let named = Named::of(own, other, Arc::clone(&outcome));
        (named, outcome, move || take(&mut *all.lock().unwrap()))
    }

    #[test]
    fn a_notice_goes_under_our_name_only_when_the_shortcut_was_there() {
        let quiet: Pressed = Arc::new(|_| {});
        let (mut named, outcome, told) = named(true);
        named.clear();
        named.show(1, "Чака те", Arc::clone(&quiet)).unwrap();
        assert_eq!(
            told(),
            ["other clear", "other back 1", "other show 1 Чака те"]
        );
        outcome.set(Ok(Kept::AsItWas)).unwrap();
        // The one from before it was known goes away with the first one after it.
        named.show(1, "Готово", quiet).unwrap();
        assert_eq!(told(), ["other back 1", "own clear", "own show 1 Готово"]);
        named.take_back(1);
        named.clear();
        assert_eq!(
            told(),
            ["own back 1", "other back 1", "own clear", "other clear"]
        );
    }

    #[test]
    fn without_the_shortcut_nothing_under_our_name_is_touched() {
        for kept in [
            Ok(Kept::NoFolder),
            Ok(Kept::Made),
            Err(ShortcutError::NotOurs),
        ] {
            let (mut named, outcome, told) = named(true);
            outcome.set(kept).unwrap();
            named.clear();
            named.show(7, "Чака те", Arc::new(|_| {})).unwrap();
            named.take_back(7);
            assert!(told().iter().all(|one| one.starts_with("other ")));
        }
    }

    #[test]
    fn a_notice_that_windows_refuses_under_our_name_comes_under_the_other_one() {
        let (mut named, outcome, told) = named(false);
        outcome.set(Ok(Kept::AsItWas)).unwrap();
        named.show(3, "Чака те", Arc::new(|_| {})).unwrap();
        assert_eq!(
            told(),
            ["other back 3", "own show 3 Чака те", "other show 3 Чака те"]
        );
    }
}
