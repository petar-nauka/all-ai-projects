# desk-parcel: a project in one file

A project of Project Desk goes out into one file, is checked, and comes in again: on this computer after a loss, or on another one that may have the project already. The file is an ordinary ZIP, so a double click shows what is in it without Project Desk. It can be locked with a password. The design, with the words that the user sees, is in design.md.

This library has no window, starts no program and opens no database. It gets the rows of a project as a list, and gives a list back through the trait `Rows`.

## Build and test

In PowerShell, in this folder. Rust 1.101 or newer and the C++ build tools are needed. The tests also start Git, Windows PowerShell, Python (`py`), 7-Zip (`C:\Program Files\7-Zip\7z.exe`) and the `tar.exe` of Windows, and only on folders that they make themselves.

```powershell
cargo test
```

How long it takes with 14,000 files, open and locked (about 2 GB in the folder for temporary files):

```powershell
cargo test --release --test measure -- --ignored --nocapture
```

## The calls

| Call | What it does |
|---|---|
| `Parcels::new(data, computer, program)` | The data folder, the name of the computer in Windows, the version of Project Desk |
| `count(folder)` | What is in the folder of the project: the files, what programs make again, what looks like a key, the histories of Git, and what stays out and why. Nothing is opened |
| `kept(project, &rows)` | How many texts, pictures and drafts the sessions have kept, and how large. They go into every file, so they are a part of the size that he sees before he saves |
| `records(folder, &rows, accounts, &homes)` | How many records of Claude Code go, and how large, when he set their tick. It opens the folders of the accounts, so it is asked only after that. `Size::and` adds it to `kept` |
| `most(&count, kept, &rows, locked)` | How long the file will be at most, for „най-много“ before he saves. `count` is what goes, by `chosen(&choice)`. `save` asks for the same room on the disk. Nothing is counted as packed, so the file is shorter, often by much |
| `save(&Save, to)` | Writes the file beside its place, reads it back from the disk itself, and only then gives it its name. A name that is taken gets a number |
| `check(file)` | Reads every part and compares it with its sum. Touches no data of the program. `Refused::Locked`: the file has a password, ask him for it |
| `check_with(file, &password)` | The same for a locked file. `Refused::WrongPassword`: ask again; nothing was written |
| `find(&parcel, projects)` | Whether the project is here already, by its mark. Nothing: ask the user |
| `common(&parcel, &here, &differences)` | What the project in the file and the one here have in common: how many files are the same, how many there are on each side, whether a history of Git has a common record, whether they are known as one. `are_strangers()`: nothing, or almost nothing: fewer than three files are the same and they are not more than half of the smaller side, or they are under a tenth of it. Empty files and those that many projects share, such as `LICENSE` and `.gitignore`, do not count. For the case in which the user himself says „Същият е“ |
| `made_here(&parcel)` | Whether this computer made the file: only there the programs still know its conversations |
| `compare(&parcel, &here)` | Every difference, with what is proposed for it. `take` is empty where the user has to choose; `ways()` says what he may choose |
| `bring(&parcel, &here, &differences, accounts, rows)` | Takes what was chosen. An account of the file is one of here when the program and the name are the same; upper and lower case do not count. It answers how many files, sessions, histories and unsaved texts came, and how many things went from here because he chose so |
| `resume(rows)` | **At each start, before the projects are shown.** Finishes or undoes a bringing that was cut. `Refused::NoFolder`: the disk of that project is away, and the next start tries again |
| `drafts_go(project)` | Each draft on the disk, and whether it goes into a file: `Always`, `WithTick` when it looks like a key, `Never` when it is a login. `save` goes by the same rule |
| `replaced_before()` | The newest ZIP with what was replaced of a project; one with texts only when there is no other |
| `remove_replaced_texts(data)` | Deletes the replaced texts of the sessions, in all projects. The files, the histories and the drafts stay |
| `waits()` | The name and the folder of the project whose bringing was cut and is not over, for the question to him |
| `forget()` | Gives such a bringing up, when the user removed the folder himself |

Each long call tells how far it is, and stops when the answer is `false`. `bring` stops only in its first half; after that it goes to the end. `Refused` is an error in the Bulgarian words for the user.

For a password:

| Call | What it does |
|---|---|
| `Password::new(text)` | Takes the text over |
| `password.good()` | Whether a file may be locked with it. `save` asks it too, before anything is written |
| `Password::made_up()` | One of 16 signs in four groups, without those that are taken for one another. `expose()` gives its text, to be shown to him once |
| `Save { password: Some(&password), .. }` | The file is locked. `None`: the file has the form that it had before there were passwords |
| `locked_file_name(when)` | The name to propose. It does not say which project it is, because everybody can read the name |

The parcel that `check_with` gives holds the key of its file, so `find`, `compare` and `bring` need no password. The key is wiped when the parcel is let go.

## What never goes out

The fields are a fixed list, in `src/form.rs`; a test fails when one is added. Not in the file: logins, confirmed accounts, emails of the confirmed accounts in kept texts, other projects, `secrets.desk`, full paths of the project. The tables of „Маса“ lie in the folder of the project and go with its files; which session sits where, whose turn it is and the line that was not sent stay out, and on the other computer he gives the seats their sessions again. `.credentials.json` and `auth.json` stay out also when somebody asks for them. What looks like a key goes only with its own tick.

**What the library cannot take out:** names and emails in the commits of a Git history, a key that was once committed, a full path or a secret that a program printed in a terminal.

## The records of Claude Code

Claude Code keeps each conversation in a file of its own, `projects/<folder>/<number>.jsonl` in the folder of the account. With it the same conversation goes on on another computer. It holds everything that the session has read, also passwords and keys that it saw. So it goes only when `Save::records` names the folders of the accounts, which the program fills after a tick that is off each time.

**Out.** One file for each session of Claude Code whose number is a UUID, and only from the account of that session. First the folder of the project itself, by the name that Claude Code gives it; without a record there, the one record with this name in `projects/*`. Two of them, a symbolic link or a junction, or a folder with that name: none. A hard link cannot be told from the file itself. Nothing else in the account is opened. A session that works writes meanwhile: the record goes as it was when it was opened, down to its last whole line. One that does not open is named by its session, as a file that does not open is; `Save::without_unread` goes on without them. `Saved::no_record` names the sessions whose record was not found.

**In.** Into the folder of the account that he chose for the session, under the name that Claude Code gives to the folder of the project here, with the hour of now, since Claude Code deletes old ones. Nothing is written when the number is anywhere in that account already, when the session has a conversation of its own here, when two sessions have one number, or when the number is no UUID in small letters. Then the session comes as without a record, and `Brought::without` names it. The record gets its place before the database is written; an end before that takes it back, with the folders that were made for it, and so does `forget`. When the program ended while the database was writing, `forget` leaves the record: a row may have its number.

**What comes with the conversation.** By the official pages (read on 31 December 2026) a conversation that is resumed in a terminal has again its permission mode, also `auto` when the account may, but not `bypassPermissions`; a goal that was still active; and its scheduled tasks. For a file of another person that is more than a text. So a session whose record came with a file gets the way „Разговор“, which asks the person, and its number goes into `carried/came.json`. Whoever starts it in a terminal asks `came(data, number)` first: nothing, or whether it was heard in a terminal here already (`came_and_started` notes that). `any_came(data)` says the same of a start without a number, where the list of Claude Code may offer one of them. It holds also for a file that says that this computer made it: its mark goes out in every file that he gives, so whoever has one can write it. The price: his own conversation, brought back where its record was gone, begins in „Разговор“ too. For the same reason who approved is never taken from the text of a conversation in a file. When the list is gone, damaged or does not open, every conversation counts as one that came, until it begins here (`began_here`). That a list was made is said by `records-came.txt` in the data folder; without both no record ever came, as in the data of an earlier version, and all conversations are his own. The window then gives `--permission-mode`, which by the same page wins over the mode of the record, and at the first start `CLAUDE_CODE_DISABLE_CRON`. A goal cannot be left out by anything documented, and the page says so before the taking. The record itself is not changed. All this holds in the program only: with `claude --resume` or `--continue` in a plain terminal, or `/resume` inside another conversation, what stands in the record holds. An earlier version of the program does not know the list either.

**What is not known.** The name of the folder is the documented one: every sign that is no Latin letter and no digit becomes `-`. For Cyrillic and for paths over 200 signs the documentation does not say it. Emails are not taken out of a record, unlike those in a kept text: a changed record may not open.

## A locked file

It is a ZIP of two parts:

| Part | Holds |
|---|---|
| `README.txt` | Open words in Bulgarian: what this is, and how it is opened, also without Project Desk. The name is in Latin letters because `tar.exe` ends with an error on another |
| `project.zip` | The whole usual file, locked with AES-256 in the form of WinZip, AE-2 ([its description](https://www.winzip.com/en/support/aes-encryption/), version 1.04) |

**What can be read without the password:** that it is a locked file of Project Desk, when it was made, how long it is, and its own name. Not the project, not the names or the number of its files and sessions.

**The key.** The form fixes how it is made: PBKDF2 with HMAC-SHA1 and 1,000 rounds. That is little today, so the length of the password has to hold: at least 12 signs. Only Latin letters, digits and signs, because 7-Zip and `tar.exe` did not open one in Cyrillic; and at most 99, because 7-Zip 25.01 calls a longer one wrong. The salt is new for every file and comes from `BCryptGenRandom`.

**Three sums** stand in the comment at the end of the file, `Project Desk locked 1 <known> <rest> <own>`:

- `known` tells the right password for certain, where the two bytes of the form are wrong once in 65,536. It is an HMAC-SHA256, cut to 16 bytes, whose key is bytes 32 to 64 of what PBKDF2 gave; the password itself is not in it. Who tries passwords has to run the slow rounds three times for these bytes, and once for the two bytes of the form. So `known` gives them nothing cheaper than the form already does.
- `rest` is one more with the same key, over the list of parts and the open words.
- `own` needs no password: it says whether the bytes by which a password is judged are whole. So a wrong password and a damaged file are told apart.

**Nothing in `project.zip` is believed before its own sum fits.** `check_with` reads all of it once for that sum, and again for the usual checks, which are as strict as for an open file. `bring` compares the sum once more, because the file may have changed since.

**Written forward only.** Two different texts locked at one place with one key would tell both. So a file of up to 8 MiB (`SMALL`) is packed in memory. A larger one is read twice, first for its length and its sum; when it changed between the two readings, the saving is begun anew and the file is named in `NotRead`, as one that did not open.

**What is not locked:**

- The undo files in `replaced/`. They lie on the same disk as the open project, and undoing must not hang on a password that may be forgotten.
- What waits in `.desk-parcel-<tag>` and `carried/going-<tag>` while a project comes in. So the next start finishes or undoes it without a password.

**The password** is in no error, no `Debug` and no file. Its memory and that of the key are wiped when they are let go. What the page, Tauri or Windows copied on the way here is not reached by that.

## What is refused

Every name in the file must be one that Windows reads as it is written: no `..`, no drive, no `a.txt:b`, no `CON`, no dot or blank at the end, no two names that differ only in case. Of a `.git` only a fixed list comes in, and of its `config` only settings that start nothing. Hooks do not travel; those that are here stay. Nothing is written behind a link.

Of a kept conversation the first line must open here as an object; else a panel could read as a conversation what this library took for something else. Who approved in it is never taken: that is chosen on this computer, whichever computer the file says that it is from.

## How it comes in

1. The room is counted on each disk.
2. The new things are unpacked under other names: files and histories in `.desk-parcel-<tag>` in the project, texts in `carried/going-<tag>` in the data folder.
3. What will be replaced goes into a ZIP and is read back: files, histories and drafts into one in `replaced/`, the texts of the sessions into another in `replaced/texts/`. Each holds a page that says how a file is put back and what can only be read. Nothing there is deleted by itself.
4. The database gets its rows in one transaction.
5. The names change, one by one. Something that is not as the user saw it when he chose stays and is named in `stayed`; the same file proposes it again. So does a new thing that vanished while it waited, for example into the quarantine of an antivirus: it is never counted as taken.

`carried/going.json` says which step it is. Up to the third step an end undoes everything; after it the next start finishes it. When the database does not open at that start, nothing is done until it does.

## The number of a conversation

Claude Code and Codex know a conversation by its number, each for one computer and one account. The number stands in the row of the session and in its kept text. From the file it is taken only when this computer made the file and the account of the file is the same one here. Otherwise:

- a session that is here already keeps its own number, also in the text that it takes from the file;
- a new session has none in its row, and an empty one in its text (`open.id`), without `handed`.

One exception: a session whose record of Claude Code came has the number of that record, and the line at the end of its text says `whole`: Claude Code remembers all that stands above it.

So a text with an empty number is a conversation that no program here remembers. Whoever shows it says so, asks no program for it, and begins a new conversation with the next message. The person can give that conversation the text: [above.rs](../../panels/talk/core/src/above.rs). For it nothing more is in the file.

In both cases a line is written at the end of the text: here it went to another computer. In a conversation it is an entry `brought`, with `knows` when this computer has a number of its own; in a terminal the words of `WENT` in `src/texts.rs`. The panels show it, let nothing above it go at a new start, and do not use the number in the text while nothing stands below the line. The line is no difference between two computers: `stands` does not count it at the end of a text.

## What the data folder keeps

| Path | Holds |
|---|---|
| `carried/computer.json` | The mark of this computer |
| `carried/came.json`, `records-came.txt` | The numbers of the conversations of Claude Code whose record came with a file, and that there is such a list |
| `carried/project-N/line.json` | The mark of the project and of its sessions, and the numbers of the files made and taken here |
| `carried/project-N/<number>.json` | How the project stood in one of the last 20 files: sums, no contents |
| `replaced/` | What was replaced of the projects: files, histories, drafts |
| `replaced/texts/` | The replaced texts of sessions. `remove_replaced_texts` deletes them and nothing else |

What is newer here and what there is told by the last file that both computers know. Without such a file every difference is asked.

**The mark of a project that was here before is changed only when something came into it.** Who compares two projects and goes back leaves both as they were: otherwise a wrong „Същият е“ would make the next file go into the wrong project without a question.

## Where things are

| File | Holds |
|---|---|
| `src/form.rs`, `src/refused.rs` | The form of the file, and why something is refused |
| `src/zip.rs` | The frame of the ZIP, with ZIP64. The reader takes only what this writer writes |
| `src/names.rs`, `src/config.rs`, `src/git.rs`, `src/texts.rs` | What may travel: names, settings of Git, histories, kept texts |
| `src/cipher.rs`, `src/lock.rs` | The password, its key and the calls to Windows (CNG); the locked file |
| `src/look.rs`, `src/out.rs`, `src/check.rs` | Counting, saving, checking |
| `src/carried.rs`, `src/compare.rs`, `src/common.rs` | What is remembered, the comparison, and what two projects have in common |
| `src/replaced.rs` | What was replaced: the two ZIPs, their words, and deleting the texts |
| `src/records.rs`, `src/came.rs` | The records of Claude Code: where one lies, how it is read, and which came with a file |
| `src/bring.rs` | The calls for bringing in, and what the database gets |
| `src/wanted.rs`, `src/prepare.rs`, `src/place.rs` | Its three parts: what comes, unpacking and keeping, giving the names |
| `src/going.rs`, `src/disk.rs` | The journal of a bringing, and the disk |
| `tests/common/` | Two made-up computers, with a list in memory in the place of the database |
