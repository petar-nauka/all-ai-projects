# desk-claude: a conversation with Claude Code without its screen

The Rust half of a conversation with Claude Code in Project Desk. It starts the program in the mode in which it draws no screen, sends a text, gives what comes back, gives every request for permission to the program that uses it, stops a turn, and ends the program with everything it started. It has no window and depends on nothing in `project-desk/app/`.

**No real Claude Code has been started with it.** The form of each line is from pages and from source, read from 2026-12-28 to 2026-12-30; the table below says which. The tests talk to a stand-in that plays those forms.

## Build and test

In PowerShell, in this folder. Rust 1.101 or newer and the C++ build tools are needed.

| Command | What it does |
|---|---|
| `cargo test` | All tests, with the stand-in only. About 20 seconds |
| `cargo run --example real_answer -- claude-work` | **Only the user runs it, after his "yes": it sends one real message from his subscription.** One short text to the installed Claude Code; shows each part of the answer |
| `cargo run --example real_permission -- claude-work` | **The same rule, one more real message.** Asks for a file, waits for the request for permission and answers nothing |

`cargo` writes into `target/`, which can be deleted at any time. No agent runs the last two, not for a test either: `tests/real_check.rs` runs their common part against the stand-in.

## Use

```rust
let (claude, events) = Claude::start(&Start {
    program,                                  // the full path of claude.exe
    first_arguments: vec![],
    folder,                                   // of the project
    variables,                                // all of them, CLAUDE_CONFIG_DIR too
    conversation: Conversation::New(uuid),    // or GoOn(uuid)
})?;                                          // or start_with(&start, &Choice { model, effort, mode })
claude.send("...")?;                          // at once: nothing has to be waited for
for event in events {
    match event {
        Event::TextPart(part) => { /* the next part of the answer */ }
        Event::Permission(asked) => { /* show it; later claude.answer(&asked.id, &decision) */ }
        Event::TurnEnded(end) => { /* look at end.is_error, not at end.kind */ }
        Event::Ended(end) => { /* always the last one */ }
        _ => {}
    }
}
```

| Call | What it does |
|---|---|
| `start(start)` | Starts the program in a group of its own and sends the first request. It sets no variable, reads none of the computer and looks for no program |
| `start_with(start, choice)` | The same with a `Choice`: the name of a model and a level of effort, each only when it is given. A name that could be an option of the program is refused (`NotAName`). `mode` is `Mode::Asks`, the person, when nothing is said, or `Mode::Auto`, Claude Code by itself. **There is no third:** no other mode can be asked for through the library |
| `set_mode(mode)` | Asks Claude Code to change the mode at once, in the same conversation. It has changed when `ModeAnswered` says so; with `Err` it is the one of before. **At a start in `Auto` ask once more before the first text:** where that mode cannot be had Claude Code starts in the other one, and says so only with the first turn |
| `ask_usage(number)` | Asks how much of the limits of the account is used, without a message to the model. The answer is `UsageAnswered` with the same number: the five hours, the week and the week of each model, in percent, or nothing when Claude Code refused or said something strange. The rest of its answer, such as what the session costs, is thrown away before the event is made. Nothing says that it may be asked in the middle of a turn, so the caller does not |
| `send(text)` | Sends a text. A text that begins with `/` is a command to Claude Code, and `@` before a path gives it the file |
| `send_parts(text, pictures, number)` | A text with pictures. A `Picture` is made from its kind and its base64, and is refused before anything is sent when it is of another kind, is broken, or has a side over 8000 pixels; a message over 32 MB is refused too. With a `number` (a UUID) a stop can say what became of this message |
| `stop()` | Asks Claude Code to stop the turn. The program goes on. The turn has stopped when `TurnEnded` comes |
| `stop_all()` | The same, and the messages that wait in Claude Code are cancelled. `StopAnswered` names them in `cancelled` |
| `About::read(greeting)` | The commands and the models that Claude Code offers. **The account in the same answer is not read** |
| `mode_of(notice)`, `mode.is(name)` | The mode that Claude Code says by itself that it has now; whether a name of it means this one. `Started::permission_mode` names it too, at every turn |
| `Denied::read(notice)` | What Claude Code did not let itself do, without asking: the tool, why, and by what (`classifier`, `rule`, …) |
| `commands_of(notice)`, `Limit::read(notice)` | A new list of commands; the limit of the account. `None` for any other notice, and for a limit in a form that is not known |
| `background_of(notice)` | How much of what Claude started works in the background now, without what Claude Code runs for itself |
| `started.only_in_a_terminal()` | The commands whose screen is of a terminal |
| `end.lost_the_conversation()` | Whether the program ended because it does not have the conversation of `GoOn` |
| `waiting()`, `answer(id, decision)` | The requests for permission that wait, and the decision of a person: `Allow`, exactly as it was asked; `AllowWith(input)`, with the input as the person changed it, for the answer to a question of Claude; or `Refuse` with words. **The library never answers by itself**: not when nobody answers, not at a stop, not at the end |
| `cannot_answer(id, words)` | For a request of a kind that the library does not know: tells Claude Code that there is no answer here. Without it, or a stop, Claude Code may wait for ever |
| `unknown()` | How many lines were not understood, by name; `not JSON` among them. Each also came as an event |
| `close(longest)` | Closes the input, so that the program ends by itself, and ends it if it takes longer |
| `end()`, or dropping it | Ends the program and everything it started, at once |
| `state()`, `id()` | `Alive`, `Ended(code)` or `Unknown`, asked of Windows; the number of the process |
| `holds(process)` | Whether a process is Claude Code or anything that it started, also in a group that was made inside this one: `IsProcessInJob`, asked now. No when Windows gives no answer. It takes an open handle and not a number, which can go to another process |

**What is not for a log.** `Debug` of an event, of a request and of an error shows only its kind. The fields themselves hold the conversation, `Event::Greeting` holds the email of the account, and `End::last_words` can hold a path.

**A question of Claude to the person** comes as a `Permission` whose `tool` is `AskUserQuestion`. The answer is its own input with `answers` beside `questions`:

```rust
let mut input = asked.input.clone();          // "questions" goes back as it came
input["answers"] = json!({
    "Кой цвят?": "Зелен",                     // the text of the question, the label of the choice
    "Кои части?": ["Увод", "Край"],           // several labels, where multiSelect is true
});                                           // or the person's own words in place of a label
claude.answer(&asked.id, &Decision::AllowWith(input))?;
```

A reply that answers none of the questions goes in `response` beside `answers` (DOCUMENTED, the same page). `Allow` alone gives the question back without an answer: do not offer it for a question.

## The form of each line, and where it is from

DOCUMENTED: a page of `https://code.claude.com/docs/en/`, read on 2026-12-28. SOURCE: read in code and not said by a page read: `sdk` is `anthropics/claude-agent-sdk-python` at commit `6194733` (0.2.205), `2.1.280` is the program file of Claude Code 2.1.280, read as a file and not run. What says "29" was read on 2026-12-29, and "30" on 2026-12-30. UNVERIFIED: no source says it. FACT would mean seen from a real Claude Code: **no line has that label.**

| What goes to Claude Code | Label |
|---|---|
| `-p`, `--input-format stream-json`, `--output-format stream-json`, `--verbose`, `--include-partial-messages`, `--session-id`, `--resume` | DOCUMENTED, `cli-reference`, `headless`; all in the help of 2.1.280 |
| `--permission-mode manual`, `--permission-mode auto` | DOCUMENTED, `cli-reference`, `permission-modes`, 30; `manual` in the help of 2.1.280, both in that of 2.1.358. Given at every start: a conversation that goes on in this mode of the program does not bring its own back (`sessions`, 30) |
| `control_request` with `set_permission_mode` and `mode` | That it can be changed while the program runs: DOCUMENTED, `agent-sdk/permissions`, `agent-sdk/typescript`, 30. The line: SOURCE, sdk `_internal/query.py`. That it holds without the SDK is UNVERIFIED |
| `control_request` with `get_usage` and `skip_behaviors` | SOURCE: `sdk.d.ts` of `@anthropic-ai/claude-agent-sdk` 0.3.358, where it is called experimental, 30; from Claude Code 2.1.169. That it holds without the SDK is UNVERIFIED |
| `--permission-prompt-tool stdio` | The option is DOCUMENTED for a tool of an MCP server. The word `stdio` is SOURCE: sdk `_internal/permissions.py`; 2.1.280, byte 217614418 |
| `control_request` with `initialize` | SOURCE: sdk `_internal/query.py` |
| `user` with the text | DOCUMENTED, `agent-sdk/typescript`, "SDKUserMessage"; the empty `session_id` is SOURCE: sdk |
| `--model`, `--effort` | DOCUMENTED, `cli-reference`, 29. Which names: `model-config`, 29 |
| `user` with a list of parts: `text`, and `image` with `source` `base64`, `media_type`, `data` | DOCUMENTED, `agent-sdk/streaming-vs-single-mode`, 29. The four kinds, 8000 pixels and 32 MB: `errors`, 29. That it holds without the SDK is UNVERIFIED |
| A `user` line in the middle of a turn | DOCUMENTED, `agent-sdk/typescript`, "SDKUserMessage", `priority`, 29: read in the same turn as soon as the tools that run have finished, or else it begins the next turn |
| `uuid` in a `user` line | DOCUMENTED, the same place, 29 |
| `cancel_queued` in `interrupt` | DOCUMENTED, `agent-sdk/typescript`, "SDKControlInterruptResponse", 29, from 2.1.219; an older version ignores it |
| `control_request` with `interrupt` | The request is named in `agent-sdk/typescript`, "SDKControlInterruptResponse"; its line is SOURCE: sdk `_internal/query.py`; 2.1.280, byte 218232706 |
| `control_response` with `behavior` `allow` and `updatedInput`, or `deny` and `message` | What is decided is DOCUMENTED, `agent-sdk/typescript`, "PermissionResult"; the line around it is SOURCE: sdk `_internal/query.py`, `permissions.py` |
| The same `allow` with an `updatedInput` that the person changed: for `AskUserQuestion` its `questions` as they came, and `answers` | DOCUMENTED, `agent-sdk/user-input`, "Response format", and `agent-sdk/typescript`, "AskUserQuestion"; the line around it as above |
| `control_response` with `error` | SOURCE: sdk `_internal/query.py` |

| What comes from it | Event | Label |
|---|---|---|
| `control_response` to `initialize` | `Greeting` | SOURCE: sdk `_internal/query.py`. What is in it: DOCUMENTED, "SDKControlInitializeResponse" |
| `system`, `init` | `Started` | DOCUMENTED, `headless`, "SDKSystemMessage" |
| `stream_event` with `text_delta` | `TextPart` | DOCUMENTED, `headless` |
| `stream_event`, the other steps | `StreamPart` | DOCUMENTED as events of the Messages API |
| `assistant`, `user` | `Message` | DOCUMENTED, "SDKAssistantMessage", "SDKUserMessage" |
| `control_request` with `can_use_tool` | `Permission` | SOURCE: sdk `types.py`; 2.1.280, byte 216833641 |
| `control_cancel_request` | `Withdrawn` | SOURCE: sdk `_internal/query.py`; 2.1.280, bytes 216844634 and 216857385 |
| `control_response` to `interrupt` | `StopAnswered` | What is in it: DOCUMENTED, "SDKControlInterruptResponse"; the line: SOURCE, sdk |
| `control_response` to `set_permission_mode`, with `mode` | `ModeAnswered` | The words of a refusal: DOCUMENTED, `agent-sdk/permissions`, 30. The line: SOURCE, sdk. That a good answer always names the mode is UNVERIFIED |
| `system`, `status` with `permissionMode` | `Notice` | DOCUMENTED, `agent-sdk/typescript`, "SDKStatusMessage", 30, and `permission-modes`: from 2.1.299 also when a model without the auto mode is chosen |
| `system`, `permission_denied` | `Notice` | DOCUMENTED, `agent-sdk/typescript`, "SDKPermissionDeniedMessage", 30. "Best-effort": one can be missing |
| `system`, `api_retry` | `Retry` | DOCUMENTED, `headless` |
| `result` | `TurnEnded` | DOCUMENTED, `headless`, "SDKResultMessage" |
| The names in `KNOWN_NOTICES` | `Notice` | DOCUMENTED, `agent-sdk/typescript`; `keep_alive`: DOCUMENTED, `changelog`, only by its name |
| In `Greeting`: `commands`, `models` | `About::read` | DOCUMENTED, `agent-sdk/typescript`, "SlashCommand", "ModelInfo", 29 |
| `system`, `commands_changed` | `Notice` | DOCUMENTED, `agent-sdk/typescript`, "SDKCommandsChangedMessage", 29 |
| `system`, `background_tasks_changed`: `tasks` with `ambient` | `Notice` | DOCUMENTED, `agent-sdk/typescript`, "SDKBackgroundTasksChangedMessage", 30: all of them each time, and nothing at the start |
| In `Started`: `terminal_slash_commands` | `only_in_a_terminal` | DOCUMENTED, `agent-sdk/typescript`, "SDKSystemMessage", 29. They can be sent; what they then do is not said |
| `rate_limit_event`: `status`, `resetsAt`, `utilization` | `Notice` | DOCUMENTED, `agent-sdk/typescript`, "SDKRateLimitEvent", 29. That `utilization` is from 0 to 1 and `resetsAt` in seconds: `agent-sdk/python`, "RateLimitInfo", 29 |
| In it `rateLimitType` | `Notice` | The values are DOCUMENTED, `agent-sdk/python`, 29; the name in the line is SOURCE: sdk `_internal/message_parser.py` |
| The end with code 1 and "No conversation found with session ID" on the error output | `Ended` | DOCUMENTED, `errors`, 29, when `CLAUDE_CODE_STARTUP_FAILURE_RESULTS` is not set |
| Anything else that is JSON | `Unknown` | none |
| A line that is no JSON | `Broken` | none |

UNVERIFIED, and played by the stand-in as a guess:

- **The order.** That `Greeting` comes before `Started`, and that `system/init` comes only after the first text. The library does not depend on it.
- **A missing login.** The words "Not logged in · Please run /login" are DOCUMENTED (`errors`), and so is that they come as the result (`headless`) and that a message can carry `authentication_failed`. That the two come together in this form, and whether the program goes on after it, is not said.
- **A question in this mode.** That the pages on the SDK hold for a program that is started without the SDK: they describe the SDK, which starts the same program with the same options. What Claude Code answers to a question that is allowed without `answers` is not said.
- **What comes after a stop.** That the turn ends with a `result` is DOCUMENTED; its `subtype` and `terminal_reason` in the stand-in are a guess.
- **The words after `/model` and `/effort`.** That both work in this mode is DOCUMENTED (`commands`, `headless`, 29, from 2.1.205), and so are the words of a refusal (`errors`). That a success begins with "Set model to" or "Effort level set to" is read from one example each.
- **A path with blanks after `@`.** `@path` is DOCUMENTED (`common-workflows`); how blanks are written in a message is on no page that was read.
- **A missing conversation that is told only after the first message.** Both orders are played.
- **A request for permission while a turn is stopped** is withdrawn: read in the source of 2.1.280, not seen.

After an update of Claude Code, look at `unknown()`: a new name there says that something changed. It does not say when a known line has got another meaning.

## Known limits

- A picture is looked at only in its first bytes: its kind and its size, and not whether it can be drawn.
- The limit is what Claude Code told last. It is asked for only with `ask_usage`, whose form Claude Code may change with any version: then the answer is nothing.
- What the person changed is not looked at: `AllowWith` refuses only an input that is no object (`NotAnInput`). It can change what any tool does and not only answer a question, so who uses it shows the person what is sent.
- In `Auto` very wide allow rules of the settings, such as `Bash(*)`, are left out by Claude Code itself; deny rules hold in both modes (DOCUMENTED, `permission-modes`, `permissions`, 30). The library reads no settings.
- "Allow always" is not there: what Claude Code proposes for it is in `line`, `permission_suggestions`.
- In this mode Claude Code does not ask whether a folder is trusted, and the hooks and MCP servers of the project run (DOCUMENTED, `headless`). Who uses the library must ask before `start`.
- A number in a request that is too large for 64 bits loses its last digits when it is allowed.
- Events gather in memory until they are read.
