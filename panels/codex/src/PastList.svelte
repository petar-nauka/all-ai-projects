<!-- The earlier conversations that Codex holds for this account and this project, over the
  conversation. It asks when it is drawn and says when it goes: see `pasts.svelte.ts`. The second
  way is a search in what was said in those that Project Desk keeps: `desk-talk/Said.svelte`. -->
<script lang="ts">
  import { type Snippet, tick, untrack } from "svelte";
  import Said from "desk-talk/Said.svelte";
  import * as bridge from "./bridge";
  import type { Own, Top } from "./bridge";
  import { pastAt, Pasts, type Row } from "./pasts.svelte";
  import Sign, { type Signs } from "desk-talk/Sign.svelte";
  import { W } from "./words";

  type Given = {
    top: Top;
    place: string;
    sign?: Signs;
    /** What the panel has under its head, in pixels. */
    height: number;
    /** An entry that only Codex has, in a conversation that is read. */
    own: Snippet<[entry: Own, link: (address: string) => void]>;
    /** `chosen`: another conversation can stand in the place now. */
    close: (chosen: boolean) => void;
  };
  let { top, place, sign, height, own, close }: Given = $props();

  const pasts = $derived(new Pasts(place));
  $effect(() => {
    const now = pasts;
    // Only another place begins again, and not what the reading changes.
    void untrack(() => now.read());
    return () => now.close();
  });
  let way = $state<"names" | "said">("names");
  /** A kept conversation is read, and the field and the rows are not on the page. */
  let reading = $state(false);
  let said = $state<ReturnType<typeof Said>>();

  // A word is looked for among all of them.
  $effect(() => {
    if (way === "names" && pasts.find.trim() && pasts.more && !pasts.asks && !pasts.why && !pasts.many) void pasts.read();
  });

  const alive = $derived(top.server.stage === "alive");
  const looks = $derived(!!pasts.find.trim());
  const id = $props.id();
  let whole: HTMLElement;
  let field: HTMLInputElement;
  const buttons = () => [...whole.querySelectorAll<HTMLElement>("[data-row]")];
  const focus = (element: HTMLElement) => element.focus();

  async function open(row: Row, sure = false) {
    if (await pasts.open(row, sure)) return close(true);
    await tick();
    // The question takes the keyboard itself.
    if (!pasts.question) back(row);
  }

  /** The keyboard goes back to its row, or to the button of what is read. */
  function back(row: Row) {
    (whole.querySelector<HTMLElement>("[data-do=said-open]") ?? buttons().find((one) => one.dataset.past === row.id) ?? field)?.focus();
  }

  function look(where: typeof way) {
    way = where;
    pasts.refused = "";
    field.focus();
  }

  async function stay() {
    const row = pasts.question?.row;
    pasts.question = null;
    await tick();
    if (row) back(row);
  }

  async function more() {
    const before = pasts.found.length;
    await pasts.read();
    await tick();
    (buttons()[before] ?? buttons().at(-1) ?? field)?.focus();
  }

  async function again() {
    field.focus();
    await pasts.read();
  }

  function moved(e: KeyboardEvent) {
    if (e.isComposing) return;
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      if (pasts.question) return void stay();
      return void (said?.back() || close(false));
    }
    // The question is answered first, and what is read moves by itself.
    if (pasts.question || reading) return;
    const all = [field, ...buttons()];
    const at = all.indexOf(document.activeElement as HTMLElement);
    const typing = at === 0;
    if (typing && said && (e.key === "Enter" || e.key === "ArrowDown")) {
      e.preventDefault();
      return said.first();
    }
    const to = {
      ArrowDown: at + 1,
      ArrowUp: Math.max(0, at - 1),
      PageDown: Math.max(at, 0) + 8,
      PageUp: Math.max(Math.min(at, 1), at - 8),
      Home: typing ? -1 : 1,
      End: typing ? -1 : all.length - 1,
      // The first row is reached, and nothing is opened that was not chosen.
      Enter: typing ? 1 : -1,
    }[e.key];
    if (to === undefined || to < 0) return;
    e.preventDefault();
    all[Math.min(to, all.length - 1)]?.focus();
  }
</script>

<div class="over">
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div class="past" data-is="past" role="dialog" aria-labelledby="{id}-name" aria-describedby="{id}-how" tabindex="-1" style:height="{height}px" onkeydown={moved} bind:this={whole}>
    <div class="top">
      <h3 id="{id}-name">{W.past}</h3>
      <span class="soft">{W.pasts.ofWhat}</span>
      <button data-control={sign ? "sign" : "quiet"} data-do="past-close" aria-label={W.pasts.close} title={W.pasts.closeKey} onclick={() => close(false)}><Sign name="close" {sign} words={W.pasts.closeShort} /></button>
    </div>
    <div class={["find", { gone: reading }]}>
      <input type="text" data-is="past-find" bind:this={field} {@attach focus} bind:value={pasts.find} disabled={!!pasts.question} aria-label={W.pasts.find} aria-describedby="{id}-how" placeholder={W.pasts.findWord} autocomplete="off" spellcheck="false" />
      <div class="ways" role="group" aria-label={W.pasts.where}>
        <button data-control="quiet" data-do="by-name" aria-pressed={way === "names"} disabled={!!pasts.question} onclick={() => look("names")}>{W.pasts.byName}</button>
        <button data-control="quiet" data-do="by-said" aria-pressed={way === "said"} disabled={!!pasts.question} onclick={() => look("said")}>{W.pasts.bySaid}</button>
      </div>
    </div>
    <p class={["soft how", { gone: !!pasts.question || reading }]} id="{id}-how">
      {way === "said" ? W.pasts.howSaid : W.pasts.howName}
    </p>

    {#if pasts.question}
      {const asked = $derived(pasts.question)}
      <div class="card" role="alertdialog" aria-labelledby="{id}-ask" data-is="past-asks">
        <p id="{id}-ask">
          {#if asked.turn}<b>{W.pasts.stillWorks}</b> {W.pasts.breaksOff}{/if}
          {#if asked.waiting}{#if !asked.turn}<b>{W.pasts.stillWaits}</b>{/if} {W.pasts.unanswered(asked.waiting)}{/if}
          {#if asked.brought}<b>{W.pasts.partBrought}</b> {W.pasts.partGoes}
          {:else}{W.pasts.stays}{/if}
        </p>
        <p class="cut">{W.pasts.other(asked.row.words)}</p>
        <div class="buttons">
          <button data-control="main" data-do="past-stay" {@attach focus} onclick={stay}>{W.pasts.stay}</button>
          <button data-control="quiet" data-tone="danger" data-do="past-leave" onclick={() => open(asked.row, true)}>{asked.turn || asked.waiting ? W.pasts.breakAndOpen : W.pasts.openOther}</button>
        </div>
      </div>
    {:else if pasts.refused}
      <p class="warn" data-is="past-refused" role="alert">{pasts.refused}</p>
    {/if}

    {#if way === "said"}
      <div class="said" inert={!!pasts.question}>
        <Said
          bind:this={said}
          bind:reading
          finder={bridge}
          {place}
          typed={pasts.find}
          who="Codex"
          here={top.conversation?.id}
          nameOf={(id) => pasts.rows.find((row) => row.id === id)?.words}
          when={(at) => pastAt(at / 1000)}
          {own}
          openLink={(address) => void bridge.openLink(address).catch((e) => (pasts.refused = String(e)))}
        >
          {#snippet actions(found, name)}
            {const here = $derived(found.id === top.conversation?.id)}
            <button data-control="quiet" data-do="said-open" disabled={pasts.opens !== null} onclick={() => (here ? close(true) : open({ id: found.id, words: name, about: [], at: found.at / 1000 }))}>
              {here ? W.pasts.toThis : pasts.opens ? W.pasts.opening : W.pasts.openHere}
            </button>
          {/snippet}
        </Said>
      </div>
    {:else}
      <div class="rows" data-is="past-rows" aria-busy={pasts.busy} inert={!!pasts.question}>
        {#if pasts.found.length}
          <ul aria-label={W.pasts.all}>
            {#each pasts.found as row (row.id)}
              {const here = $derived(row.id === top.conversation?.id)}
              <li>
                <button data-row data-past={row.id} aria-current={here ? "true" : undefined} disabled={pasts.opens !== null && pasts.opens !== row.id} aria-busy={pasts.opens === row.id} title={row.words} onclick={() => open(row)}>
                  <span class="words">{row.words}</span>
                  <small>{#if here}<b class="here">{W.pasts.here}</b>{/if}{here ? " · " : ""}{row.about.join(" · ")}{pasts.opens === row.id ? ` · ${W.pasts.opens}` : ""}</small>
                </button>
              </li>
            {/each}
          </ul>
        {/if}
        <div role="status" data-is="past-says">
          {#if pasts.busy}
            <p>
              {pasts.given ? (looks ? W.pasts.searchesOlder : W.pasts.givesMore) : alive ? W.pasts.asking : W.pasts.startsForList}
            </p>
          {:else if pasts.given && !pasts.why}
            {#if !pasts.rows.length}
              <p>{W.pasts.none}</p>
            {:else if looks && !pasts.found.length}
              <p>{pasts.more ? W.pasts.noRowAmong(pasts.rows.length) : W.pasts.noRow}</p>
            {:else if looks}
              <p class="soft">{(pasts.more ? W.pasts.foundMore : W.pasts.found)(pasts.found.length, pasts.rows.length)}</p>
            {/if}
          {/if}
        </div>
        {#if pasts.why}
          <p class="warn" data-is="past-why" role="alert">{pasts.why}</p>
          <button data-control="quiet" data-do="past-again" onclick={again}>{W.tryAgain}</button>
        {:else if pasts.more && !pasts.busy}
          <button data-control="quiet" data-do="past-more" onclick={more}>{W.pasts.showOlder}</button>
        {/if}
        {#if pasts.strays}<p class="soft" data-is="past-strays">{pasts.strays === 1 ? W.pasts.oneStray : W.pasts.strays(pasts.strays)}</p>{/if}
        {#if pasts.unread}<p class="soft" data-is="past-unread">{pasts.unread === 1 ? W.pasts.oneUnread : W.pasts.unread(pasts.unread)}</p>{/if}
        {#if pasts.given && !alive}<p class="soft" data-is="past-only">{W.pasts.onlyForList}</p>{/if}
      </div>
    {/if}
  </div>
</div>

<style>
  /* It takes no place: what is under it stays where it is. */
  .over {
    position: sticky;
    z-index: 3;
    top: var(--head);
    flex-shrink: 0;
    height: 0;
  }

  .past {
    display: flex;
    flex-direction: column;
    gap: 6px;
    box-sizing: border-box;
    padding: 8px 12px;
    overflow-y: auto;
    background: var(--card, light-dark(#ffffff, #20242a));
  }

  .past:focus {
    outline: none;
  }

  .top {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .top h3 {
    margin: 0;
  }

  .top span {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .find {
    display: flex;
    flex-shrink: 0;
    align-items: center;
    gap: 8px;
  }

  .ways {
    display: flex;
    flex-shrink: 0;
    gap: var(--control-space, 4px);
  }

  .said {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
  }

  input {
    flex: 1;
    box-sizing: border-box;
    min-width: 0;
    padding: 5px 8px;
    border: 1px solid var(--field-line, var(--s));
    border-radius: var(--f-talk-small-corner, 6px);
    background: var(--field, var(--editor, var(--page, light-dark(#ffffff, #17191d))));
    color: inherit;
    font: inherit;
  }

  .how {
    margin: 0;
    font-size: 0.87em;
  }

  /* The question is what is read now. */
  .gone {
    display: none;
  }

  .past .card {
    flex-shrink: 0;
    margin: 0;
  }

  .cut,
  .words {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .rows {
    flex: 1;
    min-height: 60px;
    /* Room for the ring of the keyboard. */
    margin: -4px -4px 0;
    padding: 4px;
    overflow-y: auto;
    overscroll-behavior: contain;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* A row of a list, and no control of the forms of the theme. */
  [data-row] {
    display: block;
    width: 100%;
    padding: 5px 8px;
    border: 1px solid transparent;
    border-radius: var(--f-talk-small-corner, 6px);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  [data-row]:disabled {
    opacity: 0.5;
    cursor: default;
  }

  [data-row][aria-current] {
    border-color: var(--accent, light-dark(#0b6b55, #83dcbd));
  }

  [data-row]:focus-visible,
  [data-row]:hover:not(:disabled) {
    background: var(--hover, var(--page, light-dark(#f4f5f7, #17191d)));
  }

  [data-row] small {
    display: block;
    color: var(--s);
    overflow-wrap: anywhere;
  }

  .here {
    color: var(--text, inherit);
  }
</style>
