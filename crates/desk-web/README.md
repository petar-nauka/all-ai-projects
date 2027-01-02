# desk-web: one request, and its answer in pieces

The one place of Project Desk that opens a connection to the web. `desk-helper` sends the task of a helper by it, `desk-newer` asks for the newest version by it, and `desk-models` for the models of each place.

```rust
let answer = ask(Server::Web("ollama.com"), &request, patience, &|| nobody_waits(), &mut |status, piece| {
    // each piece as it comes; `false` when no more is wanted
    true
});
```

- **Who is asked stands in the source.** `Server::Web` takes a name that is written in the program, by `https` alone. `Server::Here` is one of ours at 127.0.0.1, for the tests.
- **An address that the user has written himself has a door of its own,** `ask_address` (`src/address.rs`), for the MCP servers and for a platform with models that he adds. `Address::of` takes `https` to any name and `http` only to 127.0.0.1, `::1` and `localhost`. `port_here` says that it is on this computer, and `at` holds `localhost` to one of its two addresses. Nothing makes a `Server` out of an `Address`, so what asks for the newest version and what asks the helpers keep the names in their source.
- **It is led nowhere:** a redirect is given back as an answer. No cookie, no login, no second try.
- **Each request has a connection of its own.** Windows would keep one and take it for the next request, also of another call; when the server has let go of it meanwhile, that request breaks or waits until its time is over. It costs one more greeting with the server each time.
- **It can be broken off** within a tenth of a second, also before the first word of the answer. The connection is closed then. Whether the server stops its work is its own thing.
- **`End::NotSent`** says that nothing has left the computer: the name was not found, nobody took the call, or a header was not one line of plain signs. All else may have been heard by the server.
- The certificates and the proxy are those of Windows.

Each `unsafe` is in `src/lib.rs`, explained. WinHTTP speaks from threads of its own, so what it reads and writes is kept in a share of its own until its last word about the request.

Test: `cargo test` in this folder. A server of our own on this computer is asked, never the web; `tests/doors.rs` holds the list of who uses the door for a written address, of each name on the web, and of where a name or a port is not written in full. That `https` works is seen only with a real server.
