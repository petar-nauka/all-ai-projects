# desk-newer: is there a newer version

Asks GitHub for the latest release of one repository, and reads from the answer a number and a short text for each language. It downloads nothing, opens nothing and begins nothing by itself. When it is asked, and whether, is the matter of `app/src-tauri/src/newer.rs`.

```rust
let repository = Repository::new("account/name").unwrap();
let answer = ask(Server::GitHub, &repository, Patience::default()); // waits: not on the thread of a window
let (end, release) = end_of(&answer);
```

- **What is sent:** the path of the repository, its name as the `User-Agent`, and the two headers that GitHub asks for. No cookie, no login, also not to a proxy, no mark of an earlier answer. `tests/server.rs` compares every line.
- **The newest OpenCode:** `ask_opencode(Server::Npm, …)` asks npm for the names of its versions, about a hundred bytes, and reads the number beside `latest`. It sends `desktop-client` as the `User-Agent`, and follows no redirect.
- **The network** is that of [desk-web](../desk-web/README.md), the one place that opens a connection. Here it is said whom to ask, and to follow one redirect, to the same server alone.
- **The text** is taken from between `<!-- program:bg -->` and `<!-- /program:bg -->`, and the same with `en`. It is at most 400 signs and 6 lines, without signs that cannot be seen. It is still a text of others: show it as text.

`cargo test` asks only servers of its own on 127.0.0.1.
