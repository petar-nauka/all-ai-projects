# What a look gives the editor

One file for each of the seven looks; `Modern` and `2026` have none. How such files come into force, and what they may hold: [FORMS.md](../../FORMS.md), "The panels". The panel is `project-desk/panels/files`, and behind every name stands there what it draws without one. Two files read names: `Editor.svelte`, for the tabs of the open files, the buttons beside them and the line under the text, and `FileTree.svelte`, for the row of buttons over the tree and nothing else. The rest of the tree, the search and the comparisons take the colours and the names `--control-…`.

**With the window.** While a file is open, the window lays its own head „Редактор“ over the first row of the panel (`ProjectView.svelte`, `FORMS.md`, `--f-tabs-head-back`). So that row is as high as `--f-part-head`, and what the window needs is left free: in A, B, C and G the last 44 points, for the button that folds the place; in D, E and F the name at the left, and at the right the last 32, 36 and 28.

| Name | What it is |
|---|---|
| `--f-files-head`, `--f-files-head-way` | `flex` puts the tabs and the buttons in one row, and with `column-reverse` the buttons in a row above the tabs |
| `--f-files-head-pad`, `--f-files-ground`, `--f-files-line` | The space in the head, its ground and the line under it |
| `--f-files-tools`, `--f-files-tools-pad`, `--f-files-tools-line` | The row of the buttons: its least height, the space inside, the line above it |
| `--f-files-path` | Whether the path of the file stands before the buttons. Where it does not, the tab says it under the mouse |

**„Изпрати откъса“**

| Name | What it is |
|---|---|
| `--f-files-send` | `flex`: the button has a box around it, which gives way where the row is narrow and can have a place and a ground of its own. The button itself is that of `controls.css` in every look |
| `--f-files-send-off` | `none`: it is seen only while something is marked |
| `--f-files-send-place` | `absolute`: in the lower right corner of the text, above the line under it. In one row with the tabs it would push them at each marking |
| `--f-files-send-ground`, `--f-files-send-shadow` | The ground of that box and its shadow. The ground may not be see-through: text is under it |

**A tab**

| Name | What it is |
|---|---|
| `--f-files-tabs`, `--f-files-tabs-pad`, `--f-files-tabs-gap`, `--f-files-tabs-place` | Their row: its height, the space inside, the gap between two, and where they stand in it (`align-items`) |
| `--f-files-tab`, `--f-files-tab-pad`, `--f-files-tab-letters`, `--f-files-tab-ink` | The height of a tab, the space around its name, its size and its colour |
| `--f-files-tab-corner`, `--f-files-tab-curve`, `--f-files-tab-line`, `--f-files-tab-over` | Its corners and their curve, the line at its right, its ground under the mouse |
| `--f-files-front`, `--f-files-front-ink`, `--f-files-front-weight`, `--f-files-front-mark` | The one in front: ground, colour, weight, and its mark as a `box-shadow` |
| `--f-files-front-shrinks` | `0`: it keeps its whole name, and the others give way |
| `--f-files-end` | `block`: the cross has a box around it, for the three names below |
| `--f-files-end-rest` | `0`: the cross of a tab behind is seen only while the mouse is on the tab or the keyboard on the cross |
| `--f-files-end-over`, `--f-files-end-ground` | How far that cross then lies over the end of the name, a margin below zero, and its ground there |

**The dot of what is not saved**

| Name | What it is |
|---|---|
| `--f-files-dot`, `--f-files-dot-letters` | `block` and `0/0 sans-serif`: a drawn dot in place of the letter „●“, which then takes no room |
| `--f-files-dot-size`, `--f-files-dot-corner`, `--f-files-dot-ink` | Its side, its corners and its colour |
| `--f-files-dot-place`, `--f-files-dot-space` | `1`: after the name; and the space around it |

**The line under the text**

| Name | What it is |
|---|---|
| `--f-files-foot`, `--f-files-foot-place`, `--f-files-foot-pad`, `--f-files-foot-gap` | Its least height, how the words stand in it, the space inside and between them |
| `--f-files-foot-line`, `--f-files-foot-ground`, `--f-files-foot-ink` | The line above it, its ground, its colour |
| `--f-files-foot-letters`, `--f-files-foot-family` | The size and the font |

**The buttons over the tree**

| Name | What it is |
|---|---|
| `--f-files-tree-gap`, `--f-files-tree-pad` | The gap between them and the space around them in a column under 270 points, a length and a `padding`. A look with larger controls gives them, so that the last sign does not fall on a second row, nor out of the row in the smallest window. Wider, and without them: the gap of the controls and `4px 6px` |

**To change a look,** edit its file, then `node app/scripts/panel-forms.mjs files`, and in `panels/files` `node scripts/trial.mjs <folder> head`, which looks at the head in every look and puts the pictures in the folder. The part `room` does the same for the buttons over the tree. The file is read from the disk, so no new build is needed.
