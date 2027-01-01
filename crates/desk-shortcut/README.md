# desk-shortcut

The shortcut of Project Desk in the Start menu. Windows shows a notice under the name of a program only when a shortcut there carries that name, so without it the notices stand under "Windows PowerShell". The window uses it at each start: `app/src-tauri/src/named.rs`.

```rust
use desk_shortcut::{Kept, Shortcut};

// The folder comes from the window. A trial gives `None`, or a folder of its own.
let shortcut = Shortcut::new(Some(folder), "Project Desk", "local.project-desk")?;
match shortcut.keep(&std::env::current_exe()?)? {
    Kept::Made | Kept::Moved(_) => {}  // written
    Kept::AsItWas | Kept::NoFolder => {}  // nothing was written
}
```

| Call | What it does |
|---|---|
| `look` | Says what is there: nothing, ours with the program that it opens, or something that is not ours |
| `keep` | Makes the shortcut open this program |
| `remove` | Takes ours away. The program itself is not touched |

## The rule

**The shortcut opens the Project Desk that was started last: it is written when there is none, or when it opens another file or one that is gone.**

- So a build that was deleted is repaired by the next start of any other one. Between the two the shortcut opens nothing; no program runs then that could repair it.
- The same file in other letters, or through another folder, is the same program, and nothing is written.
- What a person changes in the shortcut, as a key for it, stays as long as it opens the same program. When it is written, it is written anew.
- A shortcut that a person deletes comes back at the next start.

## What is ours

A shortcut with this name of the file **and** with our name for Windows (its AppUserModelID) inside. Anything else of that name is `NotOurs`: another shortcut, a text, a folder, a damaged file. It is not written over and not removed, and `keep` says so.

The installer that Tauri 2.13.1 makes writes its shortcut under `${PRODUCTNAME}.lnk`, in the same folder, with `${BUNDLEID}` inside. With the name and the identifier of `tauri.conf.json` the two are one and the same.

## How it is written

- Windows makes the bytes and reads them back in memory, before the disk is touched. A path that it does not keep, as one of 300 letters, is an error.
- They are written whole beside the shortcut, as `Project Desk.lnk.new`, and then put in its place. A write that is cut leaves the old one.
- A file that another program holds is waited for, up to 5 seconds. **Do not call it on the thread of a window:** without waiting it took between 20 and 255 ms on a busy computer.
- The library asks Windows for no program that is gone, and does not know where the Start menu is: a test reads its code for the words by which one would look.
- A shortcut holds the whole path of the program, and Windows adds the name of the computer. It is for this computer only.

**COM stays begun until the program ends.** Windows makes shortcuts through COM. When the last user of COM in a program ended it while others began it, the program fell, inside Windows: 8 of 12 runs of 4 seconds, with eight threads that make shortcuts all the time. With COM kept begun, by one call that is never taken back: 0 of 24. A window with a page of WebView2 keeps it begun anyway; this library does not count on that.

## Tests

`cargo test`, in this folder. Real shortcuts in a temporary folder of each test; the Start menu is not opened. Windows PowerShell plays the other program that reads and makes shortcuts. `tests/com.rs` is a program of its own for the fall above; without the repair it fell in 2 of 4 runs, so one good run of it proves little.

Not tried: the Start menu itself, a shortcut that is pinned there or on the taskbar when it is written anew, and whether a notice comes under the new name.
