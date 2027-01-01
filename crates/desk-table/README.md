# desk-table: one file at which several sessions think

The Rust half of the shared table of Project Desk. A table is one Markdown file in a project. It holds a question of the user's, the rules, who sits, and what each seat wrote in its turn. This library makes the file from a template, prepares the text for a turn, sees on the disk what a seat wrote and whether it changed anything else, and remembers whose turn it is over a restart. It also holds [independent opinions](#independent-opinions), where nobody sees the others. It starts no program and sends no text: its caller acts. It stands on [desk-files](../desk-files/README.md) for every reading and writing in a project.

## Build and test

In PowerShell, in this folder. Rust 1.101 or newer and the C++ build tools are needed.

```powershell
cargo test
```

## The file

`shared-tables/2026-12-27-1805.md` in the folder of the project. A second table of the same minute gets `-2`.

- **The folder has a name in Latin letters** because its path stands in the text for each seat, goes through terminals, and is shown by Git, which writes Cyrillic names as numbers unless it is set up otherwise. No project is likely to have this name already. It is the constant `FOLDER` in `src/words.rs`.
- **The name of the file holds no word of the question,** so a list of files gives nothing away.

```markdown
# Маса: Откъде да започнем?

Започната на … Прави я Петър, а файлът се води от Project Desk.

## Въпрос
## Правила
## Кой седи на масата

- Водеща · Claude Code · Служебен · Anthropic

## Ход 1 · Водеща
…
Край на ход 1.

## Петър · 27 декември 2026, 18:20
## Масата е затворена
```

These headings belong to the table. The program writes at the end of the file and nowhere else, and keeps the line ends of the file. The words of the template and of the text for a turn are in `src/words.rs`.

**The language.** A table is written in the language that the page has when it is begun, and stays in it to its end, also when the page is changed: the headings, the dates, and all that goes to a seat. Which one it is, is read from its first line. The signs that are read again stand in `src/marks.rs`, in both languages, and are never changed for a better word. A heading of the other language is only a line. The line that ends a turn is taken in either language. An English table is not seen by a program older than 0.5.0.

**The name of the owner** is in the third line and in the headings of the lines that the owner writes. By it those headings are known, so a table keeps the name it was begun with, whatever is chosen later: it is read from the file each time. `rename` chooses the name for the next tables. Until then it is the one given to `open`; but whoever has tables that were begun here before a name could be chosen gets the name of the newest one. A table that only came with a project gives no name.

## A turn

1. `prepare` gives the whole text for the seat and the version of the file that it speaks of. Nothing is written.
2. `give`, with that version, writes the heading of the turn. A file that changed meanwhile is refused.
3. The caller puts the text into the session, and says so with `handed`.
4. `look` compares the file with what it was. The part of the seat is everything after the heading of its turn. The turn ends when the line `Край на ход N.` or `End of turn N.` stands there and nothing else has changed.
5. Everything else that changed is in `strayed`, with its section and line. So is a heading like those of the table in the part of a seat, by which it could speak in the name of another. **Nothing is put back.** The table takes no turn until `seen`.

| When a turn does not end so | Call |
|---|---|
| The seat has written and forgot the line for the end | `take` |
| It does not answer | `stop`, which writes that under its heading |
| It cannot change files (`Session::writes` is `false`) | `answer`, with what it said in its session |
| The text did not get into the session | `prepare` and `give` again: the same number, and no second heading |

## Two makers

A table whose seats have models of different makers takes no turn until `allow(project, true)`. A maker that is not known counts as another one. It is asked again at every turn, so `allow(project, false)` stops such a table too.

## Independent opinions

One question to 2 to 8 at once, sessions or models that are asked once. It uses no file of the project: a table is read by every seat, so nobody there answers alone.

1. `opinions_text` gives the text to be read before it goes. It is one for all, and says of no other that it is asked.
2. `begin_opinions` writes down whom the question is for. Then, for each, `ask_for_opinion` gives the text once: it is kept as "on its way" before the caller has it, so a second press and a restart find it there. `opinion_given` keeps the turn by which the answer will be known. For one that has ended meanwhile it is no error, since an answer can be faster: before a model is paid, look in the view that comes after it whether this one still stands as `asked`.
3. `opinion_answered` or `opinion_ended` for each. **Until the last has ended `look_at_opinions` gives no word of an answer,** only who has answered. After that nothing is added.
4. Then the letters are drawn by lot and kept. The names of programs, makers, models, accounts and sessions are covered (`src/cover.rs`) until `choose_opinion` or `show_names`, which is for good.
5. `ask_to_compare` gives the text for whoever compares: the answers with letters and covered names, each line quoted. Here `allow` counts as at a table, and a model of a service is another place than the program of the same maker: what a session wrote, with what it quotes of the project, goes there. The caller gives each comparison a new name (`mark`), and `comparison_given`, `compared` and `comparison_ended` say which one they mean, so what comes of an earlier one is refused. `compared` takes its answer. When it has the four parts, `look_at_opinions` gives them with every quotation looked up in the answer it names; when it has not, only the text.
6. `write_opinions` makes a new file in `shared-tables`, as the page shows it at that moment.

**Not covered:** a name that stands in the question itself, since the answers would then say nothing (`uncovered` names it for the page); a session or an account whose name is one plain word, like „Търсене“; a place on the disk, like `CLAUDE.md`. A manner of writing cannot be covered at all.

**A quotation that is found** says only that these words stand there. It does not say that the conclusion is right.

**After a restart** a model that was asked is `Lost`: it may have answered, and that may have been paid. One that was not asked yet is `NotAsked`. A session keeps its turn, and its answer can still be read.

**Not told apart:** the same question a second time in one session of Codex. If Codex did not keep the last message because it was ended in that moment, the earlier message with the same words is taken for it, and its old answer with it.

**On the disk:** `opinions/<number>.sealed` beside `tables.json`, encrypted by Windows for the user who is logged in. Any program that runs as this user can open it; a search through files finds nothing. With `keep_opinions(false)` they live only as long as the program, and what was written before is removed. One that does not open is left there and counted by `unread_opinions`. What an answer has cost or brought is not thrown away when the disk refuses: it stays in memory and the caller gets the error.

## What is kept

Of the tables: `tables.json`, in the folder that the caller gives: the choice about makers for each project, the session of each seat, whose turn it is, and one number for each line of a table (the first 8 bytes of its SHA-256). Also the name for the next table, when one was chosen. No text and no question. A short line that is easy to guess could be recognised by its number. If the file is damaged it is put aside as `tables.damaged.json`, and nothing is allowed until the user allows it again.

A table that came from another computer, or whose data was lost, is taken as it is. Its seats have no session until `assign` gives them one of the same program, account and maker.

## Limits

- A file over 2 MB, or not in UTF-8, is refused.
- From 40,000 signs, about 22 pages, a table is long (`LONG`). Every seat reads the whole of it at every turn. Claude Code reads up to 25,000 tokens of a file at once; that Bulgarian takes about 2 signs for a token is an estimate and was not measured.
- News for a turn (what was written since the last turn of that seat) are offered up to 10,000 signs.
- While a turn is awaited, everything after its heading is its part. A line that the user or another program adds there by hand counts as written by the seat.
- **What a seat does to other files of the project is not seen here.** The rules forbid it, and only the settings of its own program can prevent it.
