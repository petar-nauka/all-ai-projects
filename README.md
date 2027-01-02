# All AI Projects

[Български](README.bg.md)

A desktop program for Windows 11 that keeps all your projects in one window: the Claude Code and Codex sessions in each of them, plain terminals, and the files, with an editor.

**Unofficial.** All AI Projects starts Claude Code and Codex, which you installed yourself, with your own accounts. It is not made, endorsed or supported by Anthropic or OpenAI. "Claude Code" is a name that belongs to Anthropic and "Codex" one that belongs to OpenAI; here they only say which program is started. The same goes for Google and its Antigravity CLI.
The same goes for OpenCode, for Ollama and for the other services whose models it can use as a trial.

**Early.** This is version 0.6.5, made by one person for their own work and used on one computer. Read [what has not been tried](#what-has-not-been-tried) first.

![The overview: which sessions are working, which are done and which are waiting for you](pictures/overview-en.png)

The projects in the pictures are made up, and so are the answers in them.

## What it does

- **Projects** are shown in one list, in groups if you like. Next to each you see how many sessions are working and how many are waiting for you.
- **Sessions.** In each project you start Claude Code, Codex or a plain terminal, each in a tab. Two can be shown side by side.
- **Conversations.** With Codex, and with Claude Code as a trial, you can write without a terminal. A request for permission waits for your answer, unless the settings of the project already allow it or you chose [somebody else to decide](#who-gives-permission).
- **Other models, as a trial.** You paste the key of a service once and choose one of its models for a session, in any project: Ollama, OpenRouter, Hugging Face, Together AI, Fireworks AI, DeepInfra, or another service with an address that is "compatible with OpenAI". A model that you have downloaded with Ollama works on this computer without a key. The session runs in OpenCode. What you write and what the session reads goes to the service. [Which company gets what](#other-models).
- **Gemini with a plan of Google.** Antigravity CLI, the program of Google, works in a plain terminal: [install it](https://antigravity.google/docs/getting-started?tab=cli), press "Terminal" in the project and type `agy`. It is not built in: All AI Projects does not show whether it works or waits, what is left of the limit or which account it uses, and gives it no keys. "Help" has the steps.
- **MCP servers for Claude Code and for conversations with Codex, as a trial.** You add a server once and choose its projects. If it needs a key, only the server gets it, not the session. [What to know first](#mcp-servers).
- **Overview.** One page shows which sessions are working, which are done and which are waiting for you. When the window is behind others, you get a Windows notification.
- **An answer from the overview.** The whole command that a session wants to run stands below its row, and you allow it once or deny it there. A long command, or one with a warning, opens the session instead.
- **What you missed.** After an hour away, a line above a project says how many answers have finished and what waits for you, and takes you back to where you were.
- **What each session takes.** "Processes" shows the memory and the processor of each session with the programs it started, and which session can be stopped without losing its conversation. What Docker and WSL do for a session is not counted. You stop it; nothing is stopped by itself.
- **Accounts.** A personal and a work account can be used side by side. Each has a folder of its own, and your usual Claude Code and Codex are left as they are.
- **Limits.** One page shows how much is left for each account and when it resets, as Claude Code and Codex last said it.
- **Ready messages.** A text that you write once goes to a session with one keystroke, to several sessions, or to one session at a set time.
- **Tasks and a shared table.** One session proposes tasks and you hand them to the others. Several sessions can think in turn about one question, in one file.
- **Checks of a task.** Each check says who vouches for it: the program saw a command end, the session says so, or you looked. When a file of the task changes later, the task says that the check is of an older version.
- **Independent opinions.** One question goes to two to eight sessions or models at once. Nobody is shown the answer of another, and you see them side by side when the last one is done. A session that goes looking could still find one.
- **Ideas.** A keyboard shortcut opens a small field for an idea from anywhere.
- **The day and its end.** One page shows what the sessions did today. One press there asks the sessions that you tick to write down where they are, and the page shows which of them wrote a file after that. It does not say whether what is written is good.
- **Start the day.** The sessions of the last working day start again with one press, each in its own conversation. Nothing is sent unless you tick a text for them.
- **What a project costs.** For 7 or 30 days: hours, sessions, tokens and money for each project, with a table that you can copy. It is not a bill. For the subscriptions no money is worked out, and terminals do not report their tokens.
- **Files.** A tree, a search, an editor with a Markdown preview, and Git changes.
- **Notes on lines.** In the changes you write a note beside a line and give all the notes to a session together, with the file, the line and its words.
- **Versions of the files.** You keep the files of a project as they are now, and can go back to them. First you see which files will disappear, change and appear, and the files of now are kept too. Git is not touched. Files that by their name hold keys, databases and very large files are not kept. It is not a backup: the versions are on the same disk.
- **A separate copy for a session, as a trial.** Two sessions can work on one project without writing over each other's files. Each works in a folder of its own, and you choose which changes come into the project. It is off until you switch it on for a project. [What to know first](#versions-and-separate-copies).
- **A board for each project.** The lead session writes on one page what waits for you, what is ready and what comes next, and you answer with a press. It is off until you turn it on. It stands in `tablo.json` in the folder of the project, so it can go into Git with the project. It can also show the text of a file outside the project.
- **After a restart** the tabs and their last text are there. Nothing starts by itself.
- **Secrets.** A session learns at its start which keys it may ask for, by name, address and note, and never the key itself. It can then ask to use one for one command. You see the whole command and decide. The session gets what the command prints, with the key taken out wherever the program recognises it. The keys can also be locked with a password. [What this does not stop](#what-secrets-does-not-stop).
- **A project in one file,** for a backup or for another computer.
  If you tick them, the records of Claude Code go in too, so that the same conversations can go on there. [What they hold](#a-project-in-a-file).
- **A new project can be set up** with Project Harness, by the same author: a few files that tell every session what the project is and what it must not do. You see each file first. A project that has instructions of its own is left as it is.

![A session beside the files of its project](pictures/project-en.png)

![A session asks to use a key: the whole command and the three answers](pictures/question-en.png)

**Help** in the window answers the common questions, with a search. Ctrl+K finds a project, a session, a page or a command by a word.

The window speaks English and Bulgarian. It starts in Bulgarian if Windows is in Bulgarian, and in English otherwise; you change it in "Appearance".

It is for people who work with several projects and several sessions at once on Windows. For one session in one project, the programs from Anthropic and OpenAI are enough.

## What you need

- Windows 11, 64-bit.
- WebView2, the part of Windows that shows the window. Windows 11 normally has it. If it is missing, the installer gets it from Microsoft.
- Claude Code, Codex or both, installed by you: [Claude Code](https://code.claude.com/docs/en/setup), [Codex](https://learn.chatgpt.com/docs/codex/cli). Without them the projects, the files and the terminals still work.
- Only for the trial with other models: a key from one of the services or a model that you have downloaded with Ollama, and [OpenCode](https://opencode.ai/docs/) 2.6.7. "Download" in "Other models" gets a copy for All AI Projects alone. Your own OpenCode is not touched.
- An account for each. What your subscription or your key allows is between you and Anthropic or OpenAI, and they can change it. Anthropic [writes](https://support.claude.com/en/articles/13189465-logging-in-to-your-claude-account) that for third-party tools it prefers a key to a subscription.

**Conversations with Codex were made for Codex 0.180.** With a newer version All AI Projects first checks whether it understands the messages of Codex, and asks you before the first conversation. If Codex then does something without saying so, All AI Projects cannot see it. If the messages are others, or you prefer it, use Codex in a terminal tab.

## Install

1. Open [the latest version](https://github.com/petar-teodosiev/all-ai-projects/releases/latest) and download the installer.
2. Compare its SHA-256 with the one on that page. In PowerShell, in the folder of the file:

   ```powershell
   Get-FileHash .\NAME-OF-THE-FILE.exe
   ```

   If it is not the same, do not start the file.

3. Start it. It installs for your user only and does not ask for administrator rights.

**Windows will probably warn you:** "Windows protected your PC". The program is not signed with a paid certificate, so Windows does not know who made it. The warning does not mean that something bad was found, and it does not mean that the program is safe either. If the SHA-256 is the same and you trust this page, choose "More info" and "Run anyway". Otherwise [build it yourself](#build-it-yourself).

On some computers Smart App Control blocks the program, and there is no way to let just this one through. Do not turn it off only for this.

**Over an older version:** close the program and start the new installer. Your data stays. If you had connected Ollama in 0.6.1, its key then works in every project; you take it out of one in the "Settings" of that project. When the new version starts for the first time it adds to the data and first makes a copy of it. **After that an older version does not open your data.** To go back to 0.6.1, use `back-to-061.cmd` from the page of the version. That version has [three faults that can let keys out](SECURITY.md#repaired-after-061). Nothing is deleted, but the list of projects and sessions is then as it was before the new version.

## Before your first session

- **Claude Code does not update itself in sessions started here.** Update it yourself, outside of All AI Projects, with `claude update`, or `winget upgrade Anthropic.ClaudeCode` if you installed it with WinGet. An old version can have bugs that have already been fixed.
- **A proxy or company certificates set in Windows** reach the sessions if you allow it in "Diagnostics". On a computer where the program is new, this is allowed from the start.
- **A key for Claude Code set in Windows, such as `ANTHROPIC_API_KEY`,** is used only for an account where you turn this on in "Accounts". A key is billed by usage, so every start asks you first.
- **A key for Codex set in Windows, such as `OPENAI_API_KEY`, does not reach its sessions.** We do not know whether Codex would then use the key in place of your login, so the program could not tell you truly what you pay for. Log in to Codex in its own way.
- **Be careful with a project that you just downloaded.** In a conversation with Claude Code you are asked once whether you trust its folder. If you say yes, the hooks and servers of the project run by themselves, and whatever its settings allow is done without asking you.
- **The same applies to Codex if the project has a `.codex/` folder.** Before a conversation starts, All AI Projects shows what is set there (of some settings only the names) and asks whether Codex may use it. After "Yes" the programs named there start by themselves, even before your first message. After "No" Codex starts without them and without the project's `AGENTS.md`, but the project's skills stay. It only reads, and asks before changes, unless you chose [somebody else to decide](#who-gives-permission). If something in that folder changes, you are asked again before the next start. A file elsewhere in the project that is named there can change without a new question. In a terminal tab Codex asks by itself, but not for a project that your account already trusts. In such a project a change in `.codex/` can take effect in the terminal without a question, even if you do not start Codex again: after `/new`, `/clear`, `/fork`, `/resume` or a setting changed in Codex itself.

## Who gives permission

In a conversation you do, until you choose otherwise under the field.

- **"Claude on its own"** (Claude Code): it judges by itself and asks you about only some of the risky things. It can be wrong. The choice stays with that session.
- **"Codex on its own":** a second agent of Codex decides in your place, and what it allowed, denied and why is written in the conversation. It can be wrong, and **it is not limited to the project.** In our trial with the real Codex we asked it to delete a made-up folder outside the project; it allowed that and deleted the folder, not into the Recycle Bin.
- **"nobody, everything is allowed"** (Codex): nothing is asked. Codex can change and delete files anywhere you can and send things over the internet. It takes a second press, and a red line shows it for as long as it applies. We have tried this one only with a stand-in.

The two choices for Codex are for that conversation only. After you close All AI Projects, you give permission again.

## Other models

A trial. In "Other models" you connect a service once. Its key is then for every project, new ones too. You take a service out of one project in the "Settings" of that project, and out of all of them in "Other models".

**Which company gets what.** What you write goes out, and so does everything that the session reads from the project:

| You connect | It goes to |
|---|---|
| Ollama in the cloud | Ollama |
| Ollama on this computer | nobody: the model works here. Models that Ollama lists here but that answer in its cloud are not offered |
| OpenRouter | OpenRouter **and the company that runs the model**. All AI Projects asks OpenRouter not to use companies that keep your text or may train models with it. We cannot check whether that is kept |
| Hugging Face | Hugging Face **and the company that it chooses**. It cannot be asked from here that this company does not keep your text or train with it |
| Together AI | Together AI |
| Fireworks AI | Fireworks AI |
| DeepInfra | DeepInfra. With the models of Google and Anthropic also Google or Anthropic |
| Another service | the address that you typed. We do not know whom it passes the text on to |

This is from the pages of [OpenRouter](https://openrouter.ai/docs/guides/privacy/provider-logging), [Hugging Face](https://huggingface.co/docs/inference-providers/security), [Together AI](https://docs.together.ai/docs/administration/privacy), [Fireworks AI](https://docs.fireworks.ai/guides/security_compliance/data_handling) and [DeepInfra](https://docs.deepinfra.com/account/data-privacy), read on 1 January 2027, and they can change it. What they keep and for how long stands there too. We have not read the page of Ollama on this.

- **The files of the project are read without asking.** In a project that must not leave the computer, do not start a model of a service.
- **Files with keys are known only by their names.** `.env` is not read. A file that usually holds keys, such as `id_rsa`, is asked about. A copy of `.env` under another name, or a key written in `config.js`, is read and goes to the company.
- **The names in `.env` can go there, the values not.** When the model needs them, the command `desk-secret names` gives it the names, such as `SHOP_KEY`, and the window shows that the session got them and from which file. Through Claude Code you are asked first, through OpenCode you are not. A password written before the sign `=` like a name cannot be recognised and would go too.
- **The service charges you,** as your account there says: money for what you use, or a plan with limits. A paid plan of Ollama, for example, has a limit for five hours and one for the week. Then the work uses up the limits, and an amount shown here is not what you pay. All AI Projects sets no limit for the day. The amount shown is counted here, from the number of tokens and the prices that the service gives or that we read on its page. It is not a bill, and it can be higher than the bill, because repeated text is counted at the full price. Where a price is not known, it says so. A model on this computer costs nothing.
- **A key goes only to its own service.** With OpenCode it stays in All AI Projects, which passes the requests on and refuses those of other programs. A command that means harm still runs as you, with all that you can do.

**With OpenCode,** and only with version 2.6.7. With another version nothing is started.

- It asks before each change, each command except `desk-secret names`, and each helper, and before anything outside the project. It reads and searches in the project without asking, also reads behind a folder in it that links to another place: through such a link files from outside the project can go to the service. The search leaves out `.env` and the files that usually hold keys.
- For a few known commands that list files or run checks, you can also choose "Until the end of the session". Then that command, in exactly the same words, does not ask again. What the command itself starts is not checked.
- "Stop" ends OpenCode and everything that it started. Your next message starts it again in the same conversation.
- It does not accept pictures yet, and does not start in a project under Mercurial.

**With Claude Code,** only for a model of Ollama in the cloud. You choose this under "More" in the new session.

- It does not read `.env`. It asks about a command that names `.env` or a file that usually holds keys. **A command that only reads and does not say the name, such as `cat .e*`, can still show what is in them, without asking.** In a project where that matters, use OpenCode or no other model.
- Claude Code itself gets the key and connects to Ollama. A command that it runs may be able to read that key.
- In a conversation the name of the model is the one that the answer itself gives, in a terminal only the one that was asked for. If the service gives a wrong name, All AI Projects cannot see that.

## MCP servers

A trial, for sessions with Claude Code and for conversations with Codex. Codex in a terminal tab gets no server from here. A server is a program on your computer or an address on the internet that gives the session more tools. This covers only the servers that you add here. Those that a project brings, or that you added in Claude Code or Codex itself, are not managed here.

- **A program runs with your rights.** Add only one that you trust. You see the whole line that will be started before you say yes, and `npx`, `uvx` and the like are taken only with an exact version.
- If the line, the program or one of the files that are watched changes, the server does not start until you look at it again. The page shows which files are not watched, such as databases. What the program loads by itself is not compared.
- **The key** goes only to the server. The session does not see it, unless the server gives it away in a form that we do not recognise.
- **An address** must begin with `https://`, unless it is on this computer. When it has a key, All AI Projects sends the requests itself, and only to the address that you saw. Without a key Claude Code or Codex connects to it directly. An address that needs a login in the browser works only with Claude Code, and only without a key here.
- Claude Code decides which tool needs your permission. In a conversation Codex asks you before each one, unless you chose otherwise: with "Codex on its own" its second agent does, and with "nobody, everything is allowed" nobody is asked.

## A project in a file

- The file does not hold your logins or the keys from "Secrets". Files that look like keys go in only if you tick them. A key that stands in any other file goes in with it.
- **The records of Claude Code hold everything that its sessions have read and written, also passwords and keys that passed through them.** They go in only if you tick them, each time you save, and the program then suggests a password for the file. A forgotten password cannot be recovered.
- **Take a file with records only from somebody you trust:** they tell the session what was said before. Such a conversation begins with you as the one who gives permission.

## Versions and separate copies

- **Going back changes files in your project.** It is new. Begin with a project that is in Git too, and make a real backup of what you cannot lose.
- If the computer stops in the middle of a return, the program finishes it or takes it back at the next start. If somebody has changed the files since, it changes nothing and asks you.
- Hidden and read-only marks and special rights of a file are not kept.
- **A separate copy is not a wall.** A session in it should not write in the project, but the program cannot stop it, for example when the instructions of the project name its own folder.
- The copy has no packages, no databases and no files that by their name hold keys. A file such as `.env` comes in only with your tick, and then the copy works with the same database and the same services as the project. What a session writes in such a file in the copy does not come into the project: the page names the file, and you bring the change yourself.
- A file changed both in the project and in the copy is not taken by itself: you choose, or you ask the session to bring the two together.
- For now "Changes" shows the project and not the copy, and a file of the copy does not open from the conversation.

## What it keeps, and where

Everything is in `%LOCALAPPDATA%\Project Desk`, a folder that still has the earlier name of the program: the list of projects and sessions, the last text of the sessions, drafts, tasks, ideas, ready messages, the record of the day, and the folders in which Claude Code and Codex keep their logins. Your projects stay in their own folders.

- **The text of the sessions, the ideas and the ready messages are not encrypted.** If a program printed a password, it is there. You can choose not to keep the text of the sessions.
- The kept versions and the separate copies are there too, and they are not encrypted. The program does not put files that it knows as files with keys into a version. They come into a copy only with your tick.
- The record of the day has hours, numbers and states, without names or text. It is kept for 14 days, and you can stop it.
- **Never give that folder to anybody:** whoever has it may get into your accounts.
- Your password is not seen or kept: you log in on the page of Anthropic or OpenAI, opened by their own program.

## What goes over the network

All AI Projects has no account of its own, no server and no statistics.

All AI Projects itself opens no connection without your permission.

- **A newer version.** The program asks you once whether it may look for one. If you say yes, it asks GitHub once a day which version is the latest, and again after four hours if it got no usable answer. Without that yes it asks only when you press "Check now". GitHub sees your internet address and which program is asked about. Nothing is downloaded: the program tells you, and a button opens the page in your browser.
  At the same time it asks npm which version of OpenCode is the newest. npm sees your internet address and that you ask about OpenCode. In "Diagnostics" you can switch off this question alone.
- **OpenCode.** Only when you press "Download" in "Other models", All AI Projects gets OpenCode 2.6.7 from npm and keeps it only if it is exactly the file that we expect.
- **Helpers.** If you allow a helper for a project, it sends the text of each task that you allow to ollama.com, with your key. It counts towards your plan at Ollama, or is billed by usage.
- **Independent opinions.** When you tick a model of Ollama, it gets your question. The model that you choose to compare the answers gets the question and all the answers, and those can quote your project.
- **Other models.** When you connect a service, when you open "Other models", and when you choose or start another model in a session, All AI Projects can ask the connected services for their models and prices, and some of them for what is left. It also asks Ollama on this computer, until you take it out of all projects. What you write in a conversation with OpenCode, and whatever it reads, goes through All AI Projects to the service that you chose, with your key for it.
- **MCP servers with an address and a key.** All AI Projects sends the requests of the session to that address, and nowhere else.

The programs that it starts do connect: Claude Code, Codex, Git, an MCP server, what you run in a terminal, and WebView2 from Microsoft. What you write in a session goes to the company that runs its model. A session with [another model](#other-models) sends your text, and whatever it reads from the project, to the service that you chose, and is billed by usage or counts towards your plan there. Only a model on this computer sends nothing away.

This comes from reading the code. The traffic itself has not been measured.

## What "Secrets" does not stop

Windows encrypts the file that holds your keys, for your user on this computer. That helps against a copied file and against another user.

- It does **not** stop a program that runs as you, and Claude Code and Codex are such programs. In All AI Projects a session uses a key only after your yes, but a program that goes looking for the file can open it, just as you can.
- **A password for the keys** helps against that, but only while they are locked. They unlock with the password, or with Windows Hello if you turn it on, and stay unlocked until you close All AI Projects, lock Windows or the computer sleeps. Windows can refuse to tell All AI Projects of the lock or the sleep. It refused to tell of the lock in our last test. The page "Secrets" then says so, and the keys can stay unlocked until you press "Lock now". A forgotten password cannot be recovered. At first there is no password.
- The command that you allow gets the key. Allow only a command that you understand.
- **The name, the address and the note are not secret.** Every session in the projects of a key is told them, and so is the company of its model. A new key is for all projects until you choose otherwise. You still decide on each use.
- If the command names another address than the one that you wrote, the question says so. All AI Projects cannot see every place that a command goes to.
- If your Windows password is reset, rather than changed by you, the file may no longer open. Make sure that you can get each key again.

## What has not been tried

- Any computer but one: Windows 11 Home, one user. It has not been tried with Windows in another language, on a company computer or on Windows on ARM.
- Most automated tests use stand-ins: small programs that behave the way Claude Code and Codex are described. A new version of the real ones may behave differently.
- The newest parts are the least tried: conversations with Claude Code, sessions with other models, messages at a set time and the password for the keys. Windows Hello has been tried only with a made-up answer.
- Antigravity CLI: tried by the author on Windows 11 with `agy` 1.6.7 and Google AI Pro on a personal account, in one short session in a terminal.
- Other models: on 1 January 2027 two real models of Ollama (`glm-5.3-flash` and `gemma4:31b`) each did one small made-up task in the window, through the real OpenCode 2.6.7: read a file, asked for permission and wrote the right number. The app saw the real list of models and the balance. A script of ours stood between the app and Ollama and held the real key. So these were tried only with made-up services: a key pasted in the window and the connection of the app itself to `ollama.com`. Not tried with a real model there: a long conversation, a real project, a command. No other platform was tried with a real model. Without a key we have seen the real lists of models of Ollama, OpenRouter, Hugging Face and DeepInfra, and not those of Together AI and Fireworks AI. Ollama on this computer was tried only with a made-up one.
- OpenCode: before this version its connection was tried once with the real Ollama, in 42 short requests to seven models. The new search was tried with the real OpenCode 2.6.7 and a made-up model, in the window too.
- The download of OpenCode: only from a made-up server on our computer.
- What another model may read through Claude Code: tried with the real Claude Code 2.1.358, a made-up project and a made-up service, outside of the window.
- That a session knows your keys from its start: only with stand-ins for Claude Code, Codex and OpenCode.
- MCP servers: in the window only with made-up servers and with stand-ins for Claude Code and Codex. The real Codex 0.180.0 was tried separately, with a made-up server and without a login. Not with a real n8n, and not with Docker.
- Conversations with a Codex newer than 0.180: only with a stand-in.
- The question before `.codex/`: in the window only with a stand-in for Codex. What the real Codex 0.180.0 starts after each answer was checked separately, without a login.
- Independent opinions: only with stand-ins and a made-up service, never with the real Claude Code, Codex or Ollama.
- Records of Claude Code in a project file: no real conversation has been carried to another computer yet.
- Project Harness: the files were never given to a real session from the window, and never taken back into the real Recycle Bin.
- Going back to a version: only on made-up projects. Not on a real one, not in a real power cut and not in a OneDrive folder.
- Separate copies: only on made-up projects and with stand-ins. Not with the real Claude Code and Codex, and not on a real project.
- The board: only with a made-up project and stand-ins. No real session has written one from the instructions of the program yet.
- Nobody from outside has reviewed its security.

## Build it yourself

You need Node with npm (24 was used), Rust 1.101 or newer, the C++ build tools of Visual Studio, and Python for a few tests. npm and Rust fetch the packages of others from the internet. In PowerShell, in the folder of this repository:

```powershell
Get-ChildItem panels -Directory | ForEach-Object { Push-Location $_.FullName; npm.cmd ci; Pop-Location }
cd app
npm.cmd ci
npm.cmd run secret:release
npm.cmd run search:release
npm.cmd run helper:release
npm.cmd run mcp:release
npm.cmd run board:release
npm.cmd run app:build
```

It is `npm.cmd` and not `npm`, because PowerShell in a new Windows does not run the other. On our computer all of it took about a quarter of an hour.

The program is then `app\src-tauri\target\release\project-desk.exe`. `node ..\portable\make.mjs` gathers the files that are needed in one folder, `portable\out`; what it prints is in Bulgarian. Your program will not have the same SHA-256 as ours. `npm.cmd test` runs the tests. `npm.cmd run` by itself only lists the commands: those that begin with `trial` open a window and try the program there, with stand-ins and made-up projects.

The compiler fills several gigabytes in `target`. `py build_room.py` shows how much space it takes and can clear it.

## Remove it

If the computer will no longer be yours, first log out of the accounts in their sessions. Take what you need from the separate copies, the kept versions, the ideas and the drafts: they go with the folder below. Then uninstall the program in the Windows settings and delete `%LOCALAPPDATA%\Project Desk`. Your projects, Claude Code and Codex stay.

## Questions, bugs, changes

Open an [issue](https://github.com/petar-teodosiev/all-ai-projects/issues), in English or in Bulgarian. Leave out keys, names and text from sessions. A security problem is reported [another way](SECURITY.md). This is the work of one person, so an answer is not promised.

This repository is a copy, made for each version from the folder where the work is done. A change that you send is carried over by hand, so ask in an issue before you make a large one.

Most of the code was written by Claude, a model from Anthropic, directed by the author.

## Licence

[MIT](LICENSE), © 2026 petarteodosiev.com. The licences of other people's work are in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).
