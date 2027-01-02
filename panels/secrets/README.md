# The secrets

The page „Тайни“: the names of the keys and passwords that the user keeps in Project Desk, for which projects each one is, and what he can do with it. The file and the rules are in [desk-secrets](../../crates/desk-secrets/README.md), which also says what the place protects from and what not. The page depends on nothing in `project-desk/app/`; the window there uses it by path, and what is tried there is in `app/scripts/trial-secrets.mjs`.

| Path | Holds |
|---|---|
| `src/` | The page. `Page.svelte` is the list, `Form.svelte` the form, `Hold.svelte` the button that works while it is held; `words.ts` has every word, `bridge.ts` the commands. `LockLine.svelte`, `Unlock.svelte`, `LockBox.svelte` and `Password.svelte` are the lock, with its words in both languages in `lockWords.ts` |
| `bridge/` | A Tauri plugin between the page and the library. `here.rs` says which clipboard a window may have |
| `trial/` | A small window only for trying it, with made-up secrets and projects. No part of the product |
| `scripts/` | `*.test.mjs` are the tests; `trial.mjs` works in the built trial window; `window.mjs` opens and drives it |

## Build, test, try

In PowerShell, in this folder. Needed: Node with npm, Rust from 1.101, the C++ build tools, WebView2.

| Command | What it does |
|---|---|
| `npm ci` | Gets the packages named in the lock file, the same as those of the overview panel |
| `npm test` | The words, the buttons, and that the page and the bridge write no log |
| `npm run check` | Checks the TypeScript and Svelte code |
| `cargo test -p desk-secrets-bridge` | What the page is told and what it may do |
| `npm run app:build` | Builds the trial window into `target/release/` |
| `npm run trial` | Works in the built window, about two minutes: two of its steps wait the 30 seconds of a copy. The window is on a desktop of Windows that is not shown, through the launcher in `project-desk/quiet`, which has to be built first |

**In the trial window „Копирай“ does not touch the clipboard.** It puts the value into a stand-in, which the window shows. Only `desk-secrets-trial.exe --real-clipboard` gives it the real one, and that is for the hand of a person: **no script starts it so.** The data of the trial are in `%LOCALAPPDATA%\Project Desk Secrets Trial`; `DESK_SECRETS_TRIAL_DIR` names another folder, for one start.

**How a new trial waits.** As in the terminal panel, with the same [wait.mjs](../terminal/scripts/wait.mjs): it gives `check` the question and not the answer. It never reads after a pause of a fixed length, and ends with `finish(number)`. `npm test` fails at a script that does otherwise.

## In the real window

By path, as the other panels. No package is added. `app/src-tauri/src/secrets.rs` makes it, `app/src/lib/Overview.svelte` shows it.

```rust
use desk_secrets_bridge::{ClipboardHere, Known, SecretsDesk, init};

// The folder of project-desk.sqlite. The closure is asked at each look, on a thread that is not the window's.
let clipboard = ClipboardHere::new(data_folder.join("copied.txt"));
let desk = SecretsDesk::new(&data_folder, clipboard, move || projects_of(&database));
app.handle().plugin(init(desk))?;
```

`SecretsDesk::paying` takes a closure that names the accounts that are paid with a secret. The page then says so before that secret is removed or gets another value.

```svelte
<SecretsPage back={{ words: "← Общ преглед", go: leave }} />
```

- **`back` is the way out of the page:** a button above its name, with the words that the window gives. Without it there is none, as in the trial window here.
- **`uses` opens the page of the uses** (`panels/secret-use`): with it the button „Ползване на тайните“ stands beside the title. When there is a key, one sentence above the list says that a new session learns of it at its start, and „Виж какво ѝ се казва“ calls `uses(true)`: the window opens that page at the text. Without `uses` there is neither.
- **`SecretsDesk::telling` says that a key was changed or removed,** after it is on the disk. The window tells `panels/secret-use`, which takes back what is not allowed any more.
- **The address and the note are told to each session of the chosen projects,** and the form says so. They can be changed without the value. The value itself is refused in them and in the name. Another text that looks like a key is asked about once (`looksLikeKey`): a new key in the wrong field is not the value that is kept, so nothing else would find it.
- **„За всички проекти, и за новите“ is a field of its own, `all`,** in the list and in the form. A new key begins with it (the owner, 2027-01-01); the library has no default. The mark that stands for it in the file is refused in the ticks of a page.
- **`ClipboardHere` gives the clipboard of Windows only to a window on the desktop that a person sees,** the one that Windows names "Default". A window that `desk-quiet` started is on another desktop: nothing is copied there, and the file that it is given says `empty`, or `holds` and a mark of the text. No argument, variable or setting chooses between them, so a program that a person starts can not get the stand-in, and a trial can not get the clipboard. When Windows does not say which desktop it is, nothing is copied and the page says so. It is called on the thread of the window.
- **The permission is `desk-secrets:default`,** and only for the page of the main window. A page that shows something from outside must not have it.
- **The window needs `.general_autofill_enabled(false)`,** or WebView2 writes what is typed into a file of its own. The real window has it.
- **When the program ends, the plugin clears the clipboard** by itself, at `RunEvent::Exit`, which comes also at the end of the Windows session. A program that ends in another way must call `SecretsDesk::clear` first. **One that is ended by force, or that breaks, clears nothing:** what was copied stays until something else is copied.
- The page fills its parent, which must have a height. It asks for the list again when it comes on the page and when the window gets the keyboard.
- A project whose folder has moved is another project here: its old tick is shown as „вече го няма в списъка“ and stays until it is taken off.

## Where a value goes

| When | Where |
|---|---|
| It is typed or pasted in the form | The field, hidden by dots; the request to the Rust side; the library, which seals it. The form lets nothing out by copy, cut or dragging |
| What it was pasted from | Stays in the clipboard of Windows. After „Запази“ the page says so, with what to do. It hears only that something was pasted: it reads nothing there, and clears only what „Копирай“ put |
| „Копирай“ | From the library to the clipboard. **Not through the page** |
| „Покажи, докато държа“ | To the page, for as long as the button is held. It goes at the release, also outside the window, when another window comes in front, when the page goes away. It cannot be marked |
| The list, a refusal, a log | Nowhere |

**What is not wiped:** the copies that the page, the engine of the browser and Tauri make on the way of a typed or a shown value. They are in the memory of the program until it is used for something else. The trial looks into all files that the window leaves, those of WebView2 among them, and finds no value.

The field is a text field that hides its letters, and not one for a password: that one would drop the line ends of a key. So Windows does not know that a password is typed there.

## Known limits

- A press with a finger or a pen on „Покажи, докато държа“ was not tried.
- Whether the history of the clipboard (Win+V) and the cloud heed what the copy asks of them was not tried: the library says what was.
- While a value is shown, a program that takes pictures of the screen sees it.
- „пита всеки път“ is only kept and shown here; the asking is done by `crates/desk-secret-use`. Its test `the_tick_of_a_secret_does_what_its_form_says` reads the sentence beside the tick (`askHint` in `src/words.ts`) and holds it to what happens: change the two together.

## The lock

A password can lock the values; the names stay readable. It is off at first. `SecretsDesk::new` takes a clone of the one `Store` of the window, because the open lock is kept in it: the page, the sessions and the accounts with a key open and lock together. The window calls `Store::lock_now` when Windows is locked and at sleep (`app/src-tauri/src/leaving.rs`), and the end of the program locks by itself. While it is locked, a press that needs a value or changes something asks for the password first and then goes on. Windows Hello may open it beside the password: `bridge/src/hello.rs` asks Windows, and on a desktop that nobody sees a stand-in does what `hello.txt` in the data folder says. The password is typed on the page, so it stands in the memory of WebView2 for a while, as a value does that is typed there.
