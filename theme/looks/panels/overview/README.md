# What a look gives the rows of sessions and the two numbers

One file for each of the seven looks; `Modern` and `2026` have none. How such files come into force, and what they may hold: [FORMS.md](../../FORMS.md), "The panels". The panel is `project-desk/panels/overview`, and behind every name stands there what it draws without one. Only three files of it read names: `SessionRows.svelte` and `WaitingSessions.svelte`, the part „Чакат те“ above the list of projects, and `ProjectNumbers.svelte`, the two numbers of a project. The rest of the panel, „Общ преглед“ among it, takes only the colours.

| Name | What it is |
|---|---|
| `--f-overview-ground`, `--f-overview-line`, `--f-overview-end` | The ground under the part, the line under it, and the space before that line |
| `--f-overview-letters`, `--f-overview-letters-line` | The size of the letters and the height of a line |
| `--f-overview-nobody` | The space around the words when nobody waits |
| `--f-overview-top` | How high the sessions that wait may stand before they are moved. The row „Работят“ is always in sight |
| `--f-overview-scroll` | The two colours of the bar for scrolling when more wait than there is room for, as `--f-projects-scroll` |
| `--f-overview-curve` | The curve of all corners here, `corner-shape` |

**The name of the part, „Чакат те“**

| Name | What it is |
|---|---|
| `--f-overview-head` | Whether it is seen (`flex`). A screen reader has it as the name of the part in every look |
| `--f-overview-head-pad`, `--f-overview-head-gap`, `--f-overview-head-ink`, `--f-overview-head-family`, `--f-overview-head-letters`, `--f-overview-head-case`, `--f-overview-head-space` | The space around it, the gap before the number, its colour, font, size, capitals, and the space between the letters |
| `--f-overview-many` | The ground of the number beside it: how many wait |
| `--f-overview-many-before`, `--f-overview-many-place`, `--f-overview-many-width`, `--f-overview-many-corner`, `--f-overview-many-ink`, `--f-overview-many-letters` | What stands before that number, in quotation marks: `"· "`; its left margin, its least width, its corners, its colour and its size |

**A session: a row or a card**

| Name | What it is |
|---|---|
| `--f-overview-list` | The space around the rows |
| `--f-overview-between`, `--f-overview-card-space` | The line between two rows, and the space between two cards |
| `--f-overview-card`, `--f-overview-card-over` | The ground of a card, and under the mouse |
| `--f-overview-card-line`, `--f-overview-card-corner`, `--f-overview-card-pad`, `--f-overview-card-gap` | Its line as a `box-shadow`, its corners, the space inside and between its things |
| `--f-overview-card-areas` | Where its things stand, a `grid-template`. The names: `mark`, `project`, `names`, `account`, `state` |
| `--f-overview-band` | The width of the band at its left. The colour: the four names `…-band` below |
| `--f-overview-chip`, `--f-overview-chip-size`, `--f-overview-chip-space`, `--f-overview-chip-corner`, `--f-overview-chip-letters` | The first letter of the project on its colour: whether it stands there (`grid`), its side, margin, corners and letters |
| `--f-overview-sign`, `--f-overview-sign-place`, `--f-overview-sign-size`, `--f-overview-sign-space`, `--f-overview-sign-corner`, `--f-overview-sign-ring`, `--f-overview-sign-letters` | The sign of how it stands on a ground of its own: whether it stands there (`grid`), where in `mark` (`place-self`), its side, margin, corners, the ring around it and its size |
| `--f-overview-project`, `--f-overview-project-weight`, `--f-overview-project-line` | The name of the project: size, weight, height of the line |
| `--f-overview-name`, `--f-overview-name-weight` | The name of the session |
| `--f-overview-word`, `--f-overview-word-ink`, `--f-overview-word-family`, `--f-overview-word-weight`, `--f-overview-word-case`, `--f-overview-word-space` | The word that says how it stands: „Въпрос“, „Готово“ |
| `--f-overview-sign-ground` | The ground of that sign where the session has none of the four states below. A look that puts the sign over the chip has to give it, or the sign lies on the colour of the project |
| `--f-overview-word-sign`, `--f-overview-word-before` | Whether the sign stands in front of that word too (`inline`), and what divides it from the account, as `content` |

**By how a session stands.** Four of each: `waits` for one that asks, `bad` for one that failed, `good` for one that is ready, `works` for one that works. One from an earlier start of the program has none of them, only the names above; for its sign there is `--f-overview-sign-ground`.

| Name | What it is |
|---|---|
| `--f-overview-waits-card`, `--f-overview-bad-card`, `--f-overview-good-card`, `--f-overview-works-card` | The ground of the card |
| `--f-overview-waits-band`, `--f-overview-bad-band`, `--f-overview-good-band`, `--f-overview-works-band` | The band at its left |
| `--f-overview-waits-sign`, `--f-overview-bad-sign`, `--f-overview-good-sign`, `--f-overview-works-sign` | The ground of the sign |
| `--f-overview-waits-sign-ink`, `--f-overview-bad-sign-ink`, `--f-overview-good-sign-ink`, `--f-overview-works-sign-ink` | The sign itself |

**The row „Работят“**

| Name | What it is |
|---|---|
| `--f-overview-works`, `--f-overview-works-pad`, `--f-overview-works-space`, `--f-overview-works-corner`, `--f-overview-works-ink` | Its height, the space inside and around it, its corners, and the colour of the sessions that work |

**The two numbers of a project,** „▶ 1“ and „? 1“

| Name | What it is |
|---|---|
| `--f-overview-lamp-gap`, `--f-overview-lamp-align` | The gap between them, and how they stand in the row |
| `--f-overview-lamp-family`, `--f-overview-lamp-letters`, `--f-overview-lamp-line`, `--f-overview-lamp-corner` | Their font, size, height and corners |
| `--f-overview-lamp-works`, `--f-overview-lamp-works-ink`, `--f-overview-lamp-works-pad`, `--f-overview-lamp-works-edge`, `--f-overview-lamp-works-weight` | How many work: the ground, the colour, the space inside, the line around and the weight |
| `--f-overview-lamp-waits`, `--f-overview-lamp-waits-ink`, `--f-overview-lamp-waits-pad`, `--f-overview-lamp-waits-edge` | How many wait: the same |

The same two numbers stand on the tabs of the projects in the window, and are drawn there by these names alone: so a look has to be read on the ground of a tab too, in front, behind and under the mouse.

**To change a look,** edit its file, then `node app/scripts/panel-forms.mjs overview`; the pictures come with those of the list of projects: `node scripts/looks.mjs <folder> <look>` in `panels/projects`, with no new build.
