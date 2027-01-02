# The changes panel

Which files of a project differ from its last commit, by kind, and for a chosen one the old text and the new one, side by side or, in a narrow place, as one text. It stands on [desk-changes](../../crates/desk-changes/README.md), which asks Git, and depends on nothing in `project-desk/app/`.

**Notes on lines** are written beside them and given to a session together. The window keeps them (`app/src-tauri/src/change_notes.rs`, `change-notes.json` in its data folder); nothing of them goes into the project or into Git. A note keeps the words of its lines: when they are not where they were, it stands over the text and says so, and is never put on another line by itself (`whereNow` in `src/notes.ts`). Without the property `notes` the panel has none. **Known limit:** where the same lines stand twice with the same lines around them, a note can be shown at the other one: nothing that it keeps tells them apart.

**It changes nothing:** no button takes a file for a commit, commits, returns or deletes. **It asks nothing by itself:** Git is asked when the panel is put on the page, on "Обнови" or F5, and on one call of the program. There is no timer, and no folder is watched. Tried on made-up repositories only.

| Path | Holds |
|---|---|
| `bridge/` | The Rust library `desk-changes-bridge`, a Tauri plugin. It knows the folders of the projects and lets a page read only the files of its last list |
| `src/` | The panel, in Svelte. `shown.ts` works out what is shown for a file, without a page; every word is in `words.ts`. `notes.ts` has the rules of the notes and the text for a session, `notes.svelte.ts` what is kept, `lines.ts` the choosing of lines and the drawing beside them |
| `trial/` | A small window only for trying it, with made-up repositories. No part of the product |
| `scripts/` | `shown.test.mjs` tries `shown.ts`; `forms.test.mjs` looks for a button without its form; `trial.mjs` works in the built trial window, `window.mjs` holds its keys and mouse, `signs.mjs` the buttons that are a sign alone |

The drawing of a text is `compared` of [the files panel](../files/README.md) (`src/look.ts`), taken by path, with the numbers of its comparison. The window before a sending is `SendExcerpt.svelte` of the same panel. The rules of the notes are tested by `app/scripts/change-notes.test.mjs`.

## Build, test, try

In PowerShell, in this folder. Needed: Node with npm, Rust from 1.101, the C++ build tools, WebView2, Git.

| Command | What it does |
|---|---|
| `npm ci` | Gets the packages named in the lock file. All are among those of the files panel, in the same versions |
| `npm test` | The Rust tests of the bridge, the tests of the words and of the buttons |
| `npm run check` | Checks the TypeScript and Svelte code |
| `npm run app:build` | Builds the trial window into `target/release/` |
| `npm run trial` | Works in the built trial window, about two minutes. The window opens through [desk-quiet](../../quiet/README.md), on a desktop of Windows that is not shown. A folder after `--` gets pictures; `--no-times` leaves out the measuring. Run `npm test` before it |

The tests of the library are run in `crates/desk-changes/`.

The trial window is `target/release/desk-changes-trial.exe`. "Пробна папка" and the other cases are made once in `%LOCALAPPDATA%\Project Desk Changes Trial` and are opened as they are after that. "Избери папка" asks for a folder and only reads it, with the settings of Git of this computer. `DESK_CHANGES_TRIAL_DIR` names another place, for one start.

## Taking it into the real window

### Rust side

1. `app/src-tauri/Cargo.toml`, under `[dependencies]`:

   ```toml
   desk-changes-bridge = { path = "../../panels/changes/bridge" }
   ```

2. `app/src-tauri/src/main.rs`, where the window is set up:

   ```rust
   use desk_changes_bridge::{ChangesDesk, Git};

   let changes = ChangesDesk::new(Git::here());
   changes.set_projects(projects); // (number: i64, folder: PathBuf) for each
   app.handle().plugin(desk_changes_bridge::init(changes.clone()))?;
   ```

   `set_projects` is called again when a project is added or removed. A page names a project only by its number.

3. `app/src-tauri/capabilities/main.json`, in `permissions`:

   ```json
   "desk-changes:default"
   ```

### Page side

By path, as the files panel. No package is added: `resolve.dedupe` of `vite.config.ts` already names all that it uses.

```svelte
<script lang="ts">
  import { ChangesPanel } from "../../../panels/changes/src";

  let changes = $state<ReturnType<typeof ChangesPanel>>();
</script>

<ChangesPanel bind:this={changes} project={project.id} open={(path) => openInEditor(path)} />
```

It fills its parent, which must have a height. Below 720 points of width the list stands over the texts. When the place of the texts is under 640 points wide, two texts are drawn as one (`src/Both.svelte`): the new one, with the lines that are gone above those that came. In the window at its first size that place has about 360. A script that reads the texts there finds one `.cm-content`, and the lines that are gone in `.cm-deletedLine`.

| The window | Means |
|---|---|
| `project` | The number given to `set_projects`. Another number clears the panel and asks for that project |
| `open(path)` | "Отвори" was pressed. The path is from the folder of the project, with `/`. Not offered for a deleted file, for `.env` and the like, for a repository inside, and for what leads outside |
| `notes` | A `ChangeNotes`, one for all projects. Without it no lines are chosen |
| `recipients`, `send(to, text, waits)` | As for the editor of the files panel: who can get the text, the first one offered, and the way to them. Nothing is sent from here: he presses Enter there |
| `putNotesAside()` | Gives the file of the notes another name when it does not open |
| `changes?.again()` | Something in the project changed: a session ended its turn, a file was saved. Many calls during one question become one more question. Call it only while the panel is seen; a panel that is not on the page asks when it comes back |

Take the panel off the page when it is not seen: that also gives up a question that runs.

## Keys

| Key | Does |
|---|---|
| ↑ ↓ Home End | Move in the list. Nothing is read |
| Enter, or a press | Shows the file. The keys stay in the list, Tab goes to the text |
| Enter in the text, or the button over it | Begins a note on the chosen lines. Ctrl+Enter saves it, Esc leaves it. Shift and the arrows choose some lines |
| Esc | Closes the comparison and goes back to the list. With none open it is left to the window |
| F5, or the key that „Клавиши“ gives it | "Обнови" |

They are heard only when the keyboard is in the panel. F5 is free: the window switches the keys of the browser off (`browser_accelerator_keys(false)` in `app/src-tauri/src/main.rs`), and no other command has it: [the list](../keys/src/commands.ts). In a terminal F5 goes to the program there, as before.
