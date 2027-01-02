# What every conversation needs

The part of a conversation that is the same for every program in Project Desk: how it looks on the page, and behind the page what stands in it, what waits for the person and the copy on the disk. A panel for a program uses it and adds what only that program has. The [Codex panel](../codex/README.md) is the first; nothing here knows of Codex, and a test reads the source for that.

It is no panel by itself: it has no process, no command of a window and no plugin. Those are of the bridge of each panel.

| Path | Holds |
|---|---|
| `src/` | The page, the npm package `desk-talk`: `Panel.svelte` (the frame: the list of what was said, the cards, the line for writing), `talk.svelte.ts` (one conversation as the page sees it), [view.ts](src/view.ts) (what a conversation is, in types) |
| `core/` | The Rust library `desk-talk`, without Tauri: [view.rs](core/src/view.rs) (the same types), [sheet.rs](core/src/sheet.rs) (takes what happens), [kept.rs](core/src/kept.rs) (the copy on the disk), [queue.rs](core/src/queue.rs) (the message that waits for the end of the turn), [search.rs](core/src/search.rs) (the search in what was said), [drops.rs](core/src/drops.rs) and [files.rs](core/src/files.rs) (dropped pictures, files after `@`) |
| `trial/` | The page of a made-up program, a parrot, for the test. No part of the product |
| `scripts/` | The tests of the page |

## Build and test

Node with npm, and Rust 1.101 or newer with the C++ build tools. In this folder:

| Command | What it does |
|---|---|
| `npm ci` | Gets the packages, the same versions as the Codex panel |
| `npm test` | The Rust tests, and after them those of the page. About a minute. Needs `npm ci` in `../files` too. `page.test.mjs`, `more.test.mjs`, `saidpage.test.mjs`, `line.test.mjs` and `looks.test.mjs` open Microsoft Edge without a window, each on a data folder of its own that it removes |
| `npm run check` | The types |

`node scripts/looks.mjs <folder> [look ...]` draws the conversation in every look, light and dark, seven scenes of it, and keeps the pictures; `looks.test.mjs` measures the same scenes.

The names after `@`, the words of a request and the drawing of an answer are tested by `names.test.mjs`, `markdown.test.mjs` and `forms.test.mjs` of the Codex panel. After a change here run `npm test` there too, and its trials.

## What a conversation is

A list of entries, and above it how the conversation stands. A program tells what happens; its bridge writes it into a `Sheet`, and what has changed goes to the page as an `Update`.

| What happens | On the Rust side | What the page shows |
|---|---|---|
| The person sends a message | `push(Entry::Person { … })`, and `change(at, …)` when it is known whether it arrived | Their words, with the names of pictures and files; the reason when it was refused. For the turn that goes on: see "A message that was refused" below |
| A part of a text | `text(key, more, by)` | The answer grows |
| A whole message | `item(key, Entry::Answer { finished: true, … })` | It takes the place of its parts |
| A tool begins, and its result | `item(key, Entry::Command, Files or Did)`, twice with one key | One line, which changes |
| A request for approval | `wait(of, \|number\| Entry::Request(…))` | A card with „Разреши“, „Откажи“ and „Спри хода“ |
| A question of the program | `wait(of, \|number\| Entry::Question { … })` | A card with the choices |
| A request that the window does not know | `wait(of, \|number\| Entry::Cannot { … })` | A card with the whole of it and „Спри хода“ |
| The person has answered | `settled(number, Accepted, Declined, Cancelled or Answered)` | The card becomes a line |
| The program withdraws a request, or the turn that asked is over | `settled(number, Gone)`, `none_waits()` | The same; nobody has answered |
| The turn ends well | `worked(turn, ms)` when the bridge has measured it, otherwise nothing; `Top::turn` becomes empty | The line for writing takes a message again. With `folds` the work becomes one line, with the time |
| The turn is stopped, fails, or the program ends in the middle | `interrupted(why)`, `failed(why)`, `lost()` | A line that says so |
| An error that does not end the turn | `trouble(why, goes_on)` | A line; the same one again is said once |
| The program ends | `none_waits()`, `lost()` when a turn went on, `forget_keys()`; `Top::server` | „Пусни отново“ |
| Another conversation takes the place | `clear()` | The list is emptied |
| Something that only this program has | `push(Entry::Own(…))` | The panel of the program draws it |

`key` is what the program calls a message or a use of a tool. `of` is what the bridge needs to answer a request; it never goes to the page, which knows only the number. A number is never given twice in one place, also after `clear()`.

## What a maker must give

**On the Rust side**, the bridge of the panel, a Tauri plugin of its own:

1. A `Sheet<Own, Key, Request>` for each place. `Own` are the kinds of entry that only this program has, each with a `kind` that is not in the table above; `Nothing` when there are none.
2. The top, a type of its own with the fields of `Top` in [view.ts](src/view.ts): `server`, `turn`, `rests`, `earlier`, `unread`, `unkept`. `missing: true` when the program is not found on this computer: the page says so above what was kept, and offers no new conversation. What else the panel shows of its program stands beside them.
3. After each change `Update { whole, top, entries, added, typed }`, made from `take()`; for a page that comes, `whole: true` with `whole()`.
4. The commands behind `Maker` in [view.ts](src/view.ts), with their permissions. A refusal is words for the person.
5. For the copy on the disk a `Record` with a `Form` of its own: the `name` begins its file names, `first` its first line. `Head` takes who was logged in and the opened conversation in the words of the program. The bridge says when to write: at a pause, at the end of a turn, before the window closes.

**On the page**, the panel of the program:

```svelte
<script lang="ts">
  import Panel from "desk-talk/Panel.svelte";
  import { Room, Talk } from "desk-talk/talk";
  import * as bridge from "./bridge";      // satisfies Maker<Top, Own>

  const room = new Room<Top, Own>(bridge); // one for the window
  const talk = new Talk(room, place);
</script>

<Panel {talk} {program} who="Codex" waits>
  {#snippet own(entry)}…{/snippet}
</Panel>
```

`who` is the program as the person calls it; it stands in every sentence about it. Before each entry a program that reads the screen hears who speaks: „Ти каза:“, and „{who} каза:“ or, with `speaks="…"` on the panel, that name. It is not on the screen and is not copied. `room` gives what a window calls from outside: `addPicture`, `nameFile`, `putInto`, `keepConversations`, `forgetConversation`, `closeConversation`.

| Piece of `Panel` | What goes there |
|---|---|
| `head`, `headed` | The line above the conversation |
| `own`, `whole` | An entry of the program's own kind; the class of one that is read from its beginning |
| `notices` | What stops the conversation: a wrong version, no login, a changed account |
| `wants` | The words for a request of a kind that only this program has: over its card, and for the line that stays. Without them the card says that the window does not know the kind |
| `beside` | In the row of the buttons of each card that waits, and so under what is asked: what only this program has there, such as the words with a refusal |
| `last` | A line after the last entry |
| `choices`, `menus` | The buttons in the line for writing, and what their menus hold |
| `rules`, `warns`, `below` | Who approves and what is protected, and gets the menu; a warning; a line under the field |
| `deaf` | While the program takes no message: what the line and the button say |
| `cover`, `covered` | Something that lies over the conversation, such as a list |
| `sign` | What the window draws on a button that is a sign alone |
| `folds` | The work of a turn that ended well becomes one line. A function: see below |
| `quotes` | „Цитирай“ beside what is selected in an answer |
| `gets` | What the program gets of the files that are named with `@`, in a sentence: `(files) => string`, with how many they are. Whether it is only a path or the text of the file, only the panel knows: without `gets` the paths stand there and nothing is said of them |
| `slash` | A list that opens at `/`: see below |

All but `talk`, `who` and `program` may be left out. A class that extends `Talk` can say more of its program: `free` (whether it takes a message now), `blind` (why it takes no pictures), `lists`, `called` (how a skill is written) and `told`. The Codex panel does, in `talk.svelte.ts`.

**The question before „Спри процеса“ does not move.** It is the first thing in the panel, above the head and its errors, and what can change in it („Текущият ход се прекъсва“, the requests without an answer) stands under its buttons. So nothing that comes or goes in the panel is above what someone is about to press. What the window has above the panel is the window's.

Import `Panel.svelte` after the components of the program: what it says for the cards then wins over a rule of the same weight in them.

## The work in one line, a queue and a quotation

A panel gets none of the three, and no list at `/`, before it asks. Without these lines everything is as it was, also the words of the buttons.

**The work of a turn in one line.** One line in the panel:

```svelte
<Panel … folds={(entry) => (entry.kind === "findings" ? "apart" : undefined)}>
```

The function is asked for each entry; `() => undefined` leaves all to the common part, which folds only what is known to have gone well: a command and a change of files with the status `completed`, a `did`, and a request that was accepted. For everything else, and for every kind of the program itself, it says "seen" until the panel says otherwise: `"step"` folds and counts it, `"apart"` keeps it outside, `"begins"` is the beginning of a turn that is never folded. A bridge whose failed commands also say `completed` must answer `"apart"` for them. A `did` has no status: when one can fail, the panel says `"apart"`.

For the time the bridge calls `Sheet::worked(turn, ms)` once, at the end of a turn that ended well, after the last entry of it. Without the call the line says only how many steps. The time is never worked out from anything else.

**The queue of one message.** Two commands in the bridge, `queue` and `unqueue`, under these names in what `Room` gets, and `queued` in the top; `Maker` in [view.ts](src/view.ts) has their form. On the Rust side the bridge holds a `Queue`, and:

| When | The bridge calls |
|---|---|
| The page gives a message while a turn goes on | `put(message)` |
| A turn is over, in whatever way | `over(how, asks)`. **Only what this gives back is sent**, and then `sent()` or `back(why)` |
| The person presses the stop, or another conversation comes | `hold(Stopped)`, `hold(Left)` |
| The person takes it off | `give()`, and the answer goes to the page after the writing |
| The page says where it stands now: `typed` with `moved` | keeps the line and the conversation, then `left()`. When one of the two could not be written, not yet |
| The place is opened | `restore(record.read_queue())` |
| After each of these | `record.write_queue(\|\| queue.shown())`; after `over` before the message is sent, and before `sent()` the conversation is kept |
| After each writing, also one that failed | `written(number)`, with the `number()` that was taken together with what was written; when it gives `true`, the page is told |

`top.queued` is `queue.seen()`. The page never sends what waits, but for a press.

The rule behind the order: **what the person has seen on the queue is not lost by a sudden end, and does not go twice by itself.** So a message is on the disk before it is seen, and leaves the disk after what became of it is there. In between it is in two places. It stands on the disk then as one that is on its way, and at the next opening it waits with „Не е ясно дали е изпратено“. A bridge that uses `take()` and `shown()` in place of `give()` and `seen()` works too, without this.

On the page's side the common part does the rest: the emptied line is given to `typed` after `queue` has answered, and from a press of „Изпрати сега“ or „Промени“ until the message is where it goes nothing else is sent. What is typed meanwhile stays in the line.

**The quotation.** `quotes` on the panel, nothing else.

**A list at `/`.** It is open while only a `/` with letters stands in the line and the keyboard is there. The panel gives the list and what a choice does:

```svelte
<Panel … slash={{
  label: "Команди на папагала",                       // the name of the list, only heard
  rows: (letters) => all.filter((one) => one.name.includes(letters)), // null: no list now
  none: "Папагалът не знае такава команда.",
  chosen: ({ name }) => `/${name} `,                  // what stands in the line then
}}>
```

A row has a `name` that no other row has, `about`, and if it wants a `hint` beside the name and a `mark`, a warning in a word or two; it is heard as all four, in the order in which they are seen. The common part has the keys: up and down go round, Enter and Tab choose, Esc closes until the next letter. More letters leave the choice of the arrows where it is. Nothing is sent by a choice, and Ctrl+Z takes it back. A name that is written whole goes with Enter as any other text, and so does one that is not in the list. The line names the list and the chosen row for a program that reads the screen (`aria-controls`, `aria-activedescendant`), so the panel says nothing more of them. No panel uses it yet: only the parrot of the test.

**A message that was refused.** A bridge that refuses a message at the sending answers the command with an error: the page puts the text back into the line, and the entry, `Sent::Refused` with `late: false`, says only that. When it had taken the message and hears of the refusal afterwards, the page has nothing to put back: then it says `late: true`, and the entry keeps the text, says that it is nowhere else, and is found by the search.

## The search in what was said

The person types words, and gets the messages in which all of them stand, among the conversations that are kept on the disk; a press shows the conversation at that passage, to be read. A panel gets none of it before it asks. The [Codex panel](../codex/README.md#the-search-in-what-was-said) has it in „По-ранни разговори“.

**What is searched:** what the person wrote and what the program answered, and of the program's own kinds those for which `Own::says` gives a text. Not a command, a change of files, a request, a question, a notice, a name of a picture or a file. Every word must stand in the same message, as a part of a word too; large and small letters are the same, also in Bulgarian. One conversation is kept for a place, the last one, and of one over 4 MB the oldest part is not there: what is not kept is not found.

**On the Rust side** the bridge adds four commands, with their permissions:

| Command | What it does |
|---|---|
| `find_said(place, words)` | `Words::of(words)`; stops the search before it; `Search::start(vec![Shelf::of::<Who, Open, Own>(keep, FORM, mine)], words)`; keeps it behind an `Arc` and gives a number for it |
| `more_said(place, number)` | `next()` of the search with that number, on a thread that may wait. `None`: it was called off |
| `said_over(place)` | `stop()`. It returns when nothing is read any more. The bridge calls it too when the place is closed |
| `read_said(place, of)` | `Files::of(&keep.folder, of, FORM)?.look()`, and once more a look at the account and the project |

`Shelf::of` takes the `Keep` of the place, so another account is left out here, and `mine`, which says for an opened conversation whether it belongs to this place, and by which number the person's list knows it. **`mine` must look at the project:** all places of a program lie in one folder. [said.rs](../codex/bridge/src/talk/said.rs) of the Codex panel is the whole of it, 130 lines.

**On the page:**

```svelte
<Said bind:this={said} bind:reading finder={bridge} {place} typed={words} who="Codex" here={id} {own} {openLink}>
  {#snippet actions(found, name)}…{/snippet}
</Said>
```

`finder` has the four commands as `findSaid`, `moreSaid`, `saidOver` and `readSaid` (`Finder` in [said.ts](src/said.ts)). The panel has the field and says in a line what is not searched. Escape goes first to `said.back()`, which gives `false` when there was nothing to go back from; Enter in the field goes to `said.first()`. `reading` is true while one is read. `actions` are the panel's own buttons for the conversation that is read, such as one that opens it in the place: this part opens nothing and sends nothing.

**What the window would need to offer it from Ctrl+K over all projects;** it is not built:

1. A command of its own that is of no place: `Search::start` takes many shelves, so one shelf for each program and each account whose sessions the window shows, with a `mine` that lets every project of the window through. The bridges give a place its own shelf only; a function that gives one for an account is new.
2. A decision: whether a word may be looked for over all accounts at once, and that each row says which account and which project it is of.
3. What a press does: the window goes to the session whose place is in `SaidPlace::place`, when it is open, and otherwise shows the kept copy with `SaidReading`.

**What it keeps to.** It reads at the time of the search and writes nothing: no index, no list of words, no file put aside. Files are read one after another, the newest first, in pieces of 64 KB, and between two pieces and between two messages it looks whether it was called off. An error names a place and never a word. **A window that has a field for the words must say `.general_autofill_enabled(false)`:** without it WebView2 writes what is typed in a field into its own data folder, whatever the field says of itself. The window of Project Desk says it.

## What it keeps to

- **A message on the queue goes in one case only:** the turn during which it was written ended well and nothing in it waits for the person. After every other end, and after the closing, it stays, says why and waits for a press. It is given out once.
- **A key is asked for by the name of its command,** in [keys.svelte.ts](src/keys.svelte.ts) (`desk-talk/keys`). A conversation that stands alone has the first keys: Ctrl+Enter for the queue, Ctrl+Shift+Q for the quotation. A window in which they can be changed gives its own with `talkKeys.use`, and the panel of a program names a key that only it has with `talkKeys.also`. When the queue has another key, Ctrl+Enter sends nothing while a turn works: what was meant to wait does not go at once.
- **A line hides only what went well.** An error, a refusal, a request, a question and an answer are never in it, and a turn that failed, was stopped or goes on is not folded at all.

- **Nothing answers a request by itself:** not the time, not a key in the line, not a message that comes, not the end. Only `settled` takes a request away, and the bridge calls it after a press of the person or a word of the program. The buttons of a request take a press only 0.6 seconds after it appears.
- **What a program writes becomes no command.** Tags in an answer are shown as text, a picture in it is not fetched, hidden signs are written out, and a link opens only after a question, only http and https.
- **No error here holds a text, a path or an account.** Nothing is written into a log.
- **What is sent and refused is not lost:** the text comes back in the line, or stays in the conversation, and the page says which of the two.
- **Pictures stand in the order in which they came,** also those that a window gives to a place whose panel is not on the page: one is read after the other.
- **On the disk** each file is written whole beside the old one and then takes its place. A file of another form or with a wrong sum is renamed to `.damaged`, told once, and never guessed at. Of a conversation over 4 MB the oldest part is left out. Pictures and begun answers to a question are never written.
- **„Отпреди затварянето“ is said only of what was kept before the window came.** A conversation that was in a terminal meanwhile is only „отпреди“: `closedSince` in [words.ts](src/words.ts) compares the hour with the one at which the page was loaded.
- **What came from another computer ends with a line that says so,** `Entry::Brought`: `desk-parcel` writes it when a project comes in with a file. While it is the last entry (`Kept::is_brought`), the number in the kept text is of there, and a panel asks no program for it: `earlier.brought` is `true`, the button is „Продължи“ when the window has a number of this computer and „Пусни“ when it has none, and at a start the text stays above. `knows` says whether the program remembers its own part of it. `whole` says that it remembers all of it: the record of Claude Code came with the file. When Claude Code then does not have the conversation, a new one begins below the text, and the text can be given to it.
- **That text can be given to the program, by a tick at the first message and in no other way.** [above.rs](core/src/above.rs) says when (`offered`), puts it under the words of the person in a block of its own (`with`) and takes it off what a program gives back (`without`). In it are what was said, the commands and the names of the changed files, the newest first, up to 60,000 letters; never an approval, a question or a picture. The bridge tells it in `Top.above`, takes it with `say(…, above)`, and writes `given` in the line. The class of a panel says what is only a command of its program: `isCommand`.
- The name of a file in the line can be read: 4.5 to 1 or more in both looks, light and dark. `colour.test.mjs` works it out from the shared colours.
- The colours are the names of the [shared colours](../../theme/README.md), and the forms of the buttons those of `../../theme/controls.css`, which the window loads.
- What a look gives the conversation it gives by names that begin with `--f-talk-`: [the list](../../theme/looks/panels/talk/README.md). Behind each name stands here what is drawn without one, which is what `Modern` and `2026` show. The panel of a program may read the same names.

## Known limits

- The search finds words as they were written: „хижа“ does not find „хижата“ by its grammar, only as a part of it, and „хижи“ is another word. At most 200 places are given.
- A message has no time of its own on the disk: a place found says when its conversation was last kept.
- What is marked in a formatted answer is looked for again on the page. When a word is parted by the signs of Markdown, the row has it and the page may not mark it; the message itself is in sight all the same.
- A build of before 28 December 2026 does not know `worked`: it takes a conversation kept by a newer one for damaged and puts it aside as `.damaged`.
- Which lines are open is not kept: they are closed again when the panel comes back to the page.
- One can quote only from one answer at a time, and not from the words of the person or a command.
- The page and the Rust side say the same types twice, in `view.ts` and `view.rs`. Nothing compares them but the tests of the panel that uses both.
- The sentences are in Bulgarian and are made for a name such as „Codex“, without gender: „{who} пита“, „{who} не е пуснат“.
- A tool that is neither a command nor a change of files is one line, `Did`, in the words of the bridge. A panel that wants to draw it otherwise makes a kind of its own.
- The rules for Markdown are a second copy of `../files/src/markdown.ts`, as in the Codex panel before: the window takes this part through a link of npm, from where a path to another panel leads nowhere. `npm run test:markdown` of the Codex panel compares them.
