# The look of Project Desk: one set of named colours, light and dark

Status on 2026-12-27: built and shown on a trial page; not yet taken into the program. The user has not looked at it yet. Nothing in `app/`, `panels/` or `crates/` uses this folder so far.

The colours are close to the default themes of VS Code. Each value was read from the public repository of VS Code on 2026-12-27; where each comes from is in the report of the task.

## What is here

| File | Holds |
|---|---|
| `colours-modern.css` | The named colours, close to "Light Modern" and "Dark Modern" of VS Code |
| `colours-2026.css` | The same names, close to "Light 2026" and "Dark 2026", the themes that VS Code 1.151.1 starts with |
| `letters.css` | One rule for the forms of the Cyrillic letters, the same for both looks |
| `controls.css` | The forms of the controls, said once: a main button, a quiet one, a sign alone, in every state. See "The controls" |
| `theme.js`, `theme.d.ts` | The three ways to choose: as Windows is set, always light, always dark |
| `terminal.js`, `terminal.d.ts` | The colours of the terminal in the form that xterm.js takes |
| `trial.html` | The trial page: a made-up window in both themes. Opens from the disk, with no network |
| `signs/` | The signs of the programs and of the row of tabs, the component that shows them, and their own trial page |
| `LICENCE-VSCODE.txt` | The licence of VS Code (MIT) and which values here are its |

**Two looks, one to keep.** The two CSS files hold the same 106 names with different values. They are two candidates: the user chooses one on the trial page. The program loads only one of them, and the other is then removed with its switch on the trial page. Nothing else in this folder depends on which one stays.

**One true copy.** A value is written only in these two CSS files. The window, the editor and the terminal take colours by name. The files were written by `tools/build.py` in the task folder, which reads the files of VS Code and is the record of how each value was found; after the task the CSS files are the copy that counts and may be edited by hand.

## The three ways to choose

One attribute on the `<html>` element, and no second copy of the colours:

| `data-theme` | The look |
|---|---|
| none | as Windows is set |
| `light` | always light |
| `dark` | always dark |

Every value is written as `light-dark(light, dark)`, which follows the `color-scheme` of the element that uses the name. So one box can stay dark in a light window with `color-scheme: dark` on itself; the trial page shows this for the terminal.

```js
import { chooseTheme, onThemeChange } from "./theme.js";
chooseTheme("dark");      // "system", "light" or "dark"
```

Where the choice is kept between two starts of the program is for the window to decide; nothing is kept here.

## The names

The 14 names that `app/src/app.css` had on 2026-12-27 are kept: `--page --card --line --text --soft --accent --on-accent --bar --on-bar --on-bar-soft --bar-mark --chosen --good --bad`. A name that starts with `--on-` is the text for the ground of the same name.

| Part | Names |
|---|---|
| Marks | `--good`, `--bad`, `--wait` |
| The bar of the tabs | `--bar`, `--on-bar`, `--on-bar-soft`, `--bar-mark`, `--tab`, `--tab-front`, `--tab-hover`, `--tab-line`, `--bar-line` |
| The side: tree and list of sessions | `--side`, `--on-side`, `--side-line` |
| Rows | `--hover`, `--chosen`, `--on-chosen`, `--chosen-focus`, `--on-chosen-focus` |
| The bar at the bottom | `--status`, `--on-status`, `--status-line`, `--status-hover`, `--on-status-hover` |
| Focus and shadow | `--focus`, `--shadow` |
| Buttons | `--button`, `--on-button`, `--button-hover`, `--button-line`; the quiet ones: `--button-quiet`, `--on-button-quiet`, `--button-quiet-line`, `--button-quiet-hover` |
| Fields | `--field`, `--on-field`, `--field-line`, `--field-hint` |
| What floats: a question, the quick choice | `--float`, `--float-line` |
| A count beside a name | `--badge`, `--on-badge` |
| The editor | `--editor`, `--on-editor`, `--editor-number`, `--editor-number-here`, `--editor-caret`, `--editor-marked`, `--editor-marked-idle`, `--editor-marked-same`, `--editor-line-here`, `--editor-found`, `--editor-found-other` |
| Code in the editor | `--code-comment -keyword -control -string -number -constant -function -type -variable -property -tag -attribute -regexp -escape -operator -invalid` |
| Markdown in the editor | `--md-heading -strong -emphasis -code -link -mark -quote` |
| The terminal | `--term-page`, `--term-text`, `--term-cursor`, `--term-on-cursor`, `--term-marked`, `--term-marked-idle`, and the 16 colours `--term-black` to `--term-white` and `--term-bright-black` to `--term-bright-white` |

Three rules that the values were checked against:

- On a row with `--chosen-focus` every text takes `--on-chosen-focus`. The marks and the soft text were not checked on that ground.
- A filled button takes `--button` and `--on-button`. `--accent` is for links and for a word that stands out, with `--on-accent` kept only so that today's buttons stay readable until they are moved.
- `--editor-line-here`, `--editor-marked…` and `--editor-found…` are see-through and lie over `--editor`. CodeMirror draws the line with the caret over the marking, so that one must stay see-through.

## The terminal

xterm.js draws by itself and wants values, not names. `terminal.js` reads the names as they are at one element:

```js
import { terminalTheme, TERMINAL_CONTRAST } from "./terminal.js";
const terminal = new Terminal({ theme: terminalTheme(holder), minimumContrastRatio: TERMINAL_CONTRAST });
onThemeChange(() => { terminal.options.theme = terminalTheme(holder); });
```

Some of the 16 colours are faint on their ground, most of all in the light look: they are VS Code's own. `minimumContrastRatio: 4.5` asks xterm.js to darken or lighten a letter until it reads, which is what the terminal of VS Code does. Two things are ours: `--term-bright-white` in the light look is as strong as the letters, where VS Code has the pale `#A5A5A5`, because programs use it for what is to stand out; and the pale text ("dim") has the same least contrast, which the panel of the terminal sees to.

## The editor

The colours of the editor are names like the rest; CodeMirror takes `var(--name)`. The lines that replace the colours in `panels/files/src/look.ts` are written out in look-proposed.ts in the task folder.

## The letters

The page is marked as Bulgarian (`<html lang="bg">`), and then Cascadia Mono changes the forms of its Cyrillic letters: "думи" looks like "gyмu", "C:\проект" like "C:\npoekm". Segoe UI and Consolas do not do this. The feature of the font is `locl`; measured on 2026-12-27 in WebView2 159, the pictures are in `work/2026-12-27-review-files-terminal/`. `letters.css` turns it off for every element of the page, so that a command and a path are written with the same letters as a button. The language of the page stays Bulgarian.

What each part does to take it:

- **The window** loads the file once, beside its colours: `import "../../theme/letters.css";` in `app/src/main.ts`. That is all: it reaches the editor, the terminal, the preview, the conversation with Codex and what a later panel brings.
- **A panel**, the Codex panel too, does nothing in its own code. Its trial window has the rule already through `panels/terminal/trial/src/look.ts`. A panel only must not set `font-feature-settings` with `!important` itself. What is drawn on a `<canvas>` or inside a frame of its own is not reached; no panel has such text today.
- **The check** for a trial by script: `letters(what, selector)` of `panels/terminal/scripts/colours.mjs`.

To have the Bulgarian forms everywhere, write `normal` in place of `"locl" 0` in `letters.css`. That is the one value.

## The controls

`controls.css` says once how a button looks: its height, its inner space, its letters, its line, its ground, and what it shows under the mouse, pressed, chosen, switched off and with the keyboard on it. It writes no colour: every colour in it is a name from the table above, so it follows the look and the theme by itself.

Status on 2026-12-28: built, shown on `trial.html` and on the pictures of its task. No panel and no file of the window uses it yet, and the user has not named the variant. It was measured in Edge 159, not in the window of the program.

**The variant is one attribute** on the `<html>` element. Three are in the file until the user names one:

| `data-forms` | The variant |
|---|---|
| none, or `plain` | "леки", the recommended one: a quiet button is words alone |
| `lined` | "малко по-леки": a quiet button keeps a thin line |
| `compact` | "като във VS Code": as `plain`, with letters of 12 in place of 13 and less space |

In all three a button is 24 high and a sign alone is 24 by 24. His choice costs one line: `document.documentElement.dataset.forms = "lined";` beside the choice of the look, or nothing for `plain`. After it the block of the chosen variant in `controls.css` becomes the `:root` block, the two others are deleted with the switch "Бутони" of the trial page, and that line goes. No panel changes with the choice.

**The window** loads the file once: `import "../../theme/controls.css";` in `app/src/main.ts`, beside `letters.css`. The trial window of a panel loads it where it loads its colours.

**A panel** gets the forms in one of two ways, by how the window reaches it. **By path** (`../../../panels/files/src`; now files, tasks, table, projects): its `src/index.ts` loads `../../../theme/controls.css` and its components take `../../../theme/signs/Sign.svelte`; the window has the file once all the same. **Through a link in `node_modules`** (`desk-…-panel` in `app/package.json`; now codex, overview, terminal): nothing in its `src/` may load a file from outside the folder of the panel, neither `controls.css` nor a sign, because the window keeps to the link (`preserveSymlinks`), the path then leads into `app/`, and the build of the window stops. Such a panel only writes the attributes; the real window loads the file in `main.ts`, and its trial window in its own `trial/src/main.ts`. A sign comes to it from the window, as a snippet, or the window begins to reach the panel by path. A panel behind a link has the test `outside.test.mjs` of the overview panel, which finds such a path in milliseconds.

**A button** says what it is with attributes, and has no class for its look:

| On the `<button>` | Means |
|---|---|
| `data-control="main"` | The one main button of a place: filled with `--button` |
| `data-control="quiet"` | Every other button with words: no ground until the mouse is over it |
| `data-control="sign"` | A sign alone. It must carry `aria-label` and `title`; one that lacks either is drawn with a dashed line in `--bad` |
| `data-tone="danger"` | With `quiet` or `main`: an action that cannot be taken back. Its words are in `--bad`. It keeps its words: never with `sign` |
| `aria-pressed="true"` | It stays on. Drawn as chosen: the ground `--chosen` and a line under it |
| `aria-haspopup` with `aria-expanded="true"` | The menu that it opened is open. Drawn as chosen |
| `disabled`, or `aria-disabled="true"` | Switched off |
| `data-show="mouse"`, `"pressed"`, `"keyboard"` | For a trial page and a picture only: draws that state where there is no mouse |

```svelte
<div class="row">
  <button data-control="quiet" aria-haspopup="menu" aria-expanded={open}>gpt-5.2 ▾</button>
  <button data-control="sign" aria-label="Още" title="Още: картина, умение, съкращаване"><Sign name="menu" /></button>
  <button data-control="main" disabled={!text}>Изпрати</button>
</div>

<style>
  .row { display: flex; align-items: center; gap: var(--control-space); }
</style>
```

**The names** that a place may use or set. The rest (`--control-letters`, `--control-pad`, `--control-radius`, `--control-gap`, `--control-sign`) are read by `controls.css` alone.

| Name | Holds | A panel |
|---|---|---|
| `--control-space` | The space between two controls side by side | uses it as the `gap` of the row that holds them |
| `--control-height` | The height of a button and the side of a sign alone: 24px | uses it for a row or a field that must be as high as its buttons |
| `--control-ink`, `--control-ink-over` | The colour of the quiet buttons and the signs of a place, at rest and under the mouse. Without them: `--text` for words, `--soft` for a sign alone, `--text` under the mouse | sets them on a place with another ground or with soft tools: the bar of the tabs sets `--on-bar-soft` and `--on-bar`; the tools of the tree set `--control-ink: var(--soft)` |
| `--control-ground` | The ground of a quiet button at rest. Without it: none | sets it on a place whose look draws one, as the cards of the conversation do in two of the looks; the words, `--control-ink` or `--text`, must be read on it |
| `--control-edge` | The line around a quiet button at rest: none, and a thin one in `lined` | sets it to `transparent` on a row of tools whose buttons had no line before, so that `lined` adds none there |

**What goes out of a panel's own styles,** for every button that takes a kind: `padding`, `height`, `min-height`, `border`, `border-radius`, `background`, `color`, `font-size`, `font-weight`, `line-height`, `opacity`, `cursor`, and its own rules for `:hover`, `:active`, `:focus-visible` and `:disabled`, with the classes that only chose a look (`.main`, `.bad`, `.danger`, `.small`, `.plain`). They must go, not only be left unused: a rule of a component such as `.row button` weighs more than the one attribute of `controls.css` and would win. What stays in the panel: where the button stands (`margin`, `flex`, a place in a grid), a fixed width where it has one, and the `gap` of its row, which becomes `var(--control-space)`. From `app/src/app.css` the two rules `button:hover:not(...)` and `button.main:hover` go when the last button of the window has a kind.

**Not too small to hit.** `min-width` and `min-height` hold every control at 24 by 24 or more, whatever the named sizes say. A sign alone is 24 by 24 with a sign of 16 in it.

**The contrast** of every kind in every state was measured on 2026-12-28 in Edge 159, for both looks, light and dark, on ten grounds (`--page --card --side --float --bar --tab --tab-front --status --editor --chosen`). The numbers are in contrast.txt. After a change of a colour or of `controls.css`:

```powershell
node work/2026-12-28-lighter-controls/checks/contrast.mjs
```

Three rules of the file come from those numbers and are to be kept:

- The keyboard is shown by a ring in `--focus` and, inside it, a line in the colour of the words. The ring alone falls to 2.61 to 1 on `--chosen` in the dark theme of Modern; the line keeps it seen.
- Words in the tone of danger get no ground under the mouse, only a line: on the ground of the mouse over a chosen row `--bad` was 4.38 to 1 in the dark theme of 2026.
- A quiet button or a sign that is switched off is `--text` at `opacity: 0.6`, the one value in the file that is not a name. Its lowest contrast is 3.2 to 1. A main button that is switched off takes `--soft` on `--button-quiet`.

## The signs

One SVG file for each sign, in `signs/`, on a square of 16 by 16, and one Svelte component that shows it. All are drawn in this project; none comes from a program, an extension, a font or the web.

| Name | Stands for |
|---|---|
| `claude-code`, `codex`, `terminal`, `opencode` | The programs of a session. The three that others make are letters in one frame: Cl, Cx, Oc |
| `new` | A new session whose program is not chosen yet |
| `lead` | The lead session of the project |
| `login` | A session that stands at the step of the login |
| `menu` | The menu of a tab |
| `closed` | The closed sessions |
| `left`, `right` | More tabs out of sight at this end of the row |
| `close` | Close a tab, a notice, a picture in a field |
| `add` | Add one more to a row: a project, for one. Not a session: that is `new` |
| `fold` | Fold a place away |
| `new-file`, `new-folder` | A new file, a new folder |
| `again` | Read again from the disk |
| `search` | Search |
| `preview` | Show how the text will look |
| `copy` | Copy to the clipboard |
| `projects`, `overview` | The two pages of the window at the left end of its row: the list of all projects, „Общ преглед“. Shown at 22 |
| `down` | Beside the name of an open group in that row; a folded one has `right` |

The last nine are drawn for a button that is a sign alone, on 2026-12-28. No panel and no file of the window shows them yet, and the user has not seen them: their task, with a second candidate for `fold` and for `preview`. A button that deletes, sends, stops or may cost keeps its words.

From a file in `app/src/lib/`:

```svelte
<script lang="ts">
  import Sign from "../../../theme/signs/Sign.svelte"; // also: { type SignName }
</script>
<button aria-label="Нова сесия с Codex" title="Нова сесия с Codex"><Sign name="codex" size={20} /></button>
```

- **Size** is in pixels, 16 when it is not given. The signs were looked at in 14, 16 and 20. Take 16 for the program on a tab. At 14, on a screen at 100%, the turned corner of `new-file` closes.
- **Colour:** a sign takes the colour of the text around it. A `<button>` has a colour of its own, so give it `color: inherit` or a name of the look.
- **Name:** a sign is hidden from a screen reader. Whoever shows it gives `aria-label` and `title`.
- **A fifth program:** its file here, one import and one name in `Sign.svelte`, its line in `PROGRAMS` of `signs/trial.mjs`, its name in `ALL` of the check, then the check. A sign for a button goes the same way, with its line in `TOOLS`.
- **A program that others make has no sign like its own:** the signs of 2026-12-27 for Claude Code and Codex resembled the logos of their makers, and OpenCode has a logo too. Since 0.5.0 they are letters, which nobody takes for a logo. The rest of the first eleven are the set of that day.

After a change:

```powershell
node project-desk/theme/signs/trial.mjs
py -X utf8 work/2026-12-27-signs/checks/signs.py
```

The first writes `signs/trial.html` again, which opens from the disk like the page below. The second checks the files, the names of the component and that the page is current.

## The trial page

Double-click `trial.html`, or open it from PowerShell:

```powershell
Start-Process "C:\Users\you\project-desk\theme\trial.html"
```

The window on it is made up and nothing in it works. Its terminal and editor are drawn by hand; they are not xterm.js and CodeMirror.

## Not here

No fonts: they are those of Windows. No sign for the state of a session: the overview panel draws those. No theme of high contrast and no theme of a third party.
