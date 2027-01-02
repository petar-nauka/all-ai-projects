# desk-versions: versions of a project on this computer

Keeps the files of a project as they are, lists what was kept, says what a return would change, returns to it, and removes. **Only the return writes in a project, and nothing leaves the computer.** The design and its reasons: `work/2027-01-01-keep-and-return/design.md`.

```rust
let versions = Versions::of(&data, &[program], Git::here());
let done = versions.keep(project, &folder, &Ask { name, ..Ask::default() }, &mut |step| true)?;
let list = versions.list(project)?;
let all = versions.compare(project, done.number, &folder, &mut |step| true)?;
let went = versions.go_back(project, done.number, &folder, &all, &mut |step| true)?;
versions.settle(project, &folder, &mut |step| true)?; // at the start of the program
versions.remove(project, done.number)?;
```

| Path | Holds |
|---|---|
| `src/look.rs` | What is in the folder now: what a version takes, and what it leaves out and why |
| `src/keep.rs` | Makes a version |
| `src/store.rs` | How versions lie on the disk, the list, the removal |
| `src/compare.rs` | What goes, what changes, what comes, what stays and what is in the way |
| `src/back.rs` | The return, its plan, and what becomes of one that stopped in the middle |
| `src/hands.rs` | The files and folders that a return holds, moves and gives back |
| `src/three.rs` | Three states of a project side by side, for a separate copy |
| `src/copies.rs` | For a separate copy: its filling, the state of a folder, a version of chosen files, and the taking of them into the project |
| `src/win.rs` | Opening, moving and removing through the handle; where an open file really lies; the low priority |

**On the disk,** in the data folder: `versions/project-<n>/<number>.json`, one for each version, with its own sum in the last line; `contents/<two signs>/<sum>`, the bytes of each file once, packed. They are **not encrypted.**

**What holds**

- A version is written last, when all its contents are on the disk and were read back. An end in the middle leaves nothing that looks like a part of a version.
- What is a part of the project is said by Git (`ls-files`), asked through `desk-changes`. Without Git it is all but what programs make again.
- Left out and written down by name: files with keys (`desk-keys-in-files`), databases, files over 100 MB, links, repositories inside, the folders of the program, what Git does not see. A folder stands there once for all that is in it.
- What a version names as left out is never among what a return would take away, whatever Git says of it today.
- A link is never followed, and a file whose folder became a link on the way is not read.
- `compare` gives the same answer for the same state, so the list that was read can be compared with that at the press.
- A removal takes only contents that no other version needs. While one version does not open it takes none.
- No version is ever removed by itself, but for the one that was kept for a return that did not happen.

**The return**

- It is done only for the list that was read. Another one is given back, and nothing changes.
- Each file that it changes, and each folder on the way to one, is held from before the first change to the last: nobody writes in them, renames them or puts a link there. One that another program writes in is refused by name.
- Before the first file moves, all that is there now is kept as a version, and the content of each file that will go is read back from it.
- New files wait, whole and written through, in a hidden folder `.desk-versions-…` in the project. A file never takes the place of another one.
- An error in the middle puts everything back. What could not be put back is named, and the plan stays.
- After a sudden end `settle` finishes it when all files are new, and else takes it back; but only when every file is as the plan knows it and Git has the same commit. In every other case nothing moves until he chooses (`abandon`, and then an ordinary return to either version).
- When the last file is in its place, forward or back, the plan says that it is over. From then on his files are his own again: what was put aside is cleared at once or at a later `settle`, and nothing else moves.
- While a return is half done nothing is kept and no version is removed, and the project is not removed from the program. While only a hidden folder waits, the versions whose files are in it stay. When the mark cannot be written and the clearing fails too, the plan is removed: then a hidden folder stays that nobody clears.
- Git is asked and never told: no branch, index, hook or setting changes.
- Not carried over: the marks hidden and read-only, the rights that a file or its folder has of its own (it gets those of the folder of the project), and other streams of a file. Folders with nothing in them are not made again. The files have the hour of the return.

**A separate copy of the project for one session**

```rust
let start = versions.lay_out(project, first, &copy, go)?;             // `first` is kept with `Ask::copy`
let mine = versions.state(Root::Copy(&copy), Some(&start), go)?;
let now = versions.state(Root::Project(&folder), Some(&start), go)?;
let read = three(&start, &mine, &now);
let kept = versions.keep_from(project, &copy, &mine, &paths, name, go)?;
let what = Taking { name, start: &start, copy: &mine, read: &read, paths: &paths };
versions.take(project, kept.number, &folder, &what, go)?;
```

- `size` says how much a copy would be and what would be missing, and opens no file.
- The data folder stays closed. Only a folder that lies directly in `copies/`, and not through a link, is read or filled, and only by these calls.
- Git in a copy is asked only when the copy has a `.git` of its own, and never one above it.
- A file of the start that is there is read also when Git no longer lists it, so it does not count as gone.
- A taking is a return of the chosen files alone, with all that holds for a return. It asks for the list that was read, and for a version that holds each chosen file as the copy had it. The folder of the copy is not needed.
- A version of chosen files (`FromCopy`) is never the goal of a return or of a filling: all other files would go.
- The versions of copies, and the plan of a taking, have form 2. A program that knows only the first says "newer" of them.
- Who keeps the copies keeps their start too. `take` and `settle` say what ended, but when the program ends right after a taking and before its answer, `settle` can say nothing of it. So a mark of one's own before `take` is needed.

**What it does not know**

- A key written in an ordinary file is kept.
- Somebody can write in a file while it is read: then the version has what was read, and names the file (`moved`).
- Whether a folder followed by OneDrive behaves as others. Not tried.

`cargo test` needs Git. `cargo test --release -- --ignored --nocapture` says how long about 300 MB take.
