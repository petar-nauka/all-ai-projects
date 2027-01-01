{{NAME}}

Version {{version}}, built on {{built}}
Тази страница на български: Прочети ме.txt

The program is free and open source, under the MIT licence: LICENSE.txt. The third-party parts in it and their licences are in THIRD-PARTY-LICENSES.txt.

[[в папка]]
"{{name}}" brings your projects, your sessions with Claude Code and Codex and a file editor together in one window. It is not installed: it works from the folder that this file is in. What you can do with the program is in part 5.
[[край]]
[[инсталирана]]
"{{name}}" brings your projects, your sessions with Claude Code and Codex and a file editor together in one window. It is installed for your Windows user only. What you can do with it is in part 5, and how to remove it is in part 9.
[[край]]


1. WHAT HAS TO BE HERE

- Windows 11, 64-bit. The program has been tried on nothing else.
- WebView2: the part of Windows that shows the window. Windows 11 usually has it. If it is missing, you get a message instead of the window: "Could not find the WebView2 Runtime". Then download "Evergreen Bootstrapper" from the page of Microsoft, install it and start the app again:

https://developer.microsoft.com/en-us/microsoft-edge/webview2

- Claude Code and Codex, if you are going to use them here. The app does not include them. Without them the window opens, and the files and the editor work, but no session with them starts and you see "was not found on this computer".

Claude Code is installed with this command. Open PowerShell from the Start menu, copy the whole line and press Enter:

winget install Anthropic.ClaudeCode

Codex is installed as its official page says. Open it and copy the command for Windows from there:

https://learn.chatgpt.com/docs/codex/cli

This gives you the newest Codex, and "Conversation" with it has only been checked with version 0.180. If you have another one, the new session opens in a terminal and the program says why. The terminal works with the other versions too.

After you install them, go back to the window of the app. "First steps" in "Overview" checks again by itself and shows what it has found. If it still says "Not found", close the app and start it again. If that does not help either, open a new PowerShell and check whether Windows finds them:

claude --version
codex --version


2. HOW TO START IT

[[в папка]]
Put the whole folder where it is going to stay, for example in "Documents". Open it and double-click project-desk.exe.

When it starts, the program also puts one file outside its folder: its shortcut in the Start menu. So later you can start it from there too, by typing "{{name}}". If you have several versions, the shortcut opens the one that was started last.
[[край]]
[[инсталирана]]
Open the Start menu, type "{{name}}" and press Enter.
[[край]]

If the program is already running, starting it again only shows the same window.

For an icon on the taskbar: while the program is running, right-click its icon there and pin it to the taskbar.


3. WHAT WINDOWS MAY SAY

The program is not signed with a paid certificate, so Windows does not know who made it. This does not mean that Windows has found something bad in it. One of two things may happen:

[[в папка]]
- A blue window, "Windows protected your PC". It appears mostly when the folder came over the internet. If you know that it is from the page of "{{name}}" on GitHub or from a computer of yours, choose "More info" and then "Run anyway".
[[край]]
[[инсталирана]]
- A blue window, "Windows protected your PC". It appears mostly with the installer, when it came over the internet. If you know that it is from the page of "{{name}}" on GitHub or from a computer of yours, choose "More info" and then "Run anyway".
[[край]]

- "Smart App Control" blocks the program and there is no button to start it anyway. This is a stricter protection that is on only on some computers with Windows 11. It cannot let just one program through. Do not turn it off for the app unless you have decided that you want to: turning it off applies to all programs. To see whether it is on, look in "Windows Security" > "App & browser control" > "Smart App Control".

[[в папка]]
If the folder came from somewhere else, such as a chat or an email, do not start it.
[[край]]
[[инсталирана]]
If the installer came from somewhere else, such as a chat or an email, do not start it.
[[край]]


4. FIRST SESSION AND LOGGING IN

You log in once with each account that you are going to use. A login from another computer, or from your ordinary Claude Code and Codex, is not carried over:

1) While there is no project, "Overview" opens "First steps": there you choose a folder and open the first session, then go on from step 3. Later, press "Add a project" or the "+" sign next to the search field on the left and choose a folder. Nothing in it is changed.
2) Under the row of projects is the row with the tabs of the sessions. At its right end are three signs: for Claude Code, for Codex and for a terminal. When there is room, each has its name beside it. Otherwise point at it with the mouse. Press the sign of Claude Code or Codex. The tab of the new session opens, but nothing has started yet.
3) In the tab, choose the account and press "Start". At first there is one for Claude Code and one for Codex, called "Personal". If nobody has logged in with this account yet, the app says so and gives you a button to log in. Press it.
4) The tab now says that it is open for a login, and only the login command runs in it. Log in on the page that opens in the browser. Make sure that it is with the right account. The app does not see or keep the password.
5) Once you have logged in, the login command ends by itself. You do not have to close or type anything. The app checks who is logged in and asks whether it is the right one. Say yes only if it is.

Sometimes the check does not see enough. Then the app opens the program itself, so that you can see which account it has, and says at the top that it is open only for this.

Repeat from step 2 for each further account. Each one has a folder of its own, and they do not mix. Your ordinary Claude Code and Codex, outside the app, stay as they are.

If one account is not enough, for example because you also want one for work, press "Add an account" next to the accounts in the new tab. The program is already chosen, and the name is only for you. "Add" takes you back to the same tab with the new account chosen, and you go on from "Start" in step 3. If you remove the tick that lets it be used in all projects, the account is offered only in this project. The same button is in "Overview", "Accounts"; there, without the tick, the account is not offered until you tick it in "Settings" of a project.

Watch out for the browser: it is often still logged in with the previous account, and then the new one gets the same login too. If so, the app says that this login has already been confirmed. Say no, change the account in the browser and log in again.

For every further session, press a sign again and choose an account. When you point at a tab, a cross appears in it: it closes the session, which stays in the list of closed ones. Right-click a tab to rename it, make it the lead session, close it or remove it. A closed tab comes back from the list of closed ones, next to the signs. Removing a session for good cannot be undone.


5. WHAT YOU CAN DO

- Projects. All of them are on the left. You search by name, and with the right mouse button you put them in favourites and in groups. Next to the name you see how many sessions are working and how many need you. The tabs of the projects at the top are arranged by dragging.
- Groups. Once projects are in groups, the tabs at the top stand in them too: first the name of the group, then its projects. Press the name to collapse or expand it. Collapsed, it shows how many are working and how many need you in it, and the project that you are looking at stays beside it. A tab goes into a group and out of it by dragging, with the right mouse button or with Ctrl+Shift+arrow, and the whole group is moved by its name. At the top and on the left, groups are collapsed separately.
- A new project with Project Harness. A few files tell every session what the project is, what it must not do and how far the work has got. After "Add a project", press "See what would be written": you see every file before it is written. "Small" is 13 files, "Medium" 24, "Large" 37. Then "Give to a session to fill them in with you…" puts a ready text in the field of a session, and you press Enter. "Undo" moves what was written to the Recycle Bin, but a file that you have changed stays. For an older project: right-click it and choose "Set up with Project Harness…". What it does not do: it does not change a file that is already there, and writes nothing in a project that already has AGENTS.md or CLAUDE.md. The files are in English. One of them starts a check whenever a session of Claude Code begins: this is written next to it and you can leave it out. The check needs Python. It has been tried only with made-up projects.
- The two signs at the top left. The first shows and hides the list of projects, the second opens "Overview". Point at them with the mouse to see the name and the key.
- Sessions. In each project you start Claude Code, Codex or a plain terminal, each in a tab of its own.
- Conversation with Codex. You write to it without a terminal, give it a picture or a file and choose the model. It asks about every command and change, and you allow or deny. If you do not want to be asked, press "Permission from: you" under the field. "Codex on its own" means that a second agent of Codex decides in your place: what it allowed, what it denied and why is written in the conversation, but it can be wrong. It is not limited to the project: if you ask it to delete something outside the project, "Codex on its own" may allow that. "nobody, everything is allowed" means that Codex asks nobody, can change and delete files anywhere you can, and can send things over the internet. It needs a second press, and while it applies, a red line says so above the conversation, on the tab and in "Overview". The choice is for this conversation only, and after the app is closed you give permission again. You can choose "you" while Codex is working too: with "Codex on its own" it applies when the turn has ended, and with "nobody, everything is allowed" it stops the turn at once. In a terminal with Codex, the command /resume is typed into Codex itself: if you use it to open a conversation that you held with "nobody, everything is allowed", it can come back that way, and the app does not show it. Before this version "you" and "Codex on its own" were tried with the real Codex only once and outside the window of the app, and "nobody, everything is allowed" only with a stand-in.
- A project's settings for Codex. When the project has a .codex/ folder, you see before the conversation what is written there and choose whether Codex may use it. With "Yes" the programs named there start by themselves. With "No" Codex starts without them and without the project's AGENTS.md file, only reads and asks before changes, unless you have chosen "nobody, everything is allowed". The answer is remembered until what is written there changes. In a terminal Codex itself asks, but not for a project that the account already trusts. In such a project a change in .codex/ can take effect in the terminal without a question, even if you do not start Codex again: after /new, /clear, /fork, /resume or a setting changed in Codex itself.
- Conversation with Claude Code, a trial. In the tab of a new session, choose the conversation and write without a terminal, as with Codex. Requests for permission come to you. The exception is what the settings of the project itself already allow: that happens without a question. If you do not want to be asked at every step, choose "Claude on its own" under the field. Then Claude Code judges by itself and asks only about some of the risky things, but it can also be wrong, so choose it for projects that you also have in Git or in a copy. It applies only to this session, also after "New conversation" in it, and is changed between two turns. You can choose "you" while Claude is working too: it applies when the turn has ended, before the next message. If Claude is still working on something in the background at the moment of the change, it stops when you go back to being asked. Not every model and account has this: if it is missing, the program says so and nothing goes on until you choose. A button above the conversation continues it in a terminal, with the same choice of who allows, and the menu of the tab brings it back. What is said in the terminal is not seen in the conversation, but Claude remembers it. It is called a trial because before this version it had been tried only with a stand-in for Claude Code.
- Earlier conversations. The button above a conversation with Codex shows the old ones. You find one by its name or its first words and continue it.
- Queue and quotation. While Codex is working, "Queue" keeps your next message waiting. Select a sentence from its answer, and "Quote" puts it in the field.
- Searching in what was said. In "Earlier conversations" you also find a conversation by a word in it.
- Two sessions side by side. Right-click a tab and choose to show it on the right, or press Ctrl+Shift+\. The line between the two is moved with the mouse. The cross in a half goes back to one, and nothing stops.
- Files. You open them from the tree, search in them, edit and save. The editor really saves. What is not saved is kept as a draft, and what you delete goes to the Recycle Bin.
- A file in another program. Right-click a file and choose "Open with the default program" (a spreadsheet opens in Excel) or "Show in the folder". On a folder it is "Open the folder". "Copy the path" takes the whole path of the file or folder, so that you can paste it elsewhere. Programs and scripts are not started from here: the choice is greyed out, and you start them from the folder.
- Account and limit. At the very bottom, under "Files", you see which account the session in front has, how much is left of the five hours and of the week, when they reset and how long ago the number was reported. Press the name of the account to collapse it. Codex is read when it starts and with "Read again". Claude Code in a conversation says by itself only how close the limit is, sometimes without a percentage. So the app asks it for the percentages after the conversation starts and at the end of a turn, but not more often than once in 5 minutes; you ask with "Read again". Then you also see the week of a single model. If Claude Code gives no percentages, the field says so. Claude Code in a terminal says it only if you press "Turn on" in the field: then your own status line, if you have one, is not seen in the sessions started from here. This applies to that account, from the next start of the session, and is turned off in the same place. Before this version it had been tried only with stand-ins.
- Limits. The button "Limits" in "Overview" and "All accounts" under the files open one page with all accounts: how much is left, when it resets and when that was reported. Opening it asks nobody. Codex is read with "Read", also without a session. Claude Code gives the number once you start a conversation with the account. The last numbers stay after you close the program, in the data folder, in limits-told.json. There is no email address in it. When a number is old, the page says so. When you choose an account for a new session, the same stands briefly beside its name. It has been tried only with stand-ins.
- A file or an excerpt to a session. You give a file with the right mouse button. For an excerpt, select the text and press "Send the excerpt". The program only puts it in the session, and you press Enter.
- Ready messages. You write a text once and then send it to a session with a key. Ctrl+Shift+G opens the list above the session in front: you type two letters and press Enter, and Shift+Enter only puts the text in the field. One is there already: "Write down where you are". The texts are written in "Overview", "Messages". With "To several sessions…" one message goes to those that you tick, and you see which is working, which is done and which needs you. The texts are not encrypted, so do not write passwords or keys in them.
- A message at a set time. With "At a set time…" one message goes to one session, once: at the time that you choose, or when the limit resets. The computer must be awake, the app open and the session running. The message is shown above the session, and you remove it from there. If the session needs your answer then, or it is not certain that the terminal is empty, it does not go and the program tells you why. Codex in a terminal takes no message at a set time: you press Enter there. Before this version it had been tried only with stand-ins.
- Changes. In a project with Git, the "Changes" button shows which files have changed and compares the old with the new.
- Tasks. One lead session proposes tasks, you approve them and hand them over to the others.
- Checking a task. Next to each condition you see how it is known to be met: the app saw a command finish, the session says so, or you have checked it. What the session says is not enough. Open a task that waits for review and write next to the condition how you checked it, or use "Choose a command…" to point at the command that proves it, then "This is the check". If the files change afterwards, it says: "The check was made before the latest changes. A new check is needed." For an accepted task the app watches for this for 7 days. Once you have looked at them, "I checked them, they are fine" makes the check valid again, for the files as they are now. You accept the task itself with "Accept". What it does not do: it does not know whether the command really checks the condition; you judge that. Commands are seen only in a conversation with Claude Code or Codex, not in a terminal. If Claude Code runs a command with cd, nothing is marked by itself until that program is closed, but you can still choose the command yourself. A changed file that kept its old time may not be noticed. A file that you save in another program is noticed when you open "Tasks", when a turn ends or when you press "Accept". It has been tried only with made-up tasks and with stand-ins for both programs.
- Table. Several sessions think one after another about one question of yours, in one shared file. Press "Table" in the row of the sessions, then "New table". With "Give a turn…" you choose which session writes now: the program puts the text in it, and you press Enter. In "What it calls you" you choose the name by which the texts speak of you. If there are models from different providers at the table, the program first asks you whether they may read the same words. The files are in the folder shared-tables of the project.
- Independent opinions. In "Table" press "New table" and choose "Independent opinions". You write one question and tick from two to eight: sessions of the project or models of Ollama. With "Ask" the question goes to all of them at once, without another press. Nobody sees the answer of another, and you see them when the last one is done: beside each other, without names until you choose. With "Compare…" one model says where they agree and where not; it may be wrong. They go into a file of the project only with "Save in the project". A session uses one message of its subscription. A model of Ollama is paid, and beside it you see the most that it can cost; it sees only the question and not the files.
- Overview. In one place you see who is working, who is done and who needs an answer from you. A Windows notification from "{{name}}" also comes: the project is at the top, and the session and what has happened are under it. The first time you start the program, it may appear under the name "Windows PowerShell".
- Processes. It shows how much memory and processor time each session uses. Press "Processes" in the line at the very bottom. Where it says "It can be stopped.", the button "Stop" stops the program of the session, and the conversation continues later with "Continue". Where something could be lost, there is no button and it says why. "Shared by all" is what cannot be divided by session. What it does not do: it does not see what Docker, WSL and programs that were running before do for the sessions. A terminal with Codex is not offered for stopping.
- What you missed. If you have been away for at least an hour, a line appears over the project, for example "From 12:43 to 14:43: 1 finished turn". Press a number and you go to it. "Take me back" opens the session that you wrote to last, or the file that you saved last. The cross removes the line. In "Overview" those that need you are sorted by importance: first the requests for permission, then the other questions, then the errors. What it does not do: it does not say what was done, it only counts.
- A login from Windows. If you have a key, an access token or a cloud service for Claude Code in the Windows environment variables, it does not apply here until you say so. In "Accounts", tick "Use the login set in Windows" for one account. A key is billed by usage, not from your subscription, so every start waits for you to press "paid". If you remove the tick, a terminal that already works with this login goes on being paid until you stop it. Before this version it had been tried only with a stand-in and a made-up key.
- Accounts. In "Overview", "Accounts" you add accounts, rename them or take them off the list. An account that is off the list is not offered and its sessions wait, but nothing is deleted and nobody is logged out of it. When you put it back on the list, everything is as it was.
- Ideas. Ctrl+Shift+I opens a small field from anywhere, also while you are in a terminal. You write, Enter saves it and you are where you were. Esc only closes the field: what you wrote waits for the next time, also after a new start. The "Ideas" page is opened from "Overview" or with the right mouse button on the tab of a project. From there an idea goes into the field of a session, without being sent, or becomes the beginning of a proposed task.
- Ideas in a file. At first they are kept only in the program. With "Keep them in a file of the project…" you choose a new or an existing .md file in the project folder, and the sessions can read it. The program only adds at its end. The file goes into Git and into the file from "Save the project…", so do not write passwords in it. Ideas that are not in a file do not go into "Save the project…". If you take a project off the list, its ideas stay in "Ideas", without a project.
- Day. "Overview", "Day" shows, project by project, what the sessions have done: how much time and how many turns, which tasks you have accepted, how many files have changed today and how many commits there are in Git. The hours are those of the sessions, not yours. For a terminal with Codex only how long it was open is known. With "Write a summary…" the program makes a text and puts it in the field of a session, without sending it. The record is only on this computer: hours, numbers and states, without names and without text. It is kept for 14 days. Under the page you can stop it or delete everything. It does not go into "Save the project…".
- End of day. Before you stop working, you see here which session has written down where it got to. Open "Overview", "End of day". Tick the sessions without a record and ask them with one press: each gets the text that stands there, and that is one message from its limit. Once the session writes a file, it says "The record was found", and "Open the record" opens it. What it does not do: "found" means only that a text file was written after the message. Look in the file to see whether it is good. A file that the session wrote with a command is not seen, and for a terminal with Codex it is not known when it finishes. It has been tried only with stand-ins.
- End of day, for Codex and for the closed ones. The record is found in a conversation with Codex too. A session that you have closed is listed only on the day it worked, and it cannot be asked.
- Other models, a trial. Claude Code can work with a model from Ollama instead of Claude. It is paid from your credit there, by the amount of text, and not from your Claude subscription. How to do it: at ollama.com, create a key just for this and load a small credit, without automatic top-up. Add the key in "Secrets", for no project. Then in "Accounts" press "Add an account" and choose another model with a key, the key and the model. Finally tick it in "Settings" of the project. In the tab of a new session, choose the other model as the program. Before the first message you see where the text goes, what it costs and who allows. Every start waits for you to press "paid".
- What to know about the other models. Whatever you write and whatever the session reads from the project goes to Ollama. Such a session cannot write to your other sessions of Claude Code, and they cannot write to it. So it cannot send messages to its own helpers either while they are working. "Claude on its own" is not available: you allow. How much you have spent is only at ollama.com; the "See the spending" button takes you there. If you change the key in "Secrets", choose it again in "Accounts". If you take the account away from the project while a session is working with it, the conversation stops sending. The terminal goes on and is paid until you stop it. If you take the project from a file on another computer, the key does not come with it: put the account back there from "Accounts", choose a key for it, and do not log in to it with your Claude account. It is called a trial because before this version it had been tried only with a stand-in, without a real key.
- OpenCode, a trial. A third program for a conversation, in which a model from Ollama answers. You need OpenCode 2.6.7, installed by you, and a key from ollama.com in "Secrets". In "Accounts" press "Add an account", choose "OpenCode with a key", the key and the model, and tick it in "Settings" of the project. In a new session choose OpenCode and press "Start, paid". It asks about every change, command, helper and search in the text of files. Without asking it reads the files in the project, except .env. Under the field you see how much has been spent so far by our count. That is not an invoice. What it does not do: there is no terminal, no way to always allow something and no limit for the day. It takes no part in the tasks or the shared table and does not use the keys from "Secrets". It takes no message while it is working. "Stop" stops the whole of OpenCode, and the next message starts it again. A helper that you have allowed can go on working, and costing money, after the answer. The app says so and gives you a button to stop it. The real OpenCode has been tried with real models mostly outside the window. In the window itself it has done one small made-up task, with one model.
- Secrets. The "Secrets" page is opened from "Overview". There you keep keys and passwords and choose which projects each one is for: chosen ones, or all of them, including new ones. For all means that a session in any project can ask for it. The program still asks you. "Copy" puts one on the Windows clipboard and clears it after 30 seconds. What the page protects from and what it does not is in part 6.
- A session uses a key. Claude Code or Codex can ask for a key from "Secrets" for one command, without seeing it. A question appears at the top right: which session, which key and the whole command. You allow it only this time or until the end of the session, or you say no. The command gets the key, so allow only one that you understand. For the session to know that it can ask, open "Secrets", then the part about using them, and copy the line for CLAUDE.md (for Claude Code) or AGENTS.md (for Codex) in the folder of the project. The session reads it when it begins, so start a new one afterwards. Before this version it had been tried only with stand-ins for Claude Code and Codex.
- A password for the keys. In "Secrets" press "Lock with a password". Without the password nobody can see a key, copy it or give it to a session, while the names stay visible. You unlock when you need a key, and it locks again when you close the app, when you lock Windows or when the computer sleeps. You can open it with Windows Hello too: a face, a finger or a PIN. A session that you allowed until its end goes on using the key after the locking. A forgotten password cannot be recovered: you get the keys again from where they came. Windows Hello has not been tried for real yet, only with a made-up answer.
- MCP servers, a trial. An MCP server is a program or an address that gives a session with Claude Code or Codex more tools, for example your workflows in n8n. You add it once: open "Secrets", then "MCP servers", type the program or the address, choose the projects and, if it needs one, a key. Before you say yes, you see exactly what will start. The server starts with every new session in those projects (for Codex, only in "Conversation"), and the key goes only to it: the session does not see it. If the line, the program or a file in it changes, the server does not start until you have looked at it again. Which tool needs your permission is decided by Claude Code, as before. In "Conversation" Codex asks you before each one, unless you have chosen "nobody, everything is allowed"; with "Codex on its own" its second agent decides. Codex in a terminal gets no servers from this list: there it can read the project's settings again in the middle of the work, and a session could give itself permission for a tool.
- What to know about the MCP servers. The program runs with your rights, and the address belongs to somebody else: add only those that you trust. npx, uvx and the like are taken only with an exact version. The address has to begin with https://, unless it is on this computer. If a key is chosen for the address, the app asks it and not the session, and the key does not go to another address to which it redirects. For an address on this computer the key goes only to the program or the service that you saw listening there, and not when it is seen that a session started it. What such a server sends by itself, without being asked, does not reach the session. While the server runs, every program with your rights can read the key from it. There is no login in the browser: leave such an address without a key, and it is only for Claude Code. Before this version it had been tried only with made-up servers, without a real n8n and without Docker.
- Helpers, a trial. A session with Claude Code or Codex can give a small task to a cheaper model from Ollama and read the answer. The model gets only the text of the task. It reads and changes no files. To switch it on: add a key from ollama.com to "Secrets" for this project. Then, in "Overview", on the row of the project, press "Helpers", tick a model, choose the key and type how much it may cost per day at most. Until you do that, no session gets a helper. For the session to know about them, use "Copy" there to take the line for CLAUDE.md or AGENTS.md, and start a new session.
- What to know about the helpers. The text of the task goes to Ollama. Before that the program looks in it for the values from "Secrets" and stops the task if it finds one. It does not recognise a value under 8 characters, or a password that is not in "Secrets". A question appears at the top right with the model, the task and how much it costs at most. "Until the end of the session" is only for this model and for an answer of up to that length. The helpers that are working are shown at the top right and are stopped from there. The limit for the day is counted here by the prices of Ollama, read on the date that the page shows. Your bill is with them and may be different. A session with "Another model" gets no helper. Before this version the program had been tried only with a made-up service, without the real Ollama.
- A project in one file. For another computer or as a backup. How it is done is after the keys.
- Closing. If something is working or not saved, the program asks. You can hide it, and everything goes on working: the icon is at the bottom right, by the clock. Or you can stop the programs and close. If there is also an unsaved file, choose the button that saves it first.
- A new start. The tabs and the last text are there, but nothing starts by itself. Press "Continue" in the session. You can type right after "Start" or "Continue": what you type waits in a small field at the bottom and goes into the program when it is ready. You press Enter. If the program does not start, the text stays in the field with "Copy" and "Remove".
- Appearance. The button is at the bottom right: language (Bulgarian or English), light or dark theme, colours, the look of the buttons and whether the text of the sessions is kept.

Keys that save time:

Ctrl+K            goes to a project or a session by name
Ctrl+Shift+J      opens "Overview" at those that need an answer from you
Ctrl+Shift+N      opens a new session like the last one
Ctrl+Shift+D      shows the changes in the project
Ctrl+Shift+B      hides and shows the projects on the left
Ctrl+Shift+T      opens "Secrets" and takes you back to where you were
Ctrl+Shift+I      opens the field for a new idea
Ctrl+Shift+G      opens the ready messages for the session in front
Ctrl+Shift+Y      goes to the question about a key, and Esc gives the keyboard back
Ctrl+P            opens a file by name
Ctrl+Shift+F      searches in the files
Ctrl+Shift+E      opens "Send the excerpt" for the selected text
Ctrl+Shift+\      shows two sessions side by side or only one
Ctrl+Shift+[      moves the keyboard to the left session
Ctrl+Shift+]      moves the keyboard to the right session
Ctrl+S            saves the file

These are the keys at first. If one does not suit you, open "Overview", then "Keys", and press "Change" next to the command. All the others are there too.

A project on another computer, with a USB drive:

1) Right-click the project on the left and choose "Save the project…". Choose the drive. It becomes one file: with the files of the project, the history of Git, the text of the sessions and the unsaved drafts. At the end the program checks it and says what was left out.
2) On the other computer, start the app, open "Overview", choose to take a project from a file and pick the file on the drive. Then choose an empty folder for the project.
3) If the project is already there too, the program shows what differs and you choose what to take. What is replaced stays in a separate file.
4) Do you want a replaced file back? Press "Show" next to the name of the separate file, or find it later where you take a project from a file, among what was replaced before. Open it with a double click: in "files" everything is arranged as in the project. Copy the file from there to its place. A draft and the text of a session can only be read there; they do not go back into the program.

The logins of the accounts and the keys from "Secrets" do not go into the file. Files that look like keys and passwords go in only if you tick them. But if a program has written a password in a session, it is in the text: lock the file with a password if somebody else may get hold of the drive. A forgotten password cannot be recovered.

The text of the sessions is seen there too, but Claude Code and Codex do not remember the conversation: the next message starts a new one. If you tick "Give Claude Code the text above too", for Codex with its name, it reads the text with your first message, and this counts toward the limit. This is also how you make a backup: keep the file on another drive. Where you take a project from a file, you can also check whether the copy is whole.

For Claude Code there is also another way. In "Save the project…" tick "Claude Code’s own records too, so that the conversations themselves can continue". Then the same conversation continues on the other computer, and Claude Code remembers it. The records hold everything the sessions have read, also passwords and keys, so lock the file with a password and import records only from someone you trust. In a terminal the conversation may also continue with the goal and the scheduled tasks that it had. You tick it each time. It is not there for Codex. If the conversation is already on the other computer, the one there stays. It has not been tried yet with a real conversation on another computer.


6. WHERE THE DATA IS

In the folder of this Windows user. To see it, copy this into the address bar of Explorer and press Enter:

%LOCALAPPDATA%\Project Desk

The folder has the first name of the program. It holds the list of projects, the sessions, their last text, the tasks, the ideas, the ready messages, the drafts of unsaved texts, the keys from "Secrets" and the logins of the accounts. Do not copy it to another computer and do not give it to anybody: whoever has it can get in with your accounts. The text of the sessions, the ideas and the messages are not encrypted. If a program has written a password, that is there too.

The folder "replaced" holds what was replaced when you took a project from a file. Nothing there is deleted by itself. If in "Appearance" you choose not to keep the text of the sessions after closing, the replaced texts of the sessions are deleted too, and the files and the drafts stay.

The keys from "Secrets" are in the file secrets.desk. Windows encrypts it and opens it only for you and only on this computer. So the keys are not carried over with a copied folder: on the other computer you add them again. And five more things about them:

- If your Windows password is reset, and not changed, the file may no longer open. Have a way to get each key again from where it came.
- "Secrets" does not protect from a program that runs in your name, and Claude Code and Codex are such programs. Through the app a session uses a key only after your yes, but the file is no barrier to a program that looks for it on purpose. With a password from "Lock with a password" such a program cannot take the keys while they are locked. While they are unlocked, it can.
- The file secret-uses.jsonl says which session used which key and with what command. The keys themselves are not there.
- If the program is ended by force within 30 seconds after "Copy", what was copied stays. Copy something else over it.
- When you paste a key into "Secrets", its copy stays on the Windows clipboard: the program clears only what it has copied itself. Copy something else over it. If you use the clipboard history, press Win+V and delete it from there too, from the three dots beside it.

Do not put the database back by hand: do not delete project-desk.sqlite and do not put an old copy in its place. Drafts and tasks of one project may appear in another.

The projects themselves stay in their own folders.


7. A NEW VERSION

[[в папка]]
Close the app, delete the old folder of the program and put the new one in its place. The data is elsewhere and stays.
[[край]]
[[инсталирана]]
Close the app and start the new installer. It says that there is an older version here. Choose "Put this version over the current one" and press "Next". The data is elsewhere and stays.

If it says that there is a newer version here, close it. An older one may not open your data.
[[край]]

The app can tell you that there is a new version. It asks you once, and later you can change it in "Diagnostics", "Check for a new version". If you let it, it asks GitHub once a day which version is the latest, and again after four hours if it got no answer that it understands. Nothing about you or your projects is sent, but GitHub sees your internet address and that you are asking about this program. Nothing is downloaded automatically: the button "Open the page" opens the page in your browser, and you download it from there yourself.

When it starts for the first time, a new version may add to your data. Before that it makes a copy by itself, in the folder "database-copies" beside it. After that an older version does not open the data: it says that an older program was opened, and nothing in the data is changed.

Claude Code and Codex started from here do not update themselves, because an update can stop the sessions that are working. The tab of a new session says which version you have, with a button "How to update". First stop the sessions, then update.


8. IF SOMETHING GOES WRONG

- A file is missing after the program or the computer stopped suddenly while saving. This is rare. Start the app, open the project and press "Create the file again": the text from the last Ctrl+S comes back. Next to the file you may see two with strange names: ".desk-....tmp" has the new text, and "~RF....TMP" the old one. Delete them only when you see that the file is all right.

- The last words that you wrote in a file are missing after the program stopped suddenly. The draft is saved one second after you stop typing, and while you type without a pause, every ten seconds. So what you typed in the last seconds may be lost, about ten at most. When you write for long, press Ctrl+S: then the text is saved in the file itself.

- At the start you see an error in the database with the projects. The files in your projects are not affected. Close the window, write down the exact words and change nothing in the folder with the data.

- After a new start "Overview" shows that nobody needs you. This is on purpose: nothing is working yet. Who needed you is written on its tab: that it was waiting for you before the closing.

- In a narrow half with a conversation, the row above it shows only two or three letters of the state and of the account. They are written in full on the tab of the session. If Codex is started and there is even less room, the buttons in the row do not fit: "Stop the process" may cover the other half, and the cross may be hidden or not react. Then collapse the files with the line above them, hide the projects with Ctrl+Shift+B or go back to one session with Ctrl+Shift+\.

- A conversation with Codex does not start because of its version. Right-click the tab, choose to open it in a terminal and start the session.

- A session or a login does not connect, and the computer is in a network with a proxy or with certificates of its own. Open "Overview", then "Diagnostics", and look at "Network with a proxy or its own certificates". It says which settings are set in Windows. Tick "Pass them on to sessions and terminals" and start the session again.

- In a conversation with Claude Code a red line appears, for example about something that Claude Code has sent. Write down the exact words and press "Stop the process". The conversation stays. Continue it in a terminal with the button above it.


9. HOW TO REMOVE EVERYTHING

1) Log out of the accounts, if the computer will no longer be yours: for each account, open a session of it in a terminal and type /logout. If you have taken an account off the list, first put it back: taking it off does not log out of it. If the session is a conversation, first stop it with "Stop the process", then right-click its tab, choose to open it in a terminal and start it.
2) Close the app. If its icon is at the bottom right by the clock, right-click it and choose to stop everything and close.
[[в папка]]
3) Delete the folder of the program. Then also delete its shortcut in the Start menu, the file "{{name}}" in this folder. To see it, copy this into the address bar of Explorer and press Enter:

%APPDATA%\Microsoft\Windows\Start Menu\Programs

[[край]]
[[инсталирана]]
3) Open the settings of Windows, find "{{name}}" among the installed apps and choose to uninstall it. The program, the files beside it and its shortcut in the Start menu are removed.
[[край]]
4) Delete the folder with the data from part 6. With it go the logins, the list of projects, the text of the sessions, the tasks, the drafts, the keys from "Secrets" and everything that was replaced when you took a project from a file. Before that, save the texts, the keys and the files that you need.

If Windows says that something in the folder is in use, wait two minutes and try again: the parts of WebView2 sometimes stay a little after the window.

Your projects, Claude Code and Codex stay. If you do not need them any more either, remove them separately.
