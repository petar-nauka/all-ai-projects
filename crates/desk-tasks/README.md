# desk-tasks: the tasks, their states and the queue

The Rust half of the lead session of Project Desk. It reads what a lead session proposes, keeps the tasks that the user approved, says which may start and why the others wait, takes the results, and remembers all of it over a restart. It starts no program, sends no text and opens no file of a project: it decides and remembers, and its caller acts. There is no window here, and nothing depends on `project-desk/app/`.

## Build and test

In PowerShell, in this folder. Rust 1.101 or newer and the C++ build tools are needed.

```powershell
cargo test
```

The tests take 3 to 5 seconds and start no program of their own. The times and the size of the database are measured with `cargo run --release --example measure`. `cargo` writes into `target/`, which can be deleted at any time.

## The form of a proposal

A lead session is asked to write its proposal like this. The form may stand in the middle of an answer; what is around it is not read.

```text
=== ЗАДАЧИ ===
Задача: Каталог
Цел: Прочети тестовия експорт и подготви представителни заявки.
  Включи точни номера, модели с тире и грешки.
Резултат: Списък с очаквани продуктови номера
Приемане: Има поне 20 заявки

Задача: Класиране
Цел: Промени само логиката за класиране.
Резултат: Разлики в кода и засегнати файлове
Файл: src/search
Зависи от: Каталог
Зависи от: #7
Приемане: Променени са само файлове в src/search
=== КРАЙ ===
```

| Line | How many | What it is |
|---|---|---|
| `Задача:` | one, first | A short name, different from the others |
| `Цел:`, `Резултат:` | one each | What to do, and what to give back. A line that begins with two spaces carries it on |
| `Файл:` | none or more | What may be changed: a name inside the project, a folder for all that is in it, `.` for everything. None: the task only reads |
| `Зависи от:` | none or more | The name of another task of this proposal, or `#7` for the task with that number |
| `Приемане:` | one or more | A condition by which the result is accepted |

The same in English:

```text
=== TASKS ===
Task: Ranking
Goal: Change only the logic of the ranking.
Result: Differences in the code and the files changed
File: src/search
Depends on: Catalogue
Accepted when: Only files in src/search are changed
=== END ===
```

It is asked for in the language of the page. Both are always read, also mixed in one proposal: the page may be changed between the request and the answer.

The words are exact, the large letters too. Any other line, a decoration such as `**Цел:**`, a second goal, a missing end, a circle, a path that leaves the project or a hidden sign is a `Problem` with its line. Nothing is guessed. A text over 256 KB is not read. It is lines and not JSON because a path of Windows has slashes that JSON would need doubled, and because every line has a number to point at.

## What the window half must know

The calls in the order in which the window uses them, for the example of the plan (lines 101 to 112). `project` and `session` are the numbers that the window has for them.

```rust
// When Project Desk starts, in its data folder. What was in work is marked as interrupted.
let tasks = Tasks::open(data_folder)?;
// For each project, and again when its folder or its lead session changes.
tasks.set_project(project, real_folder, Some(lead_session))?;

// The user gives the goal to the lead session: a task like any other, by itself.
tasks.approve(&key, project, By::Person, &[goal])?;

// "Създай задачи": the answer, or the part that the user marked.
let preview = desk_tasks::read(text);    // drafts and problems; nothing is stored
let key = tasks.new_key()?;              // once for each preview
// The user changes the drafts. After each change, what an approval would refuse:
let problems = tasks.check(project, &drafts)?;   // nothing is stored
// He chooses a session and an account for each. Then, on his press:
let approved = tasks.approve(&key, project, By::Session(lead_session), &orders)?;

// After each change below: what is in work, what waits and why, what may start.
let queue = tasks.queue()?;
for number in queue.may_start {
    if let Take::Taken(run) = tasks.take(number)? {
        // Only here does the text go to the session. If it does not: tasks.give_back(run).
    }
}

// What the client says about the session that has the task:
tasks.works(run)?;                       // it works
tasks.asks(run, "Да ги показвам ли отделно?")?;  // it waits for the user
tasks.steps_aside(run)?;                 // the lead's turn is over, and it waits for results
tasks.failed(run, "rate_limit")?;
// What the window has seen the session do, with the files as they are just after it:
tasks.wrote(project, Some(session), turn, at, &paths)?;  // None: the user, in the editor
tasks.ran(run, &ran, &files)?;           // a command ended, well or badly

// "Към водещата": the text that was chosen, the changed files, what the session says of each condition.
tasks.result(run, &outcome)?;
tasks.task(number)?.gaps();              // what is missing before it can be done
tasks.prove(number, &proof, &files)?;    // the user has checked a condition, with the files as they are
tasks.prove_by(number, 0, &ran, &then, &files)?;  // he says that a command which was seen is the check
tasks.checked(number)?;                  // the last check of each condition, with its files
tasks.prove_again(number, &checks, &files)?;  // he has looked at what was changed since
tasks.accept(number, By::Person)?;       // only this makes it done

// Only on the user's press:
tasks.stop(number)?;                     // after the window has stopped the work itself
tasks.again(number, Some(&other_worker), "Опитай с другия акаунт")?;

// What he has typed and not pressed yet, as it changes; and once after a start:
tasks.keep_unapproved(project, &proposal)?;  // the text, and the drafts with his corrections
tasks.unapproved(project)?;                  // with the time at which it was kept
tasks.drop_unapproved(project)?;             // he emptied the field
tasks.keep_unsaved(run, &result)?;           // also `unsaved(number)`, `drop_unsaved(number)`
tasks.tell_lead(run)?;                       // the lead session was given the result: `told_lead`
```

- **`run` is one attempt.** Keep it beside the session. A report about an earlier attempt gives `Heard::Late` and changes nothing.
- **`Taken` is said once.** For the same task a second time comes `Known`, and nothing is to be sent.
- **Handed over is not in work.** After `take` the task has its place and still says `Queued`, with `handed`. For a session in a terminal the user presses Enter himself, and that can take long. It becomes `Working` when the client says so.
- **After a restart** no session lives, so whatever was in work is `Interrupted` with the cause `Restart`: also a task that waited for the user, which keeps its question, and one that was handed over and had not begun. It takes a result that is found in the conversation, or `again`. This happens in `open` and nowhere else: a task that waits while the program runs is not touched.
- **What is not pressed yet goes only by a press.** `approve` takes the proposal of its project away in the same transaction that makes the tasks, and `result` the unsaved result, so neither can come back after a sudden end. A proposal whose key is approved already is not kept again. `again` and `erase` take the unsaved result of the task away, a removed project all of it. The library removes nothing by age.
- **One keeping is one transaction,** with `synchronous=FULL`: after a sudden end the last whole one is there, never a half. What is over 2 MB is refused.
- **`take` does not hold to the order of `may_start`,** so the user can put a task first. It holds to every other rule.
- **`task.outside()`** names changed files that the task was not allowed to change. It does not stop `accept`: show it beside the result.
- **What a session says of its own work fills no condition.** It is in `outcome.proofs`. A condition is filled by a check of the user (`Kind::Own`) or by a command that was seen to end well (`Kind::Seen`); the last of them decides, so a command that ends badly later empties it again. One from before form 3 (`Kind::Before`) fills none: it may be only the word of the session.
- **A command is a check by itself only when the condition names it:** the one text between back quotes, `command_of`, is the whole command, and it ran in the folder of the project. When it may have run in another one (`Ran::sure` is false; the caller knows it), it can only take away: a bad end counts, a good one does not. For a task on a copy of its own none counts by itself: nobody says where the copy is. Any other is a check only by the user's word, `prove_by`, and not when the same command ended badly after it; one that ends badly later in the same folder takes its place. That a command ended well says nothing of what it tried.
- **The files of a command are those that were there before it began.** One that was written or came to its place while it ran, or later, counts as one that came after the check: `at_the_run`. A copy keeps the hour of its writing, so the hour at which the file was made is asked too. A file that was renamed, or whose content was replaced with an old hour, is not noticed. After `result` the caller gives the others that the result names to `complete_seen`.
- **A result with another text** takes away what he has checked himself, because nobody has read that one, and leaves the commands. Another list of files takes nothing away: each check knows its own.
- **Only the commands that are checks are on the disk,** none over 2000 signs. A command can have a password in it, so `ran` writes down only one that a condition names, and `prove_by` the one that he chose. `again` and `erase` take them away.
- **What the user last had before him** is in `last_files`: the files as they were when the result was first saved, then as at each check of his. The caller compares with them before it takes his word, so that he does not speak for files that he has not seen. Saving the result once more changes nothing there.
- **What a session does after its result belongs to the last task that waits for the user,** when it has none in work: `of_turn`, one rule for the commands and for the written files.
- **`writes` tells who was seen to write a file last,** nothing more: a program that a session starts writes without anybody seeing it.
- **The library opens no file of a project.** The caller gives a `FileState` for each: size, hour and a sum of the content, `Gone`, or `Unfollowed` when nothing can be known. `Content::is_same` compares two: the same content is the same file, whatever its hour.
- **`Tasks` can be shared between threads.** A second `Tasks::open` on the same folder waits 1.5 seconds and gives `InUse`.
- **For a log use `{:?}` of a `Task`:** numbers and states, no text. Do not write a `Draft` or an `Outcome` into a log. `Unapproved` and `Unsaved` have no `Debug`.
- **`erase(number)`** removes the texts of a finished task from the database. It does not remove them from the copies in `tasks-copies/`, nor at once from `tasks.sqlite-wal`, which SQLite writes over later and removes at a usual closing. The same holds for a proposal or a result that is taken away.

## Files

| Path | Holds |
|---|---|
| `src/form.rs` | The form of a proposal, and the checks of a draft |
| `src/files.rs` | When two names are the same place on Windows |
| `src/queue.rs` | What may start and why the others wait |
| `src/tasks.rs` | The calls, and what can happen to a task |
| `src/checks.rs` | What vouches for a condition, and the files as they were then |
| `src/seen.rs` | The commands and the written files that were seen, and when a command is a check |
| `src/kept.rs` | What the user has typed and not pressed yet |
| `src/store.rs` | The database, its numbered forms, and the copy before a form changes |
| `examples/measure.rs` | The measurements |

The database is `tasks.sqlite`, with its copies in `tasks-copies/`. A form that was given to the user is never edited: a new change is added after it in `CHANGES`.

| Form | What it added |
|---|---|
| 1 | Projects, tasks, their files, conditions, proofs and what they depend on |
| 2 (2026-12-28) | `unapproved`: one row for a project, with its proposal that is not approved. `unsaved`: one row for a task, with its result that is not saved. `tasks.told_lead`: when the lead session was given the result |
| 3 | `checks` and `check_files`: what vouches for a condition and the files as they were. `runs` and `run_files`: the commands that are checks, and the files just after each. `last_files`: the files as the user last had them before him. `writes`: who was seen to write a file last. `tasks.began`: when it was last taken. `tasks.unfollowed`: he does not want to hear of its files |

A database of an earlier form is brought forward when it is opened, after a copy in `tasks-copies/`; nothing in it is lost. The proofs that were in the results of form 2 become checks of the kind `Before`: nobody knows who made them, when, or for which files, so in a task under review they fill no condition until the user says so himself. What is done stays done. A program that was built before a form answers `Newer` and does not open it. The way back is the copy, put in the place of `tasks.sqlite` without its `-wal` and `-shm`; what was done in the tasks since then is lost.
