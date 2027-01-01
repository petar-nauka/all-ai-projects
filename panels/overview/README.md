# The overview panel

The window half of what the user sees first in Project Desk: the mark of each session, the two numbers and the colour of each project, „Общ преглед“ with the decisions that wait for him on top, the same sessions as short rows for the left edge, and the notices of Windows, one for one event. It stands on [desk-overview](../../crates/desk-overview/README.md), which decides what outranks what and has every word, and depends on nothing in `project-desk/app/`.

Tried with made-up events only. No Claude Code and no Codex has been started with it.

| Path | Holds |
|---|---|
| `bridge/` | The Rust library `desk-overview-bridge`, a Tauri plugin. It holds the one picture, hears the sources, gives the notices and hands over what a restart must know |
| `src/` | The parts for the page, in Svelte. `rows.ts` works out where a session stands in the part for the left edge, and `drawn.ts` what its row says, both without a page |
| `trial/` | A small window only for trying them, with a strip of made-up events. No part of the product |
| `scripts/` | `trial.mjs` works in the built trial window, `left.mjs` there in the part for the left edge; `ten.mjs` measures there with ten projects; `window.mjs` holds its keys, mouse and questions to Windows; `forms.test.mjs` looks for a button without its form; `rows.test.mjs` and `drawn.test.mjs` try `rows.ts` and `drawn.ts`; `outside.test.mjs` looks for a file that the panel loads from outside this folder, which stops the build of the window |

## Build, test, try

In PowerShell, in this folder. Needed: Node with npm, Rust from 1.101, the C++ build tools, WebView2.

| Command | What it does |
|---|---|
| `npm ci` | Gets the packages named in the lock file |
| `npm test` | The Rust tests, the rows for the left edge, the forms of the buttons, and what the panel loads from outside. About 3 seconds after the build |
| `npm run check` | Checks the TypeScript and Svelte code |
| `npm run app:build` | Builds the trial window into `target/release/`. The first build took under 5 minutes |
| `npm run trial` | Opens the built trial window four times, works in it and measures. About 5 minutes; leave the window alone meanwhile. `npm run trial -- --no-times` leaves out the measuring, `npm run trial -- --left` tries only the part for the left edge |
| `npm run measure` | With ten projects and thirty sessions: from the press on „Общ преглед“ to the list, and one change of a mark. Half a minute, when nothing else works |
| `npm run trial -- --real` | Presses the button for one real notice of Windows, asks Windows whether it has it, and takes it back |

The trial window is `target/release/desk-overview-trial.exe`. Its data is in `%LOCALAPPDATA%\Project Desk Overview Trial`: `kept.json` is what the next start shows, `webview` belongs to WebView2. `DESK_OVERVIEW_TRIAL_DIR` names another folder, for one start.

The trial window has the switch "Бутони" of the files panel (`../files/trial/forms.ts`): the three variants of the forms in `../../theme/controls.css`, until the user names one. It starts at "2: само думи" and is not kept.

## Taking it into the real window

### Rust side

1. `app/src-tauri/Cargo.toml`, under `[dependencies]`:

   ```toml
   desk-overview-bridge = { path = "../../panels/overview/bridge" }
   ```

2. `app/src-tauri/src/main.rs`, before the other plugins, because they speak to `desk`:

   ```rust
   use desk_overview_bridge::{Desk, WindowsNotices};

   let desk = Desk::new(WindowsNotices::of(PROGRAM_ID), move |memory| write_down(memory));
   app.handle().plugin(desk_overview_bridge::init(desk.clone(), |app, _| bring_in_front(app)))?;
   ```

   `memory` is a `Memory`, which `serde` can write and read: numbers and states, no name and no text. `write_down` is called on a thread of its own, at most once a second. `PROGRAM_ID` is explained under "The notices of Windows"; until there is one, use `WindowsNotices::as_powershell()`, or a `Notices` of your own that shows nothing.

3. `app/src-tauri/capabilities/main.json`, in `permissions`:

   ```json
   "desk-overview:default"
   ```

A `Desk` is cheap to `clone()`, can be used from every thread, and each call returns at once.

### What the Rust side tells, and when

| When | Call |
|---|---|
| Once, before anything else. What is said earlier is not heard | `desk.begin(names, sessions, memory.as_ref(), &tasks)`: all names, all sessions that are not closed, what was written down last time, all tasks of `desk-tasks` |
| A session is made, closed, renamed, moved or opened again | `desk.set_sessions(all)` |
| A session is made, started for the first time or removed | `desk.set_never_started(all)`: the numbers of all sessions that nobody has ever started, each time all of them, and once after `begin`. They are „Не е пускана“. One that says something leaves them by itself; one whose program says nothing, such as a plain terminal, leaves them when the window tells it no more |
| A program of a session starts or ends | `desk.set_running(all)`: the numbers of all sessions whose program runs, each time all of them. A conversation that is over then says „Приключила, програмата още работи“, and „Приключила“ when its program ends. It may be left out: then it is „Приключила“ from the beginning |
| A project or an account is added, renamed or removed | `desk.set_names(all)` |
| A change comes from `desk-claude-state` | `desk.claude(session, &change.standing)`; the window knows the session by the ticket |
| Claude Code was started again for a session | `desk.claude(session, &listener.standing(&ticket))`: `NotKnown`, so that the mark says no more what was before |
| Its process is gone | `listener.ended(&ticket)`; the change then comes by itself. Without it a session can stay at „Работи“ |
| A change comes from the Codex panel | `desk.codex(session, &conversation(&now))`, see below |
| The account was checked | `desk.account(session, &answer)`, also when everything is right: that ends the hold |
| A task changed | `desk.task(&task)`; its name and its question come with it. `desk.forget_task(number)` when it is removed |
| Before `begin`, for one who writes down the day | `desk.on_standings(told)`: all sessions as they stand, after each change of one and in the order of the changes, without a name and without a text. `told` is called under the lock, so it only passes them on |
| The window knows what a session asks | `desk.set_question(session, Some(text))`, after the report that it waits. It is dropped when the session waits no more |
| Another session is in front, the overview is opened, the window loses or gets the keyboard, or is hidden | `desk.set_front(Some(session))` or `desk.set_front(None)`. Only what the user really sees counts: there he gets no notice, and what is finished counts as seen |
| The diagnostic view is open and its numbers changed | `desk.set_diagnostic(Some(diagnostic(&tasks.queue()?, living_processes)))` |
| The window is about to end the programs of its sessions | `desk.close()`, **before** them. Otherwise each program that ends is a „Грешка“ with a notice, and the next start does not know what worked. After it nothing is heard |

A session in a terminal that is not Claude Code has no source. Say nothing for it: „Още не се знае“ is the truth from its first start on, and „Не е пускана“ before it.

### The Codex panel

In place of `desk_conversation::init(me, list)`:

```rust
let to = desk.clone();
desk_conversation::init_telling(me, list, move |_, told| {
    let Some(session) = session_of(&told.place) else { return };
    match &told.now {
        Some(now) => to.codex(session, &conversation(now)),
        // Its place was closed: nobody speaks for the session any more.
        None => to.codex(session, &CLOSED),
    }
})
```

`conversation` is the whole file [trial/src-tauri/src/codex.rs](trial/src-tauri/src/codex.rs), to be copied: the two panels do not know of each other. `CLOSED` is `Conversation { server: Server::Ended { asked: true }, turn: None, waiting: 0, last: None }`.

**What it replaces.** The question once a second in `app/src/lib/room.svelte.ts` (`#listen`, `#hear`) becomes `watchConversations` of the Codex panel, for what the window still needs from there: which conversations are open, and their number for a return. The marks on the tabs and in the list of projects (`Marks.svelte`) become `ProjectNumbers`, which counts Claude Code and Codex together. The part of the window's own overview that lists what waits becomes `OverviewPanel`.

### Web side

1. In `project-desk/app`:

   ```powershell
   npm install --save-exact ../panels/overview
   ```

2. The parts, from `"desk-overview-panel"`:

| Part | Where |
|---|---|
| `<OverviewPanel {go} {projects} {actions} />` | „Общ преглед“. It fills its parent, which must have a height. `go({ project, session, task })` is called at a press or Enter. The other two are snippets of the window, see "One list" |
| `<ProjectNumbers project={7} />` | On the tab and in the list of projects: works and waits, apart, each with a sign. Nothing when both are none |
| `<ProjectNumbers projects={[7, 9, 12]} />` | In the heading of a folded group in the list of projects: the sums of these projects, drawn and said in the same way. One named twice counts once; one that is not known counts as none |
| `numbersOf([7, 9, 12])` | The same sums without a picture: `works`, `waits` and `words`, which is empty when both are none. The window asks it whether the name of a folded group in the row at the top has something to show |
| `projectColour(7)`, `colourOf(…)` | The tab's colour: `"waits"`, `"failed"`, `"works"`, `"over"` or `null`; and that as a colour for a style |
| `<SessionMark session={17} />` | In the list of sessions. With `more` it opens and shows what each source says, when more than one speaks |
| `<NoticesSwitch />` | The one switch. The bridge remembers it for the next start |
| `<Diagnostic />` | Three numbers and one more, only in the diagnostic view |
| `<WaitingSessions {go} {open} {setOpen} />` | At the left edge, above the list of projects, see "The part for the left edge" |
| `showWaiting()` | For `Ctrl+Shift+J`: put the overview on the page and call it. The first decision that waits gets the keyboard |
| `whenNoticePressed(go)` | Where a pressed notice leads. Returns what ends it |
| `waitingInAll()` | How many wait in all projects |

### One list

The window puts its list of projects into the overview, so that there is one list with one scroll:

```svelte
<OverviewPanel go={room.go}>
  {#snippet projects()}…the groups and the rows of the projects…{/snippet}
  {#snippet actions()}…„Добави проект“, „Акаунти“…{/snippet}
</OverviewPanel>
```

- **`projects`** stands below what waits, what failed, what works and the results. When there is none of these, it begins at the top. It must have no height and no scroll of its own.
- **`actions`** stands at the end of the line on top, which does not scroll.
- Both may be left out. Without `projects` the panel is as before, and says „Сега нищо не чака решение от теб.“ when nothing waits; with them the zero beside „Чакат те“ says it.
- The keys of the list (arrows, Home, End) are for its rows. In the projects every key does what it does there; Tab leads from the rows to them.
- The place is kept on the way back also when the person had scrolled down to the projects. While they are in sight there, they stay where they are when rows above come and go. At the top they give way, so that what begins to wait is seen, also with the mouse on a project; only a field in which something is written holds its place.

The page never asks: the bridge sends what became different, at most 40 times a second.

### The part for the left edge

`WaitingSessions` shows the sessions of all projects from the picture that „Общ преглед“ has, at the same moment: on top those that wait, failed or have ended and were not looked at, in the order of the overview, each as three short lines; under them one line „Работят“ with their number, which opens. The window puts it into the `above` of [the projects panel](../projects/README.md):

```svelte
<WaitingSessions go={room.go} open={worksOpen} setOpen={(open) => (worksOpen = open)} />
```

- **`go({ project, session, task })`** is called at a press or Enter, as by the overview.
- **`open`, `setOpen`:** whether „Работят“ is open. The window keeps it, for the next start too if it wants; without a kept value `false`.
- **Its height** is what its rows need. The parent sets the limit: a column of `flex` with a height of its own. When it gives less, the rows scroll by themselves, and those that work give way first. While „Работят“ is open, those on top take four rows and a half at most, so that the others are seen. When nobody waits and nobody works it draws nothing.
- **From 180 points wide.** The names are cut with dots, and are whole in the tip; the word of the state and its sign are not cut.
- **The short word** of a state is the field `short` of a row and of a mark, made in `bridge/src/short.rs`. The full words of the library are in the tip and are what a screen reader hears.

`SessionRows.svelte` is the same part without the picture: it gets the rows and the marks. The trial window of the projects draws made-up sessions with it. The real window does not need it.

## The notices of Windows

Read in the pages of Microsoft and tried on Windows 11 (26300), with `windows` 0.62.2, on 2026-12-27.

- **The project, the session and the kind:** „Пробен магазин“ as the heading, and under it „Текстове: Чака те“; and nothing else. The first line of the text that `show` gets is the heading. Above it Windows writes the name of the program by itself. At most one for a session: a new one takes the place of the earlier.
- **A program needs a name that Windows knows:** a shortcut in the Start menu that carries its AppUserModelID. With an unknown one Windows answers „Element not found“ and the switch shows it. Making that shortcut is a change outside the project folder and waits for the user's "yes". Until then `as_powershell()` shows notices under the name „Windows PowerShell“, whose shortcut Windows has already; if he turns the notices of PowerShell off, these are off too.
- **A press leads to its session** while the program runs. Written and joined; that Windows really calls it is not tried, because only a person can press. After the program has ended a press can lead nowhere, so the notices are taken away at the end, and those left by a sudden end at the next start.
- **A notice that is no longer true is taken back:** the question was answered, the session went on, or the user has it in front. Tried: Windows held one notice, and none after it was taken back.
- **Why not the plugin of Tauri.** `tauri-plugin-notification` 2.8.1 cannot take back a notice on Windows, by the words in its own code.

## What a user of the panel must know

- **The row that he looks at does not move** while others come and go: the one with the keyboard, else the one under the mouse, else the first in sight of a scrolled list. Near the top this can need empty room above the first row; the next key, the wheel, or an event while nobody looks gives it back. When the row itself goes, the next one takes its place.
- **A list at its top that nobody touches stays at its top,** so that what is new is seen.
- **Coming back** finds the same row at the same height, with the keyboard on it, as long as the page was not loaded again. If that row has left its part meanwhile, because it was answered or the finished conversation was seen, the next one has its place and the keyboard.
- **At the left edge a session has one row.** One that works again while an earlier result of it still waits for his look stands on top, and its tip says that it works again; „Общ преглед“ has both lines, so there „Работят“ can be more by one.
- **There the rows that he sees keep their places while he is over them,** with the mouse or the keys, and for five seconds after his last movement; each says its new state at once, and what begins to wait comes after them. When the mouse leaves, they go where they belong. A press less than 0.4 seconds after a row has come or moved by itself does nothing, so that it cannot go to another session than the one he read.
- **There the keyboard stays with its session.** When its row goes under „Работят“ or away, the keyboard is on the line „Работят“, never on another session.
- **A mark is never a colour alone:** `?` waits, `✕` failed, `▶` works, `✓` done, `■` stopped, `○` open, `–` ended, `◇` never started, `·` not known, with the words beside it.
- **What the page gets back.** `mark.look` is finer than `mark.class`: `"stopped"` for a turn that was not finished („Спряна от теб“, „Прекъсната“, „Спряла“) and `"not-started"` for „Не е пускана“; every other one is the same as the class, which has not changed: `"over"` and `"not-known"` for these two. `<SessionMark />` draws by it and has it in `data-look`.
- **Every word of a state comes from the library.** The page has words of its own only for what the library does not know: headings, a missing name, „от 14:05“, and the sum of several projects, in the form that one project has.
- **Names and questions** are in the memory of the bridge and on the page, and are never written down.

## Colours

By the names of [the look](../../theme/README.md): `--wait --bad --accent --good --soft --text --card --line --hover --chosen --on-chosen --focus`, and for the left edge `--side --on-side --side-line`. Each has a value of its own beside it, so the panel works without a file of colours, in light and in dark. The buttons are the exception: the ring of the keyboard on them needs the names of the look.

**The buttons** take their forms from `../../theme/controls.css`. **The window loads that file, the panel does not:** the window reaches the panel through a link, and from there a path out of this folder leads to nothing and stops its build. `scripts/outside.test.mjs` looks for such a path. The panel has one kind of them, the counts in the line on top, all `quiet`; a row of the list is no control. What the window gives in `actions` and `projects` brings its own `data-control`. The check is the one of the files panel, `../files/scripts/forms.mjs`.
