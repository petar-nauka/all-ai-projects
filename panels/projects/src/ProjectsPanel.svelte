<!--
  Every project of the program in one list: the favourites, the recent ones, then all by group.
  It fills its parent, from 180 to 420 points wide, and scrolls by itself. It keeps nothing and
  changes nothing: each wish goes to the window, which gives the new list.
-->
<script lang="ts">
  import { type Snippet, tick, untrack } from "svelte";
  import Sign from "../../../theme/signs/Sign.svelte";
  import { inForce } from "../../keys/src/force.svelte";
  import { ordered, stepTo } from "../../order/src";
  import type { Host } from "./host";
  import { groupsOf, landing, type Part, partsOf, type Project, type Row, rowsOf } from "./list";
  import Menu, { type Item } from "./Menu.svelte";
  import Remove from "./Remove.svelte";
  import Rename from "./Rename.svelte";
  import ToGroup from "./ToGroup.svelte";
  import { W, whyWords } from "./words";

  type Props = {
    projects: readonly Project[];
    /** The names of the groups that are folded. */
    folded?: readonly string[];
    /** How many sessions of a project work and how many wait. Nothing when both are none. */
    numbers?: Snippet<[number]>;
    /** The sums of a group, by its name and its projects: drawn while it is folded, when no row says
     * them. Nothing when all are none. */
    groupNumbers?: Snippet<[string, readonly Project[]]>;
    /** A piece of the window above the parts, such as the sessions that wait. It gets up to three
     * fifths of the height and shrinks to it; when it draws nothing it takes no room. */
    above?: Snippet;
  } & Host;
  let { projects, folded = [], numbers, groupNumbers, above, ...host }: Props = $props();

  type Ask = { is: "group" | "remove"; project: number } | { is: "rename"; group: string };
  let text = $state("");
  let problem = $state("");
  /** The row that Tab leads to, and that the arrows move from. */
  let current = $state<string | null>(null);
  let menu = $state.raw<{ row: Row; x: number; y: number } | null>(null);
  let ask = $state.raw<Ask | null>(null);
  let list: HTMLElement;
  let field: HTMLInputElement;
  /** The list has the keyboard, also while its row is taken off the page for a moment. */
  let held = false;
  let was: Row[] = [];
  /** This press began while the menu was open: it only closes it. */
  let closing = false;

  const uid = $props.id();
  const parts = $derived(partsOf(projects, folded, text));
  const rows = $derived(rowsOf(parts));
  const groups = $derived(groupsOf(projects));
  const byId = $derived(new Map(projects.map((project) => [project.id, project])));
  const entry = $derived(rows.some((row) => row.key === current) ? current : (rows.find((row) => row.project?.front) ?? rows[0])?.key);
  const narrowed = $derived(!!text.trim());
  const asked = $derived(ask && "project" in ask ? byId.get(ask.project) : undefined);

  const find = (key: string | null) => (key === null ? null : list.querySelector<HTMLElement>(`[data-row="${CSS.escape(key)}"]`));
  const rowAt = (target: EventTarget | null) => {
    const key = (target as Element | null)?.closest<HTMLElement>("[data-row]")?.dataset.row;
    return rows.find((row) => row.key === key);
  };
  function step(key: string | undefined) {
    if (key === undefined) return;
    current = key;
    const row = find(key);
    row?.scrollIntoView({ block: "nearest" });
    row?.focus({ preventScroll: true });
  }

  // A new list can take away the row that had the keyboard, or move it. The keyboard stays with
  // the same project, and the list does not scroll for it.
  $effect(() => {
    const now = rows;
    untrack(() => {
      if (current !== null && !now.some((row) => row.key === current)) current = landing(was, now, current);
      was = now;
      if (held && document.activeElement === document.body) (find(current) ?? list).focus({ preventScroll: true });
    });
  });

  async function wish(what: () => void | Promise<void>) {
    problem = "";
    try {
      await what();
    } catch (why) {
      problem = whyWords(why);
    }
  }

  /** The favourites are put in order by dragging, by keys and from the menu, if the window can. */
  const favourites = ordered({
    item: "data-project",
    stands: true,
    name: (id) => byId.get(Number(id))?.name ?? "",
    key: (e) => ({ "projects.up": -1, "projects.down": 1 } as const)[inForce.find(e, "projects") ?? ""] ?? null,
    move: (id, to) => wish(() => host.moveFavourite!(Number(id), to)),
  });
  const canGo = ({ part, project }: Row, by: -1 | 1) =>
    !!host.moveFavourite && part.id === "favourites" && stepTo(part.projects.map((one) => `${one.id}`), `${project!.id}`, by) !== null;

  function press(row: Row) {
    const { project, part } = row;
    current = row.key;
    if (project) void wish(() => host.open(project.id));
    else void wish(() => host.foldGroup(part.group!, !part.folded));
  }

  /** When the piece above became higher or lower, and moved every row of the list. */
  let moved = -Infinity;
  function watchHeight(piece: HTMLElement) {
    let was = piece.offsetHeight;
    const observer = new ResizeObserver(() => {
      if (piece.offsetHeight !== was) moved = performance.now();
      was = piece.offsetHeight;
    });
    observer.observe(piece);
    return () => observer.disconnect();
  }

  // After a press the list can have another order: the second half of a double press would open
  // what has come under the mouse meanwhile. The same for a press just after the list has moved.
  function click(e: MouseEvent) {
    const row = rowAt(e.target);
    if (row && e.detail < 2 && performance.now() - moved > 400) press(row);
  }

  function showMenu(row: Row, x: number, y: number) {
    current = row.key;
    menu = { row, x, y };
  }
  /** The right button; Windows says the same for its key for a menu and for Shift+F10. */
  function menuByMouse(e: MouseEvent) {
    e.preventDefault();
    const row = rowAt(e.target);
    if (row) showMenu(row, e.clientX, e.clientY);
  }
  function menuBySign(e: MouseEvent & { currentTarget: HTMLElement }, row: Row) {
    e.stopPropagation();
    const { left, bottom } = e.currentTarget.getBoundingClientRect();
    showMenu(row, left, bottom + 2);
  }

  /** The keyboard goes back to the row that was asked about, or to where it stands now. */
  async function back() {
    held = true;
    await tick();
    if (!menu && !ask) find(current)?.focus({ preventScroll: true });
  }
  function closeMenu() {
    menu = null;
    void back();
  }
  function closeAsk() {
    ask = null;
    void back();
  }

  const items = $derived.by((): Item[] => {
    if (!menu) return [];
    const { row } = menu;
    const { part } = row;
    if (!row.project)
      return [
        { id: "fold", words: part.folded ? W.unfold : W.fold, hint: part.folded ? "→" : "←" },
        { id: "rename", words: W.rename, hint: inForce.keys.shown("projects.rename") },
      ];
    const project = byId.get(row.project.id);
    if (!project) return [];
    return [
      { id: "open", words: W.open, hint: "Enter" },
      { id: "favourite", words: project.favourite === null ? W.favourite : W.notFavourite },
      ...(canGo(row, -1) ? [{ id: "up", words: W.up, hint: inForce.keys.shown("projects.up") }] : []),
      ...(canGo(row, 1) ? [{ id: "down", words: W.down, hint: inForce.keys.shown("projects.down") }] : []),
      { id: "group", words: W.toGroup },
      ...(project.group === null ? [] : [{ id: "out", words: W.outOfGroup }]),
      ...(host.harness ? [{ id: "harness", words: W.harness }] : []),
      ...(host.save ? [{ id: "save", words: W.save }] : []),
      { id: "remove", words: W.remove, danger: true },
    ];
  });
  // The project of the open menu, or of the question, is gone.
  $effect(() => {
    if (menu && !items.length) closeMenu();
    if (ask && "project" in ask && !asked) closeAsk();
  });

  function choose(what: string) {
    const { row } = menu!;
    const project = row.project && byId.get(row.project.id);
    menu = null;
    if (!project) {
      if (what === "rename") ask = { is: "rename", group: row.part.group! };
      else press(row);
    } else if (what === "group" || what === "remove") ask = { is: what, project: project.id };
    else if (what === "open") press(row);
    else if (what === "harness") void wish(() => host.harness!(project.id));
    else if (what === "save") void wish(() => host.save!(project.id));
    else if (what === "up" || what === "down") void favourites.step(`${project.id}`, what === "up" ? -1 : 1);
    else if (what === "favourite") void wish(() => host.setFavourite(project.id, project.favourite === null));
    else void wish(() => host.setGroup(project.id, null));
    if (!ask) void back();
  }

  function keys(e: KeyboardEvent) {
    const at = rows.findIndex((row) => row.key === rowAt(e.target)?.key);
    const row = rows[at];
    if (inForce.find(e, "projects") === "projects.rename") {
      e.preventDefault();
      if (row && !row.project) ask = { is: "rename", group: row.part.group! };
      return;
    }
    if (e.ctrlKey || e.altKey || e.metaKey || e.shiftKey) return;
    const { group, folded: shut } = row?.part ?? {};
    const does: Record<string, () => void> = {
      ArrowDown: () => step(rows[Math.min(at + 1, rows.length - 1)]?.key),
      ArrowUp: () => step(rows[Math.max(at - 1, 0)]?.key),
      Home: () => step(rows[0]?.key),
      End: () => step(rows.at(-1)?.key),
      Enter: () => row && press(row),
      " ": () => row && press(row),
      ArrowRight: () => row && !row.project && (shut ? press(row) : step(rows[at + 1]?.key)),
      ArrowLeft: () => row && group != null && (row.project ? step(row.part.id) : !shut && press(row)),
    };
    const act = does[e.key];
    if (!act) return;
    e.preventDefault();
    act();
  }

  function clear() {
    text = "";
    field.focus();
  }
  function keysOfAll(e: KeyboardEvent) {
    if (e.key !== "Escape" || !text || menu || ask) return;
    e.preventDefault();
    e.stopPropagation();
    clear();
  }
  function keysOfField(e: KeyboardEvent) {
    if (e.key !== "ArrowDown" && (e.key !== "Enter" || e.isComposing)) return;
    e.preventDefault();
    // Enter opens only what cannot be mistaken; with several left it goes to the first of them.
    if (e.key === "Enter" && narrowed && rows.length === 1) press(rows[0]!);
    else step(narrowed ? rows[0]?.key : (entry ?? undefined));
  }

  const tip = (project: Project) => [project.name, project.folder, ...(project.open ? [] : [W.noTab])].join("\n");
</script>

{#snippet line(row: Row, project: Project, id: string)}
  <div
    class={{ row: true, front: project.front, inner: row.part.group !== null, asked: menu?.row.key === row.key }}
    role="treeitem"
    aria-level={row.part.group === null ? 1 : 2}
    aria-selected={project.front}
    aria-current={project.front || undefined}
    aria-labelledby="{id}-name {id}-numbers"
    title={tip(project)}
    tabindex={row.key === entry ? 0 : -1}
    data-row={row.key}
    data-project={project.id}
    data-project-colour={project.colour}
  >
    {#if project.letter}<span class="chip" data-letter={project.letter} aria-hidden="true"></span>{/if}
    <span class="name" id="{id}-name">{project.name}</span>
    <button class="more" data-control="sign" data-do="more" tabindex="-1" aria-label={W.menuOf(project.name)} title={W.more} onclick={(e) => menuBySign(e, row)}><Sign name="menu" /></button>
    <span class="numbers" id="{id}-numbers">{@render numbers?.(project.id)}</span>
    {#if project.sessions}<span class="sessions" data-sessions={project.sessions} aria-hidden="true">{project.sessions}</span>{/if}
  </div>
{/snippet}

{#snippet lines(part: Part, n: number)}
  {#each part.projects as project (project.id)}{@render line({ key: `${part.id}/${project.id}`, part, project }, project, `${uid}-${n}-${project.id}`)}{/each}
{/snippet}

{#snippet renaming(group: string)}
  <Rename {group} {groups} act={(to) => host.renameGroup(group, to)} close={closeAsk} />
{/snippet}

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section class="projects" aria-label={W.pane} onkeydown={keysOfAll} onpointerdowncapture={(e) => (closing = !!menu && e.button === 0)} onclickcapture={(e) => closing && e.stopPropagation()}>
  <header>
    <div class="field">
      <span class="glass"><Sign name="search" /></span>
      <input type="text" data-field="search" aria-label={W.search} placeholder={W.search} autocomplete="off" spellcheck="false" bind:this={field} bind:value={text} onkeydown={keysOfField} />
    </div>
    {#if text}<button data-control="sign" data-do="clear" aria-label={W.clear} title={W.clear} onclick={clear}><Sign name="close" /></button>{/if}
    <button data-control="sign" data-do="add" aria-label={W.add} title={W.add} onclick={() => wish(host.add)}><Sign name="add" /></button>
  </header>
  {#if problem}<p role="alert">{problem}</p>{/if}
  {#if above}<div class="above" {@attach watchHeight}>{@render above()}</div>{/if}
  <p class="soft" role="status">{narrowed ? (rows.length ? W.count(rows.length, projects.length) : W.notFound) : projects.length ? "" : W.none}</p>
  <!-- The keys and the mouse belong to the rows inside. -->
  <div
    bind:this={list}
    class="list"
    role="tree"
    aria-label={W.pane}
    tabindex="-1"
    onclick={click}
    oncontextmenu={menuByMouse}
    onkeydown={keys}
    onfocusin={(e) => {
      held = true;
      current = rowAt(e.target)?.key ?? current;
    }}
    onfocusout={(e) => {
      if (e.relatedTarget) held = list.contains(e.relatedTarget as Node);
    }}
  >
    {#each parts as part, n (part.id)}
      {#if part.group === null}
        <div role="group" aria-label={part.title} data-part={part.id} {@attach !!host.moveFavourite && part.id === "favourites" && favourites.row}>
          {#if !narrowed}<div class="title" aria-hidden="true" data-many={part.projects.length}>{part.title}</div>{/if}
          {@render lines(part, n)}
        </div>
      {:else}
        <div role="none" data-part={part.id}>
          <div
            class={{ row: true, group: true, asked: menu?.row.key === part.id }}
            role="treeitem"
            aria-level="1"
            aria-selected="false"
            aria-expanded={!part.folded}
            aria-labelledby="{uid}-{n}-name {uid}-{n}-numbers"
            title={part.title}
            tabindex={part.id === entry ? 0 : -1}
            data-row={part.id}
          >
            <i class={{ folded: part.folded }} aria-hidden="true"></i>
            <span class="name" id="{uid}-{n}-name">{part.title}</span>
            <button class="more" data-control="sign" data-do="more" tabindex="-1" aria-label={W.menuOf(part.title)} title={W.more} onclick={(e) => menuBySign(e, { key: part.id, part, project: null })}><Sign name="menu" /></button>
            {#if part.folded && groupNumbers}<span class="numbers" id="{uid}-{n}-numbers">{@render groupNumbers(part.group, part.projects)}</span>{/if}
            <span class="count" aria-hidden="true">{part.projects.length}</span>
          </div>
          {#if !part.folded}
            <div role="group" aria-label={part.title}>{@render lines(part, n)}</div>
          {/if}
        </div>
      {/if}
    {/each}
  </div>
</section>

{#if menu && items.length}
  {#key menu}<Menu at={menu} label={W.menuOf(menu.row.project?.name ?? menu.row.part.title)} {items} {choose} close={() => menu && closeMenu()} />{/key}
{/if}
{#if ask?.is === "rename"}
  {@render renaming(ask.group)}
{:else if ask && asked}
  {#if ask.is === "group"}
    <ToGroup project={asked} {groups} act={(group) => host.setGroup(asked.id, group)} close={closeAsk} />
  {:else}
    <Remove project={asked} goesWith={() => host.goesWith(asked.id)} act={() => host.remove(asked.id)} close={closeAsk} />
  {/if}
{/if}

<style>
  /* The colours of the window by their names, and the same ones here in case it has none. A name that
     begins with --f-projects- is of the look: theme/looks/panels/projects/README.md. What stands
     after it is what the two older looks draw. */
  .projects {
    --s: var(--soft, light-dark(#616161, #a6a6a6));
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    background: var(--f-projects-ground, var(--side, light-dark(#f8f8f8, #181818)));
    color: var(--on-side, var(--text, light-dark(#3b3b3b, #cccccc)));
    font-size: var(--f-projects-letters, 13px);
    line-height: var(--f-projects-line, 18px);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--control-space);
    padding: var(--f-projects-head, 8px 8px 6px);
    border-bottom: var(--f-projects-head-line, 0 none);
  }

  .field {
    position: relative;
    display: flex;
    flex: 1;
    min-width: 0;
  }

  .glass {
    position: absolute;
    inset: 0 auto 0 var(--f-projects-glass-space, 10px);
    display: var(--f-projects-glass, none);
    align-items: center;
    color: var(--field-hint, light-dark(#767676, #989898));
    pointer-events: none;
  }

  input {
    flex: 1;
    min-width: 0;
    height: var(--f-projects-field, 26px);
    padding: var(--f-projects-field-pad, 2px 8px);
    border: var(--f-projects-field-line, 1px solid var(--field-line, light-dark(#cecece, #3c3c3c)));
    border-bottom-color: var(--f-projects-field-under, var(--field-line, light-dark(#cecece, #3c3c3c)));
    border-radius: var(--f-projects-field-corner, 6px);
    corner-shape: var(--f-projects-curve, round);
    background: var(--f-projects-field-ground, var(--field, light-dark(#ffffff, #313131)));
    color: var(--on-field, inherit);
    font: inherit;
  }

  input::placeholder {
    color: var(--field-hint, light-dark(#767676, #989898));
    opacity: 1;
  }

  input:focus-visible {
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: -1px;
  }

  p {
    margin: 0;
    padding: 0 12px 6px;
    overflow-wrap: anywhere;
  }

  p:empty {
    display: none;
  }

  .soft {
    color: var(--s);
  }

  p[role="alert"] {
    color: var(--bad, light-dark(#b01011, #f88070));
  }

  /* The list keeps at least the rest, also when much waits. */
  .above {
    display: flex;
    flex: 0 1 auto;
    flex-direction: column;
    min-height: 0;
    max-height: 60%;
  }

  .list {
    flex: 1;
    min-height: 0;
    padding: 0 var(--f-projects-side, 0) 8px;
    overflow-x: hidden;
    overflow-y: auto;
    scrollbar-color: var(--f-projects-scroll, inherit);
    outline: none;
    container-type: inline-size;
  }

  .title {
    display: flex;
    gap: var(--f-projects-title-gap, 0);
    margin: 0;
    padding: var(--f-projects-title, 8px 12px 3px);
    color: var(--f-projects-title-ink, var(--s));
    font-family: var(--f-projects-title-family, inherit);
    font-size: var(--f-projects-title-letters, 12px);
    font-weight: 600;
    letter-spacing: var(--f-projects-title-space, normal);
    text-transform: var(--f-projects-title-case, none);
  }

  /* How many stand in it: drawn, and in no text. */
  .title::after {
    display: var(--f-projects-title-many, none);
    margin-left: var(--f-projects-title-many-place, 0);
    color: var(--s);
    font-family: var(--f-projects-count-family, inherit);
    font-weight: 400;
    content: var(--f-projects-title-many-before, "") attr(data-many) / "";
  }

  .row {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--f-projects-row-gap, 6px);
    min-height: var(--f-projects-row, 26px);
    padding: var(--f-projects-row-pad, 0 10px 0 12px);
    border-radius: var(--f-projects-row-corner, 0);
    corner-shape: var(--f-projects-curve, round);
    font-size: var(--f-projects-row-letters, inherit);
    cursor: pointer;
    user-select: none;
  }

  .row + .row {
    margin-top: var(--f-projects-row-space, 0);
  }

  .row.inner {
    padding-left: var(--f-projects-row-inner, 26px);
  }

  /* The first letter of the project on its own colour. */
  .chip {
    flex: none;
    display: var(--f-projects-chip, none);
    place-items: center;
    width: var(--f-projects-chip-size, 18px);
    height: var(--f-projects-chip-size, 18px);
    border-radius: var(--f-projects-chip-corner, 5px);
    corner-shape: var(--f-projects-curve, round);
    background: var(--p, transparent);
    color: var(--p-on, inherit);
    font-size: var(--f-projects-chip-letters, 11px);
    font-weight: 700;
    line-height: 1;
  }

  /* Drawn, and in no text: the name stands beside it. */
  .chip::before {
    content: attr(data-letter) / "";
  }

  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* When there is less room the name gives way, and the numbers stay whole. */
  .numbers,
  .sessions,
  .count {
    flex: none;
  }

  .numbers:empty {
    display: none;
  }

  .sessions {
    display: var(--f-projects-sessions, none);
  }

  .sessions,
  .count {
    min-width: var(--f-projects-count-width, 0);
    color: var(--s);
    font-family: var(--f-projects-count-family, inherit);
    font-size: var(--f-projects-count-letters, inherit);
    font-weight: 400;
    font-variant-numeric: var(--f-projects-count-digits, normal);
    text-align: var(--f-projects-count-side, start);
  }

  /* In a narrow list the name needs the room more: first the gaps give way, then the count. At the
     usual width of the left panel, 240 with the space and the bar for scrolling, the count is seen. */
  @container (max-width: 185px) {
    .sessions {
      display: none;
    }
  }

  @container (max-width: 230px) {
    .row {
      gap: var(--f-projects-narrow-gap, var(--f-projects-row-gap, 6px));
    }

    .row.inner {
      padding-left: var(--f-projects-narrow-inner, var(--f-projects-row-inner, 26px));
    }
  }

  /* On its ground the soft words are not read in every look. */
  .front .sessions {
    color: inherit;
  }

  .group {
    margin-top: var(--f-projects-group-space, 4px);
    padding: var(--f-projects-group-pad, 0 10px 0 8px);
    color: var(--f-projects-group-ink, inherit);
    font-weight: 600;
  }

  .group .name {
    font-family: var(--f-projects-title-family, inherit);
    font-size: var(--f-projects-title-letters, inherit);
    letter-spacing: var(--f-projects-title-space, normal);
    text-transform: var(--f-projects-title-case, none);
  }

  /* As on a row, and far enough from the count not to be read with it. */
  .group .numbers {
    margin-right: var(--f-projects-group-numbers, 8px);
    font-weight: 400;
  }

  .group i {
    flex: none;
    width: 12px;
    height: 12px;
  }

  .group i::before {
    display: block;
    width: 5px;
    height: 5px;
    margin: 2px 0 0 3px;
    border: solid;
    border-width: 0 1.5px 1.5px 0;
    content: "";
    rotate: 45deg;
  }

  .group i.folded::before {
    margin: 3px 0 0 1px;
    rotate: -45deg;
  }

  /* One sign, and only on the row that is looked at. It stands before the numbers, so that they
     do not move. */
  .more {
    display: none;
  }

  .row:is(:hover, :focus-visible, .asked) .more {
    display: inline-flex;
  }

  .row:is(:hover, .asked) {
    background: var(--hover, light-dark(#f2f2f2, #2a2d2e));
  }

  /* In front: a bar, stronger letters and another ground. */
  .row.front {
    background: var(--chosen, light-dark(#e4e6f1, #37373d));
    color: var(--on-chosen, light-dark(#3b3b3b, #cccccc));
    font-weight: 600;
  }

  .row.front::before {
    display: var(--f-projects-bar, block);
    position: absolute;
    inset: var(--f-projects-bar-place, 3px auto 3px 2px);
    width: var(--f-projects-bar-width, 3px);
    border-radius: var(--f-projects-bar-corner, 2px);
    background: var(--f-projects-bar-ink, var(--accent, light-dark(#005fb8, #4daafc)));
    content: "";
  }

  .row:focus-visible {
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: -2px;
  }
</style>
