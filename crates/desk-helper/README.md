# desk-helper: a small task goes to a cheaper model

A session gives a written task, Project Desk sends it to a model of Ollama Cloud with a key of the user, and the answer comes back as a text. This library knows the prices, sends the request and holds the most for a day. Who may ask, which models are ticked and which key is used is not decided here.

```rust
let model = model("mimo-v2.6-flash").ok_or(…)?;
let worst = model.worst(text, most);
let ledger = Ledger::at(folder, Some(second));                     // `second`: see below
ledger.open(now, number, about, worst, most_for_a_day)?;           // the worst is on the disk
let came = send(OLLAMA, key, &Task { model, text, most, think: false }, PATIENCE, &stop, &mut give);
let cost = if came.ended == Ended::NotSent { 0 } else { model.counted(text, most, came.into, came.out) };
ledger.end(now, number, End { how, into: came.into, out: came.out, cost, seconds })?;
```

## The most for a day

One rule: **the worst is written down before anything is sent, and only a count that came lowers it.** The worst is each byte of the task as a token, 1,000 more, and all of `most` for the answer.

- Two at once: the sum and the new line are made under one lock.
- After a crash, or with a service that gives no count or a count of zero, the worst stays for 24 hours. Also after a refusal of the service: ten refused requests can use up a small day.
- The one exception is a request that never left the computer, because the name was not found or nobody took the call. It costs nothing.
- A line from the future counts, so a clock that is put back frees nothing. It counts until its hour is over, and the refusal says so.
- **The costs stand in a second place too** (`Second`), which the caller gives. When the file shows less than that place, nothing is sent until `go_on`: `Lost { was, shows }`.
- When the ledger cannot be read or written, nothing is sent.

**What it is not.** A session runs as the user, so nothing here is a wall:

- A session that deletes the file is seen. One that also changes the second place is not. In the window that is its database, and there stand the choices too: the most for a day, and whether he is asked.
- A clock put forward by a day frees the whole day. Windows lets only an administrator do that.

It is a sum by the prices in `src/prices.rs`, with the day on which they were read, and not a bill. Whatever else uses the same account is not in it. For that there is `left_of_plan`.

`helper-uses.jsonl` has two lines for a task: who asked which model, the first line of the task, the worst; then how it ended, the tokens, the cost. Neither the whole task nor the answer. At 1 MB it becomes `helper-uses.earlier.jsonl`, but only when nothing in the earlier one counts any more.

## What comes back

- Only the last word of the service says that an answer is whole. Without it, it is cut, also with status 200.
- Without `think` the model is asked to answer at once. In the measuring of 31 December two models spent all of 24,000 tokens on thinking and wrote nothing.
- Signs that are orders for a terminal are taken out. Everything else is given on as it came: it is a proposal, and text, not instructions.
- Never asked a second time by itself: it may have been paid for already.

## Test

`cargo test` in this folder. A made-up service on this computer and a made-up key; Ollama is never asked. That `num_predict` limits the thinking too was seen in the measuring and is not written in the documentation.
