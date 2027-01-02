# Security

**Български:** за пробив в сигурността не пиши в issues, а натисни [Report a vulnerability](https://github.com/petar-teodosiev/all-ai-projects/security/advisories/new). Може и на български, а сигналът не е публичен. Посочи версиите на All AI Projects, Windows, Claude Code и Codex, стъпките с измислени данни и какво може да спечели някой от това. Не изпращай истински ключове, пароли или текстове от сесии. Поправя се само последната версия, а срок за отговор не е обещан. Какво е поправено след 0.6.1 и какво да направиш, пише на български на страницата на [последната версия](https://github.com/petar-teodosiev/all-ai-projects/releases/latest).

## Reporting

Do not report a security problem as an issue. Press [Report a vulnerability](https://github.com/petar-teodosiev/all-ai-projects/security/advisories/new): it is not public. Write in English or in Bulgarian, and include:

- the version of All AI Projects, and the versions of Windows, Claude Code and Codex;
- the steps to see it, with made-up data: no real keys, passwords or text from sessions;
- what somebody could gain with it.

All AI Projects is the work of one person. There is no promised time for an answer and no reward. Only the latest version is fixed.

Report a security problem in Claude Code or Codex itself to [Anthropic](https://www.anthropic.com/responsible-disclosure-policy) or [OpenAI](https://openai.com/policies/coordinated-vulnerability-disclosure-policy/).

## Known, and by design for now

- A program that runs as your user can open what you can open: the file of "Secrets" while no password locks it, the kept text of the sessions, the logins of Claude Code and Codex. All AI Projects does not protect you from a program that you started.
- While "Secrets" is unlocked, a program that runs as your user can take the keys. A program that puts another file in the place of the locked one is not stopped either.
- The kept text of the sessions, the ideas and the ready messages are not encrypted.
- In a session where you chose "Claude on its own", Claude Code decides what to allow and asks you about only some of it.
- In a conversation where you chose "Codex on its own", a second agent of Codex decides, also for things outside the project. With "nobody, everything is allowed" nothing is asked and nothing holds Codex back.
- A command that you allow to OpenCode runs as you. It can change what stands in the way of OpenCode, such as its settings.
- With a model of another company the files of the project are read without asking and go to that company. Files with keys are known only by their names.
- Such a model in Claude Code does not read `.env`, but a command that only reads and does not say the name, such as `cat .e*`, can show its lines without a question. Claude Code has the key for Ollama itself, and a command that it runs may be able to read it.
- Such a model can get the names in `.env`, through OpenCode without a question, and not the values. A password written there like a name goes with them.
- The names, addresses and notes of your keys are told to the sessions of their projects, and so to the companies of their models.
- An MCP server that is a program runs as you, and what it loads by itself is not compared. It can give its key away. While it runs, a program that runs as your user can read the key.
- The records of Claude Code in a project file hold what its sessions have read, also passwords. A file made by somebody else can tell a session things that were never said.
- After you say that you trust the folder of a project, its hooks and servers run in a conversation with Claude Code, as its settings say, without asking you again.
- After you say "Yes" to the settings of a project for Codex, the programs named in its `.codex/` folder run by themselves. A file elsewhere in the project that is named there is not compared. In a terminal tab it is Codex itself that asks: in a project that your account already trusts, a change in `.codex/` can take effect without a question, even if you do not start Codex again.
- A newer Codex than the one we tried may talk with All AI Projects after your "Yes". All AI Projects watches whether Codex asks you, and cannot see what it does without saying so.
- The kept versions of files and the separate copies of projects are in the data folder and are not encrypted. Files with keys are known only by their names, so a key in another file goes into both.
- A session in a separate copy runs as you. Nothing stops it from writing in the project.
- The board of a project can show the text of a file outside the project, with its path. A session writes the board, and the program does not read a file that by its name usually holds keys.
- The program is not signed.

## Repaired after 0.6.1

These faults are in version 0.6.1. Install the latest version.

- **OpenCode.** A search in the text of files that you allowed could send lines of `.env` and of other files with keys to Ollama. Now the search leaves these files out.
- **A model of Ollama in Claude Code.** It could read `.env` without a question. Now it cannot read the file, and a command with its name is asked about. What is still possible stands above.
- **A project in a file.** `.env` went in only with your tick, but some other files with keys went in without it and without a word: `prod.env`, `.envrc`, `.aws/credentials`. Now they too need your tick.

**If you used 0.6.1:** change the keys in the `.env` and the other key files of a project where you worked with OpenCode or with a model of Ollama. If you gave somebody a project file, or keep one where others can reach it, change the keys that stood in such files, and make the project file again.

## What counts as a security problem

- A conversation with Codex that starts with the `.codex/` folder of a project without your "Yes", or without asking you again after something in it changed.
- A session, or a file in a project, that gets a key from "Secrets" without your permission, or for a command other than the one shown.
- A key that can be read without the password while "Secrets" is locked.
- The key of a service reaching OpenCode or a command that OpenCode runs, or going to another service, or another program getting its request through with that key.
- OpenCode, or its search, giving a model lines of `.env` in a project, without a command that you allowed.
- A value from `.env` among the names that another model gets, other than a password written like a name.
- All AI Projects starting another file as the OpenCode that it downloaded.
- An MCP server that starts with a line, a program or a watched file other than those you saw, or its key sent to another server or address.
- A ready message that goes to another session than the one you chose, or that answers a question in your place.
- A request for permission that is answered without you, where you did not choose that, or a question that shows something other than what will be done.
- A project file that starts something by itself on the computer where it is opened, or decides who gives permission there.
- Project Harness written over a file that was there, or something of the project that runs because of it without you.
- A return to a version, or changes taken from a separate copy, that change a file which was not in the list you saw.
- An answer from the board that goes to another session, or a board that starts something by itself.
- A key, a login or text from one account that ends up in another account, in another project or in a file for another computer.
- Text from a session or a file that runs as code in the window.
- A connection that All AI Projects itself opens without your permission, or for anything other than what the [README](README.md#what-goes-over-the-network) says.
