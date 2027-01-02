# desk-copies: a separate copy of a project for one session

Makes the copy, says what differs, takes the chosen files into the project, and removes it. **In the project only `desk-versions` writes,** with its list, its version before and its return. The design and its reasons: `work/2027-01-01-copy-for-a-session/design.md`.

```rust
let copies = Copies::of(&data, Arc::clone(&versions), Git::here());
copies.tidy()?; // at the start of the program, before any session
let made = copies.make(project, &folder, &Ask { name, with, much: false }, &mut |step| true)?;
let list = copies.compare(number, &folder, &mut |step| true)?;
copies.gather(number, &folder, &list, "menu.php", &mut |step| true)?; // and `gathered` says what became of it
let went = copies.take(number, &folder, &list, &paths, &mut |step| true)?;
copies.before_return(project)?; // before each `go_back` of the versions, the undoing of a taking too
let asked = copies.untaken(number, &folder, &mut |step| true)?;
copies.remove(number, &folder, &asked, &mut |step| true)?;
```

| Path | Holds |
|---|---|
| `src/lib.rs` | The list of the copies, the comparison and the taking |
| `src/make.rs` | A version, the folder filled from it, the files that he ticked |
| `src/git.rs` | The repository of the copy itself |
| `src/gather.rs` | A file that both changed, laid in the copy for the session to bring together |
| `src/start.rs` | What the copy and the project have in common, and how it moves |
| `src/remove.rs` | The removal, and what a sudden end left |
| `src/record.rs` | The file that says what a copy is |
| `src/points.rs` | Which instructions of the project name its folder by the full path |

**On the disk,** in the data folder: `copies/<number>-<name of the project>/`, and beside it `<number>.json`. The number is the hour, so no folder ever gets the name of an earlier one: programs remember by the name which folder is trusted.

**What holds**

- Nothing is written in the folder of the project but by `desk-versions`, and nothing in its `.git`. The repository of the copy has one record, no address, and the files byte for byte; nothing of the project starts in the making.
- What Git is told not to see by files outside the folder of the project is told to the Git of the copy too.
- A key comes only by a tick, and is told to Git as not to be seen. A login never comes. None of them goes back or into a version. One that was written or changed in the copy is named in the list, also when the project has its own; of a ticked one only its size and hour are kept, never a sum.
- After a taking the taken files are the start for both. After a return of the project the start from then holds again, and the work of the copy is offered once more: what both had changed stands again as changed in both. The question before a removal knows this too. A file that he himself put back is not.
- A file of the project that was laid in the copy is no work of the session, until somebody changes it. Whether the session brought two changes together is not known here, only whether it changed its file since.
- Before a removal all that was not taken is kept as a version, and it can be taken without the folder. What no version holds (keys, databases, large files, links) is said by name before.
- The folder is renamed before it is removed. That does not go while a program stands in it or has a file open, and then nothing is lost.
- A link is removed as a link.

**Not known here:** whether a session works. The window asks that before a taking and a removal.
