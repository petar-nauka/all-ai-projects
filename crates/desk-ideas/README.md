# desk-ideas: what the user writes down while he works

The Rust half of „Идеи“. An idea is kept by the program first, in `ideas.json` of its data folder. When the user has chosen a Markdown file of the project for them, `to_file` puts it at the end of that file, reads the file again, and only then takes it out of `ideas.json`. It asks no clock and no window, starts nothing and sends nothing. Every reading and writing in a project goes through [desk-files](../desk-files/README.md).

```powershell
cargo test
```

| Path | Holds |
|---|---|
| `src/item.rs` | How an idea stands in a file, and how it is found there |
| `src/file.rs` | The file of a project: adding at the end, taking out one item, the reasons why not |
| `src/kept.rs` | `ideas.json`: the ideas, the file of each project, what is typed in the field |

**In a file.** One item of a list with its hour; further lines are indented, so a heading or a fence stays inside:

```
- 2026-12-31 14:05 · the button for the export remembers the last folder
  and shows it before it saves
```

**What holds**

- Of a file that was there before, every byte stays. A missing end of the last line is added before the first idea, in the kind of ends that the file has.
- A file that somebody changed between the reading and the writing is read again, three times at most; then the idea waits in the program.
- An idea is taken out only if it stands there letter by letter. The same hour and text is one idea: so what a sudden end left in both places is not written twice.
- An `ideas.json` that does not open, or of a later version, is never written over.
