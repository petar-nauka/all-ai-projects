# desk-keys-in-files: which files hold keys

The one list of Project Desk, in [names.json](names.json). A file is known by its name alone: it is not opened, and **a key inside a file with another name is not seen.**

| Kind | Such as | What is done |
|---|---|---|
| `Env` | `.env`, `.env.local`, `prod.env`, all in a folder `.env`. Not `.env.example` | Another model does not read it, and nobody is asked. „Промени“ does not show it. Into a project file with a tick |
| `Login` | `.credentials.json`, `auth.json` | Another model asks first. Never into a project file |
| `Surely` | `*.pem`, `.npmrc`, `id_rsa`, `secrets.yaml`, `wp-config.php`, `.aws/credentials` | Another model asks first. Into a project file with a tick |
| `Perhaps` | `credentials.ts`, `id_rsa.pub`, `.git/config` | Another model asks first: a question costs little. Into a project file as any other |

Who takes it from here:

- `crates/desk-parcel/src/names.rs`: what goes into a project file;
- `crates/desk-opencode/src/names.rs`: what OpenCode reads and searches, and through it `kept_from_it` in `app/src-tauri/src/other_models.rs` for another model inside Claude Code;
- `crates/desk-changes/src/place.rs`: what „Промени“ does not show;
- `panels/files/bridge/src/files.rs`: what gets no draft, since that would be a second copy of the keys;
- `panels/talk/core/src/files.rs`: what may be named in a message with `@` or given from the tree;
- `panels/files/src/holdsKeys.ts`: what is said before a text or a file goes to a session, and what the tree does not give. It reads `names.json` itself.

A login in a folder `.env` is `Login`, so that it never goes into a project file. Who only hides what is of `.env` asks `in_env`, which is true of it too.

**A new name** goes into `names.json`, with a sample in `samples.json`: the tests of both sides read them. Think of it also as a part of a command: for Claude Code `x*` becomes a question before every command with `x` in it, so a short or ordinary word asks all the time.

`cargo test` runs the tests, in less than a second.
