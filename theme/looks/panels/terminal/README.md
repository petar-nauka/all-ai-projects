# What a look gives the terminal

One file for each of the seven looks; `Modern` and `2026` have none. How such files come into force, and what they may hold: [FORMS.md](../../FORMS.md), "The panels". The panel is `project-desk/panels/terminal`, and behind every name stands there what it draws without one.

The colours of the terminal are not here: they are the names `--term-…` in the file of colours.

| Name | What it is | Without it |
|---|---|---|
| `--f-terminal-letters` | The size of the letters, in points: `13px`, also `12.5px` | `14px` |
| `--f-terminal-row` | The height of a row, in points | as high as the letters |
| `--f-terminal-set` | How far the screen is set into its place, as a margin | `0` |
| `--f-terminal-pad` | The space inside, around the rows. At the right the bar for scrolling already takes 14 points, so what stands here is added to them | `6px 0 6px 8px` |
| `--f-terminal-corner` | The corners of a screen that is set in | `0` |
| `--f-terminal-line` | The line around it, as a `box-shadow` | `none` |
| `--f-terminal-bar-space` | The bar for scrolling is 14 points wide and is taken with the mouse in all of them; this much at each side is left empty, so it looks thinner. Its colour is that of the letters, see-through, and gets stronger under the mouse: xterm.js does that | `0` |
| `--f-terminal-bar-corner` | Its corners, counted from the whole 14 points: `7px` gives round ends | `0` |
| `--f-terminal-curve` | The curve of the corners of what stands over the rows, `corner-shape` | `round` |
| `--f-terminal-float-corner`, `--f-terminal-float-shadow` | What floats over the rows: a question, a message | `8px`, a shadow of 16 points |
| `--f-terminal-note-corner` | The line about the text from before, above the rows | `6px` |
| `--f-terminal-small-corner` | The words beside an address under the mouse, and an address in a question | `6px` |

**The first two are numbers for xterm.js, not styles.** It draws the rows itself. So they are read as they stand, in `px` and with no `var(…)` or `calc(…)` in them, by `panels/terminal/src/letters.ts`; anything else counts as not given. They change how many rows and columns there are, and the program in the terminal is told, as when the window is resized.

**No row higher than 1.56 times the letters.** The upright line of a frame, `│`, is 1.5625 times the size of the letters in Cascadia Mono (measured in the file of the font, 29 December 2026); in a higher row the frames of Claude Code break into dashes. 13 with 20 is 1.54, 12.5 with 18 is 1.44. The solid block `█` is 1.20 times the size, so in all seven looks two blocks one above the other do not touch.

**To change a look,** edit its file, then `node app/scripts/panel-forms.mjs terminal` and, in `panels/terminal`, `npm run trial:looks`.
