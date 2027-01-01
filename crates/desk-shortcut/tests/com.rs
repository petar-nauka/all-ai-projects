//! In a program of its own, because the other tests keep COM begun by accident.

use desk_shortcut::Shortcut;
use std::fs;
use std::thread::{scope, sleep, spawn};
use std::time::{Duration, Instant};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};

/// Other parts of a program begin and end COM while shortcuts are made. Before the library kept COM
/// begun, that ended the whole program, though not in each run: see README.md.
#[test]
fn others_may_begin_and_end_com_meanwhile() {
    let all = tempfile::tempdir().unwrap();
    let program = all.path().join("project-desk.exe");
    fs::write(&program, "").unwrap();
    let end = Instant::now() + Duration::from_secs(4);
    let other = || {
        // SAFETY: a new thread, which ends what it has begun.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.unwrap();
        sleep(Duration::from_millis(3));
        // SAFETY: as above.
        unsafe { CoUninitialize() };
    };
    scope(|threads| {
        threads.spawn(|| {
            while Instant::now() < end {
                spawn(other).join().unwrap();
            }
        });
        for n in 0..8 {
            let folder = Some(all.path().into());
            let one = Shortcut::new(folder, &format!("Program {n}"), "local.test").unwrap();
            let program = &program;
            threads.spawn(move || {
                while Instant::now() < end {
                    one.keep(program).unwrap();
                    assert!(one.remove().unwrap());
                }
            });
        }
    });
}
