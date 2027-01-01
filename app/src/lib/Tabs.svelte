<!-- The row at the top: the two pages of the window as signs, then the projects. Those of a group
  stand behind its name and fold into it. What stands where is counted in groups.ts. -->
<script lang="ts">
  import { colourOf, numbersOf, projectColour, ProjectNumbers } from "desk-overview-panel";
  import { tick } from "svelte";
  import { inForce } from "../../../panels/keys/src/force.svelte";
  import Menu, { type Item } from "../../../panels/projects/src/Menu.svelte";
  import Rename from "../../../panels/projects/src/Rename.svelte";
  import ToGroup from "../../../panels/projects/src/ToGroup.svelte";
  import { W as I } from "../../../panels/ideas/src/words";
  import { W } from "../../../panels/projects/src/words";
  import Sign from "../../../theme/signs/Sign.svelte";
  import AllowedMark from "./AllowedMark.svelte";
  import type { Project } from "./desk";
  import { type Box, drop, dropGroup, hiddenIn, isOver, moveGroup, outOf, type Part, projectsWords, step } from "./groups";
  import { held } from "./held";
  import { colourNumber, firstLetter, look as chosenLook } from "./look.svelte";
  import { waitsInProject } from "./marks";
  import { P } from "./pageWords";
  import { room } from "./room.svelte";
  import RowEnd from "./RowEnd.svelte";

  /** The names of all groups stay in sight while they take no more of the row than this. */
  const MOST = 0.65;

  let nav: HTMLElement;
  let row: HTMLElement;
  let tight = $state(false);
  /** Which projects are out of sight, also those of a folded group whose name is. One that is cut at
   * the left counts: its last letters would stand beside the first tab and say nothing. */
  let out = $state.raw<{ left: number[]; right: number[] }>({ left: [], right: [] });
  /** The tabs that would be seen in part under the name of a group, or before the first one. */
  let cut = $state.raw<number[]>([]);
  /** The names that stay in sight while the tabs move under them: how far from the two ends. */
  let stays = $state.raw<ReadonlyMap<string, { left: number; right: number }>>(new Map());
  /** The name of a group that was pressed with the mouse. Until the mouse leaves the row it stays under it,
   * also when the row becomes shorter or longer: so the next press is on the same name. `end`: whether the
   * left end of the row was there. */
  let pinned = $state.raw<{ group: string; left: number; end: boolean } | null>(null);
  /** So much empty room after the last tab that the row can stay where it is for that. */
  let spare = $state(0);
  /** The same for a row that has come to its end and stops where a tab begins. */
  let tail = $state(0);
  /** How far the first tab goes to the right, to stand over the edge of what is in front. */
  let lead = $state(0);
  type What = { id: number } | { group: string };
  /** What the mouse took, where it stood in the row then, and the order of that time. */
  let pressed: { what: What; left: number; right: number; tabs: number[]; group: string } | null = null;
  let dragged = $state.raw<What | null>(null);
  let menu = $state.raw<{ what: What; x: number; y: number } | null>(null);
  let asking = $state.raw<{ move: Project } | { rename: string } | null>(null);

  interface InRow {
    key: string | number;
    part: Part<Project>;
    /** Null: the name of the group. */
    project: Project | null;
    last: boolean;
  }
  // One list, so that a tab stays the same one when it goes into a group or out of it.
  const all = $derived(
    room.row.flatMap((part): InRow[] => [
      ...(part.group ? [{ key: `group ${part.group}`, part, project: null, last: false }] : []),
      ...part.shown.map((project, n) => ({ key: project.id, part, project, last: n === part.shown.length - 1 })),
    ]),
  );
  const isDragged = (what: What) => !!dragged && ("id" in dragged ? "id" in what && what.id === dragged.id : "group" in what && what.group === dragged.group);

  const partAt = (e: HTMLElement) => room.row.find((part) => part.group && part.group === e.dataset.group);
  /** Everything in the row, in its order. */
  const things = () => [...row.querySelectorAll<HTMLElement>("[data-tab], [data-group]")];

  function look() {
    if (!row) return;
    const inRow = things();
    const [bar, between] = [getComputedStyle(nav), parseFloat(getComputedStyle(row).columnGap) || 0];
    const before = parseFloat(getComputedStyle(row.parentElement!).paddingLeft);
    const spaces = parseFloat(bar.paddingLeft) + parseFloat(bar.paddingRight) + before;
    const others = [...nav.querySelectorAll<HTMLElement>(".turn, .fixed, .add")].reduce((sum, e) => sum + e.offsetWidth, spaces);
    const wide = inRow.reduce((sum, e) => sum + e.offsetWidth + between, -between);
    const free = nav.clientWidth - others - Math.max(0, wide);
    tight = inRow.length > 0 && (free < 0 || (!!pinned && tight));
    const [from, edge] = [parseFloat(bar.getPropertyValue("--f-bar-lead")), room.narrow ? null : document.getElementById("edge")];
    const fixed = nav.querySelector(".fixed")!.getBoundingClientRect().right + before;
    if (!pinned) lead = edge && !Number.isNaN(from) ? Math.max(0, Math.min(free, edge.getBoundingClientRect().right + from - fixed)) : 0;
    keepInSight(inRow, between);
    if (pinned) keepUnder(inRow, pinned);
    count(inRow);
    clearTimeout(resting);
    resting = setTimeout(() => {
      resting = undefined;
      if (settle()) row?.setAttribute("data-rests", "");
    }, REST);
    row?.removeAttribute("data-rests");
  }

  /** So long after its last movement the row is at rest. */
  const REST = 120;
  let resting: ReturnType<typeof setTimeout> | undefined;
  /** The mouse is over the row: nothing moves under it but what it moves itself. */
  let over = false;
  let scrolled = false;
  /** Where the row was at rest last. */
  let stood = 0;

  /** The row stops where a tab begins. One that lies in part under the name of a group is not drawn, and
   * its place would look as if a tab were missing. It goes on the way it was going, so that a wheel with
   * small steps comes to the end too. `true`: it stays where it is. */
  function settle(): boolean {
    if (!row || !tight || pinned || pressed || (over && !scrolled)) return true;
    const [on, byHand] = [row.scrollLeft >= stood, scrolled];
    scrolled = false;
    const inRow = things();
    const places = inRow.map((e) => e.getBoundingClientRect());
    const whole = row.getBoundingClientRect();
    const kept = inRow.map((e) => !!e.dataset.group && stays.has(e.dataset.group));
    const from = (n: number) => Math.max(whole.left, ...places.filter((_, i) => i < n && kept[i]).map((p) => p.right));
    const to = (n: number) => Math.min(whole.right, ...places.filter((_, i) => i > n && kept[i]).map((p) => p.left));
    const n = places.findIndex((p, i) => inRow[i]!.dataset.tab !== undefined && p.left < from(i) - 4 && p.right > from(i) + 4);
    if (n >= 0) {
      const back = from(n) - places[n]!.left;
      // The tab in front goes out of sight only when the row is moved by hand.
      const front = inRow.findIndex((e) => e.dataset.tab === `${room.front}`);
      const pushed = !byHand && front > n && places[front]!.right <= to(front) + 1 && places[front]!.right + back > to(front) + 1;
      const by = on || pushed ? places[n]!.right + (parseFloat(getComputedStyle(row).columnGap) || 0) - from(n) : -back;
      const free = row.scrollWidth - row.clientWidth - row.scrollLeft;
      if (by > free) tail += Math.ceil(by - free);
      void tick().then(() => {
        row.scrollLeft += by;
        stood = row.scrollLeft;
        look();
      });
      return false;
    }
    if (tail && row.scrollLeft + row.clientWidth <= row.scrollWidth - tail) tail = 0;
    stood = row.scrollLeft;
    return true;
  }

  function leave() {
    over = false;
    letGo();
    look();
  }

  function keepUnder(inRow: HTMLElement[], { group, left }: { group: string; left: number }) {
    const name = inRow.find((e) => e.dataset.group === group);
    const by = () => Math.round((name?.getBoundingClientRect().left ?? left) - left);
    if (!by()) return;
    row.scrollLeft += by();
    // The row is at its end already: some room more, and once more when it is there.
    if (by() > 0) spare += by();
  }

  const letGo = () => ((pinned = null), (spare = 0));
  $effect(() => {
    void room.front;
    letGo();
  });

  /** All the names, or in a short row the one of the project in front, if both have room. */
  function keepInSight(inRow: HTMLElement[], between: number) {
    const names = inRow.filter((e) => e.dataset.group);
    let kept = tight ? names : [];
    if (kept.reduce((sum, e) => sum + e.offsetWidth + between, 0) > MOST * row.clientWidth) {
      const front = inRow.find((e) => e.dataset.tab === `${room.front}`);
      const its = names.find((e) => partAt(e)?.shown.some((p) => p.id === room.front));
      kept = its && front && its.offsetWidth + between + front.offsetWidth <= row.clientWidth ? [its] : [];
    }
    const wide = kept.map((e) => e.offsetWidth + between);
    const sum = (some: number[]) => some.reduce((a, b) => a + b, 0);
    const now = new Map(kept.map((e, n) => [e.dataset.group!, { left: sum(wide.slice(0, n)), right: sum(wide.slice(n + 1)) }]));
    if (JSON.stringify([...now]) !== JSON.stringify([...stays])) stays = now;
  }

  function count(inRow: HTMLElement[]) {
    const [left, right, hidden] = [[], [], []] as [number[], number[], number[]];
    if (tight) {
      const [whole, places] = [row.getBoundingClientRect(), inRow.map((e) => e.getBoundingClientRect())];
      const kept = inRow.map((e) => !!e.dataset.group && stays.has(e.dataset.group));
      inRow.forEach((e, n) => {
        if (kept[n]) return;
        const place = places[n]!;
        const from = Math.max(whole.left, ...places.filter((_, i) => i < n && kept[i]).map((p) => p.right));
        const to = Math.min(whole.right, ...places.filter((_, i) => i > n && kept[i]).map((p) => p.left));
        const id = e.dataset.tab === undefined ? null : Number(e.dataset.tab);
        const ids = id === null ? hiddenIn(partAt(e) ?? { group: "", folded: false, projects: [], shown: [] }) : [id];
        // What says that somebody waits stands at the right end of a tab, and of a name.
        const needed = id === null || ids.some(waitsInProject);
        if (place.left < from - 4) left.push(...ids);
        else if (place.left + place.width / (needed ? 1 : 2) > to + (needed ? (id === null ? 4 : 28) : 0)) right.push(...ids);
        else if (place.right <= to + 4 || to === whole.right) return;
        else right.push(...ids);
        if (id !== null && (place.left < from - 4 || to < whole.right)) hidden.push(id);
      });
    }
    if (`${left}|${right}` !== `${out.left}|${out.right}`) out = { left, right };
    if (`${hidden}` !== `${cut}`) cut = hidden;
  }

  // The window can change its size, and a tab is as wide as its name and its numbers.
  const sizes = new ResizeObserver(look);
  const sized = (tab: HTMLElement) => {
    sizes.observe(tab);
    return () => sizes.unobserve(tab);
  };
  $effect(() => {
    void [all, tight, stays, pinned, spare, chosenLook.colours, room.front, room.row.some((part) => part.projects.some((p) => waitsInProject(p.id)))];
    void tick().then(look);
  });
  // The left panel comes and goes, and its border is dragged.
  $effect(() => {
    if (!room.edgeSeen) return void tick().then(look);
    let edge: HTMLElement | null = null;
    void tick().then(() => (edge = document.getElementById("edge")) && sizes.observe(edge));
    return () => edge && sizes.unobserve(edge);
  });

  // The tab in front is always in sight, also after Ctrl+Tab and Ctrl+K, and
  // when another form of the buttons leaves another room for it.
  $effect(() => {
    void [tight, stays, chosenLook.forms];
    const front = room.front;
    if (pinned) return;
    void tick().then(() => row?.querySelector(`[data-tab="${front}"]`)?.scrollIntoView({ block: "nearest", inline: "nearest" }));
  });

  /** The nearest one that waits there is shown; without one the row only moves. */
  function toward(side: "left" | "right") {
    letGo();
    scrolled = true;
    const all = out[side].filter(waitsInProject);
    const id = side === "left" ? all.at(-1) : all[0];
    if (id !== undefined) return room.show(id);
    row.scrollBy({ left: (side === "left" ? -0.8 : 0.8) * row.clientWidth });
  }

  function press(e: PointerEvent & { currentTarget: HTMLElement }, what: What) {
    if (e.button !== 0) return;
    const { left, right } = e.currentTarget.parentElement!.getBoundingClientRect();
    const group = "group" in what ? what.group : (room.open.find((p) => p.id === what.id)?.group ?? "");
    pressed = { what, left: left + row.scrollLeft, right: right + row.scrollLeft, tabs: room.tabs, group };
  }

  /** What is seen of the row. A tab that lies under the name of a group is not. */
  const boxes = (): Box[] =>
    things()
      .filter((e) => e.dataset.group || !cut.includes(Number(e.dataset.tab)))
      .map((e) => {
        const { left, right } = e.getBoundingClientRect();
        return { left, right, ...(e.dataset.group ? { group: e.dataset.group } : { id: Number(e.dataset.tab) }) };
      });

  function move(e: PointerEvent) {
    if (!pressed) return;
    // It was let go where the page did not hear it.
    if (!e.buttons) return release();
    const [x, { what, tabs, group }] = [e.clientX, pressed];
    // Over the place that it was taken from nothing changes: a hand that shakes does not carry anything.
    const there = isOver({ left: pressed.left - row.scrollLeft, right: pressed.right - row.scrollLeft }, x);
    if (dragged === null) {
      if (there) return;
      dragged = what;
      // The row holds the pointer, not the tab: the tab changes its place on the page.
      row.setPointerCapture(e.pointerId);
    }
    if (there) return room.placeBack(tabs);
    if ("group" in what) return room.placeAll(moveGroup(room.row, what.group, dropGroup(room.row, boxes(), what.group, x)));
    const to = drop(room.row, boxes(), what.id, x, group);
    if (to) room.place(what.id, to);
  }

  function release() {
    if (!pressed) return;
    pressed = null;
    look();
    if (dragged === null) return;
    dragged = null;
    void room.keepPlace();
  }

  async function keys(e: KeyboardEvent, what: What) {
    const by = ({ "tabs.left": -1, "tabs.right": 1 } as const)[inForce.find(e, "tabs") ?? ""];
    if (!by) return;
    e.preventDefault();
    if ("group" in what) room.placeAll(moveGroup(room.row, what.group, room.row.findIndex((part) => part.group === what.group) + by));
    else room.place(what.id, step(room.row, what.id, by));
    const kept = room.keepPlace();
    // A tab that the row puts in another place loses the keyboard.
    await tick();
    focus(what);
    await kept;
  }

  const focus = (what: What) =>
    things()
      .find((e) => ("group" in what ? e.dataset.group === what.group : e.dataset.tab === `${what.id}`))
      ?.querySelector("button")
      ?.focus();

  function openMenu(e: MouseEvent & { currentTarget: HTMLElement }, what: What) {
    e.preventDefault();
    const { left, bottom } = e.currentTarget.getBoundingClientRect();
    menu = { what, ...(e.button === 2 ? { x: e.clientX, y: e.clientY } : { x: left, y: bottom + 2 }) };
  }

  const nameOf = (id: number) => room.open.find((p) => p.id === id)?.name ?? "";
  const items = $derived.by((): Item[] => {
    if (!menu) return [];
    const { what } = menu;
    if ("group" in what) return [{ id: "fold", words: room.edge.row.includes(what.group) ? W.unfold : W.fold }, { id: "rename", words: W.rename }];
    const inGroup = !!room.open.find((p) => p.id === what.id)?.group;
    return [{ id: "move", words: W.toGroup }, ...(inGroup ? [{ id: "out", words: W.outOfGroup }] : []), { id: "ideas", words: I.page }, { id: "close", words: P.tabs.close }];
  });

  function choose(what: What, id: string) {
    menu = null;
    if ("group" in what) {
      if (id === "fold") turn(what.group);
      else asking = { rename: what.group };
    } else if (id === "close") room.close(what.id);
    else if (id === "ideas") room.toIdeas(what.id);
    else if (id === "out") void takeOut(what.id);
    else asking = { move: room.open.find((p) => p.id === what.id)! };
  }

  /** It stands after its group then, and not where it once was. */
  function takeOut(id: number) {
    room.place(id, outOf(room.row, id));
    return room.keepPlace();
  }

  const turn = (group: string) => room.foldInRow(group, !room.edge.row.includes(group));

  function pressName(e: MouseEvent & { currentTarget: HTMLElement }, group: string) {
    // By the keyboard there is no pointer that must stay on it.
    if (e.detail && pinned?.group !== group) pinned = { group, left: e.currentTarget.parentElement!.getBoundingClientRect().left, end: pinned?.end ?? tight };
    turn(group);
  }

  function wheel(e: WheelEvent) {
    letGo();
    scrolled = true;
    if (!e.deltaX) row.scrollLeft += e.deltaY;
  }

  const groups = $derived(room.groups.filter(Boolean));
  const sum = (group: string) => stays.get(group);
  /** So much of the row lies under the names that stay: a tab is brought beside them, not under them. */
  function margins(n: number) {
    const own = (some: InRow[]) => some.filter((one) => !one.project && stays.has(one.part.group)).map((one) => one.part.group);
    const [before, after] = [own(all.slice(0, n)).at(-1), own(all.slice(n + 1))[0]];
    return { before: before === undefined ? null : before, after: after === undefined ? null : after };
  }
  function marginsOf(n: number): string | undefined {
    const { before, after } = margins(n);
    if (before === null && after === null) return undefined;
    const width = (group: string) => row?.querySelector<HTMLElement>(`[data-group="${CSS.escape(group)}"]`)?.offsetWidth ?? 0;
    const left = before === null ? 0 : sum(before)!.left + width(before);
    const right = after === null ? 0 : sum(after)!.right + width(after);
    return `0 ${right}px 0 ${left}px`;
  }
</script>

<svelte:window onpointermove={move} onpointerup={release} onpointercancel={release} />

<nav bind:this={nav} onpointerenter={() => (over = true)} onpointerleave={leave} {@attach sized} {@attach held("[data-tab], [data-group]")}>
  {#if room.ready && !room.shut}
    <div class="turn system">
      <button
        class={["system-sign", { on: room.edgeSeen }]}
        data-system
        data-do="edge"
        aria-label={P.projects}
        aria-pressed={room.edgeSeen}
        aria-controls={room.edgeSeen ? "edge" : undefined}
        aria-keyshortcuts={inForce.keys.aria("window.edge")}
        title={inForce.keys.title("window.edge", P.tabs.edge(room.edgeSeen))}
        onclick={() => room.turnEdge()}><Sign name="projects" size={22} /></button
      >
    </div>
  {/if}
  <div class="tabs" role="tablist" aria-label={P.tabs.open}>
  <div class="fixed system" role="presentation">
    <button
      class={["system-sign", { on: room.front === null }]}
      role="tab"
      id="tab-overview"
      aria-label={P.overview}
      aria-selected={room.front === null}
      aria-controls="front"
      aria-keyshortcuts={inForce.keys.aria("window.overview")}
      title={inForce.keys.title("window.overview")}
      onclick={() => room.toOverview()}><Sign name="overview" size={22} /></button
    >
  </div>
  <div class="fits" role="presentation" style:margin-left={lead ? `${lead}px` : undefined}>
  {#if pinned ? pinned.end : tight}<RowEnd side="left" hidden={out.left.length} waits={out.left.filter(waitsInProject).length} press={() => toward("left")} />{/if}
  <div
    class="row"
    role="presentation"
    bind:this={row}
    onscroll={look}
    onwheel={wheel}
  >
    {#each all as { key, part, project: p, last }, n (key)}
      {#if !p}
        {const hidden = $derived(hiddenIn(part))}
        {const what = $derived({ group: part.group })}
        <div
          class={["group", { held: part.shown.length, dragged: isDragged(what), stays: stays.has(part.group) }]}
          role="presentation"
          data-group={part.group}
          data-count={part.projects.length}
          style:left={stays.has(part.group) ? `${sum(part.group)!.left}px` : undefined}
          style:right={stays.has(part.group) ? `${sum(part.group)!.right}px` : undefined}
          {@attach sized}
        >
          <button
            class="fold"
            data-unfold
            aria-expanded={!part.folded}
            title={P.tabs.fold(part.group, projectsWords(part.projects.length), part.folded)}
            onpointerdown={(e) => press(e, what)}
            onclick={(e) => pressName(e, part.group)}
            onkeydown={(e) => keys(e, what)}
            oncontextmenu={(e) => openMenu(e, what)}
          >
            <span class="plate"><Sign name={part.folded ? "right" : "down"} size={12} /><span class="text">{part.group}</span><span class="of">{#if numbersOf(hidden).words}<ProjectNumbers projects={hidden} />{:else}{part.projects.length}{/if}</span>{#if room.projects.some((p) => hidden.includes(p.id) && p.sessions.some(room.allowsAll))}<AllowedMark />{/if}</span>
          </button>
        </div>
      {:else}
      {const what = $derived({ id: p.id })}
      <div
        class={["tab", { front: p.id === room.front, dragged: isDragged(what), cut: cut.includes(p.id) && !isDragged(what), held: p.group, last }]}
        role="presentation"
        data-tab={p.id}
        data-colour={projectColour(p.id)}
        data-project-colour={colourNumber(p.id)}
        style:border-top-color={projectColour(p.id) && colourOf(projectColour(p.id))}
        style:scroll-margin={marginsOf(n)}
        {@attach sized}
      >
        <!-- In a row that can be scrolled the browser takes a press of the middle button for itself. -->
        <button
          class="name"
          role="tab"
          id={`tab-${p.id}`}
          aria-selected={p.id === room.front}
          aria-controls="front"
          title={p.group ? `${P.tabs.group(p.group)}\n${p.folder}` : p.folder}
          onpointerdown={(e) => press(e, what)}
          onclick={() => room.show(p.id)}
          onmousedown={(e) => e.button === 1 && e.preventDefault()}
          onauxclick={(e) => e.button === 1 && e.detail < 2 && room.close(p.id)}
          onkeydown={(e) => keys(e, what)}
          oncontextmenu={(e) => openMenu(e, what)}
        >
          <span class="chip" data-letter={firstLetter(p.name)}></span>
          <span class="text" data-name={p.name}>{p.name}</span>
          {#if p.sessions.some(room.allowsAll)}<AllowedMark />{/if}
          <ProjectNumbers project={p.id} />
        </button>
        <!-- After it the next tab may stand under the mouse: the second press of two closes nothing. -->
        <button
          class="close"
          data-control="sign"
          data-do="close-project"
          aria-label={P.tabs.closeOf(p.name)}
          title={P.tabs.closeOf(p.name)}
          onclick={(e) => e.detail < 2 && room.close(p.id)}><Sign name="close" /></button
        >
      </div>
      {/if}
    {/each}
    {#if spare + tail}<i class="spare" style:width={`${spare + tail}px`}></i>{/if}
  </div>
  {#if tight}<RowEnd side="right" hidden={out.right.length} waits={out.right.filter(waitsInProject).length} press={() => toward("right")} />{/if}
  </div>
  </div>
  {#if !room.shut}
    <div class="add"><button data-control="sign" data-do="add-project" aria-label={P.addProject} title={P.addProject} onclick={() => room.add()}><Sign name="add" /></button></div>
  {/if}
</nav>
{#if menu}
  {const what = $derived(menu.what)}
  <Menu at={menu} label={"group" in what ? P.tabs.group(what.group) : P.tabs.tab(nameOf(what.id))} {items} choose={(id) => choose(what, id)} close={() => (menu = null)} />
{/if}
{#if asking && "move" in asking}
  {const p = $derived(asking.move)}
  <ToGroup project={{ name: p.name, group: p.group || null }} {groups} act={(group) => room.setGroup(p.id, group ?? "")} close={() => (asking = null)} />
{:else if asking}
  {const group = $derived(asking.rename)}
  <Rename {group} {groups} act={(to) => room.renameGroup(group, to)} close={() => (asking = null)} />
{/if}

<style>
  nav {
    display: flex;
    min-width: 0;
    padding: var(--f-bar-space);
    background: var(--f-bar-ground);
    color: var(--on-bar);
    --control-ink: var(--on-bar-soft);
    --control-ink-over: var(--on-bar);
    border-bottom: var(--f-bar-line);
    user-select: none;
  }
  .tabs,
  .fits {
    min-width: 0;
    display: flex;
  }
  .row {
    gap: var(--f-tab-gap);
  }
  .fits {
    padding-left: 8px;
  }
  .row {
    /* The tabs measure their place from here. */
    position: relative;
    min-width: 0;
    display: flex;
    overflow-x: auto;
    scrollbar-width: none;
  }
  /* The keyboard still finds it, and brings it in sight. */
  .cut:not(:focus-within) {
    opacity: 0;
    pointer-events: none;
  }
  [role="tab"] {
    border: 0;
    background: none;
    color: inherit;
    cursor: pointer;
  }
  [role="tab"]:focus-visible {
    outline-offset: -3px;
  }
  .group,
  .tab {
    position: relative;
    flex: none;
    height: var(--f-tab-height);
    color: var(--on-bar-soft);
    border-bottom: var(--f-tab-under) solid transparent;
    border-radius: var(--f-tab-corner);
    corner-shape: var(--f-curve);
  }
  /* The two pages of the window, on a ground of their own: they are no projects. Two boxes beside
     each other that look like one. */
  .system {
    flex: none;
    display: flex;
    align-items: center;
    height: var(--f-tab-height);
    padding: 0 5px 0 1px;
    background: var(--f-system-ground);
    border: var(--f-system-line);
    border-width: var(--f-system-edges);
    border-left-width: 0;
    border-radius: 0 var(--f-system-corner) var(--f-system-corner) 0;
  }
  .turn {
    padding: 0 1px 0 5px;
    border-left-width: var(--f-system-first);
    border-right-width: 0;
    border-radius: var(--f-system-corner) 0 0 var(--f-system-corner);
  }
  .system-sign {
    display: grid;
    place-items: center;
    width: 36px;
    height: 30px;
    padding: 0;
    border: 0;
    border-radius: 7px;
    background: none;
    color: var(--accent);
    cursor: pointer;
  }
  .system-sign:hover {
    background: color-mix(in srgb, var(--accent) 18%, transparent);
  }
  .turn > .on {
    box-shadow: inset 0 0 0 1.5px var(--accent);
  }
  .fixed > .on,
  .fixed > .on:hover {
    background: var(--accent);
    color: var(--on-accent);
  }
  .tab {
    display: flex;
    max-width: 260px;
    border-top: var(--f-tab-state) solid transparent;
    border-left: var(--f-bar-line-of-parts);
    background: var(--f-tab-ground);
  }
  .tab:hover {
    background: var(--f-tab-over);
    color: var(--on-bar);
  }
  /* Lighter than the row where one under the mouse is darker, and with a line. */
  .tab.front,
  .tab.front:hover {
    color: var(--f-tab-front-ink);
    border-bottom-color: var(--bar-mark);
    background: var(--f-tab-front);
    box-shadow: var(--f-tab-front-mark);
  }
  /* Where the tab in front runs into what is under it: two small curves at its foot. */
  .tab.front::before,
  .tab.front::after {
    content: "";
    display: var(--f-tab-feet);
    position: absolute;
    bottom: 0;
    width: 10px;
    height: 10px;
  }
  .tab.front::before {
    right: 100%;
    background: radial-gradient(circle at 0 0, #0000 9.5px, var(--tab-front) 10px);
  }
  .tab.front::after {
    left: 100%;
    background: radial-gradient(circle at 100% 0, #0000 9.5px, var(--tab-front) 10px);
  }
  .dragged,
  .dragged:hover {
    background: var(--chosen);
  }
  /* The name of a group has no colour of its own: the colours are those of the projects. */
  .group {
    display: flex;
    font: var(--f-group-letters);
  }
  .stays {
    position: sticky;
    z-index: 1;
  }
  .fold {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 5px;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    white-space: nowrap;
    cursor: pointer;
  }
  .fold:focus-visible {
    outline-offset: -3px;
  }
  .plate {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 9px 0 6px;
    border-radius: 7px;
    background: var(--chosen);
    color: var(--on-chosen);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--on-bar-soft) 30%, transparent);
  }
  .fold:hover .plate {
    box-shadow: inset 0 0 0 1px var(--on-bar-soft);
  }
  .plate .text {
    max-width: 180px;
  }
  /* How many projects, or in a folded group whether one waits or works. A place of one width, so that
     nothing moves when that changes; with both the one that waits is shown, and the hint has both. */
  .of {
    display: flex;
    justify-content: center;
    min-width: 32px;
    margin: 0 -5px 0 -4px;
    font-weight: 400;
  }
  .of > :global(.numbers:has(.waits) > .works) {
    display: none;
  }
  /* One line at the foot holds a group together with its tabs. The tab in front has its own. */
  .held > :first-child::after {
    content: "";
    position: absolute;
    left: 0;
    right: calc(-1 * var(--f-tab-gap));
    bottom: calc(-1 * var(--f-tab-under));
    height: 2px;
    background: color-mix(in srgb, var(--on-bar-soft) 60%, transparent);
    pointer-events: none;
  }
  .group.held > :first-child::after {
    left: 5px;
  }
  .held.last > :first-child::after {
    right: 8px;
  }
  .tab.front.held > :first-child::after {
    content: none;
  }
  .name {
    min-width: 0;
    padding: 0 4px 0 var(--f-tab-pad);
    display: flex;
    align-items: center;
    gap: 7px;
  }
  .text {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tab.front .text,
  .tab .text::after {
    font: var(--f-tab-front-letters);
  }
  /* The room that it takes in front: a press on a tab moves none. */
  .tab .text::after {
    content: attr(data-name) / "";
    display: block;
    height: 0;
    overflow: hidden;
    visibility: hidden;
  }
  .chip {
    flex: none;
    display: var(--f-chip);
    place-items: center;
    width: var(--f-chip-size);
    height: var(--f-chip-size);
    border-radius: var(--f-chip-corner);
    background: var(--p);
    color: var(--p-on);
    font: var(--f-chip-letters);
  }
  /* Drawn, and in no text: the name stands beside it. */
  .chip::before {
    content: attr(data-letter) / "";
  }
  .close {
    align-self: center;
    margin: 0 6px 0 2px;
  }
  /* On the darker ground under the mouse the paler one would not be read. */
  .tab:hover {
    --control-ink: var(--on-bar);
  }
  .spare {
    flex: none;
  }
  .add {
    flex: none;
    display: flex;
    align-items: center;
    padding: 0 9px;
  }
</style>
