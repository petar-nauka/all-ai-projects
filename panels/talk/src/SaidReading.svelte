<!-- A kept conversation to be read, with a passage of it in sight and its words marked. It is a copy:
  what stands in the panel stays under it as it is. -->
<script lang="ts" generics="Own extends Kind = never">
  import { flushSync, onMount, type Snippet } from "svelte";
  import EntryView from "./EntryView.svelte";
  import LinkCard from "./LinkCard.svelte";
  import { foundIn, here, onFrom, reach, type SaidCopy, type SaidPlace, upTo, wordsOf } from "./said";
  import { isCommon, type Kind } from "./view";
  import { W } from "./words";

  type Given = {
    found: SaidPlace;
    words: string;
    copy: SaidCopy<Own>;
    name: string;
    when: string;
    who: string;
    own?: Snippet<[entry: Own, link: (address: string) => void]>;
    openLink: (address: string) => void;
    actions?: Snippet;
    back: () => void;
  };
  let { found, words, copy, name, when, who, own, openLink, actions, back }: Given = $props();
  const id = $props.id();

  // It is another one for each place, so what is given does not change.
  // svelte-ignore state_referenced_locally
  let [from, to] = $state(reach(copy.entries, found.entry));
  let list: HTMLElement;
  let message = $state<HTMLElement>()!;
  let link = $state<string | null>(null);
  /** The words are not where they were found: the conversation was written again meanwhile. */
  let moved = $state(false);

  /** The names under which the page draws the marks. Every panel adds its own to them. */
  const [ALL, HERE] = ["desk-said", "desk-said-here"];
  const shared = (name: string) => {
    let marks = CSS.highlights.get(name);
    if (!marks) CSS.highlights.set(name, (marks = new Highlight()));
    return marks;
  };
  const BLOCKS = "p, li, pre, td, th, h1, h2, h3, h4, h5, h6, blockquote, div";

  /** The text of the message without that of the buttons, and where each part of it stands. */
  function textOf(message: HTMLElement) {
    const nodes: { node: Text; at: number }[] = [];
    let text = "";
    let block: Element | null = null;
    const walk = document.createTreeWalker(message, NodeFilter.SHOW_TEXT, (node) =>
      node.parentElement?.closest("button, .under, .bar, .with") ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT,
    );
    while (walk.nextNode()) {
      const node = walk.currentNode as Text;
      const now = node.parentElement?.closest(BLOCKS) ?? null;
      // Two words of two paragraphs are not one.
      if (now !== block && text) text += "\n";
      block = now;
      nodes.push({ node, at: text.length });
      text += node.data;
    }
    return { text, nodes };
  }

  onMount(() => {
    const mine: [string, Range][] = [];
    const clear = () => mine.splice(0).forEach(([name, range]) => shared(name).delete(range));
    /** Until the person moves it, the passage is held in sight. */
    let held = true;
    const show = () => {
      clear();
      const { text, nodes } = textOf(message);
      const spans = foundIn(text, wordsOf(words));
      const passage = here(text, spans, found.parts);
      moved = !passage;
      const spot = (at: number, end: boolean) => {
        const next = nodes.findIndex((one) => (end ? one.at >= at : one.at > at));
        const one = nodes[(next < 0 ? nodes.length : next) - 1]!;
        return [one.node, Math.min(at - one.at, one.node.length)] as const;
      };
      let first: Range | undefined;
      for (const [n, [a, b]] of spans.entries()) {
        const range = document.createRange();
        range.setStart(...spot(a, false));
        range.setEnd(...spot(b, true));
        const inside = !!passage && n >= passage[0] && n < passage[1];
        first ??= inside ? range : undefined;
        mine.push([inside ? HERE : ALL, range]);
      }
      for (const [name, range] of mine) shared(name).add(range);
      if (held) bring(first);
    };
    /** In the upper half: one reads on from it. */
    const bring = (range?: Range) => {
      range?.startContainer.parentElement?.scrollIntoView({ block: "nearest", inline: "nearest" });
      const top = (range ?? message).getBoundingClientRect().top;
      list.scrollTop += top - list.getBoundingClientRect().top - (range ? list.clientHeight / 3 : 8);
    };
    show();
    message.focus({ preventScroll: true });
    const changed = new MutationObserver(show);
    changed.observe(message, { childList: true, subtree: true, characterData: true });
    const size = new ResizeObserver(() => held && bring(mine.find(([name]) => name === HERE)?.[1]));
    size.observe(list);
    const free = () => (held = false);
    const BY_HAND = ["wheel", "pointerdown", "keydown"] as const;
    for (const what of BY_HAND) list.addEventListener(what, free, { passive: true });
    return () => {
      changed.disconnect();
      size.disconnect();
      for (const what of BY_HAND) list.removeEventListener(what, free);
      clear();
    };
  });

  /** What stands in sight stays there. */
  function older() {
    const [height, top] = [list.scrollHeight, list.scrollTop];
    flushSync(() => (from = upTo(copy.entries, from)));
    list.scrollTop = top + list.scrollHeight - height;
  }

  function pressed(e: KeyboardEvent) {
    if (e.key !== "Escape" || link === null) return;
    e.stopPropagation();
    link = null;
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section class="reading" data-is="said-reading" aria-labelledby="{id}-name" onkeydown={pressed}>
  <div class="buttons">
    <button data-control="quiet" data-do="said-back" title={W.said.backHint} onclick={back}>{W.said.back}</button>
    {@render actions?.()}
  </div>
  <h4 id="{id}-name">{W.quotes(name)}</h4>
  <p class="soft">{W.said.copyOf(when)}</p>
  {#if moved}<p class="warn" role="alert" data-is="said-moved">{W.said.moved}</p>{/if}
  <div class="list" bind:this={list}>
    {#if from}
      <button class="part" data-control="quiet" data-do="said-older" onclick={older}>{W.said.older}</button>
    {:else if copy.cut}
      <p class="did">{W.said.cut}</p>
    {/if}
    {#snippet one(entry: (typeof copy.entries)[number])}
      {#if isCommon(entry)}
        <EntryView {entry} {who} over link={(address) => (link = address)} />
      {:else}
        {@render own?.(entry as Own, (address) => (link = address))}
      {/if}
    {/snippet}
    {#each copy.entries.slice(from, to) as entry, n (from + n)}
      {#if from + n === found.entry}
        <div class="found" data-is="said-here" role="group" aria-label={found.person ? W.said.placeByYou : W.said.placeByIt(who)} tabindex="-1" bind:this={message}>{@render one(entry)}</div>
      {:else}
        {@render one(entry)}
      {/if}
    {/each}
    {#if to < copy.entries.length}
      <button class="part" data-control="quiet" data-do="said-newer" onclick={() => (to = onFrom(copy.entries, to))}>{W.said.newer}</button>
    {/if}
  </div>
  {#if link !== null}
    {#key link}
      <LinkCard {link} {who} open={(address) => ((link = null), openLink(address))} close={() => (link = null)} />
    {/key}
  {/if}
</section>

<style>
  .reading {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space, 4px);
    margin: 0 0 2px -6px;
  }

  h4 {
    margin: 0;
    overflow: hidden;
    font-size: 1em;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  p {
    margin: 0 0 4px;
  }

  .list {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 8px;
    min-height: 60px;
    padding: 8px 4px;
    border-top: 1px solid var(--l, var(--line, light-dark(#d9dde3, #343a43)));
    overflow-y: auto;
    overscroll-behavior: contain;
  }

  .part {
    align-self: center;
    flex-shrink: 0;
  }

  .found {
    display: flex;
    flex-direction: column;
    min-width: 0;
    padding-left: 8px;
    border-left: 3px solid var(--accent, light-dark(#0b6b55, #83dcbd));
  }

  .found:focus {
    outline: none;
  }

  :global(::highlight(desk-said)) {
    background-color: var(--editor-found-other, light-dark(#fbeec0, #453a1c));
    color: light-dark(#000000, #ffffff);
  }

  :global(::highlight(desk-said-here)) {
    background-color: var(--editor-found, light-dark(#f7d774, #6b5310));
    color: light-dark(#000000, #ffffff);
    text-decoration: underline;
  }
</style>
