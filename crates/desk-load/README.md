# desk-load: what each session takes of the computer

For „Процеси“ in the lowest line of Project Desk. The caller gives the groups of Windows (jobs) in which the sessions run; the library asks Windows once for all processes and says how much memory and processor each group takes, what belongs to the window itself, and how the whole computer stands. It writes nothing, and starts, ends or changes nothing.

```rust
let mut loads = Loads::default();
let load = loads.read(std::process::id(), &groups)?; // the first one has no share of the processor
let load = loads.read(std::process::id(), &groups)?; // after some seconds: the share between the two
loads.forget();                                      // nobody looked for a while: begin anew
```

- **Memory** is what only this process holds in RAM now (the private working set), so a sum counts nothing twice and leaves out what several share. `asked` is what it asked Windows for. Windows takes memory back from a program that rests.
- **The processor** is a share of the whole computer, from 0 to 1. For a group it is read from the group, which also counts programs that have ended; for the window, from each process that lives.
- **A process is counted once,** in the first group that names it.
- **`seconds`:** a Claude Code that lives below another one in the same group, or was left alone there, for 10 seconds or more (`Loads::before_a_stop` takes a younger one too); the same for Codex below Codex. It can be the one that runs the background sessions of a whole account. Nobody can say it for sure: the row is only kept apart.
- **`left`:** what still runs and was not in the group when the first work of the session began (`Group::before_work`): a server that the work started, for example. `None` when something more runs and it is not known whether it was there: Windows gave no answer at the first work, or says nothing of the file of a program. `seconds` is silent about such a program: no such one was seen in a group of ours. A server of Claude Code itself that begins again after the first work counts too.
- **Not seen:** what is done for a session by a program that was running before it, such as Docker or WSL.
- Three numbers are read from a part of `SYSTEM_PROCESS_INFORMATION` that Windows does not document. The test `the_numbers_are_those_that_windows_documents` holds them to the documented calls.

`cargo test` tries it, with programs of a known size. `cargo test --release --lib -- --ignored --nocapture` measures one question.
