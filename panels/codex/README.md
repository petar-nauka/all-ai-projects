# The Codex panel

The window half of a managed conversation with Codex in Project Desk: a panel that shows who is logged in, what the person wrote, the answer as formatted text while it comes, and every request for approval, which waits until the person decides. Under the line for writing the person chooses the model, how long it thinks, a picture, a skill, and reads how much of the subscription is used. A picture is pasted, dropped or picked. A file of the project is named with `@`, and a message can be added while Codex works. Codex reviews the changes of the project from its conversation, and what it finds leads to the files. A conversation is shown again at once after the program was closed, and goes on at „Продължи“. It stands on [desk-codex](../../crates/desk-codex/README.md) and on [what every conversation needs](../talk/README.md), and depends on nothing in `project-desk/app/`.

Its tests and trials use the stand-in of that library only. What is said here of the real Codex was read in the description and the source of 0.180.0, unless it says otherwise.

| Path | Holds |
|---|---|
| `bridge/` | The Rust library `desk-conversation`, a Tauri plugin. It holds the conversations and the requests that wait, says when a conversation is written on the disk ([kept.rs](bridge/src/kept.rs)), and passes on what is dropped on the window. The parts of a conversation, the copy on the disk and the files after `@` are in [the common part](../talk/core/src) |
| `src/` | The panel: a Svelte component, `CodexPanel`, with `closeConversation`, `keepConversations`, `forgetConversation`, `conversationAt`, `conversations`, `watchConversations`, `putInto`, `nameFile` and `addPicture`. Here is what only Codex has: its head, its notices, the models, the skills, the limits, the review and the earlier conversations. The frame, the cards, the answer and the line for writing are in [the common part](../talk/src) |
| `trial/` | A small window only for trying the panel. No part of the product |
| `scripts/` | `trial.mjs` and `page.mjs` work in the built trial window; `more.mjs` tries there a message in the middle of a turn, the limits and a file by `@`; `steps.mjs` the work of a turn in one line, the message on the queue and a quotation; `review.mjs` a failure, a refused request, an answer to a form and the smallest place; `changes.mjs` a review of the changes, and `measure-changes.mjs` measures a long one; `kept.mjs` closes the window and opens it again; `said.mjs` searches in what was said; `pictures.mjs` pastes and drops pictures; `given.mjs` gives a file and a picture as the tree of files does; `forms.mjs` measures every button in every place of the panel, and `forms.test.mjs` and `outside.test.mjs` read the source: that each button has its kind, and that nothing is loaded by a path from outside this folder; `window.test.mjs` that the commands, what the window takes and every sentence of the page (`sentences.txt`) are what they were; `measure.mjs`, `measure-tabs.mjs` and `measure-more.mjs` measure there; `names.test.mjs` tries the names of files in the line and the words of the page; `markdown.test.mjs` compares the two copies of the rules for Markdown; `look.mjs` compares the colours on the page with the shared ones; `looks.mjs` looks at the seven looks of 2027; `window.mjs` holds its keys, mouse and questions to Windows, and opens the window on a desktop of Windows that is never shown |

## Build, test, try

In PowerShell, in this folder. Needed: Node with npm, Rust from 1.101, the C++ build tools, WebView2. Codex is not needed and is not started.

| Command | What it does |
|---|---|
| `npm ci` | Gets the packages named in the lock file. The tests need it in `../talk` too |
| `npm test` | The Rust tests, with the stand-in, and after them the six tests of the scripts, which need `npm ci` in `../files` too. About half a minute after the build |
| `npm run check` | Checks the TypeScript and Svelte code |
| `npm run test:markdown` | The rules by which an answer is drawn, beside those of the files panel. Needs `npm ci` in `../files` too. One second |
| `npm run test:names` | How a name after `@` stays whole while the line changes, what the lines of the limits and of the rules say, and when they are red. One second |
| `npm run test:forms` | Every button has its kind, a sign alone has its name and its hint, no rule of the panel draws a button. A second |
| `npm run app:build` | Builds the trial window and the stand-in into `target/release/`. The first build took 6 minutes |
| `npm run trial` | Opens the built trial window five times, works in it and measures. A turn that fails is among it, with what stands above it, on its tab and after the next one. About a minute and a half; leave the window alone meanwhile, and do not let the computer sleep |
| `npm run trial:page` | Opens it once: the formatted answer, the links, the line for writing and all that is under it, the head, a window that has the line of the head itself, the smallest window. About a minute. It does not touch the clipboard of Windows and opens no browser. With a folder as an argument it keeps pictures there |
| `npm run trial:more` | Opens it once: a message while Codex works, the line of the limits, a file by `@`. About a minute, with no clipboard and no browser. With a folder as an argument it keeps pictures there |
| `npm run trial:steps` | Opens it three times: a turn with ten steps that becomes one line with its time, one that fails in the middle, a message on the queue that goes, one that stays after a stop, after a failure and after the closing, the cross and a sudden end, a passage that is quoted. About a minute and a half, with no clipboard and no browser. With a folder as an argument it keeps pictures there |
| `npm run trial:review` | Opens it once: what failed is said once, what was refused or answered reads in words, a request in a panel of 300 points, the line of the rules, the words of the buttons, the contrast of the hint. About half a minute, with no clipboard and no browser. With a folder as an argument it keeps pictures there |
| `npm run trial:changes` | Opens it twice: what can be reviewed, what it costs, a review that goes on, what it found and where that leads, a stop, a failure, a sudden end, an earlier conversation. About a minute, with no clipboard and no browser. Needs Git. With a folder as an argument it keeps pictures there |
| `npm run trial:kept` | Opens it seven times: a conversation from before the closing, a line that was typed and not sent when its panel comes, goes and comes again before the first word of the bridge and when the page is loaded again, the same on a computer without Codex and when it is there again, „Продължи“ while one reads, another account, one that is not kept, a sudden end, one that Codex no longer has, a damaged file, a long one whose beginning was left out. About a minute, with no clipboard and no browser. With a folder as an argument it keeps pictures there |
| `npm run trial:past` | Opens it twice: the list of the earlier conversations, a search, one that is opened and goes on, a turn and a request that go on meanwhile, one that is gone, an empty list, a Codex that gives none, a Codex that is not started, two accounts, two folders, the smallest window. About a minute and a half, with no clipboard and no browser. With a folder as an argument it keeps pictures there |
| `npm run trial:said` | Opens it twice: a search in what was said over made-up kept conversations, one in two languages, one of the largest size, one that cannot be read, one of another account and one of another project; a place that is read, the keys, what a screen reader gets, the contrast in both looks and both themes, the smallest window, and a look through the data folder for the word that was typed. It says the times. About a minute, with no clipboard and no browser. With a folder as an argument it keeps pictures and the times there |
| `npm run trial:who` | Opens it once: who approves. The three choices, the second press, „ти“ in a turn of each, a Codex that refuses the choice and one that gives other rules. About half a minute, with no clipboard and no browser. With a folder as an argument it keeps pictures there |
| `npm run trial:trust` | Opens it once: what a project has set for Codex. What the question names, that nothing starts before the answer, „Да“, „Реши пак“, „Не“, a file that cannot be read, the card in English. About half a minute, with no clipboard and no browser. With a folder as an argument it keeps pictures there |
| `npm run measure:past` | What a list of 500 earlier conversations costs in time and in memory. About a minute; only when nothing else works |
| `npm run trial:pictures` | Opens it once: a paste of a picture, of a text and of both, what is refused, the larger view, a send, a message while Codex works, a drop, and a search of the data folder for the pasted picture. About half a minute, with no browser. The clipboard of Windows is neither read nor written: the page gets an event with made-up data, and the window is told of a drop in place of Windows. With a folder as an argument it keeps pictures there |
| `npm run trial:given` | Opens it once: a file and a picture that the window gives by their path, at the caret and with the panel away, what is refused and in which words, a link that leads out, the limits, the order of several at once, a send. About half a minute, with no clipboard and no browser. With a folder as an argument it keeps pictures there |
| `npm run trial:forms` | Opens it once: every button in every place, in the three variants of the buttons, both looks, light and dark: its size, its contrast, the ring of the keyboard; the three signs with their names; what „Копирай“ says after a press; the same without signs. About two minutes, with no clipboard and no browser. With a folder as an argument it keeps pictures there |
| `npm run measure:changes` | A review with 200 findings, the choice as Git gives it, and the page at rest with that list. About 4 minutes; only when nothing else works |
| `npm run measure:more` | The list of files in a project of 10,000 made-up files, and the page at rest with the line of the limits. About 4 minutes; only when nothing else works. With `--rest` only the second |
| `npm run measure` | What a long answer and one in 2,000 parts cost, and the page at rest. About 7 minutes; only when nothing else works |
| `npm run trial:looks` | Opens it once: what this panel draws itself beside the shared conversation, in the seven looks of 2027, light and dark: a request with the line of the limits, the review of changes with its menu, the earlier conversations, the line under a long answer in a place 455 wide, pictures and a file, a question, a failure. Every word against its ground, nothing at the edge, nothing lost by a change of the look. About half a minute, with no clipboard and no browser. With a folder as an argument it keeps pictures there, of the two older looks too; names of looks after it: only of them |
| `npm run trial:look` | Opens it three times: the colours in the four themes, and a change of theme while a request waits. About 15 seconds. All of these use one port, so one at a time. With a folder as an argument it keeps pictures there |

The scripts open the trial window through `../../quiet/target/release/desk-quiet.exe`, so that it never comes in front of the person: it is built as [its README](../../quiet/README.md) says, and with `DESK_QUIET_SHOW` set the window is seen.

The trial window is `target/release/desk-codex-trial.exe`; `desk-codex-stand-in.exe` stays beside it. With `DESK_CODEX_TRIAL_HOST` set it plays a host that asks about the account itself and says no while a file `hold` is in its data folder; `npm run trial` uses this. `DESK_CODEX_TRIAL_PROJECT` names a folder that every conversation takes for its project; without it each gets a made-up one, „Моят проект“. With `DESK_CODEX_TRIAL_DROPS` set the page may say itself that something was dropped, which only `pictures.mjs` does. With `DESK_CODEX_TRIAL_LINKS` naming a file, the address of a link is written there and no browser is opened. With `DESK_CODEX_TRIAL_NO_CODEX` set it plays a computer on which Codex is not found, until a file `codex` is in its data folder. Its data is in `%LOCALAPPDATA%\Project Desk Codex Trial`: `plays` holds a folder for each conversation, `homes` what the stand-in remembers of each, `kept` the kept conversations, `webview` belongs to WebView2. `DESK_CODEX_TRIAL_DIR` names another folder, for one start.

The scenes whose names begin with `review` are for a review of changes. The trial window makes a repository of its own in the folder of the scene, with made-up files, 24 commits and a few branches, and the stand-in plays the review. `DESK_CODEX_TRIAL_EARLIER` names the folder of a scene of an earlier window: its conversation is opened again. The tabs of the last time come back and wait for „Продължи“; with `DESK_CODEX_TRIAL_FRESH` set they do not. A tab that is closed with ✕ is forgotten for good. The scripts write the name of each folder that they make in the temporary folder of Windows before they use it.

„Пази разговора след затваряне“ is for the next conversation that is opened, and „Другия път с акаунта …“ plays that the session has another account at the next start.

With „Редът горе е на прозореца“ the trial window hides the head of the panel and shows a line of its own.

The trial window has a switch for the look ("Modern" or "2026") and the theme (as Windows is, light, dark). The choice is set before the first paint and kept for the next start of this trial window only. The switch is no part of the panel: it lies in `../terminal/trial/src/look.ts` and serves the trial windows of files, terminal and Codex.

## Taking it into the real window

**Rust side**

1. `app/src-tauri/Cargo.toml`, under `[dependencies]`:

   ```toml
   desk-conversation = { path = "../../panels/codex/bridge" }
   ```

2. `app/src-tauri/src/main.rs`, on the builder:

   ```rust
   .plugin(desk_conversation::init(me, conversations))
   ```

   `me` is a `desk_conversation::Me`: the name, title and version by which the program presents itself to Codex. `conversations` is a function `Fn(&str) -> Option<desk_conversation::What>`; see the next section.

3. `app/src-tauri/capabilities/main.json`, in `permissions`:

   ```json
   "desk-conversation:default"
   ```

**Web side**

1. In `project-desk/app`:

   ```powershell
   npm install --save-exact ../panels/codex ../panels/talk
   ```

   npm makes a link to each folder. The window needs the second one by its own name because it keeps to the links: without it the build stops at `desk-talk/…`. The two settings `preserveSymlinks`, in `vite.config.ts` and `tsconfig.json`, are needed as for the terminal panel, and are there already.

2. Where the conversation is shown:

   ```svelte
   import { closeConversation, CodexPanel, conversations } from "desk-codex-panel";

   <CodexPanel program="codex-work" place="session-17" account="Codex Работа" />
   ```

   `account` is the name that the window has for the account. It may be left out: then the email that Codex gives is in the head.

3. **A window with a line of its own above the conversation** hides the head of the panel with `head={false}`, and shows and does the same through `conversationAt(place)`:

   ```svelte
   const above = $derived(conversationAt("session-17"));

   <CodexPanel program="codex-work" place="session-17" account="Codex Работа" head={false} />
   ```

   | Of the head | For the window |
   |---|---|
   | The state of Codex in a word or a few | `state`: `{ words, mark }`, for example `{ words: "Чака теб", mark: "wait" }`, or `{ words: "Грешка: лимитът е достигнат", mark: "bad" }` from a turn that failed until the next one begins. `mark` is `"good"`, `"wait"`, `"bad"` or `""` |
   | The account | `account`: `{ words, warns }`. With `warns` it must be shown: nobody is logged in, the login is a key for the API, the account is another one or is not confirmed |
   | The model of the last turn | `model` |
   | "По-ранни разговори" | `pastOpen`, true or false, to read and to set. The panel draws the list, over the conversation; see [The earlier conversations](#the-earlier-conversations) |
| "Подробности" | `details`, true or false, to read and to set. The panel draws them, over the conversation |
   | "Спри процеса", while `canEnd` | `askToEnd()`: the question stands in the panel, and Codex ends only on the "yes" there |
   | "Пусни отново", while `canStart` | `start()` |
   | The process | `stage`: `"starting"`, `"alive"`, `"failed"` or `"ended"` |

   All of these change by themselves on the page, as `$state` does. It is the same object at each call, also before the panel is on the page. **While the panel is not on the page** `state`, `account`, `model` and `stage` are `null` and the buttons do nothing; `watchConversations` tells of a conversation whose panel is hidden. When the panel leaves the page, the details, the question and the list of the earlier conversations are closed. What went wrong with the last press is still said by the panel, over the conversation. Without `head` the panel is as before.

The panel fills its parent, which must have a height. It uses the names of the [shared colours](../../theme/README.md); a name that the window does not have falls back to the colour from before. A request that waits stands out by its edge, `--accent`, and by „Разреши“ and „чака теб“, the only filled parts of it, `--button`.

## The buttons and their signs

Every button has a kind, `data-control="main"`, `"quiet"` or `"sign"`, and [the forms of the theme](../../theme/README.md) draw it. The panel has no rule of its own for the look of a button. It loads neither the forms nor a sign: a path that leaves this folder leads nowhere from the window, which reaches the panel through a link. So two things come from the window:

- **`controls.css`** of the theme, loaded once. The window has it already. Without it the buttons are words without a form.
- **The signs**, as one more piece of `CodexPanel`, `sign`, a snippet that gets the name of a sign and, where it is not 16, its size in pixels:

  ```svelte
  <CodexPanel program="codex-work" place="session-17" account="Codex Работа">
    {#snippet sign(name, size)}<Sign {name} {size} />{/snippet}
  </CodexPanel>
  ```

  `Sign` is `Sign.svelte` of the theme. The names are `menu` („Още“, under the field), `close` (the cross of a picture in the field, and the one of the list of the earlier conversations) and `copy` („Копирай“, under an answer). **Without `sign`** the four keep their words, and nothing else is different.

After a press on „Копирай“ the word „Копирано“, or „Не стана“, stands over the button for a second and a half; nothing moves.

A row of a menu, of the models or of the choice for a review is not such a button: it has `data-row` and its look is in the panel. **A new button** gets its kind by what it does: one `main` in a place, for what the person came to do; `quiet` for the rest; `data-tone="danger"` on what cannot be taken back; a sign alone only for the four above. „По-ранни разговори“ has words: the theme has no sign for it. `npm test` fails on a button without a kind.

## What the real window must give

The function on the Rust side turns a name into a `What`. [plays.rs](trial/src-tauri/src/plays.rs) is an example.

| Field | What it must be |
|---|---|
| `start.program` | The full path of `codex.exe` itself, not of the script that npm puts on the `PATH`. **When it is not found: an empty path, and not `None`.** Then nothing starts, the conversation that was kept is shown with a line that says why, and the function is asked again at „Продължи“ and when the panel comes back to the page. With `None` the panel shows nothing of it |
| `start.first_arguments` | Empty for the real Codex, or settings of the form `-c`, `name=value`. The library adds `app-server` |
| `start.folder` | The folder of the project |
| `start.variables` | **All** variables of the process; nothing is inherited. `CODEX_HOME` with the folder that Project Desk made for this account, and the clean list that the terminals of the program already use. No key of OpenAI: with one, a different account pays |
| `start.patience` | How long one call waits for its answer. The trial window uses 20 seconds |
| `project` | The folder in which the conversation works |
| `approvals`, `sandbox`, `model` | What is asked for at the opening. `None` leaves it to the settings of the account; where they name no sandbox either and the account does not know the project, the conversation only reads |
| `conversation` | The number of an earlier conversation, to return to it after the program was closed; otherwise `None`. `conversations()` gives it for each open one, once something was written in it: the window must keep it. When it is `None` and a conversation is kept for the place, the kept one goes on; but not one that came from another computer, whose number is good only there: its text is shown first, stays above a new conversation, and is let go for one of the earlier conversations only after a question |

Who approves is not a field: every start begins with the person, and only they choose another, for one conversation.

**Where the answers about the settings of a project are kept:** `Setup::trusting(file)`, the full path of one file that belongs to the window. The panel makes it. Without it each start of the program asks again. While the question waits, `now.server` is `Starting` and `now.waiting` is 1.

**What the window does around a start,** if it needs that: `Setup::around(around)`. `around(place, variables)` is called just before each start of a server for a conversation and may change the variables of this one start. What it gives is called just after the start, with the number of the process and with `holds`, which says whether a process belongs to that server; that gives a guard, anything at all, which is dropped when the server has ended, however that came. A guard of an earlier start can be dropped after the next start of the same place has begun. `holds` keeps nothing running. **It is not called for the second server,** the one that only reads the list of the earlier conversations. The panel does not know what it is for.

**A Codex that is newer than those that were tried:** `Setup::letting_in(file)`, the full path of another file of the window. Codex is asked for its own description first; it writes it into a folder beside that file, which is gone afterwards. When all messages are known, the panel asks the person, and their "yes" holds for exactly this `codex.exe` ([untried.rs](bridge/src/untried.rs)). When they are not, the panel says so and nothing starts. `inTerminal` of the panel gives its card the button „В терминал“. Without the file each start of the program asks again.

## A message while Codex works, the limits, a file with `@`

**What the window gets by itself with its next build:** all three, with every button, line and list. `CodexPanel` draws them, and the permission set `desk-conversation:default` holds the two new commands, `add` and `find_files`. `say` has one field more, `files`, which may be left out.

**What the window must add:** nothing. A window that gives a list of single permissions in place of the set adds `desk-conversation:allow-add` and `desk-conversation:allow-find-files`. A page that calls the commands without the panel has `Top::limits`, `Top::compacts`, `Entry::Person { files, middle }` in [the common view.rs](../talk/core/src/view.rs) and `Letter::files` in [view.rs](bridge/src/view.rs).

- **A message while Codex works** goes to the turn that already goes on (`turn/steer`); no turn begins by it, and it cannot change the model. Enter and „Добави сега“ do it. It stands in the conversation where it was sent, marked. When Codex refuses it, most often because the turn has just ended, the text is back in the line, the page says why, and nothing is sent by itself. When no answer comes, the message says that nobody knows. It cannot be added while a turn is being stopped, while a conversation is made shorter, before Codex has begun the turn, or while the account is not confirmed.
- **A request that waits stays as it is.** A message that is added answers no request.
- **How much is used** stands in one line under the choices: the percent that Codex gives, for how long the limit counts, when it begins again, and when it was read. All limits, with the credits, are behind „Подробности“. Nothing is reckoned: Codex gives what is used, so the line does not say what is left. It is read when a conversation is opened, after each turn and after the account is confirmed, and changes when Codex says something by itself; never by a clock. While the account is not confirmed it is neither read nor shown, and what was read before is dropped.
- **From 75% used** the line is marked, is shown whole and stays in a low panel too. From there Codex itself begins to look more often in its own terminal (`rate_limit_refresh_interval` in 0.180.0). Nothing is forbidden at 100%: Codex decides.
- **Reading the limits asks no model.** By the source of Codex 0.180.0 (`backend-client/src/client/rate_limit_resets.rs`) it is one `GET` to the server of the account, without a text. **Read and not tried.**
- **A file with `@`:** the list holds the files whose path has these letters, as Codex finds them, at most 50. Not in it: folders, `.env` and its kin but for `.env.example` ([the one list](../../crates/desk-keys-in-files/README.md)), everything in `.git`, a link that leads out of the project or to one of these, and a name with a sign that cannot be seen. Codex leaves out what `.gitignore` names, but only inside a Git repository.
- **Codex gets the whole path in quotes, in the text, and not what is in the file.** It reads the file itself, with its own commands and under its own protection. The path stands under the line before it is sent, and in the conversation after it. A path that is written by hand is a text like any other and is not looked at.
- **At most 20 files** in one message. One that is gone meanwhile stops the message, and nothing of it is lost.

## A review of the changes

„Прегледай промените…“ is under „Още“, and only while no turn works. **What the window gets by itself with its next build:** the choice, the review and what it found. The permission set `desk-conversation:default` holds the two new commands, `reviewable` and `review`.

**What the window must add:** one function, by which a finding opens its file. Without it everything else works and the place of a finding is only text. In `app/src/lib/SessionView.svelte`, on `CodexPanel`:

```svelte
openFile={({ path, line }) => void room.files.get(project.id)?.files.docs.open(path, { number: line, column: 0, length: 0 })}
```

It is called with `{ path, whole, line, last }`: the path in the folder of the project, with `/`; the whole path; the first and the last line, from 1. The type is `OpenFile`. It is called only by a press, and only for a file that is in the project and was there when the review came; the window opens it by its own rules. A window that gives a list of single permissions in place of the set adds:

```json
"desk-conversation:allow-reviewable",
"desk-conversation:allow-review"
```

- **What can be chosen:** what is not committed, with the new files; one of the last twenty commits; the difference with another branch, one of at most 100, the last changed first. The names are those that Git gives, and the page can give back only one of them. In the difference with a branch Codex also sees what is not committed, but not the new files.
- **Nothing starts before „Прегледай“ is pressed.** Before it the page says that it is work of the model and whose subscription counts it.
- **How the page knows what has changed:** the bridge asks Git, when the choice is opened and never by itself: `rev-parse`, `status`, `log` and `for-each-ref`, in [git.rs](bridge/src/git.rs). None of them changes the repository or uses the network. `GIT_OPTIONAL_LOCKS=0` and `--no-optional-locks` keep `status` from writing the index again, and the monitor of files that a repository can name is switched off. Git has 20 seconds for one answer; then it is ended with everything that it has started. **What is left:** a repository whose own settings name a filter (`filter.<name>.clean`) can have `git status` run it, as in any other program that shows changes.
- **Git is the one on the `PATH` of the session's variables,** never one that lies in the project. Without Git, without a repository or with nothing to review the choice says so and has nothing to press.
- **It is a turn of the same conversation.** „Спри хода“ ends it. By the source of Codex 0.180.0 it takes no message (`cannot steer a review turn`), and the line says so. It asks for no approval: what is not allowed is refused by itself.
- **Without the sandbox of Codex for Windows a review may be able to read nothing,** and the turn counts all the same: by the source of 0.180.0 (`core/src/exec_policy.rs`) each command of a conversation that may not change everything is then refused, and nobody is asked. The choice says it before the press, when Codex answers `windowsSandbox/readiness` with `notConfigured`. When none of the commands of a review succeeded, „nothing found“ is not said: the page says that nobody knows whether the changes were read. **This was read and not tried.**
- **What was found** comes from Codex as one text. The library reads the findings out of it; how grave one is, is only in the `[P0]` to `[P3]` before its title, and without that the page says that it was not said. What has another form is shown as text, in its place.
- **The path of a finding is written by the model.** A press opens only one that is in the folder of the project, through links as well. One outside is shown and cannot be pressed, and the disk is not asked about it.
- **Kept as the conversation is:** by Codex, in its own record, and as the rest of the conversation in the folder that the window names, if it names one. When Codex gives the conversation back the findings are there again; whether the commands of an earlier review succeeded is not known then, so one without findings says that. A review that was cut off says that it was not finished.

## The conversation from before the closing

**What the window gets by itself with its next build:** nothing changes. Without what follows no conversation is written on the disk, and Codex starts when the panel comes on the page, as before.

**What the window must add:**

1. In Rust, on the `Setup` of the panel, the folder:

   ```rust
   .keeping(|app, window, place| {
       Some(desk_conversation::Keep {
           folder: /* a folder only for this, in the data folder of the program */,
           account: /* what tells the account of this session from the others and never changes */,
           account_name: /* its name for the person */,
       })
   })
   ```

   `None` means that this place is not kept. The function is asked when a place is opened, after the one that gives the `What`, and may not ask the bridge about its own place. The permission set `desk-conversation:default` holds the three new commands. A window that gives a list of single permissions in place of the set adds:

   ```json
   "desk-conversation:allow-typed",
   "desk-conversation:allow-keep",
   "desk-conversation:allow-forget"
   ```

2. On the page, for a session of an earlier time that is only opened and not started by the person:

   ```svelte
   <CodexPanel program="codex-work" place="session-17" account="Codex Работа" waits />
   ```

   With `waits` the panel shows what was kept, and has the buttons itself: „Продължи“ and „Нов разговор“, or „Пусни“ when there is nothing to go on with. For a session that is not to be kept: `keep={false}`. Both count when the place is first opened; later they change nothing.

3. Before the window closes, so that the last second of typing is not lost:

   ```ts
   import { keepConversations } from "desk-codex-panel";
   const lost = await keepConversations(); // the places that could not be written
   ```

   The conversations themselves are also written when the window is destroyed and when the program ends, without this call.

4. When a session is removed for good, after its conversation is closed:

   ```ts
   await closeConversation(place);
   await forgetConversation(place);
   ```

   And in Rust, to remove all that is kept in a folder, with no conversation open: `desk_conversation::remove_kept(&folder)`. It removes only the files of this panel, and the folder when nothing else is in it.

**`place` must be the same after the restart,** so it is a name that the window keeps with the session. `conversationAt(place)` has two more for a window with a line of its own: `rests` (`"returns"`, `"new"` or `null`: nothing was started yet, and why) and `earlier` (`{ at, cut, other }` or `null`: what is shown is from before the closing). While a place rests, `canStart` is `false`, `start()` does what „Продължи“ does, and `state` is „Отпреди затварянето“ or „Не е пуснат“. It is not among `conversations()`, nothing is told of it, and nobody is asked about the account until it starts.

- **What is kept:** one file for each place, `codex-<place>.kept`, with what the panel showed, the model, how full the conversation is, who was logged in (**the email too**) and the account of the window. Beside it `codex-<place>.line` with what is typed and not sent; before this nothing kept that over the closing. A letter that is not `a`–`z`, a digit, `-` or `_` is written as `%XX` in the name.
- **It is plain.** Whoever can read the folder can read the conversations. Nothing of them goes into a log, a notice or the text of an error.
- **When:** when a turn begins and ends, when a request begins to wait and when it is answered, when the place, the window or the program is closed, and at `keepConversations()`. What is typed: at most a second after the last letter, and at once when it is sent. Every panel is given the line that is on the disk; the page takes it once, whichever panel it comes to, and never writes a field in which nothing was typed over it. What was typed before it came stays above it. An answer that is still coming is not written at each word: after a sudden end the message is there, without the part of the answer that came meanwhile. The file is written beside, brought to the disk and then renamed. Nothing is written when nothing changed.
- **A conversation in which nothing was said is not kept.** „Нов разговор“ leaves the old file until the first message of the new one.
- **What waited is no longer in force** and has no buttons. How a command ended that was going on is said to be unknown. A turn that went on stands as interrupted; nothing is sent again by itself.
- **„Продължи“** starts Codex and returns to the same conversation. What Codex remembers takes the place of the kept copy, and what was read stays where it is on the screen, if it is in both. If Codex gives nothing back, the copy stays. If Codex does not open the conversation, the copy stays to be read, the panel says that it cannot be continued, and offers a new one.
- **Another account** than the one of the kept conversation is said before „Продължи“. What the account is comes from `keeping`, at the opening: when the account of a session is changed while its place is open, close the place and open it again. Another login in the same account is noticed at the start, as before.
- **When `What::conversation` names another conversation than the kept one,** the kept one is not shown, and „Продължи“ goes to the one that was named.
- **A picture is kept by its name only:** „Картина: снимка.png“. When Codex gives the conversation back, it is as Codex gives it. Pictures that were added to a line and not sent, and answers that were begun in a form, are not kept.
- **At most 4 MB for one conversation** (`LARGEST_KEPT`). Over it the oldest part is left out and the panel says so. A long conversation is drawn from its end, about 40,000 letters at a time: the newest is there at once, and what is read does not move while the older part is added above it.
- **A file that is damaged or has another form** is told once, renamed to `.damaged` and not shown. The next one takes its place, and `forgetConversation` removes it. The sum in the file finds damage; it is no protection against somebody who changes the file on purpose.
- **What cannot be written** is said over the conversation, and the conversation goes on.

## The work in one line, a message on the queue, a quotation

**What the window gets by itself with its next build:** all three. `CodexPanel` asks [the common part](../talk/README.md) for them, and the permission set `desk-conversation:default` holds the two new commands, `queue` and `unqueue`.

**What the window must add:** nothing. A window that gives a list of single permissions in place of the set adds `desk-conversation:allow-queue` and `desk-conversation:allow-unqueue`. A page that calls the commands without the panel has `Top::queued`, which is not there while nothing waits, and `Entry::Worked` in [the common view.rs](../talk/core/src/view.rs).

- **The time of a turn** is measured from the moment in which the message is given to Codex to the end that Codex says, with what the person took to answer a request. Only a turn that ended well has one; a review and a shortening of the conversation have none. It is kept with the conversation. After „Продължи“ it stands beside the turn with the same number; for a turn that was not measured here Codex's own `durationMs` is taken when it gives one, and otherwise the line says no time. No real Codex was asked whether it gives one.
- **When a message on the queue goes:** in one place, `end_of_turn` in [talk.rs](bridge/src/talk.rs), which asks `Queue::over` in [the common queue.rs](../talk/core/src/queue.rs). It says yes only when the turn ended well and no request waits. Then that it goes is written on the disk, and only after that is it sent, with everything that `say` looks at: the account, the model, the pictures. What is refused there stays on the queue with the reason.
- **After „Спри хода“ it stays,** from the press on. So it does after a failure, a lost server, a closing, and when another conversation takes the place.
- **Closed in the moment of the sending:** it stays, and the page says that nobody knows whether Codex got it. It says so also after a sudden end in the moment in which a message is taken off the queue with a button: then it can be on the queue and in the line, or in the conversation, and only the person sends it again.
- **What is seen on the queue is on the disk already.** When the disk does not take it, it is on the queue all the same and the reason stands over the conversation.
- **What is kept:** `codex-<place>.queue`, plain as the rest, for as long as a message waits, and until the conversation or the line that has it now is written. Its pictures are kept by their names only, and the page says so.
- **The host hears that the turn is over** also when a message goes right after it: `Told` and `Standing` say "done", and then a new turn.
- **It is told of the limits too,** also when nothing else has changed. They are not in `Told`: `limits(app, window, place)` gives what the conversation knows, or nothing while the account waits for the person.

## The earlier conversations

„По-ранни разговори“ in the head, or Ctrl+H while the keyboard is in the panel (only the key in a low and narrow panel in which a request waits), opens a list over the conversation: those that Codex holds for the account folder of this session and that were held in the folder of its project. A field narrows it. A press or Enter puts one in the place, to be read; „Продължи“ goes on in it. Nothing is archived, renamed or deleted.

**What the window must add:** nothing, if it shows the head of the panel: the button is there, and the permission set `desk-conversation:default` holds the three new commands. Ctrl+H, or the key that the window gave `desk-talk/keys` in its place, works without the head too. A window with `head={false}` adds the button to its own line:

```svelte
<button
  data-control="quiet"
  aria-haspopup="dialog"
  aria-expanded={above.pastOpen}
  title={`Разговорите, които Codex пази за този проект и този акаунт${talkKeys.told("codex.earlier")}`}
  onclick={() => (above.pastOpen = !above.pastOpen)}
>По-ранни разговори</button>
```

where `above` is `conversationAt(place)` and `talkKeys` is of `desk-talk/keys`. A window that gives a list of single permissions in place of the set adds:

```json
"desk-conversation:allow-past",
"desk-conversation:allow-open-past",
"desk-conversation:allow-past-over"
```

For such a window two values are new: `state` can say „По-ранен разговор“, and `earlier` has `listed`: `true` when what is shown came from the list, and then `at` is when something was last written in it. The window keeps the number of the conversation as before, from `conversations()`: it hears of the new one when „Продължи“ has started it.

- **The button** says only „По-ранни“ in a panel narrower than 560 points, so that the head stays one line; a screen reader still gets the whole name.
- **The folder** is told twice: Codex is asked for exactly the folder of the project, by its given name and by the one behind a link, and the panel looks at the folder of each conversation once more. One that was held in a folder inside the project is another folder and is not shown. If Codex gives one of another folder all the same, it is only counted: „Codex даде и 2 разговора от друга папка. Не са показани.“ It cannot be opened either.
- **What Codex made by itself:** a review and a helper are not given by Codex 0.180.0 in this list. A copy is, and its row says „копие на друг разговор“. „от терминал“, „от команда“ and „направен от самия Codex“ are said when Codex says so.
- **When Codex is asked:** at the opening, at „Покажи по-стари“ and, while a word is typed, for all the older ones, a part after a part, up to 2,000. Never while the list is closed.
- **When Codex is not started,** a server is started that only reads the list and ends with it. No conversation is opened in it, no turn begins, and neither the account nor a model is asked by the panel. The page says so.
- **Finding** is by what the rows show. Codex 0.180.0 has a search in the whole text (`thread/search`) only among the calls that it calls experimental, and without a filter by folder.
- **Opening:** the conversation is read first and only then does anything change, so after an error all is as it was. While a turn goes on or a request waits, the bridge itself changes nothing until it is told that the person was asked (`open_past` with `sure`). Then the turn is stopped, and its server ends before another one of this place starts.
- **The kept copy on the disk** stays that of the conversation before, until „Продължи“ has opened the new one. Whoever closes the program between the two finds the conversation before.
- **The model that was chosen in the place** holds for the opened conversation too. What is typed and not sent stays in the line.
- **One that stands in another place** with the same account folder is marked „отворен в друга сесия“ and is not opened a second time. One that is open in a terminal at the same time cannot be known.
- **Nothing of the list is kept** on the disk, and its words go into no log, notice or error. An error of Codex is told by its number, without its words: they can quote a conversation.

The scenes of the trial window whose names begin with „По-ранни разговори“ are for this.

## The search in what was said

„В казаното“ beside the field of „По-ранни разговори“ looks for the words in what the person wrote and in what Codex answered, a review among it, in the conversations that Project Desk keeps on the disk for this account and this project: the last one of each session. The rows are the messages in which all the words stand. A press or Enter shows that conversation at the passage, to be read. Nothing starts, Codex is asked nothing, and what stands in the panel stays as it is. „Отвори го тук“ above it is the press that puts it in the place, as from the list. How it works, and what is not searched: [the common part](../talk/README.md#the-search-in-what-was-said).

**What the window must add:** nothing, if the builder of its window has `.general_autofill_enabled(false)`, as that of Project Desk has. Without it WebView2 keeps on the disk what is typed in a field, also here. The permission set `desk-conversation:default` holds the four new commands; a window that gives single permissions adds:

```json
"desk-conversation:allow-find-said",
"desk-conversation:allow-more-said",
"desk-conversation:allow-said-over",
"desk-conversation:allow-read-said"
```

- **A conversation that only Codex holds** is not searched, and the page says so. That are those from a terminal, those before Project Desk kept any, and every one whose place was closed for good or was given another conversation.
- **With `keep={false}`** there is nothing to search in, and the page says so.
- **The list by name comes first,** so opening „По-ранни разговори“ asks Codex for it as before; the search itself does not.
- **A file that cannot be read** is told by its place, of whichever account it is: that cannot be read either. It stays as it is.

The scene „По-ранни разговори: търсене в казаното“ has made-up conversations for it.

## A picture that is pasted or dropped

- **What the window gets by itself with its next build:** all of it. A picture is pasted with Ctrl+V in the line for writing, or dropped on the panel from the Explorer of Windows. It stands above the line, small, with its name, its size and a cross. A press on it shows it larger.
- **What the window must add:** nothing, while three things stay as they are. Its `Content-Security-Policy` lets `img-src blob:` through. The window of Tauri keeps its own handler for drag and drop, which is on by default: `dragDropEnabled` is not `false`, and `disable_drag_drop_handler()` is not called. It gives the permission set `desk-conversation:default`, which holds the two new commands. A window that gives a list of single permissions in place of the set adds:

```json
"desk-conversation:allow-watch-drops",
"desk-conversation:allow-take-dropped"
```

- **The clipboard** needs no permission and gets none. The page sees what the browser gives it at a paste of the person, and at no other moment.
- **When there is a text too,** the text wins, and the picture is not added. That is meant for a table copied from Excel, which should come as both. A picture copied from a page of a browser should come with no plain text, and then it is added. Both are expected and were not tried with the real clipboard.
- **A drop** is heard by the plugin itself, on every window of the program. The page is told where it is and how the files are called; it asks for one by a number, once, and only of the last drop. The path stays in the plugin. It gives only what begins as a PNG, a JPEG, a GIF or a WebP and is not over 8 MB: of any other file no more than twelve bytes are read, and none reach the page. A drop beside the panel is left to whoever is there.
- **A drop from another panel of the window,** as from the tree of files, does not come this way: with that handler on, a page of WebView2 gets no drag of its own. A picture of the tree is given from its menu: see the next section.
- **A trial** can say in place of Windows what is dragged: `desk_conversation::dragged(app, window, event)`.

## A file or a picture that the window gives

For „Дай на сесия…“ in [the tree of files](../files/README.md). Two functions, both by the `place` of the conversation and the path of the file. Neither sends anything: the file reaches the message that is not sent yet, and the person sends it.

| Call | What it does |
|---|---|
| `nameFile(place, path)` | Names the file in the line, as a choice from the list of `@` does: at the caret, or at the end when the panel is not on the page |
| `addPicture(place, path)` | Adds the picture above the line, as a dropped one is added |

`path` is in the folder of the project, with `/` or `\`, or whole. Both answer `"put"`, or `"notRunning"` when the server of this conversation does not run, and then keep nothing. When the file is not taken they throw an `Error`, and its message is what the person should read, in Bulgarian. The panel need not be on the page.

```svelte
<script lang="ts">
  import { FileTree, forTerminal, type Session, type TreeFile } from "../../panels/files/src";
  import { addPicture, nameFile } from "../../panels/codex/src";
  import { pasteInto } from "../../panels/terminal/src";

  // Only sessions that work in the folder of this tree and run now. `kind` says how each is given to.
  const sessions: Session[] = $derived([
    { id: "session-7", name: "Статия", program: "Claude Code", account: "личен", kind: "terminal" },
    { id: "session-8", name: "Проверка", program: "Codex", account: "служебен", kind: "conversation" },
  ]);

  // Took it: return. Did not: throw; the words of the error are shown to the reader.
  async function give(to: Session, file: TreeFile) {
    const answer =
      to.kind === "terminal"
        ? await pasteInto(placeOf(to), forTerminal(to.program, file, folder)) // folder: "C:\\Проекти\\Сайт"
        : await (file.picture ? addPicture : nameFile)(placeOf(to), file.path);
    if (answer === "notRunning") throw new Error("Сесията не работи. Пусни я и опитай пак.");
    if (answer === "notUnderstood") throw new Error("Програмата в тази сесия не приема поставен текст.");
  }
</script>
<FileTree {files} {sessions} {give} />
```

- **What the window gets by itself with its next build:** the two functions, and in the permission set `desk-conversation:default` the two new commands. A window that gives a list of single permissions adds `desk-conversation:allow-name-file` and `desk-conversation:allow-project-picture`. **What it must add:** the lines above.
- **Checked on the Rust side** (`pointed` in [files.rs](../talk/core/src/files.rs)), by the rule that the list of `@` has: a file inside the project, also behind a link of the file system; no `.env` and no `.env.…` but `.env.example`; nothing of `.git`; no name with a hidden sign. A whole path of another project is refused.
- **A file that Git ignores is taken,** though `@` does not find it: Codex searches so, and it is no check of this panel. The person has pointed at the file. Nothing says that it is ignored.
- A picture has the limits of a dropped one, and the same words when it is refused. A file that is named and gone before the send is refused at the send, as one from `@`.
- The keyboard stays where it was. Ctrl+Z does not take away a name that was given; Backspace after it takes it whole.

## The model and how long it thinks, over a restart

- **What the window gets by itself with its next build:** all that the panel draws; the model, the effort and the other choices, kept for a `place` while the program runs, also when the panel leaves the page or the server is started again; links that open in the browser after a question. Its `Content-Security-Policy` must let `img-src blob:` through, for the small pictures under the line; the window has it already.
- **After the program was closed.** By the source of Codex 0.180.0 (`thread_processor.rs`, `merge_persisted_resume_metadata`), `thread/resume` gives a conversation the model and the effort that it had last, when the call names neither. So with `What::model` = `None` and `What::conversation` given, the last turn's choice comes back by itself. **This was read and not tried.** A choice made after the last turn and not used yet is lost.
- **To keep it for certain,** or to begin a new conversation with the choice of the last one, the window takes `Setup` in place of `init_asking`:

  ```rust
  .plugin(
      desk_conversation::Setup::new(me, list)
          .telling(told)
          .asking(may)
          .choosing(
              |app, window, place| /* the Choice kept for this place, or Choice::default() */,
              |app, window, place, choice| /* keep choice.model and choice.effort beside the session */,
          )
          .build(),
  )
  ```

  `choosing` hears each new choice once, and also when a choice is dropped, because Codex refused it or no longer offers it: then both fields are `None`. Neither function may ask the bridge about its own place. 

  **A kept choice that is gone.** By the source of Codex 0.180.0 (`turn_processor.rs`, `build_thread_settings_overrides`; `models-manager/src/model_info.rs`, `model_info_from_slug`) `turn/start` does not compare the model with its list: a turn with a model that the account no longer has would begin and fail, and so would every turn after it. **This was read and not tried.** So before the first turn with a choice of an earlier time the bridge asks Codex for its list, once for each start of the server and once after each change of the account. If the model or the effort is not in it, the choice is dropped, `choosing` hears it, `Top::gone` says what is gone and what goes on, and the panel shows it under the line until the next message or the next choice. If the conversation itself stands on the model that is gone, the turn is given to the default of the list. If Codex gives no list, the turn goes on with the choice as it is. The window has nothing to add for this.

## What a user of the panel must know

- **`place` is the name of one conversation.** A panel that leaves the page and comes back with the same `place` finds the conversation, the requests that wait and the text not yet sent. Only `closeConversation(place)`, the closing of the window or a crash ends its server. A reload of the page does not, but loses the text not yet sent.
- **The page names a program and nothing more.** A path, an argument or a variable cannot be given from the page.
- **`conversations()`** says for each open place how many requests wait, the state of its server and of its turn, the number of the conversation, and in `last` how the last turn ended. The real window can mark a tab with it.
- **`last`** is `"done"`, `"interrupted"`, `"failed"` or `"lost"` (the server ended in the middle), and `null` while nothing has ended: before the first turn, while a turn goes on, and after a new start of the server. A line that Codex refused, or did not say that it took, counts as failed. For an earlier conversation that was opened again it is `null`: how its turns ended is in the conversation.
- **Why it failed** the Rust side hears beside it, in `Told::why` (see below), by names: `rate_limit`, `authentication_failed`, `server_error`, `invalid_request` and `model_not_found`, as Claude Code calls the same, and `server_ended`, `no_connection`, `too_long`, `no_answer`. `None` when Codex gives no kind that is known here. It stays until the next turn begins. The first end of a turn counts: a second one for the same turn changes nothing.
- **`watchConversations(take)`** gives the same list by itself: once at the beginning and after each change. It returns the function that ends it. Nothing is sent while nothing changes, so there is no need to ask on a timer.
- **The Rust side can hear it too,** which a window needs for its notices, since a page can be loaded again. In place of `init(me, list)`:

  ```rust
  desk_conversation::init_telling(me, list, |app, told| { /* told.window, told.place, told.now, told.why */ })
  ```

  Every change comes, in its order, on a thread that is not the one of the window; `now` is `None` when `closeConversation` closed the place. The end of the window or of the program is not told.
- **The Rust side can decide whether an account may work.** In place of `init_telling(me, list, told)`:

  ```rust
  desk_conversation::init_asking(me, list, told, |app, window, place, heard| { /* may it go on? */ true })
  ```

  `heard` is the answer to `account/read` as it came (JSON text, with an email in it), or that no answer came, or that a turn failed because Codex no longer takes the login. It is asked before a conversation is opened, also at „Пусни отново“, after a change of the account, and when the person presses „Видях, продължи с него“ or „Провери пак“, which then only ask again. While the answer is "no", no conversation is opened and no turn is sent. A turn that already goes on is not stopped, and a request that waits can still be answered. Without this function everything is as before.

  **With this function the host also asks the person.** The panel then shows no box and no button of its own about the account, only the line „Разговорът чака акаунта.“, while the login is asked about or held, and when the conversation was not let open. The bridge says so in `Top::waits_for_account`. After the yes of the person the host calls the command `account_seen` for the place, or, when the conversation was not let open, it is started again: „Пусни отново“ stays on top, with the state of the process.
- **What a conversation asks, in a short line,** for a list of everything that waits: `desk_conversation::asks(app, window, place)` in Rust gives the command, the names of the files, the reason or the question of the first request that waits, at most 160 letters, or nothing. It is made at each call. `told` comes also when another request takes the place of the first one while as many wait, and when the first one gets other words, so a host that asks at each `told` never shows an earlier text; `told.now` can then be the same as before. It is not enough to decide by: the panel shows the request whole.
- **What became of one message.** `say` and `queue` of `src/bridge.ts` take a name for the message, `mark`. `outcome(place, mark)` then says how the turn of that very message ended, its last answer and the files that it wrote: also after another message, after a closing, and for a place that is not open. It gives null when the message is not there any more. The name stays with the message on the disk, and Codex does not get it. When Codex gives its own text of the conversation, at each return, the name goes back to its message by the number of the turn, or by the words when they stand there as often as before; when neither is certain nobody knows the outcome, and null says so.
- **What was done,** for a host that wants it: `Setup::doing(|app, window, place, deed| …)` gives each file that Codex wrote and each command that ended, once, in the order in which it happened and before the `told` that the turn is over. „Good“ and „Failed“ are said only of a command with a number of its own at its end. Nothing of a conversation that is opened again, and nothing of what the helpers of Codex do in conversations of their own. It may be written into no log.
- **`putInto(place, text)`** adds a text to the line that is not sent yet, below what is typed there, and answers `"put"`. It sends nothing. When the server does not run it answers `"notRunning"` and keeps nothing. Line breaks and tabs arrive; every other control character is left out. The panel need not be on the page.
- **Nothing answers a request but a button.** The buttons open 0.6 seconds after the request appears, so that a click meant for something else decides nothing. The keyboard is never moved to them. „Разреши“ is for this one time.
- **Signs that cannot be seen** in a request, or that turn letters around, are written out as `⟨U+202E⟩`.
- **What a project has set for Codex runs only after a "yes".** In a conversation Codex does not ask as in a terminal: where it may write it trusts the project by itself, writes that into the account and starts the programs that `.codex/` names, before the first message (SEEN with 0.180.0 on 2027-01-01). So before each start [inside.rs](bridge/src/inside.rs) reads every `.codex/` from the folder of the project up to the root of its repository, and the panel shows what is there. The answer is for that folder and exactly that content ([trust.rs](bridge/src/trust.rs)).
- **Each start says whether the project is trusted,** as `-c projects={…}` for that start alone: "trusted" after a „Да“ and where nothing is set, "untrusted" after a „Не“, and where nothing is set and the account itself does not trust it. So Codex writes nothing into the account, and a terminal still asks there, unless the account trusts the project already; in a trusted one Codex takes up a changed `.codex/` without a question, also during one start.
- **That word must not change where Codex may write.** By itself it lets it write in the project, also "untrusted", where nobody names a sandbox. So when the host names none, Codex is asked what its settings name and which projects the account itself knows (`config/read`). Where there is neither, the conversation only reads, as it did without the word.
- **With „Не“ Codex starts without it, only reads, and does not read the `AGENTS.md` of the project either.** The skills of the project are loaded all the same: Codex says so. What cannot be read or shown whole, a link, and a folder that looks like an account leave only „Не“. A file elsewhere that is named there can change without a new question.
- **„Реши пак“ while Codex is starting** ends that start, and the next one asks.
- **Who approves** is a button under the field, with three choices. „ти“: every request comes to the person. „Codex сам“: a second agent of Codex decides, and each decision is a line in the conversation, with its reason. „всичко е позволено“: nobody is asked and there is no sandbox; it needs a second press, which the bridge asks for too (`sure`), and a red line stands over the conversation while it holds.
- **A choice is a new start of Codex in the same conversation,** and the page shows what its answer says and not what was asked for. Nothing is sent meanwhile. When Codex refuses the choice or gives other rules, a card says so and nothing goes until the person has chosen again.
- **„ти“ can be chosen in a turn too.** From „Codex сам“ it holds after the turn, before the next message, also one on the queue. From „всичко е позволено“ the turn is stopped at once, with everything that Codex started: one second to stop by itself, one more to end, and then Windows ends it. The same holds while Codex has rules that nobody chose. What it means is said by the sandbox that Codex answered with: with `workspaceWrite` Codex does not ask inside the folder of the project.
- **The choice is only in memory.** After a closing, a sudden end, another account, „Нов разговор“ and an earlier conversation it is „ти“. When Codex says narrower rules, the choice is narrower too, and only a press widens it. Under „всичко“ an account that Codex does not name within five seconds ends it as another one does. The kept file has the rules of the last time that the person approved.
- **Full access does not come back by itself.** By the source of 0.180.0 a return that names no sandbox can bring back the one of the last turn. When Codex answers so and nobody asked for it, it is ended and started once more to only read. A terminal names `--sandbox read-only` for a return and for the list of Codex. **Not covered:** `/resume` typed inside a terminal that is open already. By the source it sends no sandbox, and the window does not see it.
- **A review of the changes and a shorter conversation** are only for „ти“: Codex takes no rules with them.
- **A turn is held** after a change of the account until the person has seen the new one. When Codex says that a conversation now allows more than was chosen, the turn is stopped and the conversation is held until the person presses „Върни на „ти““. A turn that does not stop within a second is ended with the server. A reviewer that is not known, or rules that Codex leaves out, count as wider.
- **What Codex says of its sandbox is shown as its words.** The panel cannot check it.
- **The conversation in the bridge is the copy of what was shown.** After the program was closed it is shown from the disk, if the window keeps it; once Codex has given the conversation back, it is built again from what Codex remembers: earlier requests for approval are not among it.
- **An answer of Codex is drawn as formatted text,** and nothing else is: a command, a request, a name of a file and what the person wrote stay letter by letter. „Покажи знаците на Markdown“ under an answer shows its exact text, and „Покажи оформено“ goes back. „Копирай“ and Ctrl+C give the text as Codex wrote it; for a selection that begins or ends inside a paragraph they give what is seen. An answer of more than 1,000,000 letters is only shown as it is written.
- **A formatted answer does nothing by itself.** A tag is text. A picture is its words and its address, and is never loaded, also not from the disk. A link has no address that the window could follow: a press asks, with the whole address and the name of the computer that it leads to, and only `http` and `https` can be opened. The Rust side checks the address again (`open_link`) and refuses one that does not read exactly as it was shown.
- **The rules for that are a second copy** of `../files/src/markdown.ts`: the window takes this panel through a link of npm, from where a path to the other panel leads nowhere. `npm run test:markdown` runs both on the same texts and fails when they differ. After a change there, change it in `../talk/src/markdown.ts`.
- **Hidden signs in an answer** are written out in a small mark, `⟨U+202E⟩`, and are there again in what is copied. The joiner inside a picture of several, as a family, is left as it is.
- **While an answer comes** only its last block is drawn again, ten times in a second at most. Whoever has scrolled up is not pulled down.
- **The line for writing** grows up to 40% of the height of the panel and then scrolls.
- **In a panel lower than 440 points, while a request waits,** the whole panel has one scroll, the line for writing is one row, and „Разреши“ and „Откажи“ stay in sight at the bottom while the request is read. When the name of the account and the model do not fit in the head together, the model leaves it whole.
- **A failure is said once,** at the end of its turn, in the words of Codex. When something else came between the failure and the end, it stays in its place and the end only says that the turn failed.
- **The line of the rules** under the field is one line, cut with „…“ when there is no room; the whole of it is in its hint. It is red only when something needs the person: somebody else approves, the protection is wider than was asked, there is none, or it is not known.
- **„Спри хода“** ends the turn, also from a request; **„Откажи“** refuses only what is asked, and Codex goes on.
- **The lists of models and skills** are asked when the person opens them, and that of the models also before the first turn with a choice of an earlier time, once for each start of the server, and never while the account is not confirmed.
- **Pictures** go as data inside the message, at most 5, each up to 8 MB, PNG, JPEG, GIF or WebP. The kind is read from the first bytes and not from the name. One that is over the limits, or is broken, is refused in words under the others, and the rest of the message stays: Codex 0.180.0 leaves out a picture that it cannot open and tells only the model. A message waits for a picture that is still being read. When one was refused within the last second and a half, Enter sends nothing: the person has not seen it yet. This program writes a picture to no file; by its description Codex gives it back with an earlier conversation, so Codex keeps it. By its source Codex makes a large one smaller itself, to 2048 points a side. It also takes a picture in a message while it works.
- **„Съкрати разговора“** is a turn of its own, asks the model and counts towards the subscription; the panel says so before it.
- **The head is one line;** the rest is behind „Подробности“. What asks for attention is never there: an account that is not confirmed or has changed, a server that ended, a request, a protection that only reads.
