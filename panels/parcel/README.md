# The project file

The pages „Запази проекта“, „Вземи проект“ and „Провери копието“, and what is said at the start after a bringing that was cut. The file and the rules are in [desk-parcel](../../crates/desk-parcel/README.md), which also says what the file holds and what not. The pages depend on nothing in `project-desk/app/`. The real window uses them: its side is `app/src-tauri/src/parcels.rs` and `app/src/lib/room.svelte.ts`.

| Path | Holds |
|---|---|
| `src/` | The pages: `Save.svelte`, `Bring.svelte` (also checks a copy), `Resumed.svelte`; `words.ts` has every word, `bridge.ts` the commands |
| `bridge/` | A Tauri plugin between the pages and the library. `src/desk.rs` works without a window |
| `trial/` | A small window only for trying them: two made-up computers and a disk between them. No part of the product |
| `scripts/` | `*.test.mjs` are the tests; `trial.mjs` works in the built trial window; `window.mjs` opens and drives it |

Their sizes in the looks are in [theme/looks/panels/parcel](../../theme/looks/panels/parcel/README.md).

## Build, test, try

In PowerShell, in this folder. Needed: Node with npm, Rust from 1.101, the C++ build tools, WebView2, Git.

| Command | What it does |
|---|---|
| `npm ci` | Gets the packages named in the lock file, the same as those of the other panels |
| `npm test` | The words, the buttons, and that the pages and the bridge write no log |
| `npm run check` | Checks the TypeScript and Svelte code |
| `cargo test -p desk-parcel-bridge` | What the pages are told and what they may do |
| `npm run app:build` | Builds the trial window into `target/release/` |
| `npm run trial -- [folder for pictures]` | Works in the built window. The window is on a desktop of Windows that is not shown, through the launcher in `project-desk/quiet`, which has to be built first |

By hand, `desk-parcel-trial.exe` opens the real dialogs of Windows, and its data are in `%LOCALAPPDATA%\Project Desk Parcel Trial`. With `DESK_PARCEL_TRIAL_DIR`, a folder for one start, no dialog opens: the answers are played. The clipboard is a stand-in in both cases, and the window shows what is in it. „Диск“ plays a slow disk, a full one, one that takes no file over 4 GB, one that is pulled out, and a sudden end of the program while a file comes in.

**How a new trial waits.** As in the terminal panel, with the same [wait.mjs](../terminal/scripts/wait.mjs): it gives `check` the question and not the answer. It never reads after a pause of a fixed length, and ends with `finish(number)`. `npm test` fails at a script that does otherwise.

## Taking it into the real window

By path, as the other panels. `rfd` comes with it, which the window already has.

```rust
use desk_parcel_bridge::{ParcelDesk, WindowsClipboard, WindowsDialogs, init};

// `parcels` gives the library with the data folder; `host` is the program with its database.
let desk = ParcelDesk::new(parcels, host, WindowsDialogs::over(app.handle().clone(), "main"), WindowsClipboard);
app.handle().plugin(init(desk))?;
```

```svelte
<ResumedPage ready={showTheProjects} />
{#if saves}<SavePage project={saves.number} name={saves.name} note={notSaved} {writes} close={() => (saves = undefined)} />{/if}
{#if brings}<BringPage {before} {changes} {came} {open} close={() => (brings = false)} />{/if}
```

- **`Host` is what the window has to write.** The projects; the rows of one, for a file; every account that is here, which of them may be given to a session whose own is not here, and every email that has to stay out; whether texts are kept; which session of a project runs; `hold`; and the two calls of the database, `find` and `write`. `write` is one transaction or nothing. The names that it gets come from a file: it checks them as typed ones.
- **`homes()` says where the folders of the accounts of Claude Code are.** It is asked only after he set the tick for its records, also for how many and how large they are, and for a file that has some. The answer is a list of paths; nothing in them is opened for it.
- **`hold(project)` says that a file comes into this project.** What it gives back is dropped when that is over: also when he closes the page, when the page is loaded again and when the work breaks. Until then the window starts nothing in the project.
- **`before(project)` is asked before something is looked for in a project of the list.** The window writes and lets go what it holds of it, or it would write it later over what came. With no as an answer nothing has changed.
- **`writes(yes)` and `changes(name)`** say what an end of the program would cut: a file that is being written, and a project that is being changed. `note` is what the window has to say of what goes in, such as a text that is not saved.
- **`ResumedPage` comes before the projects,** and they are shown when it calls `ready`. When there is nothing to say it calls at once. After a bringing that was finished it gives the number of the project.
- **One `SavePage` at a time.** Folded, it is one line that takes its place in its parent, and the window goes on: the window decides where, so that it lies over no button. It must stay mounted while it is folded: taken away, it stops the work.
- **`BringPage` stays over the window while a project comes in.** Sessions go on behind it, but they cannot be looked at. `came(number)`: read the projects again. `open(number)`: he wants to see it.
- **The permission is `desk-parcel:default`,** and only for the page of the main window.
- **The window needs `.general_autofill_enabled(false)`,** as for the secrets: WebView2 must not remember what is typed.
- **When the program ends, the plugin clears a copied password** and stops what goes on, by itself, at `RunEvent::Exit`. It waits two seconds at most, so that half a file goes from the disk.

## What the pages may and may not do

- No path comes from a page. A place is chosen in a dialog of Windows and is kept on the Rust side; a page gives numbers and choices. The paths that it shows are only text.
- A new project does not come into the root of a disk, into the data folder, into a folder that holds it, or into the folder of another project. With files it comes only into an empty one.
- A made-up password goes to the page, because he has to see it and write it down. A typed one goes from the field to the library. Neither is kept after the page closes, and neither is in a log.
- When he says that a project with the same name is the same one, the page first says what the two have in common. Between two that look like strangers it chooses nothing from the file, „Назад“ is the first button, and Enter takes nothing.
- After something came into a project that was here, the page lists by name what is new, replaced, gone, or put beside the one here, and where the replaced lies: the files of the project in one ZIP, the texts of its sessions in another. It says how a file is put back; no button does it. The first step of „Вземи проект“ has one line that shows the newest ZIP from an earlier time, when there is one.
- The tick for the records of Claude Code is off each time and is remembered nowhere. It is shown when a session of Claude Code has a number, which the rows say. Setting it proposes a password; he may take that off.
- A conversation whose record came from another computer begins in „Разговор“, where the person approves. Its number is in `carried/came.json`: by it the window gives every start of it in a terminal `--permission-mode manual`, unless he chose otherwise in „Разговор“, and starts the first one without what was scheduled there. A goal comes back; no way to stop that is documented.
- Before the saving `note` says of each unsaved text whether it goes in. The window makes it with `unsavedWords` from what `draftsGo` answers, so the page and the library go by one rule for what looks like a key.
- A stop is heard within a tenth of a second, and nothing half made stays. „Провери копието…“ stands also in the first step of „Вземи проект“. After a sudden end while a file is written, one that ends in „.недовършен“ can stay on the disk.

## Known limits

- The dialog of Windows asks about writing over a file, although the library then takes a free name beside it.
- After a sudden end the page at the next start says that the bringing was finished or undone, and has no list of names.
- A project that is here without a mark gets the sessions of the file as new ones, beside those that it has.
- „Най-много“ is of what was counted when the page opened: a project that grows while the page is open makes a larger file. It is well above the real length, because it counts nothing as packed.
- The dialogs of Windows were not opened by a trial, and the clipboard of Windows was not touched.
