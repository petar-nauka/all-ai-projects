//! The side of the small programs: Claude Code runs them, and waits for them.

use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::sync::mpsc::channel;
use std::time::Duration;

const ERROR_PIPE_BUSY: i32 = 231;
/// The other side may learn who this is, and may not act in this name.
const SECURITY_IDENTIFICATION: u32 = 0x0001_0000;

/// Does this work and ends the program with 0, also when the work hangs: whatever holds it up,
/// Claude Code is not held up longer than [`LONGEST`](crate::LONGEST).
pub fn end_in_time(work: impl FnOnce() -> Option<()> + Send + 'static) -> ! {
    let (done, finished) = channel();
    std::thread::spawn(move || {
        work();
        let _ = done.send(());
    });
    let _ = finished.recv_timeout(crate::LONGEST);
    std::process::exit(0);
}

/// Hands one line to Project Desk and waits until it is heard. `None` when nobody is there.
pub fn hand_over(pipe: &str, line: &str) -> Option<()> {
    let mut pipe = loop {
        let mut way = OpenOptions::new();
        match way.read(true).write(true).security_qos_flags(SECURITY_IDENTIFICATION).open(pipe) {
            Ok(pipe) => break pipe,
            // Others are being heard. The program ends by itself if it lasts.
            Err(e) if e.raw_os_error() == Some(ERROR_PIPE_BUSY) => {
                std::thread::sleep(Duration::from_millis(2));
            }
            // Project Desk is not there.
            Err(_) => return None,
        }
    };
    pipe.write_all(format!("{line}\n").as_bytes()).ok()?;
    pipe.read_exact(&mut [0]).ok()
}
