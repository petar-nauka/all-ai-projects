//! A program in a terminal that understands a paste (bracketed paste). What is pasted stands
//! on the screen and waits; only an Enter outside a paste sends it, here to nobody. A pasted
//! text that is sent begins a turn, and a line that was typed is obeyed as without a paste. When
//! its last line is `then <word>; <word>`, these words are obeyed after it, so that a text tells how
//! its own turn goes on while nobody types. The
//! word `exit` with an Enter ends the program; Ctrl+C interrupts the turn, and the program goes
//! on. Every byte that it gets is added to the record.

use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::Path;
use windows_sys::Win32::System::Console::{
    ENABLE_VIRTUAL_TERMINAL_INPUT, GetStdHandle, STD_INPUT_HANDLE, SetConsoleMode,
};

pub const RECORD: &str = "received.txt";
const BEGIN: &str = "\x1b[200~";
const END: &str = "\x1b[201~";
const CTRL_C: char = '\x03';

fn say(text: &str) -> std::io::Result<()> {
    let mut out = std::io::stdout();
    write!(out, "{text}")?;
    out.flush()
}

/// Shows what is whole in `got` and leaves the rest for the next time. `line` is what waits for
/// an Enter. Answers whether to go on.
fn take(
    got: &mut String,
    line: &mut String,
    pasted: &mut bool,
    obey: &mut impl FnMut(&str) -> std::io::Result<()>,
) -> std::io::Result<bool> {
    loop {
        if let Some(rest) = got.strip_prefix(BEGIN) {
            let Some((text, after)) = rest.split_once(END) else {
                return Ok(true);
            };
            say(&text.replace('\r', "\r\n"))?;
            let signs = text.chars().count();
            say(&format!(
                "\r\n[Поставени знаци: {signs}. Не е изпратено. Изпраща се с Enter.]\r\n"
            ))?;
            line.push_str(text);
            *pasted = true;
            *got = after.into();
            continue;
        }
        if got.is_empty() || BEGIN.starts_with(got.as_str()) {
            return Ok(true);
        }
        match got.remove(0) {
            '\r' if line == "exit" => return Ok(false),
            '\r' => {
                say("\r\n[изпратено]\r\n")?;
                let typed = std::mem::take(line);
                if std::mem::take(pasted) {
                    obey("work")?;
                    let last = typed.rsplit(['\r', '\n']).next().unwrap_or_default();
                    for word in last
                        .strip_prefix("then ")
                        .into_iter()
                        .flat_map(|w| w.split(';'))
                    {
                        obey(word.trim())?;
                    }
                } else if !typed.is_empty() {
                    obey(&typed)?;
                }
            }
            CTRL_C => {
                say("\r\n[прекъснато]\r\n")?;
                line.clear();
                *pasted = false;
                obey("stop")?;
            }
            letter if !letter.is_control() => {
                line.push(letter);
                say(letter.encode_utf8(&mut [0; 4]))?;
            }
            _ => {}
        }
    }
}

/// `obey` gets each line that was typed, and `work` for a text that was pasted.
pub fn run(
    record: &Path,
    mut obey: impl FnMut(&str) -> std::io::Result<()>,
) -> std::io::Result<()> {
    let mut record = OpenOptions::new().append(true).open(record)?;
    // SAFETY: the handle is the console's own, and nothing else in this program changes it.
    unsafe {
        SetConsoleMode(
            GetStdHandle(STD_INPUT_HANDLE),
            ENABLE_VIRTUAL_TERMINAL_INPUT,
        );
    }
    say("\x1b[?2004h[takes a paste]\r\n")?;
    let mut input = std::io::stdin().lock();
    let (mut bytes, mut rest) = ([0; 8192], vec![]);
    let (mut got, mut line, mut pasted) = (String::new(), String::new(), false);
    while let count @ 1.. = input.read(&mut bytes)? {
        record.write_all(&bytes[..count])?;
        rest.extend_from_slice(&bytes[..count]);
        // A letter can be cut in two by the end of a piece.
        let whole = std::str::from_utf8(&rest).map_or_else(|e| e.valid_up_to(), str::len);
        got.push_str(&String::from_utf8_lossy(&rest[..whole]));
        rest.drain(..whole);
        if !take(&mut got, &mut line, &mut pasted, &mut obey)? {
            break;
        }
    }
    Ok(())
}
