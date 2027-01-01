# The Claude Code panel

The window half of a conversation with Claude Code in Project Desk, beside its terminal: a panel that shows what the person wrote, the answer as formatted text while it comes, what Claude did, and every request for permission, which waits until the person decides. A kept conversation goes on at a press, and one can go to a terminal and come back. It stands on [desk-claude](../../crates/desk-claude/README.md) and on [what every conversation needs](../talk/README.md), and depends on nothing in `project-desk/app/`.

**No real Claude Code has been started with it.** Its tests and trials use the stand-in of that library only. What is said here of the real Claude Code is from its pages and from the source that the library was written by, and was seen by nobody.

| Path | Holds |
|---|---|
| `bridge/` | The Rust library `desk-claude-talk`, a Tauri plugin. It holds the conversations and the requests that wait ([talk.rs](bridge/src/talk.rs)), puts what Claude Code says in the words of the common part ([view.rs](bridge/src/view.rs)), finds files for `@` ([files.rs](bridge/src/files.rs)), remembers in which folders the person let it be started ([trust.rs](bridge/src/trust.rs)), reads for that question what a folder has set for Claude Code ([inside.rs](bridge/src/inside.rs)), and names the files of what is kept ([kept.rs](bridge/src/kept.rs)) |
| `src/` | The panel: a Svelte component, `ClaudePanel`, with `closeConversation`, `keepConversations`, `forgetConversation`, `conversationAt`, `conversations`, `watchConversations`, `putInto`, `nameFile`, `addPicture`, `handOver` and `takeBack`. Here is what only Claude Code has: its head, its notices, the question about the folder, the words with a refusal, the model, the effort and who approves, the commands with `/`, the line of the limit. The frame, the cards, the answer and the line for writing are in [the common part](../talk/src) |
| `trial/` | A small window only for trying the panel. No part of the product |
| `scripts/` | `trial.mjs` and `on.mjs` work in the built trial window; `look.mjs` reads there the colours, the keyboard and what a program that reads the screen is given; `pictures.mjs` makes the pictures for a person; `hands.mjs` and `window.mjs` hold what they share; the `*.test.mjs` read the source |

## Build, test, try

In PowerShell, in this folder. Needed: Node with npm, Rust from 1.101, the C++ build tools, WebView2. Claude Code is not needed and is not started.

| Command | What it does |
|---|---|
| `npm ci` | Gets the packages named in the lock file. The tests need it in `../talk` and `../files` too |
| `npm test` | The Rust tests, with the stand-in, and after them the tests of the scripts. About half a minute after the build. In a folder just taken from Git run `npm run build` once before it: the trial window does not compile without a page |
| `npm run check` | Checks the TypeScript and Svelte code |
| `npm run app:build` | Builds the trial window and the stand-in into `target/release/`. The first build took 6 minutes |
| `npm run trial` | Opens the built trial window three times and works in it: the question about the folder, an answer in parts, a stop, a request that is allowed, refused, stopped and left alone, a question, every failure, a closing and a sudden end. About 40 seconds, longer on a computer that builds something meanwhile. With a folder as an argument it keeps pictures there |
| `npm run trial:on` | Opens it twice: a choice of a model before a start and in the conversation, commands, a picture that is pasted, chosen and dropped, a file with `@`, a quotation, the queue, the limit, a terminal and back, and going on after a closing. About 40 seconds |
| `npm run trial:host` | Opens it once: what the window decides. Its words before the first message and for a missing login, a start that it does not let, a conversation that was in a terminal alone, and another one that began there. About 20 seconds |
| `npm run trial:who` | Opens it twice: who approves. A change in both directions in a running conversation, one that is refused there and at the start, one that falls with another model, one that is never confirmed, and what is there after a closing. About 40 seconds |
| `npm run trial:look` | Opens it once: the contrast of every text in every scene, both looks, light and dark; the way of the keyboard; the names and the words for a program that reads the screen. About a minute |
| `npm run trial:still` | Opens it three times: a request is read before it is answered, and nothing that is about to be pressed moves. The place of the buttons is written down at every frame, at four sizes of the window. About a minute |
| `npm run pictures -- <folder>` | Makes the pictures for a person, light and dark |

The scripts open the trial window through `../../quiet/target/release/desk-quiet.exe`, on a desktop that is never shown: see [its README](../../quiet/README.md). They use one port, so one at a time. None touches the clipboard or opens a browser.

The trial window is `target/release/desk-claude-trial.exe`; `desk-claude-stand-in.exe` stays beside it. Its data is in `%LOCALAPPDATA%\Project Desk Claude Trial`: `homes` holds a folder for each conversation, with every line that the stand-in was sent (`record.jsonl`), `Проекти` the made-up projects, `kept` the kept conversations, `trusted` the folders with a "yes", `webview` belongs to WebView2. It reads three variables: `DESK_CLAUDE_TRIAL_DIR` names another folder for its data, with `DESK_CLAUDE_TRIAL_FRESH` the tabs of the last time do not come back, and with `DESK_CLAUDE_TRIAL_DROPS` a script can say what is dropped on the window. „Предай на терминал“ plays both sides of a terminal: it opens none and starts no program. The box „Акаунтът е потвърден“ plays the check of the account.

**It can start only the stand-in.** The program is the file `desk-claude-stand-in.exe` beside the window, a name written in [plays.rs](trial/src-tauri/src/plays.rs); one scene gives an empty path and plays a computer without Claude Code. No field, no setting and no variable names a program, and two tests there hold it so.

## The rules that the bridge keeps

- **A request is answered in one place,** `settle` in [talk.rs](bridge/src/talk.rs), and only `decide` and `reply` come there, from a press of the person. Not when nobody answers, not at a stop, not at a closing. A second press finds nothing that waits.
- **„Разреши“ sends back the input as it came.** The answer to a question is that input with `answers` beside `questions`. That form is documented for the SDK; that it holds without the SDK is unverified.
- **„Спри хода“ on a card stops the turn and answers nothing.** Claude Code takes the request back itself: read in the source of 2.1.280, not seen.
- **Nothing is started in a folder before a "yes"** for that same folder, by its real path. What cannot be read in the file is no "yes". A "yes" that cannot be written starts nothing.
- **The question names what stands in the folder:** the commands that start by themselves, the MCP servers, what is allowed without a question, the names of the variables, the plugins. It is read from `.claude/settings.json`, `.claude/settings.local.json` and `.mcp.json` when the question is asked, and shown as text; nothing of it is run. A file that is there and cannot be read is named. What a skill, an agent or a plugin brings of its own is not read, and the card says so.
- **Who approves is one of two:** the person, `manual`, at every new session, or Claude Code by itself, `auto`. The library can ask for no other. It changes only at a press, in `approves` of [talk.rs](bridge/src/talk.rs), never while a turn goes on or something waits, and in the running program: the conversation stays.
- **„Claude сам“ is confirmed before anything is sent.** Where that mode cannot be had Claude Code starts in the other one and says so only with the first turn. So it is asked right after the start, and until it answers no message goes. After 8 seconds the panel says what it waits for, with the two answers; the program is not ended by that, since a start can be slow.
- **With a model of another maker only the person approves.** `What.service` names the service; then there is no choice of a model, an effort or who approves, and the host is asked anew before every start, because each one is paid.
- **In a mode that the person did not choose nothing goes on.** The mode is looked at wherever Claude Code names it: at the start of each turn, in its answer, and in a word that comes by itself. If it is another one, the program is ended and a card gives the two answers; either one goes on with the same conversation. A turn that changes the model is let end first, so that the choice of the model is not lost.
- **„ти“ is written down at the press,** before Claude Code answers, also when another conversation than the one here is on the disk; „Claude сам“ only after it is confirmed. So after a sudden end it is, of the two, the one that asks.
- **From „Claude сам“ to „ти“ while something works in the background** the program is ended, and goes on in the same conversation. No page says that a helper which already runs hears of the change. The menu says it before the press, and a line in the conversation after it.
- **The mode `plan` is let be** under both answers and is shown on the button: it does less than either. The mode after it is looked at as always.
- **A mode that is never named** is said in one line, once for a start or a change.
- **„Нов разговор“ keeps the choice,** from the panel and from the menu of the tab, and it is confirmed anew. For the second the host asks `approver` and gives it to `will_approve` before it forgets the old one; that holds in this run of the program, and after it the person approves. For a conversation that began in a terminal the person approves.
- **What Claude Code still asks in `auto`** is the same card, and waits. What it stopped by itself has a line of its own in the conversation, with its reason.
- **Who approves is kept with the conversation,** as the effort is: one more field, and only for „Claude сам“. A missing or an unknown word is the person. In a conversation from another computer it is the person too.
- **A turn that failed is `failed` or `lost`,** with a line in the conversation, and never `done`.
- **What is not understood is told** in the conversation, by the name of its kind and never with its words.
- **Nothing of a conversation goes into a log, an error or the name of a file.** It is only in what is kept, in the folder that the window gives.
- **What was kept goes on only at a press,** „Продължи“, and nothing of it is sent again. `start` in [talk.rs](bridge/src/talk.rs) is the one place from which Claude Code is started. When Claude Code no longer has the conversation, that is told as what it is and not as a sudden end; what is read stays, and only a new one can begin.
- **A conversation in a terminal starts nothing here,** also after the window was closed and opened. `hand_over` first sets the mark, then ends the program and waits until it has ended, and only then gives the number. Only `take_back` clears the mark, and it starts nothing. The panel has a button for neither.
- **The number of the window wins** over the one that is kept here, at the opening and when a conversation comes back from a terminal: there another one can have begun, such as after `/clear`. What is read stays, and a line says that from there on it is another conversation, or that Claude knows more than what stands here.
- **A text that came from another computer** stays above what is said here, and Claude Code is never asked for the number in it: see `Entry::Brought` in the [common part](../talk/README.md). Such a conversation does not start by itself when its panel comes, also when the window has no number for it.
- **Before each start the window is asked** whether the account is the right one, after the question about the folder and right before the start. Until its "yes" nothing is started, and nobody else waits for its answer.
- **One message waits, and goes only after a turn that ended well** and in which nothing waits for the person. After a stop, a failure, an end of the program or a closing it stays and says why.
- **What is seen on the queue is on the disk already,** and it leaves the disk after the line or the conversation that has it now is written. So a sudden end does not lose it. After one in the moment in which it is sent or taken off, it waits again with „Не е ясно дали е изпратено“, and only the person sends it. When the disk does not take it, it is on the queue all the same and the reason stands over the conversation. The order is in [the common part](../talk/README.md), „The queue of one message“.
- **The effort that was chosen is kept with the conversation** and goes with the next start of it, `--effort`: Claude Code does not say which one it works with. A choice that is made while nothing works here is kept too, once something was said in the conversation. The model is not kept as a choice: the conversation has its own.
- **What is typed and not sent is given to every panel** with its first word, as it is on the disk: also when a panel left before it was told, and when the page alone is loaded again. The page takes it once and never writes a field in which nothing was typed over it.
- **A picture is looked at before anything is sent,** and a refusal names it and holds nothing of it. Its bytes are not kept on the disk.
- **The email of the account is not read** from what Claude Code says at the start, and so is shown and written nowhere.
- **`@` finds files only inside the folder of the project.** Links out of it, `.git` and files with keys are not offered.

## Taking it into the real window (the fifth task)

**Rust side.** `desk-claude-talk = { path = "../../panels/claude/bridge" }` in `app/src-tauri/Cargo.toml`, `"desk-claude-talk:default"` in the permissions of `capabilities/main.json`, and on the builder:

```rust
.plugin(
    desk_claude_talk::Setup::new(what, trusted, open_in_browser)
        .keeping(folders)   // where a conversation is kept
        .telling(told)      // each change of how one stands
        .asking(may)        // whether the account lets it be started now
        .around(around)     // what is done around each start; may be left out
        .build(),
)
```

| What the window gives | What it must be |
|---|---|
| `what(name)` | A `What`, or `None` for a name that is not on the list. `program`: the full path of `claude.exe`. **When it is not found: an empty path, and not `None`**; then what is kept is still shown, and the function is asked again at „Потърси Claude Code пак“ and when the panel comes back. `first_arguments`: empty. `project`: the folder of the project. `variables`: **all** variables of the process, nothing is inherited: `CLAUDE_CONFIG_DIR` of the account and the clean list of the terminals. No key of Anthropic: with one, another account pays. `conversation`: the number that the window has for this session, or `None`. It is asked for again at `takeBack` |
| `trusted` | The full path of one file that belongs to the window, beside its other data. The panel makes it. A "yes" that the user gave in a terminal is not in it: Claude Code keeps that one itself |
| `open_in_browser(address)` | Opens the address of a link. It is called after the person said yes to that same address |
| `folders(app, window, place)` | A `Keep`: the folder, and the number and the name of the account. `None`: not kept |
| `told(app, told)` | Gets a `Told` for each change. `now.last` is `done`, `interrupted`, `failed` or `lost`; `why` is the name of the cause, from a fixed list, so it may be written down; `first` is the request that waits longest: the folder, a permission with the name of its tool, a question or one that is not known; `now` is `None` when the place was closed. It is called on a thread of its own. It comes also when only the limits of the account have changed, which `limits(app, window, place)` gives, and when `ask_limits` may be called or has its answer |
| `did(app, window, place, deed)` | By `Setup::doing`. Gets a `Deed` for each file that a conversation wrote and each command that ended there, once, in the order in which it happened and before the `Told` that the turn is over: the command whole, its folder, when it was first seen and when it ended, and how. „Good“ and „Failed“ are said only of a command that ran to its end; one that was refused, interrupted, or goes on in the background, and one whose end nobody said, have words of their own. `Moved`: a tool may have taken the conversation to a copy of the project or back; the folder of a command is always the one in which the conversation began. Nothing of a conversation that is opened again. It may be written into no log |
| `may(app, window, place)` | `true`: Claude Code may be started for this conversation now. It may take seconds; meanwhile the conversation says „Пуска се…“. After `false` the panel says that the account is not confirmed, and the person presses again. It must not ask the panel about the same place |
| `around(place, variables)` | Called just before each start, after the "yes" of `may`; it may change the variables of this one start. What it gives is called just after the start, with the number of the process and with `holds`, which says whether a process belongs to it; that gives a guard, anything at all, which is dropped when the program has ended, however that came. A guard of an earlier start can be dropped after the next start of the same place has begun. `holds` keeps nothing running. The panel does not know what it is for |

`asks(app, window, place)` gives in one line what waits for the person there, for a list. `now.waiting` counts the question about the folder too.

`say` and `queue` of `src/bridge.ts` take a name for the message, `mark`. `outcome(place, mark)` then says how the turn of that very message ended, its last answer and the files that it wrote: also after another message, after a closing, and for a place that is not open. It gives null when the message is not there any more. The name stays with the message on the disk, and Claude Code does not get it.

`ask_limits(app, window, place, number)` asks Claude Code in this conversation how much of the limits is used. It says `false` and asks nothing with the model of another service, before the greeting, in a turn, while something waits for the person and while a message is about to go. The answer stands in `usage(app, window, place)` with the same number, and may never come; how often to ask, and how long to wait, is for the window. Nothing of it is in the conversation, on the page or on the disk.

**Web side.** `npm install --save-exact ../panels/claude` in `project-desk/app`; `../panels/talk` is there already.

```svelte
import { ClaudePanel, closeConversation, conversationAt } from "desk-claude-panel";

<ClaudePanel program="claude-work" place="session-17">
  {#snippet sign(name, size)}<Sign {name} {size} />{/snippet}
</ClaudePanel>
```

| Field | What it does |
|---|---|
| `program` | The name for `what` |
| `place` | Names the conversation. A panel that leaves the page and comes back with it finds everything as it was; only `closeConversation(place)` ends it |
| `waits` | Nothing starts by itself, only at „Пусни“. Without it Claude Code starts when the panel is first shown, after the question about the folder |
| `keep` | `false`: nothing of it is written on the disk |
| `head` | `false`: the window has the line above the conversation, through `conversationAt(place)`: `state`, `model`, `details`, `canEnd` with `askToEnd()`, `canStart` with `start()` |
| `sign` | What the window draws on „Копирай“ and on the cross of a picture. Without it they keep their words |
| `endsToo` | What the window adds to the question before „Спри процеса“, asked at each question; empty when there is nothing to add |
| `first` | What the window says before the first message of the person. It stands at the end of the conversation, and goes with that message |
| `login` | What it says when Claude Code has no login. Without it the panel sends the person to a session in a terminal |

`putInto(place, text)` puts a text into the line and sends nothing. At the closing of the window call `keepConversations()`: it writes what is typed and not sent, and gives the places that could not be written. The window loads `controls.css` of the theme, as for the Codex panel.

**A terminal for a conversation.** `handOver(place)` gives the number for `claude --resume`, and refuses in words while a turn goes on, while a request waits, and when nothing was said yet. The panel need not have been on the page: `handOver(place, name)` opens the place at rest first, which starts nothing; without `name` that is the same as `place`. Open the terminal only after it has answered, in the same folder and with the same `CLAUDE_CONFIG_DIR`. When the terminal has ended, and not before, call `takeBack(place)`; the person then presses „Продължи“. `handed` of a `Standing` says which conversations are in a terminal, also after the window was opened again: then no terminal runs any more, and the window asks the person or calls `takeBack`. What was said in the terminal is not seen here, and the page says so. The window gives the terminal `--permission-mode` with who approves here: `desk_claude_talk::handed` while the place is open, and `handed_from` for what is on the disk. When nothing was said yet, `approver` says it, and the new conversation in the terminal begins in it. Without it Claude Code takes a mode of its own.

**With `head={false}`** the window needs one more button: „Продължи“ while `canGoOn` is true, with `goOn()`. While `rests` is `returns` the panel has the button itself, and `goOn()` does the same. `handed` of `conversationAt(place)` is for the state in its line.

## Forms of Claude Code that the panel depends on

The form of each line is in [the table of the library](../../crates/desk-claude/README.md), each with its label. What only the panel uses, from pages of `https://code.claude.com/docs/en/` read on 2026-12-29:

| What | Label |
|---|---|
| The names of the models before a start: `default`, `best`, `opus`, `sonnet`, `haiku`, `fable`, `opusplan`, `opus[1m]`, `sonnet[1m]` | DOCUMENTED, `model-config`, "Model aliases" |
| Fable can bill usage credits, and in this mode Claude Code does not ask first; the `[1m]` ones on some plans | DOCUMENTED, `model-config` |
| The levels of effort: `low`, `medium`, `high`, `xhigh`, `max` | DOCUMENTED, `model-config`, "Adjust effort level". `ultracode` is a setting there, and is not offered |
| Which accounts, models and settings have the mode `auto`, what it still asks, and that a model without it brings back the mode that asks | DOCUMENTED, `permission-modes`, `auto-mode-config`, read on 2026-12-30 |
| That in `auto` Claude Code reads files outside the project without a question | DOCUMENTED, `permission-modes`, read on 2026-12-30 |
| `/model x` and `/effort x` as a message change it for this conversation | DOCUMENTED, `commands`, `headless`, from 2.1.205 |
| A conversation that goes on keeps its model, unless `--model` is given | DOCUMENTED, `model-config` |
| `/login` is not there in this mode | DOCUMENTED, `headless`. For the others that Claude Code names as of a terminal it is not said what they do here |
| A file with `@` is read into the conversation, a large one not whole | DOCUMENTED, `common-workflows` |
| `@"path with blanks"` | UNVERIFIED: on no page |
| Claude Code removes a conversation after 30 days, unless a setting says otherwise | DOCUMENTED, `sessions` |

A picture is not added in the middle of a turn: before 2.1.299 one that comes then is not made smaller (DOCUMENTED, `changelog`), and the page says to put the message on the queue.

## What a real check must cover

Nobody has seen any of this with the real Claude Code. In this order, each with the user's "yes", since every message counts towards the subscription:

1. A text and its answer; the names of the model and the mode above the conversation; that nothing stands under „Редове, които Project Desk не познава“.
2. „Продължи“ after a closing: the same conversation, and that Claude remembers what was said.
3. A picture; a file with `@`, one of them with blanks in its path.
4. `/model sonnet`, a made-up name, `/effort low`: whether the words of the answer are those that the bridge knows.
5. „Добави сега“ in the middle of a turn, and a stop right after it: `cancelled` in the answer.
6. The line of the limit against what `/usage` says in a terminal.
7. `claude --resume` with the number in a terminal, and „Продължи“ after it.
8. „Разрешава: Claude сам“ in a conversation: that the button changes after a moment, that a file is written without a question, that „Подробности“ then says `auto`; the same after a closing; and back to „ти“. Then „В терминал“: that the line at the bottom of the terminal says the same mode.
9. Number 2 with a conversation that is no longer there: a made-up number, which sends nothing.

## Known limits

- Who approves is kept only together with a conversation: before anything was said in it, and when the texts are not kept, the next opening of the window begins with „ти“ again. So is it with the effort.
- A helper that the project describes in `.claude/agents/` can have a `permissionMode` of its own, and under „ти“ it then works by that one. The menu says so; nobody looks into that folder here.
- One message waits at a time, as in the common part.
- The effort above the line is what was chosen here. Claude Code does not say which one it works with.
- The list of `/` is there only while Claude Code runs: it gives it at the start.
- What was said in a terminal is not drawn here after `takeBack`.
- The name of a file in the line has a colour of this panel and not the common one: with that one it is at 4.39 to 1 in the dark theme of the first look.
- The time of a turn is measured here, from the sending to the end.
