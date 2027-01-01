# What a look gives the page „Маса“

One file for each of the seven looks; `Modern` and `2026` have none. How such files come into force, and what they may hold: [FORMS.md](../../FORMS.md), "The panels". The panel is `project-desk/panels/table`, and behind every name stands there what it draws without one. Everything else on the page is drawn with the colours alone.

| Name | What it is |
|---|---|
| `--f-table-note` | The corners of what has a frame on the page: a notice, a seat, the frame around the sessions of a new table |
| `--f-table-field` | The corners of the fields, and of the text of a turn before it goes |
| `--f-table-box`, `--f-table-shadow` | The corners and the shadow of the questions over the page |
| `--f-table-curve` | The curve of all these corners, `corner-shape` |
| `--f-table-scroll` | The two colours of the bar for scrolling, `scrollbar-color` |
| `--f-table-title-family`, `--f-table-title-weight` | The font and the weight of the title of a table and of a question |
| `--f-table-part-family`, `--f-table-part-weight` | The same for the heading of each part of a table |
| `--f-table-yours-pad`, `--f-table-yours-line`, `--f-table-yours-corner`, `--f-table-yours-ground` | Your own lines on a table: the space inside, the line at their left, the corners and the ground. As your words in a conversation, `--f-talk-yours-…` |
| `--f-table-code-ground`, `--f-table-code-corner` | A block of code: its ground and its corners |
| `--f-table-word-ground`, `--f-table-word-pad`, `--f-table-word-corner` | Code within a line: its ground, the space inside and the corners |

**To change a look,** edit its file, then `node app/scripts/panel-forms.mjs table`. The trial of the panel (`npm run trial` in `panels/table`) reads these files from the disk, so it shows them with no new build.
