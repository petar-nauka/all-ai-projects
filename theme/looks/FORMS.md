# The forms of the window, by name

Status on 2026-12-29: written with the task of the seven looks. The colours are told in [README.md](README.md).

A look is two things: a file of colours and a file of forms. The forms are the corners, the gaps, the lines, the letters and the heights of what the window itself draws, each under a name that begins with `--f-`.

| File | Holds |
|---|---|
| `forms.css` | Every name, with the values of `Modern` and `2026`. It is always loaded |
| `forms-islands.css`, `forms-thin-line.css`, `forms-warm-paper.css`, `forms-project.css`, `forms-glass.css`, `forms-console.css`, `forms-colour-islands.css` | One for each of the seven looks: only what is different from `forms.css` |

**How it works.** `app/src/main.ts` loads `forms.css`. `app/src/lib/look.svelte.ts` puts the colours of the chosen look and its forms after them into one `<style data-colours>`, the last in the head, so what a look says comes over `forms.css`. The styles of the window read names and hold no value of a look.

**What a value may be.** A size, a line, a font, a shadow. A colour is a name from the file of colours; only a shadow carries its own. `initial` means "none is given": what reads the name then takes something else, which is said below.

**A panel reads none of these names.** Panels are reached through the colours, through the names of [`controls.css`](../controls.css), `--control-…`, and through names of their own: see [The panels](#the-panels). Each of the seven gives those names too, at the end of its file, for the buttons „с тънка линия“ and „само думи“; the third choice, „като във VS Code“, stays as `controls.css` has it. The mark of a session is drawn by the overview panel; the window styles it only where it stands in its own tabs and in the line above a session. The two numbers of a project are that panel's too, on the tabs as in the list, by [its own names](panels/overview/README.md).

**Where the window reaches into the overview panel.** By the panel's own words, for it has no names for these. If the panel changes one of them, the form is lost without an error; `looks.test.mjs` looks for each of them in the panel, and `trial-seven.mjs` looks at the result in „Пулт“ and „Цветни острови“.

| What of the panel | Where in the window | For |
|---|---|---|
| `.mark`, its `i` and its `time` (`SessionMark.svelte`) | `app/src/app.css`, `SessionPlace.svelte`, `SessionView.svelte`, `SessionTabs.svelte` | the names under "How a session stands" and those of the band |

**To change a look,** edit its file and run `node --test app/scripts/looks.test.mjs`, which finds a name that is missing in one of the three places: the window, `forms.css`, this list. Then look at it: `npm run trial:seven` in `app/`.

## The window

| Name | What it is |
|---|---|
| `--f-letters` | The letters of the interface |
| `--f-small-letters` | Small letters: what hangs from the line above a session |
| `--f-control-family` | The font of the buttons. `initial`: that of the place where a button stands |
| `--f-control-on` | The ground of a button that stays on, as „Проекти“ while the left panel is open |
| `--f-control-on-ink` | Its words |
| `--f-control-on-mark` | Its line, as a `box-shadow` |
| `--f-label-case` | The case of labels: heads of places, how a session stands |
| `--f-label-space` | The space between their letters |
| `--f-ground` | What is behind everything |
| `--f-curve` | The curve of the corners, `corner-shape`. A browser without it draws them round |
| `--f-front-space` | The space around the project in front |
| `--f-between` | The gap between two places, and between two sessions side by side. In whole points: `look.svelte.ts` reads it as a number, for the widths that a person drags |
| `--f-between-line` | The line in that gap |

## The row of the projects

| Name | What it is |
|---|---|
| `--f-bar-ground`, `--f-bar-line`, `--f-bar-space` | Its ground, the line under it, the space around its tabs |
| `--f-bar-lead` | Where the first tab begins while the left panel stands beside the project: so far to the right of the panel's edge, if there is room. `initial`: right after „Общ преглед“ |
| `--f-system-ground`, `--f-system-line` | The ground and the line of „Проекти“ and „Общ преглед“, so that the two are not taken for projects |
| `--f-system-edges`, `--f-system-first`, `--f-system-corner` | Where that line is: the `border-width` of the box, the width at its left end, and its corners. In a row that has space around its tabs the line goes round it |
| `--f-group-letters` | The letters of the name of a group |
| `--f-bar-line-of-parts` | The line between two tabs, in this row and in the row of the sessions |
| `--f-tab-gap`, `--f-tab-height`, `--f-tab-corner`, `--f-tab-pad` | The gap between two tabs, the height, the corners, the space at the side of the name |
| `--f-tab-state`, `--f-tab-under` | The line above a tab and the line under the one in front: lengths, also when they are `0px` |
| `--f-tab-ground`, `--f-tab-over` | The ground of a tab at rest and under the mouse |
| `--f-tab-front`, `--f-tab-front-ink`, `--f-tab-front-letters`, `--f-tab-front-mark` | The tab in front: ground, words, letters, and its shadow or line as a `box-shadow`. The letters also keep the room in the other tabs, so that a press moves none |
| `--f-tab-feet` | `block`: the tab in front runs into what is under it, with two small curves in `--tab-front` |
| `--f-chip` | `grid`: a chip with the first letter of the project stands before its name, in the colours `--p` and `--p-on` |
| `--f-chip-size`, `--f-chip-corner`, `--f-chip-letters` | Its side, its corners, its letter |

## The row of the sessions

| Name | What it is |
|---|---|
| `--f-row-height`, `--f-row-ground`, `--f-row-line`, `--f-row-corner`, `--f-row-pad`, `--f-row-space` | The row: height, ground, the line under it, corners, inner and outer space |
| `--f-session-gap`, `--f-session-corner`, `--f-session-pad` | Between two tabs; the corners and the inner space of one |
| `--f-session-flow` | `grid`: the name, and under it how the session stands. `flex`: both on one line. Where there is no room, how it stands gives way first and keeps its sign, and the name stays whole |
| `--f-session-account` | `none`: the account is not in the tab. It stays in the line above the session and in the bar at the bottom |
| `--f-session-name-order` | `1`: the name comes second |
| `--f-session-first-space`, `--f-session-second-space` | The room that the name, or how it stands, leaves for the small button of the tab |
| `--f-session-more` | How far from the top that button is |
| `--f-session-first-fade`, `--f-session-second-fade` | `1`: the end of the name, or of how it stands, fades while the cross is there. The cross stands left of the small button, at the same height |
| `--f-session-line`, `--f-session-shown-line`, `--f-session-front-line` | The line above a tab: at rest, of the other session on the page, of the one with the keyboard |
| `--f-session-ground`, `--f-session-over`, `--f-session-shown`, `--f-session-front` | The ground: at rest, under the mouse, of the other session on the page, of the one with the keyboard. It may hold a bar, as a `background` with two layers |
| `--f-session-shadow`, `--f-session-shown-shadow` | A shadow or a line inside the tab with the keyboard, and in the other one on the page |
| `--f-session-drop` | `-1px`: the tab with the keyboard covers the line under the row |

## How a session stands

In its tab and in the line above it. `works` is „работи“, `waits` „чака те“, `good` „готово“, `bad` a failure; any other mark is as the panel draws it.

| Name | What it is |
|---|---|
| `--f-state-letters` | The letters of the second line of a tab, or of what stands beside the name |
| `--f-state-pad`, `--f-state-corner` | The space and the corners of the sign with its words together, when they have a ground |
| `--f-works-ground`, `--f-waits-ground`, `--f-good-ground`, `--f-bad-ground` | That ground |
| `--f-sign-width`, `--f-sign-height`, `--f-sign-line`, `--f-sign-letters`, `--f-sign-corner` | The sign alone: its box, the height of its line (`initial`: that of the words beside it), its size, its corners |
| `--f-works-sign`, `--f-waits-sign`, `--f-good-sign`, `--f-bad-sign` | The ground of the sign alone |
| `--f-works-ink`, `--f-waits-ink`, `--f-good-ink`, `--f-bad-ink` | The sign |
| `--f-works-words`, `--f-waits-words`, `--f-good-words`, `--f-bad-words` | The words. `initial`: the colour of the words around them |
| `--f-works-tab`, `--f-waits-tab`, `--f-good-tab`, `--f-bad-tab` | The ground of the whole tab. `initial`: the one that the tab has anyway |

## The places

| Name | What it is |
|---|---|
| `--f-places-ground`, `--f-places-corner`, `--f-places-clip` | Under the files, the sessions and the editor together; `hidden` cuts them at its corners |
| `--f-layer` | `block`: one layer lies under the row of the sessions and the places |
| `--f-layer-ground`, `--f-layer-corner`, `--f-layer-shadow` | That layer |
| `--f-part-corner`, `--f-part-ground`, `--f-part-shadow` | One place |
| `--f-part-side`, `--f-part-side-shadow` | The files, which are a list and not a sheet |
| `--f-part-head`, `--f-part-head-pad`, `--f-part-head-line` | The head of a place: least height, inner space, the line under it |
| `--f-part-name`, `--f-part-name-ink` | The name in it |
| `--f-tabs-head-back`, `--f-tabs-head-over`, `--f-tabs-head-side`, `--f-tabs-head-name`, `--f-tabs-head-press` | The head of the editor while a file is open. With back the value of `--f-part-head` with a minus, which a test compares, and over `1` it lies over the first row of the panel of the files, which the panel makes as high as `--f-part-head`, the line under it counted in. It has no `position`: a place with one takes from the letters of the conversation beside it the coloured edges by which Windows sharpens them (measured, `trial-seven`). Two ways. Side `flex-end` and name `none` (A, B, C, G): that row holds the tabs, and only the button that folds is drawn, over its right end. Press `none` (D, E, F): the whole head with its name and its line lies over a row in which the panel puts its own buttons at the right, and the tabs stand under it; what is under the head is pressed through it. In both the panel leaves 44px free at the right |
| `--f-sessions-ground`, `--f-sessions-corner`, `--f-sessions-clip` | The place of the sessions. With `none` and `visible` each session is a place of its own |
| `--f-half-corner`, `--f-half-clip`, `--f-half-ground` | One of two sessions side by side, or the one that is alone |
| `--f-half-front`, `--f-half-front-shadow` | The one with the keyboard: ground and shadow |
| `--f-half-line` | The line above it when there are two. A length, also when it is `0px` |
| `--f-half-letters` | The letters of a conversation, as far as the panel leaves them to the window |

## The line above a session

| Name | What it is |
|---|---|
| `--f-head`, `--f-head-pad`, `--f-head-line`, `--f-head-letters` | Least height, inner space, the line under it, letters |
| `--f-head-edge` | The line around its quiet buttons |
| `--f-head-narrow-pad`, `--f-head-narrow-letters` | The space and the letters of its buttons when the session is narrower than 560 points |
| `--f-head-check` | The width from which the words of the check of the account start in the head of a conversation. With less room than that a button goes to the second line and gives them its own |
| `--f-head-works`, `--f-head-good`, `--f-head-bad` | The ground of the whole line, by how the session stands |
| `--f-head-waits` | The same for a session that waits for the user: the solid band |
| `--f-head-waits-height`, `--f-head-waits-space`, `--f-head-waits-corner` | The band: height, the space around it, corners |
| `--f-head-waits-words`, `--f-head-waits-ink`, `--f-head-waits-buttons` | On it: the words, what needs him, the buttons (`initial`: the ink that `controls.css` gives them) |
| `--f-head-waits-over`, `--f-head-waits-focus` | On it: the ground of a button under the mouse, the ring of the keyboard |
| `--f-head-waits-ground`, `--f-head-waits-state` | On it: the ground of the sign with its words, and those words |
| `--f-head-waits-sign`, `--f-head-waits-sign-ink` | On it: the ground of the sign alone, and the sign |

## The left panel, the row at the bottom, what floats

| Name | What it is |
|---|---|
| `--f-edge-ground`, `--f-edge-line`, `--f-edge-corner`, `--f-edge-space` | The left panel: ground, the line at its right, corners, the space around it |
| `--f-edge-list-ground`, `--f-edge-list-corner`, `--f-edge-clip` | The list in it: ground, corners, and whether it is cut at them. With `--f-edge-ground: none` the list alone is the place, and „Чакащи сесии“ stands under it on the ground of the window, as a part of the row at the bottom |
| `--f-edge-foot-line`, `--f-edge-foot-pad` | The line over „Чакащи сесии“ and the space around it: as high as the row at the bottom, so that the two are one |
| `--f-foot-ground`, `--f-foot-line`, `--f-foot-pad`, `--f-foot-letters` | The row at the bottom |
| `--f-float-corner`, `--f-float-shadow` | A menu, a question under a tab, „Облик“ |
| `--f-box-corner`, `--f-box-shadow` | A question over the whole window, the quick choice |
| `--f-note-corner` | A note inside a place, a choice before the start |
| `--f-small-corner`, `--f-item-corner` | A field or a row; a row of a menu |

## The panels

What a look gives a panel stands in `panels/<panel>/<look>.css`, one file for each look, with a `README.md` beside them that lists every name. Both are written by the maker of the panel. The names begin with `--f-<panel>-`. No name of this list begins so.

**How they come into force.** `app/src/lib/look.svelte.ts` finds the files by a pattern, `panels/*/*.css`, and puts those of the chosen look into the same `<style data-colours>`, after its colours and its forms. So a new file needs no line in the window; a window that runs from `npm run dev` may need to be loaded again, and a program has to be built.

**The two older looks** have no such file. Every name has a second value in the style of the panel, `var(--f-<panel>-said, var(--chosen))`, and that is what they draw.

**What such a file may hold.** Only names of its panel, in `:root { … }`. A value uses the colours of its look by name; a colour of its own stands only in a name with `shadow` in it.

**The colour of a project in a list.** A name given in `:root` is worked out there: `--f-<panel>-chip: var(--p)` is then the colour of the project in front, in every row. For the colour of the row's own project either the panel reads `--p`, `--p-on` and the like itself, on the element that carries `data-project-colour` or inside it; or the file gives the name a second time in a block `[data-project-colour] { … }`.

**The check.** `node app/scripts/panel-forms.mjs talk`, about one panel, or with no name about all. It finds a name that is read and not listed, listed and not read, or given and not read; one with no second value; a colour of its own; a file that is the name of no look. `npm test` in `app/` asks the same.

**In the trial window of a panel** a whole look is, in this order: `colours-<look>.css`, `forms-<look>.css` (for the names `--control-…` at its end) and `panels/<panel>/<look>.css`, after `controls.css`.

## The colour of a project

`look.svelte.ts` gives a project a number from 1 to 10 from its number in the database: the database counts the projects as they are added and gives no number twice, so the colour is the same at every start and nothing more is kept. The order is 1, 2, 3, 4, 6, 8, 9, 10, 5, 7: the three that are close to the colour of a state (ochre, orange, red) come last. The eleventh project has the first colour again. A project that is removed and added again is a new one, with a new number and most often another colour. The tab of a project carries the number as `data-project-colour`, and so does `<html>` for the project in front. To choose the colour by hand is a later task.
