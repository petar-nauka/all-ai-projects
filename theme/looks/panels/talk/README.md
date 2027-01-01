# What a look gives the conversation

One file for each of the seven looks; `Modern` and `2026` have none. How such files come into force, and what they may hold: [FORMS.md](../../FORMS.md), "The panels". The panel is `project-desk/panels/talk`, which the panel of Codex and the panel of Claude Code share, and behind every name stands there what it draws without one.

**The whole conversation**

| Name | What it is |
|---|---|
| `--f-talk-space` | The space around the conversation, inside its edges. `0` where its rows go from edge to edge |
| `--f-talk-side` | How far from the left and the right edge stands what is not a row of the conversation: a notice, the button for what is earlier. A length |
| `--f-talk-gap` | The space between two things of the conversation. A length, with its unit also when it is `0px` |
| `--f-talk-lines` | The height of a line in an answer |
| `--f-talk-scroll` | The two colours of the bar for scrolling, `scrollbar-color` |
| `--f-talk-curve` | The curve of the corners here, `corner-shape` |
| `--f-talk-small-corner` | The corners of the small things: a field in a card, a row that can be pressed, a small picture |
| `--f-talk-menu-corner`, `--f-talk-menu-shadow` | The corners and the shadow of what opens above the conversation: the list of commands and files, a large picture (the corners only) |

**A record, with the names at the left**

| Name | What it is |
|---|---|
| `--f-talk-row-pad`, `--f-talk-row-line` | The space inside a row of the record, and the line under it |
| `--f-talk-column` | How wide the column of the names is: what has no name of its own begins after it. A length, with its unit |
| `--f-talk-name` | Whether who speaks stands beside the words (`block`) |
| `--f-talk-name-at` | Where that name stands in its row (`inset`) |
| `--f-talk-name-letters`, `--f-talk-name-space`, `--f-talk-name-case` | Its letters (`font`), the space between them, and capitals |

**Your words**

| Name | What it is |
|---|---|
| `--f-talk-yours-place`, `--f-talk-yours-wide` | Where they stand (`flex-end` is at the right, `stretch` is the whole width), and how wide they may be |
| `--f-talk-yours-pad`, `--f-talk-yours-corner` | The space inside, and the corners |
| `--f-talk-yours-line` | A line at their left, for words drawn as a quotation |
| `--f-talk-yours-ground`, `--f-talk-yours-ink`, `--f-talk-yours-letters` | Their ground, their colour and their letters (`font`) |

**An answer**

| Name | What it is |
|---|---|
| `--f-talk-heading-family`, `--f-talk-heading-weight`, `--f-talk-heading-ink` | The font of a heading, how heavy it is, and its colour |
| `--f-talk-heading-1`, `--f-talk-heading-2`, `--f-talk-heading-3` | The size of the three headings |
| `--f-talk-heading-3-above`, `--f-talk-heading-under` | The space above the third heading, and under each |
| `--f-talk-bullet`, `--f-talk-bullet-ink` | The sign of a list, in quotation marks: `"–  "`; and its colour |
| `--f-talk-list-pad`, `--f-talk-list-gap` | How far in a list stands, and the space between two rows of it |
| `--f-talk-word-ground`, `--f-talk-word-pad`, `--f-talk-word-corner`, `--f-talk-word-shadow` | Code within a line: its ground (also of the head of a table), the space inside, the corners, and a line around it drawn as a shadow |
| `--f-talk-code-ground`, `--f-talk-code-pad`, `--f-talk-code-corner` | A block of code: its ground, the space inside, the corners |
| `--f-talk-code-line`, `--f-talk-code-sides` | The line around the block, and the line at its left and right where they differ |
| `--f-talk-code-clip` | `hidden` where the head of the block has a ground that must not come out of the corners |
| `--f-talk-bar-pad`, `--f-talk-bar-line` | The head of a block of code, with its language and „Копирай“: the space inside, and the line under it |
| `--f-talk-bar-family`, `--f-talk-bar-style` | The font of the language there, and whether it leans |
| `--f-talk-under-family`, `--f-talk-under-size` | The line under an answer, with who answered: its font and its size |
| `--f-talk-under-give` | Whether the empty space in that line gives where its words have no room: `0` no, `1` as far as it may |
| `--f-talk-under-aside` | How far to the left that line may go after that. A length, for a look with the names at the left |

The order is the same in every look: first the empty space around the sign and in the button, then the place at the left, and then who answered goes on a second line, whole. No word is cut. With room, and on two lines, nothing has given.

**What the program did, between two answers**

| Name | What it is |
|---|---|
| `--f-talk-did-line`, `--f-talk-did-pad` | The line at the left, and the space after it |
| `--f-talk-did-above`, `--f-talk-did-next` | The space above the first such thing, and above each that follows it. Lengths, with their units |

**The card of a change or of a command that waits for you**

| Name | What it is |
|---|---|
| `--f-talk-card-space`, `--f-talk-card-lift` | The space around the card, and how much it goes up, so that two lines lie on each other |
| `--f-talk-card-pad`, `--f-talk-card-low`, `--f-talk-card-tight` | The space inside; its lower part alone, a length that must be the same as in the first; and the space inside in a low panel |
| `--f-talk-card-line`, `--f-talk-card-over`, `--f-talk-card-under` | The line around it, and those above and under it where they differ |
| `--f-talk-card-corner`, `--f-talk-card-ground`, `--f-talk-card-shadow` | The corners, the ground and the shadow |
| `--f-talk-card-title` | How the title stands with the word that it waits for you: `block`, or `flex` for both on a row |
| `--f-talk-card-button` | The ground of the quiet buttons on a card, also on one that asks |
| `--f-talk-card-code`, `--f-talk-card-code-shadow` | The ground of what is changed or run, and the line around it drawn as a shadow |

**A card that asks you something,** where it differs from the card above

| Name | What it is |
|---|---|
| `--f-talk-ask-ground`, `--f-talk-ask-line`, `--f-talk-ask-shadow` | Its ground, its line and its shadow |
| `--f-talk-ask-part` | The colour of the line around each of its questions |
| `--f-talk-ask-button`, `--f-talk-ask-button-over`, `--f-talk-ask-button-ink` | The button that answers: its ground, the ground under the mouse, and its words. The quiet buttons follow the choice in „Облик“ |

**The sign on a card that asks, and the word that a card waits for you**

| Name | What it is |
|---|---|
| `--f-talk-sign`, `--f-talk-sign-at`, `--f-talk-sign-room` | Whether a sign stands before the title (`grid`), its margins, and the room that is left for it |
| `--f-talk-sign-ground`, `--f-talk-sign-ink`, `--f-talk-sign-size` | Its ground, its colour and its size |
| `--f-talk-waits-place`, `--f-talk-waits-at`, `--f-talk-waits-tight` | Whether the word stands in the row or at a place of its own (`static`, `absolute`), that place (`inset`), and the same in a low panel |
| `--f-talk-waits-order`, `--f-talk-waits-wide`, `--f-talk-waits-break` | Before or after the title (`-1`, `0`), how wide it is, and whether it may go on two lines (`white-space`) |
| `--f-talk-waits-pad`, `--f-talk-waits-corner` | The space inside, and the corners |
| `--f-talk-waits-ground`, `--f-talk-waits-ink` | Its ground and its colour |
| `--f-talk-waits-letters`, `--f-talk-waits-space`, `--f-talk-waits-case` | Its letters (`font`), the space between them, and capitals |

**The place where you write**

| Name | What it is |
|---|---|
| `--f-talk-write-over`, `--f-talk-write-line`, `--f-talk-write-space` | The space above the place, the line above it, and the space inside |
| `--f-talk-write-above`, `--f-talk-write-below` | The space inside of what stands above the field (pictures, files, the queue) and of the row of choices under it |
| `--f-talk-box` | Whether the field and its button stand in one box: `flex`, or `contents` for no box |
| `--f-talk-box-pad`, `--f-talk-box-brief`, `--f-talk-box-corner` | The space inside that box; the space above and under it in a low panel; its corners |
| `--f-talk-box-line`, `--f-talk-box-under`, `--f-talk-box-ground` | Its line, the line at its bottom where it differs, and its ground |
| `--f-talk-box-ring` | What shows that you write in it, drawn as a shadow |
| `--f-talk-text-low`, `--f-talk-text-pad`, `--f-talk-text-corner` | The field alone: its least height, the space inside, and the corners |
| `--f-talk-text-edge`, `--f-talk-text-ground`, `--f-talk-text-ring` | The colour of its line, its ground, and the colour of the line around it while you write; `transparent` where the box shows it |

**To change a look,** edit its file, then `node app/scripts/panel-forms.mjs talk`. Words on a ground keep 4.5 to 1 and signs 3 to 1, in both themes: `node --test scripts/looks.test.mjs` in `panels/talk` measures it.
