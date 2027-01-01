//! The program that the tests start inside the console. It is no part of the product.
//!
//! `helper [plain]` waits for lines: `echo <text>`, `where`, `size`, `names`, `arguments`,
//! `child`, `detached`, `grouped`, `late [lines]`, `flood <lines>`, `exit <code>`, `crash`. Ctrl+C prints a
//! mark and changes nothing; with `plain` it ends the program, as it does by default.
//! `grouped` starts a child in a group and a console of its own, through the library.
//! `late` starts a child that joins the console when the console has told everybody in it to go: so
//! nobody tells it, and it holds the console open for a minute. Another child is told, says so to the
//! late one, and does not go: Windows ends it after five seconds, and until then the console is there
//! to be joined. The answer comes when both are ready. With a number the late one writes so many
//! lines, one a second.
//! `helper sleep` stays for a minute. `helper deaf` never reads its input.
//! `helper host` starts a helper through the library and then crashes. `helper relay` starts
//! one, asks it for the names of its variables, and prints its own names and the answer.

use std::io::{BufRead, Read, Write};
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::Receiver;
use std::time::Duration;
use windows_sys::Win32::System::Console::{
    AttachConsole, CONSOLE_SCREEN_BUFFER_INFO, CTRL_C_EVENT, GetConsoleScreenBufferInfo,
    GetStdHandle, STD_OUTPUT_HANDLE, SetConsoleCtrlHandler,
};

static INTERRUPTS: AtomicU32 = AtomicU32::new(0);

unsafe extern "system" fn on_interrupt(kind: u32) -> i32 {
    if kind != CTRL_C_EVENT {
        return 0;
    }
    let count = INTERRUPTS.fetch_add(1, Ordering::SeqCst) + 1;
    println!("<interrupt {count}>");
    1
}

/// Windows ends the program by force, five seconds after it was told to go.
unsafe extern "system" fn on_closing(_: u32) -> i32 {
    one_byte_out();
    loop {
        std::thread::sleep(Duration::from_secs(60));
    }
}

/// Between the program and the two children of `late` a byte in a pipe says "now".
fn one_byte_out() {
    let mut out = std::io::stdout();
    out.write_all(b"!").and_then(|()| out.flush()).unwrap();
}

fn one_byte_in(mut from: impl Read) {
    from.read_exact(&mut [0]).unwrap();
}

/// Joins the console of `holder` when that one has been told to go, and writes into it.
fn join_late(holder: u32, lines: u32) {
    one_byte_out();
    one_byte_in(std::io::stdin());
    // SAFETY: a plain call.
    assert_ne!(unsafe { AttachConsole(holder) }, 0, "too late");
    for n in 1..=lines {
        let mut screen = std::fs::OpenOptions::new()
            .write(true)
            .open("CONOUT$")
            .unwrap();
        writeln!(screen, "<late {n}>").unwrap();
        std::thread::sleep(Duration::from_secs(1));
    }
}

fn size() -> (i16, i16) {
    // SAFETY: zero is a valid value, and the handle is the console's own.
    unsafe {
        let mut info: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
        GetConsoleScreenBufferInfo(GetStdHandle(STD_OUTPUT_HANDLE), &mut info);
        let w = info.srWindow;
        (w.Right - w.Left + 1, w.Bottom - w.Top + 1)
    }
}

fn itself(mode: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command.arg(mode);
    command
}

const DETACHED_PROCESS: u32 = 8;

/// Nobody waits for it: the test ends it through the session.
fn child(command: &mut Command, input: impl Into<Stdio>, output: impl Into<Stdio>) -> u32 {
    #[allow(clippy::zombie_processes)]
    let child = command
        .stdin(input)
        .stdout(output)
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    child.id()
}

fn sleeping(flags: u32) -> u32 {
    let mut sleep = itself("sleep");
    child(sleep.creation_flags(flags), Stdio::null(), Stdio::null())
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.first().map(String::as_str) {
        Some("sleep") => return std::thread::sleep(Duration::from_secs(60)),
        Some("stays") => {
            // SAFETY: the function lives as long as the program.
            unsafe { SetConsoleCtrlHandler(Some(on_closing), 1) };
            one_byte_out();
            return std::thread::sleep(Duration::from_secs(60));
        }
        Some("late") => {
            let [holder, lines] = [1, 2].map(|n| arguments[n].parse().unwrap());
            join_late(holder, lines);
            return std::thread::sleep(Duration::from_secs(60));
        }
        Some("deaf") => {
            println!("<ready>");
            return std::thread::sleep(Duration::from_secs(60));
        }
        Some("host") => host(),
        Some("relay") => return relay(),
        Some("plain") => {}
        // SAFETY: the function lives as long as the program.
        _ => unsafe {
            SetConsoleCtrlHandler(Some(on_interrupt), 1);
        },
    }
    println!("<ready>");
    let mut input = std::io::stdin().lock();
    loop {
        let mut line = String::new();
        match input.read_line(&mut line) {
            Ok(0) if INTERRUPTS.load(Ordering::SeqCst) == 0 => return,
            // Ctrl+C also ends the reading that was under way.
            Ok(0) | Err(_) => std::thread::sleep(Duration::from_millis(20)),
            Ok(_) => obey(line.trim_end_matches(['\r', '\n']), &arguments),
        }
    }
}

fn obey(line: &str, arguments: &[String]) {
    let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
    match word {
        "echo" => println!("<{rest}>"),
        "where" => println!("<{}>", std::env::current_dir().unwrap().display()),
        "size" => println!("<{}x{}>", size().0, size().1),
        "names" => println!("<{}>", names()),
        "arguments" => println!("<{}>", arguments.join("|")),
        "child" => println!("<child {}>", sleeping(0)),
        "detached" => println!("<child {}>", sleeping(DETACHED_PROCESS)),
        "grouped" => {
            let (session, _) = inner("sleep");
            println!("<child {}>", session.process_id());
            // It ends with this program, and not before.
            std::mem::forget(session);
        }
        "late" => {
            let lines = if rest.is_empty() { "0" } else { rest };
            // Plain pipes: those of `Stdio::piped` go through this program, which ends.
            let (mut told, tell) = std::io::pipe().unwrap();
            let holder = child(&mut itself("stays"), Stdio::null(), tell);
            one_byte_in(&mut told);
            let (ready, say) = std::io::pipe().unwrap();
            let mut late = itself("late");
            late.args([&holder.to_string(), lines]);
            let late = child(late.creation_flags(DETACHED_PROCESS), told, say);
            one_byte_in(ready);
            println!("<child {late}>");
        }
        "flood" => {
            let mut out = std::io::stdout().lock();
            for n in 0..rest.parse().unwrap() {
                writeln!(out, "line {n} of the flood, long enough to fill some room").unwrap();
            }
            writeln!(out, "<flooded>").unwrap();
        }
        "exit" => std::process::exit(rest.parse().unwrap()),
        "crash" => std::process::abort(),
        _ => println!("<unknown>"),
    }
}

fn names() -> String {
    let names: Vec<_> = std::env::vars_os()
        .map(|(name, _)| name.to_string_lossy().into_owned())
        .collect();
    names.join(",")
}

fn inner(mode: &str) -> (desk_pty::Session, Receiver<desk_pty::Event>) {
    desk_pty::Session::start(&desk_pty::Start {
        program: std::env::current_exe().unwrap(),
        arguments: vec![mode.into()],
        folder: std::env::temp_dir(),
        variables: std::env::vars_os()
            .filter(|(name, _)| name.eq_ignore_ascii_case("SystemRoot"))
            .collect(),
        size: desk_pty::Size {
            columns: 400,
            rows: 25,
        },
    })
    .unwrap()
}

fn relay() {
    println!("own: {}", names());
    let (session, events) = inner("plain");
    session.write(b"names\rexit 0\r").unwrap();
    for event in events {
        if let desk_pty::Event::Output(bytes) = event {
            std::io::stdout().write_all(&bytes).unwrap();
        }
    }
}

fn host() -> ! {
    let (session, _events) = inner("sleep");
    println!("{}", session.process_id());
    std::io::stdout().flush().unwrap();
    // Until the test has a hold of the process.
    std::io::stdin().read_line(&mut String::new()).unwrap();
    std::process::abort()
}
