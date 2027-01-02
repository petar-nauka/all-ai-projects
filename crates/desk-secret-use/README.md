# desk-secret-use: a session uses a secret and does not see it

A session of Claude Code, Codex or OpenCode runs one command with a key of the user in it:

```text
desk-secret list
desk-secret run --as SHOP_KEY="Ключ за магазина" -- node check.mjs --shop
```

The user sees the whole command in Project Desk and decides. Project Desk starts the command itself, and the session gets what it prints, with `[Ключ за магазина]` in the place of the key, and its code. The secrets are those of [desk-secrets](../desk-secrets/README.md). The reasons for all of it are in the design.

**The limit that matters most.** This keeps a value out of a conversation. It does not lock the store: a program that a session writes runs as the user, and any program of the user can ask Windows to open `secrets.desk`. A password on the store, which the user may set, stops that while it is locked: see below.

## Build and test

In PowerShell, in this folder. Rust 1.101 or newer and the C++ build tools are needed. No library is used that the other parts do not have.

```powershell
cargo test
```

The tests start real programs in real jobs, with made-up values in folders of their own. No Claude Code, no Codex and no real secret takes part. What needs Git Bash, PowerShell or a program of the Store passes without a check where there is none; `cargo test -- --nocapture` then prints `NOT CHECKED`.

To try it by hand, without a window: the stand-in plays Project Desk, one session, and the user, who answers `once`, `session`, `no` or `nobody`. In an empty folder it makes one secret, „Проба“, with a made-up value. **Give it a folder of its own, never the data folder of Project Desk.** Here the command prints the key in six forms, and `[Проба]` stands in the place of each:

```powershell
cargo build
$desk = Resolve-Path target\debug\desk-secret-stand-in.exe
& $desk window "$env:TEMP\desk-trial" . once -- list
& $desk window "$env:TEMP\desk-trial" . once -- run --as K=1 -- $desk say K
```

## Use

```rust
let uses = Uses::start(Setup { store, folder: data, variables, patience: PATIENCE }, window)?;

let word = uses.word()?;                 // before the start of a session
let (name, content) = word.variable();   // goes into its variables
// ... the session is started in its job ...
uses.begin(&word, Session { id, name, project, project_name, folder, first, group })?;   // a full path

uses.answer(question.number, Answer::Once);
uses.end_of(&word);                      // when it has ended; `end(&id)` ends every run of it
```

| The window gives | What it is for |
|---|---|
| `Window::ask`, `Window::tell` | A question to show, and news: a use that began or ended, a question that went away by itself and why, something that was refused. The words are ready, in Bulgarian. Both are called from threads of the library and must come back at once |
| `Group::holds` | Whether a process is in the job of the session, by `IsProcessInJob` |
| `Session::first` | The number of the process that the window started |
| `Setup::variables` | The clean list of variables (`environment::clean`) and nothing of an account |

| Call | |
|---|---|
| `answer`, `stop` | The three answers; „Спри“ |
| `running`, `allowed` | The commands that run now; the secrets that a session may use without a question |
| `take_back` | „Отнеми разрешението“. A command that runs goes on |
| `let_ask_again` | After three questions in a row without a "yes". Also forgets the commands that got a "no" |
| `store_changed` | A key was changed or removed. What a session may use without a question stays only where the key is still for its project |
| `rename` | The session has another name |
| `end_of`, `end` | One run of a session has ended, by its word; all runs with this number. A session that is started again in the same place has two for a moment, and the end of the earlier one is often heard after the start of the later |
| `past_uses` | What is written down, the oldest first |

When `Uses` is let go, every command ends. When Project Desk crashes, Windows ends them.

**What the window has to do itself:** the question does not take the keyboard, its buttons work after a second, and for a long command only after its end was shown. `Question::command` has each argument by itself, so that a space inside one is not taken for the end of it, and marks each word that has letters of two alphabets.

`desk-secret.exe` and `desk-helper.exe` lie in a folder with nothing else, and that folder goes at the end of the PATH of each session.

## Who is believed

1. The word in `PROJECT_DESK_SESSION` says which session asks. It is new at each start and is worth nothing after the end.
2. **Windows says whether the asker belongs to it:** the process at the other end of the pipe must be in the job of the session. It is held open from the first look, so its number cannot go to another, and it is looked at again just before the command starts.
3. **The line of programs from the session to the asker must be whole and have no second client in it.** Claude Code has a service that runs the background sessions of one account. It and all of them are in the job of the session that started it, so a request that comes through it could be anybody's.
4. The project is the one the window knows for the session. A secret of another project gets the same answer as one that is not there. One for all projects can be asked for from each, and its name is in `list` there; the question comes as for any other, and a "yes" until the end is for that session only.


**OpenCode has one second process that is let.** MEASURED with 2.6.7: `opencode acp` starts `opencode serve`, and each command runs under that one (`opencode-pty`, then PowerShell). So the same file may stand once, right after the first program, and nowhere else.

**One question and not two** (`alone.rs`, `Uses::asks_by_itself`). The window answers OpenCode's own questions, so it can leave one out. It does so for a line that Windows PowerShell can read only as one call of `desk-secret`: outside quotes only letters, digits and `-_=./\:+`, no new line, no sign that stands for a quote of PowerShell, no word that PowerShell hands on in another form, and no other file on the `PATH` that is `desk-secret` or begins with `desk-secret.`, whatever its ending: what Windows takes for a program is set by `PATHEXT`, and PowerShell takes more. `list` and `help` then ask nothing. `run` is promised: its question comes also when he allows the same key until the end while the command is on its way. When the key is allowed already, OpenCode's question stays, so that no command runs without one.

## What a session is told

`told(&project, &Gives { secrets, servers, helpers, leads, board, … })` makes the text for the start: the names, addresses and notes of the secrets of this project, the MCP servers that go to it, whether it has helpers, whether it leads and whether it keeps the board. At most 200 signs are ours, 225 where the board is on. A text of the user stands as JSON, with what cannot be seen and `<`, `>`, `` ` `` written by number, so a name cannot end its quotes, begin a line or look like a mark of the client. All of them together have 6,000 signs, and what finds no room is counted. The caller gives it to the client: no file is written in the project. It is no lock: the question before each use is.

## The names in a `.env`

`desk-secret names [FOLDER]` is for a session with a model of another company (`Session::names`), which may not read such a file. It gives the names in each file of the `.env` family of [desk-keys-in-files](../desk-keys-in-files/README.md) that lies in the folder of the project itself, or in one folder of it. Any other session is refused: its client reads the file.

- **What is not surely a name is left out** (`src/names.rs`): what stands in a quote that is open, after a quote about which programs differ, between `BEGIN` and `END`, behind `<<`, after a line without the form; what looks like the end of a key in base64 or base32, or like a key before the `=`. After some of these nothing more of the file is given. The answer always says the same about it, so it does not tell whether, where or how much.
- Not read, and only named: a link, a file with a second name on the disk, one over 1 MB, one that is not UTF-8 or UTF-16 with its mark.
- He is told of each file once in a run, by `News::Named`. There is no question, no line in the record, and no name is kept.
- **The limit:** a password that stands before a `=` in the form of a name is not known from one. And the names go to the company of the model.

## The command

- A bare name is looked for only in the PATH that the window gives, never in the project. The question shows the full path.
- It is started directly, in a job of its own, with an empty input, no window, the variables of the window and the secrets. Not the variables of the asker: a `NODE_OPTIONS` there would change what runs, and the user would not see it.
- `.cmd` and `.bat` go through `cmd.exe`, so `" % ! ^ & | < >` and new lines are refused there.
- **A shell or code in an argument is asked for each time,** also after „До края на сесията“. A text that looks like code counts as code, so now and then a harmless command is asked for once more.
- The question says when a file that stands in the command was changed: each file of the project, and of the others, the program included, those that changed within a day or cannot be read. The hour is the later of the last writing and the last change of any kind, so `touch` does not make a file look old; a program that sets all times on purpose still can.
- Such a file is compared with what it was when the question was asked, by its content up to 64 MB and by size and time above. From then until the end of the command nobody can write in it, rename it or remove it. **That includes the command itself:** it cannot write into a file that it names and that was there before.
- When the command ends, what it started has two seconds for its last output and is then ended too.

## The output

Each value is known as it is, as in JSON, as in an address, in base64 (both alphabets, three shifts) and in hexadecimal, each also in the two-byte text of Windows, and with Cyrillic letters in code pages 1251 and 866. Capital and small letters are the same. Spaces, line ends, zeros and orders for colours in between are skipped.

A run is replaced when it has at least 8 signs and at least half of the form, or 16 signs. A value under 8 signs is refused. Not recognised: a value that is turned round, encrypted, compressed or printed letter by letter with other text in between. What a command sends over the network or writes in a file is not seen.

At most 8 MB go to the session; the rest is counted.

## What is written down

`secret-uses.jsonl` in the data folder: a line before the start and one at the end, and one for each "no", unanswered question and command that did not start after a "yes". When the line before the start cannot be written, nothing is started. Never a value, its length or the output; the command itself passes through the replacing. At 1 MB the file becomes `secret-uses.earlier.jsonl`, and the earlier one goes.

## A helper: `desk-helper`

The second small program gives a task to a cheaper model, by the same pipe and with the same word:

```text
desk-helper list
desk-helper ask --model mimo-v2.6-flash --task task.md
```

The session gives a text and gets a text. **Project Desk sends it itself;** the key goes to the service at the last moment and is in no answer, line or file. What is sent, what it costs and the most for a day are in [desk-helper](../desk-helper/README.md). Here, in `src/uses/helper.rs`, it is looked in this order, and what fails is not sent:

1. The session is one of ours, as for a secret. The window says by `HelperSetup::choices` which models are ticked for its project, with which key, for how much; `None` is no helper.
2. No value from the secrets stands in the task, of any project and in any form that is known here. While they are locked nobody can know that, so nothing goes out.
3. The worst that it can cost fits into the day.
4. He says "yes", unless he has said it until the end for this model and an answer at least so long, or has chosen for the project not to be asked. A question for a helper stands in the same row as one for a secret, and three without a "yes" close both.
5. One of the two places is free. A third task waits, is seen (`HelperNews::Waits`) and can be stopped.
6. All of 1 and 2 once more, whether an earlier permission still holds, and if not he is asked again, how much is left of the plan if he wants that, whether the asker is still there. Then the worst is written down, and it goes.

A value under 8 signs is not looked for, and a password that is not in the store is not known: such a task goes out, and the page says so. A task ends after nine minutes also when nobody reads its answer.

**A task of the user himself** goes the same way without a session and without a question (`src/uses/helper/own.rs`): `Uses::look` says how long it is and the most that it can cost and sends nothing; `Uses::own` is his press, and `Own::answer` waits for the answer, for minutes. 1, 2, 3, 5 and 6 hold for it as for a session, also with a key that asks each time: the press is that answer. In the news and in the record its session is empty. `Uses::stop_own` ends his own and no other: all of them, or the one with the name that it was given (`OwnTask::name`), so „Спри“ on one page does not end what another page has asked.

The page gets `HelperNews`: facts and no sentences. `Uses::answer` and `Uses::stop` are the same for both. An answer is never given on to the window.

## What it protects from

| Yes | No |
|---|---|
| The value in the conversation, in the kept text of a session, in the record | A program that a session writes and that opens the store as the user |
| Another program of the user that asks in the name of a session | A program that puts itself into a process of the session or reads the memory of Project Desk |
| A command that is not the one he read: hidden signs, encoded text, a file that changed meanwhile | What the command does with the value, and other files of the project that it reads |
| A command that stays after the session, the window or a crash | What a command starts through the Task Scheduler, a service or WMI |
| A session that asks again and again | |

What was tried for real, with a stand-in and not at all is in the report.

## While the store is locked with a password

- **He reads first and types after.** The question comes as always. After his "yes" the window asks for the password in the same box and calls `Store::unlock`; only then does it give the answer here. This library asks for no password and holds none.
- **Before that nothing is known of the values,** so what is always looked at before a question is looked at after it: whether a value is long enough, and whether it stands in the command. When he does not open the store, the record holds the program and `…` in the place of its arguments.
- **"Until the end of the session" goes on after the lock.** The value of that one secret is kept in memory that Windows encrypts for this process, together with all that its entry said. When the entry says anything else, or the "yes" is taken back, or the session ends, it is gone. `Uses::staying` gives the numbers, for the page that tells him.
- A command with code in it is asked about each time, and then the password is needed too.

## The MCP servers that the user has added

`mcp.rs` knows what a server is, whether it may be taken and whether it is still what the user has seen. **It starts nothing.** A server is a program with its arguments or an address, for chosen projects and for Claude Code, Codex or both, with at most one key: in a variable of the program, or in a header of the request.

- **Nothing starts that he has not seen whole.** `look` gives the full line and `mark` seals it after his "yes"; `seen` compares before each start: the line, the key, the projects, the program and the files that the line names, by their SHA-256 (a file over 64 MB by its size and the time of its last writing). Both ways: a file that is gone is a change too, because the program could take another in its place.
- **Nothing in the line counts from the folder of a project,** unless he has ticked „Работи в папката на проекта“. A relative path becomes a full one, is shown so and is kept so; with more than one project it is refused, and he writes the full path. A bare name of a program that leads into a project is refused.
- **An interpreter has to name its file** (`script.rs`: node, tsx, ts-node, bun, deno, python, perl, ruby, php, lua), and so does what it loads before that (`node -r`, `--import`, `--env-file`). `node build/server` would run `server.js` or `index.js`, which nobody has looked at. `-m` of Python and a program written in the line are taken; the second is told to him.
- **Only options that are known here to be harmless are taken** before the script or the package, for an interpreter and for what fetches. Any other is refused by its name (`McpTrouble::BadOption`): `npm --prefix D`, `--registry`, `--inspect`, `php -d`. What a folder holds is not run at all (`npm run`, `deno task`: `RunsAFolder`). The same holds before the command of a launcher (`bun --bun x a`): an unknown word there would hide what stands behind it. A program behind another one is read too (`uv run npx a`, `docker run node:20.1.0 npx a`). `corepack`, `mise`, `volta`, `nix` and the like fetch as well and are not read here, so they are refused. How the programs read their options is from their documentation and from memory; it was not tried with uv, bun, deno, pnpm and yarn.
- **A line that leads uv into a folder** (`--directory D`, `--project D`) counts its names from D, is kept with full paths, and `pyproject.toml`, `uv.lock`, `uv.toml` and `.python-version` there and in every folder above are compared too, also one that is not there yet. uv may still fetch what they or the script name; the page says so. When uv writes `uv.lock` itself he has to look once more.
- **In the folder of a project** nothing is fetched, and a key goes there only after a second "yes" (`McpTrouble::KeyInProject`, asked by the bridge): a file that a session has written there can decide what runs. The same when only the program or something in the line lies in a project, be it one for which the server is not (`McpLook::in_a_project`). A link inside a folder of his own that leads to a project is not seen.
- An update of the program itself, Node for example, is a change too: he looks once more at each server that it runs.
- **Not watched:** the files that those files load, and what a server writes in while it works (`.db`, `.sqlite`, `.log`, `.csv`). The page says so.
- **What may be fetched needs an exact version** (`fetch.rs`): `npx`, `npm exec`, `pnpm dlx`, `yarn dlx`, `bunx`, `uvx`, `uv tool run`, `uv run --with`, `pipx run`, `deno run`, `docker run`, `podman run`. Where it comes from is said by the user's own settings (`.npmrc` in his home, `uv.toml`, Docker): they are his, nobody here reads them, and a program with his rights can change them. So can it the store of what npm has fetched before. The packages on which such a package depends are not fixed by that, and the maker of an image can put another under the same tag; a tag is taken, a `@sha256:` rules it out. What stands behind the name of a container (`docker exec`) is read in the same way; what `docker start` and `docker attach` find in it is not seen. Behind a program that is not known here (`dotenvx run -- npx a`) and in the words for a shell of a container a line that names `npx`, `uvx` or another of these is refused. Another program that fetches something is not recognised. Of every shell that stands in a line for a container, and of a program written into it, he is told in red as of one of this computer: what the shell itself is told, like `npm exec -y a`, nobody else reads.
- **An address is `https`,** or `http` on this computer, with no key in it (`address.rs`). What a server at an address does tomorrow nobody here can compare.
- **The mark is sealed by Windows for its user.** It stops a mistake and a simple edit of the database. A program that runs as the user can make such a mark: it is no wall.

### How a session speaks with one

Claude Code gets `--mcp-config` with `desk-mcp.exe` and the number of the server (`ForClaude`), no command, no key and no word. `desk-mcp` asks by the pipe and the word of the session, as `desk-secret` does; the window starts the server and carries what the two say (`src/uses/server.rs`). An address without a key goes to Claude Code as it is; one with a key goes as a program does, and the window asks it (below).

**Codex** gets the same as settings of one start, `-c mcp_servers.<name>.…` (`ForCodex`), with two more: `env_vars` names the variable with the word of the session, because Codex hands a server only a fixed list and what is named, and `default_tools_approval_mode` is `prompt`, so Codex asks before each tool, whatever the server says of it. With full access and no approvals Codex 0.180.0 asks for no tool at all (READ in its source). It writes these settings in no file by its source; the record of a conversation keeps only the name of the server (SEEN on 2027-01-01). They hold no command and no key. A session has only the servers that are ticked for its own program.

**A file of the project cannot take the question away.** Codex merges `.codex/config.toml` of a trusted project with these settings, table by table, and there `mcp_servers.<name>.tools.<tool>.approval_mode = "approve"` wins over the default of the server. So the names end with 8 letters that are new with each start (`StartMark`), and `desk-mcp` has to give back a word that stands in the arguments of this very start (`ForCodex::marks` reads it from there for `Session::marks`, so two starts of one session take nothing from each other): a file that was written before knows neither, and an entry of its own that names our program gets nothing. What a session has seen of itself it can still write there, and that is worth something while the same start goes on: **Codex 0.180.0 reads the file again for a new conversation of the same start, and for the same one after a setting was changed in Codex** (SEEN on 2027-01-01 with the real program and a made-up model; the tool then ran without a question). A conversation in the window has one conversation in a start and never sends what makes Codex read again. A terminal of Codex has `/new`, `/clear`, `/fork` and menus of settings: **the window gives it no server at all.** That one answer for a start would not be enough: after a changed setting Codex kept the connection. When the window cannot say anew what a conversation starts with, it starts without his servers. In a trusted project Codex also starts servers that the project itself names, which have nothing to do with ours. With `approval_policy = "never"` in the user's own settings and no full access Codex refuses every tool without a question.

| Asked at each start of a server | Otherwise |
|---|---|
| The session was started with this server, and the server is for its project | "no such MCP server for this session" |
| Claude Code or Codex itself started `desk-mcp`, and not a command that it runs | It asks the user for each tool. A command that speaks with the server by itself would be asked for nothing |
| The list, the program and the files are what the user has seen. They are held from before the look until the server says its first word | The user is told, and nothing starts |
| `desk-mcp` is our own file, held open by the window since its start and compared by its number on the disk (`OurClient`). A program with the same name is not it | "only the client starts an MCP server" |
| The key: from „Тайни“, or as it was when the session got it, also after the lock. When it is set to be asked for each time, or „Тайни“ is locked, he is asked, once for a server and a session | „Без този сървър“ holds until the session ends |

He is asked when the server starts, and not before the session, when the session starts without a press on „Пусни“: when it comes back by itself, after „Реши пак“ about a `.codex/`, and when he changes who approves. The same when the answer that he gave before the start has become too old.

- **The key** is in the variables of the server and nowhere else. In all that the server prints, its name stands in its place, written so that a message stays valid JSON. A server that writes the key in another form, or in a file, is not stopped by that: it is a program with the rights of the user.
- **The server gets the clean variables of a command,** not those of the session: without its word and without `NODE_OPTIONS`. It has `NoDefaultCurrentDirectoryInExePath`, so `cmd.exe` takes no program from the folder where it runs.
- **It starts in an empty folder of ours** (`room.rs`, `mcp-room` in the data folder): `package.json`, `uv.toml` and `node_modules` stand there with nothing in them, because npm and uv look in the folders above until they find one. It is closed to writing, held while the server runs and looked at before each start. A server that writes beside itself needs a full path in its line, or the tick for the folder of the project.
- **Each server is in a job of its own.** It ends with the client, the session, the window and „Спри“, and at once when he removes or changes it in the list, or when its key is gone, changed or no longer for this project (`Uses::servers_changed`; the session and he are told). When the client says no more, it has 3 seconds to end by itself.
- **At most** 3 of the same server for a session and 120 in all.
- **In the record** is each start with a key and each end, as for a command.
- `Uses::servers` lists those that run and `Uses::serves_session` says for whom a process works: the window is their parent, so no job of a session holds them.

### An address that gets a key

The client speaks with `desk-mcp` by lines, as with a program. The window makes each message a request (`src/uses/address.rs`, the words in `src/mcp/web.rs`, the door in [desk-web](../desk-web/README.md)), puts the key into its header and gives the answer on as a line, without the key. Nothing runs here and no port is open.

- **The key goes to the one address that he has seen.** `https`, or `http` on this computer; Windows checks the certificate. For this computer see below. A redirect is not followed: the client is told where it leads. Before the first message nothing is asked of the address.
- **What stands above for a program holds here too:** who may speak with it, his "yes", the question for the key with the address in it, the record, the most at once. A change of the entry or of the key, „Спри“, the end of the session and the end of the client break an open request.
- **The key is covered** in every message and in every error, also when it comes in pieces: a message is put together first. A key that a server spreads over several messages is not found.
- **Both generations of the protocol.** 2025-06-18: `MCP-Protocol-Version` and `Mcp-Session-Id` as the answer to `initialize` gave them. The number of the session is in memory only and stands in each request, so it does not count on one kept connection; at the end the server is asked to forget it. 2026-07-28: `Mcp-Method`, `Mcp-Name` and the version beside each message, and a cancelled call is the end of its request.
- **Limits.** 32 MB for a message and for an answer; 30 seconds for the name and for the connection, each; 10 minutes without a word and an hour for one answer; 64 requests at once.
- **Who waits is always told:** an address that is not there, does not answer, says no or answers with something else gives an error of the protocol for that message, and the next one is tried again. When the server no longer knows the session, the connection ends with code 1; in the terminal `/mcp` begins a new one.
- **Not there:** what a server sends by itself outside of an answer (the `GET` stream and `subscriptions/listen` kept beyond an hour), a stream taken up again after it broke, `Mcp-Param-…` headers that a tool of the newest version may ask for (such a call is answered with the error of the server), the oldest way with two addresses (HTTP with SSE, 2024-11-05), and a login in the browser: such an address is kept without a key.
- **A key with other than Latin letters** cannot stand in a header and is refused with its reason.

**On this computer no certificate says who listens** (`src/mcp/here.rs`). So the window asks Windows whose the port is, on every address that the request can reach: for `localhost` that is `127.0.0.1`, `::1`, `0.0.0.0` and `::` together, for `127.0.0.1` all but `::1`. When he says "yes" to a server with a key, one program has to listen there; he sees its file, and the mark keeps it. Before each request it is asked again. Nothing is sent when nobody listens, when it is more than one process, when it was started by a session (it is in the job of a session, of a command with a key or of a server), or when its file is another one than he saw. The client gets the reason, and he is told once for a connection. After another program was in the place of his server nothing goes there until a new start, so one that comes and goes has no second try. `localhost` goes to the address that was looked at, under the name that he wrote.

**A Windows service** shows neither its process nor its file to a usual user. It is taken by its name (`win::service_of`) when Windows says that it runs in the session of the services and is a service, or was started by the program of one. Only an administrator adds a service, so no command of a session stands behind it. What `svchost`, WMI or `sshd` have started is not taken, for a user can tell them what to start, and neither is process 4, on which everything through `http.sys` stands. Then the refusal says what to do.

What remains:

- **The file is that of the program and not of the script:** `node.exe` is `node.exe`. Another script that something outside the sessions starts with it on the same port gets the key.
- **A program that a session has started through somebody else,** a scheduled task for example, is in no job of ours and passes for one from outside.
- **Between the look and the connection** there is a moment in which the port can change hands.
- **The parent of a process is known by its number.** When the parent has ended, Windows can give that number to another program. If it falls to the program of a service, a stranger in the session of the services passes for that service. He would need a program there already, and luck.
- **A service is known by its name:** which program it runs, and whether an administrator has changed it since, is not seen.
- **Where Windows names a program that only passes the port on** (WSL and Docker do that) he sees that one, and not what is behind it. Not tried.

Tried against a made-up server on this computer (`tests/address.rs`); no real one, n8n neither.

**When he is asked.** When he presses „Пусни“ himself, before the session starts (`Uses::before_start`): what he said goes into `Session::keys`, and a "no" means that this session goes without the server. For a session that comes back by itself, when the server starts. Then the session gets two variables for that one start: `MCP_TIMEOUT`, a little more than the question stands, and `CLAUDE_CODE_MCP_STARTUP_WAIT_MS`, 30 seconds, so that the first message does not wait longer than before. DOCUMENTED (`env-vars` and `mcp` of code.claude.com, read on 2026-12-31): the first is 30 seconds without it, the second is known since 2.1.274, and a server whose first connection failed is not started again by itself. In the terminal the user starts it from `/mcp`; in a conversation the session has to be started again. Codex has `startup_timeout_sec` for each server, 10 seconds without it.

**What he is told and nothing here prevents.** While a server runs, a program with his rights can read the key out of it. A server that opens a port is open to every program of the computer, the commands of the sessions too. A key that a server prints over several lines is not found in them.

**Tried with the real programs** (`tests/planted.rs`, Windows 11, Node 24.12.0; the package, the registries and the home are made up): npx, `py -m` and a `.cmd` take nothing of what is planted in the project and above our folder. **Not tried:** uv, bun, deno, pnpm, yarn, Docker.

**Not known.** With a real server and a real Claude Code or Codex none of this was tried, the two variables neither; a stand-in plays them.
