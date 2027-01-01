<!--
  The tasks of one project: „От предложение“, the queue with every reason, and the chosen task
  with what the user can do with it. It fills its parent, which must have a height. Everything
  that goes to a session goes through `host`, at the user's press.
-->
<script lang="ts">
  import { look, setLimits, type GroupId, type Row } from "./bridge";
  import Create from "./Create.svelte";
  import { begin, bringBack, type Host, leadOf, placeOf, remember, rowOf, tasks } from "./tasks.svelte";
  import TaskView from "./TaskView.svelte";
  import { GROUPS, numberWords, sessionName, SIGNS, sinceWhen, staleRow, stateOf, takenWords, troubleWords, W, whyNot } from "./words";

  let { project, ...host }: { project: number } & Host = $props();
  begin();
  // Each change of the proposal is written down, whichever part of the page made it.
  $effect(() => void bringBack(project));
  $effect(() => remember(project));

  /** Whether files of the tasks were changed after they were checked. Only the host knows when that may have
   * happened, and asks here; without an answer nothing is said of them. */
  export const again = () => void look(project).catch(() => {});
  $effect(() => {
    // Not before the program has told its tasks: it knows no project until then.
    if (tasks.here) again();
  });

  const place = $derived(placeOf(project));
  const lead = $derived(leadOf(project));
  /** Nobody proposes without a lead session. A text that is here already can still be used,
   * and one that was just emptied can be put back. */
  const creates = $derived(!tasks.here || lead !== null || !!place.text.trim() || !!place.aside);
  const view = $derived(creates ? place.view : "queue");
  const rows = $derived(tasks.order.map((n) => tasks.rows.get(n)).filter((row): row is Row => row?.project === project));
  const parts = $derived.by(() => {
    const all = new Map<GroupId, Row[]>();
    for (const row of rows) {
      const part = all.get(row.group);
      if (part) part.push(row);
      else all.set(row.group, [row]);
    }
    return [...all];
  });
  const chosen = $derived(place.chosen === null ? undefined : tasks.rows.get(place.chosen));
  let doneOpen = $state(false);
  let problem = $state("");
  // What was wrong with a limit goes when the user turns to something else.
  $effect(() => {
    void [project, place.view, place.chosen];
    problem = "";
  });

  function choose(number: number | null) {
    if (place.chosen !== number) Object.assign(place, { doing: null, marked: null });
    place.chosen = number;
  }

  function limit(which: "total" | "inProject", box: HTMLInputElement) {
    const value = Math.trunc(box.valueAsNumber || 0);
    const { total, inProject } = tasks.limits;
    problem = "";
    (which === "total" ? setLimits(value, inProject) : setLimits(total, value)).catch((why) => {
      problem = troubleWords(why);
      box.value = String(tasks.limits[which]);
    });
  }

  function keys(e: KeyboardEvent & { currentTarget: HTMLElement }) {
    if (e.ctrlKey || e.altKey || !["ArrowDown", "ArrowUp"].includes(e.key)) return;
    const all = [...e.currentTarget.querySelectorAll<HTMLElement>("[data-task]")];
    const at = all.indexOf(document.activeElement as HTMLElement);
    if (at < 0) return;
    e.preventDefault();
    all[at + (e.key === "ArrowDown" ? 1 : -1)]?.focus();
  }
</script>

{#snippet line(row: Row)}
  <button class={{ row: true, chosen: row.number === place.chosen }} data-task={row.number} data-group={row.group} onclick={() => choose(row.number)}>
    <i aria-hidden="true" class={row.group}>{SIGNS[row.group]}</i>
    <span class="name"><b>{row.name}</b> · {numberWords(row.number)}</span>
    <span class="who">{sessionName(tasks.sessions.get(row.session))}{row.session === lead ? ` (${W.lead})` : ""}</span>
    <span class="words">{stateOf(row)}</span>
    <span class="who">{sinceWhen(row.changedAt)}</span>
    <!-- Only while there is somebody to answer. The opened task still says what it was. -->
    {#if row.state === "Waiting" && row.question}<span class="more">{row.question}</span>{/if}
    {#if row.stale.length}<span class="more old" data-is="stale-row">◷ {staleRow(row.stale.length)}</span>{/if}
    {#each row.why as why}<span class="more">{whyNot(why, rowOf)}</span>{/each}
  </button>
{/snippet}

<section class="tasks" aria-label={W.pane}>
  <header>
    <button data-control="quiet" data-view="queue" aria-pressed={view === "queue"} onclick={() => (place.view = "queue")}>{W.queue}</button>
    {#if creates}<button data-control="quiet" data-view="create" aria-pressed={view === "create"} onclick={() => (place.view = "create")}>{W.create}</button>{/if}
    <span class="soft" data-is="taken">{takenWords(tasks.limits, tasks.projects.get(project)?.taken ?? 0)}</span>
    <span class="limits soft">{W.limits}
      <label>{W.limitTotal} <input type="number" min="1" max="100" data-limit="total" value={tasks.limits.total} onchange={(e) => limit("total", e.currentTarget)} /></label>
      <label>{W.limitProject} <input type="number" min="1" max="100" data-limit="project" value={tasks.limits.inProject} onchange={(e) => limit("inProject", e.currentTarget)} /></label>
    </span>
  </header>
  {#if tasks.problem || tasks.trouble || problem}<p role="alert">{tasks.problem || problem || troubleWords(tasks.trouble)}</p>{/if}
  <!-- What an earlier run has kept decides which page is shown first. -->
  {#if !place.ready}
    <div></div>
  {:else if view === "create"}
    <Create {project} />
  {:else}
    <div class={{ both: true, open: chosen }}>
      <!-- The keys belong to the rows inside, which are buttons. -->
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="list" onkeydown={keys}>
        {#each parts as [group, all] (group)}
          {#if group === "done"}
            <details data-part="done" bind:open={doneOpen}>
              <summary>{GROUPS.done} <b>{all.length}</b></summary>
              {#if doneOpen}{#each all as row (row.number)}{@render line(row)}{/each}{/if}
            </details>
          {:else}
            <h3 data-part={group}>{GROUPS[group]} <b>{all.length}</b></h3>
            {#each all as row (row.number)}{@render line(row)}{/each}
          {/if}
        {:else}
          {#if tasks.here}<p class="soft">{lead === null ? W.nothingNoLead : W.nothing}</p>{/if}
        {/each}
      </div>
      <div class="one">
        {#if chosen}
          <button class="back" data-control="quiet" data-do="back" onclick={() => choose(null)}>{W.back}</button>
          {#key chosen.number}<TaskView row={chosen} {host} />{/key}
        {:else if rows.length}<p class="soft">{W.chooseOne}</p>{/if}
      </div>
    </div>
  {/if}
</section>

<style>
  /* The colours of the window by their names, and the same ones here in case it has none. */
  .tasks {
    --l: var(--line, light-dark(#e5e5e5, #2b2b2b));
    --s: var(--soft, light-dark(#616161, #a6a6a6));
    --c: var(--card, light-dark(#ffffff, #1f1f1f));
    --a: var(--accent, light-dark(#005fb8, #4daafc));
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    background: var(--c);
    color: var(--text, light-dark(#3b3b3b, #cccccc));
  }

  .tasks > :global(:last-child) {
    flex: 1;
    min-height: 0;
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px var(--control-space);
    padding: 6px 12px;
    border-bottom: 1px solid var(--l);
  }

  header > .soft {
    margin-left: 8px;
  }

  header > .limits {
    margin-left: auto;
  }

  .limits label {
    display: inline;
  }

  .limits input {
    width: 4em;
  }

  .both {
    display: grid;
    grid-template-columns: minmax(260px, 2fr) 3fr;
  }

  .list,
  .one {
    min-width: 0;
    overflow-y: auto;
  }

  .one {
    /* The buttons of a form stand over its last lines. */
    scroll-padding-bottom: 80px;
  }

  .list {
    border-right: 1px solid var(--l);
  }

  .list > p,
  .one {
    padding: 10px 12px;
  }

  .back {
    display: none;
  }

  @container (width < 620px) {
    .both {
      grid-template-columns: 1fr;
    }

    .both.open .list,
    .both:not(.open) .one {
      display: none;
    }

    .back {
      display: inline-flex;
      margin-bottom: 8px;
    }
  }

  h3,
  summary {
    margin: 0;
    padding: 10px 12px 3px;
    color: var(--s);
    font-size: 0.9em;
    font-weight: 600;
  }

  .row {
    display: grid;
    grid-template-columns: 1.4em minmax(0, 1fr) auto;
    gap: 0 4px;
    width: 100%;
    padding: 5px 12px;
    border: 0;
    border-bottom: 1px solid var(--l);
    border-radius: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    /* A long queue: what is out of sight is not laid out. */
    content-visibility: auto;
    contain-intrinsic-size: auto 54px;
  }

  .row:hover {
    background: var(--hover, light-dark(#f2f2f2, #2a2d2e));
  }

  .row.chosen {
    background: var(--chosen, light-dark(#e8e8e8, #04395e));
    color: var(--on-chosen, light-dark(#000000, #ffffff));
  }

  .row.chosen * {
    color: inherit;
  }

  .row i {
    font-style: normal;
  }

  .row .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .row .words {
    grid-column: 2;
  }

  .row .who {
    max-width: 12em;
    overflow: hidden;
    color: var(--s);
    text-align: right;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .row .more {
    grid-column: 2 / 4;
    color: var(--s);
    font-size: 0.93em;
    overflow-wrap: anywhere;
  }

  .row .old,
  .waits,
  .row[data-group="waits"] .words {
    color: var(--wait, light-dark(#855f00, #cca700));
  }

  .failed,
  .row[data-group="failed"] .words {
    color: var(--bad, light-dark(#b01011, #f88070));
  }

  .works,
  .mayStart,
  .handed {
    color: var(--a);
  }

  .review,
  .done {
    color: var(--good, light-dark(#007100, #73c991));
  }

  /* The same for all parts inside, and weaker than what each of them says for itself. */
  :global(:where(.tasks) :where(input, select, textarea)) {
    border: 1px solid var(--line, light-dark(#d0d0d0, #3c3c3c));
    border-radius: 6px;
    background: var(--c);
    color: inherit;
    font: inherit;
  }

  :global(:where(.tasks) :where(:focus-visible)) {
    outline: 2px solid var(--focus, var(--a));
    outline-offset: -1px;
  }

  :global(:where(.tasks) :where(label)) {
    display: block;
    margin: 6px 0;
  }

  :global(:where(.tasks) :where(label > input:not([type="checkbox"], [type="number"]), label > select, textarea)) {
    display: block;
    width: 100%;
    padding: 3px 7px;
  }

  :global(:where(.tasks) :where(textarea)) {
    min-height: 2.2em;
    resize: vertical;
  }

  :global(:where(.tasks) :where(.actions)) {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--control-space);
    margin: 8px 0;
  }

  :global(:where(.tasks) :where(.actions input)) {
    flex: 1 1 160px;
    min-width: 0;
    padding: 2px 7px;
  }

  /* What an earlier run of the program has kept. */
  :global(:where(.tasks) :where(.before)) {
    margin: 4px 0 8px;
    padding-left: 8px;
    border-left: 3px solid var(--a);
  }

  :global(:where(.tasks) :where(.soft)) {
    margin: 2px 0;
    color: var(--s);
  }

  :global(:where(.tasks) :where(.give)) {
    margin: 8px 0;
    padding: 8px 10px;
    border: 1px solid var(--a);
    border-radius: 8px;
  }

  /* However long the text above them is. */
  :global(:where(.tasks) :where(.give > .actions)) {
    position: sticky;
    bottom: -10px;
    margin: 0;
    padding: 8px 0;
    background: var(--c);
  }

  :global(:where(.tasks) :where(.actions > [role="alert"])) {
    flex-basis: 100%;
    margin: 0;
    color: var(--bad, light-dark(#b01011, #f88070));
  }

  :global(:where(.tasks) :where(p[role="alert"])) {
    margin: 6px 12px;
    color: var(--bad, light-dark(#b01011, #f88070));
  }
</style>
