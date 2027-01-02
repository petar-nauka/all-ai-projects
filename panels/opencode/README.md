# desk-opencode-panel: a conversation with OpenCode in the window

A conversation as those with Claude Code and Codex, with a paid model of another service. The common part is [`panels/talk`](../talk/README.md), OpenCode and its locks are [`desk-opencode`](../../crates/desk-opencode/README.md), and the key and the cost are those of [`desk-relay`](../../crates/desk-relay/README.md). Not joined to the window yet.

| Folder | Holds |
|---|---|
| `bridge/` | The Tauri plugin `desk-opencode-talk`. `Setup::new(list, opener)`; `list` turns a name into a `What`: the program, the project, the model with its price, and a function that gives the key at each start |
| `src/` | The page: `<OpenCodePanel program place />`, and `conversationAt(place)` for a window with a line of its own |
| `trial/`, `scripts/` | A small window with a made-up OpenCode and a made-up model |

## What is not as in the other two

- **Nothing starts by itself,** also not a new conversation. Each start is a press, and its button says „плаща се“. The window can give its own words and be asked first, with `paid`.
- **„До края на сесията“** is offered for a few known commands in exactly the same words and the same folder, with the same content of the files that they name and of `package.json` and `.npmrc` for npm, and for the searches of helpers in the project ([`allowed.rs`](bridge/src/allowed.rs)). It is kept in the memory of the bridge alone, OpenCode hears „once“ each time, and it goes with the end of the session or a new start. What stands above the conversation can be taken back there.
- **The cost stands under the line,** by the count of the relay and the price that was written down. What the service did not count is said as unknown, with its most. It stays with the conversation over a closing. It stops nothing.
- **What works after the answer is shown** with a button that ends it: a helper, or a command that stayed.
- **„Спри“ ends OpenCode itself.** The next message starts it again, which can take 20 seconds. The page says so, the message stands in the conversation, and it comes back into the line if it did not leave.
- **A message can have a name,** and `outcome(place, name)` then says how its own turn ended, what it answered and which files it wrote, also from the disk. The end of the day in the window asks so.
- **After „Откажи“ OpenCode ends the turn,** except in a script. The common card says the opposite, so `Beside.svelte` puts the right words and hides those. It would be better if `panels/talk` took these words from the panel.

## Limits

- **What an allowed command runs is not looked at.** `npm run test` can do anything that the project says. The change of a file that it uses and does not name is not seen; the change itself asks.
- No message in the middle of a turn, no queue, no pictures, no questions with choices, no choice of model in the conversation.
- OpenCode does not say how much one turn has cost, which step of a script asks, or that a text is over.
- `files.rs` of the panel of Claude Code is used from its place: it belongs in `panels/talk/core`.

## Test

`npm run test`: the bridge with a made-up OpenCode, the real relay and a made-up service. `npm run trial`: the same in a window, after `npm run app:build`; nothing is shown on the screen. **No start of the real OpenCode is among them:** its variable is `DESK_OPENCODE_TRIAL_PROGRAM`, only under a watch, and also then the model is the made-up one.
