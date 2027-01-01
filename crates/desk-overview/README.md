# desk-overview: what the user sees first

One mark for each session, two numbers for each project, the overview with what waits for the user on top, and one notice of Windows for one event. The window tells this library what the sources said and asks it for the picture. It starts nothing, shows nothing, sends nothing, and has no clock. It holds no name, no question and no email: only numbers, states and the id of an account. There is no window here, and nothing depends on `project-desk/app/`.

## Build and test

In PowerShell, in this folder. Rust 1.101 or newer and the C++ build tools are needed.

```powershell
cargo test
```

The tests take under a second and start no program. The times are measured with `cargo run --release --example measure`. `cargo` writes into `target/`, which can be deleted at any time.

It depends by path on `desk-claude-state`, `desk-tasks` and `desk-accounts`, for their types, and calls none of them. For Codex it has a form of its own, `Conversation`, because the panel of Codex is a part of the window.

## What outranks what

The first line that holds gives the mark. What lies behind it is in `behind(session)`.

| | Source | Mark |
|---|---|---|
| 1 | The check of the account asks or holds | waits |
| 2 | The client waits: a permission, a question, a plan, a request of Codex | waits |
| 3 | A task of the session waits with a question | waits |
| 4 | Any other word of the client: works, over, failed, open, closed | that word |
| 5 | No client speaks, but a task does | by the task |
| 6 | Nobody speaks | not known |

- A wait of the client and the question of its task are one question and one wait.
- A helper that asks while the conversation is done gives a wait. When it is answered the conversation is over as before, since the same time, and is not told again.
- A living process is no reason for a mark. A task that is handed over is not work.

## The words

All in `src/words.rs`, in both languages of `desk-words`; `words()` of a mark, an entry, a group, a project and a notice gives them.

| Mark | Words |
|---|---|
| never started | Не е пускана |
| not known | Още не се знае: its program runs, or ran once, and nothing is heard |
| open | Отворена |
| works | Работи |
| waits | Чака те: разрешение за Bash · отговор · план за одобрение · отговор за външен инструмент · искане от Codex · въпрос по задачата · потвърди акаунта · влязъл е друг акаунт · сесията е с друг акаунт · никой не е влязъл · влизането е отказано · може да плаща друг акаунт или ключ. With more behind it: „(и още 1)“ |
| over | Готово: by itself · Спряна от теб · Прекъсната: by the closing of Project Desk · Спряла: nobody said how |
| failed | Грешка, and the reason when it is a known one: „Грешка: лимитът е достигнат“ |
| closed | Приключила: the conversation or its program ended · Приключила, програмата още работи |
| kept from before | Готово (отпреди) · Спряна от теб (отпреди) · Приключила (отпреди) · Още не се знае. Преди затварянето работеше |

- **„Затворена“ is no word of a mark.** It is for a tab that the user closed, and the window alone has those.
- **„Спряна от теб“** needs a source that says it: Codex, a task that a person stopped, and Claude Code from 2.1.335, or an earlier one in the middle of a tool. Refusing a permission also stops a turn, and Claude Code tells it in the same way. An earlier Claude Code only becomes idle: „Спряла“.
- **`look()`** of a state says how to draw it. It is finer than `class()`: the three turns that were not finished are `Stopped` and only „Готово“ is `Over`; „Не е пускана“ is `NotStarted`. By class these are `Over` and `NotKnown`, as before.

| Group of the overview | Holds |
|---|---|
| Чакат те | Sessions that wait, first those that need a permission |
| Грешки | Sessions and tasks that failed; tasks that the last closing of Project Desk interrupted |
| Готови за преглед | Results of tasks until somebody accepts them; finished conversations until the user has had them in front |
| Работят | Sessions that work |

A notice has two lines: „Example Works“, and under it „Цени: Чака те“, the session and what happened: „… Грешка“, or for an end the word of the mark: „… Готово“, „… Спряла“; and nothing else. Without the name of the session the second line is the word alone. A turn that the user stopped himself changes the mark to „Спряна от теб“ and gives no notice: he knows it. That is the one line `End::Interrupted` in `settle` of `src/overview.rs`; without it such an end is told as any other.

## What the window half must know

```rust
let mut desk = Overview::new();
desk.set_sessions(places);          // all sessions that are not closed; again at each change
desk.set_never_started(numbers);     // those that nobody has ever started; again at each change
desk.set_running(numbers);           // those whose program runs; again at each change
desk.restore(&kept);                // once, what was written down last time
for task in all_tasks { desk.task(&task); }   // from before, so no notice

// What each source says, when it says it:
let heard = desk.claude(session, &change.standing);     // every change of desk-claude-state
let heard = desk.codex(session, &conversation, now);    // every change of a conversation
let heard = desk.account(session, &answer, now);        // every check of the account
let heard = desk.task(&tasks.task(number)?);            // after every change of a task
desk.set_front(Some(session));                          // or None

if heard.changed { /* ask again for what is on the screen */ }
if let Some(notice) = heard.notice { /* show notice.text(name of the project, name of the session), once */ }

desk.mark(session);        // the mark of a session, its words and since when
desk.counts(project);      // .works and .waits apart, and .colour()
desk.entries();            // the overview, in its order
diagnostic(&tasks.queue()?, processes);   // three numbers for the diagnostic view
desk.kept();               // write it down when something changed
```

- **Ask one `Overview` for everything,** and give it the reports one after another, from one place.
- **`set_front`** is the session that the user really sees: chosen, in the project in front, in a window that has the keyboard. When the window is hidden or another program is in front, give `None`; otherwise he gets no notice for that session. It also marks a finished conversation as seen.
- **At a new start of Claude Code** give the first standing too, `NotKnown`. Then the mark says no more what was before.
- **When a process ends** the source must be told as its README says: `ended(ticket)` for Claude Code. Without it a session could stay at "Работи".
- **Codex:** `conversations()` of the panel gives the server, the turn and what waits. It does not say how the last turn ended. Until it does, give `last: None`: the mark then says „Спряла“ and never „Готово“ or „Грешка“, and a finished conversation is not under „Готови за преглед“. It also has to be asked; ask it at each update of the panel. A turn that begins and ends between two questions is not seen.
- **Codex in a terminal, another program and a plain terminal** have no source. Give nothing for them. They are „Още не се знае“, unless a task speaks for them, and „Не е пускана“ until the window takes them out of `set_never_started`. A source that speaks takes its session out by itself.
- **`now`** is in milliseconds since 1970.
- **An entry leads to its place** by `project`, `session` and `task`. The name of the task and its question are in `desk-tasks`, the names of the project and the session in the window. Use `key` for the row, so that the list keeps its place.
- **The order** in a group is by time, the oldest first. It changes only when an entry comes or goes.
- **A press on a notice** leads to `notice.session`. The number is not in the text.
- **A notice that is no longer true** is not taken back by the library. When the mark is no more a wait, the window may remove it.
- **After a restart** `restore` shows what was. What worked or waited is not known, since its program ended with the window. Nothing kept is counted or colours a tab.
- **For a log** `{:?}` of everything here is safe: numbers, states, the name of a tool and one word for an error.

**What it never does:** it does not start, stop, answer or send; it does not ask a source; it does not say that a session works because its process lives.

## Files

| File | Holds |
|---|---|
| `src/mark.rs` | The states of a mark |
| `src/sources.rs` | From the word of each source to a state, and the diagnostic numbers |
| `src/overview.rs` | What outranks what, the counts, the overview, the notices, the restart |
| `src/words.rs` | Every word that is shown |
| `examples/measure.rs` | The measurements |
