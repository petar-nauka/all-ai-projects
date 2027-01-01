# The order: items moved by dragging and by keys

A small part that lets a person put the items of a row (tabs) or of a list (favourites) in the order they want. The favourites of [the projects panel](../projects/README.md) are its first user. It depends on nothing in `project-desk/app/`.

**It never changes the order.** It tells its caller which item goes to which place; the caller gives the new order, and only then does anything move on the page. It reads and writes nothing on the disk, calls no command of the program and has no Rust library. The part itself is plain TypeScript with no package under it; Svelte is only in the trial window. Tried on made-up tabs only.

| Path | Holds |
|---|---|
| `src/` | The part. `place.ts` works out where an item lands, without a page; `order.ts` is the mouse and the keys; `order.css` the mark; `words.ts` what a reader of the screen is told |
| `trial/` | A small window only for trying it: a row of thirty made-up tabs and a list that stands. No part of the product |
| `scripts/` | `place.test.mjs` tries `place.ts`; `forms.test.mjs` looks for a button of the trial window without its form; `trial.mjs` works in the built trial window, `window.mjs` holds its keys, `drag.mjs` the mouse with its button held, for the projects panel too |

## Build, test, try

In PowerShell, in this folder. Needed: Node with npm, Rust from 1.101, the C++ build tools, WebView2.

| Command | What it does |
|---|---|
| `npm ci` | Gets the packages named in the lock file. The same as those of the projects panel |
| `npm test` | The tests of the model and of the buttons |
| `npm run check` | Checks the TypeScript and Svelte code |
| `npm run app:build` | Builds the trial window into `target/release/` |
| `npm run trial` | Opens the built trial window, works in it and measures, about four minutes. Leave the window alone meanwhile. `npm run trial -- --no-times` leaves out the measuring |

The trial window is `target/release/desk-order-trial.exe`. It keeps nothing; only WebView2 writes its own files, in `%LOCALAPPDATA%\Project Desk Order Trial`. `DESK_ORDER_TRIAL_DIR` names another folder, for one start.

While a script works, its window does not hear the mouse of the computer (`closeToMouse` in `drag.mjs`): a real mouse standing over it says that no button is held, and that ends a drag.

## Using it

By path, as the files panel: there is no package to add. The lines for a row of tabs in a component in `app/src/lib/`:

```svelte
<script lang="ts">
  import { ordered } from "../../../panels/order/src";

  const order = ordered({
    item: "data-tab",
    name: (id) => nameOf(Number(id)),
    move: (id, to) => {
      room.place(Number(id), to);
      room.keepTabs();
    },
  });
</script>

<div class="row" {@attach order.row}>
  {#each room.open as p (p.id)}
    <div class="tab" data-tab={p.id}>…</div>
  {/each}
</div>
```

These lines were built in a copy with the `vite.config.ts` and the `tsconfig.json` of the window. For a menu:

```ts
order.step("7", -1); // „Премести наляво“; 1 is „Премести надясно“
stepTo(ids, "7", -1); // the place, or null when the menu should not offer it
```

### What `ordered` takes

| Name | What it is |
|---|---|
| `item` | The attribute that every item has, with what tells it from the others. An item is the whole tab, with its cross |
| `move(id, to)` | The wish: this item goes to this place, the first being 0, counted over **all** items in the row, those that stay included. Called only when the place is another one. If the new order is given later, return a promise that is kept when it is on its way to the page |
| `name(id)` | For the reader of the screen |
| `stands` | `true` for a list, one under the other. Without it the items lie side by side |
| `stays(id)` | The items that keep their place. They are not taken, and none goes past them: nothing lands before one that stands first. An item outside the row, as "Общ преглед" in the window, needs none of this |
| `key(event)` | Other keys: gives -1, 1 or `null`. Without it Ctrl+Shift with ← and →, and with ↑ and ↓ where `stands` |

Beside `ordered` it gives `moved(order, item, to)`, the new order for the caller to keep, and `stepTo`.

### What the caller must keep

- **The new order comes from the caller.** A move that it refuses changes nothing, and the caller says why: the part does not. `move` must not throw.
- **Each item is the same element after the move,** as with `{#each … (id)}`. The part gives the keyboard back to it.
- **What is pressed for itself** inside an item is a `[data-control]`, a field or a link: a drag does not begin there. A plain `<button role="tab">` with the name of the tab is part of the tab, and the drag begins from it.
- **The names of a tab cannot be marked with the mouse** (`user-select: none`).
- **`click` is what chooses and closes.** The one after a drag does not come. What listens to `pointerdown` or `pointerup` is called at every press, a drag too.
- **What scrolls the row** is the row itself or something around it, with `overflow` `auto` or `scroll` along it.
- **Every item in the row is on the page.** A list that is narrowed by a search is not put in order: do not attach it then.

## What a user of it must know

- **A drag begins at 6 points** along the row with the button held. Windows begins its own at 4; a quick press goes a little further, and the tabs of the window use 6 already. A move across the row never begins one.
- **The item stays where it is while it is dragged,** paler, with all that stands on it. The mark, a bar in the colour `--accent`, stands where it would land. No mark: letting go changes nothing.
- **An item passes another one at its middle.**
- **Outside the row,** more than 20 points beside it, there is no mark and the mouse says so. Letting go there, Esc, another window in front, and an item that is closed meanwhile leave all as it was.
- **Near an end,** the last 48 points, the row goes on by itself, faster the nearer, up to 900 points a second.
- **A finger** scrolls the row, as before, and moves nothing. **A pen** does what the mouse does.
- **A file or a text dragged over the row** is not taken: the part listens to no `drop`.

## Known limits

- One item at a time, inside one row.
- A row that goes on in several lines is not known: an item is looked for along one line only.
- During a drag the other items do not make room; they move when the new order comes.
- Two rows with the same attribute, one inside the other, are not told apart.

## Colours

By the names of [the look](../../theme/README.md): `--accent` for the mark and `--page` for the thin line around it. Each has a value of its own beside it.
