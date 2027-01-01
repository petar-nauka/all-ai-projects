# The seven looks of 2027: their colours

Status on 2026-12-29: the seven files are written and measured by `check.mjs`, and the window offers them behind „Облик“ beside the two older looks: commit `b2cefdf`, the build of 15:04 in `portable/out/next-build/`, its report. The user asked for all seven, to choose between them in the running program, and has not chosen yet. The inside of the panels follows in the next task; the neutral values below are of that task and are not in the build of 15:04.

The looks were drawn first, as pages and pictures: A, B, C and G, D, E and F. Each file here is one of them, beside `colours-modern.css` and `colours-2026.css` in the folder above, and works in the same way: [the README of the theme](../README.md) says how the names are used and how light and dark are chosen.

| File | Look | Drawn as |
|---|---|---|
| `colours-islands.css` | „Острови“ | A |
| `colours-thin-line.css` | „Тънка линия“ | B |
| `colours-warm-paper.css` | „Топла хартия“ | C |
| `colours-project.css` | „Цвят на проекта“ | D |
| `colours-glass.css` | „Стъкло“ | E |
| `colours-console.css` | „Пулт“ | F |
| `colours-colour-islands.css` | „Цветни острови“ | G |

The other half of a look, its corners, gaps, letters and rows, is in the form files beside these: `FORMS.md`.

**One true copy.** From now on a value of a look counts here and is edited here by hand. The lists `values.md` in the folder of the drawings say how it was drawn and are not changed with it.

## How a file is built

1. The first block, `:root`, holds the 106 names of `colours-modern.css` and no other, each as `--name: light-dark(#light, #dark);`. The Rust side of the window reads `--page` from it as text, before the page exists: so it stays the first `--page: light-dark(` of the file, with six digits.
2. The second block holds what a look has more than the 106 names: the table below.
3. In „Цвят на проекта“ and „Цветни острови“ the ten colours of the projects follow.
4. The two blocks for `data-theme` come last, as in every colour file.

A comment after a value says when it is not simply the drawn one: `as in "2026"`, the drawn look keeps the value of `colours-2026.css`; `corrected`, with what was wrong; `follows the project`, see below.

## The names that are more than the 106

A name that a look does not have is not in its file. A style that is used with more than one look gives a second value, `var(--said, var(--chosen))`, or stands in the form file of a look that has the name. The last column is read by `check.mjs`.

| Name | What it is | Looks |
|---|---|---|
| `--work` | The sign and the word „работи“. Where `--accent` is the colour of the project or of the words (project, colour-islands, console) the state has a blue of its own; in islands, warm-paper and glass it is the same as `--accent`, in thin-line as `--soft` | islands, thin-line, warm-paper, project, glass, console, colour-islands |
| `--work-tint` | The pale ground of the state „работи“: under a mark, in „Пулт“ under a whole strip. In „Стъкло“ the four are see-through and lie on the solid layer only | islands, glass, console, colour-islands |
| `--wait-tint` | The same for „чака те“, and the ground of a question that waits | islands, warm-paper, project, glass, console, colour-islands |
| `--good-tint` | The same for „свърши“ | islands, glass, console, colour-islands |
| `--bad-tint` | The same for „грешка“ | islands, warm-paper, glass, console, colour-islands |
| `--wait-line` | The line around a question that waits | project |
| `--wait-fill` | The solid amber of „чака те“: the band over the session, a lamp. The same in both themes | console, colour-islands |
| `--on-wait-fill` | Words and signs on it. There the ring of the keyboard takes this colour too: `--focus` was not measured on the amber | console, colour-islands |
| `--work-fill` | A lamp or a bar of „работи“ | console |
| `--on-work-fill` | Words on it | console |
| `--good-fill` | A lamp or a bar of „свърши“ | console |
| `--on-good-fill` | Words on it | console |
| `--bad-fill` | A lamp or a bar of „грешка“ | console |
| `--on-bad-fill` | Words on it | console |
| `--signal` | The one signal colour as a ground: here you are needed. As words it is `--wait` | thin-line |
| `--on-signal` | A sign or words on it | thin-line |
| `--strong-line` | A line that says „this one“: under what stays on | thin-line |
| `--line-strong` | A line that must be seen: around a quiet button, under the top row | console |
| `--strong` | A name in front, a heading | console |
| `--raised` | A session that is shown: the same as `--tab-front` | console |
| `--folder` | The ground of the lists and of the row of sessions, between the desk and the sheets: the same as `--side` | warm-paper |
| `--pair` | The ground under the sessions that are on the screen together. In „Цветни острови“ it is `--p-pair` | islands |
| `--layer-stroke` | The line of one pixel around the solid layer and around a card on the base | glass |
| `--raise` | The soft shadow under the solid layer and under a tab in front | glass |
| `--glass` | The tint of the base, 86%, over the picture. Not a material of Windows: the window is not see-through | glass |
| `--wall-0` | The picture under the tint, five soft patches: its ground. Never a ground for words without `--glass` over it, and neither are the four below | glass |
| `--wall-1` | A patch: blue | glass |
| `--wall-2` | A patch: violet | glass |
| `--wall-3` | A patch: warm | glass |
| `--wall-4` | A patch: green | glass |
| `--glass-card` | A card that lies on the base: a session that waits, in the left panel | glass |
| `--field-edge` | The three quiet sides of a field; the lower one is `--field-line` | glass |
| `--said` | The ground of your message in a conversation. The other looks use `--chosen`, or draw none | thin-line, glass |
| `--code-ground` | The ground of code and of a proposal in a conversation | islands, warm-paper, project, glass, console, colour-islands |
| `--p` | The colour of a project: the chip with its first letter, its name on the tab in front | project, colour-islands |
| `--p-on` | The letter on it | project, colour-islands |
| `--p-tint` | The ground of the row of sessions and of the tab of the project in front | project, colour-islands |
| `--p-soft` | The ground of a chosen row | project, colour-islands |
| `--p-line` | The line under the row of sessions and around the tab in front | project |
| `--p-pair` | The hollow in the row of sessions, under those that are on the screen together | colour-islands |
| `--p-front` | The session in use, the highest in that hollow: the same as `--tab-front` | colour-islands |
| `--p-sea` | The ground of the window: neutral, with 7.5% of the colour in the light theme and 3.5% in the dark one. The same as `--page` | colour-islands |

**Drawn and not taken.** From „Стъкло“: `--field-glass`, the see-through ground of a field on the base; a field is solid here, `--field`. From A, B, C and G: `--term-dim`, for xterm.js makes the pale text of a terminal itself. The pages spelled some of the names in another way: `--tint-…` and `--…-wash` are `--…-tint` here, `--well` and `--slip` are `--code-ground`, `--bubble` is `--said`.

## The colour of a project

One attribute with a number from 1 to 10, and nothing else in the window:

| Where | What it does |
|---|---|
| `data-project-colour="3"` on any element: a tab, a chip, a row | It and what is inside it get the `--p…` names of colour 3 |
| `data-project-colour="3"` on the `<html>` element: the project in front | Also the names marked `follows the project` take that colour: the main button, the ring of the keyboard, the chosen row and the marked text; in „Цветни острови“ the ground of the window too |
| Not on the `<html>` element: no project in front, as in „Общ преглед“ | The first block holds: neutral values, a cool grey. An element of a project keeps the colour of its project there too |

| | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| Name | индиго | тюркоаз | розово | маслина | оранжево | лазур | червено | зелено | лилаво | охра |
| Hue in OKLCH | 272 | 200 | 344 | 128 | 56 | 236 | 20 | 164 | 308 | 92 |

All ten were asked for with one lightness and one strength, as far as a screen can show it: `oklch(0.50 0.17 hue)` in the light theme with a white letter, `oklch(0.76 0.12 hue)` in the dark one with a dark letter. That is what lets one rule hold the contrast for all of them. The other looks do not know the attribute, and it changes nothing there.

Three things to know:

- **Three of the ten are close to a state.** Red is almost the colour of „грешка“; orange and ochre are the closest to the amber in the dark theme. A state therefore always has its sign too, and these three are best given last.
- **With no project in front** the place of the colour is taken by a grey of the same family as the other greys. It was not drawn: it was made on 2026-12-29, after the drawings. In the grounds it is as light as the ten colours, `oklch(0.50 0.03 262)` and `oklch(0.76 0.02 262)`, in the same shares, so that only the hue changes when a project comes to the front and nothing jumps. For words, the main button and the ring it is stronger, `#444D5E` and `#C3CBD8`: as light as the ten it would look like `--soft`, so like a thing that is switched off.
- **The first `--page` of the file is the neutral one,** and the window is painted with it before the page exists. In „Цветни острови“ the ground should therefore take the colour of the project a moment later, when the project is opened; not looked at in the window yet.

## The check

```powershell
node project-desk/theme/looks/check.mjs
```

Node alone, about a second. It ends with 1 when a name of the 106 is missing, twice or too many in any of the nine files; when a value is not `light-dark(#…, #…)`; when this README and a file do not tell of the same names; when the ten colours do not have the same names; and when a pair is under its limit: words 4.5 to 1, signs and large words 3 to 1, in both themes, for the two looks with project colours with each of the ten in front and with none. It also says when a neutral value is that of one of the ten. With `--all` it prints every pair.

It computes from the values. It does not see what the window lays on what: a new pair in a component is measured by the trials of the window, or added to the lists at the top of the script.

On 2026-12-29 the seven files were also read by Edge 159 with no window, beside the drawn pages: every value that a page has is the same, in both themes and in „Цветни острови“ with each of the ten, but for the three corrections named below. The attribute was tried there too, on `<html>` and on an element of another project. When the first block of the two looks became neutral, the files before and after were compared there again: with any of the ten in front every value is the same as before, on `<html>` and on an element of any project.

**The base of „Стъкло“** is not one colour, so a pair on it is measured twice: over the least and over the most that the five patches can give, channel by channel, under the tint. Every point of the picture lies between the two. The form of the patches is in the form file and does not change this, as long as the patches are made of these five names only.

The lowest numbers on 2026-12-29:

| Look | Pairs | Words, least 4.5 | Signs, least 3 |
|---|---|---|---|
| „Острови“ | 388 | 4.54: `--soft` on `--pair`, light | 3.44: `--focus` on `--pair`, light |
| „Тънка линия“ | 370 | 4.61: `--editor-number` on `--editor`, light | 5.61: `--soft` on `--chosen`, light |
| „Топла хартия“ | 376 | 4.63: `--editor-number` on `--editor`, light | 4.75: `--soft` on `--page`, light |
| „Цвят на проекта“ | 4444 | 4.53: `--code-escape` on `--editor`, light | 4.29: `--p` on `--chosen` over `--side`, light, project 8 |
| „Стъкло“ | 666 | 4.53: `--code-escape` on `--editor`, light | 5.61: `--bar-mark` on `--glass` over the picture, light |
| „Пулт“ | 400 | 4.53: `--code-escape` on `--editor`, light | 5.18: `--soft` on `--chosen`, light |
| „Цветни острови“ | 4818 | 4.53: `--accent` on `--chosen` over `--side`, dark, project 3 | 4.06: `--bar-mark` on `--bar`, light, project 8 |

- **The 16 colours of the terminal** are told apart. In „Цвят на проекта“ and „Стъкло“ nine places are under 4.5 to 1, because these two keep the colours of VS Code there; xterm.js is asked to strengthen such a letter as it draws, as in the two older looks. The other five need no help.
- **Corrected against the drawings,** each with a comment in its file. In „Цвят на проекта“: `--soft` in the dark theme and `--accent` in the light one were under 4.5 to 1 on a chosen row, down to 4.29; so was `--work` in the light theme, down to 4.36 where the count of the sessions stands on the row in front, and it has the blue of „Цветни острови“ now. In „Стъкло“: `--code-invalid` in the dark theme, 4.10 on the ground of the editor.
- **„Стъкло“ with the real material of Windows** is not measured, and these values are not enough for it. With pure black behind the tint a mark or a word in `--accent` falls to 3.80 on a chosen row under the mouse; over the picture the least there is 4.54.
- **`colours-modern.css`** has one pair under the limit since 2026-12-27, the numbers of the lines in the dark theme of the editor, 3.59: VS Code's own, kept with its reason in the report on the themes.
