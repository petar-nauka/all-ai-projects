//! A program that understands a paste, for the checks of `pasteInto`. It is no part of the
//! product. Every byte that it gets goes into `pasted.txt` in its folder, and what was pasted
//! is shown. Outside a paste, `-` makes it stop understanding one, `+` makes it understand one
//! again after a second, `m` makes it ask for the mouse and `n` no more, `f` makes it write for
//! twelve seconds lines with addresses and paths, and Ctrl+C ends it.
//!
//! With `keys` it writes what Windows makes of each key instead: its number, its character and
//! which of Ctrl, Alt, Shift and the right Alt are held, into `keys.txt`. On the screen it names
//! the key as a person would. The key Q ends it.
//!
//! With `screen` it draws the whole screen, as an editor in a terminal does, on the second screen
//! that a terminal has for this. Enter ends it and brings the first one back.
//!
//! With `agent` it draws as an agent in a terminal does: numbered lines, and under them a box that
//! it draws again in place, also after a change of size. Enter adds ten lines. With `c` it takes
//! everything away after a change of size and writes it again, `w` goes to the whole screen, `b`
//! comes back.
//!
//! With `links` it makes two files in its folder and writes addresses and paths, as agents do and
//! as they must not be opened. After that it is as without a word.
//!
//! With `fails` it ends at once with code 1, as Claude Code does when it does not find the session
//! that it was asked for; with `fails-late` after five seconds.
//!
//! With `colours` it prints the 16 colours, as letters, pale and as grounds, and a text in Bulgarian.

use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};
use windows_sys::Win32::System::Console::{
    CONSOLE_SCREEN_BUFFER_INFO, ENABLE_PROCESSED_INPUT, ENABLE_VIRTUAL_TERMINAL_INPUT,
    GetConsoleScreenBufferInfo, GetStdHandle, INPUT_RECORD, KEY_EVENT, LEFT_ALT_PRESSED,
    LEFT_CTRL_PRESSED, RIGHT_ALT_PRESSED, ReadConsoleInputW, SHIFT_PRESSED, STD_INPUT_HANDLE,
    STD_OUTPUT_HANDLE, SetConsoleMode,
};

const VK_SHIFT: u16 = 16;
const VK_MENU: u16 = 18;
const VK_NUMPAD0: u16 = 96;
const VK_NUMPAD9: u16 = 105;
const BEGIN: &str = "\x1b[200~";
const END: &str = "\x1b[201~";

fn say(text: &str) {
    let mut out = std::io::stdout();
    write!(out, "{text}\r\n").and_then(|()| out.flush()).expect("the console is there");
}

/// Takes from the front what is whole, and leaves the rest for the next time.
fn obey(got: &mut String) {
    loop {
        if let Some(rest) = got.strip_prefix(BEGIN) {
            let Some((text, after)) = rest.split_once(END) else { return };
            for line in text.split('\r') {
                say(&format!("| {line}"));
            }
            say(&format!("<pasted {}>", text.chars().count()));
            *got = after.into();
            continue;
        }
        if got.is_empty() || BEGIN.starts_with(got.as_str()) {
            return;
        }
        match got.remove(0) {
            '\r' => say("<Enter>"),
            '-' => say("\x1b[?2004l<paste off>"),
            'm' => say("\x1b[?1000h\x1b[?1006h<mouse on>"),
            'n' => say("\x1b[?1000l\x1b[?1006l<mouse off>"),
            'f' => flood(),
            '+' => {
                std::thread::sleep(Duration::from_secs(1));
                say("\x1b[?2004h<paste on>");
            }
            _ => {}
        }
    }
}

/// A thousand lines in a second, as a tool that lists what it found.
fn flood() {
    let from = Instant::now();
    let mut n = 0;
    while from.elapsed() < Duration::from_secs(12) {
        let lines: Vec<_> = (n..n + 20)
            .map(|n| format!("{n} https://example.com/a/{n}?b=c#d src/App.svelte:{n}:7 и текст"))
            .collect();
        say(&lines.join("\r\n"));
        n += 20;
        std::thread::sleep(Duration::from_millis(n).saturating_sub(from.elapsed()));
    }
    say("<flood over>");
}

/// The names are made up: `example.com` and the like belong to nobody.
fn links() {
    let here = std::env::current_dir().expect("the folder is there");
    for (folder, file) in [("src", "App.svelte"), ("Нова папка", "бележки 1.md")] {
        std::fs::create_dir_all(folder).expect("the folder can be written in");
        std::fs::write(here.join(folder).join(file), "пробен файл\n".repeat(60))
            .expect("the folder can be written in");
    }
    let here = here.display();
    let marked =
        |address: &str, words: &str| format!("\x1b]8;;{address}\x1b\\{words}\x1b]8;;\x1b\\");
    let long = "дълъг-адрес/".repeat(4) + &"long-address/".repeat(16);
    for line in [
        "Задръж Ctrl и мини с мишката над редовете.".into(),
        "● Прочетох https://example.com/docs/start?lang=bg#top.".into(),
        "● Update(src/App.svelte:42:7)".into(),
        format!("● Дълъг: https://example.com/{long}край"),
        "● С кирилица: https://пример.example/път".into(),
        format!("● Зад думи: {}", marked("https://example.org/real?x=1", "документацията")),
        format!(
            "● Зад друг адрес: {}",
            marked("https://example.net/other", "https://example.com/known")
        ),
        "● Edited Нова папка/бележки 1.md (+3 -1)".into(),
        format!("● File \"{here}\\src\\App.svelte\", line 12"),
        format!(
            "● Файл като връзка: {}",
            marked(&format!("file:///{here}/src/App.svelte"), "src\\App.svelte")
        ),
        String::new(),
        "Следващите не се отварят:".into(),
        format!("○ {}", marked("file:///C:/Windows/win.ini", "настройките")),
        format!("○ {}", marked("javascript:alert(1)", "натисни")),
        format!("○ {}", marked("file:///C:/Windows/win.ini", "https://example.com/not-this")),
        "○ file:///C:/Windows/win.ini".into(),
        "○ https://name:word@example.com/".into(),
        "○ src/none.md".into(),
        "○ ..\\outside.txt".into(),
        "○ link-out\\outside.txt".into(),
    ] {
        say(&line);
    }
}

/// The name of a key as it is written in a list of shortcuts, or what it writes.
fn named(number: u16, sign: u16, state: u32) -> String {
    let (ctrl, alt) = (state & LEFT_CTRL_PRESSED != 0, state & LEFT_ALT_PRESSED != 0);
    let letter = char::from_u32(u32::from(sign)).filter(|c| !c.is_control());
    let key = match number {
        8 => "Backspace".into(),
        13 => "Enter".into(),
        27 => "Esc".into(),
        32 => "интервал".into(),
        37 => "наляво".into(),
        38 => "нагоре".into(),
        39 => "надясно".into(),
        40 => "надолу".into(),
        46 => "Delete".into(),
        112..=123 => format!("F{}", number - 111),
        48..=57 | 65..=90 if ctrl || alt => char::from(number as u8).to_string(),
        _ => letter.map_or_else(|| format!("клавиш {number}"), String::from),
    };
    if !ctrl && !alt {
        return key;
    }
    let shift = if state & SHIFT_PRESSED != 0 { "Shift+" } else { "" };
    format!("{}{}{shift}{key}", if ctrl { "Ctrl+" } else { "" }, if alt { "Alt+" } else { "" })
}

fn keys() {
    let mut file = std::fs::File::create("keys.txt").expect("the folder can be written in");
    // SAFETY: the handle is the console's own, and zero is a valid record.
    let (input, mut record) =
        unsafe { (GetStdHandle(STD_INPUT_HANDLE), std::mem::zeroed::<INPUT_RECORD>()) };
    // SAFETY: as above. Ctrl+C is a key like the others now.
    unsafe { SetConsoleMode(input, 0) };
    say("<ready>");
    loop {
        let mut count = 0;
        // SAFETY: there is room for one record, and the kind says which of its forms it has.
        let key = unsafe {
            ReadConsoleInputW(input, &mut record, 1, &mut count);
            if u32::from(record.EventType) != KEY_EVENT {
                continue;
            }
            record.Event.KeyEvent
        };
        // SAFETY: both forms of the character are plain numbers.
        let sign = unsafe { key.uChar.UnicodeChar };
        // A sign that the layout does not have comes when its Alt is let go.
        // Ctrl, Alt and Shift alone are no key of their own, nor are the digits of a sign that is
        // made with Alt and the number pad.
        let number = key.wVirtualKeyCode;
        let alone = sign == 0
            && ((VK_SHIFT..=VK_MENU).contains(&number)
                || (VK_NUMPAD0..=VK_NUMPAD9).contains(&number));
        if alone || (key.bKeyDown == 0 && number != VK_MENU) {
            continue;
        }
        let held = |which, name| if key.dwControlKeyState & which != 0 { name } else { "" };
        let (ctrl, alt) = (held(LEFT_CTRL_PRESSED, " ctrl"), held(LEFT_ALT_PRESSED, " alt"));
        let (shift, right) = (held(SHIFT_PRESSED, " shift"), held(RIGHT_ALT_PRESSED, " altgr"));
        let line = format!("{number} {sign}{ctrl}{alt}{shift}{right}");
        writeln!(file, "{line}").expect("the file can be written");
        say(&format!("{:<14}<{line}>", named(number, sign, key.dwControlKeyState)));
        if sign == u16::from(b'Q') && alt.is_empty() {
            return;
        }
    }
}

fn colours() {
    const NAMES: [&str; 8] =
        ["черно", "червено", "зелено", "жълто", "синьо", "лилаво", "циан", "бяло"];
    say("\x1b[1mЩъркелът ѝ каза: „Ю“ № 5 — €\x1b[0m");
    say("Обикновен текст, \x1b[1mудебелен\x1b[0m, \x1b[2mблед\x1b[0m и \x1b[7mобърнат\x1b[0m.");
    for (n, name) in NAMES.iter().enumerate() {
        say(&format!(
            "\x1b[{}m{name:<9}\x1b[{}m ярко {name:<9}\x1b[0m \x1b[2;{}mблед\x1b[0m \x1b[2;{}mблед\x1b[0m \x1b[{}m    \x1b[{}m    \x1b[0m",
            30 + n,
            90 + n,
            30 + n,
            90 + n,
            40 + n,
            100 + n
        ));
    }
    say("\x1b[32m+ добавен ред\x1b[0m  \x1b[31m- махнат ред\x1b[0m  \x1b[33mвнимание\x1b[0m");
    say("<ready>");
    // It stays as it is until it is ended; what is typed is not used.
    let _ = std::io::stdin().read_to_end(&mut vec![]);
}

fn screen() {
    say("ред от преди целия екран");
    say("\x1b[?1049h\x1b[2J\x1b[H\x1b[7m Програма на цял екран \x1b[0m");
    for n in 2..=8 {
        say(&format!("\x1b[{n};1H\x1b[38;2;200;90;30m{n}\x1b[0m │ ред на екрана 漢字 🙂"));
    }
    say("\x1b[10;1H<screen>");
    let _ = std::io::stdin().read_line(&mut String::new());
    say("\x1b[?1049l<back>");
}

/// Columns and rows of the screen.
fn size() -> (i16, i16) {
    // SAFETY: the handle is the console's own, and zero is a valid record.
    let window = unsafe {
        let mut info: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
        GetConsoleScreenBufferInfo(GetStdHandle(STD_OUTPUT_HANDLE), &mut info);
        info.srWindow
    };
    (window.Right - window.Left + 1, window.Bottom - window.Top + 1)
}

fn agent() {
    /// From the end of the box to its first row, and everything from there on away.
    const BOX_AWAY: &str = "\x1b[3A\r\x1b[J";
    let draw = |text: String| {
        let mut out = std::io::stdout();
        write!(out, "{text}").and_then(|()| out.flush()).expect("the console is there");
    };
    let line = |n: u32| {
        format!("n{n} \x1b[36mред на агента\x1b[0m {}\r\n", "ю".repeat(n as usize % 9 * 20))
    };
    let bar = "─".repeat(40);
    let field = |(columns, rows): (i16, i16)| {
        format!("{bar}\r\n> поле {columns}x{rows}\r\n{bar}\r\n  състояние")
    };
    let whole = |(columns, rows): (i16, i16)| {
        format!("\x1b[2J\x1b[Hцял екран {columns}x{rows}\x1b[{rows};1Hнай-долу\x1b[3;5H")
    };
    // SAFETY: the handle is the console's own.
    unsafe { SetConsoleMode(GetStdHandle(STD_INPUT_HANDLE), ENABLE_PROCESSED_INPUT) };
    let (keys, pressed) = channel();
    std::thread::spawn(move || {
        for byte in std::io::stdin().lock().bytes().map_while(Result::ok) {
            if keys.send(byte).is_err() {
                return;
            }
        }
    });
    let (mut lines, mut at, mut other, mut clears) = (0, size(), false, false);
    draw(field(at));
    loop {
        match pressed.recv_timeout(Duration::from_millis(30)) {
            Ok(b'\r') if !other => {
                let more: String = (lines + 1..=lines + 10).map(line).collect();
                lines += 10;
                draw(format!("{BOX_AWAY}{more}{}", field(at)));
            }
            Ok(b'c') => clears = true,
            Ok(b'w') if !other => {
                other = true;
                draw(format!("\x1b[?1049h{}", whole(at)));
            }
            Ok(b'b') if other => {
                other = false;
                draw("\x1b[?1049l".into());
            }
            Ok(_) => {}
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) if at == size() => {}
            Err(RecvTimeoutError::Timeout) => {
                at = size();
                draw(if other {
                    whole(at)
                } else if clears {
                    let all: String = (1..=lines).map(line).collect();
                    format!("\x1b[2J\x1b[3J\x1b[H{all}{}", field(at))
                } else {
                    format!("{BOX_AWAY}{}", field(at))
                });
            }
        }
    }
}

fn fails(after: Duration) -> ! {
    say("\x1b[31mГрешка:\x1b[0m няма такъв разговор: 00000000-0000.");
    say("Помощната програма приключва с код 1.");
    std::thread::sleep(after);
    std::process::exit(1)
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("keys") => return keys(),
        Some("colours") => return colours(),
        Some("screen") => return screen(),
        Some("agent") => return agent(),
        Some("links") => links(),
        Some("fails") => fails(Duration::ZERO),
        Some("fails-late") => fails(Duration::from_secs(5)),
        _ => {}
    }
    // SAFETY: the handle is the console's own.
    unsafe {
        let mode = ENABLE_PROCESSED_INPUT | ENABLE_VIRTUAL_TERMINAL_INPUT;
        SetConsoleMode(GetStdHandle(STD_INPUT_HANDLE), mode);
    }
    let file = OpenOptions::new().create(true).append(true).open("pasted.txt");
    let mut file = file.expect("the folder can be written in");
    say("\x1b[?2004h<ready>");
    let mut input = std::io::stdin().lock();
    let (mut bytes, mut got) = ([0; 8192], String::new());
    let mut rest = vec![];
    while let Ok(count @ 1..) = input.read(&mut bytes) {
        file.write_all(&bytes[..count]).expect("the file can be written");
        rest.extend_from_slice(&bytes[..count]);
        // A letter can be cut in two by the end of a piece.
        let whole = match std::str::from_utf8(&rest) {
            Ok(text) => text.len(),
            Err(e) => e.valid_up_to(),
        };
        got.push_str(std::str::from_utf8(&rest[..whole]).expect("just checked"));
        rest.drain(..whole);
        obey(&mut got);
    }
}
