<!--
  The one menu of the window. It stands over the list at the left, on every page in the same place. Where that
  column is not seen, the same stands in a row on „Общ преглед“, where its sign at the top leads.
-->
<script lang="ts">
  import { innerHeight } from "svelte/reactivity/window";
  import Menu from "../../../panels/projects/src/Menu.svelte";
  import Sign from "../../../theme/signs/Sign.svelte";
  import { N } from "./menuWords";
  import { P } from "./pageWords";
  import { room } from "./room.svelte";
  import { folded, type Item, LOW, menuNow } from "./windowMenu";

  /** `row`: on a page and not in the column. */
  let { row = false }: { row?: boolean } = $props();

  let nav = $state<HTMLElement>();
  let more = $state.raw<{ x: number; y: number } | null>(null);
  /** The sentence about one of them, beside it. */
  let tip = $state.raw<{ of: string; words: string; x: number; y: number } | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;
  /** The press began while „Още“ was open: that has closed it, and the click is not to open it again. */
  let wasOpen = false;
  /** As Windows waits before it says what a button is. */
  const WAITS = 450;

  // On „Общ преглед“ itself there is no need of a way to it.
  const groups = $derived(menuNow(room.front === null ? room.page : null, room.shut).map((group) => group.filter((one) => !row || one.id !== "overview")));
  const low = $derived(!row && (innerHeight.current ?? LOW) < LOW);
  const parts = $derived(low ? folded(groups) : { seen: [], rest: [] });
  const shown = $derived(low ? [parts.seen] : groups);
  /** One stop for Tab: the page that is seen, or the first one. The arrows go on from it. */
  const entry = $derived(shown.flat().find((one) => one.here)?.id ?? shown[0]?.[0]?.id);
  const ofMore = $derived(parts.rest.flatMap((group, n) => group.map(({ id, words }, i) => ({ id, words, apart: !!n && !i }))));
  const version = $derived(room.version && P.version(room.version));

  function go(item: Item) {
    away();
    room.toPage(item.page);
  }
  function choose(id: string) {
    more = null;
    const item = groups.flat().find((one) => one.id === id);
    if (item) go(item);
  }

  function keys(e: KeyboardEvent) {
    const all = [...nav!.querySelectorAll("button")];
    const at = all.indexOf(e.target as HTMLButtonElement);
    const to = { ArrowDown: at + 1, ArrowRight: at + 1, ArrowUp: at - 1, ArrowLeft: at - 1, Home: 0, End: -1 }[e.key];
    if (e.key === "Escape" && tip) return (e.stopPropagation(), away());
    if (to === undefined || at < 0 || e.ctrlKey || e.altKey || e.shiftKey) return;
    e.preventDefault();
    all.at(to % all.length)!.focus();
  }

  function say(item: Item, button: HTMLElement) {
    const { left, right, top, bottom } = button.getBoundingClientRect();
    tip = { of: item.id, words: item.about, x: row ? left : right + 8, y: row ? bottom + 6 : top };
  }
  function over(item: Item, button: HTMLElement) {
    clearTimeout(timer);
    timer = setTimeout(() => button.isConnected && say(item, button), WAITS);
  }
  function away() {
    clearTimeout(timer);
    tip = null;
  }
  $effect(() => () => clearTimeout(timer));

  function show(box: HTMLElement) {
    box.showPopover();
    const { width, height } = box.getBoundingClientRect();
    box.style.left = `${Math.max(4, Math.min(tip!.x, innerWidth - width - 4))}px`;
    box.style.top = `${Math.max(4, Math.min(tip!.y, window.innerHeight - height - 4))}px`;
  }

  function openMore(e: MouseEvent & { currentTarget: HTMLElement }) {
    away();
    if (wasOpen && e.detail) return;
    const { right, top } = e.currentTarget.getBoundingClientRect();
    more = { x: right + 6, y: top };
  }
  function closeMore() {
    if (!more) return;
    more = null;
    // A page that was chosen there takes the keyboard by itself, and so does a place that was pressed.
    const now = document.activeElement;
    if (now && now !== document.body && !now.closest("[role=menu]")) return;
    nav?.querySelector<HTMLElement>("[data-page=more]")?.focus();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<nav bind:this={nav} class={{ row }} aria-label={N.menu} data-what="menu" onkeydown={keys} onscrollcapture={away}>
  {#each shown as group, n (n)}
    {#if n && !row}<hr />{/if}
    {#each group as item (item.id)}
      <button
        id={item.id}
        data-page={item.page}
        aria-current={item.here ? "page" : undefined}
        aria-describedby={tip?.of === item.id ? "menu-tip" : undefined}
        tabindex={item.id === entry ? 0 : -1}
        onclick={() => go(item)}
        onmouseenter={(e) => over(item, e.currentTarget)}
        onmouseleave={away}
        onfocus={(e) => e.currentTarget.matches(":focus-visible") && say(item, e.currentTarget)}
        onblur={away}
      >
        <Sign name={item.sign} /><span>{item.words}</span>
      </button>
    {/each}
  {/each}
  {#if low && parts.rest.length}
    <button id="more" data-page="more" aria-haspopup="menu" aria-expanded={!!more} tabindex="-1" onpointerdown={() => (wasOpen = !!more)} onclick={openMore}>
      <Sign name="more" /><span>{N.more}</span><i aria-hidden="true">▾</i>
    </button>
  {:else if version}
    <p data-what="program-version">{version}</p>
  {/if}
</nav>
{#if more}<Menu at={more} label={N.more} items={ofMore} foot={version} {choose} close={closeMore} />{/if}
{#if tip}{#key tip}<div id="menu-tip" role="tooltip" popover="manual" {@attach show}>{tip.words}</div>{/key}{/if}

<style>
  nav {
    flex: none;
    display: flex;
    flex-direction: column;
    padding: 6px;
    border-bottom: 1px solid var(--line);
  }
  button {
    position: relative;
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 30px;
    padding: 3px 10px;
    border: 0;
    border-radius: var(--f-small-corner);
    background: none;
    color: inherit;
    font: inherit;
    font-size: 14px;
    line-height: 18px;
    text-align: left;
    cursor: pointer;
  }
  button > :global(:first-child) {
    flex: none;
    color: var(--accent);
  }
  span {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  button:hover,
  button[aria-expanded="true"] {
    background: var(--hover);
  }
  button:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: -2px;
  }
  /* The page that is seen: a ground, heavier words and a line, so that not the colour alone says it. */
  [aria-current] {
    background: var(--chosen);
    color: var(--on-chosen);
    font-weight: 600;
  }
  [aria-current]::before {
    content: "";
    position: absolute;
    inset: 6px auto 6px 0;
    width: 3px;
    border-radius: 2px;
    background: var(--accent);
  }
  hr {
    margin: 5px 10px;
    border: 0;
    border-top: 1px solid var(--line);
  }
  i {
    margin-left: auto;
    color: var(--soft);
    font-style: normal;
  }
  p {
    margin: 0;
    padding: 4px 10px 2px;
    color: var(--soft);
    font-size: 12px;
  }
  .row {
    flex: 0 1 auto;
    flex-flow: row wrap;
    align-items: center;
    gap: 2px;
    padding: 0;
    border: 0;
  }
  .row [aria-current]::before {
    inset: auto 8px 2px;
    width: auto;
    height: 2px;
  }
  [role="tooltip"] {
    position: fixed;
    inset: auto;
    max-width: 320px;
    margin: 0;
    padding: 6px 10px;
    border: 1px solid var(--float-line);
    border-radius: var(--f-small-corner);
    background: var(--float);
    box-shadow: 0 4px 14px var(--shadow);
    color: var(--text);
    font-size: 13px;
    pointer-events: none;
  }
</style>
