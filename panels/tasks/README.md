# The tasks panel

The window half of the lead session in Project Desk: „От предложение“ with its preview, the approval, the queue with every reason, the hand-over, and „Към водещата“. It stands on [desk-tasks](../../crates/desk-tasks/README.md), which decides what may start and remembers everything, and depends on nothing in `project-desk/app/`.

**Nothing goes to a session without a press by the user, and never with Enter.** Tried with made-up sessions only. No Claude Code and no Codex has been started with it.

| Path | Holds |
|---|---|
| `bridge/` | The Rust library `desk-tasks-bridge`, a Tauri plugin. It holds the one `Tasks`, hears the host, does what the page asks, and tells both what became different |
| `src/` | The panel for the page, in Svelte. Every word of it, and the texts for the sessions, are in `src/words.ts`, in both languages; `src/keeper.ts` gives what is typed to the disk; what a client may take as its own in such a text is found in `src/marks.ts` |
| `trial/` | A small window only for trying it, with a lead session and three workers that are made up. No part of the product |
| `scripts/` | `trial.mjs` works in the built trial window; `window.mjs` holds its keys, mouse and questions to Windows; `marks.mjs` tries `src/marks.ts` without a window, `next.test.mjs` which button of a task is the main one, `rows.test.mjs` what the row of a task says and `view.test.mjs` what the page of a task says of its checks, drawn without a window, `result.test.mjs` that a saved result does not come back as unsaved, `forms.test.mjs` looks for a button without its form, `wait.test.mjs` for a check of `trial.mjs` that waits a fixed time ([how a trial waits](../terminal/scripts/wait.mjs)) |

## Build, test, try

In PowerShell, in this folder. Needed: Node with npm, Rust from 1.101, the C++ build tools, WebView2.

| Command | What it does |
|---|---|
| `npm ci` | Gets the packages named in the lock file |
| `npm test` | The Rust tests, which button of a task is the main one, what its row says, and the forms of the buttons. About 15 seconds after the build |
| `npm run test:marks` | What is found in a text for each client, without a window. Under a second |
| `npm run check` | Checks the TypeScript and Svelte code |
| `npm run app:build` | Builds the trial window into `target/release/`. The first build took under 4 minutes |
| `npm run trial` | Opens the built trial window many times, works in it and measures. On a desktop that is not shown ([quiet](../../quiet/README.md)), about 6 minutes, longer on a busy computer. `npm run trial -- --no-times` leaves out the measuring, `--kept` tries only what is typed and not pressed; a folder after `--` gets pictures. `DESK_TASKS_TRIAL_PROGRAM` names another build |

The trial window is `target/release/desk-tasks-trial.exe`. Its data is in `%LOCALAPPDATA%\Project Desk Tasks Trial`: `tasks` is the database, `webview` belongs to WebView2. `DESK_TASKS_TRIAL_DIR` names another folder, for one start.

The trial window has the switch "Бутони" of the files panel (`../files/trial/forms.ts`): the three variants of the forms in `../../theme/controls.css`, until the user names one. It starts at "2: само думи" and is not kept.

## Taking it into the real window

### Rust side

1. `app/src-tauri/Cargo.toml`, under `[dependencies]`:

   ```toml
   desk-tasks-bridge = { path = "../../panels/tasks/bridge" }
   ```

2. `app/src-tauri/src/main.rs`, where the window is set up:

   ```rust
   use desk_tasks_bridge::{TaskDesk, Told, Trouble};

   let tasks = TaskDesk::open(&data_folder, move |told| match told {
       Told::Task(task) => overview.task(task),        // `Desk` of the overview panel
       Told::Gone(number) => overview.forget_task(number),
   })?;
   tasks.set_projects(projects)?;
   tasks.set_sessions(sessions);
   // Then `overview.begin(names, sessions, memory, &tasks.tasks())`.
   app.handle().plugin(desk_tasks_bridge::init(tasks.clone()))?;
   ```

   `data_folder` exists, belongs to the program, and is not inside a project. When `open` fails, the window should still open: `Trouble::from(error)` says which of a few things it was.

3. `app/src-tauri/capabilities/main.json`, in `permissions`:

   ```json
   "desk-tasks:default"
   ```

4. **Where the window is built, `.general_autofill_enabled(false)`.** Without it WebView2 writes what is typed in the fields into a file of its own, `Web Data`, a goal or a result among them. Measured; `autocomplete="off"` on the fields does not stop it.

A `TaskDesk` is cheap to `clone()` and can be used from every thread. A call that changes something is on the disk before it returns, in some thousandths of a second, so do not call it on the thread of the window.

### What the Rust side tells, and when

| When | Call |
|---|---|
| At the start, and when a project is added, moved, or gets another lead session | `set_projects(all)`: number, full real path, lead session |
| At the start, and after each change among the sessions that are not closed | `set_sessions(all)`: number, project, name, program, account id and account name. Only these can get a task |
| The user removed a project from the program | `forget_project(number)`. It removes its tasks for good, and refuses while one is in work |
| The client says that the session works | `works(session)` |
| It waits for the user | `asks(session, question)` |
| A command of it ended by itself, or it wrote files | `did(session, turn, Did)`: returns at once, and the files are looked at on another thread. `turn` is when its turn began: what is from before the task is not of it |
| Its turn is over, and that was not a question | `answered(session, Answer { text, files })`. What is not known stays empty. It is offered to the user in „Към водещата“ and not written down |
| The turn of the lead session is over and it waits for others | `steps_aside(session)`, instead of `answered` |
| Its turn failed, or its program ended | `failed(session, why)`, with the word of the client, such as `rate_limit` |

- **By the number of the session, not of the task.** A session has one task at a time and the bridge knows which. For a session without one the answer is `Late` and nothing changes, so the host can pass on everything.
- **Say `works` only for a turn that began after the hand-over.** A session that was still busy when it got the text would otherwise seem to work on it. The simplest way is to refuse the hand-over while the session works.
- **After a restart** what was in work is interrupted, a task that waited for the user too, and no task belongs to a session until he hands one over. `works` of a session that was started again changes nothing.
- **The files of a task are looked at from the page.** `look(project)` is asked when the panel comes on the page and at `again()` of the panel, which the host calls when a session has ended its turn or a file was saved. While the panel is not on the page nothing is looked at.
- `told` is called while the tasks are held: pass the word on, and call nothing of `TaskDesk` there.

### Web side

1. In `project-desk/app`:

   ```powershell
   npm install --save-exact ../panels/tasks
   ```

2. ```svelte
   <script lang="ts">
     import { TasksPanel, type HandOver, type Where } from "desk-tasks-panel";

     // A paste without Enter: `pasteInto` of the terminal panel, `putInto` of the Codex panel.
     async function handOver({ session, text }: HandOver) {
       const why = refusal(await (isTerminal(session) ? pasteInto : putInto)(placeOf(session), text));
       if (why) throw why; // a sentence for the user
     }
     async function stopWork({ session }: Where) { … }  // interrupts, or throws a sentence
     function go({ project, session }: Where) { … }     // shows the session
   </script>

   <TasksPanel {project} {handOver} {stopWork} {go} />
   ```

   `changes`, if it is given, shows what is changed in the project. It fills its parent, which must have a height. In a place narrower than 620 points the chosen task takes the room of the list.

| Call | For |
|---|---|
| `showProposal(project, text)` | „От предложение“ on an answer or on a marked part of it. Show the panel, then call it. It writes over a proposal that is there, also over one from an earlier run: ask first when `placeOf(project).shown?.changed` |
| `showAnswer(session, text)` | „Към водещата“ on a marked part of what a session wrote. `false` when that session has no task |
| `showTask(project, task)` | A row of the overview that is a task: `go` there gives its number |

**A text can reach a session only through `handOver`.** It also gets `waits`: asked when the text is there, it says whether he is still where he pressed. Only then the session comes to the front with the keyboard. For a task the bridge says `Taken` first, once, and only then is `handOver` called; when it refuses, the task is given back to the queue and the sentence stays with the task.

## What a user of the panel must know

- **The text that is shown is the text that goes.** Nothing is added to it later.
- **What the client may take as its own is marked in it,** and said below it with its line; the button tells how many places there are. A whole edge: the client is known to do it. A broken edge, „Не е сигурно“: it is possible, or not described. Nothing is taken out or changed, and the user can hand the text over. The rules are by the program of the session, `Session.program`; for a name that is neither `Claude Code` nor `Codex` everything is marked as not known.
- **A sign that is not seen,** or that turns the direction of the letters, is drawn by its number, `⟨U+200B⟩`. It is still in the text, and the paste or the client may leave it out. The library refuses those that turn the direction already in a draft and in a result.
- **Who vouches for a condition is said beside it.** „Ти: …“ is his own check, with its hour; „Сесията казва: …“ is what the session says, and it fills nothing until he presses „Потвърждавам го“. A proof from before form 3 of the database is said to be of nobody known, and fills a condition of a task under review only when he presses „Потвърждавам го“.
- **„Видяно: …“ is a command that the app has seen end.** It is seen only in a conversation, not in a terminal, and the page says that nobody has seen what it checked. When the session itself wrote tests, settings of the tools or a file that the command names, they are named beside it. It fills a condition by itself when that names exactly this command in back quotes; the draft shows which commands will be asked for, and the assignment asks the session to run each alone. For any other he presses „Избери команда…“ and „Това е проверката“. One that ended with an error is said with ✕ and fills nothing; an earlier good end of the same command cannot be chosen after it. While the result waits for him, the same command counts again when the session runs it.
- **In which folder a command ran is not told by Claude Code,** only the one in which the conversation began. So a command of a helper, or after a command with `cd` in it or a tool that changes the folder, fills nothing by itself when it ended well; one that ended badly still counts. „може да е пусната в друга папка“ stands beside it in the list. The mark belongs to the session and stays until the app is closed. Codex names the folder of each command (`exact`), so no mark is put there. Codex writes each command with the shell around it (`powershell.exe -Command …`, seen with 0.180.0); the window takes that off before it tells the command. In another form the command is that of no condition, and he can still choose it.
- **His press speaks only for the files that he has seen.** What was changed since the result was saved, or since his last check, is listed over the conditions („Сменени, откакто върнатото беше записано…“), and goes with each press; if it is another list by then, nothing is written and he sees the new one.
- **When a file is changed after his check,** the task names it, says who was seen to write it last or that nobody knows, and asks for a new check. The same content again, for example after Git put it back, ends the warning. A result that waits for him is looked at always, one that he has accepted for seven days; later only when he opens it. He may accept with an old check, but only with the files that he has seen: if they were changed once more, he is told first.
- **A task on a copy of its own fills nothing by itself:** nobody says where the copy is, and a good end in the original says nothing of it. He can choose the command.
- **What the session does while the result waits is of that task,** the commands and the files alike. A file that it writes then and that the result does not name stands on the page and is offered in „Промени резултата…“; until he takes it, nobody follows it.
- **What is not followed is said:** a list that is empty or over 500 files, a task that worked on its own copy, a folder in the list. `.env` and its like and a file over 50 MB are never opened: for them size and hour count.
- **The files that the session was seen to write** stand in the form of the result from the beginning.
- **Other files that were written while the task was in work** are offered in the form of the result, where the task may write, and nobody knows by whom. `.git`, `node_modules` and `target` are not entered.
- **„Подадена“ is not „Работи“.** In a terminal the user presses Enter himself; until the client says that it works, the task only has its place. „Не стигна“ puts it back.
- **A fault in the text is corrected in the text, a fault in a task in its fields.** While the text has one, nothing can be approved: a part of it was not understood, so tasks may be missing.
- **A new name of a draft is followed** by the drafts that depended on the old one.
- **The reason „Няма място“** also counts those that may start before it. The user can hand such a task over first while a place is free.
- **What is typed and not pressed is stored too:** a proposal that is not approved, with every correction, for each project; a result that is not saved, for its task; and when the lead session was given a result. After a start the panel shows them again and says from when they are. A proposal goes away by „Одобри“, by „Прочети отначало“, which reads its text anew, by „Махни“ for one draft, or when the field is emptied; a result by „Запази“, „Откажи“ or another attempt. Nothing else takes them away but the removal of the project.
- **Where:** in the database of the tasks, `tasks.sqlite` in the folder that the window gives to `TaskDesk::open`, tables `unapproved` and `unsaved`. The checks are there too, in `checks`, `check_files` and `last_files`, the commands that are checks in `runs` and `run_files`, and the files that were seen in `writes`. In no log, notice or error text.
- **What a sudden end can cost:** what was typed in about the last quarter of a second. The first change is written at once and the newest state every 250 ms after it, `WAIT` in `src/keeper.ts`, while something changes. In 15 sudden ends in the middle of quick typing 0 to 248 ms of it were lost (28 December 2026). What is on the disk is always one whole state. When it cannot be written, the page says so.
- **Not stored:** the other commands of a session, of which the last 20 of each task can be chosen while the app is open (the page says it after a new start); a note for another attempt, a check that is typed under a condition and not added, a text of an assignment before „Предай“, and which task was open.
- **The account of a session never reaches the list on the page as an id;** the id is in the details of a task, as the library stores it. Neither is an email.
- **The bridge writes no log.** The types that hold texts have no `Debug`. For a log use `{:?}` of a `Task`: numbers and states.

## What is marked, and by what

The rules are of 27 December 2026, for Claude Code 2.1.280 (its documentation and list of changes) and Codex 0.180.0 (its source). The sources, claim by claim, are in the report of the task. Neither client was started for this. When a client is updated, read them again.

| In the text | Claude Code | Codex |
|---|---|---|
| `/name` as the first word of the text | a command, at Enter | a command, at Enter; in a terminal only |
| `/name` as a word by itself later | permission for a skill with that name | nothing |
| `!` as the first sign of the text | the shell, from the paste on; it runs at Enter | the same, in a terminal only and up to 1000 letters |
| a later line that begins with `/` or `!` | as the row above; and versions before 2.1.282 could send a paste line by line, so that it became a command | nothing |
| `@name` | a file, a folder or an agent, at Enter | nothing, but at the very end a list of files opens, if one is found, and Enter chooses from it |
| `@` inside a word | not described | nothing |
| `ultrathink`; `ultracode` | more thinking; many agents, for a pasted text not described | nothing |
| `&` as the first sign | an earlier version sent it to the cloud; now not described | nothing |
| the name of a picture | may be attached; when, is not described | only when the text is nothing else |
| `$name`, `[$name](…)`, `[@name](plugin://…)` | nothing | the instructions of a skill or a plugin are added, also in a conversation outside a terminal |

A sum such as `$100` is not marked, although a skill could have such a name. The panel does not know which skills and files there are, so it marks by the form only.

## Colours

By the names of [the look](../../theme/README.md): `--wait --bad --accent --good --soft --text --card --line --hover --chosen --on-chosen --focus`. Each has a value of its own beside it, so the panel works without a file of colours, in light and in dark. The buttons are the exception: without the names of the look the main one has a line and no fill, and the ring of the keyboard is not drawn on it.

**The buttons** take their forms from `../../theme/controls.css`, which `src/index.ts` loads: `data-control` is `main` or `quiet`, and no button of the tasks is a sign alone. The shared rules in `TasksPanel.svelte` are for the fields only. A row of the queue and a line of "Това трябва да се поправи" are rows and no controls. The check is the one of the files panel, `../files/scripts/forms.mjs`.

**One main button in a place.** For a chosen task `src/next.ts` says which, and it is the one place to change it:

| Where the task stands | The main button |
|---|---|
| It may be handed over | "Предай…" |
| He has typed a result and not saved it | "Към водещата…", "Върни резултат…" or "Промени резултата…": the way back to it |
| "Подадена, чака да започне" | "Отвори сесията": Enter is pressed there |
| "Чака те: въпрос по задачата" | "Отвори сесията" |
| "Отговори: избери какво да се върне" | "Към водещата…", or "Върни резултат…" without a lead session |
| "Резултат за преглед", and something is missing for "Приеми" | "Промени резултата…" |
| "Резултат за преглед", and nothing is missing | "Приеми" |
| Stopped, interrupted or failed | "Дай я пак…" |
| It waits its turn, the session works, or it is done | none: the next step is not the user's |

In a form that is open the main one is the button that does what the form is for. In "От предложение" it is "Прочети" until the text is read without a fault, and then "Одобри".
