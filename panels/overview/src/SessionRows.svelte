<!--
  The sessions of all projects as rows of three short lines, for the left edge: on top those that
  need the person, below one line „Работят“ with their number, which opens. It has no picture of its
  own and asks no bridge: `rows` are those of „Общ преглед“ in their order, `markOf` gives the mark
  of a session. With neither one that needs him nor one that works it draws nothing.

  While he has the mouse or the keyboard in it, the rows that he sees keep their places, for as long
  as something moves; each still says its true state. So a press goes to the session that was read.
-->
<script module lang="ts">
  /** So long after his last movement the rows may be put in order again. */
  const REST = 5000;
  /** A press so soon after its row came or moved was meant for what stood there before. */
  const JUST = 400;
  /** The colour of a project, from 1 to 10, and the letter of its chip. */
  export type ChipOf = (project: number) => { colour: number; letter: string };
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import type { Mark, Row, Where } from "./bridge";
  import { type View, viewOf } from "./drawn";
  import { type Places, sessionsOf, settle } from "./rows";
  import { W } from "./words";

  type Props = {
    rows: readonly Row[];
    markOf: (session: number) => Mark | undefined;
    /** Whether „Работят“ is open. The caller keeps it. */
    open: boolean;
    setOpen: (open: boolean) => void;
    go: (where: Where) => void;
    /** Only the window knows it, and only a look with the colours of the projects shows it. */
    chipOf?: ChipOf;
  };
  let { rows, markOf, open, setOpen, go, chipOf }: Props = $props();

  const WORKS = "works";
  let part = $state<HTMLElement>();
  /** The row that Tab leads to, and that the arrows move from. */
  let current = $state<string | null>(null);
  let held = $state(false);
  let rest: ReturnType<typeof setTimeout> | undefined;
  /** When each row last moved by itself. */
  let moved = new Map<string, number>();

  const now = $derived(sessionsOf(rows));
  const bySession = $derived(new Map([...now.top, ...now.works].map((row) => [row.where.session, row])));
  /** The last row of each session that is drawn: its names, when the picture has no row of it. */
  const last = new Map<number, Row>();
  let was: Places = { top: [], works: [] };
  const places = $derived.by(() => {
    const numbers = (all: Row[]) => all.map((row) => row.where.session);
    was = settle(was, { top: numbers(now.top), works: numbers(now.works) }, held, open);
    const drawn = new Set([...was.top, ...was.works]);
    for (const one of last.keys()) if (!drawn.has(one)) last.delete(one);
    for (const [one, row] of bySession) last.set(one, row);
    return was;
  });
  const below = $derived(open ? places.works : []);
  const views = $derived(new Map([...places.top, ...below].map((one) => [one, viewOf(bySession.get(one), last.get(one)!, markOf(one))])));
  /** By what a look can colour a card. None for what is remembered from an earlier start: as its
   * sign has no colour then. */
  const kindOf = (session: number, view: View) => {
    const kind = bySession.get(session)?.group ?? markOf(session)?.look;
    return view.colour === undefined ? undefined : kind === "review" ? "over" : kind;
  };
  const anyWorks = $derived(now.works.length > 0 || below.length > 0);
  const stops = $derived([...places.top.map(String), ...(anyWorks ? [WORKS] : []), ...below.map(String)]);
  const entry = $derived(current !== null && stops.includes(current) ? current : stops[0]);

  const lineOf = (target: EventTarget | null) => (target instanceof Element ? (target.closest<HTMLElement>("[data-line]")?.dataset.line ?? null) : null);
  const find = (line: string | null) => (line === null ? null : (part?.querySelector<HTMLElement>(`[data-line="${line}"]`) ?? null));

  function hold() {
    held = true;
    clearTimeout(rest);
    rest = setTimeout(release, REST);
  }
  function release() {
    clearTimeout(rest);
    held = false;
  }
  $effect(() => () => clearTimeout(rest));

  // The keyboard stays with its session when the row moves. When the row is gone it goes to the line
  // „Работят“ or to the part itself, and never to another session: Enter may be on its way.
  let had: string | null = null;
  let stood = new Map<string, number>();
  const heights = () => new Map([...(part?.querySelectorAll<HTMLElement>("[data-line]") ?? [])].map((row) => [row.dataset.line!, row.getBoundingClientRect().top]));
  $effect.pre(() => {
    void stops;
    untrack(() => {
      stood = heights();
      had = part?.contains(document.activeElement) ? (lineOf(document.activeElement) ?? "") : null;
    });
  });
  let drawnOpen = false;
  $effect(() => {
    void stops;
    const pressed = open !== drawnOpen;
    untrack(() => {
      const now = heights();
      const time = performance.now();
      moved = new Map([...now].map(([line, y]) => [line, !pressed && Math.abs(y - (stood.get(line) ?? Infinity)) > 1 ? time : (moved.get(line) ?? -Infinity)]));
      drawnOpen = open;
      if (had !== null && !part?.contains(document.activeElement)) (find(had) ?? find(WORKS) ?? part)?.focus({ preventScroll: true });
    });
  });

  function act(line: string) {
    current = line;
    if (line === WORKS) return setOpen(!open);
    const view = views.get(Number(line));
    if (view && !view.gone) go(view.where);
  }

  /** Enter and the space come here too, as a press without a mouse: `detail` is 0. */
  function press(e: MouseEvent) {
    const line = lineOf(e.target);
    if (line === null || e.detail > 1 || (e.detail === 1 && performance.now() - (moved.get(line) ?? -Infinity) < JUST)) return;
    act(line);
  }

  function keys(e: KeyboardEvent) {
    hold();
    if (e.ctrlKey || e.altKey || e.metaKey || e.shiftKey) return;
    const at = stops.indexOf(lineOf(e.target) ?? "");
    const end = stops.length - 1;
    const to = { ArrowDown: Math.min(at + 1, end), ArrowUp: Math.max(at - 1, 0), Home: 0, End: end }[e.key];
    if (to === undefined) return;
    e.preventDefault();
    current = stops[to] ?? null;
    const row = find(current);
    row?.scrollIntoView({ block: "nearest" });
    row?.focus({ preventScroll: true });
  }
</script>

{#snippet line(session: number, view: View, chip = chipOf?.(view.where.project))}
  <li>
    <button data-line={session} data-kind={kindOf(session, view)} data-project-colour={chip?.colour} style:--state={view.colour} class={{ gone: view.gone }} aria-disabled={view.gone || undefined} tabindex={entry === `${session}` ? 0 : -1} title={view.tip} aria-label={view.label}>
      <!-- Drawn by a look that has them, and in no text: the sign and the names stand below. -->
      {#if chip}<span class="chip" data-letter={chip.letter} aria-hidden="true"></span>{/if}
      <span class="sign" data-sign-of={view.sign} aria-hidden="true"></span>
      <span class="project">{view.project}</span>
      <span class="state"><i>{view.sign}</i> {view.word}</span>
      <span class="names"><b>{view.name}</b>{#if view.task}<span class="task">{view.task}</span>{/if}</span>
      <span class="account">{view.account}</span>
    </button>
  </li>
{/snippet}

{#if stops.length}
  <!-- The keys and the mouse belong to the rows inside, which are buttons. -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
  <section
    bind:this={part}
    class="sessions"
    aria-label={W.sessions}
    tabindex="-1"
    onclick={press}
    onkeydown={keys}
    onpointerenter={hold}
    onpointermove={hold}
    onpointerleave={release}
    onfocusin={(e) => (current = lineOf(e.target) ?? current)}
  >
    {#if places.top.length}
      <div class="head" data-many={places.top.length} data-words={W.waits} aria-hidden="true"></div>
      <ul class="top" aria-label={W.waits}>{#each places.top as session (session)}{@render line(session, views.get(session)!)}{/each}</ul>
    {:else}
      <p>{W.noneWaits}</p>
    {/if}
    {#if anyWorks}
      <button data-line={WORKS} class="works" aria-expanded={open} aria-label={W.worksMany(now.works.length)} tabindex={entry === WORKS ? 0 : -1}>
        <i class={{ folded: !open }}></i>{W.works} <b>{now.works.length}</b>
      </button>
      {#if open}<ul class="below" aria-label={W.works}>{#each below as session (session)}{@render line(session, views.get(session)!)}{/each}</ul>{/if}
    {/if}
  </section>
{/if}

<style>
  /* The colours of the window by their names, and the same ones here in case it has none. A name that
     begins with --f-overview- is of the look: theme/looks/panels/overview/README.md. What stands
     after it is what the two older looks draw. */
  .sessions {
    --s: var(--soft, light-dark(#616161, #a6a6a6));
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    padding-bottom: var(--f-overview-end, 0);
    border-bottom: var(--f-overview-line, 1px solid var(--side-line, light-dark(#e5e5e5, #2b2b2b)));
    background: var(--f-overview-ground, var(--side, light-dark(#f8f8f8, #181818)));
    color: var(--on-side, var(--text, light-dark(#3b3b3b, #cccccc)));
    font-size: var(--f-overview-letters, 12px);
    line-height: var(--f-overview-letters-line, 17px);
    outline: none;
  }

  p {
    margin: 0;
    padding: var(--f-overview-nobody, 4px 12px 6px);
    color: var(--s);
  }

  /* „Чакат те“ with their number, in a look that has a heading here. A screen reader hears the name
     of the list. */
  .head {
    flex: none;
    display: var(--f-overview-head, none);
    align-items: center;
    gap: var(--f-overview-head-gap, 0);
    padding: var(--f-overview-head-pad, 0);
    color: var(--f-overview-head-ink, inherit);
    font-family: var(--f-overview-head-family, inherit);
    font-size: var(--f-overview-head-letters, inherit);
    font-weight: 600;
    letter-spacing: var(--f-overview-head-space, normal);
    text-transform: var(--f-overview-head-case, none);
  }

  .head::before {
    content: attr(data-words) / "";
  }

  .head::after {
    box-sizing: border-box;
    min-width: var(--f-overview-many-width, 0);
    margin-left: var(--f-overview-many-place, 0);
    border-radius: var(--f-overview-many-corner, 0);
    background: var(--f-overview-many, none);
    color: var(--f-overview-many-ink, var(--s));
    font: var(--f-overview-many-letters, inherit);
    text-align: center;
    content: var(--f-overview-many-before, "") attr(data-many) / "";
  }

  /* As high as its rows, and no higher than the place that the part is in lets it be. With little
     room those that work give way first. */
  ul {
    flex: 0 1 auto;
    min-height: 0;
    margin: 0;
    padding: var(--f-overview-list, 0);
    overflow-x: hidden;
    overflow-y: auto;
    scrollbar-color: var(--f-overview-scroll, inherit);
    list-style: none;
  }

  li {
    border-top: var(--f-overview-between, 0 none);
  }

  li:last-child {
    border-bottom: var(--f-overview-between, 0 none);
  }

  li + li {
    margin-top: var(--f-overview-card-space, 0);
  }

  .below {
    flex-shrink: 1000;
  }

  /* Four rows and a half: the half says that there are more, and the open ones that work are seen. */
  .top:has(~ .below) {
    max-height: var(--f-overview-top, 274px);
  }

  button {
    width: 100%;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    user-select: none;
  }

  li button {
    --its: var(--state);
    position: relative;
    display: grid;
    grid-template: var(--f-overview-card-areas, "project state" "names names" "account account" / minmax(0, 1fr) auto);
    gap: var(--f-overview-card-gap, 0 8px);
    padding: var(--f-overview-card-pad, 5px 12px);
    border-left: var(--f-overview-band, 0) solid var(--its-band, transparent);
    border-radius: var(--f-overview-card-corner, 0);
    corner-shape: var(--f-overview-curve, round);
    background: var(--its-ground, var(--f-overview-card, none));
    box-shadow: var(--f-overview-card-line, none);
  }

  /* What a look says of each state. Without it these names are empty, and the ones above count. */
  [data-kind="waits"] {
    --its-band: var(--f-overview-waits-band, transparent);
    --its-ground: var(--f-overview-waits-card, var(--f-overview-card, none));
    --its-sign: var(--f-overview-waits-sign, none);
    --its-sign-ink: var(--f-overview-waits-sign-ink, var(--its));
  }
  [data-kind="failed"] {
    --its-band: var(--f-overview-bad-band, transparent);
    --its-ground: var(--f-overview-bad-card, var(--f-overview-card, none));
    --its-sign: var(--f-overview-bad-sign, none);
    --its-sign-ink: var(--f-overview-bad-sign-ink, var(--its));
  }
  [data-kind="over"] {
    --its-band: var(--f-overview-good-band, transparent);
    --its-ground: var(--f-overview-good-card, var(--f-overview-card, none));
    --its-sign: var(--f-overview-good-sign, none);
    --its-sign-ink: var(--f-overview-good-sign-ink, var(--its));
  }
  [data-kind="works"] {
    --its: var(--f-overview-works-ink, var(--state));
    --its-band: var(--f-overview-works-band, transparent);
    --its-ground: var(--f-overview-works-card, var(--f-overview-card, none));
    --its-sign: var(--f-overview-works-sign, none);
    --its-sign-ink: var(--f-overview-works-sign-ink, var(--its));
  }

  .works:hover,
  li button:hover {
    background: var(--hover, light-dark(#f2f2f2, #2a2d2e));
  }

  /* A card with a ground of its own keeps it under the mouse, with the tint laid on it. */
  li button:hover {
    background: var(--f-overview-card-over, var(--hover, light-dark(#f2f2f2, #2a2d2e)));
  }

  button:focus-visible {
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: -2px;
  }

  .gone {
    cursor: default;
  }

  /* The first letter of the project on its own colour. */
  .chip {
    grid-area: mark;
    display: var(--f-overview-chip, none);
    align-self: start;
    place-items: center;
    width: var(--f-overview-chip-size, 18px);
    height: var(--f-overview-chip-size, 18px);
    margin: var(--f-overview-chip-space, 0);
    border-radius: var(--f-overview-chip-corner, 5px);
    corner-shape: var(--f-overview-curve, round);
    background: var(--p, transparent);
    color: var(--p-on, inherit);
    font-size: var(--f-overview-chip-letters, 11px);
    font-weight: 700;
    line-height: 1;
  }

  .chip::before {
    content: attr(data-letter) / "";
  }

  /* The sign of the state as a mark of its own, before the names or on the corner of the chip. */
  .sign {
    grid-area: mark;
    display: var(--f-overview-sign, none);
    place-self: var(--f-overview-sign-place, center);
    place-items: center;
    width: var(--f-overview-sign-size, 18px);
    height: var(--f-overview-sign-size, 18px);
    margin: var(--f-overview-sign-space, 0);
    border-radius: var(--f-overview-sign-corner, 50%);
    /* One from before the last start, and one that is closed, has no ground of its own state. */
    background: var(--its-sign, var(--f-overview-sign-ground, none));
    box-shadow: var(--f-overview-sign-ring, none);
    color: var(--its-sign-ink, var(--its, inherit));
    font-size: var(--f-overview-sign-letters, 12px);
    font-weight: 700;
    line-height: 1;
  }

  .sign::before {
    content: attr(data-sign-of) / "";
  }

  /* The names give way, the word and its sign stay whole. */
  .project,
  .account,
  .names > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .project {
    grid-area: project;
    font-size: var(--f-overview-project, inherit);
    font-weight: var(--f-overview-project-weight, inherit);
    line-height: var(--f-overview-project-line, inherit);
  }

  .state {
    grid-area: state;
    color: var(--f-overview-word-ink, var(--its));
    font-family: var(--f-overview-word-family, inherit);
    font-size: var(--f-overview-word, inherit);
    font-weight: var(--f-overview-word-weight, 600);
    letter-spacing: var(--f-overview-word-space, normal);
    text-transform: var(--f-overview-word-case, none);
    white-space: nowrap;
  }

  .state::before {
    content: var(--f-overview-word-before, none);
  }

  i {
    font-style: normal;
  }

  .state i {
    display: var(--f-overview-word-sign, inline);
    color: var(--its);
  }

  .names {
    display: flex;
    grid-area: names;
    min-width: 0;
    font-size: var(--f-overview-name, 13px);
  }

  .names > * {
    flex: 0 1 auto;
    min-width: 3em;
  }

  .names b {
    font-weight: var(--f-overview-name-weight, 600);
  }

  /* The task gives way before the session. */
  .task {
    flex-shrink: 1000;
  }

  .task::before {
    margin: 0 0.4em;
    content: "·";
  }

  .account {
    grid-area: account;
    color: var(--s);
  }

  .works {
    display: flex;
    flex: none;
    width: auto;
    align-items: center;
    gap: 5px;
    min-height: var(--f-overview-works, 26px);
    margin: var(--f-overview-works-space, 0);
    padding: var(--f-overview-works-pad, 0 12px 0 8px);
    border-radius: var(--f-overview-works-corner, 0);
    corner-shape: var(--f-overview-curve, round);
    color: var(--s);
    font-family: var(--f-overview-head-family, inherit);
    font-size: var(--f-overview-head-letters, inherit);
    letter-spacing: var(--f-overview-head-space, normal);
    text-transform: var(--f-overview-head-case, none);
  }

  .works i {
    flex: none;
    width: 12px;
    height: 12px;
  }

  .works i::before {
    display: block;
    width: 5px;
    height: 5px;
    margin: 2px 0 0 3px;
    border: solid;
    border-width: 0 1.5px 1.5px 0;
    content: "";
    rotate: 45deg;
  }

  .works i.folded::before {
    margin: 3px 0 0 1px;
    rotate: -45deg;
  }
</style>
