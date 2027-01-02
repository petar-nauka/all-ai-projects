<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  // Not among what the panel offers: the editor shows it, and here there may be no editor yet.
  import QuickOpen from "../../../panels/files/src/QuickOpen.svelte";
  import { inForce } from "../../../panels/keys/src/force.svelte";
  import Sign from "../../../theme/signs/Sign.svelte";
  import type { Recipient, Session as Taker, TreeFile } from "../../../panels/files/src";
  import BoardPlace from "./board/BoardPlace.svelte";
  import { boards } from "./board/boards.svelte";
  import ChangesPlace from "./ChangesPlace.svelte";
  import { accountName, type Project, type Three } from "./desk";
  import EditorPlace from "./EditorPlace.svelte";
  import { record } from "./files.svelte";
  import FilesPlace from "./FilesPlace.svelte";
  import HarnessLine from "./HarnessLine.svelte";
  import LookChoice from "./LookChoice.svelte";
  import { waitingSince } from "./marks";
  import { openIdeasFile as openFile } from "./ideas.svelte";
  import { missed } from "./missed.svelte";
  import { saved as savedOfTasks } from "./tasks";
  import MissedLine from "./MissedLine.svelte";
  import Processes from "./Processes.svelte";
  import { type Beside, room } from "./room.svelte";
  import SessionPlace from "./SessionPlace.svelte";
  import SessionTabs from "./SessionTabs.svelte";
  import TablePlace from "./TablePlace.svelte";
  import TasksPlace from "./TasksPlace.svelte";
  import { placeOf } from "./terminals";
  import Together from "./Together.svelte";
  import { W } from "./words";

  let { project, newIdea }: { project: Project; newIdea: (project: number | null) => void } = $props();

  const TREE = 0;
  const SESSIONS = 1;
  /** The editor, or the tasks, the changes, the shared tables or the board in its room. */
  const EDITOR = 2;
  const NARROWEST = 140;

  // This view is made anew for each project, so the sizes are read once and are its own.
  let widths = $state<Three<number>>(untrack(() => [...project.panels.widths]));
  let area: HTMLElement;
  let choosing = $state(false);
  let drag: { left: number; right: number; x: number; from: number; sum: number; room: number } | null = null;

  const opened = $derived(room.files.get(project.id));
  const docs = $derived(opened?.files.docs);
  const beside = $derived(room.beside.get(project.id));
  const titles = $derived([W.project.files, W.project.sessions, beside ? W.project.beside[beside] : W.project.editor] as const);
  /** There is no editor without a file. */
  const places = $derived(docs?.all.length || beside ? [TREE, SESSIONS, EDITOR] : [TREE, SESSIONS]);
  const folded = $derived.by<Three<boolean>>(() => {
    const [tree, sessions, editor] = project.panels.folded;
    // The last file can be closed while only the editor is unfolded.
    return [tree, sessions && !(tree && places.length === 2), editor];
  });
  const unfolded = $derived(places.filter((i) => !folded[i]));
  const lastOpen = $derived(unfolded.length === 1);
  const columns = $derived(places.map((i) => (folded[i] ? "38px" : `minmax(0, ${widths[i]! * 100}fr)`)).join(" var(--f-between) "));
  const written = $derived(docs?.front && record(docs.front));
  /** Not when a plain terminal is in front: it has no account. */
  const inFront = $derived(project.sessions.find((s) => placeOf(s.id) === room.tabOf(project)));

  const line = $derived(missed.lines.get(project.id));
  const waits = $derived(project.sessions.flatMap(({ id }) => waitingSince(id) ?? []));
  const touched = () => missed.touched(project.id);
  /** „Върни ме там“: a message by Enter, one that begins a turn under their eyes, or a saved file. */
  function wrote(e: KeyboardEvent) {
    touched();
    const at = e.target instanceof HTMLTextAreaElement && e.key === "Enter" && !e.shiftKey && !e.isComposing && e.target.closest<HTMLElement>("article[data-of]");
    if (at) missed.did(project.id, { session: Number(at.dataset.of) });
  }
  const asked = $derived(!!inFront && room.talks.get(inFront.id)?.turn === "asked");
  $effect(() => {
    if (asked && document.hasFocus()) untrack(() => missed.did(project.id, { session: inFront!.id }));
  });
  $effect(() => {
    const saved = docs?.saved;
    if (!saved) return;
    untrack(() => {
      missed.did(project.id, { file: saved.path });
      // Without the tasks there is nobody to tell.
      void savedOfTasks(project.id, saved.path).catch(() => {});
    });
  });
  const last = $derived.by(() => {
    const work = missed.last.get(project.id);
    if (!work) return undefined;
    if ("file" in work) return { name: work.file, go: () => void openFile(project.id, work.file) };
    const session = project.sessions.find((s) => s.id === work.session && !s.closed);
    return session && { name: session.name, go: () => room.go({ project: project.id, session: session.id, task: null }) };
  });
  onMount(() => {
    const { id } = project;
    if (document.hasFocus()) missed.come(id);
    return () => document.hasFocus() && missed.leave(id);
  });

  // Read before anything here takes the keyboard. Without it the editor would have it after
  // each visit to another project, and what is meant for an agent would go into a file.
  const toSession = untrack(() => room.inSession.has(project.id));
  onMount(() => {
    void room.openFiles(project.id);
    if (toSession) void tick().then(() => room.lineInFront()?.focus());
  });

  function focused(e: FocusEvent) {
    if ((e.target as HTMLElement).closest(".terminal, .talk")) room.inSession.add(project.id);
    else room.inSession.delete(project.id);
  }

  /** The one with the keyboard, then the one beside it, then what a plain terminal stands before. */
  const near = (id: number) => {
    const place = placeOf(id);
    return place === room.tabOf(project) ? 0 : room.inHalves(project.id, place) ? 1 : id === project.chosen ? 2 : 3;
  };
  /** Who can get an excerpt or a file of the tree: the sessions of this project that run now, so in
   * its folder, the one in front first. No plain terminal: in it a text is a command. */
  const recipients = $derived<Taker[]>(
    project.sessions
      .filter(room.takesText)
      .sort((a, b) => near(a.id) - near(b.id))
      .map((s) => ({ id: `${s.id}`, name: s.name, program: s.program, account: accountName(room.profileLabel(s.profile)), kind: s.way })),
  );

  function sessionOf(to: Recipient) {
    const session = project.sessions.find((s) => `${s.id}` === to.id);
    if (!session) throw new Error(W.project.noSession);
    return session;
  }

  async function send(to: Recipient, text: string, _from: unknown, waits: () => boolean) {
    if (await room.hand(project, sessionOf(to), text, waits)) void giveKeyboard();
  }

  async function give(to: Taker, file: TreeFile, waits: () => boolean) {
    if (await room.handFile(project, sessionOf(to), file, waits)) void giveKeyboard();
  }

  /** Enter is still down after the press that handed a text over. */
  let enter = false;
  /** Where the Enter that is down was pressed; nothing when that was in another window. */
  let began: EventTarget | null = null;
  function heldEnter(e: KeyboardEvent) {
    if (e.key !== "Enter") return;
    enter = e.type === "keydown";
    if (enter && !e.repeat) began = e.target;
    // Held while the keyboard moved, also when the window lost it meanwhile and nobody saw the
    // key let go: in a session it would send a text that nobody has read.
    else if (enter && e.target !== began) {
      e.preventDefault();
      e.stopImmediatePropagation();
    }
  }
  /** Another window has the keyboard, and gets the end of the press. */
  const away = () => {
    [enter, began] = [false, null];
    missed.leave(project.id);
  };

  /** The text is read and sent in the session. The editor takes the keyboard back when its box
   * is gone, so the session gets it after that; and never while Enter is held, because it
   * would then send the text. */
  async function giveKeyboard() {
    do await new Promise((r) => setTimeout(r));
    while (enter || document.querySelector("dialog[open]"));
    // Nothing, when another project is in front by now.
    const line = area?.isConnected ? room.lineInFront() : null;
    line?.focus();
    if (line?.closest(".talk")) line.setSelectionRange(line.value.length, line.value.length);
  }

  /** The keys of the files, when the place that takes them is not on the page. */
  function filesKeys(e: KeyboardEvent) {
    if (e.defaultPrevented || !opened || !docs) return;
    const id = inForce.find(e);
    const noEditor = !unfolded.includes(EDITOR) || !!beside;
    if (id === "files.inside" && folded[TREE]) {
      fold(TREE);
      opened.files.inside.open = true;
    } else if (id === "files.open" && noEditor) choosing = true;
    else if (id === "files.save" && noEditor) void save();
    else return;
    e.preventDefault();
  }

  async function save() {
    const doc = docs?.front;
    // What the disk answered is told in the editor.
    if (doc && !(await docs.save(doc))) room.showEditor(project.id);
  }

  /** The place of the sessions with its own scroll bar in it, so that this never changes by what
   * is decided by it. */
  const wide = (place: HTMLElement) => {
    const look = () => (room.placeWidth = place.offsetWidth);
    look();
    const seen = new ResizeObserver(look);
    seen.observe(place);
    return () => seen.disconnect();
  };

  /** The open panels on both sides of a border, if there is one on each side. */
  function around(border: number): [number, number] | null {
    const left = unfolded.findLast((i) => i <= border);
    const right = unfolded.find((i) => i > border);
    return left === undefined || right === undefined ? null : [left, right];
  }

  /** How much room the open panels share, in pixels and in shares. */
  function measure(left: number, right: number) {
    // Only the places: the terminal has a section of its own.
    const parts = [...area.querySelectorAll<HTMLElement>(":scope > section")];
    const pixels = parts[left]!.offsetWidth + parts[right]!.offsetWidth;
    return { from: widths[left]!, sum: widths[left]! + widths[right]!, room: pixels };
  }

  function press(e: PointerEvent, border: number) {
    const pair = around(border);
    if (e.button !== 0 || !pair) return;
    const [left, right] = pair;
    drag = { left, right, x: e.clientX, ...measure(left, right) };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }

  function move(e: PointerEvent) {
    if (drag) resize(drag, e.clientX - drag.x);
  }

  function resize(d: NonNullable<typeof drag>, by: number) {
    // Two sessions stay side by side while the line is moved: neither half gets narrower.
    const least = (i: number) => (i === SESSIONS && room.seesTwo(project) ? room.two : NARROWEST);
    const [left, right] = [least(d.left), least(d.right)];
    const share = Math.min(1, d.room / (left + right)) * (d.sum / d.room);
    const wanted = d.from + (by / d.room) * d.sum;
    widths[d.left] = Math.max(left * share, Math.min(d.sum - right * share, wanted));
    widths[d.right] = d.sum - widths[d.left]!;
  }

  function release() {
    if (!drag) return;
    drag = null;
    keep();
  }

  function keys(e: KeyboardEvent, border: number) {
    const by = { ArrowLeft: -24, ArrowRight: 24 }[e.key];
    const pair = around(border);
    if (!by || !pair || e.ctrlKey) return;
    e.preventDefault();
    const [left, right] = pair;
    resize({ left, right, x: 0, ...measure(left, right) }, by);
    keep();
  }

  function fold(i: number) {
    const next: Three<boolean> = [...folded];
    next[i] = !next[i];
    keep(next);
  }

  const terminal = async () => (room.problem = await room.begin(project, "terminal"));

  const turn = (what: Beside) => (room.seesBeside(project, what) ? room.hideBeside(project.id) : room.showBeside(project.id, what));

  const keep = (folded = project.panels.folded) =>
    room.keepPanels(project.id, { widths: [...widths], folded: [...folded] });
</script>

<svelte:window onkeydowncapture={(e) => (wrote(e), heldEnter(e), filesKeys(e))} onkeyupcapture={heldEnter} onblur={away} onfocus={() => missed.come(project.id)} onpointerdowncapture={touched} onwheelcapture={touched} />

{#snippet foldButton(i: number)}
  <button
    data-control="sign"
    data-do="fold"
    aria-expanded="true"
    aria-label={W.project.foldOne(titles[i]!)}
    title={lastOpen ? W.project.lastOpen : W.project.fold}
    disabled={lastOpen}
    onclick={() => fold(i)}><Sign name="fold" /></button
  >
{/snippet}

<div class="project">
  <!-- In one place of the grid with what may stand under the row. -->
  <div>
  <SessionTabs {project}>
    {#snippet end()}
      <span class="wide">
        <button data-control="quiet" data-do="board" aria-pressed={room.seesBeside(project, "board")} title={W.project.boardHint} onclick={() => turn("board")}>{W.project.beside.board}{#if boards.waits(project.id)}<span class="count">{boards.waits(project.id)}</span>{/if}</button>
        <button data-control="quiet" data-do="changes" aria-pressed={room.seesBeside(project, "changes")} title={inForce.keys.title("window.changes", W.project.changesHint)} onclick={() => turn("changes")}>{W.project.beside.changes}</button>
        <Together
          seen={(["tasks", "table"] as const).find((what) => room.seesBeside(project, what))}
          choose={(way) => (way === "opinions" ? room.toOpinions(project.id) : turn(way))}
        />
      </span>
    {/snippet}
  </SessionTabs>
  {#if line}
    <MissedLine
      {line}
      {waits}
      nameOf={(id) => project.sessions.find((s) => s.id === id && !s.closed)?.name ?? null}
      toSession={(session) => room.go({ project: project.id, session, task: null })}
      toTasks={() => room.showTasks(project.id)}
      toFiles={() => room.toChanges(project.id)}
      {last}
      drop={() => missed.drop(project.id)}
    />
  {/if}
  <HarnessLine {project} sessions={recipients} give={(to, text, waits) => send(to, text, null, waits)} />
  </div>
  <div class="places" role="presentation" bind:this={area} style:grid-template-columns={columns} onfocusin={focused}>
    {#each places as i (i)}
      {#if i > 0}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
        <div
          class={["border", { still: !around(i - 1) }]}
          role="separator"
          aria-orientation="vertical"
          aria-label={W.project.border(titles[i - 1]!, titles[i]!)}
          tabindex={around(i - 1) ? 0 : -1}
          data-border={i - 1}
          onpointerdown={(e) => press(e, i - 1)}
          onpointermove={move}
          onpointerup={release}
          onpointercancel={release}
          onkeydown={(e) => keys(e, i - 1)}
        ></div>
      {/if}
      <section class={{ folded: folded[i], side: i === TREE, sessions: i === SESSIONS, tabbed: i === EDITOR && !beside && docs?.all.length }} aria-label={titles[i]} {@attach i === SESSIONS && wide}>
        {#if folded[i]}
          <button class="unfold" data-unfold aria-expanded="false" title={W.project.unfold(titles[i]!)} onclick={() => fold(i)}>
            {titles[i]}
          </button>
        {:else if i === SESSIONS}
          <SessionPlace {project}>
            {#snippet fold()}{@render foldButton(i)}{/snippet}
          </SessionPlace>
        {:else}
          <header>
            {#if i === EDITOR && beside && docs?.all.length}
              <h2 class="which">
                <button data-control="quiet" aria-pressed="false" data-show="editor" onclick={() => room.showEditor(project.id)}>{W.project.editor}</button>
                <button data-control="quiet" aria-pressed="true" data-show={beside}>{W.project.beside[beside]}</button>
              </h2>
            {:else}
              <h2>{titles[i]}</h2>
            {/if}
            {@render foldButton(i)}
          </header>
          {#if i === TREE}
            <FilesPlace project={project.id} sessions={recipients} {inFront} {give} />
          {:else if beside === "changes"}
            <ChangesPlace {project} {recipients} {send} />
          {:else if beside === "board"}
            {#key project.id}<BoardPlace {project} {newIdea} />{/key}
          {:else if beside === "table"}
            <TablePlace {project} keyboard={giveKeyboard} />
          {:else if beside}
            <TasksPlace {project} keyboard={giveKeyboard} />
          {:else if opened}
            <EditorPlace {opened} {recipients} {send} />
          {/if}
        {/if}
      </section>
    {/each}
  </div>
  <footer>
    <span class="folder" title={project.folder}>{project.folder}</span>
    {#if room.missing.has(project.id)}<span class="bad">{W.project.noFolder}</span>{/if}
    {#if room.problem}<span class="bad" role="alert">{room.problem}</span>{/if}
    {#if docs?.front && written}
      <span class={["record", { bad: ["changed", "gone"].includes(written[0]) }]} data-record={written[0]} title={docs.front.path}>
        {W.record.of(docs.front.name, written[1])}
      </span>
    {/if}
    <span data-what="account" title={inFront ? W.project.accountInFront : W.project.account}>
      {inFront ? room.profileLabel(inFront.profile) : W.project.byDefault(room.profileLabel(project.profile))}
    </span>
    <Processes />
    <div class="buttons">
      <LookChoice />
      <button data-control="quiet" data-do="terminal" title={W.project.terminalHint} onclick={terminal}>{W.terminal}</button>
    </div>
  </footer>
</div>

{#if choosing && opened}
  <QuickOpen files={opened.files} close={() => (choosing = false)} />
{/if}

<style>
  .project {
    height: 100%;
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    /* Without the zero a long bar would make the whole project wider than the window. */
    grid-template-columns: minmax(0, 1fr);
  }
  /* One layer under the row of sessions and the places, in a look that has it. */
  .project::before {
    content: "";
    display: var(--f-layer);
    grid-area: 1 / 1 / 3 / 2;
    border-radius: var(--f-layer-corner);
    background: var(--f-layer-ground);
    box-shadow: var(--f-layer-shadow);
  }
  .project > div:first-child {
    grid-area: 1 / 1;
    min-width: 0;
  }
  .places {
    grid-area: 2 / 1;
    display: grid;
    min-height: 0;
    overflow: var(--f-places-clip);
    border-radius: var(--f-places-corner);
    background: var(--f-places-ground);
  }
  section {
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: auto;
    border-radius: var(--f-part-corner);
    corner-shape: var(--f-curve);
    background: var(--f-part-ground);
    box-shadow: var(--f-part-shadow);
  }
  .side {
    background: var(--f-part-side);
    box-shadow: var(--f-part-side-shadow);
    color: var(--on-side);
  }
  /* A look can give each session a place of its own in it. */
  .sessions:not(.folded) {
    border-radius: var(--f-sessions-corner);
    background: var(--f-sessions-ground);
    box-shadow: none;
    overflow: var(--f-sessions-clip);
  }
  section header {
    display: flex;
    align-items: center;
    gap: 6px;
    min-height: var(--f-part-head);
    padding: var(--f-part-head-pad);
    border-bottom: var(--f-part-head-line);
  }
  /* In a look that has it so, this head lies over the first row of the panel of the files: only its
     button, over the end of the tabs, or the whole head, over a row in which the panel puts its own
     buttons. What is under it is pressed through it. It gives its height back and has no position:
     beside a place with one, Windows draws letters without their coloured edges. */
  .tabbed > header:not(:has(~ [data-what="lost"])) {
    align-self: var(--f-tabs-head-side);
    height: var(--f-part-head);
    margin-bottom: var(--f-tabs-head-back);
    z-index: var(--f-tabs-head-over);
    pointer-events: var(--f-tabs-head-press);
  }
  .tabbed > header > :global(button) {
    pointer-events: auto;
  }
  .tabbed > header:not(:has(~ [data-what="lost"])) h2 {
    display: var(--f-tabs-head-name);
  }
  h2 {
    margin: 0 auto 0 0;
    font: var(--f-part-name);
    letter-spacing: var(--f-label-space);
    text-transform: var(--f-label-case);
    color: var(--f-part-name-ink);
  }
  .which,
  .buttons {
    display: flex;
    gap: var(--control-space);
  }
  .count {
    padding: 0 6px;
    border: 1px solid var(--wait);
    border-radius: 8px;
    font-size: 12px;
    line-height: 16px;
    color: var(--wait);
  }
  .wide {
    display: flex;
    gap: var(--control-space);
    align-self: center;
    margin-right: 8px;
  }
  /* The whole of a folded place, and no button of the usual forms. */
  .unfold {
    width: 100%;
    height: 100%;
    border: 0;
    background: none;
    color: var(--soft);
    cursor: pointer;
    padding: 12px 0;
    writing-mode: vertical-rl;
    text-align: start;
  }
  .unfold:hover {
    background: var(--hover);
    color: var(--text);
  }
  .border {
    background: var(--f-between-line);
    background-clip: content-box;
    padding: 0 3px;
    cursor: col-resize;
    touch-action: none;
  }
  .border:hover,
  .border:active,
  .border:focus-visible {
    background-color: var(--accent);
    outline: none;
  }
  .border.still {
    background: var(--f-between-line);
    background-clip: content-box;
    cursor: default;
  }
  footer {
    grid-area: 3 / 1;
    /* What „Процеси“ opens stands over the whole of it. */
    position: relative;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 18px;
    padding: var(--f-foot-pad);
    white-space: nowrap;
    border-top: var(--f-foot-line);
    background: var(--f-foot-ground);
    font: var(--f-foot-letters);
    color: var(--on-status);
    --control-ink: var(--on-status);
  }
  .folder {
    flex: 1;
  }
  .record {
    flex: 0 1 auto;
  }
  .folder,
  .record {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .bad {
    color: var(--bad);
  }
</style>
