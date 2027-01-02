# desk-costs: what each project costs

The Rust half of „Колко струва“. `Costs` is told what the conversations say of themselves and keeps, by day, how long each project was worked on, by which sessions, and the tokens and the money of each model. It knows no window and no names, asks no service for anything and reads no file of a profile.

```powershell
cargo test
```

| Path | Holds |
|---|---|
| `src/form.rs` | What stands in `project-costs.json` |
| `src/sum.rs` | One sum, and how a later one is compared with an earlier one |
| `src/costs.rs` | What is added and when, the writing, the erasing, the days that are kept |
| `tests/costs.rs` | Made-up conversations and days |

**What holds**

- A part that is not known is missing in the file. It is never 0.
- A program says the total of its conversation, not what is new. What is new is the difference from the last total, by conversation and by counter; a smaller one is of a new beginning. How far was counted is kept for each conversation of a session, so neither a restart nor a way back to an earlier one counts anything twice. A price that goes away and comes back is counted from where it was. An older copy of a conversation, after a sudden end, is no new beginning.
- When nobody knows what of a total was counted before, only the last turn is counted and the row says that it is the least. What OpenCode had spent before stands without a day.
- `sent` and `whole` are not added up: the second holds what is sent again at each step.
- The hours of a day come from `desk-day`, which keeps 14 days; here they stay 31. Two sessions side by side give a project no more time than has passed.
- A task for a helper is counted once, by its number, also after the clock was put back. One whose program ended before it did counts as not known, with the most that it can have cost.
- A removed project takes its rows with it. Those of a removed session stay.
- A file that does not open is put aside; one of a later version is neither read nor changed.
- **No name of a project, a session or a person, no text, no path and no email.**
