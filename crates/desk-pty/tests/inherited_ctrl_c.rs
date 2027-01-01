//! A parent that was itself started with Ctrl+C switched off. Alone in its file: the
//! setting belongs to the whole process.

mod common;

use common::Run;
use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;

#[test]
fn an_interrupt_arrives_even_if_the_parent_ignores_them() {
    // SAFETY: changes one setting of this test process.
    assert_ne!(unsafe { SetConsoleCtrlHandler(None, 1) }, 0);
    let mut run = Run::ready(&[]);
    run.session.interrupt().unwrap();
    run.until("<interrupt 1>");
    run.session.interrupt().unwrap();
    run.until("<interrupt 2>");
}
