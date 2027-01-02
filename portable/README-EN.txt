{{NAME}}

Version {{version}}, built on {{built}}
Тази страница на български: Прочети ме.txt

The app is free and open source, under the MIT licence: LICENSE.txt. The third-party parts in it and their licences are in THIRD-PARTY-LICENSES.txt.

[[в папка]]
"{{name}}" brings your projects, your sessions with Claude Code and Codex and a file editor together in one window. It is not installed: it works from the folder that this file is in. What you can do with the app is in part 5.
[[край]]
[[инсталирана]]
"{{name}}" brings your projects, your sessions with Claude Code and Codex and a file editor together in one window. It is installed for your Windows user only. What you can do with it is in part 5, and how to remove it is in part 9.
[[край]]


1. WHAT HAS TO BE HERE

- Windows 11, 64-bit. The app has been tried on nothing else.
- WebView2: the part of Windows that shows the window. Windows 11 usually has it. If it is missing, you get a message instead of the window: "Could not find the WebView2 Runtime". Then download "Evergreen Bootstrapper" from the page of Microsoft, install it and start the app again:

https://developer.microsoft.com/en-us/microsoft-edge/webview2

- Claude Code and Codex, if you are going to use them here. The app does not include them. Without them the window opens, and the files and the editor work, but no session with them starts and you see "was not found on this computer".

Claude Code is installed with this command. Open PowerShell from the Start menu, copy the whole line and press Enter:

winget install Anthropic.ClaudeCode

Codex is installed as its official page says. Open it and copy the command for Windows from there:

https://learn.chatgpt.com/docs/codex/cli

This gives you the newest Codex, and "Conversation" with it has only been checked with version 0.180. If you have a newer one, the app checks whether it understands its messages and asks you before it starts. If it is older, or the app does not understand it, it works in a terminal and the app says why.

After you install them, go back to the window of the app. "First steps" in "Overview" checks again by itself and shows what it has found. If it still says "Not found", close the app and start it again. If that does not help either, open a new PowerShell and check whether Windows finds them:

claude --version
codex --version


2. HOW TO START IT

[[в папка]]
Put the whole folder where it is going to stay, for example in "Documents". Open it and double-click project-desk.exe.

When it starts, the app also puts one file outside its folder: its shortcut in the Start menu. So later you can start it from there too, by typing "{{name}}". If you have several versions, the shortcut opens the one that was started last.
[[край]]
[[инсталирана]]
Open the Start menu, type "{{name}}" and press Enter.
[[край]]

If the app is already running, starting it again only shows the same window.

For an icon on the taskbar: while the app is running, right-click its icon there and pin it to the taskbar.


3. WHAT WINDOWS MAY SAY

The app is not signed with a paid certificate, so Windows does not know who made it. This does not mean that Windows has found something bad in it. One of two things may happen:

[[в папка]]
- A blue window, "Windows protected your PC". It appears mostly when the folder came over the internet. If you know that it is from the page of "{{name}}" on GitHub or from a computer of yours, choose "More info" and then "Run anyway".
[[край]]
[[инсталирана]]
- A blue window, "Windows protected your PC". It appears mostly with the installer, when it came over the internet. If you know that it is from the page of "{{name}}" on GitHub or from a computer of yours, choose "More info" and then "Run anyway".
[[край]]

- "Smart App Control" blocks the app and there is no button to start it anyway. This is a stricter protection that is on only on some computers with Windows 11. It cannot let just one program through. Do not turn it off for the app unless you have decided that you want to: turning it off applies to all programs. To see whether it is on, look in "Windows Security" > "App & browser control" > "Smart App Control".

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

The questions are those of the page "Help" in the app itself. There is a search there too.

{{questions}}

Keys that save time:

Ctrl+K            finds a project, session, page, settings or command by a word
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
Ctrl and +        makes the letters larger by half a point, in the terminal or the file where you type
Ctrl and -        makes them smaller
Ctrl and 0        brings back the first size

These are the keys at first. If one does not suit you, open "Settings", press "See and change all…" under "Keys", and then "Change" next to the command. All the others are there too.

A project on another computer, with a USB drive:

1) Right-click the project on the left and choose "Save the project…". Choose the drive. It becomes one file: with the files of the project, the history of Git, the text of the sessions and the unsaved drafts. At the end the app checks it and says what was left out.
2) On the other computer, start the app, open "Overview", choose to take a project from a file and pick the file on the drive. Then choose an empty folder for the project.
3) If the project is already there too, the app shows what differs and you choose what to take. What is replaced stays in a separate file.
4) Do you want a replaced file back? Press "Show" next to the name of the separate file, or find it later where you take a project from a file, among what was replaced before. Open it with a double click: in "files" everything is arranged as in the project. Copy the file from there to its place. A draft and the text of a session can only be read there; they do not go back into the app.

The logins of the accounts and the keys from "Secrets" do not go into the file. Files that look like keys and passwords go in only if you tick them. But if a program has written a password in a session, it is in the text: lock the file with a password if somebody else may get hold of the drive. A forgotten password cannot be recovered.

The text of the sessions is seen there too, but Claude Code and Codex do not remember the conversation: the next message starts a new one. If you tick "Give Claude Code the text above too", for Codex with its name, it reads the text with your first message, and this counts toward the limit. This is also how you make a backup: keep the file on another drive. Where you take a project from a file, you can also check whether the copy is whole.

For Claude Code there is also another way. In "Save the project…" tick "Claude Code’s own records too, so that the conversations themselves can continue". Then the same conversation continues on the other computer, and Claude Code remembers it. The records hold everything the sessions have read, also passwords and keys, so lock the file with a password and import records only from someone you trust. In a terminal the conversation may also continue with the goal and the scheduled tasks that it had. You tick it each time. It is not there for Codex. If the conversation is already on the other computer, the one there stays. It has not been tried yet with a real conversation on another computer.


6. WHERE THE DATA IS

In the folder of this Windows user. To see it, copy this into the address bar of Explorer and press Enter:

%LOCALAPPDATA%\Project Desk

The folder has the first name of the app. It holds the list of projects, the sessions, their last text, the tasks, the ideas, the ready messages, the notes in "Changes", the drafts of unsaved texts, the keys from "Secrets" and the logins of the accounts. Do not copy it to another computer and do not give it to anybody: whoever has it can get in with your accounts. The text of the sessions, the ideas and the messages are not encrypted. If a program has written a password, that is there too.

The folder "replaced" holds what was replaced when you took a project from a file. Nothing there is deleted by itself. If in "Settings" you choose not to keep the text of the sessions after closing, the replaced texts of the sessions are deleted too, and the files and the drafts stay.

The keys from "Secrets" are in the file secrets.desk. Windows encrypts it and opens it only for you and only on this computer. So the keys are not carried over with a copied folder: on the other computer you add them again. And five more things about them:

- If your Windows password is reset, and not changed, the file may no longer open. Have a way to get each key again from where it came.
- "Secrets" does not protect from a program that runs in your name, and Claude Code and Codex are such programs. Through the app a session uses a key only after your yes, but the file is no barrier to a program that looks for it on purpose. With a password from "Lock with a password" such a program cannot take the keys while they are locked. While they are unlocked, it can.
- The file secret-uses.jsonl says which session used which key and with what command. The keys themselves are not there.
- If the app is ended by force within 30 seconds after "Copy", what was copied stays. Copy something else over it.
- When you paste a key into "Secrets", its copy stays on the Windows clipboard: the app clears only what it has copied itself. Copy something else over it. If you use the clipboard history, press Win+V and delete it from there too, from the three dots beside it.

Do not put the database back by hand: do not delete project-desk.sqlite and do not put an old copy in its place. Drafts and tasks of one project may appear in another.

The projects themselves stay in their own folders.

Who gives permission, what leaves the computer and whom you trust:

- Conversation with Codex. You write to it without a terminal, give it a picture or a file and choose the model. It asks about every command and change, and you allow or deny. If you do not want to be asked, press "Permission from: you" under the field. "Codex on its own" means that a second agent of Codex decides in your place: what it allowed, what it denied and why is written in the conversation, but it can be wrong. It is not limited to the project: if you ask it to delete something outside the project, "Codex on its own" may allow that. "nobody, everything is allowed" means that Codex asks nobody, can change and delete files anywhere you can, and can send things over the internet. It needs a second press, and while it applies, a red line says so above the conversation, on the tab and in "Overview". The choice is for this conversation only, and after the app is closed you give permission again. You can choose "you" while Codex is working too: with "Codex on its own" it applies when the turn has ended, and with "nobody, everything is allowed" it stops the turn at once. In a terminal with Codex, the command /resume is typed into Codex itself: if you use it to open a conversation that you held with "nobody, everything is allowed", it can come back that way, and the app does not show it. Before this version "you" and "Codex on its own" were tried with the real Codex only once and outside the window of the app, and "nobody, everything is allowed" only with a stand-in.
- A project's settings for Codex. When the project has a .codex/ folder, you see before the conversation what is written there and choose whether Codex may use it. With "Yes" the programs named there start by themselves. With "No" Codex starts without them and without the project's AGENTS.md file, only reads and asks before changes, unless you have chosen "nobody, everything is allowed". The answer is remembered until what is written there changes. In a terminal Codex itself asks, but not for a project that the account already trusts. In such a project a change in .codex/ can take effect in the terminal without a question, even if you do not start Codex again: after /new, /clear, /fork, /resume or a setting changed in Codex itself.
- Conversation with Claude Code, a trial. In the tab of a new session, choose the conversation and write without a terminal, as with Codex. Requests for permission come to you. The exception is what the settings of the project itself already allow: that happens without a question. If you do not want to be asked at every step, choose "Claude on its own" under the field. Then Claude Code judges by itself and asks only about some of the risky things, but it can also be wrong, so choose it for projects that you also have in Git or in a copy. It applies only to this session, also after "New conversation" in it, and is changed between two turns. You can choose "you" while Claude is working too: it applies when the turn has ended, before the next message. If Claude is still working on something in the background at the moment of the change, it stops when you go back to being asked. Not every model and account has this: if it is missing, the app says so and nothing goes on until you choose. A button above the conversation continues it in a terminal, with the same choice of who allows, and the menu of the tab brings it back. What is said in the terminal is not seen in the conversation, but Claude remembers it. It is called a trial because before this version it had been tried only with a stand-in for Claude Code.
- An answer from "Overview". When a conversation with Claude Code, Codex or OpenCode wants to run a command, the whole command stands below the row of the session, with "Allow once" and "Deny". If it is long, has a warning or is about files, you can only deny it there or open the session. It has been tried only with stand-ins.
- A login from Windows. If you have a key, an access token or a cloud service for Claude Code in the Windows environment variables, it does not apply here until you say so. In "Accounts", tick "Use the login set in Windows" for one account. A key is billed by usage, not from your subscription, so every start waits for you to press "paid". If you remove the tick, a terminal that already works with this login goes on being paid until you stop it. Before this version it had been tried only with a stand-in and a made-up key.
- Ideas in a file. At first they are kept only in the app. With "Keep them in a file of the project…" you choose a new or an existing .md file in the project folder, and the sessions can read it. The app only adds at its end. The file goes into Git and into the file from "Save the project…", so do not write passwords in it. Ideas that are not in a file do not go into "Save the project…". If you take a project off the list, its ideas stay in "Ideas", without a project.
- Day. The "Day" page, in the menu at the left, shows, project by project, what the sessions have done: how much time and how many turns, which tasks you have accepted, how many files have changed today and how many commits there are in Git. The hours are those of the sessions, not yours. For a terminal with Codex only how long it was open is known. With "Write a summary…" the app makes a text and puts it in the field of a session, without sending it. The record is only on this computer: hours, numbers and states, without names and without text. When exactly each session worked is kept for 14 days, and how many hours for 31 days. Under the page you can stop it or delete everything. It does not go into "Save the project…".
- What each project costs. In "Accounts and limits", "What it costs", you see for 7 or 30 days how much each project was worked on, with how many sessions, how many tokens, and how much money for other models. "Copy" gives a table for Excel. The tokens are what Claude Code and Codex report, and are counted only in conversations, not in terminals. It is not a bill, and for the subscriptions no money is worked out. Nothing is asked and nothing leaves the computer: the numbers are kept for 31 days, only on this computer, without names and without text, and are deleted on the same page.
- Whom the page "Other models" asks. Only the services that you have connected, and Ollama on this computer, at 127.0.0.1:11434, when you press "Connect" or "Refresh", and when you open the page. A key goes only to its own service: ollama.com, openrouter.ai, router.huggingface.co and huggingface.co, api.together.ai, api.fireworks.ai, api.deepinfra.com, or the address that you typed.
- What to know about the other models. Whatever you write and whatever the session reads from the project goes to the service that the model is from. OpenRouter and Hugging Face also pass it on to the company that runs the model. When the model works in Claude Code, such a session cannot write to your other sessions of Claude Code, and they cannot write to it. So it cannot send messages to its own helpers either while they are working. "Claude on its own" is not available: you allow. It does not read .env, but it does read .env.example. It asks about a file that usually holds keys, and about a command that names .env or such a file. So it may also ask about process.env. The command grep through whole folders is refused, because Claude Code has a search of its own that skips .env. A search, or a command that reads and does not say the name, can still show what is in them, without asking. A copy of .env under another name is read freely: files are known only by their names. A command can also read a file with a key whose name is in capital letters, such as SERVER.PEM. In 0.6.1 and older versions it could read .env too, without asking. How much has been spent is shown by the service itself. If it says how much is left, the page shows that. For Ollama, the "See the spending" button takes you there. If you change the key in "Secrets", paste it again in "Other models". If you take the account away from the project while a session is working with it, the conversation stops sending. The terminal goes on and is paid until you stop it. If you take the project from a file on another computer, the key does not come with it: connect the service there in "Other models", and choose the model in the session itself before you start it. It is called a trial because before this version it had been tried only with a stand-in, without a real key.
- OpenCode, a trial. The program for a conversation through which "Another model" works. You need OpenCode 2.6.7. If you do not have it, or yours is another version, press "Download" in "Other models". In a new session choose "Another model", the model from the list, and press "Start". Under "More" you see which program it works through: a model of Ollama in the cloud can also go through Claude Code. It asks about every change, command and helper, about the searches of a helper, and about everything outside the project. Without asking it reads the files in the project, except .env, and searches in them. The search skips .env and files that usually hold keys. In 0.6.0 and 0.6.1 a search you allowed could also send lines from them. Under the field you see how much has been spent so far by our count. That is not an invoice. What it does not do: there is no terminal, no way to always allow something and no limit for the day. "Until the session ends" is offered only for a few known commands that list files or run checks, in exactly the same words, and for the searches of helpers in the project. What the command itself runs is not checked. What is allowed so stands above the conversation, and "Ask again" takes it back. It takes no part in the tasks or the shared table. It takes no message while it is working. "Stop" stops the whole of OpenCode, and the next message starts it again. A helper that you have allowed can go on working, and costing money, after the answer. The app says so and gives you a button to stop it. The real OpenCode has been tried with real models mostly outside the window. In the window itself it has done one small made-up task, with one model.
- Secrets. The "Secrets" page is opened from the menu at the left. There you keep keys and passwords and choose which projects each one is for: chosen ones, or all of them, including new ones. For all means that a session in any project can ask for it. The app still asks you. A new key is for all projects until you choose otherwise. Beside it you can write the address of the server and what it is for. The name, the address and the note are not secret: every session in those projects sees them, and if it works with a model of another company, so does that company. "Copy" puts one on the Windows clipboard and clears it after 30 seconds. What the page protects from and what it does not is in part 6.
- A session uses a key. Claude Code, Codex or OpenCode can ask for a key from "Secrets" for one command, without seeing it. A question appears at the top right: which session, which key and the whole command. You allow it only this time or until the end of the session, or you say no. The command gets the key, so allow only one that you understand. A new session learns by itself at its start which keys there are for it, by name, address and note. You copy nothing, and nothing is written in the folder of the project. You can see exactly what it is told in "Secrets", in the part about using them. A conversation begun before this may not know: tell it to run desk-secret list. If the command names another address than the one you wrote, the question says so, but the app cannot see every place that a command goes to. The real Claude Code and Codex have not been tried with this text yet. Before this version it had been tried only with stand-ins for Claude Code and Codex.
- A password for the keys. In "Secrets" press "Lock with a password". Without the password nobody can see a key, copy it or give it to a session, while the names stay visible. You unlock when you need a key, and it locks again when you close the app, when you lock Windows or when the computer sleeps. You can open it with Windows Hello too: a face, a finger or a PIN. A session that you allowed until its end goes on using the key after the locking. A forgotten password cannot be recovered: you get the keys again from where they came. Windows Hello has not been tried for real yet, only with a made-up answer.
- MCP servers, a trial. An MCP server is a program or an address that gives a session with Claude Code or Codex more tools, for example your workflows in n8n. You add it once: open "Secrets", then "MCP servers", type the program or the address, choose the projects and, if it needs one, a key. Before you say yes, you see exactly what will start. The server starts with every new session in those projects (for Codex, only in "Conversation"), and the key goes only to it: the session does not see it. If the line, the program or a file in it changes, the server does not start until you have looked at it again. Which tool needs your permission is decided by Claude Code, as before. In "Conversation" Codex asks you before each one, unless you have chosen "nobody, everything is allowed"; with "Codex on its own" its second agent decides. Codex in a terminal gets no servers from this list: there it can read the project's settings again in the middle of the work, and a session could give itself permission for a tool.
- What to know about the MCP servers. The program runs with your rights, and the address belongs to somebody else: add only those that you trust. npx, uvx and the like are taken only with an exact version. The address has to begin with https://, unless it is on this computer. If a key is chosen for the address, the app asks it and not the session, and the key does not go to another address to which it redirects. For an address on this computer the key goes only to the program or the service that you saw listening there, and not when it is seen that a session started it. What such a server sends by itself, without being asked, does not reach the session. While the server runs, every program with your rights can read the key from it. There is no login in the browser: leave such an address without a key, and it is only for Claude Code. Before this version it had been tried only with made-up servers, without a real n8n and without Docker.
- What to know about the helpers. The text of the task goes to Ollama. Before that the app looks in it for the values from "Secrets" and stops the task if it finds one. It does not recognise a value under 8 characters, or a password that is not in "Secrets". A question appears at the top right with the model, the task and how much it costs at most. "Until the end of the session" is only for this model and for an answer of up to that length. The helpers that are working are shown at the top right and are stopped from there. The limit for the day is counted here by the prices of Ollama, read on the date that the page shows. Your bill is with them and may be different. A session with "Another model" gets no helper. Before this version the app had been tried only with a made-up service, without the real Ollama.


7. A NEW VERSION

[[в папка]]
Close the app, delete the old folder of the app and put the new one in its place. The data is elsewhere and stays.
[[край]]
[[инсталирана]]
Close the app and start the new installer. It says that there is an older version here. Choose "Put this version over the current one" and press "Next". The data is elsewhere and stays.

If it says that there is a newer version here, close it. An older one may not open your data.
[[край]]

The app can tell you that there is a new version. It asks you once, and later you can change it in "Settings", "Diagnostics", "Check for a new version". If you let it, it asks GitHub once a day which version is the latest, and again after four hours if it got no answer that it understands. At the same time it asks npm which version of OpenCode is the newest, to tell you when there is one newer than the one that was tried. If you allowed the check before npm was named here, the app asks you once more, and until then npm is not asked. Nothing about you or your projects is sent, but GitHub and npm see your internet address: GitHub also that you are asking about this program, and npm that you are asking about OpenCode. Nothing is downloaded automatically: the button "Open the page" opens the page in your browser, and you download it from there yourself. The only thing the app downloads is OpenCode 2.6.7, and only when you press "Download" in "Other models". It comes from registry.npmjs.org, which sees your internet address, and goes into the data folder. Your own OpenCode is not changed.

When it starts for the first time, a new version may add to your data. Before that it makes a copy by itself, in the folder "database-copies" beside it. After that an older version does not open the data: it says that an older program was opened, and nothing in the data is changed.

Claude Code and Codex started from here do not update themselves, because an update can stop the sessions that are working. The tab of a new session says which version you have, with a button "How to update". First stop the sessions, then update.


8. IF SOMETHING GOES WRONG

- A file is missing after the app or the computer stopped suddenly while saving. This is rare. Start the app, open the project and press "Create the file again": the text from the last Ctrl+S comes back. Next to the file you may see two with strange names: ".desk-....tmp" has the new text, and "~RF....TMP" the old one. Delete them only when you see that the file is all right.

- The last words that you wrote in a file are missing after the app stopped suddenly. The draft is saved one second after you stop typing, and while you type without a pause, every ten seconds. So what you typed in the last seconds may be lost, about ten at most. When you write for long, press Ctrl+S: then the text is saved in the file itself.

- At the start you see an error in the database with the projects. The files in your projects are not affected. Close the window, write down the exact words and change nothing in the folder with the data.

- After a new start "Overview" shows that nobody needs you. This is on purpose: nothing is working yet. Who needed you is written on its tab: that it was waiting for you before the closing.

- In a narrow half with a conversation, the row above it shows only two or three letters of the state and of the account. They are written in full on the tab of the session. If Codex is started and there is even less room, the buttons in the row do not fit: "Stop the process" may cover the other half, and the cross may be hidden or not react. Then collapse the files with the line above them, hide the projects with Ctrl+Shift+B or go back to one session with Ctrl+Shift+\.

- A conversation with Codex does not start because of its version. Right-click the tab, choose to open it in a terminal and start the session.

- A session or a login does not connect, and the computer is in a network with a proxy or with certificates of its own. Open "Settings", then "Diagnostics", and look at "Network with a proxy or its own certificates". It says which settings are set in Windows. Tick "Pass them on to sessions and terminals" and start the session again.

- In a conversation with Claude Code a red line appears, for example about something that Claude Code has sent. Write down the exact words and press "Stop the process". The conversation stays. Continue it in a terminal with the button above it.


9. HOW TO REMOVE EVERYTHING

1) Log out of the accounts, if the computer will no longer be yours: for each account, open a session of it in a terminal and type /logout. If you have taken an account off the list, first put it back: taking it off does not log out of it. If the session is a conversation, first stop it with "Stop the process", then right-click its tab, choose to open it in a terminal and start it.
2) Close the app. If its icon is at the bottom right by the clock, right-click it and choose to stop everything and close.
[[в папка]]
3) Delete the folder of the app. Then also delete its shortcut in the Start menu, the file "{{name}}" in this folder. To see it, copy this into the address bar of Explorer and press Enter:

%APPDATA%\Microsoft\Windows\Start Menu\Programs

[[край]]
[[инсталирана]]
3) Open the settings of Windows, find "{{name}}" among the installed apps and choose to uninstall it. The app, the files beside it and its shortcut in the Start menu are removed.
[[край]]
4) Delete the folder with the data from part 6. With it go the logins, the list of projects, the text of the sessions, the tasks, the drafts, the keys from "Secrets" and everything that was replaced when you took a project from a file. Before that, save the texts, the keys and the files that you need.

If Windows says that something in the folder is in use, wait two minutes and try again: the parts of WebView2 sometimes stay a little after the window.

Your projects, Claude Code and Codex stay. If you do not need them any more either, remove them separately.
