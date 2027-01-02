<!--
  „Общ преглед“: what waits for the person, over all projects, then what failed, what works and
  what is ready to be looked at. `go` gets the numbers of the place that was chosen. It fills its
  parent, which must have a height.

  What the window gives in `projects` stands below them in the same list, with the same scroll.
  What it gives in `answer` stands below a row whose request can be answered here. It belongs to the row: with
  the mouse or the keyboard in it the row stays in its place, and a press in it does not open the session.
  What it gives in `actions` stands at the end of the line on top, which is always in sight.

  The row that the person looks at stays where it is while others come and go: the one with the
  keyboard, else the one under the mouse, else the first one in sight of a list that was scrolled.
  A list at its top that nobody touches stays at its top, so that what is new is seen. The
  projects are one such row, but at the top they give way, unless something is written in them.
-->
<script lang="ts">
  import { type Snippet, untrack } from "svelte";
  import type { GroupId, Row, Where } from "./bridge";
  import { begin, picture } from "./picture.svelte";
  import { place, type Spot } from "./place.svelte";
  import RowView from "./RowView.svelte";
  import { W } from "./words";

  let { go, projects, actions, top, answer }: { go: (where: Where) => void; projects?: Snippet; actions?: Snippet; top?: Snippet; answer?: Snippet<[Row]> } = $props();
  begin();

  const parts = $derived.by(() => {
    const rows = new Map<GroupId, Row[]>(picture.groups.map((group) => [group.id, []]));
    for (const key of picture.order) {
      const row = picture.rows.get(key);
      if (row) rows.get(row.group)?.push(row);
    }
    return picture.groups.map((group) => ({ ...group, rows: rows.get(group.id) ?? [] }));
  });
  /** One row can be reached with Tab, the others with the arrows. */
  const entry = $derived(place.current && picture.rows.has(place.current) ? place.current : picture.order[0]);

  let list: HTMLElement;
  /** Empty room above and below, only as much as is needed to keep a row in its place. */
  let above: HTMLElement;
  let below: HTMLElement;
  let under: string | null = null;

  /** Stands for all that the window has put below the rows. */
  const BELOW = "projects";
  let bottom = $state<HTMLElement>();
  const inBottom = (target: EventTarget | null) => target instanceof Node && !!bottom?.contains(target);

  const find = (key: string) => (key === BELOW ? (bottom ?? null) : list.querySelector<HTMLElement>(`[data-row="${key}"]`));
  const yOf = (row: Element) => row.getBoundingClientRect().top - list.getBoundingClientRect().top;
  const keyOf = (target: EventTarget | null) =>
    target instanceof Element ? (target.closest<HTMLElement>("[data-row]")?.dataset.row ?? belowOf(target)) : null;
  /** The row whose request this stands below. */
  const belowOf = (target: EventTarget | null) =>
    target instanceof Element ? (target.closest<HTMLElement>("[data-below]")?.dataset.below ?? null) : null;

  function firstInSight(): string | null {
    for (const row of list.querySelectorAll<HTMLElement>("[data-row]")) if (yOf(row) >= 0) return row.dataset.row ?? null;
    return bottom && list.scrollTop > 0 ? BELOW : null;
  }

  function spotOf(key: string, row: Element): Spot {
    const earlier = place.drawn.order[place.drawn.order.indexOf(key) - 1];
    const other = earlier && find(earlier);
    return { key, y: yOf(row), previous: other ? { key: earlier, y: yOf(other), previous: null } : null };
  }

  type Before = Spot & { focused: boolean };
  let before: Before | null = null;
  /** Where it was meant to stand. A list scrolls by whole points; the rest must not add up. */
  let meant: Spot | null = null;

  function look(): Before | null {
    if (!list) return null;
    const inside = keyOf(document.activeElement);
    const focused = inside !== null && list.contains(document.activeElement);
    const writes = document.activeElement?.matches("input, select, textarea") && inBottom(document.activeElement);
    const pointed = under === BELOW && !list.scrollTop ? null : under;
    const key = (focused ? inside : writes ? BELOW : null) ?? pointed ?? (list.scrollTop > 0 ? firstInSight() : null);
    const row = key && find(key);
    if (!key || !row) return null;
    const now = spotOf(key, row);
    const y = meant?.key === key && Math.abs(meant.y - now.y) < 1 ? meant.y : now.y;
    return { ...now, y, focused };
  }

  /** The same row, or when it went away the one that took its place. */
  function heir(was: Spot): Spot | null {
    const { order, groups } = place.drawn;
    if (was.key === BELOW) return bottom ? was : null;
    const same = (key: string) => picture.rows.get(key)?.group === groups.get(key);
    if (same(was.key)) return was;
    const next = order.slice(order.indexOf(was.key) + 1).find(same);
    return next ? { key: next, y: was.y, previous: null } : was.previous && same(was.previous.key) ? was.previous : null;
  }

  function put({ key, y }: Spot, room: boolean) {
    const row = find(key);
    if (!row) return;
    let to = list.scrollTop + yOf(row) - y;
    if (room) {
      if (to < 0) {
        above.style.height = `${above.offsetHeight - to}px`;
        to = 0;
      }
      const most = list.scrollHeight - list.clientHeight;
      if (to > most) below.style.height = `${below.offsetHeight + to - most}px`;
    }
    list.scrollTop = to;
  }

  function giveRoomBack() {
    const height = above.offsetHeight;
    above.style.height = below.style.height = "0";
    if (height) list.scrollTop -= height;
  }

  /** One who stands in what is below the row stays there. */
  const focus = (key: string) => belowOf(document.activeElement) === key || find(key)?.focus({ preventScroll: true });

  /** For the time when the overview is not on the page. */
  function note(key = place.current) {
    const row = key ? find(key) : null;
    const seen = row && yOf(row) >= 0 && yOf(row) < list.clientHeight ? key : firstInSight();
    const spot = seen ? find(seen) : null;
    place.spot = seen && spot ? spotOf(seen, spot) : null;
  }

  $effect.pre(() => {
    void picture.turn;
    before = untrack(look);
  });

  let first = true;
  $effect(() => {
    void picture.turn;
    untrack(() => {
      if (!picture.groups.length) return;
      if (first) {
        first = false;
        const now = place.spot && heir(place.spot);
        if (now) put(now, false);
        if (now && place.focused) {
          if (place.current === place.spot?.key) place.current = now.key;
          if (place.current) focus(place.current);
        }
      } else if (before) {
        const now = heir(before);
        if (now) {
          put(now, now.key !== BELOW);
          meant = now;
          if (before.focused) {
            place.current = now.key;
            focus(now.key);
          }
        }
      } else giveRoomBack();
      place.drawn = { order: picture.order, groups: new Map([...picture.rows].map(([key, row]) => [key, row.group])) };
      note();
    });
  });

  $effect(() => {
    if (!place.waiting || !picture.groups.length) return;
    void picture.turn;
    untrack(() => {
      place.waiting = false;
      const one = parts[0]?.rows[0];
      list.scrollTop = 0;
      if (one) step(one.key);
      else list.focus();
    });
  });

  /** Brings a row in sight and gives it the keyboard. The person moves, so the list may too. */
  function step(key: string) {
    const row = find(key);
    if (!row) return;
    giveRoomBack();
    place.current = key;
    row.scrollIntoView({ block: "nearest" });
    focus(key);
  }

  function keys(e: KeyboardEvent) {
    if (e.ctrlKey || e.altKey || e.metaKey || inBottom(e.target)) return;
    const at = picture.order.indexOf(keyOf(e.target) ?? "");
    const last = picture.order.length - 1;
    const to = { ArrowDown: at + 1, ArrowUp: Math.max(at - 1, 0), Home: 0, End: last }[e.key];
    if (to === undefined) return;
    e.preventDefault();
    const key = picture.order[Math.min(to, last)];
    if (key) step(key);
  }

  function choose(e: MouseEvent) {
    if (belowOf(e.target)) return;
    const key = keyOf(e.target);
    const row = key && picture.rows.get(key);
    if (!row) return;
    place.current = key;
    place.focused = true;
    note(key);
    go(row.where);
  }
</script>

<section class="overview" aria-label={W.overview}>
  <header>
    <h2>{W.overview}</h2>
    {#each parts as part (part.id)}
      <button data-control="quiet" data-group={part.id} disabled={!part.rows.length} onclick={() => part.rows[0] && step(part.rows[0].key)}>
        {part.words} <b>{part.rows.length}</b>
      </button>
    {/each}
    {#if actions}<div class="actions">{@render actions()}</div>{/if}
  </header>
  {@render top?.()}
  {#if picture.problem}<p role="alert">{picture.problem}</p>{/if}
  <!-- The keys and the mouse belong to the rows inside, which are buttons. -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
  <div
    bind:this={list}
    class="list"
    role="group"
    aria-label={W.list}
    tabindex="-1"
    onkeydown={keys}
    onclick={choose}
    onscroll={() => note()}
    onwheel={giveRoomBack}
    onpointermove={(e) => (under = keyOf(e.target) ?? (inBottom(e.target) ? BELOW : null))}
    onpointerleave={() => (under = null)}
    onfocusin={(e) => {
      const key = keyOf(e.target);
      place.focused = key !== null || e.target === list;
      place.current = key ?? place.current;
    }}
    onfocusout={(e) => {
      if (e.relatedTarget) place.focused = list.contains(e.relatedTarget as Node);
    }}
  >
    <div bind:this={above}></div>
    {#each parts as part, at (part.id)}
      {#if part.rows.length}
        <h3 data-part={part.id}>{part.words}</h3>
        <ul>
          {#each part.rows as row (row.key)}
            <li>
              <RowView {row} reached={row.key === entry} whole={!!answer && !!row.answer} />
              {#if answer && row.answer}<div data-below={row.key}>{@render answer(row)}</div>{/if}
            </li>
          {/each}
        </ul>
      {:else if at === 0 && picture.groups.length && !projects}
        <p class="none">{W.none}</p>
      {/if}
    {/each}
    {#if projects}<div bind:this={bottom} data-part="projects">{@render projects()}</div>{/if}
    <div bind:this={below}></div>
  </div>
</section>

<style>
  /* The colours of the window by their names, and the same ones here in case it has none. */
  .overview {
    --l: var(--line, light-dark(#e5e5e5, #2b2b2b));
    --s: var(--soft, light-dark(#616161, #a6a6a6));
    --c: var(--card, light-dark(#ffffff, #1f1f1f));
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    background: var(--c);
    color: var(--text, light-dark(#3b3b3b, #cccccc));
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px var(--control-space);
    padding: 8px 12px;
    border-bottom: 1px solid var(--l);
  }

  h2 {
    margin: 0 8px 0 0;
    font-size: 1.1em;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px var(--control-space);
    margin-left: auto;
  }

  .list {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    /* The ring of the keyboard stands 3 px outside a button. */
    scroll-padding-block: 4px;
    /* The place is kept here and not by the browser, which does not do it at the top. */
    overflow-anchor: none;
    outline: none;
  }

  h3 {
    margin: 0;
    padding: 10px 12px 3px;
    color: var(--s);
    font-size: 0.9em;
    font-weight: 600;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .none,
  p[role="alert"] {
    margin: 0;
    padding: 10px 12px;
    color: var(--s);
  }

  p[role="alert"] {
    color: var(--bad, light-dark(#b01011, #f88070));
  }
</style>
