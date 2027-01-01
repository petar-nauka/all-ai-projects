# desk-files

The file half of Project Desk, as a Rust library without a window: list one level of a folder, read a text file or a picture, save it without losing another program's change, create, rename, search by name and inside the files, notice what other programs change, give a file or a folder to a bin, and keep drafts of what was not saved. Everything happens inside a root folder that the caller allows. Windows only.

It is its own workspace and depends on nothing in `project-desk/app/`.

## Build and test

In this folder, with Rust 1.92 or newer and the C++ build tools:

```powershell
cargo test
```

About 35 seconds, nearly all of it in `tests/tree.rs`. That test needs `py`: it builds the tree of `project-desk/bench/make_tree.py` (50 folders, 10,000 files) in a temporary folder and reads every file. Without it, in about two seconds:

```powershell
cargo test --lib --test files --test picture --test watch --test inside --test drafts --test to_bin
```

Every test works in a temporary folder that it makes and removes. The test for symbolic links prints `NOT RUN` when the Windows user may not make them; to see that line, add `-- --nocapture`.

Before a change is handed over:

```powershell
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Measure

```powershell
cargo run --release --example measure
```

Prints the times for one folder with 10,000 files and for a save, each run 21 times.

## Use

```rust
let root = Root::open(folder)?;                       // every path below is relative to it
let level = root.list(Path::new("Статии"))?;          // folders first, then names
let first = level.portion(0, 100);

if let Opened::Text(file) = root.read(path, 5_000_000)? {
    // file.text has only \n and no BOM; save puts back what the file had
    let version = root.save(path, &file.version, &edited)?; // keep it for the next save
}
```

`save` answers `FileError::Conflict` and writes nothing when the file on disk is no longer the version that was read. What else a caller must know is in the comments of the public types and in the report of the task, `work/2026-12-26-files-core/report.md`.

Watching is a question that the caller asks again and again, for example twice a second:

```rust
let what = vec![Watched { path: "Статии".into(), seen: Some(level.stamp()) }];
let mut watch = root.watch(what)?;                    // folders and files, each by itself, not what is below
for change in watch.look() { /* change.now is None when it is gone */ }
```

It compares the time of the last change and the size, and holds nothing open. The usual way of Windows, `ReadDirectoryChangesW`, keeps every watched folder open, and then no program can rename the folder above it: measured on 26 December 2026 on Windows 11, error 5. What this way cannot see: a file that got another text of the same length and its old time back. A save still finds that, because it compares the contents.

A draft is a text that was not saved yet. It lies in a folder outside every project, one file for each path, written in one step:

```rust
let drafts = Drafts::open(&folder, &[&root])?;        // refused inside any of these roots
drafts.write(&Draft { file: "Статии/а.md".into(), text, bom, line_endings, version }, &limits)?;
let all = drafts.list()?;                             // damaged ones are counted and set aside
```

The first line of a draft names its format, the second is the SHA-256 of the rest, so a draft that is not whole is never taken for one. `Drafts::remove_all(&folder)` is for a project that is removed from the program: it removes the drafts, and the folder if nothing else is in it.

To delete, a thing is given to a `Bin`. This library has none of its own, so nothing in it and in its tests can reach the Recycle Bin of Windows; that one is in `panels/files/bridge/src/bin.rs`.

```rust
let goes = root.what_goes(path, &projects)?;          // to be said in a question
root.to_bin(path, &goes, &projects, &bin)?;           // refused if it is no longer the same
```

The root, a folder of one of the `projects`, one that holds such a folder, and `.git` are refused. So is a folder with a file in it that is held or read-only, before anything is moved, and a path with a name that the shell reads as another (`а.md.` is `а.md` to it). Of the answers only `NotGone::Partly` and `NotGone::Unsure` mean that something was moved.

| File | Holds |
|---|---|
| `src/root.rs` | the allowed root, the check of paths, create and rename |
| `src/list.rs` | one level of a folder, in portions |
| `src/text.rs` | reading, BOM, line endings, windows-1251, the fingerprint |
| `src/picture.rs` | the bytes of a PNG, JPEG, GIF, WebP, BMP, ICO or AVIF file, known by how it begins; the real path of a file or a folder for another program |
| `src/explorer.rs` | a file or a folder shown in the Explorer of Windows |
| `src/save.rs` | the save, and a new file with a text |
| `src/search.rs` | search by name, and the walk through all folders |
| `src/inside.rs` | search by what the files hold |
| `src/watch.rs` | what changed since it was last looked at |
| `src/bin.rs` | what goes with a file or a folder, and giving it to a bin |
| `src/drafts.rs` | texts that were not saved, outside every project |
| `src/error.rs` | why something was not done |
