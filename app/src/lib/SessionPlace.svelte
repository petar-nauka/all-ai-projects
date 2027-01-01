<!-- The room under the row of tabs: the session or the plain terminal whose tab is chosen, or two of
  them side by side. The one with the keyboard is the one in front, and its half says so. A view
  that stays while the other comes or goes is not made anew: its terminal only gets a new size. -->
<script lang="ts">
  import { onMount, type Snippet, untrack } from "svelte";
  import Sign from "../../../theme/signs/Sign.svelte";
  import type { Project } from "./desk";
  import PlainView from "./PlainView.svelte";
  import { sizes } from "./look.svelte";
  import { HALF, room } from "./room.svelte";
  import SessionView from "./SessionView.svelte";
  import { W } from "./words";

  /** `fold` stands at the right end of the line above everything here. */
  let { project, fold }: { project: Project; fold: Snippet } = $props();

  const id = $derived(project.id);
  const tabs = $derived(room.tabsOf(project));
  const front = $derived(room.tabOf(project));
  const halves = $derived(room.halvesOf(id));
  const two = $derived(room.seesTwo(project));
  const seen = $derived(
    (halves && two ? [halves.left, halves.right] : [front]).flatMap((place) => tabs.find((t) => t.place === place) ?? []),
  );
  const part = $derived(room.partOf(id));
  const open = $derived(project.sessions.some((s) => !s.closed));

  onMount(() => {
    room.sessionPlaces++;
    return () => void room.sessionPlaces--;
  });

  let area = $state<HTMLElement>()!;
  /** Where the line is while it is dragged: the halves get their sizes when it is let go, so that
   * a program is told of one new size and not of all on the way. */
  let drag = $state.raw<{ from: number; x: number; left: number; whole: number } | null>(null);

  /** The place of the halves without the line, and the room of the left one. */
  function measure() {
    const whole = area.clientWidth - sizes.between;
    const left = area.querySelector<HTMLElement>("[data-half=left]")!.offsetWidth;
    return { whole, left };
  }
  const inside = (left: number, whole: number) => Math.max(HALF, Math.min(whole - HALF, left));

  function press(e: PointerEvent) {
    if (e.button !== 0) return;
    const { whole, left } = measure();
    drag = { from: left, x: e.clientX, left, whole };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent) {
    if (drag) drag = { ...drag, left: inside(drag.from + e.clientX - drag.x, drag.whole) };
  }
  function release(taken: boolean) {
    const now = drag;
    drag = null;
    if (taken && now && now.left !== now.from) room.setPart(id, (now.left / now.whole) * 1000);
  }
  function keys(e: KeyboardEvent) {
    if (e.ctrlKey || e.altKey) return;
    const by = { ArrowLeft: -24, ArrowRight: 24 }[e.key];
    if (e.key === "Escape" && drag) release(false);
    else if (e.key === "Enter") room.setPart(id);
    else if (by) {
      const { whole, left } = measure();
      room.setPart(id, (inside(left + by, whole) / whole) * 1000);
    } else return;
    e.preventDefault();
  }

  /** What can make room, the editor first. */
  const gives = $derived.by((): { words: string; do: () => void } | null => {
    const [tree, , editor] = project.panels.folded;
    const beside = room.beside.get(id);
    const words = beside === "tasks" ? W.place.hideTasks : beside === "changes" ? W.place.hideChanges : W.place.hideEditor;
    if (!editor && (beside || room.files.get(id)?.files.docs.all.length)) return { words, do: () => room.foldAway(id, 2) };
    if (!tree) return { words: W.place.hideFiles, do: () => room.foldAway(id, 0) };
    if (room.edgeSeen && !room.narrow) return { words: W.place.hideEdge, do: () => room.turnEdge() };
    return null;
  });
  const named = $derived(tabs.find((t) => t.place === front)?.name);

  /** The button that was pressed is gone, or its session is: the keyboard goes to the one in front. */
  function then(what: () => void) {
    what();
    void room.toFrontHalf();
  }
  function hide(place: string) {
    if (!halves) return;
    then(() => room.showOne(project, halves.left === place ? halves.right : halves.left));
  }

  const taken = (place: string) => () => untrack(() => room.hasKeyboard(project, place));

  /** A press in a half has made it the one in front before this, and the Tab key comes over the
   * line between them. What comes straight from the other half is a program there that has just
   * started: it must not take the keyboard from under the hands of who is writing. */
  const focused = (place: string) => (e: FocusEvent) => {
    const from = e.relatedTarget as HTMLElement | null;
    const other = from?.closest<HTMLElement>("[data-half]");
    if (two && place !== room.tabOf(project) && other && other.dataset.shows === room.tabOf(project)) from!.focus();
    else taken(place)();
  };
</script>

<div class={["sessions", { alone: !seen.length }]} id="session">
  {#if halves && !two}
    <div class="narrow" role="status" data-what="narrow">
      <p>
        <b>{W.place.noRoom}</b> {W.place.needs(room.two, HALF, Math.round(room.placeWidth))}
        {#if named}{W.place.onlyOne(named)}{/if}
      </p>
      <span class="buttons">
        {#if gives}<button data-control="main" data-do="make-room" onclick={() => then(gives.do)}>{gives.words}</button>{/if}
        <button data-control="quiet" data-do="one" onclick={() => then(() => room.showOne(project))}>{W.place.keepOne}</button>
      </span>
    </div>
  {/if}
  {#if seen.length}
    <div
      class={["halves", { two }]}
      bind:this={area}
      style:grid-template-columns={two ? `minmax(${HALF}px, ${part}fr) ${sizes.between}px minmax(${HALF}px, ${1000 - part}fr)` : null}
    >
      {#each seen as tab, i (tab.place)}
        {const side = $derived(two ? (i ? "right" : "left") : "whole")}
        {const s = $derived(tab.session)}
        {#if i}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
          <div
            class={["between", { dragged: drag }]}
            role="separator"
            aria-orientation="vertical"
            aria-label={W.place.border}
            aria-valuenow={Math.round(part / 10)}
            aria-valuemin={0}
            aria-valuemax={100}
            title={W.place.borderHint}
            tabindex="0"
            data-border="halves"
            style:transform={drag ? `translateX(${drag.left - drag.from}px)` : null}
            onmousedown={(e) => e.detail > 1 && e.preventDefault()}
            onpointerdown={press}
            onpointermove={move}
            onpointerup={() => release(true)}
            onpointercancel={() => release(false)}
            ondblclick={() => room.setPart(id)}
            onkeydown={keys}
          ></div>
        {/if}
        {#snippet end()}
          {#if two}
            <button
              data-control="sign"
              data-do="half-away"
              aria-label={W.place.away(tab.name)}
              title={W.place.awayHint}
              onclick={() => hide(tab.place)}><Sign name="close" /></button
            >
          {/if}
          {#if side !== "left"}{@render fold()}{/if}
        {/snippet}
        <div
          class="half"
          role="presentation"
          data-half={side}
          data-shows={tab.place}
          data-front={tab.place === front ? "" : undefined}
          onfocusin={focused(tab.place)}
          onpointerdown={taken(tab.place)}
        >
          {#if tab.plain}
            <PlainView {project} one={tab.plain} fold={end} />
          {:else if s}
            <SessionView {project} session={s} fold={end} />
          {/if}
        </div>
      {/each}
    </div>
  {:else}
    <div class="line"><span class="about"></span>{@render fold()}</div>
    {#if open}
      <p>{W.place.choose}</p>
    {:else}
      <p>{project.sessions.length ? W.place.noneOpen : W.place.none} {W.place.begin}</p>
    {/if}
  {/if}
</div>

<style>
  .sessions,
  .half {
    flex: 1;
    min-height: 0;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .half,
  .alone {
    overflow: var(--f-half-clip);
    border-radius: var(--f-half-corner);
    corner-shape: var(--f-curve);
    background: var(--f-half-ground);
  }
  .half[data-front],
  .alone {
    background: var(--f-half-front);
    box-shadow: var(--f-half-front-shadow);
  }
  .halves {
    flex: 1 1 0;
    min-height: 0;
    display: flex;
  }
  .halves.two {
    display: grid;
    grid-template-rows: minmax(0, 1fr);
  }
  /* The half with the keyboard has a line above it, and the other one the room for it. */
  .two .half {
    border-top: var(--f-half-line) solid transparent;
  }
  .two .half[data-front] {
    border-top-color: var(--bar-mark);
  }
  .between {
    background: var(--f-between-line);
    background-clip: content-box;
    padding: 0 3px;
    cursor: col-resize;
    touch-action: none;
    /* Two presses would mark the words beside it, and the next one would drag them. */
    user-select: none;
  }
  .between:hover,
  .between:focus-visible,
  .between.dragged {
    background-color: var(--accent);
    outline: none;
  }
  .between.dragged {
    z-index: 40;
  }
  .narrow {
    flex: none;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
    padding: 8px 14px;
    border-bottom: 1px solid var(--line);
    font-size: 14px;
  }
  .narrow p {
    flex: 1 1 260px;
    padding: 0;
    color: inherit;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
  }
  /* `App.svelte` puts the questions for a secret under the last of them in each half. */
  .sessions :global(:is(.line, .news)) {
    anchor-name: --session-head;
  }
  .half[data-half="right"] :global(:is(.line, .news)) {
    anchor-name: --second-head;
  }
  /* The same in the views of a session and of a plain terminal. */
  .sessions :global(.line) {
    position: relative;
    flex: none;
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: var(--f-head);
    padding: var(--f-head-pad);
    font: var(--f-head-letters);
    color: var(--soft);
    --control-edge: var(--f-head-edge);
    border-bottom: var(--f-head-line);
  }
  .sessions :global(.line :is(.about, .mark)) {
    letter-spacing: var(--f-label-space);
    text-transform: var(--f-label-case);
  }
  .sessions :global(.line[data-how="works"]) {
    background: var(--f-head-works);
  }
  .sessions :global(.line[data-how="over"]) {
    background: var(--f-head-good);
  }
  .sessions :global(.line[data-how="failed"]) {
    background: var(--f-head-bad);
  }
  /* The one that waits for the user. On a solid ground everything in the line takes one ink. */
  .sessions :global(.line[data-how="waits"]) {
    --wait: var(--f-head-waits-ink);
    --control-ink: var(--f-head-waits-buttons);
    --control-ink-over: var(--f-head-waits-buttons);
    --hover: var(--f-head-waits-over);
    --focus: var(--f-head-waits-focus);
    min-height: var(--f-head-waits-height);
    margin: var(--f-head-waits-space);
    border-radius: var(--f-head-waits-corner);
    corner-shape: var(--f-curve);
    background: var(--f-head-waits);
    color: var(--f-head-waits-words);
  }
  .sessions :global(.line[data-how="waits"] .mark) {
    --wait: var(--f-head-waits-sign-ink);
    --state-sign: var(--f-head-waits-sign);
    --state-ground: var(--f-head-waits-ground);
    --state-words: var(--f-head-waits-state);
  }
  .sessions :global(.line[data-how="waits"] :is(summary, .mark time)) {
    color: var(--f-head-waits-words);
  }
  .sessions :global(.line .about) {
    flex: 1 1 0;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* Nearer to each other than to the words. */
  .sessions :global(.line > [data-control] + [data-control]) {
    margin-left: calc(var(--control-space) - 10px);
  }
  p {
    margin: 0;
    padding: 14px;
    color: var(--soft);
  }
</style>
