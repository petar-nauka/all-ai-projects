# The table panel

The window half of the shared table in Project Desk: several sessions of a project think in one file over one question of the user's, one after the other, and he says who writes and when. It stands on [desk-table](../../crates/desk-table/README.md), which makes the file and sees what changed in it, and depends on nothing in `project-desk/app/`.

**No turn begins by itself, and no text goes to a session without a press by the user.** Tried with made-up sessions only. No Claude Code, Codex or OpenCode has been started with it, and no model was asked.

| Path | Holds |
|---|---|
| `bridge/` | The Rust library `desk-table-bridge`, a Tauri plugin. It holds the one `Tables`, does what the page asks, and tells the page when the file of its open table changed |
| `src/` | The panel for the page, in Svelte. Every word of it is in `src/words.ts`, in both languages |
| `trial/` | A small window only for trying it, with made-up sessions that write into the file. No part of the product |
| `scripts/` | `trial.mjs` works in the built trial window; `window.mjs` holds its keys, mouse and questions to Windows; `pieces.test.mjs`, `keep.test.mjs` and `words.test.mjs` try `src/blocks.ts`, `src/keep.ts` and `src/words.ts` without a window; `forms.test.mjs` looks for a button without its form |

It uses three files of its neighbours by path and changes none: the Markdown of [files](../files/README.md) (`src/markdown.ts`), and the marks of [tasks](../tasks/README.md) with their words (`src/marks.ts`, `src/words.ts`).

## Independent opinions

`OpinionsForm.svelte`, `OpinionsView.svelte` and `CompareDialog.svelte`: one question to several at once ([what the library does](../../crates/desk-table/README.md#independent-opinions)). Here one press sends: „Попитай“ to each that is ticked, and „Изпрати за сравнение“ to one. How it gets there and how the answer comes back the panel does not know: the window gives it an `OpinionsHost` (`src/tables.svelte.ts`), and without one this choice is not on the page. In the window that is `app/src/lib/opinions/`.

- **A session** answers by the turn that this message began. In a terminal nobody can know that turn, so the user puts the answer in.
- **A model of Ollama** is asked once, by the way of „Питай помощник“ (`panels/secret-use`): the same ticks for the project, key and most for a day. It waits for no turn: whoever asked gets its answer, and after a restart it is lost and is not asked again. „Без този отговор“ and „Махни“ stop that one alone, also when it has not been asked yet: then nothing is paid. „Попитай“ waits until the most of this very text stands beside each ticked model. To compare, the answers themselves go to Ollama, with what they quote of the project, and the dialog says so.
- **A session goes on** after „Без този отговор“: it finishes its turn, and the page says so.
- **Signs that nobody sees** are told beside the answer that has them, and before a comparison is sent (`hasUnseen` in `src/opinions.ts`).

## Build, test, try

In PowerShell, in this folder. Needed: Node with npm, Rust from 1.101, the C++ build tools, WebView2.

| Command | What it does |
|---|---|
| `npm ci` | Gets the packages named in the lock file |
| `npm test` | The Rust tests of the bridge and the tests of the pieces |
| `npm run check` | Checks the TypeScript and Svelte code |
| `npm run app:build` | Builds the trial window into `target/release/` |
| `npm run trial` | Opens the built trial window, works in it and measures. Leave the window alone meanwhile. `npm run trial -- --no-times` leaves out the measuring and `--no-looks` the seven looks; a folder after `--` gets pictures |

The tests of the library are run in `crates/desk-table/`.

The trial window is `target/release/desk-table-trial.exe`. Its data is in `%LOCALAPPDATA%\Project Desk Table Trial`: `shop` and `articles` stand for two projects, `data` is what the program keeps, `webview` belongs to WebView2. `DESK_TABLE_TRIAL_DIR` names another folder, for one start.

## Taking it into the real window

### Rust side

1. `app/src-tauri/Cargo.toml`, under `[dependencies]`:

   ```toml
   desk-table-bridge = { path = "../../panels/table/bridge" }
   ```

2. `app/src-tauri/src/main.rs`, where the window is set up:

   ```rust
   use desk_table_bridge::{Project, Session, TableDesk};

   let tables = TableDesk::open(&data_folder.join("tables"), "Потребителят")?;
   tables.set_projects(projects);
   tables.set_sessions(sessions);
   app.handle().plugin(desk_table_bridge::init(tables.clone()))?;
   ```

   The folder belongs to the program and is not inside a project; it is made if it is missing. The name is the one under which the owner's own lines stand in a new table until he writes another in its form, „Как да пише за теб“. A table that exists keeps the name it was begun with. With tables from before the field was there, the name is taken from the newest of them. When `open` fails, the window should still open, without this panel.

3. `app/src-tauri/capabilities/main.json`, in `permissions`:

   ```json
   "desk-table:default"
   ```

4. Where the window is built, `.general_autofill_enabled(false)`, which the tasks panel already needs: otherwise WebView2 writes what is typed into a file of its own.

What the Rust side tells, and when. All of it returns at once, and the page hears of it by itself.

| When | Call |
|---|---|
| At the start, and when a project is added, moved or removed | `set_projects(all)`: number and full real path. The panel reads and writes only through the files library, inside that folder |
| At the start, and after each change among the sessions that are not closed | `set_sessions(all)`, the table below |
| The user removed a project from the program | `forget_project(number)`. The files of its tables stay in the project |

A `Session`:

| Field | What it is |
|---|---|
| `number`, `project` | The numbers of the window. The number of a session stays the same over a restart, or its seat is empty until the user gives it another |
| `name` | As the user sees it. `None` when it has none |
| `program` | `Claude Code` or `Codex`, in these words: the marks go by them. Any other name is allowed, and then all is marked as not known |
| `account` | `Личен` or `Служебен`. **Never an email:** it is written into the file |
| `maker` | Who makes the model that answers, for example `Anthropic`. `None` when the window does not know, and then the session counts as of another maker |
| `writes` | `false` when its settings let it change no file. Then its text asks for an answer in the conversation, and the user puts it on the table with a press |

**The choice about two makers** is kept by the bridge, for each project, in its own data. The window keeps nothing and asks nothing.

### Web side

1. The window imports it by its files, `../../../panels/table/src`, as it does the tasks, so nothing is installed. `markdown-it` and `svelte` stay in `resolve.dedupe` of `vite.config.ts`, as the files panel asks.

2. ```svelte
   <script lang="ts">
     import { TablePanel } from "../../../panels/table/src";

     // A paste without Enter: `pasteInto` of the terminal panel, `putInto` of the Codex panel.
     async function handOver({ session, text }: { session: number; text: string }) {
       const why = refusal(await (isTerminal(session) ? pasteInto : putInto)(placeOf(session), text));
       if (why) throw new Error(why); // a sentence for the user
     }
     // Each of the others may be left out, and then only its own part of the page is not there.
     async function answerOf(session: number): Promise<string | null> { … }
     function go(session: number) { … }
     const talks = (session: number): boolean => …;
     const stands = (session: number): Stand | null => …; // "works", "waits", "off" or "free"
     async function kept(project: number): Promise<Kept | null> { … }
     async function keep(project: number, what: Kept) { … }
   </script>

   {#snippet mark(session: number)}<Standing {session} />{/snippet}
   <TablePanel {project} {handOver} {answerOf} {go} {talks} {stands} {mark} {kept} {keep} />
   ```

   It fills its parent, which must have a height. `Stand` and `Kept` are types of the package.

3. Before the window closes: `await keepTables()`, from the package. It writes at once what still waits for its moment, and gives the projects of which it could not.

| What the panel calls | What the window does |
|---|---|
| `handOver({ session, text, waits })` | Puts the text into the session as it is, without Enter. It resolves when the text is there, and refuses with an `Error` whose words are for the user. This is the only way from a table to a session. `waits()`, asked when the text is there, says whether the question is still open: only then the session comes to the front with the keyboard, or an Enter that he presses elsewhere would send the turn |
| `answerOf(session)` | The last answer of a session, for „Сложи отговора…“. Without it, or with `null`, the user pastes it himself |
| `talks(session)` | Whether the session is a conversation. Then its answer can be put on the table from there also when it may write files: such a session sometimes answers in the conversation all the same |
| `stands(session)` | What the session does now. `waits` is a permission or a question that waits for the user, `off` is one that is not started. Neither gets a turn: a text that is pasted then may be taken for his answer, or has no line to go to. `works` gets one, and he is told that it will wait. Read in the page, so it must be state that the page follows |
| `mark(session)` | The same as the window says it elsewhere, with its own sign and words. Drawn at each seat, in a turn and in the choice for a new table |
| `kept(project)`, `keep(project, what)` | Where he was, and what he typed and did not put on a table: the open table, the question and the seats of a new one, and his line. `keep` comes 0.4 seconds after the last change, `kept` once for each project. **These are his words:** where he does not want texts to be kept, the window keeps only `file`. When `kept` refuses, nothing is written over what could not be read, and the page says so |
| `go(session)` | Shows the session. Without it there is no button |

Nothing is needed for the end of a turn: the panel sees it in the file.

## What a user of the panel must know

- **The text that is shown is the text that goes.** What the program in the session may take as its own is marked in it, by the rules of the tasks panel. Nothing is taken out.
- **What another seat wrote is not in that text,** only the path of the file is, unless the user ticks the news. Then it stands as a quotation, with `>` before each line.
- **„Подай хода“ writes the heading of the turn into the file, and only then gives the text.** When the session refuses it, the turn waits and can be given again or called off.
- **After a restart nothing is sent.** A turn that was awaited is still awaited.
- **When more than the part of the seat changed,** the panel says on which line and puts nothing back. The table waits until the user has seen it.
- **On a table nothing opens.** Links, pictures and tags are shown and lead nowhere.
- **The rules on the table are words.** That a seat changes nothing else in the project can be ensured only by the settings of its own program.
- **What he has written and not yet put on a table** is kept while the page lives, also when the panel is closed. It is on the disk only if the window gives `keep`, and it goes from there when it is on the table. A note for a turn, an answer and a summary that are open in a question are not kept.
- **A session that waits for him or is not started gets no turn.** That is asked again at the press, before the heading is written: it may have begun to wait while the question was open.
- **The choice about two makers is asked by the core at each step,** also when a turn is given again. Without it the text of a turn is not even shown, so no quotation leaves.
- **The bridge writes no log.**

## Colours

By the names of [the look](../../theme/README.md): `--text --soft --card --line --accent --good --wait --bad --hover --focus --field --field-line --float --float-line --shadow`. Each has a value of its own beside it, so the panel works without a file of colours, in light and in dark. The buttons are the exception: they need the names of the look.

**What a look gives this page** beside the colours are the names `--f-table-…`: the corners, the headings, the code and his own lines. What each is, and the seven files: [its folder](../../theme/looks/panels/table/README.md). Behind every name stands here what the two older looks draw.

**The buttons** take their forms from `../../theme/controls.css`, which `src/index.ts` loads: `data-control` is `main` or `quiet`, and no button of the table is a sign alone. "Ход" stands once for each seat, so none of them is the main button; the main one is in the question that it opens. The shared rules in `TablePanel.svelte` are for the fields only. The check is the one of the files panel, `../files/scripts/forms.mjs`, and the trial window has the same switch "Бутони" (`../files/trial/forms.ts`).
