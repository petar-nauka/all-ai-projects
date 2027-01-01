# The page „Денят“

What the sessions did on a day, by project: how long and how many turns, what was accepted, how many files changed. The record is made and counted in Rust ([desk-day](../../crates/desk-day/README.md)); this part shows it, and the window gives it a program behind it (`Bridge` in `src/day.svelte.ts`) and the names. The texts are in `src/words.ts`, in both languages, by the rules of [words/both.ts](../../words/both.ts).

| Path | Holds |
|---|---|
| `src/day.svelte.ts` | The day that is shown, the way from day to day, the questions to Git, and the page as plain text |
| `src/DayPage.svelte` | The page |
| `src/Story.svelte` | The text for an account of the day, whole, before it goes into the field of a session |
| `scripts/` | The tests: `npm test`. `npm run check` reads the types |

- The hours are those of the sessions. The page says so, and so does each text that is made of it.
- Git is asked about one project after another, only for those on the page, only while the window is before the eyes, and not again each minute. A page that is left, or another day, gives the question up. Each answer has an end: [`day.rs`](../../app/src-tauri/src/day.rs).
- Of an earlier day only the commits are shown: which of its files were changed again since is not known.
- „Край на деня“, on today alone, opens the page of the window that says whether each session has written down where it is: `app/src/lib/ending`. This page says nothing of records.
- The account goes with the project of the chosen session alone; the others only with a tick. Nothing is sent from here.
