# The terminal panel

The window half of the terminal of Project Desk: a panel with xterm.js that shows a program running in the pseudo-console of [desk-pty](../../crates/desk-pty/README.md). It depends on nothing in `project-desk/app/`.

| Path | Holds |
|---|---|
| `bridge/` | The Rust library `desk-terminal`, a Tauri plugin: open, write, resize, interrupt, end, state, the kept text of a terminal, in `kept.rs`, the pictures pasted into it, in `pictures.rs`, and whether a path is a file of the folder of a terminal, in `files.rs`. `layout.rs` gives a PowerShell its Ctrl keys with a layout that is not Latin |
| `src/` | The panel: a Svelte component, `TerminalPanel`, with `closeTerminal`, `keepTerminals`, `forget`, `forgetPictures`, `terminalAt`, `lastLines`, `pasteInto` and `terminalLook`. `links.ts` reads what in a text is an address or can be a path, `under.ts` what is under the mouse. `starts.ts` decides when the text of a new start takes the place of the kept one |
| `trial/` | A small window only for trying the panel. No part of the product |
| `scripts/` | `trial.mjs` works in the built trial window; `window.mjs` holds its keys, mouse and questions to Windows; `kept.mjs` tries the text that comes back after the window was closed, and that a start that fails does not cost it; `starts.test.mjs` tries the rule for that without a window; `paste.mjs` tries `pasteInto` and `lastLines`; `pictures.mjs` tries a picture that is pasted or dropped; `links.mjs` tries the links, `links.test.mjs` the same without a window, `links-load.mjs` measures what they cost; `wider.mjs` tries a change of size; `width.test.mjs` tries the same without a window, on what the console of Windows really wrote, recorded in `width.recorded.json`; `keys.mjs` tries the keys with the Bulgarian and the English layout, and the ordinary paste; `alt.test.mjs` compares the keys with Alt with what Windows says for its English layout; `forms.mjs` looks at every button in every place, `forms.test.mjs` finds one without a kind and `outside.test.mjs` a path that leads out of this folder; `look.mjs` compares the colours on the page with the shared ones, with `colours.mjs`, which the scripts of the files and the Codex panel use too; `wait.mjs` holds how a trial waits and counts, `wait.test.mjs` tries that and reads the scripts for a wait that breaks it; `programs.mjs` asks Windows which programs of a trial still run; `pasted.mjs` reads what a program got |

## Build, test, try

In PowerShell, in this folder. Needed: Node with npm, Rust from 1.101, the C++ build tools, WebView2.

| Command | What it does |
|---|---|
| `npm ci` | Gets the packages named in the lock file |
| `npm test` | The Rust tests, with real programs in real consoles, those of the colour of the pale text, of the keys with Alt, of a change of size, of what is an address and what a path, that every button has its kind, and who has the keyboard after a start: that one opens a page in an Edge without a window. About 30 seconds after the build |
| `npm run check` | Checks the TypeScript and Svelte code |
| `npm run app:build` | Builds the trial window and the helper program into `target/release/`. The first build took 7 minutes |
| `npm run trial` | Opens the built trial window three times, works in it and measures. About 2 minutes. This and the scripts below open it on a desktop of Windows that is not shown, through the launcher in `project-desk/quiet`, which has to be built first; `DESK_QUIET_SHOW=1` puts it on the screen, and then leave it alone meanwhile |
| `npm run trial:paste` | Opens it once and puts texts into programs with `pasteInto`. About 30 seconds. Not at the same time as `npm run trial`: both use one port |
| `npm run trial:kept` | Closes the window, ends it suddenly and opens it again on the same data; starts programs that fail. About three minutes. The same port. With a folder as an argument it keeps pictures there; with `fails` it tries only the starts that fail; with `measure` it measures one keeping, with `rest` the use of a core at rest, each in about a minute |
| `npm run trial:pictures` | Opens it once and gives pictures to programs, by a paste, by the right button and by a dropped file, all played by the page: the clipboard is neither read nor written. About 30 seconds. The same port. With a folder as an argument it keeps pictures there |
| `npm run trial:links` | Opens it once: an address and the path of a file under the mouse, with Ctrl and without, the question and its answers, what is not opened, a program that has asked for the mouse. No browser is opened and the clipboard is played by the page. About 40 seconds. The same port. With a folder as an argument it keeps pictures there. The real mouse may lie over the window: the script leaves out what it tells |
| `node scripts/links-load.mjs` | Opens it once and measures the processor at rest, while the mouse moves and during long output with addresses. About a minute. The same port. `DESK_TERMINAL_TRIAL` names another build of the window, to compare two |
| `npm run trial:wider` | Opens it once and drags it wider and narrower over numbered lines: each must be there once, in order. About a minute. The same port. With a folder as an argument it keeps pictures there; with `measure` it measures a change of width of a full terminal and the use of a core after it |
| `npm run trial:keys` | Opens it twice: Ctrl keys, Alt with each letter, digit and sign, Esc after them, Bulgarian text, AltGr, copy and the three ways to paste. The paste that the browser starts by itself would read the clipboard of Windows; it is tried only with `DESK_QUIET_SHOW=1` and else named as skipped. About 20 seconds. The same port. Switch Windows to the Bulgarian layout first: PowerShell starts with the layout that is on, and with another one the last part shows nothing about Bulgarian and says so |
| `npm run trial:forms` | Opens it twice: every button in every place, in the three variants, both looks, light and dark: its size, its contrast, the ring of the keyboard; the cross with and without its sign. About 40 seconds. The same port. With a folder as an argument it keeps pictures there |
| `npm run trial:look` | Opens it three times: the colours in the four themes, and a change of theme with programs open. About 15 seconds. The same port. With a folder as an argument it keeps pictures there |
| `npm run trial:looks` | The seven looks of 2027, each in both themes: the letters, the rows and the space that a look gives, the size that the program is told, whole frames, what floats over the rows, and that nothing of it is left in the two older looks. About a minute. The same port. It takes a folder for pictures, and after it the name of one look |

The trial window has a switch for the look ("Modern" or "2026") and the theme (as Windows is, light, dark), and for a terminal that stays dark. The choice is set before the first paint and kept for the next start of this trial window only. The switch is no part of the panel: it lies in `trial/src/look.ts` and serves the trial windows of files, terminal and Codex. The switch "Бутони" shows the three variants of the buttons, starts at the second each time and is not kept. "Помощна, показва 16-те цвята" is a program that prints the 16 colours and Bulgarian text.

The trial window is `target/release/desk-terminal-trial.exe`; `desk-pty-helper.exe` and `desk-paste-helper.exe` stay beside it. The second is a program that understands a paste; every byte that it gets goes into `work\pasted.txt`; as "Помощна, показва клавишите" it names each key that Windows gives it, and writes it into `work\keys.txt` with what is held; as "Помощна, пише адреси и пътища" it makes two files in `work` and writes addresses and paths, and the window says what it would have opened; as "Помощна, рисува като агент" it writes lines and draws a box under them again in place, and its keys are in the head of its file; as "Помощна, приключва веднага с грешка" it says that there is no such conversation and ends with code 1, and there is one that does so after five seconds. The list in front of a panel puts another program at the same place, which finds the text from before and waits for "Пусни". Its data is in `%LOCALAPPDATA%\Project Desk Terminal Trial`: `work` is the folder in which its programs start, `history.txt` keeps the lines typed in its PowerShell, `kept` holds the text of its terminals, `pictures` the pictures pasted into them, `webview` belongs to WebView2. The window opens with the panels of the last time; a panel closed with "Затвори" does not come back, and its text is removed. `DESK_TERMINAL_TRIAL_DIR` names another folder, for one start.

**How a new trial waits.** It never reads a state after a pause of a fixed length: that is right only on a quiet computer. It gives the question and not the answer, `await check("the program has ended", () => w.stage(2), "ended")`, and the question is asked again until the answer is right or a minute has passed; then the words say what was waited for, how long, and what was seen last. `until` waits the same way without counting a check. The end of long work gets `signs`, so that the minute counts from the last sign that something goes on. That something does not happen has no state to wait for: make something happen after it, wait for that, and look then, with `after`. A pause that is itself what is tried is `pause(ms, reason)`. The last line is `finish(number)`, with how many checks the trial has: one that is left out is a failure. `npm test` reads every script and fails at a wait that breaks this. The rules are at the top of [wait.mjs](scripts/wait.mjs).

## Taking it into the real window

Tried on 2026-12-26 on a copy of `project-desk/app/`: the types, the page and `cargo check` pass. The joined program was not started.

**Rust side**

1. `app/src-tauri/Cargo.toml`, under `[dependencies]`:

   ```toml
   desk-terminal = { path = "../../panels/terminal/bridge" }
   ```

2. `app/src-tauri/src/main.rs`, on the builder. `programs` is a function `Fn(&str) -> Option<desk_terminal::Start>` that turns a name into the program, its arguments, folder and variables; [programs.rs](trial/src-tauri/src/programs.rs) of the trial window is an example:

   ```rust
   .plugin(desk_terminal::init(programs))
   ```

3. `app/src-tauri/capabilities/main.json`, in `permissions`:

   ```json
   "desk-terminal:default"
   ```

4. `app/src-tauri/src/main.rs`, on the window. The first lets the right button paste without a question from WebView2; the second keeps F5 from loading the page again, which ends every terminal:

   ```rust
   .enable_clipboard_access()
   .browser_accelerator_keys(false)
   ```

**Web side**

1. In `project-desk/app`:

   ```powershell
   npm install --save-exact ../panels/terminal @xterm/xterm@6.0.0 @xterm/addon-fit@0.11.0
   ```

   npm makes a link to this folder and does not install its packages; that is why the two of xterm.js are named.

2. `app/vite.config.ts`, so that the panel uses the packages of the program:

   ```ts
   resolve: { preserveSymlinks: true },
   ```

3. `app/tsconfig.json`, in `compilerOptions`, for the same reason:

   ```json
   "preserveSymlinks": true
   ```

4. Where the terminal is shown:

   ```svelte
   import { closeTerminal, TerminalPanel } from "desk-terminal-panel";

   <TerminalPanel program="powershell" place="project-17" />
   ```

5. For "Изпрати откъса" of the [files panel](../files/README.md), where `placeOf` gives the `place` of the session:

   ```ts
   import { pasteInto } from "desk-terminal-panel";

   async function send(to: Recipient, text: string) {
     const answer = await pasteInto(placeOf(to), text);
     if (answer === "notRunning") throw new Error("Сесията не работи. Пусни я и опитай пак.");
     if (answer === "notUnderstood") throw new Error("Програмата в тази сесия не приема поставен текст.");
   }
   ```

The panel fills its parent, which must have a height. It uses the names of the [shared colours](../../theme/README.md); a name that the window does not have falls back to the colour from before.

6. For the colours of the terminal itself, once, after the file with the colours is loaded. Without it a terminal is black, with the colours of xterm.js:

   ```ts
   import { terminalLook } from "desk-terminal-panel";
   import { terminalTheme, TERMINAL_CONTRAST } from "../../theme/terminal.js";
   import { onThemeChange } from "../../theme/theme.js";

   terminalLook({ theme: terminalTheme, contrast: TERMINAL_CONTRAST });
   onThemeChange(() => terminalLook());
   ```

## The buttons and their sign

Every button has a kind, `data-control="main"`, `"quiet"` or `"sign"`, and [the forms of the theme](../../theme/README.md) draw it. The panel has no rule of its own for the look of a button and loads neither the forms nor a sign: a path that leaves this folder leads nowhere from the window, which reaches the panel through a link. So two things come from the window:

- **The forms:** `import "../../theme/controls.css";` once, in `app/src/main.ts`. Without it a button is the plain one of the browser; with it, but without the shared colours, it is words alone.
- **The sign** of the cross that hides a message, one line inside each `<TerminalPanel>`, with `Sign.svelte` of the theme. The snippet gets the name, here only `close`, and a size in pixels where it is not 16. Without it the cross stays the letter "×":

  ```svelte
  <TerminalPanel {program} {place}>
    {#snippet sign(name, size)}<Sign {name} {size} />{/snippet}
  </TerminalPanel>
  ```

| Place | `main` | `quiet` | `sign` |
|---|---|---|---|
| The line above the terminal | "Пусни", "Пусни отново" | "Стоп", "Спри процеса" | |
| The question before a stop | "Спри всичко", with danger | "Откажи" | |
| The question before a paste | "Постави" | "Откажи" | |
| The question before an address is opened | | "Не я отваряй", "Отвори в браузъра", "Копирай адреса" | |
| A message over the terminal | | | the cross |

**A new button** gets its kind by what it does: one `main` in a place; `quiet` for the rest; `data-tone="danger"` on what cannot be taken back. It keeps its words. `npm test` fails on a button without a kind.

## The text from before the closing

A terminal can show what stood in it when the program was closed. Without the lines below nothing is written and nothing else changes.

**Rust side**

1. `app/src-tauri/src/main.rs`, in place of `desk_terminal::init(programs)`. The second function turns the name of a place into the folder for its text, or into `None` when it is not to be kept. One folder for each project makes the last line possible:

   ```rust
   .plugin(desk_terminal::init_keeping(programs, folders))
   ```

2. When a project is removed from the program, after its terminals are closed. It removes the kept texts in this folder, and the folder if nothing else is in it:

   ```rust
   desk_terminal::remove_kept(&folder)?;
   ```

The permission set stays `"desk-terminal:default"`: the three new commands are in it. For the question at closing the window needs, if it does not have them, `"core:event:allow-listen"`, `"core:event:allow-unlisten"` and `"core:window:allow-destroy"`.

**Web side**

1. A session that was there before the closing. `waits` is read when the panel is first shown:

   ```svelte
   <TerminalPanel {program} {place} waits earlier="away" />
   ```

   | Prop | Without it | What it does |
   |---|---|---|
   | `waits` | `false` | The program does not start by itself: the text from before stands there until `start()`, which is "Пусни" in the head |
   | `earlier` | `"away"` | What becomes of that text at the start. `"away"`: it is taken away, for Claude Code and Codex. `"above"`: it stays above the new screen, with a line that divides them, for a plain terminal |
   | `keep` | `true` | With `false` nothing of this terminal is written, and nothing from before is shown |

2. Before the window closes, with a limit of its own for a disk that does not answer. The answer is the list of places whose text could not be written:

   ```ts
   import { keepTerminals } from "desk-terminal-panel";

   const lost = await keepTerminals();
   ```

3. When a session is removed for good, in this order:

   ```ts
   import { closeTerminal, forget } from "desk-terminal-panel";

   closeTerminal(place);
   await forget(place);
   ```

**What the window must know**

- **While a terminal waits,** `terminalAt(place, program).waiting` is `true`, `stage` is `"ended"` and `code` is `null`. Ask `waiting` first: no program has ended here. The line that says what the text is stands in the panel, with a head or without.
- **When it is kept:** when the program ends, at `closeTerminal`, at `keepTerminals()`, and while a program writes at most once in 20 seconds (`KEEP_EVERY` in `src/screen.svelte.ts`). Nothing works while nothing is written. A sudden end loses what came after the last keeping.
- **What is kept:** the screen and the lines above it, up to 5,000, with bold, pale, italic, underlined, crossed and reversed letters and all colours. Not blinking, links, the cursor or the size of the window; a line that the terminal wrapped is wrapped again by the new width.
- **A program that draws the whole screen** has a screen of its own with no lines above it. While it runs that screen alone is kept. When it ends, the usual one is back and is kept.
- **A start with `"away"`** takes the text from the terminal. The file still holds it until the start has worked: see [A start that fails](#a-start-that-fails). A start without `waits` does the same and shows nothing from before; a file that is damaged is then renamed without a word.
- **A start with `"above"`:** Windows gives each program an empty screen, so the text from before is above it and is seen by scrolling up.
- **A text that came from another computer** has a line at its end, `WENT` in `src/starts.ts`; `desk-parcel` writes it. Everything down to the last such line stays above a new start, with `"away"` too: the program of this computer does not know it and will not draw it again. What is below the line goes, as it does without one.
- **The file** is `terminal-<place>.kept`, at most 4 MB of text; over that the oldest lines go and the line in the panel says so. It is written beside, as `.kept-new`, brought to the disk and only then renamed over the earlier one: a sudden end in the middle leaves the earlier one whole, and nobody sees half a file. Only letters, new lines and the commands for colours are written or read: a terminal answers none of these, so a kept text can say nothing to a program.
- **A damaged file** is told once in the panel and renamed to `.damaged`; the terminal is empty. `forget` removes that one too.
- **Kept text is plain,** readable for whoever can read the folder, and a program can print a password or a key. No error and no log holds any of it.
- **`forget(place)` for a terminal that is still open** removes the file, and the next keeping writes it again. Close it first, or show it with `keep={false}`.

### A start that fails

The kept text can be the only copy of what a session said. So a start gives it up only after it has worked. One rule for every program, in `src/starts.ts`; the file is the only copy on the disk, and no second one is made.

| The new start | Which text the file holds | What the terminal shows |
|---|---|---|
| Runs, for less than 20 seconds, and nothing was typed | The earlier one, untouched | The new one |
| **Has worked:** it has run for 20 seconds (`PROVEN_AFTER`), or has ended with code 0 | The new one, from that moment on | The new one |
| **Has failed:** in less than 20 seconds it ended by itself with a code other than 0, and nothing was typed; or it did not begin | The earlier one, untouched | The earlier one again. Over it: that the start failed, the code, of when the text is, and the words of the program, apart |
| Was stopped by a person in that time ("Спри процеса" or Ctrl+C), and nothing was typed | The earlier one, untouched | The same, with "Пускането беше спряно." |
| Something was typed, and the 20 seconds have not passed | Both: the earlier one, a line that divides them, the new one under it | The new one. It does not count as failed, whatever its code |

- **Typed** is a text with at least one letter, digit or sign, or a paste. Enter alone, an arrow, a key with Ctrl or Alt, the mouse and what the terminal itself answers are not.
- **The text of a failed start is not written.** It is over the terminal until the next start or the closing of the window: at most its last 200 lines, without colours.
- **With no earlier text** there is nothing to save: the words of the program stay in the terminal and are kept, as those of any other.
- **The same for "Пусни отново"** in a window that was not closed: the text of the run before it is the earlier one.
- **The time** goes from the moment in which the program is asked for. A page that Windows has put to sleep counts late, and never early.

**For the window.** Two things of `terminalAt(place, program)`:

| Property | What it says |
|---|---|
| `startFailed` | The last start failed by the rule above. `false` again from the next start on. With `stage` `"ended"` the program ran and its `code` is there; with `"failed"` it could not be started, and `problem` says why |
| `earlier` | Not `null` while the terminal shows a text from before; with `after` when it was shown again after a start: `{ fate, code, words }` |

So a new conversation can be offered at once, beside "Пусни отново". In the line of the window above the terminal, before the button that has `terminal.start()`; `newConversation` stands for what the window does for "Нов разговор" now:

```svelte
{#if terminal.startFailed && terminal.stage === "ended"}
  <button data-control="quiet" data-do="fresh" onclick={() => newConversation()}>Нов разговор</button>
{/if}
```

Nothing else has to change: the earlier text, the words over it and the file are the work of the panel. `waiting` stays `false` after a failed start, for something was started. A new conversation that is started at the same `place` follows the same rule: the earlier text leaves the file when it has worked.

## A change of size

A terminal that gets wider or narrower keeps each line above its screen once and in order. The window does nothing for this. It is in `src/width.ts`, through which all output and every new size go.

**Why it needs code of its own.** The console of Windows has a screen of its own and draws all of it again after a change of size, with its first row kept first. xterm.js 6.0.0 lays its rows out by other rules: when a terminal gets wider, it pulls rows from above down into the screen. The console then drew over them, and they were lost. When it got narrower, rows stood twice.

**What is done.**

1. The console is told first. xterm.js takes the new size at the place in the output where the console begins to draw for it, so output for the old size is read at the old size.
2. The border between the screen and what is above it stays where the console has it.
3. What the console drew is compared with what was expected there, and the border is corrected by that. Only a row that the console has drawn again is taken away from above.

**What the window must know**

- **A new size is seen a moment later than before,** when the console has answered. A console that does not answer within half a second (`LATE`) is not waited for.
- **It uses the inside of xterm.js 6.0.0,** because its public surface cannot move the border. A new version of xterm.js needs `npm test` and `npm run trial:wider` before it is taken.
- **A program that is on the other screen while the size changes, and comes back:** the console of Windows leaves its own cursor in the row it had before the change. If the program goes on writing from there, it can write over a line. This is a fault of the console and cannot be mended from here.
- **A line can still stand twice** when the size changes at the very moment in which a program leaves the other screen: the console answers both with one drawing.
- **A line can still be missing** when the size changes several times while a program writes fast: the console itself then sometimes never sends it.
- **A wrapped line across the upper edge of the screen** is broken there in two. None of its text is lost.
- **Someone who reads above** stays at their line. When the first row they see is the rest of a wrapped line, they are brought to its beginning.

## Pictures for a program

Claude Code and Codex take a picture when the path of its file is pasted. A terminal shown with `pictures` does that for the user: a picture from the clipboard is kept as a file and its path is pasted; a picture file dropped from the Explorer of Windows is pasted by its own path and nothing is copied. Enter is never pressed. The panel says in one line over the terminal what happened, with a head or without, and in the half of the screen where the cursor is not.

**Rust side**

1. `app/src-tauri/src/main.rs`, in place of `desk_terminal::init_keeping(programs, folders)`. The third function turns the name of a place into the folder for its pictures, or into `None` when it has none:

   ```rust
   .plugin(desk_terminal::init_with_pictures(programs, folders, pictures))
   ```

2. When a project is removed from the program, after its terminals are closed. It removes the kept pictures in this folder, and the folder if nothing else is in it:

   ```rust
   desk_terminal::remove_pictures(&folder)?;
   ```

3. `app/src-tauri/capabilities/main.json`, in `permissions`, if it is not there. Without it a dropped file is not heard; everything else works:

   ```json
   "core:event:allow-listen"
   ```

   The window must not call `disable_drag_drop_handler()`: only the handler of Tauri gives the path of a dropped file. The permission set stays `"desk-terminal:default"`: it gains `allow-keep-picture` and `allow-forget-pictures`.

**Web side**

1. Where a session of Claude Code or Codex is shown. A plain terminal is shown without it:

   ```svelte
   <TerminalPanel {program} {place} pictures />
   ```

2. When a session is removed for good, beside `forget(place)`:

   ```ts
   import { forgetPictures } from "desk-terminal-panel";

   await forgetPictures(place);
   ```

**What the window must know**

- **Without `pictures`** a terminal takes only text. A picture pasted or a file dropped there is refused in one line, and nothing is written. This is new for a window that changes nothing: before, such a paste did nothing and said nothing.
- **A text goes before a picture.** When the clipboard holds both, as from a table, the text is pasted as before.
- **Only into a program that has switched on bracketed paste.** Typed letter by letter, a path could answer a question of the program. Until then it is refused and nothing is kept.
- **What is typed while the picture is written** goes in after the path, so a quick Enter does not send the message without it.
- **One at a time.** Several pictures or files at once are refused.
- **Limits:** 20 MB for one picture (`LARGEST_PICTURE` in `bridge/src/pictures.rs`, `LARGEST` in `src/pictures.ts`), 200 MB for all of one place (`MOST_PICTURES`). Over a limit it is refused; nothing old is removed by itself. A dropped file is not read, so it has no limit here.
- **PNG, JPEG, GIF and WebP,** known by the first bytes of a pasted picture, and by the ending of the name of a dropped file.
- **The file** is `picture-<place>.<milliseconds since 1970>.png`, in the folder that the window names. The page cannot name a folder or a file. The path is pasted in double quotes when it has a space, as Windows Terminal does.
- **The clipboard is read only at a paste of the user:** the event of the browser, or the right button, which asks for a picture only when there is no text.
- **No error and no log holds anything of a picture.** The files are as readable as their folder.
- **Alt+V** goes to the program: at that key Claude Code and Codex read the clipboard of Windows themselves, and the panel keeps nothing.

## What the window does around a start

`desk_terminal::init_around(programs, folders, pictures, around)` is `init_with_pictures` with one more function. `around(place, variables)` is called just before each start and may change the variables of this one start. What it gives is called just after the start, with the number of the process and with `holds`, which says whether a process belongs to that terminal; that gives a guard, anything at all, which is dropped when the program has ended or the terminal was closed. A guard of an earlier start can be dropped after the next start of the same place has begun. `holds` keeps nothing running. Nothing is told of a program that did not start. The panel does not know what it is for: the window uses it to let a session ask for a secret.

## Links in a terminal

With Ctrl held, an address of the web or the path of a file under the mouse is underlined, with a hint. Ctrl and a press on an address asks first; on a file it opens at once. The panel opens nothing itself: it calls the two functions that the window gives.

**What the window must add**

1. On `<TerminalPanel>`, beside what is there. Each works without the other:

   ```svelte
   <TerminalPanel {program} {place} {openAddress} {openFile} />
   ```

   ```ts
   import type { OpenFile } from "desk-terminal-panel";

   /** Called only after the answer "Отвори в браузъра". */
   const openAddress = (address: string): Promise<void> => openInBrowser(address);
   /** Called at a press, only for a file that is in the folder of the terminal. */
   const openFile = ({ path, line, column }: OpenFile) =>
     void room.files.get(project.id)?.files.docs.open(path, { number: line ?? 1, column: Math.max(0, (column ?? 1) - 1), length: 0 });
   ```

2. `openInBrowser` is a function of the window, on its Rust side. It gets the address as the question showed it, in ASCII. It must check again that it begins with `http://` or `https://`, and hand it to Windows as one whole and not through a command line. The Rust side of the Codex panel has such a command, `open_link`. When it throws or refuses, the panel says "Адресът не се отвори." without the address.

3. `app/src-tauri/capabilities/main.json`: nothing, when it has `"desk-terminal:default"`, which gains `allow-find-in-folder`. A window that gives a list of single permissions adds:

   ```json
   "desk-terminal:allow-find-in-folder"
   ```

4. The folder is `folder` of the `Start` that `programs` gives: for a session it must be the folder of its project.

`openFile` gets `{ path, whole, line, column }`: the path in the folder, with `/`; the whole path; the line and the column from 1, or `null` when the program did not say one. The line that calls `docs.open` is taken from the README of the Codex panel and was not tried from here.

**What is an address**

- It begins with `http://` or `https://`, not in the middle of a word or behind the name of another kind (`git+https:`). It ends before a space, a quote, `<`, `>`, a backtick, `\`, `|`, `{`, `}`, `^`, a line of a table, or a bracket `)` or `]` that was not opened in it; `. , ; : ! ? ' *` at its end are left out. Cyrillic letters are a part of it.
- **Not marked:** any other kind (`file:`, `javascript:`, `data:`); one with a name or a password before the computer (`https://name@…`); one with a sign that cannot be seen; one over 2,048 signs; one that the program itself cut with `…`.
- **The question** shows the address as a browser reads it, which is what is opened and copied, and under it the one that the program wrote, when they differ. The name of the computer stands apart, with the form that the network uses when that is another (`xn--…`).
- **Words that a program marks as a link itself** (OSC 8): the question shows the address, says that the program has put it behind words of its own, and does not repeat them. Only `http` and `https` here too. When such a link leads elsewhere, its address is not used at all; words that are the path of a file are read as any other path.

**What is a path**

- From the folder or from the root of the disk, with `/` or `\`, with Cyrillic letters. With spaces: in quotes or brackets of any kind, from the root of the disk, or up to three spaces on each side of the word under the mouse. The line and the column: `:12`, `:12:5`, `(12,5)`, `#L12`, `", line 12`.
- **The disk is asked only with Ctrl held, only for the place under the mouse, and only about the folder of the terminal** (`bridge/src/files.rs`). A path is first read as a text: one that leads out, one on another computer (`\\server`), a device (`NUL`) or a second stream (`a.md:b`) is refused before the disk is touched. Then it goes name by name; a link of the file system is read, and followed only when it leads inside. The answer is the path of a file or nothing.

**What stays as it was**

- Without Ctrl nothing is searched. Marking a text, also with Ctrl held, works when it does not begin on a link.
- **A program that has asked for the mouse** is not told of Ctrl and a press on a link: the press is for the link, since otherwise no link in such a program could be opened. Everywhere else, and without Ctrl, it is told as before.
- **xterm.js 6.0.0 by itself** draws a dashed line under every link that a program marks, of any kind, and a full one with the pointer when the mouse is over it; a press asks with `confirm()`, in English, and opens a window with `window.open()`. All three are off: `under.ts` takes its search out, a rule in `TerminalPanel.svelte` takes the dashed line away. `linkHandler` stays set, in case a newer version searches elsewhere. The first is done inside xterm.js, as `width.ts` does: with a newer version look at it again; `trial:links` fails if it is on.

**Limits**

- An address or a path that the program broke itself, with a new line, is found only up to there. The question shows what would be opened.
- A path is read from the folder in which the terminal was started, also after the program went to another one. `/c/…`, `~` and the `a/` and `b/` of a comparison by Git are not understood.
- Paths are marked once the program was started; the text from before the closing has only its addresses, without those behind words.
- There is no way to a link from the keyboard.

## What a user of the panel must know

- **`place` is the name of one terminal.** A panel that leaves the page and comes back with the same `place` finds its program still running and its screen whole. So another tab of the window ends nothing. Only `closeTerminal(place)` ends the program, with everything it started. So do a reload of the page, the closing of the window and a crash.
- **`terminalAt(place, program)` gives the terminal itself,** for a list that shows how it stands while its panel is away: `stage`, `code`, `left`, `others()`. Its program starts only when a panel first shows it.
- **`head={false}` hides the head of the panel,** for a window with a line of its own above the terminal: `<TerminalPanel {program} {place} head={false} />`. Without the property the panel is as before. The window then does what the head did, through `terminalAt(place, program)`:

  | Of the head | For the window |
  |---|---|
  | "Стоп", while `running` | `interrupt()`, the same as Ctrl+C |
  | "Спри процеса", while `canEnd` | `askToEnd()`: the question stands over the terminal, in the panel, and the program ends only on the "yes" there. `end()` ends it at once and does not ask |
  | "Пусни отново", while `canStart` | `start()` |
  | The state | `stage`, `code`; `startFailed` after a [start that failed](#a-start-that-fails) |
  | The programs that still run after the end | `left`, a number; above 0 it should be said |
  | What went wrong, in words | `problem`; the panel says it nowhere else, so the window must |

  The questions, before the end, before several lines are pasted and before an address is opened, stay in the panel with or without a head. `askToEnd()` needs the panel on the page; the question goes when the panel leaves it.
- **`pasteInto(place, text)` puts a text into the program as one paste and presses no Enter.** It answers `"pasted"`, or does nothing and answers `"notUnderstood"` when the program has not switched on bracketed paste, because then each line would run by itself, or `"notRunning"`. It works for a panel that is hidden too, once it was shown. Before the paste it takes out every control character but the tab and the new line, so a text cannot end the paste early: xterm.js 6.0 does not see to that. `"pasted"` says that the text was handed to the program, not what the program did with it.
- **`lastLines(place, count)` gives the last lines of a terminal as text,** at most `count`, what is above the screen among them: `const text = await lastLines(place, 400)`. It is what marking them and copying would give, `\r\n` between the lines too, and a line that the terminal wrapped is one line again. A line that the program itself broke stays broken, as when it is marked. The empty rows under the last text are left out. It works while the panel is hidden and after the program has ended; with no terminal at this place it gives `""`. The text goes to the caller and nowhere else. A terminal keeps 5,000 lines above its screen.
- **`terminalLook(look)` gives all terminals the look of the window,** the open ones at once and the hidden ones too. `look.theme` is asked for the colours at the place of each terminal, `look.contrast` is the least contrast between a letter and its ground. `terminalLook()` with nothing asks the same look again, after a change of theme. A terminal that stays dark in a light window gets its colours from an element with `color-scheme: dark`, as [main.ts](trial/src/main.ts) of the trial window does.
- **What a look gives beside the colours** are the names `--f-terminal-…`, listed in [theme/looks/panels/terminal](../../theme/looks/panels/terminal/README.md). Behind each stands in the panel what it draws without one. The size of the letters and the height of a row are numbers for xterm.js: `letters.ts` reads them at the place of each terminal when `terminalLook` is called and before each fitting, and the program is told how many columns and rows there are then. No row is higher than 1.56 times the letters: in a higher one the frames that a program draws are broken.
- **What stands around a terminal goes with it.** When its ground is dark, the head and the questions of the panel take the dark colours, also in a light window. The window does nothing for this. The section itself has no `color-scheme` of its own, because `look.theme` is asked from inside it.
- **The pale text** of a program ("dim") is made by xterm.js with half of the colour, and `look.contrast` counts for it only by half. `src/pale.ts` writes rules over that for each terminal, so pale text too has the contrast that was asked for and is still paler than the rest. Text on a ground of its own colour is left as it is.
- **The cursor stands still.** A blinking one made the page draw all the time, about a tenth of one core for a terminal at rest. The choice is `BLINKS` in `src/screen.svelte.ts`. A program may still ask for a blinking cursor itself.
- **The page names a program and nothing more.** A path, an argument or a variable cannot be given from the page. An error names a missing program or folder by its path.
- **A terminal belongs to the window that opened it.** Another window cannot reach it by its number.
- **Output** goes in pieces, at most 40 a second, the next only after xterm.js has processed the last. Up to 256 KB waits in the bridge, then the program itself waits.
- **A panel that is not seen** is not drawn: its output waits in the page, and is drawn when it is seen. Beyond 1 MB it goes through xterm.js, which may then draw once for each MB. A minimized window counts as seen, because WebView2 does not tell the page.
- **Keys:** Ctrl+C copies when something is selected and interrupts when not; Ctrl+Shift+C and Ctrl+Insert copy; Ctrl+V, Ctrl+Shift+V and Shift+Insert paste; the right button copies or pastes. A picture is pasted with the same keys, where the terminal is given pictures. Several lines are asked about first, unless the program understands pasting. Ctrl+Tab and Ctrl+Shift+Tab are left to the window. Every other key is for the program while the terminal has the focus. At the end of a start, also of one that fails, the terminal takes the focus only when it is still where the start found it or nowhere, and never from a place to write in: what is typed in a file while a program starts stays in the file.
- **Alt and a letter, a digit, a sign or Backspace, and Esc,** are told to the console as keys, in the form that Windows Terminal uses (`src/alt.ts`), so they are the same with every layout. xterm.js sends ESC and the letter; the console looks that letter up in the layout that is on, and with a Bulgarian one a program that reads keys, as Codex does, got a letter to write and no shortcut. A program that reads bytes gets what it got before. **It must be all of them:** after the first key in this form the console holds back an ESC that comes alone, so whoever adds a key or changes one must see that nothing begins with a lone ESC.
- **Not told so:** Ctrl with Alt, because Windows tells of the right Alt in the same way and that one writes signs; the number pad with Alt, with which Windows makes a sign; Alt with the arrows, Enter, Tab, space and the keys with F, which arrive with every layout.
- **Alt+F4** is left to the window, which closes it. Alt+Tab and Alt+Space are taken by Windows before the page. The panel has no key of its own with Alt.
- **A pasted text**, by a key, by the right button or by `pasteInto`, goes in without its control characters but the tab and the new line, in one place, `#into` of `screen.svelte.ts`.
- **Ctrl and a letter with a Bulgarian layout.** The page and the console give the program the same key as with an English one. PowerShell alone is different: PSReadLine, up to 2.0.0 at least, names the key by the letter it writes, so Ctrl+C was "Ctrl+ц" and wrote "ц". So the bridge adds to the start of `powershell.exe` and `pwsh.exe` a command that gives the same keys their Cyrillic names. It is said on the command line of that one process: no file and no profile is changed. It is added when the arguments are only `-NoLogo`, `-NoProfile` and `-NoExit`, or end with `-NoExit … -Command <text>`; any other PowerShell starts as it was asked. It runs after the profile of the user and takes over the keys that the profile gave to a function of PSReadLine; a key that the profile gave to a script of its own works only with a Latin layout. It makes the start of PowerShell slower by about a tenth of a second.
- **Links:** see [Links in a terminal](#links-in-a-terminal). A window that gives neither `openAddress` nor `openFile` has none: nothing is marked and nothing is searched.
