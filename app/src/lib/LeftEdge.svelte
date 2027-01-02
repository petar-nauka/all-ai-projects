<!--
  The left edge of the window: every project of the program, and above them the sessions that wait
  and the menu of the window.
  The list is the panel in project-desk/panels/projects; here is what the window owes it, its width
  and the one switch. In a narrow window it lies over the rest until a project is pressed.
-->
<script lang="ts">
  import { ProjectNumbers, WaitingSessions } from "desk-overview-panel";
  import { onDestroy, onMount, tick } from "svelte";
  import { type Host, type Project, ProjectsPanel } from "../../../panels/projects/src";
  import { goesWith } from "./goes";
  import { harness } from "./harness.svelte";
  import { colourNumber, firstLetter } from "./look.svelte";
  import { FRONT_LINE, room } from "./room.svelte";
  import WindowMenu from "./WindowMenu.svelte";
  import { W } from "./words";

  const [LEAST, MOST] = [180, 420];
  const STEP = 24;

  let edge: HTMLElement;
  /** Where the keyboard was before it came here, and whether it is here. */
  let from: HTMLElement | null = null;
  let has = false;
  let drag = $state<{ x: number; from: number } | null>(null);
  /** While its border is moved; it is kept when that ends. */
  let width = $state<number | null>(null);

  const projects = $derived(
    room.projects.map(
      ({ id, name, folder, group, favourite, lastFront, sessions }): Project => ({
        id,
        name,
        folder,
        group: group || null,
        favourite,
        lastFront,
        open: room.tabs.includes(id),
        front: room.front === id,
        colour: colourNumber(id),
        letter: firstLetter(name),
        sessions: sessions.filter((one) => !one.closed).length,
      }),
    ),
  );
  const chipOf = (project: number) => ({
    colour: colourNumber(project),
    letter: firstLetter(room.projects.find((one) => one.id === project)?.name ?? ""),
  });

  const host: Host = {
    open: (id) => room.show(id),
    add: () => room.addProject(),
    setFavourite: (id, favourite) => room.setFavourite(id, favourite),
    moveFavourite: (id, to) => room.moveFavourite(id, to),
    setGroup: (id, group) => room.setGroup(id, group ?? ""),
    renameGroup: (from, to) => room.renameGroup(from, to),
    foldGroup: (group, folded) => room.foldGroup(group, folded),
    save: (id) => room.save(id),
    harness: (id) => (harness.show(id), room.show(id)),
    settings: (id) => room.toSettings(id),
    helpers: (id) => room.toHelpers(id),
    versions: (id) => room.toVersions(id),
    copies: (id) => room.toCopies(id),
    ideas: (id) => room.toIdeas(id),
    close: (id) => room.close(id),
    goesWith: (id) => goesWith(room.projects.find((one) => one.id === id)!),
    remove: (id) => room.takeOut(id),
  };

  function giveBack() {
    const place = from?.isConnected ? from : (document.querySelector<HTMLElement>(FRONT_LINE) ?? document.getElementById(`tab-${room.front ?? "overview"}`));
    place?.focus();
  }

  // What lies over the rest has the keyboard, also when it was opened with the mouse.
  onMount(() => {
    if (room.narrow) edge.querySelector<HTMLElement>("[data-field=search]")?.focus();
  });

  // Hidden with the keyboard in it, or closed over a project that was chosen here.
  onDestroy(() => {
    if (has) void tick().then(() => document.activeElement === document.body && giveBack());
  });

  function entered(e: FocusEvent) {
    const last = e.relatedTarget as HTMLElement | null;
    if (last && !edge.contains(last)) from = last;
    has = true;
  }
  function left(e: FocusEvent) {
    // Without another place it only lost its row, or the window lost the keyboard.
    if (e.relatedTarget && !edge.contains(e.relatedTarget as Node)) has = false;
  }

  /** Escape is first for what is open in the list. */
  function keys(e: KeyboardEvent) {
    if (e.key !== "Escape" || e.defaultPrevented || (e.target as HTMLElement).closest("dialog, [popover]")) return;
    e.preventDefault();
    if (room.narrow) room.closeEdge();
    else giveBack();
  }

  function outside(e: PointerEvent) {
    if (room.narrow && !(e.target as Element).closest(".edge, [data-do=edge]")) room.closeEdge();
  }

  const between = (wanted: number) => Math.round(Math.max(LEAST, Math.min(wanted, MOST, room.widestEdge)));

  function press(e: PointerEvent & { currentTarget: HTMLElement }) {
    if (e.button !== 0) return;
    drag = { x: e.clientX, from: edge.offsetWidth };
    e.currentTarget.setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent) {
    if (drag) width = between(drag.from + e.clientX - drag.x);
  }
  function release() {
    drag = null;
    if (width !== null) room.keepEdge({ width });
    width = null;
  }
  function resize(e: KeyboardEvent) {
    const by = { ArrowLeft: -STEP, ArrowRight: STEP }[e.key];
    if (!by || e.ctrlKey || e.shiftKey || e.altKey) return;
    e.preventDefault();
    room.keepEdge({ width: between(edge.offsetWidth + by) });
  }
</script>

<svelte:window onpointerdowncapture={outside} />

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<aside
  bind:this={edge}
  id="edge"
  class={["edge", { over: room.narrow }]}
  style:width={`${between(width ?? room.edge.width)}px`}
  aria-label={W.edge.name}
  onfocusin={entered}
  onfocusout={left}
  onkeydown={keys}
>
  <div class="list">
    <WindowMenu />
    <div class="projects">
    <ProjectsPanel {projects} folded={room.edge.folded} {...host}>
      {#snippet numbers(project)}<ProjectNumbers {project} />{/snippet}
      {#snippet groupNumbers(_group, projects)}<ProjectNumbers projects={projects.map((one) => one.id)} />{/snippet}
      {#snippet above()}
        {#if room.edge.waiting}<WaitingSessions {chipOf} go={room.go} open={room.edge.worksOpen} setOpen={(worksOpen) => room.keepEdge({ worksOpen })} />{/if}
      {/snippet}
    </ProjectsPanel>
    </div>
  </div>
  <footer>
    <button
      data-control="quiet"
      data-do="waiting"
      aria-pressed={room.edge.waiting}
      title={W.edge.waitingHint}
      onclick={() => room.keepEdge({ waiting: !room.edge.waiting })}>{W.edge.waiting}</button
    >
  </footer>
  {#if !room.narrow}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div
      class="border"
      role="separator"
      aria-orientation="vertical"
      aria-label={W.edge.width}
      aria-valuemin={LEAST}
      aria-valuemax={MOST}
      aria-valuenow={between(width ?? room.edge.width)}
      tabindex="0"
      data-border="edge"
      onpointerdown={press}
      onpointermove={move}
      onpointerup={release}
      onpointercancel={release}
      onkeydown={resize}
    ></div>
  {/if}
</aside>

<style>
  .edge {
    position: relative;
    min-height: 0;
    display: grid;
    grid-template-rows: minmax(0, 1fr) auto;
    margin: var(--f-edge-space);
    border-right: var(--f-edge-line);
    border-radius: var(--f-edge-corner);
    corner-shape: var(--f-curve);
    background: var(--f-edge-ground);
    color: var(--on-side);
  }
  /* Over what is in front, in the same place of the grid. */
  .over {
    z-index: 20;
    justify-self: start;
    border-right-color: var(--float-line);
    background: var(--side);
    box-shadow: 4px 0 16px var(--shadow);
  }
  /* There it is on the ground of the panel, where the ground of a button that is on may not be seen. */
  .over footer {
    --f-control-on: var(--chosen);
    --f-control-on-ink: var(--on-chosen);
  }
  .list {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    overflow: var(--f-edge-clip);
    border-radius: var(--f-edge-list-corner);
    corner-shape: var(--f-curve);
    background: var(--f-edge-list-ground);
  }
  .projects {
    flex: 1;
    min-height: 0;
  }
  footer {
    display: flex;
    padding: var(--f-edge-foot-pad);
    border-top: var(--f-edge-foot-line);
    font-size: 13px;
  }
  /* Half of it is over the list, where its rows end. */
  .border {
    position: absolute;
    inset: 0 -4px 0 auto;
    width: 7px;
    z-index: 1;
    padding: 0 3px;
    background-clip: content-box;
    cursor: col-resize;
    touch-action: none;
  }
  .border:hover,
  .border:active,
  .border:focus-visible {
    background-color: var(--accent);
    outline: none;
  }
</style>
