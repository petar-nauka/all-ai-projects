# files: the tree of folders and the editor

The window half of the files of Project Desk: the tree, the editor with its tabs, drafts of what is not saved, the search by name and inside the files, the preview of Markdown with the pictures of the project, a picture opened by itself, and an HTML file shown as the page it is, with nothing in it running. A marked part of a text can be handed to the window for a session; the panel itself sends nothing. What a session changed in an open file, or proposes for it, is seen beside the text from before, and taken or refused, whole or in part. What other programs change on disk shows by itself. A file or a folder can be deleted, into the Recycle Bin of Windows and never for good. It reads and saves through [desk-files](../../crates/desk-files/README.md). It has a trial window of its own and is made to be taken into the real one.

| Path | Holds |
|---|---|
| `bridge/` | `desk-files-bridge`, a Tauri plugin in Rust: the calls of the files core for a window, inside folders that the Rust side allowed |
| `src/` | The two Svelte components, `FileTree` and `Editor`, and `ProjectFiles`, which holds the open folders, the tabs, the texts and the last search of one project |
| `trial/` | The trial window: its page, and its Tauri program in `trial/src-tauri/` |
| `scripts/trial.mjs` | Opens the built trial window on generated folders and works in it with mouse and keys, while a second program changes the files |
| `scripts/markdown.test.mjs`, `scripts/excerpt.test.mjs`, `scripts/giving.test.mjs`, `scripts/marks.test.mjs`, `scripts/page.test.mjs`, `scripts/names.test.mjs`, `scripts/going.test.mjs`, `scripts/outside.test.mjs`, `scripts/proposal.test.mjs`, `scripts/forms.test.mjs` | What the preview makes of a text and of a link, what is written for a session from a marked part, which file can be given to one and what a terminal gets, what is marked in it, what a style of a page names, what is a name for a file, what is said before and after a delete, what the menu offers outside the window and why not, and what becomes of a proposal, without a window |

Two files are taken by path from the panel of the tasks, `../tasks/src/marks.ts` and `../tasks/src/words.ts`: the rules and the words for what a client may read as its own. That is their one true copy; they import nothing at run time and need no package. A copy of this folder alone does not build.

## Build and test

Needed: Node with npm, Rust with Cargo, the C++ build tools, WebView2, and `py` for the trial by script. Run everything in this folder.

| Command | What it does |
|---|---|
| `npm ci` | Gets the packages named in the lock file. Once, and after the lock file changes |
| `npm test` | The Rust tests of the bridge and of the sample folder, and the tests of the preview, of the excerpt, of the marks in it, of the styles of a page and of the names |
| `npm run check` | Checks the TypeScript and Svelte code |
| `npm run app:build` | Builds `target/release/desk-files-trial.exe`. No installer |
| `npm run trial` | The trial by script, on the built program. With a folder as an argument it keeps pictures of the window there. A second argument names the parts to run, for example `send,marks,preview`; `shown`, `page` and `breakout` are those for a picture, a page and a page made to break out; `look` is the one for the colours, `forms` for the buttons in every place and all three variants, `letters` for the forms of the letters, `room` for the tabs and the smallest window, `menu` for the menu of the tree, `outside` for a file or a folder opened outside the window, `give` for a file that is given to a session, `bin` for deleting; `compare` for what a session changed and `propose` for what it proposes; `first` measures the first show of 1,000 files and the switch between two open ones; `deleting` measures a delete with 10,000 files; `comparing` a comparison of 5 MB and the window at rest; `large` measures the opening of a text of 5 MB; `offering` measures "Изпрати откъса" with 250 KB and `showing` a picture of 5 MB and a page of 1 MB |

The trial window keeps its data in `%LOCALAPPDATA%\Project Desk Files Trial`. For another place set `DESK_FILES_TRIAL_DATA_DIR` for that one start. With `DESK_FILES_TRIAL_LINKS` set to a file, a link, a file for its program and a folder for the Explorer are written there and nothing opens. With `DESK_FILES_TRIAL_BIN` set to a folder, what is deleted goes there. **Started by hand, with neither set, the trial window uses the real Recycle Bin.** With another data folder and no `DESK_FILES_TRIAL_BIN` it deletes nothing and says that there is no bin.

Each run writes the name of the temporary folder that it makes, and that it removed it, in `target/trial-folders.txt`.

The trial window has a switch for the look ("Modern" or "2026") and the theme (as Windows is, light, dark). The choice is set before the first paint and kept for the next start of this trial window only. The switch is no part of the panel: it lies in `../terminal/trial/src/look.ts` and serves the trial windows of files, terminal and Codex.

Beside it stands "Бутони": the three variants of the forms in `../../theme/controls.css`, until the user names one. It sets `data-forms` on the page and nothing else, is not kept, and starts at "2: само думи". It lies in `trial/forms.ts` and serves the trial windows of the table, of the tasks and of the overview too. When the variant is chosen, it goes.

## Take it into the real window

Paths are written as seen from `project-desk/app/`.

1. **`src-tauri/Cargo.toml`**, under `[dependencies]`:

   ```toml
   desk-files-bridge = { path = "../../panels/files/bridge" }
   ```

2. **`src-tauri/src/main.rs`**, on the builder:

   ```rust
   .plugin(desk_files_bridge::init())
   ```

   and a command that allows the folder of a project and answers with its number. The page never names a folder itself.

   ```rust
   use desk_files_bridge::FilesExt;

   let root: u32 = app.files().allow(&folder)?; // forget(root) when the project is closed
   ```

3. **`src-tauri/capabilities/main.json`**, in `permissions`: `"desk-files:default"`.

4. **`package.json`**, in `dependencies`: the seven `@codemirror/…` packages, `@lezer/highlight` and `markdown-it`; in `devDependencies`: `@types/markdown-it`. With the versions of the `package.json` here.

5. **`vite.config.ts`**: the components lie outside the program, so they must be told to use its packages and not a second copy of Svelte.

   ```ts
   resolve: { dedupe: ["svelte", "@tauri-apps/api", "@codemirror/state", "@codemirror/view", "@codemirror/commands", "@codemirror/language", "@codemirror/lang-markdown", "@codemirror/merge", "@codemirror/search", "@lezer/highlight", "markdown-it"] },
   ```

6. **`tsconfig.json`**, in `compilerOptions`, for the same reason:

   ```json
   "paths": { "*": ["./node_modules/*", "./node_modules/@types/*"] }
   ```

7. **The page:**

   ```svelte
   <script lang="ts">
     import { Editor, FileTree, ProjectFiles } from "../../panels/files/src"; // from src/; one more ../ from src/lib/
     const files = new ProjectFiles(root); // one for each open project; keep it while its tab is open
   </script>
   <FileTree {files} />
   <Editor {files} />
   ```

   Both fill the place they are put in. They use the names of the [shared colours](../../theme/README.md). A name that the window does not have falls back to the colour from before the shared ones, so a window with only the 14 older names looks as it did; the buttons alone need the newer names. The colours of Markdown are chosen when a text is opened: the new ones if `--md-heading` exists by then, so load the file with the colours before the page is mounted.

   The forms of the buttons come with the panel: `src/index.ts` loads `../../theme/controls.css`. A window that loads the same file itself gets one copy of it. The variant is an attribute of the page, `data-forms`; with none the buttons are "plain".

8. **For the pictures: `src-tauri/tauri.conf.json`**, in `csp`, after `style-src …;`:

   ```text
   img-src 'self' blob:;
   ```

   Without it every picture says "Картината не се чете." and the rest works, a page included. A page needs `'unsafe-inline'` in `style-src`, which the editor needs too, and nothing for its frame: no `frame-src`.

9. **For "Изпрати откъса":** two more properties of the editor. Without `send` there is no button and the key does nothing.

   ```svelte
   <Editor {files} {recipients} {send} />
   ```

**Send an excerpt.** The window gives the list and takes the text:

```ts
import type { Recipient } from "../../panels/files/src";

// The sessions that can take a text now. The first is offered, or the one that got the last.
const recipients: Recipient[] = $derived([{ id: "session-7", name: "Статия", program: "Claude Code", account: "личен" }]);

async function send(to: Recipient, text: string) {
  // Took it: return. Did not: throw; the words of the error are shown to the reader.
  const answer = await pasteInto(placeOf(to), text); // from the terminal panel
  if (answer === "notRunning") throw new Error("Сесията не работи. Пусни я и опитай пак.");
  if (answer === "notUnderstood") throw new Error("Програмата в тази сесия не приема поставен текст.");
}
```

`send` gets two things more: `from`, for a proposal (below), and `waits`. Asked when the session has the text, `waits()` says whether the window of the excerpt is still open. Only then bring the session to the front: who has gone on elsewhere would write into it.

`text` is exactly what stood in the window when "Изпрати" was pressed. The list may change while the window is open: a session that is gone is no longer chosen, and another is not chosen in its place.

**What the client may read as its own.** Before it is sent, the window frames each place that Claude Code or Codex may take for a command, a skill or a file, names it above the text with its line, draws the signs that hide, and the button says how many there are. Nothing is removed. A text with something to frame is shown first and changed after "Промени текста"; one with nothing to frame opens in the field, as before.

- **What the window must give:** `program` of each recipient, exactly `"Claude Code"` or `"Codex"`. A window that already gives these two gets the marks with its next build and changes nothing. When it is not known who gets the text, give `""`: what either would read is marked, and that is said. With any other name the same is marked, each place with "Не е сигурно", and there is no line about the program.
- **The lines above the part count.** The text begins with `Файл: …`, so a `/` or `!` at the start of the marked part is not at the start of what the client gets, and is marked as a line further down. When the reader deletes those lines in the field, the mark changes at once. The lines in the list are those of the text that goes, not of the file.
- **A session is a recipient, a plain terminal is not.** Do not offer one here: in it every line is a command, and the window does not say so.
- The list names the first 100 different places; in the text all are framed and all are counted.

The intended way, for the task that takes the panel in: `send` puts the text into the terminal of the session **as pasted text and without Enter**, so that the user reads it there and sends it himself. In a conversation that the window draws it goes in the line for writing, and waits there too. The words of the panel say so before and after the press (`EXCERPT_WAITS`, `excerptPut` in `src/giving.ts`), so a `send` that sends at once would make them untrue. Three things to watch:

- Only when the program in that terminal knows what a paste is (`bracketedPasteMode` in xterm.js). Otherwise every line break in the text is an Enter. Then refuse, with words.
- The terminal panel has the call: `pasteInto(place, text)`, where `place` is the one given to its `TerminalPanel`.
- The panel leaves the control characters of the file out of the excerpt, all but the tab and the new line: `ESC [201~` in a file would end the paste. What is typed or pasted into the window afterwards is not filtered, so the call of the terminal panel filters once more.

**Give a file to a session.** "Дай на сесия…" in the menu of the tree, on a file and never on a folder or a link. A card names the file, offers the sessions and says what will happen; only "Дай" calls the window. This panel calls no other one and sends nothing. The window gives the tree two more properties. Without them, or with an empty list, the menu is as before.

```svelte
<script lang="ts">
  import { FileTree, forTerminal, type Session, type TreeFile } from "../../panels/files/src";
  import { addPicture, nameFile } from "../../panels/codex/src";
  import { pasteInto } from "../../panels/terminal/src";

  // Only sessions that work in the folder of this tree and run now. `kind` says how each is given to.
  const sessions: Session[] = $derived([
    { id: "session-7", name: "Статия", program: "Claude Code", account: "личен", kind: "terminal" },
    { id: "session-8", name: "Проверка", program: "Codex", account: "служебен", kind: "conversation" },
  ]);

  // Took it: return. Did not: throw; the words of the error are shown to the reader.
  async function give(to: Session, file: TreeFile) {
    const answer =
      to.kind === "terminal"
        ? await pasteInto(placeOf(to), forTerminal(to.program, file, folder)) // folder: "C:\\Проекти\\Сайт"
        : await (file.picture ? addPicture : nameFile)(placeOf(to), file.path);
    if (answer === "notRunning") throw new Error("Сесията не работи. Пусни я и опитай пак.");
    if (answer === "notUnderstood") throw new Error("Програмата в тази сесия не приема поставен текст.");
  }
</script>
<FileTree {files} {sessions} {give} />
```

- **What the window gives:** the list, with the `kind` of each. `"conversation"` is a conversation with Codex that the window draws; `"terminal"` is Claude Code or Codex in a terminal. `program` is exactly `"Claude Code"` or `"Codex"`. A plain terminal is no recipient: in it the path would stand on a line of commands.
- **What the window gets:** `give(to, file, waits)`, once for a press; `waits` is as for an excerpt. `file.path` is in the folder of the project, with `/`; `file.picture` is true for `.png`, `.jpg`, `.jpeg`, `.gif` and `.webp`. SVG, BMP, ICO and AVIF go as files.
- **The two calls of the [Codex panel](../codex/README.md)** put a file into the line as `@` does, and a picture above it. They check the path once more, on the Rust side, and their refusal is an `Error` with words for the reader.
- **Never offered:** `.env` and its kin, by [the one list](../../crates/desk-keys-in-files/README.md), but `.env.example` is; what lies in `.git`; a name with a hidden sign. The tree does not know what Git ignores, and the card does not say it.
- The one who got the last file or excerpt is offered first (`files.recipient`). The file on the disk is what the session reads: when it is open here with text that is not saved, the card says so.
- One file at a time: the tree can mark only one.

`forTerminal(program, file, folder)` writes what is pasted. `pasteInto` presses no Enter. What stands here about the two programs was read in the program file of Claude Code 2.1.280 and in the source of Codex 0.180.0 (tag `rust-v0.180.0`), on 2026-12-28; **neither was started, and none of it was tried.**

| | Claude Code | Codex in a terminal |
|---|---|---|
| A picture | `"C:\Проекти\Моят сайт\Изгрев.png"`: its whole path. A pasted text that is only the path of a picture is taken as the picture, and only when the path is whole | The same. Codex takes a whole path and one in the folder it was started in |
| Another file | `@"Моята статия.md"`, `@README.md`: its path in the project after `@`. Its content goes with the message, up to 256 KB; of a larger one only the name goes | `"Моята статия.md"`, `README.md`: words, and the model opens the file itself |

- Quotes stand around every path but a plain one. Claude Code ends a name without quotes at the last Latin letter or digit, so one that ends in Cyrillic needs them too.
- Claude Code reads what follows `#` in a name as numbers of lines, also in quotes. Such a file goes without `@`, by its path in quotes.
- **A limit:** Claude Code sees `@` only at the start of the line or after a space, and nothing here knows what already stands in the terminal. When the last typed word has no space after it, the file is only words.

**Drafts.** Text that is not saved outlives the end of the window, also a sudden one. Without the lines below there are no drafts and nothing else changes. On the Rust side, after `allow`:

```rust
// A folder of its own for each project, the same at every start, in the data of the program.
// One that lies inside an allowed project is refused.
app.files().keep_drafts(root, &folder_for_its_drafts)?;
```

When a project is removed from the program, and not when its tab is only closed:

```rust
desk_files_bridge::remove_drafts(&folder_for_its_drafts)?;
```

On the web side, once, after the window has opened the files of the last time:

```ts
void files.docs.keepDrafts(); // opens the tabs that have drafts, marked as not saved
```

and before the window closes, and before `forget(root)`:

```ts
const lost = await files.docs.keepNow(); // the tabs that are neither saved nor in a draft
```

A draft is written 1 second after the last change of a text, at least every 10 seconds while the typing does not stop, and at once when the window loses the focus or the editor leaves the page. It goes when the text is saved, when it is the same as the file again, and when the tab is closed without saving. One draft for a tab; it is no history and no safety copy.

- Limits, for one project: 5 MB for a text, 100 drafts, 50 MB together (`DRAFT_LIMITS`). Over them the tab says so, and an earlier draft of it stays.
- `.env` and its kin, by [the one list](../../crates/desk-keys-in-files/README.md), get no draft, and the tab says so: the text would lie a second time on the disk. `.env.example` gets one.
- The file changed meanwhile: the tab shows the text of the draft and the usual offer to compare. The file is gone: the text is there, with "Създай файла отново".
- A damaged draft is told once and renamed to `….damaged`; the others open.
- When the drafts of the last time, or one of them, cannot be read, that is said, and a new text does not go over an earlier draft that nobody saw: its tab says so, and `keepNow()` counts it as in no draft. The earlier one comes back at the next start that can read it.
- Drafts are plain text, readable for whoever can read the data folder.

A window that keeps its tabs itself and does not use `docs` has the same calls from `index.ts`: `writeDraft(root, draft)`, `readDraft(root, path)`, `listDrafts(root)` and `removeDraft(root, path)`. Do not use them beside `keepDrafts()` for the same project.

**Ctrl+P without the editor.** `QuickOpen` is given out too: `<QuickOpen {files} close={() => …} />`.

**Keep `ProjectFiles` outside the component of the tab.** The unsaved texts are in it. The two components can come and go with the tab in front.

**Ask before closing.** `files.docs.unsaved` lists the tabs with unsaved text and `files.docs.saveAll()` saves them. With drafts the text stays for the next start also when the answer is "without saving"; the question is then about the file. `trial/App.svelte` shows how the window asks when it is closed; that needs `core:event:allow-listen`, `core:event:allow-unlisten` and `core:window:allow-destroy`. Call `.browser_accelerator_keys(false)` when the window is made: F5 would otherwise load the page again and lose unsaved text.

**Changes on disk** need nothing more. A component watches while it is on the page: `FileTree` the open folders, `Editor` the files of the tabs. It stops when it leaves the page, and what changed meanwhile is noticed when it comes back. So only the project in front is watched. `forget(root)` ends everything for a project that is closed. The Rust side looks every half second (`LOOK_EVERY`) and holds nothing open; [desk-files](../../crates/desk-files/README.md) says why.

**Links** of the preview need nothing more either: the plugin opens http and https addresses in the browser of the system and refuses all others. For a test that opens nothing use `desk_files_bridge::init_with(…)` in place of `init()`, as `trial/src-tauri/src/main.rs` does. It gets an `Outside`: an address, a page, a file for its program, a file or a folder to show, or a folder to open. **Every one of them must be replaced in a trial,** or it opens programs of the user; `by_windows` is the one that does it. That file also shows `.on_navigation(…)`, which keeps the window on its own page. The preview gives no link an address that the window could follow, so this is a second lock; the real window should have it too.

**Pictures** of the preview come as bytes through the call `picture`, inside the allowed folder: PNG, JPEG, GIF, WebP, BMP, ICO and AVIF by how the file begins, up to 20 MB (`PICTURE_LIMIT`) and 60 million points. SVG is refused there, because it can carry a script. A picture is read when it comes near the part on the screen and kept until the preview shows another file or is closed; one that changed on disk meanwhile is shown anew after that.

**A picture opened by itself, and an HTML file as a page.** A window that already has the editor with its pictures gets both with its next build and changes nothing: `desk-files:default` holds the two new calls, `about` and `open_page`, and the opener given to `init_with` also gets the whole path of a page (`Outside::Page`).

- A file with the name of a picture is asked about first (`about`). If it is one, its tab shows it, `doc.as` is `"view"` and `doc.picture` is true; there is no text and nothing to save. If it is none, it opens as any other file and that is said.
- `.html` and `.htm` open as text, and so does `.svg`. "Преглед" or `Ctrl+Shift+V` shows the page or the drawing in place of the text (`docs.drawn`). It is one choice for all such tabs, and is not kept for the next start: a page that brings the window to a stop would do it again.
- **"Отвори в браузъра"** gives the file to the same opener as a link, on a press only. The Rust side takes only a file inside the folder whose real name ends in `.html` or `.htm`. What Windows has for `.html` opens it; that is normally the browser.
- **Nothing in a page runs or asks the network.** Three locks, in `src/page.ts`: what runs, asks or leads away is taken out before the page is put in the frame; the frame has `sandbox="allow-same-origin"`; and it begins with rules of its own, on top of those of the window. What the page names inside the project, pictures and `.css` files, is read by the program and put in.
- **Never add `allow-scripts` to that frame.** Tauri puts its calls in every frame, so with `allow-same-origin` a script of the page would have the commands of the program. The part `breakout` of the trial shows it: with the locks away the page makes files in the project.
- Keep `.on_navigation(…)` on the window, as above: it keeps the window on its own page.

**The buttons.** Each has a kind for `controls.css`: `data-control` is `main`, `quiet` or `sign`. How a button looks is said nowhere in the panel; it says only where the button stands. Nine actions are a sign alone, with the words in `aria-label` and `title`: a new file, a new folder, read again, search and the menu above the tree, the ends of the tabs, the cross of a tab, the preview. Every other button keeps its words, above all one that deletes, sends or stops, and each of a question. The arrows between two compared texts and the cross of the search in a text are drawn by packages; the panel gives them the same forms (`Compare.svelte`, and `dress` in `src/look.ts`). `scripts/forms.mjs` finds a button without a kind, a sign without its name or on a button that must keep its words, and a rule of the panel for the look of a button:

```powershell
node scripts/forms.mjs src
```

**The head of the editor** is two lines: the tabs, and under them the path of the file in front with "Изпрати откъса" and "Преглед". Tabs shrink to 96 points; when that is not enough the row is moved by its two buttons or the wheel, with no scroll bar, and the tab in front is brought into sight whenever it, the row or the window changes.

**Names.** The field for a new file holds an ending; a name typed whole keeps its own one (`oneEnding` in `src/names.ts`). A name that Windows refuses is said while it is typed, and the button waits. The Rust side checks once more and has the last word. A rename changes only the name: no name with `/` or `\` is taken, so nothing moves to another folder. `.git`, the folder of an open project and a folder that holds one are not renamed, as they are not deleted.

**The menu of the tree,** on the right button, on the key for a menu and on `Shift+F10`: "Нов файл", "Нова папка", "Преименувай", "Изтрий", for the place that was pressed; above them what opens outside the window (below), and on a file, when there is a session to give it to, "Дай на сесия…" stands above them; `F2` renames and `Delete` deletes without it. In a tree of 240 points or less, as in the window at 720 by 520, the four signs stay above it, "Нов файл", "Нова папка", "Прочети отново" and "Търси във файловете", with the sign of "Още" among them; "Преименувай", which is a word, and the rest are in the menu of "Още", which has all but "Нов файл". What gives way is named in one rule, at `@container` in `src/FileTree.svelte`.

**Opened outside the window.** First in the menu of the tree: on a file "Отвори с програмата по подразбиране" and "Покажи в папката", on a folder and on the empty place "Отвори папката"; on all of them "Копирай пътя". A file that the editor shows only for viewing, or not at all, has the same two as buttons above its text. A window that replaces the opener gets five new calls with its next build, all in `desk-files:default`: `how_opens`, `open_file`, `show_in_folder`, `open_folder` and `whole_path`.

- **What would run is not opened.** Asked are, in this order of trust: Windows (`AssocIsDangerous`), a list of our own (`RUNS` in `bridge/src/outside.rs`) for what it leaves out, and the line that Windows has for the kind, when it starts the file itself or a program that runs what it is given. The choice is then pale with its reason, and "Покажи в папката" stays. The menu asks when it opens and does not wait; the Rust side asks again at the press and has the last word.
- A file counts by its ending, also when Windows has only an editor for it: `.py` and `.ps1` are never opened from here. A file with no ending is not opened either: Windows would look for one with `.exe` after its name.
- **Only what lies in the project,** by its real path. A link counts by what it leads to, and one that leads out is refused. So is a name that ends with a space or a dot, which other programs read as another name, and a path over 259 signs.
- A file that is open here with text that is not saved is asked about first; nothing is saved without a press.
- "Копирай пътя" puts the whole path into the clipboard, without quotation marks and without `\\?\` in front. A link gives its own path, not that of what it leads to. The Rust side only tells the path; the page writes it with `navigator.clipboard`. **A trial that presses it must replace `navigator.clipboard.writeText` first:** the clipboard is shared with the desktop of the user.
- The Explorer is started by `desk_files::show_in_explorer` and `open_in_explorer`; the panel of the project file uses the first of them too.

**Deleting.** A window that already has the panel gets it with its next build and changes nothing: `desk-files:default` holds the two new calls, `what_goes` and `to_bin`, and `init()` and `init_with(…)` use the Recycle Bin of Windows. `Cargo.lock` of the window gets two lines, `windows` and `windows-core`, both in it already through Tauri.

- **A trial of the window by script must give a stand-in,** or a delete in it lands in the Recycle Bin of the user: `init_with_bin(open, bin)`, where `bin` has the trait `desk_files_bridge::Bin`. `trial/src-tauri/src/bin.rs` shows one that moves things into a folder.
- The question first, from `what_goes`: what goes, how many files, folders and links are in it, and which open files have text that is not saved. The press gives the same numbers back; if something changed meanwhile, nothing goes and it is asked again.
- Before anything is moved, each file is looked at: one that is held by another program or may not be changed keeps the whole folder, and is named. When Windows stops in the middle all the same, what is left is said.
- **Never for good.** Windows says before each deletion whether the thing goes to the bin; if it does not, `src/bin.rs` of the bridge ends the operation there. What Windows does not name in the bin afterwards is not called deleted: the page says to look, and the tabs stay open.
- Not offered: the folder of a project that is open (`allow`), a folder that holds one, and `.git`. A project that is in the program and not open is not known here.
- A link goes itself. `а.html` goes without its folder `а_files`, which the shell can take along on its own.
- Tabs of what went close, and one with text that is not saved stays, with "Създай файла отново". That, and a save, also make the folders again that went with the file.

**What another program changed in an open file.** A window that already has the panel gets it with its next build and changes nothing. When a file that is open with no unsaved text changes on the disk, the new text is in the editor, as before, and a line above it says when, with "Виж промяната".

- The comparison is with the text as the reader last had it: opened, saved, or kept in a comparison (`doc.before`). Several changes in a row are one. That text lives in memory only, until the tab closes; it shares with the text of now all that is the same in both.
- "Остави новото" keeps what is there. "Върни предишното" puts the earlier text into the editor as text that is not saved, and an arrow between the two texts does so for one place. Nothing of that reaches the editor before a press on a button below the head, and nothing the disk before a save.
- Esc and "Назад към текста" change nothing, and the line stays. "Скрий" on the line keeps the new text without a look.
- A file over 5 MB, or not in UTF-8, gets the line and no comparison. A picture shows itself anew, with no line.
- A change under text that is not saved is the conflict, as before.

**What a session proposes.** One call, on the `ProjectFiles` of the project:

```ts
await files.propose({
  path: "Статии/водород.md",        // inside the project, with /
  by: "Статия за водорода (Claude Code)", // who proposes, for the head
  text: "Новият текст.",            // of the passage, or of the whole file when there is no `instead`
  instead: { line: 3, column: 0, text: "Старият текст." }, // the passage: its first line from 1, the signs before it, its exact text
});
```

- **Call it on a press of the reader and never by itself:** it brings the tab to the front and stands in the place of the text.
- `instead` need not be made by hand: `send` of the editor now gets it as a third argument, with the path, for each excerpt. `send(to, text, from)`: keep `from` by the session, and when its answer is taken give `const { path, ...instead } = from`. A `send` with two arguments goes on working.
- For a whole file give `original`, the text that the proposal was made from, when it is known. Without it the proposal is compared with the text of now, whatever it was made from.
- "Приеми" puts it into the editor as text that is not saved, also over unsaved text, which Ctrl+Z brings back. An arrow leaves one place as it was. Nothing is written, run or opened as a link.
- When the passage is not exactly where it was, that is said, both texts are shown, and there is nothing to accept. It is not looked for elsewhere.
- Hidden control characters are left out of a proposal, and their number is said, as in "Изпрати откъса".
- Several proposals for one file wait one after another. They live in memory and go with the tab.

From where the window could take one, each on a press: the last answer of a session of Codex; the marked text of a terminal, whose lines the terminal may have broken where the window ended. Neither is built here.

**Keys.** The first ones; which are in force is asked of [the keys](../keys/README.md), and a panel in a window that has none hears these. While the editor is on the page, `Ctrl+S`, `Ctrl+P`, with `send` also `Ctrl+Shift+E`, and, for Markdown, HTML and SVG, `Ctrl+Shift+V` belong to it, wherever the focus is, a page that is shown included; while the tree is, `Ctrl+Shift+F`. `Delete` counts only while the tree itself has the keyboard. While a comparison is shown `Ctrl+S` does nothing, since what is on the screen is not what a save would write, and Esc goes back to the text. A panel that has already taken the key keeps it: a terminal that pastes with `Ctrl+Shift+V` must call `preventDefault()`.
