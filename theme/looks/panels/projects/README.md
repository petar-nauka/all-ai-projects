# What a look gives the list of projects

One file for each of the seven looks; `Modern` and `2026` have none. How such files come into force, and what they may hold: [FORMS.md](../../FORMS.md), "The panels". The panel is `project-desk/panels/projects`, and behind every name stands there what it draws without one. What stands above the list, the cards of „Чакат те“ and the two numbers of a project, is the overview panel's: [its names](../overview/README.md).

| Name | What it is |
|---|---|
| `--f-projects-ground` | The ground under the whole list. `none` where the window has one of its own that must be seen |
| `--f-projects-letters`, `--f-projects-line` | The size of the letters and the height of a line |
| `--f-projects-curve` | The curve of all corners here, `corner-shape` |
| `--f-projects-scroll` | The two colours of the bar for scrolling, `scrollbar-color`: what is dragged, and what lies under it. What is dragged is read at 3 against the ground of the list |
| `--f-projects-side` | The space left and right of the rows, for rows with corners. A length |

**The field at the top**

| Name | What it is |
|---|---|
| `--f-projects-head`, `--f-projects-head-line` | The space around the field with its button „+“, and the line under them |
| `--f-projects-field`, `--f-projects-field-pad` | The height of the field, and the space inside it |
| `--f-projects-field-corner`, `--f-projects-field-ground` | Its corners and its ground |
| `--f-projects-field-line`, `--f-projects-field-under` | Its line, and the colour of that line at the bottom |
| `--f-projects-glass`, `--f-projects-glass-space` | Whether the sign for searching stands in it (`flex`), and how far from its left end |

**The name of a part: „Любими“, „Последни“, a group of its own**

| Name | What it is |
|---|---|
| `--f-projects-title` | The space around it |
| `--f-projects-title-ink`, `--f-projects-title-family`, `--f-projects-title-letters` | Its colour, its font and its size |
| `--f-projects-title-case`, `--f-projects-title-space` | Capitals, and the space between the letters |
| `--f-projects-title-many` | Whether it says how many stand in it (`block`) |
| `--f-projects-title-many-before`, `--f-projects-title-many-place`, `--f-projects-title-gap` | What stands before that number, in quotation marks: `"· "`; its left margin (`auto` puts it at the right end), and the gap before it |
| `--f-projects-group-space`, `--f-projects-group-pad`, `--f-projects-group-ink`, `--f-projects-group-numbers` | A group that can be folded: the space above it, inside it, its colour, and the space right of its numbers |

**The row of a project**

| Name | What it is |
|---|---|
| `--f-projects-row`, `--f-projects-row-pad`, `--f-projects-row-gap`, `--f-projects-row-space` | Its height, the space inside, the gap between its things, and the space between two rows |
| `--f-projects-row-inner` | How much further in stands a project of a group |
| `--f-projects-narrow-inner`, `--f-projects-narrow-gap` | The same two, the place of a project of a group and the gap, in a list under 230 points; without them it keeps those of the wide list |
| `--f-projects-row-corner`, `--f-projects-row-letters` | Its corners, and the size of its letters |
| `--f-projects-chip` | Whether the first letter of the project stands before its name on its own colour (`grid`). The colour and the letter come from the window |
| `--f-projects-chip-size`, `--f-projects-chip-corner`, `--f-projects-chip-letters` | The side, the corners and the letters of that chip |
| `--f-projects-sessions` | Whether the row says how many sessions the project has (`block`). In a list narrower than 185 points, measured inside, it does not: the name needs the room. At the usual width of the left panel it does |
| `--f-projects-count-width`, `--f-projects-count-side`, `--f-projects-count-letters`, `--f-projects-count-family`, `--f-projects-count-digits` | That number: its least width, where it stands in it, its size, its font (also of the number beside the name of a part), and `tabular-nums` |
| `--f-projects-bar` | Whether the project in front has a bar at its left (`block`) or only its ground (`none`) |
| `--f-projects-bar-place`, `--f-projects-bar-width`, `--f-projects-bar-corner`, `--f-projects-bar-ink` | Where that bar stands in the row (`inset`), how wide it is, its corners and its colour |

**To change a look,** edit its file, then `node app/scripts/panel-forms.mjs projects`; pictures of every state of the list come from `node scripts/looks.mjs <folder> <look>` in `panels/projects`, with no new build.
