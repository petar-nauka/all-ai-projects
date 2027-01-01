# What a look gives the pages of the project file

One file for each of the seven looks; `Modern` and `2026` have none. How such files come into force, and what they may hold: [FORMS.md](../../FORMS.md), "The panels". The panel is `project-desk/panels/parcel`: „Запази проекта“, „Вземи проект“, „Провери копието“ and what is said after a sudden end. Behind every name stands there what it draws without one.

| Name | What it is |
|---|---|
| `--f-parcel-corner`, `--f-parcel-curve` | The corners of a page and of the small card in the corner of the window, and their curve, `corner-shape` |
| `--f-parcel-shadow` | The shadow under them |
| `--f-parcel-letters` | The size of the letters |
| `--f-parcel-top`, `--f-parcel-side` | The space above, and left and right. Lengths: the buttons at the bottom reach over the whole width with them |
| `--f-parcel-title-family`, `--f-parcel-title-weight` | The font and the weight of the heading |
| `--f-parcel-field-corner` | The corners of the fields, and of the frames around the lists |
| `--f-parcel-bar`, `--f-parcel-bar-corner` | The height of the bar that shows how far a work is, and its corners |

**To change a look,** edit its file, then `node app/scripts/panel-forms.mjs parcel`; then, in `panels/parcel`, `npm run app:build` and `npm run trial -- <folder>`. The trial of the pages makes the pictures, there is no script for them alone: `look-<look>-<light or dark>-<save, checked or choices>.png`, for all nine looks.
