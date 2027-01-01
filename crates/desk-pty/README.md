# desk-pty: a program inside a Windows pseudo-console

The Rust half of the terminal of Project Desk. It starts a program with exactly the folder, arguments and variables it is given, passes keys in and screen output out, and ends the program together with everything it started. It has no window and depends on nothing in `project-desk/app/`.

## Build and test

In PowerShell, in this folder. Rust 1.92 or newer and the C++ build tools are needed.

```powershell
cargo test
```

The tests start real programs in real consoles and take 20 to 40 seconds, and longer on a busy computer. They wait for as long as something goes on, and fail after 20 seconds in which nothing was written and nothing worked: `Waiting` in `tests/common/mod.rs`. The last test file looks for helper programs that were left running. `cargo` writes into `target/`, which can be deleted at any time.

## Use

```rust
let (session, events) = desk_pty::Session::start(&desk_pty::Start {
    program,    // full path of an .exe
    arguments,  // Vec<OsString>, without the program itself
    folder,     // full path
    variables,  // Vec<(OsString, OsString)>: all of them, nothing is added
    size: desk_pty::Size { columns: 120, rows: 30 },
})?;
session.write("ls\r".as_bytes())?;
for event in events {
    match event {
        desk_pty::Event::Output(bytes) => { /* to the screen, as bytes */ }
        desk_pty::Event::Ended(state) => { /* always the last one */ }
    }
}
```

| Call | What it does |
|---|---|
| `write(bytes)` | Keys or pasted text, as UTF-8 |
| `resize(size)` | The program inside sees the new size |
| `interrupt()` | Ctrl+C. The program may ignore it |
| `end()` | Ends the program and everything it started, without asking |
| `state()`, `wait(time)` | `Alive`, `Ended(code)` or `Unknown`; asked of Windows each time |
| `running()` | How many processes of the session are running |
| `process_id()` | The number of the program in Windows |
| `holds(process)` | Whether a process is the program or anything that it started, also in a group that was made inside this one: `IsProcessInJob`, asked now. No when Windows gives no answer. It takes an open handle and not a number, which can go to another process |
| dropping the session | The same as `end()` |

Read the events or drop the receiver. If you do neither, a program with much output stands still.

**When the end is told.** At once, when the program has ended and the console has closed. Something that the program started can hold the console open:

- One that does not go when the console tells it to: Windows ends it after five seconds, and then the end is told.
- One that joined the console while it was closing, because it had hardly started: nobody tells it to go. The end is told when nothing has come from the console for six seconds (`REST`), and `running()` counts what is left. As long as it writes, what it writes is passed on, and the end waits. `end()` ends it, or dropping the session.

## Files

| Path | Holds |
|---|---|
| `src/command.rs` | What may be started: the checks, the quoting of arguments, the list of variables |
| `src/win.rs` | The calls into Windows, and all the `unsafe` code |
| `src/session.rs` | A session: its threads, its events, its state |
| `src/bin/helper.rs` | The program the tests run inside the console. Not part of the product |
| `tests/` | The tests with real processes |
