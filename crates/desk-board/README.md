# desk-board: the board of a project

`tablo.json` in the folder of a project says what waits for its user, what is ready and what comes next. A session writes it, and the program shows it beside the session. This library reads it, names what is missing in it and checks its texts. `desk-board.exe` is the same for a session:

```text
desk-board help     the form and the rules
desk-board check    what to change in tablo.json of this folder
```

- **A board with a gap is still a board.** `read` takes what is there and names the rest (`Gap`). Only a file that is no JSON, no text, too large or in another form gives nothing (`Fault`).
- **The form and the limits** are those of the skill `tablo-proekt` of the owner, as they stood on 28 December 2026. `check` is never stricter than its script. It does not compare the title in `where.session`: for that the histories of the sessions would be opened.
- **A file may lie outside the project:** `copy_from`, `source` and `links`. `Copy::outside` has its whole path, and the page shows it. Links are followed first (`src/leads.rs`).
- **Another computer** is not touched before the person says so (`read(root, far)`): Windows would connect to it with the name of the user. It is known by the text of the path and by the kind of the disk.
- **A file that by its name usually holds keys** ([desk-keys-in-files](../desk-keys-in-files/README.md), and a few names more, such as `пароли.txt`) is never read. It is named, and the rest of the board stands. `check` says it as a note.
- **The file is a text and never a permission.** Nothing in it is run.
- `check_here` writes the hour in the place of `"updated": "сега"` when there is nothing to change, as the script does.
- `Found::mark` is of everything in the file but the hour.

The words of a board are Bulgarian or English (`KINDS`, `LIVE`, `NOT_YET`); the script of the skill knows the Bulgarian ones only.

## Build and test

`cargo test`, in this folder. The shop in `tests/form/shop.json` is made up.
