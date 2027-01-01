# desk-harness: Project Harness in the folder of a project

Writes the files of a level of [Project Harness](project-harness/README.md) into a project, says before that what it would write, and takes back what it has written. It asks no window and no clock, starts nothing and sends nothing. Every reading and writing in a project goes through [desk-files](../desk-files/README.md).

```powershell
cargo test
py -I tests/starter/make.py <folder of the repository>   # after a new version: what its own starter writes
```

| Path | Holds |
|---|---|
| `project-harness/` | A copy of Project Harness 0.4.0, commit `b59ba8a6`, with its licence and that of icm-architect. Without the examples, the pictures and what the repository keeps for itself. Not changed by hand |
| `build.rs` | Puts the copy into the program |
| `src/made.rs` | The files of a level, byte for byte those of `scripts/init.py`, without Python |
| `src/look.rs` | What stands in the folder: free, set up, with instructions of its own, or with something foreign that the check would run; and each file: new, there already or not possible |
| `src/git.rs` | What a `.gitignore` keeps out of Git: whether `.env` is one of them, and whether something of that kind is there now. And by which line of its settings Git would start a program |
| `src/write.rs` | The writing and the way back |
| `src/kept.rs` | `project-harness.json` in the folder of the data: which new projects are asked about, and what the last press made in each |
| `src/shelf.rs` | The whole copy in the folder of the data, for a session that reads it |
| `src/python.rs` | Whether there is a Python on the PATH. It is not started |
| `tests/starter/` | What the starter of the repository wrote for each level: sums and paths |

**What holds**

- A file that is there is never written over, moved or changed. Where a project has `AGENTS.md`, `AGENTS.override.md`, `CLAUDE.md` or `.claude/CLAUDE.md` of its own, nothing is written at all. Other instructions (`CLAUDE.local.md`, `.claude/rules/`, `GEMINI.md`, `.github/copilot-instructions.md`) stop nothing and are named.
- **Nothing is written where the check would run something that is not of the harness,** for `AGENTS.md` tells every session to run it. That is a Python file or a package in `checks/` that is not byte for byte ours: Python loads `checks/json.py` before its own `json`. Or a `git.exe` in the folder of the project. Or settings of Git in the project, in the places where Git looks for them, with `fsmonitor` other than yes or no, a `program` (the one that checks signatures), a clone in part (`promisor`, `partialClone`, `partialclonefilter`: what fetches the missing part is named in the settings too), or an `[include]`. The first three were seen to start a program with Git 2.52; an include can bring any of them. A project that is set up and has `.claude/settings.json` may grow all the same: that changes nothing of what is run.
- **Not covered:** what comes later, with a `git pull` for example; a `git.exe` in a folder below, from which a session starts the check; other settings of Git that may start a program and are not known here.
- The place of the folder stays open in `AGENTS.md`: the path often has the name of the user in it, and the file goes into Git.
- It is all or nothing: a fault at any file takes back what this press has made. What somebody changed in that moment stays and is named.
- Nothing goes through a link, not even through one that stays in the project.
- The way back takes only files whose bytes are still those that were written, by the bin it is given, and folders of this press that are empty. `.gitignore` stays while a file with keys, `checks/keep-out.txt` or something in the internal folders is there. `still` says before it what would go and what would stay; `remains`, what a press that failed has left.
- Before anything is written the way back is kept. A `project-harness.json` that does not open, or of a later version, is never written over, and then nothing is written in a project either.
- A sudden end in the middle of one file can leave a `.desk-….tmp` of `desk-files` in the project. Nothing removes it.
