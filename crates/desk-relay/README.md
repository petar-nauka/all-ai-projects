# desk-relay: between a program on this computer and a paid model

A program such as OpenCode gives its key to every command that it runs. So it does not get one: it gets an address on 127.0.0.1 and a word that is worth something only there. The relay holds the key, puts it in and sends the request on by `desk-web`. It has no window and depends on nothing in `project-desk/app/`. Written for [OpenCode](../desk-opencode/README.md), 2026-12-31.

## What passes

| | |
|---|---|
| Who | Only the processes named by `answer_only`, by the table of connections of Windows. They are held, so that their numbers cannot go to others. Before that nobody. A stranger is sent away at once and has places of its own, so that it takes none from the program |
| For what | Only the conversation named by `answer_for`, and its helpers with theirs, by the headers in which OpenCode names them. Another one gets no answer, and `strayed` tells the owner. OpenCode has tools of its own that begin one in any folder without asking |
| What | `POST /v1/chat/completions` with the word, for one model, one answer at a time. Anything else is refused and never leaves the computer |
| How much | Each answer is bounded by `most`, also when the program names no bound. The body: 32 MB; at the same time: 32 requests |
| Where | To the `Server` that the caller names. An answer that leads elsewhere is not followed |

It stops nothing by a sum: the person who uses it chose so. `close` breaks off all that goes on and lets nothing in until `open`.

Each request has a connection of its own, by [`desk-web`](../desk-web/README.md).

## What comes back

OpenCode 2.6.7 looks at the disk before it asks its user. For `\\host\share` that look is a connection of Windows to `host`, with the name of the user, and the name `host` can itself carry words of the project out. No setting of OpenCode comes before it. So the relay looks first (`answer.rs`, `places.rs`):

- The text of an answer goes on as it comes. **The calls of tools are kept until they are whole,** and go on together at the end of the answer.
- **A path that OpenCode looks at before its question goes on only when it is plainly on this computer:** relative without a scheme, or from the letter of a drive that Windows does not have as one on the network. The drive of the project itself is let through, whatever it is (`Rules::drive`). By the source of 2.6.7 these are the arguments `path` and `workdir`, the heads of a patch, and the words after a change of the folder.
- When one call has another path, or a word in a command that begins with two slashes, none goes on. The model reads a plain word in place of the calls, the turn ends, and `held` tells the owner why: `Network` with the place, `Unclear` with what was written.
- An answer that cannot be looked through (no JSON, a line that another reader would split, a call of an unknown form) is held back in the same way, from there on.
- Of a refusal only the words of the service go on, short, and never the key or half of it.

For `cd`, `chdir`, `pushd`, `push-location` and `set-location` OpenCode undoes quotes and escape signs and puts in the variables of the environment before it asks. A list of the signs that lead elsewhere missed some twice, so each word after them has to be written plainly: one pair of quotes around the whole at most, and no variable, bracket, comma at the end or other sign of the shell. **This holds back harmless lines too,** such as `cd $folder` or `cd (git rev-parse --show-toplevel)`.

**What stays open:** another command, or a script, that puts such a path together from parts, reads it from a file or a variable, or uses a program that connects by itself. By the source of 2.6.7 OpenCode asks before each of these; a person who says yes lets it go. All this is for PowerShell as the shell of OpenCode. In Git Bash the forms are others and were not tried, so the caller has to fix the shell, as [desk-opencode](../desk-opencode/README.md) does. A link inside the project that leads to the network is not seen. What is written into a file is not looked at.

## The count

`Count` has the tokens that the service reported, the cost by the written price in billionths of a dollar, and how many requests are on their way (`running`), with the most that they can cost, whatever the program says of itself. **A request without a count is `unknown`, with the most that it can have cost, and never 0.** That most takes a byte of the request for a token, so it is far above the truth. It is a sum by a price list and not a bill.

## Limits

- **A lock against a command, not a wall.** All runs as the same user: code that gets inside a process that is answered can use the relay while it is open.
- Whether the real Ollama reports tokens at `/v1` in an answer that comes in pieces was not tried. If not, all is `unknown`.
- The body goes on as it was, but at its first level only the names of a list go on (`PASSED` in `body.rs`), in order, and of two with one name the last stays. The others are left out without a word: the service may read `Model` as `model`.
- A count from an answer that broke off is not taken, also when it was whole: then its most stands under `unknown`.
- The memory of the key is wiped when the relay ends; copies that Windows or the way out made are not.

## Test

`cargo test` in this folder: a made-up service on this computer and a made-up key; a stranger is `curl.exe` of Windows with the right word. Nothing leaves the computer.
