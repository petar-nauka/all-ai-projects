# desk-codex: a conversation with Codex without a terminal

The Rust half of a managed Codex session of Project Desk. It starts `codex app-server`, speaks its protocol over standard input and output, and gives every request for approval to the program that uses it. It has no window and depends on nothing in `project-desk/app/`.

Written against the description that Codex 0.180.0 gives of itself. No conversation with the real Codex has been made with it yet.

## Build and test

In PowerShell, in this folder. Rust 1.101 or newer, the C++ build tools and an installed Codex are needed.

| Command | What it does |
|---|---|
| `cargo test` | All tests. `tests/server.rs` talks to a stand-in; `tests/description.rs` asks the installed Codex for its version and its description. No server of Codex is started and no login is used. 35 to 50 seconds |
| `cargo test --test description` | Only the comparison. **Run it after every update of Codex.** With the variable `DESK_CODEX_DESCRIPTION` naming a folder such as `codex-schema-0.180.0`, it reads that description and starts no Codex |
| `cargo run --example real` | Starts the real server in an empty folder, for its version and for the question who is logged in. It uses the network: Codex begins to download its plugins by itself |

`cargo` writes into `target/`, which can be deleted at any time.

## Use

```rust
let (codex, events) = Codex::start(&start, &me)?;      // Err(Version(..)): see "A newer Codex", or offer a terminal
let account = codex.account()?;                        // compare it before any work
let open = codex.new_conversation(&Rules {
    folder, reviewer: Reviewer::Person,                // must be stated; there is no default
    approvals: Some(Approvals::OnRequest), sandbox: Some(Sandbox::WorkspaceWrite), model: None,
})?;
let turn = codex.start_turn(&open.id, "...")?;
for event in events {
    match event {
        Event::Text { text, .. } => { /* the next part of the answer */ }
        Event::Approval(approval) => { /* show it; later codex.answer(&approval.id, decision) */ }
        Event::Ended(end) => { /* always the last one */ }
        _ => {}
    }
}
```

| Call | What it does |
|---|---|
| `new_conversation(rules)`, `resume(id, rules)` | Opens a conversation. `OtherReviewer` when Codex would not leave the approvals to whom the rules say |
| `start_turn(conversation, text)`, `interrupt(conversation, turn)` | A message, and "stop". The turn has stopped when `TurnEnded` comes |
| `start_turn_with(conversation, message)` | The same with pictures (as `data:` addresses), skills, a model and an effort. The last two hold for the turns after it too. One that Codex does not take is an error, and the turn does not begin |
| `steer(conversation, turn, message)` | Adds a message to the turn that goes on. Without its model and effort: a turn keeps its own. `Refused` when that turn has ended meanwhile or cannot take it: then nothing was added |
| `past(folders, after)` | The conversations that Codex holds for its account folder and that were held in exactly one of these folders, the newest first, 50 at a time; `next` of one part gives the following one. Codex filters by the folder; the caller looks at `folder` of each once more. By the source of 0.180.0 one in a folder below, one in the archive, a review, a helper and one of another provider of models are not among them. No conversation is opened and no model is asked |
| `read_past(id)` | One of them whole, only to be read: `resume` goes on in it. What Codex says in an error can quote the file that it was reading: not for a log |
| `limits()` | How much of its limits the account has used, the usual limit first. By the source of 0.180.0 it asks the server of the account and no model. `Event::Limits` says something new of one of them: what is `None` in it is not known, and the earlier number still holds |
| `find_files(folder, letters)` | Files and folders below a folder by letters of their path, at most 50. It also gives hidden ones, `.env` among them, and what a link leads to: the caller chooses what to show |
| `models()`, `skills(folder)` | The models that this account may choose, each with its steps of effort; the skills that Codex finds for a folder |
| `compact(conversation)` | Asks Codex to go on from a summary. A turn of its own, which asks the model |
| `review(conversation, target)` | Asks for a review of changes: what is not committed, one commit, or the difference with a branch. A turn of the same conversation, which asks the model, takes no message and asks for no approval. **Only while no turn goes on:** Codex would break that one off. The answer is the number by which the turn ends; `TurnStarted` names another. `Review::read` makes the findings out of the text of `exitedReviewMode`, `Target::read` what is reviewed out of `enteredReviewMode`; what has another form stays a text |
| `named(folder)` | Whether the settings for a conversation in this folder name a sandbox, and which folders the account itself trusts or does not, without the word of this start (`config/read`). Only that is looked at in the answer |
| `has_sandbox()` | Whether Codex has a sandbox on this Windows (`windowsSandbox/readiness`). Without one, by the source of 0.180.0, a review may be able to run no command at all |
| `settings(conversation)` | The model and the effort that Codex last told of itself; look at it when `Event::Rules` comes. `Event::Rerouted` says that one turn went to another model, `Event::Fill` how full the conversation is |
| `open_address(address)` | Opens a page in the browser. **Only for an address already found to be `http` or `https`:** Windows would also start a program by its path |
| `waiting()`, `answer(id, decision)` | The approvals that wait, and the decision of a person: accept, decline, cancel. The library never answers by itself |
| `reply(id, answers)` | The answers of a person to an `Event::Question`. What an MCP server asks is an approval too, `Asked::Tool` and `Asked::OfServer`: a yes only where `can_accept` says so, or it is `Error::CannotAccept`. Any other request of Codex is an `Event::Unknown` with a `request`: it cannot be answered, only the turn can be interrupted |
| `account()`, `version()`, `state()` | Who is logged in; the version of the server; `Alive`, `Ended(code)` or `Unknown`, asked of Windows |
| `account_with_answer()` | As `account()`, with the whole answer to `account/read` beside it, as JSON text. It holds an email: not for a log |
| `login_refused(turn)` | Whether this turn failed because Codex no longer takes the login (`codexErrorInfo` `unauthorized`). Known once `TurnEnded` comes with `Failed` |
| `TurnEnd::Failed { why, cause }` | How a turn failed: the words of Codex, and its `codexErrorInfo` as a `Cause`: `Limit`, `Login`, `Connection` (the service was not reached or went away), `Service` (it answered with an error), `Refused`, `Model`, `Full` (more than the model holds), `Other`. `Other` also when Codex says nothing |
| `unknown()` | How many messages were not understood, by name. Each also comes as `Event::Unknown`, as it was |
| `process_id()` | The number of the server in Windows |
| `holds(process)` | Whether a process is the server or anything that it started, also in a group that was made inside this one: `IsProcessInJob`, asked now. No when Windows gives no answer. It takes an open handle and not a number, which can go to another process |
| `close(longest)`, `end()`, dropping it | Asks the server to end, then ends it; ends it at once, with everything it started |
| `start_whole(command)` | Not for Codex: starts any other program so that `Job::end` ends it with everything that it has started. The bridge of the panel runs Git with it |

A call waits for its answer, at most `patience`: do not make one on the thread of the window. Read the events all the time: they gather in memory until then.

**The rules of a conversation.** `Approvals::Never` with `Sandbox::FullAccess` asks nobody and holds nothing: the library gives it when it is told to, and whoever uses it asks the person first. `Event::Rules` comes when Codex says that the rules have changed, with all three of them. By the source of 0.180.0 (`rust-v0.180.0`, read and not tried) `resume` without a sandbox or approvals can bring back those of the last turn, full access too: look at what the answer says, and name a sandbox when that is not wanted.

## A newer Codex

`start` takes only a version that the library was tried with. A newer one can be let in by the person:

1. `start` gives `Error::Version(Some(found))`, and `is_newer(&found)` is true. It is not for an earlier version, and not for one for trial such as `0.181.0-alpha.3`.
2. `is_known(program, first_arguments, variables, place, patience)` starts that Codex for its description alone (`app-server generate-json-schema`: no server, no login, no model; it gets no key) and compares it with what the library says and reads, all in `src/known.rs`. A yes means that the messages have the form that is known. Nothing in time, too much, or one thing missing: no.
3. The person is asked. **The comparison sees the messages and not what Codex does:** 0.180.0 itself changed who approves when nobody is named, and its description says nothing of it.
4. `start_as(&start, &me, true)`, for exactly the file that was asked about. `is_tried()` says later that it was let in.

Who approves is compared at each opening and at each `Event::Rules`, with any version. A call or a message that is new in the library is written in `src/known.rs` too; a unit test there says which one is missing. `describes_ours(folder)` and `missing(folder)` look at a description that lies on the disk.

## After an update of Codex

1. Run `cargo test --test description`. If only the version is new, add it to `CHECKED_VERSIONS` in `src/server.rs`. Until then the library refuses that version, or the person lets it in.
2. If names have changed, the test lists them: `-` was, `+` is. Read them, change `src/message.rs` or the calls in `src/server.rs` if they are used there, and copy `../../target/tmp/names.txt` over `tests/names-0.180.txt`.

## Files

| Path | Holds |
|---|---|
| `src/message.rs` | What the messages mean: rules, approvals, events. Most names of the protocol are here |
| `src/past.rs` | An earlier conversation in the list: its name or first words, its last hour, its model, who began it |
| `src/review.rs` | A review: what can be asked for, and the findings out of the text of Codex |
| `src/server.rs` | The running server: its process, the lines, the calls |
| `src/win.rs` | The calls into Windows. All `unsafe` code of the library |
| `src/bin/stand_in.rs` | The stand-in for the tests, with its plays listed at the top. No part of the product |
| `plays/` | Two answers of the stand-in: every kind of formatting, and what an answer must not be able to do. Markdown, with the ending `.txt` so that no check reads them as documents |
| `tests/names-0.180.txt` | Every message of Codex 0.180.0 with its fields, `*` for one that is always there |
