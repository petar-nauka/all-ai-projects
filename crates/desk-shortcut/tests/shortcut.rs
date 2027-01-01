//! Real shortcuts, in a temporary folder of each test. The Start menu is not opened.

use desk_shortcut::{Found, Kept, Shortcut, ShortcutError};
use std::fs::{self, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::{scope, sleep, spawn};
use std::time::{Duration, Instant};
use tempfile::TempDir;
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::Storage::FileSystem::{FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED, CoCreateInstance,
    CoInitializeEx, IPersistFile, STGM_READWRITE,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{
    IShellLinkW, SHFILEINFOW, SHGFI_SYSICONINDEX, SHGetFileInfoW, ShellLink,
};
use windows::core::{HSTRING, Interface};

const NAME: &str = "Пробна програма";
const KNOWN_AS: &str = "local.desk-shortcut-test";

struct Place {
    all: TempDir,
}

impl Place {
    fn new() -> Self {
        let all = tempfile::tempdir().unwrap();
        fs::create_dir(all.path().join("Меню")).unwrap();
        Self { all }
    }

    fn menu(&self) -> PathBuf {
        self.all.path().join("Меню")
    }

    fn file(&self) -> PathBuf {
        self.menu().join(format!("{NAME}.lnk"))
    }

    fn shortcut(&self) -> Shortcut {
        Shortcut::new(Some(self.menu()), NAME, KNOWN_AS).unwrap()
    }

    /// A made-up program in a folder of its own. It is never started.
    fn program(&self, build: &str) -> PathBuf {
        let folder = self.all.path().join(build);
        fs::create_dir_all(&folder).unwrap();
        let program = folder.join("project-desk.exe");
        fs::write(&program, build).unwrap();
        program
    }

    fn names(&self) -> Vec<String> {
        let all = fs::read_dir(self.menu()).unwrap();
        all.map(|one| one.unwrap().file_name().into_string().unwrap()).collect()
    }
}

/// Another reader and maker of shortcuts, which every Windows has: the texts go in and come out as
/// variables and as UTF-8.
fn powershell(script: &str, names: &[(&str, &Path)]) -> String {
    let script = format!(
        "$ErrorActionPreference='Stop';[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);{script}"
    );
    let mut run = Command::new("powershell.exe");
    run.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
    run.envs(names.iter().copied());
    let out = run.output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap().replace('\r', "").trim_end().into()
}

/// A shortcut that has no name for Windows.
fn by_another(place: &Place, program: &Path) {
    // This maker of Windows knows no Cyrillic, so the file gets its name after it.
    let made = place.all.path().join("made.lnk");
    powershell(
        "$l=(New-Object -ComObject WScript.Shell).CreateShortcut($env:LNK);
         $l.TargetPath=$env:PROGRAM;$l.Save()",
        &[("LNK", &made), ("PROGRAM", program)],
    );
    fs::rename(made, place.file()).unwrap();
}

fn sign(file: &Path) -> i32 {
    let mut about = SHFILEINFOW::default();
    let size = size_of::<SHFILEINFOW>() as u32;
    let none = FILE_FLAGS_AND_ATTRIBUTES(0);
    let file = HSTRING::from(file);
    // SAFETY: Windows asks for COM on the thread that asks for a sign. The thread of a test ends
    // soon after. The text and the answer live through the call, and the size is that of the answer.
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    // SAFETY: as above.
    let said = unsafe { SHGetFileInfoW(&file, none, Some(&mut about), size, SHGFI_SYSICONINDEX) };
    assert_ne!(said, 0, "Windows gives no sign for {file}");
    about.iIcon
}

#[test]
fn windows_itself_reads_what_was_made() {
    let place = Place::new();
    let program = place.program("Моите програми 'едно' & [две]");
    assert_eq!(place.shortcut().look().unwrap(), Found::Nothing);
    assert_eq!(place.shortcut().keep(&program).unwrap(), Kept::Made);
    assert_eq!(place.shortcut().look().unwrap(), Found::Ours(program.clone()));
    assert_eq!(place.names(), [format!("{NAME}.lnk")]);

    let said = powershell(
        "$f=(New-Object -ComObject Shell.Application).NameSpace((Split-Path $env:LNK));
         $i=$f.ParseName((Split-Path $env:LNK -Leaf));$l=$i.GetLink;
         $l.Path;$l.WorkingDirectory;'['+$l.Arguments+']';$p='';'['+$l.GetIconLocation([ref]$p)+$p+']';
         $i.ExtendedProperty('System.AppUserModel.ID')",
        &[("LNK", &place.file())],
    );
    let folder = program.parent().unwrap().display();
    assert_eq!(said, format!("{}\n{folder}\n[]\n[0]\n{KNOWN_AS}", program.display()));
}

#[test]
fn it_shows_the_sign_of_the_program() {
    let place = Place::new();
    let windows = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
    let with_a_sign = windows.join("System32").join("notepad.exe");
    let without = place.program("без знак");
    assert_ne!(sign(&with_a_sign), sign(&without), "the two have to differ for this test");
    place.shortcut().keep(&with_a_sign).unwrap();
    assert_eq!(sign(&place.file()), sign(&with_a_sign));
}

#[test]
fn it_opens_the_program_that_was_started_last() {
    let place = Place::new();
    let (first, second) = (place.program("build-1"), place.program("build-2"));
    let shortcut = place.shortcut();
    assert_eq!(shortcut.keep(&first).unwrap(), Kept::Made);
    assert_eq!(shortcut.keep(&second).unwrap(), Kept::Moved(first.clone()));
    assert_eq!(shortcut.look().unwrap(), Found::Ours(second.clone()));
    assert_eq!(shortcut.keep(&first).unwrap(), Kept::Moved(second.clone()));
    assert_eq!(shortcut.look().unwrap(), Found::Ours(first.clone()));

    // The build that it opens is gone: the next start of any other one repairs it.
    fs::remove_dir_all(first.parent().unwrap()).unwrap();
    assert_eq!(shortcut.look().unwrap(), Found::Ours(first.clone()));
    assert_eq!(shortcut.keep(&second).unwrap(), Kept::Moved(first));
    assert_eq!(shortcut.look().unwrap(), Found::Ours(second));
}

#[test]
fn the_same_program_writes_nothing() {
    let place = Place::new();
    let program = place.program("Build");
    place.shortcut().keep(&program).unwrap();
    // A shortcut that cannot be written: each write would be an error.
    let mut rights = fs::metadata(place.file()).unwrap().permissions();
    rights.set_readonly(true);
    fs::set_permissions(place.file(), rights).unwrap();
    let (bytes, written) =
        (fs::read(place.file()).unwrap(), fs::metadata(place.file()).unwrap().modified().unwrap());

    let through = place.all.path().join("build").join("..").join("BUILD").join("PROJECT-desk.EXE");
    for same in [&program, &through] {
        assert_eq!(place.shortcut().keep(same).unwrap(), Kept::AsItWas, "{}", same.display());
    }
    assert_eq!(fs::read(place.file()).unwrap(), bytes);
    assert_eq!(fs::metadata(place.file()).unwrap().modified().unwrap(), written);

    #[expect(clippy::permissions_set_readonly_false, reason = "a file of this test, on Windows")]
    let writable = {
        let mut rights = fs::metadata(place.file()).unwrap().permissions();
        rights.set_readonly(false);
        rights
    };
    fs::set_permissions(place.file(), writable).unwrap();
}

#[test]
fn what_is_not_ours_stays_as_it_is() {
    let program = Place::new();
    let program = (program.program("build"), program);
    let of_another_name = |place: &Place| {
        let other = Shortcut::new(Some(place.menu()), NAME, "another.program").unwrap();
        other.keep(&program.0).unwrap();
    };
    type Case<'a> = (&'a str, &'a dyn Fn(&Place));
    let cases: [Case; 6] = [
        // Even one to the same program: a person made it, or an installer that gives no name.
        ("a shortcut without a name for Windows", &|place| by_another(place, &program.0)),
        ("a shortcut with another name for Windows", &of_another_name),
        ("a text", &|place| fs::write(place.file(), "не е пряк път").unwrap()),
        ("an empty file", &|place| fs::write(place.file(), "").unwrap()),
        ("a large file", &|place| fs::write(place.file(), vec![76; 2 << 20]).unwrap()),
        ("the beginning of ours", &|place| {
            place.shortcut().keep(&program.0).unwrap();
            let half = fs::read(place.file()).unwrap();
            fs::write(place.file(), &half[..half.len() / 2]).unwrap();
        }),
    ];
    for (what, make) in cases {
        let place = Place::new();
        make(&place);
        let before = fs::read(place.file()).unwrap();
        assert_eq!(place.shortcut().look().unwrap(), Found::NotOurs, "{what}");
        let kept = place.shortcut().keep(&program.0);
        assert!(matches!(kept, Err(ShortcutError::NotOurs)), "{what}: {kept:?}");
        let removed = place.shortcut().remove();
        assert!(matches!(removed, Err(ShortcutError::NotOurs)), "{what}: {removed:?}");
        assert!(fs::read(place.file()).unwrap() == before, "{what}: changed");
        assert_eq!(place.names().len(), 1, "{what}");
    }

    let place = Place::new();
    fs::create_dir(place.file()).unwrap();
    assert_eq!(place.shortcut().look().unwrap(), Found::NotOurs);
    assert!(matches!(place.shortcut().keep(&program.0), Err(ShortcutError::NotOurs)));
    assert!(place.file().is_dir());
}

/// The installer that Tauri makes writes its shortcut in two steps: a plain one, and then the name
/// for Windows into the same file. With the same two names it is the same shortcut as ours.
#[test]
fn the_one_of_the_installer_is_ours_too() {
    let place = Place::new();
    let (installed, other) = (place.program("installed"), place.program("build"));
    by_another(&place, &installed);
    assert_eq!(place.shortcut().look().unwrap(), Found::NotOurs);
    let file = HSTRING::from(place.file().as_path());
    // SAFETY: the texts live through the calls; the thread of this test ends soon after.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
        let on_disk: IPersistFile = link.cast().unwrap();
        on_disk.Load(&file, STGM_READWRITE).unwrap();
        let store: IPropertyStore = link.cast().unwrap();
        store.SetValue(&PKEY_AppUserModel_ID, &KNOWN_AS.into()).unwrap();
        store.Commit().unwrap();
        on_disk.Save(&file, true).unwrap();
    }
    let before = fs::read(place.file()).unwrap();
    assert_eq!(place.shortcut().look().unwrap(), Found::Ours(installed.clone()));
    assert_eq!(place.shortcut().keep(&installed).unwrap(), Kept::AsItWas);
    assert!(fs::read(place.file()).unwrap() == before);
    assert_eq!(place.shortcut().keep(&other).unwrap(), Kept::Moved(installed));
    assert_eq!(place.names().len(), 1);
}

#[test]
fn ours_can_be_taken_away() {
    let place = Place::new();
    let program = place.program("build");
    let neighbour = place.menu().join("Друга програма.lnk");
    fs::write(&neighbour, "чуждо").unwrap();
    assert!(!place.shortcut().remove().unwrap());
    place.shortcut().keep(&program).unwrap();
    fs::remove_file(&program).unwrap();
    assert!(place.shortcut().remove().unwrap(), "also when its program is gone");
    assert_eq!(place.shortcut().look().unwrap(), Found::Nothing);
    assert_eq!(place.names(), ["Друга програма.lnk"]);
    assert!(!place.shortcut().remove().unwrap());
}

/// The library must not find the Start menu by itself, so nothing in it may know where one looks.
#[test]
fn without_a_folder_nothing_is_written() {
    let place = Place::new();
    let program = place.program("build");
    let none = Shortcut::new(None, NAME, KNOWN_AS).unwrap();
    assert_eq!(none.keep(&program).unwrap(), Kept::NoFolder);
    assert_eq!(none.look().unwrap(), Found::NoFolder);
    assert!(!none.remove().unwrap());
    assert!(place.names().is_empty());

    for file in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src")).unwrap() {
        let file = file.unwrap().path();
        // What begins with // is for people.
        let code: String = fs::read_to_string(&file).unwrap();
        let code = code.lines().filter(|line| !line.trim_start().starts_with("//"));
        for (at, line) in code.enumerate() {
            let small = line.to_lowercase();
            for word in [
                "env::",
                "env!",
                "appdata",
                "start menu",
                "programs",
                "knownfolder",
                "getfolder",
                "specialfolder",
                "current_dir",
                "temp_dir",
            ] {
                assert!(!small.contains(word), "{}, {at}: {line}", file.display());
            }
        }
    }
}

#[test]
fn a_wrong_word_is_refused_before_anything_is_written() {
    let place = Place::new();
    let program = place.program("build");
    for name in ["", " ", "a/b", r"..\a", "a:b", "a.", "a ", "a\n", "a*", &"a".repeat(101)] {
        let made = Shortcut::new(Some(place.menu()), name, KNOWN_AS);
        assert!(matches!(made, Err(ShortcutError::BadName)), "{name:?}");
    }
    for known_as in ["", "a b", &"a".repeat(129)] {
        let made = Shortcut::new(Some(place.menu()), NAME, known_as);
        assert!(matches!(made, Err(ShortcutError::BadName)), "{known_as:?}");
    }
    let near = Shortcut::new(Some("Меню".into()), NAME, KNOWN_AS);
    assert!(matches!(near, Err(ShortcutError::NotWhole)));

    let nowhere = place.all.path().join("няма я");
    let away = Shortcut::new(Some(nowhere.clone()), NAME, KNOWN_AS).unwrap();
    assert_eq!(away.look().unwrap(), Found::Nothing);
    assert!(matches!(away.keep(&program), Err(ShortcutError::NoSuchFolder)));
    assert!(!nowhere.exists());

    place.shortcut().keep(&program).unwrap();
    let before = fs::read(place.file()).unwrap();
    let gone = place.shortcut().keep(&place.all.path().join("gone.exe"));
    assert!(matches!(gone, Err(ShortcutError::NoProgram)));
    let folder = place.shortcut().keep(program.parent().unwrap());
    assert!(matches!(folder, Err(ShortcutError::NoProgram)));
    let near = place.shortcut().keep(Path::new("project-desk.exe"));
    assert!(matches!(near, Err(ShortcutError::NotWhole)));
    assert_eq!(fs::read(place.file()).unwrap(), before);
}

#[test]
fn a_path_that_windows_does_not_keep_is_said() {
    let place = Place::new();
    let mut folder = PathBuf::from(format!(r"\\?\{}", place.all.path().display()));
    while folder.as_os_str().len() < 300 {
        folder.push("дълго-име-на-папка");
    }
    fs::create_dir_all(&folder).unwrap();
    let program = folder.join("project-desk.exe");
    fs::write(&program, "").unwrap();
    let kept = place.shortcut().keep(&program);
    println!("{kept:?}");
    assert!(kept.is_err());
    assert!(place.names().is_empty());
}

#[test]
fn many_starts_at_once_leave_one_whole_shortcut() {
    let place = Place::new();
    let programs: Vec<_> = (0..8).map(|n| place.program(&format!("build-{n}"))).collect();
    scope(|all| {
        for program in &programs {
            let shortcut = place.shortcut();
            all.spawn(move || shortcut.keep(program).unwrap());
        }
    });
    let Found::Ours(last) = place.shortcut().look().unwrap() else { panic!("it is not ours") };
    assert!(programs.contains(&last));
    assert_eq!(place.names(), [format!("{NAME}.lnk")]);
}

#[test]
fn a_file_that_is_held_is_waited_for_and_then_said() {
    let place = Place::new();
    let (first, second) = (place.program("build-1"), place.program("build-2"));
    place.shortcut().keep(&first).unwrap();
    let hold =
        |shared| OpenOptions::new().read(true).share_mode(shared).open(place.file()).unwrap();

    // Held whole, and held so that it can be read and not replaced.
    for shared in [0, FILE_SHARE_READ.0] {
        let held = hold(shared);
        let begun = Instant::now();
        let kept = place.shortcut().keep(&second);
        assert!(matches!(kept, Err(ShortcutError::Disk(_))), "{shared}: {kept:?}");
        assert!(begun.elapsed() < Duration::from_secs(15), "{:?}", begun.elapsed());
        drop(held);
        assert_eq!(place.shortcut().look().unwrap(), Found::Ours(first.clone()));
        assert_eq!(place.names().len(), 1, "nothing half written is left");
    }

    let held = hold(0);
    let lets_go = spawn(move || {
        sleep(Duration::from_millis(200));
        drop(held);
    });
    assert_eq!(place.shortcut().keep(&second).unwrap(), Kept::Moved(first));
    lets_go.join().unwrap();
}

/// The thread of a window has begun COM in one way, others in another or not at all.
#[test]
fn any_thread_may_ask() {
    for how in [Some(COINIT_APARTMENTTHREADED), Some(COINIT_MULTITHREADED), None] {
        let place = Place::new();
        let (shortcut, program) = (place.shortcut(), place.program("build"));
        spawn(move || {
            if let Some(how) = how {
                // SAFETY: a new thread, which ends with this closure.
                unsafe { CoInitializeEx(None, how) }.unwrap();
            }
            assert_eq!(shortcut.keep(&program).unwrap(), Kept::Made);
            assert_eq!(shortcut.look().unwrap(), Found::Ours(program));
        })
        .join()
        .unwrap();
    }
}
