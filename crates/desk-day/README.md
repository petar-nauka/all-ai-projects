# desk-day: the record of a day

The Rust half of „Денят“. `Recorder` is told how the sessions stand after each change and writes the changes in a file for each day; `count` makes the sums of a day from its lines. It knows no window and no names. The clock comes from outside.

```powershell
cargo test
```

| Path | Holds |
|---|---|
| `src/clock.rs` | The calendar, and the midnights of the clock of Windows |
| `src/record.rs` | What is written and when, the switch, the erasing, the days that are kept |
| `src/count.rs` | The sums: by session, and by project the time in which at least one of its sessions worked |
| `tests/days.rs` | Whole days with a made-up clock |

**In the file** `2026-12-31.jsonl`, one line for each change: `t` is the hour in milliseconds since 1970 in universal time, `s` and `p` the numbers of the session and of the project, `is` the state. `w` is a word of the window itself: `start`, `end`, `alive`, `off`, `here`. **No name, no text, no path and no email.**

**What holds**

- Only what was seen is counted. While a session works, waits or runs there is a sign each minute; more than two minutes without one are a gap: the computer slept, or the program ended suddenly.
- A turn goes from the message of the user to its end, with the waiting in between counted apart. It counts in the day in which it ended; its time is divided at midnight.
- Two sessions side by side give a project no more time than has passed.
- A clock that is set back breaks an interval; nothing negative is counted.
- The switch holds at once, also for what is under way, and stays over a restart: the file `off`. While it is off nothing is written.
- `erase` takes every day away, with today. With the switch on, the record begins again from that moment.
- 14 days are kept, with today. How long each session worked on a day goes on in `desk-costs`, for 31 days; erasing takes both.
- A line that cannot be read is passed over, and `damaged` says so.
