# desk-words: what Rust says, in two languages

Both texts stand side by side in the code, and the language of now chooses. A text that is missing in one of them does not compile. The texts of the page are in `project-desk/words/`; this crate is for what Rust itself says.

```rust
use desk_words::{say, text};

say!("{name} не е намерен на този компютър.", "{name} was not found on this computer.") // String
text("Няма такъв проект.", "There is no such project.") // &'static str
```

- The name of the program is `NAME` in `say!` and `name!()` in a `concat!` for `text`. It is written out in no text: `node project-desk/words/name.mjs "<name>"` changes it in all its places, and `app/scripts/name.test.mjs` finds one that is written out. In an English sentence it is “the app”, or the name in quotation marks where a stranger or a model has to know which program is meant.
- Something new: Rust gives the page a code and the facts, and the page has the words. `say!` is for the texts that are here already, and for what only Rust shows: a notice, the icon by the clock, a dialog of Windows.
- Make the text when it is said. One kept in a constant or in a field stays in the language in which it was made.
- A name forgotten in one of the two texts compiles when it is written inside the text. Given after the texts, `say!("… {n}", "… {n}", n = all.len())`, it does not.
- The language is one for the whole process. A test takes `in_language`, which changes it for its own thread alone.
- What the program or a model reads again needs more than a second text: `work/2026-12-30-two-languages/report.md`.
