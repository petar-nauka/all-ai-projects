# Security

**Български:** за пробив в сигурността не пиши в issues, а натисни [Report a vulnerability](https://github.com/petar-nauka/all-ai-projects/security/advisories/new). Може и на български. Не изпращай истински ключове, пароли или текстове от сесии.

## Reporting

Do not report a security problem as an issue. Press [Report a vulnerability](https://github.com/petar-nauka/all-ai-projects/security/advisories/new): it is not public. Write in English or in Bulgarian, and include:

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
- **Known in 0.6.1:** a search in the text of files that you allow to OpenCode can print lines of `.env` and of other files with keys, and they go to Ollama. Deny such a search in a project that has these files. It is repaired in the next version.
- An MCP server that is a program runs as you, and what it loads by itself is not compared. It can give its key away. While it runs, a program that runs as your user can read the key.
- The records of Claude Code in a project file hold what its sessions have read, also passwords. A file made by somebody else can tell a session things that were never said.
- After you say that you trust the folder of a project, its hooks and servers run in a conversation with Claude Code, as its settings say, without asking you again.
- After you say "Yes" to the settings of a project for Codex, the programs named in its `.codex/` folder run by themselves. A file elsewhere in the project that is named there is not compared. In a terminal tab it is Codex itself that asks: in a project that your account already trusts, a change in `.codex/` can take effect without a question, even if you do not start Codex again.
- The program is not signed.

## What counts as a security problem

- A conversation with Codex that starts with the `.codex/` folder of a project without your "Yes", or without asking you again after something in it changed.
- A session, or a file in a project, that gets a key from "Secrets" without your permission, or for a command other than the one shown.
- A key that can be read without the password while "Secrets" is locked.
- The key for Ollama reaching OpenCode or a command that it runs, or another program getting its request through with that key.
- An MCP server that starts with a line, a program or a watched file other than those you saw, or its key sent to another server or address.
- A ready message that goes to another session than the one you chose, or that answers a question in your place.
- A request for permission that is answered without you, where you did not choose that, or a question that shows something other than what will be done.
- A project file that starts something by itself on the computer where it is opened, or decides who gives permission there.
- Project Harness written over a file that was there, or something of the project that runs because of it without you.
- A key, a login or text from one account that ends up in another account, in another project or in a file for another computer.
- Text from a session or a file that runs as code in the window.
- A connection that All AI Projects itself opens without your permission, or for anything other than what the [README](README.md#what-goes-over-the-network) says.
