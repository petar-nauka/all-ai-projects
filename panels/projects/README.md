# The projects panel

The list of all projects of Project Desk, for the left edge of its window: the favourites, the recent ones, then all by group; beside each name how many of its sessions work and how many wait for the user. It depends on nothing in `project-desk/app/`, and on one other part, [the order](../order/README.md).

**It keeps nothing and changes nothing.** The window gives the list and hears each wish; what the panel shows changes only when the window gives a new list. It reads and writes nothing on the disk and calls no command of the program, so it has no Rust library. Tried on made-up projects only.

| Path | Holds |
|---|---|
| `src/` | The panel, in Svelte. `list.ts` works out what is shown, without a page; `host.ts` is what the window does for it; every word is in `words.ts` |
| `trial/` | A small window only for trying it, with made-up projects and sessions. No part of the product |
| `scripts/` | `list.test.mjs` tries `list.ts`; `forms.test.mjs` looks for a button without its form; `trial.mjs` works in the built trial window, `above.mjs` there in the piece above the list, `window.mjs` holds its keys and mouse, `signs.mjs` the buttons that are a sign alone |

## Build, test, try

In PowerShell, in this folder. Needed: Node with npm, Rust from 1.101, the C++ build tools, WebView2.

| Command | What it does |
|---|---|
| `npm ci` | Gets the packages named in the lock file. The same as those of the table panel |
| `npm test` | The tests of the list and of the buttons |
| `npm run check` | Checks the TypeScript and Svelte code |
| `npm run app:build` | Builds the trial window into `target/release/` |
| `npm run trial` | Opens the built trial window, works in it and measures, about four minutes. Leave the window alone meanwhile. `npm run trial -- --no-times` leaves out the measuring, `npm run trial -- --above` tries only the piece above the list |

The trial window is `target/release/desk-projects-trial.exe`. It keeps none of the projects; only WebView2 writes its own files, in `%LOCALAPPDATA%\Project Desk Projects Trial`. `DESK_PROJECTS_TRIAL_DIR` names another folder, for one start. Its switch „Списъкът“ shows the list as it was, or with the sessions that wait above it: the rows are those of the overview panel, `../overview/src/SessionRows.svelte`, with made-up sessions.

## Taking it into the real window

There is no Rust side and no package to add. **The window reaches the panel by path,** as it does the files panel, and not through a link in `node_modules`: the panel takes `controls.css` and the signs from `project-desk/theme` by path, and with `preserveSymlinks: true` that path leads nowhere from behind a link. Both ways were tried in a copy of `vite.config.ts` of the window: by path it builds, through a link it does not.

`svelte` stays in `resolve.dedupe` of `vite.config.ts`. The panel loads `../../theme/controls.css` itself; the colours come from the page. In a component in `app/src/lib/`:

```svelte
<script lang="ts">
  import { ProjectNumbers, WaitingSessions } from "desk-overview-panel";
  import { moved } from "../../../panels/order/src";
  import { type Host, type Project, ProjectsPanel } from "../../../panels/projects/src";

  let projects: Project[] = $derived(/* from what the window knows */);
  let folded: string[] = $derived(/* the groups that the user folded */);
  const host: Host = { open, add, setFavourite, moveFavourite, setGroup, renameGroup, foldGroup, save, goesWith, remove };

  /** The window keeps the order: the places are 1, 2, 3… again after each move. */
  async function moveFavourite(id: number, to: number) {
    const now = projects.filter((one) => one.favourite !== null).sort((a, b) => a.favourite! - b.favourite!);
    await keepFavourites(moved(now.map((one) => one.id), id, to));
  }
</script>

<ProjectsPanel {projects} {folded} {...host}>
  {#snippet numbers(project)}<ProjectNumbers {project} />{/snippet}
  {#snippet groupNumbers(_group, projects)}<ProjectNumbers projects={projects.map((one) => one.id)} />{/snippet}
  {#snippet above()}<WaitingSessions go={room.go} open={worksOpen} setOpen={(open) => (worksOpen = open)} />{/snippet}
</ProjectsPanel>
```

It fills its parent, which must have a height and is from 180 to 420 points wide. The panel has no edge to drag.

### What the window gives

A `Project`, in any order; the panel sorts:

| Field | What it is |
|---|---|
| `id` | The number of the window; what each call names |
| `name`, `folder` | As the user sees them. The folder is only shown, in the tip and in the question before a removal |
| `group` | The name of its group, or `null` |
| `favourite` | Its place among the favourites, the smallest first, or `null` |
| `lastFront` | When it was last in front, in milliseconds, or `null`. The five latest that are no favourites are "Последни" |
| `open` | Whether it has a tab. Without one the row is the same and the tip says that a press opens the tab |
| `front` | Whether it is in front. At most one is |

`numbers` draws what stands at the end of a row. It must draw nothing when there is nothing to say, and must not be higher than 24 points.

`groupNumbers` may be left out. It gets the name of a group and its projects, all of them, and draws their sums: how many work and how many wait. The panel draws it in the heading of the group **while the group is folded**; when it is open the rows say it themselves. The same limits hold, and it is no control: a press on it is a press on the heading. What it draws needs words for a screen reader, as `ProjectNumbers` has (`role="img"` with `aria-label`): the heading is heard with them.

In the window `ProjectNumbers` of the overview panel does this too, with `projects` in place of `project`, as in the lines above. So the sums come from the same picture as the number of each project, and change with it.

`above` may be left out. It draws what stands between the field and the parts, for all projects together: in the window the sessions that wait, from the overview panel. It gets the height that it needs, up to three fifths of the panel, and the list keeps the rest and its own scroll. When it draws nothing, or is not given, every row stands where it stood before. The panel knows nothing of what is in it. When its height changes, the list under it moves; a press on the list less than 0.4 seconds after that does nothing, so that it does not open the project that has just come under the mouse.

### What the panel calls

Each call may return a promise. When something cannot be done it throws, a sentence or an `Error` with one, in Bulgarian, for the user: it stands above the list, or in the question that is open, which then stays.

| Call | When | What the window does |
|---|---|---|
| `open(id)` | A press, Enter or Space on a project | Brings its tab to the front, or opens one |
| `add()` | „+“ | Asks for a folder and adds it. When the user gives up, nothing |
| `setFavourite(id, yes)` | „Добави в любими“, „Махни от любими“ | Gives it a place after the last favourite, or none |
| `moveFavourite(id, to)` | A favourite was dragged in „Любими“, moved with Ctrl+Shift+↑ or ↓, or by „По-нагоре“ and „По-надолу“ | Puts it at this place among the favourites, the first being 0, and gives each its new `favourite`. **It may be left out:** then none of the three is there and the list is as before |
| `setGroup(id, name)` | „Премести в група…“, „Извади от групата“ | A name that no project has is a new group; `null` is none. The panel gives the name that is there when only capitals or spaces at the ends differ |
| `renameGroup(from, to)` | „Преименувай групата…“ | All its projects get the new name, and so does the folded group. The panel does not let a name through that another group has |
| `foldGroup(name, yes)` | A press on a group, or the arrows | Gives the new `folded` |
| `goesWith(id)` | „Премахни от програмата…“ | Says, in sentences, what goes with the project and what stays. It changes nothing |
| `save(id)` | „Запази проекта…“ in the menu of a project. Without this function the menu has no such row | Opens the page that makes one file of it |
| `harness(id)` | „Подреди по Project Harness…“ in the menu of a project. Without this function the menu has no such row | Shows what would be written in its folder. It writes nothing |
| `remove(id)` | „Премахни“ in that question, never before the words of `goesWith` are shown | Removes it from the program |

A group has no life of its own: it is there while a project has its name.

### What the window must keep for the next start

1. For each project: its group, its place among the favourites, and when it was last in front.
2. The names of the folded groups. A group that is gone can be forgotten.
3. What belongs to the edge and not to the list: whether it is shown, and its width.

What is typed in the field, the place of the scroll and the row with the keyboard are not kept.

## What a user of the panel must know

- **A project can stand twice:** in "Любими" or "Последни", and in its group. Both rows are the same project. While something is typed there is one list, and no project stands twice in it.
- **The field looks in the names only,** at each word, with capitals or without. „magazin“ finds „Магазин“ and „мап“ finds „Map“. The best answers come first. What is typed stays after a press; Escape or „×“ clears it.
- **Enter in the field** opens a project only when it is the one that is left. Otherwise it goes to the first row.
- **Groups stand by the alphabet,** and so do the projects in them. Only groups fold.
- **A folded group says who works and who waits in it** only when the window gives `groupNumbers`: the panel knows no number. A narrowed list has no headings, and there each project that is found stands with its own numbers.
- **A double press is one press,** and a press beside an open menu only closes it.
- **The favourites are put in order** by dragging, by keys and from the menu of a row in „Любими“, through [the order](../order/README.md), which the panel reaches by path. A new favourite goes last. Nothing else in the list is dragged, and nothing is while something is typed.
- **As it gets narrow** the name is cut with dots. The numbers, the sign and the count of a group stay whole.
- **The keys:** the arrows, Home, End; Enter or Space opens; ← and → fold and unfold; F2 renames a group; Ctrl+Shift+↑ and ↓ move a favourite; the key for a menu, or Shift+F10, opens it; ↓ in the field goes into the list. Tab stops once in the list. The window must leave these keys to it. F2 and the two that move a favourite are the first ones: they are asked of [the keys](../keys/README.md), where they can be changed.

## Colours

By the names of [the look](../../theme/README.md): `--side --on-side --text --soft --accent --bad --hover --chosen --on-chosen --focus --field --field-line --field-hint --on-field --float --float-line --shadow`. Each has a value of its own beside it.

**The buttons** take their forms from `../../theme/controls.css`, which `src/index.ts` loads. Alone as a sign are „+“, „×“ and „⋯“. The theme has no sign for a favourite or for a group: the menu says them in words.
