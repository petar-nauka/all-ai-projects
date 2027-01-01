# All AI Projects

[Български](README.bg.md)

A desktop program for Windows 11 that keeps all your projects in one window: the Claude Code and Codex sessions in each of them, plain terminals, and the files, with an editor.

**Unofficial.** All AI Projects starts Claude Code and Codex, which you installed yourself, with your own accounts. It is not made, endorsed or supported by Anthropic or OpenAI. "Claude Code" is a name that belongs to Anthropic and "Codex" one that belongs to OpenAI; here they only say which program is started.
The same goes for OpenCode and Ollama, which it can use as a trial.

**Early.** This is version 0.6.1, made by one person for their own work and used on one computer. Read [what has not been tried](#what-has-not-been-tried) first.

![The overview: which sessions are working, which are done and which are waiting for you](pictures/overview-en.png)

The projects in the pictures are made up, and so are the answers in them.

## What it does

- **Projects** are shown in one list, in groups if you like. Next to each you see how many sessions are working and how many are waiting for you.
- **Sessions.** In each project you start Claude Code, Codex or a plain terminal, each in a tab. Two can be shown side by side.
- **Conversations.** With Codex, and with Claude Code as a trial, you can write without a terminal. A request for permission waits for your answer, unless the settings of the project already allow it or you chose [somebody else to decide](#who-gives-permission).
- **Other models, as a trial.** With your own key, Claude Code can work with a model from Ollama in place of Claude. Above the session stands which model it is: in a conversation the name that the answer itself gives, in a terminal only the name that was asked for. If the service gives a wrong name, the program cannot see that.
- **OpenCode, as a trial.** A conversation with OpenCode and a paid model from Ollama, with your key. OpenCode itself does not get the key. Above the conversation stands about how much it has cost. [What to know first](#opencode).
- **MCP servers for Claude Code and for conversations with Codex, as a trial.** You add a server once and choose its projects. If it needs a key, only the server gets it, not the session. [What to know first](#mcp-servers).
- **Overview.** One page shows which sessions are working, which are done and which are waiting for you. When the window is behind others, you get a Windows notification.
- **What you missed.** After an hour away, a line above a project says how many answers have finished and what waits for you, and takes you back to where you were.
- **What each session takes.** "Processes" shows the memory and the processor of each session with the programs it started, and which session can be stopped without losing its conversation. What Docker and WSL do for a session is not counted. You stop it; nothing is stopped by itself.
- **Accounts.** A personal and a work account can be used side by side. Each has a folder of its own, and your usual Claude Code and Codex are left as they are.
- **Limits.** One page shows how much is left for each account and when it resets, as Claude Code and Codex last said it.
- **Ready messages.** A text that you write once goes to a session with one keystroke, to several sessions, or to one session at a set time.
- **Tasks and a shared table.** One session proposes tasks and you hand them to the others. Several sessions can think in turn about one question, in one file.
- **Checks of a task.** Each check says who vouches for it: the program saw a command end, the session says so, or you looked. When a file of the task changes later, the task says that the check is of an older version.
- **Independent opinions.** One question goes to two to eight sessions or models at once. Nobody is shown the answer of another, and you see them side by side when the last one is done. A session that goes looking could still find one.
- **Ideas and the day.** A keyboard shortcut opens a small field for an idea from anywhere. Another page shows what the sessions did today.
- **End of the day.** One press asks the sessions that you tick to write down where they are. The page shows which of them wrote a file after that. It does not say whether what is written is good.
- **Files.** A tree, a search, an editor with a Markdown preview, and Git changes.
- **After a restart** the tabs and their last text are there. Nothing starts by itself.
- **Secrets.** A session can ask to use a key for one command. You see the whole command and decide. The session gets what the command prints, with the key taken out wherever the program recognises it. The keys can also be locked with a password. [What this does not stop](#what-secrets-does-not-stop).
- **A project in one file,** for a backup or for another computer.
  If you tick them, the records of Claude Code go in too, so that the same conversations can go on there. [What they hold](#a-project-in-a-file).
- **A new project can be set up** with Project Harness, by the same author: a few files that tell every session what the project is and what it must not do. You see each file first. A project that has instructions of its own is left as it is.

![A session beside the files of its project](pictures/project-en.png)

![A session asks to use a key: the whole command and the three answers](pictures/question-en.png)

The window speaks English and Bulgarian. It starts in Bulgarian if Windows is in Bulgarian, and in English otherwise; you change it in "Appearance".

It is for people who work with several projects and several sessions at once on Windows. For one session in one project, the programs from Anthropic and OpenAI are enough.

## What you need

- Windows 11, 64-bit.
- WebView2, the part of Windows that shows the window. Windows 11 normally has it. If it is missing, the installer gets it from Microsoft.
- Claude Code, Codex or both, installed by you: [Claude Code](https://code.claude.com/docs/en/setup), [Codex](https://learn.chatgpt.com/docs/codex/cli). Without them the projects, the files and the terminals still work.
- Only for the trial with OpenCode: [OpenCode](https://opencode.ai/docs/) 2.6.7, installed by you, and a key from ollama.com with some credit.
- An account for each. What your subscription or your key allows is between you and Anthropic or OpenAI, and they can change it. Anthropic [writes](https://support.claude.com/en/articles/13189465-logging-in-to-your-claude-account) that for third-party tools it prefers a key to a subscription.

**Conversations with Codex work only with Codex 0.180.** With another version, use Codex in a terminal tab.

## Install

1. Open [the latest version](https://github.com/petar-nauka/all-ai-projects/releases/latest) and download the installer.
2. Compare its SHA-256 with the one on that page. In PowerShell, in the folder of the file:

   ```powershell
   Get-FileHash .\NAME-OF-THE-FILE.exe
   ```

3. Start it. It installs for your user only and does not ask for administrator rights.

**Windows will probably warn you:** "Windows protected your PC". The program is not signed with a paid certificate, so Windows does not know who made it. The warning does not mean that something bad was found, and it does not mean that the program is safe either. If the SHA-256 is the same and you trust this page, choose "More info" and "Run anyway". Otherwise [build it yourself](#build-it-yourself).

On some computers Smart App Control blocks the program, and there is no way to let just this one through. Do not turn it off only for this.

## Before your first session

- **Claude Code does not update itself in sessions started here.** Update it yourself, outside of All AI Projects, with `claude update`, or `winget upgrade Anthropic.ClaudeCode` if you installed it with WinGet. An old version can have bugs that have already been fixed.
- **A proxy or company certificates set in Windows** reach the sessions if you allow it in "Diagnostics". On a computer where the program is new, this is allowed from the start.
- **A key for Claude Code set in Windows, such as `ANTHROPIC_API_KEY`,** is used only for an account where you turn this on in "Accounts". A key is billed by usage, so every start asks you first.
- **A key for Codex set in Windows, such as `OPENAI_API_KEY`, does not reach its sessions.** We do not know whether Codex would then use the key in place of your login, so the program could not tell you truly what you pay for. Log in to Codex in its own way.
- **Be careful with a project that you just downloaded.** In a conversation with Claude Code you are asked once whether you trust its folder. If you say yes, the hooks and servers of the project run by themselves, and whatever its settings allow is done without asking you.
- **The same applies to Codex if the project has a `.codex/` folder.** Before a conversation starts, All AI Projects shows what is set there (of some settings only the names) and asks whether Codex may use it. After "Yes" the programs named there start by themselves, even before your first message. After "No" Codex starts without them and without the project's `AGENTS.md`, but the project's skills stay. It only reads, and asks before changes, unless you chose that everything is allowed. If something in that folder changes, you are asked again before the next start. A file elsewhere in the project that is named there can change without a new question. In a terminal tab Codex asks by itself, but not for a project that your account already trusts. In such a project a change in `.codex/` can take effect in the terminal without a question, even if you do not start Codex again: after `/new`, `/clear`, `/fork`, `/resume` or a setting changed in Codex itself.

## Who gives permission

In a conversation you do, until you choose otherwise under the field.

- **"Claude on its own"** (Claude Code): it judges by itself and asks you about only some of the risky things. It can be wrong. The choice stays with that session.
- **"Codex on its own":** a second agent of Codex decides in your place, and what it allowed, denied and why is written in the conversation. It can be wrong, and **it is not limited to the project.** In our trial with the real Codex we asked it to delete a made-up folder outside the project; it allowed that and deleted the folder, not into the Recycle Bin.
- **"nobody, everything is allowed"** (Codex): nothing is asked. Codex can change and delete files anywhere you can and send things over the internet. It takes a second press, and a red line shows it for as long as it applies. We have tried this one only with a stand-in.

The two choices for Codex are for that conversation only. After you close All AI Projects, you give permission again.

## OpenCode

A trial, and only with OpenCode 2.6.7, which you install yourself. With another version nothing is started.

- **It is paid** from your credit at Ollama, and there is no limit for the day. The amount shown is worked out from the prices of Ollama on the day that is shown and from the number of tokens. It is not a bill.
- **It asks before each command, each change and each search in the text of files.** It cannot read `.env`, and it asks before a file that by its name holds keys, such as `id_rsa`. The other files of the project it reads without asking, also behind a folder in it that links to another place. All that it reads goes to Ollama.
- **Known fault in 0.6.1: a search that you allow can send lines of `.env`.** The lock on `.env` covers reading, not searching. If you allow OpenCode to search in the text of files, lines of `.env` and of other files with keys that hold the searched words can go to Ollama. In a project that has such files, press "Deny" for a search. The next version leaves these lines out.
- **The key** stays with All AI Projects, which passes the requests on and refuses those of other programs. A command that means harm still runs as you, with all that you can do.
- "Stop" ends OpenCode and everything that it started. Your next message starts it again in the same conversation.
- It does not take pictures yet, and does not start in a project under Mercurial.

## MCP servers

A trial, for sessions with Claude Code and for conversations with Codex. Codex in a terminal tab gets no server from here. A server is a program on your computer or an address on the internet that gives the session more tools. This covers only the servers that you add here. Those that a project brings, or that you added in Claude Code or Codex itself, are not managed here.

- **A program runs with your rights.** Add only one that you trust. You see the whole line that will be started before you say yes, and `npx`, `uvx` and the like are taken only with an exact version.
- If the line, the program or one of the files that are watched changes, the server does not start until you look at it again. The page shows which files are not watched, such as databases. What the program loads by itself is not compared.
- **The key** goes only to the server. The session does not see it, unless the server gives it away in a form that we do not recognise.
- **An address** must begin with `https://`, unless it is on this computer. When it has a key, All AI Projects sends the requests itself, and only to the address that you saw. Without a key Claude Code or Codex connects to it directly. An address that needs a login in the browser works only with Claude Code, and only without a key here.
- Claude Code decides which tool needs your permission. In a conversation Codex asks you before each one, unless you chose otherwise: with "Codex on its own" its second agent does, and with "nobody, everything is allowed" nobody is asked.

## A project in a file

- The file does not hold your logins or the keys from "Secrets". Files that look like keys go in only if you tick them.
- **The records of Claude Code hold everything that its sessions have read and written, also passwords and keys that passed through them.** They go in only if you tick them, each time you save, and the program then suggests a password for the file. A forgotten password cannot be recovered.
- **Take a file with records only from somebody you trust:** they tell the session what was said before. Such a conversation begins with you as the one who gives permission.

## What it keeps, and where

Everything is in `%LOCALAPPDATA%\Project Desk`, a folder that still has the earlier name of the program: the list of projects and sessions, the last text of the sessions, drafts, tasks, ideas, ready messages, the record of the day, and the folders in which Claude Code and Codex keep their logins. Your projects stay in their own folders.

- **The text of the sessions, the ideas and the ready messages are not encrypted.** If a program printed a password, it is there. You can choose not to keep the text of the sessions.
- The record of the day has hours, numbers and states, without names or text. It is kept for 14 days, and you can stop it.
- **Never give that folder to anybody:** whoever has it may get into your accounts.
- Your password is not seen or kept: you log in on the page of Anthropic or OpenAI, opened by their own program.

## What goes over the network

All AI Projects has no account of its own, no server and no statistics.

All AI Projects itself opens no connection without your permission.

- **A newer version.** The program asks you once whether it may look for one. If you say yes, it asks GitHub once a day which version is the latest, and again after four hours if it got no usable answer. Without that yes it asks only when you press "Check now". GitHub sees your internet address and which program is asked about. Nothing is downloaded: the program tells you, and a button opens the page in your browser.
- **Helpers.** If you allow a helper for a project, it sends the text of each task that you allow to ollama.com, with your key. Ollama bills it by usage.
- **Independent opinions.** When you tick a model of Ollama, it gets your question. The model that you choose to compare the answers gets the question and all the answers, and those can quote your project.
- **OpenCode.** What you write in a conversation with OpenCode, and whatever it reads, goes through All AI Projects to ollama.com, with your key.
- **MCP servers with an address and a key.** All AI Projects sends the requests of the session to that address, and nowhere else.

The programs that it starts do connect: Claude Code, Codex, Git, an MCP server, what you run in a terminal, and WebView2 from Microsoft. What you write in a session goes to the company that runs its model. A session with a model from Ollama sends your text, and whatever it reads from the project, to Ollama, and is billed by usage.

This comes from reading the code. The traffic itself has not been measured.

## What "Secrets" does not stop

Windows encrypts the file that holds your keys, for your user on this computer. That helps against a copied file and against another user.

- It does **not** stop a program that runs as you, and Claude Code and Codex are such programs. In All AI Projects a session uses a key only after your yes, but a program that goes looking for the file can open it, just as you can.
- **A password for the keys** helps against that, but only while they are locked. They unlock with the password, or with Windows Hello if you turn it on, and stay unlocked until you close All AI Projects, lock Windows or the computer sleeps. A forgotten password cannot be recovered. At first there is no password.
- The command that you allow gets the key. Allow only a command that you understand.
- If your Windows password is reset, rather than changed by you, the file may no longer open. Make sure that you can get each key again.

## What has not been tried

- Any computer but one: Windows 11 Home, one user. It has not been tried with Windows in another language, on a company computer or on Windows on ARM.
- Most automated tests use stand-ins: small programs that behave the way Claude Code and Codex are described. A new version of the real ones may behave differently.
- The newest parts are the least tried: conversations with Claude Code, sessions with models from Ollama, messages at a set time and the password for the keys. Windows Hello has been tried only with a made-up answer.
- OpenCode: its connection was tried once with the real Ollama, in 42 short requests to seven models. In the window itself it did one small made-up task with one real model. Everything else there was tried only with a made-up model.
- MCP servers: in the window only with made-up servers and with stand-ins for Claude Code and Codex. The real Codex 0.180.0 was tried separately, with a made-up server and without a login. Not with a real n8n, and not with Docker.
- The question before `.codex/`: in the window only with a stand-in for Codex. What the real Codex 0.180.0 starts after each answer was checked separately, without a login.
- Independent opinions: only with stand-ins and a made-up service, never with the real Claude Code, Codex or Ollama.
- Records of Claude Code in a project file: no real conversation has been carried to another computer yet.
- Project Harness: the files were never given to a real session from the window, and never taken back into the real Recycle Bin.
- Nobody from outside has reviewed its security.

## Build it yourself

You need Node with npm (24 was used), Rust 1.101 or newer, the C++ build tools of Visual Studio, and Python for a few tests. npm and Rust fetch the packages of others from the internet. In PowerShell, in the folder of this repository:

```powershell
Get-ChildItem panels -Directory | ForEach-Object { Push-Location $_.FullName; npm.cmd ci; Pop-Location }
cd app
npm.cmd ci
npm.cmd run secret:release
npm.cmd run helper:release
npm.cmd run mcp:release
npm.cmd run app:build
```

It is `npm.cmd` and not `npm`, because PowerShell in a new Windows does not run the other. On our computer all of it took about a quarter of an hour.

The program is then `app\src-tauri\target\release\project-desk.exe`. `node ..\portable\make.mjs` gathers the files that are needed in one folder, `portable\out`; what it prints is in Bulgarian. Your program will not have the same SHA-256 as ours. `npm.cmd test` runs the tests. `npm.cmd run` by itself only lists the commands: those that begin with `trial` open a window and try the program there, with stand-ins and made-up projects.

The compiler fills several gigabytes in `target`. `py build_room.py` shows how much space it takes and can clear it.

## Remove it

If the computer will no longer be yours, first log out of the accounts in their sessions. Then uninstall the program in the Windows settings and delete `%LOCALAPPDATA%\Project Desk`. Your projects, Claude Code and Codex stay.

## Questions, bugs, changes

Open an [issue](https://github.com/petar-nauka/all-ai-projects/issues), in English or in Bulgarian. Leave out keys, names and text from sessions. A security problem is reported [another way](SECURITY.md). This is the work of one person, so an answer is not promised.

This repository is a copy, made for each version from the folder where the work is done. A change that you send is carried over by hand, so ask in an issue before you make a large one.

Most of the code was written by Claude, a model from Anthropic, directed by the author.

## Licence

[MIT](LICENSE), © 2026 petarteodosiev.com. The licences of other people's work are in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).
