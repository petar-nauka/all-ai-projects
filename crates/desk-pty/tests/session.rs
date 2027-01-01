//! Real programs in real consoles, on this machine.

mod common;

use common::{
    Run, Waiting, Watched, a_start, becomes, consoles, end_of, helper, needed, processes,
};
use desk_pty::{ENDED_BY_DESK, PtyError, Session, Size, State};
use std::os::windows::io::AsHandle;
use std::time::{Duration, Instant};

const BULGARIAN: &str = "Щъркелът яде жаби, ѝ казах: „Ю“ № 5 — €";

#[test]
fn a_bulgarian_line_comes_back_unchanged() {
    let mut run = Run::ready(&[]);
    run.say(&format!("echo {BULGARIAN}"));
    run.until(&format!("<{BULGARIAN}>"));
}

#[test]
fn a_letter_written_in_two_halves_arrives_whole() {
    let mut run = Run::ready(&[]);
    let bytes = "echo Ж\r".as_bytes();
    run.session.write(&bytes[..6]).unwrap();
    // The pause is what is tried: the halves come apart.
    std::thread::sleep(Duration::from_millis(100));
    run.session.write(&bytes[6..]).unwrap();
    run.until("<Ж>");
}

#[test]
fn a_folder_with_cyrillic_and_spaces() {
    let t = tempfile::tempdir().unwrap();
    let folder = t.path().join("Моят проект (1) & още");
    std::fs::create_dir(&folder).unwrap();
    let mut run = Run::start(&a_start(&[], &folder)).unwrap();
    run.until("<ready>");
    run.say("where");
    run.until(&format!("<{}>", folder.display()));
    // The folder cannot be deleted while a program stands in it.
    run.session.end().unwrap();
    run.finish();
}

#[test]
fn arguments_arrive_one_by_one() {
    let odd = [
        "plain",
        "",
        "два реда",
        r#"a"b"#,
        r"C:\my dir\",
        "%PATH%",
        "a&b",
    ];
    let mut run = Run::ready(&odd);
    run.say("arguments");
    run.until(&format!("<{}>", odd.join("|")));
}

#[test]
fn a_resize_is_seen_inside() {
    let mut run = Run::ready(&[]);
    println!("questions from the console: {}", run.questions());
    println!("first bytes: {:?}", String::from_utf8_lossy(run.raw()));
    run.say("size");
    run.until("<400x30>");
    let size = Size {
        columns: 123,
        rows: 45,
    };
    run.session.resize(size).unwrap();
    run.say("size");
    run.until("<123x45>");
    let none = Size {
        columns: 0,
        rows: 45,
    };
    assert_eq!(run.session.resize(none), Err(PtyError::BadSize));
}

#[test]
fn an_interrupt_ends_a_program_that_does_nothing_about_it() {
    const STATUS_CONTROL_C_EXIT: u32 = 0xC000_013A;
    let mut run = Run::ready(&["plain"]);
    run.session.interrupt().unwrap();
    assert_eq!(run.finish(), State::Ended(STATUS_CONTROL_C_EXIT));
}

#[test]
fn a_program_that_ignores_the_interrupt_is_ended_with_its_child() {
    let mut run = Run::ready(&[]);
    let child = run.child("child");
    let program = Watched::new(run.session.process_id());
    assert_eq!(run.session.running(), Ok(2));

    run.session.interrupt().unwrap();
    run.until("<interrupt 1>");
    run.say("echo still here");
    run.until("<still here>");
    assert_eq!(run.session.state(), State::Alive);

    run.session.end().unwrap();
    assert_eq!(run.finish(), State::Ended(ENDED_BY_DESK));
    program.is_gone();
    child.is_gone();
    becomes("nothing in the session", Ok(0), || run.session.running());
}

#[test]
fn a_session_holds_what_it_started_and_nothing_else() {
    let (mut one, mut two) = (Run::ready(&[]), Run::ready(&[]));
    let mine = [
        Watched::new(one.session.process_id()),
        one.child("child"),
        // Without the console, and in a group of its own inside this one.
        one.child("detached"),
        one.child("grouped"),
    ];
    let others = [
        Watched::new(two.session.process_id()),
        two.child("child"),
        Watched::new(std::process::id()),
    ];
    let asked = |all: &[Watched], run: &Run| -> Vec<bool> {
        all.iter()
            .map(|process| run.session.holds(process.handle()))
            .collect()
    };
    assert_eq!(asked(&mine, &one), [true; 4]);
    assert_eq!(asked(&others, &one), [false; 3]);
    assert_eq!(asked(&mine, &two), [false; 4]);
    assert_eq!(asked(&others, &two), [true, true, false]);
}

#[test]
fn what_windows_does_not_answer_is_a_no() {
    let run = Run::ready(&[]);
    // A handle that is no process.
    let file = std::fs::File::open(helper()).unwrap();
    assert!(!run.session.holds(file.as_handle()));
}

#[test]
fn dropping_the_session_ends_everything() {
    let mut run = Run::ready(&[]);
    let child = run.child("child");
    let program = Watched::new(run.session.process_id());
    drop(run);
    program.is_gone();
    child.is_gone();
}

#[test]
fn a_child_in_the_same_console_ends_with_the_program() {
    let mut run = Run::ready(&[]);
    let child = run.child("child");
    // It has started and sleeps. What happens before that is tried below.
    child.stands_still(0);
    run.say("exit 0");
    assert_eq!(run.finish(), State::Ended(0));
    child.is_gone();
}

/// A program that joins the console when it is closing already is told nothing, and holds it open.
/// The end is told all the same, with what still runs: this is the test below, but every time.
#[test]
fn the_end_is_told_while_another_program_holds_the_console() {
    let mut run = Run::ready(&[]);
    let late = run.child("late 1");
    run.say("echo last");
    run.say("exit 7");
    assert_eq!(run.finish(), State::Ended(7));
    assert!(run.shown().contains("<last>"));
    // It did join the console: without this the console could have closed by itself.
    run.until("<late 1>");
    // It is not ended by force, until the session is ended.
    assert!(late.runs());
    assert_eq!(run.session.running(), Ok(1));
    run.session.end().unwrap();
    late.is_gone();
    becomes("nothing in the session", Ok(0), || run.session.running());
}

/// What the other program still writes is shown, and the end waits until it is quiet.
#[test]
fn the_end_comes_after_what_another_program_still_writes() {
    let mut run = Run::ready(&[]);
    let late = run.child("late 7");
    run.say("exit 7");
    assert_eq!(run.finish(), State::Ended(7));
    let shown = run.shown();
    for n in 1..=7 {
        assert!(shown.contains(&format!("<late {n}>")), "{n} in {shown:?}");
    }
    assert!(late.runs());
}

/// The same as it happens by itself: the child has hardly started when the program ends. Before the
/// repair of 2026-12-29 the end did not come 2 of 160 times beside a build.
#[test]
fn the_end_is_told_when_a_child_has_hardly_started() {
    for _ in 0..200 {
        let mut run = Run::ready(&[]);
        run.say_again_and_again("child", |run| run.shown().contains("<child "));
        let child = Watched::new(run.answer_to("<child ").parse().unwrap());
        run.say_again_and_again("exit 0", |run| run.ended.is_some());
        assert_eq!(run.finish(), State::Ended(0));
        // It has gone with the console, or it came too late to be told and stays: both are right.
        run.session.end().unwrap();
        child.is_gone();
    }
}

#[test]
fn a_child_without_the_console_stays_until_the_session_is_ended() {
    let mut run = Run::ready(&[]);
    let child = run.child("detached");
    run.say("exit 0");
    assert_eq!(run.finish(), State::Ended(0));
    becomes("the child alone in the session", Ok(1), || {
        run.session.running()
    });
    assert!(child.runs());
    run.session.end().unwrap();
    child.is_gone();
    becomes("nothing in the session", Ok(0), || run.session.running());
}

#[test]
fn only_the_given_variables_are_seen_inside() {
    let mut what = a_start(&[], &std::env::temp_dir());
    what.variables.push(("ДОМ".into(), "x".into()));
    what.variables.push(("CODEX_HOME".into(), r"C:\x".into()));
    let mut run = Run::start(&what).unwrap();
    run.until("<ready>");
    run.say("names");
    let names = run.answer_to("<CODEX_HOME,");
    assert!(names.eq_ignore_ascii_case("SystemRoot,ДОМ"), "{names}");
}

#[test]
fn a_key_of_the_parent_is_not_seen_inside() {
    let made_up = "ANTHROPIC_API_KEY";
    let out = std::process::Command::new(helper())
        .arg("relay")
        .env(made_up, "made-up")
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&out.stdout).into_owned();
    let (own, inside) = out.split_once('\n').unwrap();
    assert!(own.starts_with("own: ") && own.contains(made_up));
    // The one variable it was given, and no other.
    let only = |s: &str| s.to_ascii_uppercase().starts_with("SYSTEMROOT>");
    assert!(inside.split('<').any(only), "{out}");
    assert!(!inside.contains(made_up), "{out}");
}

#[test]
fn a_missing_program_is_a_clear_error_and_starts_nothing() {
    let mut what = a_start(&[], &std::env::temp_dir());
    what.program = r"C:\няма такава\програма.exe".into();
    let error = Session::start(&what).err().unwrap();
    assert_eq!(error, PtyError::ProgramMissing(what.program.clone()));
    assert!(error.to_string().contains("няма такава"));
}

#[test]
fn a_file_that_is_no_program_is_refused() {
    let t = tempfile::tempdir().unwrap();
    let mut what = a_start(&[], t.path());
    for name in ["a.cmd", "a.bat", "a"] {
        what.program = t.path().join(name);
        std::fs::write(&what.program, "echo 1").unwrap();
        let error = Session::start(&what).err().unwrap();
        assert_eq!(error, PtyError::NotAnExe(what.program.clone()));
    }
    // An .exe in name only: Windows itself refuses it, after the console is made.
    what.program = t.path().join("a.exe");
    std::fs::write(&what.program, "echo 1").unwrap();
    let error = Session::start(&what).err().unwrap();
    assert!(matches!(
        error,
        PtyError::Windows {
            what: "CreateProcess",
            ..
        }
    ));
}

#[test]
fn a_bad_folder_is_refused() {
    let t = tempfile::tempdir().unwrap();
    let mut what = a_start(&[], &t.path().join("няма"));
    let error = Session::start(&what).err().unwrap();
    assert_eq!(error, PtyError::FolderMissing(what.folder.clone()));
    what.folder = "няма".into();
    let error = Session::start(&what).err().unwrap();
    assert_eq!(error, PtyError::NotAFullPath(what.folder.clone()));
    // Longer than Windows takes for a working folder.
    let long = t.path().join("x".repeat(150)).join("y".repeat(150));
    std::fs::create_dir_all(&long).unwrap();
    what.folder = long;
    let error = Session::start(&what).err().unwrap();
    assert!(matches!(
        error,
        PtyError::Windows {
            what: "CreateProcess",
            ..
        }
    ));
}

#[test]
fn a_crash_is_reported_and_nothing_hangs() {
    let mut run = Run::ready(&[]);
    run.say("crash");
    let State::Ended(code) = run.finish() else {
        panic!("{:?}", run.ended);
    };
    assert!(code != 0 && code != ENDED_BY_DESK, "{code:#x}");
    assert_eq!(run.session.state(), State::Ended(code));
    let size = Size {
        columns: 80,
        rows: 25,
    };
    assert_eq!(run.session.write(b"x"), Err(PtyError::Ended));
    assert_eq!(run.session.interrupt(), Err(PtyError::Ended));
    assert_eq!(run.session.resize(size), Err(PtyError::Ended));
    assert_eq!(run.session.end(), Ok(()));
}

#[test]
fn the_exit_code_comes_with_the_end() {
    let mut run = Run::ready(&[]);
    assert_eq!(run.session.wait(Duration::from_millis(50)), State::Alive);
    run.say("exit 42");
    assert_eq!(run.finish(), State::Ended(42));
}

#[test]
fn a_program_that_ends_at_once_is_not_called_alive() {
    let mut what = a_start(&["plain"], &std::env::temp_dir());
    what.program = std::env::var_os("SystemRoot").unwrap().into();
    what.program.push(r"System32\whoami.exe");
    what.arguments = vec!["/?".into()];
    let mut run = Run::start(&what).unwrap();
    assert!(matches!(run.finish(), State::Ended(_)));
    assert!(matches!(run.session.state(), State::Ended(_)));
    assert!(!run.shown().trim().is_empty());
}

#[test]
fn a_session_can_be_shared_between_threads() {
    fn shared<T: Send + Sync + 'static>() {}
    shared::<Session>();
}

#[test]
fn four_sessions_do_not_mix() {
    let mut runs: Vec<Run> = (0..4).map(|_| Run::ready(&[])).collect();
    for round in 0..25 {
        for (n, run) in runs.iter().enumerate() {
            run.say(&format!("echo сесия-{n} ред-{round}"));
        }
    }
    for (n, run) in runs.iter_mut().enumerate() {
        for round in 0..25 {
            run.until(&format!("<сесия-{n} ред-{round}>"));
        }
        assert_eq!(run.session.state(), State::Alive);
    }
    for (n, run) in runs.iter().enumerate() {
        for other in (0..4).filter(|o| *o != n) {
            assert!(!run.shown().contains(&format!("сесия-{other}")));
        }
    }
}

#[test]
fn a_program_waits_for_a_slow_reader_and_loses_nothing() {
    const LINES: usize = 100_000;
    let mut run = Run::ready(&[]);
    let program = Watched::new(run.session.process_id());
    let before = program.cycles();
    run.say(&format!("flood {LINES}"));
    // Nobody reads. The state is still known, and the memory does not grow.
    program.stands_still(before);
    assert_eq!(run.session.state(), State::Alive);
    let start = Instant::now();
    run.until_quietly("<flooded>");
    let shown = run.shown();
    println!(
        "{} bytes for {LINES} lines, read in {:?}",
        run.raw().len(),
        start.elapsed()
    );
    let mut at = 0;
    for n in 0..LINES {
        let line = format!("line {n} of");
        at += shown[at..].find(&line).unwrap_or_else(|| panic!("{line}"));
    }
}

#[test]
fn an_end_works_while_nobody_reads() {
    let mut run = Run::ready(&[]);
    let program = Watched::new(run.session.process_id());
    let before = program.cycles();
    run.say("flood 1000000");
    program.stands_still(before);
    run.session.end().unwrap();
    program.is_gone();
    assert_eq!(run.session.state(), State::Ended(ENDED_BY_DESK));
    assert_eq!(run.finish(), State::Ended(ENDED_BY_DESK));
}

#[test]
fn a_receiver_that_is_dropped_does_not_stop_the_program() {
    let (session, events) = Session::start(&a_start(&[], &std::env::temp_dir())).unwrap();
    drop(events);
    let program = Watched::new(session.process_id());
    session.write(b"flood 50000\rexit 7\r").unwrap();
    assert_eq!(end_of(&session, &program), State::Ended(7));
}

#[test]
fn a_large_paste_to_a_program_that_does_not_read() {
    let run = Run::ready(&["deaf"]);
    let text = "ж".repeat(500_000);
    let start = Instant::now();
    let session = &run.session;
    let program = Watched::new(session.process_id());
    let taken = std::thread::scope(|s| {
        let writer = s.spawn(|| session.write(text.as_bytes()));
        // The console takes it: for as long as a console of this process works.
        let consoles = consoles();
        let mut waiting = Waiting::new();
        while !writer.is_finished() && !waiting.left().is_zero() {
            waiting.sees(consoles.iter().map(Watched::cycles).sum());
            std::thread::sleep(Duration::from_millis(20));
        }
        let taken = writer.is_finished();
        println!(
            "1 MB taken without a reader: {taken}, {:?}",
            start.elapsed()
        );
        // Whatever the console did, the session can still be ended.
        session.end().unwrap();
        let _ = writer.join().unwrap();
        taken
    });
    assert!(taken, "the console stands still and has not taken it all");
    assert_eq!(end_of(session, &program), State::Ended(ENDED_BY_DESK));
}

#[test]
fn a_crash_of_the_parent_ends_the_program() {
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Command, Stdio};
    let mut host = Command::new(helper())
        .arg("host")
        .env_clear()
        .envs(needed())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    let mut out = BufReader::new(host.stdout.take().unwrap());
    out.read_line(&mut line).unwrap();
    let inner = Watched::new(line.trim().parse().unwrap());
    host.stdin.take().unwrap().write_all(b"\n").unwrap();
    assert!(!host.wait().unwrap().success());
    inner.is_gone();
    becomes("the program not in the list of Windows", false, || {
        processes().iter().any(|(id, ..)| *id == inner.id)
    });
}
