# The question for a secret

A session of Claude Code, Codex or OpenCode can run one command with a key in it and does not see the key. This panel is what the user sees of that: the question with its three answers, a quiet line for each command that runs, what was refused, and the page „Ползване на тайните“ with the list of the uses. The rules are in [desk-secret-use](../../crates/desk-secret-use/README.md); the secrets themselves are kept by [„Тайни“](../secrets/README.md). The panel depends on nothing in `project-desk/app/`.

| Path | Holds |
|---|---|
| `src/` | `Corner.svelte` is what lies over the work: the question, the lines, the notes. `Question.svelte` is one question, `Command.svelte` a command as it is, `UsesPage.svelte` the page. `Password.svelte` is the field that comes after a "yes" while „Тайни“ is locked, with its words in `lockWords.ts`. `words.ts` has every word that is not the library's, `bridge.ts` the commands, `now.svelte.ts` what both parts read. Of the helpers: `HelperPage.svelte` is the page „Помощници“, `HelperTask.svelte` the middle of a question, `HelpersToday.svelte` the button over a session, `asked.ts` puts the two kinds of questions in one row, `helperWords.ts` and `helperBridge.ts` have their words and commands |
| `bridge/` | A Tauri plugin between them and the library. `desk.rs` keeps what waits, runs and was refused; `past.rs` puts the written lines together, one entry for each request; `helpers.rs` keeps what he chose for the helpers and tells of what they did |
| `trial/` | A small window only for trying it, with two made-up sessions. No part of the product |
| `scripts/` | `*.test.mjs` are the tests; `trial.mjs` works in the built trial window; `window.mjs` opens and drives it |

## Build, test, try

In PowerShell, in this folder. Needed: Node with npm, Rust from 1.101, the C++ build tools, WebView2.

| Command | What it does |
|---|---|
| `npm ci` | Gets the packages named in the lock file, the same as those of the other panels |
| `npm test` | The words, the buttons, that the page and the bridge name the same commands and write no log |
| `npm run check` | Checks the TypeScript and Svelte code |
| `cargo test -p desk-secret-use-bridge` | What the page is told and what it may do |
| `cargo build --release` in `../../crates/desk-secret-use` | `desk-secret.exe` and the stand-in for a session. The trial window takes them from there, and without them it does not open |
| `npm run app:build` | Builds the trial window into `target/release/` |
| `npm run trial:servers` | The page of the MCP servers, in the same window |
| `npm run trial` | Works in the built window. It is on a desktop of Windows that is not shown, through the launcher in `project-desk/quiet`, which has to be built first. Two to four minutes; a folder after `--` gets the pictures |

**What is real in the trial window:** the library, `desk-secret.exe`, the pipe, the jobs, the commands that run, PowerShell among them, and the list that is written down. **What is played:** the two sessions, by `desk-secret-stand-in.exe`; the clipboard; the secrets are made up. The data of the trial are in `%LOCALAPPDATA%\Project Desk Secret Use Trial`; `DESK_SECRET_USE_TRIAL_DIR` names another folder and `DESK_SECRET_USE_TRIAL_PATIENCE` how many milliseconds a question waits, both for one start.

**How a new trial waits.** As in the terminal panel, with the same [wait.mjs](../terminal/scripts/wait.mjs): it gives `check` the question and not the answer, and ends with `finish(number)`. `npm test` fails at a script that does otherwise.

## The rules of the question

- **It never takes the keyboard.** It comes over a part of the work, in the upper right corner, and what is typed goes on where it was going. A press with the mouse on it does not take the keyboard either.
- **A button works a second after the question is seen,** and again a second after the window came in front, after the question was folded and opened, after another question came in its place, and after a box of the window (`dialog`, opened with `showModal`) closed over it. What is pressed before is no answer.
- **A question that comes while such a box is open waits under it.** Its time goes on. It is said for a reader of the screen when the box is closed, for nothing under a box is read aloud.
- **The two buttons that say yes work only after the end of the command was on the screen.** „Не“ does not wait for it.
- **A key that is held down is no answer:** only a press that begins on the button counts. After an answer with Enter the keyboard goes back when the key is let go, so that its repeats are not typed in a terminal.
- Escape takes the keyboard back and answers nothing.
- A reader of the screen is told of each question once, by a line of its own (`role="status"`).

## The helpers

A session can give a small task to a cheaper model of Ollama ([what is sent and what it costs](../../crates/desk-helper/README.md)). The question is the same box with the same rules, and the middle of it is the task: its beginning, and all of it on a press. The buttons that say yes wait for the end of the beginning, with the most that it costs above it.

- **Nothing is chosen for him.** Without a ticked model, a key of this project and a most for a day no session gets a helper, and no session hears why.
- **The choices stand in the database of the window** (`Keeps`): the models, the key by its number, when he is asked, for each project; the most for a day, one for all. In a file of their own a session, which runs as the user, could write itself „without asking“ with one line. The database is no wall either, only not as near. A project is known by its number and its folder together. What cannot be read stops everything until he chooses again.
- **The question says how many signs would be sent and what they cost at most, above the text.** What is not seen, or turns the text round, stands in it as U+… and is sent as it is.
- **„До края на сесията“ is for the model in the question and for an answer of at most that length.** The page names both, with „Отнеми разрешението“. What waits for a place is asked about again after it is taken back; what was sent goes on until „Спри“.
- **When the record of the costs shows less than was spent, nothing goes out** until he presses „Продължи, брой само записаното“. The window gives the second place where the costs are kept (`Second`).
- **„Питай помощник“ (`HelperOwn.svelte`, `own.svelte.ts`)** is his own task to one of the ticked models. „Изпрати“ opens only for the text and the model of which he has seen the size and the most; his press is the yes for that one. The answer is a text for him to read. It is kept until the window closes, on no disk. Into a session it goes by `into.put`, which has to leave it unsent, and so does the line for `CLAUDE.md`.
- An account that is paid with a key gets no helper: the window says so by `Session::helpers`.

## The MCP servers

`ServersPage.svelte`, opened from „Тайни“: the list, the form (`ServerForm.svelte`) and what a server would run (`ServerSeen.svelte`). **The page starts nothing;** the rules are in [desk-secret-use](../../crates/desk-secret-use/README.md).

- **„Да, може“ is for what was on the screen.** The page gives back the `print` of what it has shown. When the line or a file is another by then, nothing is kept and he looks again.
- **One that has changed says so in the list and is not to be started,** until he has looked at it and said yes again. The list reads the disk each time it is opened.
- A key is offered only when it is allowed for all projects of the server. The value never comes to the page.
- **An address with a key** is asked by the window, and the page says so: a session gets only `desk-mcp`. It says too that what a server sends without being asked does not reach the session.
- The window gives the place where they are kept (`KeepsServers`, one text and one mark for each) and its projects.

## In the real window

By path, as the other panels. No package is added.

```rust
use desk_secret_use_bridge::{Helpers, PATIENCE, Session, Setup, UseDesk, init};

// One for the whole program. `folder` is the one of project-desk.sqlite, `choices` a place in it (`Keeps`).
let chosen = Helpers::at(&folder, choices);
let helpers = chosen.setup(None, Some(second));
let desk = Arc::new(UseDesk::start(Setup { store, folder, variables, patience: PATIENCE, helpers }, chosen)?);
app.handle().plugin(init(desk.clone()))?;

// For each start of a session: before it, when it runs, when it is renamed, when it has ended.
let word = desk.word()?;                 // word.variable() goes into its variables
desk.begin(&word, Session { id, name, project, project_name, folder, first, group, helpers: true })?;
desk.rename(&id, name);
desk.end_of(&word);
```

```svelte
<!-- in the element that holds the tabs or the conversation; it must have `position: relative` -->
<SecretQuestions bind:this={corner} only={onUses ? "questions" : undefined} />
<!-- corner.reach() for a key of the window: brings the keyboard to the question -->

<!-- `into`: the open session of that project, if it runs; `ownOf(number).take(text)` before it brings a text for his own task -->
<HelperPage project={{ number, folder, name }} back={…} copy={…} toSecrets={…} into={{ name, helped, put }} />
<SecretUsesPage back={{ words: "← Тайни", go: leave }} sessions={[{ id, name }]} tells={(id) => toldAtStart(id)} />
```

- **`line` on the page of the uses** opens the part with the text that a session gets at its start: he came for it. `tells` gives that text, made by the same function as for the start (`desk_secret_use::told`), or nothing for a session that cannot ask.
- **`secretUses.now.running` is what works now,** for the question at closing: which session, and the names of its keys.
- **`desk.store_changed()` after each change in „Тайни“:** a yes until the end goes at once where the key is not for that project any more.
- **`end_of` and not `end`** where a session can be started again in the same place. The end of its earlier program can be heard after the later one runs, and `end`, which goes by `id`, would take the word of both.
- **`only="questions"` while the page of the uses is in front.** That page shows itself what runs, with „Спри“, and what was refused, so the corner has only the question there and lies over none of its words. A command can work for hours: the main window gives the lines and the notes only where a session is in front, and only questions on every other page.
- **The window says where the corner stands,** by the box around it. In the main window that is under the head of the session, or of the page, because buttons are there; it is always so high and so wide that a question can be read whole. `app/scripts/trial-secret-use.mjs` looks that no button lies under it.
- **`desk.hear(|waiting| …)` tells the window itself which questions wait,** each with its number and the session, and nothing of the command or the secret: for a notice of Windows. It is called under a lock, so it only passes the word on and does not ask the desk from there.
- **`desk.cannot(why)` when no session can get a word,** for example without `desk-secret.exe` beside the program. The page then says why, instead of an empty list that looks as if nobody had asked.
- **A plain terminal gets no word:** a PowerShell of his own is no session of a client. The page says so.
- **`SecretQuestions` once, over the place where he works,** so that a question is seen from every page. It takes no room in the layout: a terminal under it does not get another size.
- **The permission is `desk-secret-use:default`, and only for the page of the main window.** Who has the command `answer` can say yes in the place of the user. A page from outside, a preview and a terminal must not have it.
- **When the program ends, the plugin ends the commands** at `RunEvent::Exit` and that is written down. A program that ends in another way must call `UseDesk::close` first. After one that is ended by force Windows ends the commands, and in the list the use has no end: „Не се знае как е свършила“.
- `id` is the name of the session in the window; `rename` changes only the words.
- The clipboard is given by the window: on the page of the helpers `copy` gets the line for a session that runs already. **The program writes nothing into a project.**

## What the page is told

One list of what is now, sent whole after each change: the questions that wait, the oldest first; the commands that run; the last six that ended; one note for a session. No value is in it and no output of a command. A note goes when he reads it, when the session asks again and gets it, or when the session ends, except the one that says why a question went: it stays until he reads it or the session is started again. That a session may not ask any more stays until „Нека пита пак“.

## Known limits

- **The end of a session has two sets of words.** Windows ends the session and the `desk-secret` that waits in it together. Which of the two is heard first is not certain, so he reads „сесията приключи“ or „сесията се отказа от нея“. The command is stopped at once in both cases.
- **A session has the project name of its start.** When the project is renamed while it runs, its questions show the old name until the session is started again; the folder is the same.
- **He can still press without reading.** The second and the end of the command only keep a press that was meant for something else from being an answer.
- The end of the command counts as seen when it was drawn in the window. That another window lay over it is not known to the page.
- The hour in the list is that of the computer.

## While „Тайни“ is locked

`answer` then says `locked` and the question waits on. The page puts the field for the password in the place of the three buttons and sends the same answer once more, with the password. A wrong one is no "no". When the session goes while he types, the field stays, says so and takes the keys until he closes it: the rest of the password would go into a terminal otherwise, and a session would read it.
