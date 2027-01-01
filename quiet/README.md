# desk-quiet: trial windows that do not come in front of the person

A trial script starts its trial window through `desk-quiet.exe`. The window then lives on a desktop of Windows that is never shown: it is not on the screen, it has no button on the bar of Windows, and it cannot take the front or the keyboard from the person at the computer. The page still draws, and the script works in it through the debugging port of the WebView as before.

Status: built and tried by its author on one computer on 2026-12-28 (Windows 11 Home 10.0.26300, WebView2 159.0.4402.78). Not checked by anybody else yet, and no trial script uses it yet. The numbers of the trials are in the report of the task, `work/2026-12-28-quiet-trials/report.md`.

## The line that each script changes

Each script starts its program with `spawn`. The launcher goes in front of the program; the environment and `stdio` stay as they are. Line numbers as read on 2026-12-28 at 12:25; the sessions that own the scripts are editing them.

| Script | The line today | The line with the launcher |
|---|---|---|
| `panels/terminal/scripts/window.mjs`, line 63 | `const child = spawn(program, [], { env, stdio: "ignore" });` | `const child = spawn(resolve(import.meta.dirname, "../../../quiet/target/release/desk-quiet.exe"), [program], { env, stdio: "ignore" });` |
| `panels/codex/scripts/window.mjs`, line 61 | the same | the same |
| `panels/projects/scripts/window.mjs`, line 50 | the same | the same |
| `panels/files/scripts/trial.mjs`, line 110 | the same | the same |
| `app/scripts/window.mjs`, line 160 | `const child = spawn(file, [], { env, stdio: "ignore" });` | `const child = spawn(resolve(import.meta.dirname, "../../quiet/target/release/desk-quiet.exe"), [file], { env, stdio: "ignore" });` |

All five scripts already import `resolve` from `node:path`.

The script of the app starts its program in a second place too, line 135, to see what a second start on the data of a running window does. That line changes the same way:

```js
const child = spawn(resolve(import.meta.dirname, "../../quiet/target/release/desk-quiet.exe"), [file], { env: { ...process.env, PROJECT_DESK_DATA_DIR: data }, stdio: "ignore" });
```

Nothing more is needed for the two starts to find each other: all that one script starts is on one desktop.

## How a script holds the launcher

As it holds the program today.

- **The cross:** `taskkill /PID child.pid` without `/F`. The launcher passes the closing on to the window of the program, and ends with the program's exit code.
- **The hard end:** `child.kill()` ends the program at once. What the program started is not ended by the launcher: it ends as it does today when the program is ended, the WebView by itself. A start at once on the same data and the same port works.
- **The program ends by itself or suddenly:** the launcher ends with its exit code and ends nothing more.
- **The script itself is gone** without ending its window: the program ends at once, as today. Node ends the processes that it started when it ends, so Windows ends the launcher with the script, and the program with the launcher. If the launcher sees the end of the script before Windows ends it, it ends all that the program started too; this second part is not done with `DESK_QUIET_SHOW`.
- **One desktop for one script.** All that one process starts through the launcher is on one desktop, as it is on one screen today: a second start on the same data finds the first. The windows of another script are on another desktop.

## What changes for a script, beside the line

- **`child.pid` is the launcher, not the program.** A script that measures the program by `child.pid` (its memory, its windows, what it started) measures the launcher. The number of the program is written to the file named in `DESK_QUIET_PID_FILE`.
- **The process tree has one more process:** the launcher, then the program, then the rest.
- **`taskkill /PID` on the number of the program itself closes nothing** on a desktop that is not shown: it answers "SUCCESS" and the window stays. Use the number of the launcher, which is what `child.pid` is.
- **A helper that asks Windows for the window from outside does not find it.** From the screen `(Get-Process -Id …).MainWindowHandle` is 0, and the windows of the program are not among the windows that can be listed. A helper that moves, sizes or minimises the window must run on the desktop of the window: start it through the launcher too, from the same script, and give it the number of the program. There it must find the window by its title or its class (`Tauri Window`) and not by `MainWindowHandle`: on such a desktop that is a small window which Windows itself adds to the program, above its own. With `DESK_QUIET_SHOW` it is the window of the program, as today. The script of the terminal has two such helpers, `drag` and `show`.
- **The pointer on the screen** may get its small ring for a part of a second when a window starts: after 11 and 17 of 25 starts in two full runs, for 0.1 to 1.7 seconds, mostly about a quarter of a second. The launcher starts the program without it; the ring comes from what the program starts itself, the WebView.

## Environment

| Variable | What it does |
|---|---|
| `DESK_QUIET_SHOW` | Anything but empty and `0`: the program starts the usual way, on the desktop that is seen. For the day when a person wants to watch a trial. Quiet is what happens without it. |
| `DESK_QUIET_DESKTOP` | The name of the desktop. Without it the desktop is the one of the process that started the launcher, named `desk-quiet-<its number>-<when it was made>`. A name is for a window that must be alone on a desktop, and for a helper that is started by another process than the window. Give a name that starts with `desk-quiet-` and holds the number of your own process, so that two runs never share one. |
| `DESK_QUIET_END_ALL` | Anything but empty and `0`: `child.kill()` ends the program and all that it started, at once. Not what the scripts expect today: a start on the same data just after it failed in two of four trials, and the terminal trial came back as if it had kept nothing. |
| `DESK_QUIET_PID_FILE` | A file that gets the process number of the program, as text. |

The launcher's own exit codes, when it could not do its work; every other code is the program's: `0xDE5C0001` no program was named, `0xDE5C0002` the desktop could not be made, `0xDE5C0003` the program could not be started, `0xDE5C0004` the program could not be held, `0xDE5C0005` the process that started the launcher is gone. The reason is written to the standard error.

## What a trial must not expect on that desktop

Each of these was tried or read; the source and the numbers are in the report.

- **The icon in the corner of the screen.** There is no bar of Windows on that desktop, and `Shell_NotifyIcon` fails. A trial of the icon needs `DESK_QUIET_SHOW`.
- **A notice of Windows.** Not tried, because it would have appeared on the person's screen or nowhere; a trial of a notice needs `DESK_QUIET_SHOW`.
- **The dialog of Windows for a file.** It opens there, where nobody can answer it, and the program waits. A trial must not open it, or must close it itself.
- **A clipboard of its own.** The desktops of one person share one clipboard. A trial that writes the clipboard writes the person's, hidden or not.
- **Real keys and the real mouse of Windows.** They go to the desktop that is seen, never to this one. Keys and mouse through the debugging port work.
- **To lose the front, or to be put away, as the page sees it.** Nothing but the windows of the same script is on that desktop, and none of them is ever behind the others for its page: every page there says `document.hasFocus()` true, two windows at once too. A window that a helper puts away (minimises) there still says that it is visible and goes on drawing. On the screen a window that is put away says that it is hidden and has no focus, and gave no picture in 8 seconds. A trial of what a page does without the front, or hidden, needs `DESK_QUIET_SHOW` or the emulation of the debugging port.
- **A window of a program that the trial starts with a console of its own.** Windows 11 gives a new console window to Windows Terminal, which opens on the desktop that is seen. The launcher starts the program itself without a console window; what the program starts later is the program's business. A console program started through ConPTY, as the terminal does it, has no such window and works.
- **A second window on the same data from another desktop.** Its program ends by itself. This happens only if a name was given with `DESK_QUIET_DESKTOP`, or if two scripts share one data folder.
- **Opening a link or a file with the program of Windows for it.** Not tried: where that program would open is not known.

## What it leaves behind

Nothing is installed and nothing lasts: no administrator, no registry, no service, no scheduled task, no setting of Windows. A desktop exists while a process is on it or holds it, and Windows removes it after the last one is gone: where that was timed it took less than half a second after the last process, once 19 seconds. In 3 of 17 runs one desktop stayed longer, empty, with no process of the run and no window on it, and went by itself some minutes later; why is not known. Such a desktop is a name in the list of Windows and is never used again. Windows let 46 desktops exist at once when that was tried. The launcher writes one file, and only when `DESK_QUIET_PID_FILE` names it.

## Why Rust, and which package

The launcher must have no console window of its own, must hold the program in a job of Windows so that ending the launcher ends the program, and must start fast. PowerShell would cost its own start at every window and would bring a console. The launcher is one Rust file with one package, `windows-sys` 0.101.0, the same version that `crates/desk-pty`, `crates/desk-codex`, `crates/desk-claude-state` and the app already hold. It builds without the network, in a build folder of its own.

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd project-desk/quiet && cargo build --release --offline
```

The result is `target/release/desk-quiet.exe`. Git should ignore `project-desk/quiet/target/`.

## The proofs

```sh
cd project-desk/quiet && node proofs/proof.mjs <folder for the results> [step …]
```

Without a step it runs all but one and shows no window; it took from 5 to 14 minutes, by how busy the computer was. It copies the two trial programs (the projects and the terminal) into a folder of its own in the temporary folder of Windows, runs only the copies, and removes the folder by its exact name. It sends no key and no mouse through Windows and opens no clipboard. The step `shown` runs only when it is named: it shows one window on the screen, to prove `DESK_QUIET_SHOW`, and puts it away at once (in the one run: 19 milliseconds after it appeared, and it did not take the front).

| File | What it is |
|---|---|
| `src/main.rs` | The launcher |
| `Cargo.toml`, `Cargo.lock` | Its one package, at the version the project holds |
| `proofs/proof.mjs` | The script of the proofs: writes `result.json`, the pictures and `watch.jsonl` into the folder it is given |
| `proofs/watch.py` | Watches Windows meanwhile and only reads: the window in front, the pointer, the desktops, the processes of the run, their windows |
| `proofs/probe.py` | A small program with windows of its own, run on a hidden desktop to ask Windows questions from there. For the step `shown` it also puts the one shown window away |
