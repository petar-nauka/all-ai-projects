# The keys

The list of the commands of Project Desk with the key of each, the answer to "which command does this press mean", and the page „Клавиши“, on which a command gets another key. It depends on nothing in `project-desk/app/` and on no other panel.

**It keeps nothing.** The window gives the list and the value with what was changed, and gets the next value back; no file is read or written, so there is no Rust library. The main window and its panels hear and tell every key through it. The page alone is tried in its own trial window, in all nine looks; the whole of it in the main window by `npm run trial:keys` in `project-desk/app/`.

| Path | Holds |
|---|---|
| `src/` | The part. `keys.ts` holds every rule and needs no page; `commands.ts` is the list of the commands of the program; `force.svelte.ts` has the keys that are in force; `late.ts` says whether something that comes late may still take the keyboard; `KeysPage.svelte` is the page; `words.ts` holds every word in both languages, also the names of the commands and why a key is refused |
| `trial/` | A small window only for trying it. `src/today.ts` makes up the list of a newer program. No part of the product |
| `scripts/` | `*.test.mjs` are the tests; `trial.mjs` works in the built trial window; `real.mjs` does a few steps with the keyboard of Windows (`real.ps1` presses it); `window.mjs` opens and drives the window |

## Build, test, try

In PowerShell, in this folder. Needed: Node with npm, Rust from 1.101, the C++ build tools, WebView2.

| Command | What it does |
|---|---|
| `npm ci` | Gets the packages named in the lock file, the same as those of the projects panel |
| `npm test` | The rules, the words, the buttons, the time of one call, and the list against the sources of the window and of the other panels |
| `npm run check` | Checks the TypeScript and Svelte code |
| `npm run app:build` | Builds the trial window into `target/release/` |
| `npm run trial` | Works in the built window, a little over a minute, and looks at the page in the nine looks, light and dark. A folder after `--` gets the pictures. The window is on a desktop of Windows that is not shown, through the launcher in `project-desk/quiet`, which has to be built first. `DESK_QUIET_SHOW=1 npm run trial -- --seen` shows it |
| `node scripts/real.mjs` | The keyboard of Windows. **Not run while the user is at the computer.** It takes the keyboard for some seconds, so it does nothing when somebody used the computer in the last three minutes, and stops when another window has the keyboard |

The trial window keeps its changes in the storage of its own page, in `%LOCALAPPDATA%\Project Desk Keys Trial`. `DESK_KEYS_TRIAL_DIR` names another folder, for one start.

**How a new trial waits.** As in the terminal panel, with the same [wait.mjs](../terminal/scripts/wait.mjs): it gives `check` the question and not the answer, and the question is asked again until the answer is right or a minute has passed. `w.until("…")` does so for something on the page. It never reads after a pause of a fixed length, and ends with `finish(number)`, the number of its checks. `npm test` fails at a script that does otherwise.

## In the real window

`src/force.svelte.ts` holds `inForce`, the keys that are in force now. Everybody who hears a key or tells one asks it by the name of a command: the window, the files, the projects and the changes. By path, as the page itself; no package is added.

```svelte
<script lang="ts">
  import { inForce } from "../../panels/keys/src/force.svelte";

  function press(e: KeyboardEvent) {
    // A panel gives its name too, for the commands that are only its own: find(e, "tree").
    if (inForce.find(e) !== "window.edge") return;
    e.preventDefault();
    e.stopPropagation();
    if (!e.repeat) turnEdge();
  }
</script>

<svelte:window onkeydowncapture={press} />
<button title={inForce.keys.title("sessions.new")} aria-keyshortcuts={inForce.keys.aria("sessions.new")}>…</button>
```

- **Before the program in front sees the key** (`onkeydowncapture`): a key that was given to a command is no longer of the editor or of the terminal.
- A terminal is known by the class `terminal` around the place that has the keyboard.
- Until the window has called `inForce.use(kept)`, and in the trial windows of the panels, these are the first keys.
- **A conversation asks `desk-talk/keys` in its place.** It is reached through a link, from where a path to this folder does not lead. That small module has the first keys of its own commands, for a conversation that stands alone, and the window gives it the answers of `inForce`. The window must have one copy of it: `dedupe` in `app/vite.config.ts`.

The window keeps what was changed in `keys.json` in its data folder: `app/src-tauri/src/keys.rs` gives it to the page before anything is drawn, and `app/src/lib/keys.svelte.ts` hands it on. A file that does not open is never written over: the first keys are in force, „Общ преглед“ and the page say so, and „Остави го настрана“ renames it to `keys.damaged-1.json`, or the next free number.

The page fills its parent, which must have a height. It was looked at from 640 points wide.

### What it gives

| Name | What it is for |
|---|---|
| `keysOf(commands, kept)` | The list with its keys. Made again after each change. `kept` may be anything that was read from the disk: what is broken in it is left out |
| `keys.find(event, { terminal, panel })` | The name of the command, or nothing. `terminal`: a terminal has the keyboard. `panel`: the panel that asks, for its own commands. It looks at the key alone; whether a held key counts again (`event.repeat`), and whether a box is open, is for the caller |
| `keys.title(id, words?)` | „Нова сесия (Ctrl+Shift+N)“; the words alone when it has no key |
| `keys.shown(id)`, `keys.aria(id)` | The key as text („Ctrl+Shift+N“), and as `aria-keyshortcuts` wants it (`Control+Shift+N`) |
| `keys.try(id, key)`, `keys.give(id, key)` | What stands in the way of a key, and the value after it is given. The page uses them |
| `faultsOfList(commands)` | For a test of the window: a name that is there twice, a first key that is not written well, two first keys that meet |
| `COMMANDS` | The list of the program. A new command, or a new first key, is written there |
| `KeysPage` | The page. `back`: the way to where he came from. `broken`: `{ why, aside }` when what was kept cannot be read. Then the first keys are in force, the page says so with the reason, and no key can be changed until `aside` has put the old record in another place: it is never written over |

A command is `{ id, words, group, first, where }`. `id` never changes, since what the user changed is kept under it. `where` is `"everywhere"`, `"outside-terminal"`, or `{ panel, words }` for one that works only while the keyboard is in that panel.

**While the page waits for a key `find` answers nothing,** for the whole window, and also not to the repeats of the key that was just given. So a window whose commands all go through `find` needs to do nothing. A place that still compares keys by itself would act on the key that the user is choosing.

### The list and the program

`npm test` reads the sources of the window and of all other panels. It fails when a key is told there in words (`Ctrl+Shift+B` on a button, `F5` in a menu) or compared with (`"KeyB"`), whichever key it is: after a change it would be the old one. It fails too when a command of the list is asked for nowhere, or a name is asked for that is not in the list. So whoever adds a key to the program adds a line to `commands.ts` and asks by its name. Not commands, and named in the test: copy, paste, undo, the menu of a row, Alt+F4. The first keys in `desk-talk` and in the Codex panel are compared with the list.

That each command does what it says is tried in the main window: `trial:keys` gives all of them other keys and presses each.

A conversation is one place, `panel: "talk"`, for Codex and for Claude Code: the queue, the quotation and „По-ранни разговори“ can meet there. The last one does nothing with Claude Code.

### In the looks

The names that a look may give are in [theme/looks/panels/keys](../../theme/looks/panels/keys/README.md).

## How a key is told

By its place (`KeyboardEvent.code`), written `Ctrl+Shift+KeyN`: what is held always in the order Ctrl, Shift, Alt, Win. The letter that it writes is never looked at. Shown to the user:

| Keys | Shown as |
|---|---|
| Letters | The Latin letter of the place: `KeyN` is „N“ also when it writes „х“ |
| The row of digits | The digit: „Ctrl+Shift+1“ |
| Signs | What the key writes in the English (US) layout without Shift: `` ` `` `-` `=` `[` `]` `\` `;` `'` `,` `.` `/`. The key beside the left Shift of a European keyboard is „\ (до левия Shift)“ |
| F1 to F24 | „F1“ |
| Arrows | „←“, „↑“, „→“, „↓“ |
| Number pad | With „Num“ before it: „Num 1“, „Num +“, „Num Enter“. They are other keys than those of the row of digits. „Num Enter“, „Num +“, „Num -“ and „Num 0“ (with Num Lock on) do what Enter, =, - and 0 do, unless a command has them for itself. So does Ctrl+Shift+=, which writes „+“, for Ctrl+= |
| The rest | As on the keyboard: „Tab“, „Enter“, „Space“, „Backspace“, „Delete“, „Insert“, „Home“, „End“, „PgUp“, „PgDn“, „Pause“ |

A key that is not among these (the keys for sound, for the browser) is not known and cannot be given. The right Alt of a layout that writes signs with it (`AltGraph`) is never a command.

## What is refused

`refusal` in `src/keys.ts`. The first key of a command, from the list, is not asked about: `Delete` in the tree is one. Sources: **[W]** [Keyboard shortcuts in Windows](https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec), Microsoft, "Applies To: Windows 11, Windows 10", read on 2026-12-28; **[T]** the rows on the keys in the [README of the terminal panel](../terminal/README.md), the same day; **[P]** the README of the [files](../files/README.md) and of the [projects](../projects/README.md) panel; **[C]** the contract of the task; **[O]** our own reason, not read anywhere.

**For every command**

| Key | Why | Read in |
|---|---|---|
| Any key with neither Ctrl nor Alt, F1 to F24 apart | It would be taken from writing and from moving in a text or a list | [C] |
| Alt+F4 | Closes the window | [W], [T] |
| Alt+Tab, Ctrl+Alt+Tab, Alt+Esc | The windows of Windows | [W]; Alt+Tab also [T] |
| Alt+Shift+Tab, Alt+Shift+Esc | The same, backwards | [O]: not on that page |
| Alt+Space | The menu of the window | [W], [T] |
| Ctrl+Esc, Ctrl+Shift+Esc, Ctrl+Alt+Delete | „Старт“, the Task Manager, the security screen | [W] |
| Everything with the Windows key | Windows has many of them, and adds more | [W] for those that exist |
| PrtScn, with anything | A picture of the screen | [W] alone and with Alt; [O] for the rest |
| Shift+F10 | The menu that is also on the right button | [W], [P] |
| Ctrl+C, Ctrl+Insert, Ctrl+V, Ctrl+X, Ctrl+Z, Ctrl+Y, Ctrl+A | Copy, paste, cut, undo, redo, mark all, in every field; Ctrl+C also stops a program in a terminal | [W]; [T] for the terminal |
| Ctrl, with or without Shift, and an arrow, Home, End, Backspace or Delete | Moving, marking and deleting by words, by paragraphs and to the ends of a text | [W] for the most; [O] for Ctrl+Shift with Home, End, Backspace and Delete |
| Alt and a digit of the number pad | Windows writes a sign by its number | [T] |

**Only for a command that works also while a terminal is in front**

| Key | Why | Read in |
|---|---|---|
| Ctrl+Shift+C, Ctrl+Shift+V | Copy and paste in the terminal | [T] |
| Alt, with or without Shift, and any key: a letter, a digit, a sign, Backspace, an arrow, Enter, F1 to F24 | They go to the program | [T], [C] |
| Ctrl+Alt and a letter, a digit or a sign | The right Alt writes signs, and Windows tells of it in the same way | [T] |
| Ctrl and a letter, `[`, `]`, `\` or Space, without Shift | The control characters, with which programs in a terminal are driven: Ctrl+D, Ctrl+R, Ctrl+L | [T] says that every other key is for the program; that it is these is [O] |

**Only for a command that is not of one panel**, since those of a panel never meet the editor. The keys were read on 2026-12-30 in the packages that the window has, `@codemirror/search` 6.7.3 (`searchKeymap`) and `@codemirror/commands` 6.11.2 (`standardKeymap`, `defaultKeymap`)

| Key | Why |
|---|---|
| Ctrl+F, F3, Shift+F3 | The search in the open file, which has no button |
| Ctrl+`[`, Ctrl+`]`, Alt+↑, Alt+↓ | A line goes to the left, to the right, up and down |

The other keys of the editor, Ctrl+D and Ctrl+G among them, can be given to a command, and the editor then loses them.

**Not refused in a terminal, though it then loses them:** F1 to F24, Ctrl with a digit, Ctrl+Enter, Ctrl+PgUp, Ctrl+PgDn, and Ctrl+Shift with a letter other than C and V. The window has Ctrl+Shift+letter and Ctrl+Tab for itself already today.

## Two commands and one key

Two commands meet when both can be reached at the same moment. The part knows it from `where` alone: the keyboard is in one place at a time, so two commands that work each only in its own panel never meet when the names of the panels differ, and every other pair does. „Преименувай файл“ in the tree and „Преименувай групата“ in the list of projects both have F2. A window that gave `find` two panels at once would break this; it cannot, since it names one.

## The value that is kept

`{ "sessions.new": "Ctrl+Shift+KeyG", "window.quick": null }`: only what differs from the start, `null` for a command without a key. Plain JSON. Back at the first key, the line goes.

| Case | What happens | What the user sees |
|---|---|---|
| A command that is gone | Its key is free. Its line stays in the value, so that the older program has it again; „Върни всички първоначални“ takes it out with the rest | The row is not there, nothing else |
| A new command whose first key he has given to another | His choice stays. The new command has no key, and gets it by itself when it becomes free | „няма клавиш“, and under it „Първоначалният му клавиш Ctrl+Shift+G е на „Нова сесия“.“ |
| A kept key that is refused by now | It is not used; the command has its first key | „Избраният преди клавиш вече не се ползва.“ and why |
| Two kept keys that meet by now | The first in the list has it, the other has none | „Избраният клавиш F6 е на „…“.“ |
| Something that is not a key, or not a value at all | As if it was never there | The first keys |

## Known limits

- A key of two steps (Ctrl+K and then Ctrl+S) and the buttons of the mouse cannot be given. A command has one key.
- Alt+Tab, the Windows key and Ctrl+Alt+Delete are taken by Windows before the page: then nothing is said, because the page does not hear of them. The words are there for the case that one arrives.
- Whether a program outside Project Desk has taken a combination for the whole computer is not seen. Such a key does not arrive.
- The keys of the browser (F5, Ctrl+P) reach the page because the main window and the trial window switch them off in WebView2 (`browser_accelerator_keys(false)`).
- F2, F5 and Delete are heard by their place too: Delete on the number pad, with NumLock off, no longer deletes in the tree.
- With NumLock on, Windows takes Shift away from the digits of the number pad, by what is known of it; not tried here.
