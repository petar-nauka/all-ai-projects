# desk-opencode: a conversation with OpenCode that asks first

Starts `opencode acp` for one project and one paid model, behind a [relay of ours](../desk-relay/README.md), and gives every question for permission to the program that uses it. It has no window and depends on nothing in `project-desk/app/`. **Only for OpenCode 2.6.7:** another version is ended before a conversation is opened, since it can drop a setting that it does not know.

## Use

```rust
let (talk, events) = OpenCode::open(start, &Open::New)?;   // or Open::Again(number)
talk.send("...")?;
for event in events {
    match event {
        Event::Permission(asked) => { /* show it; later talk.answer(asked.id, yes) */ }
        Event::Works(works) => { /* also after the turn: see below */ }
        Event::Count(count) => { /* the cost so far, by the relay */ }
        Event::Managed(place) => { /* other settings came, and it was ended: see below */ }
        Event::Strayed => { /* it began a conversation that nobody sees, and was ended */ }
        Event::Held(why) => { /* the relay did not let a call through: see below */ }
        _ => {}
    }
}
```

| Call | What it does |
|---|---|
| `open` | Starts the relay and OpenCode. Asks nothing of the model. 2.5 to 7 seconds seen, once 14; again after a stop up to 22 on a loaded computer. Give `patience` at least 60 |
| `send` | A message. One turn at a time. After a stop it starts OpenCode again first |
| `answer` | The answer of a person, for this once. By the way of OpenCode a no ends the turn, except inside a script |
| `stop` | Ends all of it now: the requests, then OpenCode with its helpers and commands. Also a message that still waits behind another. A program that shows a message before it gives it takes `moment` first and calls `send_said_at` |

**Why a stop ends the program.** The cancelling of the protocol ends the turn only. A helper and a command in the background went on after it, wrote their file and asked the model again. After the end of the program nothing did, and `session/resume` went on with the same conversation.

**What the conversation is told.** `before` in `Start` is called just before each start of OpenCode, the one after a stop too. It may add variables for that run only, and it returns a text. The text lies in `told.md` in the closed folder of the settings, held open like them, and is named last in `instructions`, after the rules of the project. What `before` returns beside it is called when OpenCode runs, with its number and a way to ask whether a process is in its group; what comes back from that is dropped at the end of the run. The window gives the word of `desk-secret` that way. `asks_itself`, of the same call, says of a line for PowerShell that it will ask the person by itself: then OpenCode's own question is answered with a yes for once, and the person is asked one time and not two. Never for a helper, for a command in another folder or in the background, or for one with a field that is not known here.

**Where `Works` comes from.** After a turn OpenCode says of its helpers when they begin and end, and nothing of a command in the background or of the main one going on. So it is put together from that, from the relay, from the processes in the group and from the permissions that wait. Nothing must work for two seconds before "nothing works" is said.

## What shuts the doors

Each line was tried on the real 2.6.7 with the lock and without it, except `location_idle_timeout`, which is read in its source and documentation, and the settings of an organisation in their true place: nothing was written there, and a made-up folder stood for it.

| Door | Lock |
|---|---|
| **OpenCode itself begins a second conversation in any folder,** where all files are then "of the project", or moves this one: its own tools ask nobody | Two locks. Every tool is refused that is not named in our rules, so it is not even offered. And the relay answers only our conversation and its helpers: when another one asks, all of it is ended, `Event::Strayed` |
| Runs and changes with no question | Rules that ask, and policies that ask again. No "always". A search in the text of files asks too, except one of the conversation itself inside the project, reached through no link ([`src/quiet.rs`](src/quiet.rs)): what it can show is read without a question anyway. A helper, a step of a script, another place and a field that is not known always ask |
| A search prints `.env`, also after a question that does not say so: 32 of 34 ways gave a made-up key | The first `rg.exe` in the `PATH` of OpenCode is ours ([`src/search.rs`](src/search.rs)). It starts the ripgrep that `opencode.exe` carries and lets through only lines of files that are read without a question, by the name and by the real name. What it says never depends on a file that is left out: a key could be guessed sign by sign. Both programs are held open in the closed folder of the settings. Without them there is no search |
| A command reads the key | OpenCode has no key |
| A file of the project leads elsewhere or brings a plugin | The files of the project are not read. Its `AGENTS.md`, or else its `CLAUDE.md`, is named in our settings |
| A command that was allowed changes our settings, or **puts others beside them** | The file is held open, the folder is closed for new files. `.env` is refused by a policy too |
| A command uses the relay with the word from the settings | The relay looks which process asks |
| Settings of an organisation win over ours | If they are on this computer, nothing is started. Every user may make `C:\ProgramData\opencode`, so a command can too, and OpenCode would read it while it works. First lock: `OPENCODE_FILEWATCHER_DISABLE`, with which it does not read its settings again, and `location_idle_timeout`, without which it would after an hour of rest. Second: the place is watched, and OpenCode is ended when something appears there |
| A program with the name `git`, `hg` or `pwsh` lies in the project and is found before the true one | OpenCode is started in an empty closed folder of ours and not in the project, and `NoDefaultCurrentDirectoryInExePath` is set. Neither is enough alone |
| A file `hg.cmd` in a project of Mercurial is run at the start, by its full path, so that neither of the two helps | A project in which OpenCode would find `.hg` before `.git` is not opened: `Error::Mercurial` |
| **A path of the network is looked at before the question:** Windows connects to that computer with the name of the user | The relay holds the call back, `Event::Held`, and the turn ends: [what comes back](../desk-relay/README.md#what-comes-back). Seen with 2.6.7: nine forms of a path connected to port 445 before an answer, and none after |
| **The shell is another one than was tried:** OpenCode takes the one in the variable `SHELL`, such as Git Bash, or a `pwsh` from the path, and each reads a line in its own way | Windows PowerShell is named by its full path in our settings, and `SHELL` is not given on |
| A file that holds keys, such as `.npmrc`, `*.pem`, `id_rsa` or `.git/config`, goes to the service | It is asked for, by its name ([the one list](../desk-keys-in-files/README.md)), and a policy asks again |
| `AGENTS.md` is a link to a file elsewhere | It is named only when its real place is in the project |
| `.env` is read by its short name `ENV~1` | No name with `~` is read |
| The project is a folder of a larger repository, all of which OpenCode takes for the project | What lies above the folder is asked for |

## Limits

- The locks are against a command that was allowed without a thought, not against one that means harm: all runs as the same user, who can also open the folder again.
- **A copy of OpenCode of our own** ([`src/own.rs`](src/own.rs)): the host can fetch the version that was tried from the registry of npm. The sums of the package and of the program stand in the source. Whatever is started from `own` in the data folder is compared whole at each start, has to lie alone there, and is held open against writing while OpenCode runs. One from elsewhere, such as the user's own, is known only by the number that it says.
- **What lies in the data folder outlives a conversation.** A command can change a program of OpenCode there, and its database: by the source of 2.6.7 that holds saved approvals, permissions of a conversation and addresses from which settings are fetched, and their policies stand above ours. So a command that means harm can open the locks for later conversations too.
- **`OPENCODE_FILEWATCHER_DISABLE` is not in the documentation of OpenCode,** only in its source, so it holds for the version that was tried and no other. What it takes away: when the rules in `AGENTS.md` are changed in the middle of a conversation, OpenCode sees that only after its next start. Files are read as they are.
- Between the moment in which settings of an organisation appear and the end of OpenCode there is a time: 7 to 42 ms, and 51 to 393 on full processors. The first lock covers it. The variable `ProgramData` does not help: OpenCode asks Windows for the place, on purpose.
- **A hard link under another name** to `.env` is read and searched: nothing tells it from a file.
- **An allowed command** `rg` finds ours first and gets a refusal. Another command can print any file.
- **A key in a file with another name is not known,** and what is read or printed by a command is not searched for the secrets of the window.
- **A command or a script can still lead to the network,** after its own question: put together from parts, or by a program. A project that itself lies on the network can be read only by paths inside it.
- A turn has no end of its own by the number of steps: it goes on until the model is done or the user stops it, and each step is paid. So the user chose (`memory/decisions.md`, 31 December).
- **A junction in the project that leads out of it counts as inside:** what is behind it is read without a question.
- A search for names (`glob`) asks nothing, and in a larger repository it can name files above the project.
- Programs that a command starts through the Task Scheduler, WMI, WSL or a service are outside the group: they go on after a stop, and `works` does not count them. The relay does not answer them, so they spend nothing. A command that lies in the folder of the keeper of terminals is not counted either.
- `NoDefaultCurrentDirectoryInExePath` reaches the commands too: in `cmd` a program of the folder is then started with `.\` before it, as in PowerShell. Their `XDG_CONFIG_HOME` is closed for writing.
- What the caller gives in `variables`, or adds in `before`, reaches each command. A variable that holds the key is left out; another secret is not known here.
- `XDG_CONFIG_HOME` and its three sisters lead into our data folder, for the commands of OpenCode too.
- Pictures, a message in the middle of a turn and questions with choices were not tried.

## Test

`cargo test`: a stand-in, no OpenCode and no model. **The doors themselves** are tried by `work/2026-12-31-opencode-in-window/build/doors.py`, which needs the installed 2.6.7 (`net.py` beside it for the paths of the network, `names.py` for the files with keys): the real program, a made-up model, under a watch that ends all of it at the first connection that leaves the computer. `again.py` and `race.py` beside it try whether OpenCode reads its settings again. **Run all five before `CHECKED_VERSION` is changed.**
