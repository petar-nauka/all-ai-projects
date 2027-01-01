# The ideas

The field for a new idea and the page „Идеи“. What an idea is and how it goes into a file is decided in [desk-ideas](../../crates/desk-ideas/README.md); the window gives the panel a `Bridge` to it, so the tests need no program. The panel sends nothing to a session: the window puts a text in its field, and the user presses Enter.

| Path | Holds |
|---|---|
| `src/ideas.svelte.ts` | `IdeasDesk`: what is kept, what is typed, what was read in the files; `Bridge` |
| `src/NewIdea.svelte` | The field. A dialog, so no key goes to what is under it |
| `src/IdeaKept.svelte` | The line after Enter |
| `src/IdeasPage.svelte`, `src/IdeasFile.svelte` | The page, and the question which file holds the ideas of a project |
| `src/words.ts` | Every text, in both languages |
| `scripts/` | `*.test.mjs` are the tests; `vite.mjs` draws the true sources, with a program made up in the memory |

In PowerShell, in this folder: `npm ci`, then `npm test` and `npm run check`. The packages are those of the keys panel without Tauri. The panel has no trial window of its own; it is tried in the main window by `npm run trial:ideas` in `project-desk/app/`.
