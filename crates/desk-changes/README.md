# desk-changes

Which files of a project differ from its last commit, as Git sees them, and the two texts of one: as it is in the last commit, and as it is on the disk. It is the library behind [the changes panel](../../panels/changes/README.md) and depends on nothing in `project-desk/app/`.

**It only reads.** No command that it gives to Git changes the repository, its index or a file; nothing is fetched; nobody is asked for a password; no program that the repository names is started. Read and tried with Git 2.52.0.windows.1 on Windows 11, on repositories that the tests make.

| Path | Holds |
|---|---|
| `src/git.rs` | How Git is asked: every argument and every variable that it gets is in this file |
| `src/state.rs` | Reads the answer of `git status` while it comes, counts and keeps the first ones |
| `src/place.rs` | What of a project may be read, by its path |
| `src/text.rs` | Text or not, the ends of the lines, the mark at the start, whether only these differ |
| `src/win.rs` | One group for a program and all that it starts. All `unsafe` code |
| `src/bin/stand_in.rs` | For the tests only: the program that a repository would like to have started, and a Git that never answers |
| `tests/repositories.rs` | The tests, on repositories in the temporary folder, with an empty file as the settings of the user and without those of the computer |

## Use

```rust
use desk_changes::{Git, Stop};

let git = Git::here();             // the variables of this program, without those that steer Git
let stop = Stop::default();        // stop.now() from another thread gives the question up
let seen = git.look(&project, &stop)?;
let both = git.texts(&project, &seen.files[0], &stop)?;
```

Both calls wait for Git, at most 20 seconds each (`Git::patience`): not on the thread of a window. `look` gives `Changes`, or `Unseen`: no Git, no repository, refused with a reason in Bulgarian, or given up. For a fault that is not known here the reason ends with the first line of Git's own words. It can hold a path, so it is for the panel and for no log.

`cargo test` runs the tests, about 15 seconds. `git` must be in `PATH`.

## What Git is asked

`git.exe` is the first one in the full folders of `PATH` that does not lie in the project, also not behind a link. It runs in the folder of `git.exe`, not of the project. One look is five questions, or six when files that Git follows have changed:

| Question | For |
|---|---|
| `rev-parse --is-inside-work-tree --is-inside-git-dir --show-prefix` | Is it a repository, and how far down in it is the project |
| `config -z --name-only --get-regexp ^(filter\.\|projectdesk\.)` | The names of the filters, to switch them off |
| `status --porcelain=v2 --branch -z --untracked-files=all --ignored=no --find-renames --ignore-submodules=dirty -- .` | The list |
| `rev-parse --short --verify <number>` | The short number of the commit |
| `check-attr -z --stdin filter` | Which of the changed files would go through a filter |

`Git::of_day` is for the page of a day: after the look it reads the hour of each listed file from the disk, without following a link, and asks once more, `rev-list --count --max-age=<seconds> --min-age=<seconds> HEAD --`, with `.` at its end when the project is a folder of a larger repository. It says how many, not which and not whose.

One text is one question, `cat-file --batch` with `HEAD:./<path>`. When it says "missing", `rev-parse --verify --quiet` tells a name that is not in the commit from a text that this copy of the repository was made without.

## What is switched off, and by what

| What | Switched off by |
|---|---|
| Writing the index again when only the time of a file is new | `--no-optional-locks` and `GIT_OPTIONAL_LOCKS=0` |
| The monitor of files, `core.fsmonitor`, a program or the one built into Git | `-c core.fsmonitor=false` |
| A hook. `post-index-change` is the one that a written index would start | No index is written, and `-c core.hooksPath=/dev/null` |
| An outside program for differences: `diff.external`, `diff.<name>.command`, `GIT_EXTERNAL_DIFF` | No question makes a difference in lines; the variable does not reach Git |
| A conversion of text, `diff.<name>.textconv` | `cat-file --batch` without `--textconv`. `git show` would convert |
| A pager, `core.pager`, `pager.<name>` | `--no-pager`, and Git writes into a pipe |
| A filter, `filter.<name>.clean`, `.smudge`, `.process` | An empty command and `required=false` for each name that the settings have, given with `GIT_CONFIG_COUNT`: an argument `-c` would break a name with `=` in it. That an empty command switches a filter off is not in the documentation of Git; it is measured by a test |
| Git inside a submodule, with the settings of that submodule | `--ignore-submodules=dirty` |
| Fetching what a partial copy lacks | `GIT_NO_LAZY_FETCH=1`, and for an older Git `GIT_ALLOW_PROTOCOL=none`, which allows no way to fetch |
| A question for a name or a password | Nothing is fetched, and `GIT_TERMINAL_PROMPT=0` |
| Other variables of the program that steer Git: `GIT_DIR`, `GIT_TRACE` and the like | No variable that begins with `GIT_` reaches it, but for the three that say where the settings are |

**A filter is switched off whoever named it,** also when the user himself did, as Git LFS does. `git status` runs the `clean` command for a file whose time or size is new, and the one of Git LFS writes into the repository. The price: a file that goes through a filter can be in the list without a real change. It carries the mark `filtered`, and the panel says so.

Git older than 2.31 does not hear `GIT_CONFIG_COUNT`. That is seen from the second question, and then nothing more is asked and the reason says which version is needed. No such Git was at hand to try it.

**What is left open.** The settings can name a file on another computer (`core.excludesFile`, `include.path`), and Git then reads it over the network of Windows. Between the question for the filters and the list the settings could change. Git itself is trusted, as is the `PATH` of the computer.

## Limits

| Limit | Why |
|---|---|
| 500 files in the list (`LIST_LIMIT`); all are counted | More than that is not read by a person, and usually means that `.gitignore` lacks a folder. The numbers are in the report |
| 5 MB for a text (`TEXT_LIMIT`) | The limit of the comparison in the files panel. Above it nothing is read, not from the commit either |
| 20 seconds for a call | Then Git and all that it started are ended |

- **A file renamed by hand** is a deleted one and a new one until it is given to Git with `git add`: Git looks for renames only among what it follows.
- **What changed inside a submodule** is not said, only that another commit is taken in it.
- **Only UTF-8 is text.** UTF-16 and Windows-1251 are named as another encoding.
- `.env` and `.env.*` are listed and never read, in the commit and on the disk, also under a new name when Git knows of the renaming, and behind a link. `.env.example` is read. A copy of `.env` under another name cannot be known.
- A symbolic link to a file is named and not followed. The test for it is left out where Windows does not let the user make one, as on this computer; a junction is tried.
