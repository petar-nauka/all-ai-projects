# desk-claude-state: what a Claude Code session is doing

The Rust half that tells Project Desk whether a Claude Code session in a terminal works, waits for the user, is done or has failed. Claude Code says it itself: at its own events ("hooks") it runs the small program `desk-claude-event`, which hands the event over a pipe to this library. There is no window here, and nothing depends on `project-desk/app/`.

- Nothing is written into the folder of an account: the hooks are an argument of the one start.
- No text of a conversation is passed on or kept. Of the files that the tools wrote, only the names are.
- The small program says nothing to Claude Code, so it never answers a request for permission.

## Build and test

In PowerShell, in this folder. Rust 1.101 or newer and the C++ build tools are needed.

```powershell
cargo test
```

The tests take 10 to 20 seconds. They use a stand-in, never the real Claude Code. `cargo` writes into `target/`, which can be deleted at any time.

## Use

```rust
// Once, when Project Desk starts. `program` is the full path of desk-claude-event.exe.
let (listener, changes) = desk_claude_state::Listener::new(program)?;

// Before each start of Claude Code. The version decides which events can be asked for.
let hearing = listener.expect(Some(&session_id), (2, 1, 280))?;
arguments.extend(hearing.arguments); // --settings {…}
variables.extend(hearing.variables); // none today

// On a thread of its own.
for change in changes {
    // change.ticket == hearing.ticket, change.standing.state
}

// When Windows says that the process is gone.
listener.ended(&hearing.ticket);
```

| Call | What it does |
|---|---|
| `expect(conversation, version)` | A new ticket for one start, and what that start needs. The state is `NotKnown` |
| `standing(ticket)` | The state now, since when, the last event, the number of the conversation and its folder |
| `expect_with(conversation, version, limits)` | The same. With `limits` the start also gets a status line of ours: see below |
| `wrote(ticket, since)` | The files that the tools of a start were to write since then, for „Край на деня“: `Write`, `Edit` and `NotebookEdit` in `PostToolBatch`, the last 200. Whether each was written is to be seen on the disk. A file that a command wrote is not among them |
| `limits()` | What the starts say of the limits of their accounts, once: the second time there is nothing |
| `ended(ticket)` | The process is gone. A reason that Claude Code gave before stays |
| `forget(ticket)` | Later events of this start count as a stranger's |
| `counts()` | Events of strangers, lines that are not valid, events that are not known |
| dropping the listener | Closes the pipe. The small program then ends at once |

| State | When |
|---|---|
| `NotKnown` | Nothing was heard. That the process is alive says nothing |
| `Ready` | Open, and nothing was asked of it yet |
| `Works` | |
| `Waits { what, more }` | For a permission (with the tool), an answer, a plan, a question of an MCP server, or something not named |
| `Over { how, background }` | The turn is over: done, interrupted, or its end was not told and it is idle now |
| `Failed { why }` | The turn ended with an error, for example `rate_limit` |
| `Ended { why }` | The session is closed |

Know a session by its ticket, not by the number of the conversation: that number changes after `/clear`.

## How much of the limits is used

Claude Code in a terminal tells it to one program only: the command of its status line, since 2.1.80, after the first answer in a session and only for an account with a subscription ([statusline](https://code.claude.com/docs/en/statusline), "Available data", read on 2026-12-30). So a start that was made with `expect_with(…, true)` gets a `statusLine` beside the hooks, and `desk-claude-limits` hands over the percent and the hour of the two windows, `five_hour` and `seven_day`, and nothing else. What it costs: a status line that the person has set for Claude Code is not seen in that session.

- It prints nothing, so the line stays empty, and it ends with 0, at the latest after 2 seconds.
- Claude Code gives the command to Git Bash, and without it to PowerShell. No form of a path with a space in it means the same in both, so the program is named without its folder, and **its folder has to be on the PATH of the session**. It is a console program, because PowerShell does not wait for one of the other kind.
- The status line is run again at many a change, with the same numbers. Whoever keeps them decides what is news.

## Files

| Path | Holds |
|---|---|
| `src/settings.rs` | The events that are asked for, and the argument for a start |
| `src/message.rs` | What is taken from an event and passed on, and nothing else |
| `src/board.rs` | From the events to the states |
| `src/listener.rs` | The pipe on the side of Project Desk |
| `src/win.rs` | The calls into Windows, and all the `unsafe` code of the library |
| `src/bin/event.rs` | `desk-claude-event`, the small program that Claude Code runs. It ships beside Project Desk |
| `src/limits.rs` | What is taken from what the status line is given, and its command |
| `src/hand_over.rs` | What the two small programs do in the same way: hand over a line, and end in time |
| `src/bin/limits.rs` | `desk-claude-limits`, the status line. It ships in a folder that goes on the PATH |
| `src/bin/stand_in.rs` | Plays Claude Code for the tests. Not part of the product |
| `tests/common/events.json` | One example of every event of Claude Code 2.1.280, and `Interrupt` of 2.1.335 |

After an update of Claude Code, compare its page on hooks with `events.json` and with `EVENTS`.
