# desk-secrets: the place for keys and passwords

The Rust half of the page „Тайни“ of Project Desk. The user keeps a key or a password once, says for which projects it is, and copies it with his own hand. The values lie in one file that Windows encrypts for him. No model sees one: nothing here gives a value to a session.

## Build and test

In PowerShell, in this folder. Rust 1.101 or newer and the C++ build tools are needed.

```powershell
cargo test
```

The tests use made-up values in folders of their own, and passwords that cost little to try. `tests/windows_clipboard.rs` makes the real clipboard calls in a window station that nobody sees, and shows by the number that Windows counts that the clipboard of the desktop did not change. When Windows gives no such station, or something is copied in it already, it stops before the first call and prints `NOT CHECKED`; that is no failure.

## Use

```rust
let store = Store::at(&data_folder);
let number = store.add("Ключ за магазина", &Hidden::new(typed), vec![project], false)?;
store.add("Общ ключ", &Hidden::new(typed), For::All, false)?; // for every project, those that come later too
store.add_told("n8n", ("https://n8n.example.com", "header X-N8N-API-KEY"), &value, For::All, false)?; // address and note: no secret, told to sessions, not bound by the lock
for entry in store.list()? { /* name, for which projects, hours; no value */ }
let copier = Copier::new(WindowsClipboard, STAYS); // one for the whole program
copier.copy(number, store.value(number)?)?;
```

- `Store::value` is the one way for a value to come out. It gives a `Hidden`: `Debug` prints `Hidden(…)`, it cannot be cloned, and its memory is wiped when it is let go. `Hidden::expose` shows the text; who calls it answers for where it goes.
- `Copier` clears the clipboard after 30 seconds, and only if the value is still there. A second copy begins the time anew. When another program holds the clipboard, `holds().late` says so and it is tried each second. **Call `clear` when the program ends**: a `Copier` that is never dropped does not do it by itself.
- Each call of a `Store` reads the file, so several windows and programs can use one folder. Only the key of an open lock is kept in memory.
- The calls wait for the disk, for another writer (5 seconds) and for the clipboard (1 second). Do not call them on the thread of a window.

## The lock

Off at first. With a password the values open only after `unlock`; names, projects and hours are listed also without it.

```rust
let store = Store::at(&data_folder);            // one for the program: its clones have the lock together
store.tidy()?;                                  // at the start of the program
store.set_password(&typed, &typed_again)?;      // on; it is locked after that
store.unlock(&typed)?;                          // until `lock_now`
store.lock_now();                               // when Windows is locked, at sleep, at the end
store.change_password(&old, &new, &new_again)?;
store.remove_password(&typed)?;                 // off; 0.4.0 opens the file again

let store = store.with_hello(signer);            // who asks him for a face, a finger or the PIN
store.set_hello(&typed)?;                       // Windows Hello opens it too
store.unlock_by_hello()?;
```

- **While it is locked** `value`, `add`, `change` and `remove` say `Locked`. `state` says which it is.
- **A forgotten password cannot be got round.** `put_locked_aside` gives the file another name, `secrets.locked-1.desk`, so that a new one can be begun.
- **On, off and another password are one way:** the new file is written beside the old one, read from the disk, opened by the password as it was typed the second time, and compared value by value. Then it takes the place of the old one. A cut before that leaves the old file. No copy stays: it would hold every key without the lock. `tidy` removes a new file that a cut has left.
- **`Altered`:** the name, the projects or the mark of a secret were written by another program. Its value is not given. It is made good only by a `Change` that gives all four anew, the value too.
- **After five wrong passwords** 30 seconds pass between two (`Wait`). That slows a person. A program that has the file does not come through here; what holds it back is the price of each try.

The key is made with Argon2id, by the crate `argon2` of RustCrypto (MIT or Apache-2.0): 64 MiB, 3 rounds, 4 lanes, the second recommended choice of RFC 9106. The numbers stand in the file, and more than 1 GiB or 10 rounds is taken for damage. The cipher is AES-256-GCM and the random numbers are those of Windows. A password is taken in its composed form (NFC) as UTF-16, so the same letter typed in two ways is one.

### Windows Hello

Windows holds a key and signs one text of ours after a face, a finger or the PIN. The SHA-256 of the signature opens the key of the file, beside the password.

- **It is never the only way.** A PIN that is reset takes the key with it, and nothing promises that Windows signs the same way for ever. Then `HelloRefused` comes and the password opens.
- **It is proved before it is switched on:** two signatures must be the same and must open the key. So he is asked three times then. With a wrong password he is not asked at all.
- **Each new password begins without it.** `change_password_by_hello` is for a forgotten one.
- **`Signer` is only a trait here.** The one of Windows is in `panels/secrets/bridge/src/hello.rs`, and only a window that a person sees has it.
- An earlier build of this crate that knows the lock and not Windows Hello keeps it in the file.

## The file

`secrets.desk` in the data folder, beside `project-desk.sqlite`. `secrets.lock` is empty and only held open by the one who writes.

```text
project-desk-secrets 1          a line in clear: whose file it is, and its version
<one seal of Windows>           names, projects, hours and marks as JSON
  <a seal of its own>           each value, in hexadecimal digits
```

With a lock the first line says 2, so that 0.3.0 and 0.4.0 say `Newer` and change nothing. The seal of Windows stays around all of it. Inside, `lock` holds the numbers of Argon2id, the salt and the key of the file, closed under the key from the password; each value is closed under the key of the file and bound to its number, name, projects and mark. Each password has a key of the file of its own. Without a lock nothing in the file is new.

- **Two seals,** so that a list opens no value, and so that not even the names can be read from the file. The seal of a value holds its number: put under another secret, it does not open.
- **It is written whole beside the old one** (`secrets.desk.new`), read back, and put in its place. A write that is cut leaves the old file.
- **What does not open is never written over:** `Damaged`, `NotOpened` (another user or another Windows made it, or the password was reset), `Newer`, `Busy`, `Disk`. Only a file that is not there is an empty list. `put_aside` gives a damaged or not opened file another name, `secrets.not-opened-1.desk`, so that a new one can be begun. It deletes nothing.
- **No earlier version is kept:** a removed secret is in no file of this library. What a backup program or the disk itself still holds is not reached.
- What a later version adds to the JSON is kept by this one. A change that this one must not write over needs a higher number in the first line.

**A key for all projects** is written as one mark in the list of its projects: number 0 and a folder with a sign that Windows allows in no name, so it can be no project. Nothing else in the file is new, and its number stays 1. Version 0.3.0 opens the file, takes the mark for a project that is gone, and so gives that key to no project; a change of the name or the value there keeps it. "All" is read only when the mark stands alone: with a project beside it, which only an older version can write, the key is for that project. An empty list is "for no project". `tests/older.rs` changes a file with the sources of 0.3.0 and reads it here, and back.

A project is its number in the database **and** its folder. A database that is begun anew counts from 1 again, and the number alone would give a key to another project. So a project whose folder has moved must be ticked again.

## What it protects from

| Yes | No |
|---|---|
| Somebody who has the file: a copy, a backup, a synchronised folder, another user of the computer | A program that runs as the user, without a lock: it can ask Windows as this one does. The words given to Windows with a seal are in this code, and are no password |
| A value in a list, a log, an error or a panic | The password of Windows is reset, not changed: the file may not open any more |
| A copied value that is forgotten in the clipboard | A program that reads the clipboard in those 30 seconds, or that keeps a history and does not ask what Windows says about it |
| | Project Desk is killed in those 30 seconds: the value stays in the clipboard |
| With a lock, while it is locked: also a program that runs as the user, as far as the password holds against guessing | Such a program while the lock is open: it can read our memory, or run in our place. A false window for the password, or a recorder of the keys |
| | Such a program that puts a file of its own, without a lock, in the place of this one: what he keeps there after that is not locked. `state` says `Off` then |
| | An older file with the same password, put back |
| | With Windows Hello: anybody whose face, finger or PIN is in this account of Windows; and a question of Windows that another program brought up and he approved. Whether Windows gives our key to another program of his, Microsoft does not say for programs that are not from its Store |
| | Memory that this library does not have: a page, a bridge, a paging file |

## Proved, and not

| Real, on this computer | With a stand-in | Not tried |
|---|---|---|
| The seals of Windows; damage at each byte; a file cut at nine places; eight writers at once; a file held by another program | The 30 seconds, as 0.3; a clipboard held by another program at the end of the time | Another user of Windows, a reset password, another computer: played by a key whose name is not here |
| The clipboard calls, the three marks, clearing only the own value, in the unseen station | | That the history (Win+V) and the cloud heed the marks |
| The value in no output, error, panic, file or file name, and in no memory given back | | The power goes during a write |

Memory is looked at where it is given back, in the test's own allocator; the memory of Windows for a seal is wiped by this code and not looked at.
