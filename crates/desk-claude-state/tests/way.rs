//! The small program and the pipe: who gets through, what goes through, and how long it takes.

mod common;

use common::*;
use desk_claude_state::{LONGEST, State, condense};
use serde_json::{Value, json};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::PathBuf;
use std::process::Child;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant, SystemTime};
use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, INVALID_HANDLE_VALUE, LocalFree};
use windows_sys::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW,
    ConvertStringSecurityDescriptorToSecurityDescriptorW, GetSecurityInfo, SDDL_REVISION_1,
    SE_KERNEL_OBJECT,
};
use windows_sys::Win32::Security::{
    DACL_SECURITY_INFORMATION, ImpersonateAnonymousToken, RevertToSelf, SECURITY_ATTRIBUTES,
};
use windows_sys::Win32::Storage::FileSystem::PIPE_ACCESS_DUPLEX;
use windows_sys::Win32::System::Pipes::{ConnectNamedPipe, CreateNamedPipeW};
use windows_sys::Win32::System::Threading::GetCurrentThread;

/// What the start of a process may take on a busy computer, over the limit of the program.
const START: Duration = Duration::from_secs(4);

fn finish(mut child: Child, input: &str) -> Duration {
    let begun = Instant::now();
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    end(child, begun)
}

/// It ends in time, with 0 and without a word.
fn end(child: Child, begun: Instant) -> Duration {
    let output = child.wait_with_output().unwrap();
    let took = begun.elapsed();
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty() && output.stderr.is_empty());
    assert!(took < LONGEST + START, "{took:?}");
    took
}

fn stop() -> String {
    event("Stop", json!({ "session_id": "c-1", "cwd": r"C:\p" })).to_string()
}

fn open(pipe: &str) -> std::io::Result<File> {
    OpenOptions::new().read(true).write(true).open(pipe)
}

/// A pipe that is not the one of the library, with rules as Windows writes them.
fn other_pipe(name: &str, rules: Option<&str>) -> File {
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let mut security = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        ..Default::default()
    };
    // SAFETY: the texts end with a zero and live until the calls return; the handle is new.
    unsafe {
        if let Some(rules) = rules {
            let made = ConvertStringSecurityDescriptorToSecurityDescriptorW(
                wide(rules).as_ptr(),
                SDDL_REVISION_1,
                &raw mut security.lpSecurityDescriptor,
                null_mut(),
            );
            assert_ne!(made, 0);
        }
        let name = wide(name);
        let pipe = CreateNamedPipeW(
            name.as_ptr(),
            PIPE_ACCESS_DUPLEX,
            0,
            1,
            4096,
            4096,
            0,
            &raw const security,
        );
        assert_ne!(pipe, INVALID_HANDLE_VALUE);
        File::from(OwnedHandle::from_raw_handle(pipe as _))
    }
}

#[test]
fn no_text_of_a_conversation_goes_through() {
    let examples = examples();
    assert_eq!(examples.len(), 34);
    for name in examples.keys() {
        let mut full = event(name, json!({ "session_id": "c-1", "cwd": r"C:\p" }));
        full["transcript_path"] = json!(SECRET);
        assert!(full.to_string().contains(SECRET));
        let line = condense(full.to_string().as_bytes(), "ticket").unwrap();
        assert!(!line.contains(SECRET), "{line}");
        assert!(line.contains(name) && line.contains("c-1"), "{line}");
    }
    // The model goes only with the end of a turn of the conversation itself.
    for (name, with, goes) in [
        ("Stop", json!({ "model": "glm-5.4" }), true),
        ("Stop", json!({ "model": "glm-5.4", "agent_id": "a1" }), false),
        ("Stop", json!({ "model": "glm-5.4 SECRET" }), false),
        ("Stop", json!({ "model": { "id": "glm-5.4" } }), false),
        ("UserPromptSubmit", json!({ "model": "glm-5.4" }), false),
    ] {
        let mut full = event(name, with);
        full["session_id"] = json!("c-1");
        let line = condense(full.to_string().as_bytes(), "ticket").unwrap();
        assert_eq!(line.contains("glm-5.4"), goes, "{line}");
    }
    // A text in a place where a word should be is not let through either.
    for (name, field) in [
        ("SessionStart", "source"),
        ("UserPromptSubmit", "source"),
        ("SessionEnd", "reason"),
        ("Interrupt", "reason"),
        ("StopFailure", "error"),
        ("Notification", "notification_type"),
        ("PermissionRequest", "tool_name"),
        ("Stop", "agent_id"),
    ] {
        let mut full = event(name, json!({ "session_id": "c-1" }));
        full[field] = json!("SECRET of two words");
        let line = condense(full.to_string().as_bytes(), "ticket").unwrap();
        assert!(!line.contains(SECRET) && line.contains('?'), "{line}");
    }
}

/// The same, on the real pipe: a pipe of the test takes what the small program sends.
#[test]
fn what_is_sent_is_one_short_line() {
    let name = format!(r"\\.\pipe\desk-claude-test-line-{}", std::process::id());
    let mut pipe = other_pipe(&name, None);
    let full = event("PermissionRequest", json!({ "session_id": "c-1", "cwd": r"C:\проект" }));
    let mut child = small(&[name, "ticket".into()]);
    let begun = Instant::now();
    child.stdin.take().unwrap().write_all(full.to_string().as_bytes()).unwrap();
    // SAFETY: the handle is open. It may already be connected, which is as good.
    unsafe { ConnectNamedPipe(pipe.as_raw_handle() as _, null_mut()) };
    let mut buffer = [0; 4096];
    let count = pipe.read(&mut buffer).unwrap();
    let sent = std::str::from_utf8(&buffer[..count]).unwrap();
    let expected = r#"{"ticket":"ticket","event":"PermissionRequest","conversation":"c-1","folder":"C:\\проект","tool":"Bash"}"#;
    assert_eq!(sent, format!("{expected}\n"));
    pipe.write_all(b"\n").unwrap();
    end(child, begun);
}

#[test]
fn a_cut_sign_in_a_text_does_not_lose_the_event() {
    let line = r#"{"hook_event_name":"PostToolUseFailure","session_id":"c-1","error":"\ud83d","is_interrupt":true}"#;
    assert!(condense(line.as_bytes(), "t").unwrap().contains("interrupted"));
}

#[test]
fn it_ends_in_time_whatever_is_wrong() {
    // Project Desk is not there.
    let gone = vec![r"\\.\pipe\project-desk-not-there".to_owned(), "ticket".into()];
    let absent = finish(small(&gone), &stop());
    println!("not there: {absent:?}");
    assert!(absent < LONGEST, "it does not wait for what is not there: {absent:?}");
    // It was there and has ended.
    let (listener, _changes) = listener();
    let (_, arguments) = hook(&listener.expect(None, VERSION).unwrap());
    drop(listener);
    finish(small(&arguments), &stop());
    // No arguments, no event, half an event, no JSON.
    finish(small(&[]), &stop());
    for input in ["", "{", "[1]", r#"{"hook_event_name":"Stop"}"#, "не е JSON"] {
        finish(small(&gone), input);
    }
}

#[test]
fn it_ends_in_time_when_project_desk_hangs() {
    let name = format!(r"\\.\pipe\desk-claude-test-hang-{}", std::process::id());
    let _pipe = other_pipe(&name, None);
    let arguments = [name.clone(), "ticket".into()];
    // The first gets in and is never answered.
    let first = small(&arguments);
    let took = finish(first, &stop());
    assert!(took >= LONGEST - Duration::from_millis(100), "it did wait: {took:?}");
    // Someone holds the only end, so the next does not get in.
    let _held = open(&name);
    finish(small(&arguments), &stop());
}

#[test]
fn it_ends_in_time_when_the_event_never_ends() {
    let (listener, _changes) = listener();
    let (_, arguments) = hook(&listener.expect(None, VERSION).unwrap());
    let mut child = small(&arguments);
    let begun = Instant::now();
    let mut input = child.stdin.take().unwrap();
    input.write_all(b"{\"hook_event_name\":").unwrap();
    let took = end(child, begun);
    assert!(took >= LONGEST - Duration::from_millis(100), "it did wait: {took:?}");
}

#[test]
fn a_large_event_goes_through_in_time() {
    let (listener, _changes) = listener();
    let hearing = listener.expect(None, VERSION).unwrap();
    let (_, arguments) = hook(&hearing);
    let calls = json!([{ "tool_name": "Read", "tool_response": "x".repeat(2 << 20) }]);
    let full = event("PostToolBatch", json!({ "session_id": "c-1", "tool_calls": calls }));
    let took = finish(small(&arguments), &full.to_string());
    println!("2 MB: {took:?}");
    assert_eq!(state(&listener, &hearing.ticket), State::Works);
}

/// The form of the real one, seen on 2026-12-31 with 2.1.356: `tool_calls` with `tool_name` and
/// the whole `tool_input`.
#[test]
fn the_names_of_written_files_come_through_and_nothing_that_is_in_them() {
    let (listener, _changes) = listener();
    let hearing = listener.expect(None, VERSION).unwrap();
    let (_, arguments) = hook(&hearing);
    let begun = SystemTime::now();
    let of = |name: &str, input: Value| json!({ "tool_name": name, "tool_input": input, "tool_response": SECRET });
    let step = |calls: Value| {
        event("PostToolBatch", json!({ "session_id": "c-1", "cwd": r"C:\p", "tool_calls": calls }))
    };
    let first = step(json!([
        of("Write", json!({ "file_path": r"C:\p\НОВО.md", "content": SECRET })),
        of("Read", json!({ "file_path": r"C:\p\read.md" })),
        "of another form",
        of("Edit", json!({ "file_path": "а.md", "old_string": SECRET, "new_string": SECRET })),
        of("NotebookEdit", json!({ "notebook_path": r"C:\p\n.ipynb" })),
        of("Bash", json!({ "command": SECRET })),
    ]));
    assert!(!condense(first.to_string().as_bytes(), "t").unwrap().contains(SECRET));
    finish(small(&arguments), &first.to_string());
    let files = |since| listener.wrote(&hearing.ticket, since);
    let all = [r"C:\p\НОВО.md", r"C:\p\а.md", r"C:\p\n.ipynb"].map(PathBuf::from);
    assert_eq!(files(begun), all);

    let between = SystemTime::now();
    let again = step(json!([of("Edit", json!({ "file_path": r"C:\p\НОВО.md" }))]));
    finish(small(&arguments), &again.to_string());
    assert_eq!(files(between), all[..1]);
    assert_eq!(files(begun).last(), Some(&all[0]), "once, in its last place");
    // Another form of the calls, or too many names, still tells the state.
    let many: Vec<_> = (0..2000)
        .map(|n| of("Write", json!({ "file_path": format!("{n}{}", "x".repeat(200)) })))
        .collect();
    for calls in [json!("none"), json!(many)] {
        let line = condense(step(calls).to_string().as_bytes(), "t").unwrap();
        assert!(line.contains("PostToolBatch") && !line.contains("wrote"), "{line}");
    }
}

#[test]
fn many_at_once_all_arrive() {
    const PROGRAMS: usize = 12;
    const ROUNDS: usize = 15;
    let (listener, _changes) = listener();
    let hearing = listener.expect(None, VERSION).unwrap();
    let (_, arguments) = hook(&hearing);
    let input = event("SomethingNew", json!({ "session_id": "c-1" })).to_string();
    let begun = Instant::now();
    let mut slowest = Duration::ZERO;
    std::thread::scope(|scope| {
        let one = || {
            let times = (0..ROUNDS).map(|_| finish(small(&arguments), &input));
            times.max().unwrap()
        };
        let all: Vec<_> = (0..PROGRAMS).map(|_| scope.spawn(one)).collect();
        for thread in all {
            slowest = slowest.max(thread.join().unwrap());
        }
    });
    println!("{} events in {:?}, the slowest {slowest:?}", PROGRAMS * ROUNDS, begun.elapsed());
    let counts = listener.counts();
    assert_eq!(counts.unknown["SomethingNew"], (PROGRAMS * ROUNDS) as u64);
    assert_eq!((counts.invalid, counts.strangers), (0, 0));
}

#[test]
fn a_line_that_is_not_valid_is_counted_and_the_next_is_heard() {
    let (listener, _changes) = listener();
    let hearing = listener.expect(None, VERSION).unwrap();
    let (_, arguments) = hook(&hearing);
    let mut wrong = 0;
    for bytes in [&b"nonsense\n"[..], b"\n", b"\xff\xfe\n", b"half a line", &[b'x'; 200_000]] {
        let mut pipe = open_soon(&arguments[0]);
        let _ = pipe.write_all(bytes);
        // It is answered, or let go; either way it is over.
        let _ = pipe.read(&mut [0]);
        wrong += 1;
    }
    // One that comes and says nothing is no line.
    drop(open_soon(&arguments[0]));
    // Without the ticket the name of the pipe is not enough.
    finish(small(&[arguments[0].clone(), "guess".into()]), &stop());
    finish(small(&arguments), &stop());
    let counts = listener.counts();
    assert_eq!((counts.invalid, counts.strangers), (wrong, 1));
    assert!(matches!(state(&listener, &hearing.ticket), State::Over { .. }));
}

fn open_soon(pipe: &str) -> File {
    for _ in 0..500 {
        if let Ok(file) = open(pipe) {
            return file;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    panic!("the pipe is not there");
}

#[test]
fn silent_guests_do_not_keep_the_others_out_for_long() {
    let (listener, _changes) = listener();
    let hearing = listener.expect(None, VERSION).unwrap();
    let (_, arguments) = hook(&hearing);
    let _guests: Vec<_> = (0..4).map(|_| open_soon(&arguments[0])).collect();
    std::thread::sleep(LONGEST + Duration::from_millis(200));
    finish(small(&arguments), &stop());
    assert!(matches!(state(&listener, &hearing.ticket), State::Over { .. }));
}

#[test]
fn it_waits_its_turn_when_all_ends_are_taken() {
    let (listener, _changes) = listener();
    let hearing = listener.expect(None, VERSION).unwrap();
    let (_, arguments) = hook(&hearing);
    let guests: Vec<_> = (0..4).map(|_| open_soon(&arguments[0])).collect();
    const ERROR_PIPE_BUSY: i32 = 231;
    assert_eq!(open(&arguments[0]).unwrap_err().raw_os_error(), Some(ERROR_PIPE_BUSY));
    let waiting = small(&arguments);
    let leave = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(500));
        drop(guests);
    });
    finish(waiting, &stop());
    leave.join().unwrap();
    assert!(matches!(state(&listener, &hearing.ticket), State::Over { .. }));
}

/// A second user cannot be made here without changing the computer. Windows has one that
/// every program can become, the anonymous one, and it stands for all others.
#[test]
fn only_this_user_gets_in() {
    let (listener, _changes) = listener();
    let (_, arguments) = hook(&listener.expect(None, VERSION).unwrap());
    // The rules, as Windows holds them: one, for this user.
    let ours = rules(&open_soon(&arguments[0]));
    let me = std::process::Command::new("whoami").args(["/user", "/fo", "csv", "/nh"]).output();
    let me = String::from_utf8_lossy(&me.unwrap().stdout).trim().to_owned();
    let number = me.rsplit('"').nth(1).unwrap();
    assert!(number.starts_with("S-1-"));
    assert!(ours.starts_with("D:P(A;;") && ours.ends_with(&format!(";;;{number})")), "{ours}");
    assert_eq!(ours.matches('(').count(), 1, "{ours}");

    // Windows trusts the anonymous user so little that it refuses before it reads the rules.
    // Two pipes without that first refusal show what the rules themselves do.
    const NO_LEVEL: &str = "S:(ML;;NW;;;S-1-16-0)";
    let name = |which: &str| format!(r"\\.\pipe\desk-claude-test-{which}-{}", std::process::id());
    let (anyone, same) = (name("anyone"), name("same"));
    let _anyone = other_pipe(&anyone, Some(&format!("D:(A;;GA;;;AN)(A;;GA;;;WD){NO_LEVEL}")));
    let _same = other_pipe(&same, Some(&format!("{ours}{NO_LEVEL}")));
    let pipes = [anyone, same.clone(), arguments[0].clone()];
    let results = std::thread::spawn(move || {
        // SAFETY: only this thread changes, and it changes back.
        assert_ne!(unsafe { ImpersonateAnonymousToken(GetCurrentThread()) }, 0);
        let results = pipes.map(|pipe| open(&pipe).err().and_then(|e| e.raw_os_error()));
        // SAFETY: as above.
        assert_ne!(unsafe { RevertToSelf() }, 0);
        results
    })
    .join()
    .unwrap();
    let denied = Some(ERROR_ACCESS_DENIED as i32);
    assert_eq!(results, [None, denied, denied]);
    assert!(open(&same).is_ok(), "and this user does get in");
}

fn rules(pipe: &File) -> String {
    // SAFETY: the results are written by Windows, read before they are freed, and freed once.
    unsafe {
        let mut descriptor = null_mut();
        let failed = GetSecurityInfo(
            pipe.as_raw_handle() as _,
            SE_KERNEL_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
            &raw mut descriptor,
        );
        assert_eq!(failed, 0);
        let mut text = null_mut();
        let made = ConvertSecurityDescriptorToStringSecurityDescriptorW(
            descriptor,
            SDDL_REVISION_1,
            DACL_SECURITY_INFORMATION,
            &raw mut text,
            null_mut(),
        );
        assert_ne!(made, 0);
        let length = (0..).take_while(|&i| *text.add(i) != 0).count();
        let rules = String::from_utf16_lossy(std::slice::from_raw_parts(text, length));
        LocalFree(text.cast());
        LocalFree(descriptor);
        rules
    }
}

#[test]
fn the_name_is_new_each_time_and_cannot_be_taken() {
    let (first, _changes) = listener();
    let (second, _more) = listener();
    let one = first.expect(None, VERSION).unwrap();
    let two = first.expect(None, VERSION).unwrap();
    let (_, one) = hook(&one);
    let (_, two) = hook(&two);
    let (_, other) = hook(&second.expect(None, VERSION).unwrap());
    assert_eq!(one[0], two[0]);
    assert_ne!(one[1], two[1]);
    assert_ne!(one[0], other[0]);
    // Another program cannot add an end of its own to the pipe.
    let wide: Vec<u16> = one[0].encode_utf16().chain([0]).collect();
    // SAFETY: the name ends with a zero.
    let taken =
        unsafe { CreateNamedPipeW(wide.as_ptr(), PIPE_ACCESS_DUPLEX, 0, 255, 0, 0, 0, null()) };
    assert_eq!(taken, INVALID_HANDLE_VALUE);
}

#[test]
fn it_needs_the_full_path_of_a_program_that_is_there() {
    for wrong in ["desk-claude-event.exe", r"C:\not there\desk-claude-event.exe"] {
        assert!(desk_claude_state::Listener::new(std::path::Path::new(wrong)).is_err());
    }
}
